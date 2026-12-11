//! SSH control: server state, service actions, client sessions, keys,
//! authorized devices, history and the setup/security wizard.
//!
//! Passwords are never persisted. Device history stores only host/alias,
//! username, optional port, an optional plain-ASCII label and last-used time.
//! Privileged operations (service control, sshd baseline) run in a separate
//! terminal window so the platform's own sudo prompt handles passwords.

use crate::model::Settings;
use crate::platform::{launch_program_in_terminal, run_in_terminal, shell_quote};
use anyhow::{Context, Result, bail};
use chrono::Local;
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tokio::{fs, io::AsyncWriteExt, process::Command as AsyncCommand};

use crate::services::traffic::classify_route;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SshServerStatus {
    /// "", "systemd", "openrc" or "service".
    pub manager: String,
    pub unit: String,
    /// ACTIVE / INACTIVE / FAILED / STARTING / STOPPING / NOT INSTALLED / INSTALLED (NO SERVICE MANAGER)
    pub state: String,
    /// ENABLED / DISABLED / MASKED / STATIC / INDIRECT / GENERATED / UNKNOWN / UNAVAILABLE
    pub boot_state: String,
    pub port: u16,
    /// Listening endpoints as reported by ss, or a note when unavailable.
    pub listeners: String,
    pub client_available: bool,
    pub server_available: bool,
    pub keygen_available: bool,
    pub copy_id_available: bool,
    pub qrencode_available: bool,
    pub agent_state: String,
    pub agent_keys: usize,
    pub key_files: Vec<String>,
    pub authorized_count: usize,
    pub scan_status: String,
    /// Global-scope addresses of this machine used by Quick Connect.
    pub local_addresses: Vec<String>,
}

