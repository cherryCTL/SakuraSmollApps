use crate::model::{Settings, is_tunnel_interface};
use chrono::Local;
use reqwest::Client;
use serde::Deserialize;
use std::{
    net::IpAddr,
    process::Stdio,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};
use tokio::{process::Command, time::timeout};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnvironmentSnapshot {
    pub network_type: String,
    pub interface: String,
    pub ssid: String,
    pub local_ip: String,
    pub gateway: String,
    pub gateway_rtt_ms: Option<u64>,
    pub public_ip: String,
    pub public_location: String,
    pub direct_ip: String,
    pub direct_location: String,
    pub proxy_ip: String,
    pub proxy_location: String,
    pub dns: String,
    pub proxy: String,
    /// Raw (unredacted) detected system proxy endpoint, used for the proxy
    /// egress lookup; never rendered directly.
    pub system_proxy_endpoint: String,
    pub netscope_proxy: String,
    pub netscope_proxy_state: String,
    /// v0.9.82: the DEFAULT prefix's display name (the dashboard's «اسم
    /// پراکسی»/"Proxy name" row, above System proxy) — empty when no
    /// prefix exists.
    pub proxy_name: String,
    pub vpn_interface: String,
    /// Qualifies the tunnel state, e.g. "routing traffic" or "present · not
    /// routing". Empty together with `vpn_interface` when no tunnel exists.
    pub vpn_state: String,
    pub download_mbps: Option<f64>,
    pub upload_mbps: Option<f64>,
    pub sampled_at: Option<chrono::DateTime<Local>>,
}

/// Reference IP-lookup endpoints, tried in order until one answers. Different
/// services fail in different regions, so the fallback chain keeps the public,
/// direct and proxy rows populated instead of silently going blank.
const IP_ENDPOINTS: &[&str] = &[
    "https://free.freeipapi.com/api/v1/json",
    "https://ipwho.is/",
    "https://ipapi.co/json/",
    "https://ipinfo.io/json",
    "https://api.ipify.org?format=json",
    "https://icanhazip.com",
];

/// JSON shape shared by the reference lookup services; field aliases cover
/// the small naming differences between them.
#[derive(Deserialize)]
struct IpInfo {
    #[serde(rename = "ipAddress", alias = "ip_address", alias = "query")]
    ip_address: Option<String>,
    #[serde(rename = "cityName", alias = "city")]
    city: Option<String>,
    // v0.9.86: `country_name` is ipapi.co's spelling — without the alias
    // that service answered with a city-only location ("Tehran") while
    // the others said "Tehran, Iran", so the egress rows changed shape
    // between refreshes (the "messed-up info" report).
    #[serde(rename = "countryName", alias = "country", alias = "country_name")]
    country: Option<String>,
    ip: Option<String>,
}

