//! The provider details screen (the reference's `details_screen`) — one
//! provider's live metrics, history strip and per-check results.

use super::{Outcome, Screen, draw_screen};
use crate::app::AppState;
use crate::glyphs::Glyphs;
use crate::line::{Ln, clr_for, make_bar, pct_text};
use crate::metrics::{MIN_SAMPLES, provider_metrics};
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;
use sakura_netscope_core::model::{ProbeStatus, Provider, ProviderGroup, Region};

/// Render the details screen for the currently selected dashboard row.
pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());
    let Some(provider) = selected_provider(state) else {
        return draw_screen(
            t.tui_provider_details,
            t.tui_foot_details,
            &[Ln::styled(t.d_no_samples, Style::new().fg(theme.gray))],
            cols,
            rows,
            theme,
            g,
            false,
            t,
            // The details dialog owns no map entry — nothing highlights.
            Screen::Details,
        );
    };
    let metrics = provider_metrics(provider, &state.snapshot, &state.settings);
    let snapshot = &state.snapshot;
    let mut content: Vec<Ln> = Vec::new();

    let region_label = match provider.region {
        Region::Global => t.tui_global,
        Region::Inside => t.tui_inside,
    };
    let group_label = match provider.group {
        ProviderGroup::Sites => t.d_group_site,
        ProviderGroup::Mirrors => t.search_kind_mirror,
        ProviderGroup::Providers => t.d_group_provider,
    };
    let mut header = Ln::new();
    header.push(&provider.name, theme.bold(theme.pink));
    header.push(
        format!("  ({region_label} {group_label})"),
        Style::new().fg(theme.gray),
    );
    content.push(header);
    let mut row = Ln::new();
    row.push(t.d_host, Style::new().fg(theme.cyan));
    row.push("        ", Style::new());
    row.push(&provider.host, Style::new());
    content.push(row);
    let checks = provider
        .checks
        .iter()
        .map(|check| check.label())
        .collect::<Vec<_>>()
        .join(",");
    let mut row = Ln::new();
    row.push(t.d_checks, Style::new().fg(theme.cyan));
    row.push("      ", Style::new());
    row.push(checks, Style::new());
    content.push(row);
    if !provider.note.is_empty() {
        let mut row = Ln::new();
        row.push(t.d_note, Style::new().fg(theme.cyan));
        row.push("        ", Style::new());
        row.push(&provider.note, Style::new());
        content.push(row);
    }
    content.push(Ln::new());

    let state_color = clr_for(metrics.state, theme);
    let mut row = Ln::new();
    row.push(t.d_state, Style::new().fg(theme.cyan));
    row.push("       ", Style::new());
    let state_word = crate::dashboard::state_word(metrics.state, t);
    row.push(state_word, Style::new().fg(state_color));
    content.push(row);

    let pct = pct_text(metrics.pct);
    let history = snapshot.history.get(&provider.id);
    let cycles = history.map(|h| h.len()).unwrap_or(0);
    let mut row = Ln::new();
    row.push(t.d_reachability, Style::new().fg(theme.cyan));
    row.push(" ", Style::new());
    row.push(
        t.d_reach_summary
            .replacen("{}", t.percent(metrics.pct as f64).trim(), 1)
            .replacen("{}", &t.num(metrics.ones), 1)
            .replacen("{}", &t.num(cycles), 1)
            .replacen("{}", &t.num(state.settings.history_window), 1)
            .replacen("{}", &t.num(MIN_SAMPLES), 1),
        Style::new(),
    );
    content.push(row);

    // ICMP / HTTPS / DNS per-check summaries from the latest result.
    if let Some(result) = snapshot.results.get(&provider.id) {
        let summarize = |kind: &str| -> Ln {
            let check = result.checks.iter().find(|check| check.kind == kind);
            let mut row = Ln::new();
            row.push(
                format!("{:<9}", kind.to_ascii_uppercase()),
                Style::new().fg(theme.cyan),
            );
            match check {
                Some(check) if check.success => {
                    let latency = check
                        .latency_ms
                        .map(|ms| t.tui_ok_ms.replace("{}", &t.num(ms)))
                        .unwrap_or_else(|| t.verdict_ok.into());
                    row.push(latency, Style::new().fg(theme.green));
                    if let Some(code) = check.http_status {
                        row.push(format!(" HTTP {code}"), Style::new());
                    }
                }
                Some(_) => {
                    row.push(t.speed_failed, Style::new().fg(theme.red));
                }
                None => {
                    row.push(t.vpn_status_not_checked, Style::new().fg(theme.gray));
                }
            }
            row
        };
        content.push(summarize("icmp"));
        content.push(summarize("https"));
        content.push(summarize("dns"));
    }

    let (mean, min, max, samples) = snapshot
        .rtt_stats(&provider.id)
        .map(|(mean, min, max, samples)| {
            (Some(t.ms(mean)), Some(t.ms(min)), Some(t.ms(max)), samples)
        })
        .unwrap_or((None, None, None, 0));
    let mut row = Ln::new();
    row.push(t.latency, Style::new().fg(theme.cyan));
    row.push("     ", Style::new());
    row.push(
        t.d_rtt_summary
            .replacen("{}", mean.as_deref().unwrap_or(t.value_na), 1)
            .replacen("{}", min.as_deref().unwrap_or(t.value_na), 1)
            .replacen("{}", max.as_deref().unwrap_or(t.value_na), 1)
            .replacen("{}", &t.num(samples), 1),
        Style::new(),
    );
    content.push(row);

    // History strip: one glyph per cycle, green for answered cycles.
    let mut history_row = Ln::new();
    history_row.push(t.tui_history, Style::new().fg(theme.cyan));
    history_row.push("     ", Style::new());
    if let Some(history) = history {
        if history.is_empty() {
            history_row.push(t.d_no_samples, Style::new().fg(theme.gray));
        } else {
            for status in history {
                match status {
                    ProbeStatus::Up => {
                        history_row.push(g.bar_full, Style::new().fg(theme.green));
                    }
                    ProbeStatus::Degraded => {
                        history_row.push(g.bar_full, Style::new().fg(theme.yellow));
                    }
                    _ => {
                        history_row.push("x", Style::new().fg(theme.red));
                    }
                }
            }
        }
    } else {
        history_row.push(t.d_no_samples, Style::new().fg(theme.gray));
    }
    content.push(history_row);

    let bar = make_bar(40, metrics.pct, state_color, theme, g);
    let mut row = Ln::new();
    row.push_ln(&bar);
    row.push(" ", Style::new());
    row.push(pct, Style::new().fg(state_color));
    content.push(row);

    draw_screen(
        t.tui_provider_details,
        t.tui_foot_details,
        &content,
        cols,
        rows,
        theme,
        g,
        false,
        t,
        // The details dialog owns no map entry — nothing highlights.
        Screen::Details,
    )
}

/// Any key leaves the details screen (theme keys are handled centrally).
pub fn handle_key(_state: &mut AppState, _key: &TuiKey) -> Outcome {
    Outcome::Back
}

fn selected_provider(state: &AppState) -> Option<&Provider> {
    // v0.9.84: the selected row of the FOCUSED preset panel (one of the
    // four target groups the dashboard now renders).
    let focus = state.focus.min(crate::dashboard::PANEL_ORDER.len() - 1);
    let group = crate::dashboard::PANEL_ORDER[focus];
    let list: Vec<&Provider> = state
        .providers
        .iter()
        .filter(|p| p.region == group.region() && p.group == group.provider_group())
        .collect();
    let sel = state.sel[focus].min(list.len().saturating_sub(1));
    list.get(sel).copied()
}
