//! Renders the TUI screens as plain-text snapshots (no escape sequences)
//! and prints them to stdout. Used for visual review and regression diffs:
//!
//! ```text
//! cargo run -p sakura-netscope-tui --example render_snapshot -- 118 40
//! ```

use ratatui::{Terminal, backend::TestBackend};
use sakura_netscope_core::model::provider::default_providers;
use sakura_netscope_core::model::{
    CheckResult, ProbeResult, ProbeStatus, ScanSnapshot, Settings, TrafficSnapshot,
};
use sakura_netscope_tui::app::AppState;
use sakura_netscope_tui::screens::Screen;
use sakura_netscope_tui::theme::ColorCap;
use std::collections::{HashMap, VecDeque};

fn populated_state(settings: Settings) -> AppState {
    let (mut state, _rx) =
        AppState::for_renderer_tests(settings, default_providers(), ColorCap::TrueColor, false);
    let mut results: HashMap<String, ProbeResult> = HashMap::new();
    let mut history: HashMap<String, VecDeque<ProbeStatus>> = HashMap::new();
    let mut rtts: HashMap<String, VecDeque<u64>> = HashMap::new();
    for (index, provider) in state.providers.iter().enumerate() {
        let status = if index % 5 == 4 {
            ProbeStatus::Down
        } else if index % 5 == 3 {
            ProbeStatus::Degraded
        } else {
            ProbeStatus::Up
        };
        results.insert(
            provider.id.clone(),
            ProbeResult {
                provider_id: provider.id.clone(),
                status,
                latency_ms: Some(20 + index as u64 * 7 % 260),
                checks: vec![CheckResult {
                    kind: "https".into(),
                    success: status != ProbeStatus::Down,
                    latency_ms: Some(20 + index as u64 * 7 % 260),
                    http_status: Some(200),
                    error: None,
                }],
                completed_at: chrono::Local::now(),
            },
        );
        history.insert(
            provider.id.clone(),
            VecDeque::from([status, status, status]),
        );
        rtts.insert(provider.id.clone(), VecDeque::from([42, 51, 38]));
    }
    state.snapshot = ScanSnapshot {
        results,
        history,
        rtt_history: rtts,
        started_at: None,
        completed_at: Some(chrono::Local::now()),
        is_running: false,
        paused: false,
        last_error: None,
    };
    state
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cols: u16 = args.first().and_then(|v| v.parse().ok()).unwrap_or(118);
    let rows: u16 = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(40);
    // v0.9.83: the TUI is English-only — the Persian language argument is
    // retired with the RTL pipeline.
    let mut state = populated_state(Settings::default());
    state.set_size(cols as usize, rows as usize);
    state.traffic = TrafficSnapshot::default();

    // v0.9.84: the view list gained the two Settings sub-pages (opened
    // through the same state flags the action rows' Enter sets).
    #[derive(Clone, Copy, PartialEq)]
    enum View {
        Dashboard,
        Settings,
        SettingsManage,
        SettingsProxyPrefixes,
        Details,
        Glossary,
        About,
        Find,
        Diagnostics,
        Configs,
        ConfigsBusy,
        ConfigsFetching,
        ConfigsPasswords,
        SpeedTest,
        Ssh,
        SshAdvanced,
        Mirrors,
        Traffic,
        TrafficApplied,
        TrafficDetail,
        TrafficSearch,
        TrafficPresets,
        Setup,
        Install,
        Uninstall,
    }
    for view in [
        View::Dashboard,
        View::Settings,
        View::SettingsManage,
        View::SettingsProxyPrefixes,
        View::Details,
        View::Glossary,
        View::About,
        View::Find,
        View::Diagnostics,
        View::Configs,
        View::ConfigsBusy,
        View::ConfigsFetching,
        View::ConfigsPasswords,
        View::SpeedTest,
        View::Ssh,
        View::SshAdvanced,
        View::Mirrors,
        View::Traffic,
        View::TrafficApplied,
        View::TrafficDetail,
        View::TrafficSearch,
        View::TrafficPresets,
        View::Setup,
        View::Install,
        View::Uninstall,
    ] {
        let screen = match view {
            View::Dashboard => Screen::Dashboard,
            View::Settings | View::SettingsManage | View::SettingsProxyPrefixes => {
                Screen::Settings
            }
            View::Details => Screen::Details,
            View::Glossary => Screen::Glossary,
            View::About => Screen::About,
            View::Find => Screen::Find,
            View::Diagnostics => Screen::Diagnostics,
            View::Configs | View::ConfigsBusy | View::ConfigsFetching | View::ConfigsPasswords => {
                Screen::Configs
            }
            View::SpeedTest => Screen::SpeedTest,
            View::Ssh | View::SshAdvanced => Screen::Ssh,
            // v0.9.93: the product-lifecycle pages.
            View::Setup => Screen::Setup,
            View::Install => Screen::Install,
            View::Uninstall => Screen::Uninstall,
            View::Mirrors => Screen::Mirrors,
            View::Traffic
            | View::TrafficApplied
            | View::TrafficDetail
            | View::TrafficSearch
            | View::TrafficPresets => Screen::TrafficWatch,
        };
        let title = match view {
            View::Dashboard => "Dashboard",
            View::Settings => "Settings",
            View::SettingsManage => "Settings · Manage items",
            View::SettingsProxyPrefixes => "Settings · NetScope proxy",
            View::Details => "Provider details",
            View::Glossary => "Glossary",
            View::About => "About",
            View::Find => "Find",
            View::Diagnostics => "Diagnostics",
            View::Configs => "Configs",
            View::ConfigsBusy => "Configs · busy",
            View::ConfigsFetching => "Configs · fetching",
            View::ConfigsPasswords => "Configs · Passwords",
            View::SpeedTest => "Speed Test",
            View::Ssh => "SSH",
            View::SshAdvanced => "SSH · Advanced",
            View::Setup => "Setup",
            View::Install => "Install",
            View::Uninstall => "Uninstall",
            View::Mirrors => "System Mirrors",
            View::Traffic => "Traffic",
            View::TrafficApplied => "Traffic · applied prefix",
            View::TrafficDetail => "Traffic · detail page",
            View::TrafficSearch => "Traffic · search page",
            View::TrafficPresets => "Traffic · preset editor",
        };
        state.screen = screen;
        state.settings_nav.manage = None;
        state.settings_nav.proxy_prefixes = None;
        // v0.9.93: the SSH Advanced menu opens through the same flag the
        // action row's Enter sets.
        if view == View::SshAdvanced {
            state.ssh_state.advanced = true;
            state.ssh_state.advanced_sel = 0;
            state.ssh_state.audit = Some(
                sakura_netscope_core::services::ssh::SshAudit {
                    config_readable: true,
                    rows: vec![
                        sakura_netscope_core::services::ssh::SshAuditRow {
                            name: "PermitRootLogin",
                            value: "prohibit-password".into(),
                            verdict: "ok",
                            note: String::new(),
                        },
                        sakura_netscope_core::services::ssh::SshAuditRow {
                            name: "PasswordAuthentication",
                            value: "yes".into(),
                            verdict: "warn",
                            note: "review".into(),
                        },
                    ],
                    listeners: "0.0.0.0:22".into(),
                    host_keys: "3 keys (RSA, ECDSA, ED25519)".into(),
                    firewall: "ufw: 22/tcp ALLOW".into(),
                    baseline_result: String::new(),
                },
            );
        } else {
            state.ssh_state.advanced = false;
            state.ssh_state.audit = None;
        }
        // v0.9.93: the Setup page carries the requirement manifest; the
        // Uninstall page discovers its items (the same disk walks the
        // screens' entry hooks run).
        if view == View::Setup {
            state.setup.requirements =
                sakura_netscope_core::services::requirements::collect_requirements();
        }
        if view == View::Uninstall {
            state.uninstall.items =
                sakura_netscope_core::services::cleaner::discover_cleanup_items();
            if let Some(first) = state
                .uninstall
                .items
                .iter()
                .position(|item| item.exists)
            {
                state.uninstall.selected_row = first;
            }
        }
        if view == View::Find {
            state.find.query = "google".into();
            state.find.selected = 0;
            state.find.top = 0;
            state.find.kind_filter = Vec::new();
            state.find.kind_cursor = 0;
        } else {
            state.find.query = String::new();
        }
        // v0.9.85: the Passwords sub-page opens through its own state
        // flag, with a couple of seeded rows.
        if view == View::ConfigsPasswords {
            state.configs.passwords_open = true;
            state.configs.passwords = vec![
                sakura_netscope_core::services::npvs_unlock::NpvPassphrase {
                    label: "Main".into(),
                    icon: "\u{273F}".into(),
                    secret: "dummy".into(),
                },
                sakura_netscope_core::services::npvs_unlock::NpvPassphrase {
                    label: "Work".into(),
                    icon: "\u{2744}".into(),
                    secret: "dummy".into(),
                },
            ];
            state.configs.password_sel = 0;
        } else {
            state.configs.passwords_open = false;
            state.configs.passwords.clear();
        }
        if view == View::ConfigsBusy {
            // v0.9.89: the busy face — the progress island animates over
            // the live scan facts (a seeded snapshot for the visual review).
            state.configs.busy = true;
            state.configs.spinner = 1;
            state.configs.links = vec![
                "vless://a@b.example.com:443?type=ws#Row1".into(),
                "vless://c@d.example.com:443?type=ws#Row2".into(),
                "vless://e@f.example.com:443?type=ws#Row3".into(),
            ];
            state.configs.local = 2;
            state.configs.remote = 1;
            state.configs.progress = sakura_netscope_core::services::configs::ScanProgress {
                current_directory: "/home/tester/.config/sakura".into(),
                directories_visited: 4,
                files_discovered: 9,
                files_converted: 7,
                files_failed: 1,
                ..Default::default()
            };
        } else {
            state.configs.busy = false;
            state.configs.progress = Default::default();
        }
        // v0.9.93: the FETCHING face — the centered bar with the outcome
        // pair under it («failed 0 ~ succeeded 14»).
        if view == View::ConfigsFetching {
            state.configs.fetching = true;
            state.configs.spinner = 2;
            state.configs.fetch_total = 15;
            state.configs.fetch_done = 14;
            state.configs.fetch_failed = 0;
            state.configs.links = vec![
                "vless://a@b.example.com:443?type=ws#Row1".into(),
                "vless://c@d.example.com:443?type=ws#Row2".into(),
            ];
        } else {
            state.configs.fetching = false;
        }
        // The two Settings sub-pages open through their state (the same
        // flags the action rows' Enter sets).
        if view == View::SettingsManage {
            state.settings_nav.section = 1;
            state.settings_nav.manage = Some(
                sakura_netscope_tui::screens::settings::ManageState {
                    group: 0,
                    selected: 0,
                },
            );
        }
        if view == View::SettingsProxyPrefixes {
            state.settings_nav.section = 2;
            state.settings_nav.proxy_prefixes = Some(
                sakura_netscope_tui::screens::settings::ProxyPrefixState::default(),
            );
            if state.settings.proxy_prefixes.is_empty() {
                state.settings.proxy_prefixes.push(
                    sakura_netscope_core::model::ProxyPrefix {
                        id: "px1".into(),
                        name: "Home proxy".into(),
                        icon: "✿".into(),
                        host: "127.0.0.1".into(),
                        port: "7890".into(),
                        proxy_type: "socks5".into(),
                        is_default: true,
                    },
                );
            }
        }
        // The screens whose entry side effects populate their state get
        // the same treatment here so the snapshot shows the real page
        // (v0.9.11: the mirrors discovery scan and the About manifest).
        if screen == Screen::About {
            sakura_netscope_tui::screens::about::refresh_diagnostics(&mut state);
        }
        if screen == Screen::Mirrors && state.mirror_state.scan.is_none() {
            state.mirror_state.scan =
                Some(sakura_netscope_core::services::system_mirrors::discovery_only_scan());
        }
        if screen == Screen::Settings {
            state.settings_nav.section = 2; // vpn — the densest section
        }
        // v0.9.92: the SpeedTest view — a seeded result and a few
        // endpoint health rows so the island pair shows its real face.
        if view == View::SpeedTest {
            use sakura_netscope_core::services::speedtest::EndpointHealthRow;
            state.speed_state.result = Some(sakura_netscope_core::services::speedtest::SpeedTestResult {
                scope: "GLOBAL".into(),
                download_mbps: Some(41.7),
                upload_mbps: Some(12.3),
                latency_ms: Some(38),
                jitter_ms: Some(4),
                download_server: "speed.example.net".into(),
                upload_server: "speed.example.net".into(),
                download_route: "DIRECT (wlan0)".into(),
                upload_route: "DIRECT (wlan0)".into(),
                bytes_used: 21_400_000,
                ok_endpoints: 3,
                tested_endpoints: 4,
                completed_at: chrono::Local::now(),
                message: String::new(),
            });
            state.speed_state.endpoints = vec![
                EndpointHealthRow {
                    scope: "global",
                    direction: "download",
                    url: "https://speed.example.net/down".into(),
                    host: "speed.example.net".into(),
                    status: "OK",
                    http: "200".into(),
                    reason: String::new(),
                },
                EndpointHealthRow {
                    scope: "global",
                    direction: "upload",
                    url: "https://speed.example.net/up".into(),
                    host: "speed.example.net".into(),
                    status: "OK",
                    http: "200".into(),
                    reason: String::new(),
                },
                EndpointHealthRow {
                    scope: "local",
                    direction: "download",
                    url: "https://mirror.inside.example/down".into(),
                    host: "mirror.inside.example".into(),
                    status: "COOLING DOWN",
                    http: "429".into(),
                    reason: String::new(),
                },
            ];
            state.speed_state.endpoint_mode = "all".into();
        } else {
            state.speed_state.result = None;
            state.speed_state.endpoints = Vec::new();
        }
        // v0.9.91→v0.9.92: the traffic views — the seeded watch (the
        // counts-line header, the preset chips, the alphabetical table),
        // the APPLIED chip's filtered face, the Enter detail page, the
        // `/` search page and the add-prefix editor chain.
        if let View::Traffic
        | View::TrafficApplied
        | View::TrafficDetail
        | View::TrafficSearch
        | View::TrafficPresets = view
        {
            use sakura_netscope_core::model::{
                ProxySourceKind, RouteClass, TrafficConnection, TrafficCounts, TrafficProvider,
                TrafficPrefix as Prefix,
            };
            let conn = |process: &str, remote: &str, class: RouteClass| TrafficConnection {
                process: process.into(),
                pid: "120".into(),
                local: "172.19.0.1:54001".into(),
                remote: remote.into(),
                protocol: "TCP".into(),
                state: "ESTAB".into(),
                peer_app: None,
                route_class: class,
                route: "DIRECT (wlan0)".into(),
                interface: "wlan0".into(),
                proxy_owner: None,
                proxy_clients: Vec::new(),
                via_hops: Vec::new(),
                proxy_kind: None,
                proxy_source: ProxySourceKind::Unknown,
                fake_ip: false,
            };
            let mut proxy = conn("brave", "127.7.7.1:3090", RouteClass::Proxy);
            proxy.proxy_kind = Some("SOCKS5".into());
            proxy.proxy_owner = Some("throne".into());
            proxy.proxy_source = ProxySourceKind::App;
            let mut upstream = conn("throne", "5.6.7.8:443", RouteClass::ProxyUpstream);
            upstream.proxy_clients = vec!["brave".into(), "firefox".into()];
            upstream.via_hops = vec!["relay-1".into(), "5.6.7.8:443".into()];
            let mut tun = conn("firefox", "198.18.7.21:443", RouteClass::Tun);
            tun.fake_ip = true;
            tun.via_hops = vec!["tun0".into(), "throne · 5.6.7.8:443".into()];
            state.traffic = TrafficSnapshot {
                connections: vec![
                    conn("zephyr", "9.9.9.9:443", RouteClass::Direct),
                    proxy,
                    conn("firefox", "1.1.1.1:443", RouteClass::Direct),
                    upstream,
                    tun,
                    conn("Alpine", "3.3.3.3:443", RouteClass::Direct),
                ],
                providers: vec![TrafficProvider {
                    process: "throne".into(),
                    pid: "100".into(),
                    kind: "HTTP".into(),
                    inbound: "127.0.0.1:2080 · 127.0.0.1:5533".into(),
                    clients: vec!["brave".into(), "firefox".into()],
                    exits: vec!["172.24.152.77:67".into()],
                }],
                counts: TrafficCounts {
                    total: 6,
                    proxy: 2,
                    tun: 1,
                    direct: 3,
                    ..TrafficCounts::default()
                },
                ..TrafficSnapshot::default()
            };
            state.traffic_state.prefixes = vec![
                Prefix {
                    name: "throne".into(),
                    address: "127.7.7.1".into(),
                    port: String::new(),
                    kind: "all".into(),
                    icon: "✿".into(),
                },
                Prefix {
                    name: "dns".into(),
                    address: "9.9.9.9".into(),
                    port: String::new(),
                    kind: "all".into(),
                    icon: "❄".into(),
                },
            ];
            state.traffic_state.selected = 0;
            state.traffic_state.prefix_applied = None;
            state.traffic_state.detail = false;
            state.traffic_state.prefix_edit = None;
            state.traffic_state.search_page = false;
            state.traffic_state.query = String::new();
            state.traffic_state.search_return = String::new();
            state.traffic_state.search_selected = 0;
            state.traffic_state.search_top = 0;
            state.traffic_state.focus =
                sakura_netscope_tui::screens::traffic::TrafficFocus::Table;
            if let View::TrafficApplied = view {
                state.traffic_state.prefix_applied = Some(0);
            }
            if let View::TrafficDetail = view {
                state.traffic_state.detail = true;
                state.traffic_state.selected = 1;
            }
            if let View::TrafficSearch = view {
                // The `/` page with a live query — the second row picked.
                state.traffic_state.search_page = true;
                state.traffic_state.query = "fi".into();
                state.traffic_state.search_return = String::new();
                state.traffic_state.search_selected = 1;
            }
            if let View::TrafficPresets = view {
                state.traffic_state.focus =
                    sakura_netscope_tui::screens::traffic::TrafficFocus::Presets;
                state.traffic_state.prefix_sel = 0;
                state.traffic_state.prefix_edit = Some(
                    sakura_netscope_tui::screens::traffic::PrefixEdit {
                        index: None,
                        stage: 1,
                        name: "throne".into(),
                        address: "127.7.7.1".into(),
                        port: String::new(),
                        kind: 0,
                        icon: 0,
                    },
                );
            }
        }
        let lines = state.render_screen();
        let mut terminal = Terminal::new(TestBackend::new(cols, rows)).unwrap();
        terminal
            .draw(|frame| {
                let area = frame.area();
                for (index, line) in lines.iter().enumerate().take(area.height as usize) {
                    frame.render_widget(
                        line.render(),
                        ratatui::layout::Rect {
                            x: 0,
                            y: index as u16,
                            width: area.width,
                            height: 1,
                        },
                    );
                }
            })
            .unwrap();
        println!("══ {title} ({cols}x{rows}) ══");
        for y in 0..rows {
            let mut row = String::new();
            for x in 0..cols {
                row.push_str(
                    terminal
                        .backend()
                        .buffer()
                        .cell((x, y))
                        .map(|c| c.symbol())
                        .unwrap_or(" "),
                );
            }
            println!("{}", row.trim_end());
        }
        println!();
    }
}


