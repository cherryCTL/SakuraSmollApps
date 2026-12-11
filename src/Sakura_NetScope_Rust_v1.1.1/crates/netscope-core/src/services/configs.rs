//! Renderer-neutral Configs capability: local discovery, NPVT/NPV
//! conversion, subscription parsing, remote fetching and Freedesktop Trash
//! integration.
//!
//! The conversion engine is ported from the verified core of the
//! MIT-licensed NPVT terminal converter reference (Copyright (c) 2026
//! Mahdi Gh): NPVT1/NPVTSUB1 legacy containers are decrypted with the
//! ported white-box cipher, NPVO1 open exports are imported strictly,
//! Xray/V2Ray/sing-box JSON and the supported Mihomo/Clash subset are
//! converted into verified share links, and plain/Base64 subscriptions
//! are parsed locally. Encrypted NPVS containers stay locked without
//! authorized credentials; locked and unsupported inputs are preserved
//! and reported structurally (never fabricated).

use anyhow::{Context, Result, anyhow};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    sync::{Arc, Mutex},
};
use url::Url;

use crate::services::mihomo;
use crate::services::npv_profile;
use crate::services::npvt;
use crate::services::npvs_unlock;

pub const MAX_REMOTE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_FILE_BYTES: usize = 1024 * 1024;

