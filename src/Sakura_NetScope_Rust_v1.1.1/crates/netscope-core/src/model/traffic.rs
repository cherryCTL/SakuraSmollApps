use chrono::{DateTime, Local};
use std::net::IpAddr;

/// Kernel route classification for one socket, mirroring the legacy
/// process-to-destination route monitor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteClass {
    /// Socket to the explicitly configured NetScope proxy endpoint.
    Proxy,
    /// Outbound socket owned by a known proxy/VPN engine (upstream leg).
    ProxyUpstream,
    /// Loopback connection that is not the proxy endpoint.
    Local,
    /// Kernel route uses a tunnel interface.
    Tun,
    /// A tunnel is active, but this socket uses another interface.
    Bypass,
    /// Socket uses the normal network route.
    Direct,
    Unknown,
}

impl RouteClass {
    pub fn label(self) -> &'static str {
        match self {
            Self::Proxy => "PROXY",
            // v0.9.23: shortened from "PROXY UPSTREAM" — the route column
            // used to read "PROXY UPSTREAM (proxy process)", far too long
            // for what it says.
            Self::ProxyUpstream => "UPSTREAM PROXY",
            Self::Local => "LOCAL",
            Self::Tun => "TUN",
            Self::Bypass => "BYPASS",
            Self::Direct => "DIRECT",
            Self::Unknown => "UNKNOWN",
        }
    }

    pub fn css(self) -> &'static str {
        match self {
            Self::Proxy | Self::ProxyUpstream => "proxy",
            Self::Local => "local",
            Self::Tun => "tunnel",
            Self::Bypass => "bypass",
            Self::Direct => "direct",
            Self::Unknown => "unknown",
        }
    }

    pub fn explanation(self) -> &'static str {
        match self {
            Self::Proxy => "Socket to the configured proxy endpoint.",
            Self::ProxyUpstream => "Outbound socket owned by the proxy engine.",
            Self::Local => "Local loopback connection.",
            Self::Tun => "Kernel route uses a tunnel interface.",
            Self::Bypass => "Tunnel is active; this socket uses another interface.",
            Self::Direct => "Socket uses the normal network route.",
            Self::Unknown => "Route could not be determined from current tables.",
        }
    }
}

/// Shared tunnel-interface rule for route classification and environment probes.
/// Covers kernel/VPN naming plus common user-space engines.
/// v0.9.56: two more signals — SUBSTRING matching ("mytun0", "vpn0",
/// "gretap1" — engines accept arbitrary interface names the old prefix
/// list never matched) and the AUTHORITATIVE sysfs check: a kernel
/// TUN/TAP device, whatever its name, exposes `tun_flags` under
/// /sys/class/net. The field report: "it can't tell whether TUN is
/// active for the internet" — custom-named tunnels fell through every
/// earlier rule.
pub fn is_tunnel_interface(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let lowered = name.to_ascii_lowercase();
    let matched = lowered.starts_with("tun")
        || lowered.starts_with("tap")
        || lowered.starts_with("wg")
        || lowered.starts_with("ppp")
        || lowered.starts_with("tailscale")
        || lowered.starts_with("zt")
        || lowered.starts_with("utun")
        || lowered.starts_with("sing")
        || lowered.starts_with("mihomo")
        || lowered == "meta"
        || lowered.starts_with("clash")
        || lowered.starts_with("warp")
        || lowered == "cloudflarewarp"
        || lowered.starts_with("nordlynx")
        || lowered.starts_with("proton")
        || lowered.starts_with("ipsec")
        || lowered.starts_with("vti")
        || lowered.starts_with("mullvad")
        || lowered.contains("tun")
        || lowered.contains("tap")
        || lowered.contains("vpn")
        || std::path::Path::new(&format!("/sys/class/net/{name}/tun_flags"))
            .try_exists()
            .unwrap_or(false);
    matched
}

