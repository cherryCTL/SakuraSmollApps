//! NPV / V2Ray / Xray / sing-box profile model and share-link generation.
//!
//! Ported from the verified conversion core of the MIT-licensed NPVT
//! terminal converter reference (https://github.com/TheLouisMahdi/
//! npvt-terminal-converter, Copyright (c) 2026 Mahdi Gh). Only mappings
//! that are verified field-by-field there are implemented here; anything
//! else fails with a structured reason instead of producing a lossy or
//! misleading link (master prompt §6: correct conversion beats short
//! output, the converter must fail safely).
//!
//! Pipeline: arbitrary JSON (`v2rayProfile` objects, Xray `outbounds`,
//! embedded `v2rayJson` strings, flat profile objects) is flattened into
//! `NormProfile` values by [`flatten_json_profiles`] and then converted
//! by [`profile_to_link`]. Supported link families: VLESS, VMess, Trojan,
//! Shadowsocks, SOCKS, AnyTLS and a strict Hysteria2 subset.

use base64::Engine as _;
use serde_json::{Map, Value};

// ─── small shared helpers ───────────────────────────────────────────────────

fn b64_engine() -> base64::engine::GeneralPurpose {
    base64::engine::general_purpose::STANDARD
}

fn b64url_nopad() -> base64::engine::GeneralPurpose {
    base64::engine::GeneralPurpose::new(
        &base64::alphabet::URL_SAFE,
        base64::engine::GeneralPurposeConfig::new().with_encode_padding(false),
    )
}

pub(crate) fn b64_decode(input: &str) -> Option<Vec<u8>> {
    let compact: String = input.split_whitespace().collect();
    // Standard first, then URL-safe alphabet, tolerating missing padding.
    if let Ok(bytes) = b64_engine().decode(compact.replace('-', "+").replace('_', "/")) {
        return Some(bytes);
    }
    let padded = match compact.len() % 4 {
        2 => format!("{compact}=="),
        3 => format!("{compact}="),
        _ => compact,
    };
    b64_engine().decode(padded).ok()
}

/// Base64 (standard alphabet, no padding) of the UTF-8 text — the VMess
/// share-link and `npvs1:` encodings.
pub(crate) fn b64_text_nopad(text: &str) -> String {
    b64url_nopad().encode(text.as_bytes())
}

/// The reference `firstValue`: first non-empty scalar among the object's
/// keys; arrays join their non-empty scalar items with ','. Null and
/// object values are skipped.
fn first_value(obj: &Map<String, Value>, keys: &[&str]) -> String {
    for key in keys {
        match obj.get(*key) {
            None | Some(Value::Null) => continue,
            Some(Value::Array(items)) => {
                let joined: Vec<String> = items
                    .iter()
                    .filter_map(|item| match item {
                        Value::String(s) if !s.trim().is_empty() => Some(s.clone()),
                        Value::Number(n) => Some(n.to_string()),
                        Value::Bool(b) => Some(b.to_string()),
                        _ => None,
                    })
                    .collect();
                if !joined.is_empty() {
                    return joined.join(",");
                }
            }
            Some(Value::String(s)) => {
                if !s.trim().is_empty() {
                    return s.clone();
                }
            }
            Some(Value::Number(n)) => return n.to_string(),
            Some(Value::Bool(b)) => return b.to_string(),
            Some(Value::Object(_)) => continue,
        }
    }
    String::new()
}

/// `truthyParam` from the reference: "1"/"true" (case-insensitive) are true.
pub(crate) fn truthy_param(value: &str) -> bool {
    matches!(value.trim().to_ascii_lowercase().as_str(), "1" | "true")
}

pub(crate) fn normalize_network_id(value: &str) -> String {
    let n = value.trim().to_ascii_lowercase();
    match n.as_str() {
        "" => String::new(),
        "websocket" => "ws".into(),
        "raw" => "tcp".into(),
        "http" | "h2" => "http".into(),
        "httpupgrade" => "httpupgrade".into(),
        "splithttp" | "split-http" => "splithttp".into(),
        "xhttp" => "xhttp".into(),
        _ => n,
    }
}

pub(crate) fn is_uuid(value: &str) -> bool {
    let v = value.trim().to_ascii_lowercase();
    let bytes = v.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (i, b) in bytes.iter().enumerate() {
        match i {
            8 | 13 | 18 | 23 => {
                if *b != b'-' {
                    return false;
                }
            }
            14 => {
                if !b.is_ascii_digit() || *b == b'0' {
                    return false; // version 1-5
                }
            }
            19 => {
                if !matches!(b, b'8' | b'9' | b'a' | b'b') {
                    return false;
                }
            }
            _ => {
                if !b.is_ascii_hexdigit() {
                    return false;
                }
            }
        }
    }
    true
}

pub(crate) fn split_host_port(addr: &str) -> (String, String) {
    let addr = addr.trim();
    if addr.is_empty() {
        return (String::new(), String::new());
    }
    if let Some(rest) = addr.strip_prefix('[') {
        if let Some(end) = rest.find(']') {
            let host = rest[..end].to_string();
            let after = &rest[end + 1..];
            let port = after.strip_prefix(':').unwrap_or("").to_string();
            return (host, port);
        }
    }
    match addr.rfind(':') {
        Some(idx) if idx > 0 && addr.find(':') == Some(idx) => {
            (addr[..idx].to_string(), addr[idx + 1..].to_string())
        }
        _ => (addr.to_string(), String::new()),
    }
}

pub(crate) fn format_uri_host(host: &str) -> String {
    let h = host.trim().trim_start_matches('[').trim_end_matches(']');
    if h.contains(':') {
        format!("[{h}]")
    } else {
        h.to_string()
    }
}

/// `encodeURIComponent` equivalent for URI components (the set of bytes
/// Rust's `url` crate leaves untouched is close enough for the fields we
/// emit; we implement the exact JS set to keep links byte-stable).
pub(crate) fn uri_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~'
            | b'*' | b'\'' | b'(' | b')' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub(crate) fn clean_remark_name(name: &str, fallback: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

fn add_param(params: &mut Vec<String>, key: &str, value: &str) {
    if value.is_empty() {
        return;
    }
    params.push(format!("{}={}", uri_encode(key), uri_encode(value)));
}

/// Public Base64 decoder (standard + URL-safe alphabets, whitespace
/// tolerant) shared with the configs pipeline.
pub fn b64_decode_pub(input: &str) -> Option<Vec<u8>> {
    b64_decode(input)
}

/// Public unpadded-URL-safe Base64 encoder for UTF-8 text.
pub fn b64_text_nopad_pub(text: &str) -> String {
    b64_text_nopad(text)
}

/// The reference `firstValue` for a fixed key list (see [`first_value`]).
pub(crate) fn profile_field(obj: &Map<String, Value>, keys: &[&str]) -> String {
    first_value(obj, keys)
}

/// Scalar string form of a JSON value (strings verbatim, numbers/bools as
/// text, everything else empty).
pub(crate) fn profile_value_string(value: &Value) -> String {
    scalar_string(value)
}

fn as_object(value: &Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map.clone(),
        _ => Map::new(),
    }
}

fn get_header_value(headers: &Value, keys: &[&str]) -> String {
    let Value::Object(map) = headers else {
        return String::new();
    };
    for key in keys {
        if let Some(value) = map.get(*key) {
            let scalar = scalar_string(value);
            if !scalar.is_empty() {
                return scalar;
            }
        }
        let found = map
            .keys()
            .find(|k| k.to_ascii_lowercase() == key.to_ascii_lowercase());
        if let Some(found) = found {
            let scalar = scalar_string(&map[found]);
            if !scalar.is_empty() {
                return scalar;
            }
        }
    }
    String::new()
}

