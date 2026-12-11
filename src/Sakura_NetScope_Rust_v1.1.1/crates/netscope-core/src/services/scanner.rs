use crate::model::{CheckKind, CheckResult, ProbeResult, ProbeStatus, Provider, Settings};
use anyhow::{Context, Result};
use chrono::Local;
use futures_util::{StreamExt, stream};
use reqwest::{Client, Proxy};
use std::{
    net::{IpAddr, SocketAddr},
    process::Stdio,
    time::Instant,
};
use tokio::{
    net::UdpSocket,
    process::Command,
    sync::Semaphore,
    time::{Duration, timeout},
};

pub async fn scan_providers(providers: &[Provider], settings: &Settings) -> Vec<ProbeResult> {
    let active: Vec<Provider> = providers
        .iter()
        .filter(|p| p.enabled(settings))
        .cloned()
        .collect();
    let client = match build_client(settings) {
        Ok(client) => client,
        Err(error) => {
            return active
                .iter()
                .map(|p| ProbeResult {
                    provider_id: p.id.clone(),
                    status: ProbeStatus::Unknown,
                    latency_ms: None,
                    checks: vec![CheckResult {
                        kind: "CLIENT".into(),
                        success: false,
                        latency_ms: None,
                        http_status: None,
                        error: Some(error.to_string()),
                    }],
                    completed_at: Local::now(),
                })
                .collect();
        }
    };
    let limit = settings.max_parallel_probes.clamp(1, 12);
    let icmp_available = crate::platform::command_exists("ping");
    let semaphore = std::sync::Arc::new(Semaphore::new(limit));
    let config = settings.clone();
    let mut jobs = stream::iter(active.into_iter().map(|provider| {
        let client = client.clone();
        let semaphore = semaphore.clone();
        let settings = config.clone();
        async move {
            let permit = match semaphore.acquire_owned().await {
                Ok(permit) => permit,
                Err(_) => return unknown_result(provider.id, "worker pool closed"),
            };
            let result = probe_provider(provider, &settings, &client, icmp_available).await;
            drop(permit);
            result
        }
    }))
    .buffer_unordered(limit);
    let mut results = Vec::new();
    while let Some(result) = jobs.next().await {
        results.push(result);
    }
    results
}

fn build_client(settings: &Settings) -> Result<Client> {
    let mut builder = Client::builder()
        .timeout(Duration::from_secs(
            settings.probe_timeout_secs.saturating_add(2),
        ))
        .user_agent(concat!("SakuraNetScope/", env!("CARGO_PKG_VERSION")));
    if settings.use_proxy_for_tests && !settings.proxy_url.trim().is_empty() {
        builder =
            builder.proxy(Proxy::all(settings.proxy_url.trim()).context("invalid proxy URL")?);
    }
    Ok(builder.build()?)
}

async fn probe_provider(
    provider: Provider,
    settings: &Settings,
    client: &Client,
    icmp_available: bool,
) -> ProbeResult {
    let mut checks = Vec::new();
    for kind in &provider.checks {
        let result = match kind {
            CheckKind::Icmp if icmp_available => {
                probe_icmp(&provider.host, settings.probe_timeout_secs).await
            }
            CheckKind::Icmp => CheckResult {
                kind: "ICMP".into(),
                success: false,
                latency_ms: None,
                http_status: None,
                error: Some("ping is not installed".into()),
            },
            CheckKind::Https => {
                probe_https(&provider.host, settings.probe_timeout_secs, client).await
            }
            CheckKind::Dns => {
                probe_dns(
                    &provider.host,
                    &settings.dns_test_host,
                    settings.probe_timeout_secs,
                )
                .await
            }
        };
        checks.push(result);
    }
    let successes: Vec<u64> = checks
        .iter()
        .filter(|c| c.success)
        .filter_map(|c| c.latency_ms)
        .collect();
    let status = if successes.is_empty() {
        ProbeStatus::Down
    } else if successes.iter().any(|ms| *ms > settings.degraded_rtt_ms) {
        ProbeStatus::Degraded
    } else {
        ProbeStatus::Up
    };
    let latency_ms = successes.iter().min().copied();
    ProbeResult {
        provider_id: provider.id,
        status,
        latency_ms,
        checks,
        completed_at: Local::now(),
    }
}

fn unknown_result(id: String, reason: &str) -> ProbeResult {
    ProbeResult {
        provider_id: id,
        status: ProbeStatus::Unknown,
        latency_ms: None,
        checks: vec![CheckResult {
            kind: "WORKER".into(),
            success: false,
            latency_ms: None,
            http_status: None,
            error: Some(reason.into()),
        }],
        completed_at: Local::now(),
    }
}

