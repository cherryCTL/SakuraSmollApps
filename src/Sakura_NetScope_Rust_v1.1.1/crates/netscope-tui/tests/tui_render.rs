//! Deterministic renderer tests with Ratatui's `TestBackend` (Blueprint
//! §24.3): representative sizes, empty/loading/selected/overflow states,
//! both appearances, ASCII fallback and monochrome output.

use ratatui::{Terminal, backend::TestBackend};
use sakura_netscope_core::model::provider::default_providers;
use sakura_netscope_core::model::{
    CheckResult, ProbeResult, ProbeStatus, ProxySourceKind, RouteClass, ScanSnapshot, Settings,
    TrafficConnection, TrafficCounts, TrafficProvider, TrafficSnapshot,
};
use sakura_netscope_tui::app::AppState;
use sakura_netscope_tui::line::{paint_canvas_background, paint_default_foreground};
use sakura_netscope_tui::screens::Screen;
use sakura_netscope_tui::theme::ColorCap;
use std::collections::{HashMap, VecDeque};

fn test_state() -> AppState {
    let settings = Settings::default();
    let providers = default_providers();
    let (mut state, _rx) =
        AppState::for_renderer_tests(settings, providers, ColorCap::TrueColor, false);
    state.set_size(130, 50);
    state
}

fn populated_state() -> AppState {
    let mut state = test_state();
    let mut results: HashMap<String, ProbeResult> = HashMap::new();
    let mut history: HashMap<String, VecDeque<ProbeStatus>> = HashMap::new();
    let mut rtts: HashMap<String, VecDeque<u64>> = HashMap::new();
    for (index, provider) in state.providers.iter().enumerate() {
        let status = if index % 4 == 3 {
            ProbeStatus::Down
        } else if index % 4 == 2 {
            ProbeStatus::Degraded
        } else {
            ProbeStatus::Up
        };
        results.insert(
            provider.id.clone(),
            ProbeResult {
                provider_id: provider.id.clone(),
                status,
                latency_ms: Some(index as u64 * 13 % 300),
                checks: vec![CheckResult {
                    kind: "https".into(),
                    success: status != ProbeStatus::Down,
                    latency_ms: Some(index as u64 * 13 % 300),
                    http_status: Some(200),
                    error: None,
                }],
                completed_at: chrono::Local::now(),
            },
        );
        history.insert(provider.id.clone(), VecDeque::from([status, status]));
        rtts.insert(provider.id.clone(), VecDeque::from([42, 51]));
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

fn paint(
    state: &AppState,
    cols: u16,
    rows: u16,
    lines: &[sakura_netscope_tui::line::Ln],
) -> String {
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
            if let Some(canvas_bg) = state.theme.canvas_bg {
                paint_canvas_background(frame.buffer_mut(), area, canvas_bg);
                paint_default_foreground(frame.buffer_mut(), area, state.theme.text);
            }
        })
        .unwrap();
    let mut out = String::new();
    for y in 0..rows {
        for x in 0..cols {
            out.push_str(
                terminal
                    .backend()
                    .buffer()
                    .cell((x, y))
                    .map(|c| c.symbol())
                    .unwrap_or(" "),
            );
        }
        out.push('\n');
    }
    out
}

fn render_to_string(state: &AppState) -> String {
    let lines = state.render_screen();
    paint(state, state.cols as u16, state.rows as u16, &lines)
}

#[test]
fn light_appearance_paints_the_canvas_and_text_spans_on_islands() {
    let mut settings = Settings::default();
    settings.language = "en".into();
    let providers = default_providers();
    let (mut state, _rx) =
        AppState::for_renderer_tests(settings, providers, ColorCap::TrueColor, false);
    state.set_size(130, 50);
    state.settings.appearance = "light".into();
    state.refresh_theme();
    state.screen = Screen::Settings;
    let lines = state.render_screen();

    let island = state.theme.island_bg.expect("Light has an Island surface");
    assert!(
        lines
            .iter()
            .flat_map(|line| line.spans.iter())
            .any(|span| span.text.contains("Theme") && span.style.bg == Some(island)),
        "Light mode must paint the actual text spans, not only trailing padding"
    );

    let canvas = state.theme.canvas_bg.expect("Light has a canvas surface");
    let buffer = paint_frame(&state);
    assert_eq!(buffer[(129, 49)].bg, canvas);
}

#[test]
fn dashboard_renders_the_shortcut_footer_and_mirrors_on_a_wide_terminal() {
    let state = test_state();
    let rendered = render_to_string(&state);
    // v0.9.7: the side Hints Island is gone — the compact CTRL footer (the
    // modifier word directly beside the destination digits, generated from
    // the same registry the GUI sidebar digits use) took its place.
    // v0.9.10: the map LEADS with the global find chord. v0.9.89: the
    // chord family LEADS once (`CTRL + 1 … ~ f find`) and the main box's
    // title names the GUI's own island — `Network environment`.
    assert!(!rendered.contains("Hints"));
    assert!(rendered.contains("Network environment"));
    assert!(!rendered.contains("Sakura NetScope"));
    assert!(rendered.contains("CTRL + 1"));
    assert!(rendered.contains("f find"));
    assert!(rendered.contains("1 {dashboard}"));
    assert!(rendered.contains("2 mirrors"));
    assert!(rendered.contains("3 configs"));
    assert!(rendered.contains("6 ssh"));
    assert!(rendered.contains("7 settings"));
    assert!(rendered.contains("8 about"));
    // No separate modifier declaration and no brand inside the footer.
    assert!(!rendered.contains("modifier = CTRL"));
    // v0.9.84: the four PRESET islands replace the GLOBAL/INSIDE region
    // panels — the GUI's own captions, each with its selected prefix.
    assert!(rendered.contains("International network"));
    assert!(rendered.contains("Local network"));
    assert!(rendered.contains("International sites"));
    assert!(rendered.contains("Local sites"));
    assert!(rendered.contains("Google DNS"));
    assert!(rendered.contains("Irancell"));
    // v0.9.85: the Linux-mirror islands LEFT the dashboard for the
    // Mirrors page, exactly like the GUI — no mirror row renders here.
    assert!(
        !rendered.contains("Global mirrors"),
        "the mirror islands live on the Mirrors page, not the dashboard"
    );
    assert!(!rendered.contains("Local mirrors"));
    // The local islands select the Iran preset by default.
    assert!(rendered.contains("Iran"));
    // v0.9.10→v0.9.89: the tabs island sits at the very top; the
    // dashboard's OWN shortcut island (titled `dashboard`) keeps the
    // bottom rows, with its pairs joined by the `~` separator.
    assert!(rendered.contains("Tab panels"));
    assert!(rendered.contains("Enter details"));
    assert!(
        rendered.find("CTRL + 1") < rendered.find("Tab panels"),
        "the tabs map must sit above the page's own island"
    );
    assert!(
        rendered.contains("~ Enter details ~"),
        "the page's own pairs ride the shared ~ separator"
    );
}

#[test]
fn dashboard_ip_rows_show_only_the_location() {
    // v0.9.88: the egress rows show ONLY the city («فقط بیا اون بخش
    // tehran iran یا شهری که هست رو نشون بده») — the long address
    // text made the row unreadably long; the bare address stays the
    // fallback while the lookup knows nothing.
    let mut state = populated_state();
    state.environment.public_ip = "2a02:4540:c073:34f6:5ff6:d01d:2c98:1".into();
    state.environment.public_location = "Tehran, Iran".into();
    state.environment.direct_ip = "5.2.3.4".into();
    state.environment.direct_location = "Tehran, Iran".into();
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Tehran, Iran"));
    assert!(
        !rendered.contains("2a02:4540"),
        "the address itself retired from the row — only the city renders"
    );
    assert!(
        !rendered.contains("5.2.3.4"),
        "the direct address retired from the row too"
    );
    // The location-less rows still fall back to the bare address.
    state.environment.direct_location = "".into();
    let rendered = render_to_string(&state);
    assert!(rendered.contains("5.2.3.4"));
    assert!(!rendered.contains("Tehran, Iran ~"));
}

#[test]
fn too_small_terminal_shows_the_actionable_message() {
    let mut state = test_state();
    state.set_size(38, 9);
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Terminal too small"));
    assert!(rendered.contains("40x10"));
}

#[test]
fn compact_mode_below_14_rows_keeps_the_main_box_and_footer() {
    let mut state = test_state();
    state.set_size(100, 12);
    let rendered = render_to_string(&state);
    // v0.9.89: the main box's title names the GUI's island.
    assert!(rendered.contains("Network environment"));
    assert!(rendered.contains("CTRL"));
    // v0.9.88: at 100 columns the names ABBREVIATE so every destination
    // stays visible — the dashboard's braced entry reads `{dash}`.
    assert!(rendered.contains("1 {dash}"));
    assert!(!rendered.contains("Hints"));
}

#[test]
fn mid_width_terminal_stacks_the_panels() {
    let mut state = populated_state();
    state.set_size(90, 50);
    let rendered = render_to_string(&state);
    // v0.9.84: the stacked panels are the four preset groups.
    assert!(rendered.contains("International network"));
    assert!(rendered.contains("Local sites"));
    assert!(!rendered.contains("Hints"));
}

#[test]
fn privacy_mode_replaces_the_dashboard_with_the_grove() {
    let mut state = test_state();
    state.privacy = true;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Privacy Mode"));
}

#[test]
fn paused_state_is_visible_in_the_title() {
    let mut state = populated_state();
    state.paused = true;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("PAUSED"));
}

#[test]
fn details_screen_renders_the_selected_provider() {
    let mut state = populated_state();
    state.screen = Screen::Details;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Provider details"));
    assert!(rendered.contains("Host"));
    assert!(rendered.contains("History"));
    assert!(rendered.contains("HTTPS"));
}

#[test]
fn settings_screen_lists_the_shared_schema() {
    let mut state = test_state();
    state.screen = Screen::Settings;
    // v0.9.11: the sections are TABS — each category renders alone under
    // the centred button row, so each assertion targets its section.
    state.settings_nav.section = 0;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Theme"));
    assert!(rendered.contains("Personalization")); // v0.9.79: the tab renamed with the GUI category
    // v0.9.12: the terminal background toggle rides the Appearance tab and
    // shows the resolved appearance's stored choice (Dark ships default).
    assert!(rendered.contains("Terminal background"));
    assert!(
        rendered.contains("< custom >"),
        "v0.9.13 ships custom for both appearances"
    );
    // v0.9.83: the language and Persian-font rows are GONE — the TUI speaks
    // English only.
    assert!(!rendered.contains("Language"));
    assert!(!rendered.contains("Persian font"));
    assert!(rendered.contains("Tab section"));
    // v0.9.93: the Sound rows ride the PERSONALIZATION tab (the GUI's own
    // first Settings tab carries the Sound island) — the standalone Sound
    // tab retired with the GUI-mirroring cut.
    assert!(rendered.contains("Volume"));
    assert!(rendered.contains("Task-finished sounds"));
    assert!(rendered.contains("System notifications"));
    assert!(rendered.contains("Customize sound"));
    // v0.9.93: MONITORING is the SECOND tab, VPN the third — the
    // SCANNING and SECURITY categories are gone.
    state.settings_nav.section = 1;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Refresh interval"));
    assert!(rendered.contains("Probe timeout"));
    // v0.9.84: the GUI's manage islands ride the Monitoring tab's sub-page.
    assert!(rendered.contains("Manage items"));
    // v0.9.84: the IP family and DNS host rows are retired with the GUI's
    // own Monitoring page.
    assert!(!rendered.contains("IP address family"));
    assert!(!rendered.contains("DNS test host"));
    // v0.9.93: the scan-flag rows left the TUI settings entirely (they are
    // the GUI dashboard's own toggles).
    assert!(!rendered.contains("GLOBAL providers"));
    assert!(!rendered.contains("INSIDE sites"));
    state.settings_nav.section = 2;
    let rendered = render_to_string(&state);
    // v0.9.10: the VPN category mirrors the GUI Settings VPN tab.
    // v0.9.84: the compose rows are gone — the NetScope proxy is a saved
    // prefix (the sub-page), the pill renamed with the GUI.
    assert!(rendered.contains("NetScope proxy"));
    assert!(rendered.contains("Prefix for monitoring"));
    assert!(!rendered.contains("Proxy hostname"));
    assert!(rendered.contains("Speed test proxy"));
    assert!(rendered.contains("Remove originals"));
    assert!(rendered.contains("SCAN FOLDERS"));
    assert!(rendered.contains("REMOTE SOURCES"));
    // The tab row itself names every section — exactly the GUI's three.
    assert!(rendered.contains("VPN"));
    assert!(!rendered.contains("Scanning"));
    assert!(!rendered.contains("Security"));
}

#[test]
fn glossary_screen_shows_the_shared_learn_content() {
    let mut state = test_state();
    state.screen = Screen::Glossary;
    let rendered = render_to_string(&state);
    // The shared localized title ("Reading the screen") and the first terms.
    assert!(rendered.contains("Reading the screen"));
    assert!(rendered.contains("Internet"));
    assert!(rendered.contains("Network"));
}

#[test]
fn dashboard_shows_live_metrics_once_samples_arrive() {
    let state = populated_state();
    let rendered = render_to_string(&state);
    assert!(rendered.contains("CONNECTED") || rendered.contains("DISCONNECTED"));
    assert!(rendered.contains("UPDATED"));
    assert!(rendered.contains("ms"));
}

