//! The global Find view — the TUI presentation of the shared search index
//! (Blueprint 4.1.0 §22.8), v0.9.92: REBUILT to full GUI parity. The
//! shared Ctrl+F binding opens it from every page; there is no alternate
//! primary key.
//!
//! ```text
//! ╭─ Find ────────────────────────────────────────────────────────────╮
//! │ ⌕ google▏                                                         │
//! │ [PAGE] [TARGET] [MIRROR] [PROCESS] [TERM]                         │
//! ╰───────────────────────────────────────────────────────────────────╯
//! ╭─ Results ~ 3 ─────────────────────────────────────────────────────╮
//! │ ▶ Google DNS            8.8.8.8                       TARGET      │
//! │   Google Cloud          cloud.google.com              TARGET      │
//! │   …the window follows the selection…                              │
//! ╰───────────────────────────────────────────────────────────────────╯
//! ```
//!
//! * the QUERY island — the find page's own card: the live query field
//!   (every printable character types into it, the `q` quick-quit alias
//!   stays suppressed) above the KIND toggles;
//! * the KIND row — the GUI's own toggle boxes, one per result kind
//!   (page / target / mirror / process / term): a kind that is ON wears
//!   brackets in its own colour, OFF wears parentheses in gray. ←/→
//!   walk the row, Space toggles the walked kind (the GUI's multi-select
//!   semantics — any subset, not just one), Tab cycles the solo filters;
//! * the RESULTS island — one line per result in the GUI's own shape
//!   (the label on the left, the technical detail after it, the kind
//!   chip — `kind ~ context` — on the right edge, every kind in its own
//!   colour), a scroll window that FOLLOWS the selection, and the live
//!   count in the island's title;
//! * Enter applies the hit with the GUI's OWN behaviour — pages
//!   navigate, settings hits open the Settings page on the exact
//!   category and row (the anchor the shared index carries), provider
//!   hits select and scroll to the row on its dashboard panel (or the
//!   Mirrors page), process hits jump to Traffic watch and select the
//!   first visible row of that process, term hits open the Glossary.
//!
//! Escape closes and restores the previous view. The query clears when
//! a result opens, exactly like the GUI's overlay.

use super::Outcome;
use crate::app::AppState;
use crate::glyphs::Glyphs;
use crate::line::{Ln, box_bottom, box_row, box_top};
use crate::screens::Screen;
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;
use sakura_netscope_core::search::{MAX_RESULTS, SearchKind, entry_matches, kind_enabled};

#[derive(Clone, Debug, Default)]
pub struct FindState {
    pub query: String,
    pub selected: usize,
    /// v0.9.92: the results window's top row — the list scrolls with the
    /// selection, so every one of the capped results stays reachable.
    pub top: usize,
    /// v0.9.92: the KIND row's cursor (←/→ walk it, Space toggles the
    /// kind under it).
    pub kind_cursor: usize,
    /// Which result kinds are switched on (empty = all).
    pub kind_filter: Vec<SearchKind>,
}

/// The find page's visible-result window — the same math the render
/// paints (nav island + the query island's four rows + the foot island),
/// so the keyboard's scroll can never drift from the screen.
fn results_visible(rows: usize) -> usize {
    rows.saturating_sub(super::NAV_ISLAND_ROWS + 4 + super::FOOT_ISLAND_ROWS)
        .max(4)
        .saturating_sub(2)
        .max(1)
}

pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());
    let inner = cols.saturating_sub(4).max(36);

    // ── The query island: the live field above the kind toggles ──────
    let cursor = if g.is_ascii { "_" } else { "▏" };
    let mut field = Ln::new();
    field.push(format!("{} ", g.blossom), Style::new().fg(theme.pink));
    if state.find.query.is_empty() {
        field.push(t.search_placeholder_active, Style::new().fg(theme.gray));
        field.push(cursor, theme.bold(theme.pink));
    } else {
        let tail: String = state
            .find
            .query
            .chars()
            .skip(state.find.query.chars().count().saturating_sub(36))
            .collect();
        field.push(&tail, theme.bold(theme.text));
        field.push(cursor, theme.bold(theme.pink));
    }
    field.fit(inner, None);

    // The kind toggles — the GUI's own boxes: ON = brackets in the
    // kind's colour, OFF = parentheses in gray; the cursor (←/→) wears
    // the mark so the walked chip is visible even while everything is on.
    let entries = state.search_entries();
    let present_kinds: Vec<SearchKind> = SearchKind::ALL
        .into_iter()
        .filter(|kind| entries.iter().any(|entry| entry.kind == *kind))
        .collect();
    let mut kinds = Ln::new();
    for (index, kind) in SearchKind::ALL.into_iter().enumerate() {
        if index > 0 {
            kinds.push("  ", Style::new());
        }
        let label = kind.label(t);
        let on = kind_enabled(&state.find.kind_filter, kind);
        let cursor_here = index == state.find.kind_cursor;
        let chip = if on {
            format!("[{label}]")
        } else {
            format!("({label})")
        };
        let style = if !on {
            Style::new().fg(theme.gray)
        } else if present_kinds.contains(&kind) {
            theme.bold(kind_color(kind, theme))
        } else {
            Style::new().fg(theme.gray)
        };
        if cursor_here {
            kinds.push(g.mark, theme.bold(theme.rose));
            kinds.push(" ", Style::new());
        } else {
            kinds.push("  ", Style::new());
        }
        kinds.push(chip, style);
    }
    kinds.fit(inner, None);

    let find_title = Ln::styled(t.tui_find_title, theme.bold(theme.pink));
    let mut out = super::nav_shortcut_rows(cols, theme, g, t, super::Screen::Find);
    let mut query_frame = vec![box_top(cols, &find_title, theme, g, theme.rose)];
    query_frame.push(box_row(cols, &field, theme, g, theme.rose));
    query_frame.push(box_row(cols, &kinds, theme, g, theme.rose));
    query_frame.push(box_bottom(cols, g, theme.rose));
    out.extend(query_frame);

    // ── The results island: the shared index, the shared matching rule,
    //    the GUI's own row shape, a window that follows the selection. ─
    let needle = state.find.query.to_lowercase();
    let results: Vec<&sakura_netscope_core::search::SearchEntry> = entries
        .iter()
        .filter(|entry| entry_matches(entry, &needle))
        .filter(|entry| kind_enabled(&state.find.kind_filter, entry.kind))
        .take(MAX_RESULTS)
        .collect();
    let total = results.len();
    let selected = state.find.selected.min(total.saturating_sub(1));
    let visible = results_visible(rows);
    let top = if selected < state.find.top {
        selected
    } else if selected >= state.find.top + visible {
        selected + 1 - visible
    } else {
        state.find.top
    };

    let results_title = Ln::styled(
        format!("{} ~ {}", t.tui_results_title, t.num(total)),
        theme.bold(theme.pink),
    );
    let mut results_frame = vec![box_top(cols, &results_title, theme, g, theme.pink)];
    if total == 0 {
        let mut row = Ln::new();
        row.push(g.unk, Style::new().fg(theme.gray));
        row.push(format!(" {}", t.search_no_results), Style::new().fg(theme.gray));
        row.fit(inner, None);
        results_frame.push(box_row(cols, &row, theme, g, theme.pink));
        let detail = Ln::styled(t.search_no_results_detail, Style::new().fg(theme.gray));
        results_frame.push(box_row(cols, &detail, theme, g, theme.pink));
    } else {
        // The row grid: mark + label (24) + detail (the middle) + the
        // kind chip (`kind ~ context`) right-aligned on the edge.
        let label_w = 24usize;
        let kind_text = |entry: &sakura_netscope_core::search::SearchEntry| match entry.context.as_deref() {
            Some(context) => format!("{} ~ {}", entry.kind.label(t), context),
            None => entry.kind.label(t).to_string(),
        };
        for (index, entry) in results.iter().enumerate().skip(top).take(visible) {
            let chip = kind_text(entry);
            let chip_w = chip.chars().count();
            let detail_w = inner
                .saturating_sub(2 + label_w + chip_w + 4)
                .max(4);
            let mut row = Ln::new();
            if index == selected {
                row.push(g.mark, theme.selection_style(true));
            } else {
                row.push(" ", Style::new());
            }
            row.push(" ", Style::new());
            let mut cell = Ln::text(entry.label.clone());
            cell.fit(label_w, None);
            if index == selected {
                cell = Ln::styled(
                    format!("{:<label_w$}", entry.label),
                    theme.selection_style(true),
                );
            }
            row.push_ln(&cell);
            row.push("  ", Style::new());
            if !entry.detail.is_empty() {
                let mut cell = Ln::text(entry.detail.clone());
                cell.fit(detail_w, None);
                row.push_ln(&cell);
            } else {
                let mut cell = Ln::new();
                cell.gap(detail_w, None);
                row.push_ln(&cell);
            }
            row.push("  ", Style::new());
            row.push(chip, theme.bold(kind_color(entry.kind, theme)));
            row.fit(inner, None);
            results_frame.push(box_row(cols, &row, theme, g, theme.pink));
        }
        if total > visible {
            let range = format!(
                "{}-{}/{}",
                t.num(top + 1),
                t.num((top + visible).min(total)),
                t.num(total)
            );
            let row = Ln::styled(range, Style::new().fg(theme.gray));
            results_frame.push(box_row(cols, &row, theme, g, theme.pink));
        }
    }
    // The island owns everything above the foot island — the dashboard's
    // own fill convention (no trailing blank slack).
    let results_h = rows
        .saturating_sub(super::NAV_ISLAND_ROWS + 4 + super::FOOT_ISLAND_ROWS)
        .max(4);
    while results_frame.len() < results_h.saturating_sub(1) {
        results_frame.push(box_row(cols, &Ln::new(), theme, g, theme.pink));
    }
    results_frame.push(box_bottom(cols, g, theme.pink));
    out.extend(results_frame);

    let foot_rows = rows.saturating_sub(super::FOOT_ISLAND_ROWS);
    while out.len() < foot_rows {
        out.push(Ln::new());
    }
    out.truncate(foot_rows);
    out.extend(super::foot_island(cols, theme, g, t, t.tui_foot_find));
    out
}

