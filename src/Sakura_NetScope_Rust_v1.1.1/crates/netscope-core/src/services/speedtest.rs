//! Speed test: latency, download and upload against ordered endpoint lists.
//!
//! Endpoint health survives restarts (`speedtest-health.conf`): temporary
//! failures cool down for ten minutes, unsupported endpoints are only retried
//! in ALL mode, and a bounded attempt log records every transfer for
//! diagnostics. INSIDE tests always use the normal system route; GLOBAL tests
//! honour the speed-test proxy mode.

use crate::model::Settings;
use anyhow::{Context, Result, bail};
use chrono::Local;
use futures_util::StreamExt;
use reqwest::{Client, Proxy};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::Instant,
};
use tokio::{sync::mpsc::UnboundedSender, time::Duration};

const SPEED_SECONDS: u64 = 8;
const SPEED_UP_BYTES: usize = 16_000_000;
const ST_FAILURE_COOLDOWN: i64 = 600;
const ATTEMPT_LOG_LIMIT: usize = 300;

/// Error text produced when a run is stopped through its cancel flag.
/// The caller treats this exact message as a cancellation, not a failure.
pub const SPEED_TEST_CANCELLED: &str = "Cancelled";

fn is_cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Relaxed))
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpeedTestPaths {
    pub endpoints_file: PathBuf,
    pub health_file: PathBuf,
    pub attempt_log: PathBuf,
}

impl SpeedTestPaths {
    pub fn from_config_dir(config_dir: &Path) -> Self {
        Self {
            endpoints_file: config_dir.join("speedtest.conf"),
            health_file: config_dir.join("speedtest-health.conf"),
            attempt_log: config_dir.join("speedtest-attempts.log"),
        }
    }
}

/// Live progress update sent while a test is running.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpeedProgress {
    pub phase: String,
    pub endpoint: String,
    pub live_mbps: f64,
    pub bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpeedTestResult {
    pub scope: String,
    pub latency_ms: Option<u64>,
    pub jitter_ms: Option<u64>,
    pub download_mbps: Option<f64>,
    pub upload_mbps: Option<f64>,
    pub download_server: String,
    pub upload_server: String,
    pub download_route: String,
    pub upload_route: String,
    pub bytes_used: u64,
    pub tested_endpoints: usize,
    pub ok_endpoints: usize,
    pub completed_at: chrono::DateTime<Local>,
    pub message: String,
}

const INSIDE_DOWN: &[&str] = &[
    "https://speedme.ir/backend/garbage.php",
    "https://st.bardia.tech/backend/garbage.php",
    "https://mirror.arvancloud.ir/ubuntu/ls-lR.gz",
    "https://mirrors.pardisco.co/ubuntu/ls-lR.gz",
    "https://mirror.iranserver.com/ubuntu/ls-lR.gz",
    "https://mirror.aminidc.com/ubuntu/ls-lR.gz",
    "https://repo.iut.ac.ir/",
    "https://mirror.shatel.ir/",
];
const INSIDE_UP: &[&str] = &[
    "https://speedme.ir/backend/empty.php",
    "https://st.bardia.tech/backend/empty.php",
    "https://fastme.ir/backend/empty.php",
];
const GLOBAL_DOWN: &[&str] = &[
    "https://speed.cloudflare.com/__down?bytes=200000000",
    "https://st-be-rm2.infra.garr.it/garbage.php",
    "https://lil2-gra.speedtest.network.ovh.net/files/100Mb.dat",
    "https://fsn1-speed.hetzner.com/100MB.bin",
    "https://proof.ovh.net/files/100Mb.dat",
    "https://speedtest.tele2.net/100MB.zip",
    "https://download.thinkbroadband.com/100MB.zip",
    "https://speedtest.ftp.otenet.gr/files/test100Mb.db",
    "https://speedtest2.sox.rs/libre/backend/garbage.php",
    "https://lt1.backend.librespeed.org/garbage.php",
    "https://ams.speedtest.clouvider.net/backend/garbage.php",
    "https://fra.speedtest.clouvider.net/backend/garbage.php",
    "https://chispeed.sharktech.net/backend/garbage.php",
    "https://denspeed.sharktech.net/backend/garbage.php",
    "https://lasspeed.sharktech.net/backend/garbage.php",
    "https://laxspeed.sharktech.net/backend/garbage.php",
    "https://lon.speedtest.clouvider.net/backend/garbage.php",
    "https://la.speedtest.clouvider.net/backend/garbage.php",
    "https://nyc.speedtest.clouvider.net/backend/garbage.php",
    "https://uk1.backend.librespeed.org/garbage.php",
    "https://de1.backend.librespeed.org/garbage.php",
    "https://de4.backend.librespeed.org/garbage.php",
    "https://de3.backend.librespeed.org/garbage.php",
    "https://de5.backend.librespeed.org/garbage.php",
    "https://speedtest.kamilszczepanski.com/garbage.php",
    "https://speedtest.cesnet.cz/backend/garbage.php",
    "https://librespeed.turris.cz/backend/garbage.php",
    "https://speedtest.dsgroupmedia.com/backend/garbage.php",
    "https://librespeed.a573.net/backend/garbage.php",
    "https://za1.backend.librespeed.org/garbage.php",
];
const GLOBAL_UP: &[&str] = &[
    "https://speed.cloudflare.com/__up",
    "https://st-be-rm2.infra.garr.it/empty.php",
    "https://speedtest.tele2.net/upload.php",
    "https://speedtest.ftp.otenet.gr/upload.php",
    "https://speedtest2.sox.rs/libre/backend/empty.php",
    "https://lt1.backend.librespeed.org/empty.php",
    "https://ams.speedtest.clouvider.net/backend/empty.php",
    "https://fra.speedtest.clouvider.net/backend/empty.php",
    "https://chispeed.sharktech.net/backend/empty.php",
    "https://denspeed.sharktech.net/backend/empty.php",
    "https://lasspeed.sharktech.net/backend/empty.php",
    "https://laxspeed.sharktech.net/backend/empty.php",
    "https://lon.speedtest.clouvider.net/backend/empty.php",
    "https://la.speedtest.clouvider.net/backend/empty.php",
    "https://nyc.speedtest.clouvider.net/backend/empty.php",
    "https://uk1.backend.librespeed.org/empty.php",
    "https://de1.backend.librespeed.org/empty.php",
    "https://de4.backend.librespeed.org/empty.php",
    "https://de3.backend.librespeed.org/empty.php",
    "https://de5.backend.librespeed.org/empty.php",
    "https://speedtest.kamilszczepanski.com/empty.php",
    "https://speedtest.cesnet.cz/backend/empty.php",
    "https://librespeed.turris.cz/backend/empty.php",
    "https://speedtest.dsgroupmedia.com/backend/empty.php",
    "https://librespeed.a573.net/backend/empty.php",
    "https://za1.backend.librespeed.org/empty.php",
];