async fn probe_icmp(host: &str, timeout_secs: u64) -> CheckResult {
    let start = Instant::now();
    let mut command = Command::new("ping");
    #[cfg(target_os = "windows")]
    command.args(["-n", "1", "-w", &(timeout_secs * 1000).to_string()]);
    // v0.5.4: BSD/macOS ping measures -W in MILLISECONDS, not seconds —
    // passing the bare seconds value timed every probe out after ~2ms and
    // left the whole dashboard unreachable on macOS.
    #[cfg(target_os = "macos")]
    command.args(["-c", "1", "-W", &(timeout_secs * 1000).to_string()]);
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    command.args(["-c", "1", "-W", &timeout_secs.to_string()]);
    command
        .arg(host)
        .kill_on_drop(true)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let result = timeout(
        Duration::from_secs(timeout_secs.saturating_add(1)),
        command.status(),
    )
    .await;
    let success = matches!(result, Ok(Ok(status)) if status.success());
    CheckResult {
        kind: "ICMP".into(),
        success,
        latency_ms: success.then(|| start.elapsed().as_millis() as u64),
        http_status: None,
        error: if success {
            None
        } else {
            Some("no ICMP response or ping unavailable".into())
        },
    }
}

async fn probe_https(host: &str, timeout_secs: u64, client: &Client) -> CheckResult {
    let url = if host.starts_with("http://") || host.starts_with("https://") {
        host.to_string()
    } else {
        format!("https://{host}/")
    };
    let start = Instant::now();
    match timeout(Duration::from_secs(timeout_secs), client.get(url).send()).await {
        Ok(Ok(response)) => {
            let status = response.status().as_u16();
            let success = (200..400).contains(&status);
            CheckResult {
                kind: "HTTPS".into(),
                success,
                latency_ms: Some(start.elapsed().as_millis() as u64),
                http_status: Some(status),
                error: (!success).then(|| format!("HTTP {status}")),
            }
        }
        Ok(Err(error)) => CheckResult {
            kind: "HTTPS".into(),
            success: false,
            latency_ms: None,
            http_status: None,
            error: Some(error.to_string()),
        },
        Err(_) => CheckResult {
            kind: "HTTPS".into(),
            success: false,
            latency_ms: None,
            http_status: None,
            error: Some("request timed out".into()),
        },
    }
}

async fn probe_dns(server: &str, query: &str, timeout_secs: u64) -> CheckResult {
    let server_ip: IpAddr = match server.parse() {
        Ok(value) => value,
        Err(_) => {
            let start = Instant::now();
            let result = timeout(
                Duration::from_secs(timeout_secs),
                tokio::net::lookup_host((server, 443)),
            )
            .await;
            let success = match result {
                Ok(Ok(addrs)) => addrs.into_iter().next().is_some(),
                _ => false,
            };
            return CheckResult {
                kind: "DNS".into(),
                success,
                latency_ms: success.then(|| start.elapsed().as_millis() as u64),
                http_status: None,
                error: (!success).then(|| "resolver hostname lookup failed".into()),
            };
        }
    };
    let start = Instant::now();
    let address = SocketAddr::new(server_ip, 53);
    let bind_addr = if server_ip.is_ipv4() {
        "0.0.0.0:0"
    } else {
        "[::]:0"
    };
    let socket = match UdpSocket::bind(bind_addr).await {
        Ok(socket) => socket,
        Err(error) => {
            return CheckResult {
                kind: "DNS".into(),
                success: false,
                latency_ms: None,
                http_status: None,
                error: Some(error.to_string()),
            };
        }
    };
    let packet = match dns_query_packet(query) {
        Some(packet) => packet,
        None => {
            return CheckResult {
                kind: "DNS".into(),
                success: false,
                latency_ms: None,
                http_status: None,
                error: Some("invalid DNS query name".into()),
            };
        }
    };
    let operation = async {
        socket.send_to(&packet, address).await?;
        let mut buffer = [0u8; 1500];
        let (len, _) = socket.recv_from(&mut buffer).await?;
        anyhow::ensure!(len >= 12, "short DNS reply");
        let flags = u16::from_be_bytes([buffer[2], buffer[3]]);
        let answers = u16::from_be_bytes([buffer[6], buffer[7]]);
        anyhow::ensure!(
            flags & 0x8000 != 0 && flags & 0x000f == 0 && answers > 0,
            "DNS server returned no answer"
        );
        Ok::<(), anyhow::Error>(())
    };
    let success = matches!(
        timeout(Duration::from_secs(timeout_secs), operation).await,
        Ok(Ok(()))
    );
    CheckResult {
        kind: "DNS".into(),
        success,
        latency_ms: success.then(|| start.elapsed().as_millis() as u64),
        http_status: None,
        error: (!success).then(|| "DNS query failed or timed out".into()),
    }
}

fn dns_query_packet(host: &str) -> Option<Vec<u8>> {
    let mut packet = vec![
        0x53, 0x4b, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    for label in host.trim_end_matches('.').split('.') {
        if label.is_empty() || label.len() > 63 || !label.is_ascii() {
            return None;
        }
        packet.push(label.len() as u8);
        packet.extend_from_slice(label.as_bytes());
    }
    packet.extend_from_slice(&[0, 0, 1, 0, 1]);
    Some(packet)
}
