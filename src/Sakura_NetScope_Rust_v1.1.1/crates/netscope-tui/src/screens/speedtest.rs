//! The Speed Test screen — the shared speed-test engine with live progress,
//! scope buttons, a GUI-parity result block and the endpoint health browser.
//!
//! v0.9.6: the screen is wired to the same engine the GUI page drives — the
//! run, the live progress, the WORKING/ALL endpoint mode, the post-run
//! endpoint health refresh and the result block (download/upload/latency/
//! jitter/data used/completed) all ride the shared Core speed-test service
//! and health file instead of a terminal-only mini implementation.

use super::Outcome;
use crate::app::{AppState, CoreMsg};
use crate::glyphs::Glyphs;
use crate::line::{Ln, box_bottom, box_row, box_top, make_bar};
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;
use sakura_netscope_core::services::speedtest::{
    EndpointHealthRow, SpeedProgress, SpeedTestResult,
};

#[derive(Clone, Debug)]
pub struct SpeedState {
    pub running: bool,
    /// "global" (GLOBAL endpoints) or "local" (INSIDE endpoints).
    pub scope: String,
    pub progress: Vec<SpeedProgress>,
    pub result: Option<SpeedTestResult>,
    pub error: Option<String>,
    /// v0.9.6: the endpoint mode shared with the GUI page — "working"
    /// (healthy + untested first) or "all" (every endpoint, including the
    /// unsupported/cooling ones). It feeds both the run and the health
    /// browser rows.
    pub endpoint_mode: String,
    /// v0.9.6: the endpoint health rows (the same browser the GUI renders).
    pub endpoints: Vec<EndpointHealthRow>,
    pub endpoint_scroll: usize,
}

impl Default for SpeedState {
    fn default() -> Self {
        Self {
            running: false,
            // v0.9.6: a real scope value from the start — the legacy empty
            // default silently meant GLOBAL and displayed misleading rows.
            scope: "global".into(),
            progress: Vec::new(),
            result: None,
            error: None,
            endpoint_mode: "working".into(),
            endpoints: Vec::new(),
            endpoint_scroll: 0,
        }
    }
}

const SCOPES: [&str; 2] = ["global", "local"];

pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());

    if cols < 64 || rows < 22 {
        return vec![Ln::styled(
            t.tui_too_small
                .replacen("{}", "64", 1)
                .replacen("{}", "22", 1)
                .replacen("{}", &t.num(cols), 1)
                .replacen("{}", &t.num(rows), 1),
            Style::new().fg(theme.red),
        )];
    }

    let w = cols.saturating_sub(2);
    // v0.9.88: the map ISLAND's chrome took two more rows of the budget
    // (top edge, content row, bottom edge) — a short terminal's 8-row
    // floor can exceed its own ceiling now (a two-arg clamp would panic
    // on 22-23-row terminals), so the chain keeps the results island's
    // own 9-row minimum first: 43% with an 8-row floor, never more than
    // what leaves 10 rows below.
    let nav = super::nav_shortcut_rows(cols, theme, g, t, super::Screen::SpeedTest);
    // v0.9.89: the tabs island (nav) above, this screen's own shortcut
    // island (three rows) below — the content shares the rest.
    let total_h = rows.saturating_sub(nav.len() + super::FOOT_ISLAND_ROWS);
    let side_w = ((w * 34) / 100).clamp(27, w.saturating_sub(33));
    let main_w = w.saturating_sub(side_w + 1);
    let main_h = ((total_h * 43) / 100).max(8).min(total_h.saturating_sub(10));
    // v0.9.92: the results island closes DIRECTLY under the main island
    // — the dashboard's own edge-to-edge spacing (the old one-row blank
    // separator between the two islands retired).
    let result_h = total_h.saturating_sub(main_h).max(9);

    // ── Main island: scope buttons, live indicator, transfer bars, petals ──
    let available = main_w.saturating_sub(4);
    let scope_short = if state.speed_state.scope == "local" {
        t.tui_local
    } else {
        t.tui_global
    };
    let state_word = if state.speed_state.running {
        t.tui_testing_word
    } else if state.speed_state.result.is_some() {
        t.tui_done_word
    } else {
        t.tui_idle_word
    };
    let proxy_title = match state.settings.speedtest_proxy_mode.as_str() {
        "everything" => format!("{}: {}", t.tile_proxy_status, t.opt_speed_proxy_everything),
        "failed" => format!("{}: {}", t.tile_proxy_status, t.opt_speed_proxy_failed),
        _ => format!("{}: {}", t.tile_proxy_status, t.opt_speed_proxy_off),
    };

    let mut main_body: Vec<Ln> = Vec::new();
    let live = state.speed_state.progress.last().cloned();

    // The scope buttons — the same two regions the GUI's choose-region island
    // offers; Left/Right (or Tab) switch, Space/Enter run the selected scope.
    let global_on = state.speed_state.scope != "local";
    let mut buttons = Ln::new();
    let global_button = if global_on {
        format!("[ {} {} ]", g.blossom, t.tui_global)
    } else {
        format!("  {}    ", t.tui_global)
    };
    let local_button = if global_on {
        format!("  {}     ", t.tui_local)
    } else {
        format!("[ {} {}  ]", g.blossom, t.tui_local)
    };
    buttons.push(
        global_button,
        if global_on {
            theme.bold(theme.green)
        } else {
            Style::new().fg(theme.gray)
        },
    );
    buttons.push("   ", Style::new());
    buttons.push(
        local_button,
        if global_on {
            Style::new().fg(theme.gray)
        } else {
            theme.bold(theme.green)
        },
    );
    let pad = available.saturating_sub(buttons.width() + 2) / 2;
    let mut padded_buttons = Ln::new();
    padded_buttons.gap(pad, None);
    padded_buttons.push_ln(&buttons);
    main_body.push(padded_buttons);

    // The live indicator — the same "test running · live mbps" line the GUI
    // shows under its region buttons, fed by the engine's progress stream.
    let mut indicator = Ln::new();
    let sep = format!("  {}  ", g.dot);
    if state.speed_state.running {
        indicator.push(g.mark, Style::new().fg(theme.rose));
        indicator.push(
            format!(" {}", t.tui_testing_word),
            theme.bold(theme.pink),
        );
        if let Some(progress) = &live {
            indicator.push(sep.clone(), Style::new().fg(theme.gray));
            indicator.push(progress.phase.clone(), Style::new().fg(theme.cyan));
            indicator.push(sep.clone(), Style::new().fg(theme.gray));
            indicator.push(progress.endpoint.clone(), Style::new().fg(theme.pink));
            if progress.live_mbps > 0.0 {
                indicator.push(sep, Style::new().fg(theme.gray));
                indicator.push(
                    t.mbps_live(progress.live_mbps),
                    Style::new().fg(theme.green),
                );
            }
        } else {
            indicator.push(t.tui_starting, Style::new().fg(theme.gray));
        }
    } else {
        indicator.push(t.tui_space_starts, Style::new().fg(theme.gray));
    }
    let mut padded_indicator = Ln::new();
    let indicator_pad = available.saturating_sub(indicator.width() + 2) / 2;
    padded_indicator.gap(indicator_pad, None);
    padded_indicator.push_ln(&indicator);
    main_body.push(padded_indicator);
    main_body.push(Ln::new());

    // The transfer bars: live values from the engine stream while running,
    // the completed result's values once the run finishes (so the bars never
    // freeze on a stale mid-run phase).
    let result = state.speed_state.result.as_ref();
    let transfer_labels = [t.download, t.upload];
    // v0.9.85: both bars share ONE width budget — the label column is the
    // WIDEST label of the pair, so Download and Upload bars measure exactly
    // the same (the old per-label math left the download bar two cells
    // shorter than the upload one).
    let label_col = transfer_labels
        .iter()
        .map(|label| label.chars().count())
        .max()
        .unwrap_or(9);
    for (index, label) in transfer_labels.iter().enumerate() {
        let (phase, live_mbps) = if state.speed_state.running {
            let phase = live
                .as_ref()
                .map(|p| p.phase.as_str())
                .unwrap_or(t.tui_wait_word);
            let value = live
                .as_ref()
                .filter(|p| {
                    let is_down = index == 0;
                    (is_down && p.phase.contains("download"))
                        || (!is_down && p.phase.contains("upload"))
                })
                .map(|p| p.live_mbps);
            (phase, value)
        } else {
            let value = result.and_then(|r| {
                if index == 0 {
                    r.download_mbps
                } else {
                    r.upload_mbps
                }
            });
            (t.tui_done_word, value)
        };
        let pct = live_mbps
            .map(|mbps| ((mbps * 10.0) as i32).clamp(0, 1000) / 10)
            .unwrap_or(-1);
        let mut bar = make_bar(
            available
                .saturating_sub(label_col + scope_short.chars().count() + 9 + 12)
                .max(3),
            pct,
            theme.green,
            theme,
            g,
        );
        let mut row = Ln::new();
        row.push(format!("{:<9}", label), Style::new().fg(theme.cyan));
        row.push(format!("{:<8}", scope_short), Style::new());
        let value = live_mbps
            .map(|mbps| format!("{:>6} ", t.mbps_live(mbps)))
            .unwrap_or_else(|| "   -- ".into());
        row.push(&value, Style::new().fg(theme.green));
        row.push(" ", Style::new());
        row.push_ln(&mut bar);
        row.push(format!(" {}", phase), Style::new().fg(theme.gray));
        main_body.push(row);
    }

    // The drifting petals row (the NetScope identity accent).
    let petals = petals_row(available, theme, g);
    let mut petal_row = Ln::new();
    let petal_pad = available.saturating_sub(petals.width() + 2) / 2;
    petal_row.gap(petal_pad, None);
    petal_row.push_ln(&petals);
    main_body.push(petal_row);

    while main_body.len() < main_h.saturating_sub(2) {
        main_body.push(Ln::new());
    }

    let main_title = Ln::styled(
        t.tui_speed_title
            .replacen("{}", state_word, 1)
            .replacen("{}", &proxy_title, 1),
        theme.bold(theme.pink),
    );
    let mut main_frame = vec![box_top(main_w, &main_title, theme, g, theme.pink)];
    for row in main_body {
        main_frame.push(box_row(main_w, &row, theme, g, theme.pink));
    }
    main_frame.push(box_bottom(main_w, g, theme.pink));

    // ── Results island — the GUI result block: scope, download, upload,
    // latency, jitter, data used (with ok/tested), completed-at, message ──
    let mut result_body: Vec<Ln> = Vec::new();
    match &state.speed_state.result {
        Some(result) => {
            let fmt = |value: Option<f64>| {
                value
                    .map(|v| format!("{v:.2} MB/s"))
                    .unwrap_or_else(|| "--".into())
            };
            let scope_label = if result.scope.eq_ignore_ascii_case("LOCAL") {
                t.tui_local
            } else {
                t.tui_global
            };
            result_body.push(Ln::styled(
                format!(
                    "{:<12}{:<16}{:<16}",
                    t.tui_scope,
                    t.download.to_uppercase(),
                    t.upload.to_uppercase()
                ),
                theme.bold(theme.pink),
            ));
            result_body.push(Ln::text(format!(
                "{:<12}{:<16}{:<16}",
                scope_label,
                fmt(result.download_mbps),
                fmt(result.upload_mbps)
            )));
            let mut row = Ln::new();
            row.push(t.latency, Style::new().fg(theme.cyan));
            row.push(
                format!(
                    "  {}",
                    result
                        .latency_ms
                        .map(|ms| t.ms_short(ms))
                        .unwrap_or_else(|| "--".into())
                ),
                Style::new(),
            );
            result_body.push(row);
            // v0.9.6: jitter — the GUI result block has shown it all along;
            // the terminal view omitted it.
            let mut row = Ln::new();
            row.push(t.jitter, Style::new().fg(theme.cyan));
            row.push(
                format!(
                    "  {}",
                    result
                        .jitter_ms
                        .map(|ms| t.ms_short(ms))
                        .unwrap_or_else(|| "--".into())
                ),
                Style::new(),
            );
            result_body.push(row);
            let mut row = Ln::new();
            row.push(t.data_used, Style::new().fg(theme.cyan));
            row.push(
                format!("  ~ {:.2} MB  ", result.bytes_used as f64 / 1_000_000.0),
                Style::new(),
            );
            row.push(format!("{} ", g.dot), Style::new().fg(theme.gray));
            row.push(
                t.tui_transfers_ok
                    .replacen("{}", &t.num(result.ok_endpoints), 1)
                    .replacen("{}", &t.num(result.tested_endpoints), 1),
                Style::new(),
            );
            result_body.push(row);
            let mut row = Ln::new();
            row.push(t.tui_completed, Style::new().fg(theme.cyan));
            row.push(
                format!("  {}", t.num(result.completed_at.format("%H:%M:%S"))),
                Style::new(),
            );
            result_body.push(row);
            if !result.message.is_empty() {
                result_body.push(Ln::styled(
                    result.message.clone(),
                    Style::new().fg(theme.gray),
                ));
            }
        }
        None => {
            result_body.push(Ln::styled(
                t.tui_no_result,
                Style::new().fg(theme.gray),
            ));
        }
    }
    if let Some(error) = &state.speed_state.error {
        result_body.push(Ln::styled(error.clone(), Style::new().fg(theme.red)));
    }
    let results_title = Ln::styled(t.tui_results_title, theme.bold(theme.pink));
    let mut result_frame = vec![box_top(main_w, &results_title, theme, g, theme.pink)];
    for row in result_body {
        result_frame.push(box_row(main_w, &row, theme, g, theme.pink));
    }
    while result_frame.len() < result_h.saturating_sub(1) {
        result_frame.push(box_row(main_w, &Ln::new(), theme, g, theme.pink));
    }
    result_frame.push(box_bottom(main_w, g, theme.pink));

    // ── Endpoint Health panel — the same browser the GUI page renders,
    // fed from the shared health file: mode chips + endpoint rows. ────────
    let working = state.speed_state.endpoint_mode == "working";
    let health_title = Ln::styled(t.tui_endpoint_health_title, theme.bold(theme.pink));
    let mut server_frame = vec![box_top(side_w, &health_title, theme, g, theme.pink)];
    let mut server_body: Vec<Ln> = Vec::new();

    // The mode chips ride the first body row (the narrow panel title would
    // clip them) — the same WORKING/ALL pair the GUI's filter chips offer.
    let mut chips = Ln::new();
    if working {
        chips.push(format!("[{}]", t.mode_working), theme.bold(theme.green));
        chips.push(format!("  {}", t.configs_filter_all), Style::new().fg(theme.gray));
    } else {
        chips.push(t.mode_working, Style::new().fg(theme.gray));
        chips.push(
            format!("  [{}]", t.configs_filter_all),
            theme.bold(theme.green),
        );
    }
    chips.push(t.tui_m_toggles, Style::new().fg(theme.gray));
    server_body.push(chips);

    // The same row set the GUI renders — the mode chips select the RUN
    // behaviour (working/all candidates), exactly like the GUI page.
    let filtered: Vec<&EndpointHealthRow> = state.speed_state.endpoints.iter().collect();
    if filtered.is_empty() {
        server_body.push(Ln::styled(
            t.no_health,
            Style::new().fg(theme.gray),
        ));
        server_body.push(Ln::styled(
            t.no_health_detail,
            Style::new().fg(theme.gray),
        ));
    } else {
        // One row of the budget feeds the mode-chips row above the list.
        let visible = total_h.saturating_sub(4);
        let scroll = state
            .speed_state
            .endpoint_scroll
            .min(filtered.len().saturating_sub(1));
        for row in filtered.iter().skip(scroll).take(visible) {
            server_body.push(health_row(row, theme, t));
        }
        if filtered.len() > visible {
            let mut row = Ln::new();
            row.push(
                t.tui_health_scroll
                    .replacen("{}", &t.num(scroll + 1), 1)
                    .replacen("{}", &t.num((scroll + visible).min(filtered.len())), 1)
                    .replacen("{}", &t.num(filtered.len()), 1),
                Style::new().fg(theme.gray),
            );
            server_body.push(row);
        }
    }
    for row in server_body {
        server_frame.push(box_row(side_w, &row, theme, g, theme.pink));
    }
    while server_frame.len() < total_h.saturating_sub(1) {
        server_frame.push(box_row(side_w, &Ln::new(), theme, g, theme.pink));
    }
    server_frame.push(box_bottom(side_w, g, theme.pink));

    // Compose: main + results on the left, endpoint health on the right —
    // the map opens the frame at the top (v0.9.87). v0.9.92: the two
    // left islands touch edge-to-edge (no blank separator row).
    let mut out: Vec<Ln> = nav;
    let height = main_h + result_h;
    for index in 0..height {
        let mut row = Ln::new();
        if let Some(line) = main_frame.get(index) {
            row.push_ln(line);
        } else if let Some(line) = result_frame.get(index - main_h) {
            row.push_ln(line);
        }
        row.pad_to(main_w, None);
        row.push(" ", Style::new());
        if let Some(line) = server_frame.get(index) {
            row.push_ln(line);
        }
        out.push(row);
    }
    // v0.9.89: the screen's own shortcut ISLAND closes the frame (the
    // tabs map opened it) — small, centered, one line, themed chords.
    out.extend(super::foot_island(
        cols,
        theme,
        g,
        t,
        t.tui_foot_speedtest,
    ));
    out
}