/// Share-link schemes with verified local handling. `hysteria2+realm(…)`
/// links pass through as raw links, `ssr` has no verified adapter and is
/// reported unsupported instead of collected (reference behaviour).
pub const SUPPORTED_SCHEMES: &[&str] = &[
    "vless",
    "vmess",
    "trojan",
    "ss",
    "socks",
    "hy2",
    "hysteria2",
    "hysteria2+realm",
    "hysteria2+realm+http",
    "tuic",
    "anytls",
    "tt",
    "wireguard",
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConfigOrigin {
    Local,
    Remote,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ExtractedConfig {
    pub link: String,
    pub protocol: String,
    pub origin: ConfigOrigin,
    pub source: String,
    /// Every additional source that contributed the identical link after
    /// the first one (dedup keeps one output entry with attribution).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub additional_sources: Vec<String>,
    pub extracted_at: DateTime<Local>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConversionStatus {
    Converted,
    PartiallyConverted,
    Empty,
    Invalid,
    Unsupported,
    Locked,
    ReadError,
    ParseError,
    ConversionError,
    TrashError,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct FileConversionResult {
    pub path: PathBuf,
    pub status: ConversionStatus,
    pub configs: Vec<ExtractedConfig>,
    pub message: String,
    /// Structured conversion notes (profile-level errors etc.).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// v0.9.1: whether the original file was actually moved to Trash after
    /// a full conversion (always false for preserved originals).
    #[serde(default)]
    pub trashed: bool,
    /// v0.9.72: the load-time author message of a locked NPVS container —
    /// the "show author information" source. None for everything unlocked
    /// or not an NPVS envelope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_info: Option<npvs_unlock::NpvsAuthorInfo>,
    /// v0.9.72: the label of the user passphrase that unlocked this file
    /// (the name only — never the secret).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlocked_with: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ScanStats {
    pub directories_visited: usize,
    pub files_discovered: usize,
    pub files_converted: usize,
    pub files_failed: usize,
    pub locked_files: usize,
    pub unsupported_files: usize,
    pub extracted_configs: usize,
    pub inaccessible_directories: usize,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ScanResult {
    pub configs: Vec<ExtractedConfig>,
    pub files: Vec<FileConversionResult>,
    pub stats: ScanStats,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RemoteFetchResult {
    pub source: String,
    pub configs: Vec<ExtractedConfig>,
    pub valid_entries: usize,
    pub invalid_entries: usize,
    pub unsupported_entries: usize,
    pub error: Option<String>,
    /// Human-readable detected content kind (plain links, base64
    /// subscription, JSON, YAML, NPVT1, NPVO1, …).
    pub content_kind: String,
    #[serde(default)]
    pub notes: Vec<String>,
}

/// Live progress snapshot published by the scanner for the GUI.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ScanProgress {
    pub current_directory: String,
    pub directories_visited: usize,
    pub files_discovered: usize,
    pub files_converted: usize,
    pub files_failed: usize,
    pub locked_files: usize,
    pub unsupported_files: usize,
    pub extracted_configs: usize,
    /// v0.9.72: the live passphrase trial — which file is being tried, how
    /// many of the list's passphrases have been checked so far and the
    /// list size (zeros when no trial is running).
    pub passphrase_file: String,
    pub passphrase_attempts: usize,
    pub passphrase_total: usize,
}

/// Shared progress handle: the blocking scanner updates it, the async GUI
/// layer polls it.
pub type ScanProgressHandle = Arc<Mutex<ScanProgress>>;

pub fn new_progress_handle() -> ScanProgressHandle {
    Arc::new(Mutex::new(ScanProgress::default()))
}

pub fn is_candidate_file(path: &Path) -> bool {
    path.extension()
        .and_then(|x| x.to_str())
        .map(|x| matches!(x.to_ascii_lowercase().as_str(), "npvt" | "npvs"))
        .unwrap_or(false)
}

/// Detects the container family by content markers, never by extension.
/// Kept as the historical string API for compatibility; the pipeline
/// itself uses [`npvt::detect_container_format`].
pub fn detect_format(bytes: &[u8]) -> &'static str {
    match npvt::detect_container_format(bytes) {
        npvt::ContainerFormat::Npvt1 => "NPVT1",
        npvt::ContainerFormat::NpvtSub1 => "NPVTSUB1",
        npvt::ContainerFormat::Npvo1 => "NPVO1",
        npvt::ContainerFormat::NpvsGen1 | npvt::ContainerFormat::NpvsGen2 => "NPVS",
        npvt::ContainerFormat::NpvsUnsupportedVersion(_) => "NPVS",
        npvt::ContainerFormat::Json => "JSON",
        npvt::ContainerFormat::Text => "TEXT",
        npvt::ContainerFormat::Unknown => "UNKNOWN",
    }
}

// ─── boundary-aware share-link extraction (reference extractRawLinks) ───────

fn clean_extracted_uri(uri: &str) -> &str {
    uri.trim_end_matches(|c: char| matches!(c, ')' | ',' | '.' | ';' | ']' | '}'))
}

/// Finds supported share links at real token boundaries. The boundary
/// check prevents `wss://host/` inside JSON from being misread as `ss://`.
pub fn extract_raw_links(text: &str) -> Vec<String> {
    let mut links = Vec::new();
    let bytes = text.as_bytes();
    let schemes: &[&str] = &[
        "vless://", "vmess://", "trojan://", "ss://", "socks://", "hy2://", "hysteria2://",
        "hysteria2+realm+http://", "hysteria2+realm://", "tuic://", "anytls://", "tt://",
        "wireguard://",
    ];
    let mut search_from = 0usize;
    while let Some(found) = find_next_scheme(text, search_from, schemes) {
        let (start, scheme_len) = found;
        // Boundary: the scheme must start at a real token boundary.
        let boundary_ok = start == 0
            || {
                let prev = bytes[start - 1];
                !(prev.is_ascii_alphanumeric() || prev == b'+' || prev == b'.' || prev == b'-')
            };
        if boundary_ok {
            let mut end = start + scheme_len;
            while end < bytes.len() {
                let b = bytes[end];
                if b.is_ascii_whitespace() || b == b'"' || b == b'\'' || b == b'<' || b == b'>' {
                    break;
                }
                end += 1;
            }
            let link = clean_extracted_uri(&text[start..end]);
            if !link.is_empty() && !links.iter().any(|l| l == link) {
                links.push(link.to_string());
            }
        }
        search_from = start + scheme_len;
    }
    links
}

fn find_next_scheme(text: &str, from: usize, schemes: &[&str]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for scheme in schemes {
        if let Some(index) = text[from..].find(scheme) {
            let absolute = from + index;
            if best.is_none_or(|(i, _)| absolute < i) {
                best = Some((absolute, scheme.len()));
            }
        }
    }
    best
}

/// Validates one raw link strictly (scheme allow-list, host presence,
/// size bound) and returns it with its protocol label.
pub fn supported_link(raw: &str) -> Option<(String, String)> {
    let link = raw
        .trim()
        .trim_matches(|c: char| c == '"' || c == '\'' || c == '`' || c == ',' || c == ';');
    let (scheme, _) = link.split_once("://")?;
    let protocol = scheme.to_ascii_lowercase();
    if !SUPPORTED_SCHEMES.contains(&protocol.as_str()) {
        return None;
    }
    let parsed = Url::parse(link).ok()?;
    if parsed.host_str().is_none() && protocol != "vmess" {
        return None;
    }
    if link.len() > 16 * 1024 {
        return None;
    }
    Some((link.to_string(), protocol))
}

fn make_config(link: &str, origin: &ConfigOrigin, source: &str) -> ExtractedConfig {
    let protocol = link
        .split_once("://")
        .map(|(scheme, _)| scheme.to_ascii_lowercase())
        .unwrap_or_default();
    ExtractedConfig {
        link: link.to_string(),
        protocol,
        origin: origin.clone(),
        source: source.to_string(),
        additional_sources: Vec::new(),
        extracted_at: Local::now(),
    }
}

// ─── base64 subscription decoding ───────────────────────────────────────────

pub fn decode_base64_text(input: &str) -> Option<String> {
    let compact: String = input
        .lines()
        .map(str::trim)
        .filter(|x| !x.is_empty() && !x.starts_with('#'))
        .collect();
    if compact.len() < 12
        || compact.len() > 2_000_000
        || compact.len() % 4 == 1
        || !compact
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+/=_-".contains(&b))
    {
        return None;
    }
    let decoded = npv_profile::b64_decode_pub(&compact)?;
    let result = String::from_utf8(decoded).ok()?;
    if !extract_raw_links(&result).is_empty()
        || result.trim_start().starts_with('{')
        || result.trim_start().starts_with('[')
    {
        Some(result)
    } else {
        None
    }
}

// ─── unified content pipeline (processTextContent port) ─────────────────────

/// Outcome of running the unified content pipeline. `errors` carry real
/// conversion failures (they downgrade a file to PartiallyConverted);
/// `notes` are informational only.
#[derive(Clone, Debug, Default)]
pub struct ProcessedContent {
    pub configs: Vec<ExtractedConfig>,
    pub notes: Vec<String>,
    pub errors: Vec<String>,
    pub invalid_entries: usize,
    pub unsupported_entries: usize,
}

fn looks_like_mihomo_yaml(text: &str) -> bool {
    for line in text.lines().take(50) {
        let trimmed = line.trim_start();
        if trimmed.starts_with("proxies:")
            || trimmed.starts_with("mixed-port:")
            || trimmed.starts_with("port:")
            || trimmed.starts_with("proxy-groups:")
        {
            return true;
        }
    }
    false
}

/// Absorbs one plaintext payload: raw links, Base64 subscriptions, JSON
/// documents (Xray / sing-box / NPV profiles) and the Mihomo subset.
fn absorb_plaintext(
    result: &mut ProcessedContent,
    plain: &str,
    origin: &ConfigOrigin,
    source: &str,
    label: &str,
) {
    for link in extract_raw_links(plain) {
        if let Some((link, _)) = supported_link(&link) {
            result.configs.push(make_config(&link, origin, source));
        } else if link.split_once("://").is_some_and(|(scheme, _)| {
            matches!(
                scheme.to_ascii_lowercase().as_str(),
                "ssr" | "ssd" | "happ" | "ehi" | "hat" | "nm-v1" | "nm-v2" | "masque" | "dark"
            )
        }) {
            result.unsupported_entries += 1;
            result.errors.push(format!(
                "{label}: unsupported external share URI scheme ({}); no verified adapter",
                link.split_once("://").map(|(s, _)| s).unwrap_or("?")
            ));
        }
    }

    if let Some(decoded) = decode_base64_text(plain) {
        result
            .notes
            .push(format!("{label}: base64 subscription decoded"));
        for link in extract_raw_links(&decoded) {
            if let Some((link, _)) = supported_link(&link) {
                result.configs.push(make_config(&link, origin, source));
            }
        }
        for object in npv_profile::extract_json_documents(&decoded) {
            absorb_json(result, &object, origin, source);
        }
    }

    for object in npv_profile::extract_json_documents(plain) {
        absorb_json(result, &object, origin, source);
    }

    if looks_like_mihomo_yaml(plain) {
        match mihomo::parse_mihomo_yaml(plain) {
            Ok(document) => {
                let (links, errors) = mihomo::mihomo_document_to_links(&document);
                for link in links {
                    if let Some((link, _)) = supported_link(&link) {
                        result.configs.push(make_config(&link, origin, source));
                    }
                }
                for error in errors {
                    result.invalid_entries += 1;
                    result.errors.push(format!("{label}: {error}"));
                }
            }
            Err(error) => {
                result
                    .errors
                    .push(format!("{label}: unsupported YAML construct: {error}"));
            }
        }
    }
}

fn absorb_json(
    result: &mut ProcessedContent,
    object: &serde_json::Value,
    origin: &ConfigOrigin,
    source: &str,
) {
    let converted = npv_profile::convert_json_to_links(object, source);
    for link in converted.links {
        if let Some((link, _)) = supported_link(&link) {
            result.configs.push(make_config(&link, origin, source));
        }
    }
    for error in converted.errors {
        result.invalid_entries += 1;
        result.errors.push(error);
    }
}

/// The unified text pipeline: raw links → Base64 → JSON → YAML → embedded
/// NPVT tokens (each decrypted chunk absorbed recursively).
pub fn process_content(text: &str, origin: ConfigOrigin, source: &str) -> ProcessedContent {
    let mut result = ProcessedContent::default();
    absorb_plaintext(&mut result, text, &origin, source, "input");

    for (index, token) in npvt::extract_npvt_tokens(text).into_iter().enumerate() {
        match npvt::decrypt_container_chunks(&token) {
            Ok(chunks) => {
                for chunk in chunks {
                    if chunk.text.is_empty() {
                        continue;
                    }
                    result.notes.push(format!(
                        "NPVT#{} part {}: decrypted",
                        index + 1, chunk.part
                    ));
                    absorb_plaintext(
                        &mut result,
                        &chunk.text,
                        &origin,
                        source,
                        &format!("NPVT#{}/part{}", index + 1, chunk.part),
                    );
                }
            }
            Err(error) => {
                result
                    .errors
                    .push(format!("NPVT token {}: {error}", index + 1));
            }
        }
    }
    dedup_configs(&mut result.configs);
    result
}

/// Deduplicates by exact link text while folding later sources into
/// `additional_sources` (master prompt §30).
pub fn dedup_configs(configs: &mut Vec<ExtractedConfig>) {
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut out: Vec<ExtractedConfig> = Vec::with_capacity(configs.len());
    for config in configs.drain(..) {
        match seen.get(&config.link) {
            Some(&index) => {
                if !out[index]
                    .additional_sources
                    .iter()
                    .any(|s| s == &config.source)
                    && out[index].source != config.source
                {
                    out[index].additional_sources.push(config.source);
                }
            }
            None => {
                seen.insert(config.link.clone(), out.len());
                out.push(config);
            }
        }
    }
    *configs = out;
}

// ─── per-file conversion ────────────────────────────────────────────────────

fn lock_status_details(bytes: &[u8]) -> String {
    match npvt::inspect_npvs(bytes) {
        Ok(inspection) => {
            let methods = if inspection.unlock_methods.is_empty() {
                "no advertised unlock method".to_string()
            } else {
                inspection.unlock_methods.join(", ")
            };
            format!(
                "encrypted NPVS Gen-{} (version {}); requires authorized credentials via {methods}; no bypass is attempted",
                inspection.generation, inspection.version
            )
        }
        Err(error) => format!("encrypted NPVS container ({error}); preserved"),
    }
}

/// v0.9.72: converts one file with the user's NPV passphrase list in
/// play. Only the encrypted NPVS family behaves differently — every other
/// format goes through [`convert_file`] unchanged.
pub fn convert_file_with_passphrases(
    path: &Path,
    passphrases: &[npvs_unlock::NpvPassphrase],
    cancel: Option<&AtomicBool>,
    progress: Option<&ScanProgressHandle>,
) -> FileConversionResult {
    let bytes = match fs::read(path) {
        Ok(v) => v,
        Err(e) => {
            return FileConversionResult {
                path: path.to_path_buf(),
                status: ConversionStatus::ReadError,
                configs: vec![],
                message: e.to_string(),
                notes: vec![],
                trashed: false,
                author_info: None,
                unlocked_with: None,
            };
        }
    };
    if bytes.len() > MAX_FILE_BYTES {
        return FileConversionResult {
            path: path.to_path_buf(),
            status: ConversionStatus::ReadError,
            configs: vec![],
            message: "file exceeds the 1 MiB safety limit".into(),
            notes: vec![],
            trashed: false,
            author_info: None,
            unlocked_with: None,
        };
    }
    match npvt::detect_container_format(&bytes) {
        npvt::ContainerFormat::NpvsGen1
        | npvt::ContainerFormat::NpvsGen2
        | npvt::ContainerFormat::NpvsUnsupportedVersion(_) => {
            convert_locked_npvs(path, &bytes, passphrases, cancel, progress)
        }
        _ => convert_file(path),
    }
}

/// The locked NPVS path: author information is always collected (it is
/// readable without any key); the passphrase list is tried verbatim, in
/// order, and a match feeds the decrypted payload through the standard
/// content pipeline.
fn convert_locked_npvs(
    path: &Path,
    bytes: &[u8],
    passphrases: &[npvs_unlock::NpvPassphrase],
    cancel: Option<&AtomicBool>,
    progress: Option<&ScanProgressHandle>,
) -> FileConversionResult {
    let author_info = npvs_unlock::author_information(bytes);
    let locked_result = |message: String, notes: Vec<String>| FileConversionResult {
        path: path.to_path_buf(),
        status: ConversionStatus::Locked,
        configs: vec![],
        message,
        notes,
        trashed: false,
        author_info: author_info.clone(),
        unlocked_with: None,
    };
    if passphrases.is_empty() {
        return locked_result(lock_status_details(bytes), Vec::new());
    }
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    // Live trial feedback: which file, which attempt, how many in the list.
    let progress_ref = progress;
    let mut on_attempt = move |attempt: usize, total: usize| {
        if let Some(handle) = progress_ref {
            if let Ok(mut snapshot) = handle.lock() {
                snapshot.passphrase_file = file_name.clone();
                snapshot.passphrase_attempts = attempt;
                snapshot.passphrase_total = total;
            }
        }
    };
    let callback: &mut dyn FnMut(usize, usize) = &mut on_attempt;
    let outcome = npvs_unlock::try_passphrases(bytes, passphrases, cancel, Some(callback));
    match outcome {
        // Structural problem (or a non-passphrase unlock method): report
        // exactly why, never a fake "wrong password".
        Err(error) => locked_result(
            format!("{error}; preserved"),
            vec![format!("passphrase list not applicable: {error}")],
        ),
        Ok(None) => locked_result(
            format!(
                "no supplied passphrase matched ({} tried); preserved",
                passphrases.len()
            ),
            Vec::new(),
        ),
        Ok(Some((index, unlocked))) => {
            let source = path.display().to_string();
            let mut processed = ProcessedContent::default();
            let mut notes = Vec::new();
            match unlocked.payload {
                npvs_unlock::UnlockedPayload::Gen1Text(text) => {
                    processed = process_content(&text, ConfigOrigin::Local, &source);
                }
                npvs_unlock::UnlockedPayload::Gen2Configs(configs) => {
                    absorb_json(
                        &mut processed,
                        &serde_json::Value::Array(configs),
                        &ConfigOrigin::Local,
                        &source,
                    );
                }
            }
            notes.extend(processed.notes.iter().cloned());
            notes.extend(processed.errors.iter().cloned());
            // The matching label (name only — never the secret) rides the
            // result for the "unlocked with «name»" row note and the
            // promoted-first walk order of later files.
            let label = passphrases
                .get(index)
                .map(|entry| entry.label.clone())
                .unwrap_or_default();
            dedup_configs(&mut processed.configs);
            let status = if !processed.configs.is_empty() {
                if processed.errors.is_empty() {
                    ConversionStatus::Converted
                } else {
                    ConversionStatus::PartiallyConverted
                }
            } else if processed.unsupported_entries > 0 {
                ConversionStatus::Unsupported
            } else if !processed.errors.is_empty() {
                ConversionStatus::ConversionError
            } else {
                ConversionStatus::Empty
            };
            FileConversionResult {
                path: path.to_path_buf(),
                status,
                configs: processed.configs,
                message: format!(
                    "NPVS Gen-{} unlocked with the passphrase «{label}»",
                    unlocked.generation
                ),
                notes,
                trashed: false,
                author_info: author_info.clone(),
                unlocked_with: Some(label),
            }
        }
    }
}


pub fn convert_file(path: &Path) -> FileConversionResult {
    let bytes = match fs::read(path) {
        Ok(v) => v,
        Err(e) => {
            return FileConversionResult {
                path: path.to_path_buf(),
                status: ConversionStatus::ReadError,
                configs: vec![],
                message: e.to_string(),
                notes: vec![],
                trashed: false,
                author_info: None,
                unlocked_with: None,
            };
        }
    };
    if bytes.len() > MAX_FILE_BYTES {
        return FileConversionResult {
            path: path.to_path_buf(),
            status: ConversionStatus::ReadError,
            configs: vec![],
            message: "file exceeds the 1 MiB safety limit".into(),
            notes: vec![],
            trashed: false,
            author_info: None,
            unlocked_with: None,
        };
    }
    let format = npvt::detect_container_format(&bytes);
    let source = path.display().to_string();
    let mut notes = Vec::new();

    match format {
        npvt::ContainerFormat::NpvsGen1
        | npvt::ContainerFormat::NpvsGen2
        | npvt::ContainerFormat::NpvsUnsupportedVersion(_) => {
            // v0.9.72: locked NPVS containers carry their load-time author
            // message, and the user's own passphrase list gets its chance
            // before the file is reported locked.
            let mut result = convert_locked_npvs(path, &bytes, &[], None, None);
            result.notes = notes;
            return result;
        }
        npvt::ContainerFormat::Npvo1 => {
            let text = String::from_utf8_lossy(&bytes).to_string();
            return match npvt::parse_npvo1(&text) {
                Ok(npvo) => {
                    let mut configs = Vec::new();
                    for link in npvo.links {
                        if let Some((link, _)) = supported_link(&link) {
                            configs.push(make_config(&link, &ConfigOrigin::Local, &source));
                        }
                    }
                    notes.extend(npvo.notes.iter().cloned());
                    let status = if configs.is_empty() {
                        if npvo.notes.is_empty() {
                            ConversionStatus::Empty
                        } else {
                            ConversionStatus::PartiallyConverted
                        }
                    } else if npvo.notes.is_empty() {
                        ConversionStatus::Converted
                    } else {
                        ConversionStatus::PartiallyConverted
                    };
                    FileConversionResult {
                        path: path.to_path_buf(),
                        status,
                        configs,
                        message: "NPVO1 open export".into(),
                        notes,
                        trashed: false,
                        author_info: None,
                        unlocked_with: None,
                    }
                }
                Err(error) => FileConversionResult {
                    path: path.to_path_buf(),
                    status: ConversionStatus::ParseError,
                    configs: vec![],
                    message: format!("NPVO1: {error}"),
                    notes,
                    trashed: false,
                    author_info: None,
                    unlocked_with: None,
                },
            };
        }
        npvt::ContainerFormat::Npvt1 | npvt::ContainerFormat::NpvtSub1 => {
            let text = String::from_utf8_lossy(&bytes).to_string();
            let marker = if format == npvt::ContainerFormat::Npvt1 {
                "NPVT1"
            } else {
                "NPVTSUB1"
            };
            match npvt::decrypt_container_chunks(&text) {
                Ok(chunks) => {
                    let mut combined = ProcessedContent::default();
                    for chunk in &chunks {
                        absorb_plaintext(
                            &mut combined,
                            &chunk.text,
                            &ConfigOrigin::Local,
                            &source,
                            &format!("{marker} part {}", chunk.part),
                        );
                    }
                    let combined_notes = combined.notes.clone();
                    let combined_errors = combined.errors.clone();
                    notes.extend(combined_notes);
                    notes.extend(combined_errors.iter().cloned());
                    if combined.configs.is_empty() {
                        let decrypted_ok = chunks.iter().any(|c| !c.text.is_empty());
                        let status = if decrypted_ok {
                            ConversionStatus::Unsupported
                        } else {
                            ConversionStatus::Empty
                        };
                        return FileConversionResult {
                            path: path.to_path_buf(),
                            status,
                            configs: vec![],
                            message: format!(
                                "{marker} container decrypted, but no verified share links were extracted"
                            ),
                            notes,
                            trashed: false,
                            author_info: None,
                            unlocked_with: None,
                        };
                    }
                    dedup_configs(&mut combined.configs);
                    let status = if combined_errors.is_empty() {
                        ConversionStatus::Converted
                    } else {
                        ConversionStatus::PartiallyConverted
                    };
                    FileConversionResult {
                        path: path.to_path_buf(),
                        status,
                        configs: combined.configs,
                        message: format!(
                            "{marker} container: {} chunk(s) decrypted",
                            chunks.len()
                        ),
                        notes,
                        trashed: false,
                        author_info: None,
                        unlocked_with: None,
                    }
                }
                Err(error) => FileConversionResult {
                    path: path.to_path_buf(),
                    status: ConversionStatus::ParseError,
                    configs: vec![],
                    message: format!("{marker}: {error}"),
                    notes,
                    trashed: false,
                    author_info: None,
                    unlocked_with: None,
                },
            }
        }
        npvt::ContainerFormat::Json | npvt::ContainerFormat::Text | npvt::ContainerFormat::Unknown => {
            let text = String::from_utf8_lossy(&bytes).to_string();
            let processed = process_content(&text, ConfigOrigin::Local, &source);
            notes.extend(processed.notes);
            let status = if !processed.configs.is_empty() {
                if processed.errors.is_empty() {
                    ConversionStatus::Converted
                } else {
                    ConversionStatus::PartiallyConverted
                }
            } else if processed.unsupported_entries > 0 {
                ConversionStatus::Unsupported
            } else if matches!(format, npvt::ContainerFormat::Json) {
                ConversionStatus::Unsupported
            } else if !processed.errors.is_empty() {
                ConversionStatus::ConversionError
            } else {
                ConversionStatus::Empty
            };
            FileConversionResult {
                path: path.to_path_buf(),
                status,
                configs: processed.configs,
                message: detect_format(&bytes).to_string(),
                notes,
                trashed: false,
                author_info: None,
                unlocked_with: None,
            }
        }
    }
}

// ─── default directories ────────────────────────────────────────────────────

pub fn default_scan_directories(home: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(raw) = fs::read_to_string(home.join(".config/user-dirs.dirs")) {
        for line in raw.lines() {
            if let Some(value) = line.strip_prefix("XDG_DOWNLOAD_DIR=") {
                let value = value
                    .trim()
                    .trim_matches('"')
                    .replace("$HOME", &home.display().to_string());
                candidates.push(PathBuf::from(value));
            }
        }
    }
    for rel in [
        "Downloads",
        "Download",
        "Telegram",
        "Telegram Desktop",
        "Downloads/Telegram",
        "Downloads/Telegram Desktop",
    ] {
        candidates.push(home.join(rel));
    }
    let mut out = Vec::new();
    for path in candidates {
        if path.is_dir() {
            let path = fs::canonicalize(&path).unwrap_or(path);
            if !out.iter().any(|p: &PathBuf| path.starts_with(p)) && !out.iter().any(|p| p == &path)
            {
                out.retain(|p| !p.starts_with(&path));
                out.push(path);
            }
        }
    }
    out
}

// ─── recursive local scanning ───────────────────────────────────────────────

/// Explicit, test-safe scan controls: cancellation flag, live progress
/// handle, an optional Trash root override (tests use an isolated
/// directory; production passes `None` for the real user Trash) and the
/// user's "remove originals after converting" preference (default on).
pub struct ScanOptions<'a> {
    pub cancel: Option<&'a AtomicBool>,
    pub progress: Option<&'a ScanProgressHandle>,
    pub trash_root: Option<&'a Path>,
    pub remove_after_converting: bool,
    /// v0.9.72: the user's NPV passphrase list, tried verbatim (in order,
    /// with a successful match promoted first for later files) on every
    /// locked creator-passphrase container the walk meets.
    pub passphrases: &'a [npvs_unlock::NpvPassphrase],
}

impl Default for ScanOptions<'_> {
    fn default() -> Self {
        Self {
            cancel: None,
            progress: None,
            trash_root: None,
            remove_after_converting: true,
            passphrases: &[],
        }
    }
}

pub fn scan_local(
    roots: &[PathBuf],
    cancel: Option<&AtomicBool>,
) -> ScanResult {
    scan_local_with_progress(roots, cancel, None)
}

pub fn scan_local_with_progress(
    roots: &[PathBuf],
    cancel: Option<&AtomicBool>,
    progress: Option<&ScanProgressHandle>,
) -> ScanResult {
    scan_local_with_options(
        roots,
        &ScanOptions { cancel, progress, remove_after_converting: true, ..Default::default() },
    )
}

pub fn scan_local_with_options(roots: &[PathBuf], options: &ScanOptions) -> ScanResult {
    let cancel = options.cancel;
    let progress = options.progress;
    let trash_root = options.trash_root;
    let passphrases = options.passphrases;
    let mut result = ScanResult::default();
    let mut visited = HashSet::new();
    // v0.9.72: index of the passphrase that last unlocked a file — it is
    // tried first on every following locked file (the reference's
    // promote-first behaviour, saving a full KDF round per file).
    let mut promoted: Option<usize> = None;
    fn walk(
        dir: &Path,
        result: &mut ScanResult,
        visited: &mut HashSet<PathBuf>,
        cancel: Option<&AtomicBool>,
        progress: Option<&ScanProgressHandle>,
        trash_root: Option<&Path>,
        remove_after_converting: bool,
        passphrases: &[npvs_unlock::NpvPassphrase],
        promoted: &mut Option<usize>,
    ) -> bool {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return false;
        }
        let canonical = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        if !visited.insert(canonical.clone()) {
            return true;
        }
        result.stats.directories_visited += 1;
        if let Some(handle) = progress {
            if let Ok(mut snapshot) = handle.lock() {
                snapshot.current_directory = dir.display().to_string();
                snapshot.directories_visited = result.stats.directories_visited;
            }
        }
        let entries = match fs::read_dir(dir) {
            Ok(x) => x,
            Err(_) => {
                result.stats.inaccessible_directories += 1;
                return true;
            }
        };
        for entry in entries.flatten() {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                return false;
            }
            let path = entry.path();
            let ty = match entry.file_type() {
                Ok(x) => x,
                Err(_) => continue,
            };
            if ty.is_symlink() {
                continue;
            }
            if ty.is_dir() {
                if !walk(
                    &path,
                    result,
                    visited,
                    cancel,
                    progress,
                    trash_root,
                    remove_after_converting,
                    passphrases,
                    promoted,
                ) {
                    return false;
                }
            } else if ty.is_file() && is_candidate_file(&path) {
                result.stats.files_discovered += 1;
                // Promoted-first ordering: the last successful passphrase
                // leads the list for this file, the rest keep their order.
                // `order` keeps the original indices so a match maps back
                // exactly (labels are only the human-facing handle).
                let mut order: Vec<usize> = (0..passphrases.len()).collect();
                if let Some(index) = promoted.filter(|i| *i < passphrases.len()) {
                    order.remove(index);
                    order.insert(0, index);
                }
                let ordered: Vec<npvs_unlock::NpvPassphrase> =
                    order.iter().map(|i| passphrases[*i].clone()).collect();
                let conversion =
                    convert_file_with_passphrases(&path, &ordered, cancel, progress);
                if let Some(label) = &conversion.unlocked_with {
                    if let Some(position) = ordered.iter().position(|entry| &entry.label == label) {
                        *promoted = Some(order[position]);
                    }
                }
                result.stats.extracted_configs += conversion.configs.len();
                let mut conversion = conversion;
                // Only fully converted local NPVT files are moved to Trash.
                // Open NPVO1 exports using `.npvs` and encrypted NPVS files
                // are deliberately preserved for safety and future retry.
                // The user's "remove originals after converting" preference
                // (default on) switches the whole behaviour off.
                if remove_after_converting
                    && conversion.status == ConversionStatus::Converted
                    && path
                        .extension()
                        .and_then(|x| x.to_str())
                        .is_some_and(|x| x.eq_ignore_ascii_case("npvt"))
                {
                    let trash_result = match trash_root {
                        Some(root) => move_to_trash_with_root(&path, root),
                        None => move_to_trash(&path),
                    };
                    match trash_result {
                        Ok(()) => {
                            conversion.trashed = true;
                        }
                        Err(error) => {
                            conversion.status = ConversionStatus::TrashError;
                            conversion.message = format!(
                                "converted, but original was retained because Trash failed: {error}"
                            );
                        }
                    }
                }
                match conversion.status {
                    ConversionStatus::Converted | ConversionStatus::PartiallyConverted => {
                        result.stats.files_converted += 1;
                    }
                    ConversionStatus::Locked => {
                        result.stats.files_failed += 1;
                        result.stats.locked_files += 1;
                    }
                    ConversionStatus::Unsupported => {
                        result.stats.files_failed += 1;
                        result.stats.unsupported_files += 1;
                    }
                    _ => result.stats.files_failed += 1,
                }
                if let Some(handle) = progress {
                    if let Ok(mut snapshot) = handle.lock() {
                        snapshot.files_discovered = result.stats.files_discovered;
                        snapshot.files_converted = result.stats.files_converted;
                        snapshot.files_failed = result.stats.files_failed;
                        snapshot.locked_files = result.stats.locked_files;
                        snapshot.unsupported_files = result.stats.unsupported_files;
                        snapshot.extracted_configs = result.stats.extracted_configs;
                    }
                }
                result.configs.extend(conversion.configs.clone());
                result.files.push(conversion);
            }
        }
        true
    }
    let remove_after_converting = options.remove_after_converting;
    let mut cancelled = false;
    for root in roots {
        if !walk(
            root,
            &mut result,
            &mut visited,
            cancel,
            progress,
            trash_root,
            remove_after_converting,
            passphrases,
            &mut promoted,
        ) {
            cancelled = true;
            break;
        }
    }
    if cancelled {
        if let Some(handle) = progress {
            if let Ok(mut snapshot) = handle.lock() {
                snapshot
                    .notes_push_cancelled();
            }
        }
    }
    dedup_configs(&mut result.configs);
    result
}