fn scalar_string(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

fn object_has_keys(value: &Value) -> bool {
    matches!(value, Value::Object(map) if !map.is_empty())
}

// ─── streamSettings → transport profile fields ──────────────────────────────

#[derive(Clone, Debug, Default)]
pub(crate) struct StreamFields {
    pub network: String,
    pub security: String,
    pub header_type: String,
    pub sni: String,
    pub fp: String,
    pub public_key: String,
    pub short_id: String,
    pub spider_x: String,
    pub alpn: String,
    pub host_header: String,
    pub path: String,
    pub xhttp_mode: String,
    /// XHTTP `extra` object from `xhttpSettings` (only objects are kept,
    /// mirroring the reference `xhttpExtra` rule).
    pub xhttp_extra: Value,
    pub service_name: String,
    pub authority: String,
    pub insecure: bool,
    pub pinned_peer_cert_sha256: String,
    pub verify_peer_cert_by_name: String,
}

pub(crate) fn stream_settings_to_profile(stream: &Value) -> StreamFields {
    let stream = as_object(stream);
    let tls = as_object(stream.get("tlsSettings").unwrap_or(&Value::Null));
    let reality = as_object(stream.get("realitySettings").unwrap_or(&Value::Null));
    let ws = as_object(stream.get("wsSettings").unwrap_or(&Value::Null));
    let grpc = as_object(stream.get("grpcSettings").unwrap_or(&Value::Null));
    let http = as_object(stream.get("httpSettings").unwrap_or(&Value::Null));
    let http_upgrade = as_object(
        stream
            .get("httpupgradeSettings")
            .or_else(|| stream.get("httpUpgradeSettings"))
            .unwrap_or(&Value::Null),
    );
    let splithttp = as_object(
        stream
            .get("splithttpSettings")
            .or_else(|| stream.get("splitHttpSettings"))
            .unwrap_or(&Value::Null),
    );
    let xhttp = as_object(stream.get("xhttpSettings").unwrap_or(&Value::Null));
    let tcp = as_object(stream.get("tcpSettings").unwrap_or(&Value::Null));
    let tcp_header = as_object(tcp.get("header").unwrap_or(&Value::Null));
    let tcp_request = as_object(tcp_header.get("request").unwrap_or(&Value::Null));

    let security = {
        let direct = first_value(&stream, &["security"]);
        if !direct.is_empty() {
            direct
        } else if object_has_keys(stream.get("realitySettings").unwrap_or(&Value::Null)) {
            "reality".into()
        } else if object_has_keys(stream.get("tlsSettings").unwrap_or(&Value::Null)) {
            "tls".into()
        } else {
            "none".into()
        }
    };

    let network = normalize_network_id(&{
        let mut value = first_value(&stream, &["network", "method", "net"]);
        if value.is_empty() && ws.contains_key("path") {
            value = "ws".into();
        }
        if value.is_empty() && grpc.contains_key("serviceName") {
            value = "grpc".into();
        }
        if value.is_empty() && xhttp.contains_key("path") {
            value = "xhttp".into();
        }
        if value.is_empty() {
            value = "tcp".into();
        }
        value
    });

    let host_header = {
        let mut value = first_value(&ws, &["host"]);
        if value.is_empty() {
            value = get_header_value(ws.get("headers").unwrap_or(&Value::Null), &["Host", "host"]);
        }
        if value.is_empty() {
            value = get_header_value(
                http_upgrade.get("headers").unwrap_or(&Value::Null),
                &["Host", "host"],
            );
        }
        if value.is_empty() {
            value = get_header_value(
                splithttp.get("headers").unwrap_or(&Value::Null),
                &["Host", "host"],
            );
        }
        if value.is_empty() {
            value = get_header_value(
                tcp_request.get("headers").unwrap_or(&Value::Null),
                &["Host", "host"],
            );
        }
        if value.is_empty() {
            value = first_value(&http, &["host"]);
        }
        if value.is_empty() {
            value = first_value(&xhttp, &["host"]);
        }
        value
    };

    StreamFields {
        network,
        security,
        header_type: {
            let mut value = first_value(&tcp_header, &["type"]);
            if value.is_empty() && http.contains_key("host") {
                value = "http".into();
            }
            if value.is_empty() {
                value = "none".into();
            }
            value
        },
        sni: [
            first_value(&tls, &["serverName"]),
            first_value(&reality, &["serverName"]),
            first_value(&stream, &["serverName", "sni"]),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        fp: [
            first_value(&tls, &["fingerprint", "fp"]),
            first_value(&reality, &["fingerprint", "fp"]),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        public_key: [
            first_value(&reality, &["publicKey", "pbk"]),
            first_value(&stream, &["publicKey", "pbk"]),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        short_id: [
            first_value(&reality, &["shortId", "shortIds", "sid"]),
            first_value(&stream, &["shortId", "sid"]),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        spider_x: [
            first_value(&reality, &["spiderX", "spx"]),
            first_value(&stream, &["spiderX", "spx"]),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        alpn: [first_value(&tls, &["alpn"]), first_value(&reality, &["alpn"])]
            .into_iter()
            .find(|v| !v.is_empty())
            .unwrap_or_default(),
        host_header,
        path: [
            first_value(&xhttp, &["path"]),
            first_value(&ws, &["path"]),
            first_value(&http, &["path"]),
            first_value(&http_upgrade, &["path"]),
            first_value(&splithttp, &["path"]),
            first_value(&tcp_request, &["path"]),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        xhttp_mode: first_value(&xhttp, &["mode"]),
        xhttp_extra: xhttp
            .get("extra")
            .filter(|value| value.is_object())
            .cloned()
            .unwrap_or(Value::Null),
        service_name: first_value(&grpc, &["serviceName"]),
        authority: first_value(&grpc, &["authority"]),
        insecure: truthy_param(&{
            [
                first_value(&tls, &["allowInsecure"]),
                first_value(&reality, &["allowInsecure"]),
                first_value(&stream, &["allowInsecure"]),
            ]
            .into_iter()
            .find(|v| !v.is_empty())
            .unwrap_or_default()
        }),
        pinned_peer_cert_sha256: first_value(&tls, &["pinnedPeerCertSha256"]),
        verify_peer_cert_by_name: first_value(&tls, &["verifyPeerCertByName"]),
    }
}

// ─── Xray outbound → profile candidates ─────────────────────────────────────

/// A raw profile candidate: the original JSON object plus the source
/// outbound (for `_sourceOutbound`-style strict conversions).
#[derive(Clone, Debug)]
pub(crate) struct ProfileCandidate {
    pub profile: Map<String, Value>,
    pub name: String,
    /// The sing-box-style source outbound, when the candidate came from a
    /// native node (Hysteria2 / AnyTLS strict field checks need it).
    pub source_outbound: Option<Map<String, Value>>,
}

pub(crate) fn outbound_to_profiles(outbound: &Value, inherited_name: &str) -> Vec<ProfileCandidate> {
    let mut profiles = Vec::new();
    let Value::Object(out) = outbound else {
        return profiles;
    };
    let protocol = first_value(out, &["protocol", "type"]).to_ascii_lowercase();
    if protocol.is_empty() {
        return profiles;
    }
    let common = stream_settings_to_profile(out.get("streamSettings").unwrap_or(&Value::Null));
    let settings = as_object(out.get("settings").unwrap_or(&Value::Null));
    let outbound_tag = first_value(out, &["tag"]).trim().to_string();
    let generic_tag =
        matches!(outbound_tag.as_str(), "proxy" | "direct" | "block" | "dns" | "dns-out" | "blackhole" | "freedom");
    let base_name = [
        first_value(out, &["name", "remarks"]),
        if generic_tag || outbound_tag.is_empty() {
            String::new()
        } else {
            outbound_tag.clone()
        },
        inherited_name.to_string(),
        protocol.to_uppercase(),
    ]
    .into_iter()
    .find(|v| !v.trim().is_empty())
    .unwrap_or_default();

    let common_fields = |extra: &[(&str, Value)]| -> Map<String, Value> {
        let mut map = Map::new();
        map.insert("network".into(), Value::String(common.network.clone()));
        map.insert("security".into(), Value::String(common.security.clone()));
        map.insert("headerType".into(), Value::String(common.header_type.clone()));
        map.insert("sni".into(), Value::String(common.sni.clone()));
        map.insert("fingerPrint".into(), Value::String(common.fp.clone()));
        map.insert("publicKey".into(), Value::String(common.public_key.clone()));
        map.insert("shortId".into(), Value::String(common.short_id.clone()));
        map.insert("spiderX".into(), Value::String(common.spider_x.clone()));
        map.insert("alpn".into(), Value::String(common.alpn.clone()));
        map.insert("path".into(), Value::String(common.path.clone()));
        map.insert("serviceName".into(), Value::String(common.service_name.clone()));
        map.insert("authority".into(), Value::String(common.authority.clone()));
        map.insert("xhttpMode".into(), Value::String(common.xhttp_mode.clone()));
        if common.xhttp_extra.is_object() {
            map.insert("xhttpExtra".into(), common.xhttp_extra.clone());
        }
        if common.host_header.is_empty() {
            map.insert("host".into(), Value::String(String::new()));
        } else {
            map.insert("host".into(), Value::String(common.host_header.clone()));
        }
        if common.insecure {
            map.insert("insecure".into(), Value::Bool(true));
        }
        if !common.pinned_peer_cert_sha256.is_empty() {
            map.insert(
                "pinnedPeerCertSha256".into(),
                Value::String(common.pinned_peer_cert_sha256.clone()),
            );
        }
        if !common.verify_peer_cert_by_name.is_empty() {
            map.insert(
                "verifyPeerCertByName".into(),
                Value::String(common.verify_peer_cert_by_name.clone()),
            );
        }
        for (key, value) in extra {
            map.insert((*key).to_string(), value.clone());
        }
        map
    };

    /// Reference XHTTP strictness (`_sourceStreamSettings` check): an XHTTP
    /// outbound may only carry transports the share URI can represent
    /// verbatim; anything else fails closed instead of being dropped.
    fn xhttp_stream_error(raw_stream: &Value) -> Option<&'static str> {
        let Value::Object(stream) = raw_stream else {
            return None;
        };
        for key in stream.keys() {
            if !matches!(
                key.as_str(),
                "network" | "method" | "security" | "xhttpSettings" | "tlsSettings" | "realitySettings"
            ) {
                return Some("XHTTP extra transport settings require full Xray JSON");
            }
        }
        if let Some(xopts) = stream.get("xhttpSettings") {
            if let Value::Object(options) = xopts {
                for key in options.keys() {
                    if !matches!(key.as_str(), "host" | "path" | "mode" | "extra") {
                        return Some("Unknown XHTTP settings require full Xray JSON");
                    }
                }
            }
        }
        None
    }

    if (protocol == "vless" || protocol == "vmess") && settings.get("vnext").is_some_and(Value::is_array) {
        if let Some(Value::Array(servers)) = settings.get("vnext") {
            for server in servers {
                let server = as_object(server);
                let users = match server.get("users") {
                    Some(Value::Array(users)) if !users.is_empty() => users.clone(),
                    _ => vec![Value::Object(Map::new())],
                };
                for user in &users {
                    let user = as_object(user);
                    let mut map = common_fields(&[]);
                    map.insert(
                        "protocol".into(),
                        Value::String(protocol.clone()),
                    );
                    let name = [
                        first_value(&user, &["email", "name"]),
                        base_name.clone(),
                    ]
                    .into_iter()
                    .find(|v| !v.trim().is_empty())
                    .unwrap_or_default();
                    map.insert("name".into(), Value::String(name.clone()));
                    map.insert(
                        "server".into(),
                        Value::String(first_value(&server, &["address", "add", "host"])),
                    );
                    map.insert(
                        "serverPort".into(),
                        Value::String(first_value(&server, &["port", "serverPort"])),
                    );
                    map.insert(
                        "password".into(),
                        Value::String(first_value(&user, &["id", "uuid", "password"])),
                    );
                    let default_method = if protocol == "vless" { "none" } else { "auto" };
                    let method = first_value(&user, &["encryption", "security", "scy"]);
                    map.insert(
                        "method".into(),
                        Value::String(if method.is_empty() { default_method.into() } else { method }),
                    );
                    map.insert(
                        "alterId".into(),
                        Value::String(
                            first_value(&user, &["alterId", "aid"]).is_empty()
                                .then(|| "0".to_string())
                                .unwrap_or_else(|| first_value(&user, &["alterId", "aid"])),
                        ),
                    );
                    let flow = first_value(&user, &["flow"]);
                    if !flow.is_empty() {
                        map.insert("flow".into(), Value::String(flow));
                    }
                    if common.network == "xhttp" {
                        if let Some(error) = xhttp_stream_error(out.get("streamSettings").unwrap_or(&Value::Null)) {
                            map.insert("_xhttp_strict_error".into(), Value::String(error.into()));
                        }
                    }
                    profiles.push(ProfileCandidate { profile: map, name, source_outbound: None });
                }
            }
        }
    }

    // Xray accepts direct address/port/id settings alongside legacy vnext.
    if (protocol == "vless" || protocol == "vmess")
        && settings.get("vnext").map(Value::is_array) != Some(true)
    {
        let address = first_value(&settings, &["address"]);
        let port = first_value(&settings, &["port"]);
        let id = first_value(&settings, &["id"]);
        if !address.is_empty() && !port.is_empty() && !id.is_empty() {
            let mut map = common_fields(&[]);
            map.insert("protocol".into(), Value::String(protocol.clone()));
            map.insert("name".into(), Value::String(base_name.clone()));
            map.insert("server".into(), Value::String(address));
            map.insert("serverPort".into(), Value::String(port));
            map.insert("password".into(), Value::String(id));
            let method = if protocol == "vless" {
                let m = first_value(&settings, &["encryption"]);
                if m.is_empty() { "none".into() } else { m }
            } else {
                let m = first_value(&settings, &["security"]);
                if m.is_empty() { "auto".into() } else { m }
            };
            map.insert("method".into(), Value::String(method));
            map.insert(
                "alterId".into(),
                Value::String(if protocol == "vmess" {
                    let aid = first_value(&settings, &["alterId"]);
                    if aid.is_empty() { "0".into() } else { aid }
                } else {
                    "0".into()
                }),
            );
            let flow = first_value(&settings, &["flow"]);
            if !flow.is_empty() {
                map.insert("flow".into(), Value::String(flow));
            }
            profiles.push(ProfileCandidate { profile: map, name: base_name.clone(), source_outbound: None });
        }
    }

    if matches!(protocol.as_str(), "trojan" | "shadowsocks" | "ss" | "socks")
        && settings.get("servers").is_some_and(Value::is_array)
    {
        if let Some(Value::Array(servers)) = settings.get("servers") {
            for server in servers {
                let server = as_object(server);
                let mut map = common_fields(&[]);
                map.insert(
                    "protocol".into(),
                    Value::String(if protocol == "shadowsocks" { "ss".into() } else { protocol.clone() }),
                );
                let name = [
                    first_value(&server, &["email", "name", "remarks"]),
                    base_name.clone(),
                ]
                .into_iter()
                .find(|v| !v.trim().is_empty())
                .unwrap_or_default();
                map.insert("name".into(), Value::String(name.clone()));
                map.insert(
                    "server".into(),
                    Value::String(first_value(&server, &["address", "server", "host"])),
                );
                map.insert(
                    "serverPort".into(),
                    Value::String(first_value(&server, &["port", "serverPort"])),
                );
                map.insert(
                    "password".into(),
                    Value::String(first_value(&server, &["password", "pass", "id", "uuid"])),
                );
                let default_method = if protocol == "shadowsocks" || protocol == "ss" {
                    "aes-128-gcm"
                } else {
                    "none"
                };
                let method = first_value(&server, &["method", "cipher", "security"]);
                map.insert(
                    "method".into(),
                    Value::String(if method.is_empty() { default_method.into() } else { method }),
                );
                let username = {
                    let mut user = first_value(&server, &["username", "user"]);
                    if user.is_empty() {
                        if let Some(Value::Array(users)) = server.get("users") {
                            if let Some(first) = users.first() {
                                let first = as_object(first);
                                user = first_value(&first, &["user"]);
                            }
                        }
                    }
                    user
                };
                if !username.is_empty() {
                    map.insert("username".into(), Value::String(username));
                }
                let pass = {
                    let mut pass = first_value(&server, &["password", "pass"]);
                    if pass.is_empty() {
                        if let Some(Value::Array(users)) = server.get("users") {
                            if let Some(first) = users.first() {
                                let first = as_object(first);
                                pass = first_value(&first, &["pass"]);
                            }
                        }
                    }
                    pass
                };
                let _ = pass; // password already handled above via first_value
                profiles.push(ProfileCandidate { profile: map, name, source_outbound: None });
            }
        }
    }

    // sing-box style shadowsocks node
    if protocol == "shadowsocks" && out.get("type").and_then(Value::as_str) == Some("shadowsocks") {
        let server = first_value(out, &["server"]);
        let server_port = first_value(out, &["server_port"]);
        if !server.is_empty() && !server_port.is_empty() {
            let mut map = Map::new();
            map.insert("protocol".into(), Value::String("ss".into()));
            map.insert("name".into(), Value::String(base_name.clone()));
            map.insert("server".into(), Value::String(server));
            map.insert("serverPort".into(), Value::String(server_port));
            map.insert("password".into(), Value::String(first_value(out, &["password"])));
            map.insert("method".into(), Value::String(first_value(out, &["method"])));
            profiles.push(ProfileCandidate {
                profile: map,
                name: base_name.clone(),
                source_outbound: Some(out.clone()),
            });
        }
    }

    if matches!(protocol.as_str(), "hysteria2" | "hy2" | "hysteria") {
        let mut map = Map::new();
        map.insert("protocol".into(), Value::String("hysteria2".into()));
        map.insert("name".into(), Value::String(base_name.clone()));
        profiles.push(ProfileCandidate {
            profile: map,
            name: base_name.clone(),
            source_outbound: Some(out.clone()),
        });
    }

    if protocol == "anytls" {
        let mut map = Map::new();
        map.insert("protocol".into(), Value::String("anytls".into()));
        map.insert("name".into(), Value::String(base_name.clone()));
        map.insert(
            "server".into(),
            Value::String(first_value(out, &["server", "address"])),
        );
        map.insert(
            "serverPort".into(),
            Value::String(first_value(out, &["server_port", "serverPort"])),
        );
        map.insert("password".into(), Value::String(first_value(out, &["password"])));
        if let Some(tls) = out.get("tls") {
            map.insert("tls".into(), tls.clone());
        }
        profiles.push(ProfileCandidate {
            profile: map,
            name: base_name.clone(),
            source_outbound: Some(out.clone()),
        });
    }

    profiles
}

// ─── JSON flattening (Xray configs, NPV exports, flat objects) ──────────────

fn profile_name(x: &Map<String, Value>, inherited: &str) -> String {
    let name = [
        first_value(x, &["name"]),
        first_value(x, &["remarks"]),
        first_value(x, &["ps"]),
        first_value(x, &["tag"]),
    ]
    .into_iter()
    .find(|v| !v.trim().is_empty())
    .unwrap_or_else(|| inherited.to_string());
    name
}

fn looks_like_flat_profile(x: &Map<String, Value>) -> bool {
    let has_host = !first_value(x, &["server", "add", "address", "serverAddress", "host"]).is_empty();
    let has_port = !first_value(x, &["serverPort", "port"]).is_empty();
    let has_auth = !first_value(
        x,
        &["password", "id", "uuid", "userId", "method", "protocol", "configType"],
    )
    .is_empty();
    has_host && has_port && has_auth
}

fn parse_json_candidates(text: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let trimmed = text.trim_start_matches('\u{feff}').trim();
    if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
        out.push(value);
        return out;
    }
    // Extract complete top-level {...}/[...] spans outside of strings.
    let bytes = trimmed.as_bytes();
    let mut depth = 0usize;
    let mut start: Option<usize> = None;
    let mut in_string = false;
    let mut escaped = false;
    for (i, &b) in bytes.iter().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_string = false;
            }
            continue;
        }
        match b {
            b'"' => in_string = true,
            b'{' | b'[' => {
                if depth == 0 {
                    start = Some(i);
                }
                depth += 1;
            }
            b'}' | b']' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    if let Some(start_index) = start.take() {
                        if let Ok(value) = serde_json::from_str::<Value>(&trimmed[start_index..=i]) {
                            out.push(value);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Extracts complete JSON documents from arbitrary text (direct parse,
/// then top-level `{...}`/`[...]` spans outside strings).
pub fn extract_json_documents(text: &str) -> Vec<Value> {
    parse_json_candidates(text)
}

fn flatten_visit(
    value: &Value,
    inherited_name: &str,
    out: &mut Vec<ProfileCandidate>,
    seen: &mut Vec<*const ()>,
) {
    let Value::Object(x) = value else {
        if let Value::Array(items) = value {
            for item in items {
                flatten_visit(item, inherited_name, out, seen);
            }
        }
        return;
    };
    let ptr = (x as *const Map<String, Value>).cast::<()>();
    if seen.contains(&ptr) {
        return;
    }
    seen.push(ptr);

    let name = profile_name(x, inherited_name);

    // NPV dumps often store the real Xray object as a JSON string.
    let mut embedded_json_parsed = false;
    if let Some(Value::String(v2ray_json)) = x.get("v2rayJson") {
        if !v2ray_json.trim().is_empty() {
            let candidates = parse_json_candidates(v2ray_json);
            embedded_json_parsed = !candidates.is_empty();
            for embedded in &candidates {
                flatten_visit(embedded, &name, out, seen);
            }
        }
    }

    if let Some(Value::Array(outbounds)) = x.get("outbounds") {
        for outbound in outbounds {
            let converted = outbound_to_profiles(outbound, &name);
            if !converted.is_empty() {
                let mut converted = converted;
                for candidate in converted.drain(..) {
                    let cname = if candidate.name.trim().is_empty() {
                        name.clone()
                    } else {
                        candidate.name.clone()
                    };
                    out.push(ProfileCandidate { profile: candidate.profile, name: cname, source_outbound: candidate.source_outbound });
                }
            } else {
                flatten_visit(outbound, &name, out, seen);
            }
        }
    }

    let as_outbound = outbound_to_profiles(value, &name);
    for candidate in as_outbound {
        let cname = if candidate.name.trim().is_empty() {
            name.clone()
        } else {
            candidate.name.clone()
        };
        out.push(ProfileCandidate { profile: candidate.profile, name: cname, source_outbound: candidate.source_outbound });
    }

    if let Some(vp) = x.get("v2rayProfile") {
        if vp.is_object() {
            let vp = as_object(vp);
            let vp_name = [
                first_value(&vp, &["remarks"]),
                first_value(&vp, &["name"]),
                name.clone(),
            ]
            .into_iter()
            .find(|v| !v.trim().is_empty())
            .unwrap_or_default();

            let mut vp_embedded_parsed = false;
            if let Some(Value::String(v2ray_json)) = vp.get("v2rayJson") {
                if !v2ray_json.trim().is_empty() {
                    let candidates = parse_json_candidates(v2ray_json);
                    vp_embedded_parsed = !candidates.is_empty();
                    for embedded in &candidates {
                        flatten_visit(embedded, &vp_name, out, seen);
                    }
                }
            }

            let has_credentials = !first_value(&vp, &["password", "id", "uuid", "userId"]).is_empty();
            if !(vp_embedded_parsed && !has_credentials) {
                out.push(ProfileCandidate {
                    profile: vp,
                    name: vp_name,
                    source_outbound: None,
                });
            }
        }
    }

    // Flat profile objects (NPV exports and hand-made JSON).
    if looks_like_flat_profile(x) {
        let only_embedded_json = embedded_json_parsed
            && first_value(x, &["password", "id", "uuid", "userId"]).is_empty();
        if !only_embedded_json {
            out.push(ProfileCandidate {
                profile: x.clone(),
                name: name.clone(),
                source_outbound: None,
            });
        }
    }

    for (key, child) in x {
        if matches!(key.as_str(), "v2rayProfile" | "lockConfig" | "outbounds" | "streamSettings" | "settings") {
            continue;
        }
        flatten_visit(child, &name, out, seen);
    }
}

/// Flattens arbitrary configuration JSON into profile candidates, mirroring
/// the reference `flattenJSONProfiles` walk order.
pub(crate) fn flatten_json_profiles(value: &Value) -> Vec<ProfileCandidate> {
    let mut out = Vec::new();
    let mut seen = Vec::new();
    flatten_visit(value, "", &mut out, &mut seen);
    out
}

// ─── Normalized profile + protocol detection ────────────────────────────────

#[derive(Clone, Debug, Default)]
#[allow(dead_code)] // config_type/protocol mirror the reference profile
pub(crate) struct NormProfile {
    pub name: String,
    pub host: String,
    pub port: String,
    pub id: String,
    pub username: String,
    pub password: String,
    pub method: String,
    pub alter_id: String,
    pub network: String,
    pub header_type: String,
    pub security: String,
    pub sni: String,
    pub host_header: String,
    pub path: String,
    pub service_name: String,
    pub authority: String,
    pub xhttp_mode: String,
    /// XHTTP `extra` object (only objects survive, like the reference).
    pub xhttp_extra: Value,
    pub flow: String,
    pub fp: String,
    pub public_key: String,
    pub short_id: String,
    pub spider_x: String,
    pub alpn: String,
    pub insecure: bool,
    pub pinned_peer_cert_sha256: String,
    pub verify_peer_cert_by_name: String,
    pub config_type: String,
    pub protocol: String,
}

pub(crate) fn normalized_profile(p: &Map<String, Value>, fallback_name: &str) -> NormProfile {
    let (addr_host, addr_port) = {
        let address = [
            first_value(p, &["address"]),
            first_value(p, &["serverAddress"]),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default();
        split_host_port(&address)
    };
    let stream_like = p
        .get("streamSettings")
        .map(stream_settings_to_profile)
        .unwrap_or_default();
    let network = normalize_network_id(
        &[
            first_value(p, &["network", "net"]),
            stream_like.network.clone(),
            "tcp".to_string(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
    );
    let security = [
        first_value(p, &["security", "streamSecurity", "tls"]),
        stream_like.security.clone(),
        "none".to_string(),
    ]
    .into_iter()
    .find(|v| !v.is_empty())
    .unwrap_or_default();

    let remote_host = [
        first_value(p, &["server", "add", "addressHost"]),
        addr_host.clone(),
        first_value(p, &["host"]),
    ]
    .into_iter()
    .find(|v| !v.is_empty())
    .unwrap_or_default();
    // NPV compatibility: `server` is the remote address; `host` is usually
    // the WebSocket Host header. Only treat `host` as the ws Host header
    // when a real remote address exists and differs.
    let has_remote = !first_value(p, &["server", "add"]).is_empty() || !addr_host.is_empty();
    let host_field = first_value(p, &["host"]);
    let npv_ws_host = if has_remote && !host_field.is_empty() && host_field != remote_host {
        host_field.clone()
    } else {
        String::new()
    };

    NormProfile {
        name: [
            first_value(p, &["remarks", "ps", "name", "tag"]),
            fallback_name.to_string(),
            "NPVT config".to_string(),
        ]
        .into_iter()
        .find(|v| !v.trim().is_empty())
        .unwrap_or_default(),
        host: remote_host,
        port: [
            first_value(p, &["serverPort", "port"]),
            addr_port,
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        id: first_value(p, &["password", "id", "uuid", "userId", "pass"]),
        username: first_value(p, &["username", "user"]),
        password: first_value(p, &["password", "pass"]),
        method: [
            first_value(p, &["method", "securityCipher", "cipher", "scy", "encryption"]),
            "none".to_string(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        alter_id: [
            first_value(p, &["alterId", "aid"]),
            "0".to_string(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        network,
        header_type: [
            first_value(p, &["headerType", "type"]),
            stream_like.header_type.clone(),
            "none".to_string(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        security,
        sni: [
            first_value(p, &["sni", "serverName", "peer"]),
            stream_like.sni.clone(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        host_header: [
            first_value(p, &["hostHeader", "requestHost", "wsHost", "hostName", "headersHost"]),
            stream_like.host_header.clone(),
            npv_ws_host,
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        path: [
            first_value(p, &["path", "requestPath", "wsPath"]),
            stream_like.path.clone(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        service_name: [
            first_value(p, &["serviceName", "grpcServiceName"]),
            stream_like.service_name.clone(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        authority: [
            first_value(p, &["authority", "grpcAuthority"]),
            stream_like.authority.clone(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        xhttp_mode: [
            first_value(p, &["xhttpMode"]),
            stream_like.xhttp_mode.clone(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        xhttp_extra: p
            .get("xhttpExtra")
            .filter(|value| value.is_object())
            .cloned()
            .unwrap_or_else(|| stream_like.xhttp_extra.clone()),
        flow: first_value(p, &["flow"]),
        fp: [
            first_value(p, &["fingerPrint", "fingerprint", "fp"]),
            stream_like.fp.clone(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        public_key: [
            first_value(p, &["publicKey", "pbk"]),
            stream_like.public_key.clone(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        short_id: [
            first_value(p, &["shortId", "shortIds", "sid"]),
            stream_like.short_id.clone(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        spider_x: [
            first_value(p, &["spiderX", "spx"]),
            stream_like.spider_x.clone(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        alpn: [
            first_value(p, &["alpn"]),
            stream_like.alpn.clone(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        insecure: truthy_param(
            &[
                first_value(p, &["insecure", "allowInsecure"]),
                if stream_like.insecure { "1".into() } else { String::new() },
            ]
            .into_iter()
            .find(|v| !v.is_empty())
            .unwrap_or_default(),
        ),
        pinned_peer_cert_sha256: [
            first_value(p, &["pinnedPeerCertSha256", "pcs"]),
            stream_like.pinned_peer_cert_sha256.clone(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        verify_peer_cert_by_name: [
            first_value(p, &["verifyPeerCertByName", "vcn"]),
            stream_like.verify_peer_cert_by_name.clone(),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
        config_type: first_value(p, &["configType"]),
        protocol: first_value(p, &["protocol", "configProtocol", "outboundProtocol"]),
    }
}

pub(crate) fn detect_protocol(p: &Map<String, Value>) -> &'static str {
    let proto = first_value(p, &["protocol", "configProtocol", "outboundProtocol"]).to_ascii_lowercase();
    if proto.contains("vless") {
        return "vless";
    }
    if proto.contains("vmess") {
        return "vmess";
    }
    if proto.contains("trojan") {
        return "trojan";
    }
    if proto.contains("shadow") || proto == "ss" {
        return "ss";
    }
    if proto.contains("socks") {
        return "socks";
    }
    if proto.contains("hysteria") || proto == "hy2" {
        return "hysteria2";
    }
    if let Some(Value::String(v2ray_json)) = p.get("v2rayJson") {
        if !v2ray_json.trim().is_empty() {
            if let Some(first) = parse_json_candidates(v2ray_json).first() {
                let ob = first.get("outbounds").and_then(|o| o.get(0));
                if let Some(protocol) = ob.and_then(|o| o.get("protocol")).and_then(Value::as_str) {
                    match protocol.to_ascii_lowercase().as_str() {
                        "vless" => return "vless",
                        "vmess" => return "vmess",
                        "trojan" => return "trojan",
                        "shadowsocks" => return "ss",
                        "socks" => return "socks",
                        "hysteria2" | "hy2" | "hysteria" => return "hysteria2",
                        _ => {}
                    }
                }
            }
        }
    }
    let ctype = first_value(p, &["configType"]).to_ascii_lowercase();
    match ctype.as_str() {
        "5" => return "vless",
        "6" => return "trojan",
        "3" => return "ss",
        "7" => return "socks",
        "1" => return "vmess",
        _ => {}
    }
    let n = normalized_profile(p, "");
    if !n.username.is_empty() && !n.password.is_empty() && n.id.is_empty() {
        return "socks";
    }
    if !n.method.is_empty() && n.method != "none" && !n.id.is_empty() && !is_uuid(&n.id) {
        return "ss";
    }
    if !n.alter_id.is_empty() && n.alter_id != "0" && is_uuid(&n.id) {
        return "vmess";
    }
    if n.security == "reality" || !n.flow.is_empty() || is_uuid(&n.id) {
        return "vless";
    }
    "vless"
}

// ─── Strict Hysteria2 (sing-box subset) and AnyTLS link builders ────────────

fn hysteria2_port_spec(value: &str) -> Result<String, String> {
    let parts: Vec<&str> = value.split(',').collect();
    if parts.is_empty() || parts.iter().any(|p| p.trim().is_empty()) {
        return Err("invalid Hysteria2 port list".into());
    }
    let mut out = Vec::new();
    for part in parts {
        let part = part.trim();
        let (start, end) = if let Some((a, b)) = part.split_once('-').or_else(|| part.split_once(':')) {
            (a, Some(b))
        } else {
            (part, None)
        };
        let start: u32 = start
            .trim()
            .parse()
            .map_err(|_| "invalid Hysteria2 port range".to_string())?;
        let end: u32 = match end {
            Some(b) => b
                .trim()
                .parse()
                .map_err(|_| "invalid Hysteria2 port range".to_string())?,
            None => start,
        };
        if !(1..=65535).contains(&start) || end > 65535 || start > end {
            return Err("invalid Hysteria2 port range".into());
        }
        out.push(if start == end {
            start.to_string()
        } else {
            format!("{start}-{end}")
        });
    }
    Ok(out.join(","))
}

const HY2_ALLOWED_FIELDS: &[&str] = &[
    "protocol", "type", "tag", "name", "remarks", "server", "server_port", "serverPort",
    "server_ports", "serverPorts", "serverPortRange", "port", "ports", "password", "auth",
    "pass", "tls", "obfs", "obfsPassword", "obfs_password", "sni", "serverName", "peer",
    "insecure", "allowInsecure",
];

fn hysteria2_profile_to_link(
    out: &Map<String, Value>,
    candidate: &Map<String, Value>,
    fallback_name: &str,
) -> Result<String, String> {
    for key in out.keys() {
        if !HY2_ALLOWED_FIELDS.contains(&key.as_str()) {
            return Err(format!(
                "Hysteria2 option {key} has no standard URI mapping; export full JSON"
            ));
        }
    }
    let tls = as_object(out.get("tls").unwrap_or(&Value::Null));
    for (key, value) in &tls {
        if !matches!(key.as_str(), "enabled" | "server_name" | "serverName" | "insecure" | "ech")
            && !is_nullish(value)
        {
            return Err(format!(
                "Hysteria2 TLS option {key} has no standard URI mapping; export full JSON"
            ));
        }
    }
    if tls.get("enabled") == Some(&Value::Bool(false)) {
        return Err("Hysteria2 requires enabled TLS".into());
    }
    let obfs = as_object(out.get("obfs").unwrap_or(&Value::Null));
    if !obfs.is_empty() && obfs.keys().any(|k| !matches!(k.as_str(), "type" | "password")) {
        return Err("Gecko packet size options cannot be exported in Hysteria2 URI; keep JSON".into());
    }
    let obfs_type = first_value(&obfs, &["type"]);
    let obfs_password = [
        first_value(&obfs, &["password"]),
        first_value(out, &["obfsPassword", "obfs_password"]),
    ]
    .into_iter()
    .find(|v| !v.is_empty())
    .unwrap_or_default();
    if !obfs_type.is_empty() && !matches!(obfs_type.as_str(), "salamander" | "gecko") {
        return Err("unsupported Hysteria2 obfs".into());
    }
    if obfs_type.is_empty() && !obfs_password.is_empty() {
        return Err("Hysteria2 obfs-password requires obfs type".into());
    }
    if !tls.get("ech").map(Value::is_null).unwrap_or(true) {
        return Err("Hysteria2 ECH cannot be represented in the URI; keep JSON".into());
    }
    let password = [
        first_value(out, &["password", "auth", "pass"]),
    ]
    .into_iter()
    .find(|v| !v.is_empty())
    .unwrap_or_default();
    if password.is_empty() {
        return Err("Hysteria2 password is missing".into());
    }
    let name = clean_remark_name(
        &[
            first_value(candidate, &["name"]),
            first_value(out, &["name"]),
            first_value(out, &["remarks"]),
            first_value(out, &["tag"]),
            fallback_name.to_string(),
        ]
        .into_iter()
        .find(|v| !v.trim().is_empty())
        .unwrap_or_default(),
        "Hysteria2",
    );
    let mut q: Vec<String> = Vec::new();
    add_param(&mut q, "obfs", &obfs_type);
    add_param(&mut q, "obfs-password", &obfs_password);
    add_param(
        &mut q,
        "sni",
        &[
            first_value(&tls, &["server_name", "serverName"]),
            first_value(out, &["sni", "serverName", "peer"]),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
    );
    let insecure = [
        first_value(&tls, &["insecure"]),
        first_value(out, &["insecure", "allowInsecure"]),
    ]
    .into_iter()
    .find(|v| !v.is_empty())
    .unwrap_or_default();
    if !insecure.is_empty() {
        let value = if truthy_param(&insecure) { "1" } else { "0" };
        q.push(format!("insecure={value}"));
    }
    let host = [
        first_value(out, &["server", "host"]),
    ]
    .into_iter()
    .find(|v| !v.is_empty())
    .unwrap_or_default();
    if host.is_empty() {
        return Err("Hysteria2 server is missing".into());
    }
    let ports_value = [
        first_value(out, &["server_ports", "serverPorts", "ports"]),
        first_value(out, &["serverPortRange", "server_port", "serverPort", "port"]),
        "443".to_string(),
    ]
    .into_iter()
    .find(|v| !v.is_empty())
    .unwrap_or_default();
    let ports = hysteria2_port_spec(&ports_value)?;
    let authority = format!("{}@{}:{}", uri_encode(&password), format_uri_host(&host), ports);
    let query = if q.is_empty() { String::new() } else { format!("?{}", q.join("&")) };
    Ok(format!(
        "hysteria2://{authority}/{query}#{}",
        uri_encode(&name)
    ))
}

fn is_nullish(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(s) => s.is_empty(),
        _ => false,
    }
}

fn anytls_profile_to_link(profile: &Map<String, Value>, fallback_name: &str) -> Result<String, String> {
    let tls = as_object(profile.get("tls").unwrap_or(&Value::Null));
    for key in [
        "idle_session_check_interval",
        "idle_session_timeout",
        "min_idle_session",
        "client_metadata",
    ] {
        if !is_nullish(profile.get(key).unwrap_or(&Value::Null)) {
            return Err(
                "AnyTLS session options are not part of the standard share URI; preserve the full sing-box JSON".into(),
            );
        }
    }
    for key in tls.keys() {
        if !matches!(key.as_str(), "enabled" | "server_name" | "serverName" | "insecure") {
            return Err(
                "AnyTLS advanced TLS options cannot be represented in the standard share URI; preserve JSON".into(),
            );
        }
    }
    let host = [
        first_value(profile, &["server", "host"]),
    ]
    .into_iter()
    .find(|v| !v.is_empty())
    .unwrap_or_default()
    .trim()
    .to_string();
    let port = [
        first_value(profile, &["serverPort", "server_port", "port"]),
        "443".to_string(),
    ]
    .into_iter()
    .find(|v| !v.is_empty())
    .unwrap_or_default();
    let password = [
        first_value(profile, &["password", "auth"]),
    ]
    .into_iter()
    .find(|v| !v.is_empty())
    .unwrap_or_default();
    if host.is_empty() || password.is_empty() || !port.chars().all(|c| c.is_ascii_digit()) {
        return Err("AnyTLS requires a valid host, port and password".into());
    }
    let port_num: u32 = port.parse().unwrap_or(0);
    if !(1..=65535).contains(&port_num) {
        return Err("AnyTLS requires a valid host, port and password".into());
    }
    let mut q = Vec::new();
    add_param(
        &mut q,
        "sni",
        &[
            first_value(&tls, &["server_name", "serverName"]),
            first_value(profile, &["sni"]),
        ]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default(),
    );
    let insecure = [
        first_value(&tls, &["insecure"]),
        first_value(profile, &["insecure"]),
    ]
    .into_iter()
    .find(|v| !v.is_empty())
    .unwrap_or_default();
    if !insecure.is_empty() {
        let value = if truthy_param(&insecure) { "1" } else { "0" };
        q.push(format!("insecure={value}"));
    }
    let name = clean_remark_name(&first_value(profile, &["name", "remarks"]), fallback_name);
    let query = if q.is_empty() { String::new() } else { format!("?{}", q.join("&")) };
    Ok(format!(
        "anytls://{}@{}:{}/{}#{}",
        uri_encode(&password),
        format_uri_host(&host),
        port,
        query,
        uri_encode(&name)
    ))
}

// ─── profile → share link ───────────────────────────────────────────────────

/// The strict sing-box Shadowsocks outbound → SIP002 URI adapter (the
/// reference `shadowsocksOutboundToLink`). Only the verified field set is
/// allowed; SIP003 plugins (`obfs-local`, `v2ray-plugin`) map to the
/// `/?plugin=` parameter, unknown options fail closed.
fn shadowsocks_outbound_to_link(out: &Map<String, Value>, name: &str) -> Result<String, String> {
    const ALLOWED: &[&str] = &[
        "type", "tag", "name", "remarks", "server", "server_port", "method", "password",
        "plugin", "plugin_opts",
    ];
    for key in out.keys() {
        if !ALLOWED.contains(&key.as_str()) {
            return Err("Advanced Shadowsocks options require native sing-box JSON".into());
        }
    }
    let host = first_value(out, &["server"]).trim().to_string();
    let port: u32 = first_value(out, &["server_port"]).trim().parse().unwrap_or(0);
    let method = first_value(out, &["method"]).trim().to_string();
    let password = first_value(out, &["password"]);
    if host.is_empty() || !(1..=65535).contains(&port) || method.is_empty() || password.is_empty() {
        return Err("Incomplete Shadowsocks outbound".into());
    }
    let plugin = first_value(out, &["plugin"]);
    if !plugin.is_empty() && !matches!(plugin.as_str(), "obfs-local" | "v2ray-plugin") {
        return Err("Unsupported SIP003 plugin".into());
    }
    let plugin_opts = first_value(out, &["plugin_opts"]);
    if plugin.is_empty() && !plugin_opts.is_empty() {
        return Err("SIP003 options without plugin".into());
    }
    let user_info = if method.starts_with("2022-") {
        format!("{}:{}", uri_encode(&method), uri_encode(&password))
    } else {
        b64_text_nopad(&format!("{method}:{password}"))
    };
    let path = if plugin.is_empty() {
        String::new()
    } else {
        let joined = if plugin_opts.is_empty() {
            plugin.clone()
        } else {
            format!("{plugin};{plugin_opts}")
        };
        format!("/?plugin={}", uri_encode(&joined))
    };
    Ok(format!(
        "ss://{user_info}@{}:{port}{path}#{}",
        format_uri_host(&host),
        uri_encode(name)
    ))
}

/// Converts one profile object into a standard share link. Returns an
/// error string describing the unsupported mapping (never a lossy link).
pub(crate) fn profile_to_link(profile: &Map<String, Value>, fallback_name: &str) -> Result<String, String> {
    // sing-box Shadowsocks outbounds take the strict native adapter (the
    // reference dispatches on `_sourceOutbound.type === 'shadowsocks'`).
    if let Some(Value::Object(source)) = profile.get("_source_outbound") {
        if source.get("type").and_then(Value::as_str) == Some("shadowsocks") {
            let name = [
                first_value(profile, &["name"]),
                fallback_name.to_string(),
                "Shadowsocks".to_string(),
            ]
            .into_iter()
            .find(|v| !v.trim().is_empty())
            .unwrap_or_default();
            return shadowsocks_outbound_to_link(source, &name);
        }
    }
    // XHTTP candidates that failed the strict streamSettings check never
    // reach the link builder (reference `_sourceStreamSettings` rule).
    if let Some(Value::String(error)) = profile.get("_xhttp_strict_error") {
        return Err(error.clone());
    }
    let explicit = first_value(
        profile,
        &["protocol", "configProtocol", "outboundProtocol"],
    )
    .to_ascii_lowercase();
    if !explicit.is_empty()
        && !matches!(
            explicit.as_str(),
            "vless" | "vmess" | "trojan" | "ss" | "shadowsocks" | "socks" | "hysteria2" | "hy2" | "anytls"
        )
    {
        return Err(format!(
            "Unsupported native protocol {explicit}; keep the original JSON"
        ));
    }
    if explicit == "hysteria2" || explicit == "hy2" {
        // Hysteria2 candidates carry the source outbound (strict field set).
        let source = profile
            .get("_source_outbound")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_else(|| profile.clone());
        return hysteria2_profile_to_link(&source, profile, fallback_name);
    }
    if explicit == "anytls" {
        return anytls_profile_to_link(profile, fallback_name);
    }

    let n = normalized_profile(profile, fallback_name);
    if n.host.is_empty() || n.port.is_empty() {
        return Err("missing host/port".into());
    }
    let protocol = detect_protocol(profile);
    let tag = uri_encode(&n.name);
    match protocol {
        "hysteria2" => {
            let source = profile
                .get("_source_outbound")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_else(|| profile.clone());
            hysteria2_profile_to_link(&source, profile, fallback_name)
        }
        "vless" => {
            if n.id.is_empty() {
                return Err("missing UUID/password".into());
            }
            let mut q = Vec::new();
            add_param(&mut q, "type", if n.network.is_empty() { "tcp" } else { &n.network });
            let encryption = if !n.method.is_empty() && n.method != "none" && n.method != "auto" {
                n.method.clone()
            } else {
                "none".to_string()
            };
            add_param(&mut q, "encryption", &encryption);
            add_param(&mut q, "security", if n.security.is_empty() { "none" } else { &n.security });
            if !n.header_type.is_empty() && n.header_type != "none" {
                add_param(&mut q, "headerType", &n.header_type);
            }
            add_param(&mut q, "flow", &n.flow);
            add_param(&mut q, "sni", &n.sni);
            add_param(&mut q, "fp", &n.fp);
            add_param(&mut q, "pbk", &n.public_key);
            add_param(&mut q, "sid", &n.short_id);
            add_param(&mut q, "spx", &n.spider_x);
            add_param(&mut q, "alpn", &n.alpn);
            if !n.host_header.is_empty()
                && matches!(n.network.as_str(), "ws" | "httpupgrade" | "splithttp" | "xhttp")
            {
                add_param(&mut q, "host", &n.host_header);
            }
            if n.network == "xhttp" {
                add_param(&mut q, "mode", &n.xhttp_mode);
                if n.xhttp_extra.is_object() {
                    let encoded = serde_json::to_string(&n.xhttp_extra).unwrap_or_default();
                    add_param(&mut q, "extra", &encoded);
                }
            }
            add_param(&mut q, "path", &n.path);
            if !n.service_name.is_empty() || n.network == "grpc" {
                add_param(&mut q, "serviceName", &n.service_name);
            }
            if !n.authority.is_empty() && n.network == "grpc" {
                add_param(&mut q, "authority", &n.authority);
            }
            if n.insecure {
                q.push("allowInsecure=1".into());
            }
            add_param(&mut q, "pcs", &n.pinned_peer_cert_sha256);
            add_param(&mut q, "vcn", &n.verify_peer_cert_by_name);
            let query = if q.is_empty() { String::new() } else { format!("?{}", q.join("&")) };
            Ok(format!(
                "vless://{}@{}:{}{}#{}",
                uri_encode(&n.id),
                format_uri_host(&n.host),
                n.port,
                query,
                tag
            ))
        }
        "vmess" => {
            if n.id.is_empty() {
                return Err("missing UUID/password".into());
            }
            let mut obj = Map::new();
            obj.insert("v".into(), Value::String("2".into()));
            obj.insert("ps".into(), Value::String(n.name.clone()));
            obj.insert("add".into(), Value::String(n.host.clone()));
            obj.insert("port".into(), Value::String(n.port.clone()));
            obj.insert("id".into(), Value::String(n.id.clone()));
            obj.insert("aid".into(), Value::String(if n.alter_id.is_empty() { "0".into() } else { n.alter_id.clone() }));
            obj.insert(
                "scy".into(),
                Value::String(if !n.method.is_empty() && n.method != "none" {
                    n.method.clone()
                } else {
                    "auto".into()
                }),
            );
            obj.insert("net".into(), Value::String(if n.network.is_empty() { "tcp".into() } else { n.network.clone() }));
            obj.insert("type".into(), Value::String(if n.header_type.is_empty() { "none".into() } else { n.header_type.clone() }));
            obj.insert("host".into(), Value::String(n.host_header.clone()));
            obj.insert(
                "path".into(),
                Value::String(if !n.path.is_empty() {
                    n.path.clone()
                } else {
                    n.service_name.clone()
                }),
            );
            obj.insert(
                "tls".into(),
                Value::String(if !n.security.is_empty() && n.security != "none" {
                    n.security.clone()
                } else {
                    String::new()
                }),
            );
            obj.insert("sni".into(), Value::String(n.sni.clone()));
            obj.insert("fp".into(), Value::String(n.fp.clone()));
            obj.insert("alpn".into(), Value::String(n.alpn.clone()));
            obj.insert(
                "insecure".into(),
                Value::String(if n.insecure { "1".into() } else { "0".into() }),
            );
            if !n.pinned_peer_cert_sha256.is_empty() {
                obj.insert("pcs".into(), Value::String(n.pinned_peer_cert_sha256.clone()));
            }
            if !n.verify_peer_cert_by_name.is_empty() {
                obj.insert("vcn".into(), Value::String(n.verify_peer_cert_by_name.clone()));
            }
            let compact = serde_json::to_string(&Value::Object(obj)).unwrap_or_default();
            Ok(format!("vmess://{}", b64_text_nopad(&compact)))
        }
        "trojan" => {
            if n.id.is_empty() {
                return Err("missing password".into());
            }
            let mut q = Vec::new();
            add_param(&mut q, "type", if n.network.is_empty() { "tcp" } else { &n.network });
            add_param(
                &mut q,
                "security",
                if !n.security.is_empty() && n.security != "none" {
                    &n.security
                } else {
                    "tls"
                },
            );
            add_param(&mut q, "sni", &n.sni);
            add_param(&mut q, "fp", &n.fp);
            if !n.host_header.is_empty()
                && matches!(n.network.as_str(), "ws" | "httpupgrade" | "splithttp")
            {
                add_param(&mut q, "host", &n.host_header);
            }
            add_param(&mut q, "path", &n.path);
            add_param(&mut q, "alpn", &n.alpn);
            // gRPC service names are connection-critical: emit them for
            // trojan gRPC exactly like the VLESS branch (master prompt §6).
            if !n.service_name.is_empty() || n.network == "grpc" {
                add_param(&mut q, "serviceName", &n.service_name);
            }
            if !n.authority.is_empty() && n.network == "grpc" {
                add_param(&mut q, "authority", &n.authority);
            }
            if n.insecure {
                q.push("allowInsecure=1".into());
            }
            add_param(&mut q, "pcs", &n.pinned_peer_cert_sha256);
            add_param(&mut q, "vcn", &n.verify_peer_cert_by_name);
            let query = if q.is_empty() { String::new() } else { format!("?{}", q.join("&")) };
            Ok(format!(
                "trojan://{}@{}:{}{}#{}",
                uri_encode(&n.id),
                format_uri_host(&n.host),
                n.port,
                query,
                tag
            ))
        }
        "ss" => {
            if n.id.is_empty() {
                return Err("missing Shadowsocks password".into());
            }
            let method = if !n.method.is_empty() && n.method != "none" {
                n.method.clone()
            } else {
                "aes-128-gcm".to_string()
            };
            let user_info = if method.starts_with("2022-") {
                format!("{}:{}", uri_encode(&method), uri_encode(&n.id))
            } else {
                b64_text_nopad(&format!("{method}:{}", n.id))
            };
            Ok(format!(
                "ss://{}@{}:{}#{}",
                user_info,
                format_uri_host(&n.host),
                n.port,
                tag
            ))
        }
        "socks" => {
            let auth = if !n.username.is_empty() && !n.password.is_empty() {
                format!("{}:{}@", uri_encode(&n.username), uri_encode(&n.password))
            } else {
                String::new()
            };
            Ok(format!(
                "socks://{}{}:{}#{}",
                auth,
                format_uri_host(&n.host),
                n.port,
                tag
            ))
        }
        other => Err(format!("unknown protocol {other}")),
    }
}

// ─── public API used by the configs pipeline ────────────────────────────────

/// Outcome of converting one JSON document to links.
pub struct JsonToLinks {
    pub links: Vec<String>,
    pub errors: Vec<String>,
    pub profiles: usize,
}

/// Converts a parsed JSON document (Xray config, NPV export, sing-box
/// outbounds, flat profile, …) into verified share links.
pub fn convert_json_to_links(value: &Value, source_name: &str) -> JsonToLinks {
    let mut links = Vec::new();
    let mut errors = Vec::new();
    let supported = [
        "vless", "vmess", "trojan", "shadowsocks", "ss", "socks", "hysteria2", "hy2", "hysteria",
        "tuic", "anytls",
    ];
    let configs: Vec<&Value> = match value {
        Value::Array(items) => items.iter().collect(),
        other => vec![other],
    };
    for config in &configs {
        let Some(Value::Array(outbounds)) = config.get("outbounds") else {
            continue;
        };
        for outbound in outbounds {
            let Some(outbound) = outbound.as_object() else { continue };
            if !outbound.contains_key("server") || !outbound.contains_key("server_port") {
                continue;
            }
            let node_type = first_value(outbound, &["type", "protocol"]).to_ascii_lowercase();
            if !node_type.is_empty() && !supported.contains(&node_type.as_str()) {
                errors.push(format!(
                    "Unsupported native protocol {node_type}; keep the original JSON, no safe share URI mapping"
                ));
            }
        }
    }

    let candidates = flatten_json_profiles(value);
    if candidates.is_empty() {
        return JsonToLinks { links, errors, profiles: 0 };
    }
    for candidate in &candidates {
        let mut profile = candidate.profile.clone();
        if let Some(source) = &candidate.source_outbound {
            profile.insert("_source_outbound".into(), Value::Object(source.clone()));
        }
        match profile_to_link(&profile, &candidate.name) {
            Ok(link) => links.push(link),
            Err(error) => errors.push(format!(
                "{}: {error}",
                if candidate.name.trim().is_empty() {
                    source_name.to_string()
                } else {
                    candidate.name.clone()
                }
            )),
        }
    }
    JsonToLinks { links, errors, profiles: candidates.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn vless_reality_profile_builds_full_link() {
        let profile = json!({
            "configVersion": 4,
            "configType": 5,
            "remarks": "Reality Node",
            "server": "reality.example.com",
            "serverPort": "443",
            "password": "2b95e7d6-4d3c-4b8f-9e0f-6a7b8c9d0e1f",
            "network": "tcp",
            "security": "reality",
            "sni": "www.microsoft.com",
            "fingerPrint": "chrome",
            "publicKey": "pbk_value_123",
            "shortId": "abcd1234",
            "spiderX": "/spider",
            "flow": "xtls-rprx-vision"
        });
        let map = profile.as_object().unwrap();
        let link = profile_to_link(map, "").unwrap();
        assert!(link.starts_with("vless://2b95e7d6-4d3c-4b8f-9e0f-6a7b8c9d0e1f@reality.example.com:443?"));
        assert!(link.contains("security=reality"));
        assert!(link.contains("pbk=pbk_value_123"));
        assert!(link.contains("sid=abcd1234"));
        assert!(link.contains("spx=%2Fspider"));
        assert!(link.contains("sni=www.microsoft.com"));
        assert!(link.contains("fp=chrome"));
        assert!(link.contains("flow=xtls-rprx-vision"));
        assert!(link.ends_with("#Reality%20Node"));
    }

    #[test]
    fn vmess_profile_builds_base64_link() {
        let profile = json!({
            "configType": 1,
            "remarks": "vm",
            "server": "vm.example.com",
            "serverPort": "8443",
            "password": "11111111-2222-3333-4444-555555555555",
            "method": "auto",
            "alterId": "0",
            "network": "ws",
            "host": "cdn.example.com",
            "path": "/ws",
            "security": "tls",
            "sni": "vm.example.com"
        });
        let link = profile_to_link(profile.as_object().unwrap(), "").unwrap();
        assert!(link.starts_with("vmess://"));
        let payload = &link["vmess://".len()..];
        let decoded = b64_decode(payload).expect("valid base64");
        let text = String::from_utf8(decoded).unwrap();
        let obj: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(obj["add"], "vm.example.com");
        assert_eq!(obj["port"], "8443");
        assert_eq!(obj["net"], "ws");
        assert_eq!(obj["host"], "cdn.example.com");
        assert_eq!(obj["path"], "/ws");
        assert_eq!(obj["tls"], "tls");
        assert_eq!(obj["id"], "11111111-2222-3333-4444-555555555555");
    }

    #[test]
    fn xray_outbounds_convert_with_stream_settings() {
        let config = json!({
            "outbounds": [
                {
                    "tag": "proxy",
                    "protocol": "vless",
                    "settings": { "vnext": [ { "address": "x.example.com", "port": 443,
                        "users": [ { "id": "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee", "encryption": "none", "flow": "xtls-rprx-vision" } ] } ] },
                    "streamSettings": {
                        "network": "ws",
                        "security": "tls",
                        "wsSettings": { "path": "/path1", "headers": { "Host": "host1.example.com" } },
                        "tlsSettings": { "serverName": "sni1.example.com", "alpn": ["h2", "http/1.1"] }
                    }
                }
            ]
        });
        let result = convert_json_to_links(&config, "xray");
        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(result.links.len(), 1);
        let link = &result.links[0];
        assert!(link.contains("type=ws"));
        assert!(link.contains("security=tls"));
        assert!(link.contains("path=%2Fpath1"));
        assert!(link.contains("host=host1.example.com"));
        assert!(link.contains("sni=sni1.example.com"));
        assert!(link.contains("alpn=h2%2Chttp%2F1.1"));
        assert!(link.contains("flow=xtls-rprx-vision"));
    }

    #[test]
    fn npv_ws_host_field_becomes_host_param_not_server() {
        // Real NPV exports: `server` is the remote, `host` is the WS Host.
        let profile = json!({
            "configType": 5,
            "remarks": "npv-ws",
            "server": "remote.example.com",
            "serverPort": "2053",
            "password": "12345678-1234-1234-1234-123456789012",
            "network": "ws",
            "host": "ws-host.example.com",
            "path": "/npv",
            "security": "tls",
            "sni": "s.example.com"
        });
        let link = profile_to_link(profile.as_object().unwrap(), "").unwrap();
        assert!(link.contains("@remote.example.com:2053"));
        assert!(link.contains("host=ws-host.example.com"));
    }

    #[test]
    fn trojan_and_socks_and_ss_profiles_convert() {
        let trojan = json!({
            "configType": 6, "remarks": "tj", "server": "t.example.com", "serverPort": "443",
            "password": "secret-pass", "network": "tcp", "security": "tls", "sni": "t.example.com"
        });
        let link = profile_to_link(trojan.as_object().unwrap(), "").unwrap();
        assert!(link.starts_with("trojan://secret-pass@t.example.com:443?"));
        assert!(link.contains("security=tls"));

        let ss = json!({
            "configType": 3, "remarks": "ss", "server": "s.example.com", "serverPort": "8388",
            "password": "ss-pass", "method": "chacha20-ietf-poly1305"
        });
        let link = profile_to_link(ss.as_object().unwrap(), "").unwrap();
        assert!(link.starts_with("ss://"));
        assert!(link.contains("@s.example.com:8388#ss"));

        let socks = json!({
            "protocol": "socks", "name": "sk", "server": "k.example.com", "serverPort": "1080",
            "username": "user1", "password": "pass1"
        });
        let link = profile_to_link(socks.as_object().unwrap(), "").unwrap();
        assert_eq!(link, "socks://user1:pass1@k.example.com:1080#sk");
    }

    #[test]
    fn unsupported_protocol_fails_closed() {
        let profile = json!({
            "protocol": "snell", "name": "x", "server": "a.example.com", "serverPort": "443",
            "password": "p"
        });
        assert!(profile_to_link(profile.as_object().unwrap(), "").is_err());
    }

    #[test]
    fn anytls_outbound_converts_and_rejects_advanced_fields() {
        let outbound = json!({
            "type": "anytls", "tag": "proxy", "server": "a.example.com", "server_port": 443,
            "password": "pw", "tls": { "enabled": true, "server_name": "a.example.com" }
        });
        let link = anytls_profile_to_link(outbound.as_object().unwrap(), "anytls").unwrap();
        assert!(link.starts_with("anytls://pw@a.example.com:443/?sni=a.example.com#"));
        let advanced = json!({
            "type": "anytls", "server": "a.example.com", "server_port": 443, "password": "pw",
            "tls": { "enabled": true }, "idle_session_timeout": 30
        });
        assert!(anytls_profile_to_link(advanced.as_object().unwrap(), "").is_err());
    }

    #[test]
    fn hysteria2_outbound_converts_strictly() {
        let outbound = json!({
            "type": "hysteria2", "tag": "proxy", "name": "hy2 node", "server": "h.example.com",
            "server_port": 8443, "password": "pw", "tls": { "enabled": true, "server_name": "h.example.com" }
        });
        let result = convert_json_to_links(&json!({ "outbounds": [outbound] }), "");
        assert_eq!(result.links.len(), 1, "{:?}", result.errors);
        let link = &result.links[0];
        assert!(link.starts_with("hysteria2://pw@h.example.com:8443/?"));
        assert!(link.contains("sni=h.example.com"));
        assert!(link.ends_with("#hy2%20node"));
        // Unknown fields must be rejected, not dropped.
        let bad = json!({
            "outbounds": [ { "type": "hysteria2", "server": "h.example.com", "server_port": 8443,
                "password": "pw", "up_mbps": 100 } ]
        });
        let result = convert_json_to_links(&bad, "");
        assert!(result.links.is_empty());
        assert!(result.errors[0].contains("no standard URI mapping"));
    }

    #[test]
    fn hysteria2_generic_tag_names_the_node_after_the_protocol() {
        // Reference rule: a generic sing-box tag ("proxy") never becomes the
        // node name — the protocol fallback (HYSTERIA2) is used instead.
        let config = json!({
            "outbounds": [
                { "type": "hysteria2", "tag": "proxy", "server": "h.example.com",
                  "server_port": 8443, "password": "hpw",
                  "tls": { "enabled": true, "server_name": "h.example.com" } },
                { "type": "hysteria2", "tag": "my-hy2", "server": "h2.example.com",
                  "server_port": 8443, "password": "hpw2",
                  "tls": { "enabled": true, "server_name": "h2.example.com" } }
            ]
        });
        let result = convert_json_to_links(&config, "hy2");
        assert_eq!(result.links.len(), 2, "{:?}", result.errors);
        assert!(result.links[0].ends_with("#HYSTERIA2"), "{}", result.links[0]);
        assert!(result.links[1].ends_with("#my-hy2"), "{}", result.links[1]);
    }

    #[test]
    fn singbox_shadowsocks_outbound_maps_plugin_and_rejects_advanced() {
        // SIP003 plugin + options ride the /?plugin= parameter.
        let config = json!({
            "outbounds": [ { "type": "shadowsocks", "tag": "proxy", "server": "ss2.example.com",
                "server_port": 8388, "method": "aes-256-gcm", "password": "ssp2",
                "plugin": "obfs-local", "plugin_opts": "obfs=http;obfs-host=ss2.example.com" } ]
        });
        let result = convert_json_to_links(&config, "ss");
        assert_eq!(result.links.len(), 1, "{:?}", result.errors);
        assert_eq!(
            result.links[0],
            "ss://YWVzLTI1Ni1nY206c3NwMg@ss2.example.com:8388/?plugin=obfs-local%3Bobfs%3Dhttp%3Bobfs-host%3Dss2.example.com#SHADOWSOCKS"
        );
        // Unknown sing-box fields fail closed instead of being dropped.
        let advanced = json!({
            "outbounds": [ { "type": "shadowsocks", "tag": "proxy", "server": "ss3.example.com",
                "server_port": 8388, "method": "aes-256-gcm", "password": "ssp3", "network": "tcp" } ]
        });
        let result = convert_json_to_links(&advanced, "ss");
        assert!(result.links.is_empty());
        assert!(result.errors[0].contains("Advanced Shadowsocks options"));
    }

    #[test]
    fn vless_xhttp_emits_mode_and_extra_and_enforces_stream_limits() {
        let config = json!({
            "outbounds": [ { "tag": "proxy", "protocol": "vless",
                "settings": { "vnext": [ { "address": "xh.example.com", "port": 443,
                    "users": [ { "id": "aaaaaaaa-bbbb-4bbb-8bbb-cccccccccccc", "encryption": "none" } ] } ] },
                "streamSettings": { "network": "xhttp", "security": "tls",
                    "xhttpSettings": { "path": "/xh", "mode": "auto", "extra": { "noGRPCHeader": true } } } } ]
        });
        let result = convert_json_to_links(&config, "xh");
        assert_eq!(result.links.len(), 1, "{:?}", result.errors);
        let link = &result.links[0];
        assert!(link.contains("type=xhttp"));
        assert!(link.contains("mode=auto"));
        assert!(link.contains("extra=%7B%22noGRPCHeader%22%3Atrue%7D"), "{link}");
        // A streamSettings field XHTTP cannot represent verbatim fails closed.
        let bad = json!({
            "outbounds": [ { "tag": "proxy", "protocol": "vless",
                "settings": { "vnext": [ { "address": "xh2.example.com", "port": 443,
                    "users": [ { "id": "aaaaaaaa-bbbb-4bbb-8bbb-cccccccccccc", "encryption": "none" } ] } ] },
                "streamSettings": { "network": "xhttp", "security": "tls", "wsSettings": { "path": "/w" },
                    "xhttpSettings": { "path": "/xh", "mode": "auto" } } } ]
        });
        let result = convert_json_to_links(&bad, "xh");
        assert!(result.links.is_empty());
        assert!(result.errors[0].contains("XHTTP extra transport settings"));
    }

    #[test]
    fn embedded_v2ray_json_is_flattened() {
        let wrapper = json!({
            "name": "wrapped",
            "address": "ignored.example.com:1",
            "type": "V2RAY",
            "v2rayProfile": {
                "configType": 5,
                "remarks": "inner",
                "server": "inner.example.com",
                "serverPort": "443",
                "password": "99999999-8888-7777-6666-555555555555",
                "v2rayJson": "",
                "persistJson": true
            }
        });
        let result = convert_json_to_links(&wrapper, "wrapped");
        assert_eq!(result.links.len(), 1);
        assert!(result.links[0].contains("@inner.example.com:443"));
        assert!(result.links[0].contains("#inner"));
    }

    #[test]
    fn grpc_profile_keeps_service_name() {
        let profile = json!({
            "configType": 5, "remarks": "grpc-node", "server": "g.example.com", "serverPort": "443",
            "password": "abcdefab-cdef-abcd-efab-cdefabcdefab", "network": "grpc",
            "serviceName": "GunService", "security": "tls", "sni": "g.example.com"
        });
        let link = profile_to_link(profile.as_object().unwrap(), "").unwrap();
        assert!(link.contains("type=grpc"));
        assert!(link.contains("serviceName=GunService"));
    }

    #[test]
    fn detect_protocol_config_type_mapping() {
        for (ctype, expected) in [("1", "vmess"), ("3", "ss"), ("5", "vless"), ("6", "trojan"), ("7", "socks")] {
            let profile = json!({ "configType": ctype, "server": "a.example.com", "serverPort": "443", "password": "p" });
            assert_eq!(detect_protocol(profile.as_object().unwrap()), expected, "configType {ctype}");
        }
    }
}