pub async fn collect_environment(settings: &Settings) -> EnvironmentSnapshot {
    let mut snapshot = EnvironmentSnapshot {
        network_type: "Unknown".into(),
        ..Default::default()
    };
    let family_flag = match settings.ip_family.as_str() {
        "ipv4" => Some("-4"),
        "ipv6" => Some("-6"),
        _ => None,
    };
    let route_args: Vec<&str> = match family_flag {
        Some(flag) => vec![flag, "route", "show", "default"],
        None => vec!["-4", "route", "show", "default"],
    };
    // Default routes, preferring a physical device for the identity rows so a
    // full-tunnel VPN no longer masquerades as the machine's only interface.
    let defaults = command_output("ip", &route_args).await.unwrap_or_default();
    let mut default_routes: Vec<DefaultRoute> =
        defaults.lines().filter_map(parse_default_route).collect();
    if default_routes.is_empty() && family_flag.is_none() {
        // No IPv4 default route; try IPv6 before giving up.
        if let Some(route6) = command_output("ip", &["-6", "route", "show", "default"]).await {
            default_routes = route6.lines().filter_map(parse_default_route).collect();
        }
    }
    default_routes.sort_by_key(|route| route.metric);
    let chosen_route = default_routes
        .iter()
        .find(|route| !is_tunnel_interface(&route.device))
        .or_else(|| default_routes.first());
    if let Some(route) = chosen_route {
        snapshot.interface = route.device.clone();
        snapshot.gateway = route.gateway.clone();
    } else {
        // No usable `ip` output (missing binary or no default route): fall
        // back to the busiest physical interface in /proc/net/dev.
        snapshot.interface = fallback_physical_interface().unwrap_or_default();
    }
    if !snapshot.interface.is_empty() {
        let family = match family_flag {
            Some("-6") => "-6",
            _ => "-4",
        };
        let args = [
            "-o",
            family,
            "addr",
            "show",
            "dev",
            snapshot.interface.as_str(),
        ];
        let addr = command_output("ip", &args).await.unwrap_or_default();
        snapshot.local_ip = addr
            .split_whitespace()
            .find_map(|token| token.split_once('/').map(|(ip, _)| ip.to_string()))
            .unwrap_or_default();
        snapshot.ssid = read_ssid(&snapshot.interface).await;
        snapshot.network_type =
            if snapshot.interface.starts_with("wl") || !snapshot.ssid.is_empty() {
                "Wi-Fi"
            } else {
                "Ethernet"
            }
            .into();
    }
    if !snapshot.gateway.is_empty() {
        snapshot.gateway_rtt_ms = ping_latency(&snapshot.gateway).await;
    }
    // Tunnel / VPN detection. The kernel route to an international target is
    // authoritative; when it does not use a tunnel, an up tunnel interface can
    // still be reported (split-tunnel or proxy-only setups).
    let probe_target = if family_flag == Some("-6") {
        "2001:4860:4860::8888"
    } else {
        "1.1.1.1"
    };
    let route_to_test = command_output("ip", &["route", "get", probe_target])
        .await
        .unwrap_or_default();
    let mut routing_tunnel = String::new();
    for part in route_to_test
        .split_whitespace()
        .collect::<Vec<_>>()
        .windows(2)
    {
        if part[0] == "dev" && is_tunnel_interface(part[1]) {
            routing_tunnel = part[1].to_string();
        }
    }
    // v0.9.56: POLICY-ROUTED tunnels — engines with fwmark / ip-rule
    // setups keep their default (or fake-IP range) route in a NON-MAIN
    // table that `ip route get` never consults, so the probe above said
    // "not routing" while every marked packet flew through the TUN
    // (a field report: "it can't tell whether TUN is active for the
    // internet"). One scan of EVERY table's routes: any route riding
    // a tunnel device — a default, the /1 pair, or an engine's fake-IP
    // range — means the tunnel participates in routing.
    if routing_tunnel.is_empty() {
        if let Some(all_routes) = command_output("ip", &["route", "show", "table", "all"]).await
        {
            let mut broadest: Option<(u8, String)> = None;
            for line in all_routes.lines() {
                let tokens: Vec<&str> = line.split_whitespace().collect();
                let Some(dev_index) = tokens.iter().position(|token| *token == "dev") else {
                    continue;
                };
                let Some(device) = tokens.get(dev_index + 1) else {
                    continue;
                };
                if !is_tunnel_interface(device) {
                    continue;
                }
                let prefix_len = match tokens.first() {
                    Some(&"default") => 0u8,
                    Some(destination) => destination
                        .rsplit_once('/')
                        .and_then(|(_, bits)| bits.parse::<u8>().ok())
                        .unwrap_or(32),
                    None => 32,
                };
                if broadest
                    .as_ref()
                    .is_none_or(|(len, _)| prefix_len < *len)
                {
                    broadest = Some((prefix_len, device.to_string()));
                }
            }
            if let Some((_, device)) = broadest {
                routing_tunnel = device;
            }
        }
    }
    if !routing_tunnel.is_empty() {
        snapshot.vpn_interface = routing_tunnel;
        snapshot.vpn_state = "routing traffic".into();
    } else if let Some(tunnel) = active_tunnel_interface() {
        snapshot.vpn_interface = tunnel;
        snapshot.vpn_state = "present · not routing".into();
    }
    snapshot.dns = read_dns().await;
    let (proxy_display, system_proxy_endpoint) = detect_system_proxy().await;
    snapshot.proxy = proxy_display;
    snapshot.netscope_proxy = redact_proxy(settings.proxy_url.trim());
    snapshot.netscope_proxy_state = if settings.proxy_url.trim().is_empty() {
        "Not configured".into()
    } else if proxy_reachable(&settings.proxy_url).await {
        "Reachable".into()
    } else {
        "Unreachable".into()
    };
    snapshot.proxy_name = settings
        .proxy_prefixes
        .iter()
        .find(|prefix| prefix.is_default)
        .map(|prefix| prefix.name.trim().to_string())
        .unwrap_or_default();

    // These three checks intentionally remain independent: system route, physical
    // interface and the explicitly configured NetScope proxy are not interchangeable.
    let (ip, location) = lookup_ip(None, None, family_flag).await;
    snapshot.public_ip = ip;
    snapshot.public_location = location;
    if !snapshot.interface.is_empty() {
        let (ip, location) = lookup_ip(Some(&snapshot.interface), None, family_flag).await;
        snapshot.direct_ip = ip;
        snapshot.direct_location = location;
    }
    // Proxy egress: the app's own proxy when one is configured, otherwise the
    // detected system proxy — so Proxy IP / Proxy location describe whichever
    // proxy the machine actually uses, not only NetScope's own setting.
    let proxy_endpoint = {
        let configured = settings.proxy_url.trim();
        if !configured.is_empty() {
            normalize_proxy_endpoint(configured)
        } else {
            system_proxy_endpoint
        }
    };
    if !proxy_endpoint.is_empty() {
        let (ip, location) = lookup_ip(None, Some(&proxy_endpoint), family_flag).await;
        snapshot.proxy_ip = ip;
        snapshot.proxy_location = location;
    }
    let (download, upload) = interface_rates(&snapshot.interface).await;
    snapshot.download_mbps = download;
    snapshot.upload_mbps = upload;
    snapshot.sampled_at = Some(Local::now());
    snapshot
}