/// The four ordered endpoint lists after applying user overrides from
/// `speedtest.conf`. A key with at least one valid URL replaces that list.
#[derive(Clone, Debug, PartialEq)]
pub struct EndpointLists {
    pub inside_down: Vec<String>,
    pub inside_up: Vec<String>,
    pub global_down: Vec<String>,
    pub global_up: Vec<String>,
}

impl EndpointLists {
    pub fn builtin() -> Self {
        Self {
            inside_down: INSIDE_DOWN.iter().map(|v| (*v).to_string()).collect(),
            inside_up: INSIDE_UP.iter().map(|v| (*v).to_string()).collect(),
            global_down: GLOBAL_DOWN.iter().map(|v| (*v).to_string()).collect(),
            global_up: GLOBAL_UP.iter().map(|v| (*v).to_string()).collect(),
        }
    }

    pub fn load(paths: &SpeedTestPaths) -> Self {
        let mut lists = Self::builtin();
        let Ok(raw) = std::fs::read_to_string(&paths.endpoints_file) else {
            return lists;
        };
        let mut inside_down = Vec::new();
        let mut inside_up = Vec::new();
        let mut global_down = Vec::new();
        let mut global_up = Vec::new();
        for line in raw.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || !line.contains('=') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            if !(value.starts_with("http://") || value.starts_with("https://"))
                || value.contains(char::is_whitespace)
            {
                continue;
            }
            match key.trim() {
                "inside-down" => inside_down.push(value.to_string()),
                "inside-up" => inside_up.push(value.to_string()),
                "global-down" => global_down.push(value.to_string()),
                "global-up" => global_up.push(value.to_string()),
                _ => {}
            }
        }
        if !inside_down.is_empty() {
            lists.inside_down = inside_down;
        }
        if !inside_up.is_empty() {
            lists.inside_up = inside_up;
        }
        if !global_down.is_empty() {
            lists.global_down = global_down;
        }
        if !global_up.is_empty() {
            lists.global_up = global_up;
        }
        lists
    }

    /// Write an editable template listing every built-in endpoint.
    pub fn write_template(path: &Path) -> Result<()> {
        if path.exists() {
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let builtin = Self::builtin();
        let mut text = String::from(
            "# Sakura NetScope speed-test servers (tried in order, first one that works is used)\n\
             # keys: inside-down  inside-up  global-down  global-up\n\
             # A key that appears here replaces the built-in list for that key.\n\
             # download URLs must be big static files (or a size-on-demand endpoint);\n\
             # upload URLs must accept the method documented for that endpoint (POST or PUT).\n\n",
        );
        for url in &builtin.inside_down {
            text.push_str(&format!("inside-down={url}\n"));
        }
        for url in &builtin.inside_up {
            text.push_str(&format!("inside-up={url}\n"));
        }
        for url in &builtin.global_down {
            text.push_str(&format!("global-down={url}\n"));
        }
        for url in &builtin.global_up {
            text.push_str(&format!("global-up={url}\n"));
        }
        crate::persistence::atomic_write(path, text.as_bytes(), Some(0o600))
    }

    fn list(&self, scope: usize, download: bool) -> &[String] {
        match (scope, download) {
            (0, true) => &self.inside_down,
            (0, false) => &self.inside_up,
            (1, true) => &self.global_down,
            _ => &self.global_up,
        }
    }

    fn host_supports(&self, scope: usize, host: &str) -> &'static str {
        let has_down = self
            .list(scope, true)
            .iter()
            .any(|url| endpoint_host(url) == host);
        let has_up = self
            .list(scope, false)
            .iter()
            .any(|url| endpoint_host(url) == host);
        match (has_down, has_up) {
            (true, true) => "BOTH",
            (true, false) => "DOWNLOAD ONLY",
            (false, true) => "UPLOAD ONLY",
            (false, false) => "UNKNOWN",
        }
    }
}

