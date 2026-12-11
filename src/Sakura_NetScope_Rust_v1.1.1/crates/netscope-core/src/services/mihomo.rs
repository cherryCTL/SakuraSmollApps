//! Restricted Mihomo / Clash YAML and native-JSON node support.
//!
//! Ported from the verified restricted parser of the MIT-licensed NPVT
//! terminal converter reference (https://github.com/TheLouisMahdi/
//! npvt-terminal-converter, Copyright (c) 2026 Mahdi Gh). The subset is
//! deliberately narrow: plain nested maps, sequences, quoted/unquoted
//! scalars and simple inline arrays. Anchors, aliases, merge keys, tags,
//! folded/literal blocks and templates are rejected, never guessed.
//!
//! Only VLESS / VMess / Trojan / Shadowsocks nodes with plain TCP or
//! simple WebSocket (+ TLS fields) map to share links — exactly the
//! verified basic adapter of the reference. Everything else fails with a
//! reason and keeps its original representation.

use serde_json::{Map, Value};

use super::npv_profile;

/// Node types recognised as Mihomo proxies (reference
/// `NATIVE_MIHOMO_TYPES`).
pub const NATIVE_MIHOMO_TYPES: &[&str] = &[
    "snell", "trusttunnel", "shadowquic", "mieru", "wireguard", "ss", "vmess", "vless",
    "trojan", "anytls", "hysteria2", "tuic", "http", "socks5",
];

// ─── restricted YAML subset parser ──────────────────────────────────────────

fn strip_comment(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut quote: Option<char> = None;
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        if let Some(q) = quote {
            if q == '"' && ch == '\\' {
                i += 2;
                continue;
            }
            if ch == q {
                if ch == '\'' && chars.get(i + 1) == Some(&'\'') {
                    i += 2;
                    continue;
                }
                quote = None;
            }
        } else if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if ch == '#' && (i == 0 || chars[i - 1].is_whitespace()) {
            let kept: String = chars[..i].iter().collect();
            return kept.trim_end().to_string();
        }
        i += 1;
    }
    line.trim_end().to_string()
}

fn parse_scalar(raw: &str) -> Result<Value, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Ok(Value::String(String::new()));
    }
    if text.starts_with('"') {
        return serde_json::from_str(text)
            .map_err(|_| "Invalid YAML quoted scalar".to_string());
    }
    if text.starts_with('\'') {
        if !text.ends_with('\'') || text.len() < 2 {
            return Err("Unterminated YAML single quote".into());
        }
        return Ok(Value::String(text[1..text.len() - 1].replace("''", "'")));
    }
    if text.starts_with(['!', '&', '*']) || text.starts_with(['>', '|']) {
        return Err("YAML tags, anchors and block scalars require a full YAML parser".into());
    }
    if text.starts_with('[') && text.ends_with(']') {
        let inner = text[1..text.len() - 1].trim();
        if inner.is_empty() {
            return Ok(Value::Array(Vec::new()));
        }
        let mut items = Vec::new();
        for part in split_inline(inner)? {
            items.push(parse_scalar(&part)?);
        }
        return Ok(Value::Array(items));
    }
    if text.starts_with('{') && text.ends_with('}') {
        let inner = text[1..text.len() - 1].trim();
        let mut map = Map::new();
        if !inner.is_empty() {
            for pair in split_inline(inner)? {
                let (key_raw, value_raw) = pair
                    .split_once(':')
                    .ok_or_else(|| "Invalid YAML inline object".to_string())?;
                let key = parse_scalar(key_raw)?
                    .as_str()
                    .ok_or("Unsupported YAML map key")?
                    .to_string();
                if map.contains_key(&key)
                    || matches!(key.as_str(), "__proto__" | "constructor" | "prototype")
                {
                    return Err("Unsafe or duplicate YAML key".into());
                }
                map.insert(key, parse_scalar(value_raw)?);
            }
        }
        return Ok(Value::Object(map));
    }
    match text {
        "true" => return Ok(Value::Bool(true)),
        "false" => return Ok(Value::Bool(false)),
        "null" | "~" => return Ok(Value::Null),
        _ => {}
    }
    let number_ok = {
        let body = text.strip_prefix('-').unwrap_or(text);
        let digits_ok = match body.split_once('.') {
            Some((int, frac)) => {
                is_yaml_int(int) && !frac.is_empty() && frac.bytes().all(|b| b.is_ascii_digit())
            }
            None => is_yaml_int(body),
        };
        digits_ok
    };
    if number_ok {
        if let Ok(number) = text.parse::<i64>() {
            return Ok(Value::Number(number.into()));
        }
        if let Ok(number) = text.parse::<f64>() {
            if let Some(number) = serde_json::Number::from_f64(number) {
                return Ok(Value::Number(number));
            }
        }
    }
    Ok(Value::String(text.to_string()))
}