impl ScanProgress {
    fn notes_push_cancelled(&mut self) {
        self.current_directory = String::new();
    }
}

// ─── remote fetching ────────────────────────────────────────────────────────

pub async fn fetch_remote(source: &str, name: &str) -> RemoteFetchResult {
    let mut result = RemoteFetchResult {
        source: name.to_string(),
        configs: vec![],
        valid_entries: 0,
        invalid_entries: 0,
        unsupported_entries: 0,
        error: None,
        content_kind: String::new(),
        notes: vec![],
    };
    let parsed = match Url::parse(source) {
        Ok(x) if matches!(x.scheme(), "https" | "http") => x,
        _ => {
            result.error = Some("Only HTTP and HTTPS sources are allowed.".into());
            return result;
        }
    };
    if parsed.scheme() == "http" {
        result
            .notes
            .push("HTTP source: transport is not encrypted; prefer HTTPS when available".into());
    }
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()
    {
        Ok(x) => x,
        Err(e) => {
            result.error = Some(e.to_string());
            return result;
        }
    };
    let response = match client.get(parsed).send().await {
        Ok(x) => x,
        Err(e) => {
            result.error = Some(e.to_string());
            return result;
        }
    };
    if !response.status().is_success() {
        result.error = Some(format!("HTTP {}", response.status()));
        return result;
    }
    let bytes = match response.bytes().await {
        Ok(x) if x.len() <= MAX_REMOTE_BYTES => x,
        Ok(_) => {
            result.error = Some("Remote response exceeds the safety limit.".into());
            return result;
        }
        Err(e) => {
            result.error = Some(e.to_string());
            return result;
        }
    };

    // The remote pipeline runs the same unified content engine as local
    // files, plus strict container handling for NPV payloads.
    let format = npvt::detect_container_format(&bytes);
    let text = String::from_utf8_lossy(&bytes).to_string();
    let mut processed = match format {
        npvt::ContainerFormat::Npvo1 => match npvt::parse_npvo1(&text) {
            Ok(npvo) => {
                let mut configs = Vec::new();
                for link in npvo.links {
                    if let Some((link, _)) = supported_link(&link) {
                        configs.push(make_config(&link, &ConfigOrigin::Remote, name));
                    }
                }
                let mut processed = ProcessedContent {
                    configs,
                    errors: npvo.notes.clone(),
                    ..Default::default()
                };
                processed.invalid_entries = npvo.notes.len();
                processed
            }
            Err(error) => {
                result.error = Some(format!("NPVO1: {error}"));
                return result;
            }
        },
        npvt::ContainerFormat::Npvt1 | npvt::ContainerFormat::NpvtSub1 => {
            match npvt::decrypt_container_chunks(&text) {
                Ok(chunks) => {
                    let mut combined = ProcessedContent::default();
                    for chunk in &chunks {
                        absorb_plaintext(
                            &mut combined,
                            &chunk.text,
                            &ConfigOrigin::Remote,
                            name,
                            "npvt chunk",
                        );
                    }
                    combined
                }
                Err(error) => {
                    result.error = Some(format!("NPVT: {error}"));
                    return result;
                }
            }
        }
        npvt::ContainerFormat::NpvsGen1
        | npvt::ContainerFormat::NpvsGen2
        | npvt::ContainerFormat::NpvsUnsupportedVersion(_) => {
            result.error = Some(lock_status_details(&bytes));
            return result;
        }
        _ => process_content(&text, ConfigOrigin::Remote, name),
    };
    result.content_kind = detect_format(&bytes).to_string();
    dedup_configs(&mut processed.configs);
    result.valid_entries = processed.configs.len();
    result.invalid_entries += processed.invalid_entries;
    result.unsupported_entries = processed.unsupported_entries;
    result.notes.extend(processed.notes);
    result.notes.extend(processed.errors);
    result.configs = processed.configs;
    if result.configs.is_empty() {
        // Distinguish "no configs because unsupported content" (e.g. CIDR
        // lists) from a real failure: only a download/parse failure is an
        // error; empty/unsupported content keeps the file's dignity.
        if result.unsupported_entries > 0 {
            result.error = Some("No valid supported configuration links (unsupported content).".into());
        } else if result.invalid_entries > 0 {
            result.error = Some("No valid supported configuration links (all entries invalid).".into());
        } else {
            result.error = Some("No valid supported configuration links were extracted.".into());
        }
    }
    result
}