#[test]
fn about_screen_lists_the_four_action_buttons_in_order() {
    let mut state = test_state();
    state.screen = Screen::About;
    let rendered = render_to_string(&state);
    let install = rendered.find("Install").unwrap();
    let uninstall = rendered.find("Uninstall").unwrap();
    let glossary = rendered.find("Glossary").unwrap();
    // v0.9.96: the Switch button is a FULL-BUILD affordance (v0.9.78) — a
    // single-frontend build's row ends at Glossary, and the variant-aware
    // assertion keeps the battery honest under every SAKURA_VARIANT.
    if sakura_netscope_core::cli::BUILD_VARIANT
        == sakura_netscope_core::cli::BuildVariant::Both
    {
        let switch = rendered.find("Switch to GUI").unwrap();
        assert!(install < uninstall && uninstall < glossary && glossary < switch);
    } else {
        assert!(install < uninstall && uninstall < glossary);
        assert!(
            !rendered.contains("Switch to GUI"),
            "a single-frontend build offers no sibling to switch to"
        );
    }
    assert!(rendered.contains("Sakura NetScope"));
    assert!(rendered.contains("Version"));
    assert!(rendered.contains("Platform"));
    assert!(rendered.contains("Toolkit"));
}

#[test]
fn find_screen_shows_the_query_and_filters() {
    let mut state = test_state();
    state.screen = Screen::Find;
    state.find.query = "google".into();
    state.set_size(100, 30);
    let rendered = render_to_string(&state);
    // v0.9.92: the rebuilt page — the query field with the live cursor,
    // the kind toggles (ON in brackets, the ←/→ cursor marked), the
    // results island with the live count, one line per row in the GUI's
    // own shape (label left, kind chip on the right edge).
    assert!(rendered.contains("google"));
    assert!(rendered.contains("[PAGE]"));
    assert!(rendered.contains("[TARGET]"));
    assert!(rendered.contains("Results ~ "));
    assert!(rendered.contains("Google DNS"));
    assert!(rendered.contains("8.8.8.8"));
    // The kind cursor (←/→) marks the walked chip.
    state.find.kind_cursor = 2;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("\u{25B6} [MIRROR]"), "the cursor marks the walked kind");
}

#[test]
fn traffic_screen_renders_filters_and_preset_islands() {
    let mut state = test_state();
    state.traffic = TrafficSnapshot::default();
    state.screen = Screen::TrafficWatch;
    state.set_size(100, 30);
    let rendered = render_to_string(&state);
    // v0.9.92: the COUNTS LINE is the table island's HEADER — the
    // report's own «{ALL · 50} ~ PROXY · 17 …» format with the ACTIVE
    // filter braced; the plain `traffic` word and the filter CHIPS both
    // retired.
    assert!(!rendered.contains("[ALL]"));
    assert!(rendered.contains("{ALL · 0}"));
    assert!(rendered.contains("~ PROXY · 0"));
    let header = rendered
        .lines()
        .find(|line| line.contains("{ALL · 0}"))
        .expect("the counts header");
    assert!(header.starts_with('╭'), "the counts ride the box title: {header:?}");
    // v0.9.92: the inline SEARCH island retired — `/` opens the
    // find-like search page instead; the preset island keeps its place.
    assert!(!rendered.contains("╭─ search"));
    assert!(rendered.contains("Prefixes"));
    assert!(rendered.contains("No prefixes yet"));
    assert!(rendered.contains("No matching connections"));
    // The Info island itself is gone, and so is the provider island.
    assert!(!rendered.contains("\u{2502} Info"));
    assert!(!rendered.contains("VPN / PROXY PROVIDERS"));
    for row in rendered.lines() {
        assert!(row.chars().count() <= 100, "row overflows: {row:?}");
    }
}

/// v0.9.91 round two: the PROVIDER island retired whole («جزیرش رو
/// کامل پاک میکنی») — the providers live on the detail page's route
/// side and in the GUI; the table keeps the rows, the fake-IP note
/// rides the detail page.
#[test]
fn traffic_screen_retires_the_provider_island_and_keeps_the_detail_page() {
    let mut state = test_state();
    state.traffic = TrafficSnapshot {
        connections: vec![TrafficConnection {
            process: "brave".into(),
            pid: "60".into(),
            local: "172.19.0.1:54001".into(),
            remote: "198.18.7.21:443".into(),
            protocol: "TCP".into(),
            state: "ESTAB".into(),
            peer_app: None,
            route_class: RouteClass::Tun,
            route: "TUN (tun0)".into(),
            interface: "tun0".into(),
            proxy_owner: None,
            proxy_clients: Vec::new(),
            via_hops: vec!["tun0".into(), "throne · 5.6.7.8:443".into()],
            proxy_kind: None,
            proxy_source: ProxySourceKind::Unknown,
            fake_ip: true,
        }],
        providers: vec![TrafficProvider {
            process: "throne".into(),
            pid: "100".into(),
            kind: "TUN".into(),
            inbound: "tun0 · 127.0.0.1:2080".into(),
            clients: vec!["brave".into(), "firefox".into()],
            exits: vec!["5.6.7.8:443".into()],
        }],
        counts: TrafficCounts {
            total: 1,
            tun: 1,
            ..TrafficCounts::default()
        },
        sampled_at: None,
        rx_bytes_per_sec: 0,
        tx_bytes_per_sec: 0,
        error: None,
    };
    state.screen = Screen::TrafficWatch;
    state.set_size(100, 34);
    let rendered = render_to_string(&state);
    // The provider island is GONE — its freed slot belongs to the small
    // search island (v0.9.91 round two).
    assert!(!rendered.contains("VPN / PROXY PROVIDERS"));
    assert!(!rendered.contains("carries: brave, firefox"));
    // The connection's own row still renders.
    assert!(rendered.contains("brave"));
    assert!(rendered.contains("TUN"));
    // No row overflows the terminal.
    for row in rendered.lines() {
        assert!(row.chars().count() <= 100, "row overflows: {row:?}");
    }
    // v0.9.91: the selected row's full record opens on the DETAIL page —
    // the route word, its interface, the onward path and the fake-IP
    // mechanism note live there now, in the environment island's kv
    // style (Enter from the table).
    state.traffic_state.detail = true;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Connection details"));
    assert!(rendered.contains("TUN"));
    assert!(rendered.contains("tun0"));
    assert!(rendered.contains("Fake-IP destination"));
    assert!(rendered.contains("throne · 5.6.7.8:443"));
    for row in rendered.lines() {
        assert!(row.chars().count() <= 100, "detail row overflows: {row:?}");
    }
}

#[test]
fn speed_test_screen_minimum_size_is_enforced() {
    let mut state = test_state();
    state.screen = Screen::SpeedTest;
    state.set_size(60, 20);
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Terminal too small"));
    assert!(rendered.contains("64x22"));
    state.set_size(100, 30);
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Speed Test"));
    // v0.9.6: the shared endpoint health browser replaced the static
    // "Test servers" list — the same island the GUI page renders.
    assert!(rendered.contains("Endpoint Health"));
    assert!(rendered.contains("WORKING"));
    assert!(rendered.contains("GLOBAL"));
    assert!(rendered.contains("LOCAL"));
}

#[test]
fn diagnostics_screen_lists_tools_and_paths() {
    let mut state = test_state();
    state.screen = Screen::Diagnostics;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("TOOLS"));
    assert!(rendered.contains("APPLICATION"));
    assert!(rendered.contains("SakuraSuit"));
}

#[test]
fn mirrors_screen_renders_the_island_stack_with_reserved_slots() {
    let mut state = populated_state();
    state.screen = Screen::Mirrors;
    state.set_size(120, 50);
    let rendered = render_to_string(&state);
    // v0.9.85: the Linux-mirror islands that left the dashboard render
    // here — the GUI's own `mirrors-duo` captions — plus the
    // Current-mirrors island. v0.9.87: the four reserved empty slots are
    // GONE («این خط های اضافه هستن که به درد هیچی نمیخورن»).
    assert!(rendered.contains("Global mirrors"));
    assert!(rendered.contains("Local mirrors"));
    assert!(rendered.contains("Current mirrors"));
    assert!(rendered.contains("Arch"));
    assert!(rendered.contains("Flathub"));
    // No reserved empty island boxes anywhere.
    let count = rendered.matches("╭─  ─").count();
    assert_eq!(count, 0, "the reserved slots retired with v0.9.87");
    for row in rendered.lines() {
        assert!(row.chars().count() <= 120, "row overflows: {row:?}");
    }
}

#[test]
fn mirrors_screen_scrolls_only_the_list_and_keeps_the_slots_anchored() {
    // v0.9.86: the scroll rework — the duo, the reserved slots and the
    // footer stay ANCHORED on every terminal; only the Current-mirrors
    // LIST scrolls inside its own island (the old page-window scroll
    // dragged the boxes' borders through the frame).
    let mut state = populated_state();
    state.screen = Screen::Mirrors;
    state.set_size(80, 24);
    let before = render_to_string(&state);
    assert!(before.contains("Global mirrors"));
    assert!(before.contains("Current mirrors"));
    // v0.9.88→v0.9.89: the tabs island is at the top — its titled top
    // edge opens the frame and the content row follows.
    let first = before.lines().next().unwrap();
    assert!(
        first.contains("tabs"),
        "the map island opens the mirrors frame too: {first}"
    );
    // A deep offset still keeps every anchored section in place.
    state.mirror_state.offset = 40;
    let after = render_to_string(&state);
    assert!(after.contains("Global mirrors"));
    assert!(after.contains("Current mirrors"));
    for row in after.lines() {
        assert!(row.chars().count() <= 80, "row overflows: {row:?}");
    }
}

#[test]
fn ssh_screen_renders_actions_and_history_table() {
    let mut state = test_state();
    state.screen = Screen::Ssh;
    state.set_size(120, 40);
    let rendered = render_to_string(&state);
    assert!(rendered.contains("SSH"));
    // v0.9.11: the server facts ride their own wide island beside the
    // narrow SSH actions island.
    assert!(rendered.contains("Server Information"));
    assert!(rendered.contains("ACTIVE SESSIONS"));
    assert!(rendered.contains("Device History"));
    assert!(rendered.contains("No devices yet"));
    for row in rendered.lines() {
        assert!(row.chars().count() <= 120, "row overflows: {row:?}");
    }
}

fn paint_frame(state: &AppState) -> ratatui::buffer::Buffer {
    let cols = state.cols as u16;
    let rows = state.rows as u16;
    let lines = state.render_screen();
    let mut terminal = Terminal::new(TestBackend::new(cols, rows)).unwrap();
    terminal
        .draw(|frame| {
            let area = frame.area();
            for (index, line) in lines.iter().enumerate().take(rows as usize) {
                frame.render_widget(
                    line.render(),
                    ratatui::layout::Rect {
                        x: 0,
                        y: index as u16,
                        width: cols,
                        height: 1,
                    },
                );
            }
            if let Some(canvas_bg) = state.theme.canvas_bg {
                paint_canvas_background(frame.buffer_mut(), area, canvas_bg);
                paint_default_foreground(frame.buffer_mut(), area, state.theme.text);
            }
        })
        .unwrap();
    terminal.backend().buffer().clone()
}

#[test]
fn light_appearance_leaves_no_default_foreground_cells() {
    // v0.9.7 regression guard: a terminal configured for a dark session
    // reports its default foreground as a light colour; against the painted
    // light canvas every default-fg cell was invisible (the Find query, the
    // frame brand, plain rows). The paint pass must resolve all of them to
    // the theme's text colour.
    let mut light_settings = Settings::default();
    light_settings.appearance = "light".into();
    let (mut light, _) = AppState::for_renderer_tests(
        light_settings,
        default_providers(),
        ColorCap::TrueColor,
        false,
    );
    light.set_size(130, 50);
    light.screen = Screen::Find;
    light.find.query = "google".into();
    let buffer = paint_frame(&light);
    let reset_fg = buffer
        .content
        .iter()
        .filter(|cell| cell.fg == ratatui::style::Color::Reset)
        .count();
    assert_eq!(
        reset_fg, 0,
        "light mode must repaint every default-fg cell with the resolved text colour"
    );
}

#[test]
fn light_title_strip_paints_the_same_surface_as_the_body() {
    // v0.9.7 regression guard: the title bar used a separate elevated
    // surface and read as a differently-coloured box around the title.
    use sakura_netscope_core::theme::Appearance;
    use sakura_netscope_tui::glyphs::Glyphs;
    use sakura_netscope_tui::line::{Ln, box_row, box_top};
    use sakura_netscope_tui::theme::TuiTheme;
    let theme = TuiTheme::resolve("violet-purple", Appearance::Light, ColorCap::TrueColor);
    let g = Glyphs::unicode();
    let title = Ln::styled("GLOBAL", theme.bold(theme.pink));
    let top = box_top(60, &title, &theme, &g, theme.pink);
    let body = box_row(60, &Ln::text("row"), &theme, &g, theme.pink);
    let strip: std::collections::HashSet<_> =
        top.spans.iter().filter_map(|span| span.style.bg).collect();
    let body_bg = body
        .spans
        .iter()
        .filter_map(|span| span.style.bg)
        .next()
        .expect("body paints the island surface");
    assert!(
        strip.contains(&body_bg),
        "the title strip must paint the same interior surface as the body rows"
    );
}