fn is_yaml_int(text: &str) -> bool {
    if text == "0" {
        return true;
    }
    !text.is_empty()
        && text.starts_with(|c: char| c.is_ascii_digit() && c != '0')
        && text.bytes().all(|b| b.is_ascii_digit())
}

/// Splits a top-level comma list respecting quotes and nested brackets.
fn split_inline(text: &str) -> Result<Vec<String>, String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;
    let mut in_single = false;
    let mut in_double = false;
    for c in text.chars() {
        match c {
            '\'' if !in_double => {
                in_single = !in_single;
                current.push(c);
            }
            '"' if !in_single => {
                in_double = !in_double;
                current.push(c);
            }
            '[' | '{' if !in_single && !in_double => {
                depth += 1;
                current.push(c);
            }
            ']' | '}' if !in_single && !in_double => {
                depth = depth.saturating_sub(1);
                current.push(c);
            }
            ',' if depth == 0 && !in_single && !in_double => {
                parts.push(current.clone());
                current.clear();
            }
            _ => current.push(c),
        }
    }
    if in_single || in_double || depth != 0 {
        return Err("Unbalanced inline YAML".into());
    }
    parts.push(current);
    Ok(parts)
}

#[derive(Clone)]
struct YamlToken {
    indent: usize,
    body: String,
    line: usize,
}

/// Parses the supported YAML subset into JSON values. Rejects tabs used
/// for indentation, directives, tags, anchors and aliases.
pub fn parse_mihomo_yaml(input: &str) -> Result<Value, String> {
    let text = input.trim_start_matches('\u{feff}');
    if text.len() > 1_000_000 {
        return Err("YAML exceeds 1 MB input limit".into());
    }
    if text.trim_start().starts_with('{') || text.trim_start().starts_with('[') {
        if let Ok(value) = serde_json::from_str(text.trim_start()) {
            return Ok(value);
        }
    }
    let mut tokens: Vec<YamlToken> = Vec::new();
    for (n, line) in text.split(['\n', '\r']).enumerate() {
        let leading = &line[..line.find(|c: char| !c.is_whitespace()).unwrap_or(line.len())];
        if leading.contains('\t') {
            return Err("YAML indentation cannot contain tabs".into());
        }
        let body = strip_comment(line);
        let trimmed = body.trim();
        if trimmed.is_empty() || trimmed == "---" || trimmed == "..." {
            continue;
        }
        let first = trimmed.chars().next().unwrap_or(' ');
        if matches!(first, '%' | '!' | '&' | '*') {
            return Err(format!(
                "Unsupported YAML directive, tag or alias at line {}",
                n + 1
            ));
        }
        tokens.push(YamlToken {
            indent: body.len() - body.trim_start().len(),
            body: trimmed.to_string(),
            line: n + 1,
        });
    }
    if tokens.is_empty() {
        return Err("Empty YAML".into());
    }
    let mut pos = 0usize;
    let root_indent = tokens[0].indent;
    let value = parse_block(&mut tokens, &mut pos, root_indent)?;
    if pos != tokens.len() {
        return Err(format!(
            "Unsupported YAML document structure at line {}",
            tokens[pos].line
        ));
    }
    Ok(value)
}

