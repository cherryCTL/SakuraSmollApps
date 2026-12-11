//! Traffic Watch usage measurement: per-process TCP byte deltas from the
//! moment the user starts a measurement session.
//!
//! The kernel exposes cumulative per-socket byte counters through `ss -i`
//! (`bytes_acked` / `bytes_received`, from `tcp_info`). A measurement
//! session samples those totals once at start and again every second
//! while it runs; the live usage is the ACCUMULATION of the consecutive
//! samples' per-socket INCREMENTS.
//!
//! v0.9.60: the sample is keyed PER SOCKET — the (process, local, peer)
//! triple the ss table prints on the socket row — and only aggregated to
//! per-PROCESS totals when the increments are folded into the session.
//! The retired v0.9.56 walk keyed per process NAME: one process that
//! replaced its sockets (a 5000-byte socket closing while a fresh one
//! climbed from zero) starved at zero — the name's total had fallen, so
//! the fresh socket's growth stayed below the retired total's shadow for
//! the whole climb. A socket's kernel counters are monotonic until it
//! closes, so per-socket keying is exact: a fresh socket contributes the
//! moment it grows, and a transient miss of one socket can never
//! re-count a whole process's history (the name-keyed rule did — the
//! first tick after a miss re-added the process's entire current total).
//! The session-start sample seeds every pre-existing socket, so a
//! long-lived socket's historical bytes are never re-counted either.
//!
//! Two limits are inherent to the socket-table approach and are accepted
//! on purpose (a packet-capture alternative would need root): a socket's
//! final bytes between two samples vanish with it, and UDP sockets carry
//! no byte counters at all. Loopback peers are excluded so a local proxy
//! leg does not count as "internet usage" for both endpoints.

use std::{
    collections::HashMap,
    net::IpAddr,
    path::{Path, PathBuf},
    process::Stdio,
};

use serde::{Deserialize, Serialize};
use tokio::{process::Command, time::timeout};

use crate::persistence::AppPaths;

/// The persisted usage ledger file (JSON, beside the other app state).
pub fn usage_ledger_file() -> PathBuf {
    AppPaths::discover().usage_ledger_file()
}

/// v0.9.60: one usage sample, keyed PER SOCKET — the (process, local,
/// peer) triple the ss table prints on the socket row. A TCP socket's
/// (local, peer) pair is unique in one table, so the triple identifies
/// exactly one socket of one process; several PIDs of one process name
/// (the dropdown sub-rows in the Traffic Watch table) key separately,
/// and their increments are summed when the session map is built.
pub type UsageSample = HashMap<(String, String, String), u64>;

/// Take one per-socket sample of the cumulative TCP socket byte totals,
/// keyed by (process, local, peer); the value is
/// `bytes_acked + bytes_received` (falling back to `bytes_sent` when the
/// kernel reports no acked figure).
pub async fn sample_process_usage() -> UsageSample {
    let mut command = Command::new("ss");
    command
        .args(["-Hntip"])
        .kill_on_drop(true)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let output = match timeout(std::time::Duration::from_secs(4), command.output()).await {
        Ok(Ok(output)) if output.status.success() => output,
        _ => return HashMap::new(),
    };
    parse_usage_sample(&String::from_utf8_lossy(&output.stdout))
}