// ─── Freedesktop Trash ──────────────────────────────────────────────────────

/// The default Freedesktop Trash root for this user.
pub fn default_trash_root() -> Result<PathBuf> {
    let home = dirs::home_dir().context("home directory unavailable")?;
    Ok(std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share"))
        .join("Trash"))
}

pub fn move_to_trash(path: &Path) -> Result<()> {
    move_to_trash_with_root(path, &default_trash_root()?)
}

/// Moves one file into the given Trash root, preserving the original
/// filename and recording `.trashinfo` metadata. Collision names get
/// `.1`, `.2`, … suffixes; failures keep the original file untouched.
pub fn move_to_trash_with_root(path: &Path, trash: &Path) -> Result<()> {
    if !path.is_file() {
        return Err(anyhow!("not a regular file"));
    }
    let files = trash.join("files");
    let info = trash.join("info");
    fs::create_dir_all(&files)?;
    fs::create_dir_all(&info)?;
    let name = path
        .file_name()
        .context("missing filename")?
        .to_string_lossy()
        .to_string();
    let mut target = files.join(&name);
    let mut n = 1;
    while target.exists() {
        target = files.join(format!("{name}.{n}"));
        n += 1;
    }
    fs::rename(path, &target)?;
    let escaped = path
        .to_string_lossy()
        .replace('%', "%25")
        .replace('\n', "%0A");
    let stamp = Local::now().format("%Y-%m-%dT%H:%M:%S");
    fs::write(
        info.join(format!(
            "{}.trashinfo",
            target.file_name().unwrap().to_string_lossy()
        )),
        format!("[Trash Info]\nPath={escaped}\nDeletionDate={stamp}\n"),
    )?;
    Ok(())
}