fn parse_block(tokens: &mut Vec<YamlToken>, pos: &mut usize, indent: usize) -> Result<Value, String> {
    if *pos >= tokens.len() || tokens[*pos].indent != indent {
        return Err("Unexpected YAML indentation".into());
    }
    let is_list = tokens[*pos].body.starts_with('-')
        && (tokens[*pos].body.len() == 1 || tokens[*pos].body.as_bytes()[1].is_ascii_whitespace());
    let mut list_out: Vec<Value> = Vec::new();
    let mut map_out: Map<String, Value> = Map::new();
    while *pos < tokens.len() && tokens[*pos].indent == indent {
        if is_list
            && !(tokens[*pos].body.starts_with('-')
                && (tokens[*pos].body.len() == 1
                    || tokens[*pos].body.as_bytes()[1].is_ascii_whitespace()))
        {
            break;
        }
        let token = tokens[*pos].clone();
        *pos += 1;
        if is_list {
            let body = token.body[1..].trim();
            if body.is_empty() {
                if *pos >= tokens.len() || tokens[*pos].indent <= indent {
                    return Err("Missing YAML list entry".into());
                }
                let child_indent = tokens[*pos].indent;
                list_out.push(parse_block(tokens, pos, child_indent)?);
            } else if body.contains(':')
                && !body.starts_with('"')
                && !body.starts_with('\'')
            {
                // Inline map start: splice the remainder back into the
                // stream at indent+2, exactly like the reference parser.
                tokens.insert(
                    *pos,
                    YamlToken {
                        indent: indent + 2,
                        body: body.to_string(),
                        line: token.line,
                    },
                );
                list_out.push(parse_block(tokens, pos, indent + 2)?);
            } else {
                list_out.push(parse_scalar(body)?);
                if *pos < tokens.len() && tokens[*pos].indent > indent {
                    return Err(format!(
                        "Unexpected nested YAML scalar at line {}",
                        tokens[*pos].line
                    ));
                }
            }
        } else {
            let (key_raw, _value_raw) = token
                .body
                .split_once(':')
                .ok_or_else(|| format!("Expected YAML mapping at line {}", token.line))?;
            let key = parse_scalar(key_raw)?
                .as_str()
                .ok_or_else(|| "Unsupported YAML key".to_string())?
                .to_string();
            if matches!(key.as_str(), "__proto__" | "constructor" | "prototype")
                || map_out.contains_key(&key)
            {
                return Err(format!("Duplicate or unsafe YAML key {key}"));
            }
            let after_colon = token.body[key_raw.len() + 1..].trim();
            if !after_colon.is_empty() {
                map_out.insert(key, parse_scalar(after_colon)?);
            } else if *pos < tokens.len()
                && (tokens[*pos].indent > indent
                    || (tokens[*pos].indent == indent && tokens[*pos].body.starts_with('-')))
            {
                let child_indent = tokens[*pos].indent;
                map_out.insert(key, parse_block(tokens, pos, child_indent)?);
            } else {
                map_out.insert(key, Value::Null);
            }
        }
    }
    if *pos < tokens.len() && tokens[*pos].indent > indent {
        return Err(format!(
            "Unexpected YAML indentation at line {}",
            tokens[*pos].line
        ));
    }
    Ok(if is_list {
        Value::Array(list_out)
    } else {
        Value::Object(map_out)
    })
}

// ─── node validation and link mapping ───────────────────────────────────────

