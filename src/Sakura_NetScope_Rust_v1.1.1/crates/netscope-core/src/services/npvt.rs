//! NPVT family container parsing: NPVT1 / NPVTSUB1 legacy containers,
//! NPVO1 open exports, and NPVS encrypted-container inspection.
//!
//! Ported from the verified logic of the MIT-licensed NPVT terminal
//! converter reference (https://github.com/TheLouisMahdi/
//! npvt-terminal-converter, Copyright (c) 2026 Mahdi Gh).
//!
//! Security boundary: NPVS Gen-1/Gen-2 containers are authenticated with
//! creator credentials and stay locked here — no password guessing, no key
//! fabrication, no bypass. They are reported structurally so the GUI can
//! show why a file was preserved untouched (master prompt §4).

use base64::Engine as _;
use serde_json::{Map, Value};

use super::npv_profile::{self, b64_decode};
use super::npvt_cipher;

/// Content-based format detection result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContainerFormat {
    /// Legacy NPVT1 container (`NPVT1` marker + encrypted chunks).
    Npvt1,
    /// Subscription-side NPVTSUB1 legacy container (same chunk family).
    NpvtSub1,
    /// Open NPVO1 JSON export (`NPVO1` marker; may use a `.npvs` extension).
    Npvo1,
    /// Encrypted NPVS container (generation 1, versions 0/1).
    NpvsGen1,
    /// Encrypted NPVS container (generation 2, version 5).
    NpvsGen2,
    /// Encrypted NPVS container with an unsupported version byte.
    NpvsUnsupportedVersion(u8),
    /// Generic JSON document.
    Json,
    /// Text that is neither JSON nor a container marker.
    Text,
    /// Binary content with no known marker.
    Unknown,
}

fn strip_ws(value: &str) -> String {
    value.chars().filter(|c| !c.is_whitespace() && *c != '\u{feff}').collect()
}

fn is_hex(value: &str) -> bool {
    value.len() % 2 == 0 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn hex_to_bytes(value: &str) -> Option<Vec<u8>> {
    if !is_hex(value) {
        return None;
    }
    let mut out = Vec::with_capacity(value.len() / 2);
    let bytes = value.as_bytes();
    for pair in bytes.chunks(2) {
        let hi = (pair[0] as char).to_digit(16)?;
        let lo = (pair[1] as char).to_digit(16)?;
        out.push((hi * 16 + lo) as u8);
    }
    Some(out)
}

/// Detects the container family from actual content, never from the file
/// extension alone.
pub fn detect_container_format(bytes: &[u8]) -> ContainerFormat {
    // Encrypted NPVS may arrive Base64-wrapped (payload starts "TlBWUw").
    let text_head = String::from_utf8_lossy(&bytes[..bytes.len().min(256)]);
    let trimmed = text_head.trim_start_matches('\u{feff}').trim_start();
    if trimmed.starts_with("TlBWUw") && bytes.len() < 1_400_000 {
        if let Some(decoded) = b64_decode(&strip_ws(&text_head)) {
            if decoded.starts_with(b"NPVS") {
                return classify_npvs(&decoded);
            }
        }
    }
    if trimmed.starts_with("NPVTSUB1") {
        return ContainerFormat::NpvtSub1;
    }
    if trimmed.starts_with("NPVT1") {
        return ContainerFormat::Npvt1;
    }
    if trimmed.starts_with("NPVO1") {
        return ContainerFormat::Npvo1;
    }
    if bytes.starts_with(b"NPVS") {
        return classify_npvs(bytes);
    }
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        return ContainerFormat::Json;
    }
    // Printable text (links, Base64 subscriptions, YAML) vs binary blobs.
    let sample = &bytes[..bytes.len().min(4096)];
    let printable = sample
        .iter()
        .filter(|b| **b >= 0x20 || **b == b'\n' || **b == b'\r' || **b == b'\t')
        .count();
    if sample.is_empty() || printable * 10 >= sample.len() * 9 {
        ContainerFormat::Text
    } else {
        ContainerFormat::Unknown
    }
}

