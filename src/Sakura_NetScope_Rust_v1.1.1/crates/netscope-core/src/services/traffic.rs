//! Traffic Watch: process-to-destination route monitor.
//!
//! Uses the kernel socket table (`ss`) and per-destination route lookups
//! (`ip route get`). It does not capture packet payloads, inspect TLS, or
//! store traffic content. Route lookups are cached briefly and bounded.
//!
//! v0.9.23: connections into a LOCAL proxy are attributed to the CLIENT
//! application. The socket table shows both halves of every loopback
//! connection, so a browser socket into a local proxy used to appear
//! twice — once as the browser's connection and once as the proxy
//! engine's accepted socket, with the PROXY APP'S name on the duplicate.
//! The listener scan + leg pairing below names the row after the app
//! that takes the proxy, marks the serving engine, and drops the
//! engine's duplicate leg.
//!
//! v0.9.24: the attribution is GENERAL. A relay is any local listener
//! whose process also forwards onward — not just the known engine
//! names, not just 127.0.0.1: unknown proxy apps, SSH dynamic forwards
//! and engines bound to the LAN address are attributed the same way.
//! Client rows carry the FULL onward path in `via_hops` (chained local
//! proxies are followed, the local DNS resolver included), TUN rows
//! name the tunnel interface plus the TUN engine's exit, and the
//! engine's upstream socket lists every app the tunnel carries.
//!
//! v0.9.25: every PROXY row also names its provider side: `proxy_kind`
//! (SOCKS5 / SOCKS4 / HTTP / HTTP+SOCKS — configured scheme first, then
//! well-known inbound ports, else None = unknown, never a guess) and
//! `proxy_source` (a local app, the manually/system-configured endpoint,
//! or unknown). The CONSUMER app keeps the row; the provider is named
//! separately in the details.
//!
//! v0.9.26: the consumer-first display, structurally. The old relay
//! discovery needed an engine NAME or a currently-forwarding socket, so
//! an unknown VPN app that happened to be idle at sample time kept its
//! accepted legs — and the PROVIDER then flooded the table with the
//! clients' connections. The socket table's LISTEN rows name EVERY
//! local listener: a socket whose peer is one of the machine's own
//! addresses is an inter-app connection, it is shown ONCE from the
//! CLIENT side (`peer_app` = the listening app, so the UI draws
//! `brave → vpn`), and the listener's duplicate accepted leg is dropped
//! for ANY listener — proxy or plain service.
//!
//! v0.9.57: the TUN/PROXY classification is per-socket now. Field
//! report: "with the system in TUN every process read BYPASS; the
//! proxy view said DIRECT for apps that ride the VPN". Root cause: the
//! only per-destination signal was `ip route get` for the FIRST 64
//! unique peers — a fake-IP TUN gives every socket a UNIQUE synthetic
//! destination, so everything past the cap fell through with NO device
//! and the live-tunnel flag stamped BYPASS on it (DIRECT when the flag
//! was stale). Three signals now place EVERY row, cheapest first:
//!
//! 1. the socket's OWN local address (from `ip -o addr` topology): the
//!    kernel picks a socket's source from the route it selected at
//!    connect time, so a local address inside a TUN's prefixes IS a
//!    tunnel-routed socket — per-socket ground truth, zero commands;
//! 2. the destination's route lookup (`ip route get`, policy-routing
//!    aware), now needed only for the sockets (1) cannot place;
//! 3. the default-route device (`ip route get 1.1.1.1` / the v6 twin),
//!    as the last fallback so an unplaceable socket on a machine whose
//!    default path IS the tunnel reads TUN, not BYPASS.
//!
//! Fake-IP destinations (198.18.0.0/15 — sing-box / mihomo / Clash fake
//! IP DNS) are TUN rows by construction while a tunnel is in play, and
//! the row says so (`fake_ip`) instead of pretending the app chose the
//! address. And every local app that carries other apps' traffic — any
//! relay listener, any TUN fd holder, the OS system proxy's owner,
//! whatever its name — is summarised in the snapshot's PROVIDER graph
//! (kind, inbound, the apps riding it, its exits): "which app provides
//! what, and which apps are connected to it". None of this is
//! hardwired to one client — Throne, mihomo, sing-box or an
//! unknown-named VPN are all discovered by what they DO.
//!
//! v0.9.58: the follow-up field report: "proxy works, a bit buggy; TUN
//! still shows nothing — and a pile of weird processes flood the
//! table". Root cause: the RELAY TEST. "A listener whose process also
//! forwards onward" was implemented as "has ANY outbound socket" — so
//! every app that merely listens AND talks (the monitor itself with its
//! scan sockets, kdeconnectd with its phone link, every root daemon
//! under the unnamed `unknown` aggregate) read as a proxy PROVIDER, and
//! the UPSTREAM relabel then swallowed the very TUN rows v0.9.57's
//! per-socket work had begun to surface — plus a two-hundred-row
//! UPSTREAM flood under `unknown`. The verdict is evidence-based now
//! (some OTHER local app must actually be riding the listener, the
//! port conventions / system proxy / engine names / TUN fd holders
//! still qualify on their own), the `unknown` aggregate never takes
//! the UPSTREAM relabel, and IPv4-mapped IPv6 peers
//! (`[::ffff:10.x.x.x]`) normalise to plain IPv4 so the machine's own
//! addresses, the loopback range and the fake-IP range all match them.
//!
//! v0.9.59: the consolidation + the policy-routing blind spot. Two
//! v0.9.58 lines had diverged (one built on v0.9.57, one on v0.9.55 —
//! each missing the other's fixes); this tree is the merge. Beyond the
//! merge, three field-report symptoms are fixed at the root:
//! (a) `ss` WITHOUT `-a` hid the LISTEN rows, so the whole listener
//! pipeline ran on an empty table in production while the unit tests
//! injected LISTEN rows by hand — the flags live in ONE constant a
//! contract test asserts against; (b) a ROOT-run VPN client (TUN mode
//! needs root or CAP_NET_ADMIN) owns no name in the unprivileged
//! socket table, so its inbound port was never attributed — a bounded
//! /proc comm scan names candidate engines and an unnamed proxy
//! inbound takes the attributed engine's name (or the tunnel
//! interface's own: "brave → throne-tun"); (c) the "TUN still shows
//! nothing": Throne-style TUN routes through fwmark/ip-rule policy
//! tables that BOTH per-socket signals (the socket's source address
//! and the plain per-destination lookup) never consult — every row
//! answered the PHYSICAL device and read BYPASS while the dashboard
//! said "routing". `ip route show table all` now feeds the classifier:
//! a destination inside ANY table's tunnel route reads TUN, the LAN
//! keeps its physical route (no VPN routes the local network),
//! TIME-WAIT kernel bookkeeping rows are dropped, and the
//! lowest-metric default-route fallback covers a failed lookup.

use crate::model::{
    LocalPeerApp, ProxySourceKind, RouteClass, Settings, TrafficConnection, TrafficCounts,
    TrafficProvider, TrafficSnapshot, is_fake_ip_range, is_tunnel_interface,
};
use crate::services::environment::system_proxy_endpoint;
use chrono::Local;
use futures_util::{StreamExt, stream};
use std::{
    collections::{HashMap, HashSet},
    net::IpAddr,
    process::Stdio,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};
use tokio::{
    process::Command,
    time::{Duration as TokioDuration, timeout},
};

/// Known proxy/VPN engines whose own outbound sockets are the upstream leg.
const PROXY_ENGINE_MARKERS: &[&str] = &[
    "throne",
    "mihomo",
    "sing-box",
    "singbox",
    "xray",
    "v2ray",
    "clash",
    "nekoray",
    "hiddify",
    "nekobox",
    "naiveproxy",
    "shadowsocks",
    "ss-local",
    "ssr",
    "outline",
    "brook",
    "hysteria",
    "tuic",
    "wireproxy",
    "gost",
];

/// v0.9.59: the socket-table invocation, ONE constant the contract test
/// asserts against. `ss` WITHOUT `-a` hides the LISTEN rows — the whole
/// listener pipeline (relay discovery, PROXY attribution, the
/// duplicate-leg drop) ran on an empty table in production while the
/// unit tests injected LISTEN rows by hand and stayed green.
const SS_ARGUMENTS: &[&str] = &["-Hntupa"];

#[derive(Clone, Debug, PartialEq)]
struct ProxyEndpoint {
    host: String,
    port: String,
    /// v0.9.25: the configured URL's scheme (`socks5`, `http`, …) — the
    /// most reliable hint for the protocol a proxy endpoint speaks.
    scheme: String,
    addresses: HashSet<String>,
}

impl ProxyEndpoint {
    fn empty() -> Self {
        Self {
            host: String::new(),
            port: String::new(),
            scheme: String::new(),
            addresses: HashSet::new(),
        }
    }
    fn is_configured(&self) -> bool {
        !self.host.is_empty() && !self.port.is_empty()
    }
}

/// v0.9.23: is this process one of the known proxy/VPN engines?
pub fn is_proxy_engine(process: &str) -> bool {
    let lowered = process.to_ascii_lowercase();
    PROXY_ENGINE_MARKERS
        .iter()
        .any(|marker| lowered.contains(marker))
}

/// v0.9.57: ONE interface's address prefixes plus its tunnel verdict.
#[derive(Clone, Debug, PartialEq)]
struct InterfaceRoutes {
    name: String,
    is_tun: bool,
    /// (network, prefix length) for each GLOBAL-scope address the
    /// interface holds — link-local (fe80::/64) is skipped on purpose:
    /// no global destination is ever sourced from it, and it would
    /// swallow every IPv6 socket.
    prefixes: Vec<(IpAddr, u8)>,
}

/// v0.9.57: the machine's interface topology plus the effective
/// default-route devices. This is the input that makes route
/// classification PER-SOCKET: the kernel picks a socket's source
/// address from the route it selected at connect time, so the socket's
/// own local address names the interface its traffic actually left
/// through — including under fwmark policy routing that a plain
/// `ip route get` does not reproduce.
/// v0.9.59: one route from ANY routing table that rides a TUN device —
/// the policy-routing evidence. Engines with fwmark / ip-rule setups
/// (Throne QT, sing-box auto-route, mihomo's routing table) keep the
/// routes that actually steer traffic in a NON-MAIN table that
/// `ip route get` never consults.
#[derive(Clone, Debug, PartialEq)]
struct PolicyRoute {
    network: IpAddr,
    length: u8,
    device: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct InterfaceTopology {
    interfaces: Vec<InterfaceRoutes>,
    /// The kernel's route to a reference internet destination (v4/v6) —
    /// walks the policy-routing rules, so a rule-based TUN reports its
    /// tunnel device here even while the MAIN table still carries the
    /// physical default.
    default_v4: Option<String>,
    default_v6: Option<String>,
    /// v0.9.59: every TUN-riding route from EVERY routing table (both
    /// families) — the signal that outranks the per-socket evidence
    /// when a destination falls inside one of these prefixes.
    policy_routes: Vec<PolicyRoute>,
}

impl InterfaceTopology {
    fn has_tunnel(&self) -> bool {
        self.interfaces.iter().any(|interface| interface.is_tun)
    }

    /// The first tunnel interface — a machine running one VPN (the
    /// overwhelmingly common shape) names its tunnel precisely; with
    /// several, the first is named and the row still says TUN.
    fn primary_tunnel(&self) -> Option<String> {
        self.interfaces
            .iter()
            .find(|interface| interface.is_tun)
            .map(|interface| interface.name.clone())
    }

    /// The interface whose address prefixes CONTAIN this address — the
    /// longest matching prefix wins, so a TUN's /30 beats any wider
    /// claim on the same address. `None` when no interface owns it
    /// (loopback-unrelated addresses, 0.0.0.0 wildcard binds, …).
    fn device_for(&self, host: &str) -> Option<String> {
        let Ok(address) = host.parse::<IpAddr>() else {
            return None;
        };
        let mut best: Option<(u8, String)> = None;
        for interface in &self.interfaces {
            for (network, length) in &interface.prefixes {
                if prefix_contains(*network, *length, &address)
                    && best
                        .as_ref()
                        .is_none_or(|(best_length, _)| *length > *best_length)
                {
                    best = Some((*length, interface.name.clone()));
                }
            }
        }
        best.map(|(_, name)| name)
    }

    /// The default-route device for this PEER's family — the fallback
    /// for sockets whose own address could not be placed.
    fn default_device_for(&self, peer: Option<&str>) -> Option<String> {
        match peer {
            Some(peer) if peer.contains(':') => self.default_v6.clone(),
            _ => self.default_v4.clone(),
        }
    }

    /// v0.9.59: the tunnel device ANY table routes this address through —
    /// the LONGEST matching policy prefix wins (a /1 pair beats a
    /// fake-IP /15, a default beats both). `None` when no tunnel route
    /// in any table contains the address.
    fn policy_device_for(&self, address: &IpAddr) -> Option<String> {
        let mut best: Option<(u8, String)> = None;
        for route in &self.policy_routes {
            if prefix_contains(route.network, route.length, address)
                && best
                    .as_ref()
                    .is_none_or(|(best_length, _)| route.length > *best_length)
            {
                best = Some((route.length, route.device.clone()));
            }
        }
        best.map(|(_, device)| device)
    }

    /// v0.9.59: is this address inside a PHYSICAL (non-tunnel)
    /// interface's own prefix — the LAN? VPNs exclude the local network,
    /// so a LAN peer keeps its honest physical route even while a
    /// policy-routed full tunnel carries everything else.
    fn physical_prefix_contains(&self, address: &IpAddr) -> bool {
        self.interfaces
            .iter()
            .filter(|interface| !interface.is_tun)
            .any(|interface| {
                interface
                    .prefixes
                    .iter()
                    .any(|(network, length)| prefix_contains(*network, *length, address))
            })
    }
}

/// Is `address` inside `network / length`? (Same-family only.)
fn prefix_contains(network: IpAddr, length: u8, address: &IpAddr) -> bool {
    match (network, address) {
        (IpAddr::V4(net), IpAddr::V4(ip)) => {
            let (net, ip) = (u32::from(net), u32::from(*ip));
            // v0.9.59: length 0 is the whole address family — a route
            // table default parses to 0.0.0.0/0, and `u32::MAX << 32`
            // would overflow (the v6 arm already had this guard).
            if length == 0 {
                return true;
            }
            if length >= 32 {
                net == ip
            } else {
                let mask = u32::MAX << (32 - length);
                (net & mask) == (ip & mask)
            }
        }
        (IpAddr::V6(net), IpAddr::V6(ip)) => {
            let (net, ip) = (u128::from(net), u128::from(*ip));
            if length == 0 {
                return true;
            }
            if length >= 128 {
                return net == ip;
            }
            (net ^ ip) >> (128 - length) == 0
        }
        _ => false,
    }
}

/// v0.9.57: probe the interface topology — `ip -o addr` for the address
/// prefixes (tunnel-ness via the shared `is_tunnel_interface`, which
/// already covers arbitrary names and the sysfs `tun_flags` check) plus
/// one route probe per family for the default device. Cached 10 s: the
/// Traffic screen refreshes every second, and interfaces flip far more
/// rarely than that; a TUN appearing invalidates nothing because the
/// probe itself re-reads the table when the TTL lapses.
async fn interface_topology() -> InterfaceTopology {
    static CACHE: OnceLock<Mutex<Option<(Instant, InterfaceTopology)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(None));
    {
        let guard = cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((at, topology)) = guard.as_ref() {
            if at.elapsed() < Duration::from_secs(10) {
                return topology.clone();
            }
        }
    }
    let interfaces = probe_interface_routes().await;
    // v0.9.59: the route-show fallback for a failed per-destination
    // lookup (no route to the probe target, a MAIN table with no default
    // at all) — the LOWEST-metric default wins, so a full-tunnel VPN's
    // own default beats the LAN's beside it.
    let mut default_v4 = route_device_for_peer("1.1.1.1").await;
    if default_v4.is_none() {
        default_v4 = default_route_device("-4").await;
    }
    let mut default_v6 = route_device_for_peer("2001:4860:4860::8888").await;
    if default_v6.is_none() {
        default_v6 = default_route_device("-6").await;
    }
    // v0.9.59: every table's TUN-riding routes — the policy evidence that
    // the per-destination lookup (MAIN table only, no fwmark) can never
    // see.
    let policy_v4 = command_lines("ip", &["-4", "route", "show", "table", "all"]).await;
    let policy_v6 = command_lines("ip", &["-6", "route", "show", "table", "all"]).await;
    let policy_routes = parse_policy_routes(policy_v4.into_iter(), false)
        .into_iter()
        .chain(parse_policy_routes(policy_v6.into_iter(), true))
        .collect();
    let topology = InterfaceTopology {
        interfaces,
        default_v4,
        default_v6,
        policy_routes,
    };
    {
        let mut guard = cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        *guard = Some((Instant::now(), topology.clone()));
    }
    topology
}

/// Parse `ip -o -4/-6 addr show` output into one [`InterfaceRoutes`] per
/// interface (first appearance order kept, addresses of both families
/// merged). One line per address, shape:
/// `2: wlan0    inet 192.168.1.5/24 brd 192.168.1.255 scope global …`.
fn parse_interface_routes(lines: impl Iterator<Item = String>) -> Vec<InterfaceRoutes> {
    let mut order: Vec<String> = Vec::new();
    let mut prefixes: HashMap<String, Vec<(IpAddr, u8)>> = HashMap::new();
    for line in lines {
        let parts: Vec<&str> = line.split_whitespace().collect();
        // ["2:", "wlan0", "inet", "192.168.1.5/24", …, "scope", "global", …]
        if parts.len() < 4 || !parts[0].ends_with(':') {
            continue;
        }
        let name = parts[1];
        let family = parts[2];
        if family != "inet" && family != "inet6" {
            continue;
        }
        let Some((raw_address, raw_length)) = parts[3].split_once('/') else {
            continue;
        };
        let Ok(address) = raw_address.parse::<IpAddr>() else {
            continue;
        };
        let Ok(length) = raw_length.parse::<u8>() else {
            continue;
        };
        // Link-local scopes never source a global destination — skip them
        // (a fe80::/64 rides every interface and would swallow IPv6 rows).
        let global_scope = parts
            .windows(2)
            .any(|pair| pair[0] == "scope" && pair[1] != "link");
        if !global_scope {
            continue;
        }
        let name = name.to_string();
        if !order.contains(&name) {
            order.push(name.clone());
        }
        prefixes.entry(name).or_default().push((address, length));
    }
    order
        .into_iter()
        .map(|name| {
            let is_tun = is_tunnel_interface(&name);
            InterfaceRoutes {
                is_tun,
                prefixes: prefixes.remove(&name).unwrap_or_default(),
                name,
            }
        })
        .collect()
}