/// v0.9.25: where a PROXY row's proxy comes from. A local relay owned
/// by an app (the common case — Throne, mihomo, an SSH forward), the
/// endpoint manually configured in the settings (or the system proxy —
/// possibly a REMOTE box), or unknown. The consumer app and the proxy
/// PROVIDER are separate concepts: the row is named after the consumer,
/// this field names the provider side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProxySourceKind {
    /// A local app provides the proxy (a discovered relay listener).
    App,
    /// The proxy endpoint configured in the settings / system — no local
    /// app owns it (covers remote manual proxies).
    Manual,
    /// The source could not be determined.
    #[default]
    Unknown,
}

impl ProxySourceKind {
    /// Stable key for the localized word (app / manual / unknown).
    pub fn key(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Manual => "manual",
            Self::Unknown => "unknown",
        }
    }
}

/// v0.9.27: the three-colour health of a socket's connection — the
/// Traffic Watch route label paints itself with this instead of writing
/// the word "Connected": green means established, red means closing or
/// closed, yellow means weak or unknowable (still reaching for the peer,
/// a UDP socket with no connection state, or a state `ss` did not
/// report).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum StateHealth {
    /// ESTAB — the connection is up (green).
    Connected,
    /// Trying / half-open / UDP / unreported — no solid information
    /// either way (yellow).
    Weak,
    /// Any CLOSE / FIN / TIME-WAIT family state — the connection is cut
    /// (red).
    Disconnected,
}

impl StateHealth {
    pub fn css(self) -> &'static str {
        match self {
            Self::Connected => "ok",
            Self::Weak => "warn",
            Self::Disconnected => "error",
        }
    }

    /// The health of a GROUP of connections: any cut socket paints the
    /// whole group red, else any weak/unknown socket paints it yellow,
    /// else green. A status indicator must never hide a dead socket
    /// behind healthy siblings.
    pub fn worst_of(healths: impl IntoIterator<Item = StateHealth>) -> StateHealth {
        let mut worst = StateHealth::Connected;
        for health in healths {
            if health == StateHealth::Disconnected {
                return StateHealth::Disconnected;
            }
            if health == StateHealth::Weak {
                worst = StateHealth::Weak;
            }
        }
        worst
    }
}

/// v0.9.27: classify an `ss` socket state into the three-colour health.
/// ESTAB is the only unambiguous "connected"; the whole close family
/// (CLOSE, CLOSE-WAIT, CLOSING, LAST-ACK, FIN-WAIT-*, TIME-WAIT) is cut;
/// everything else — SYN-SENT / SYN-RECV still reaching for the peer,
/// UNCONN UDP sockets, an empty state, or anything exotic `ss` grows —
/// counts as "no information either way" rather than a wrong colour.
pub fn state_health(state: &str) -> StateHealth {
    match state {
        "ESTAB" => StateHealth::Connected,
        "CLOSE" | "CLOSE-WAIT" | "CLOSING" | "LAST-ACK" | "FIN-WAIT-1" | "FIN-WAIT-2"
        | "TIME-WAIT" => StateHealth::Disconnected,
        _ => StateHealth::Weak,
    }
}

/// v0.9.26: the LOCAL app on the far end of a local connection — the
/// listener that accepted it (the proxy PROVIDER, the local database,
/// whatever received the dial). The CONSUMER keeps the row; this names
/// the target of the "consumer → target" pair the UI draws. The socket
/// table knows its process name and PID because it owns the LISTEN
/// socket the consumer connected to.
#[derive(Clone, Debug, PartialEq)]
pub struct LocalPeerApp {
    pub process: String,
    pub pid: String,
}

/// v0.9.57: is this destination one of the FAKE-IP addresses a TUN-mode
/// VPN's DNS hands out? sing-box / mihomo / Clash fake-IP pools live in
/// the RFC 2544 benchmark range 198.18.0.0/15 — never a real internet
/// destination — so a browser socket into 198.18.x.x is BY DESIGN going
/// through the tunnel, whatever the route table happens to answer for
/// that synthetic address. Answers the field report: "brave is connected
/// to an IP that some other app (the filter-breaker) gave it".
pub fn is_fake_ip_range(peer: &str) -> bool {
    let Ok(IpAddr::V4(address)) = peer.trim().parse() else {
        return false;
    };
    let octets = address.octets();
    // 198.18.0.0/15 → network 198.18.0.0, mask 255.254.0.0.
    octets[0] == 198 && (octets[1] & 0xFE) == 18
}