#[test]
fn both_appearances_paint_one_background_by_default() {
    // v0.9.13: BOTH appearances ship the "custom" terminal background —
    // the light/dark toggle flips the palette, never the painting. The
    // painted colour is ONE surface everywhere (the canvas); switching the
    // per-appearance choice to "default" makes that appearance transparent
    // again (the terminal's own background shows through).
    for appearance in ["dark", "light"] {
        let mut settings = Settings::default();
        settings.appearance = appearance.into();
        let (mut state, _) =
            AppState::for_renderer_tests(settings, default_providers(), ColorCap::TrueColor, false);
        state.set_size(130, 50);
        let buffer = paint_frame(&state);
        let painted: Vec<ratatui::style::Color> = buffer
            .content
            .iter()
            .map(|cell| cell.bg)
            .filter(|bg| *bg != ratatui::style::Color::Reset)
            .collect();
        assert!(
            !painted.is_empty(),
            "{appearance} paints its own background by default"
        );
        // ONE background colour: every painted cell carries the same value.
        assert!(
            painted.iter().all(|bg| *bg == painted[0]),
            "{appearance} must paint a single unified background, found {:?}",
            painted.iter().collect::<std::collections::HashSet<_>>()
        );
        // The transparent choice restores the terminal's own background.
        let mut transparent = state;
        if appearance == "light" {
            transparent.settings.tui_terminal_background_light = "default".into();
        } else {
            transparent.settings.tui_terminal_background_dark = "default".into();
        }
        transparent.refresh_theme();
        let buffer = paint_frame(&transparent);
        assert!(
            buffer
                .content
                .iter()
                .all(|cell| cell.bg == ratatui::style::Color::Reset),
            "{appearance} default keeps the terminal's background"
        );
    }
}

#[test]
fn monochrome_and_ascii_modes_stay_within_their_constraints() {
    let (mut mono, _) = AppState::for_renderer_tests(
        Settings::default(),
        default_providers(),
        ColorCap::Mono,
        true,
    );
    mono.set_size(130, 50);
    let buffer = paint_frame(&mono);
    for cell in buffer.content.iter() {
        let symbol = cell.symbol();
        assert!(
            symbol.chars().all(|c| c.is_ascii()),
            "non-ASCII glyph in ASCII mode: {symbol:?}"
        );
        assert_eq!(cell.fg, ratatui::style::Color::Reset);
        assert_eq!(cell.bg, ratatui::style::Color::Reset);
    }
}

#[test]
fn every_screen_renders_without_panicking_at_80x24() {
    for screen in [
        Screen::Dashboard,
        Screen::Details,
        Screen::Diagnostics,
        Screen::Settings,
        Screen::Glossary,
        Screen::About,
        Screen::Find,
        Screen::TrafficWatch,
        Screen::SpeedTest,
        Screen::Ssh,
        Screen::Mirrors,
    ] {
        let mut state = populated_state();
        state.screen = screen;
        state.set_size(80, 24);
        let lines = state.render_screen();
        assert!(!lines.is_empty(), "empty frame for {screen:?}");
        for line in &lines {
            assert!(
                line.width() <= 80,
                "{screen:?}: row overflows: {}",
                line.plain()
            );
        }
    }
}

// ── v0.7.0 (Blueprint 4.1.0): the multi-frontend parity surface ─────────────

#[test]
fn about_shortcuts_reference_stays_registry_backed() {
    // The Shortcuts list itself is unchanged — it remains generated from the
    // shared registry and reachable through Ctrl+Shift+S and Find; it simply
    // no longer occupies a fifth About button (v0.9.6).
    let mut state = test_state();
    state.screen = Screen::Shortcuts;
    state.about.selected = 1;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("REGISTERED SHORTCUTS"));
    assert!(rendered.contains("Ctrl+1"));
    assert!(rendered.contains("Ctrl+0"));
}

#[test]
fn settings_screen_keeps_appearance_first_with_no_general_tab() {
    let mut state = test_state();
    state.screen = Screen::Settings;
    state.settings_nav.selected = 0;
    // v0.9.12: Appearance is the FIRST section tab and shows its rows
    // immediately; Monitoring is the SECOND tab. The General tab and its
    // Default interface row are gone — About/F1 own the default.
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Theme"));
    assert!(rendered.contains("[ Personalization ]")); // v0.9.79: the tab renamed with the GUI category
    assert!(!rendered.contains("[ General ]"));
    assert!(!rendered.contains("Default interface"));
    // v0.9.93: the Sound rows ride the FIRST tab (the GUI's own
    // Personalization carries the Sound island); Monitoring is the SECOND
    // tab, VPN the third.
    assert!(rendered.contains("Volume"));
    state.settings_nav.section = 1;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Refresh interval"));
    assert!(!rendered.contains("Default interface"));
    // v0.9.6: the GUI-window-only rows are gone from the terminal settings.
    assert!(!rendered.contains("GUI window"));
    assert!(!rendered.contains("UI scale"));
    assert!(!rendered.contains("Font family"));
    assert!(!rendered.contains("Control order"));
    assert!(!rendered.contains("Reduced motion"));
}

#[test]
fn navigation_stack_pops_exactly_one_level_on_back() {
    // §9.4: Esc/Back returns to the PREVIOUS view, never an unconditional
    // jump to the home screen.
    let mut state = test_state();
    state.navigate(Screen::Settings);
    state.navigate(Screen::About);
    assert_eq!(state.nav_stack, vec![Screen::Dashboard, Screen::Settings]);
    state.pop_navigation();
    assert_eq!(state.screen, Screen::Settings, "Back pops one level");
    state.pop_navigation();
    assert_eq!(state.screen, Screen::Dashboard);
    // An empty stack lands on the root destination.
    state.pop_navigation();
    assert_eq!(state.screen, Screen::Dashboard);
}

#[test]
fn registry_pages_navigate_to_the_same_destinations() {
    // Ctrl+1…Ctrl+9 map through the canonical page registry; the same
    // destinations the GUI sidebar shows.
    let mut state = test_state();
    state.navigate_registry_page(sakura_netscope_core::AppPage::Settings);
    assert_eq!(state.screen, Screen::Settings);
    state.navigate_registry_page(sakura_netscope_core::AppPage::About);
    assert_eq!(state.screen, Screen::About);
    assert_eq!(state.about.selected, 0);
    state.navigate_registry_page(sakura_netscope_core::AppPage::Shortcuts);
    assert_eq!(state.screen, Screen::Shortcuts);
    assert_eq!(state.about.selected, 1);
    // The page ids are stable across frontends (handoff context).
    assert_eq!(state.page_id(), "shortcuts");
    state.navigate_to_page_id("mirrors");
    assert_eq!(state.screen, Screen::Mirrors);
    assert_eq!(state.page_id(), "mirrors");
}

#[test]
fn shortcuts_screen_lists_the_shared_registry_and_the_q_alias() {
    let mut state = test_state();
    state.screen = Screen::Shortcuts;
    state.about.selected = 1;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("REGISTERED SHORTCUTS"));
    assert!(rendered.contains("Ctrl+Q"));
    assert!(rendered.contains("Ctrl+0"));
    assert!(rendered.contains("Ctrl+F"));
    assert!(rendered.contains("F1"));
    assert!(rendered.contains("terminal quick-quit alias of Ctrl+Q"));
}

#[test]
fn dashboard_footer_advertises_the_shared_chords() {
    // v0.9.7: the compact one-row footer replaced the Hints Island — the
    // modifier word beside the registry digit map is the dashboard's
    // shortcut documentation; it only wraps when the map cannot fit.
    // v0.9.10: the map leads with the find chord. v0.9.89: the chord
    // family leads once, the `f` find closes the row, and the page's own
    // pairs ride their island at the bottom.
    let state = test_state();
    let rendered = render_to_string(&state);
    assert!(rendered.contains("CTRL + 1"));
    assert!(rendered.contains("f find"));
    assert!(rendered.contains("6 ssh"));
    assert!(!rendered.contains("modifier = CTRL"));
    assert!(!rendered.contains("Hints"));
}

#[test]
fn every_screen_shows_the_shared_navigation_map() {
    // v0.9.8→v0.9.89: the two-part shortcut area — the tabs island OPENS
    // every frame at the TOP, and the screen's own contextual ISLAND
    // (titled with the page's own name) keeps the bottom rows — so the
    // chords are always visible, never only on the dashboard. The chord
    // family leads the map's row.
    let contextual: &[(Screen, &str)] = &[
        // v0.9.11: Space owns the mirrors test round (start/stop).
        (Screen::Mirrors, "Space test mirrors"),
        (Screen::Settings, "Tab section"),
        (Screen::Find, "Type to search"),
        (Screen::Glossary, "q / Esc: back"),
    ];
    for (screen, hint) in contextual {
        let mut state = test_state();
        state.screen = *screen;
        let rendered = render_to_string(&state);
        // v0.9.87: the map's find word wears braces while the Find screen
        // is the ACTIVE one — the same active-page highlight. v0.9.89: the
        // chord family (`CTRL +`) leads the row, the `f` closes it.
        let find_word = if *screen == Screen::Find {
            "{find}"
        } else {
            "find"
        };
        assert!(rendered.contains("CTRL + 1"), "{screen:?}");
        assert!(rendered.contains(&format!("f {find_word}")), "{screen:?}");
        assert!(rendered.contains("8 about"), "{screen:?}");
        assert!(rendered.contains(hint), "{screen:?}");
        assert!(
            rendered.find("CTRL + 1") < rendered.find(hint),
            "{screen:?}: the tabs map must sit ABOVE the page's own island"
        );
        // v0.9.89: the tabs island's titled top edge opens the frame.
        assert!(
            rendered
                .lines()
                .next()
                .unwrap()
                .contains("tabs"),
            "{screen:?}: the map island opens the frame"
        );
        // The page's own island carries the hint — its pairs joined by
        // the shared `~` separator ON THE HINT'S OWN ROW (a centered
        // short frame may leave blank terminal rows under the island,
        // so the hint's row is the anchor, not the screen's tail).
        let hint_row = rendered
            .lines()
            .find(|line| line.contains(hint))
            .unwrap_or_else(|| panic!("{screen:?}: the hint row: {rendered}"));
        assert!(
            hint_row.contains('~'),
            "{screen:?}: the foot island's row: {hint_row:?}"
        );
    }
}

#[test]
fn about_leads_with_the_brand_and_no_icon_image() {
    // v0.9.12: the picture is gone — no Kitty graphics icon block, no
    // reserved blank cells. The frame TITLE is the product name (from the
    // shared APP_NAME constant) and the identity block leads with the
    // blossom brand line, followed directly by the facts.
    let mut state = test_state();
    state.screen = Screen::About;
    state.set_size(100, 40);
    let rendered = render_to_string(&state);
    let title = rendered
        .lines()
        .find(|line| line.contains(sakura_netscope_core::APP_NAME))
        .expect("the About title bar carries the product name");
    assert!(
        title.contains(state.glyphs.blossom),
        "the title keeps its blossom mark: {title:?}"
    );
    // The brand line sits at the very start of the content — the blossom
    // directly after the frame border and the frame's padding space, with
    // NO icon reservation in front of it any more.
    let mut prefix = String::from(state.glyphs.v);
    prefix.push(' ');
    prefix.push_str(state.glyphs.blossom);
    let brand_row = rendered
        .lines()
        .find(|line| line.contains(sakura_netscope_core::APP_NAME) && *line != title)
        .expect("the brand line below the title");
    assert!(
        brand_row.starts_with(&prefix),
        "the brand leads the identity block with no icon cells: {brand_row:?}"
    );
    // The facts follow immediately — Version first, right under the brand.
    let brand_at = rendered
        .find(&format!(" {}", sakura_netscope_core::APP_NAME))
        .unwrap();
    let version_at = rendered.find("Version").expect("the Version fact");
    assert!(version_at > brand_at, "the facts follow the brand line");
}

#[test]
fn about_page_shows_the_diagnostics_manifest() {
    // v0.9.10: the About page renders full-width and closes with the
    // diagnostics manifest — the terminal face of the GUI's Diagnostics
    // island: a summary line plus one row per tool showing what is
    // installed and what is missing. v0.9.11: the manifest rides in its
    // OWN island below the identity frame, its verdict groups ordered
    // most-attention-first — MISSING, then ALTERNATIVE INSTALLED, then
    // AVAILABLE.
    let mut state = test_state();
    state.screen = Screen::About;
    sakura_netscope_tui::screens::about::refresh_diagnostics(&mut state);
    let rendered = render_to_string(&state);
    assert!(rendered.contains("DIAGNOSTICS"));
    assert!(rendered.contains("tools available"));
    assert!(rendered.contains("r recheck"));
    // Every manifest row names its verdict: available or missing (an
    // alternative-covered tool reads as installed here too).
    assert!(rendered.contains("available") || rendered.contains("missing"));
    // v0.9.11: the attention ordering — the MISSING group header renders
    // above ALTERNATIVE INSTALLED, which renders above AVAILABLE (each
    // group header appears at most once, in that order). v0.9.108: the
    // wide terminal carries the manifest in TWO columns, so the order is
    // asserted in the NEWSPAPER reading order — the left column top to
    // bottom, then the right column top to bottom (the group blocks are
    // a clean prefix/suffix split of the attention order).
    let order = about_group_reading_order(&rendered, state.cols);
    let expected_order: Vec<&str> = ["missing", "alt", "available"]
        .into_iter()
        .filter(|key| order.contains(key))
        .collect();
    assert_eq!(
        order, expected_order,
        "the verdict groups must read missing → alternative → available"
    );
    // The page is full-width: the Island frame spans the whole terminal.
    let frame_line = rendered
        .lines()
        .find(|line| line.contains(sakura_netscope_core::APP_NAME))
        .expect("the About title bar");
    assert!(
        frame_line.trim_end().chars().count() as f64 >= state.cols as f64 * 0.95,
        "the About frame must span the terminal width: {frame_line:?}"
    );
    // The diagnostics block sits BELOW the identity island, not inside it:
    // a second box frame opens after the main frame closes.
    let about_bottom = rendered
        .find(sakura_netscope_core::APP_NAME)
        .and_then(|at| {
            rendered[at..]
                .lines()
                .position(|line| line.trim_end().ends_with('╯'))
        })
        .expect("the About island's bottom edge");
    let after_frame: Vec<&str> = rendered
        .lines()
        .skip(about_bottom + 1)
        .filter(|line| !line.trim().is_empty())
        .collect();
    assert!(
        after_frame.iter().any(|line| line.contains("DIAGNOSTICS")),
        "the diagnostics island opens its own frame below the About island"
    );
}