fn classify_npvs(bytes: &[u8]) -> ContainerFormat {
    if bytes.len() < 5 {
        return ContainerFormat::NpvsUnsupportedVersion(0);
    }
    match bytes[4] {
        0 | 1 => ContainerFormat::NpvsGen1,
        5 => ContainerFormat::NpvsGen2,
        v => ContainerFormat::NpvsUnsupportedVersion(v),
    }
}

/// Structured inspection result for locked NPVS containers.
#[derive(Clone, Debug, PartialEq)]
pub struct NpvsInspection {
    pub generation: u8,
    pub version: u8,
    /// Unlock methods advertised by the container header
    /// (`app-key`, `creator-passphrase`, `recipient-private-key`).
    pub unlock_methods: Vec<&'static str>,
    pub recipient_count: usize,
    pub body_bytes: usize,
}

/// Inspects an NPVS binary envelope without decrypting anything.
pub fn inspect_npvs(bytes: &[u8]) -> Result<NpvsInspection, String> {
    if bytes.len() > 1024 * 1024 {
        return Err("file exceeds the 1 MiB limit".into());
    }
    if !bytes.starts_with(b"NPVS") {
        return Err("not an NPVS container".into());
    }
    if bytes.len() < 9 {
        return Err("truncated NPVS prefix".into());
    }
    let version = bytes[4];
    let header_length = u32::from_be_bytes([bytes[5], bytes[6], bytes[7], bytes[8]]) as usize;
    if header_length > 1024 * 1024 || bytes.len() < 9 + header_length + 16 + 64 {
        return Err("invalid NPVS header length".into());
    }
    let header = &bytes[9..9 + header_length];
    match version {
        0 | 1 => {
            let fields: Value = serde_json::from_slice(header)
                .map_err(|_| "invalid Gen-1 JSON header".to_string())?;
            let Value::Object(map) = fields else {
                return Err("Gen-1 header must be an object".into());
            };
            let mut methods = Vec::new();
            if map.get("appKey").is_some_and(Value::is_object) {
                methods.push("app-key");
            }
            if map.get("passphrase").is_some_and(Value::is_object) {
                methods.push("creator-passphrase");
            }
            let recipient_count = map
                .get("recipients")
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(0);
            if recipient_count > 0 {
                methods.push("recipient-private-key");
            }
            let payload_offset = 9 + header_length;
            let body_length = u32::from_be_bytes([
                bytes[payload_offset + 12],
                bytes[payload_offset + 13],
                bytes[payload_offset + 14],
                bytes[payload_offset + 15],
            ]) as usize;
            Ok(NpvsInspection {
                generation: 1,
                version,
                unlock_methods: methods,
                recipient_count,
                body_bytes: body_length,
            })
        }
        5 => {
            if header.len() < 53 || header[0] != 1 {
                return Err("unsupported Gen-2 compact header".into());
            }
            let method = header[50];
            if method > 2 {
                return Err("unknown Gen-2 unlock method".into());
            }
            let recipient_count = u16::from_be_bytes([header[51], header[52]]) as usize;
            if recipient_count > 1024 {
                return Err("Gen-2 recipient count".into());
            }
            let methods = match method {
                0 => vec!["recipient-private-key"],
                1 => vec!["creator-passphrase"],
                _ => vec!["app-key"],
            };
            let payload_offset = 9 + header_length;
            let body_length = u32::from_be_bytes([
                bytes[payload_offset + 12],
                bytes[payload_offset + 13],
                bytes[payload_offset + 14],
                bytes[payload_offset + 15],
            ]) as usize;
            Ok(NpvsInspection {
                generation: 2,
                version,
                unlock_methods: methods,
                recipient_count,
                body_bytes: body_length,
            })
        }
        v => Err(format!("unsupported NPVS version {v}")),
    }
}

// ─── NPVT1 / NPVTSUB1 legacy containers ─────────────────────────────────────

/// One decrypted chunk of a legacy container.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecryptedChunk {
    /// 1-based chunk index within the container.
    pub part: usize,
    /// Decrypted, NUL-trimmed plaintext.
    pub text: String,
}