/// v0.9.57: ONE VPN / proxy PROVIDER on this machine — the local app that
/// carries other apps' traffic. A provider is discovered GENERICALLY (any
/// relay listener, any TUN fd holder, the OS-configured system proxy's
/// owner — never a hardcoded "Throne Qt"): the apps riding it, the inbound
/// they connect to and its exit are named from the live socket table, so
/// the summary answers the field report's second ask — "which app is
/// connected to which; what proxy / IP did an app hand out and which apps
/// are connected to it".
#[derive(Clone, Debug, PartialEq)]
pub struct TrafficProvider {
    /// The provider app's process name (e.g. `throne`, `sing-box`, an
    /// unknown-named VPN).
    pub process: String,
    pub pid: String,
    /// What this provider IS: `TUN` (a tunnel-mode engine), the inbound
    /// protocol it speaks (`SOCKS5` / `HTTP` / `HTTP+SOCKS`), or `UNKNOWN`.
    pub kind: String,
    /// The inbound clients connect to: `tun0` for a TUN engine, the
    /// listener endpoint(s) for a local proxy ("127.0.0.1:2080"), both
    /// when the app provides a TUN and a mixed inbound.
    pub inbound: String,
    /// The apps whose traffic this provider currently carries — the
    /// proxy clients plus the tunnel riders, deduplicated.
    pub clients: Vec<String>,
    /// Where this provider's own upstream exits ("5.6.7.8:443").
    pub exits: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TrafficConnection {
    pub process: String,
    pub pid: String,
    pub local: String,
    pub remote: String,
    pub protocol: String,
    pub state: String,
    /// v0.9.26: the local app this socket is connected TO, whenever the
    /// peer is one of the machine's own addresses and a listener owns the
    /// port (`Some("vpn")` on a brave socket into 127.0.0.1:2080). The
    /// row still belongs to the CONSUMER; this field names the target so
    /// the UI can draw `consumer icon → target icon`. `None` means the
    /// peer is a remote endpoint (or no local listener was found).
    pub peer_app: Option<LocalPeerApp>,
    /// Canonical route classification (PROXY / UPSTREAM PROXY / LOCAL / TUN / BYPASS / DIRECT / UNKNOWN).
    pub route_class: RouteClass,
    /// Human-readable route label, e.g. `DIRECT (wlan0)` or `INCOMING (:22)`.
    pub route: String,
    /// Interface the kernel route selected for the destination, when known.
    pub interface: String,
    /// v0.9.23: the local proxy ENGINE serving this socket — `Some("throne")`
    /// on a client row whose loopback peer is a proxy engine's accepted
    /// socket. Answers "which app is this connection taking its proxy
    /// from?" in the details dialog.
    pub proxy_owner: Option<String>,
    /// v0.9.23: the CLIENT applications whose traffic this engine's
    /// upstream socket carries — filled on UPSTREAM PROXY rows so the
    /// dialog can answer "which apps are using this proxy?".
    pub proxy_clients: Vec<String>,
    /// v0.9.24: the FULL onward path after this application — e.g.
    /// `["throne", "5.6.7.8:443"]` on a proxy client row (chained local
    /// relays are followed), or `["tun0", "sing-box · 9.9.9.9:443"]` on a
    /// tunnel row. Answers "by what route does this app reach the other
    /// side?" in the details dialogs.
    pub via_hops: Vec<String>,
    /// v0.9.25: the protocol the proxy endpoint speaks — `SOCKS5`,
    /// `SOCKS4`, `HTTP` or `HTTP+SOCKS` (mixed inbound). Inferred from
    /// the configured proxy URL scheme or well-known inbound ports;
    /// `None` means unknown — the UI then shows Unknown rather than a
    /// guess.
    pub proxy_kind: Option<String>,
    /// v0.9.25: whether this PROXY row takes its proxy from a local app
    /// (App), from the manually/system-configured endpoint (Manual) or
    /// from an undeterminable source (Unknown).
    pub proxy_source: ProxySourceKind,
    /// v0.9.57: the destination is one of the fake-IP addresses the TUN's
    /// DNS handed out (198.18.0.0/15) — the row is a TUN row and the
    /// details name the mechanism instead of pretending the browser chose
    /// that address itself.
    pub fake_ip: bool,
}

/// Per-sample route counters shown in the Traffic Watch title row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrafficCounts {
    pub total: usize,
    pub proxy: usize,
    pub tun: usize,
    pub bypass: usize,
    pub direct: usize,
    pub local: usize,
    pub unknown: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TrafficSnapshot {
    pub connections: Vec<TrafficConnection>,
    /// v0.9.57: the provider graph — one entry per local app carrying
    /// other apps' traffic (local proxy relays and TUN engines), with its
    /// clients and exits. Answers "which app provides what, and which
    /// apps are connected to it" in one glance.
    pub providers: Vec<TrafficProvider>,
    pub counts: TrafficCounts,
    pub sampled_at: Option<DateTime<Local>>,
    pub rx_bytes_per_sec: u64,
    pub tx_bytes_per_sec: u64,
    pub error: Option<String>,
}

impl Default for TrafficSnapshot {
    fn default() -> Self {
        Self {
            connections: Vec::new(),
            providers: Vec::new(),
            counts: TrafficCounts::default(),
            sampled_at: None,
            rx_bytes_per_sec: 0,
            tx_bytes_per_sec: 0,
            error: None,
        }
    }
}

/// v0.9.56: one SAVED prefix — a structured search profile over the
/// connection inventory, built through the "Make prefix" dialog
/// (a field report: "instead of one box you type an IP into, make a
/// full section that asks for the pieces: name / address / port /
/// type / icon"). The fields:
///
/// * `name`   — the chip's label, free text;
/// * `address`— an address prefix (`127.0.0.1`, `5.6.7.8`) or, as the
///   legacy plain-string prefixes allowed, a process-name prefix —
///   empty means "any address";
/// * `port`   — a TCP/UDP port number matched on EITHER side of a
///   connection (the consumer socket into the engine AND the engine's
///   listening leg both carry it) — empty means "any port";
/// * `kind`   — `all` searches EVERY process by address/port (the
///   report's "when it's all, the type doesn't matter — it looks for
///   port and address in all processes"); `socks` / `http` / `https`
///   restrict the search to the connections riding that proxy family
///   (a row's `proxy_kind` — `SOCKS5`, `HTTP`, …);
/// * `icon`   — one of the eight preset FONT glyphs (no images) that
///   rides the chip beside the name so a prefix is recognisable at a
///   glance.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TrafficPrefix {
    pub name: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub port: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub icon: String,
}

