//! The System Mirrors page — the GUI's own island stack (v0.9.85):
//!
//! * the two LINUX-MIRROR islands (Global mirrors / Local mirrors) that
//!   left the dashboard, rendered through the shared provider-row system
//!   exactly like the GUI's `mirrors-duo`;
//! * the CURRENT MIRRORS island — the distro's own repository list
//!   probed by the shared Core scanner, ranked best-to-worst (reachable
//!   by latency, then untested, then failures), with the OS identity
//!   riding the heading through the GUI's own `~` join
//!   (`Current mirrors ~ EndeavourOS (x86_64)` — v0.9.87, the distro's
//!   name in the theme's secondary colour) and the Test state beside it.
//!   v0.9.91 round two (the report: «اون wait عه که گذاشتی … بیا اینو
//!   اینوطری کن: pacman · up 120 ms ~ https://…»): every entry rides ONE
//!   compact row — the family, the state word with its timing, then the
//!   URL — and a terminal too narrow for the whole line stacks the URL
//!   beneath the head. The window SCROLLS INSIDE the island (the duo
//!   and the footer stay anchored, so scrolling never drags a border
//!   through the frame);
//! * the scan-status island RETIRED (v0.9.91 round two: «متن های اشغال
//!   اضافه به درد نمیخوره» — the last-tested stamp and the scan note
//!   left the page whole).
//!
//! Space starts the test round; while testing, Space stops it (the
//! partial results stay on screen). Up/Down walk the list, PageUp/
//! PageDown jump a window. v0.9.11's discovery scan (a disk read, no
//! network) still names the distro the moment the page appears.

use super::Outcome;
use crate::app::{AppState, CoreMsg};
use crate::glyphs::Glyphs;
use crate::line::{Ln, box_bottom, box_row, box_top, clr_for};
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;
use sakura_netscope_core::model::{ProviderGroup, Region};
use sakura_netscope_core::services::system_mirrors::SystemMirrorScan;

#[derive(Clone, Debug, Default)]
pub struct MirrorState {
    pub scan: Option<SystemMirrorScan>,
    pub scanning: bool,
    /// v0.9.85: the PAGE scroll — the mirrors page grew into an island
    /// stack, so the arrows now walk the whole page (the old entry-only
    /// offset retired with the single-list layout).
    pub offset: usize,
    /// v0.9.11: the in-flight probe round's abort handle — Space stops a
    /// running test by aborting the spawned task (the partial results
    /// already folded into `scan` stay visible).
    pub abort: Option<tokio::task::AbortHandle>,
}

/// v0.9.11: the sort key — best-to-worst. Reachable mirrors lead (by
/// latency), untested ones wait in the middle, failures close the list.
fn mirror_rank(
    entry: &sakura_netscope_core::services::system_mirrors::SystemMirrorEntry,
) -> (u8, u64, String) {
    let rank = match entry.state.as_str() {
        "UP" => 0,
        "TESTING" | "WAIT" => 1,
        _ => 2,
    };
    let latency = entry.ms.parse::<u64>().unwrap_or(u64::MAX);
    (rank, latency, entry.source.clone())
}

use sakura_netscope_core::services::system_mirrors::SystemMirrorEntry;

/// The ranked entries in the display order (best-to-worst).
fn ranked_entries(
    scan: &sakura_netscope_core::services::system_mirrors::SystemMirrorScan,
) -> Vec<SystemMirrorEntry> {
    let mut entries = scan.entries.clone();
    entries.sort_by(|a, b| mirror_rank(a).cmp(&mirror_rank(b)));
    entries
}

/// The English internal state code of one entry — what `clr_for` matches.
fn state_word(entry: &SystemMirrorEntry) -> &str {
    match entry.state.as_str() {
        "UP" => "UP",
        "TESTING" | "WAIT" => "TESTING",
        other => other,
    }
}

/// The localized state word in the compact row's own cut — lowercase,
/// exactly the report's own format (`pacman · up 120 ms ~ https://…`).
fn state_word_shown(
    entry: &SystemMirrorEntry,
    t: &sakura_netscope_core::i18n::Texts,
) -> String {
    match entry.state.as_str() {
        "UP" => t.status_up,
        "TESTING" => t.tui_testing,
        "WAIT" => t.tui_wait,
        other => other,
    }
    .to_lowercase()
}