async fn probe_interface_routes() -> Vec<InterfaceRoutes> {
    let v4 = command_lines("ip", &["-o", "-4", "addr", "show"]).await;
    let v6 = command_lines("ip", &["-o", "-6", "addr", "show"]).await;
    parse_interface_routes(v4.into_iter().chain(v6))
}

/// v0.9.59: parse one family's `route show table all` dump into the
/// TUN-riding routes ONLY — the policy-routing evidence. Physical-device
/// routes are skipped on purpose: the per-socket signals already cover
/// them, and the MAIN table's default must not drown the policy signal.
/// Line shapes (both families):
/// `default dev throne-tun scope link table 1000`,
/// `0.0.0.0/1 dev throne-tun scope link table 1000`,
/// `198.18.0.0/15 dev sing-box table 3000`,
/// `local 127.0.0.1 dev lo table local` (skipped — lo is no tunnel).
fn parse_policy_routes(lines: impl Iterator<Item = String>, ipv6: bool) -> Vec<PolicyRoute> {
    let default_network = if ipv6 {
        IpAddr::from([0u16; 8])
    } else {
        IpAddr::from([0u8; 4])
    };
    let mut routes = Vec::new();
    for line in lines {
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
        let (network, length) = match tokens.first().copied() {
            Some("default") => (default_network, 0u8),
            Some(destination) => match destination.split_once('/') {
                Some((raw_address, raw_length)) => {
                    let (Ok(address), Ok(length)) = (
                        raw_address.parse::<IpAddr>(),
                        raw_length.parse::<u8>(),
                    ) else {
                        continue;
                    };
                    (address, length)
                }
                None => {
                    let Ok(address) = destination.parse::<IpAddr>() else {
                        continue;
                    };
                    let host_length = if address.is_ipv4() { 32 } else { 128 };
                    (address, host_length)
                }
            },
            None => continue,
        };
        routes.push(PolicyRoute {
            network,
            length,
            device: device.to_string(),
        });
    }
    routes
}

/// One bounded command's stdout as trimmed, non-empty lines.
async fn command_lines(program: &str, args: &[&str]) -> Vec<String> {
    let mut command = Command::new(program);
    command
        .args(args)
        .kill_on_drop(true)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let Ok(Ok(output)) = timeout(Duration::from_secs(2), command.output()).await else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| line.trim_end().to_string())
        .filter(|line| !line.is_empty())
        .collect()
}

/// v0.9.23: loopback peer check shared by the classifier and the
/// proxy-leg attribution. v0.9.24: any address of the loopback range
/// (127.0.0.0/8, ::1), not just the two canonical literals.
fn is_loopback_ip(peer: &str) -> bool {
    peer.parse::<IpAddr>()
        .is_ok_and(|address| address.is_loopback())
}

/// v0.9.25: the protocol a proxy URL scheme names — `socks5://` →
/// SOCKS5, `http://` → HTTP. Used for the configured endpoint; a
/// discovered listener without settings falls back to port conventions.
fn scheme_proxy_kind(scheme: &str) -> Option<&'static str> {
    match scheme {
        "socks5" | "socks5h" => Some("SOCKS5"),
        "socks4" | "socks4a" => Some("SOCKS4"),
        "http" | "https" => Some("HTTP"),
        _ => None,
    }
}

/// v0.9.25: well-known proxy inbound ports → the protocol they
/// conventionally speak. Deliberately conservative — only ports with an
/// established convention are named; anything else stays None and the
/// UI shows Unknown instead of a guess (a wrong SOCKS5 label on an HTTP
/// inbound would be worse than Unknown).
fn listener_proxy_kind(port: &str) -> Option<&'static str> {
    match port {
        // Classic and v2rayN SOCKS inbounds.
        "1080" | "1081" | "1085" | "1086" | "1087" | "10808" | "20170" => Some("SOCKS5"),
        // Conventional HTTP proxy inbounds (10809 is v2rayN's http port).
        "8080" | "8118" | "3128" | "10809" | "2081" => Some("HTTP"),
        // Clash/mihomo and Throne mixed inbounds — they accept both.
        "7890" | "7891" | "7897" | "2080" => Some("HTTP+SOCKS"),
        _ => None,
    }
}

/// v0.9.25: the best guess for the protocol ONE proxy endpoint speaks —
/// the configured scheme when this endpoint IS the configured one, else
/// the port convention. `None` = unknown, never a fabricated guess.
fn proxy_kind_for(port: &str, proxy: &ProxyEndpoint) -> Option<String> {
    if proxy.is_configured() && port == proxy.port {
        if let Some(kind) = scheme_proxy_kind(&proxy.scheme) {
            return Some(kind.to_string());
        }
    }
    listener_proxy_kind(port).map(str::to_string)
}

/// v0.9.24: every address bound on THIS machine, learned from the socket
/// table's own LOCAL column (a foreign address can never appear there)
/// plus the loopback peers. A socket whose peer is one of these never
/// left the machine — it is served by a local app, whatever address the
/// client dialed (127.x, ::1 or the machine's LAN address).
fn local_address_set(rows: &[TrafficConnection]) -> HashSet<String> {
    let mut locals = HashSet::new();
    for row in rows {
        if let Some(ip) = remote_ip(&row.local) {
            locals.insert(ip);
        }
        if let Some(ip) = remote_ip(&row.remote) {
            if is_loopback_ip(&ip) {
                locals.insert(ip);
            }
        }
    }
    locals
}

/// v0.9.24: loopback OR one of the machine's own addresses from
/// [`local_address_set`].
fn is_local_address(peer: &str, locals: &HashSet<String>) -> bool {
    is_loopback_ip(peer) || locals.contains(peer)
}

/// The port half of an ss endpoint (`127.0.0.1:7890` → `7890`);
/// `peer_port` does the same for the remote side.
fn endpoint_port(endpoint: &str) -> String {
    peer_port(endpoint)
}

/// v0.9.26: ONE listener entry from the socket table's own LISTEN /
/// UDP-bind rows: the app that owns the port (for `peer_app` and the
/// duplicate-leg drop — EVERY listener, proxy or not) plus whether it
/// is a RELAY (the PROXY route, the provider name, the onward path).
#[derive(Clone, Debug, PartialEq)]
struct LocalListener {
    process: String,
    pid: String,
    relay: bool,
    /// v0.9.59: the LISTEN row carried no process info (`ss -p` names
    /// only same-user sockets) — a root-run engine's inbound, whose
    /// owner came from the /proc comm scan's attribution, not from the
    /// socket table.
    privileged: bool,
    /// v0.9.57: the listener's own endpoint (`127.0.0.1:2080`) from its
    /// LISTEN row — the INBOUND the provider graph names next to the
    /// owning app ("what proxy / IP did this app hand out?").
    endpoint: String,
}

/// v0.9.23 → v0.9.26: every local LISTEN port from the socket table,
/// with the owning app and the relay verdict. A connection into one of
/// these ports is an inter-app connection — the UI shows it from the
/// CLIENT side with this app as the target, whatever the app is.
///
/// The relay test (v0.9.24's generalization, v0.9.26's widening): the
/// process forwards onward, OR is a known proxy/VPN engine, OR holds
/// `/dev/net/tun` (a TUN-mode engine), OR listens on a well-known proxy
/// inbound port (1080 / 2080 / 7890 / …). The last two matter for the
/// field report: an UNKNOWN-named VPN app that is idle at sample time
/// (no upstream socket to observe) still provides a proxy and is
/// attributed to its clients — the engine-name list alone missed it.
/// v0.9.56: the system proxy's inbound PORT as a string slice — the
/// relay test compares ports as strings (the socket table gives
/// strings); `None` when the desktop configured no system proxy.
fn system_proxy_port(system: &ProxyEndpoint) -> Option<&str> {
    if system.is_configured() {
        Some(system.port.as_str())
    } else {
        None
    }
}

fn local_listeners(
    rows: &[TrafficConnection],
    tun_engines: &HashSet<String>,
    system_proxy_port: Option<&str>,
    // v0.9.59: the /proc comm candidates for ROOT-run engines (name →
    // pid) and the machine's active tunnel interfaces — the attribution
    // bridge for proxy inbounds whose LISTEN row carries no process info.
    engine_hints: &HashMap<String, String>,
    tunnel_interfaces: &[String],
) -> HashMap<String, LocalListener> {
    let locals = local_address_set(rows);
    // pass 1 — the listening ports per process (TCP LISTEN rows and UDP
    // binds, whose peer column is `*:*`), keeping a PID for each and
    // the LISTEN row's own endpoint (v0.9.57 — the provider's inbound).
    let mut listening: HashMap<&str, (HashSet<String>, String)> = HashMap::new();
    let mut endpoints: HashMap<String, String> = HashMap::new();
    for row in rows {
        let is_udp_bind = row.protocol == "UDP" && row.remote.starts_with('*');
        if row.state != "LISTEN" && !is_udp_bind {
            continue;
        }
        let port = endpoint_port(&row.local);
        if !port.is_empty() && port != "*" {
            let entry = listening.entry(row.process.as_str()).or_default();
            entry.0.insert(port.clone());
            if entry.1.is_empty() || entry.1 == "N/A" {
                entry.1 = row.pid.clone();
            }
            endpoints.entry(port).or_insert_with(|| row.local.clone());
        }
    }
    // v0.9.59: the provider-side identity a privileged (unnamed) proxy
    // inbound can be attributed to — `ss -p` names only same-user
    // sockets, so a VPN client run as ROOT (TUN mode needs root or a
    // CAP_NET_ADMIN helper) appears as process "unknown" and its
    // inbound port was never attributed: the field report's "the proxy
    // does nothing" with a root-run engine serving the machine.
    let privileged_identity = privileged_listener_identity(engine_hints, tunnel_interfaces);
    // pass 2 — the relay verdict per process, then one map entry per
    // port (the first owner wins a contested port).
    //
    // v0.9.58: the verdict is EVIDENCE-based. The old `forwards` test —
    // "the process has ANY outbound socket" — branded every app that
    // listens AND talks (kdeconnectd with its LAN peer, the monitor's
    // own scan sockets, every root daemon under the unnamed `unknown`
    // aggregate) a proxy RELAY, and the upstream relabel then swallowed
    // the very TUN rows those apps were riding. A relay needs a NAMED
    // signal (a well-known proxy inbound port, the OS system proxy's
    // own port, a known engine name, a /dev/net/tun holder) or
    // BEHAVIOUR: some OTHER local app currently connects INTO one of
    // the listening ports WHILE the process forwards onward to
    // non-local peers — a plain listener with outbound traffic is a
    // client, not a provider. The DNS family (53 / 5353 / 5355) is
    // exempt from the behavioural path: every machine's resolver takes
    // local queries and forwards them, and that must not read as a
    // proxy provider (apps' resolver rows stay LOCAL service rows).
    let mut listeners = HashMap::new();
    for (process, (ports, pid)) in &listening {
        // v0.9.59: "unknown" is not ONE process — every unnamed socket the
        // unprivileged table carries (root daemons AND the root-run
        // engine together) shares that name, so name collisions there
        // used to mint relays out of thin air; the behavioural path stays
        // closed for the unnameable while the port conventions, the
        // system proxy port, the engine names and the TUN fd holders
        // still qualify on their own.
        let unknowable = *process == "unknown" || *pid == "N/A";
        let used_internally = ports.iter().any(|port| {
            rows.iter().any(|row| {
                row.process != *process
                    && row.state != "LISTEN"
                    && !row.remote.starts_with('*')
                    && peer_port(&row.remote) == *port
                    && remote_ip(&row.remote)
                        .is_some_and(|peer| is_local_address(&peer, &locals))
            })
        });
        let forwards_onward = !unknowable
            && rows.iter().any(|row| {
                row.process.as_str() == *process
                    && row.state != "LISTEN"
                    && !row.remote.starts_with('*')
                    && remote_ip(&row.remote).is_some_and(|peer| !is_local_address(&peer, &locals))
            });
        let dns_family = ports
            .iter()
            .any(|port| matches!(port.as_str(), "53" | "5353" | "5355"));
        let relay = ports.iter().any(|port| listener_proxy_kind(port).is_some())
            || system_proxy_port.is_some_and(|port| ports.contains(port))
            || is_proxy_engine(process)
            || tun_engines.contains(*process)
            || (used_internally && forwards_onward && !dns_family);
        for port in ports {
            // v0.9.59: a privileged proxy inbound (no process info on the
            // LISTEN row, a well-known proxy port) takes the attributed
            // engine's name — or the tunnel interface's own, when no
            // process can be named ("brave → throne-tun", honest).
            let (owner, owner_pid) =
                if unknowable && listener_proxy_kind(port).is_some() {
                    match &privileged_identity {
                        Some((name, attributed_pid)) => (name.clone(), attributed_pid.clone()),
                        None => ((*process).to_string(), (*pid).clone()),
                    }
                } else {
                    ((*process).to_string(), (*pid).clone())
                };
            listeners
                .entry(port.clone())
                .or_insert_with(|| LocalListener {
                    process: owner,
                    pid: owner_pid,
                    relay,
                    privileged: unknowable,
                    endpoint: endpoints.get(port).cloned().unwrap_or_default(),
                });
        }
    }
    listeners
}

/// v0.9.24: the apps holding `/dev/net/tun` open — the TUN-mode VPN
/// engines. The socket table already names their PIDs, so one bounded
/// `/proc` scan of just those processes' file descriptors finds the
/// tunnel owners without guessing from interface names. Runs only while
/// a tunnel interface is in play.
fn tun_owner_processes(rows: &[TrafficConnection]) -> HashSet<String> {
    let mut owners = HashSet::new();
    let mut seen_pids: HashSet<&str> = HashSet::new();
    for row in rows {
        if !seen_pids.insert(row.pid.as_str()) {
            continue;
        }
        let Ok(pid) = row.pid.parse::<u32>() else {
            continue;
        };
        let Ok(entries) = std::fs::read_dir(format!("/proc/{pid}/fd")) else {
            continue;
        };
        for entry in entries.flatten() {
            if entry
                .path()
                .read_link()
                .is_ok_and(|target| target == std::path::Path::new("/dev/net/tun"))
            {
                owners.insert(row.process.clone());
                break;
            }
        }
    }
    owners
}

/// v0.9.59: the machine's ACTIVE tunnel interfaces, straight from
/// /proc/net/dev plus sysfs operstate — independent of every route
/// lookup (the same rule the environment probe uses). `throne-tun`
/// rides in here the moment it moves bytes, whatever the per-host
/// lookups answer.
fn active_tunnel_interfaces() -> Vec<String> {
    let Ok(raw) = std::fs::read_to_string("/proc/net/dev") else {
        return Vec::new();
    };
    let mut tunnels = Vec::new();
    for line in raw.lines().skip(2) {
        let Some((name, rest)) = line.split_once(':') else {
            continue;
        };
        let name = name.trim();
        if name.is_empty() || name == "lo" || !is_tunnel_interface(name) {
            continue;
        }
        // "unknown" operstate + moved bytes is how most userspace VPN
        // tunnels present themselves (same rule as the environment probe).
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
            tunnels.push(name.to_string());
        }
    }
    tunnels
}

/// v0.9.59: candidate VPN engines running under ANOTHER user (root) —
/// `ss -p` names only same-user sockets, so a root-run VPN client's
/// rows carry no process info at all. `/proc/<pid>/comm` is readable
/// for every process regardless of owner, so one bounded scan names the
/// candidates: any process whose name matches the engine markers, or
/// whose name rides inside an active TUN interface's own name
/// (throne-tun → a process containing "throne"). Returns name → pid.
fn privileged_engine_hints(tunnel_interfaces: &[String]) -> HashMap<String, String> {
    // Non-tunnel tokens of the interface names — "throne" out of
    // "throne-tun" (the tun token itself says nothing about the owner).
    let name_tokens: Vec<String> = tunnel_interfaces
        .iter()
        .flat_map(|interface| {
            interface
                .to_ascii_lowercase()
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|token| token.len() >= 3 && !is_tunnel_interface(token))
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect();
    let mut hints: HashMap<String, String> = HashMap::new();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return hints;
    };
    let mut scanned = 0usize;
    for entry in entries.flatten() {
        if scanned >= 4096 {
            break;
        }
        scanned += 1;
        let Some(pid) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if !pid.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Ok(comm) = std::fs::read_to_string(format!("/proc/{pid}/comm")) else {
            continue;
        };
        let comm = comm.trim().to_ascii_lowercase();
        if comm.is_empty() {
            continue;
        }
        let engine = is_proxy_engine(&comm)
            || name_tokens
                .iter()
                .any(|token| comm.contains(token.as_str()));
        if engine && !hints.contains_key(&comm) {
            hints.insert(comm, pid);
        }
        if hints.len() >= 8 {
            break;
        }
    }
    hints
}