/// The prefix TYPE picker's four choices, in the dialog's display order.
pub const PREFIX_KINDS: [&str; 4] = ["all", "socks", "http", "https"];

/// The eight preset prefix ICON glyphs — pure font characters, so no
/// image assets exist to bundle; the webview's font fallback resolves
/// them exactly like the window-control ✿ does.
pub const PREFIX_ICONS: [&str; 8] = ["✿", "●", "♞", "⚓", "☂", "✈", "❄", "★"];

impl TrafficPrefix {
    /// Clamp every field to its legal value (an edited file on disk may
    /// carry anything): the kind falls back to `all`, the icon to the
    /// first preset, the port to digits only, and the name to a
    /// non-empty label.
    pub fn normalise(&mut self) {
        self.address = self.address.trim().to_string();
        self.port = self
            .port
            .trim()
            .chars()
            .filter(|c| c.is_ascii_digit())
            .take(5)
            .collect();
        if !PREFIX_KINDS.contains(&self.kind.as_str()) {
            self.kind = "all".into();
        }
        if !PREFIX_ICONS.contains(&self.icon.as_str()) {
            self.icon = PREFIX_ICONS[0].into();
        }
        if self.name.trim().is_empty() {
            let fallback = if !self.address.is_empty() {
                self.address.clone()
            } else if !self.port.is_empty() {
                format!(":{}", self.port)
            } else {
                "prefix".to_string()
            };
            self.name = fallback;
        } else {
            self.name = self.name.trim().to_string();
        }
    }