/// Parse `ss -Hntip` output into per-socket byte totals. Socket rows and
/// their continuation info rows (leading whitespace) are joined; sockets
/// without process ownership or with loopback peers are skipped.
pub fn parse_usage_sample(raw: &str) -> UsageSample {
    let mut sockets: UsageSample = HashMap::new();
    // The socket row's identity, waiting for its info continuation.
    let mut pending: Option<(String, String, String)> = None; // (process, local, peer)
    // v0.9.56: the retired 600-line cap silently truncated busy proxy
    // systems — `ss -Hntip` easily prints thousands of socket+info line
    // pairs there, and whichever sockets happened to fall inside the
    // window CHANGED every tick, so consecutive samples compared
    // different socket sets and produced nonsense deltas. The cap now
    // effectively parses the whole table (80_000 lines ≈ 40_000 sockets,
    // far past any real socket count) while still bounding a pathological
    // stream.
    for line in raw.lines().take(80_000) {
        if line.starts_with(char::is_whitespace) {
            // Info continuation of the previous socket row: its byte
            // counters become that socket's sample entry.
            if let Some(socket) = pending.take() {
                if !is_loopback_peer(&socket.2) {
                    if let Some(bytes) = info_line_bytes(line) {
                        // A TCP socket's (process, local, peer) triple is
                        // unique in one table — INSERT, never accumulate
                        // (the old per-process `+=` fold would double any
                        // row the table happened to print twice).
                        sockets.insert(socket, bytes);
                    }
                }
            }
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        // Find the users:(…) column; the two fields before it are the local
        // and peer endpoints regardless of the ss build's column set.
        let Some(users_index) = parts.iter().position(|part| part.starts_with("users:(")) else {
            pending = None;
            continue;
        };
        if users_index < 2 {
            pending = None;
            continue;
        }
        let peer = parts[users_index - 1].to_string();
        let local = parts[users_index - 2].to_string();
        let Some(process) = first_quoted(parts[users_index]) else {
            pending = None;
            continue;
        };
        pending = Some((process, local, peer));
    }
    sockets
}

/// `bytes_acked + bytes_received` from one `ss -i` info continuation line,
/// falling back to `bytes_sent` alone when the acked counter is missing.
fn info_line_bytes(line: &str) -> Option<u64> {
    let mut acked: Option<u64> = None;
    let mut received: Option<u64> = None;
    let mut sent: Option<u64> = None;
    for token in line.split_whitespace() {
        let Some((key, value)) = token.split_once(':') else {
            continue;
        };
        let parsed = value.parse::<u64>().ok();
        match key {
            "bytes_acked" => acked = parsed,
            "bytes_received" => received = parsed,
            "bytes_sent" => sent = parsed,
            _ => {}
        }
    }
    if acked.is_none() && received.is_none() {
        // Old kernels expose only bytes_sent.
        return sent;
    }
    Some(acked.unwrap_or(0).saturating_add(received.unwrap_or(0)))
}

/// The first double-quoted string inside a `users:((…))` column — the
/// process name, matching the shared traffic collector's parsing.
fn first_quoted(column: &str) -> Option<String> {
    let start = column.find('"')? + 1;
    let remainder = &column[start..];
    let end = remainder.find('"')?;
    let name = &remainder[..end];
    (!name.is_empty()).then(|| name.to_string())
}

/// True when the peer endpoint is loopback (`127.x`, `::1`) — local proxy
/// legs and other same-machine traffic are not internet usage.
fn is_loopback_peer(peer: &str) -> bool {
    let host = peer
        .rsplit_once(':')
        .map(|(host, _)| host)
        .unwrap_or(peer)
        .trim_start_matches('[')
        .trim_end_matches(']');
    match host.parse::<IpAddr>() {
        Ok(address) => address.is_loopback(),
        Err(_) => host == "localhost",
    }
}

/// v0.9.60: the per-tick usage INCREMENTS of the current per-SOCKET
/// sample against the PREVIOUS one, aggregated per process NAME (the
/// session map the table's main rows read stays per process). Every
/// socket contributes `current.saturating_sub(previous)` — a socket's
/// kernel counters are monotonic, so the step is exact; a socket the
/// previous tick did not see was born since that tick, so its FULL
/// current total belongs to this session (the session-start sample seeds
/// every pre-existing socket, so a long-lived socket's historical bytes
/// can never be re-counted). A socket missing from the current sample
/// contributes nothing — its final bytes between the last two samples
/// vanish with it (the accepted socket-table limitation).
pub fn usage_increments(
    current: &UsageSample,
    previous: &UsageSample,
) -> HashMap<String, u64> {
    let mut per_process: HashMap<String, u64> = HashMap::new();
    for (socket, bytes) in current {
        let step = bytes.saturating_sub(previous.get(socket).copied().unwrap_or(0));
        if step > 0 {
            // The socket's own process — every socket (every dropdown
            // sub-row, every PID) of one process name folds into that
            // process's single session number.
            *per_process.entry(socket.0.clone()).or_insert(0) += step;
        }
    }
    per_process
}

/// v0.9.56: fold one tick's increments into the running session map —
/// ADDITIVE, not max: each tick's increments are already monotonic per
/// process (saturating), so adding them keeps the session strictly
/// growing while a process that replaced its sockets keeps accruing
/// (the retired max-fold froze such a process at its pre-reset peak
/// and the baseline-delta below it starved it at zero). Processes
/// absent from the current sample keep their accumulated value.
pub fn usage_session_accumulate(
    session: &HashMap<String, u64>,
    increments: HashMap<String, u64>,
) -> HashMap<String, u64> {
    let mut merged = session.clone();
    for (process, bytes) in increments {
        *merged.entry(process).or_insert(0) += bytes;
    }
    merged
}

/// The on-disk usage ledger: lifetime per-process totals across every
/// completed measurement session, plus the most recent completed session.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UsageLedger {
    #[serde(default)]
    pub lifetime: HashMap<String, u64>,
    #[serde(default)]
    pub last_session: HashMap<String, u64>,
}