impl SshServerStatus {
    pub fn service_label(&self) -> String {
        if self.manager.is_empty() {
            "not detected (no service manager)".to_string()
        } else {
            format!("{} ({})", self.unit, self.manager)
        }
    }
    pub fn server_action_label(&self) -> &'static str {
        if self.state == "ACTIVE" || self.state == "STARTING" {
            "Stop SSH server"
        } else {
            "Start SSH server"
        }
    }
    pub fn boot_action_label(&self) -> &'static str {
        match self.boot_state.as_str() {
            "ENABLED" => "Disable start at boot",
            "MASKED" => "Unmask and enable at boot",
            _ => "Enable start at boot",
        }
    }
    pub fn server_action(&self) -> &'static str {
        if self.state == "ACTIVE" || self.state == "STARTING" {
            "stop"
        } else {
            "start"
        }
    }
    pub fn boot_action(&self) -> &'static str {
        match self.boot_state.as_str() {
            "ENABLED" => "disable",
            "MASKED" => "unmask-enable",
            _ => "enable",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SshSession {
    pub direction: &'static str,
    pub process: String,
    pub pid: String,
    pub peer_ip: String,
    pub peer_port: String,
    pub local_port: String,
    pub route: String,
}

/// One connect request raised by the SSH page.
#[derive(Clone, Debug, PartialEq)]
pub struct SshConnectRequest {
    pub host: String,
    pub user: String,
    /// None uses the SSH config/default port.
    pub port: Option<String>,
    pub label: String,
}

/// One "install public key on remote device" request (ssh-copy-id).
#[derive(Clone, Debug, PartialEq)]
pub struct SshRemoteInstall {
    pub key: std::path::PathBuf,
    pub host: String,
    pub user: String,
    pub port: u16,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SshHistoryEntry {
    pub last_used: String,
    pub host: String,
    pub user: String,
    /// "-" when the entry uses the SSH config default port.
    pub port: String,
    pub label: String,
}

impl SshHistoryEntry {
    pub fn display_name(&self) -> String {
        if !self.label.is_empty() {
            return self.label.clone();
        }
        if self.user.is_empty() {
            self.host.clone()
        } else {
            format!("{}@{}", self.user, self.host)
        }
    }
    pub fn destination(&self) -> String {
        let host = if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        };
        if self.user.is_empty() {
            host
        } else {
            format!("{}@{host}", self.user)
        }
    }
    pub fn port_argument(&self) -> Option<String> {
        (self.port != "-" && !self.port.is_empty()).then(|| self.port.clone())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SshKeyInfo {
    pub name: String,
    pub path: PathBuf,
    pub fingerprint: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AuthorizedKeyEntry {
    /// 1-based line number inside authorized_keys.
    pub line: usize,
    pub label: String,
    pub fingerprint: String,
    pub key_type: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SshAudit {
    pub rows: Vec<SshAuditRow>,
    pub listeners: String,
    pub host_keys: String,
    pub firewall: String,
    pub config_readable: bool,
    /// Text of the most recent baseline result marker, when present.
    pub baseline_result: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SshAuditRow {
    pub name: &'static str,
    pub value: String,
    /// "ok", "warn" or "" for informational rows.
    pub verdict: &'static str,
    pub note: String,
}

fn home_ssh() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".ssh")
}

fn current_user() -> String {
    for key in ["USER", "USERNAME"] {
        if let Ok(value) = std::env::var(key) {
            if !value.is_empty()
                && value
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
            {
                return value;
            }
        }
    }
    "user".into()
}

fn short_hostname() -> String {
    for args in [&["-s"][..], &[][..]] {
        let mut command = Command::new("hostname");
        command.args(args.iter().copied());
        if let Ok(output) = command.output() {
            let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !text.is_empty() {
                return text
                    .split('.')
                    .next()
                    .unwrap_or(&text)
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || "-_".contains(*c))
                    .collect();
            }
        }
    }
    "device".into()
}

/// Locate a system executable even when the GUI session PATH lacks sbin.
pub fn find_system_executable(program: &str) -> Option<PathBuf> {
    if let Some(found) = crate::platform::find_executable(program) {
        return Some(found);
    }
    #[cfg(unix)]
    {
        for directory in [
            "/usr/sbin",
            "/usr/bin",
            "/sbin",
            "/usr/local/sbin",
            "/usr/local/bin",
        ] {
            let candidate = PathBuf::from(directory).join(program);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    #[cfg(not(unix))]
    let _ = program;
    None
}

async fn command_text(
    program: impl AsRef<OsStr>,
    args: &[&str],
    timeout_secs: u64,
) -> Option<String> {
    run_command_text(program, args, timeout_secs, true).await
}

/// Like `command_text`, but keeps stdout even when the command exits non-zero
/// (service status commands report state through their exit code).
async fn command_text_lenient(
    program: impl AsRef<OsStr>,
    args: &[&str],
    timeout_secs: u64,
) -> Option<String> {
    run_command_text(program, args, timeout_secs, false).await
}

async fn run_command_text(
    program: impl AsRef<OsStr>,
    args: &[&str],
    timeout_secs: u64,
    require_success: bool,
) -> Option<String> {
    let mut command = AsyncCommand::new(program);
    command
        .args(args)
        .kill_on_drop(true)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let output = tokio::time::timeout(
        std::time::Duration::from_secs(timeout_secs),
        command.output(),
    )
    .await
    .ok()?
    .ok()?;
    if require_success && !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn command_text_sync(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

// ── Server / environment detection ───────────────────────────────────────────

pub async fn collect_ssh_overview() -> SshServerStatus {
    let mut status = SshServerStatus {
        state: "NOT INSTALLED".into(),
        boot_state: "UNKNOWN".into(),
        port: 22,
        listeners: "ss unavailable".into(),
        agent_state: "not running".into(),
        scan_status: format!("updated {}", Local::now().format("%H:%M:%S")),
        client_available: crate::platform::command_exists("ssh"),
        server_available: false,
        keygen_available: crate::platform::command_exists("ssh-keygen"),
        copy_id_available: crate::platform::command_exists("ssh-copy-id"),
        qrencode_available: crate::platform::command_exists("qrencode"),
        ..Default::default()
    };

    let sshd_path = find_system_executable("sshd");
    status.server_available = sshd_path.is_some();

    if let Some(sshd) = sshd_path.as_deref() {
        if let Some(text) = command_text(sshd, &["-T"], 3).await {
            if let Some(port) = sshd_value(&text, "port").and_then(|v| v.parse::<u16>().ok()) {
                status.port = port;
            }
        }
    }

    let systemctl = find_system_executable("systemctl");
    let rc_service = crate::platform::command_exists("rc-service");
    let service = crate::platform::command_exists("service");

    if let Some(systemctl) = systemctl.as_deref() {
        for unit in ["ssh.service", "sshd.service"] {
            let load = command_text(systemctl, &["show", "-p", "LoadState", "--value", unit], 3)
                .await
                .unwrap_or_default();
            if load == "loaded" || load == "masked" {
                status.manager = "systemd".into();
                status.unit = unit.into();
                break;
            }
        }
    }
    if status.manager.is_empty() && rc_service {
        for unit in ["sshd", "ssh"] {
            if Path::new("/etc/init.d").join(unit).exists() {
                status.manager = "openrc".into();
                status.unit = unit.into();
                break;
            }
        }
    }
    if status.manager.is_empty() && service {
        for unit in ["ssh", "sshd"] {
            if Path::new("/etc/init.d").join(unit).exists() {
                status.manager = "service".into();
                status.unit = unit.into();
                break;
            }
        }
    }

    match status.manager.as_str() {
        "systemd" => {
            if let Some(systemctl) = systemctl.as_deref() {
                let state = command_text(systemctl, &["is-active", &status.unit], 3)
                    .await
                    .unwrap_or_default();
                status.state = match state.as_str() {
                    "active" => "ACTIVE".into(),
                    "activating" | "reloading" => "STARTING".into(),
                    "deactivating" => "STOPPING".into(),
                    "failed" => "FAILED".into(),
                    _ => "INACTIVE".into(),
                };
                let enabled = command_text(systemctl, &["is-enabled", &status.unit], 3)
                    .await
                    .unwrap_or_default();
                status.boot_state = match enabled.as_str() {
                    "enabled" | "enabled-runtime" => "ENABLED".into(),
                    "disabled" => "DISABLED".into(),
                    "static" | "indirect" | "generated" => enabled.to_uppercase(),
                    "masked" | "masked-runtime" => "MASKED".into(),
                    _ => "UNKNOWN".into(),
                };
            }
        }
        "openrc" => {
            let output = command_text_lenient("rc-service", &[&status.unit, "status"], 3)
                .await
                .unwrap_or_default();
            status.state = if output.to_lowercase().contains("started") {
                "ACTIVE".into()
            } else {
                "INACTIVE".into()
            };
            if crate::platform::command_exists("rc-update") {
                let shown = command_text("rc-update", &["show", "default"], 3)
                    .await
                    .unwrap_or_default();
                let listed = shown
                    .lines()
                    .any(|line| line.split_whitespace().any(|word| word == status.unit));
                status.boot_state = if listed {
                    "ENABLED".into()
                } else {
                    "DISABLED".into()
                };
            } else {
                status.boot_state = "UNAVAILABLE".into();
            }
        }
        "service" => {
            let output = command_text_lenient("service", &[&status.unit, "status"], 3)
                .await
                .unwrap_or_default();
            let lowered = output.to_lowercase();
            status.state = if lowered.contains("running") || lowered.contains("started") {
                "ACTIVE".into()
            } else {
                "INACTIVE".into()
            };
            if crate::platform::command_exists("chkconfig") {
                let listed =
                    command_text_sync("chkconfig", &["--list", &status.unit]).unwrap_or_default();
                status.boot_state = if listed.contains(":on") {
                    "ENABLED".into()
                } else {
                    "DISABLED".into()
                };
            } else if crate::platform::command_exists("update-rc.d") {
                let enabled = (0..7).any(|runlevel| {
                    Path::new(&format!("/etc/rc{runlevel}.d"))
                        .join(format!("S??{}", status.unit))
                        .exists()
                });
                status.boot_state = if enabled {
                    "ENABLED".into()
                } else {
                    "DISABLED".into()
                };
            } else {
                status.boot_state = "UNAVAILABLE".into();
            }
        }
        _ => {
            if status.server_available {
                status.state = "INSTALLED (NO SERVICE MANAGER)".into();
                status.boot_state = "UNAVAILABLE".into();
            }
        }
    }

    // Listening sockets for the detected SSH port.
    if let Some(ss) = find_system_executable("ss") {
        let text = command_text(ss, &["-Hlnpt"], 3).await.unwrap_or_default();
        let port = status.port.to_string();
        let listeners: Vec<String> = text
            .lines()
            .filter_map(|line| {
                let fields: Vec<&str> = line.split_whitespace().collect();
                if fields.first().copied() != Some("LISTEN") {
                    return None;
                }
                let endpoint = fields.get(3).copied()?;
                let endpoint_port = endpoint.rsplit(':').next().unwrap_or("");
                (endpoint_port == port).then(|| endpoint.to_string())
            })
            .collect();
        status.listeners = if listeners.is_empty() {
            "not listening".into()
        } else {
            listeners.join(", ")
        };
    }

    // Public keys and agent state.
    status.key_files = list_public_key_names();
    if let Ok(auth_sock) = std::env::var("SSH_AUTH_SOCK") {
        let socket = PathBuf::from(&auth_sock);
        #[cfg(unix)]
        let is_socket = std::fs::metadata(&socket)
            .map(|meta| std::os::unix::fs::FileTypeExt::is_socket(&meta.file_type()))
            .unwrap_or(false);
        #[cfg(not(unix))]
        let is_socket = socket.exists();
        if !auth_sock.is_empty() && is_socket && crate::platform::command_exists("ssh-add") {
            status.agent_state = "running".into();
            if let Some(output) = command_text_sync("ssh-add", &["-l"]) {
                status.agent_keys = output
                    .lines()
                    .filter(|line| !line.trim().is_empty())
                    .count();
            }
        }
    }
    status.authorized_count = count_authorized_keys();
    status.local_addresses = collect_local_addresses().await;
    status
}

fn list_public_key_names() -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(entries) = std::fs::read_dir(home_ssh()) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) == Some("pub") {
                if let Some(name) = path.file_name().and_then(|value| value.to_str()) {
                    names.push(name.to_string());
                }
            }
        }
    }
    names.sort();
    names
}

fn count_authorized_keys() -> usize {
    std::fs::read_to_string(home_ssh().join("authorized_keys"))
        .map(|raw| {
            raw.lines()
                .filter(|line| {
                    let trimmed = line.trim();
                    !trimmed.is_empty() && !trimmed.starts_with('#')
                })
                .count()
        })
        .unwrap_or(0)
}

pub async fn collect_local_addresses() -> Vec<String> {
    let mut addresses = Vec::new();
    if let Some(ip) = find_system_executable("ip") {
        for family in ["-4", "-6"] {
            if let Some(text) = command_text(
                &ip,
                &["-o", family, "addr", "show", "up", "scope", "global"],
                2,
            )
            .await
            {
                for line in text.lines() {
                    let fields: Vec<&str> = line.split_whitespace().collect();
                    if let Some(token) = fields.iter().find(|t| t.contains('/')) {
                        if let Some(address) = token.split('/').next() {
                            if !address.starts_with("fe80") {
                                addresses.push(address.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    if addresses.is_empty() {
        if let Some(text) = command_text_sync("hostname", &["-I"]) {
            for address in text.split_whitespace() {
                if !address.starts_with("127.") && !address.starts_with("169.254.") {
                    addresses.push(address.to_string());
                }
            }
        }
    }
    addresses
}

fn sshd_value(config: &str, key: &str) -> Option<String> {
    config.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some(first) if first.eq_ignore_ascii_case(key) => {
                Some(parts.next().unwrap_or_default().to_string())
            }
            _ => None,
        }
    })
}

// ── Live SSH sessions ────────────────────────────────────────────────────────

pub async fn collect_ssh_sessions(
    status: &SshServerStatus,
    settings: &Settings,
) -> Vec<SshSession> {
    let Some(ss) = find_system_executable("ss") else {
        return Vec::new();
    };
    let Some(text) = command_text(ss, &["-Hntup", "state", "established"], 3).await else {
        return Vec::new();
    };
    let server_port = status.port.to_string();
    let mut sessions = Vec::new();
    for line in text.lines().take(80) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        // ss -Hntup: Netid State Recv-Q Send-Q Local Peer Process…
        if fields.len() < 6 {
            continue;
        }
        let protocol = fields[0];
        let state = fields[1];
        let local = fields[4];
        let peer = fields[5];
        let rest = if fields.len() > 6 {
            fields[6..].join(" ")
        } else {
            String::new()
        };
        if protocol != "tcp" || (state != "ESTAB" && state != "ESTABLISHED") {
            continue;
        }
        let Some((_, local_port)) = split_endpoint(local) else {
            continue;
        };
        let Some((peer_ip, peer_port)) = split_endpoint(peer) else {
            continue;
        };
        let mut process = "unknown".to_string();
        let mut pid = String::new();
        if rest.contains("users:") {
            if let Some(start) = rest.find('"') {
                let remainder = &rest[start + 1..];
                if let Some(end) = remainder.find('"') {
                    let name = &remainder[..end];
                    if !name.is_empty() {
                        process = name.to_string();
                    }
                }
            }
        }
        if let Some(index) = rest.find("pid=") {
            let digits: String = rest[index + 4..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if !digits.is_empty() {
                pid = digits;
            }
        }
        let lowered = process.to_ascii_lowercase();
        let direction: &'static str = if lowered == "sshd" {
            "INCOMING"
        } else if lowered == "ssh" || lowered == "autossh" {
            "OUTGOING"
        } else if local_port == server_port && status.state == "ACTIVE" {
            "INCOMING"
        } else if peer_port == "22" {
            process = "ssh?".into();
            "OUTGOING"
        } else {
            continue;
        };
        let route = if direction == "INCOMING" {
            format!("INCOMING (:{local_port})")
        } else {
            let (class, interface) =
                classify_route(&process, &peer_ip, &peer_port, settings, false).await;
            if interface.is_empty() {
                class.label().to_string()
            } else {
                format!("{} ({interface})", class.label())
            }
        };
        sessions.push(SshSession {
            direction,
            process,
            pid: if pid.is_empty() { "-".into() } else { pid },
            peer_ip,
            peer_port,
            local_port,
            route,
        });
        if sessions.len() >= 40 {
            break;
        }
    }
    sessions
}

/// Split `ip:port`, `[v6]:port` or bare endpoints into (ip, port).
pub fn split_endpoint(endpoint: &str) -> Option<(String, String)> {
    if endpoint.starts_with('[') {
        let close = endpoint.find(']')?;
        let ip = endpoint[1..close].to_string();
        let port = endpoint.get(close + 2..)?.to_string();
        Some((ip, port))
    } else if let Some((ip, port)) = endpoint.rsplit_once(':') {
        Some((ip.to_string(), port.to_string()))
    } else {
        Some((endpoint.to_string(), String::new()))
    }
}

// ── Device history (no secrets; TSV like the reference implementation) ──────

const HISTORY_LIMIT: usize = 12;

pub fn load_ssh_history(path: &Path) -> Vec<SshHistoryEntry> {
    reconcile_pending_history(path);
    read_ssh_history_file(path)
}

fn read_ssh_history_file(path: &Path) -> Vec<SshHistoryEntry> {
    let raw = match std::fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(_) => return Vec::new(),
    };
    let mut entries = Vec::new();
    for line in raw.lines() {
        let fields: Vec<&str> = line.split('|').collect();
        if fields.len() < 5 {
            continue;
        }
        let stamp = fields[0].trim();
        let host = fields[1].trim();
        let user = fields[2].trim();
        let port = fields[3].trim();
        let label = fields[4].trim();
        if !valid_host_token(host) || host.starts_with('-') {
            continue;
        }
        if !user.is_empty() && (!valid_user_token(user) || user.starts_with('-')) {
            continue;
        }
        if !port.is_empty() && port != "-" {
            let Ok(value) = port.parse::<u16>() else {
                continue;
            };
            if value == 0 {
                continue;
            }
        }
        if !valid_stamp(stamp) {
            continue;
        }
        if !label.is_empty() && !valid_label(label) {
            continue;
        }
        entries.push(SshHistoryEntry {
            last_used: stamp.to_string(),
            host: host.to_string(),
            user: user.to_string(),
            port: if port.is_empty() {
                "-".into()
            } else {
                port.to_string()
            },
            label: label.to_string(),
        });
        if entries.len() >= HISTORY_LIMIT {
            break;
        }
    }
    entries
}

fn valid_stamp(stamp: &str) -> bool {
    let bytes = stamp.as_bytes();
    stamp.len() == 16
        && bytes[0..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[7] == b'-'
        && bytes[8..10].iter().all(u8::is_ascii_digit)
        && bytes[10] == b' '
        && bytes[11..13].iter().all(u8::is_ascii_digit)
        && bytes[13] == b':'
        && bytes[14..16].iter().all(u8::is_ascii_digit)
}

fn valid_label(label: &str) -> bool {
    label.len() <= 32
        && label
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || " ._".contains(c))
}

fn valid_host_token(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._:-".contains(c))
}

fn valid_user_token(user: &str) -> bool {
    !user.is_empty()
        && user.len() <= 64
        && user
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

fn write_ssh_history(path: &Path, entries: &[SshHistoryEntry]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700));
        }
    }
    let mut text = String::new();
    for entry in entries.iter().take(HISTORY_LIMIT) {
        let port = if entry.port.is_empty() {
            "-"
        } else {
            &entry.port
        };
        text.push_str(&format!(
            "{}|{}|{}|{}|{}\n",
            entry.last_used, entry.host, entry.user, port, entry.label
        ));
    }
    crate::persistence::atomic_write(path, text.as_bytes(), Some(0o600))
}

/// Pending connect results written by the Rust terminal child (and older
/// terminal tasks) are folded into history the next time the SSH page refreshes.
/// Only successful sessions create a history row.
fn reconcile_pending_history(path: &Path) {
    let pending = path.with_extension("pending.log");
    let raw = match std::fs::read_to_string(&pending) {
        Ok(raw) => raw,
        Err(_) => return,
    };
    let _ = std::fs::remove_file(&pending);
    for line in raw.lines() {
        let fields: Vec<&str> = line.split('|').collect();
        if fields.len() < 4 {
            continue;
        }
        let host = fields[0].trim();
        let user = fields[1].trim();
        let port = fields[2].trim();
        if fields[3].trim() != "ok" || !valid_host_token(host) {
            continue;
        }
        let _ = insert_history_entry(path, host, user, port);
    }
}

fn insert_history_entry(path: &Path, host: &str, user: &str, port: &str) -> Result<()> {
    if !valid_host_token(host) || host.starts_with('-') {
        bail!("invalid SSH host");
    }
    if !user.is_empty() && (!valid_user_token(user) || user.starts_with('-')) {
        bail!("invalid SSH username");
    }
    let port = if port.is_empty() || port == "-" {
        "-".to_string()
    } else {
        let value: u16 = port.parse().context("invalid SSH port")?;
        if value == 0 {
            bail!("invalid SSH port");
        }
        value.to_string()
    };
    let mut entries = read_ssh_history_file(path);
    // Preserve a custom label when the same destination is refreshed.
    let label = entries
        .iter()
        .find(|entry| entry.host == host && entry.user == user && entry.port == port)
        .map(|entry| entry.label.clone())
        .unwrap_or_default();
    entries.retain(|entry| !(entry.host == host && entry.user == user && entry.port == port));
    let stamp = Local::now().format("%Y-%m-%d %H:%M").to_string();
    entries.insert(
        0,
        SshHistoryEntry {
            last_used: stamp,
            host: host.to_string(),
            user: user.to_string(),
            port,
            label,
        },
    );
    write_ssh_history(path, &entries)
}

pub fn ssh_history_add(
    path: &Path,
    host: &str,
    user: &str,
    port: &str,
) -> Result<Vec<SshHistoryEntry>> {
    insert_history_entry(path, host, user, port)?;
    Ok(load_ssh_history(path))
}

pub fn ssh_history_delete(path: &Path, index: usize) -> Result<Vec<SshHistoryEntry>> {
    let mut entries = read_ssh_history_file(path);
    if index >= entries.len() {
        bail!("no such history entry");
    }
    entries.remove(index);
    write_ssh_history(path, &entries)?;
    Ok(load_ssh_history(path))
}

pub fn ssh_history_rename(path: &Path, index: usize, label: &str) -> Result<Vec<SshHistoryEntry>> {
    let mut entries = read_ssh_history_file(path);
    if index >= entries.len() {
        bail!("no such history entry");
    }
    let label = label.trim();
    if !label.is_empty() && !valid_label(label) {
        bail!(
            "Invalid name. Use up to 32 ASCII letters, numbers, spaces, dot, underscore or hyphen."
        );
    }
    entries[index].label = label.to_string();
    write_ssh_history(path, &entries)?;
    Ok(load_ssh_history(path))
}

// ── Terminal-backed flows ────────────────────────────────────────────────────
// Interactive SSH uses a direct Rust child process and the shared native terminal launcher.

/// Open an interactive SSH session in a new terminal window. The terminal
/// runs this application's Rust CLI task mode; that process starts OpenSSH
/// directly with an argument vector and inherited terminal streams. This
/// avoids a generated shell wrapper and explicitly requests a remote TTY.
pub fn connect_in_terminal(
    host: &str,
    user: &str,
    port: Option<&str>,
    label: &str,
    history_path: &Path,
) -> Result<()> {
    // Validate before launching a terminal so malformed values are reported
    // synchronously in the owning GUI instead of creating an empty window.
    let _ = ssh_client_arguments(host, user, port)?;
    if !crate::platform::command_exists("ssh") {
        bail!("OpenSSH client is not installed (ssh command unavailable)");
    }

    // v0.9.67: product_exe — under the bundled runtime loader
    // /proc/self/exe names the LOADER, not this binary.
    let executable = crate::platform::rtld::product_exe();
    let pending = history_path.with_extension("pending.log");
    let port_value = port
        .filter(|value| !value.trim().is_empty() && *value != "-")
        .unwrap_or("");
    let args = vec![
        std::ffi::OsString::from("--ssh-terminal"),
        std::ffi::OsString::from(host),
        std::ffi::OsString::from(user),
        std::ffi::OsString::from(port_value),
        pending.into_os_string(),
    ];
    let destination = ssh_destination(host, user)?;
    let title = if label.is_empty() {
        format!("SSH — {destination}")
    } else {
        format!("SSH — {label}")
    };
    launch_program_in_terminal(&title, &executable, &args)
}

/// Run by the Rust CLI child process opened inside the terminal. Returns the
/// SSH process exit code and records only successful connections.
pub fn run_ssh_terminal_session(
    host: &str,
    user: &str,
    port: Option<&str>,
    pending_path: &Path,
) -> Result<i32> {
    let args = ssh_client_arguments(host, user, port)?;
    let status = Command::new("ssh")
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .context("starting the OpenSSH client")?;

    let code = status.code().unwrap_or(1);
    if status.success() {
        if let Some(parent) = pending_path.parent() {
            std::fs::create_dir_all(parent).context("creating SSH history directory")?;
        }
        let port_value = port
            .filter(|value| !value.trim().is_empty() && *value != "-")
            .unwrap_or("-");
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(pending_path)
            .context("opening pending SSH history")?;
        use std::io::Write as _;
        writeln!(file, "{host}|{user}|{port_value}|ok")
            .context("recording successful SSH connection")?;
    }
    Ok(code)
}

fn ssh_destination(host: &str, user: &str) -> Result<String> {
    if !valid_host_token(host) || host.starts_with('-') {
        bail!("Invalid host or SSH config alias");
    }
    if !user.is_empty() && (!valid_user_token(user) || user.starts_with('-')) {
        bail!("Invalid SSH username");
    }
    let host = if host.contains(':') {
        format!("[{host}]")
    } else {
        host.to_string()
    };
    if user.is_empty() {
        Ok(host)
    } else {
        Ok(format!("{user}@{host}"))
    }
}

fn ssh_client_arguments(
    host: &str,
    user: &str,
    port: Option<&str>,
) -> Result<Vec<std::ffi::OsString>> {
    let destination = ssh_destination(host, user)?;
    let port_value = port.filter(|value| !value.trim().is_empty() && *value != "-");
    let mut args = vec![
        std::ffi::OsString::from("-tt"),
        std::ffi::OsString::from("-o"),
        std::ffi::OsString::from("ConnectTimeout=10"),
    ];
    if let Some(value) = port_value {
        let parsed = value
            .parse::<u16>()
            .context("SSH port must be a number from 1 to 65535")?;
        if parsed == 0 {
            bail!("SSH port must be a number from 1 to 65535");
        }
        args.push(std::ffi::OsString::from("-p"));
        args.push(std::ffi::OsString::from(parsed.to_string()));
    }
    args.push(std::ffi::OsString::from(destination));
    Ok(args)
}

/// Generate an Ed25519 key in a terminal (so a passphrase can be entered) and
/// optionally create an encrypted GPG backup of the new private key.
pub fn generate_key_in_terminal(
    backup: bool,
    vault_dir: &Path,
    tasks_dir: &Path,
) -> Result<PathBuf> {
    if !crate::platform::command_exists("ssh-keygen") {
        bail!("ssh-keygen is unavailable");
    }
    let keydir = home_ssh();
    let _ = std::fs::create_dir_all(&keydir);
    let mut keypath = keydir.join("id_ed25519");
    let mut suffix = 1;
    while keypath.exists() || keypath.with_extension("pub").exists() {
        keypath = if suffix == 1 {
            keydir.join("id_ed25519_sakura")
        } else {
            keydir.join(format!("id_ed25519_sakura_{suffix}"))
        };
        suffix += 1;
    }
    let comment = format!("{}@{}", current_user(), short_hostname());
    let keypath_text = keypath.display().to_string();
    let mut body = format!(
        "printf 'Generating an Ed25519 key at {}. You may set a passphrase when prompted.\\n\\n'\n\
         ssh-keygen -t ed25519 -a 64 -C {} -f {}\n",
        shell_quote(&keypath_text),
        shell_quote(&comment),
        shell_quote(&keypath_text)
    );
    if backup {
        if crate::platform::command_exists("gpg") {
            let _ = std::fs::create_dir_all(vault_dir);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(vault_dir, std::fs::Permissions::from_mode(0o700));
            }
            let file = keypath
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("id_ed25519");
            let destination = vault_dir.join(format!("{file}.gpg"));
            body.push_str(&format!(
                "if command -v gpg >/dev/null 2>&1; then\n\
                 \x20\x20 printf '\\nCreating an encrypted GPG/AES-256 backup. Enter a strong passphrase.\\n'\n\
                 \x20\x20 gpg --no-symkey-cache --symmetric --cipher-algo AES256 --output {} {} || printf 'Backup failed; the original key remains in ~/.ssh.\\n'\n\
                 fi\n",
                shell_quote(&destination.display().to_string()),
                shell_quote(&keypath_text)
            ));
        } else {
            body.push_str("printf '\\nGPG is unavailable; no encrypted backup was made.\\n'\n");
        }
    }
    body.push_str(&format!(
        "printf '\\nPublic key: {}.pub\\n'\n",
        shell_quote(&keypath_text)
    ));
    run_in_terminal("Generate SSH key", &body, tasks_dir)?;
    Ok(keypath)
}

/// Install a public key on a remote device using ssh-copy-id in a terminal.
pub fn install_public_key_remote_in_terminal(
    key: &Path,
    host: &str,
    user: &str,
    port: u16,
    tasks_dir: &Path,
) -> Result<()> {
    if !crate::platform::command_exists("ssh-copy-id") {
        bail!("ssh-copy-id is unavailable; install the OpenSSH client utilities package");
    }
    if !valid_host_token(host) || host.starts_with('-') {
        bail!("Invalid host");
    }
    if user.is_empty() || !valid_user_token(user) || user.starts_with('-') {
        bail!("Invalid username");
    }
    let mut destination = if host.contains(':') {
        format!("[{host}]")
    } else {
        host.to_string()
    };
    if !user.is_empty() {
        destination = format!("{user}@{destination}");
    }
    let body = format!(
        "printf 'The remote host will prompt for its normal password or key authentication. NetScope never stores it.\\n\\n'\n\
         ssh-copy-id -i {} -p {} -o ConnectTimeout=10 {}\n",
        shell_quote(&key.display().to_string()),
        port,
        shell_quote(&destination)
    );
    run_in_terminal("Install public key", &body, tasks_dir)
}

/// Launch a privileged SSH service operation in a new native terminal.
/// The terminal runs this executable's Rust child mode; it does not create a
/// shell script and the child inherits the terminal's real interactive streams.
pub fn server_action_in_terminal(
    action: &str,
    status: &SshServerStatus,
    result_path: &Path,
    _tasks_dir: &Path,
) -> Result<String> {
    if status.manager.is_empty() || status.unit.is_empty() {
        bail!("No supported SSH service manager was found");
    }
    // Validate the complete operation before opening a terminal. The child
    // repeats validation because command-line arguments are an input boundary.
    let _ = server_action_plan(action, &status.manager, &status.unit, &status.boot_state)?;
    if !crate::platform::command_exists("sudo") {
        bail!("sudo is unavailable; install or configure a supported privilege helper");
    }
    let _ = std::fs::remove_file(result_path);

    // v0.9.67: product_exe — under the bundled runtime loader
    // /proc/self/exe names the LOADER, not this binary.
    let executable = crate::platform::rtld::product_exe();
    let args = vec![
        std::ffi::OsString::from("--ssh-server-action"),
        std::ffi::OsString::from(action),
        std::ffi::OsString::from(status.manager.as_str()),
        std::ffi::OsString::from(status.unit.as_str()),
        std::ffi::OsString::from(status.boot_state.as_str()),
        result_path.as_os_str().to_os_string(),
    ];
    let title = format!("SSH Service — {}", status.unit);
    launch_program_in_terminal(&title, &executable, &args)?;
    Ok(format!("{} {} ({})", action, status.unit, status.manager))
}

/// Build the small, validated command plan for one supported service manager.
/// Program and argument values stay separate all the way to `Command`.
fn server_action_plan(
    action: &str,
    manager: &str,
    unit: &str,
    boot_state: &str,
) -> Result<Vec<(String, Vec<String>)>> {
    if unit.is_empty()
        || !unit
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || "@._:-".contains(ch))
    {
        bail!("Invalid SSH service unit name");
    }

    let mut commands = Vec::new();
    match (manager, action) {
        ("systemd", "start") => {
            if boot_state == "MASKED" {
                commands.push(("systemctl".into(), vec!["unmask".into(), unit.into()]));
            }
            commands.push(("systemctl".into(), vec!["start".into(), unit.into()]));
        }
        ("systemd", "stop") => {
            commands.push(("systemctl".into(), vec!["stop".into(), unit.into()]));
        }
        ("systemd", "enable") => {
            commands.push(("systemctl".into(), vec!["enable".into(), unit.into()]));
        }
        ("systemd", "disable") => {
            commands.push(("systemctl".into(), vec!["disable".into(), unit.into()]));
        }
        ("systemd", "unmask-enable") => {
            commands.push(("systemctl".into(), vec!["unmask".into(), unit.into()]));
            commands.push(("systemctl".into(), vec!["enable".into(), unit.into()]));
        }
        ("openrc", "start") | ("openrc", "stop") => {
            commands.push(("rc-service".into(), vec![unit.into(), action.into()]));
        }
        ("openrc", "enable") => {
            commands.push((
                "rc-update".into(),
                vec!["add".into(), unit.into(), "default".into()],
            ));
        }
        ("openrc", "disable") => {
            commands.push((
                "rc-update".into(),
                vec!["del".into(), unit.into(), "default".into()],
            ));
        }
        ("service", "start") | ("service", "stop") => {
            commands.push(("service".into(), vec![unit.into(), action.into()]));
        }
        ("service", "enable") if crate::platform::command_exists("chkconfig") => {
            commands.push(("chkconfig".into(), vec![unit.into(), "on".into()]));
        }
        ("service", "enable") if crate::platform::command_exists("update-rc.d") => {
            commands.push(("update-rc.d".into(), vec![unit.into(), "defaults".into()]));
        }
        ("service", "disable") if crate::platform::command_exists("chkconfig") => {
            commands.push(("chkconfig".into(), vec![unit.into(), "off".into()]));
        }
        ("service", "disable") if crate::platform::command_exists("update-rc.d") => {
            commands.push((
                "update-rc.d".into(),
                vec!["-f".into(), unit.into(), "remove".into()],
            ));
        }
        ("service", "enable" | "disable") => {
            bail!("Required privilege/service command is unavailable for this operation");
        }
        _ => bail!("Unsupported SSH service action or service manager"),
    }
    Ok(commands)
}

/// Rust-only child task used by `--ssh-server-action`. It executes the
/// validated plan with sudo and inherited stdin/stdout/stderr so password
/// prompts and command output are visible in the terminal's real PTY.
pub fn run_server_action_task(
    action: &str,
    manager: &str,
    unit: &str,
    boot_state: &str,
    result_path: &Path,
) -> Result<i32> {
    let commands = server_action_plan(action, manager, unit, boot_state)?;
    if !crate::platform::command_exists("sudo") {
        bail!("sudo is unavailable; install or configure a supported privilege helper");
    }

    let mut exit_code = 0;
    for (program, args) in commands {
        println!(
            "Running privileged service command: {program} {}",
            args.join(" ")
        );
        let status = Command::new("sudo")
            .arg("--")
            .arg(&program)
            .args(&args)
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status();
        match status {
            Ok(status) => {
                exit_code = status.code().unwrap_or(1);
                if !status.success() {
                    break;
                }
            }
            Err(error) => {
                write_server_action_result(result_path, action, unit, 127)?;
                return Err(error).with_context(|| format!("starting sudo for {program}"));
            }
        }
    }

    write_server_action_result(result_path, action, unit, exit_code)?;
    Ok(exit_code)
}

fn write_server_action_result(
    result_path: &Path,
    action: &str,
    unit: &str,
    code: i32,
) -> Result<()> {
    if let Some(parent) = result_path.parent() {
        std::fs::create_dir_all(parent).context("creating SSH service result directory")?;
    }
    std::fs::write(result_path, format!("{action}|{unit}|{code}\n"))
        .context("writing SSH service result")?;
    Ok(())
}

/// Run `sudo sshd -T` in a terminal and store the effective configuration.
pub fn privileged_audit_in_terminal(result_path: &Path, tasks_dir: &Path) -> Result<()> {
    let Some(sshd) = find_system_executable("sshd") else {
        bail!("OpenSSH server is not installed");
    };
    let body = format!(
        "sudo {} -T > {}\n",
        shell_quote(&sshd.display().to_string()),
        shell_quote(&result_path.display().to_string())
    );
    run_in_terminal("Privileged SSH audit", &body, tasks_dir)
}

// ── Keys and clipboard ───────────────────────────────────────────────────────

pub async fn public_keys_with_fingerprints() -> Vec<SshKeyInfo> {
    let mut keys = Vec::new();
    let mut entries = match fs::read_dir(home_ssh()).await {
        Ok(entries) => entries,
        Err(_) => return keys,
    };
    let mut paths = Vec::new();
    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) == Some("pub") {
            paths.push(path);
        }
    }
    paths.sort();
    for path in paths {
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("public key")
            .to_string();
        let fingerprint = ssh_keygen_fingerprint(&path).await;
        keys.push(SshKeyInfo {
            name,
            path,
            fingerprint,
        });
    }
    keys
}