/// Strips container markers (`npvt://`, `NPVT1`, `NPVTSUB1`) and quotes.
fn strip_container_prefix(token: &str) -> String {
    let mut token = token.trim();
    if let Some(rest) = token.strip_prefix("npvt://") {
        token = rest;
    }
    for marker in ["NPVTSUB1", "NPVT1"] {
        let mut rest = token.trim_start();
        if let Some(after) = rest.strip_prefix(marker) {
            let after = after.trim_start_matches([':', '=', ',', '-']).trim_start();
            rest = after;
            token = rest;
            break;
        }
    }
    token.trim_matches(['"', '\'', '`']).to_string()
}

fn decode_one_token(token: &str) -> Result<Vec<u8>, String> {
    let token = strip_container_prefix(token);
    let token = strip_ws(&token);
    if token.is_empty() {
        return Err("empty token".into());
    }
    if !token.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/_=-".contains(&b)) {
        return Err("invalid NPVT token alphabet".into());
    }
    if is_hex(&token) && token.len() >= 32 {
        return hex_to_bytes(&token).ok_or_else(|| "invalid NPVT hex token".to_string());
    }
    b64_decode(&token).ok_or_else(|| "invalid NPVT base64 token".to_string())
}

/// Decrypts every comma-separated chunk of a legacy NPVT1/NPVTSUB1 body.
pub fn decrypt_container_chunks(body: &str) -> Result<Vec<DecryptedChunk>, String> {
    let cleaned = strip_container_prefix(body);
    let parts: Vec<String> = if cleaned.contains(',') {
        cleaned
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(ToString::to_string)
            .collect()
    } else if cleaned.is_empty() {
        Vec::new()
    } else {
        vec![cleaned]
    };
    if parts.is_empty() {
        return Err("empty NPVT container".into());
    }
    let mut out = Vec::new();
    for (index, part) in parts.iter().enumerate() {
        let encrypted = decode_one_token(part)?;
        let plain = npvt_cipher::decrypt_npvt_bytes(&encrypted)
            .ok_or_else(|| "NPVT chunk shorter than the 16-byte nonce".to_string())?;
        let text = String::from_utf8_lossy(&plain)
            .trim_end_matches('\u{0}')
            .trim()
            .to_string();
        out.push(DecryptedChunk {
            part: index + 1,
            text,
        });
    }
    Ok(out)
}