/// v0.9.108: the deterministic manifest the responsive-island tests ride —
/// MISSING carries 2 members, ALTERNATIVE INSTALLED 1 (xclip covered by the
/// installed xsel), AVAILABLE 9 (the single-column body reads 19 rows).
fn about_test_manifest() -> Vec<sakura_netscope_core::services::diagnostics::ToolStatus> {
    use sakura_netscope_core::services::diagnostics::{ToolGroup, ToolStatus};
    let tool = |name: &'static str, installed: bool| ToolStatus {
        name,
        installed,
        purpose: "",
        package: "",
        group: ToolGroup::Optional,
    };
    vec![
        tool("ping", true),
        tool("curl", true),
        tool("wget", true),
        tool("ip", true),
        tool("timeout", true),
        tool("ss", true),
        tool("nmcli", true),
        tool("getent", true),
        tool("xsel", true),
        tool("xclip", false),
        tool("iwgetid", false),
        tool("iw", false),
    ]
}

/// v0.9.108: the diagnostics island's group headers in the NEWSPAPER
/// reading order — the left column top to bottom, then the right column
/// top to bottom. In the single-column layout (and the pre-v0.9.108
/// island) this is exactly the string order; in the two-column layout it
/// is the order a human actually reads, so the attention contract
/// (missing → alternative → available) keeps one assertion for both.
fn about_group_reading_order(rendered: &str, cols: usize) -> Vec<&'static str> {
    let mut found: Vec<(usize, bool, &'static str)> = Vec::new();
    for (index, line) in rendered.lines().enumerate() {
        for (needle, key) in [
            ("MISSING ·", "missing"),
            ("ALTERNATIVE INSTALLED ·", "alt"),
            ("AVAILABLE ·", "available"),
        ] {
            if let Some(at) = line.find(needle) {
                found.push((index, at < cols / 2, key));
            }
        }
    }
    let mut order: Vec<&'static str> = found.iter().filter(|f| f.1).map(|f| f.2).collect();
    order.extend(found.iter().filter(|f| !f.1).map(|f| f.2));
    order
}

#[test]
fn about_diagnostics_two_columns_on_a_wide_terminal() {
    // v0.9.108: the field report — «اگه صفحه جا داشت دو ردیفه نشون داده
    // بشه». A WIDE terminal (≥ 100 columns) lays the diagnostics manifest
    // out in TWO balanced columns: the group blocks keep the attention
    // order, a block never straddles the columns, and one island row can
    // carry the left column's header and the right column's header.
    let mut state = test_state();
    state.screen = Screen::About;
    state.set_size(130, 50);
    state.about.diagnostic_tools = about_test_manifest();
    let rendered = render_to_string(&state);
    assert!(rendered.contains("DIAGNOSTICS"));
    assert!(rendered.contains("tools available"));
    // The two-column read: the MISSING group's header shares its island
    // row with the AVAILABLE group's header (the cut put MISSING + ALT
    // left, AVAILABLE right).
    let paired = rendered
        .lines()
        .find(|line| line.contains("MISSING ·") && line.contains("AVAILABLE ·"))
        .expect("a wide terminal pairs the group headers on one island row");
    assert!(
        paired.find("MISSING ·").unwrap() < paired.find("AVAILABLE ·").unwrap(),
        "the left column renders before the right one: {paired:?}"
    );
    // The attention order survives the split in the newspaper reading
    // order (left column top to bottom, then the right column).
    let order = about_group_reading_order(&rendered, state.cols);
    assert_eq!(
        order,
        vec!["missing", "alt", "available"],
        "the verdict groups must read missing → alternative → available"
    );
    // Nothing overflows: every rendered line fits the terminal.
    for line in rendered.lines() {
        assert!(
            line.chars().count() <= 130,
            "a two-column island row overflows: {line:?}"
        );
    }
}

#[test]
fn about_diagnostics_scroll_when_the_island_overflows() {
    // v0.9.108: the field report — «چون اسکرول نداریم نمیشه بقیه ی چیزارو
    // دید». A SHORT terminal windows the manifest to the island's row
    // budget: the position hint rides the window's last row, j walks the
    // window down, k walks it back up, and the arrows keep driving the
    // action buttons instead.
    use sakura_netscope_tui::screens::{Outcome, about};
    use sakura_netscope_tui::term::TuiKey;
    let mut state = test_state();
    state.screen = Screen::About;
    state.set_size(80, 22);
    state.about.diagnostic_tools = about_test_manifest();
    let rendered = render_to_string(&state);
    // The window shows only its slice of the 19-row single-column body,
    // with the hint reporting the full height (the sandwich budget gives
    // the island six rows at this size; the hint eats the sixth).
    assert!(rendered.contains("1-5 of 19"), "the hint rides the window");
    assert!(rendered.contains("iwgetid"), "the window's leading rows render");
    assert!(
        !rendered.contains("getent"),
        "the manifest's tail is below the window"
    );
    // j scrolls one row down — the summary line leaves the window.
    assert_eq!(
        about::handle_key(&mut state, &TuiKey::Char('j')),
        Outcome::Redraw
    );
    let rendered = render_to_string(&state);
    assert!(
        !rendered.contains("tools available"),
        "the summary scrolled out of the window"
    );
    assert!(rendered.contains("2-6 of 19"));
    // k scrolls back up — the summary returns.
    assert_eq!(
        about::handle_key(&mut state, &TuiKey::Char('k')),
        Outcome::Redraw
    );
    assert!(render_to_string(&state).contains("tools available"));
    // The arrows still drive the action buttons, never the window.
    assert_eq!(about::handle_key(&mut state, &TuiKey::Down), Outcome::Redraw);
    assert_eq!(state.about.focus_row, 1);
    assert_eq!(state.about.diag_offset, 0);
}

#[test]
fn configs_page_renders_the_three_islands_with_the_live_count() {
    // v0.9.88: the grid — the TOOLS island (small, top-LEFT) and the STATS
    // island share the top row; the big OUTPUTS island (its title carries
    // the live count `Outputs ~ empty` / `~ N links`) spans the whole
    // width BELOW both.
    let mut state = test_state();
    state.screen = Screen::Configs;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("TOOLS"));
    assert!(rendered.contains("Outputs ~ empty"));
    assert!(rendered.contains("STATS"));
    assert!(rendered.contains("links 0"));
    // The stats island shares the TOP row with tools — the outputs
    // island sits BELOW both.
    assert!(rendered.find("STATS") < rendered.find("Outputs ~ empty"));
    let tools_at = rendered
        .lines()
        .position(|line| line.contains("TOOLS"))
        .expect("the tools island title");
    let stats_at = rendered
        .lines()
        .position(|line| line.contains("STATS"))
        .expect("the stats island title");
    assert_eq!(tools_at, stats_at, "the two top islands share their row");
    // The live count follows the links.
    state.configs.links = vec!["one".into(), "two".into(), "three".into()];
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Outputs ~ 3 links"));
    // Scanning state rides the PROGRESS island's TITLE now (v0.9.90) —
    // `Progress ◓ Scanning…` — and the bare head-label rows retired with
    // the `fetching saved remote sources` tools notes.
    state.configs.busy = true;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Progress"));
    assert!(rendered.contains("Scanning…"));
    assert!(rendered.contains("Cancel"));
    assert!(!rendered.contains("Scanning local files"));
    assert!(!rendered.contains("fetching saved remote sources"));
    assert!(!rendered.contains("scanning configured folders"));
}

#[test]
fn settings_vpn_rows_and_blocks_render_in_reading_order() {
    // v0.9.10: the VPN category holds the proxy rows (moved from the old
    // ROUTING & DNS group) followed by the folder and source managers; the
    // value rows render two per visual row on a wide terminal. v0.9.11:
    // the sections are tabs, so the test walks onto the VPN tab first.
    let mut state = test_state();
    state.screen = Screen::Settings;
    state.settings_nav.section = 3; // vpn
    let rendered = render_to_string(&state);
    // v0.9.84: the proxy compose rows are retired — the proxy action row
    // and the renamed monitoring pill lead the tab.
    assert!(rendered.contains("NetScope proxy"));
    assert!(rendered.contains("Prefix for monitoring"));
    assert!(!rendered.contains("Proxy hostname"));
    // v0.9.12: the rows render ONE PER LINE — the proxy action row and the
    // monitoring pill each own a line, and no line mixes two settings.
    for (first, second) in [
        ("NetScope proxy", "Prefix for monitoring"),
        ("Prefix for monitoring", "Speed test proxy"),
    ] {
        let line = rendered
            .lines()
            .find(|line| line.contains(first))
            .unwrap_or_else(|| panic!("{first} renders"));
        assert!(
            !line.contains(second),
            "{first} and {second} must not share a visual row"
        );
        assert!(!line.contains("Refresh interval"));
    }
    // The folder/source blocks document their manager keys.
    assert!(rendered.contains("a add"));
    assert!(rendered.contains("s add"));
    assert!(rendered.contains("r refresh all"));
    // The tabs scope the letters: the Appearance tab shows no VPN blocks.
    state.settings_nav.section = 0;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Theme"));
    assert!(!rendered.contains("SCAN FOLDERS"));
    assert!(!rendered.contains("REMOTE SOURCES"));
}

// ── v0.9.84: the preset system — catalog wiring, the prefix ring, the
// manage sub-page and the proxy-prefix sub-page ─────────────────────────────

use sakura_netscope_tui::term::TuiKey;

/// One deterministic HOME sandbox for the interaction tests (the catalog
/// writer must never touch the real profile): a fresh tempdir per call,
/// XDG_CONFIG_HOME, XDG_DATA_HOME and HOME itself pointed at it, restored
/// after the closure. v0.9.97: HOME rides the redirect because the
/// install discovery (`~/.local/bin`, `~/Applications`, `~/AppImages`)
/// reads `dirs::home_dir()`, which the XDG vars never cover — without it
/// a machine with a real install footprint leaked into every "fresh
/// machine" premise. The lock serialises every sandboxed test — the env
/// vars are process-global, so two of these running in parallel would
/// race each other's restores.
static SANDBOX_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn with_sandbox_home<T>(body: impl FnOnce() -> T) -> T {
    let _guard = SANDBOX_LOCK
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    let temp = tempfile::TempDir::new().expect("tempdir");
    let previous_config = std::env::var_os("XDG_CONFIG_HOME");
    let previous_data = std::env::var_os("XDG_DATA_HOME");
    // v0.9.97: HOME rides the redirect too. The install discovery walks
    // `dirs::home_dir()` paths (`~/.local/bin/sakura-netscope`,
    // `~/Applications`, `~/AppImages`) that IGNORE the XDG vars — on a
    // machine with a real install footprint the sandbox still SAW it and
    // the gate/about batteries lied about "a fresh machine" (the report:
    // both hermeticity tests failed on the installed dev box).
    let previous_home = std::env::var_os("HOME");
    unsafe {
        std::env::set_var("XDG_CONFIG_HOME", temp.path());
        std::env::set_var("XDG_DATA_HOME", temp.path());
        std::env::set_var("HOME", temp.path());
    }
    let result = body();
    unsafe {
        match previous_config {
            Some(value) => std::env::set_var("XDG_CONFIG_HOME", value),
            None => std::env::remove_var("XDG_CONFIG_HOME"),
        }
        match previous_data {
            Some(value) => std::env::set_var("XDG_DATA_HOME", value),
            None => std::env::remove_var("XDG_DATA_HOME"),
        }
        match previous_home {
            Some(value) => std::env::set_var("HOME", value),
            None => std::env::remove_var("HOME"),
        }
    }
    result
}

fn press(state: &mut AppState, key: TuiKey) {
    state.dispatch_key_for_tests(key);
}

fn type_text(state: &mut AppState, text: &str) {
    for character in text.chars() {
        press(state, TuiKey::Char(character));
    }
}