/// v0.9.59: the provider-side identity for a privileged listener — the
/// process `ss` cannot name. Preference order: an engine candidate whose
/// name rides inside a tunnel interface's name (throne-tun + "throneqt"),
/// the single candidate when only one runs, the tunnel interface itself
/// (honest — the UI draws `brave → throne-tun`), and `None` when nothing
/// can be said without inventing a name.
fn privileged_listener_identity(
    engine_hints: &HashMap<String, String>,
    tunnel_interfaces: &[String],
) -> Option<(String, String)> {
    for interface in tunnel_interfaces {
        let tokens: Vec<String> = interface
            .to_ascii_lowercase()
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|token| token.len() >= 3 && !is_tunnel_interface(token))
            .map(str::to_string)
            .collect();
        for (name, pid) in engine_hints {
            let lowered = name.to_ascii_lowercase();
            if tokens.iter().any(|token| lowered.contains(token.as_str())) {
                return Some((name.clone(), pid.clone()));
            }
        }
    }
    if engine_hints.len() == 1 {
        return engine_hints
            .iter()
            .next()
            .map(|(name, pid)| (name.clone(), pid.clone()));
    }
    tunnel_interfaces
        .first()
        .map(|interface| (interface.clone(), String::new()))
}

/// v0.9.24: the onward path of one relay engine — where its outbound
/// sockets lead: the next local relay's name (chains are followed, with
/// a cycle guard), the app name of a non-relay local service, or the
/// remote endpoint. Accepted legs of its own listener are skipped; the
/// hop list is deduplicated and bounded so a chatty engine cannot flood
/// the details dialog.
fn upstream_hops(
    engine: &str,
    rows: &[TrafficConnection],
    listeners: &HashMap<String, LocalListener>,
    locals: &HashSet<String>,
    seen: &mut Vec<String>,
) -> Vec<String> {
    if seen.iter().any(|name| name.as_str() == engine) || seen.len() >= 4 {
        return Vec::new();
    }
    seen.push(engine.to_string());
    let mut hops: Vec<String> = Vec::new();
    for row in rows
        .iter()
        .filter(|row| row.process == engine && row.state != "LISTEN" && !row.remote.starts_with('*'))
    {
        let Some(peer) = remote_ip(&row.remote) else {
            continue;
        };
        // Skip the accepted legs of the engine's own listener — a TCP
        // socket from the listening port is always an accepted leg (also
        // from a LAN client), and so is any local peer. A UDP send from
        // the bound port to a FOREIGN peer, though, is a legitimate
        // upstream exit (resolvers do that) and must survive.
        if listeners
            .get(&endpoint_port(&row.local))
            .is_some_and(|listener| listener.process == engine)
            && (row.protocol == "TCP" || is_local_address(&peer, locals))
        {
            continue;
        }
        if is_local_address(&peer, locals) {
            // Into another local app → a relay continues the chain; any
            // other local service is named as the app it is.
            if let Some(next) = listeners.get(&peer_port(&row.remote)) {
                if next.process != engine {
                    if next.relay {
                        if !hops.contains(&next.process) {
                            hops.push(next.process.clone());
                            for hop in upstream_hops(&next.process, rows, listeners, locals, seen) {
                                if !hops.contains(&hop) {
                                    hops.push(hop);
                                }
                            }
                        }
                    } else if !hops.contains(&next.process) {
                        hops.push(next.process.clone());
                    }
                }
            } else if !hops.contains(&row.remote) {
                hops.push(row.remote.clone());
            }
        } else if !hops.contains(&row.remote) {
            hops.push(row.remote.clone());
        }
    }
    hops.truncate(4);
    hops
}

/// Collect a bounded socket snapshot, then resolve destination routes in
/// a small asynchronous worker set. No route command runs in the UI
/// render path.
///
/// v0.9.57: per-socket classification. The interface topology is probed
/// ONCE (cached 10 s) and most rows place themselves through their OWN
/// local address (the kernel's source choice names the interface that
/// socket actually left through); only the rows it cannot place get a
/// destination route lookup — so the old first-64-peers cap can no longer
/// stamp BYPASS/DIRECT on the rest. At most 96 lookups run per refresh
/// and the rest keep the default-route device's verdict.
pub async fn collect_traffic(settings: &Settings, tunnel_active: bool) -> TrafficSnapshot {
    let mut command = Command::new("ss");
    command
        .args(SS_ARGUMENTS)
        .kill_on_drop(true)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let output = match timeout(Duration::from_secs(4), command.output()).await {
        Ok(Ok(output)) if output.status.success() => output,
        Ok(Ok(_)) => {
            return TrafficSnapshot {
                error: Some("ss did not return a connection table".into()),
                ..Default::default()
            };
        }
        Ok(Err(error)) => {
            return TrafficSnapshot {
                error: Some(format!("Traffic Watch requires iproute2 (ss): {error}")),
                ..Default::default()
            };
        }
        Err(_) => {
            return TrafficSnapshot {
                error: Some("Timed out while reading the socket table".into()),
                ..Default::default()
            };
        }
    };

    let raw = String::from_utf8_lossy(&output.stdout);
    let proxy = resolve_proxy_endpoint(settings).await;
    // v0.9.56: the OS-LEVEL system proxy (session variables or the
    // GNOME/KDE desktop configuration) joins the classification: the
    // desktop TOLD apps to use that endpoint, so rows into it are
    // PROXY rows whatever the local engine's name or port conventions
    // are (a field report: "it can't accurately tell whether the system
    // uses a proxy" — apps into the system proxy used to fall through
    // as plain local rows).
    let system_proxy = match system_proxy_endpoint().await {
        Some((host, port)) => endpoint_from_host_port(&host, &port.to_string()).await,
        None => ProxyEndpoint::empty(),
    };
    // v0.9.57: the interface topology — the per-socket evidence the
    // classification runs on (every socket's own local address), plus
    // the policy-routing-aware default devices as the last fallback.
    let topology = interface_topology().await;
    // v0.9.23: discover local proxy listeners from the LISTEN rows BEFORE
    // the established-only filter drops them. v0.9.26: the cap rose from
    // 200 to 500 lines — on a busy desktop the LISTEN rows can sit past
    // the 200th line, and a missed LISTEN row used to resurrect the
    // provider's duplicate legs.
    let parsed: Vec<TrafficConnection> = raw
        .lines()
        .take(500)
        .filter_map(|line| parse_ss_line(line))
        // parse_ss_line upper-cases the protocol column (TCP/UDP); compare in
        // the same case or every row used to be dropped and the page stayed empty.
        .filter(|row| row.protocol == "TCP" || row.protocol == "UDP")
        .collect();
    let mut connections: Vec<TrafficConnection> = parsed
        .iter()
        .filter(|row| {
            row.state != "LISTEN"
                && !row.remote.starts_with('*')
                // v0.9.59: TIME-WAIT rows are kernel-owned bookkeeping —
                // no process info can ever name them (the field report's
                // "a pile of weird processes") and they only restate a
                // connection the table already showed from its owner's
                // side.
                && row.state != "TIME-WAIT"
        })
        .cloned()
        .collect();

    // v0.9.57: destination route lookups now serve ONLY the sockets whose
    // own local address did not place them on an interface (wildcard UDP
    // binds, missing local addresses). The old collector resolved the
    // FIRST 64 unique peers and left every other row with NO device — a
    // fake-IP TUN gives every socket a UNIQUE synthetic destination, so
    // everything past the cap fell through and the live-tunnel flag
    // stamped BYPASS on it: the field report's "every process reads
    // bypass". The cap stays as a hard bound; the demand is now a
    // fraction of it. v0.9.58: the cap counts UNIQUE peers — the old
    // take-before-dedupe let a hundred rows to one busy peer eat the
    // whole budget while distinct peers waited behind them.
    let mut unique_hosts: HashSet<String> = connections
        .iter()
        .filter(|row| {
            remote_ip(&row.local)
                .and_then(|host| topology.device_for(&host))
                .is_none()
        })
        .filter_map(|row| remote_ip(&row.remote))
        .collect();
    if unique_hosts.len() > 96 {
        unique_hosts = unique_hosts.into_iter().take(96).collect();
    }

    let route_rows = stream::iter(unique_hosts.into_iter().map(|host| async move {
        let route = route_device_for_peer(&host).await;
        (host, route)
    }))
    .buffer_unordered(8)
    .collect::<Vec<_>>()
    .await;
    let routes: HashMap<String, Option<String>> = route_rows.into_iter().collect();

    // v0.9.24: while a tunnel interface is in play, one bounded /proc scan
    // names the TUN-mode engines (the apps holding /dev/net/tun), so TUN
    // rows can carry their exit path. Without a tunnel nothing is scanned.
    // v0.9.26: this now runs BEFORE the listener discovery — a TUN-mode
    // engine with a local inbound port is a relay even while idle.
    // v0.9.57: the TOPOLOGY is a signal too — a tun interface that exists
    // (sysfs tun_flags / arbitrary name) means the engines are scanned
    // even when no route lookup happened to cross it.
    let tunnel_in_play = tunnel_active
        || topology.has_tunnel()
        || !topology.policy_routes.is_empty()
        || routes
            .values()
            .any(|device| device.as_deref().is_some_and(is_tunnel_interface));
    // v0.9.59: the ACTIVE tunnel interfaces (up + moving bytes, from
    // /proc/net/dev + sysfs operstate — the same signal the environment
    // probe uses), and the bounded /proc comm scan that names the ROOT-run
    // engines `ss -p` cannot see (same-user sockets only).
    let active_tunnels = active_tunnel_interfaces();
    let engine_hints = if tunnel_in_play || !active_tunnels.is_empty() {
        privileged_engine_hints(&active_tunnels)
    } else {
        HashMap::new()
    };
    let mut tun_engines = if tunnel_in_play || !active_tunnels.is_empty() {
        tun_owner_processes(&parsed)
    } else {
        HashSet::new()
    };
    // A root-run engine never owns a row in the socket table's process
    // column (its sockets carry no process info at all), so the /proc
    // comm scan is the only place its name can come from — the provider
    // graph names who holds the tunnel.
    for engine in engine_hints.keys() {
        tun_engines.insert(engine.clone());
    }
    // v0.9.26: EVERY local listener (proxy or plain service) — the
    // inter-app connections are shown from the client side with the
    // listener as the target, and the listener's accepted legs are
    // dropped for all of them.
    let listeners = local_listeners(
        &parsed,
        &tun_engines,
        system_proxy_port(&system_proxy),
        &engine_hints,
        &active_tunnels,
    );

    let attribution = classify_and_attribute(
        &mut connections,
        &listeners,
        &proxy,
        &system_proxy,
        &routes,
        tunnel_active,
        &tun_engines,
        &topology,
    );
    let counts = count_routes(&attribution.rows);

    TrafficSnapshot {
        connections: attribution.rows,
        providers: attribution.providers,
        counts,
        sampled_at: Some(Local::now()),
        rx_bytes_per_sec: 0,
        tx_bytes_per_sec: 0,
        error: None,
    }
}

/// v0.9.57: what [`classify_and_attribute`] hands back — the classified
/// rows AND the provider graph built from the same pass.
struct Attribution {
    rows: Vec<TrafficConnection>,
    providers: Vec<TrafficProvider>,
}