/// Extracts `NPVT1 …` tokens embedded in arbitrary text (the reference
/// token regex, mirrored without regex dependencies).
pub fn extract_npvt_tokens(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while let Some(offset) = text[i..].find("NPVT1") {
        let start = i + offset;
        // Boundary: marker must not be part of a longer word (e.g. XNPVT1).
        let boundary_ok = start == 0
            || !bytes[start - 1].is_ascii_alphanumeric()
                && bytes[start - 1] != b'+'
                && bytes[start - 1] != b'.'
                && bytes[start - 1] != b'-';
        let mut cursor = start + "NPVT1".len();
        // Optional separator and whitespace.
        while cursor < bytes.len() && (bytes[cursor] == b':' || bytes[cursor] == b'=' || bytes[cursor] == b'-' || bytes[cursor].is_ascii_whitespace()) {
            cursor += 1;
        }
        // Capture the token body: base64/hex chars; whitespace continues
        // only across comma-separated list parts (reference regex
        // `[A-Za-z0-9+/_=-]{8,}(?:\s*,\s*[A-Za-z0-9+/_=-]{8,})*`).
        let body_start = cursor;
        while cursor < bytes.len() {
            let b = bytes[cursor];
            if b.is_ascii_alphanumeric() || b"+/_=-,".contains(&b) {
                cursor += 1;
            } else if b.is_ascii_whitespace() {
                let mut peek = cursor;
                while peek < bytes.len() && bytes[peek].is_ascii_whitespace() {
                    peek += 1;
                }
                if peek < bytes.len() && bytes[peek] == b',' {
                    cursor = peek;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        let body = strip_ws(&text[body_start..cursor]);
        if boundary_ok && body.len() >= 8 {
            let token = format!("NPVT1 {body}");
            if seen.insert(token.clone()) {
                tokens.push(token);
            }
        }
        i = cursor.max(start + 5);
    }
    tokens
}

// ─── NPVO1 open export ──────────────────────────────────────────────────────

/// Fields with a verified mapping from NPV `v2rayProfile` objects to share
/// links; anything else blocks the export (reference `NPVO_PROFILE_FIELDS`).
const NPVO_PROFILE_FIELDS: &[&str] = &[
    "configType", "configVersion", "subscriptionId", "addedTime", "remarks",
    "server", "serverPort", "password", "method", "alterId", "aid",
    "network", "headerType", "host", "path", "security", "sni", "alpn",
    "fingerPrint", "fingerprint", "insecure", "tlsAllowInsecure", "allowInsecure",
    "flow", "publicKey", "shortId", "spiderX", "mode", "serviceName", "authority",
    "xhttpMode", "xhttpExtra", "pinnedPeerCertSha256", "verifyPeerCertByName",
];

fn npvo_decode_marker(value: &str) -> Result<String, String> {
    let Some(token) = value.strip_prefix("npvs1:") else {
        return Ok(value.to_string());
    };
    if token.is_empty() || token.len() > 131_072 || token.len() % 4 == 1 {
        return Err("Invalid NPVO1 encoded field".into());
    }
    if !token
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"+/_-".contains(&b) || b == b'=')
    {
        return Err("Invalid NPVO1 encoded field".into());
    }
    let engine = base64::engine::general_purpose::GeneralPurpose::new(
        &base64::alphabet::URL_SAFE,
        base64::engine::GeneralPurposeConfig::new().with_decode_padding_mode(base64::engine::DecodePaddingMode::Indifferent),
    );
    let bytes = engine
        .decode(token)
        .map_err(|_| "Invalid NPVO1 Base64 encoding".to_string())?;
    String::from_utf8(bytes).map_err(|_| "Invalid NPVO1 UTF-8 field".to_string())
}

fn npvo_decode_tree(value: &Value, depth: usize) -> Result<Value, String> {
    if depth > 32 {
        return Err("NPVO1 nesting limit exceeded".into());
    }
    match value {
        Value::String(s) => Ok(Value::String(npvo_decode_marker(s)?)),
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(npvo_decode_tree(item, depth + 1)?);
            }
            Ok(Value::Array(out))
        }
        Value::Object(map) => {
            let mut out = Map::new();
            for (key, item) in map {
                if matches!(key.as_str(), "__proto__" | "constructor" | "prototype") {
                    return Err("Unsafe NPVO1 object key".into());
                }
                out.insert(key.clone(), npvo_decode_tree(item, depth + 1)?);
            }
            Ok(Value::Object(out))
        }
        other => Ok(other.clone()),
    }
}