/// Basic structural validation of a Mihomo `{proxies: [...]}` document.
pub fn validate_mihomo_nodes(value: &Value) -> Result<(), String> {
    let Some(proxies) = value.get("proxies").and_then(Value::as_array) else {
        return Err("Expected Mihomo {proxies:[...]}".into());
    };
    if proxies.is_empty() {
        return Err("No Mihomo proxy nodes found".into());
    }
    let mut seen = std::collections::HashSet::new();
    for p in proxies {
        let Some(p) = p.as_object() else {
            return Err("Unsupported or missing Mihomo node type".into());
        };
        let node_type = npv_profile::profile_field(p, &["type"]);
        if !NATIVE_MIHOMO_TYPES.contains(&node_type.as_str()) {
            return Err("Unsupported or missing Mihomo node type".into());
        }
        let name = npv_profile::profile_field(p, &["name"]);
        if name.trim().is_empty() || !seen.insert(name.clone()) {
            return Err("Duplicate or missing proxy name".into());
        }
        if node_type == "wireguard" {
            continue; // interface fields validated only when exporting WG
        }
        let server = npv_profile::profile_field(p, &["server"]);
        let port = npv_profile::profile_field(p, &["port"]);
        let port_ok = port
            .trim()
            .parse::<u32>()
            .map(|v| (1..=65535).contains(&v))
            .unwrap_or(false);
        if server.is_empty() || !port_ok {
            return Err(format!("Invalid server/port in {name}"));
        }
    }
    Ok(())
}