// ─── preferences and source management ──────────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RemoteSource {
    pub id: String,
    pub name: String,
    pub url: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub last_status: String,
    #[serde(default)]
    pub last_checked: Option<DateTime<Local>>,
    #[serde(default)]
    pub valid_count: usize,
    #[serde(default)]
    pub invalid_count: usize,
    #[serde(default)]
    pub error: String,
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ConfigPreferences {
    pub schema_version: u32,
    pub initialized: bool,
    pub default_directories_restored: bool,
    pub scan_directories: Vec<PathBuf>,
    pub remote_sources: Vec<RemoteSource>,
    /// v0.9.1: move successfully converted .npvt originals to the system
    /// Trash (the user's "remove after converting" switch, default on).
    pub remove_after_converting: bool,
}

impl Default for ConfigPreferences {
    fn default() -> Self {
        Self {
            schema_version: 0,
            initialized: false,
            default_directories_restored: false,
            scan_directories: Vec::new(),
            remote_sources: Vec::new(),
            remove_after_converting: true,
        }
    }
}

impl ConfigPreferences {
    pub fn validate(&mut self) {
        self.schema_version = self.schema_version.max(1);
        let mut seen = HashSet::new();
        self.scan_directories.retain(|p| seen.insert(p.clone()));
        self.remote_sources.retain(|s| {
            !s.url.trim().is_empty()
                && Url::parse(&s.url)
                    .map(|u| matches!(u.scheme(), "http" | "https"))
                    .unwrap_or(false)
        });
        let mut source_ids = HashSet::new();
        self.remote_sources
            .retain(|s| source_ids.insert(s.id.clone()));
    }

    /// Adds one scan root (deduplicated, normalized). Returns false for
    /// duplicates or missing directories.
    pub fn add_scan_directory(&mut self, path: &Path) -> bool {
        if !path.is_dir() {
            return false;
        }
        let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        if self.scan_directories.iter().any(|p| p == &canonical) {
            return false;
        }
        self.scan_directories.push(canonical);
        true
    }

    pub fn remove_scan_directory(&mut self, path: &Path) {
        self.scan_directories.retain(|p| p != path);
    }

    /// Restores the default directories without dropping user additions
    /// that do not overlap them.
    pub fn restore_default_directories(&mut self, home: &Path) {
        for dir in default_scan_directories(home) {
            if !self.scan_directories.contains(&dir) {
                self.scan_directories.push(dir);
            }
        }
        self.default_directories_restored = true;
    }

    pub fn add_remote_source(&mut self, name: &str, url: &str) -> bool {
        let parsed = match Url::parse(url.trim()) {
            Ok(u) if matches!(u.scheme(), "http" | "https") => u,
            _ => return false,
        };
        if self.remote_sources.iter().any(|s| s.url == parsed.as_str()) {
            return false;
        }
        let id = format!("source-{}", chrono::Utc::now().timestamp_millis());
        self.remote_sources.push(RemoteSource {
            id,
            name: if name.trim().is_empty() {
                format!("Source {}", self.remote_sources.len() + 1)
            } else {
                name.trim().to_string()
            },
            url: parsed.to_string(),
            enabled: true,
            last_status: "not-checked".into(),
            last_checked: None,
            valid_count: 0,
            invalid_count: 0,
            error: String::new(),
        });
        true
    }

    pub fn update_remote_source(&mut self, id: &str, name: &str, url: &str) -> bool {
        let Some(source) = self.remote_sources.iter_mut().find(|s| s.id == id) else {
            return false;
        };
        let parsed = match Url::parse(url.trim()) {
            Ok(u) if matches!(u.scheme(), "http" | "https") => u,
            _ => return false,
        };
        if !name.trim().is_empty() {
            source.name = name.trim().to_string();
        }
        source.url = parsed.to_string();
        source.last_status = "not-checked".into();
        source.last_checked = None;
        source.valid_count = 0;
        source.invalid_count = 0;
        source.error.clear();
        true
    }

    pub fn remove_remote_source(&mut self, id: &str) {
        self.remote_sources.retain(|s| s.id != id);
    }

    pub fn set_remote_source_enabled(&mut self, id: &str, enabled: bool) {
        if let Some(source) = self.remote_sources.iter_mut().find(|s| s.id == id) {
            source.enabled = enabled;
            if !enabled {
                source.last_status = "disabled".into();
            }
        }
    }

    /// Applies one fetch outcome to the persisted source status.
    pub fn apply_fetch_result(&mut self, id: &str, fetch: &RemoteFetchResult) {
        if let Some(source) = self.remote_sources.iter_mut().find(|s| s.id == id) {
            source.last_checked = Some(Local::now());
            source.valid_count = fetch.configs.len();
            source.invalid_count = fetch.invalid_entries + fetch.unsupported_entries;
            source.error = fetch.error.clone().unwrap_or_default();
            if fetch.configs.is_empty() {
                source.last_status = match &fetch.error {
                    Some(error) if error.contains("HTTP ") => "error".into(),
                    Some(_) if fetch.unsupported_entries > 0 => "unsupported".into(),
                    Some(_) => "empty".into(),
                    None => "empty".into(),
                };
            } else if fetch.invalid_entries + fetch.unsupported_entries > 0 {
                source.last_status = "partial".into();
            } else {
                source.last_status = "ok".into();
            }
        }
    }
}