/// One `default via … dev … metric …` line from `ip route show default`.
#[derive(Default)]
struct DefaultRoute {
    device: String,
    gateway: String,
    metric: u64,
}

fn parse_default_route(line: &str) -> Option<DefaultRoute> {
    if !line.trim_start().starts_with("default") {
        return None;
    }
    let mut route = DefaultRoute::default();
    for pair in line.split_whitespace().collect::<Vec<_>>().windows(2) {
        match pair[0] {
            "dev" => route.device = pair[1].to_string(),
            "via" => route.gateway = pair[1].to_string(),
            "metric" => route.metric = pair[1].parse().unwrap_or(0),
            _ => {}
        }
    }
    (!route.device.is_empty()).then_some(route)
}

/// Last-resort interface pick when `ip route` is unavailable: the busiest
/// physical interface reported by /proc/net/dev (Linux).
fn fallback_physical_interface() -> Option<String> {
    let raw = std::fs::read_to_string("/proc/net/dev").ok()?;
    let mut candidates: Vec<(u64, String)> = Vec::new();
    for line in raw.lines().skip(2) {
        let Some((name, rest)) = line.split_once(':') else {
            continue;
        };
        let name = name.trim();
        if name == "lo"
            || is_tunnel_interface(name)
            || name.starts_with("docker")
            || name.starts_with("veth")
            || name.starts_with("br-")
            || name.starts_with("virbr")
        {
            continue;
        }
        let Some(rx_token) = rest.trim().split_whitespace().next() else {
            continue;
        };
        let Ok(rx_bytes) = rx_token.parse::<u64>() else {
            continue;
        };
        candidates.push((rx_bytes, name.to_string()));
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    candidates.into_iter().next().map(|(_, name)| name)
}

/// A tunnel interface that is up right now (Linux). "unknown" operstate is
/// accepted only for interfaces that already moved bytes, which is how most
/// userspace VPN tunnels (clash/mihomo, wireguard-go) present themselves.
fn active_tunnel_interface() -> Option<String> {
    let raw = std::fs::read_to_string("/proc/net/dev").ok()?;
    for line in raw.lines().skip(2) {
        let Some((name, rest)) = line.split_once(':') else {
            continue;
        };
        let name = name.trim();
        if !is_tunnel_interface(name) {
            continue;
        }
        let state = std::fs::read_to_string(format!("/sys/class/net/{name}/operstate"))
            .map(|value| value.trim().to_string())
            .unwrap_or_default();
        let moved_bytes = rest
            .trim()
            .split_whitespace()
            .next()
            .and_then(|rx| rx.parse::<u64>().ok())
            .is_some_and(|rx| rx > 0);
        if state == "up" || (state == "unknown" && moved_bytes) {
            return Some(name.to_string());
        }
    }
    None
}

async fn command_output(program: &str, args: &[&str]) -> Option<String> {
    let mut command = Command::new(program);
    command
        .args(args)
        .kill_on_drop(true)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let result = timeout(Duration::from_secs(2), command.output())
        .await
        .ok()?
        .ok()?;
    result
        .status
        .success()
        .then(|| String::from_utf8_lossy(&result.stdout).trim().to_string())
}

async fn ping_latency(host: &str) -> Option<u64> {
    let start = std::time::Instant::now();
    let mut command = Command::new("ping");
    #[cfg(target_os = "windows")]
    command.args(["-n", "1", "-w", "1500", host]);
    // v0.5.4: BSD/macOS ping measures -W in milliseconds, not seconds —
    // "-W 2" would time out after 2ms and always report no latency on macOS.
    #[cfg(target_os = "macos")]
    command.args(["-c", "1", "-W", "2000", host]);
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    command.args(["-c", "1", "-W", "2", host]);
    command
        .kill_on_drop(true)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    match timeout(Duration::from_secs(3), command.status()).await {
        Ok(Ok(status)) if status.success() => Some(start.elapsed().as_millis() as u64),
        _ => None,
    }
}

async fn read_dns() -> String {
    match tokio::fs::read_to_string("/etc/resolv.conf").await {
        Ok(raw) => raw
            .lines()
            .find_map(|line| {
                line.strip_prefix("nameserver ")
                    .map(str::trim)
                    .map(str::to_string)
            })
            .unwrap_or_default(),
        Err(_) => String::new(),
    }
}

/// Wireless network name for one interface. `iwgetid` answers first; a
/// NetworkManager query covers desktops where the wireless-tools package is
/// absent but NM still manages the link.
async fn read_ssid(interface: &str) -> String {
    if let Some(ssid) = command_output("iwgetid", &["-r", interface]).await {
        if !ssid.is_empty() {
            return ssid;
        }
    }
    if let Some(listing) =
        command_output("nmcli", &["-t", "-f", "DEVICE,ACTIVE,SSID", "dev", "wifi"]).await
    {
        for line in listing.lines() {
            let mut fields = line.splitn(3, ':');
            let device = fields.next().unwrap_or_default();
            let active = fields.next().unwrap_or_default();
            let ssid = fields.next().unwrap_or_default();
            if device == interface && active == "yes" && !ssid.is_empty() {
                return ssid.to_string();
            }
        }
    }
    String::new()
}

fn redact_proxy(url: &str) -> String {
    if url.is_empty() {
        return "Not configured".into();
    }
    if let Some((scheme, rest)) = url.split_once("://") {
        let endpoint = rest.rsplit('@').next().unwrap_or(rest);
        format!("{scheme}://{endpoint}")
    } else {
        url.to_string()
    }
}

/// Ensure a proxy endpoint carries a scheme so downstream consumers (curl
/// `--proxy`) treat bare `host:port` values as HTTP proxies.
fn normalize_proxy_endpoint(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() || value.contains("://") {
        return value.to_string();
    }
    format!("http://{value}")
}

async fn proxy_reachable(proxy: &str) -> bool {
    let Ok(url) = url::Url::parse(proxy) else {
        return false;
    };
    let Some(host) = url.host_str() else {
        return false;
    };
    let port = url.port_or_known_default().unwrap_or(8080);
    matches!(
        timeout(
            Duration::from_secs(2),
            tokio::net::TcpStream::connect((host, port))
        )
        .await,
        Ok(Ok(_))
    )
}

/// Public-IP lookup with per-endpoint fallback. `curl` is preferred because it
/// can bind to one interface (`--interface`) and to one proxy (`--proxy`),
/// which the direct and proxy rows need; the reqwest path only serves the
/// plain public row on systems without curl.
async fn lookup_ip(
    interface: Option<&str>,
    proxy: Option<&str>,
    family_flag: Option<&str>,
) -> (String, String) {
    if crate::platform::command_exists("curl") {
        for endpoint in IP_ENDPOINTS {
            let mut command = Command::new("curl");
            command.args([
                "-q",
                "--silent",
                "--show-error",
                "--fail",
                "--max-time",
                "5",
            ]);
            if let Some(family) = family_flag {
                command.arg(family);
            }
            if let Some(interface) = interface {
                command.arg("--interface").arg(interface);
            }
            if let Some(proxy) = proxy {
                command.arg("--proxy").arg(proxy);
            } else {
                command.args(["--noproxy", "*"]);
            }
            command
                .env_remove("ALL_PROXY")
                .env_remove("all_proxy")
                .env_remove("HTTP_PROXY")
                .env_remove("http_proxy")
                .env_remove("HTTPS_PROXY")
                .env_remove("https_proxy")
                .arg(endpoint)
                .kill_on_drop(true)
                .stdout(Stdio::piped())
                .stderr(Stdio::null());
            let Ok(Ok(output)) = timeout(Duration::from_secs(6), command.output()).await else {
                continue;
            };
            if !output.status.success() {
                continue;
            }
            let body = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if let Some(found) = parse_ip_body(&body) {
                return found;
            }
        }
        return (String::new(), String::new());
    }

    if interface.is_some() || proxy.is_some() {
        return (String::new(), String::new());
    }
    let Ok(client) = Client::builder()
        .timeout(Duration::from_secs(5))
        .no_proxy()
        .build()
    else {
        return (String::new(), String::new());
    };
    for endpoint in IP_ENDPOINTS {
        let Ok(response) = client.get(*endpoint).send().await else {
            continue;
        };
        if !response.status().is_success() {
            continue;
        }
        let Ok(body) = response.text().await else {
            continue;
        };
        if let Some(found) = parse_ip_body(body.trim()) {
            return found;
        }
    }
    (String::new(), String::new())
}

/// Accepts either a JSON payload from the reference services or a bare
/// address line (plain-text services). A body without a usable address is a
/// miss, which lets the caller try the next endpoint.
fn parse_ip_body(body: &str) -> Option<(String, String)> {
    if let Ok(info) = serde_json::from_str::<IpInfo>(body) {
        let ip = info.ip_address.or(info.ip).unwrap_or_default();
        if ip.parse::<IpAddr>().is_ok() {
            // v0.9.86: ipinfo.io answers `country` with the ISO CODE
            // ("IR"), not a name — showing "Tehran, IR" beside the
            // other services' "Tehran, Iran" was one more way the
            // egress rows looked scrambled, so a bare two-letter code is
            // dropped and the city alone carries the location.
            let country = info
                .country
                .filter(|name| !(name.len() == 2 && name.chars().all(|ch| ch.is_ascii_uppercase())))
                .unwrap_or_default();
            let location = [info.city.unwrap_or_default(), country]
                .into_iter()
                .filter(|value| !value.is_empty())
                .collect::<Vec<_>>()
                .join(", ");
            return Some((ip, location));
        }
        return None;
    }
    let candidate = body.lines().next().unwrap_or_default().trim();
    if candidate.parse::<IpAddr>().is_ok() {
        return Some((candidate.to_string(), String::new()));
    }
    None
}

/// v0.9.56: the SYSTEM proxy's (host, port) when the session variables or
/// the desktop environment (GNOME/KDE) configure one — `None` when the
/// desktop says "not detected". Shared with the traffic classifier so
/// Traffic Watch recognises the OS-LEVEL proxy too, not only the app's
/// own configured endpoint (a field report: "it can't accurately tell
/// whether the system uses a proxy" — apps into the system proxy used
/// to classify as plain local/direct rows).
/// v0.9.57: CACHED (10 s). The detector shells out to gsettings / reads
/// the KDE config, and Traffic Watch calls this every refresh — a
/// per-second subprocess storm was the cost of the v0.9.56 sharing.
pub async fn system_proxy_endpoint() -> Option<(String, u16)> {
    static CACHE: OnceLock<Mutex<Option<(Instant, Option<(String, u16)>)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(None));
    {
        let guard = cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((at, cached)) = guard.as_ref() {
            if at.elapsed() < Duration::from_secs(10) {
                return cached.clone();
            }
        }
    }
    let (_display, endpoint) = detect_system_proxy().await;
    let resolved = if endpoint.is_empty() {
        None
    } else {
        url::Url::parse(&endpoint).ok().and_then(|parsed| {
            let host = parsed.host_str()?.to_string();
            let port = parsed.port_or_known_default()?;
            if host.is_empty() {
                None
            } else {
                Some((host, port))
            }
        })
    };
    {
        let mut guard = cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        *guard = Some((Instant::now(), resolved.clone()));
    }
    resolved
}