/// The timing tail — the latency once the probe ran (the code joins a
/// failure); an untested row carries nothing (the bare `-- ms --` tail
/// retired with v0.9.91's first cut).
fn timing_tail(
    entry: &SystemMirrorEntry,
    t: &sakura_netscope_core::i18n::Texts,
) -> String {
    if entry.ms != "--" {
        let mut tail = format!(" {} {}", entry.ms, t.unit_ms);
        if entry.code != "--" && entry.state != "UP" {
            tail.push_str(&format!(" · {}", entry.code));
        }
        tail
    } else {
        String::new()
    }
}

/// v0.9.91 round two — ONE compact row per mirror, the report's own
/// format: `pacman · up 120 ms ~ https://geo.mirror.pkgbuild.com/…`
/// (the family rose-bold, the state word in its verdict colour, the
/// timing and the URL gray, the `~` join the GUI's own convention). A
/// width that cannot hold the whole line STACKS it — the family/state
/// head above, the URL two cells in beneath («وقتی جا کم بود لینک
/// میرور رو بیار زیر»).
fn entry_rows(
    entry: &SystemMirrorEntry,
    theme: &TuiTheme,
    t: &sakura_netscope_core::i18n::Texts,
    width: usize,
) -> Vec<Ln> {
    let family = entry
        .source
        .split(':')
        .next()
        .unwrap_or(entry.source.as_str())
        .to_string();
    let state = state_word_shown(entry, t);
    let timing = timing_tail(entry, t);
    let url = sakura_netscope_core::services::system_mirrors::display_url(&entry.url);
    let one_line = format!("{family} · {state}{timing} ~ {url}");
    if one_line.chars().count() <= width {
        let mut row = Ln::new();
        row.push(&family, theme.bold(theme.rose));
        row.push(" · ", Style::new().fg(theme.gray));
        row.push(&state, Style::new().fg(clr_for(state_word(entry), theme)));
        if !timing.is_empty() {
            row.push(&timing, Style::new().fg(theme.gray));
        }
        row.push(" ~ ", Style::new().fg(theme.gray));
        row.push(&url, Style::new().fg(theme.gray));
        row.fit(width, None);
        vec![row]
    } else {
        let mut head = Ln::new();
        head.push(&family, theme.bold(theme.rose));
        head.push(" · ", Style::new().fg(theme.gray));
        head.push(&state, Style::new().fg(clr_for(state_word(entry), theme)));
        if !timing.is_empty() {
            head.push(&timing, Style::new().fg(theme.gray));
        }
        head.fit(width, None);
        let mut url_row = Ln::new();
        url_row.push("  ", Style::new());
        url_row.push(&url, Style::new().fg(theme.gray));
        url_row.fit(width, None);
        vec![head, url_row]
    }
}

/// How many rows one entry takes at this width — the one-line compact
/// form or the two-row stack (the shared fit rule the window math and
/// the render both follow).
fn entry_height(
    entry: &SystemMirrorEntry,
    t: &sakura_netscope_core::i18n::Texts,
    width: usize,
) -> usize {
    let family = entry.source.split(':').next().unwrap_or(entry.source.as_str());
    let state = state_word_shown(entry, t);
    let timing = timing_tail(entry, t);
    let url = sakura_netscope_core::services::system_mirrors::display_url(&entry.url);
    if format!("{family} · {state}{timing} ~ {url}").chars().count() <= width {
        1
    } else {
        2
    }
}