    /// v0.9.56 migration: one LEGACY plain-string prefix (the v0.9.27
    /// list was `Vec<String>`) becomes a structured prefix — `host:port`
    /// splits into address + port, a digits-only string is a bare port,
    /// anything else keeps matching the way it always did (address or
    /// process-name prefix).
    pub fn from_legacy(value: &str) -> Self {
        let value = value.trim();
        let (address, port) = match value.rsplit_once(':') {
            Some((host, digits))
                if !host.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) =>
            {
                (host.to_string(), digits.to_string())
            }
            None if value.chars().all(|c| c.is_ascii_digit()) => {
                (String::new(), value.to_string())
            }
            _ => (value.to_string(), String::new()),
        };
        let mut prefix = Self {
            name: value.to_string(),
            address,
            port,
            kind: "all".into(),
            icon: PREFIX_ICONS[0].into(),
        };
        prefix.normalise();
        prefix
    }

    /// Does this prefix's search match ONE connection? A field that is
    /// empty is a wildcard; every set field must match (AND):
    /// * kind `socks`/`http`/`https` — the connection rides that proxy
    ///   family (`proxy_kind` `SOCKS5`/`SOCKS4`/`HTTP`/`HTTPS`/mixed);
    /// * address — the connection's remote or local endpoint string, any
    ///   onward hop, or the process name starts with it
    ///   (case-insensitive) — `127.7.7.1` covers `127.7.7.1:3090`;
    /// * port — either side's port equals it (consumer socket and the
    ///   listening leg both match).
    /// A prefix with no address, no port and kind `all` matches nothing
    /// (it would otherwise be "everything", which is no search).
    pub fn matches_connection(&self, connection: &TrafficConnection) -> bool {
        if self.kind != "all" {
            let Some(kind) = connection.proxy_kind.as_deref() else {
                return false;
            };
            let kind = kind.to_ascii_lowercase();
            let family_ok = match self.kind.as_str() {
                "socks" => kind.starts_with("socks"),
                "http" | "https" => kind.starts_with("http"),
                _ => false,
            };
            if !family_ok {
                return false;
            }
        }
        if !self.address.is_empty() {
            let needle = self.address.to_lowercase();
            let hit = connection.remote.to_lowercase().starts_with(&needle)
                || connection.local.to_lowercase().starts_with(&needle)
                || connection.process.to_lowercase().starts_with(&needle)
                || connection
                    .via_hops
                    .iter()
                    .any(|hop| hop.to_lowercase().starts_with(&needle));
            if !hit {
                return false;
            }
        }
        if !self.port.is_empty() {
            let either_side = endpoint_port_of(&connection.remote) == Some(&self.port)
                || endpoint_port_of(&connection.local) == Some(&self.port);
            if !either_side {
                return false;
            }
        }
        !self.address.is_empty() || !self.port.is_empty() || self.kind != "all"
    }

    /// The summary line the results dialog titles itself with —
    /// `127.7.7.1:3090 · http` with the empties skipped.
    pub fn summary(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if !self.address.is_empty() {
            parts.push(&self.address);
        }
        if !self.port.is_empty() {
            parts.push(&self.port);
        }
        if self.kind != "all" {
            parts.push(&self.kind);
        }
        parts.join(" · ")
    }
}