async fn ssh_keygen_fingerprint(path: &Path) -> Option<String> {
    let output = AsyncCommand::new("ssh-keygen")
        .args(["-lf"])
        .arg(path)
        .output()
        .await
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .map(str::to_string)
}

/// Read a public key file into text for clipboard copy.
pub fn read_public_key_text(path: &Path) -> String {
    std::fs::read_to_string(path)
        .map(|raw| raw.trim().to_string())
        .unwrap_or_else(|_| format!("(could not read {})", path.display()))
}

/// Copy arbitrary text (public key, connection command) to the clipboard.
/// The Linux clipboard adapter owns the implementation (Blueprint §0.3);
/// this re-export keeps the historical SSH call sites stable.
pub async fn copy_text_to_clipboard(value: &str) -> Result<()> {
    crate::platform::copy_text_to_clipboard(value).await
}

/// Render an SSH URI as UTF-8 block QR text using qrencode, when installed.
pub fn qr_text(uri: &str) -> Result<String> {
    let output = Command::new("qrencode")
        .args(["-t", "UTF8", "-m", "2"])
        .arg(uri)
        .output()
        .context("running qrencode")?;
    if !output.status.success() {
        bail!("QR rendering failed");
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        bail!("QR rendering failed");
    }
    Ok(text)
}