fn kind_color(kind: SearchKind, theme: &TuiTheme) -> ratatui::style::Color {
    match kind {
        SearchKind::Page => theme.pink,
        SearchKind::Target => theme.rose,
        SearchKind::Mirror => theme.red,
        SearchKind::Process => theme.green,
        SearchKind::Term => theme.yellow,
    }
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    let results_len = filtered_results(state).len();
    let visible = results_visible(state.rows);
    let follow = |state: &mut AppState| {
        let selected = state.find.selected.min(results_len.saturating_sub(1));
        if selected < state.find.top {
            state.find.top = selected;
        }
        if selected >= state.find.top + visible {
            state.find.top = selected + 1 - visible;
        }
    };
    match key {
        // The query field is a text input — every printable character
        // (including `q` and digits) types into it, and the quick-quit
        // alias stays suppressed while it owns focus. Esc closes.
        TuiKey::Esc => Outcome::Back,
        TuiKey::Backspace => {
            state.find.query.pop();
            state.find.selected = 0;
            state.find.top = 0;
            Outcome::Redraw
        }
        TuiKey::Char(character) => {
            state.find.query.push(*character);
            state.find.selected = 0;
            state.find.top = 0;
            Outcome::Redraw
        }
        TuiKey::Up => {
            state.find.selected = state.find.selected.saturating_sub(1);
            follow(state);
            Outcome::Redraw
        }
        TuiKey::Down => {
            if state.find.selected + 1 < results_len.max(1) {
                state.find.selected += 1;
            }
            follow(state);
            Outcome::Redraw
        }
        TuiKey::PageUp => {
            state.find.selected = state.find.selected.saturating_sub(visible.max(1));
            follow(state);
            Outcome::Redraw
        }
        TuiKey::PageDown => {
            state.find.selected =
                (state.find.selected + visible.max(1)).min(results_len.saturating_sub(1));
            follow(state);
            Outcome::Redraw
        }
        TuiKey::Home => {
            state.find.selected = 0;
            state.find.top = 0;
            Outcome::Redraw
        }
        TuiKey::End => {
            state.find.selected = results_len.saturating_sub(1);
            follow(state);
            Outcome::Redraw
        }
        // ←/→ walk the KIND row; Space toggles the walked kind — the
        // GUI's own multi-select semantics (any subset of kinds on).
        TuiKey::Left => {
            state.find.kind_cursor =
                (state.find.kind_cursor + SearchKind::ALL.len() - 1) % SearchKind::ALL.len();
            Outcome::Redraw
        }
        TuiKey::Right => {
            state.find.kind_cursor = (state.find.kind_cursor + 1) % SearchKind::ALL.len();
            Outcome::Redraw
        }
        TuiKey::Space => {
            let kind = SearchKind::ALL[state.find.kind_cursor.min(SearchKind::ALL.len() - 1)];
            if state.find.kind_filter.is_empty() {
                // The first touch starts from "all on", exactly like the
                // GUI's toggle boxes.
                state.find.kind_filter = SearchKind::ALL.to_vec();
            }
            match state
                .find
                .kind_filter
                .iter()
                .position(|value| *value == kind)
            {
                Some(position) => {
                    state.find.kind_filter.remove(position);
                }
                None => state.find.kind_filter.push(kind),
            }
            state.find.selected = 0;
            state.find.top = 0;
            Outcome::Redraw
        }
        // Tab cycles the solo filters (all → each single kind → all);
        // BackTab walks the same ring backwards.
        TuiKey::Tab | TuiKey::BackTab => {
            let kinds: Vec<SearchKind> = SearchKind::ALL.into_iter().collect();
            let forward = matches!(key, TuiKey::Tab);
            if state.find.kind_filter.is_empty() {
                state.find.kind_filter = vec![if forward {
                    kinds[0]
                } else {
                    kinds[kinds.len() - 1]
                }];
            } else {
                let current = kinds
                    .iter()
                    .position(|k| state.find.kind_filter.contains(k))
                    .unwrap_or(0);
                let next = if forward {
                    current + 1
                } else {
                    current + kinds.len() - 1
                };
                if next >= kinds.len() {
                    state.find.kind_filter.clear();
                } else {
                    state.find.kind_filter = vec![kinds[next]];
                }
            }
            state.find.selected = 0;
            state.find.top = 0;
            Outcome::Redraw
        }
        TuiKey::Enter => {
            let results = filtered_results(state);
            if let Some(entry) = results.get(state.find.selected) {
                let target = entry.target.clone();
                // The GUI's overlay clears the query when a result opens.
                state.find.query.clear();
                state.find.selected = 0;
                state.find.top = 0;
                apply_target(state, &target);
            }
            Outcome::Redraw
        }
        _ => Outcome::Ignore,
    }
}