/// Detects a system-wide proxy configuration and returns both the display
/// string and the raw endpoint (scheme normalised, credentials never shown in
/// the display value). Sources, in order: environment variables, the
/// GNOME/Cinnamon/MATE gsettings schema, and KDE Plasma's kioslaverc.
async fn detect_system_proxy() -> (String, String) {
    for key in [
        "HTTPS_PROXY",
        "https_proxy",
        "HTTP_PROXY",
        "http_proxy",
        "ALL_PROXY",
        "all_proxy",
    ] {
        if let Ok(value) = std::env::var(key) {
            if !value.trim().is_empty() {
                let endpoint = normalize_proxy_endpoint(&value);
                return (redact_proxy(&endpoint), endpoint);
            }
        }
    }
    if let Some(mode) =
        command_output("gsettings", &["get", "org.gnome.system.proxy", "mode"]).await
    {
        if mode.trim().trim_matches('"') == "manual" {
            let https_host = gsettings_string("org.gnome.system.proxy.https", "host").await;
            let https_port = gsettings_port("org.gnome.system.proxy.https", "port").await;
            let http_host = gsettings_string("org.gnome.system.proxy.http", "host").await;
            let http_port = gsettings_port("org.gnome.system.proxy.http", "port").await;
            let (host, port) = if !https_host.is_empty() {
                (https_host, https_port)
            } else {
                (http_host, http_port)
            };
            if !host.is_empty() {
                let endpoint = if port > 0 {
                    format!("http://{host}:{port}")
                } else {
                    format!("http://{host}")
                };
                let display = if port > 0 {
                    format!("Desktop proxy ({host}:{port})")
                } else {
                    format!("Desktop proxy ({host})")
                };
                return (display, endpoint);
            }
        }
    }
    if let Some(endpoint) = read_kde_proxy() {
        return (redact_proxy(&endpoint), endpoint);
    }
    ("Not detected".into(), String::new())
}