// ── authorized_keys management ───────────────────────────────────────────────

pub fn list_authorized_keys() -> Vec<AuthorizedKeyEntry> {
    let raw = match std::fs::read_to_string(home_ssh().join("authorized_keys")) {
        Ok(raw) => raw,
        Err(_) => return Vec::new(),
    };
    let mut entries = Vec::new();
    for (index, line) in raw.lines().enumerate() {
        let number = index + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        match parse_public_key(trimmed) {
            Some((key_type, _data, comment)) => {
                let fingerprint = keygen_fingerprint_sync(trimmed)
                    .unwrap_or_else(|| "fingerprint unavailable".into());
                entries.push(AuthorizedKeyEntry {
                    line: number,
                    label: if comment.is_empty() {
                        "no comment".into()
                    } else {
                        comment
                    },
                    fingerprint,
                    key_type,
                });
            }
            None => entries.push(AuthorizedKeyEntry {
                line: number,
                label: format!("unrecognized key line {number}"),
                fingerprint: "not parsed".into(),
                key_type: String::new(),
            }),
        }
    }
    entries
}

fn keygen_fingerprint_sync(line: &str) -> Option<String> {
    let mut child = Command::new("ssh-keygen")
        .args(["-lf", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    {
        use std::io::Write as _;
        let stdin = child.stdin.as_mut()?;
        stdin
            .write_all(format!("{line}\n").as_bytes())
            .and_then(|_| stdin.flush())
            .ok()?;
    }
    let output = child.wait_with_output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .next()
        .and_then(|value| value.split_whitespace().nth(1))
        .map(str::to_string)
        .filter(|value| value.contains(':'))
}

/// Parse a public key line into (type, base64 data, comment).
pub fn parse_public_key(line: &str) -> Option<(String, String, String)> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.len() < 2 {
        return None;
    }
    for window in 0..fields.len() - 1 {
        let candidate = fields[window];
        let data = fields[window + 1];
        if (candidate.starts_with("ssh-")
            || candidate.starts_with("ecdsa-")
            || candidate.starts_with("sk-"))
            && !data.is_empty()
            && data
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '=' || c == '/')
        {
            let comment = fields[window + 2..].join(" ");
            return Some((candidate.to_string(), data.to_string(), comment));
        }
    }
    None
}