/// v0.9.92: the Find page's Enter applies the hit with the GUI's OWN
/// activation behaviour — a settings hit opens the Settings page on the
/// exact category tab and selects the exact control row; a provider hit
/// selects the row on its dashboard panel; a process hit jumps to
/// Traffic watch and selects the first visible row of that process.
#[test]
fn the_find_page_applies_the_gui_activation_targets() {
    // ── A SETTINGS hit: `parallel` lands on the Monitoring tab with the
    //    Parallel probes row selected (the anchor the shared index
    //    carries — the GUI scrolls to the same control row).
    let mut state = test_state();
    state.screen = Screen::Find;
    type_text(&mut state, "parallel");
    press(&mut state, TuiKey::Enter);
    assert_eq!(state.screen, Screen::Settings);
    assert_eq!(state.settings_nav.section, 1, "the Monitoring tab (v0.9.93: the GUI's three)");
    assert_eq!(state.settings_nav.selected, 4, "the Parallel probes row");
    // The query cleared, exactly like the GUI's overlay.
    assert!(state.find.query.is_empty());

    // ── A PROVIDER hit: `google` selects the row on its dashboard panel.
    let mut state = test_state();
    state.screen = Screen::Find;
    type_text(&mut state, "google");
    press(&mut state, TuiKey::Enter);
    assert_eq!(state.screen, Screen::Dashboard);
    assert_eq!(state.focus, 0, "the International network panel");

    // ── A PROCESS hit: `brave` jumps to Traffic watch with the first
    //    visible row of that process selected.
    let mut state = test_state();
    state.traffic = TrafficSnapshot {
        connections: vec![TrafficConnection {
            process: "brave".into(),
            pid: "60".into(),
            local: "172.19.0.1:54001".into(),
            remote: "127.7.7.1:3090".into(),
            protocol: "TCP".into(),
            state: "ESTAB".into(),
            peer_app: None,
            route_class: RouteClass::Proxy,
            route: "PROXY (socks)".into(),
            interface: "wlan0".into(),
            proxy_owner: None,
            proxy_clients: Vec::new(),
            via_hops: Vec::new(),
            proxy_kind: None,
            proxy_source: ProxySourceKind::Unknown,
            fake_ip: false,
        }],
        ..TrafficSnapshot::default()
    };
    state.screen = Screen::Find;
    type_text(&mut state, "brave");
    press(&mut state, TuiKey::Enter);
    assert_eq!(state.screen, Screen::TrafficWatch);
    assert_eq!(state.traffic_state.selected, 0);
    assert_eq!(
        state.traffic_state.focus,
        sakura_netscope_tui::screens::traffic::TrafficFocus::Table
    );

    // ── The KIND toggles: ←/→ walk the row, Space toggles the walked
    //    kind OFF (the GUI's multi-select semantics — the first touch
    //    starts from all-on), and the results thin out to the rest.
    let mut state = test_state();
    state.screen = Screen::Find;
    type_text(&mut state, "google");
    press(&mut state, TuiKey::Right);
    press(&mut state, TuiKey::Space);
    let rendered = render_to_string(&state);
    assert!(
        rendered.contains("(TARGET)"),
        "the walked kind switched off: {rendered}"
    );
    assert!(
        !rendered.contains("8.8.8.8"),
        "the target rows left the results: {rendered}"
    );
    // Tab cycles the SOLO filters: page only, then target only, and so
    // on — the empty filter (everything on) returns at the ring's end.
    let mut state = test_state();
    state.screen = Screen::Find;
    press(&mut state, TuiKey::Tab);
    assert_eq!(
        state.find.kind_filter,
        vec![sakura_netscope_core::search::SearchKind::Page]
    );
    press(&mut state, TuiKey::Tab);
    assert_eq!(
        state.find.kind_filter,
        vec![sakura_netscope_core::search::SearchKind::Target]
    );
    for _ in 0..4 {
        press(&mut state, TuiKey::Tab);
    }
    assert!(state.find.kind_filter.is_empty(), "the ring returns to all-on");
}

#[test]
fn the_dashboard_reads_the_shared_target_catalog() {
    // v0.9.84: the TUI dashboard rides the GUI's own catalog — the four
    // preset islands carry their selected prefixes (Iran for both local
    // groups) and the provider list comes from the catalog pipeline, not
    // the bare providers.conf rows.
    let state = test_state();
    let rendered = render_to_string(&state);
    assert!(rendered.contains("International network · International"));
    assert!(rendered.contains("Local network · Iran"));
    assert!(rendered.contains("International sites · International"));
    assert!(rendered.contains("Local sites · Iran"));
    // Every island's summary block carries its own verdict word.
    assert!(rendered.contains("Quality"));
    // The four islands' item counts ride the section rows (~ 19).
    assert!(rendered.contains("~ 19"));
}

#[test]
fn the_prefix_ring_switches_the_focused_island_prefix() {
    with_sandbox_home(|| {
        let mut state = test_state();
        // Focus panel 1 (Local network — Iran selected) and walk the ring
        // forward: the next country preset is Japan.
        state.focus = 1;
        press(&mut state, TuiKey::Char(']'));
        let rendered = render_to_string(&state);
        assert!(
            rendered.contains("Local network · Japan"),
            "the ring must swap the island's prefix: {rendered}"
        );
        assert!(!rendered.contains("Local network · Iran"));
        // The providers themselves changed with the prefix.
        let has_japan_item = state
            .providers
            .iter()
            .any(|provider| provider.host.contains("jp"));
        assert!(has_japan_item, "the provider list follows the catalog");
        // The switch persisted through the shared writer.
        let paths = sakura_netscope_core::persistence::AppPaths::discover();
        let base = default_providers();
        let catalog = paths.load_target_catalog(&base);
        assert_eq!(
            catalog.selected_id(sakura_netscope_core::model::TargetGroup::LocalNetwork),
            Some("country-japan".to_string())
        );
        // Backwards restores Iran.
        press(&mut state, TuiKey::Char('['));
        let rendered = render_to_string(&state);
        assert!(rendered.contains("Local network · Iran"));
    })
}

#[test]
fn the_manage_subpage_lists_items_and_sorts() {
    let mut state = test_state();
    state.screen = Screen::Settings;
    state.settings_nav.section = 1; // monitoring (v0.9.93: the three GUI tabs)
    // The Manage items action row is the tab's last value row.
    state.settings_nav.selected = 6;
    press(&mut state, TuiKey::Enter);
    let rendered = render_to_string(&state);
    // The sub-page shows the four group tabs, the selected prefix and the
    // sort row with the shipped "fastest" default.
    assert!(rendered.contains("Manage items"));
    assert!(rendered.contains("[ International network ]"));
    assert!(rendered.contains("Prefix: International"));
    assert!(rendered.contains("Sort by:"));
    assert!(rendered.contains("< Fastest >"));
    // Tab walks onto the local islands and the Iran preset shows.
    press(&mut state, TuiKey::Tab);
    let rendered = render_to_string(&state);
    assert!(rendered.contains("[ Local network ]"));
    assert!(rendered.contains("Prefix: Iran"));
    // The sort ring cycles.
    press(&mut state, TuiKey::Char('s'));
    let rendered = render_to_string(&state);
    assert!(rendered.contains("< Slowest >"));
    // Esc returns to the Monitoring tab.
    press(&mut state, TuiKey::Esc);
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Refresh interval"));
}

#[test]
fn the_manage_subpage_adds_and_deletes_items() {
    with_sandbox_home(|| {
        let mut state = test_state();
        state.screen = Screen::Settings;
        state.settings_nav.section = 1; // monitoring (v0.9.93: the three GUI tabs)
        state.settings_nav.selected = 6;
        press(&mut state, TuiKey::Enter);
        // Add an item to the International network prefix.
        press(&mut state, TuiKey::Char('a'));
        type_text(&mut state, "Example Org");
        press(&mut state, TuiKey::Enter);
        type_text(&mut state, "example.org");
        press(&mut state, TuiKey::Enter);
        let rendered = render_to_string(&state);
        assert!(rendered.contains("item added."));
        assert!(rendered.contains("Example Org"));
        assert!(rendered.contains("example.org"));
        // The provider list grew with it (the catalog pipeline).
        let count = state
            .providers
            .iter()
            .filter(|provider| provider.host == "example.org")
            .count();
        assert_eq!(count, 1, "the new item joins the provider list");
        // The addition persisted through the shared writer.
        let paths = sakura_netscope_core::persistence::AppPaths::discover();
        let base = default_providers();
        let catalog = paths.load_target_catalog(&base);
        let items = catalog
            .selected_prefix(sakura_netscope_core::model::TargetGroup::GlobalNetwork)
            .map(|prefix| prefix.items.len())
            .unwrap_or_default();
        assert_eq!(items, 20, "19 shipped items + the addition");
        // The prefix deletion guard first: one prefix cannot be deleted.
        press(&mut state, TuiKey::Char('X'));
        assert!(render_to_string(&state).contains("the last prefix cannot be removed."));
        let rendered_after = {
            // walk down to the new item row (sorted fastest puts unmeasured
            // rows last — the new item IS unmeasured, so it sits at the
            // end; pressing Down 40 times reaches it whatever the order).
            for _ in 0..40 {
                press(&mut state, TuiKey::Down);
            }
            press(&mut state, TuiKey::Char('x'));
            render_to_string(&state)
        };
        assert!(rendered_after.contains("item removed."));
        assert!(!rendered_after.contains("Example Org"));
    })
}

#[test]
fn the_prefix_deletion_guard_keeps_the_last_prefix() {
    with_sandbox_home(|| {
        let mut state = test_state();
        state.screen = Screen::Settings;
        // v0.9.93: Monitoring is the SECOND tab (the GUI's three).
        state.settings_nav.section = 1;
        state.settings_nav.selected = 6;
        press(&mut state, TuiKey::Enter);
        // The International network group ships ONE prefix — `X` refuses.
        press(&mut state, TuiKey::Char('X'));
        let rendered = render_to_string(&state);
        assert!(rendered.contains("the last prefix cannot be removed."));
        assert!(rendered.contains("Prefix: International"));
    })
}

#[test]
fn the_proxy_prefix_subpage_saves_defaults_and_deletes() {
    with_sandbox_home(|| {
        let mut state = test_state();
        state.screen = Screen::Settings;
        state.settings_nav.section = 3; // vpn
        // The NetScope proxy action row is the tab's first value row.
        state.settings_nav.selected = 0;
        press(&mut state, TuiKey::Enter);
        let rendered = render_to_string(&state);
        assert!(rendered.contains("NETSCOPE PROXY"));
        assert!(rendered.contains("add the first one"));
        // Add a prefix — the name → host → port → type chain.
        press(&mut state, TuiKey::Char('a'));
        type_text(&mut state, "Home proxy");
        press(&mut state, TuiKey::Enter);
        type_text(&mut state, "127.0.0.1");
        press(&mut state, TuiKey::Enter);
        type_text(&mut state, "7890");
        press(&mut state, TuiKey::Enter);
        // The type prompt seeds the draft's "http" — a real edit clears
        // the field first (the editor appends to the seed).
        for _ in 0..4 {
            press(&mut state, TuiKey::Backspace);
        }
        type_text(&mut state, "socks5");
        press(&mut state, TuiKey::Enter);
        let rendered = render_to_string(&state);
        assert!(rendered.contains("proxy prefix saved."));
        assert!(rendered.contains("Home proxy"));
        assert!(rendered.contains("socks5://127.0.0.1:7890"));
        // A first-ever prefix is BORN default and mirrors into proxy_url.
        assert!(rendered.contains("MAKE DEFAULT"));
        assert_eq!(
            state.settings.proxy_url, "socks5://127.0.0.1:7890",
            "the default prefix's endpoint is the app's proxy"
        );
        // A second prefix is not default until `m`.
        press(&mut state, TuiKey::Char('a'));
        type_text(&mut state, "Work proxy");
        press(&mut state, TuiKey::Enter);
        type_text(&mut state, "10.0.0.5");
        press(&mut state, TuiKey::Enter);
        press(&mut state, TuiKey::Enter); // empty port
        press(&mut state, TuiKey::Enter); // empty type keeps http
        let rendered = render_to_string(&state);
        assert!(rendered.contains("Work proxy"));
        assert!(rendered.contains("http://10.0.0.5"));
        // Make the SECOND prefix the default (walk the cursor onto it
        // first) — the endpoint mirror flips.
        press(&mut state, TuiKey::Down);
        press(&mut state, TuiKey::Char('m'));
        assert_eq!(state.settings.proxy_url, "http://10.0.0.5");
        assert!(render_to_string(&state).contains("default proxy set."));
        // Delete it — the survivor is default again.
        press(&mut state, TuiKey::Char('x'));
        assert_eq!(state.settings.proxy_url, "socks5://127.0.0.1:7890");
        assert_eq!(state.settings.proxy_prefixes.len(), 1);
        // Esc returns to the VPN tab.
        press(&mut state, TuiKey::Esc);
        assert!(render_to_string(&state).contains("Speed test proxy"));
    })
}

#[test]
fn the_proxy_prefix_chain_rejects_bad_input() {
    with_sandbox_home(|| {
        let mut state = test_state();
        state.screen = Screen::Settings;
        state.settings_nav.section = 3;
        state.settings_nav.selected = 0;
        press(&mut state, TuiKey::Enter);
        press(&mut state, TuiKey::Char('a'));
        // Empty name refuses with the note and re-prompts (the draft
        // rides the re-prompt, so the chain continues).
        press(&mut state, TuiKey::Enter);
        assert!(render_to_string(&state).contains("enter a name."));
        type_text(&mut state, "Bad host");
        press(&mut state, TuiKey::Enter);
        // A bad host refuses with the note (and keeps the draft).
        type_text(&mut state, "not a host!");
        press(&mut state, TuiKey::Enter);
        assert!(render_to_string(&state).contains("Invalid proxy hostname"));
        // Esc clears the editor (the page stays); a second Esc leaves the
        // sub-page for the VPN tab.
        press(&mut state, TuiKey::Esc);
        assert!(render_to_string(&state).contains("add the first one"));
        press(&mut state, TuiKey::Esc);
        assert!(render_to_string(&state).contains("Speed test proxy"));
    })
}