fn npvo_check_link_profile(profile: &Map<String, Value>) -> Result<(), String> {
    if profile.is_empty() {
        return Err("Expected an NPV profile object".into());
    }
    let config_type_raw = profile
        .get("configType")
        .map(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())).unwrap_or(u64::MAX))
        .unwrap_or(u64::MAX);
    if !matches!(config_type_raw, 1 | 3 | 5 | 6) {
        return Err("Unsupported NPV configType".into());
    }
    for (key, value) in profile {
        if !NPVO_PROFILE_FIELDS.contains(&key.as_str())
            && !value.is_null()
            && !matches!(value, Value::String(s) if s.is_empty())
        {
            return Err(format!("No verified mapping for profile field {key}"));
        }
    }
    let port = profile
        .get("serverPort")
        .and_then(|v| {
            v.as_u64()
                .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
        })
        .unwrap_or(0);
    let server = npv_profile::profile_field(profile, &["server"]);
    if !(1..=65535).contains(&port) || server.trim().is_empty() {
        return Err("Invalid server or port".into());
    }
    let password = npv_profile::profile_field(profile, &["password"]);
    if password.trim().is_empty() {
        return Err("Missing protocol credentials".into());
    }
    let tls_allow_insecure = profile.get("tlsAllowInsecure").map(|v| npv_profile::truthy_param(&npv_profile::profile_value_string(v)));
    let insecure = profile.get("insecure").map(|v| npv_profile::truthy_param(&npv_profile::profile_value_string(v)));
    if let (Some(a), Some(b)) = (tls_allow_insecure, insecure) {
        if a != b {
            return Err("Conflicting TLS certificate validation settings".into());
        }
    }
    let network = npv_profile::normalize_network_id(&{
        let value = npv_profile::profile_field(profile, &["network"]);
        if value.is_empty() { "tcp".into() } else { value }
    });
    if !matches!(
        network.as_str(),
        "tcp" | "ws" | "grpc" | "http" | "httpupgrade" | "splithttp" | "xhttp"
    ) {
        return Err("Unsupported NPV transport".into());
    }
    let mode = npv_profile::profile_field(profile, &["mode"]);
    let xhttp_mode = npv_profile::profile_field(profile, &["xhttpMode"]);
    if (!mode.is_empty() || !xhttp_mode.is_empty()) && network != "xhttp" {
        if network != "grpc" || (mode != "gun" && !mode.is_empty()) || (xhttp_mode != "gun" && !xhttp_mode.is_empty()) {
            return Err("Unrepresentable NPV transport mode".into());
        }
    }
    if network == "xhttp" && !mode.is_empty() && !xhttp_mode.is_empty() && mode != xhttp_mode {
        return Err("Conflicting XHTTP mode settings".into());
    }
    let public_key = npv_profile::profile_field(profile, &["publicKey"]);
    let security = npv_profile::profile_field(profile, &["security"]);
    if !public_key.is_empty() && security != "reality" {
        return Err("REALITY public key without REALITY security".into());
    }
    if config_type_raw == 3 && network != "tcp" {
        return Err("Shadowsocks transport cannot be exported as a standard SS URI".into());
    }
    let uuid_shape = |v: &str| -> bool {
        v.len() == 36
            && v.as_bytes()[8] == b'-'
            && v.as_bytes()[13] == b'-'
            && v.as_bytes()[18] == b'-'
            && v.as_bytes()[23] == b'-'
            && v.bytes().enumerate().all(|(i, b)| {
                matches!(i, 8 | 13 | 18 | 23) || b.is_ascii_hexdigit()
            })
    };
    if (config_type_raw == 1 || config_type_raw == 5) && !uuid_shape(&password.to_ascii_lowercase()) {
        return Err("VMess/VLESS credentials do not have UUID-compatible syntax".into());
    }
    Ok(())
}

/// Result of a strict NPVO1 import.
pub struct Npvo1Result {
    /// Decoded profile JSON (always available for diagnostics).
    pub decoded: Value,
    /// Links — empty unless every profile mapped cleanly (all-or-nothing,
    /// matching the reference behaviour for open NPV exports).
    pub links: Vec<String>,
    /// Per-profile failure notes.
    pub notes: Vec<String>,
}

