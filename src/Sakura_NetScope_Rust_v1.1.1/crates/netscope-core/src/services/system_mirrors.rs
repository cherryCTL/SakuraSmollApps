//! Read-only test of the active system package sources.
//!
//! Discovers the mirror/cache URLs actually configured on this machine
//! (APT classic and Deb822 sources, pacman, RPM `.repo` files, Nix
//! substituters and Flatpak remotes) and probes each endpoint. Nothing on the
//! system is modified.

use crate::model::Settings;
use chrono::Local;
use futures_util::{StreamExt, stream};
use reqwest::{Client, Proxy};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{sync::mpsc::UnboundedSender, time::timeout};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OsIdentity {
    pub name: String,
    pub id: String,
    pub version: String,
    pub arch: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SystemMirrorEntry {
    pub source: String,
    pub url: String,
    /// WAIT / TESTING / UP / HTTP xxx / DOWN.
    pub state: String,
    pub code: String,
    pub ms: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SystemMirrorScan {
    pub identity: OsIdentity,
    pub entries: Vec<SystemMirrorEntry>,
    pub scanned_at: Option<chrono::DateTime<Local>>,
    pub note: String,
}

/// Incremental probe result sent while a scan is running.
#[derive(Clone, Debug, PartialEq)]
pub struct MirrorProbeUpdate {
    pub index: usize,
    pub state: String,
    pub code: String,
    pub ms: u64,
}

pub fn read_os_identity() -> OsIdentity {
    let mut identity = OsIdentity {
        name: "Linux".into(),
        id: "unknown".into(),
        version: String::new(),
        arch: std::env::consts::ARCH.into(),
    };
    let Ok(raw) = std::fs::read_to_string("/etc/os-release") else {
        return identity;
    };
    for line in raw.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value
            .trim()
            .trim_matches('"')
            .trim_matches('\'')
            .trim_end_matches('\r');
        match key.trim() {
            "ID" => identity.id = value.to_lowercase(),
            "VERSION_ID" => identity.version = value.to_string(),
            "PRETTY_NAME" => identity.name = value.to_string(),
            _ => {}
        }
    }
    identity
}

fn expand_url(url: &str, identity: &OsIdentity) -> Option<String> {
    let arch = &identity.arch;
    let version = if identity.version.is_empty() {
        "current"
    } else {
        &identity.version
    };
    let mut expanded = url.replace("$repo", "core");
    expanded = expanded.replace("${arch}", arch);
    expanded = expanded.replace("$arch", arch);
    expanded = expanded.replace("${basearch}", arch);
    expanded = expanded.replace("$basearch", arch);
    expanded = expanded.replace("${releasever}", version);
    expanded = expanded.replace("$releasever", version);
    if expanded.contains('$') {
        return None;
    }
    Some(expanded)
}

fn http_token(value: &str) -> Option<String> {
    let value = value.trim().trim_end_matches(',').trim_matches('"');
    if value.starts_with("http://") || value.starts_with("https://") {
        Some(value.to_string())
    } else {
        None
    }
}

/// Discover every active HTTP(S) package/cache URL in supported configuration.
pub fn collect_active_system_mirrors() -> (OsIdentity, Vec<(String, String)>) {
    let identity = read_os_identity();
    let mut found: Vec<(String, String)> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut add = |source: String, url: String| {
        let Some(url) = expand_url(&url, &identity) else {
            return;
        };
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return;
        }
        if seen.contains(&url) {
            return;
        }
        seen.push(url.clone());
        found.push((source, url));
    };

    // APT classic .list syntax.
    for path in list_files("/etc/apt/sources.list", "/etc/apt/sources.list.d", "list") {
        if let Ok(raw) = std::fs::read_to_string(&path) {
            let label = format!("APT:{}", file_name(&path));
            for line in raw.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                let fields: Vec<&str> = trimmed.split_whitespace().collect();
                if fields
                    .first()
                    .is_some_and(|first| *first == "deb" || *first == "deb-src")
                {
                    let mut index = 2;
                    if fields.get(1).is_some_and(|value| value.starts_with('[')) {
                        index = 3;
                    }
                    if let Some(field) = fields.get(index) {
                        if let Some(url) = http_token(field) {
                            add(label.clone(), url);
                        }
                    }
                }
            }
        }
    }

    // APT Deb822 .sources syntax (stanzas with Enabled:/URIs: keys).
    for path in list_files("", "/etc/apt/sources.list.d", "sources") {
        if let Ok(raw) = std::fs::read_to_string(&path) {
            let label = format!("APT:{}", file_name(&path));
            let mut enabled = true;
            let mut in_uris = false;
            for line in raw.lines() {
                if line.trim_start().starts_with('#') {
                    continue;
                }
                let indented = line.starts_with(' ') || line.starts_with('\t');
                if line.trim().is_empty() {
                    in_uris = false;
                    continue;
                }
                if indented {
                    // Continuation line for the previous multi-value key.
                    if in_uris && enabled {
                        for token in line.trim().split(',') {
                            if let Some(url) = http_token(token) {
                                add(label.clone(), url);
                            }
                        }
                    }
                    continue;
                }
                let Some((key, value)) = line.trim().split_once(':') else {
                    in_uris = false;
                    continue;
                };
                match key.trim().to_ascii_lowercase().as_str() {
                    "enabled" => {
                        let lowered = value.trim().to_ascii_lowercase();
                        enabled = lowered != "no" && lowered != "false" && lowered != "0";
                        in_uris = false;
                    }
                    "uris" => {
                        in_uris = true;
                        if enabled {
                            for token in value.split(',') {
                                if let Some(url) = http_token(token) {
                                    add(label.clone(), url);
                                }
                            }
                        }
                    }
                    _ => in_uris = false,
                }
            }
        }
    }

    // Arch: active Server entries from pacman's standard files.
    for path in ["/etc/pacman.d/mirrorlist", "/etc/pacman.conf"] {
        let path = Path::new(path);
        if !path.is_file() {
            continue;
        }
        if let Ok(raw) = std::fs::read_to_string(path) {
            let label = format!("pacman:{}", file_name(path));
            for line in raw.lines() {
                let trimmed = line.trim_start();
                if let Some(rest) = trimmed.strip_prefix("Server") {
                    let rest = rest.trim_start();
                    if let Some(value) = rest.strip_prefix('=') {
                        let url = value
                            .trim()
                            .split([' ', '#'])
                            .next()
                            .unwrap_or_default()
                            .to_string();
                        if let Some(url) = http_token(&url) {
                            add(label.clone(), url);
                        }
                    }
                }
            }
        }
    }

    // RPM repositories (Fedora/RHEL/openSUSE): only enabled repo sections.
    for directory in ["/etc/yum.repos.d", "/etc/dnf/repos.d", "/etc/zypp/repos.d"] {
        for path in list_files("", directory, "repo") {
            if let Ok(raw) = std::fs::read_to_string(&path) {
                let label = format!("repo:{}", file_name(&path));
                let mut enabled = true;
                for line in raw.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
                        continue;
                    }
                    if trimmed.starts_with('[') && trimmed.ends_with(']') {
                        enabled = true;
                        continue;
                    }
                    let Some((key, value)) = trimmed.split_once('=') else {
                        continue;
                    };
                    match key.trim().to_ascii_lowercase().as_str() {
                        "enabled" => {
                            let value = value.trim();
                            enabled = !(value == "0" || value.starts_with("0 "));
                        }
                        "baseurl" | "metalink" | "mirrorlist" => {
                            if enabled {
                                for token in value.split_whitespace() {
                                    if let Some(url) = http_token(token) {
                                        add(label.clone(), url);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    // Nix binary cache substituters from the current config files.
    let mut nix_paths = vec![PathBuf::from("/etc/nix/nix.conf")];
    if let Some(config_home) = std::env::var_os("XDG_CONFIG_HOME") {
        nix_paths.push(PathBuf::from(config_home).join("nix/nix.conf"));
    } else if let Some(home) = dirs::home_dir() {
        nix_paths.push(home.join(".config/nix/nix.conf"));
    }
    for path in nix_paths {
        if !path.is_file() {
            continue;
        }
        if let Ok(raw) = std::fs::read_to_string(&path) {
            let label = format!("nix:{}", file_name(&path));
            for line in raw.lines() {
                let trimmed = line.trim_start();
                if trimmed.starts_with('#') {
                    continue;
                }
                let lowered = trimmed.to_ascii_lowercase();
                if lowered.starts_with("substituters") && trimmed.contains('=') {
                    let Some((_, value)) = trimmed.split_once('=') else {
                        continue;
                    };
                    for token in value.split(',') {
                        if let Some(url) = http_token(token) {
                            add(label.clone(), url);
                        }
                    }
                }
            }
        }
    }

    // Flatpak: the remotes the user actually has configured.
    for (source, url) in collect_flatpak_remotes() {
        add(source, url);
    }

    (identity, found)
}

/// Flatpak remotes as (label, url) pairs; runs `flatpak remotes` when
/// installed. v0.9.91: BOTH installations are queried — the system remotes
/// and the user's own (`--user`; a per-user flathub — the way desktop
/// stores and per-user installs set their remotes — never reached the scan
/// before because `flatpak remotes` defaults to the system installation
/// alone), each with the explicit `--columns=name,url` (the old
/// `--show-details` flag could fight the column list on some flatpak
/// releases). The same remote configured for both installations dedupes by
/// URL through the collector's `seen` list.
fn collect_flatpak_remotes() -> Vec<(String, String)> {
    if !crate::platform::command_exists("flatpak") {
        return Vec::new();
    }
    let mut remotes = Vec::new();
    for installation in ["--system", "--user"] {
        let output = Command::new("flatpak")
            .args([installation, "remotes", "--columns=name,url"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output();
        let Ok(output) = output else {
            continue;
        };
        let raw = String::from_utf8_lossy(&output.stdout);
        for line in raw.lines() {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() >= 2 {
                if let Some(url) = http_token(fields[1]) {
                    remotes.push((format!("flatpak:{}", fields[0]), url));
                }
            }
        }
    }
    remotes
}

fn list_files(fixed: &str, directory: &str, extension: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if !fixed.is_empty() {
        let path = Path::new(fixed);
        if path.is_file() {
            paths.push(path.to_path_buf());
        }
    }
    if let Ok(entries) = std::fs::read_dir(directory) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) == Some(extension)
                && path.is_file()
            {
                paths.push(path);
            }
        }
    }
    paths.sort();
    paths
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("system")
        .to_string()
}

/// Probe one mirror URL with a HEAD request following redirects.
async fn probe_mirror(url: &str, client: &Client) -> (String, String, u64) {
    let start = Instant::now();
    let request = client.head(url).send();
    match timeout(Duration::from_secs(4), request).await {
        Ok(Ok(response)) => {
            let code = response.status().as_u16();
            let ms = start.elapsed().as_millis() as u64;
            if code < 400 {
                ("UP".into(), code.to_string(), ms)
            } else {
                (format!("HTTP {code}"), code.to_string(), ms)
            }
        }
        Ok(Err(_)) => (
            "DOWN".into(),
            "--".into(),
            start.elapsed().as_millis() as u64,
        ),
        Err(_) => ("DOWN".into(), "--".into(), 4000),
    }
}

fn build_client(settings: &Settings) -> Option<Client> {
    let mut builder = Client::builder()
        .redirect(reqwest::redirect::Policy::limited(4))
        .connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(4))
        .user_agent(concat!("SakuraNetScope/", env!("CARGO_PKG_VERSION")));
    if settings.use_proxy_for_tests && !settings.proxy_url.trim().is_empty() {
        let proxy = Proxy::all(settings.proxy_url.trim()).ok()?;
        builder = builder.proxy(proxy);
    }
    builder.build().ok()
}

/// v0.4.3: discovery without probing. Reads the OS identity and every
/// configured mirror source from disk (no network access), and builds the
/// scan the Current-mirrors island shows on first paint: exact distro name in
/// the heading and all update mirrors as WAIT cards. The Test button then
/// upgrades those rows to real probe results.
pub fn discovery_only_scan() -> SystemMirrorScan {
    let (identity, sources) = collect_active_system_mirrors();
    let entries = sources
        .into_iter()
        .map(|(source, url)| SystemMirrorEntry {
            source,
            url,
            state: "WAIT".into(),
            code: "--".into(),
            ms: "--".into(),
        })
        .collect::<Vec<_>>();
    SystemMirrorScan {
        identity,
        entries,
        scanned_at: None,
        note: String::new(),
    }
}

/// Probe every discovered endpoint with bounded concurrency. Progress updates
/// stream out as each endpoint completes so the UI can render partial results
/// like the reference implementation.
pub async fn scan_system_mirrors(
    settings: &Settings,
    progress: Option<UnboundedSender<MirrorProbeUpdate>>,
) -> SystemMirrorScan {
    let (identity, sources) = collect_active_system_mirrors();
    let entries = sources
        .into_iter()
        .map(|(source, url)| SystemMirrorEntry {
            source,
            url,
            state: "TESTING".into(),
            code: "--".into(),
            ms: "--".into(),
        })
        .collect::<Vec<_>>();
    let mut scan = SystemMirrorScan {
        identity,
        entries,
        scanned_at: None,
        note: String::new(),
    };
    if scan.entries.is_empty() {
        scan.note =
            "No active HTTP(S) package mirrors were found in supported configuration files. Supported: APT sources, pacman mirrorlist, RPM .repo files, Nix substituters and Flatpak remotes."
                .into();
        scan.scanned_at = Some(Local::now());
        return scan;
    }
    let Some(client) = build_client(settings) else {
        scan.note = "The HTTP client could not be created for mirror probes.".into();
        scan.scanned_at = Some(Local::now());
        return scan;
    };

    let shared: Arc<Mutex<Vec<SystemMirrorEntry>>> = Arc::new(Mutex::new(scan.entries.clone()));
    let urls: Vec<String> = scan.entries.iter().map(|entry| entry.url.clone()).collect();
    let sender = progress;
    stream::iter(urls.into_iter().enumerate().map(|(index, url)| {
        let client = client.clone();
        let shared = shared.clone();
        let sender = sender.clone();
        async move {
            let (state, code, ms) = probe_mirror(&url, &client).await;
            let update = MirrorProbeUpdate {
                index,
                state: state.clone(),
                code: code.clone(),
                ms,
            };
            if let Ok(mut entries) = shared.lock() {
                if let Some(entry) = entries.get_mut(index) {
                    entry.state = state;
                    entry.code = code;
                    entry.ms = ms.to_string();
                }
            }
            if let Some(sender) = sender {
                let _ = sender.send(update);
            }
        }
    }))
    .buffer_unordered(4)
    .collect::<Vec<_>>()
    .await;

    if let Ok(entries) = shared.lock() {
        scan.entries = entries.clone();
    }
    let total = scan.entries.len();
    let up = scan
        .entries
        .iter()
        .filter(|entry| entry.state == "UP")
        .count();
    scan.note = format!("Scan complete: {total} endpoint(s) checked, {up} reachable.");
    scan.scanned_at = Some(Local::now());
    scan
}

/// Never display URL user-info (possible username/password).
pub fn display_url(url: &str) -> String {
    if let Some((scheme, rest)) = url.split_once("://") {
        if rest.contains('@') {
            if let Some(stripped) = rest.rsplit('@').next() {
                return format!("{scheme}://{stripped}");
            }
        }
    }
    url.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_variables_are_expanded_and_unresolvable_urls_are_skipped() {
        let identity = OsIdentity {
            name: "Test OS".into(),
            id: "test".into(),
            version: "42".into(),
            arch: "x86_64".into(),
        };
        assert_eq!(
            expand_url("https://mirror.test/$repo/os/$arch/", &identity).as_deref(),
            Some("https://mirror.test/core/os/x86_64/")
        );
        assert_eq!(
            expand_url("https://mirror.test/${releasever}/base", &identity).as_deref(),
            Some("https://mirror.test/42/base")
        );
        assert_eq!(expand_url("https://mirror.test/$mirror", &identity), None);
        let empty = OsIdentity {
            version: String::new(),
            ..identity.clone()
        };
        assert_eq!(
            expand_url("https://mirror.test/$releasever/", &empty).as_deref(),
            Some("https://mirror.test/current/")
        );
    }

    #[test]
    fn user_info_is_never_displayed() {
        assert_eq!(
            display_url("https://alice:secret@mirror.test/file"),
            "https://mirror.test/file"
        );
        assert_eq!(
            display_url("https://mirror.test/file"),
            "https://mirror.test/file"
        );
    }

    #[test]
    fn os_identity_has_arch_and_id_fallbacks() {
        let identity = read_os_identity();
        assert!(!identity.arch.is_empty());
        assert!(!identity.id.is_empty());
    }

    #[test]
    fn http_tokens_accept_only_absolute_http_urls() {
        assert_eq!(
            http_token(" https://mirror.test/file "),
            Some("https://mirror.test/file".to_string())
        );
        assert_eq!(http_token("mirror.test/file"), None);
        assert_eq!(http_token("file:///local/path"), None);
    }

    #[test]
    fn discovery_only_scan_is_populated_without_probing() {
        // v0.4.3: the pre-scan state carries the identity (exact distro name,
        // arch) and every configured mirror in WAIT state, so the island can
        // render before the first Test press.
        let scan = discovery_only_scan();
        assert!(!scan.identity.name.is_empty());
        assert!(!scan.identity.arch.is_empty());
        assert!(scan.scanned_at.is_none());
        assert!(scan.note.is_empty());
        for entry in &scan.entries {
            assert_eq!(entry.state, "WAIT");
            assert_eq!(entry.ms, "--");
            assert!(entry.url.starts_with("http://") || entry.url.starts_with("https://"));
        }
    }
}