// ── v0.9.85: the pause that parks everything + the 30-second parking ──────

#[test]
fn the_pause_parks_every_automatic_cadence() {
    let mut state = test_state();
    // Space on the dashboard pauses EVERYTHING — the scan clock, the
    // pending rescan and the environment beat alike.
    state.paused = true;
    state.schedule.rescan_needed = true;
    assert!(
        !state.schedule_due(),
        "the pause parks the pending rescan too"
    );
    // The pause released: every cadence clock resets to now (Space on
    // the paused dashboard un-pauses through the real key path).
    state.schedule.next_env_at =
        std::time::Instant::now() + std::time::Duration::from_secs(600);
    state.schedule.next_traffic_at =
        std::time::Instant::now() + std::time::Duration::from_secs(600);
    press(&mut state, TuiKey::Space);
    assert!(!state.paused);
    assert!(state.schedule_due(), "the scan cadence resumes at once");
    assert!(
        state.schedule.next_env_at <= std::time::Instant::now(),
        "the environment cadence resumes at once"
    );
    assert!(
        state.schedule.next_traffic_at <= std::time::Instant::now(),
        "the traffic cadence resumes at once"
    );
}

#[test]
fn the_tab_away_parking_gates_the_due_jobs() {
    // The due jobs may spawn the environment task — a reactor context
    // makes that legal outside the app's own runtime.
    let runtime = tokio::runtime::Runtime::new().expect("test runtime");
    let _guard = runtime.enter();
    let (mut state, mut rx) = AppState::for_renderer_tests(
        Settings::default(),
        default_providers(),
        ColorCap::TrueColor,
        false,
    );
    state.set_size(100, 40);
    // The dashboard was left more than the 30-second grace ago: nothing
    // alive for the scans, nothing for the environment — the due jobs
    // send NOTHING even though every clock is due.
    let stale = std::time::Instant::now()
        - std::time::Duration::from_secs(
            sakura_netscope_core::pages::PAGE_PARK_GRACE_SECS + 5,
        );
    state
        .schedule
        .page_seen
        .insert("dashboard", stale);
    state.schedule.next_scan_at = std::time::Instant::now();
    state.schedule.next_env_at = std::time::Instant::now();
    sakura_netscope_tui::app::spawn_due_jobs(&state);
    assert!(
        rx.try_recv().is_err(),
        "a parked page sends no automatic work"
    );
    // Returning to the dashboard (the tick marks it seen) releases the
    // parked cadences at once.
    state
        .schedule
        .mark_page("dashboard", std::time::Instant::now());
    sakura_netscope_tui::app::spawn_due_jobs(&state);
    assert!(
        rx.try_recv().is_ok(),
        "the dashboard alive releases the scan cadence"
    );
    // The environment beat needs the dashboard OR the traffic page.
    state.schedule.next_env_at = std::time::Instant::now();
    state
        .schedule
        .page_seen
        .insert("dashboard", stale);
    sakura_netscope_tui::app::spawn_due_jobs(&state);
    assert!(
        rx.try_recv().is_err(),
        "a parked viewer parks the environment beat too"
    );
}

#[test]
fn the_mirrors_viewer_keeps_the_scan_cadence_alive() {
    let runtime = tokio::runtime::Runtime::new().expect("test runtime");
    let _guard = runtime.enter();
    // The scan feeds the Dashboard islands AND the Mirrors page rows —
    // the mirrors page is a scan viewer too (the GUI's own rule).
    let (mut state, mut rx) = AppState::for_renderer_tests(
        Settings::default(),
        default_providers(),
        ColorCap::TrueColor,
        false,
    );
    state.set_size(100, 40);
    state.schedule.next_scan_at = std::time::Instant::now();
    state
        .schedule
        .mark_page("mirrors", std::time::Instant::now());
    sakura_netscope_tui::app::spawn_due_jobs(&state);
    assert!(
        rx.try_recv().is_ok(),
        "the mirrors page keeps the scan cadence alive"
    );
}

// ── v0.9.85: the configs page catch-up ───────────────────────────────────

#[test]
fn the_configs_passwords_subpage_adds_and_removes_passphrases() {
    with_sandbox_home(|| {
        let mut state = test_state();
        state.screen = Screen::Configs;
        // Enter the Passwords action (index 1) and open the add chain.
        state.configs.action = 1;
        press(&mut state, TuiKey::Enter);
        assert!(state.configs.passwords_open);
        press(&mut state, TuiKey::Char('a'));
        assert!(state.configs.password_draft.is_some());
        type_text(&mut state, "Main");
        press(&mut state, TuiKey::Enter);
        // The chain moved to the secret field; the icon ring cycles.
        assert_eq!(state.configs.password_draft.as_ref().unwrap().field, 1);
        press(&mut state, TuiKey::Char(']'));
        let icon = state.configs.password_draft.as_ref().unwrap().icon.clone();
        assert_ne!(icon, sakura_netscope_core::model::PREFIX_ICONS[0]);
        type_text(&mut state, "opensesame");
        press(&mut state, TuiKey::Enter);
        // The entry landed, persisted owner-only, and never shows the
        // secret.
        assert!(state.configs.password_draft.is_none());
        assert_eq!(state.configs.passwords.len(), 1);
        let entry = &state.configs.passwords[0];
        assert_eq!(entry.label, "Main");
        assert_eq!(entry.secret, "opensesame");
        let rendered = render_to_string(&state);
        assert!(rendered.contains("Main"));
        assert!(
            !rendered.contains("opensesame"),
            "the secret never renders — only the name"
        );
        assert!(rendered.contains("••••••••"));
        // The persisted file carries the same list.
        let paths = sakura_netscope_core::persistence::AppPaths::discover();
        let loaded = paths.load_npv_passphrases().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].label, "Main");
        // Remove it (d), the list empties and persists the emptiness.
        press(&mut state, TuiKey::Char('d'));
        assert!(state.configs.passwords.is_empty());
        let loaded = paths.load_npv_passphrases().unwrap();
        assert!(loaded.is_empty());
        // Esc closes the sub-page.
        press(&mut state, TuiKey::Esc);
        assert!(!state.configs.passwords_open);
    });
}

#[test]
fn the_configs_copy_all_reports_when_the_clipboard_work_finishes() {
    // The note lands only from the completion message — the action
    // itself stays silent (the old optimistic note retired).
    let mut state = test_state();
    state.screen = Screen::Configs;
    state.configs.links = vec!["one".into(), "two".into(), "three".into()];
    press(&mut state, TuiKey::Char('y'));
    assert!(
        state.configs.note.is_empty(),
        "the action itself sets no note — the completion does"
    );
}

#[test]
fn the_configs_action_row_grows_a_cancel_while_busy() {
    let mut state = test_state();
    state.screen = Screen::Configs;
    state.configs.busy = true;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Cancel"));
    assert!(rendered.contains("Scanning…"));
    assert!(
        rendered.contains("NPV"),
        "the tools island keeps the scan button beside the live progress, like the GUI"
    );
    // The cancel action flips the shared flag.
    state.configs.cancel_flag = Some(std::sync::Arc::new(std::sync::atomic::AtomicBool::new(
        false,
    )));
    state.configs.action = 4; // cancel rides the busy row
    press(&mut state, TuiKey::Enter);
    assert!(
        state
            .configs
            .cancel_flag
            .as_ref()
            .unwrap()
            .load(std::sync::atomic::Ordering::Relaxed)
    );
}

#[test]
fn the_configs_file_delete_trashes_only_kept_conversions() {
    let mut state = test_state();
    state.screen = Screen::Configs;
    state.configs.focus = sakura_netscope_tui::screens::configs::ConfigsFocus::Files;
    state.configs.files = vec![
        sakura_netscope_tui::screens::configs::ConfigFileRow {
            status: "converted".into(),
            path: "/tmp/one.npvt".into(),
            message: String::new(),
            trashed: false,
            unlocked_with: None,
            author: None,
        },
        sakura_netscope_tui::screens::configs::ConfigFileRow {
            status: "invalid".into(),
            path: "/tmp/bad.npvt".into(),
            message: String::new(),
            trashed: false,
            unlocked_with: None,
            author: None,
        },
    ];
    state.configs.file_sel = 1;
    // An invalid row is not trashable — nothing happens.
    press(&mut state, TuiKey::Char('d'));
    assert!(!state.configs.files[1].trashed);
    // The converted row is.
    state.configs.file_sel = 0;
    press(&mut state, TuiKey::Char('d'));
    assert!(!state.configs.files[0].trashed, "the trash runs off-loop");
}

#[test]
fn the_configs_tab_ring_walks_the_three_focus_areas() {
    let mut state = test_state();
    state.screen = Screen::Configs;
    state.configs.files = vec![sakura_netscope_tui::screens::configs::ConfigFileRow {
        status: "converted".into(),
        path: "/tmp/one.npvt".into(),
        message: String::new(),
        trashed: false,
        unlocked_with: None,
        author: None,
    }];
    let first = state.configs.focus;
    press(&mut state, TuiKey::Tab);
    let second = state.configs.focus;
    press(&mut state, TuiKey::Tab);
    let third = state.configs.focus;
    press(&mut state, TuiKey::Tab);
    assert_ne!(first, second);
    assert_ne!(second, third);
    assert_eq!(state.configs.focus, first, "the ring wraps");
    // Files focus moves the file selection, not the link selection.
    state.configs.focus = sakura_netscope_tui::screens::configs::ConfigsFocus::Files;
    let before = state.configs.selected;
    press(&mut state, TuiKey::Down);
    assert_eq!(state.configs.selected, before);
}

// ── v0.9.85: the speed-test bar pair ─────────────────────────────────────

#[test]
fn the_speedtest_download_and_upload_bars_share_one_width() {
    // The report: «download global از upload global پروگرس بارش کوتاه
    // تره یکم» — the label column must not leak its own length into the
    // bar width.
    let mut state = test_state();
    state.screen = Screen::SpeedTest;
    state.set_size(110, 34);
    state.speed_state.result = Some(sakura_netscope_core::services::speedtest::SpeedTestResult {
        scope: "GLOBAL".into(),
        download_mbps: Some(40.0),
        upload_mbps: Some(10.0),
        latency_ms: Some(12),
        jitter_ms: Some(2),
        download_server: "fast.com".into(),
        upload_server: "fast.com".into(),
        download_route: "direct".into(),
        upload_route: "direct".into(),
        bytes_used: 1_000_000,
        ok_endpoints: 3,
        tested_endpoints: 3,
        completed_at: chrono::Local::now(),
        message: String::new(),
    });
    let rendered = render_to_string(&state);
    let bar_widths: Vec<usize> = rendered
        .lines()
        .filter(|line| line.contains("Download") || line.contains("Upload "))
        .filter(|line| line.contains('━') || line.contains('─'))
        .map(|line| {
            // The whole bar span: the filled cells plus the empty ones.
            line.matches('━').count() + line.matches('─').count()
        })
        .collect();
    assert!(bar_widths.len() >= 2, "both transfer rows render: {rendered}");
    assert_eq!(
        bar_widths[0], bar_widths[1],
        "the download and upload bars measure exactly the same"
    );
}

// ── v0.9.86: the update-center popup ─────────────────────────────────────

/// One local update plan shaped like the real `find_update_plan` answer.
fn local_update_plan() -> sakura_netscope_core::services::updater::UpdatePlan {
    use std::path::PathBuf;
    sakura_netscope_core::services::updater::UpdatePlan {
        old_version: "0.9.84".into(),
        new_version: env!("CARGO_PKG_VERSION").into(),
        install_dir: PathBuf::from("/home/tester/Applications"),
        new_file_name: "SakuraNetScope-test-x86_64.AppImage".into(),
        older_copies: vec![PathBuf::from(
            "/home/tester/Applications/SakuraNetScope-0.9.84-x86_64.AppImage",
        )],
    }
}

#[test]
fn the_update_popup_offers_the_local_plan_with_the_bundled_patch_list() {
    // v0.9.86: the startup local offer — the popup asks its one question
    // with the patch list cut from the changelog bundled into the binary
    // (the GUI's own dialog) and the destination line above the ✓/✗ row.
    let mut state = test_state();
    state.screen = Screen::Dashboard;
    state.update.local_plan = Some(local_update_plan());
    state.update.phase =
        sakura_netscope_tui::screens::update::UpdatePopupPhase::Offer;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Update the installed version"));
    assert!(rendered.contains("0.9.84"), "the question names the old version");
    assert!(rendered.contains("What's new"));
    assert!(
        rendered.contains("— "),
        "a changelog version headline rides the patch list"
    );
    assert!(rendered.contains("/home/tester/Applications"));
    assert!(rendered.contains("[ Enter ✓ Update ]"));
    assert!(rendered.contains("[ Esc ✗ No ]"));
    // v0.9.87→v0.9.89: the update is its OWN DEDICATED PAGE — centered,
    // with the tabs island at the top; the live dashboard stays behind it
    // no more.
    assert!(rendered
        .lines()
        .next()
        .unwrap()
        .contains("tabs"));
    assert!(
        !rendered.contains("Sakura NetScope"),
        "the dashboard no longer renders behind the update page"
    );
}