pub fn endpoint_host(url: &str) -> String {
    let without_scheme = url.split_once("://").map(|(_, rest)| rest).unwrap_or(url);
    let host = without_scheme.split('/').next().unwrap_or(without_scheme);
    host.rsplit('@').next().unwrap_or(host).to_string()
}

// ── Endpoint health ──────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default, PartialEq)]
struct DirectionHealth {
    /// "", "ok", "temp" or "unsupported".
    status: String,
    /// Epoch seconds until which a `temp` failure is skipped.
    until: i64,
    http: String,
    curl_exit: String,
    bytes: u64,
    reason: String,
}

impl DirectionHealth {
    fn label(&self, now: i64) -> &'static str {
        match self.status.as_str() {
            "ok" => "OK",
            "unsupported" => "UNSUPPORTED",
            "temp" | "bad" => {
                if self.until > now {
                    "COOLING DOWN"
                } else {
                    "RETRY"
                }
            }
            _ => "NOT TESTED",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct EndpointHealth {
    down: DirectionHealth,
    up: DirectionHealth,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpeedTestHealth {
    /// Key: `scope|host` where scope is 0 (INSIDE) or 1 (GLOBAL).
    entries: HashMap<String, EndpointHealth>,
}

/// One row of the endpoint health browser.
#[derive(Clone, Debug, PartialEq)]
pub struct EndpointHealthRow {
    pub scope: &'static str,
    pub direction: &'static str,
    pub url: String,
    pub host: String,
    pub status: &'static str,
    pub http: String,
    pub reason: String,
}

impl SpeedTestHealth {
    pub fn load(path: &Path) -> Self {
        let mut health = Self::default();
        let Ok(raw) = std::fs::read_to_string(path) else {
            return health;
        };
        let now = Local::now().timestamp();
        for line in raw.lines() {
            let fields: Vec<&str> = line.split('|').collect();
            if fields.len() < 14 {
                continue;
            }
            let scope = fields[0].trim();
            let host = fields[1].trim();
            if !"01".contains(scope) {
                continue;
            }
            if host.is_empty()
                || !host
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._:-".contains(c))
            {
                continue;
            }
            let key = format!("{scope}|{host}");
            let mut entry = EndpointHealth::default();
            // Legacy "bad" entries become a short temporary cooldown, not a ban.
            let mut down_status = fields[2].trim().to_string();
            let legacy_down = down_status == "bad";
            if legacy_down {
                down_status = "temp".into();
            }
            let mut up_status = fields[3].trim().to_string();
            let legacy_up = up_status == "bad";
            if legacy_up {
                up_status = "temp".into();
            }
            let down_until: i64 = fields[4].trim().parse().unwrap_or(0);
            let up_until: i64 = fields[5].trim().parse().unwrap_or(0);
            entry.down.until = if legacy_down { now + 300 } else { down_until };
            entry.up.until = if legacy_up { now + 300 } else { up_until };
            if ["ok", "temp", "unsupported"].contains(&down_status.as_str()) {
                entry.down.status = down_status;
            }
            if ["ok", "temp", "unsupported"].contains(&up_status.as_str()) {
                entry.up.status = up_status;
            }
            entry.down.http = fields[6].trim().to_string();
            entry.down.curl_exit = fields[7].trim().to_string();
            entry.down.bytes = fields[8].trim().parse().unwrap_or(0);
            entry.down.reason = fields[9].trim().to_string();
            entry.up.http = fields[10].trim().to_string();
            entry.up.curl_exit = fields[11].trim().to_string();
            entry.up.bytes = fields[12].trim().parse().unwrap_or(0);
            entry.up.reason = fields[13].trim().to_string();
            health.entries.insert(key, entry);
        }
        health
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut text = String::new();
        for (key, entry) in &self.entries {
            let Some((scope, host)) = key.split_once('|') else {
                continue;
            };
            if host.is_empty()
                || !host
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._:-".contains(c))
            {
                continue;
            }
            fn status(value: &str) -> &str {
                if value.is_empty() { "-" } else { value }
            }
            text.push_str(&format!(
                "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}\n",
                scope,
                host,
                status(&entry.down.status),
                status(&entry.up.status),
                entry.down.until,
                entry.up.until,
                sanitize(&entry.down.http),
                sanitize(&entry.down.curl_exit),
                entry.down.bytes,
                sanitize(&entry.down.reason),
                sanitize(&entry.up.http),
                sanitize(&entry.up.curl_exit),
                entry.up.bytes,
                sanitize(&entry.up.reason),
            ));
        }
        crate::persistence::atomic_write(path, text.as_bytes(), Some(0o600))
    }

    fn mark(
        &mut self,
        scope: usize,
        host: &str,
        download: bool,
        status: &str,
        http: &str,
        curl_exit: &str,
        bytes: u64,
        reason: &str,
    ) {
        let key = format!("{scope}|{host}");
        let entry = self.entries.entry(key).or_default();
        let direction = if download {
            &mut entry.down
        } else {
            &mut entry.up
        };
        let now = Local::now().timestamp();
        match status {
            "ok" => {
                direction.status = "ok".into();
                direction.until = 0;
                direction.http = "2xx".into();
                direction.curl_exit = "0".into();
                direction.bytes = 0;
                direction.reason = String::new();
            }
            "unsupported" => {
                direction.status = "unsupported".into();
                direction.until = 0;
                direction.http = http.to_string();
                direction.curl_exit = curl_exit.to_string();
                direction.bytes = bytes;
                direction.reason = reason.to_string();
            }
            _ => {
                direction.status = "temp".into();
                direction.until = now + ST_FAILURE_COOLDOWN;
                direction.http = http.to_string();
                direction.curl_exit = curl_exit.to_string();
                direction.bytes = bytes;
                direction.reason = reason.to_string();
            }
        }
    }

    /// Order candidates for a run. In working mode healthy endpoints come
    /// first, then never-tested/expired ones; unsupported and cooling-down
    /// endpoints are skipped. In all mode every endpoint is kept, with the
    /// same healthy-first ordering.
    fn ordered(
        &self,
        scope: usize,
        download: bool,
        urls: &[String],
        working_only: bool,
    ) -> Vec<String> {
        let now = Local::now().timestamp();
        let mut healthy = Vec::new();
        let mut unknown = Vec::new();
        let mut skipped = Vec::new();
        for url in urls {
            let host = endpoint_host(url);
            let key = format!("{scope}|{host}");
            let status = self
                .entries
                .get(&key)
                .map(|entry| {
                    if download {
                        entry.down.status.as_str()
                    } else {
                        entry.up.status.as_str()
                    }
                })
                .unwrap_or("");
            let until = self
                .entries
                .get(&key)
                .map(|entry| {
                    if download {
                        entry.down.until
                    } else {
                        entry.up.until
                    }
                })
                .unwrap_or(0);
            match status {
                "ok" => healthy.push(url.clone()),
                "unsupported" => skipped.push(url.clone()),
                "temp" | "bad" => {
                    if until > now {
                        skipped.push(url.clone());
                    } else {
                        unknown.push(url.clone());
                    }
                }
                _ => unknown.push(url.clone()),
            }
        }
        if working_only {
            healthy.extend(unknown);
            healthy
        } else {
            healthy.extend(unknown);
            healthy.extend(skipped);
            healthy
        }
    }

    /// Rows for the endpoint health browser.
    pub fn summary(&self, lists: &EndpointLists) -> Vec<EndpointHealthRow> {
        let now = Local::now().timestamp();
        let mut rows = Vec::new();
        for scope in [0usize, 1] {
            let scope_label: &'static str = if scope == 0 { "INSIDE" } else { "GLOBAL" };
            for download in [true, false] {
                let direction: &'static str = if download { "DOWNLOAD" } else { "UPLOAD" };
                for url in lists.list(scope, download) {
                    let host = endpoint_host(url);
                    let key = format!("{scope}|{host}");
                    let entry = self.entries.get(&key);
                    let (status, http, reason) = match entry {
                        None => ("NOT TESTED", String::new(), String::new()),
                        Some(entry) => {
                            let direction = if download { &entry.down } else { &entry.up };
                            (
                                direction.label(now),
                                direction.http.clone(),
                                direction.reason.clone(),
                            )
                        }
                    };
                    rows.push(EndpointHealthRow {
                        scope: scope_label,
                        direction,
                        url: url.clone(),
                        host,
                        status,
                        http,
                        reason,
                    });
                }
            }
        }
        rows
    }
}

fn sanitize(value: &str) -> String {
    value
        .replace('|', "/")
        .replace('\n', " ")
        .replace('\r', " ")
}

// ── Failure classification ───────────────────────────────────────────────────

/// Classify a failed transfer. `unsupported` endpoints are only retried in
/// ALL mode; everything else is a temporary failure with a cooldown.
fn classify_failure(
    download: bool,
    code: Option<u16>,
    bytes: u64,
    content_type: Option<&str>,
) -> &'static str {
    if let Some(code) = code {
        if matches!(code, 404 | 405 | 410 | 501) {
            return "unsupported";
        }
        let minimum = if download { 65_536 } else { 266_240 };
        if (200..300).contains(&code) && bytes < minimum {
            return "unsupported";
        }
        if download {
            if let Some(content_type) = content_type {
                let lowered = content_type.to_ascii_lowercase();
                if (200..300).contains(&code)
                    && (lowered.starts_with("text/html") || lowered.starts_with("application/json"))
                {
                    return "unsupported";
                }
            }
        }
    }
    "temp"
}

// ── Attempt log ──────────────────────────────────────────────────────────────

fn append_attempt_log(path: &Path, line: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut text = std::fs::read_to_string(path).unwrap_or_default();
    if !text.starts_with('#') {
        text.insert_str(
            0,
            "# timestamp|scope|transfer|host|route|result|http|curl_exit|bytes|classification: reason\n",
        );
    }
    text.push_str(line);
    text.push('\n');
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    if lines.len() > ATTEMPT_LOG_LIMIT + 1 {
        let header = lines[0].clone();
        let tail: Vec<String> = lines.split_off(lines.len() - ATTEMPT_LOG_LIMIT);
        lines.clear();
        lines.push(header);
        lines.extend(tail);
    }
    let mut output = lines.join("\n");
    output.push('\n');
    let _ = crate::persistence::atomic_write(path, output.as_bytes(), Some(0o600));
}

// ── Test execution ───────────────────────────────────────────────────────────

fn build_client(settings: &Settings, use_proxy: bool) -> Result<Client> {
    let mut builder = Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(SPEED_SECONDS + 24))
        .user_agent(concat!("SakuraNetScope/", env!("CARGO_PKG_VERSION")));
    if use_proxy {
        builder = builder
            .proxy(Proxy::all(settings.proxy_url.trim()).context("invalid speed-test proxy URL")?);
    }
    Ok(builder.build()?)
}

struct TransferOutcome {
    mbps: Option<f64>,
    bytes: u64,
    http: Option<u16>,
    content_type: Option<String>,
    error: Option<String>,
}

pub async fn run_speed_test(
    settings: &Settings,
    scope: &str,
    working_only: bool,
    paths: &SpeedTestPaths,
    progress: Option<UnboundedSender<SpeedProgress>>,
    cancel: Option<&AtomicBool>,
) -> Result<SpeedTestResult> {
    // "local" is the user-facing spelling; "inside" stays accepted for
    // compatibility with older CLI invocations and saved configurations.
    let inside = scope.eq_ignore_ascii_case("inside") || scope.eq_ignore_ascii_case("local");
    let scope_index: usize = if inside { 0 } else { 1 };
    let scope_label: &'static str = if inside { "LOCAL" } else { "GLOBAL" };
    let lists = EndpointLists::load(paths);
    let mut health = SpeedTestHealth::load(&paths.health_file);

    let proxy_configured = !settings.proxy_url.trim().is_empty();
    let proxy_mode = settings.speedtest_proxy_mode.as_str();
    let everything = !inside && proxy_mode == "everything" && proxy_configured;

    let direct_client = build_client(settings, false)?;
    let proxy_client = if everything || (!inside && proxy_mode == "failed" && proxy_configured) {
        Some(build_client(settings, true)?)
    } else {
        None
    };
    let client: &Client = if everything {
        proxy_client.as_ref().unwrap_or(&direct_client)
    } else {
        &direct_client
    };

    let down_list = lists.list(scope_index, true);
    let up_list = lists.list(scope_index, false);
    let down_candidates = health.ordered(scope_index, true, down_list, working_only);
    let up_candidates = health.ordered(scope_index, false, up_list, working_only);

    let (latency_ms, jitter_ms) = latency(down_candidates.as_slice(), client, &progress).await;
    if is_cancelled(cancel) {
        bail!(SPEED_TEST_CANCELLED);
    }

    let mut bytes_used: u64 = 0;
    let mut tested: usize = 0;
    let mut ok_count: usize = 0;

    // Download phase (the effective client honours the speed-test proxy mode).
    let (down_value, down_server, down_route) = transfer_phase(
        settings,
        scope_index,
        true,
        &down_candidates,
        client,
        proxy_client.as_ref(),
        &lists,
        &mut health,
        paths,
        &progress,
        &mut bytes_used,
        &mut tested,
        &mut ok_count,
        cancel,
    )
    .await;
    if is_cancelled(cancel) {
        bail!(SPEED_TEST_CANCELLED);
    }

    // Upload phase (INSIDE always uses the normal system route).
    let (up_value, up_server, up_route) = transfer_phase(
        settings,
        scope_index,
        false,
        &up_candidates,
        client,
        proxy_client.as_ref(),
        &lists,
        &mut health,
        paths,
        &progress,
        &mut bytes_used,
        &mut tested,
        &mut ok_count,
        cancel,
    )
    .await;
    if is_cancelled(cancel) {
        bail!(SPEED_TEST_CANCELLED);
    }

    let _ = health.save(&paths.health_file);

    let message = match (down_value.is_some(), up_value.is_some()) {
        (true, true) => format!(
            "Download via {down_route}; upload complete. {tested} endpoint(s) tried, {ok_count} transfer(s) succeeded."
        ),
        (false, true) => "Download failed: no usable endpoint accepted a transfer.".to_string(),
        (true, false) => "Upload failed: no usable endpoint accepted a transfer.".to_string(),
        (false, false) => {
            "Transfer failed: no usable endpoint accepted a transfer in either direction."
                .to_string()
        }
    };

    Ok(SpeedTestResult {
        scope: scope_label.into(),
        latency_ms,
        jitter_ms,
        download_mbps: down_value,
        upload_mbps: up_value,
        download_server: down_server,
        upload_server: up_server,
        download_route: down_route,
        upload_route: up_route,
        bytes_used,
        tested_endpoints: tested,
        ok_endpoints: ok_count,
        completed_at: Local::now(),
        message,
    })
}

#[allow(clippy::too_many_arguments)]
async fn transfer_phase(
    settings: &Settings,
    scope_index: usize,
    download: bool,
    candidates: &[String],
    primary_client: &Client,
    proxy_client: Option<&Client>,
    lists: &EndpointLists,
    health: &mut SpeedTestHealth,
    paths: &SpeedTestPaths,
    progress: &Option<UnboundedSender<SpeedProgress>>,
    bytes_used: &mut u64,
    tested: &mut usize,
    ok_count: &mut usize,
    cancel: Option<&AtomicBool>,
) -> (Option<f64>, String, String) {
    let inside = scope_index == 0;
    let kind: &str = if download { "down" } else { "up" };
    let direction: &str = if download { "DOWNLOAD" } else { "UPLOAD" };
    let scope_label: &'static str = if inside { "INSIDE" } else { "GLOBAL" };
    let route_label: &str = if settings.speedtest_proxy_mode == "everything"
        && !inside
        && !settings.proxy_url.trim().is_empty()
    {
        "NetScope proxy"
    } else {
        "Normal route"
    };
    let mut route_used = route_label.to_string();
    let mut last: Option<Option<f64>> = None;
    let mut last_url = String::new();

    for url in candidates {
        if is_cancelled(cancel) {
            break;
        }
        *tested += 1;
        let host = endpoint_host(url);
        send_progress(progress, direction.to_string(), host.clone(), 0.0, 0);
        let outcome = if download {
            run_download(url, primary_client, progress).await
        } else {
            run_upload(url, primary_client, progress).await
        };
        if outcome.mbps.is_some() {
            *ok_count += 1;
            *bytes_used += outcome.bytes;
            health.mark(scope_index, &host, download, "ok", "", "", 0, "");
            log_attempt(
                paths,
                scope_label,
                kind,
                &host,
                route_label,
                "ok",
                "2xx",
                "0",
                outcome.bytes,
                "ok",
                lists,
                scope_index,
            );
            last = Some(outcome.mbps);
            last_url = url.clone();
            break;
        }
        // Record the failure and continue with the next candidate.
        let classification = classify_failure(
            download,
            outcome.http,
            outcome.bytes,
            outcome.content_type.as_deref(),
        );
        health.mark(
            scope_index,
            &host,
            download,
            classification,
            &outcome
                .http
                .map(|code| code.to_string())
                .unwrap_or_else(|| "000".into()),
            "1",
            outcome.bytes,
            outcome.error.as_deref().unwrap_or("no data"),
        );
        log_attempt(
            paths,
            scope_label,
            kind,
            &host,
            route_label,
            "fail",
            &outcome
                .http
                .map(|code| code.to_string())
                .unwrap_or_else(|| "000".into()),
            "1",
            outcome.bytes,
            classification,
            lists,
            scope_index,
        );
    }

    // Direct route failed on GLOBAL: retry through the NetScope proxy when the
    // mode allows it.
    if last.is_none() && !inside && settings.speedtest_proxy_mode == "failed" {
        if let Some(proxy_client) = proxy_client {
            for url in candidates {
                if is_cancelled(cancel) {
                    break;
                }
                let host = endpoint_host(url);
                let outcome = if download {
                    run_download(url, proxy_client, progress).await
                } else {
                    run_upload(url, proxy_client, progress).await
                };
                if outcome.mbps.is_some() {
                    *ok_count += 1;
                    *bytes_used += outcome.bytes;
                    health.mark(scope_index, &host, download, "ok", "", "", 0, "");
                    log_attempt(
                        paths,
                        scope_label,
                        kind,
                        &host,
                        "NetScope proxy retry",
                        "ok",
                        "2xx",
                        "0",
                        outcome.bytes,
                        "ok",
                        lists,
                        scope_index,
                    );
                    last = Some(outcome.mbps);
                    last_url = url.clone();
                    route_used = "NetScope proxy retry".into();
                    break;
                }
            }
        }
    }

    let server = if last_url.is_empty() {
        String::new()
    } else {
        endpoint_host(&last_url)
    };
    (last.flatten(), server, route_used)
}

fn send_progress(
    progress: &Option<UnboundedSender<SpeedProgress>>,
    phase: String,
    endpoint: String,
    live_mbps: f64,
    bytes: u64,
) {
    if let Some(sender) = progress {
        let _ = sender.send(SpeedProgress {
            phase,
            endpoint,
            live_mbps,
            bytes,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn log_attempt(
    paths: &SpeedTestPaths,
    scope_label: &str,
    kind: &str,
    host: &str,
    route: &str,
    result: &str,
    http: &str,
    curl_exit: &str,
    bytes: u64,
    classification: &str,
    lists: &EndpointLists,
    scope_index: usize,
) {
    let stamp = Local::now().format("%Y-%m-%dT%H:%M:%S%z");
    let capability = lists.host_supports(scope_index, host);
    let mut reason = format!("capability={capability}");
    if !classification.is_empty() && classification != "ok" {
        reason.push_str("; ");
        reason.push_str(match classification {
            "unsupported" => "unsupported endpoint; retry only with ALL mode",
            _ => "temporary failure",
        });
    }
    if classification == "temp" {
        reason.push_str(&format!("; retry after {ST_FAILURE_COOLDOWN}s cooldown"));
    }
    let line = format!(
        "{stamp}|{scope_label}|{kind}|{host}|{route}|{result}|{http}|{curl_exit}|{bytes}|{classification}: {reason}"
    );
    append_attempt_log(&paths.attempt_log, &line);
}

async fn run_download(
    url: &str,
    client: &Client,
    progress: &Option<UnboundedSender<SpeedProgress>>,
) -> TransferOutcome {
    let start = Instant::now();
    match client.get(url).send().await {
        Ok(response) => {
            let code = response.status().as_u16();
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string);
            if !(200..300).contains(&code) {
                return TransferOutcome {
                    mbps: None,
                    bytes: 0,
                    http: Some(code),
                    content_type,
                    error: Some(format!("HTTP {code}")),
                };
            }
            let mut stream = response.bytes_stream();
            let mut bytes: u64 = 0;
            let mut last_report = Instant::now();
            let mut stream_error = None;
            while let Some(chunk) = stream.next().await {
                match chunk {
                    Ok(chunk) => {
                        bytes = bytes.saturating_add(chunk.len() as u64);
                        if last_report.elapsed() >= Duration::from_millis(250) {
                            last_report = Instant::now();
                            let seconds = start.elapsed().as_secs_f64();
                            send_progress(
                                progress,
                                "DOWNLOAD".into(),
                                endpoint_host(url),
                                bytes as f64 * 8.0 / seconds.max(0.001) / 1_000_000.0,
                                bytes,
                            );
                        }
                    }
                    Err(error) => {
                        stream_error = Some(error.to_string());
                        break;
                    }
                }
                if start.elapsed() >= Duration::from_secs(SPEED_SECONDS) {
                    break;
                }
            }
            let seconds = start.elapsed().as_secs_f64();
            let minimum = 65_536u64;
            if bytes >= minimum && seconds > 0.0 {
                return TransferOutcome {
                    mbps: Some(bytes as f64 * 8.0 / seconds / 1_000_000.0),
                    bytes,
                    http: Some(code),
                    content_type,
                    error: None,
                };
            }
            TransferOutcome {
                mbps: None,
                bytes,
                http: Some(code),
                content_type,
                error: stream_error.or(Some("endpoint returned too little data".into())),
            }
        }
        Err(error) => TransferOutcome {
            mbps: None,
            bytes: 0,
            http: None,
            content_type: None,
            error: Some(error.to_string()),
        },
    }
}

async fn run_upload(
    url: &str,
    client: &Client,
    progress: &Option<UnboundedSender<SpeedProgress>>,
) -> TransferOutcome {
    let payload = vec![0u8; SPEED_UP_BYTES];
    let start = Instant::now();
    send_progress(progress, "UPLOAD".into(), endpoint_host(url), 0.0, 0);
    match client
        .post(url)
        .header("Content-Type", "application/octet-stream")
        .body(payload.clone())
        .send()
        .await
    {
        Ok(response) => {
            let code = response.status().as_u16();
            let seconds = start.elapsed().as_secs_f64();
            if (200..300).contains(&code) && seconds > 0.0 {
                return TransferOutcome {
                    mbps: Some(payload.len() as f64 * 8.0 / seconds / 1_000_000.0),
                    bytes: payload.len() as u64,
                    http: Some(code),
                    content_type: None,
                    error: None,
                };
            }
            TransferOutcome {
                mbps: None,
                bytes: 0,
                http: Some(code),
                content_type: None,
                error: Some(format!("HTTP {code}")),
            }
        }
        Err(error) => TransferOutcome {
            mbps: None,
            bytes: 0,
            http: None,
            content_type: None,
            error: Some(error.to_string()),
        },
    }
}

async fn latency(
    urls: &[String],
    client: &Client,
    progress: &Option<UnboundedSender<SpeedProgress>>,
) -> (Option<u64>, Option<u64>) {
    for url in urls {
        send_progress(progress, "LATENCY".into(), endpoint_host(url), 0.0, 0);
        let mut samples: Vec<u64> = Vec::new();
        for _ in 0..3 {
            let start = Instant::now();
            if let Ok(response) = client.head(url).send().await {
                if response.status().is_success() || response.status().is_redirection() {
                    let mut ms = start.elapsed().as_millis() as u64;
                    if ms == 0 {
                        ms = 1;
                    }
                    samples.push(ms);
                }
            }
        }
        if !samples.is_empty() {
            let sum: u64 = samples.iter().sum();
            let mean = sum / samples.len() as u64;
            let mut jitter = 0u64;
            if samples.len() > 1 {
                let mut total = 0u64;
                for pair in samples.windows(2) {
                    total += pair[0].abs_diff(pair[1]);
                }
                jitter = total / (samples.len() - 1) as u64;
            }
            return (Some(mean), Some(jitter));
        }
    }
    (None, None)
}

pub fn validate_scope(value: &str) -> Result<()> {
    if !matches!(value, "global" | "inside" | "local") {
        bail!("scope must be global or local");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_endpoint_lists_match_the_reference_catalogue() {
        let lists = EndpointLists::builtin();
        assert_eq!(lists.inside_down.len(), 8);
        assert_eq!(lists.inside_up.len(), 3);
        assert_eq!(lists.global_down.len(), 30);
        assert_eq!(lists.global_up.len(), 26);
        assert!(
            lists
                .inside_down
                .contains(&"https://speedme.ir/backend/garbage.php".to_string())
        );
        assert!(
            lists
                .global_down
                .contains(&"https://speed.cloudflare.com/__down?bytes=200000000".to_string())
        );
    }

    #[test]
    fn endpoint_overrides_replace_only_the_declared_list() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("speedtest.conf");
        std::fs::write(&path, "inside-down=https://example.test/file\n# comment\n").unwrap();
        let paths = SpeedTestPaths {
            endpoints_file: path,
            health_file: dir.path().join("health.conf"),
            attempt_log: dir.path().join("attempts.log"),
        };
        let lists = EndpointLists::load(&paths);
        assert_eq!(
            lists.inside_down,
            vec!["https://example.test/file".to_string()]
        );
        assert_eq!(lists.inside_up.len(), 3);
        assert_eq!(lists.global_down.len(), 30);
    }

    #[test]
    fn endpoint_host_extracts_hostname_without_userinfo() {
        assert_eq!(
            endpoint_host("https://speed.cloudflare.com/__up"),
            "speed.cloudflare.com"
        );
        assert_eq!(
            endpoint_host("http://user@mirror.example/ls-lR.gz"),
            "mirror.example"
        );
        assert_eq!(endpoint_host("mirror.example"), "mirror.example");
    }

    #[test]
    fn health_round_trips_through_the_reference_file_format() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("speedtest-health.conf");
        std::fs::write(
            &path,
            "1|speed.cloudflare.com|ok|temp|0|9999999999|200|0|12345|short transfer|000|1|0|network error\n",
        )
        .unwrap();
        let health = SpeedTestHealth::load(&path);
        let key = "1|speed.cloudflare.com".to_string();
        let entry = health.entries.get(&key).unwrap();
        assert_eq!(entry.down.status, "ok");
        assert_eq!(entry.up.status, "temp");
        assert_eq!(entry.up.reason, "network error");
        health.save(&path).unwrap();
        let reloaded = SpeedTestHealth::load(&path);
        let entry = reloaded.entries.get(&key).unwrap();
        assert_eq!(entry.down.status, "ok");
        assert_eq!(entry.up.bytes, 0);
    }

    #[test]
    fn legacy_bad_entries_become_temporary_cooldowns() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("speedtest-health.conf");
        std::fs::write(&path, "0|speedme.ir|bad|bad|0|0|000|0|0|x|000|0|0|y\n").unwrap();
        let health = SpeedTestHealth::load(&path);
        let entry = health.entries.get("0|speedme.ir").unwrap();
        assert_eq!(entry.down.status, "temp");
        assert!(entry.down.until > 0);
    }

    #[test]
    fn working_mode_skips_unsupported_and_cooling_down_endpoints() {
        let mut health = SpeedTestHealth::default();
        let now = Local::now().timestamp();
        health.mark(1, "ok.example", true, "ok", "", "", 0, "");
        health.mark(1, "down.example", true, "temp", "000", "28", 0, "timeout");
        health.mark(
            1,
            "gone.example",
            true,
            "unsupported",
            "404",
            "0",
            0,
            "not found",
        );
        let urls = [
            "https://down.example/file".to_string(),
            "https://ok.example/file".to_string(),
            "https://unknown.example/file".to_string(),
            "https://gone.example/file".to_string(),
        ];
        let working = health.ordered(1, true, &urls, true);
        assert_eq!(
            working,
            vec![
                "https://ok.example/file".to_string(),
                "https://unknown.example/file".to_string(),
            ]
        );
        let all = health.ordered(1, true, &urls, false);
        assert_eq!(all.len(), 4);
        assert_eq!(all[0], "https://ok.example/file");
        let _ = now;
    }

    #[test]
    fn failures_are_classified_as_unsupported_or_temporary() {
        assert_eq!(classify_failure(true, Some(404), 0, None), "unsupported");
        assert_eq!(classify_failure(false, Some(501), 0, None), "unsupported");
        assert_eq!(classify_failure(true, Some(200), 1000, None), "unsupported");
        assert_eq!(
            classify_failure(true, Some(200), 1_000_000, Some("text/html; charset=utf-8")),
            "unsupported"
        );
        assert_eq!(classify_failure(true, Some(200), 1_000_000, None), "temp");
        assert_eq!(classify_failure(true, None, 0, None), "temp");
    }

    #[test]
    fn attempt_log_stays_bounded() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("attempts.log");
        for index in 0..(ATTEMPT_LOG_LIMIT + 40) {
            append_attempt_log(
                &path,
                &format!(
                    "2026-01-01T00:00:00+0000|GLOBAL|down|h{index}|direct|fail|000|28|0|temp: x"
                ),
            );
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let lines = text.lines().count();
        assert!(lines <= ATTEMPT_LOG_LIMIT + 2, "log has {lines} lines");
        assert!(text.starts_with('#'));
    }
}