/// Append a pasted public key after OpenSSH validation, with a timestamped backup.
pub async fn add_authorized_device(line: &str, label: &str, backup_dir: &Path) -> Result<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        bail!("No key supplied");
    }
    let Some((key_type, data, mut comment)) = parse_public_key(trimmed) else {
        bail!("This does not look like a supported SSH public key");
    };
    let label = label.trim();
    if !label.is_empty() {
        if !valid_label(label) {
            bail!("Invalid device name. Use up to 32 simple ASCII characters.");
        }
        comment = label.to_string();
    }
    if !crate::platform::command_exists("ssh-keygen") {
        bail!("ssh-keygen is required to validate public keys safely");
    }
    // Validate by piping the key into ssh-keygen -lf -.
    let mut child = AsyncCommand::new("ssh-keygen")
        .args(["-lf", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(format!("{key_type} {data}\n").as_bytes())
            .await?;
    }
    let status = child.wait().await?;
    if !status.success() {
        bail!("The supplied public key failed OpenSSH validation; nothing was changed");
    }
    let keydir = home_ssh();
    let file = keydir.join("authorized_keys");
    if keydir.is_symlink() || file.is_symlink() {
        bail!("Refusing to modify a symbolic-link .ssh/authorized_keys path for safety");
    }
    if let Ok(existing) = fs::read_to_string(&file).await {
        if existing.contains(&data) {
            return Ok("This public key is already present in authorized_keys.".into());
        }
    }
    let mut backup = None;
    if file.exists() {
        let stamp = Local::now().format("%Y%m%d-%H%M%S");
        let destination = backup_dir.join(format!("authorized_keys-backup-{stamp}-add.bak"));
        fs::copy(&file, &destination).await?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&destination, std::fs::Permissions::from_mode(0o600)).await;
        }
        backup = Some(destination);
    }
    let mut content = fs::read_to_string(&file).await.unwrap_or_default();
    if !content.is_empty() && !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(&format!("{key_type} {data} {comment}\n"));
    crate::persistence::atomic_write(&file, content.as_bytes(), Some(0o600))?;
    let mut message = "Device key added to authorized_keys.".to_string();
    if let Some(path) = backup {
        message.push_str(&format!(" Backup: {}", path.display()));
    }
    Ok(message)
}