pub fn default_remote_sources() -> Vec<RemoteSource> {
    const URLS: &[&str] = &[
        "https://raw.githubusercontent.com/igareck/vpn-configs-for-russia/refs/heads/main/Vless-Reality-White-Lists-Rus-Mobile.txt",
        "https://raw.githubusercontent.com/igareck/vpn-configs-for-russia/refs/heads/main/Vless-Reality-White-Lists-Rus-Mobile-2.txt",
        "https://raw.githubusercontent.com/igareck/vpn-configs-for-russia/refs/heads/main/BLACK_VLESS_RUS_mobile.txt",
        "https://raw.githubusercontent.com/igareck/vpn-configs-for-russia/refs/heads/main/WHITE-CIDR-RU-checked.txt",
        "https://raw.githubusercontent.com/igareck/vpn-configs-for-russia/refs/heads/main/BLACK_VLESS_RUS.txt",
        "https://raw.githubusercontent.com/igareck/vpn-configs-for-russia/refs/heads/main/BLACK_SS+All_RUS.txt",
        "https://raw.githubusercontent.com/Mosifree/-FREE2CONFIG/refs/heads/main/FRAGMENT",
        "https://raw.githubusercontent.com/ShadowException/VPN/refs/heads/main/configs/VPN-cat",
        "https://raw.githubusercontent.com/F0rc3Run/F0rc3Run/main/splitted-by-protocol/vless.txt",
        "https://raw.githubusercontent.com/ThomasJasperthecat/sub/main/sublist1.txt",
        "https://raw.githubusercontent.com/masir-sefid/Sub/main/@Masir_Sefid.txt",
        "https://sub.iampedi5.live/sub/base64.txt",
        "https://sub.whitedns.one/sub/mihomo.yaml",
        "http://main.pythash.tr/FRkh99yBGCllN/01736620-2086-4c0b-a86e-52ebfe64dd12/#pythash",
    ];
    URLS.iter()
        .enumerate()
        .map(|(i, url)| RemoteSource {
            id: format!("default-{}", i + 1),
            name: format!("Default source {}", i + 1),
            url: (*url).into(),
            enabled: true,
            last_status: "not-checked".into(),
            last_checked: None,
            valid_count: 0,
            invalid_count: 0,
            error: String::new(),
        })
        .collect()
}

pub fn load_preferences(path: &Path) -> Result<ConfigPreferences> {
    if !path.exists() {
        return Ok(ConfigPreferences::default());
    }
    let raw = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let mut prefs: ConfigPreferences =
        toml::from_str(&raw).context("parsing configs preferences")?;
    prefs.validate();
    Ok(prefs)
}

pub fn save_preferences(path: &Path, preferences: &ConfigPreferences) -> Result<()> {
    let mut safe = preferences.clone();
    safe.validate();
    let text = toml::to_string_pretty(&safe).context("serializing configs preferences")?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension("tmp");
    fs::write(&temp, text.as_bytes())?;
    fs::rename(temp, path)?;
    Ok(())
}