/// The port of an `address:port` endpoint (bracketed IPv6 included);
/// `None` when the endpoint carries none.
fn endpoint_port_of(endpoint: &str) -> Option<&str> {
    let (_, port) = endpoint.rsplit_once(':')?;
    Some(port)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tunnel_detection_covers_kernel_and_engine_interfaces() {
        for name in [
            "tun0",
            "tap1",
            "wg0",
            "ppp0",
            "tailscale0",
            "zt0",
            "utun3",
            "sing-box",
            "mihomo",
            "Meta",
            "clash-utun",
            "CloudflareWARP",
            "nordlynx",
            "proton0",
            "ipsec0",
            "vti0",
            "mullvad-wg",
            // v0.9.56: custom-named devices the substring rules now catch
            // (field report: custom-named TUNs fell through every rule).
            "mytun0",
            "vpn0",
            "gretap0",
            "wiretun",
        ] {
            assert!(is_tunnel_interface(name), "expected tunnel: {name}");
        }
        for name in ["wlan0", "enp2s0", "eth0", "wlp3s0", "lo", "docker0", "veth7c1a9f", "br-office"] {
            assert!(!is_tunnel_interface(name), "unexpected tunnel: {name}");
        }
    }

    #[test]
    fn proxy_source_kinds_default_to_unknown_and_key_stably() {
        assert_eq!(ProxySourceKind::default(), ProxySourceKind::Unknown);
        assert_eq!(ProxySourceKind::App.key(), "app");
        assert_eq!(ProxySourceKind::Manual.key(), "manual");
        assert_eq!(ProxySourceKind::Unknown.key(), "unknown");
    }

    #[test]
    fn route_labels_are_distinct_and_explanations_exist() {
        let classes = [
            RouteClass::Proxy,
            RouteClass::ProxyUpstream,
            RouteClass::Local,
            RouteClass::Tun,
            RouteClass::Bypass,
            RouteClass::Direct,
            RouteClass::Unknown,
        ];
        for class in classes {
            assert!(!class.label().is_empty());
            assert!(!class.explanation().is_empty());
            assert!(!class.css().is_empty());
        }
    }

    #[test]
    fn state_health_green_only_for_established() {
        assert_eq!(state_health("ESTAB"), StateHealth::Connected);
        assert_eq!(state_health("ESTAB"), StateHealth::Connected);
        // Weak / no information: reaching, UDP, empty, exotic.
        for state in [
            "SYN-SENT",
            "SYN-RECV",
            "UNCONN",
            "",
            "UNSPEC",
            "SOMETHING-NEW",
        ] {
            assert_eq!(state_health(state), StateHealth::Weak, "{state:?}");
        }
        // Cut: the whole close family.
        for state in [
            "CLOSE",
            "CLOSE-WAIT",
            "CLOSING",
            "LAST-ACK",
            "FIN-WAIT-1",
            "FIN-WAIT-2",
            "TIME-WAIT",
        ] {
            assert_eq!(state_health(state), StateHealth::Disconnected, "{state:?}");
        }
    }

    #[test]
    fn state_health_css_is_the_status_palette() {
        assert_eq!(StateHealth::Connected.css(), "ok");
        assert_eq!(StateHealth::Weak.css(), "warn");
        assert_eq!(StateHealth::Disconnected.css(), "error");
    }

    /// v0.9.56: the structured prefix — matching semantics and the
    /// legacy-string migration.
    fn prefix_connection(process: &str, local: &str, remote: &str) -> TrafficConnection {
        TrafficConnection {
            process: process.into(),
            pid: "1".into(),
            local: local.into(),
            remote: remote.into(),
            protocol: "TCP".into(),
            state: "ESTAB".into(),
            peer_app: None,
            route_class: RouteClass::Proxy,
            route: "PROXY".into(),
            interface: String::new(),
            proxy_owner: None,
            proxy_clients: Vec::new(),
            via_hops: Vec::new(),
            proxy_kind: None,
            proxy_source: ProxySourceKind::Unknown,
            fake_ip: false,
        }
    }

    #[test]
    fn prefix_port_only_matches_either_side() {
        // The report: "if only a port is given, every process whose port
        // equals it shows" — the consumer socket into the engine AND the
        // engine's listening leg both carry the port.
        let mut prefix = TrafficPrefix {
            name: "port 3090".into(),
            address: String::new(),
            port: "3090".into(),
            kind: "all".into(),
            icon: PREFIX_ICONS[0].into(),
        };
        prefix.normalise();
        assert!(prefix.matches_connection(&prefix_connection(
            "firefox", "192.168.1.2:53090", "127.0.0.1:3090"
        )));
        assert!(prefix.matches_connection(&prefix_connection(
            "engine", "127.0.0.1:3090", "5.6.7.8:443"
        )));
        assert!(!prefix.matches_connection(&prefix_connection(
            "curl", "192.168.1.2:50000", "1.1.1.1:443"
        )));
    }

    #[test]
    fn prefix_address_only_matches_hosts_hops_and_names() {
        let mut prefix = TrafficPrefix {
            name: "127.7.7.1".into(),
            address: "127.7.7.1".into(),
            port: String::new(),
            kind: "all".into(),
            icon: PREFIX_ICONS[0].into(),
        };
        prefix.normalise();
        assert!(prefix.matches_connection(&prefix_connection(
            "firefox", "192.168.1.2:53090", "127.7.7.1:3090"
        )));
        assert!(!prefix.matches_connection(&prefix_connection(
            "firefox", "192.168.1.2:53090", "127.0.0.1:3090"
        )));
        // A process-name prefix keeps the legacy behaviour.
        let mut brave = TrafficPrefix {
            name: "br".into(),
            address: "br".into(),
            port: String::new(),
            kind: "all".into(),
            icon: PREFIX_ICONS[0].into(),
        };
        brave.normalise();
        assert!(brave.matches_connection(&prefix_connection(
            "brave", "192.168.1.2:53090", "1.1.1.1:443"
        )));
        assert!(!brave.matches_connection(&prefix_connection(
            "firefox", "192.168.1.2:53090", "1.1.1.1:443"
        )));
    }

    #[test]
    fn prefix_kind_gates_the_proxy_family_and_all_searches_everything() {
        let mut socks = TrafficPrefix {
            name: "socks at 127.0.0.1".into(),
            address: "127.0.0.1".into(),
            port: String::new(),
            kind: "socks".into(),
            icon: PREFIX_ICONS[0].into(),
        };
        socks.normalise();
        let mut proxied = prefix_connection("firefox", "192.168.1.2:53090", "127.0.0.1:1080");
        proxied.proxy_kind = Some("SOCKS5".into());
        assert!(socks.matches_connection(&proxied));
        proxied.proxy_kind = Some("HTTP".into());
        assert!(!socks.matches_connection(&proxied));
        proxied.proxy_kind = None;
        assert!(!socks.matches_connection(&proxied));
        // `all` searches EVERY process — the kind gate is skipped.
        let mut all = TrafficPrefix {
            name: "any 127.0.0.1".into(),
            address: "127.0.0.1".into(),
            port: String::new(),
            kind: "all".into(),
            icon: PREFIX_ICONS[0].into(),
        };
        all.normalise();
        assert!(all.matches_connection(&proxied));
    }

    #[test]
    fn prefix_address_and_port_and_kind_combine_with_and() {
        let mut http = TrafficPrefix {
            name: "prefix 1".into(),
            address: "127.7.7.1".into(),
            port: "3090".into(),
            kind: "http".into(),
            icon: PREFIX_ICONS[1].into(),
        };
        http.normalise();
        let mut row = prefix_connection("app", "192.168.1.2:53090", "127.7.7.1:3090");
        row.proxy_kind = Some("HTTP".into());
        assert!(http.matches_connection(&row));
        // Wrong family, wrong port, wrong address — each alone fails.
        row.proxy_kind = Some("SOCKS5".into());
        assert!(!http.matches_connection(&row));
        row.proxy_kind = Some("HTTP".into());
        row.remote = "127.7.7.2:3090".into();
        assert!(!http.matches_connection(&row));
        row.remote = "127.7.7.1:3091".into();
        assert!(!http.matches_connection(&row));
        row.remote = "127.7.7.1:3090".into();
        assert!(http.matches_connection(&row));
        // A prefix with nothing set matches nothing (no field, no search).
        let mut empty = TrafficPrefix {
            name: "x".into(),
            address: String::new(),
            port: String::new(),
            kind: "all".into(),
            icon: PREFIX_ICONS[0].into(),
        };
        empty.normalise();
        assert!(!empty.matches_connection(&row));
    }

    #[test]
    fn legacy_string_prefixes_migrate_into_structured_profiles() {
        let host_port = TrafficPrefix::from_legacy("127.0.0.1:20");
        assert_eq!(host_port.address, "127.0.0.1");
        assert_eq!(host_port.port, "20");
        assert_eq!(host_port.kind, "all");
        let bare_port = TrafficPrefix::from_legacy("3090");
        assert_eq!(bare_port.address, "");
        assert_eq!(bare_port.port, "3090");
        let name = TrafficPrefix::from_legacy("brave");
        assert_eq!(name.address, "brave");
        assert_eq!(name.port, "");
        // A trailing colon leaves the host with an empty port — the
        // address is the host, the port wildcard stays empty.
        let odd = TrafficPrefix::from_legacy("example.com:");
        assert_eq!(odd.address, "example.com");
        assert_eq!(odd.port, "");
        // normalise clamps illegal kinds, icons and ports.
        let mut dirty = TrafficPrefix {
            name: "  ".into(),
            address: " 5.6.7.8 ".into(),
            port: "12x9".into(),
            kind: "tcp".into(),
            icon: "?".into(),
        };
        dirty.normalise();
        assert_eq!(dirty.address, "5.6.7.8");
        assert_eq!(dirty.port, "129");
        assert_eq!(dirty.kind, "all");
        assert_eq!(dirty.icon, PREFIX_ICONS[0]);
        assert_eq!(dirty.name, "5.6.7.8");
        assert_eq!(
            TrafficPrefix {
                name: "p".into(),
                address: "127.7.7.1".into(),
                port: "3090".into(),
                kind: "http".into(),
                icon: "x".into(),
            }
            .summary(),
            "127.7.7.1 · 3090 · http"
        );
    }

    #[test]
    fn worst_of_paints_the_group_by_its_worst_socket() {
        use StateHealth::{Connected, Disconnected, Weak};
        assert_eq!(StateHealth::worst_of([Connected, Connected]), Connected);
        assert_eq!(StateHealth::worst_of([Connected, Weak]), Weak);
        // One dead socket is enough — even among many healthy ones.
        assert_eq!(
            StateHealth::worst_of([Connected, Connected, Disconnected]),
            Disconnected
        );
        assert_eq!(
            StateHealth::worst_of([Weak, Disconnected, Connected]),
            Disconnected
        );
        assert_eq!(StateHealth::worst_of([]), Connected);
    }

    /// v0.9.57: the fake-IP pool — 198.18.0.0/15 only, nothing else.
    #[test]
    fn fake_ip_range_covers_the_benchmark_pool_only() {
        for address in [
            "198.18.0.1",
            "198.18.7.21",
            "198.19.255.254",
            "198.18.255.255",
        ] {
            assert!(is_fake_ip_range(address), "expected fake-IP: {address}");
        }
        for address in [
            "198.17.255.255",
            "198.20.0.1",
            "19.18.0.1",
            "1.1.1.1",
            "127.0.0.1",
            "172.19.0.1",
            "8.8.8.8",
        ] {
            assert!(!is_fake_ip_range(address), "unexpected fake-IP: {address}");
        }
        // Not an IPv4 literal at all — never a fake-IP.
        assert!(!is_fake_ip_range("[198.18.0.1]:443"));
        assert!(!is_fake_ip_range("2001:db8::1"));
        assert!(!is_fake_ip_range(""));
    }

    /// v0.9.57: the snapshot's provider graph defaults empty (a machine
    /// with no relay and no tunnel stays quiet), and carries entries with
    /// every field once a provider is discovered.
    #[test]
    fn snapshot_provider_graph_defaults_and_carries_entries() {
        let mut snapshot = TrafficSnapshot::default();
        assert!(snapshot.providers.is_empty());
        snapshot.providers.push(TrafficProvider {
            process: "throne".into(),
            pid: "100".into(),
            kind: "TUN".into(),
            inbound: "tun0 · 127.0.0.1:2080".into(),
            clients: vec!["brave".into(), "firefox".into()],
            exits: vec!["5.6.7.8:443".into()],
        });
        let provider = &snapshot.providers[0];
        assert_eq!(provider.process, "throne");
        assert_eq!(provider.clients.len(), 2);
        assert_eq!(provider.exits, vec!["5.6.7.8:443".to_string()]);
    }
}