async fn gsettings_string(schema: &str, key: &str) -> String {
    command_output("gsettings", &["get", schema, key])
        .await
        .map(|value| {
            value
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_string()
        })
        .unwrap_or_default()
}

async fn gsettings_port(schema: &str, key: &str) -> u16 {
    command_output("gsettings", &["get", schema, key])
        .await
        .and_then(|value| value.trim().parse::<u16>().ok())
        .unwrap_or(0)
}

/// KDE Plasma keeps manual proxy settings in kioslaverc (`ProxyType 1`),
/// preferring the https entry and falling back to the http one.
fn read_kde_proxy() -> Option<String> {
    let home = dirs::home_dir()?;
    let raw = std::fs::read_to_string(home.join(".config").join("kioslaverc")).ok()?;
    let mut in_proxy_section = false;
    let mut manual = false;
    let mut https_proxy: Option<String> = None;
    let mut http_proxy: Option<String> = None;
    for line in raw.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_proxy_section = line == "[Proxy Settings]";
            continue;
        }
        if !in_proxy_section {
            continue;
        }
        if let Some(value) = line.strip_prefix("ProxyType=") {
            manual = value.trim() == "1";
        } else if let Some(value) = line.strip_prefix("httpsProxy=") {
            https_proxy = Some(value.trim().to_string());
        } else if let Some(value) = line.strip_prefix("httpProxy=") {
            http_proxy = Some(value.trim().to_string());
        }
    }
    if !manual {
        return None;
    }
    let chosen = https_proxy
        .or(http_proxy)
        .filter(|value| !value.is_empty())?;
    Some(normalize_proxy_endpoint(&chosen))
}