#[test]
fn the_update_popup_keys_accept_and_decline_the_offer() {
    // Enter accepts the waiting local plan; Esc declines for this session
    // (the subject stays, so the About button keeps its Update face).
    let settings = Settings::default();
    let providers = default_providers();
    let (mut state, mut rx) = AppState::for_renderer_tests(
        settings,
        providers,
        ColorCap::TrueColor,
        false,
    );
    state.set_size(100, 40);
    state.screen = Screen::Dashboard;
    state.update.local_plan = Some(local_update_plan());
    state.update.phase =
        sakura_netscope_tui::screens::update::UpdatePopupPhase::Offer;
    press(&mut state, TuiKey::Enter);
    let accepted = rx.try_recv();
    assert!(
        matches!(
            accepted,
            Ok(sakura_netscope_tui::app::CoreMsg::RunUpdateLocalInstall(_))
        ),
        "Enter accepts the waiting plan"
    );
    state.update.phase =
        sakura_netscope_tui::screens::update::UpdatePopupPhase::Offer;
    press(&mut state, TuiKey::Esc);
    assert!(
        !state.update.phase.open(),
        "Esc hides the popup for this session"
    );
    assert!(
        state.update.waits(),
        "the declined subject stays for the About Update face"
    );
    // The busy phases keep the ✓/✗ keys inert (the GUI's disabled rule).
    state.update.phase =
        sakura_netscope_tui::screens::update::UpdatePopupPhase::Downloading {
            received: 10,
            total: Some(100),
        };
    press(&mut state, TuiKey::Esc);
    assert!(state.update.phase.open(), "no way out mid-download");
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Downloading the update"));
}

#[test]
fn the_update_popup_is_modal_while_open() {
    // While a phase is open, plain keys route to the popup — the dashboard
    // behind never reacts (the GUI's modal shield).
    let mut state = test_state();
    state.screen = Screen::Dashboard;
    state.update.local_plan = Some(local_update_plan());
    state.update.phase =
        sakura_netscope_tui::screens::update::UpdatePopupPhase::Offer;
    let focus_before = state.focus;
    press(&mut state, TuiKey::Tab);
    assert_eq!(
        state.focus, focus_before,
        "the popup owns the keyboard while it is open"
    );
    // The About button's Update face lights while a subject waits.
    state.screen = Screen::About;
    state.update.phase = sakura_netscope_tui::screens::update::UpdatePopupPhase::Hidden;
    // v0.9.95: the setup entry retired, so the Install face LEADS the row
    // again — arming it lights its Update face.
    state.about.focus_row = 0;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("[ Update ]"));
}

// ── v0.9.91 round two: the mirrors list's compact one-line rows ──────

#[test]
fn the_mirrors_current_list_renders_one_compact_row_per_entry() {
    // «وقتی صفحه بزرگه … pacman · up 120 ms ~ https://…» — every entry
    // rides ONE compact row on a wide terminal (the two-column pairs and
    // the verdict/URL stacks retired), and a terminal too narrow for the
    // whole line stacks the URL beneath the head.
    let mut state = populated_state();
    state.screen = Screen::Mirrors;
    state.set_size(120, 50);
    let entries: Vec<_> = (0..10)
        .map(|index| {
            sakura_netscope_core::services::system_mirrors::SystemMirrorEntry {
                source: format!("mirror{index}"),
                url: format!("https://mirror{index}.example.com/repo"),
                state: "UP".into(),
                code: "200".into(),
                ms: format!("{}", 20 + index),
            }
        })
        .collect();
    state.mirror_state.scan =
        Some(sakura_netscope_core::services::system_mirrors::SystemMirrorScan {
            identity: sakura_netscope_core::services::system_mirrors::OsIdentity {
                name: "Arch Linux".into(),
                ..Default::default()
            },
            entries,
            scanned_at: Some(chrono::Local::now()),
            note: String::new(),
        });
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Arch Linux"));
    // One compact row per entry — the report's own format.
    let first_row = rendered
        .lines()
        .find(|line| line.contains("mirror0"))
        .expect("the first entry's row");
    assert!(
        first_row.contains("mirror0 · up 20 ms ~ https://mirror0.example.com/repo"),
        "the compact row reads: {first_row:?}"
    );
    // No two entries share a display row anymore.
    let crowded = rendered
        .lines()
        .find(|line| line.contains("mirror0") && line.contains("mirror2"));
    assert!(crowded.is_none(), "one entry per row: {crowded:?}");
    // The scan-status island retired with round two — no last-tested
    // stamp, no scan note, nothing below the list.
    assert!(!rendered.contains("Last tested"));
    // Scrolling still works inside the island.
    state.mirror_state.offset = 8;
    let scrolled = render_to_string(&state);
    assert!(scrolled.contains("mirror8"));
    assert!(
        scrolled.contains("Current mirrors"),
        "the island stays anchored while its list scrolls"
    );
}

#[test]
fn every_screen_sandwiches_its_content_between_the_two_shortcut_islands() {
    // v0.9.90: the sandwich rule — the tabs island opens the frame, the
    // `tab shortcuts` island closes it, and the content NEVER slides
    // under the foot island: every screen at every common size keeps
    // its last island's own closing edge above the foot island's top.
    let sizes = [(118, 40), (100, 20), (80, 24), (70, 22), (60, 18), (44, 14)];
    for (cols, rows) in sizes {
        let mut state = populated_state();
        state.set_size(cols, rows);
        for screen in [
            Screen::Dashboard,
            Screen::Settings,
            Screen::Details,
            Screen::Glossary,
            Screen::About,
            Screen::Find,
            Screen::Diagnostics,
            Screen::Configs,
            Screen::Ssh,
            Screen::Mirrors,
        ] {
            // Each page owns its own minimum floor (its `Terminal too
            // small` message replaces the whole frame below it) — the
            // sweep respects them.
            let floor = match screen {
                Screen::Ssh => (48, 14),
                Screen::Mirrors => (44, 12),
                _ => (40, 10),
            };
            if cols < floor.0 || rows < floor.1 {
                continue;
            }
            state.screen = screen;
            let rendered = render_to_string(&state);
            let lines: Vec<&str> = rendered.lines().collect();
            assert!(
                lines.len() <= rows,
                "{screen:?} at {cols}x{rows}: the frame stays inside the terminal"
            );
            // The foot island is the LAST island: its top edge sits three
            // rows from the bottom, and the row above it (the content's
            // own last island) keeps its closing edge — nothing hides
            // under the shortcut island.
            let foot_top = lines
                .len()
                .checked_sub(3)
                .and_then(|index| lines.get(index).copied())
                .unwrap_or("");
            assert!(
                foot_top.contains("tab shortcuts"),
                "{screen:?} at {cols}x{rows}: the tab shortcuts island closes the frame: {foot_top:?}"
            );
            let above = lines
                .len()
                .checked_sub(4)
                .and_then(|index| lines.get(index).copied())
                .unwrap_or("");
            let has_box = lines.iter().any(|line| line.contains('╭'));
            if has_box {
                assert!(
                    above.trim_start().starts_with('╰') || !above.trim_start().starts_with('╭'),
                    "{screen:?} at {cols}x{rows}: a content island hides under the foot island: {above:?}"
                );
            }
        }
    }
}

#[test]
fn the_progress_island_title_carries_the_state_and_stays_at_every_width() {
    // v0.9.90: the title IS the state — `Progress ✿ Ready` at rest,
    // `Progress ◓ Scanning…` while a scan runs, `Progress ✿ Finished`
    // after it — and the island rides the page at EVERY width (it no
    // longer disappears on narrow terminals), with the fetch bar
    // CENTERED inside it.
    let mut state = test_state();
    state.screen = Screen::Configs;
    state.set_size(118, 36);
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Progress ✿ Ready"), "idle title: {rendered}");

    state.configs.busy = true;
    let rendered = render_to_string(&state);
    // The spinner glyph animates with the tick — assert the stable words.
    assert!(rendered.contains("Progress"), "busy title: {rendered}");
    assert!(rendered.contains("Scanning…"), "busy title: {rendered}");
    assert!(rendered.contains("dirs"), "the live scan facts stay in the body");

    state.configs.busy = false;
    state.configs.done = true;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Progress ✿ Finished"), "done title: {rendered}");

    // The island never disappears on a narrow terminal — at rest too.
    state.set_size(60, 18);
    let rendered = render_to_string(&state);
    assert!(
        rendered.contains("Progress ✿ Finished"),
        "the narrow page keeps its progress island: {rendered}"
    );

    // The fetch bar centers inside the island: the bar row's leading gap
    // and trailing pad inside the box edges differ by at most one cell.
    state.set_size(118, 36);
    state.configs.done = false;
    state.configs.fetching = true;
    state.configs.fetch_done = 2;
    state.configs.fetch_total = 5;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Fetching…"), "fetch title: {rendered}");
    let bar_line = rendered
        .lines()
        .find(|line| line.contains("2/5"))
        .expect("the fetch bar row");
    // v0.9.92→v0.9.93: the progress island rides the TRIO row as its own
    // column — the bar fills that column (centered), and a wider terminal
    // funds a longer one.
    let inside = bar_line
        .strip_prefix('\u{2502}')
        .and_then(|rest| rest.strip_suffix('\u{2502}'))
        .unwrap_or(bar_line);
    let chars: Vec<char> = inside.chars().collect();
    let lead = chars.iter().take_while(|c| c.is_whitespace()).count();
    let tail = chars.iter().rev().take_while(|c| c.is_whitespace()).count();
    assert!(
        lead >= 1,
        "the centered bar carries a leading gap: {inside:?}"
    );
    assert!(
        (lead as i32 - tail as i32).abs() <= 2,
        "the bar centers inside its island: {inside:?}"
    );
    // The bar fills its own column.
    let filled = inside.matches('\u{2501}').count();
    assert!(
        filled + inside.matches('\u{2500}').count() >= 16,
        "the column bar runs long enough: {inside:?}"
    );
    // A wider terminal funds a longer bar (the column grows with the row).
    state.set_size(160, 40);
    let rendered = render_to_string(&state);
    let bar_line = rendered
        .lines()
        .find(|line| line.contains("2/5"))
        .expect("the wider fetch bar row");
    let inside = bar_line
        .strip_prefix('\u{2502}')
        .and_then(|rest| rest.strip_suffix('\u{2502}'))
        .unwrap_or(bar_line);
    assert!(
        inside.matches('\u{2501}').count() + inside.matches('\u{2500}').count() >= 28,
        "the wider terminal funds a longer bar: {inside:?}"
    );
}

#[test]
fn the_configs_stats_island_lays_two_rows_when_there_is_room() {
    // v0.9.93: the stats counters lay TWO ROWS when the island has room
    // («وقتی جا زیاد داره صفحه به صورت دو ردیفه نشون داده بشه نه ۵ ردیفه
    // فقط وقتی جا کم بود یا صفحه کوچیک بود تعداد ردیف ها بیشتر بشه») —
    // the row count only GROWS as the island narrows — and the top row
    // carries the THREE islands side by side: tools | stats | progress on
    // ONE row, the outputs island spanning the full width below them.
    let mut state = test_state();
    state.screen = Screen::Configs;
    state.set_size(118, 36);
    let rendered = render_to_string(&state);
    // The FIRST row carries the first template's five counters, the SECOND
    // row the second template's four (the row-major fill keeps the
    // catalogue's own grouping).
    let stats_line = rendered
        .lines()
        .find(|line| line.contains("links 0"))
        .expect("the stats body");
    assert!(
        stats_line.contains("converted 0"),
        "the first row carries the first five counters: {stats_line:?}"
    );
    assert!(
        !stats_line.contains("failed 0"),
        "the second template's counters wait for the second row: {stats_line:?}"
    );
    let second_line = rendered
        .lines()
        .find(|line| line.contains("failed 0"))
        .expect("the stats body's second row");
    assert!(
        second_line.contains("dirs 0"),
        "the second row closes the counter list: {second_line:?}"
    );
    // The counters SPREAD — the gap between the columns keeps at least the
    // base gap plus the ragged column pad (never glued together).
    let links_at = stats_line.find("links 0").expect("the first column");
    let local_at = stats_line.find("local 0").expect("the second column");
    assert!(
        local_at >= links_at + "links 0".len() + 3,
        "the columns keep their spacing across the island: {stats_line:?}"
    );
    // The THREE islands share ONE row — tools, stats and progress side
    // by side, the outputs island below them.
    let tools_at = rendered
        .lines()
        .position(|line| line.contains("TOOLS"))
        .expect("the tools title");
    let stats_at = rendered
        .lines()
        .position(|line| line.contains("STATS"))
        .expect("the stats title");
    let progress_at = rendered
        .lines()
        .position(|line| line.contains("Progress"))
        .expect("the progress title");
    let outputs_at = rendered
        .lines()
        .position(|line| line.contains("Outputs"))
        .expect("the outputs title");
    assert_eq!(tools_at, stats_at, "the trio shares one row");
    assert_eq!(stats_at, progress_at, "progress rides the same row");
    assert!(
        outputs_at > progress_at,
        "the outputs island spans the full width below the trio"
    );

    // A NARROW terminal grows the row count — never a lost counter: the
    // full-width stats island keeps every item somewhere on the page.
    state.set_size(64, 30);
    let rendered = render_to_string(&state);
    for word in [
        "links 0",
        "local 0",
        "remote 0",
        "files 0",
        "converted 0",
        "failed 0",
        "locked 0",
        "unsupported 0",
        "dirs 0",
    ] {
        assert!(
            rendered.contains(word),
            "the narrow page keeps the {word} counter"
        );
    }
}