/// v0.9.91 round two: the ranked Current-mirrors list — one compact
/// row per entry (the stacked pair on a narrow terminal), the window
/// scrolling inside the island. Returns the rows and how many ENTRIES
/// are visible (the scroll clamp's own vocabulary).
fn current_mirror_body(
    state: &AppState,
    theme: &TuiTheme,
    t: &sakura_netscope_core::i18n::Texts,
    inner: usize,
    body_h: usize,
) -> (Vec<Ln>, usize) {
    let rows: Vec<Ln>;
    let visible_entries: usize;
    match &state.mirror_state.scan {
        Some(scan) => {
            if scan.entries.is_empty() {
                let mut out: Vec<Ln> = Vec::new();
                if scan.scanned_at.is_some() {
                    let mut row =
                        Ln::styled(t.mirrors_none_found.to_string(), Style::new().fg(theme.gray));
                    row.fit(inner, None);
                    out.push(row);
                } else {
                    let mut row =
                        Ln::styled(t.not_scanned.to_string(), Style::new().fg(theme.gray));
                    row.fit(inner, None);
                    out.push(row);
                    let mut detail = Ln::text(t.not_scanned_detail);
                    detail.fit(inner, None);
                    out.push(detail);
                }
                return (out, 0);
            }
            let entries = ranked_entries(scan);
            let n = entries.len();
            let offset = state
                .mirror_state
                .offset
                .min(max_offset(&entries, t, inner, body_h));
            let mut out: Vec<Ln> = Vec::new();
            let mut used: usize = 0;
            let mut visible: usize = 0;
            for entry in entries.iter().skip(offset) {
                let entry_rows = entry_rows(entry, theme, t, inner);
                if visible > 0 && used + entry_rows.len() > body_h {
                    break;
                }
                used += entry_rows.len();
                visible += 1;
                out.extend(entry_rows);
            }
            visible_entries = visible.max(1).min(n);
            rows = out;
        }
        None => {
            let mut row = Ln::styled(t.tui_mirrors_none.to_string(), Style::new().fg(theme.gray));
            row.fit(inner, None);
            rows = vec![row];
            visible_entries = 0;
        }
    }
    (rows, visible_entries)
}

/// The LAST scroll position — the offset from which the remaining
/// entries exactly fill the island (a backward walk over the entries'
/// own heights; the whole list fitting keeps offset 0).
fn max_offset(
    entries: &[SystemMirrorEntry],
    t: &sakura_netscope_core::i18n::Texts,
    inner: usize,
    body_h: usize,
) -> usize {
    let mut used: usize = 0;
    let mut start = entries.len().saturating_sub(1);
    for (index, entry) in entries.iter().enumerate().rev() {
        let height = entry_height(entry, t, inner);
        if used > 0 && used + height > body_h {
            break;
        }
        used += height;
        start = index;
    }
    start
}

/// v0.9.91 round two: how many entries the island shows from the
/// current offset — the PageUp/PageDown jump's own window (the same
/// variable-height walk the render runs).
fn visible_entries_for(state: &AppState, cols: usize, rows: usize) -> usize {
    let Some(scan) = &state.mirror_state.scan else {
        return 0;
    };
    if scan.entries.is_empty() {
        return 0;
    }
    let t = texts(state.language());
    let entries = ranked_entries(scan);
    let inner = cols.saturating_sub(4);
    let body_h = current_body_height(state, cols, rows);
    let offset = state
        .mirror_state
        .offset
        .min(max_offset(&entries, &t, inner, body_h));
    let mut used: usize = 0;
    let mut visible: usize = 0;
    for entry in entries.iter().skip(offset) {
        let height = entry_height(entry, &t, inner);
        if visible > 0 && used + height > body_h {
            break;
        }
        used += height;
        visible += 1;
    }
    visible.max(1)
}

/// The current-mirrors island's BODY height at the current terminal —
/// everything the fixed page (the map row, the duo, the contextual row,
/// the island chrome) leaves to the list. v0.9.91 round two: the
/// scan-status island is gone, its rows belong to the list.
fn current_body_height(state: &AppState, cols: usize, rows: usize) -> usize {
    let t = texts(state.language());
    let nav = super::nav_row_count(cols, t);
    // v0.9.89: the screen's own shortcut island owns three rows now
    // (its chrome), not one.
    let footer_len = nav + super::FOOT_ISLAND_ROWS;
    let duo_h = duo_height(state, cols, rows);
    rows.saturating_sub(footer_len + duo_h + 2).max(2)
}

/// The Linux-mirror duo's height (joined side by side on wide terminals,
/// stacked with a blank row between on narrow ones). v0.9.90: the SAME
/// cap the render applies — the duo never eats the rows the
/// Current-mirrors island and the foot island own.
fn duo_height(state: &AppState, cols: usize, rows: usize) -> usize {
    let scan_on = |region: Region| match region {
        Region::Global => state.settings.scan_global_mirrors,
        Region::Inside => state.settings.scan_inside_mirrors,
    };
    let count = |region: Region| {
        state
            .providers
            .iter()
            .filter(|p| p.region == region && p.group == ProviderGroup::Mirrors && p.enabled(&state.settings))
            .count()
    };
    let island_h = |region: Region| {
        if !scan_on(region) {
            4
        } else if count(region) == 0 {
            4
        } else {
            2 + count(region)
        }
    };
    let cap = {
        let content =
            rows.saturating_sub(super::FOOT_ISLAND_ROWS + super::NAV_ISLAND_ROWS);
        content.saturating_sub(4).div_ceil(2).max(2)
    };
    if cols >= 98 {
        island_h(Region::Global)
            .max(island_h(Region::Inside))
            .min(cap)
    } else {
        island_h(Region::Global)
            .min(cap)
            .saturating_add(island_h(Region::Inside).min(cap))
    }
}

pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());

    if cols < 44 || rows < 12 {
        return vec![Ln::styled(
            t.tui_too_small
                .replacen("{}", "44", 1)
                .replacen("{}", "12", 1)
                .replacen("{}", &t.num(cols), 1)
                .replacen("{}", &t.num(rows), 1),
            Style::new().fg(theme.red),
        )];
    }

    // The shared provider-row pipeline needs the same Dashboard bundle
    // the dashboard screen paints with — the mirror islands read the
    // live scan snapshot through it.
    let dashboard = crate::dashboard::Dashboard {
        settings: &state.settings,
        providers: &state.providers,
        catalog: &state.target_catalog,
        snapshot: &state.snapshot,
        environment: &state.environment,
        theme: &state.theme,
        glyphs: &state.glyphs,
        texts: t,
        privacy: state.privacy,
        paused: state.paused,
        focus: 0,
        sel: [0, 0, 0, 0],
        scroll: [0, 0, 0, 0],
        cols,
        rows,
        interval: state.settings.interval_secs,
    };

    // v0.9.87→v0.9.90: the tabs island OPENS the frame at the top — the
    // screen's own shortcut island keeps the bottom rows.
    let nav = super::nav_shortcut_rows(cols, theme, g, t, super::Screen::Mirrors);

    // ── The page's FIXED structure ─────────────────────────────────────
    // v0.9.86: the scroll rework — the duo and the footer stay ANCHORED;
    // only the Current-mirrors LIST scrolls inside its own island (the old
    // page-window scroll dragged the boxes' borders through the frame and
    // broke the layout).

    // 1. The Linux-mirror duo. v0.9.90: the duo's islands carry a ROW
    //    CAP — a short terminal trims the mirror lists (the
    //    Current-mirrors island keeps its own floor and the page keeps
    //    both of its shortcut islands) instead of pushing content under
    //    them. The cap reserves the Current-mirrors island's own two
    //    closing rows. v0.9.91: the duo islands touch each other and the
    //    Current-mirrors island edge-to-edge (the dashboard's own
    //    spacing — the blank separator rows retired).
    let duo_cap = {
        let content = rows.saturating_sub(super::FOOT_ISLAND_ROWS + nav.len());
        content
            .saturating_sub(4)
            .div_ceil(2)
            .max(2)
    };
    let mut page: Vec<Ln> = nav;
    if cols >= 98 {
        let wl = (cols - 1) / 2;
        let wr = cols - 1 - wl;
        let global_box = crate::dashboard::mirror_island(&dashboard, Region::Global, wl, duo_cap);
        let inside_box = crate::dashboard::mirror_island(&dashboard, Region::Inside, wr, duo_cap);
        page.extend(crate::dashboard::join_rows(&global_box, &inside_box));
    } else {
        page.extend(crate::dashboard::mirror_island(
            &dashboard,
            Region::Global,
            cols,
            duo_cap,
        ));
        page.extend(crate::dashboard::mirror_island(
            &dashboard,
            Region::Inside,
            cols,
            duo_cap,
        ));
    }

    // 2. The Current-mirrors island — the OS identity rides the heading
    //    through the GUI's own `~` join (`Current mirrors ~ EndeavourOS
    //    (x86_64)` — v0.9.87), the distro's name in the theme's secondary
    //    colour; the entry LIST scrolls inside. v0.9.90: `page` already
    //    carries the tabs island — the body budget owes only the FOOT
    //    island's rows (the old formula counted the nav twice and pushed
    //    the list under the foot island).
    // v0.9.90: the floor is ONE body row — the duo cap above already
    // reserved this island's own room, so whatever truly remains is what
    // the list gets (the old `max(2)` floor pushed the island's bottom
    // edge under the foot island on mid-size terminals).
    let body_h = rows
        .saturating_sub(super::FOOT_ISLAND_ROWS + page.len() + 2)
        .max(1);
    let inner = cols.saturating_sub(4);
    let (body, visible) = current_mirror_body(state, theme, t, inner, body_h);
    let mut title = Ln::new();
    title.push(t.current_mirrors, theme.bold(theme.pink));
    if let Some(scan) = &state.mirror_state.scan {
        title.push(" ~", Style::new().fg(theme.gray));
        title.push(
            format!(" {} ({})", scan.identity.name, scan.identity.arch),
            theme.bold(theme.rose),
        );
    }
    if state.mirror_state.scanning {
        title.push(format!(" {} {}", g.dot, t.tui_testing_word), theme.bold(theme.cyan));
    }
    // The scroll indicator — the list's window over the whole page.
    if let Some(scan) = &state.mirror_state.scan {
        let n = scan.entries.len();
        if n > visible && visible > 0 {
            let offset = state.mirror_state.offset.min(
                n.saturating_sub(visible).min(n.saturating_sub(1)),
            );
            title.push(
                format!("  {}-{}/{}", offset + 1, offset + visible, n),
                Style::new().fg(theme.gray),
            );
        }
    }
    let mut current_island = vec![box_top(cols, &title, theme, g, theme.pink)];
    for row in &body {
        if current_island.len() >= body_h.saturating_add(1) {
            break;
        }
        current_island.push(box_row(cols, row, theme, g, theme.pink));
    }
    // v0.9.87: the island STRETCHES — the blank interior rows pad it to
    // its full budget, so the page owns every row it was given (the
    // frame never ends in a blank gap under the island).
    while current_island.len() < body_h.saturating_add(1) {
        current_island.push(box_row(cols, &Ln::new(), theme, g, theme.pink));
    }
    current_island.push(box_bottom(cols, g, theme.pink));
    page.extend(current_island);

    // 3. v0.9.91 round two: the SCAN STATUS island is GONE — the
    //    last-tested stamp and the scan note retired with it («متن های
    //    اشغال اضافه به درد نمیخوره»); the list owns every row the page
    //    has left.

    // v0.9.89: the screen's own shortcut ISLAND closes the frame (the
    // tabs map opened it at the top) — the same small centered island,
    // one line, themed chords, as every other screen.
    while page.len() < rows.saturating_sub(super::FOOT_ISLAND_ROWS) {
        page.push(Ln::new());
    }
    page.truncate(rows.saturating_sub(super::FOOT_ISLAND_ROWS));
    let foot = if state.mirror_state.scanning {
        t.tui_foot_mirrors_testing
    } else {
        t.tui_foot_mirrors
    };
    page.extend(super::foot_island(cols, theme, g, t, foot));
    page
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    match key {
        TuiKey::Esc | TuiKey::Char('t') | TuiKey::Char('T') => Outcome::Back,
        // v0.9.11: Space owns the test round — press to start (unpause),
        // press again to stop (pause). The partial results stay visible.
        TuiKey::Space => {
            if state.mirror_state.scanning {
                if let Some(abort) = state.mirror_state.abort.take() {
                    abort.abort();
                }
                state.mirror_state.scanning = false;
                let note = texts(state.language()).tui_testing_stopped.to_string();
                if let Some(scan) = &mut state.mirror_state.scan {
                    scan.note = note;
                }
            } else {
                state.mirror_state.scanning = true;
                // Keep the current entries as the live base: every mirror
                // flips to TESTING and the streaming updates repaint them
                // one by one, so the list ranks itself live.
                if let Some(scan) = &mut state.mirror_state.scan {
                    for entry in &mut scan.entries {
                        entry.state = "TESTING".into();
                        entry.code = "--".into();
                        entry.ms = "--".into();
                    }
                    scan.note.clear();
                }
                state.send(CoreMsg::RunMirrorScan);
            }
            Outcome::Redraw
        }
        // v0.9.86: the scroll rework — the arrows walk the Current-mirrors
        // LIST inside its island (the page's boxes stay anchored; the
        // scroll never drags a border through the frame again). PageUp/
        // PageDown jump a whole window.
        TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
            state.mirror_state.offset = state.mirror_state.offset.saturating_sub(1);
            clamp_offset(state);
            Outcome::Redraw
        }
        TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
            state.mirror_state.offset += 1;
            clamp_offset(state);
            Outcome::Redraw
        }
        TuiKey::PageUp => {
            let visible = visible_entries_for(state, state.cols, state.rows);
            state.mirror_state.offset = state.mirror_state.offset.saturating_sub(visible.max(1));
            clamp_offset(state);
            Outcome::Redraw
        }
        TuiKey::PageDown => {
            let visible = visible_entries_for(state, state.cols, state.rows);
            state.mirror_state.offset += visible.max(1);
            clamp_offset(state);
            Outcome::Redraw
        }
        _ => Outcome::Ignore,
    }
}