impl UsageLedger {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let raw = serde_json::to_string_pretty(self)
            .map_err(|error| std::io::Error::other(error.to_string()))?;
        crate::persistence::atomic_write(path, raw.as_bytes(), Some(0o600))
            .map_err(|error| std::io::Error::other(error.to_string()))
    }

    /// Commit one completed session: it becomes the last session and adds
    /// into the lifetime totals.
    pub fn commit(&mut self, session: &HashMap<String, u64>) {
        self.last_session = session.clone();
        for (process, bytes) in session {
            *self.lifetime.entry(process.clone()).or_insert(0) += bytes;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIREFOX_ROW: &str = "ESTAB 0      0               192.168.1.2:51324     1.1.1.1:443 users:((\"firefox\",pid=4242,fd=81))";
    const FIREFOX_INFO: &str = "\t cubic wscale:7,7 rto:364 rtt:1.2/0.6 ato:40 mss:1448 cwnd:10 bytes_sent:900 bytes_acked:1000 bytes_received:250 segs_out:11 segs_in:12";

    fn socket(process: &str, local: &str, peer: &str) -> (String, String, String) {
        (process.to_string(), local.to_string(), peer.to_string())
    }

    #[test]
    fn parse_keys_each_socket_and_skips_loopback() {
        let raw = [
            FIREFOX_ROW,
            FIREFOX_INFO,
            "ESTAB 0 0 192.168.1.2:51325 127.0.0.1:7890 users:((\"thrones\",pid=7,fd=9))",
            "\t cubic wscale:6,7 bytes_acked:999999 bytes_received:999999",
            "ESTAB 0 0 10.0.0.2:53 8.8.8.8:53 users:((\"dnsmasq\",pid=99,fd=6))",
            "\t cubic wscale:6,7 bytes_acked:40 bytes_received:60",
            "ESTAB 0 0 10.0.0.2:44444 2.2.2.2:443",
            "\t cubic wscale:6,7 bytes_acked:5000 bytes_received:5000",
        ]
        .join("\n");
        let sockets = parse_usage_sample(&raw);
        assert_eq!(
            sockets.get(&socket("firefox", "192.168.1.2:51324", "1.1.1.1:443")),
            Some(&1250)
        );
        assert_eq!(
            sockets.get(&socket("dnsmasq", "10.0.0.2:53", "8.8.8.8:53")),
            Some(&100)
        );
        // The loopback proxy leg never counts and the ownerless row is
        // skipped entirely.
        assert!(!sockets.values().any(|bytes| *bytes == 1_999_998));
        assert_eq!(sockets.len(), 2);
    }

    #[test]
    fn info_line_falls_back_to_bytes_sent() {
        assert_eq!(info_line_bytes("\t cubic bytes_sent:777"), Some(777));
        assert_eq!(info_line_bytes("\t cubic"), None);
        assert_eq!(
            info_line_bytes("\t bytes_acked:10 bytes_received:5"),
            Some(15)
        );
    }

    #[test]
    fn loopback_peers_are_detected_for_both_families() {
        assert!(is_loopback_peer("127.0.0.1:7890"));
        assert!(is_loopback_peer("[::1]:7890"));
        assert!(!is_loopback_peer("1.1.1.1:443"));
        assert!(!is_loopback_peer("[2001:db8::1]:443"));
    }

    #[test]
    fn per_socket_increments_survive_socket_replacement() {
        // v0.9.60 regression: the v0.9.56 per-NAME totals starved a
        // process that replaced its sockets — a 5000-byte socket closed
        // while a fresh one climbed to 700, and the NAME delta read 0
        // (700 < the retired 5000 shadow). Per-SOCKET keying sees the
        // fresh socket's 700 the very tick it appears.
        let previous: UsageSample = HashMap::from([(
            socket("app", "10.0.0.2:1111", "1.1.1.1:443"),
            5000u64,
        )]);
        let current: UsageSample = HashMap::from([(
            socket("app", "10.0.0.2:2222", "1.1.1.1:443"),
            700u64,
        )]);
        let increments = usage_increments(&current, &previous);
        assert_eq!(increments.get("app"), Some(&700));
        // And the accumulate keeps growing from there.
        let session = usage_session_accumulate(
            &HashMap::new(),
            usage_increments(&current, &previous),
        );
        let grown: UsageSample = HashMap::from([(
            socket("app", "10.0.0.2:2222", "1.1.1.1:443"),
            1400u64,
        )]);
        let session = usage_session_accumulate(
            &session,
            usage_increments(&grown, &current),
        );
        assert_eq!(session.get("app"), Some(&1400));
    }

    #[test]
    fn increments_aggregate_every_socket_of_one_process() {
        // Two sockets of ONE process (the dropdown sub-rows — different
        // local ports, same process): the process's increment is the SUM
        // over both, which is exactly what the main row's chip shows.
        let previous: UsageSample = HashMap::new();
        let current: UsageSample = HashMap::from([
            (socket("tg", "10.0.0.2:40001", "77.42.115.87:8080"), 300u64),
            (socket("tg", "10.0.0.2:40002", "77.42.115.87:8080"), 120u64),
            (socket("other", "10.0.0.2:40003", "8.8.8.8:53"), 50u64),
        ]);
        let increments = usage_increments(&current, &previous);
        assert_eq!(increments.get("tg"), Some(&420));
        assert_eq!(increments.get("other"), Some(&50));
    }

    #[test]
    fn session_start_sample_seeds_pre_existing_sockets() {
        // The session-start sample is the first `previous`: a long-lived
        // socket that already carried 2 MB before the session contributes
        // only its GROWTH — its historical bytes are never re-counted.
        let start: UsageSample = HashMap::from([(
            socket("tg", "10.0.0.2:40001", "77.42.115.87:8080"),
            2_000_000u64,
        )]);
        let next: UsageSample = HashMap::from([(
            socket("tg", "10.0.0.2:40001", "77.42.115.87:8080"),
            2_001_700u64,
        )]);
        let increments = usage_increments(&next, &start);
        assert_eq!(increments.get("tg"), Some(&1700));
    }

    #[test]
    fn session_accumulate_is_additive_and_keeps_vanished_processes() {
        let session = HashMap::from([("firefox".to_string(), 2500u64)]);
        // The socket closed: the fresh raw increments carry nothing for it.
        let folded = usage_session_accumulate(&session, HashMap::from([]));
        assert_eq!(folded.get("firefox"), Some(&2500));
        // A vanished process keeps its value; a growing one adds.
        let folded = usage_session_accumulate(
            &folded,
            HashMap::from([
                ("firefox".to_string(), 300u64),
                ("dnsmasq".to_string(), 70u64),
            ]),
        );
        assert_eq!(folded.get("firefox"), Some(&2800));
        assert_eq!(folded.get("dnsmasq"), Some(&70));
    }

    #[test]
    fn ledger_roundtrip_and_commit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("usage.json");
        let mut ledger = UsageLedger::default();
        ledger.commit(&HashMap::from([("firefox".to_string(), 100u64)]));
        ledger.commit(&HashMap::from([("firefox".to_string(), 50u64)]));
        assert_eq!(ledger.lifetime.get("firefox"), Some(&150));
        assert_eq!(ledger.last_session.get("firefox"), Some(&50));
        ledger.save(&path).unwrap();
        let loaded = UsageLedger::load(&path);
        assert_eq!(loaded, ledger);
        // A missing or corrupt file yields an empty ledger, never a panic.
        assert_eq!(
            UsageLedger::load(&dir.path().join("nope.json")),
            UsageLedger::default()
        );
    }
}