/// Remove one authorized key line by number, with a backup copy first.
pub async fn revoke_authorized_key(line_number: usize, backup_dir: &Path) -> Result<String> {
    let keydir = home_ssh();
    let file = keydir.join("authorized_keys");
    let content = fs::read_to_string(&file)
        .await
        .context("reading authorized_keys")?;
    let lines: Vec<&str> = content.lines().collect();
    if line_number == 0 || line_number > lines.len() {
        bail!("no such authorized key line");
    }
    let stamp = Local::now().format("%Y%m%d-%H%M%S");
    let destination = backup_dir.join(format!("authorized_keys-backup-{stamp}-revoke.bak"));
    fs::copy(&file, &destination).await?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&destination, std::fs::Permissions::from_mode(0o600)).await;
    }
    let mut updated = String::new();
    for (index, line) in lines.iter().enumerate() {
        if index + 1 != line_number {
            updated.push_str(line);
            updated.push('\n');
        }
    }
    crate::persistence::atomic_write(&file, updated.as_bytes(), Some(0o600))?;
    Ok(format!(
        "Access key revoked. Backup: {}",
        destination.display()
    ))
}

// ── Security audit and safe baseline ─────────────────────────────────────────

pub async fn run_security_audit(result_marker: &Path) -> SshAudit {
    let mut audit = SshAudit {
        baseline_result: read_marker(result_marker),
        ..Default::default()
    };
    let sshd = find_system_executable("sshd");
    if sshd.is_none() {
        audit.rows.push(SshAuditRow {
            name: "OpenSSH server",
            value: "not installed".into(),
            verdict: "warn",
            note: "Install the OpenSSH server package to use SSH control.".into(),
        });
        return audit;
    }
    let mut config = None;
    if let Some(program) = sshd.as_deref() {
        config = command_text(program, &["-T"], 4)
            .await
            .filter(|text| !text.is_empty());
    }
    if let Some(config) = config.as_deref() {
        audit.config_readable = true;
        audit.rows = audit_rows_from_config(config);
        audit.host_keys = host_key_fingerprints(config);
    }
    let status = collect_ssh_overview().await;
    audit.listeners = status.listeners;
    audit.firewall = firewall_label().await;
    audit
}