/// Clamp the list's window offset to the entries the island can show
/// (the shared math — the same variable-height budget the render
/// computes; the last scroll position fills the island exactly).
fn clamp_offset(state: &mut AppState) {
    let Some(scan) = &state.mirror_state.scan else {
        state.mirror_state.offset = 0;
        return;
    };
    if scan.entries.is_empty() {
        state.mirror_state.offset = 0;
        return;
    }
    let t = texts(state.language());
    let entries = ranked_entries(scan);
    let inner = state.cols.saturating_sub(4);
    let body_h = current_body_height(state, state.cols, state.rows);
    let max = max_offset(&entries, &t, inner, body_h);
    state.mirror_state.offset = state.mirror_state.offset.min(max);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(source: &str, state: &str, ms: &str, url: &str) -> SystemMirrorEntry {
        SystemMirrorEntry {
            source: source.into(),
            url: url.into(),
            state: state.into(),
            code: String::new(),
            ms: ms.into(),
        }
    }

    #[test]
    fn the_mirror_rank_puts_reachable_first_and_failures_last() {
        let up = entry("fast", "UP", "20", "");
        let wait = entry("later", "WAIT", "--", "");
        let down = entry("broken", "DOWN", "80", "");
        let mut list = vec![down.clone(), wait.clone(), up.clone()];
        list.sort_by(|a, b| mirror_rank(a).cmp(&mirror_rank(b)));
        assert_eq!(list[0].source, "fast");
        assert_eq!(list[1].source, "later");
        assert_eq!(list[2].source, "broken");
    }

    /// v0.9.91 round two: the compact row — the report's own format
    /// `pacman · up 120 ms ~ https://…` on ONE line when the width
    /// holds it, the URL stacked beneath the head when it cannot.
    #[test]
    fn the_compact_row_reads_family_state_timing_url() {
        let theme = crate::theme::TuiTheme::resolve("violet-purple", sakura_netscope_core::theme::Appearance::Light, crate::theme::ColorCap::TrueColor);
        let t = &sakura_netscope_core::i18n::EN;
        let mirror = entry(
            "pacman:mirrorlist",
            "UP",
            "120",
            "https://geo.mirror.pkgbuild.com/core/os/x86_64",
        );
        // Wide: the whole line, exactly the report's own shape.
        let rows = entry_rows(&mirror, &theme, t, 100);
        assert_eq!(rows.len(), 1);
        let plain = rows[0].plain();
        assert!(
            plain.contains("pacman · up 120 ms ~ https://geo.mirror.pkgbuild.com/core/os/x86_64"),
            "the compact row reads {plain:?}"
        );
        assert_eq!(entry_height(&mirror, t, 100), 1);
        // Narrow: the head above, the URL beneath (truncated to the
        // island's own width — the fit rule).
        let rows = entry_rows(&mirror, &theme, t, 30);
        assert_eq!(rows.len(), 2);
        assert!(rows[0].plain().starts_with("pacman · up 120 ms"));
        assert!(rows[1].plain().starts_with("  https://geo.mirror"));
        assert_eq!(entry_height(&mirror, t, 30), 2);
    }

    /// An untested row carries its state word alone — no `-- ms --`
    /// tail, no timing (the report's own cut from round one).
    #[test]
    fn the_untested_row_shows_the_state_word_alone() {
        let theme = crate::theme::TuiTheme::resolve("violet-purple", sakura_netscope_core::theme::Appearance::Light, crate::theme::ColorCap::TrueColor);
        let t = &sakura_netscope_core::i18n::EN;
        let mirror = entry("flatpak:user", "WAIT", "--", "https://dl.flathub.org/repo/");
        let rows = entry_rows(&mirror, &theme, t, 100);
        assert_eq!(rows.len(), 1);
        let plain = rows[0].plain();
        assert!(plain.starts_with("flatpak · wait ~ https://dl.flathub.org"), "{plain:?}");
        assert!(!plain.contains("--"), "no bare timing tail: {plain:?}");
    }
}