/// Parses an open NPVO1 export. The input starts with the `NPVO1` marker
/// followed by a JSON document with a `configs` array.
pub fn parse_npvo1(raw: &str) -> Result<Npvo1Result, String> {
    let body = raw
        .trim_start_matches('\u{feff}')
        .trim_start()
        .strip_prefix("NPVO1")
        .ok_or_else(|| "not an NPVO1 document".to_string())?
        .trim();
    let original: Value = serde_json::from_str(body)
        .map_err(|_| "Invalid open NPVO1 configuration JSON".to_string())?;
    let Some(configs) = original.get("configs").and_then(Value::as_array) else {
        return Err("NPVO1 contains no configs or exceeds the 2000-profile limit".into());
    };
    if configs.is_empty() || configs.len() > 2000 {
        return Err("NPVO1 contains no configs or exceeds the 2000-profile limit".into());
    }
    let decoded = npvo_decode_tree(&original, 0)?;
    let decoded_configs: Vec<Value> = decoded
        .get("configs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut links = Vec::new();
    let mut notes = Vec::new();
    for (index, config) in decoded_configs.iter().enumerate() {
        let failure = match config.get("v2rayProfile") {
            None => Some("Missing v2rayProfile".to_string()),
            Some(Value::Object(map)) => match npvo_check_link_profile(map) {
                Err(error) => Some(error),
                Ok(()) => {
                    let converted = npv_profile::convert_json_to_links(config, "npvo1");
                    if !converted.errors.is_empty() {
                        Some(converted.errors[0].clone())
                    } else if converted.links.len() != 1 {
                        Some("Profile did not produce one verified link".to_string())
                    } else {
                        links.push(converted.links[0].clone());
                        None
                    }
                }
            },
            Some(_) => Some("Missing v2rayProfile".to_string()),
        };
        if let Some(error) = failure {
            notes.push(format!("Profile {}: {error}", index + 1));
        }
    }
    let complete = notes.is_empty();
    Ok(Npvo1Result {
        decoded,
        links: if complete { links } else { Vec::new() },
        notes,
    })
}

/// Builds a legacy NPVT1 container from a plaintext profile payload using
/// a fixed nonce (test/fixture helper; production exports pick random
/// nonces in the reference app).
pub fn build_npvt1_container_for_tests(plaintexts: &[&str], nonces: &[[u8; 16]]) -> String {
    let chunks: Vec<String> = plaintexts
        .iter()
        .zip(nonces)
        .map(|(plain, nonce)| {
            let engine = base64::engine::general_purpose::STANDARD;
            engine.encode(npvt_cipher::encrypt_npvt_chunk_with_nonce(nonce, plain.as_bytes()))
        })
        .collect();
    format!("NPVT1\n{}", chunks.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    const N1: [u8; 16] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
    const N2: [u8; 16] = [2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2];
    const N3: [u8; 16] = [3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3];

    #[test]
    fn container_round_trip() {
        let body = build_npvt1_container_for_tests(
            &["1", r#"[{"name":"a"}]"#, r#"{"locked":true}"#],
            &[N1, N2, N3],
        );
        let chunks = decrypt_container_chunks(&body).unwrap();
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[0].text, "1");
        assert_eq!(chunks[1].text, r#"[{"name":"a"}]"#);
        assert_eq!(chunks[2].text, r#"{"locked":true}"#);
    }

    #[test]
    fn npvtsub1_marker_uses_same_chunk_pipeline() {
        let body = build_npvt1_container_for_tests(&["1", r#"{"configs":[]}"#], &[N1, N2]);
        let sub = format!("NPVTSUB1\n{}", body.strip_prefix("NPVT1\n").unwrap());
        let chunks = decrypt_container_chunks(&sub).unwrap();
        assert_eq!(chunks[0].text, "1");
        assert_eq!(chunks[1].text, r#"{"configs":[]}"#);
        assert_eq!(detect_container_format(sub.as_bytes()), ContainerFormat::NpvtSub1);
    }

    #[test]
    fn embedded_tokens_are_found_and_deduplicated() {
        let token = build_npvt1_container_for_tests(&["hello"], &[N1]);
        let text = format!("prefix junk {token} and again {token} trailing");
        let tokens = extract_npvt_tokens(&text);
        assert_eq!(tokens.len(), 1, "duplicate token deduplicated");
        // The surrounding text must not leak into the token body.
        assert!(!tokens[0].contains("trailing"));
        assert!(!tokens[0].contains("prefix"));
    }

    #[test]
    fn npvo1_with_npvs1_fields_decodes_and_converts() {
        let engine =
            base64::engine::general_purpose::GeneralPurpose::new(&base64::alphabet::URL_SAFE, base64::engine::GeneralPurposeConfig::new().with_encode_padding(false));
        let secret = engine.encode(b"5f1d5e3a-0000-4000-8000-1d5e3a000001");
        let doc = format!(
            r#"{{"configs":[{{"name":"npvo node","address":"x:1","type":"V2RAY","v2rayProfile":{{"configVersion":4,"configType":5,"remarks":"npvo node","server":"npvo.example.com","serverPort":"443","password":"npvs1:{secret}","network":"ws","path":"/w","security":"tls","sni":"npvo.example.com"}}}}]}}"#
        );
        let raw = format!("NPVO1\n{doc}");
        assert_eq!(detect_container_format(raw.as_bytes()), ContainerFormat::Npvo1);
        let result = parse_npvo1(&raw).unwrap();
        assert!(result.notes.is_empty(), "{:?}", result.notes);
        assert_eq!(result.links.len(), 1);
        assert!(result.links[0].starts_with("vless://5f1d5e3a-0000-4000-8000-1d5e3a000001@npvo.example.com:443?"));
        assert!(result.links[0].contains("type=ws"));
    }

    #[test]
    fn npvo1_withholds_links_when_any_profile_is_unmappable() {
        let doc = r#"{"configs":[
            {"name":"ok","address":"a:1","type":"V2RAY","v2rayProfile":{"configType":5,"remarks":"ok","server":"a.example.com","serverPort":"443","password":"11111111-1111-4111-8111-111111111111","network":"tcp","security":"reality","publicKey":"pk"}},
            {"name":"bad","address":"b:1","type":"V2RAY","v2rayProfile":{"configType":5,"remarks":"bad","server":"b.example.com","serverPort":"443","password":"22222222-2222-4222-8222-222222222222","someUnknownField":"x"}}
        ]}"#;
        let raw = format!("NPVO1\n{doc}");
        let result = parse_npvo1(&raw).unwrap();
        assert!(result.links.is_empty(), "partial batches are withheld");
        assert_eq!(result.notes.len(), 1);
        assert!(result.notes[0].contains("No verified mapping for profile field someUnknownField"));
    }

    #[test]
    fn npvo1_rejects_invalid_credentials_and_transports() {
        let bad_uuid = r#"{"configs":[{"v2rayProfile":{"configType":5,"server":"a.example.com","serverPort":"443","password":"not-a-uuid","network":"tcp"}}]}"#;
        let result = parse_npvo1(&format!("NPVO1\n{bad_uuid}")).unwrap();
        assert!(result.links.is_empty());
        assert!(result.notes[0].contains("UUID-compatible syntax"));

        let bad_transport = r#"{"configs":[{"v2rayProfile":{"configType":3,"server":"a.example.com","serverPort":"443","password":"p","method":"aes-128-gcm","network":"ws"}}]}"#;
        let result = parse_npvo1(&format!("NPVO1\n{bad_transport}")).unwrap();
        assert!(result.links.is_empty());
        assert!(result.notes[0].contains("Shadowsocks transport"));
    }

    #[test]
    fn npvs_structures_are_detected_and_stay_locked() {
        // Minimal Gen-1 style envelope: NPVS + version 1 + header + body.
        let header = br#"{"passphrase":{"kdf":"pbkdf2-hmac-sha256","salt":"AAAAAAAAAAAAAAAAAAAAAA==","wrap":"AAAAAAAAAAAAAAAA","iters":1000},"recipients":[{"id":"x"}]}"#;
        let mut bytes: Vec<u8> = b"NPVS\x01".to_vec();
        bytes.extend_from_slice(&(header.len() as u32).to_be_bytes());
        bytes.extend_from_slice(header);
        let body: Vec<u8> = vec![0u8; 16 + 16 + 4 + 64];
        let payload_len = (body.len() - 4 - 64) as u32;
        bytes.extend_from_slice(&[0u8; 12]);
        bytes.extend_from_slice(&payload_len.to_be_bytes());
        bytes.extend_from_slice(&body[16..]);
        assert_eq!(detect_container_format(&bytes), ContainerFormat::NpvsGen1);
        let inspection = inspect_npvs(&bytes).unwrap();
        assert_eq!(inspection.generation, 1);
        assert!(inspection.unlock_methods.contains(&"creator-passphrase"));
        assert!(inspection.unlock_methods.contains(&"recipient-private-key"));

        let v5 = b"NPVS\x05\x00\x00\x00\x00\x01\x01".to_vec();
        assert_eq!(
            detect_container_format(&v5[..9]),
            ContainerFormat::NpvsGen2
        );
        let unknown = b"NPVS\x09".to_vec();
        assert_eq!(
            detect_container_format(&unknown),
            ContainerFormat::NpvsUnsupportedVersion(9)
        );
    }

    #[test]
    fn base64_wrapped_npvs_is_detected() {
        let engine = base64::engine::general_purpose::STANDARD;
        let wrapped = engine.encode(b"NPVS\x01");
        assert_eq!(
            detect_container_format(wrapped.as_bytes()),
            ContainerFormat::NpvsGen1
        );
    }

    #[test]
    fn open_npvo1_with_npvs_extension_is_open_not_encrypted() {
        let raw = "NPVO1\n{\"configs\":[]}";
        assert_eq!(
            detect_container_format(raw.as_bytes()),
            ContainerFormat::Npvo1
        );
    }
}