/// Build audit rows from an `sshd -T` dump (also used after a privileged run).
pub fn audit_rows_from_config(config: &str) -> Vec<SshAuditRow> {
    let mut rows = Vec::new();
    let permitroot = sshd_value(config, "permitrootlogin").unwrap_or_else(|| "unknown".into());
    let root_ok = permitroot == "no" || permitroot == "prohibit-password";
    rows.push(SshAuditRow {
        name: "PermitRootLogin",
        verdict: if root_ok { "ok" } else { "warn" },
        value: permitroot,
        note: if root_ok {
            String::new()
        } else {
            "review".into()
        },
    });
    let pubkey = sshd_value(config, "pubkeyauthentication").unwrap_or_else(|| "unknown".into());
    let pubkey_ok = pubkey == "yes";
    rows.push(SshAuditRow {
        name: "PubkeyAuthentication",
        verdict: if pubkey_ok { "ok" } else { "warn" },
        value: pubkey,
        note: if pubkey_ok {
            String::new()
        } else {
            "enable".into()
        },
    });
    let password = sshd_value(config, "passwordauthentication").unwrap_or_else(|| "unknown".into());
    let password_off = password == "no";
    rows.push(SshAuditRow {
        name: "PasswordAuthentication",
        verdict: if password_off { "ok" } else { "warn" },
        value: password,
        note: if password_off {
            "key-only".into()
        } else {
            "password login enabled".into()
        },
    });
    let maxtries = sshd_value(config, "maxauthtries").unwrap_or_else(|| "unknown".into());
    let tries_ok = maxtries
        .parse::<u32>()
        .map(|value| (1..=6).contains(&value))
        .unwrap_or(false);
    rows.push(SshAuditRow {
        name: "MaxAuthTries",
        verdict: if tries_ok { "ok" } else { "warn" },
        value: maxtries,
        note: if tries_ok {
            String::new()
        } else {
            "consider 4".into()
        },
    });
    let x11 = sshd_value(config, "x11forwarding").unwrap_or_else(|| "unknown".into());
    let x11_off = x11 == "no";
    rows.push(SshAuditRow {
        name: "X11Forwarding",
        verdict: if x11_off { "ok" } else { "warn" },
        value: x11,
        note: if x11_off {
            String::new()
        } else {
            "review".into()
        },
    });
    let port = sshd_value(config, "port").unwrap_or_else(|| "unknown".into());
    rows.push(SshAuditRow {
        name: "Port",
        verdict: "",
        value: port,
        note: String::new(),
    });
    rows
}

fn host_key_fingerprints(config: &str) -> String {
    if !crate::platform::command_exists("ssh-keygen") {
        return "ssh-keygen unavailable".into();
    }
    let mut list = String::new();
    for line in config.lines() {
        let mut parts = line.split_whitespace();
        if parts.next() != Some("hostkey") {
            continue;
        }
        let Some(hostkey) = parts.next() else {
            continue;
        };
        let public = format!("{hostkey}.pub");
        if let Ok(output) = Command::new("ssh-keygen").args(["-lf", &public]).output() {
            let text = String::from_utf8_lossy(&output.stdout);
            if let Some(fingerprint) = text
                .lines()
                .next()
                .and_then(|value| value.split_whitespace().nth(1))
            {
                let name = hostkey.rsplit('/').next().unwrap_or(hostkey);
                list.push_str(&format!("{name}: {fingerprint}; "));
            }
        }
    }
    if list.is_empty() {
        "public host-key fingerprints unavailable".into()
    } else {
        list
    }
}

async fn firewall_label() -> String {
    if crate::platform::command_exists("ufw") {
        if let Some(text) = command_text_lenient("ufw", &["status"], 3).await {
            let lowered = text.to_lowercase();
            if lowered.contains("status: active") {
                return "UFW active (review inbound SSH rule)".into();
            }
            if lowered.contains("status: inactive") {
                return "UFW inactive".into();
            }
        }
        return "UFW status unavailable (unknown)".into();
    }
    if crate::platform::command_exists("firewall-cmd") {
        if let Some(state) = command_text("firewall-cmd", &["--state"], 3).await {
            if state == "running" {
                return "firewalld running (review inbound SSH rule)".into();
            }
            return format!("firewalld: {state}");
        }
        return "firewalld state unavailable (unknown)".into();
    }
    "not detected / unknown".into()
}

pub fn read_marker(path: &Path) -> String {
    std::fs::read_to_string(path)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_default()
}

/// Apply the safe sshd baseline through a sudo-backed terminal task.
///
/// Checks the standard sshd_config.d include first; the wrapper installs the
/// managed drop-in, validates it with `sshd -t`/`sshd -T`, reloads the service
/// and rolls back on any failure. The outcome is written to `result_path`.
pub fn apply_security_baseline_in_terminal(result_path: &Path, tasks_dir: &Path) -> Result<()> {
    let Some(sshd) = find_system_executable("sshd") else {
        bail!("Install OpenSSH server before applying a server profile");
    };
    let main_config = Path::new("/etc/ssh/sshd_config");
    let include_present = std::fs::read_to_string(main_config)
        .map(|raw| {
            raw.lines().any(|line| {
                let lowered = line.trim().to_ascii_lowercase();
                lowered.starts_with("include ") && lowered.contains("/etc/ssh/sshd_config.d/*.conf")
            })
        })
        .unwrap_or(false);
    if !include_present {
        bail!(
            "This system does not expose the standard sshd_config.d include. No file was changed. Use the security audit and configure the equivalent directives in your SSH server configuration."
        );
    }
    let backup = tasks_dir.join("sshd-dropin-backup");
    let stage = tasks_dir.join("sshd-dropin-stage");
    let body = format!(
        "rc=0\n\
         had=0\n\
         dropin=/etc/ssh/sshd_config.d/00-sakura-netscope.conf\n\
         if sudo test -e \"$dropin\"; then had=1; sudo cat \"$dropin\" > {backup_q}; fi\n\
         printf '%s\\n' \
         '# Managed by Sakura NetScope — safe SSH baseline' \
         'PermitRootLogin no' \
         'PubkeyAuthentication yes' \
         'PermitEmptyPasswords no' \
         'MaxAuthTries 4' \
         'LoginGraceTime 30' \
         'X11Forwarding no' \
         | sudo tee {stage_q} >/dev/null\n\
         if ! sudo install -m 644 {stage_q} \"$dropin\"; then\n\
         \x20\x20 if [ \"$had\" = 1 ]; then sudo install -m 644 {backup_q} \"$dropin\" || true; else sudo rm -f \"$dropin\" || true; fi\n\
         \x20\x20 printf 'FAIL|install' > {result_q}\n\
         \x20\x20 rc=1\n\
         elif ! sudo {sshd_q} -t >/dev/null 2>&1; then\n\
         \x20\x20 if [ \"$had\" = 1 ]; then sudo install -m 644 {backup_q} \"$dropin\" || true; else sudo rm -f \"$dropin\" || true; fi\n\
         \x20\x20 printf 'FAIL|validate' > {result_q}\n\
         \x20\x20 rc=1\n\
         else\n\
         \x20\x20 effective=$(sudo {sshd_q} -T 2>/dev/null || true)\n\
         \x20\x20 permit=$(printf '%s\\n' \"$effective\" | awk '$1==\"permitrootlogin\" {{print $2; exit}}')\n\
         \x20\x20 pubkey=$(printf '%s\\n' \"$effective\" | awk '$1==\"pubkeyauthentication\" {{print $2; exit}}')\n\
         \x20\x20 tries=$(printf '%s\\n' \"$effective\" | awk '$1==\"maxauthtries\" {{print $2; exit}}')\n\
         \x20\x20 x11=$(printf '%s\\n' \"$effective\" | awk '$1==\"x11forwarding\" {{print $2; exit}}')\n\
         \x20\x20 if [ \"$permit\" != no ] || [ \"$pubkey\" != yes ] || [ \"$tries\" != 4 ] || [ \"$x11\" != no ]; then\n\
         \x20\x20\x20\x20 if [ \"$had\" = 1 ]; then sudo install -m 644 {backup_q} \"$dropin\" || true; else sudo rm -f \"$dropin\" || true; fi\n\
         \x20\x20\x20\x20 printf 'FAIL|effective-values' > {result_q}\n\
         \x20\x20\x20\x20 rc=1\n\
         \x20\x20 else\n\
         \x20\x20\x20\x20 printf 'OK|applied' > {result_q}\n\
         \x20\x20 fi\n\
         \x20\x20 if [ \"$rc\" = 0 ]; then\n\
         \x20\x20\x20\x20 if command -v systemctl >/dev/null 2>&1 && systemctl is-active --quiet ssh.service 2>/dev/null; then sudo systemctl reload ssh.service || true; fi\n\
         \x20\x20\x20\x20 if command -v systemctl >/dev/null 2>&1 && systemctl is-active --quiet sshd.service 2>/dev/null; then sudo systemctl reload sshd.service || true; fi\n\
         \x20\x20 fi\n\
         fi\n\
         rm -f {stage_q} 2>/dev/null || :\n\
         test \"$rc\" = 0\n",
        backup_q = shell_quote(&backup.display().to_string()),
        stage_q = shell_quote(&stage.display().to_string()),
        result_q = shell_quote(&result_path.display().to_string()),
        sshd_q = shell_quote(&sshd.display().to_string()),
    );
    run_in_terminal("Apply safe SSH baseline", &body, tasks_dir)
}