async fn interface_rates(interface: &str) -> (Option<f64>, Option<f64>) {
    if interface.is_empty() {
        return (None, None);
    }
    let root = format!("/sys/class/net/{interface}/statistics");
    let rx = tokio::fs::read_to_string(format!("{root}/rx_bytes"))
        .await
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok());
    let tx = tokio::fs::read_to_string(format!("{root}/tx_bytes"))
        .await
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok());
    let (Some(rx), Some(tx)) = (rx, tx) else {
        return (None, None);
    };

    static SAMPLES: OnceLock<Mutex<std::collections::HashMap<String, (Instant, u64, u64)>>> =
        OnceLock::new();
    let now = Instant::now();
    let samples = SAMPLES.get_or_init(|| Mutex::new(std::collections::HashMap::new()));
    let mut samples = samples
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let previous = samples.insert(interface.to_string(), (now, rx, tx));
    let Some((previous_at, previous_rx, previous_tx)) = previous else {
        return (None, None);
    };
    let elapsed = now.duration_since(previous_at).as_secs_f64();
    if elapsed <= 0.0 || rx < previous_rx || tx < previous_tx {
        return (None, None);
    }
    let download_mbps = Some((rx - previous_rx) as f64 * 8.0 / elapsed / 1_000_000.0);
    let upload_mbps = Some((tx - previous_tx) as f64 * 8.0 / elapsed / 1_000_000.0);
    (download_mbps, upload_mbps)
}