/// v0.9.23 → v0.9.57: the classification + attribution pipeline (pure —
/// no ss, no route commands — so the field-report behaviour is
/// unit-testable).
///
/// 1. every row gets its route class from PER-SOCKET evidence: the
///    socket's own local address first (the kernel's source choice
///    names the interface the socket actually left through — a local
///    address inside a TUN's prefixes IS a tunnel-routed socket), the
///    destination's route lookup second, the default-route device last;
///    a fake-IP destination (198.18.0.0/15) is a TUN row by construction
///    while a tunnel is in play;
/// 2. a socket into ANY local listener — loopback, the machine's LAN
///    address, whatever the listening app is — names the LISTENING app
///    in `peer_app` (the UI draws `consumer → target`), and when that
///    listener is a RELAY the row becomes a PROXY row carrying the
///    serving engine (`proxy_owner`) and the full onward path
///    (`via_hops`); the listener's duplicate accepted leg is dropped
///    for EVERY listener, so the table never shows the provider's name
///    on a connection that belongs to the consumer;
/// 3. each relay's UPSTREAM sockets learn the client list
///    (`proxy_clients`, chained relays propagate their riders) for their
///    details dialog, and TUN rows carry the tunnel interface plus the
///    TUN engine's exit;
/// 4. v0.9.57: the PROVIDER graph — one entry per local app that
///    carries other apps' traffic (relay listeners and TUN engines,
///    whatever their names) with its inbound, riders and exits.
fn classify_and_attribute(
    rows: &mut Vec<TrafficConnection>,
    listeners: &HashMap<String, LocalListener>,
    proxy: &ProxyEndpoint,
    // v0.9.56: the OS-level system proxy endpoint (empty when the
    // desktop has none) — rows into it classify as PROXY.
    system: &ProxyEndpoint,
    routes: &HashMap<String, Option<String>>,
    tunnel_active: bool,
    tun_engines: &HashSet<String>,
    // v0.9.57: the interface topology — per-socket local-address
    // evidence plus the default-route devices.
    topology: &InterfaceTopology,
) -> Attribution {
    // v0.9.24: the machine's own addresses — a peer on any of them is a
    // local service, not the internet.
    let locals = local_address_set(rows);
    let relay_owners: HashSet<&str> = listeners
        .values()
        .filter(|listener| listener.relay)
        .map(|listener| listener.process.as_str())
        .collect();
    // v0.9.57: is a tunnel in play by ANY signal — the caller's flag, the
    // probed topology, a route that crossed a tunnel device? Fake-IP
    // destinations only read as TUN while this holds. v0.9.59: a TUN
    // route in ANY table counts too (policy-routed tunnels).
    let tunnel_present = tunnel_active
        || topology.has_tunnel()
        || !topology.policy_routes.is_empty()
        || !tun_engines.is_empty()
        || routes
            .values()
            .any(|device| device.as_deref().is_some_and(is_tunnel_interface));
    for connection in rows.iter_mut() {
        let peer_ip = remote_ip(&connection.remote);
        let local_host = remote_ip(&connection.local);
        // v0.9.57: the DEVICE for THIS row — per-socket evidence first
        // (the socket's own local address: the kernel picks a socket's
        // source from the route it selected at connect time, so a local
        // address inside a TUN's prefixes IS a tunnel-routed socket and a
        // local address inside a physical prefix left through that
        // interface — true even under fwmark policy routing a plain
        // `ip route get` does not reproduce), the destination's route
        // lookup second, the default-route device last so an unplaceable
        // socket on a machine whose default path IS the tunnel reads TUN
        // instead of BYPASS.
        let device = local_host
            .as_deref()
            .and_then(|host| topology.device_for(host))
            .or_else(|| {
                peer_ip
                    .as_deref()
                    .and_then(|peer| routes.get(peer).cloned().flatten())
            })
            .or_else(|| topology.default_device_for(peer_ip.as_deref()));
        let peer_address = peer_ip
            .as_deref()
            .and_then(|peer| peer.parse::<IpAddr>().ok());
        let (class, interface) = match peer_ip.as_deref() {
            // v0.9.57: a FAKE-IP destination — the tunnel's DNS handed
            // this synthetic address out, so the socket rides the
            // tunnel by construction, whatever the route table
            // answers for the synthetic range (the field report's
            // "brave is connected to an IP some other app gave it").
            Some(peer) if is_fake_ip_range(peer) && tunnel_present => (
                RouteClass::Tun,
                topology
                    .primary_tunnel()
                    .unwrap_or_else(|| "fake-IP".to_string()),
            ),
            Some(peer) => {
                // v0.9.59: the POLICY-ROUTED verdict outranks the
                // per-socket evidence when the destination falls inside
                // a tunnel route from ANY table. Throne-style TUN setups
                // route through fwmark/ip-rule policy tables that BOTH
                // classic signals — the socket's own source address and
                // the plain per-destination lookup — never consult, so
                // under a policy-routed full tunnel every unmarked
                // answer names the PHYSICAL device while the traffic
                // rides the TUN (the field report's "TUN still shows
                // nothing" while the dashboard said "routing"). A peer
                // inside a PHYSICAL interface's own prefix (the LAN)
                // keeps the physical route — no VPN routes the local
                // network.
                let policy_tun = peer_address
                    .filter(|address| !topology.physical_prefix_contains(address))
                    .and_then(|address| topology.policy_device_for(&address));
                match policy_tun {
                    Some(policy_device) => (RouteClass::Tun, policy_device),
                    None => classify_with_device(
                        &connection.process,
                        peer,
                        &peer_port(&connection.remote),
                        proxy,
                        system,
                        device,
                        // v0.9.57: the STRONG tunnel signal — the caller's
                        // flag alone can be stale (the environment
                        // refreshes far more rarely than Traffic Watch),
                        // so a physical-device socket on a machine whose
                        // topology says a tunnel exists reads BYPASS, not
                        // DIRECT.
                        tunnel_present,
                    ),
                }
            }
            None => (RouteClass::Unknown, String::new()),
        };
        connection.route_class = class;
        connection.interface = interface;
        connection.fake_ip = tunnel_present
            && peer_ip.as_deref().is_some_and(is_fake_ip_range)
            && connection.route_class == RouteClass::Tun;
        // v0.9.26: ANY socket into ANY local listener is the CLIENT half
        // of an inter-app connection — 127.0.0.1, ::1, any 127.0.0.0/8
        // address, the machine's LAN address — whatever the listening
        // app's name is and whatever class the kernel route picked for
        // the local peer. The row keeps the CONSUMER's name and learns
        // the listening app as its TARGET (`peer_app`); a RELAY listener
        // additionally makes it a PROXY row with the engine named (also
        // when the settings-configured endpoint already classified it
        // PROXY, so the route can name the engine instead of the
        // address).
        if let Some(peer) = peer_ip.as_deref() {
            if is_local_address(peer, &locals) {
                if let Some(listener) = listeners.get(&peer_port(&connection.remote)) {
                    if listener.process != connection.process {
                        connection.peer_app = Some(LocalPeerApp {
                            process: listener.process.clone(),
                            pid: listener.pid.clone(),
                        });
                        if listener.relay {
                            connection.route_class = RouteClass::Proxy;
                            connection.interface = "local proxy".to_string();
                            connection.proxy_owner = Some(listener.process.clone());
                            // v0.9.25: the proxy is provided by a local APP,
                            // and the best protocol guess for its inbound port.
                            connection.proxy_source = ProxySourceKind::App;
                            connection.proxy_kind =
                                proxy_kind_for(&peer_port(&connection.remote), proxy);
                        }
                    }
                }
            }
        }
        // v0.9.24: the outbound sockets of ANY relay (not only the known
        // engine names) and of the TUN-mode engines are the upstream leg.
        // v0.9.58: the unnamed `unknown` aggregate is EXEMPT — it names
        // every socket the unprivileged socket table cannot attribute
        // (every root daemon AND the root-run VPN engine together), so
        // the relabel used to stamp UPSTREAM PROXY on two hundred
        // unrelated rows and bury the table under them. Those rows keep
        // their own per-socket route class (the engine's fwmark-protected
        // exits read BYPASS on the physical device, tunnels read TUN);
        // the provider graph still names the aggregate's inbound and
        // clients, and the rows it does carry stay grouped under it.
        if !peer_ip
            .as_deref()
            .is_some_and(|peer| is_local_address(peer, &locals))
            && connection.route_class != RouteClass::Proxy
            && connection.process != "unknown"
            && (relay_owners.contains(connection.process.as_str())
                || tun_engines.contains(&connection.process))
        {
            connection.route_class = RouteClass::ProxyUpstream;
        }
        // v0.9.25: a PROXY row with NO discovered local provider was
        // classified by the CONFIGURED endpoint — a manual / system
        // proxy (possibly on a remote box). The protocol comes from the
        // configured scheme; without settings it stays Unknown.
        if connection.route_class == RouteClass::Proxy && connection.proxy_owner.is_none() {
            connection.proxy_source = if proxy.is_configured() {
                ProxySourceKind::Manual
            } else {
                ProxySourceKind::Unknown
            };
            connection.proxy_kind = proxy_kind_for(&peer_port(&connection.remote), proxy);
        }
        connection.route = route_text(connection, proxy);
    }
    // The direct client list per relay engine, from the attributed rows.
    let mut engine_clients: HashMap<String, Vec<String>> = HashMap::new();
    for row in rows.iter() {
        if let Some(owner) = &row.proxy_owner {
            let clients = engine_clients.entry(owner.clone()).or_default();
            if !clients.contains(&row.process) {
                clients.push(row.process.clone());
            }
        }
    }
    // v0.9.24: the onward hops per relay engine — the next relay's name
    // (chains are followed) or the remote exit endpoint. TUN engines
    // without a listener get theirs too, so tunnel rows can name their
    // exit.
    let mut upstreams: HashMap<String, Vec<String>> = HashMap::new();
    let mut relay_processes: Vec<&str> = relay_owners.iter().copied().collect();
    relay_processes.sort_unstable();
    for engine in &relay_processes {
        let hops = upstream_hops(engine, rows, listeners, &locals, &mut Vec::new());
        upstreams.insert(engine.to_string(), hops);
    }
    for engine in tun_engines {
        if !upstreams.contains_key(engine) {
            let hops = upstream_hops(engine, rows, listeners, &locals, &mut Vec::new());
            upstreams.insert(engine.clone(), hops);
        }
    }
    // v0.9.24: chained relays — a rider of A is transitively a rider of
    // every relay A forwards through. Two propagation rounds cover
    // A → B → C chains.
    for _ in 0..2 {
        for engine in &relay_processes {
            let next_relays: Vec<String> = upstreams
                .get(*engine)
                .map(|hops| {
                    hops.iter()
                        .filter(|hop| relay_owners.contains(hop.as_str()))
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            if next_relays.is_empty() {
                continue;
            }
            let mut carried = engine_clients
                .get(*engine)
                .cloned()
                .unwrap_or_default();
            if !carried.iter().any(|client| client == *engine) {
                carried.push(engine.to_string());
            }
            for next in next_relays {
                let riders = engine_clients.entry(next.clone()).or_default();
                for client in &carried {
                    if client != &next && !riders.contains(client) {
                        riders.push(client.clone());
                    }
                }
            }
        }
    }
    // v0.9.24: the apps riding an active TUN — their sockets keep their
    // own names (the kernel route shows the tunnel device), but the
    // engine's upstream socket lists them as its riders.
    let mut tunnel_riders: Vec<String> = Vec::new();
    for row in rows.iter() {
        if row.route_class == RouteClass::Tun
            && !tun_engines.contains(&row.process)
            && !tunnel_riders.contains(&row.process)
        {
            tunnel_riders.push(row.process.clone());
        }
    }
    // v0.9.26: drop the LISTENER'S duplicate accepted legs — the same
    // connections the client rows already carry — for EVERY local
    // listener, relay or plain service. This is what used to put the
    // PROVIDER app's name on a browser connection: an unknown VPN app
    // that was idle at sample time (not a "relay" under the old test)
    // kept its accepted legs and flooded the table. Remote clients
    // (their peer is not a local address) keep the server-side row.
    rows.retain(|row| {
        let peer_local = remote_ip(&row.remote)
            .is_some_and(|peer| is_local_address(&peer, &locals));
        !(peer_local
            && listeners
                .get(&endpoint_port(&row.local))
                .is_some_and(|listener| {
                    listener.process == row.process
                        // v0.9.59: a PRIVILEGED listener's accepted legs carry
                        // no process of their own ("unknown") — they must
                        // match their attributed listener the same way, or a
                        // root-run engine floods the table with nameless
                        // rows for every client connection it serves.
                        || (row.process == "unknown" && listener.privileged)
                }))
    });
    for row in rows.iter_mut() {
        // v0.9.24: the FULL onward path on client and tunnel rows.
        if let Some(owner) = &row.proxy_owner {
            let mut hops = vec![owner.clone()];
            for hop in upstreams.get(owner).into_iter().flatten() {
                if !hops.contains(hop) {
                    hops.push(hop.clone());
                }
            }
            hops.truncate(5);
            row.via_hops = hops;
        } else if row.route_class == RouteClass::Tun {
            let mut hops = vec![row.interface.clone()];
            for engine in tun_engines {
                match upstreams.get(engine).and_then(|exits| exits.first()) {
                    Some(exit) => hops.push(format!("{engine} · {exit}")),
                    None => hops.push(engine.clone()),
                }
            }
            hops.truncate(3);
            row.via_hops = hops;
        }
        if row.route_class == RouteClass::ProxyUpstream {
            let mut clients = engine_clients
                .get(&row.process)
                .cloned()
                .unwrap_or_default();
            if tun_engines.contains(&row.process) {
                for rider in &tunnel_riders {
                    if rider != &row.process && !clients.contains(rider) {
                        clients.push(rider.clone());
                    }
                }
            }
            clients.truncate(8);
            row.proxy_clients = clients;
        }
    }
    // v0.9.57: the PROVIDER graph — one entry per local app that carries
    // other apps' traffic: every relay listener owner plus every TUN
    // engine, whatever their names (a field report: "it should not be
    // for Throne Qt only — any VPN"). For each provider: the inbound its
    // clients reach it on (the tunnel interface for a TUN engine, the
    // listener endpoints for a local proxy, both when the app provides
    // the two), the apps currently riding it (proxy clients plus tunnel
    // riders, chained riders included), and where its own upstream
    // exits.
    let mut provider_names: Vec<String> = relay_owners
        .iter()
        .map(|name| name.to_string())
        .collect();
    for engine in tun_engines {
        if !provider_names.contains(engine) {
            provider_names.push(engine.clone());
        }
    }
    provider_names.sort_unstable();
    let mut providers: Vec<TrafficProvider> = Vec::new();
    for name in &provider_names {
        let is_tun_engine = tun_engines.contains(name);
        let owned_listeners: Vec<&LocalListener> = listeners
            .values()
            .filter(|listener| listener.process == *name)
            .collect();
        let pid = owned_listeners
            .first()
            .map(|listener| listener.pid.clone())
            .filter(|pid| !pid.is_empty() && pid != "N/A")
            .or_else(|| {
                rows.iter()
                    .find(|row| row.process == *name)
                    .map(|row| row.pid.clone())
            })
            .unwrap_or_else(|| "N/A".to_string());
        // The kind: TUN for a tunnel engine; the inbound protocol for a
        // plain listener (configured scheme first, then the port
        // convention); UNKNOWN rather than a guess.
        let kind = if is_tun_engine {
            "TUN".to_string()
        } else {
            owned_listeners
                .iter()
                .find_map(|listener| {
                    proxy_kind_for(&listener.endpoint.split(':').next_back().unwrap_or_default(), proxy)
                })
                .unwrap_or_else(|| "UNKNOWN".to_string())
        };
        // The inbound: the tunnel interface plus every owned listener
        // endpoint, "tun0 · 127.0.0.1:2080".
        let mut inbounds: Vec<String> = Vec::new();
        if is_tun_engine {
            if let Some(tunnel) = topology.primary_tunnel() {
                inbounds.push(tunnel);
            }
        }
        for listener in &owned_listeners {
            if !listener.endpoint.is_empty() && !inbounds.contains(&listener.endpoint) {
                inbounds.push(listener.endpoint.clone());
            }
        }
        // The riders: the engine's proxy clients (chained riders
        // propagated) plus, for a TUN engine, every app whose sockets ride
        // the tunnel.
        let mut clients: Vec<String> = engine_clients
            .get(name)
            .cloned()
            .unwrap_or_default();
        if is_tun_engine {
            for rider in &tunnel_riders {
                if rider != name && !clients.contains(rider) {
                    clients.push(rider.clone());
                }
            }
        }
        clients.retain(|client| client != name);
        clients.truncate(8);
        let exits = upstreams.get(name).cloned().unwrap_or_default();
        providers.push(TrafficProvider {
            process: name.clone(),
            pid,
            kind,
            inbound: inbounds.join(" · "),
            clients,
            exits,
        });
    }
    // Busiest provider first — the app carrying the most traffic leads
    // the summary; ties stay alphabetical.
    providers.sort_by(|left, right| {
        right
            .clients
            .len()
            .cmp(&left.clients.len())
            .then_with(|| left.process.cmp(&right.process))
    });
    Attribution {
        rows: std::mem::take(rows),
        providers,
    }
}

/// v0.9.23: the SHORT route column text. The old labels spelled everything
/// out ("PROXY UPSTREAM (proxy process)", "LOCAL (loopback)", "PROXY
/// (127.0.0.1:7890)"); now the class word carries only the detail that
/// adds information — the serving engine for local PROXY rows, the device
/// for interface-bound classes, nothing for UPSTREAM / LOCAL.
fn route_text(connection: &TrafficConnection, proxy: &ProxyEndpoint) -> String {
    match connection.route_class {
        RouteClass::Proxy => match &connection.proxy_owner {
            Some(engine) => format!("PROXY ({engine})"),
            None if proxy.is_configured() => {
                format!("PROXY ({}:{})", proxy.host, proxy.port)
            }
            None => "PROXY".to_string(),
        },
        RouteClass::ProxyUpstream => "UPSTREAM PROXY".to_string(),
        RouteClass::Local => "LOCAL".to_string(),
        _ => {
            if connection.interface.is_empty() {
                connection.route_class.label().to_string()
            } else {
                format!("{} ({})", connection.route_class.label(), connection.interface)
            }
        }
    }
}

/// v0.9.23: per-sample route counters, computed from the FINAL rows (after
/// the proxy-leg attribution dropped the duplicate engine legs).
fn count_routes(connections: &[TrafficConnection]) -> TrafficCounts {
    let mut counts = TrafficCounts::default();
    for connection in connections {
        counts.total += 1;
        match connection.route_class {
            RouteClass::Proxy | RouteClass::ProxyUpstream => counts.proxy += 1,
            RouteClass::Tun => counts.tun += 1,
            RouteClass::Bypass => counts.bypass += 1,
            RouteClass::Direct => counts.direct += 1,
            RouteClass::Local => counts.local += 1,
            RouteClass::Unknown => counts.unknown += 1,
        }
    }
    counts
}

/// Canonical route classification shared by Traffic Watch and SSH sessions.
/// Returns the class and the interface the kernel route selected.
pub async fn classify_route(
    process: &str,
    peer_ip: &str,
    peer_port: &str,
    settings: &Settings,
    tunnel_active: bool,
) -> (RouteClass, String) {
    let proxy = resolve_proxy_endpoint(settings).await;
    let device = route_device_for_peer(peer_ip).await;
    let interface = device.clone().unwrap_or_default();
    let (class, _reason) = classify_with_device(
        process,
        peer_ip,
        peer_port,
        &proxy,
        &ProxyEndpoint::empty(),
        device,
        tunnel_active,
    );
    (class, interface)
}

fn classify_with_device(
    process: &str,
    peer: &str,
    port: &str,
    proxy: &ProxyEndpoint,
    // v0.9.56: the OS-configured system proxy endpoint (GNOME/KDE/
    // session variables) — `ProxyEndpoint::empty()` when the desktop
    // configured none.
    system: &ProxyEndpoint,
    device: Option<String>,
    tunnel_active: bool,
) -> (RouteClass, String) {
    let lowered = process.to_ascii_lowercase();
    // An application connected to the explicitly configured proxy endpoint.
    if proxy.is_configured() && port == proxy.port && proxy.addresses.contains(peer) {
        return (RouteClass::Proxy, "local/remote proxy endpoint".into());
    }
    // v0.9.56: an application connected to the OS-CONFIGURED system
    // proxy — the desktop told it to, so it is a PROXY row whatever the
    // local engine's name or inbound-port conventions are (the relay
    // heuristics never saw engines with unusual names on unusual ports).
    if system.is_configured() && port == system.port && system.addresses.contains(peer) {
        return (RouteClass::Proxy, "system proxy".into());
    }
    // v0.9.58: the WHOLE loopback range, not just the two literals —
    // systemd-resolved's 127.0.0.53 and services bound to 127.0.0.2 are
    // local peers exactly the same way (is_loopback_ip covers the whole
    // 127.0.0.0/8 and ::1), so their rows read LOCAL instead of leaking
    // through the device fallbacks as DIRECT (lo) or UNKNOWN.
    if is_loopback_ip(peer) {
        if proxy.is_configured() && port == proxy.port {
            return (RouteClass::Proxy, "local proxy".into());
        }
        if system.is_configured() && port == system.port {
            return (RouteClass::Proxy, "system proxy".into());
        }
        return (RouteClass::Local, "loopback".into());
    }
    let interface = device.unwrap_or_default();
    // The proxy engine's own outbound socket is the upstream leg (v0.9.23:
    // the real route device replaces the old "proxy process" filler).
    if PROXY_ENGINE_MARKERS
        .iter()
        .any(|marker| lowered.contains(marker))
    {
        return (RouteClass::ProxyUpstream, interface.clone());
    }
    if !interface.is_empty() && is_tunnel_interface(&interface) {
        return (RouteClass::Tun, interface);
    }
    if tunnel_active {
        // A tunnel is active, but the kernel routes this particular socket elsewhere.
        return (RouteClass::Bypass, interface);
    }
    if !interface.is_empty() {
        return (RouteClass::Direct, interface);
    }
    (RouteClass::Unknown, String::new())
}

async fn resolve_proxy_endpoint(settings: &Settings) -> ProxyEndpoint {
    let url = settings.proxy_url.trim();
    if url.is_empty() {
        return ProxyEndpoint::empty();
    }
    let Ok(parsed) = url::Url::parse(url) else {
        return ProxyEndpoint::empty();
    };
    let Some(host) = parsed.host_str() else {
        return ProxyEndpoint::empty();
    };
    let port = parsed.port_or_known_default().unwrap_or(8080).to_string();
    let scheme = parsed.scheme().to_ascii_lowercase();
    let addresses = resolve_endpoint_addresses(host).await;
    ProxyEndpoint {
        host: host.to_string(),
        port,
        scheme,
        addresses,
    }
}

/// v0.9.56: build the SYSTEM proxy's endpoint from the desktop's
/// (host, port) pair — the same address resolution the settings
/// endpoint gets (localhost → 127.0.0.1/::1, literal IP, else one
/// bounded DNS lookup) so rows into it match on any family the
/// desktop chose.
async fn endpoint_from_host_port(host: &str, port: &str) -> ProxyEndpoint {
    let addresses = resolve_endpoint_addresses(host).await;
    ProxyEndpoint {
        host: host.to_string(),
        port: port.to_string(),
        scheme: String::new(),
        addresses,
    }
}

/// The candidate addresses one proxy host resolves to: localhost covers
/// both loopback literals, a literal IP is itself, and a name gets one
/// bounded DNS pass.
async fn resolve_endpoint_addresses(host: &str) -> HashSet<String> {
    let mut addresses = HashSet::new();
    let lowered = host.to_ascii_lowercase();
    if lowered == "localhost" {
        addresses.insert("127.0.0.1".to_string());
        addresses.insert("::1".to_string());
    } else if host.parse::<IpAddr>().is_ok() {
        addresses.insert(host.to_string());
    } else if let Ok(resolved) = tokio::net::lookup_host((host, 22)).await {
        for address in resolved {
            addresses.insert(address.ip().to_string());
        }
    }
    addresses
}

/// Parse one `ss -Hntup` line. Columns: Netid State Recv-Q Send-Q Local Peer Process…
fn parse_ss_line(line: &str) -> Option<TrafficConnection> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 6 {
        return None;
    }
    let process_info = if parts.len() > 6 {
        parts[6..].join(" ")
    } else {
        String::new()
    };
    let process = process_info
        .find('"')
        .and_then(|start| {
            let remainder = &process_info[start + 1..];
            remainder.find('"').map(|end| remainder[..end].to_string())
        })
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "unknown".to_string());
    let pid = process_info
        .find("pid=")
        .map(|index| {
            process_info[index + 4..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
        })
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "N/A".to_string());
    Some(TrafficConnection {
        process,
        pid,
        local: parts[4].to_string(),
        remote: parts[5].to_string(),
        protocol: parts[0].to_ascii_uppercase(),
        state: parts[1].to_string(),
        peer_app: None,
        route_class: RouteClass::Unknown,
        route: "UNKNOWN".into(),
        interface: String::new(),
        proxy_owner: None,
        proxy_clients: Vec::new(),
        via_hops: Vec::new(),
        proxy_kind: None,
        proxy_source: ProxySourceKind::Unknown,
        fake_ip: false,
    })
}