fn filtered_results(state: &AppState) -> Vec<sakura_netscope_core::search::SearchEntry> {
    let entries = state.search_entries();
    let needle = state.find.query.to_lowercase();
    entries
        .into_iter()
        .filter(|entry| kind_enabled(&state.find.kind_filter, entry.kind))
        .filter(|entry| entry_matches(entry, &needle))
        .take(MAX_RESULTS)
        .collect()
}

/// Apply one result — the GUI's own activation behaviour, rule for rule:
/// pages navigate, settings hits open the Settings page focused on the
/// exact category and control row, provider hits select and scroll to
/// the row on its dashboard panel (the four-panel map, not just the two
/// regions) or the Mirrors page, process hits jump to Traffic watch and
/// select the first visible row of that process, term hits open the
/// Glossary.
fn apply_target(state: &mut AppState, target: &sakura_netscope_core::search::SearchTarget) {
    use sakura_netscope_core::pages::AppPage;
    use sakura_netscope_core::search::SearchTarget;
    match target {
        SearchTarget::Page(page) => match page {
            AppPage::Configs => state.screen = Screen::Configs,
            AppPage::SpeedTest => state.screen = Screen::SpeedTest,
            AppPage::TrafficWatch => state.screen = Screen::TrafficWatch,
            AppPage::SshControl => state.screen = Screen::Ssh,
            AppPage::Diagnostics => state.screen = Screen::Diagnostics,
            AppPage::Settings => state.screen = Screen::Settings,
            AppPage::Glossary => state.screen = Screen::Glossary,
            AppPage::Mirrors => state.screen = Screen::Mirrors,
            AppPage::Shortcuts => {
                state.screen = Screen::About;
                state.about.selected = 1;
            }
            AppPage::About | AppPage::Uninstall => state.screen = Screen::About,
            _ => state.screen = Screen::Dashboard,
        },
        SearchTarget::Setting { category, anchor } => {
            // The GUI opens the Settings page focused on the category and
            // scrolls to (and pulses) the exact control row; the TUI
            // selects the row inside the category tab.
            super::settings::focus_setting(state, category, anchor);
        }
        SearchTarget::Provider { page, id } => {
            // Select the provider's row on its dashboard panel — the
            // four-panel map (network panels AND site panels), exactly
            // the GUI's SelectRow.
            if let Some(index) = state.providers.iter().position(|p| p.id == *id) {
                let provider = &state.providers[index];
                let panel = match (provider.region, provider.group) {
                    (
                        sakura_netscope_core::model::Region::Global,
                        sakura_netscope_core::model::ProviderGroup::Providers,
                    ) => 0,
                    (
                        sakura_netscope_core::model::Region::Inside,
                        sakura_netscope_core::model::ProviderGroup::Providers,
                    ) => 1,
                    (
                        sakura_netscope_core::model::Region::Global,
                        sakura_netscope_core::model::ProviderGroup::Sites,
                    ) => 2,
                    _ => 3,
                };
                let list: Vec<usize> = state
                    .providers
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| {
                        p.region == provider.region && p.group == provider.group
                    })
                    .map(|(i, _)| i)
                    .collect();
                if let Some(row) = list.iter().position(|i| *i == index) {
                    state.focus = panel;
                    state.sel[panel] = row;
                    state.scroll[panel] = row.saturating_sub(2);
                }
            }
            state.screen = if *page == AppPage::Mirrors {
                Screen::Mirrors
            } else {
                Screen::Dashboard
            };
        }
        SearchTarget::Process(name) => {
            // The GUI jumps to Traffic watch and selects the first
            // VISIBLE row of the process (inside the current filters);
            // the TUI rides the same filtered view.
            state.screen = Screen::TrafficWatch;
            state.traffic_state.focus = super::traffic::TrafficFocus::Table;
            state.traffic_state.detail = false;
            state.traffic_state.search_page = false;
            let filtered = super::traffic::visible_connections(state);
            if let Some(row) = filtered
                .iter()
                .position(|connection| connection.process == *name)
            {
                state.traffic_state.selected = row;
                let window = super::traffic::table_rows_visible(state, state.cols, state.rows);
                if row < state.traffic_state.scroll {
                    state.traffic_state.scroll = row;
                }
                if row >= state.traffic_state.scroll + window {
                    state.traffic_state.scroll = row + 1 - window;
                }
            }
        }
        SearchTarget::Term => state.screen = Screen::Glossary,
    }
}