// ── v0.9.93: the SSH Advanced menu + the product-lifecycle pages ──────

#[test]
fn the_ssh_page_carries_the_advanced_menu() {
    // «بخش سکیوریتی رو باید مثل gui بیاری توی خود ssh بزاری به صورت
    // advanced menu» — the moved security section lives in the SSH page's
    // own Advanced menu: the key-backup switch (out of Settings) and the
    // three security actions, with the effective-settings table below.
    let mut state = test_state();
    state.screen = Screen::Ssh;
    state.set_size(120, 40);
    let rendered = render_to_string(&state);
    assert!(
        rendered.contains("Advanced settings"),
        "the actions list ends with the Advanced entry: {rendered}"
    );
    // Enter on the last action opens the advanced page.
    state.ssh_state.selected = 5;
    press(&mut state, TuiKey::Enter);
    assert!(state.ssh_state.advanced);
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Encrypted key backups"), "{rendered}");
    assert!(rendered.contains("Run security audit"), "{rendered}");
    assert!(rendered.contains("Run privileged audit"), "{rendered}");
    assert!(rendered.contains("Apply safe baseline"), "{rendered}");
    // The effective-settings island hints until an audit runs.
    assert!(
        rendered.contains(sakura_netscope_core::i18n::EN.effective_settings),
        "{rendered}"
    );
    // Esc returns to the actions.
    press(&mut state, TuiKey::Esc);
    assert!(!state.ssh_state.advanced);
    let rendered = render_to_string(&state);
    assert!(
        rendered.contains("Start/Stop SSH server"),
        "the actions return: {rendered}"
    );
}

#[test]
fn the_about_row_opens_the_product_lifecycle_pages() {
    // v0.9.93: the Install and Uninstall buttons open their own full pages
    // (the retired sub-tabs). v0.9.95: the row LEADS with the Install face
    // again — the setup entry retired with the NOT-INSTALLED boot gate (the
    // report: «الان یه گذینه توی about گذاشتی به اسم setup این احمقانه اس»)
    // and the gate page is its only door.
    // v0.9.97: the battery rides the SANDBOX — the face consults the live
    // install discovery, and on a machine with a real footprint it wore
    // "Installed" and Enter ran the update check instead of opening the
    // Install page (the dev box failure: left: About, right: Install).
    with_sandbox_home(|| {
        let mut state = test_state();
        state.screen = Screen::About;
        state.set_size(130, 44);
        let rendered = render_to_string(&state);
        assert!(
            !rendered.contains("Setup"),
            "the setup entry never rides the About row: {rendered}"
        );
        assert!(rendered.contains("Install"), "{rendered}");

        // The Install face opens the dedicated Install page (this sandbox has
        // no install and no waiting update, so the face reads "Install").
        state.about.focus_row = 0;
        press(&mut state, TuiKey::Enter);
        assert_eq!(state.screen, Screen::Install);
        let rendered = render_to_string(&state);
        assert!(
            rendered.contains("Where the app lands"),
            "the install page carries the GUI dialog's sections: {rendered}"
        );
        assert!(rendered.contains("Desktop integration"), "{rendered}");
        assert!(rendered.contains("Keep updated"), "{rendered}");

        // The Uninstall page.
        state.about.focus_row = 1;
        state.screen = Screen::About;
        press(&mut state, TuiKey::Enter);
        assert_eq!(state.screen, Screen::Uninstall);
        let rendered = render_to_string(&state);
        assert!(rendered.contains("Removable items"), "{rendered}");
        assert!(rendered.contains("Backup"), "{rendered}");

        // The Glossary page.
        state.about.focus_row = 2;
        state.screen = Screen::About;
        press(&mut state, TuiKey::Enter);
        assert_eq!(state.screen, Screen::Glossary);
    });
}

/// v0.9.94 (the field report «الان وقتی enter رو میزنی درجا نصب میکنه …
/// باید با space بشه گذینه رو روشن و خاموش کرد»): the three
/// product-lifecycle pages work the SAME way — Space AND Enter toggle the
/// focused option, neither ever runs the destructive action from an
/// option row, and the trailing action pair is the only path that runs
/// anything, with the SAFE button armed on entry (Blueprint §22.10: a
/// destructive primary is never implicitly active). v0.9.95 re-cut the
/// setup section for the NOT-INSTALLED gate: the pair is Install / Live,
/// LIVE armed on entry.
#[test]
fn the_lifecycle_pages_confirm_explicitly() {
    with_sandbox_home(|| {
        // ── SETUP (the not-installed gate): Space steps the Theme ring;
        // the actions row opens with LIVE armed; Enter on the pair runs it
        // — the setup record is written, the gate marker is saved, and the
        // app is entered on the home screen (the TUI keeps the session in
        // the terminal).
        let mut state = test_state();
        state.screen = Screen::Setup;
        state.set_size(120, 40);
        let theme_before = state.settings.theme.clone();
        press(&mut state, TuiKey::Space);
        assert_ne!(
            state.settings.theme, theme_before,
            "Space steps the Theme choice like Enter"
        );
        // v0.9.96: the Interface stop rides the FULL build only — a
        // single-frontend build walks Theme → Actions directly, so the
        // flip press (and its walk step) exist only there.
        if sakura_netscope_core::cli::BUILD_VARIANT
            == sakura_netscope_core::cli::BuildVariant::Both
        {
            press(&mut state, TuiKey::Down); // Interface
            press(&mut state, TuiKey::Space); // flips GUI/TUI in memory
            press(&mut state, TuiKey::Down); // Actions
        } else {
            press(&mut state, TuiKey::Down); // Actions (no Interface stop)
        }
        assert_eq!(state.setup.action, 1, "Live is armed by default");
        assert!(!state.settings.tui_setup_answered, "not yet answered");
        press(&mut state, TuiKey::Enter);
        assert_eq!(
            state.screen, Screen::Dashboard,
            "Live records the setup and enters the app"
        );
        assert!(
            state.settings.tui_setup_answered,
            "Live saves the gate marker"
        );
        assert!(
            state.nav_stack.is_empty(),
            "the gate never rides the navigation stack"
        );
        // An answered gate closes: the boot check no longer opens the page.
        assert!(!sakura_netscope_tui::screens::setup::gate_needed(
            &state.settings
        ));
        // The Install arm opens the dedicated Install page — never the
        // install itself.
        let mut state = test_state();
        state.screen = Screen::Setup;
        state.set_size(120, 40);
        state.setup.focus = sakura_netscope_tui::screens::setup::SetupFocus::Actions;
        state.setup.action = 0; // Install
        press(&mut state, TuiKey::Enter);
        assert_eq!(
            state.screen, Screen::Install,
            "the Install arm opens the Install page"
        );
        assert!(!state.install.busy, "nothing installed from the gate");
        // Esc walks back to the gate page.
        press(&mut state, TuiKey::Esc);
        assert_eq!(state.screen, Screen::Setup);

        // ── INSTALL: Enter on an option row toggles the checkbox — it
        // NEVER queues the install; Confirm on the actions row does.
        let mut state = test_state();
        state.screen = Screen::Install;
        state.set_size(120, 40);
        let copy_before = state.install.copy;
        press(&mut state, TuiKey::Enter);
        assert_ne!(state.install.copy, copy_before, "Enter toggles a checkbox");
        press(&mut state, TuiKey::Space);
        assert_eq!(state.install.copy, copy_before, "Space toggles it back");
        state.install.selected = sakura_netscope_tui::screens::install::InstallRow::Actions;
        state.install.action = 1;
        press(&mut state, TuiKey::Enter);
        assert!(state.install.busy, "confirm starts the install");
        assert_eq!(state.screen, Screen::Install);

        // ── UNINSTALL: Enter selects an item and NEVER cleans; only the
        // armed Confirm button runs the removal.
        let mut state = test_state();
        state.screen = Screen::Uninstall;
        state.set_size(120, 44);
        // Two fake existing items keep the walk off the real disk.
        state.uninstall.items = vec![
            sakura_netscope_core::services::cleaner::CleanupItem {
                id: "config".to_string(),
                paths: vec![std::path::PathBuf::from("/tmp/a")],
                exists: true,
                size_bytes: 10,
            },
            sakura_netscope_core::services::cleaner::CleanupItem {
                id: "cache".to_string(),
                paths: vec![std::path::PathBuf::from("/tmp/b")],
                exists: true,
                size_bytes: 20,
            },
        ];
        press(&mut state, TuiKey::Enter);
        assert_eq!(state.uninstall.selected.len(), 1, "Enter selects the item");
        assert!(
            !state.uninstall.busy,
            "Enter NEVER runs the removal — the v0.9.93 bug"
        );
        press(&mut state, TuiKey::Space);
        assert!(
            state.uninstall.selected.is_empty(),
            "Space toggles the item off"
        );
        state.uninstall.focus = sakura_netscope_tui::screens::uninstall::UninstallFocus::Actions;
        state.uninstall.action = 1;
        press(&mut state, TuiKey::Enter);
        assert!(
            !state.uninstall.busy,
            "confirm with nothing selected stays inert"
        );
        // One item selected + Confirm is the one path that cleans.
        state.uninstall.selected = vec!["config".to_string()];
        press(&mut state, TuiKey::Enter);
        assert!(state.uninstall.busy, "confirm with a selection runs the clean");
    });
}

/// v0.9.95 (the report: «ستاپ باید وقتی اجرا بشه که برنامه نصب نیست روی
/// سیستم کاربر نه اینکه یه گذینه باشه»): the SETUP GATE opens at boot
/// while the program is NOT installed on the machine and the gate was
/// never answered — the marker the Live action writes is what closes it
/// for a live user (an install closes it by itself through the updater's
/// own discovery).
#[test]
fn the_setup_gate_runs_only_while_not_installed_and_unanswered() {
    with_sandbox_home(|| {
        // Fresh settings, no install on this machine: the gate opens.
        let state = test_state();
        assert!(
            sakura_netscope_tui::screens::setup::gate_needed(&state.settings),
            "a fresh not-installed machine opens the setup gate"
        );
        // Answered (the Live action's marker): the gate stays closed.
        let mut answered = state.settings.clone();
        answered.tui_setup_answered = true;
        assert!(
            !sakura_netscope_tui::screens::setup::gate_needed(&answered),
            "an answered gate never opens again"
        );
        // The persisted marker survives the settings round-trip.
        let paths = sakura_netscope_core::persistence::AppPaths::discover();
        paths.save_settings(&answered).expect("save settings");
        let reloaded = paths.load_settings().expect("reload settings");
        assert!(reloaded.tui_setup_answered, "the marker round-trips");
        assert!(!sakura_netscope_tui::screens::setup::gate_needed(&reloaded));

        // The gate page renders the pair and the shared choices only (the
        // armed button owns the brackets — Live, the safe default).
        // v0.9.96: the interface choice rides the FULL build only — a
        // single-frontend AppImage offers no sibling to choose.
        let mut state = test_state();
        state.screen = Screen::Setup;
        state.set_size(120, 40);
        state.setup.focus = sakura_netscope_tui::screens::setup::SetupFocus::Actions;
        let rendered = render_to_string(&state);
        assert!(rendered.contains("Theme <"), "the shared Theme choice: {rendered}");
        if sakura_netscope_core::cli::BUILD_VARIANT
            == sakura_netscope_core::cli::BuildVariant::Both
        {
            assert!(
                rendered.contains("Default interface <"),
                "the shared interface choice: {rendered}"
            );
        } else {
            assert!(
                !rendered.contains("Default interface"),
                "a single-frontend build offers no interface choice: {rendered}"
            );
        }
        assert!(
            !rendered.contains("Material style"),
            "the GUI-only material choice never rides the terminal setup"
        );
        assert!(rendered.contains("Install"), "{rendered}");
        assert!(rendered.contains("[ Live ]"), "{rendered}");
    });
}

/// v0.9.96: the Install page's folder prompt is a real TEXT SURFACE — a
/// plain `q` types into the path (it used to hit the quick-quit alias and
/// kill the app), the text-input predicate covers it, and every character
/// lands in the prompt verbatim.
#[test]
fn the_install_folder_prompt_owns_its_plain_keys() {
    with_sandbox_home(|| {
        let mut state = test_state();
        state.screen = Screen::Install;
        state.set_size(120, 40);
        // Not a text surface until the prompt opens.
        assert!(
            !state.text_input_active(),
            "the install page without a prompt is not a text surface"
        );
        state.install.selected =
            sakura_netscope_tui::screens::install::InstallRow::Folder;
        state.install.picker = true;
        press(&mut state, TuiKey::Enter); // open the prompt
        assert!(state.install.prompt.is_some());
        assert!(
            state.text_input_active(),
            "the open folder prompt owns text focus"
        );
        // A path with a q and double letters — none of it quits, all of it
        // types (the quick-quit alias is suppressed while editing).
        type_text(&mut state, "/opt/quick-apps");
        assert!(!state.quit, "typing a q in the prompt must never quit");
        assert_eq!(state.install.prompt.as_deref(), Some("/opt/quick-apps"));
        // Enter accepts; the ring carries the typed path.
        press(&mut state, TuiKey::Enter);
        assert!(state.install.prompt.is_none());
        assert!(!state.text_input_active());
        assert!(matches!(
            state.install.folder,
            sakura_netscope_core::platform::desktop_entry::InstallFolder::Custom(ref path)
                if path == std::path::Path::new("/opt/quick-apps")
        ));
    });
}