/// Converts a supported basic Mihomo node (VLESS/VMess/Trojan/SS with TCP
/// or simple WS transport) into a share link. Mirrors the reference
/// `smartMihomoLinkFromNode` strictness: unknown options fail instead of
/// being dropped.
pub fn mihomo_node_to_link(node: &Map<String, Value>) -> Result<String, String> {
    let node_type = npv_profile::profile_field(node, &["type"]);
    if !matches!(node_type.as_str(), "vless" | "vmess" | "trojan" | "ss") {
        return Err(format!(
            "No Mihomo share URI mapping for {node_type}; keep the native YAML"
        ));
    }
    const ALLOWED: &[&str] = &[
        "type", "name", "server", "port", "uuid", "password", "cipher", "alterId",
        "tls", "servername", "network", "ws-opts", "alpn", "client-fingerprint",
        "skip-cert-verify", "flow",
    ];
    for key in node.keys() {
        if !ALLOWED.contains(&key.as_str()) {
            return Err(format!("Mihomo option {key} requires native YAML"));
        }
    }
    let mode = {
        let value = npv_profile::profile_field(node, &["network"]);
        if value.is_empty() { "tcp".to_string() } else { value }
    };
    if !matches!(mode.as_str(), "tcp" | "ws") {
        return Err(format!("Unsupported Mihomo share transport {mode}"));
    }
    if node_type == "ss" {
        if node.contains_key("network")
            || node.contains_key("tls")
            || node.contains_key("ws-opts")
            || node.contains_key("alpn")
            || node.contains_key("flow")
        {
            return Err("Shadowsocks native-only transport options".into());
        }
        let cipher = npv_profile::profile_field(node, &["cipher"]);
        let password = npv_profile::profile_field(node, &["password"]);
        if cipher.is_empty() || password.is_empty() {
            return Err("Shadowsocks method/password required".into());
        }
        let mut profile = Map::new();
        profile.insert("protocol".into(), Value::String("ss".into()));
        profile.insert("name".into(), Value::String(npv_profile::profile_field(node, &["name"])));
        profile.insert("server".into(), Value::String(npv_profile::profile_field(node, &["server"])));
        profile.insert("serverPort".into(), Value::String(npv_profile::profile_field(node, &["port"])));
        profile.insert("method".into(), Value::String(cipher));
        profile.insert("password".into(), Value::String(password));
        return npv_profile::profile_to_link(&profile, "Mihomo");
    }
    let uuid = npv_profile::profile_field(node, &["uuid"]);
    let password = npv_profile::profile_field(node, &["password"]);
    if matches!(node_type.as_str(), "vless" | "vmess") && uuid.is_empty()
        || node_type == "trojan" && password.is_empty()
    {
        return Err("Missing Mihomo UUID or password".into());
    }
    let flow = npv_profile::profile_field(node, &["flow"]);
    if !flow.is_empty() && node_type != "vless" {
        return Err("Flow only applies to VLESS".into());
    }
    let ws_opts = node.get("ws-opts");
    if ws_opts.is_some() && mode != "ws" {
        return Err("ws-opts requires WebSocket".into());
    }
    let mut path = String::new();
    let mut host = String::new();
    if let Some(opts) = ws_opts {
        let Some(opts) = opts.as_object() else {
            return Err("Advanced WebSocket options require native Mihomo YAML".into());
        };
        for key in opts.keys() {
            if !matches!(key.as_str(), "path" | "headers") {
                return Err("Advanced WebSocket options require native Mihomo YAML".into());
            }
        }
        path = npv_profile::profile_field(opts, &["path"]);
        if let Some(headers) = opts.get("headers") {
            let Some(headers) = headers.as_object() else {
                return Err("Additional WebSocket headers require native YAML".into());
            };
            for key in headers.keys() {
                if key != "Host" {
                    return Err("Additional WebSocket headers require native YAML".into());
                }
            }
            host = npv_profile::profile_field(headers, &["Host"]);
        }
    }
    if let Some(Value::Array(alpn)) = node.get("alpn") {
        if alpn.iter().any(|v| !v.is_string()) {
            return Err("Invalid Mihomo ALPN options".into());
        }
    }
    let alpn = match node.get("alpn") {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(","),
        _ => String::new(),
    };
    let tls = node.get("tls").and_then(Value::as_bool).unwrap_or(false);
    let mut profile = Map::new();
    profile.insert("protocol".into(), Value::String(node_type.clone()));
    profile.insert("name".into(), Value::String(npv_profile::profile_field(node, &["name"])));
    profile.insert("server".into(), Value::String(npv_profile::profile_field(node, &["server"])));
    profile.insert("serverPort".into(), Value::String(npv_profile::profile_field(node, &["port"])));
    profile.insert(
        "password".into(),
        Value::String(if uuid.is_empty() { password } else { uuid }),
    );
    profile.insert(
        "method".into(),
        Value::String(if node_type == "vmess" {
            let cipher = npv_profile::profile_field(node, &["cipher"]);
            if cipher.is_empty() { "auto".into() } else { cipher }
        } else {
            "none".into()
        }),
    );
    if node_type == "vmess" {
        let alter_id = npv_profile::profile_field(node, &["alterId"]);
        profile.insert("alterId".into(), Value::String(if alter_id.is_empty() { "0".into() } else { alter_id }));
    }
    profile.insert("network".into(), Value::String(mode.clone()));
    profile.insert("security".into(), Value::String(if tls { "tls".into() } else { "none".into() }));
    profile.insert("sni".into(), Value::String(npv_profile::profile_field(node, &["servername"])));
    profile.insert("host".into(), Value::String(host));
    profile.insert("path".into(), Value::String(path));
    profile.insert("alpn".into(), Value::String(alpn));
    profile.insert(
        "fingerPrint".into(),
        Value::String(npv_profile::profile_field(node, &["client-fingerprint"])),
    );
    if node.get("skip-cert-verify").and_then(Value::as_bool) == Some(true) {
        profile.insert("insecure".into(), Value::Bool(true));
    }
    if !flow.is_empty() {
        profile.insert("flow".into(), Value::String(flow));
    }
    npv_profile::profile_to_link(&profile, "Mihomo")
}