fn peer_port(remote: &str) -> String {
    remote
        .rsplit_once(':')
        .map(|(_, port)| port.trim_start_matches('[').to_string())
        .unwrap_or_default()
}

/// v0.9.58: dual-stack sockets render their IPv4 peer as
/// `::ffff:a.b.c.d` (the socket table's `[::ffff:10.225.95.32]:44808`
/// rows) — normalised to the plain IPv4 form so every match (the
/// machine's own addresses, the loopback range, the fake-IP range, the
/// interface topology's prefixes) sees the address it is about.
fn normalise_ip(ip: IpAddr) -> String {
    if let IpAddr::V6(v6) = ip {
        let segments = v6.segments();
        // ::ffff:0:0/96 — the IPv4-mapped range (`is_ipv4_mapped` is
        // still unstable, so the prefix is checked by hand; `to_ipv4`
        // converts the mapped form losslessly).
        if segments[..5] == [0, 0, 0, 0, 0] && segments[5] == 0xffff {
            if let Some(v4) = v6.to_ipv4() {
                return v4.to_string();
            }
        }
    }
    ip.to_string()
}

fn remote_ip(remote: &str) -> Option<String> {
    if let Ok(address) = remote.parse::<std::net::SocketAddr>() {
        return Some(normalise_ip(address.ip()));
    }
    // ss renders IPv6 as [2001:db8::1]:443 and IPv4 as 1.2.3.4:443.
    let (host, _) = remote.rsplit_once(':')?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    host.parse::<IpAddr>().ok().map(normalise_ip)
}

/// Cached `ip route get <peer>` device lookup with a short TTL so repeated
/// refreshes do not spawn an unbounded number of commands.
pub async fn route_device_for_peer(host: &str) -> Option<String> {
    if host.is_empty() {
        return None;
    }
    let now = Instant::now();
    {
        let cache = route_cache();
        let cache = cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((cached_at, device)) = cache.get(host) {
            if now.duration_since(*cached_at) < Duration::from_secs(5) {
                return device.clone();
            }
        }
    }
    let device = query_route_device(host).await;
    let cache = route_cache();
    let mut cache = cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    cache.insert(host.to_string(), (now, device.clone()));
    // Bound the cache so long sessions cannot grow it without limit.
    if cache.len() > 512 {
        cache.retain(|_, (cached_at, _)| now.duration_since(*cached_at) < Duration::from_secs(5));
    }
    device
}

fn route_cache() -> &'static Mutex<HashMap<String, (Instant, Option<String>)>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (Instant, Option<String>)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

async fn query_route_device(host: &str) -> Option<String> {
    let family = if host.contains(':') { "-6" } else { "-4" };
    let mut command = Command::new("ip");
    command
        .args([family, "route", "get", host])
        .kill_on_drop(true)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let output = timeout(TokioDuration::from_secs(2), command.output()).await;
    let output = match output {
        Ok(Ok(output)) if output.status.success() => output,
        _ => return None,
    };
    let route = String::from_utf8_lossy(&output.stdout);
    parse_route_device(&route)
}

/// v0.9.59: the `dev <name>` token of one `ip route` answer — shared by
/// the per-host lookup and the default-route fallback (and the route
/// parser a contract test asserts against).
fn parse_route_device(route: &str) -> Option<String> {
    route
        .split_whitespace()
        .collect::<Vec<_>>()
        .windows(2)
        .find(|pair| pair[0] == "dev")
        .map(|pair| pair[1].to_string())
}

/// v0.9.59: the default-route device for one family, from
/// `ip <family> route show default`, TTL-cached — the fallback answer
/// when the per-destination lookup fails (no route to the probe target,
/// a MAIN table with no default at all).
async fn default_route_device(family: &str) -> Option<String> {
    let now = Instant::now();
    {
        let cache = default_route_cache();
        let cache = cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((cached_at, device)) = cache.get(family) {
            if now.duration_since(*cached_at) < Duration::from_secs(5) {
                return device.clone();
            }
        }
    }
    let lines = command_lines("ip", &[family, "route", "show", "default"]).await;
    let route_show = lines.join("\n");
    let device = lowest_metric_default_device(&route_show);
    let cache = default_route_cache();
    let mut cache = cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    cache.insert(family.to_string(), (now, device.clone()));
    device
}

/// v0.9.59: the winning default-route device — the LOWEST-metric default
/// line. A full-tunnel VPN leaves two default routes behind (its own,
/// lower metric, plus the LAN's), and the kernel routes through the
/// smaller metric: that one — the tunnel — is the honest fallback
/// answer, whichever order `ip` prints them in.
fn lowest_metric_default_device(route_show: &str) -> Option<String> {
    route_show
        .lines()
        .filter(|line| line.trim_start().starts_with("default"))
        .filter_map(|line| {
            let device = parse_route_device(line)?;
            let metric = line
                .split_whitespace()
                .collect::<Vec<_>>()
                .windows(2)
                .find(|pair| pair[0] == "metric")
                .and_then(|pair| pair[1].parse::<u64>().ok())
                .unwrap_or(0);
            Some((metric, device))
        })
        .min_by_key(|(metric, _)| *metric)
        .map(|(_, device)| device)
}