pub fn initialize_preferences(path: &Path, home: &Path) -> Result<ConfigPreferences> {
    let mut prefs = load_preferences(path)?;
    if !prefs.initialized {
        prefs.scan_directories = default_scan_directories(home);
        prefs.remote_sources = default_remote_sources();
        prefs.initialized = true;
        save_preferences(path, &prefs)?;
    }
    Ok(prefs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_npvt(content: &str, name: &str) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        std::fs::write(&path, content).unwrap();
        (dir, path)
    }

    const UUID: &str = "12345678-1234-4123-8123-123456789abc";

    fn npv_profiles_payload() -> String {
        format!(
            r#"[{{"name":"node one","address":"a.example.com:443","type":"V2RAY","lockConfig":{{}},"v2rayProfile":{{"configVersion":4,"configType":5,"remarks":"node one","server":"a.example.com","serverPort":"443","password":"{UUID}","network":"ws","path":"/ws","security":"tls","sni":"a.example.com","v2rayJson":"","persistJson":true}}}}]"#
        )
    }

    #[test]
    fn extracts_only_supported_links_at_boundaries() {
        // `wss://` inside JSON must not be misread as `ss://` (the
        // boundary rule from the reference).
        let got = process_content(
            r#"{"ws":"wss://ost]/x"} vless://id@example.com:443?type=ws#ok nope://x ss://YWVzLTEyOC1nY206cGFzcw@h:8388#t"#,
            ConfigOrigin::Remote,
            "x",
        );
        let protocols: Vec<&str> = got.configs.iter().map(|c| c.protocol.as_str()).collect();
        assert!(protocols.contains(&"vless"));
        assert!(protocols.contains(&"ss"));
        assert!(!protocols.iter().any(|p| *p == "wss"));
        assert!(!protocols.iter().any(|p| *p == "nope"));
    }

    #[test]
    fn content_detection_beats_extension() {
        assert_eq!(detect_format(b"NPVO1\n{\"x\":1}"), "NPVO1");
        assert_eq!(detect_format(b"{\"x\":1}"), "JSON");
        assert_eq!(
            detect_format(b"NPVTSUB1\nsomething"),
            "NPVTSUB1"
        );
    }

    #[test]
    fn scan_is_recursive_and_case_insensitive_without_following_symlinks() {
        let root = tempfile::tempdir().unwrap();
        let nested = root.path().join("config/another-folder/a/b/c");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(nested.join("deep.NPVT"), b"not a supported link").unwrap();
        let result = scan_local(&[root.path().to_path_buf()], None);
        assert_eq!(result.stats.files_discovered, 1);
        assert_eq!(result.stats.directories_visited, 6);
        assert!(result.configs.is_empty());
        // The unparseable file must be preserved (not trashed).
        assert!(nested.join("deep.NPVT").exists());
    }

    #[test]
    fn default_remote_catalogue_contains_all_fourteen_sources() {
        let sources = default_remote_sources();
        assert_eq!(sources.len(), 14);
        assert!(sources.iter().all(|source| source.enabled));
        assert!(sources.iter().all(|source| source.url.starts_with("http")));
    }

    // ─── NPVT1 end-to-end container conversion ────────────────────────────

    #[test]
    fn npvt1_container_file_converts_and_is_trashed() {
        let profiles = npv_profiles_payload();
        let body = npvt::build_npvt1_container_for_tests(
            &["1", &profiles, r#"{"locked":false}"#],
            &[[7; 16], [8; 16], [9; 16]],
        );
        // Isolated Trash so the test never touches the real one.
        let trash = tempfile::tempdir().unwrap();
        let (dir, path) = temp_npvt(&body, "sub.npvt");
        let conversion = convert_file(&path);
        assert_eq!(conversion.status, ConversionStatus::Converted, "{:?}", conversion.notes);
        assert!(!conversion.trashed, "convert_file alone never trashes");
        assert_eq!(conversion.configs.len(), 1, "{:?}", conversion.notes);
        assert!(conversion.configs[0].link.contains("vless://"));
        assert!(conversion.configs[0].link.contains("@a.example.com:443"));
        assert!(conversion.configs[0].link.contains("path=%2Fws"));

        // Full scan path moves the successfully converted file to Trash.
        let result = scan_local_with_options(
            &[dir.path().to_path_buf()],
            &ScanOptions { trash_root: Some(trash.path()), ..Default::default() },
        );
        assert_eq!(result.stats.files_converted, 1);
        assert!(!path.exists(), "original must be moved to Trash");
        assert!(result.files[0].trashed, "the result records the trash move");
        let trash_files = trash.path().join("files");
        let moved: Vec<_> = std::fs::read_dir(&trash_files)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert!(moved.iter().any(|n| n.starts_with("sub.npvt")));
    }

    #[test]
    fn remove_after_converting_off_preserves_the_original() {
        // The user's "remove after converting" switch (default ON) turned
        // OFF: a fully converted .npvt original stays where it was.
        let profiles = npv_profiles_payload();
        let body = npvt::build_npvt1_container_for_tests(
            &["1", &profiles],
            &[[7; 16], [8; 16]],
        );
        let trash = tempfile::tempdir().unwrap();
        let (dir, path) = temp_npvt(&body, "keep.npvt");
        let result = scan_local_with_options(
            &[dir.path().to_path_buf()],
            &ScanOptions {
                trash_root: Some(trash.path()),
                remove_after_converting: false,
                ..Default::default()
            },
        );
        assert_eq!(result.stats.files_converted, 1);
        assert_eq!(result.stats.extracted_configs, 1);
        assert!(path.exists(), "the original must be preserved");
        assert!(!result.files[0].trashed);
        let trash_files = trash.path().join("files");
        assert!(std::fs::read_dir(&trash_files).is_err(), "nothing reaches the Trash");
    }

    #[test]
    fn preferences_default_keeps_originals_removal_on() {
        let prefs = ConfigPreferences::default();
        assert!(prefs.remove_after_converting, "the default is ON");
        // Older saved preferences (without the field) deserialize to ON.
        let legacy = serde_json::from_str::<ConfigPreferences>(
            r#"{"schema_version":1,"initialized":true,"default_directories_restored":true,"scan_directories":[],"remote_sources":[]}"#,
        )
        .unwrap();
        assert!(legacy.remove_after_converting);
    }

    #[test]
    fn npvtsub1_container_file_converts() {
        let profiles = npv_profiles_payload();
        let body = npvt::build_npvt1_container_for_tests(
            &["1", &profiles],
            &[[3; 16], [4; 16]],
        );
        let sub = format!("NPVTSUB1\n{}", body.strip_prefix("NPVT1\n").unwrap());
        let trash = tempfile::tempdir().unwrap();
        let (dir, path) = temp_npvt(&sub, "sub.npvt");
        let conversion = convert_file(&path);
        assert_eq!(conversion.status, ConversionStatus::Converted, "{:?}", conversion.notes);
        assert_eq!(conversion.configs.len(), 1);
        // NPVT containers with converted output go to Trash on scan.
        let result = scan_local_with_options(
            &[dir.path().to_path_buf()],
            &ScanOptions { trash_root: Some(trash.path()), ..Default::default() },
        );
        assert_eq!(result.stats.files_converted, 1);
        assert!(!path.exists());
    }

    #[test]
    fn multi_profile_npvt_container_converts_all_profiles() {
        let profiles = format!(
            r#"[
                {{"name":"node one","address":"a.example.com:443","type":"V2RAY","lockConfig":{{}},"v2rayProfile":{{"configType":5,"remarks":"node one","server":"a.example.com","serverPort":"443","password":"{UUID}","network":"ws","path":"/ws","security":"tls","sni":"a.example.com","v2rayJson":"","persistJson":true}}}},
                {{"name":"node two","address":"b.example.com:8443","type":"V2RAY","lockConfig":{{}},"v2rayProfile":{{"configType":6,"remarks":"node two","server":"b.example.com","serverPort":"8443","password":"trojan-pass","network":"grpc","serviceName":"GunSvc","security":"tls","sni":"b.example.com","v2rayJson":"","persistJson":true}}}},
                {{"name":"node three","address":"c.example.com:443","type":"V2RAY","lockConfig":{{}},"v2rayProfile":{{"configType":3,"remarks":"node three","server":"c.example.com","serverPort":"8388","password":"ss-pass","method":"chacha20-ietf-poly1305","v2rayJson":"","persistJson":true}}}}
            ]"#
        );
        let body = npvt::build_npvt1_container_for_tests(
            &["1", &profiles, r#"{"locked":false}"#],
            &[[21; 16], [22; 16], [23; 16]],
        );
        let trash = tempfile::tempdir().unwrap();
        let (dir, path) = temp_npvt(&body, "multi.npvt");
        let conversion = convert_file(&path);
        assert_eq!(conversion.status, ConversionStatus::Converted, "{:?}", conversion.notes);
        assert_eq!(conversion.configs.len(), 3, "{:?}", conversion.notes);
        let links: Vec<&str> = conversion.configs.iter().map(|c| c.link.as_str()).collect();
        assert!(links.iter().any(|l| l.starts_with("vless://")));
        assert!(links.iter().any(|l| l.starts_with("trojan://") && l.contains("serviceName=GunSvc")));
        assert!(links.iter().any(|l| l.starts_with("ss://")));
        // Scan moves the fully converted container to the isolated Trash.
        let result = scan_local_with_options(
            &[dir.path().to_path_buf()],
            &ScanOptions { trash_root: Some(trash.path()), ..Default::default() },
        );
        assert_eq!(result.stats.files_converted, 1);
        assert!(!path.exists());
    }

    #[test]
    fn npvt_container_with_unmappable_profile_is_partial_and_preserved() {
        // A VLESS profile without credentials cannot map to a verified
        // link: the container decrypts, but conversion fails closed and
        // the original is preserved (never trashed).
        let profiles = r#"[{"name":"no credentials","address":"a.example.com:443","type":"V2RAY","lockConfig":{},"v2rayProfile":{"configType":5,"remarks":"no credentials","server":"a.example.com","serverPort":"443","password":"","network":"tcp","security":"none","v2rayJson":"","persistJson":true}}]"#;
        let body = npvt::build_npvt1_container_for_tests(
            &["1", profiles, r#"{"locked":false}"#],
            &[[31; 16], [32; 16], [33; 16]],
        );
        let trash = tempfile::tempdir().unwrap();
        let (dir, path) = temp_npvt(&body, "partial.npvt");
        let conversion = convert_file(&path);
        // No links at all -> Unsupported (decrypted but nothing mappable);
        // the error must be reported, not swallowed.
        assert!(conversion.configs.is_empty());
        assert!(!conversion.notes.is_empty());
        let result = scan_local_with_options(
            &[dir.path().to_path_buf()],
            &ScanOptions { trash_root: Some(trash.path()), ..Default::default() },
        );
        assert_eq!(result.stats.unsupported_files, 1);
        assert!(path.exists(), "partial conversions must never be trashed");
    }

    #[test]
    fn failed_npvt_conversion_preserves_the_original() {
        let body = "NPVT1\nnot-valid-base64!!!";
        let (dir, path) = temp_npvt(body, "broken.npvt");
        let conversion = convert_file(&path);
        assert_eq!(conversion.status, ConversionStatus::ParseError);
        let result = scan_local(&[dir.path().to_path_buf()], None);
        assert_eq!(result.stats.files_failed, 1);
        assert!(path.exists(), "invalid files must never be trashed");
    }

    #[test]
    fn empty_npvt_container_preserves_the_original() {
        let body = npvt::build_npvt1_container_for_tests(&["1", "[]"], &[[5; 16], [6; 16]]);
        let (dir, path) = temp_npvt(&body, "empty.npvt");
        let conversion = convert_file(&path);
        assert_eq!(conversion.status, ConversionStatus::Unsupported, "{:?}", conversion.message);
        let result = scan_local(&[dir.path().to_path_buf()], None);
        assert_eq!(result.stats.unsupported_files, 1);
        assert!(path.exists());
    }

    #[test]
    fn locked_npvs_file_is_preserved_and_reported() {
        // Minimal NPVS Gen-1-style binary envelope.
        let header = br#"{"passphrase":{"kdf":"pbkdf2-hmac-sha256","salt":"AAAAAAAAAAAAAAAAAAAAAA==","wrap":"AAAAAAAAAAAAAAAA","iters":1000}}"#;
        let mut bytes: Vec<u8> = b"NPVS\x01".to_vec();
        bytes.extend_from_slice(&(header.len() as u32).to_be_bytes());
        bytes.extend_from_slice(header);
        let body: Vec<u8> = vec![0u8; 16 + 16 + 4 + 64];
        let payload_len = (body.len() - 4 - 64) as u32;
        bytes.extend_from_slice(&[0u8; 12]);
        bytes.extend_from_slice(&payload_len.to_be_bytes());
        bytes.extend_from_slice(&body[16..]);
        let (dir, path) = {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("locked.npvs");
            std::fs::write(&path, &bytes).unwrap();
            (dir, path)
        };
        let conversion = convert_file(&path);
        assert_eq!(conversion.status, ConversionStatus::Locked);
        assert!(conversion.message.contains("Gen-1"));
        assert!(conversion.message.contains("creator-passphrase"));
        let result = scan_local(&[dir.path().to_path_buf()], None);
        assert_eq!(result.stats.locked_files, 1);
        assert!(path.exists(), "locked files must never be trashed");
    }

    #[test]
    fn open_npvo1_with_npvs_extension_converts_but_is_preserved() {
        use base64::Engine as _;
        let engine = base64::engine::general_purpose::GeneralPurpose::new(
            &base64::alphabet::URL_SAFE,
            base64::engine::GeneralPurposeConfig::new().with_encode_padding(false),
        );
        let secret = engine.encode(UUID.as_bytes().to_vec().as_slice());
        let _ = secret;
        let doc = format!(
            r#"{{"configs":[{{"name":"n","address":"a:1","type":"V2RAY","v2rayProfile":{{"configType":5,"remarks":"n","server":"npvo.example.com","serverPort":"443","password":"{UUID}","network":"tcp","security":"reality","publicKey":"pk"}}}}]}}"#
        );
        let trash = tempfile::tempdir().unwrap();
        let (dir, path) = temp_npvt(&format!("NPVO1\n{doc}"), "open.npvs");
        let conversion = convert_file(&path);
        assert_eq!(conversion.status, ConversionStatus::Converted, "{:?}", conversion.notes);
        assert_eq!(conversion.configs.len(), 1);
        // .npvs originals are preserved by design.
        let _ = scan_local_with_options(
            &[dir.path().to_path_buf()],
            &ScanOptions { trash_root: Some(trash.path()), ..Default::default() },
        );
        assert!(path.exists(), ".npvs originals are preserved");
    }

    #[test]
    fn base64_subscription_file_converts() {
        let links = format!("vless://{UUID}@sub.example.com:443?type=tcp&security=tls#sub\n");
        let encoded = npv_profile::b64_text_nopad_pub(&links);
        let (dir, path) = temp_npvt(&encoded, "sub.npvt");
        let conversion = convert_file(&path);
        assert_eq!(conversion.status, ConversionStatus::Converted);
        assert_eq!(conversion.configs.len(), 1);
        assert!(conversion.configs[0].link.contains("@sub.example.com:443"));
        let _ = dir;
    }

    #[test]
    fn xray_json_file_converts() {
        let doc = r#"{
            "outbounds": [
                {"tag":"proxy","protocol":"trojan","settings":{"servers":[{"address":"x.example.com","port":443,"password":"pw"}]},
                 "streamSettings":{"network":"grpc","security":"tls","grpcSettings":{"serviceName":"GunSvc"}}}
            ]
        }"#;
        let (dir, path) = temp_npvt(doc, "xray.npvt");
        let conversion = convert_file(&path);
        assert_eq!(conversion.status, ConversionStatus::Converted, "{:?}", conversion.notes);
        assert_eq!(conversion.configs.len(), 1);
        assert!(conversion.configs[0].link.contains("serviceName=GunSvc"));
        let _ = dir;
    }

    #[test]
    fn cidr_only_content_is_not_treated_as_configs() {
        let (dir, path) = temp_npvt("10.0.0.0/8\n192.168.0.0/16\n172.16.0.0/12\n", "cidr.npvt");
        let conversion = convert_file(&path);
        assert!(conversion.configs.is_empty());
        assert!(path.exists());
        let _ = dir;
    }

    #[test]
    fn dedup_folds_sources() {
        let mut configs = vec![
            make_config("vless://a@h:1#x", &ConfigOrigin::Local, "file1"),
            make_config("vless://a@h:1#x", &ConfigOrigin::Remote, "src2"),
            make_config("vless://b@h:2#y", &ConfigOrigin::Local, "file1"),
        ];
        dedup_configs(&mut configs);
        assert_eq!(configs.len(), 2);
        assert_eq!(configs[0].source, "file1");
        assert_eq!(configs[0].additional_sources, vec!["src2".to_string()]);
    }

    #[test]
    fn preference_management_operations() {
        let mut prefs = ConfigPreferences::default();
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(home.path().join("Downloads")).unwrap();
        prefs.restore_default_directories(home.path());
        assert!(!prefs.scan_directories.is_empty());

        assert!(prefs.add_remote_source("Test", "https://example.com/sub"));
        assert!(!prefs.add_remote_source("Dup", "https://example.com/sub"));
        assert!(!prefs.add_remote_source("Bad", "ftp://example.com/sub"));
        let id = prefs.remote_sources[0].id.clone();
        assert!(prefs.update_remote_source(&id, "Renamed", "https://example.com/sub2"));
        prefs.set_remote_source_enabled(&id, false);
        assert!(!prefs.remote_sources[0].enabled);

        let fetch = RemoteFetchResult {
            source: "Renamed".into(),
            configs: vec![make_config("vless://a@h:1#x", &ConfigOrigin::Remote, "s")],
            valid_entries: 1,
            invalid_entries: 2,
            unsupported_entries: 0,
            error: None,
            content_kind: "TEXT".into(),
            notes: vec![],
        };
        prefs.apply_fetch_result(&id, &fetch);
        assert_eq!(prefs.remote_sources[0].last_status, "partial");
        assert_eq!(prefs.remote_sources[0].valid_count, 1);
        prefs.remove_remote_source(&id);
        assert!(prefs.remote_sources.is_empty());
    }

    #[test]
    fn cancellation_stops_the_scan() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("a/b/c")).unwrap();
        std::fs::write(root.path().join("a/b/c/x.npvt"), b"junk").unwrap();
        let cancel = AtomicBool::new(true);
        let result = scan_local(&[root.path().to_path_buf()], Some(&cancel));
        assert_eq!(result.stats.files_discovered, 0);
        assert!(result.files.is_empty());
    }

    #[test]
    fn progress_handle_reports_directory_walk() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("one/two")).unwrap();
        std::fs::write(root.path().join("one/two/x.npvt"), b"junk").unwrap();
        let handle = new_progress_handle();
        let result = scan_local_with_progress(
            &[root.path().to_path_buf()],
            None,
            Some(&handle),
        );
        assert!(result.stats.directories_visited >= 3);
        let snapshot = handle.lock().unwrap().clone();
        assert_eq!(snapshot.directories_visited, result.stats.directories_visited);
        assert_eq!(snapshot.files_discovered, 1);
    }

    #[test]
    fn trash_collision_keeps_both_files() {
        let trash = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("same.npvt");
        let sub = dir.path().join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(&a, "x").unwrap();
        let c = sub.join("same.npvt");
        std::fs::write(&c, "y").unwrap();
        move_to_trash_with_root(&a, trash.path()).unwrap();
        move_to_trash_with_root(&c, trash.path()).unwrap();
        let trash_files = trash.path().join("files");
        let names: Vec<String> = std::fs::read_dir(&trash_files)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert!(names.contains(&"same.npvt".to_string()));
        assert!(names.contains(&"same.npvt.1".to_string()));
        // Original location metadata must be recorded for both entries.
        let infos: Vec<String> = std::fs::read_dir(trash.path().join("info"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(infos.len(), 2);
        for info in &infos {
            let body = std::fs::read_to_string(trash.path().join("info").join(info)).unwrap();
            assert!(body.starts_with("[Trash Info]"));
            assert!(body.contains("Path="));
        }
    }

    // ─── v0.9.72: the NPV passphrase path ─────────────────────────────────

    fn passphrase(label: &str, secret: &str) -> npvs_unlock::NpvPassphrase {
        npvs_unlock::NpvPassphrase {
            label: label.to_string(),
            icon: "✿".into(),
            secret: secret.to_string(),
        }
    }

    #[test]
    fn locked_npvs_unlocks_with_the_reference_fixture() {
        let bytes = npvs_unlock::test_vectors::gen1_container();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fixture.npvs");
        std::fs::write(&path, &bytes).unwrap();
        // No passphrase list: locked, with the load-time author message
        // attached for the "author information" control.
        let conversion = convert_file(&path);
        assert_eq!(conversion.status, ConversionStatus::Locked);
        assert!(conversion.message.contains("Gen-1"));
        assert!(conversion.message.contains("creator-passphrase"));
        let info = conversion.author_info.expect("author information");
        assert_eq!(info.generation, 1);
        assert!(info
            .fields
            .iter()
            .any(|(key, value)| key == "note" && value.contains("load-time note")));
        assert!(info
            .fields
            .iter()
            .any(|(key, value)| key == "author" && value == "fixture author"));
        // A wrong list: still locked, honest message, author info kept.
        let wrong = [passphrase("mine", "not-the-secret")];
        let conversion = convert_file_with_passphrases(&path, &wrong, None, None);
        assert_eq!(conversion.status, ConversionStatus::Locked);
        assert!(conversion.message.contains("no supplied passphrase matched"));
        assert!(conversion.author_info.is_some());
        // The right list: unlocked, labeled with the NAME (never the
        // secret), links extracted through the standard pipeline.
        let right = [passphrase("mine", npvs_unlock::test_vectors::PASSPHRASE)];
        let conversion = convert_file_with_passphrases(&path, &right, None, None);
        assert_eq!(
            conversion.status,
            ConversionStatus::Converted,
            "message: {}",
            conversion.message
        );
        assert_eq!(conversion.unlocked_with.as_deref(), Some("mine"));
        assert!(conversion.message.contains("«mine»"));
        assert!(!conversion.message.contains(npvs_unlock::test_vectors::PASSPHRASE));
        assert!(!conversion.configs.is_empty());
        assert!(conversion.configs.iter().all(|c| c.link.starts_with("vless://")));
        assert!(conversion.author_info.is_some());
    }

    #[test]
    fn locked_npvs_gen2_fixture_unlocks_and_reports_author_identity() {
        let bytes = npvs_unlock::test_vectors::gen2_container();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("gen2.npvs");
        std::fs::write(&path, &bytes).unwrap();
        let conversion = convert_file(&path);
        assert_eq!(conversion.status, ConversionStatus::Locked);
        let info = conversion.author_info.expect("author information");
        assert_eq!(info.generation, 2);
        assert!(info.fields.iter().any(|(key, _)| key == "config id"));
        // The structural card never leaks the passphrase or plaintext.
        let joined = info
            .fields
            .iter()
            .map(|(_, value)| value.as_str())
            .collect::<String>();
        assert!(!joined.contains(npvs_unlock::test_vectors::PASSPHRASE));
        assert!(!joined.contains("field one text"));
        // Unlock: the sentinel configs run through the JSON pipeline; the
        // fixture profile has no credentials, so the honest outcome is a
        // partial/empty conversion — but it is NOT locked any more, and the
        // label is reported.
        let list = [passphrase("main", npvs_unlock::test_vectors::PASSPHRASE)];
        let conversion = convert_file_with_passphrases(&path, &list, None, None);
        assert_ne!(conversion.status, ConversionStatus::Locked);
        assert_eq!(conversion.unlocked_with.as_deref(), Some("main"));
        assert!(conversion.message.contains("NPVS Gen-2"));
        assert!(conversion.message.contains("«main»"));
    }

    #[test]
    fn scan_unlocks_locked_files_with_the_list_and_promotes_first() {
        let bytes = npvs_unlock::test_vectors::gen1_container();
        let dir = tempfile::tempdir().unwrap();
        // Two locked files: the second must benefit from the promoted
        // passphrase (tried first after the first file's match).
        std::fs::write(dir.path().join("one.npvs"), &bytes).unwrap();
        std::fs::write(dir.path().join("two.npvs"), &bytes).unwrap();
        let cancel = AtomicBool::new(false);
        let progress = new_progress_handle();
        let list = vec![
            passphrase("first", "nope"),
            passphrase("second", "also-nope"),
            passphrase("main", npvs_unlock::test_vectors::PASSPHRASE),
        ];
        let result = scan_local_with_options(
            &[dir.path().to_path_buf()],
            &ScanOptions {
                cancel: Some(&cancel),
                progress: Some(&progress),
                passphrases: &list,
                ..Default::default()
            },
        );
        assert_eq!(result.stats.locked_files, 0, "both files unlock");
        assert_eq!(result.stats.files_converted, 2);
        assert_eq!(result.stats.extracted_configs, 2);
        for file in &result.files {
            assert_eq!(file.status, ConversionStatus::Converted);
            assert_eq!(file.unlocked_with.as_deref(), Some("main"));
        }
        // The passphrase trial reported live progress through the handle.
        let snapshot = progress.lock().unwrap().clone();
        assert_eq!(snapshot.passphrase_total, list.len());
        assert!(snapshot.passphrase_attempts >= 1);
        assert!(!snapshot.passphrase_file.is_empty());
        // Nothing was trashed (only .npvt originals ever move).
        assert!(dir.path().join("one.npvs").exists());
        assert!(dir.path().join("two.npvs").exists());
    }

    #[test]
    fn scan_cancel_stops_the_passphrase_trial() {
        let bytes = npvs_unlock::test_vectors::gen1_container();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("locked.npvs"), &bytes).unwrap();
        let cancel = AtomicBool::new(true);
        let list = vec![passphrase("main", npvs_unlock::test_vectors::PASSPHRASE)];
        let result = scan_local_with_options(
            &[dir.path().to_path_buf()],
            &ScanOptions {
                cancel: Some(&cancel),
                passphrases: &list,
                ..Default::default()
            },
        );
        // The cancelled walk reports nothing converted (the directory walk
        // itself stops before converting files).
        assert_eq!(result.stats.files_converted, 0);
    }
}