/// Extracts share links from a Mihomo document (YAML or native JSON).
/// Returns links plus per-node errors for anything not losslessly
/// representable.
pub fn mihomo_document_to_links(value: &Value) -> (Vec<String>, Vec<String>) {
    let mut links = Vec::new();
    let mut errors = Vec::new();
    let proxies = value
        .get("proxies")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for proxy in &proxies {
        let Some(node) = proxy.as_object() else { continue };
        let name = npv_profile::profile_field(node, &["name"]);
        match mihomo_node_to_link(node) {
            Ok(link) => links.push(link),
            Err(error) => errors.push(format!(
                "{}: {error}",
                if name.is_empty() { "mihomo node".to_string() } else { name }
            )),
        }
    }
    (links, errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yaml_basic_document_parses() {
        let yaml = r#"
port: 7890
proxies:
  - name: "vless-ws"
    type: vless
    server: y.example.com
    port: 443
    uuid: 12345678-1234-4123-8123-123456789abc
    tls: true
    servername: y.example.com
    network: ws
    ws-opts:
      path: /ws
      headers:
        Host: cdn.example.com
    client-fingerprint: chrome
  - name: "ss-node"
    type: ss
    server: s.example.com
    port: 8388
    cipher: aes-256-gcm
    password: ss-pass
"#;
        let doc = parse_mihomo_yaml(yaml).expect("parses");
        validate_mihomo_nodes(&doc).expect("valid");
        let (links, errors) = mihomo_document_to_links(&doc);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(links.len(), 2);
        assert!(links[0].contains("vless://12345678-1234-4123-8123-123456789abc@y.example.com:443"));
        assert!(links[0].contains("type=ws"));
        assert!(links[0].contains("security=tls"));
        assert!(links[0].contains("path=%2Fws"));
        assert!(links[0].contains("host=cdn.example.com"));
        assert!(links[0].contains("sni=y.example.com"));
        assert!(links[0].contains("fp=chrome"));
        assert!(links[1].starts_with("ss://"));
        assert!(links[1].contains("@s.example.com:8388#ss-node"));
    }

    #[test]
    fn yaml_anchors_and_tabs_are_rejected() {
        assert!(parse_mihomo_yaml("proxies: &anchor\n  - x").is_err());
        assert!(parse_mihomo_yaml("a:\n\tb: 1").is_err());
        assert!(parse_mihomo_yaml("a: *alias").is_err());
    }

    #[test]
    fn unsupported_node_types_report_errors() {
        let yaml = r#"
proxies:
  - name: snell-node
    type: snell
    server: sn.example.com
    port: 443
    psk: key
  - name: hy2-node
    type: hysteria2
    server: h.example.com
    port: 443
    password: pw
"#;
        let doc = parse_mihomo_yaml(yaml).unwrap();
        validate_mihomo_nodes(&doc).expect("nodes are structurally valid");
        let (links, errors) = mihomo_document_to_links(&doc);
        assert!(links.is_empty());
        assert_eq!(errors.len(), 2);
        assert!(errors[0].contains("No Mihomo share URI mapping for snell"));
        assert!(errors[1].contains("No Mihomo share URI mapping for hysteria2"));
    }

    #[test]
    fn mihomo_native_json_also_works() {
        let doc: Value = serde_json::from_str(
            r#"{"proxies":[{"name":"t1","type":"trojan","server":"t.example.com","port":443,"password":"pw","servername":"t.example.com","tls":true}]}"#,
        )
        .unwrap();
        let (links, errors) = mihomo_document_to_links(&doc);
        assert!(errors.is_empty());
        assert_eq!(links.len(), 1);
        assert!(links[0].starts_with("trojan://pw@t.example.com:443?"));
    }

    #[test]
    fn cidr_only_yaml_is_not_a_proxy_document() {
        // A routing payload with no proxies must not be treated as links.
        let yaml = "payload:\n  - 10.0.0.0/8\n  - 192.168.0.0/16\n";
        let doc = parse_mihomo_yaml(yaml).unwrap();
        assert!(validate_mihomo_nodes(&doc).is_err());
        let (links, _) = mihomo_document_to_links(&doc);
        assert!(links.is_empty());
    }

    #[test]
    fn quoted_and_unquoted_scalars_behave() {
        let doc = parse_mihomo_yaml("a: plain\nb: \"quoted\"\nc: 'single'\nd: 42\ne: true\nf:\n  - one\n  - two\n").unwrap();
        assert_eq!(doc["a"], "plain");
        assert_eq!(doc["b"], "quoted");
        assert_eq!(doc["c"], "single");
        assert_eq!(doc["d"], 42);
        assert_eq!(doc["e"], true);
        assert_eq!(doc["f"][0], "one");
        assert_eq!(doc["f"][1], "two");
    }
}