fn default_route_cache() -> &'static Mutex<HashMap<String, (Instant, Option<String>)>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (Instant, Option<String>)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_socket_process_and_state_columns() {
        let row =
            "tcp ESTAB 0 0 192.168.1.2:51324 1.1.1.1:443 users:((\"firefox\",pid=4242,fd=81))";
        let parsed = parse_ss_line(row).unwrap();
        assert_eq!(parsed.process, "firefox");
        assert_eq!(parsed.pid, "4242");
        assert_eq!(parsed.remote, "1.1.1.1:443");
        assert_eq!(parsed.state, "ESTAB");
        assert_eq!(parsed.protocol, "TCP");
    }

    #[test]
    fn parses_udp_rows_and_missing_process_info() {
        let row = "udp UNCONN 0 0 192.168.1.2:51325 8.8.8.8:53";
        let parsed = parse_ss_line(row).unwrap();
        assert_eq!(parsed.protocol, "UDP");
        assert_eq!(parsed.process, "unknown");
        assert_eq!(parsed.pid, "N/A");
    }

    #[test]
    fn real_ss_rows_survive_the_protocol_filter() {
        // Regression for v0.3.4: the collector compared the upper-cased
        // protocol ("TCP") against lowercase ("tcp") and dropped every row,
        // leaving Traffic Watch permanently empty.
        let rows = [
            "tcp ESTAB 0 0 21.0.2.146:57070 100.115.61.8:80",
            "udp UNCONN 0 0 192.168.1.2:51325 8.8.8.8:53",
        ];
        let kept: Vec<_> = rows
            .iter()
            .filter_map(|line| parse_ss_line(line))
            .filter(|row| row.protocol == "TCP" || row.protocol == "UDP")
            .collect();
        assert_eq!(kept.len(), 2, "both tcp and udp rows must survive");
    }

    #[test]
    fn parses_ipv4_and_ipv6_endpoints() {
        assert_eq!(remote_ip("1.1.1.1:443").as_deref(), Some("1.1.1.1"));
        assert_eq!(
            remote_ip("[2001:db8::1]:443").as_deref(),
            Some("2001:db8::1")
        );
        assert_eq!(remote_ip("*:*"), None);
        assert_eq!(peer_port("[2001:db8::1]:443"), "443");
        assert_eq!(peer_port("1.2.3.4:53"), "53");
    }

    #[test]
    fn loopback_and_proxy_endpoints_are_classified() {
        let mut proxy = ProxyEndpoint {
            host: "127.0.0.1".into(),
            port: "7890".into(),
            scheme: "socks5".into(),
            addresses: HashSet::new(),
        };
        proxy.addresses.insert("127.0.0.1".into());
        let (class, note) =
            classify_with_device("firefox", "93.184.216.34", "443", &proxy, &ProxyEndpoint::empty(), None, false);
        assert_eq!(class, RouteClass::Unknown);
        assert_eq!(note, "");
        let (class, _) = classify_with_device("firefox", "127.0.0.1", "7890", &proxy, &ProxyEndpoint::empty(), None, false);
        assert_eq!(class, RouteClass::Proxy);
        let (class, _) = classify_with_device("app", "127.0.0.1", "9999", &proxy, &ProxyEndpoint::empty(), None, false);
        assert_eq!(class, RouteClass::Local);
    }

    #[test]
    fn proxy_engines_tunnel_and_bypass_are_classified() {
        let proxy = ProxyEndpoint::empty();
        let (class, _) = classify_with_device("sing-box", "1.2.3.4", "443", &proxy, &ProxyEndpoint::empty(), None, false);
        assert_eq!(class, RouteClass::ProxyUpstream);
        let (class, interface) = classify_with_device(
            "firefox",
            "1.2.3.4",
            "443",
            &proxy, &ProxyEndpoint::empty(),
            Some("tun0".into()),
            false,
        );
        assert_eq!(class, RouteClass::Tun);
        assert_eq!(interface, "tun0");
        let (class, _) = classify_with_device(
            "firefox",
            "1.2.3.4",
            "443",
            &proxy, &ProxyEndpoint::empty(),
            Some("wlan0".into()),
            true,
        );
        assert_eq!(class, RouteClass::Bypass);
        let (class, _) = classify_with_device(
            "firefox",
            "1.2.3.4",
            "443",
            &proxy, &ProxyEndpoint::empty(),
            Some("wlan0".into()),
            false,
        );
        assert_eq!(class, RouteClass::Direct);
    }

    /// v0.9.23 field report: a local proxy (Throne Qt listening on
    /// 127.0.0.1) with a browser connected to it. The socket table shows
    /// BOTH halves of the loopback connection, and the engine's accepted
    /// socket used to display the PROXY APP'S name — the row must name the
    /// CLIENT, carry the serving engine, and the duplicate engine leg must
    /// be gone. The engine's own outbound socket learns the client list.
    #[test]
    fn local_proxy_legs_are_attributed_to_the_client_app() {
        let raw = [
            // throne's LISTEN row (used to discover the proxy listener).
            "tcp LISTEN 0 0 127.0.0.1:7890 0.0.0.0:* users:((\"throne\",pid=100,fd=5))",
            // The browser's socket into the proxy.
            "tcp ESTAB 0 0 127.0.0.1:54321 127.0.0.1:7890 users:((\"firefox\",pid=200,fd=81))",
            // The engine's duplicate accepted half of the same connection.
            "tcp ESTAB 0 0 127.0.0.1:7890 127.0.0.1:54321 users:((\"throne\",pid=100,fd=12))",
            // A second client through the same proxy.
            "tcp ESTAB 0 0 127.0.0.1:54322 127.0.0.1:7890 users:((\"telegram\",pid=300,fd=9))",
            "tcp ESTAB 0 0 127.0.0.1:7890 127.0.0.1:54322 users:((\"throne\",pid=100,fd=13))",
            // The engine's own upstream socket.
            "tcp ESTAB 0 0 192.168.1.2:59001 1.2.3.4:443 users:((\"throne\",pid=100,fd=20))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        assert_eq!(listeners.get("7890").map(|l| l.process.as_str()), Some("throne"));
        assert!(listeners.get("7890").is_some_and(|l| l.relay));
        let mut rows: Vec<TrafficConnection> = parsed
            .into_iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .collect();
        // No settings-configured proxy URL: the attribution must come from
        // the discovered listener alone.
        let rows = classify_and_attribute(
            &mut rows,
            &listeners,
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &InterfaceTopology::default(),
        ).rows;

        // One row per proxy connection, named after the CLIENT, with the
        // provider as the arrow target.
        let firefox = rows.iter().find(|row| row.process == "firefox").unwrap();
        assert_eq!(firefox.route_class, RouteClass::Proxy);
        assert_eq!(firefox.proxy_owner.as_deref(), Some("throne"));
        assert_eq!(firefox.peer_app.as_ref().map(|peer| peer.process.as_str()), Some("throne"));
        assert_eq!(firefox.route, "PROXY (throne)");
        let telegram = rows.iter().find(|row| row.process == "telegram").unwrap();
        assert_eq!(telegram.route_class, RouteClass::Proxy);
        assert_eq!(telegram.proxy_owner.as_deref(), Some("throne"));
        // v0.9.24: the full onward path — the engine and its exit.
        assert_eq!(firefox.via_hops, vec!["throne", "1.2.3.4:443"]);

        // The engine's duplicate accepted legs are gone — no row for the
        // loopback legs is owned by throne any more.
        assert!(!rows
            .iter()
            .any(|row| row.process == "throne" && is_loopback_ip(&remote_ip(&row.remote).unwrap())));

        // The upstream socket knows BOTH clients.
        let upstream = rows
            .iter()
            .find(|row| row.process == "throne" && row.remote == "1.2.3.4:443")
            .unwrap();
        assert_eq!(upstream.route_class, RouteClass::ProxyUpstream);
        assert_eq!(upstream.route, "UPSTREAM PROXY");
        assert_eq!(upstream.proxy_clients, vec!["firefox", "telegram"]);

        // Counts come from the final rows: 3 kept (2 PROXY + 1 UPSTREAM).
        let counts = count_routes(&rows);
        assert_eq!(counts.total, 3);
        assert_eq!(counts.proxy, 3);
        assert_eq!(counts.local, 0);
    }

    /// v0.9.26: a local service that is NOT a proxy (postgres) — the
    /// connection is shown ONCE, from the CLIENT side, with the service
    /// as the arrow target (`peer_app`). The server's duplicate accepted
    /// leg is dropped for EVERY listener now, not only relays — the
    /// field report's provider-flood bug was exactly this rule missing.
    #[test]
    fn local_service_connections_show_the_client_side_once() {
        let raw = [
            // postgres is not a proxy engine and port 5432 is not a proxy
            // port: relay stays false, the route stays LOCAL.
            "tcp LISTEN 0 0 127.0.0.1:5432 0.0.0.0:* users:((\"postgres\",pid=1,fd=5))",
            "tcp ESTAB 0 0 127.0.0.1:58001 127.0.0.1:5432 users:((\"firefox\",pid=2,fd=9))",
            "tcp ESTAB 0 0 127.0.0.1:5432 127.0.0.1:58001 users:((\"postgres\",pid=1,fd=10))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        assert_eq!(listeners.get("5432").map(|l| l.process.as_str()), Some("postgres"));
        assert!(listeners.get("5432").is_some_and(|l| !l.relay));
        let mut rows: Vec<TrafficConnection> = parsed
            .into_iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .collect();
        let rows = classify_and_attribute(
            &mut rows,
            &listeners,
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &InterfaceTopology::default(),
        ).rows;
        // ONE row — the client's — with postgres as the target, LOCAL route.
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].process, "firefox");
        assert_eq!(rows[0].route_class, RouteClass::Local);
        assert_eq!(rows[0].route, "LOCAL");
        assert_eq!(
            rows[0].peer_app.as_ref().map(|peer| peer.process.as_str()),
            Some("postgres")
        );
        assert!(rows[0].proxy_owner.is_none());
    }

    /// v0.9.26 — the field report's exact scenario. An UNKNOWN-named VPN
    /// app ("secure-vpn" is on no engine list) provides an HTTP/SOCKS
    /// proxy on a well-known inbound port and happens to be IDLE at
    /// sample time (no upstream socket to observe). The provider must
    /// NOT own the rows: brave keeps them, the VPN is named as the
    /// target/provider, and the VPN's duplicate accepted legs are gone.
    #[test]
    fn idle_unknown_vpn_on_a_proxy_port_never_owns_the_rows() {
        let raw = [
            // The VPN app's mixed inbound, no onward socket at sample time.
            "tcp LISTEN 0 0 127.0.0.1:2080 0.0.0.0:* users:((\"secure-vpn\",pid=50,fd=5))",
            // brave through the proxy (two sockets).
            "tcp ESTAB 0 0 127.0.0.1:51001 127.0.0.1:2080 users:((\"brave\",pid=60,fd=30))",
            "tcp ESTAB 0 0 127.0.0.1:51002 127.0.0.1:2080 users:((\"brave\",pid=60,fd=31))",
            // The VPN app's duplicate accepted halves.
            "tcp ESTAB 0 0 127.0.0.1:2080 127.0.0.1:51001 users:((\"secure-vpn\",pid=50,fd=12))",
            "tcp ESTAB 0 0 127.0.0.1:2080 127.0.0.1:51002 users:((\"secure-vpn\",pid=50,fd=13))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        // Port 2080 is a well-known mixed inbound: relay even though the
        // app is idle and its name is unknown to the engine list.
        assert!(listeners.get("2080").is_some_and(|l| l.relay));
        let mut rows: Vec<TrafficConnection> = parsed
            .into_iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .collect();
        let rows = classify_and_attribute(
            &mut rows,
            &listeners,
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &InterfaceTopology::default(),
        ).rows;
        // ONLY brave owns rows; the VPN's accepted legs are dropped.
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|row| row.process == "brave"));
        for row in &rows {
            assert_eq!(row.route_class, RouteClass::Proxy);
            assert_eq!(row.proxy_owner.as_deref(), Some("secure-vpn"));
            assert_eq!(
                row.peer_app.as_ref().map(|peer| peer.process.as_str()),
                Some("secure-vpn")
            );
            assert_eq!(row.proxy_source, ProxySourceKind::App);
            assert_eq!(row.proxy_kind.as_deref(), Some("HTTP+SOCKS"));
            assert_eq!(row.route, "PROXY (secure-vpn)");
        }
    }

    #[test]
    fn configured_endpoint_proxy_rows_prefer_the_engine_name() {
        // With the proxy URL configured AND the listener discovered, the
        // route names the engine, and the engine's duplicate leg is still
        // dropped.
        let raw = [
            "tcp LISTEN 0 0 127.0.0.1:7890 0.0.0.0:* users:((\"mihomo\",pid=100,fd=5))",
            "tcp ESTAB 0 0 127.0.0.1:54321 127.0.0.1:7890 users:((\"firefox\",pid=200,fd=81))",
            "tcp ESTAB 0 0 127.0.0.1:7890 127.0.0.1:54321 users:((\"mihomo\",pid=100,fd=12))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        let mut proxy = ProxyEndpoint {
            host: "127.0.0.1".into(),
            port: "7890".into(),
            scheme: "socks5".into(),
            addresses: HashSet::new(),
        };
        proxy.addresses.insert("127.0.0.1".into());
        let mut rows: Vec<TrafficConnection> = parsed
            .into_iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .collect();
        let rows = classify_and_attribute(
            &mut rows,
            &listeners,
            &proxy,
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &InterfaceTopology::default(),
        ).rows;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].process, "firefox");
        assert_eq!(rows[0].route_class, RouteClass::Proxy);
        assert_eq!(rows[0].proxy_owner.as_deref(), Some("mihomo"));
        assert_eq!(rows[0].route, "PROXY (mihomo)");
    }

    /// v0.9.24: the attribution is no longer 127-only nor
    /// engine-name-only. A relay bound to the machine's LAN address, run
    /// by an app that is NOT on the known-engine list, is discovered
    /// through its BEHAVIOUR (it listens AND forwards onward) — the row
    /// names the browser, the relay's duplicate accepted leg is gone, and
    /// the row carries the full onward path.
    #[test]
    fn lan_bound_unknown_relay_is_attributed_with_its_path() {
        let raw = [
            // my-relay is not on the engine name list; it listens on the
            // machine's LAN address and forwards onward.
            "tcp LISTEN 0 0 192.168.1.5:8080 0.0.0.0:* users:((\"my-relay\",pid=10,fd=5))",
            // The browser dialed the LAN address, not 127.0.0.1.
            "tcp ESTAB 0 0 192.168.1.5:53001 192.168.1.5:8080 users:((\"firefox\",pid=200,fd=81))",
            // The relay's duplicate accepted half of the same connection.
            "tcp ESTAB 0 0 192.168.1.5:8080 192.168.1.5:53001 users:((\"my-relay\",pid=10,fd=12))",
            // The relay's own upstream socket.
            "tcp ESTAB 0 0 192.168.1.5:59001 5.6.7.8:443 users:((\"my-relay\",pid=10,fd=20))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        assert_eq!(listeners.get("8080").map(|l| l.process.as_str()), Some("my-relay"));
        let mut rows: Vec<TrafficConnection> = parsed
            .iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .cloned()
            .collect();
        let rows = classify_and_attribute(
            &mut rows,
            &listeners,
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &InterfaceTopology::default(),
        ).rows;

        let firefox = rows.iter().find(|row| row.process == "firefox").unwrap();
        assert_eq!(firefox.route_class, RouteClass::Proxy);
        assert_eq!(firefox.proxy_owner.as_deref(), Some("my-relay"));
        assert_eq!(firefox.peer_app.as_ref().map(|peer| peer.process.as_str()), Some("my-relay"));
        assert_eq!(firefox.route, "PROXY (my-relay)");
        assert_eq!(firefox.via_hops, vec!["my-relay", "5.6.7.8:443"]);

        // The relay's duplicate accepted leg is gone; its upstream socket
        // carries firefox as its rider.
        assert!(!rows
            .iter()
            .any(|row| row.process == "my-relay" && row.remote == "192.168.1.5:53001"));
        let upstream = rows
            .iter()
            .find(|row| row.process == "my-relay")
            .unwrap();
        assert_eq!(upstream.route_class, RouteClass::ProxyUpstream);
        assert_eq!(upstream.proxy_clients, vec!["firefox"]);
    }

    /// v0.9.24: chained local proxies — firefox through a front relay that
    /// itself takes a second relay. The client row carries the WHOLE path
    /// (front → second → exit) and the final engine's upstream socket
    /// lists the riders of the whole chain.
    #[test]
    fn chained_local_proxies_follow_the_whole_path() {
        let raw = [
            "tcp LISTEN 0 0 127.0.0.1:1080 0.0.0.0:* users:((\"socks-front\",pid=10,fd=5))",
            "tcp LISTEN 0 0 127.0.0.1:7890 0.0.0.0:* users:((\"throne\",pid=20,fd=5))",
            // firefox takes the front proxy.
            "tcp ESTAB 0 0 127.0.0.1:54001 127.0.0.1:1080 users:((\"firefox\",pid=200,fd=81))",
            "tcp ESTAB 0 0 127.0.0.1:1080 127.0.0.1:54001 users:((\"socks-front\",pid=10,fd=12))",
            // socks-front forwards through throne.
            "tcp ESTAB 0 0 127.0.0.1:54002 127.0.0.1:7890 users:((\"socks-front\",pid=10,fd=13))",
            "tcp ESTAB 0 0 127.0.0.1:7890 127.0.0.1:54002 users:((\"throne\",pid=20,fd=15))",
            // throne's exit.
            "tcp ESTAB 0 0 192.168.1.2:59001 5.6.7.8:443 users:((\"throne\",pid=20,fd=20))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        assert_eq!(listeners.get("1080").map(|l| l.process.as_str()), Some("socks-front"));
        assert_eq!(listeners.get("7890").map(|l| l.process.as_str()), Some("throne"));
        let mut rows: Vec<TrafficConnection> = parsed
            .iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .cloned()
            .collect();
        let rows = classify_and_attribute(
            &mut rows,
            &listeners,
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &InterfaceTopology::default(),
        ).rows;

        // firefox's row carries the whole chain.
        let firefox = rows.iter().find(|row| row.process == "firefox").unwrap();
        assert_eq!(firefox.route_class, RouteClass::Proxy);
        assert_eq!(firefox.proxy_owner.as_deref(), Some("socks-front"));
        assert_eq!(
            firefox.via_hops,
            vec!["socks-front", "throne", "5.6.7.8:443"]
        );

        // The front relay's hop into throne stays (it IS a client of
        // throne) with its own onward path.
        let hop = rows
            .iter()
            .find(|row| row.process == "socks-front" && row.remote == "127.0.0.1:7890")
            .unwrap();
        assert_eq!(hop.route_class, RouteClass::Proxy);
        assert_eq!(hop.proxy_owner.as_deref(), Some("throne"));
        assert_eq!(hop.via_hops, vec!["throne", "5.6.7.8:443"]);

        // throne's exit carries BOTH the direct relay and its rider.
        let exit = rows
            .iter()
            .find(|row| row.process == "throne" && row.remote == "5.6.7.8:443")
            .unwrap();
        assert_eq!(exit.route_class, RouteClass::ProxyUpstream);
        assert!(exit.proxy_clients.contains(&"socks-front".to_string()));
        assert!(exit.proxy_clients.contains(&"firefox".to_string()));

        // Both duplicate accepted legs are gone.
        assert_eq!(rows.len(), 3);
    }

    /// v0.9.24: TUN rows carry their exit path — the tunnel interface plus
    /// the TUN engine's upstream — and the engine's upstream socket lists
    /// the apps the tunnel carries. sing-box runs in TUN mode here: NO
    /// local listener, so the old listener-only logic never saw it.
    #[test]
    fn tun_rows_name_their_exit_path_and_riders() {
        let raw = [
            // The TUN engine's exit socket to the VPN server.
            "tcp ESTAB 0 0 192.168.1.2:59001 9.9.9.9:443 users:((\"sing-box\",pid=20,fd=20))",
            // firefox rides the tunnel to a far destination.
            "tcp ESTAB 0 0 10.8.0.2:54001 1.2.3.4:443 users:((\"firefox\",pid=200,fd=81))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        assert!(listeners.is_empty());
        let mut rows: Vec<TrafficConnection> = parsed
            .iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .cloned()
            .collect();
        let routes = HashMap::from([("1.2.3.4".to_string(), Some("tun0".to_string()))]);
        let tun_engines: HashSet<String> = ["sing-box"].into_iter().map(String::from).collect();
        let rows = classify_and_attribute(
            &mut rows,
            &HashMap::new(),
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &routes,
            true,
            &tun_engines,
            &InterfaceTopology::default(),
        ).rows;

        let firefox = rows.iter().find(|row| row.process == "firefox").unwrap();
        assert_eq!(firefox.route_class, RouteClass::Tun);
        assert_eq!(firefox.route, "TUN (tun0)");
        assert_eq!(firefox.via_hops, vec!["tun0", "sing-box · 9.9.9.9:443"]);

        let engine = rows.iter().find(|row| row.process == "sing-box").unwrap();
        assert_eq!(engine.route_class, RouteClass::ProxyUpstream);
        assert!(engine.proxy_clients.contains(&"firefox".to_string()));
    }

    /// v0.9.58: the local DNS resolver is a SERVICE, not a proxy
    /// provider — every machine's resolver takes local queries and
    /// forwards them onward, and the old behavioural relay test read
    /// exactly that as "carries other apps' traffic" (the DNS family
    /// exemption). Apps' resolver rows stay LOCAL service rows naming
    /// the resolver as the arrow target; the resolver's own upstream
    /// query keeps its own route class and never becomes an upstream
    /// leg.
    #[test]
    fn local_dns_queries_are_local_service_rows_not_proxy_rows() {
        let raw = [
            // systemd-resolved's UDP bind.
            "udp UNCONN 0 0 127.0.0.53:53 *:* users:((\"systemd-resolve\",pid=300,fd=18))",
            // Its upstream query.
            "udp UNCONN 0 0 127.0.0.53:53001 8.8.8.8:53 users:((\"systemd-resolve\",pid=300,fd=19))",
            // firefox's question.
            "udp UNCONN 0 0 127.0.0.1:53111 127.0.0.53:53 users:((\"firefox\",pid=200,fd=90))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        assert_eq!(
            listeners.get("53").map(|l| l.process.as_str()),
            Some("systemd-resolve")
        );
        // The DNS port is a service port — never a proxy inbound.
        assert!(listeners.get("53").is_some_and(|l| !l.relay));
        let mut rows: Vec<TrafficConnection> = parsed
            .iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .cloned()
            .collect();
        let attribution = classify_and_attribute(
            &mut rows,
            &listeners,
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &InterfaceTopology::default(),
        );

        // firefox's question is a LOCAL service row naming the target —
        // v0.9.58: the whole 127.0.0.0/8 range reads loopback now, so
        // 127.0.0.53 is a local peer instead of leaking through the
        // device fallbacks.
        let firefox = attribution
            .rows
            .iter()
            .find(|row| row.process == "firefox" && row.remote == "127.0.0.53:53")
            .unwrap();
        assert_eq!(firefox.route_class, RouteClass::Local);
        assert_eq!(firefox.route, "LOCAL");
        assert_eq!(
            firefox.peer_app.as_ref().map(|peer| peer.process.as_str()),
            Some("systemd-resolve")
        );
        assert!(firefox.proxy_owner.is_none());

        // The resolver's own upstream keeps its own class (no device →
        // Unknown here), never the UPSTREAM relabel.
        let upstream = attribution
            .rows
            .iter()
            .find(|row| row.process == "systemd-resolve" && row.remote == "8.8.8.8:53")
            .unwrap();
        assert_eq!(upstream.route_class, RouteClass::Unknown);
        // And no DNS provider floods the graph.
        assert!(attribution.providers.is_empty());
    }

    /// v0.9.58 — the field report's flood, verbatim. An app that merely
    /// LISTENS and talks is NOT a relay: the monitor itself (a UDP bind
    /// from its scan path plus TUN-ridden scan sockets) must keep its
    /// TUN classification, never become an upstream leg and never
    /// appear among the providers; kdeconnectd's LAN listener (its
    /// clients are on the PHONE — non-local peers) is a plain listener
    /// too, and its accepted LAN row reads BYPASS on the physical
    /// device, not UPSTREAM.
    #[test]
    fn a_plain_listener_with_outbound_sockets_is_not_a_relay() {
        let raw = [
            // The monitor's own UDP bind (its scan path's resolver
            // socket) — the socket table shows it as a bind row.
            "udp UNCONN 0 0 0.0.0.0:41255 *:* users:((\"sakura-netscope\",pid=900,fd=40))",
            // Its TUN-ridden scan sockets: the kernel sourced them from
            // the tunnel's own address (172.19.0.1/30).
            "tcp ESTAB 0 0 172.19.0.1:41001 1.1.1.1:443 users:((\"sakura-netscope\",pid=900,fd=41))",
            "tcp ESTAB 0 0 172.19.0.1:41002 152.89.13.27:80 users:((\"sakura-netscope\",pid=900,fd=42))",
            // kdeconnectd: a LAN listener whose clients are on the phone
            // (non-local peers) plus its accepted leg from the phone —
            // rendered as the IPv4-mapped IPv6 peer form.
            "tcp LISTEN 0 0 0.0.0.0:1716 0.0.0.0:* users:((\"kdeconnectd\",pid=800,fd=6))",
            "tcp ESTAB 0 0 10.225.95.32:1716 [::ffff:10.225.95.99]:44808 users:((\"kdeconnectd\",pid=800,fd=7))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        assert!(listeners.get("41255").is_some_and(|l| !l.relay));
        assert!(listeners.get("1716").is_some_and(|l| !l.relay));
        let mut rows: Vec<TrafficConnection> = parsed
            .iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .cloned()
            .collect();
        let topology = InterfaceTopology {
            interfaces: parse_interface_routes(
                [
                    "2: wlan0    inet 10.225.95.32/24 brd 10.225.95.255 scope global dynamic wlan0".to_string(),
                    "3: tun0    inet 172.19.0.1/30 scope global tun0".to_string(),
                ]
                .into_iter(),
            ),
            default_v4: None,
            default_v6: None,
            policy_routes: Vec::new(),
        };
        let attribution = classify_and_attribute(
            &mut rows,
            &listeners,
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &topology,
        );

        // The monitor's TUN-ridden rows STAY TUN (the old relabel used
        // to swallow them into UPSTREAM PROXY — the report's "TUN still
        // shows nothing").
        for row in attribution
            .rows
            .iter()
            .filter(|row| row.process == "sakura-netscope")
        {
            assert_eq!(row.route_class, RouteClass::Tun, "row: {}", row.remote);
            assert_eq!(row.interface, "tun0");
        }
        // kdeconnectd's accepted LAN row: the physical device with a
        // tunnel in play — BYPASS, never UPSTREAM PROXY.
        let lan = attribution
            .rows
            .iter()
            .find(|row| row.process == "kdeconnectd")
            .unwrap();
        assert_eq!(lan.route_class, RouteClass::Bypass);
        assert_eq!(lan.interface, "wlan0");
        // Neither app is a provider, and the IPv4-mapped peer matched
        // nothing local (the phone is a remote peer).
        assert!(attribution.providers.is_empty());
    }

    /// v0.9.58 — the root-run engine. The VPN core runs as root, so the
    /// unprivileged socket table cannot name ANY of its sockets: the
    /// mixed inbound on 2080 and every other root socket all read
    /// `unknown`. The inbound still relays by PORT CONVENTION (brave's
    /// rows are PROXY, the provider graph names the inbound and its
    /// clients) — but the `unknown` aggregate NEVER takes the UPSTREAM
    /// relabel: the root daemons' sockets keep their own per-socket
    /// classes instead of the two-hundred-row UPSTREAM flood the field
    /// report showed.
    #[test]
    fn the_unnamed_root_aggregate_never_floods_upstream_rows() {
        let raw = [
            // The root engine's mixed inbound — no process info at all.
            "tcp LISTEN 0 0 127.0.0.1:2080 0.0.0.0:*",
            // brave through the proxy.
            "tcp ESTAB 0 0 127.0.0.1:51001 127.0.0.1:2080 users:((\"brave\",pid=60,fd=30))",
            // The engine's accepted half.
            "tcp ESTAB 0 0 127.0.0.1:2080 127.0.0.1:51001",
            // Root daemons' sockets, all unnamed: the engine's
            // fwmark-protected exit (physical source) and a DHCP leg.
            "tcp ESTAB 0 0 10.225.95.32:53301 138.1.33.162:443",
            "udp UNCONN 0 0 0.0.0.0:68 10.225.95.1:67",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        // Port 2080 is a well-known mixed inbound: relay by convention,
        // whatever the owner's (absent) name.
        assert!(listeners.get("2080").is_some_and(|l| l.relay));
        assert_eq!(listeners.get("2080").map(|l| l.process.as_str()), Some("unknown"));
        let mut rows: Vec<TrafficConnection> = parsed
            .iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .cloned()
            .collect();
        let topology = InterfaceTopology {
            interfaces: parse_interface_routes(
                [
                    "2: wlan0    inet 10.225.95.32/24 brd 10.225.95.255 scope global dynamic wlan0".to_string(),
                    "3: tun0    inet 172.19.0.1/30 scope global tun0".to_string(),
                ]
                .into_iter(),
            ),
            default_v4: None,
            default_v6: None,
            policy_routes: Vec::new(),
        };
        let attribution = classify_and_attribute(
            &mut rows,
            &listeners,
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &topology,
        );

        // brave's row keeps its PROXY class with the unnamed provider.
        let brave = attribution
            .rows
            .iter()
            .find(|row| row.process == "brave")
            .unwrap();
        assert_eq!(brave.route_class, RouteClass::Proxy);
        assert_eq!(brave.proxy_owner.as_deref(), Some("unknown"));
        assert_eq!(brave.route, "PROXY (unknown)");

        // NONE of the unnamed aggregate's rows is UPSTREAM — the engine's
        // fwmark-protected exit reads BYPASS on the physical device, the
        // DHCP leg reads UNKNOWN (its wildcard source places nothing).
        for row in attribution
            .rows
            .iter()
            .filter(|row| row.process == "unknown")
        {
            assert_ne!(row.route_class, RouteClass::ProxyUpstream, "row: {}", row.remote);
        }
        let exit = attribution
            .rows
            .iter()
            .find(|row| row.process == "unknown" && row.remote == "138.1.33.162:443")
            .unwrap();
        assert_eq!(exit.route_class, RouteClass::Bypass);
        assert_eq!(exit.interface, "wlan0");

        // The provider graph still names the inbound and its clients —
        // "what does the (unnamed) VPN hand out, and who rides it".
        assert_eq!(attribution.providers.len(), 1);
        let provider = &attribution.providers[0];
        assert_eq!(provider.process, "unknown");
        assert_eq!(provider.kind, "HTTP+SOCKS");
        assert_eq!(provider.inbound, "127.0.0.1:2080");
        assert!(provider.clients.contains(&"brave".to_string()));
        assert!(provider.exits.contains(&"138.1.33.162:443".to_string()));
    }

    #[test]
    fn engine_detection_covers_the_common_engines() {
        for name in ["throne", "Throne-Qt", "mihomo", "sing-box", "v2ray", "nekoray"] {
            assert!(is_proxy_engine(name), "expected engine: {name}");
        }
        assert!(!is_proxy_engine("firefox"));
        assert!(!is_proxy_engine("postgres"));
    }

    /// v0.9.25: the proxy protocol — the configured scheme wins when the
    /// endpoint IS the configured one, then well-known port conventions,
    /// and anything else stays None (the UI shows Unknown rather than a
    /// wrong guess).
    #[test]
    fn proxy_kind_prefers_the_configured_scheme_then_port_conventions() {
        let mut socks = ProxyEndpoint::empty();
        socks.host = "127.0.0.1".into();
        socks.port = "2080".into();
        socks.scheme = "socks5".into();
        // The configured endpoint: scheme beats the port convention (2080
        // would otherwise read as the mixed HTTP+SOCKS inbound).
        assert_eq!(proxy_kind_for("2080", &socks).as_deref(), Some("SOCKS5"));
        // A different port falls back to the conventions.
        assert_eq!(proxy_kind_for("1080", &socks).as_deref(), Some("SOCKS5"));
        assert_eq!(proxy_kind_for("8080", &socks).as_deref(), Some("HTTP"));
        assert_eq!(proxy_kind_for("7890", &socks).as_deref(), Some("HTTP+SOCKS"));
        // No convention, no settings → unknown, never a guess.
        assert_eq!(proxy_kind_for("54321", &socks), None);
        assert_eq!(proxy_kind_for("54321", &ProxyEndpoint::empty()), None);
        // Without settings the Throne mixed inbound is labelled mixed.
        let unconfigured = ProxyEndpoint::empty();
        assert_eq!(proxy_kind_for("2080", &unconfigured).as_deref(), Some("HTTP+SOCKS"));
    }

    /// v0.9.25: the provider side of a PROXY row. A consumer into a
    /// discovered local listener is served by an APP with the inferred
    /// inbound protocol; a consumer into the configured REMOTE endpoint
    /// (no local app owns it) is a MANUAL proxy with the configured
    /// scheme.
    #[test]
    fn proxy_rows_carry_their_provider_side_and_protocol() {
        // A discovered app-provided listener on the Throne mixed port.
        let raw = [
            "tcp LISTEN 0 0 127.0.0.1:2080 0.0.0.0:* users:((\"ThroneCore\",pid=100,fd=5))",
            "tcp ESTAB 0 0 127.0.0.1:54321 127.0.0.1:2080 users:((\"chrome\",pid=200,fd=81))",
            "tcp ESTAB 0 0 127.0.0.1:2080 127.0.0.1:54321 users:((\"ThroneCore\",pid=100,fd=12))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        let mut rows: Vec<TrafficConnection> = parsed
            .into_iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .collect();
        let rows = classify_and_attribute(
            &mut rows,
            &listeners,
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &InterfaceTopology::default(),
        ).rows;
        // The consumer row is named after chrome, served by the app, and
        // the 2080 mixed inbound is labelled HTTP+SOCKS.
        let chrome = rows.iter().find(|row| row.process == "chrome").unwrap();
        assert_eq!(chrome.route_class, RouteClass::Proxy);
        assert_eq!(chrome.proxy_owner.as_deref(), Some("ThroneCore"));
        assert_eq!(chrome.peer_app.as_ref().map(|peer| peer.process.as_str()), Some("ThroneCore"));
        assert_eq!(chrome.proxy_source, ProxySourceKind::App);
        assert_eq!(chrome.proxy_kind.as_deref(), Some("HTTP+SOCKS"));

        // The same listener with socks5://…:2080 configured: the scheme
        // refines the kind to SOCKS5.
        let raw2 = [
            "tcp LISTEN 0 0 127.0.0.1:2080 0.0.0.0:* users:((\"ThroneCore\",pid=100,fd=5))",
            "tcp ESTAB 0 0 127.0.0.1:54321 127.0.0.1:2080 users:((\"firefox\",pid=200,fd=81))",
        ];
        let parsed2: Vec<TrafficConnection> = raw2.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners2 = local_listeners(&parsed2, &HashSet::new(), None, &HashMap::new(), &[]);
        let mut rows2: Vec<TrafficConnection> = parsed2
            .into_iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .collect();
        let mut socks = ProxyEndpoint::empty();
        socks.host = "127.0.0.1".into();
        socks.port = "2080".into();
        socks.scheme = "socks5".into();
        let rows2 = classify_and_attribute(
            &mut rows2,
            &listeners2,
            &socks,
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &InterfaceTopology::default(),
        ).rows;
        let firefox = rows2.iter().find(|row| row.process == "firefox").unwrap();
        assert_eq!(firefox.proxy_source, ProxySourceKind::App);
        assert_eq!(firefox.proxy_kind.as_deref(), Some("SOCKS5"));

        // A REMOTE endpoint from the settings, no local listener: the row
        // is a MANUAL proxy with the configured scheme.
        let raw3 = [
            "tcp ESTAB 0 0 192.168.1.2:54001 5.6.7.8:1080 users:((\"firefox\",pid=200,fd=81))",
        ];
        let parsed3: Vec<TrafficConnection> = raw3.iter().filter_map(|l| parse_ss_line(l)).collect();
        let mut rows3: Vec<TrafficConnection> = parsed3
            .into_iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .collect();
        let mut remote = ProxyEndpoint::empty();
        remote.host = "5.6.7.8".into();
        remote.port = "1080".into();
        remote.scheme = "socks5".into();
        remote.addresses.insert("5.6.7.8".into());
        let rows3 = classify_and_attribute(
            &mut rows3,
            &HashMap::new(),
            &remote,
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &InterfaceTopology::default(),
        ).rows;
        let manual = &rows3[0];
        assert_eq!(manual.process, "firefox");
        assert_eq!(manual.route_class, RouteClass::Proxy);
        assert_eq!(manual.proxy_source, ProxySourceKind::Manual);
        assert_eq!(manual.proxy_kind.as_deref(), Some("SOCKS5"));
        assert!(manual.proxy_owner.is_none());
    }

    /// v0.9.56: the OS-configured system proxy — an app connected to the
    /// desktop's proxy endpoint classifies as PROXY even when the local
    /// engine's name and inbound port carry no convention, and the
    /// listener on the system port is a RELAY whatever its name.
    #[test]
    fn system_proxy_rows_and_listeners_are_recognised() {
        let mut system = ProxyEndpoint::empty();
        system.host = "127.0.0.1".into();
        system.port = "9999".into();
        system.addresses.insert("127.0.0.1".into());
        let (class, note) = classify_with_device(
            "firefox", "127.0.0.1", "9999", &ProxyEndpoint::empty(), &system, None, false,
        );
        assert_eq!(class, RouteClass::Proxy);
        assert_eq!(note, "system proxy");
        // A remote desktop-configured proxy endpoint on the LAN: the row
        // names the endpoint, not a local engine.
        let mut remote = ProxyEndpoint::empty();
        remote.host = "192.168.1.10".into();
        remote.port = "3128".into();
        remote.addresses.insert("192.168.1.10".into());
        let (class, _) = classify_with_device(
            "firefox", "192.168.1.10", "3128", &ProxyEndpoint::empty(), &remote, None, false,
        );
        assert_eq!(class, RouteClass::Proxy);
        // A different port through the same host is NOT the system proxy.
        let (class, _) = classify_with_device(
            "firefox", "192.168.1.10", "443", &ProxyEndpoint::empty(), &remote, None, false,
        );
        assert_eq!(class, RouteClass::Unknown);
        // The listener on the system port is a relay whatever the owning
        // engine's name — the desktop TOLD apps to use it.
        let raw = [
            "tcp LISTEN 0 0 127.0.0.1:9999 0.0.0.0:* users:((\"deskfw\",pid=101,fd=6))",
            "tcp ESTAB 0 0 127.0.0.1:52000 127.0.0.1:9999 users:((\"firefox\",pid=202,fd=9))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), Some("9999"), &HashMap::new(), &[]);
        assert_eq!(listeners.len(), 1);
        assert!(listeners["9999"].relay);
        // Without the system port the same listener is a plain service.
        let plain = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        assert!(!plain["9999"].relay);
    }

    /// v0.9.57: the interface topology parses from real `ip -o addr`
    /// lines — tunnel-ness included, link-local skipped, both families
    /// merged onto one interface.
    #[test]
    fn ip_o_address_lines_parse_into_topology() {
        let lines = [
            "1: lo    inet 127.0.0.1/8 scope host lo\\       valid_lft forever".to_string(),
            "2: wlan0    inet 192.168.1.5/24 brd 192.168.1.255 scope global dynamic wlan0\\       valid_lft 43171sec".to_string(),
            "3: wlan0    inet6 fe80::a1b2:c3d4:e5f6:7a8b/64 scope link wlan0\\       valid_lft forever".to_string(),
            "4: wlan0    inet6 2001:db8:1::1234/64 scope global dynamic mngtmpaddr noprefixroute wlan0\\       valid_lft 43171sec".to_string(),
            "5: tun0    inet 172.19.0.1/30 scope global tun0\\       valid_lft forever".to_string(),
            "6: some-vpn    inet 10.111.0.1/24 scope global some-vpn".to_string(),
        ];
        let topology = InterfaceTopology {
            interfaces: parse_interface_routes(lines.into_iter()),
            default_v4: None,
            default_v6: None,
            policy_routes: Vec::new(),
        };
        assert!(topology.has_tunnel());
        assert_eq!(topology.primary_tunnel().as_deref(), Some("tun0"));
        // wlan0 owns both its IPv4 and its GLOBAL IPv6 address.
        assert_eq!(
            topology.device_for("192.168.1.5").as_deref(),
            Some("wlan0")
        );
        assert_eq!(
            topology.device_for("2001:db8:1::1234").as_deref(),
            Some("wlan0")
        );
        // The link-local fe80:: was skipped — it places nothing.
        assert_eq!(topology.device_for("fe80::a1b2:c3d4:e5f6:7a8b"), None);
        // The TUN's /30 places its whole subnet (the kernel sources
        // tunnel-routed sockets from it), and an arbitrary VPN interface
        // name is a tunnel too (is_tunnel_interface's v0.9.56 rules).
        assert_eq!(topology.device_for("172.19.0.1").as_deref(), Some("tun0"));
        assert_eq!(topology.device_for("172.19.0.2").as_deref(), Some("tun0"));
        assert_eq!(topology.device_for("10.111.0.7").as_deref(), Some("some-vpn"));
        // Loopback rows and unknown addresses place nothing on a tun.
        assert_eq!(topology.device_for("1.1.1.1"), None);
        assert_eq!(topology.device_for("0.0.0.0"), None);
    }

    /// v0.9.57 — the field report's exact scenario. The system is in TUN
    /// (sing-box holds the tunnel; apps ride it), NO route lookup ran at
    /// all (the old first-64-peers cap left most rows with no device and
    /// the live-tunnel flag stamped BYPASS on them). The socket's OWN
    /// local address — the TUN's address, the kernel's source choice for
    /// tunnel-routed sockets — must place every app row on the tunnel:
    /// brave and firefox read TUN, the engine's own exit stays UPSTREAM,
    /// and nothing reads BYPASS or DIRECT.
    #[test]
    fn tun_source_addresses_classify_rows_without_route_lookups() {
        let raw = [
            // The TUN engine's exit socket: source address on the PHYSICAL
            // interface (auto-route excludes the engine's own traffic).
            "tcp ESTAB 0 0 192.168.1.5:59001 9.9.9.9:443 users:((\"sing-box\",pid=20,fd=20))",
            // brave and firefox ride the tunnel: the kernel sourced their
            // sockets from the TUN's own address (172.19.0.1/30).
            "tcp ESTAB 0 0 172.19.0.1:54001 1.2.3.4:443 users:((\"brave\",pid=200,fd=81))",
            "tcp ESTAB 0 0 172.19.0.1:54002 5.6.7.8:443 users:((\"firefox\",pid=300,fd=9))",
            // A LAN socket (its source is the physical address) genuinely
            // escapes the tunnel — BYPASS with the physical interface.
            "tcp ESTAB 0 0 192.168.1.5:54003 192.168.1.1:53 users:((\"systemd-resolve\",pid=400,fd=18))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let mut rows: Vec<TrafficConnection> = parsed
            .into_iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .collect();
        // NO routes map at all (no lookup ran), NO tunnel_active flag —
        // only the topology and the TUN engine hold the truth.
        let topology = InterfaceTopology {
            interfaces: parse_interface_routes(
                [
                    "2: wlan0    inet 192.168.1.5/24 brd 192.168.1.255 scope global dynamic wlan0".to_string(),
                    "3: tun0    inet 172.19.0.1/30 scope global tun0".to_string(),
                ]
                .into_iter(),
            ),
            default_v4: None,
            default_v6: None,
            policy_routes: Vec::new(),
        };
        let tun_engines: HashSet<String> = ["sing-box".to_string()].into_iter().collect();
        let attribution = classify_and_attribute(
            &mut rows,
            &HashMap::new(),
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &tun_engines,
            &topology,
        );

        let brave = attribution
            .rows
            .iter()
            .find(|row| row.process == "brave")
            .unwrap();
        assert_eq!(brave.route_class, RouteClass::Tun);
        assert_eq!(brave.interface, "tun0");
        assert_eq!(brave.route, "TUN (tun0)");
        let firefox = attribution
            .rows
            .iter()
            .find(|row| row.process == "firefox")
            .unwrap();
        assert_eq!(firefox.route_class, RouteClass::Tun);
        // The engine's exit keeps its upstream identity.
        let engine = attribution
            .rows
            .iter()
            .find(|row| row.process == "sing-box")
            .unwrap();
        assert_eq!(engine.route_class, RouteClass::ProxyUpstream);
        // The LAN socket is a genuine bypass, with the physical device.
        let lan = attribution
            .rows
            .iter()
            .find(|row| row.process == "systemd-resolve")
            .unwrap();
        assert_eq!(lan.route_class, RouteClass::Bypass);
        assert_eq!(lan.interface, "wlan0");
        // TUN rows name the engine and its exit in their path.
        assert!(brave.via_hops.contains(&"sing-box · 9.9.9.9:443".to_string()));
    }

    /// v0.9.57: fake-IP destinations — the TUN's DNS handed brave a
    /// synthetic 198.18.x.x address (the field report: "brave is
    /// connected to an IP some other app gave it"). With a tunnel in play
    /// the row is a TUN row naming the tunnel, flagged `fake_ip`, and the
    /// provider graph counts brave as a rider of the tunnel's engine.
    /// Without a tunnel the same address stays whatever the route says
    /// (a fake-IP label would be a guess).
    #[test]
    fn fake_ip_destinations_are_tunnel_rows() {
        let raw = [
            "tcp ESTAB 0 0 192.168.1.5:59001 9.9.9.9:443 users:((\"sing-box\",pid=20,fd=20))",
            "tcp ESTAB 0 0 172.19.0.1:54001 198.18.7.21:443 users:((\"brave\",pid=200,fd=81))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let topology = InterfaceTopology {
            interfaces: parse_interface_routes(
                [
                    "2: wlan0    inet 192.168.1.5/24 brd 192.168.1.255 scope global dynamic wlan0".to_string(),
                    "3: tun0    inet 172.19.0.1/30 scope global tun0".to_string(),
                ]
                .into_iter(),
            ),
            default_v4: None,
            default_v6: None,
            policy_routes: Vec::new(),
        };
        let tun_engines: HashSet<String> = ["sing-box".to_string()].into_iter().collect();

        // With the tunnel in play: the fake-IP row is a TUN row.
        let mut rows: Vec<TrafficConnection> = parsed
            .iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .cloned()
            .collect();
        let attribution = classify_and_attribute(
            &mut rows,
            &HashMap::new(),
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &tun_engines,
            &topology,
        );
        let brave = attribution
            .rows
            .iter()
            .find(|row| row.process == "brave")
            .unwrap();
        assert_eq!(brave.route_class, RouteClass::Tun);
        assert_eq!(brave.interface, "tun0");
        assert!(brave.fake_ip);
        assert_eq!(brave.route, "TUN (tun0)");

        // Without ANY tunnel signal the fake-IP range is not guessed at:
        // the row keeps the route's own verdict (here: nothing → not TUN).
        let mut rows: Vec<TrafficConnection> = parsed
            .iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .cloned()
            .collect();
        let attribution = classify_and_attribute(
            &mut rows,
            &HashMap::new(),
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &InterfaceTopology::default(),
        );
        let brave = attribution
            .rows
            .iter()
            .find(|row| row.process == "brave")
            .unwrap();
        assert_ne!(brave.route_class, RouteClass::Tun);
        assert!(!brave.fake_ip);
    }

    /// v0.9.57: the default-route device is the last fallback — a socket
    /// whose own address placed nothing (a wildcard UDP bind) on a
    /// machine whose default path IS the tunnel reads TUN, not BYPASS and
    /// not DIRECT. This is the second half of the field report: rows past
    /// the old lookup cap read BYPASS/DIRECT on a fully tunnelled box.
    #[test]
    fn default_route_device_falls_back_for_unplaced_sockets() {
        let raw = [
            "tcp ESTAB 0 0 192.168.1.5:59001 9.9.9.9:443 users:((\"sing-box\",pid=20,fd=20))",
            // A wildcard-bound UDP socket with a concrete peer: its local
            // address (0.0.0.0) places nothing.
            "udp UNCONN 0 0 0.0.0.0:5353 8.8.8.8:53 users:((\"avahi\",pid=44,fd=12))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let topology = InterfaceTopology {
            interfaces: parse_interface_routes(
                [
                    "2: wlan0    inet 192.168.1.5/24 brd 192.168.1.255 scope global dynamic wlan0".to_string(),
                    "3: tun0    inet 172.19.0.1/30 scope global tun0".to_string(),
                ]
                .into_iter(),
            ),
            default_v4: Some("tun0".to_string()),
            default_v6: Some("tun0".to_string()),
            policy_routes: Vec::new(),
        };
        let tun_engines: HashSet<String> = ["sing-box".to_string()].into_iter().collect();
        let mut rows: Vec<TrafficConnection> = parsed
            .into_iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .collect();
        let attribution = classify_and_attribute(
            &mut rows,
            &HashMap::new(),
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &tun_engines,
            &topology,
        );
        let avahi = attribution
            .rows
            .iter()
            .find(|row| row.process == "avahi")
            .unwrap();
        assert_eq!(avahi.route_class, RouteClass::Tun);
        assert_eq!(avahi.interface, "tun0");
    }

    /// v0.9.57: the PROVIDER graph. One app (a TUN engine that ALSO owns
    /// the mixed inbound) carries brave, telegram and firefox: the
    /// provider entry names its kind (TUN), its inbounds (the tunnel
    /// interface and the listener endpoint), every rider, and its exit.
    /// A second pure proxy provider (the DNS resolver) rides on its own.
    #[test]
    fn provider_graph_names_apps_inbounds_and_exits() {
        let raw = [
            // throne: the mixed inbound AND the tunnel AND the exit.
            "tcp LISTEN 0 0 127.0.0.1:2080 0.0.0.0:* users:((\"throne\",pid=100,fd=5))",
            "tcp ESTAB 0 0 127.0.0.1:51001 127.0.0.1:2080 users:((\"brave\",pid=60,fd=30))",
            "tcp ESTAB 0 0 127.0.0.1:51002 127.0.0.1:2080 users:((\"telegram\",pid=70,fd=9))",
            "tcp ESTAB 0 0 127.0.0.1:2080 127.0.0.1:51001 users:((\"throne\",pid=100,fd=12))",
            "tcp ESTAB 0 0 127.0.0.1:2080 127.0.0.1:51002 users:((\"throne\",pid=100,fd=13))",
            "tcp ESTAB 0 0 192.168.1.5:59001 5.6.7.8:443 users:((\"throne\",pid=100,fd=20))",
            // firefox rides the tunnel directly (fake-IP destination).
            "tcp ESTAB 0 0 172.19.0.1:54001 198.18.9.9:443 users:((\"firefox\",pid=80,fd=81))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        let topology = InterfaceTopology {
            interfaces: parse_interface_routes(
                [
                    "2: wlan0    inet 192.168.1.5/24 brd 192.168.1.255 scope global dynamic wlan0".to_string(),
                    "3: tun0    inet 172.19.0.1/30 scope global tun0".to_string(),
                ]
                .into_iter(),
            ),
            default_v4: Some("tun0".to_string()),
            default_v6: None,
            policy_routes: Vec::new(),
        };
        let tun_engines: HashSet<String> = ["throne".to_string()].into_iter().collect();
        let mut rows: Vec<TrafficConnection> = parsed
            .into_iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .collect();
        let attribution = classify_and_attribute(
            &mut rows,
            &listeners,
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &tun_engines,
            &topology,
        );

        // ONE provider: throne — a TUN engine that also owns the 2080
        // mixed inbound.
        assert_eq!(attribution.providers.len(), 1);
        let throne = &attribution.providers[0];
        assert_eq!(throne.process, "throne");
        assert_eq!(throne.pid, "100");
        assert_eq!(throne.kind, "TUN");
        assert_eq!(throne.inbound, "tun0 · 127.0.0.1:2080");
        // All three riders — the two proxy clients AND the tunnel rider.
        for rider in ["brave", "telegram", "firefox"] {
            assert!(
                throne.clients.iter().any(|client| client == rider),
                "expected rider {rider} in {:?}",
                throne.clients
            );
        }
        // Its exit is the engine's upstream endpoint.
        assert_eq!(throne.exits, vec!["5.6.7.8:443".to_string()]);
    }

    /// v0.9.59: `ss` without `-a` hides the LISTEN rows — the whole
    /// listener pipeline ran on an empty table in production while the
    /// unit tests injected LISTEN rows by hand and stayed green.
    #[test]
    fn ss_invocation_must_include_listening_sockets() {
        // ss packs its short flags into one combined argument.
        let flags = SS_ARGUMENTS.join("");
        for needed in ['H', 'n', 't', 'u', 'p', 'a'] {
            assert!(
                flags.contains(needed),
                "ss needs the -{needed} flag (invocation: {flags})"
            );
        }
    }

    /// v0.9.59: the field report's exact shape — a ROOT-run VPN client
    /// (Throne QT with TUN up). `ss -p` names only same-user sockets, so
    /// the engine's LISTEN row carries no process info: the /proc comm
    /// scan names the engine, the privileged inbound is attributed to
    /// it, the client row becomes a PROXY row naming its provider, and
    /// the engine's nameless accepted legs are dropped.
    #[test]
    fn root_run_proxy_engine_is_attributed_by_name() {
        let raw = [
            // throneqt (root) mixed inbound — ss shows no process info.
            "tcp LISTEN 0 0 127.0.0.1:2080 0.0.0.0:*",
            // brave through the proxy.
            "tcp ESTAB 0 0 127.0.0.1:51001 127.0.0.1:2080 users:((\"brave\",pid=60,fd=30))",
            // The engine's accepted half — likewise nameless.
            "tcp ESTAB 0 0 127.0.0.1:2080 127.0.0.1:51001",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let engine_hints = HashMap::from([("throneqt".to_string(), "4242".to_string())]);
        let tunnel_interfaces = vec!["throne-tun".to_string()];
        let listeners = local_listeners(
            &parsed,
            &HashSet::new(),
            None,
            &engine_hints,
            &tunnel_interfaces,
        );
        let listener = listeners.get("2080").unwrap();
        assert_eq!(listener.process, "throneqt");
        assert_eq!(listener.pid, "4242");
        assert!(listener.relay);
        assert!(listener.privileged);
        let tun_engines = HashSet::from(["throneqt".to_string()]);
        let mut rows: Vec<TrafficConnection> = parsed
            .into_iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .collect();
        let rows = classify_and_attribute(
            &mut rows,
            &listeners,
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &tun_engines,
            &InterfaceTopology::default(),
        )
        .rows;
        // ONE row — brave's — with the provider named; the engine's
        // nameless accepted leg is gone.
        assert_eq!(rows.len(), 1);
        let brave = &rows[0];
        assert_eq!(brave.process, "brave");
        assert_eq!(brave.route_class, RouteClass::Proxy);
        assert_eq!(brave.proxy_owner.as_deref(), Some("throneqt"));
        assert_eq!(brave.route, "PROXY (throneqt)");
        assert_eq!(
            brave.peer_app.as_ref().map(|peer| peer.process.as_str()),
            Some("throneqt")
        );
        assert_eq!(brave.proxy_source, ProxySourceKind::App);
    }

    /// v0.9.59: a privileged listener whose engine cannot be named — the
    /// TUN interface itself is the provider label ("brave → throne-tun")
    /// instead of a faceless "unknown".
    #[test]
    fn unnamed_listener_falls_back_to_the_tunnel_interface_name() {
        let raw = [
            "tcp LISTEN 0 0 127.0.0.1:2080 0.0.0.0:*",
            "tcp ESTAB 0 0 127.0.0.1:51001 127.0.0.1:2080 users:((\"brave\",pid=60,fd=30))",
            "tcp ESTAB 0 0 127.0.0.1:2080 127.0.0.1:51001",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(
            &parsed,
            &HashSet::new(),
            None,
            &HashMap::new(),
            &[String::from("throne-tun")],
        );
        assert_eq!(
            listeners.get("2080").map(|listener| listener.process.as_str()),
            Some("throne-tun")
        );
        assert!(listeners.get("2080").is_some_and(|listener| listener.relay));
        let mut rows: Vec<TrafficConnection> = parsed
            .into_iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .collect();
        let rows = classify_and_attribute(
            &mut rows,
            &listeners,
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            false,
            &HashSet::new(),
            &InterfaceTopology::default(),
        )
        .rows;
        assert_eq!(rows.len(), 1);
        let brave = &rows[0];
        assert_eq!(brave.route_class, RouteClass::Proxy);
        assert_eq!(brave.proxy_owner.as_deref(), Some("throne-tun"));
        assert_eq!(brave.route, "PROXY (throne-tun)");
    }

    /// v0.9.59: sockets into the wider loopback range stay LOCAL even
    /// while a tunnel is active — 127.0.0.53 (the resolver) must not
    /// read BYPASS through the device fallbacks.
    #[test]
    fn loopback_range_sockets_stay_local_while_a_tunnel_is_active() {
        let proxy = ProxyEndpoint::empty();
        let (class, _) = classify_with_device(
            "app",
            "127.0.0.53",
            "53",
            &proxy,
            &ProxyEndpoint::empty(),
            Some("lo".into()),
            true,
        );
        assert_eq!(class, RouteClass::Local);
        let (class, _) = classify_with_device(
            "app",
            "127.0.0.99",
            "7777",
            &proxy,
            &ProxyEndpoint::empty(),
            None,
            true,
        );
        assert_eq!(class, RouteClass::Local);
    }

    /// v0.9.59: the `dev` parser for `ip route` answers — including a
    /// custom VPN interface name.
    #[test]
    fn route_device_parser_reads_the_dev_token() {
        assert_eq!(
            parse_route_device("1.2.3.4 via 192.168.1.1 dev wlan0 src 192.168.1.2 metric 600")
                .as_deref(),
            Some("wlan0")
        );
        assert_eq!(
            parse_route_device("local 127.0.0.1 dev lo table local").as_deref(),
            Some("lo")
        );
        assert_eq!(
            parse_route_device("1.2.3.4 dev throne-tun table 500").as_deref(),
            Some("throne-tun")
        );
        assert_eq!(parse_route_device(""), None);
        assert_eq!(parse_route_device("1.2.3.4 via 192.168.1.1 metric 600"), None);
    }

    /// v0.9.59: the fallback picks the LOWEST-metric default route — with
    /// a full-tunnel VPN there are two default routes and the tunnel's
    /// carries the smaller metric, whichever order `ip` prints them in.
    #[test]
    fn lowest_metric_default_route_wins_the_fallback() {
        let two_defaults =
            "default via 192.168.1.1 dev wlan0 proto dhcp metric 600\ndefault via 10.10.10.1 dev throne-tun metric 50\n";
        assert_eq!(
            lowest_metric_default_device(two_defaults).as_deref(),
            Some("throne-tun")
        );
        let reversed =
            "default via 10.10.10.1 dev throne-tun metric 50\ndefault via 192.168.1.1 dev wlan0 proto dhcp metric 600\n";
        assert_eq!(
            lowest_metric_default_device(reversed).as_deref(),
            Some("throne-tun")
        );
        assert_eq!(
            lowest_metric_default_device("default via 1.2.3.4 dev eth0\n").as_deref(),
            Some("eth0")
        );
        assert_eq!(lowest_metric_default_device(""), None);
        assert_eq!(
            lowest_metric_default_device("192.168.1.0/24 dev wlan0 proto kernel scope link\n"),
            None
        );
    }

    /// v0.9.59: the policy-route parser — every table's TUN-riding
    /// routes, nothing else. The MAIN table's physical default, the
    /// broadcast/local bookkeeping and non-tunnel devices never enter
    /// the list; a custom-named tunnel and a fake-IP range do.
    #[test]
    fn policy_route_parser_collects_tunnel_routes_from_every_table() {
        let table_all = [
            "default via 192.168.1.1 dev wlan0 proto dhcp metric 600",
            "192.168.1.0/24 dev wlan0 proto kernel scope link src 192.168.1.2",
            "default dev throne-tun scope link table 1000",
            "0.0.0.0/1 dev throne-tun scope link table 1000",
            "128.0.0.0/1 dev throne-tun scope link table 1000",
            "198.18.0.0/15 dev sing-box table 3000",
            "1.2.3.4 via 192.168.1.1 dev wlan0 table 1000",
            "broadcast 192.168.1.255 dev wlan0 table local",
            "local 127.0.0.1 dev lo table local",
        ];
        let routes = parse_policy_routes(table_all.iter().map(|line| line.to_string()), false);
        let devices: Vec<&str> = routes
            .iter()
            .map(|route| route.device.as_str())
            .collect();
        assert_eq!(
            devices,
            vec!["throne-tun", "throne-tun", "throne-tun", "sing-box"]
        );
        // The longest prefix wins the policy match: a /1 outranks the
        // default only in prefix specificity — both say TUN anyway.
        let topology = InterfaceTopology {
            policy_routes: routes,
            ..Default::default()
        };
        assert_eq!(
            topology
                .policy_device_for(&"142.250.180.99".parse::<IpAddr>().unwrap())
                .as_deref(),
            Some("throne-tun")
        );
        assert_eq!(
            topology
                .policy_device_for(&"198.18.7.7".parse::<IpAddr>().unwrap())
                .as_deref(),
            Some("sing-box")
        );
        // IPv6 defaults parse with the v6 zero network.
        let v6_tables = ["default dev throne-tun table 1000"];
        let v6_routes = parse_policy_routes(v6_tables.iter().map(|l| l.to_string()), true);
        assert_eq!(
            topology_with(v6_routes)
                .policy_device_for(&"2606:4700::6810".parse::<IpAddr>().unwrap())
                .as_deref(),
            Some("throne-tun")
        );
    }

    fn topology_with(routes: Vec<PolicyRoute>) -> InterfaceTopology {
        InterfaceTopology {
            policy_routes: routes,
            ..Default::default()
        }
    }

    /// v0.9.59: the field report's core symptom, end to end — Throne QT
    /// in TUN mode with POLICY routing: the socket's own source address
    /// sits on wlan0 (the kernel picked it from the MAIN table at connect
    /// time), the per-destination lookup answers wlan0 (no fwmark), and
    /// yet the traffic rides throne-tun because a NON-MAIN table's
    /// default says so. The classifier must read TUN for internet
    /// destinations and keep the LAN on its physical route.
    #[test]
    fn policy_routed_full_tunnel_classifies_internet_rows_as_tun() {
        let raw = [
            // brave's socket: source address on wlan0, internet peer.
            "tcp ESTAB 0 0 192.168.1.2:51324 142.250.180.99:443 users:((\"brave\",pid=60,fd=30))",
            // A LAN peer — the printer on the same subnet.
            "tcp ESTAB 0 0 192.168.1.2:51325 192.168.1.10:9100 users:((\"brave\",pid=60,fd=31))",
        ];
        let parsed: Vec<TrafficConnection> = raw.iter().filter_map(|l| parse_ss_line(l)).collect();
        let listeners = local_listeners(&parsed, &HashSet::new(), None, &HashMap::new(), &[]);
        let topology = InterfaceTopology {
            interfaces: vec![InterfaceRoutes {
                name: "wlan0".to_string(),
                is_tun: false,
                prefixes: vec![("192.168.1.2".parse::<IpAddr>().unwrap(), 24)],
            }],
            default_v4: Some("wlan0".to_string()),
            default_v6: None,
            // throne-tun carries a NON-MAIN table's default — the signal
            // the per-socket evidence cannot see.
            policy_routes: vec![PolicyRoute {
                network: "0.0.0.0".parse::<IpAddr>().unwrap(),
                length: 0,
                device: "throne-tun".to_string(),
            }],
        };
        let mut rows: Vec<TrafficConnection> = parsed
            .into_iter()
            .filter(|row| row.state != "LISTEN" && !row.remote.starts_with('*'))
            .collect();
        let rows = classify_and_attribute(
            &mut rows,
            &listeners,
            &ProxyEndpoint::empty(),
            &ProxyEndpoint::empty(),
            &HashMap::new(),
            true,
            &HashSet::new(),
            &topology,
        )
        .rows;
        let internet = rows
            .iter()
            .find(|row| row.remote == "142.250.180.99:443")
            .unwrap();
        assert_eq!(internet.route_class, RouteClass::Tun);
        assert_eq!(internet.interface, "throne-tun");
        // The LAN peer keeps its physical route — BYPASS (tunnel in play,
        // wlan0 evidence), never TUN.
        let lan = rows.iter().find(|row| row.remote == "192.168.1.10:9100").unwrap();
        assert_eq!(lan.route_class, RouteClass::Bypass);
        assert_eq!(lan.interface, "wlan0");
    }

    /// v0.9.59: TIME-WAIT rows are kernel-owned bookkeeping — dropped at
    /// collection time so the unnamed aggregate cannot flood the table.
    #[test]
    fn time_wait_kernel_rows_are_dropped() {
        let row = parse_ss_line("tcp TIME-WAIT 0 0 127.0.0.1:51001 127.0.0.1:2080").unwrap();
        assert_eq!(row.state, "TIME-WAIT");
        assert_eq!(row.process, "unknown");
        // The collector's row filter (mirrored here) drops them.
        let kept = row.state != "LISTEN"
            && !row.remote.starts_with('*')
            && row.state != "TIME-WAIT";
        assert!(!kept, "TIME-WAIT rows must be dropped");
    }

    /// v0.9.59: the field report's custom-named TUN device — the
    /// device itself is the verdict, with or without the caller's flag.
    #[test]
    fn custom_named_tunnel_devices_classify_riders_as_tun() {
        let proxy = ProxyEndpoint::empty();
        let (class, interface) = classify_with_device(
            "brave",
            "142.250.180.99",
            "443",
            &proxy,
            &ProxyEndpoint::empty(),
            Some("throne-tun".into()),
            true,
        );
        assert_eq!(class, RouteClass::Tun);
        assert_eq!(interface, "throne-tun");
        let (class, _) = classify_with_device(
            "brave",
            "142.250.180.99",
            "443",
            &proxy,
            &ProxyEndpoint::empty(),
            Some("throne-tun".into()),
            false,
        );
        assert_eq!(class, RouteClass::Tun);
    }
}
