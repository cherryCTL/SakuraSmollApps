//! Remote-source pipeline tests against a local mock HTTP server
//! (master prompt §40: the suite must not rely on live public services).

use sakura_netscope_core::services::configs;
use std::io::{Read, Write};
use std::net::TcpListener;
use tokio::task;

const UUID: &str = "12345678-1234-4123-8123-123456789abc";

fn serve_once(response: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    task::spawn_blocking(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buffer = [0u8; 8192];
        let _ = stream.read(&mut buffer);
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
    });
    format!("http://127.0.0.1:{port}/sub")
}

#[tokio::test]
async fn fetch_plain_link_list_succeeds() {
    let body = format!(
        "vless://{UUID}@plain.example.com:443?type=tcp&security=tls#one\nvless://{UUID}@plain.example.com:8443?type=ws#two\n"
    );
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    let leaked: &'static str = response.leak();
    let url = serve_once(leaked);
    let result = configs::fetch_remote(&url, "plain").await;
    assert!(result.error.is_none(), "{:?}", result.error);
    assert_eq!(result.configs.len(), 2);
    assert_eq!(result.content_kind, "TEXT");
    assert!(result.configs.iter().all(|c| c.protocol == "vless"));
}

#[tokio::test]
async fn fetch_base64_subscription_decodes() {
    let links = format!("trojan://{UUID}@b64.example.com:443?security=tls#t\n");
    let encoded = sakura_netscope_core::services::npv_profile::b64_text_nopad_pub(&links);
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        encoded.len(),
        encoded
    );
    let leaked: &'static str = response.leak();
    let url = serve_once(leaked);
    let result = configs::fetch_remote(&url, "b64").await;
    assert!(result.error.is_none(), "{:?}", result.error);
    assert_eq!(result.configs.len(), 1);
    assert!(result.configs[0].link.starts_with("trojan://"));
}

#[tokio::test]
async fn fetch_mihomo_yaml_converts_supported_nodes() {
    let yaml = format!(
        "proxies:\n  - name: y1\n    type: vless\n    server: y.example.com\n    port: 443\n    uuid: {UUID}\n    network: ws\n    tls: true\n"
    );
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/yaml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        yaml.len(),
        yaml
    );
    let leaked: &'static str = response.leak();
    let url = serve_once(leaked);
    let result = configs::fetch_remote(&url, "yaml").await;
    assert!(result.error.is_none(), "{:?}", result.error);
    assert_eq!(result.configs.len(), 1);
    assert!(result.configs[0].link.contains("type=ws"));
    assert!(result.configs[0].link.contains("security=tls"));
}

#[tokio::test]
async fn fetch_http_error_is_reported() {
    let response: &'static str =
        "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let url = serve_once(response);
    let result = configs::fetch_remote(&url, "down").await;
    let error = result.error.expect("error present");
    assert!(error.contains("503"), "{error}");
    assert!(result.configs.is_empty());
}

#[tokio::test]
async fn fetch_cidr_only_content_is_not_valid_configs() {
    let body = "10.0.0.0/8\n192.168.0.0/16\n# routing payload\n".to_string();
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    let leaked: &'static str = response.leak();
    let url = serve_once(leaked);
    let result = configs::fetch_remote(&url, "cidr").await;
    assert!(
        result.configs.is_empty(),
        "CIDR values must not become links"
    );
    assert!(result.error.is_some());
}

#[tokio::test]
async fn fetch_invalid_url_scheme_is_rejected() {
    let result = configs::fetch_remote("ftp://example.com/sub", "bad").await;
    assert!(result.error.is_some());
    assert!(result.error.unwrap().contains("HTTP and HTTPS"));
}

#[tokio::test]
async fn fetch_npvt1_container_converts() {
    // Build an NPVT1 container server-side and serve it as a subscription.
    let profiles = format!(
        r#"[{{"name":"remote npvt","address":"r.example.com:443","type":"V2RAY","lockConfig":{{}},"v2rayProfile":{{"configType":5,"remarks":"remote npvt","server":"r.example.com","serverPort":"443","password":"{UUID}","network":"tcp","security":"reality","publicKey":"pk"}}}}]"#
    );
    let container = sakura_netscope_core::services::npvt::build_npvt1_container_for_tests(
        &["1", &profiles, r#"{"locked":false}"#],
        &[[11; 16], [12; 16], [13; 16]],
    );
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        container.len(),
        container
    );
    let leaked: &'static str = response.leak();
    let url = serve_once(leaked);
    let result = configs::fetch_remote(&url, "npvt").await;
    assert!(result.error.is_none(), "{:?}", result.error);
    assert_eq!(result.configs.len(), 1);
    assert!(result.configs[0].link.contains("security=reality"));
    assert!(result.configs[0].link.contains("pbk=pk"));
}

#[tokio::test]
async fn source_status_transitions_are_accurate() {
    // OK: valid links; the same preference entry moves through the
    // full status lifecycle as results are applied.
    let mut prefs = configs::ConfigPreferences::default();
    assert!(prefs.add_remote_source("s", "https://example.com/sub"));
    let id = prefs.remote_sources[0].id.clone();

    let ok_result = configs::RemoteFetchResult {
        source: "s".into(),
        configs: vec![],
        valid_entries: 0,
        invalid_entries: 0,
        unsupported_entries: 0,
        error: Some("HTTP 503".into()),
        content_kind: "TEXT".into(),
        notes: vec![],
    };
    prefs.apply_fetch_result(&id, &ok_result);
    assert_eq!(prefs.remote_sources[0].last_status, "error");

    let body = format!("vless://{UUID}@ok.example.com:443#ok\n");
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    let leaked: &'static str = response.leak();
    let url = serve_once(leaked);
    let ok_fetch = configs::fetch_remote(&url, "s").await;
    prefs.apply_fetch_result(&id, &ok_fetch);
    assert_eq!(prefs.remote_sources[0].last_status, "ok");
    assert_eq!(prefs.remote_sources[0].valid_count, 1);
    assert!(prefs.remote_sources[0].last_checked.is_some());

    prefs.set_remote_source_enabled(&id, false);
    assert_eq!(prefs.remote_sources[0].last_status, "disabled");
}