// ── Quick Connect ────────────────────────────────────────────────────────────

pub fn quick_connect_details(address: &str, port: u16, user: &str) -> (String, String) {
    let host = if address.contains(':') {
        format!("[{address}]")
    } else {
        address.to_string()
    };
    let command = format!("ssh -p {port} {user}@{host}");
    let uri = format!("ssh://{user}@{host}:{port}");
    (command, uri)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_key_lines_are_parsed_with_comments() {
        let line =
            "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGxkZGF0YSB0cG9uZSB3b3JrLWxhcHRvcA== work-laptop";
        let parsed = parse_public_key(line).unwrap();
        assert_eq!(parsed.0, "ssh-ed25519");
        assert_eq!(parsed.2, "work-laptop");
        assert!(parse_public_key("not a key line").is_none());
    }

    #[test]
    fn history_entries_round_trip_and_keep_labels() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ssh_history.tsv");
        let entries = ssh_history_add(&path, "server.example", "alice", "2222").unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].host, "server.example");
        assert_eq!(entries[0].port, "2222");
        let renamed = ssh_history_rename(&path, 0, "work laptop").unwrap();
        assert_eq!(renamed[0].label, "work laptop");
        let refreshed = ssh_history_add(&path, "server.example", "alice", "2222").unwrap();
        assert_eq!(refreshed.len(), 1);
        assert_eq!(refreshed[0].label, "work laptop");
        let removed = ssh_history_delete(&path, 0).unwrap();
        assert!(removed.is_empty());
    }

    #[test]
    fn history_file_rejects_injected_fields() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ssh_history.tsv");
        std::fs::write(
            &path,
            "2026-01-01 10:00|host with space|x|22|\n2026-01-01 10:00|host; rm -rf|x|22|\nbad stamp|host|x|22|label\n",
        )
        .unwrap();
        let entries = load_ssh_history(&path);
        assert!(entries.is_empty());
    }

    #[test]
    fn interactive_ssh_arguments_force_a_remote_tty_and_keep_port_separate() {
        let args = ssh_client_arguments("192.168.1.105", "u0_a123", Some("8022")).unwrap();
        let args = args
            .iter()
            .map(|value| value.to_string_lossy().to_string())
            .collect::<Vec<_>>();
        assert_eq!(
            args,
            vec![
                "-tt",
                "-o",
                "ConnectTimeout=10",
                "-p",
                "8022",
                "u0_a123@192.168.1.105",
            ]
            .into_iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
        );
    }

    #[test]
    fn interactive_ssh_arguments_bracket_ipv6_and_reject_invalid_ports() {
        let args = ssh_client_arguments("2001:db8::10", "u0_a123", None).unwrap();
        assert_eq!(
            args.last().unwrap().to_string_lossy(),
            "u0_a123@[2001:db8::10]"
        );
        assert!(ssh_client_arguments("192.168.1.105", "u0_a123", Some("0")).is_err());
        assert!(ssh_client_arguments("192.168.1.105", "u0_a123", Some("eighty")).is_err());
    }

    #[test]
    fn service_action_plan_uses_typed_arguments_and_unmasks_before_start() {
        assert_eq!(
            server_action_plan("enable", "systemd", "sshd.service", "DISABLED").unwrap(),
            vec![(
                "systemctl".to_string(),
                vec!["enable".to_string(), "sshd.service".to_string()]
            )]
        );
        assert_eq!(
            server_action_plan("start", "systemd", "sshd.service", "MASKED").unwrap(),
            vec![
                (
                    "systemctl".to_string(),
                    vec!["unmask".to_string(), "sshd.service".to_string()]
                ),
                (
                    "systemctl".to_string(),
                    vec!["start".to_string(), "sshd.service".to_string()]
                ),
            ]
        );
        assert!(server_action_plan("enable", "systemd", "sshd.service;touch", "DISABLED").is_err());
        assert!(server_action_plan("enable", "unknown", "sshd.service", "DISABLED").is_err());
    }

    #[test]
    fn audit_rows_classify_effective_values() {
        let config = "port 22\npermitrootlogin no\npubkeyauthentication yes\npasswordauthentication yes\nmaxauthtries 10\nx11forwarding yes\n";
        let rows = audit_rows_from_config(config);
        let verdict = |name: &str| {
            rows.iter()
                .find(|row| row.name == name)
                .map(|row| row.verdict)
                .unwrap()
        };
        assert_eq!(verdict("PermitRootLogin"), "ok");
        assert_eq!(verdict("PubkeyAuthentication"), "ok");
        assert_eq!(verdict("PasswordAuthentication"), "warn");
        assert_eq!(verdict("MaxAuthTries"), "warn");
        assert_eq!(verdict("X11Forwarding"), "warn");
    }

    #[test]
    fn endpoints_split_ipv4_and_ipv6() {
        assert_eq!(
            split_endpoint("192.168.1.2:22"),
            Some(("192.168.1.2".to_string(), "22".to_string()))
        );
        assert_eq!(
            split_endpoint("[2001:db8::1]:2222"),
            Some(("2001:db8::1".to_string(), "2222".to_string()))
        );
    }

    #[test]
    fn quick_connect_builds_command_and_uri() {
        let (command, uri) = quick_connect_details("192.168.1.20", 22, "sakura");
        assert_eq!(command, "ssh -p 22 sakura@192.168.1.20");
        assert_eq!(uri, "ssh://sakura@192.168.1.20:22");
        let (command, _) = quick_connect_details("2001:db8::5", 2222, "u");
        assert_eq!(command, "ssh -p 2222 u@[2001:db8::5]");
    }

    #[test]
    fn stamps_are_validated_strictly() {
        assert!(valid_stamp("2026-01-01 10:00"));
        assert!(!valid_stamp("2026-01-01"));
        assert!(!valid_stamp("not-a-stamp 10:0x"));
    }
}