/// One endpoint health row: scope, direction, host, HTTP code, status.
fn health_row(row: &EndpointHealthRow, theme: &TuiTheme, t: &sakura_netscope_core::i18n::Texts) -> Ln {
    let (status_color, status_text) = match row.status {
        "OK" => (theme.green, t.verdict_ok),
        "UNSUPPORTED" => (theme.gray, t.tui_unsupported),
        "COOLING DOWN" => (theme.yellow, t.tui_cooling),
        "RETRY" => (theme.yellow, t.tui_retry),
        _ => (theme.gray, t.tui_untested),
    };
    let mut line = Ln::new();
    line.push(
        format!("{:<7}{:<9}", row.scope, row.direction),
        Style::new().fg(theme.cyan),
    );
    line.push(
        format!("{:<28}", row.host),
        if row.status == "OK" {
            Style::new().fg(theme.pink)
        } else {
            Style::new().fg(theme.gray)
        },
    );
    let http = if row.http.is_empty() || row.http == "000" {
        "  n/a ".to_string()
    } else {
        format!(" HTTP {} ", row.http)
    };
    line.push(http, Style::new().fg(theme.gray));
    line.push(status_text, Style::new().fg(status_color));
    line
}

fn petals_row(width: usize, theme: &TuiTheme, g: &Glyphs) -> Ln {
    // A bounded, deterministic drift of petals across the island bottom.
    let mut row = Ln::new();
    let petals = [".", ",", "*", "o", "~"];
    let mut x = 3usize;
    let mut i = 0usize;
    while x < width {
        let petal = petals[(i * 7 + x) % 5];
        let color = if (x + i) % 2 == 0 {
            theme.pink
        } else {
            theme.rose
        };
        row.push(petal, Style::new().fg(color));
        x += 3 + (i * 5) % 4;
        i += 1;
    }
    let _ = g;
    row
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    match key {
        TuiKey::Esc => {
            if state.speed_state.running {
                state.send(CoreMsg::CancelSpeedTest);
                state.speed_state.running = false;
            }
            Outcome::Back
        }
        TuiKey::Space | TuiKey::Enter => {
            if state.speed_state.running {
                state.send(CoreMsg::CancelSpeedTest);
                state.speed_state.running = false;
            } else {
                state.speed_state.running = true;
                state.speed_state.result = None;
                state.speed_state.error = None;
                state.speed_state.progress.clear();
                state.send(CoreMsg::RunSpeedTest(state.speed_state.scope.clone()));
            }
            Outcome::Redraw
        }
        TuiKey::Tab | TuiKey::Left | TuiKey::Right => {
            let index = SCOPES
                .iter()
                .position(|scope| *scope == state.speed_state.scope)
                .unwrap_or(0);
            state.speed_state.scope = SCOPES[(index + 1) % SCOPES.len()].into();
            Outcome::Redraw
        }
        // v0.9.6: the WORKING/ALL endpoint mode — the same FilterChips pair
        // the GUI's endpoint health island drives.
        TuiKey::Char('m') | TuiKey::Char('M') => {
            state.speed_state.endpoint_mode = if state.speed_state.endpoint_mode == "working" {
                "all".into()
            } else {
                "working".into()
            };
            Outcome::Redraw
        }
        // v0.9.6: refresh the endpoint health rows from the shared health
        // file — the same refresh the GUI page's button performs.
        TuiKey::Char('r') | TuiKey::Char('R') => {
            state.send(CoreMsg::RefreshSpeedEndpoints);
            Outcome::Redraw
        }
        TuiKey::Up => {
            state.speed_state.endpoint_scroll = state.speed_state.endpoint_scroll.saturating_sub(1);
            Outcome::Redraw
        }
        TuiKey::Down => {
            // v0.9.88: the runaway fix — the raw offset clamps to the list
            // the render shows (the old unchecked +1 walked past the end,
            // and Up then needed as many presses to walk back).
            let max = state.speed_state.endpoints.len().saturating_sub(1);
            state.speed_state.endpoint_scroll = (state.speed_state.endpoint_scroll + 1).min(max);
            Outcome::Redraw
        }
        _ => Outcome::Ignore,
    }
}
