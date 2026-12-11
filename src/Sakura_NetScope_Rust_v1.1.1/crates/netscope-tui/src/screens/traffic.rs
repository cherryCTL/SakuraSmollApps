//! Traffic Watch — the live connection inventory from the shared traffic
//! service, v0.9.92:
//!
//! * the TABLE island — the report's own COUNTS LINE as the island's
//!   HEADER (`{ALL · 50} ~ PROXY · 17 ~ TUN · 0 ~ BYPASS · 0 ~
//!   DIRECT · 32`, the ACTIVE filter braced and highlighted, ←/→ walking
//!   it; the plain `traffic` title word retired), the process column
//!   LEFT-aligned, every cell padded so the separators draw straight,
//!   and the rows in the GUI's own stable order (A→Z by process, then
//!   destination, then local);
//! * the `/` SEARCH PAGE — v0.9.92: the inline search island retired;
//!   `/` opens a find-like page (a live query island, a results island
//!   with a scroll window) over the same filtered view the table paints;
//!   Enter applies the picked row, Esc restores the query;
//! * the PRESET island — the GUI's own saved-prefix chips (persisted
//!   beside the settings through the shared AppPaths ledger). Enter
//!   applies one as the table's structured filter; the add/edit editor
//!   chain runs one field at a time (name → address → port → kind →
//!   icon). The PROVIDER island RETIRED with v0.9.91 round two — the
//!   providers live on the detail page's route side and in the GUI's
//!   own island;
//! * the DETAIL page — Enter on a selected row opens the full connection
//!   record on its OWN page, a two-column key-value layout in the
//!   dashboard's environment-island style (without the tree).
//!
//! Tab walks the keyboard ring (table ⇄ presets); Space pauses, `m`
//! measures, `r` refreshes, `p` masks.

use super::Outcome;
use crate::app::{AppState, CoreMsg};
use crate::glyphs::Glyphs;
use crate::line::{Ln, box_bottom, box_row, box_top, hline, kv};
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;
use sakura_netscope_core::model::{
    PREFIX_ICONS, PREFIX_KINDS, ProxySourceKind, RouteClass, TrafficConnection, TrafficPrefix,
};

/// v0.9.91: the keyboard focus ring — the table island or the preset
/// island. `Tab` walks the ring.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrafficFocus {
    #[default]
    Table,
    Presets,
}

/// v0.9.91: the add/edit-prefix editor chain — the GUI's own dialog
/// fields, one question at a time (name → address → port → kind → icon).
#[derive(Clone, Debug)]
pub struct PrefixEdit {
    /// The chip being edited (`None` = a brand-new prefix).
    pub index: Option<usize>,
    /// 0 name · 1 address · 2 port · 3 kind · 4 icon.
    pub stage: usize,
    pub name: String,
    pub address: String,
    pub port: String,
    /// An index into [`PREFIX_KINDS`].
    pub kind: usize,
    /// An index into [`PREFIX_ICONS`].
    pub icon: usize,
}

/// The editor's stages, in chain order.
pub const PREFIX_EDIT_STAGES: usize = 5;

#[derive(Clone, Debug)]
pub struct TrafficState {
    pub filter: usize,
    pub selected: usize,
    pub scroll: usize,
    pub paused: bool,
    /// v0.9.17→v0.9.92: the search query — the applied table filter. The
    /// dedicated search PAGE (opened with `/`) edits it live; Enter keeps
    /// it, Esc restores what the page opened with.
    pub query: String,
    /// v0.9.92: the `/` SEARCH PAGE owns the whole frame while open — a
    /// find-like page over the connection inventory (the inline search
    /// island and the corner field retired with it).
    pub search_page: bool,
    /// The search page's selected result.
    pub search_selected: usize,
    /// The search page's scroll window top.
    pub search_top: usize,
    /// The query to RESTORE when the search page is cancelled (Esc).
    pub search_return: String,
    /// v0.9.17: a usage measurement session is running — the table gains
    /// the USAGE column (the rows keep the stable alphabetical order, the
    /// GUI's own v0.9.29 rule).
    pub measuring: bool,
    /// v0.9.91: the DETAIL page — Enter on a selected row opens the full
    /// record on its own page; Esc/Enter returns to the table.
    pub detail: bool,
    /// v0.9.91: the focus ring — the table island or the preset island.
    pub focus: TrafficFocus,
    /// v0.9.91: the saved prefixes (the GUI's own preset island),
    /// persisted beside the settings (`traffic_prefixes.json`) and
    /// reloaded on every launch.
    pub prefixes: Vec<TrafficPrefix>,
    /// The preset island's selected chip.
    pub prefix_sel: usize,
    /// The APPLIED prefix — its structured matcher filters the table
    /// beside the route chips and the search bar; Esc clears it.
    pub prefix_applied: Option<usize>,
    /// The add/edit-prefix editor chain (None = closed).
    pub prefix_edit: Option<PrefixEdit>,
}

impl Default for TrafficState {
    fn default() -> Self {
        Self {
            filter: 0,
            selected: 0,
            scroll: 0,
            paused: false,
            query: String::new(),
            search_page: false,
            search_selected: 0,
            search_top: 0,
            search_return: String::new(),
            measuring: false,
            detail: false,
            focus: TrafficFocus::Table,
            prefixes: Vec::new(),
            prefix_sel: 0,
            prefix_applied: None,
            prefix_edit: None,
        }
    }
}

const FILTERS: [&str; 5] = ["ALL", "PROXY", "TUN", "BYPASS", "DIRECT"];

/// The table island's floor: top edge + header + rule + ONE data row +
/// bottom edge.
const TABLE_MIN: usize = 6;

fn route_class(connection: &TrafficConnection) -> &'static str {
    connection.route_class.label()
}

fn filter_matches(filter: usize, route: &str) -> bool {
    match filter {
        0 => true,
        // v0.9.23: the upstream class label was shortened.
        1 => route == "PROXY" || route == "UPSTREAM PROXY",
        2 => route == "TUN",
        3 => route == "BYPASS",
        4 => route == "DIRECT",
        _ => true,
    }
}

/// v0.9.17: the search bar's filter — a case-insensitive substring over
/// the process name, the destination address or the route text.
fn query_matches(connection: &TrafficConnection, needle: &str) -> bool {
    let needle = needle.to_lowercase();
    needle.is_empty()
        || connection.process.to_lowercase().contains(&needle)
        || connection.remote.to_lowercase().contains(&needle)
        || connection.route.to_lowercase().contains(&needle)
        // v0.9.26: the local target app also matches — searching the
        // provider's name finds the consumers connected to it.
        || connection
            .peer_app
            .as_ref()
            .is_some_and(|peer| peer.process.to_lowercase().contains(&needle))
        // v0.9.24: the onward path also matches — searching a relay or
        // exit name finds the rows riding it.
        || connection
            .via_hops
            .iter()
            .any(|hop| hop.to_lowercase().contains(&needle))
}

/// v0.9.91: ONE shared filtered view — the route filter, the APPLIED
/// prefix's structured matcher and the search query, then the GUI's own
/// stable order (A→Z by process name, then destination, then local —
/// v0.9.29's rule: the discovery order used to reshuffle every refresh).
/// The renderer, the keyboard navigation and the detail page all read
/// this one list.
fn filtered_connections(state: &AppState) -> Vec<&TrafficConnection> {
    let needle = state.traffic_state.query.trim().to_lowercase();
    let applied = state
        .traffic_state
        .prefix_applied
        .and_then(|index| state.traffic_state.prefixes.get(index));
    let mut filtered: Vec<&TrafficConnection> = state
        .traffic
        .connections
        .iter()
        .filter(|connection| filter_matches(state.traffic_state.filter, route_class(connection)))
        .filter(|connection| match applied {
            None => true,
            Some(prefix) => prefix.matches_connection(connection),
        })
        .filter(|connection| query_matches(connection, &needle))
        .collect();
    filtered.sort_by(|a, b| {
        a.process
            .to_lowercase()
            .cmp(&b.process.to_lowercase())
            .then_with(|| a.remote.to_lowercase().cmp(&b.remote.to_lowercase()))
            .then_with(|| a.local.to_lowercase().cmp(&b.local.to_lowercase()))
    });
    filtered
}

/// v0.9.17: the per-process category marker — the terminal's stand-in for
/// the GUI icon (the full localized word rides on the detail page).
fn category_glyph(state: &AppState, process: &str) -> &'static str {
    let ascii = state.glyphs.is_ascii;
    match state.proc_categories.get(process) {
        Some(category) if ascii => category.ascii_glyph(),
        Some(category) => category.glyph(),
        None if ascii => ".",
        None => "·",
    }
}

/// v0.9.91→v0.9.92: the page's fixed geometry — the same budget math the
/// render paints, so the keyboard's scroll window can never drift from the
/// screen (the mirrors page's own shared-math rule).
struct Geometry {
    /// Full-width islands (every island rides the terminal's own width).
    main_w: usize,
    /// The table island's total rows (chrome included).
    table_h: usize,
    /// The data rows the table island shows.
    rows_visible: usize,
    /// The preset island's total rows (chrome included).
    preset_h: usize,
}

fn page_geometry(state: &AppState, cols: usize, rows: usize) -> Geometry {
    let total = rows
        .saturating_sub(super::FOOT_ISLAND_ROWS + super::NAV_ISLAND_ROWS)
        .max(TABLE_MIN);
    // The preset island: chrome + its body rows (one chips row, the
    // editor's two rows, or the one-line empty note).
    let preset_body = match &state.traffic_state.prefix_edit {
        Some(_) => 2,
        None if state.traffic_state.prefixes.is_empty() => 1,
        None => 1,
    };
    let preset_h = preset_body + 2;
    // v0.9.92: the search island retired — the table owns everything
    // the preset island leaves (the `/` page took the search's place).
    let table_h = total.saturating_sub(preset_h).max(TABLE_MIN);
    let rows_visible = table_h.saturating_sub(4).max(1);
    Geometry {
        main_w: cols,
        table_h,
        rows_visible,
        preset_h,
    }
}

pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    // v0.9.91: the detail page owns the whole frame while open.
    if state.traffic_state.detail {
        return render_detail_page(state, cols, rows);
    }
    // v0.9.92: the `/` search page owns the whole frame while open —
    // a find-like page over the connection inventory.
    if state.traffic_state.search_page {
        return render_search_page(state, cols, rows);
    }
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());

    if cols < 58 || rows < 16 {
        return vec![Ln::styled(
            t.tui_too_small
                .replacen("{}", "58", 1)
                .replacen("{}", "16", 1)
                .replacen("{}", &t.num(cols), 1)
                .replacen("{}", &t.num(rows), 1),
            Style::new().fg(theme.red),
        )];
    }

    let geo = page_geometry(state, cols, rows);
    let main_w = geo.main_w;

    // ── Table island: the header row, the rule and the rows ──────────
    let measuring = state.traffic_state.measuring;
    let inner = main_w.saturating_sub(4).max(48);
    // v0.9.91: the column budget owns EXACTLY what the rows paint — the
    // mark + its space, plus ONE separator between every pair of cells
    // (the old flat 4-cell slack let the LAST column clip against the
    // box edge on wide tables).
    let columns_n: usize = if measuring { 6 } else { 5 };
    let avail = inner.saturating_sub(2 + columns_n.saturating_sub(1));
    let (pw, dw, rw, prw, sw, uw) = column_widths(avail, measuring);

    let mut body: Vec<Ln> = Vec::new();

    // v0.9.92: the COUNTS LINE rides the island's HEADER — the box
    // title itself, the report's own format (`{ALL · 50} ~ PROXY · 17 ~
    // TUN · 0 ~ BYPASS · 0 ~ DIRECT · 32`), the ACTIVE filter braced and
    // highlighted (the plain `traffic` word retired). ←/→ walk the
    // active filter through the same five segments. While parked the
    // lowercase pause word rides the end, and an applied `/` query
    // closes the title after it.
    let title = counts_title(state, t, theme, main_w.saturating_sub(5));

    // Header row. v0.9.91: the header carries the SAME mark + space
    // prefix the data rows lead with, so every separator sits in the
    // same column from the title down (the old two-cell drift read as a
    // broken grid). Measuring adds the USAGE column.
    let mut header = Ln::new();
    header.push("  ", Style::new());
    let mut columns: Vec<(String, usize)> = vec![
        (t.col_process.to_uppercase(), pw),
        (t.col_destination.to_uppercase(), dw),
        (t.col_route.to_uppercase(), rw),
        (t.tui_proto.to_uppercase(), prw),
        (t.col_state.to_uppercase(), sw),
    ];
    if measuring {
        columns.push((t.usage_col.to_uppercase(), uw));
    }
    for (text, width) in &columns {
        let mut cell = Ln::styled(text.as_str(), Style::new().fg(theme.cyan));
        cell.fit(*width, None);
        header.push_ln(&cell);
        header.push(g.v, Style::new().fg(theme.gray));
    }
    body.push(header);
    body.push(Ln::styled(
        hline(g, inner.saturating_sub(2)),
        Style::new().fg(theme.gray),
    ));

    // Filtered rows in the shared stable order.
    let filtered = filtered_connections(state);
    let total = filtered.len();
    let selected = state.traffic_state.selected.min(total.saturating_sub(1));
    let scroll = state.traffic_state.scroll.min(total.saturating_sub(1));
    for (index, connection) in filtered.iter().enumerate().skip(scroll).take(geo.rows_visible) {
        let hidden_word = t.host_hidden_privacy;
        let hidden = state.privacy;
        let process = if hidden {
            hidden_word.to_string()
        } else {
            format!(
                "{} {}",
                category_glyph(state, &connection.process),
                connection.process
            )
        };
        let destination = if hidden {
            hidden_word.to_string()
        } else if let Some(peer) = &connection.peer_app {
            // v0.9.26: the local app this socket is connected TO rides
            // next to the address — "127.0.0.1:2080 (vpn)".
            format!("{} ({})", connection.remote, peer.process)
        } else {
            connection.remote.clone()
        };
        let route = if hidden {
            hidden_word.to_string()
        } else {
            route_class(connection).to_string()
        };
        let state_text = if hidden {
            hidden_word.to_string()
        } else {
            connection.state.clone()
        };
        let usage_text = if hidden {
            hidden_word.to_string()
        } else {
            t.data_bytes(
                state
                    .usage
                    .session
                    .get(&connection.process)
                    .copied()
                    .unwrap_or(0),
            )
        };
        let mut cells: Vec<Ln> = Vec::new();
        // v0.9.91: the process cell LEFT-aligns (the old right-aligned
        // column sat against its separator like a mis-drawn grid) and
        // every cell PADS to its width, so the separators draw straight.
        let mut cell = Ln::text(format!("{process:<pw$}"));
        cell.fit(pw, None);
        cells.push(cell);
        let mut cell = Ln::text(destination);
        cell.fit(dw, None);
        cells.push(cell);
        let mut cell = Ln::text(route);
        cell.fit(rw, None);
        cells.push(cell);
        let mut cell = Ln::text(connection.protocol.clone());
        cell.fit(prw, None);
        cells.push(cell);
        let mut cell = Ln::text(state_text);
        cell.fit(sw, None);
        cells.push(cell);
        if measuring {
            let mut cell = Ln::text(usage_text);
            cell.fit(uw, None);
            cells.push(cell);
        }
        let mut line = Ln::new();
        if index == selected && state.traffic_state.focus == TrafficFocus::Table {
            line.push(g.mark, theme.selection_style(true));
        } else if index == selected {
            line.push(g.mark, theme.bold(theme.pink));
        } else {
            line.push(" ", Style::new());
        }
        line.push(" ", Style::new());
        let last = cells.len().saturating_sub(1);
        for (cell_index, cell) in cells.iter().enumerate() {
            line.push_ln(cell);
            if cell_index < last {
                line.push(g.v, Style::new().fg(theme.gray));
            }
        }
        body.push(line);
    }
    if total == 0 {
        body.push(Ln::styled(
            t.no_match_connections,
            Style::new().fg(theme.gray),
        ));
    }

    // ── Compose the frame ─────────────────────────────────────────────
    // v0.9.92: the COUNTS LINE titles the table island (the header —
    // the plain `traffic` word and the search island both retired); the
    // preset island keeps its place at the bottom, edge-to-edge with
    // the table exactly like the dashboard's islands.
    let preset_body = preset_island_rows(state, theme, g, t, inner);

    let mut out: Vec<Ln> = super::nav_shortcut_rows(cols, theme, g, t, super::Screen::TrafficWatch);
    let mut table_frame = vec![box_top(main_w, &title, theme, g, theme.pink)];
    for row in body {
        table_frame.push(box_row(main_w, &row, theme, g, theme.pink));
    }
    while table_frame.len() < geo.table_h.saturating_sub(1) {
        table_frame.push(box_row(main_w, &Ln::new(), theme, g, theme.pink));
    }
    table_frame.push(box_bottom(main_w, g, theme.pink));
    out.extend(table_frame);

    let preset_title = Ln::styled(t.prefix_island, theme.bold(theme.pink));
    let mut preset_frame = vec![box_top(main_w, &preset_title, theme, g, theme.cyan)];
    for row in &preset_body {
        preset_frame.push(box_row(main_w, row, theme, g, theme.cyan));
    }
    // The shared geometry owns the height — the body pads to its budget
    // so the frame can never drift from what page_geometry promised.
    while preset_frame.len() < geo.preset_h.saturating_sub(1) {
        preset_frame.push(box_row(main_w, &Ln::new(), theme, g, theme.cyan));
    }
    preset_frame.push(box_bottom(main_w, g, theme.cyan));
    out.extend(preset_frame);

    // v0.9.90: the sandwich clamp — the content closes between the two
    // shortcut islands; slack blank-fills above the foot island so the
    // frame fills exactly the terminal height.
    let foot_rows = rows.saturating_sub(super::FOOT_ISLAND_ROWS);
    while out.len() < foot_rows {
        out.push(Ln::new());
    }
    out.truncate(foot_rows);
    out.extend(super::foot_island(
        cols,
        theme,
        g,
        t,
        t.tui_foot_traffic,
    ));
    out
}

/// v0.9.92: the table island's HEADER — the counts line in the report's
/// own format (`{ALL · 50} ~ PROXY · 17 ~ TUN · 0 ~ BYPASS · 0 ~
/// DIRECT · 32`), painted per segment so the ACTIVE filter wears its
/// braces and the selection highlight (the nav map's own active-page
/// convention). While parked the lowercase pause word rides the end, and
/// an applied `/` query closes the title after it (pink — the table's
/// own reminder that a filter is on). The box title's own width budget
/// (`w - 5`) picks the join: the report's ` ~ ` when it fits, the tight
/// ` ~` twin on the narrowest terminals (the nav map's own abbreviation
/// ladder in miniature) — each pair always renders whole.
fn counts_title(
    state: &AppState,
    t: &sakura_netscope_core::i18n::Texts,
    theme: &TuiTheme,
    budget: usize,
) -> Ln {
    let pairs = t.traffic_counts_pairs(
        state.traffic.counts.total,
        state.traffic.counts.proxy,
        state.traffic.counts.tun,
        state.traffic.counts.bypass,
        state.traffic.counts.direct,
    );
    let paused_tail = if state.traffic_state.paused {
        Some(format!(" ~ {}", t.tui_paused.to_lowercase()))
    } else {
        None
    };
    let query = state.traffic_state.query.trim();
    let query_tail = if query.is_empty() {
        None
    } else {
        // The tail caps at 24 cells so a long query cannot eat the
        // counts themselves (the title's own clamp does the rest).
        Some(format!(" ~ / {}", query.chars().take(24).collect::<String>()))
    };
    let segments_width = |join: &str| -> usize {
        let mut width = 0usize;
        for (index, (word, count)) in pairs.iter().enumerate() {
            if index > 0 {
                width += join.chars().count();
            }
            width += word.chars().count() + count.chars().count() + 5;
        }
        width
            + paused_tail.as_ref().map_or(0, |tail| tail.chars().count())
            + query_tail.as_ref().map_or(0, |tail| tail.chars().count())
    };
    let join = if segments_width(" ~ ") + 2 > budget {
        " ~"
    } else {
        " ~ "
    };
    let mut title = Ln::new();
    for (index, (word, count)) in pairs.iter().enumerate() {
        if index > 0 {
            title.push(join, Style::new().fg(theme.gray));
        }
        let active = index == state.traffic_state.filter;
        let segment = if active {
            format!("{{{word} · {count}}}")
        } else {
            format!("{word} · {count}")
        };
        title.push(
            segment,
            if active {
                theme.selection_style(true)
            } else {
                Style::new().fg(theme.text)
            },
        );
    }
    if let Some(tail) = paused_tail {
        title.push(tail, Style::new().fg(theme.gray));
    }
    if let Some(tail) = query_tail {
        title.push(tail, theme.bold(theme.pink));
    }
    title
}

/// v0.9.92: the `/` SEARCH PAGE — a find-like page over the connection
/// inventory. One small island carries the live query field (the APPLIED
/// prefix chip rides its right side); the results island below owns the
/// rest of the frame, its rows one line each (process · destination ·
/// route · proto) with a scroll window that follows the selection.
/// Enter applies the picked row (the table keeps the query, the row
/// selects and scrolls into view); Esc restores the query the page
/// opened with.
fn render_search_page(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());

    if cols < 58 || rows < 16 {
        return vec![Ln::styled(
            t.tui_too_small
                .replacen("{}", "58", 1)
                .replacen("{}", "16", 1)
                .replacen("{}", &t.num(cols), 1)
                .replacen("{}", &t.num(rows), 1),
            Style::new().fg(theme.red),
        )];
    }

    let inner = cols.saturating_sub(4).max(48);
    let mut out = super::nav_shortcut_rows(cols, theme, g, t, super::Screen::TrafficWatch);

    // ── The query island: `/` with the live query and the cursor, the
    //    applied prefix chip on its right side. ─────────────────────────
    let cursor = if g.is_ascii { "_" } else { "▏" };
    let query = &state.traffic_state.query;
    let query_tail: String = query.chars().skip(query.chars().count().saturating_sub(36)).collect();
    let mut field = Ln::new();
    field.push("/", theme.bold(theme.pink));
    field.push(" ", Style::new());
    if query_tail.is_empty() {
        field.push(t.search_placeholder_active, Style::new().fg(theme.gray));
    } else {
        field.push(&query_tail, theme.bold(theme.text));
    }
    field.push(cursor, theme.bold(theme.pink));
    let used = 2 + query_tail.chars().count() + 1;
    if let Some(applied) = state
        .traffic_state
        .prefix_applied
        .and_then(|index| state.traffic_state.prefixes.get(index))
    {
        let segment = format!("{} {}", applied.icon, applied.name);
        let seg_w = segment.chars().count();
        if used + seg_w < inner {
            field.gap(inner - used - seg_w, None);
            field.push(segment, theme.bold(theme.rose));
        }
    }
    field.fit(inner, None);
    let search_title = Ln::styled(t.tui_search_hint, theme.bold(theme.pink));
    let mut query_frame = vec![box_top(cols, &search_title, theme, g, theme.rose)];
    query_frame.push(box_row(cols, &field, theme, g, theme.rose));
    query_frame.push(box_bottom(cols, g, theme.rose));
    out.extend(query_frame);

    // ── The results island: the same filtered view the table paints
    //    (route filter + applied prefix + the live query), one line per
    //    connection, the window following the selection. ───────────────
    let filtered = filtered_connections(state);
    let total = filtered.len();
    let selected = state.traffic_state.search_selected.min(total.saturating_sub(1));
    let results_h = rows
        .saturating_sub(super::NAV_ISLAND_ROWS + 3 + super::FOOT_ISLAND_ROWS)
        .max(4);
    let visible = results_h.saturating_sub(2).max(1);
    let top = if selected < state.traffic_state.search_top {
        selected
    } else if selected >= state.traffic_state.search_top + visible {
        selected + 1 - visible
    } else {
        state.traffic_state.search_top
    };

    let results_title = Ln::styled(
        format!("{} ~ {}", t.tui_traffic_matches, t.num(total)),
        theme.bold(theme.pink),
    );
    let mut results_frame = vec![box_top(cols, &results_title, theme, g, theme.pink)];
    if total == 0 {
        let row = Ln::styled(t.no_match_connections, Style::new().fg(theme.gray));
        results_frame.push(box_row(cols, &row, theme, g, theme.pink));
    } else {
        // The row grid: mark + process (18) + destination (the wide
        // middle) + route (12) + proto (5) — the find page's own
        // one-line convention over the table's own facts.
        let process_w = 18usize;
        let proto_w = 5usize;
        let route_w = 12usize;
        let dest_w = inner
            .saturating_sub(2 + process_w + route_w + proto_w + 6)
            .max(10);
        for (index, connection) in filtered.iter().enumerate().skip(top).take(visible) {
            let hidden = state.privacy;
            let process = if hidden {
                t.host_hidden_privacy.to_string()
            } else {
                format!(
                    "{} {}",
                    category_glyph(state, &connection.process),
                    connection.process
                )
            };
            let destination = if hidden {
                t.host_hidden_privacy.to_string()
            } else if let Some(peer) = &connection.peer_app {
                format!("{} ({})", connection.remote, peer.process)
            } else {
                connection.remote.clone()
            };
            let route = if hidden {
                t.host_hidden_privacy.to_string()
            } else {
                route_class(connection).to_string()
            };
            let mut row = Ln::new();
            if index == selected {
                row.push(g.mark, theme.selection_style(true));
            } else {
                row.push(" ", Style::new());
            }
            row.push(" ", Style::new());
            let mut cell = Ln::text(process);
            cell.fit(process_w, None);
            row.push_ln(&cell);
            row.push("  ", Style::new());
            let mut cell = Ln::text(destination);
            cell.fit(dest_w, None);
            row.push_ln(&cell);
            row.push("  ", Style::new());
            let mut cell = Ln::text(route);
            cell.fit(route_w, None);
            row.push_ln(&cell);
            row.push("  ", Style::new());
            let proto = if hidden {
                t.host_hidden_privacy.to_string()
            } else {
                connection.protocol.clone()
            };
            let mut cell = Ln::text(proto);
            cell.fit(proto_w, None);
            row.push_ln(&cell);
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
    while results_frame.len() < results_h.saturating_sub(1) {
        results_frame.push(box_row(cols, &Ln::new(), theme, g, theme.pink));
    }
    results_frame.push(box_bottom(cols, g, theme.pink));
    out.extend(results_frame);

    // v0.9.90: the sandwich clamp — the page closes between the two
    // shortcut islands; the results island owns everything above the
    // foot (the dashboard's own fill convention).
    let foot_rows = rows.saturating_sub(super::FOOT_ISLAND_ROWS);
    while out.len() < foot_rows {
        out.push(Ln::new());
    }
    out.truncate(foot_rows);
    out.extend(super::foot_island(
        cols,
        theme,
        g,
        t,
        t.tui_foot_traffic_search,
    ));
    out
}

/// v0.9.91: the preset island's body — the chips row (icon + name, the
/// selected chip highlighted while the island holds the keyboard, the
/// applied chip in the strong accent), the empty note, or the editor's
/// prompt + ladder rows.
fn preset_island_rows(
    state: &AppState,
    theme: &TuiTheme,
    g: &Glyphs,
    t: &sakura_netscope_core::i18n::Texts,
    inner: usize,
) -> Vec<Ln> {
    let mut out: Vec<Ln> = Vec::new();
    if let Some(edit) = &state.traffic_state.prefix_edit {
        // The editor: the stage's prompt with the live value (and the
        // cursor while typing), then the stage ladder with the current
        // stage highlighted.
        let labels = [
            t.prefix_field_name,
            t.prefix_field_address,
            t.prefix_field_port,
            t.prefix_field_type,
            t.prefix_field_icon,
        ];
        let mut prompt = Ln::new();
        prompt.push(
            format!("{}: ", labels[edit.stage.min(4)]),
            Style::new().fg(theme.cyan),
        );
        let editing_text = matches!(edit.stage, 0 | 1 | 2);
        if editing_text {
            let value = [edit.name.as_str(), edit.address.as_str(), edit.port.as_str()]
                [edit.stage.min(2)];
            let shown = if value.is_empty() { " ".to_string() } else { value.to_string() };
            prompt.push(&shown, theme.bold(theme.text));
            let cursor = if g.is_ascii { "_" } else { "▏" };
            prompt.push(cursor, theme.bold(theme.pink));
        } else {
            // The choice stages: the choices with the current one in the
            // strong accent (arrows cycle).
            let choices: &[&str] = if edit.stage == 3 {
                &PREFIX_KINDS
            } else {
                &PREFIX_ICONS
            };
            for (index, choice) in choices.iter().enumerate() {
                if index > 0 {
                    prompt.push("  ", Style::new());
                }
                if index == edit.kind && edit.stage == 3
                    || index == edit.icon && edit.stage == 4
                {
                    prompt.push(choice, theme.bold(theme.pink));
                } else {
                    prompt.push(choice, Style::new().fg(theme.gray));
                }
            }
        }
        prompt.fit(inner, None);
        out.push(prompt);
        // The stage ladder + the shared hint.
        let mut ladder = Ln::new();
        ladder.push("  ", Style::new());
        for (index, label) in labels.iter().enumerate() {
            if index > 0 {
                ladder.push(" → ", Style::new().fg(theme.gray));
            }
            if index == edit.stage {
                ladder.push(label, theme.bold(theme.pink));
            } else {
                ladder.push(label, Style::new().fg(theme.gray));
            }
        }
        ladder.push("  ·  ", Style::new().fg(theme.gray));
        ladder.push(t.tui_prefix_editor_hint, Style::new().fg(theme.gray));
        ladder.fit(inner, None);
        out.push(ladder);
        return out;
    }
    if state.traffic_state.prefixes.is_empty() {
        let mut note = Ln::styled(t.tui_prefix_none, Style::new().fg(theme.gray));
        note.fit(inner, None);
        out.push(note);
        return out;
    }
    // The chips center inside the island (the tab-shortcuts island's own
    // convention — the LEAD gap rides before the first chip, the closing
    // slack pads the tail) and never grow past it.
    let mut chips_width = 0usize;
    for (index, prefix) in state.traffic_state.prefixes.iter().enumerate() {
        if index > 0 {
            chips_width += 2;
        }
        chips_width += format!("{} {}", prefix.icon, prefix.name).chars().count();
    }
    let mut chips = Ln::new();
    if chips_width < inner {
        chips.gap((inner - chips_width) / 2, None);
    }
    for (index, prefix) in state.traffic_state.prefixes.iter().enumerate() {
        if index > 0 {
            chips.push("  ", Style::new());
        }
        let segment = format!("{} {}", prefix.icon, prefix.name);
        let is_selected = index == state.traffic_state.prefix_sel;
        let is_applied = state.traffic_state.prefix_applied == Some(index);
        if is_applied {
            chips.push(format!("[{segment}]"), theme.bold(theme.pink));
        } else if is_selected && state.traffic_state.focus == TrafficFocus::Presets {
            chips.push(segment, theme.selection_style(true));
        } else if is_selected {
            chips.push(segment, theme.bold(theme.rose));
        } else {
            chips.push(segment, Style::new().fg(theme.gray));
        }
    }
    chips.fit(inner, None);
    out.push(chips);
    out
}

/// v0.9.91: one detail-page row — the environment island's own kv style,
/// with a separating space for labels wider than the kv pad (the same
/// rule the old Info island carried: a long label never runs into its
/// value).
fn detail_kv(label: &str, value: &str, theme: &TuiTheme, g: &Glyphs) -> Ln {
    if label.chars().count() >= 10 {
        kv("info", &format!("{label} "), value, theme, g)
    } else {
        kv("info", label, value, theme, g)
    }
}

/// v0.9.91: the connection detail PAGE — Enter on a selected row opens
/// the full record here (the Info island is retired). A two-column
/// key-value layout in the dashboard's environment-island style, without
/// the tree: the socket's own facts on the left, the route and the
/// provider side on the right, the explanation closing the island.
fn render_detail_page(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());

    if cols < 58 || rows < 16 {
        return vec![Ln::styled(
            t.tui_too_small
                .replacen("{}", "58", 1)
                .replacen("{}", "16", 1)
                .replacen("{}", &t.num(cols), 1)
                .replacen("{}", &t.num(rows), 1),
            Style::new().fg(theme.red),
        )];
    }

    let nav = super::nav_shortcut_rows(cols, theme, g, t, super::Screen::TrafficWatch);
    let filtered = filtered_connections(state);
    let selected = state
        .traffic_state
        .selected
        .min(filtered.len().saturating_sub(1));
    let connection = filtered.get(selected);

    // The title: the process name with its category glyph (the GUI
    // dialog's own shape); privacy keeps only the plain word.
    let title = match connection {
        Some(connection) if !state.privacy => {
            let mut line = Ln::new();
            line.push(
                category_glyph(state, &connection.process),
                Style::new().fg(theme.cyan),
            );
            line.push(" ", Style::new());
            line.push(&connection.process, theme.bold(theme.pink));
            line.push(format!(" — {}", t.connection_details), Style::new());
            line
        }
        _ => Ln::styled(t.connection_details, theme.bold(theme.pink)),
    };

    let hidden = state.privacy;
    let hidden_value = || t.value_hidden_privacy.to_string();

    // The two columns' kv rows (the environment island's own row style).
    let usage_value = |map: &std::collections::HashMap<String, u64>, process: &str| {
        map.get(process)
            .map(|bytes| t.data_bytes(*bytes))
            .unwrap_or_else(|| t.usage_none.to_string())
    };
    let mut left: Vec<Ln> = Vec::new();
    let mut right: Vec<Ln> = Vec::new();
    match connection {
        Some(connection) => {
            let category_value = match state.proc_categories.get(&connection.process) {
                Some(category) => t.category_label(*category).to_string(),
                None => t.value_unknown.to_string(),
            };
            let dest_label = if connection.route_class == RouteClass::Proxy {
                t.proxy_address
            } else {
                t.destination
            };
            for (label, value) in [
                (t.process, if hidden { hidden_value() } else { connection.process.clone() }),
                (t.pid, if hidden { hidden_value() } else { t.map_value(connection.pid.as_str()) }),
                (t.tui_proto, connection.protocol.clone()),
                (
                    t.connection_status,
                    t.connection_state(&connection.state),
                ),
                (t.local, if hidden { hidden_value() } else { connection.local.clone() }),
                (
                    dest_label,
                    if hidden { hidden_value() } else { connection.remote.clone() },
                ),
            ] {
                left.push(detail_kv(label, &value, theme, g));
            }
            for (label, value) in [
                (
                    t.route,
                    if hidden {
                        hidden_value()
                    } else {
                        t.route_label(route_class(connection)).to_string()
                    },
                ),
                (
                    t.interface,
                    if hidden { hidden_value() } else { connection.interface.clone() },
                ),
                (t.cat_label, if hidden { hidden_value() } else { category_value }),
                (
                    t.usage_total,
                    if hidden { hidden_value() } else { usage_value(&state.usage.lifetime, &connection.process) },
                ),
                (
                    t.usage_last_checked,
                    if hidden { hidden_value() } else { usage_value(&state.usage.last, &connection.process) },
                ),
            ] {
                right.push(detail_kv(label, &value, theme, g));
            }
            if !connection.via_hops.is_empty() && !hidden {
                right.push(detail_kv(t.path, &connection.via_hops.join(" · "), theme, g));
            }
            // The provider side of a proxied connection.
            if !hidden {
                if let Some(kind) = &connection.proxy_kind {
                    right.push(detail_kv(t.connection_type, kind, theme, g));
                }
                if let Some(owner) = &connection.proxy_owner {
                    right.push(detail_kv(t.connected_through, owner, theme, g));
                }
                let source_word = match connection.proxy_source {
                    ProxySourceKind::App => t.proxy_from_app,
                    ProxySourceKind::Manual => t.proxy_from_manual,
                    ProxySourceKind::Unknown => t.value_unknown,
                };
                if connection.route_class == RouteClass::Proxy {
                    right.push(detail_kv(t.proxy_source, source_word, theme, g));
                }
                if !connection.proxy_clients.is_empty() {
                    right.push(detail_kv(t.proxy_users, &connection.proxy_clients.join(", "), theme, g));
                }
            }
        }
        None => {
            left.push(Ln::styled(t.tui_select_row_hint, Style::new().fg(theme.gray)));
            left.push(Ln::styled(t.tui_selected_hint, Style::new().fg(theme.gray)));
        }
    }

    // Compose the body: two columns beside each other on wide terminals
    // (a 3-cell gap, the environment island's own rhythm), stacked below
    // 76 columns.
    let inner = cols.saturating_sub(4).max(48);
    let mut body: Vec<Ln> = Vec::new();
    let hdr_l = Ln::styled(t.tui_connection, theme.bold(theme.pink));
    let hdr_r = Ln::styled(t.route.to_uppercase(), theme.bold(theme.pink));
    if cols >= 76 {
        let gap = 3usize;
        let lw = (inner.saturating_sub(gap)) / 2;
        let rw = inner.saturating_sub(gap) - lw;
        let mut compose = |l: Option<&Ln>, r: Option<&Ln>| {
            let mut row = Ln::new();
            if let Some(l) = l {
                let mut l = l.clone();
                l.fit(lw, None);
                row.push_ln(&l);
            } else {
                row.gap(lw, None);
            }
            row.gap(gap, None);
            if let Some(r) = r {
                let mut r = r.clone();
                r.fit(rw, None);
                row.push_ln(&r);
            }
            body.push(row);
        };
        compose(Some(&hdr_l), Some(&hdr_r));
        for index in 0..left.len().max(right.len()) {
            compose(left.get(index), right.get(index));
        }
    } else {
        body.push(hdr_l);
        body.extend(left.iter().cloned());
        body.push(hdr_r);
        body.extend(right.iter().cloned());
    }
    // The explanation closes the island (gray, the island's own style) —
    // the route's plain-words note, then the fake-IP mechanism note when
    // the tunnel's DNS handed the app this synthetic address.
    if let Some(connection) = connection {
        body.push(Ln::new());
        let mut note = Ln::styled(
            t.route_explanation(connection.route_class),
            Style::new().fg(theme.gray),
        );
        note.fit(inner, None);
        body.push(note);
        if connection.fake_ip {
            let mut note =
                Ln::styled(t.fake_ip_destination, Style::new().fg(theme.gray));
            note.fit(inner, None);
            body.push(note);
        }
    }

    let nav_len = nav.len();
    let mut out: Vec<Ln> = nav;
    let mut frame = vec![box_top(cols, &title, theme, g, theme.pink)];
    for row in &body {
        frame.push(box_row(cols, row, theme, g, theme.pink));
    }
    // Stretch INSIDE the island — the body blank-fills to the page's own
    // budget so the closing edge stays last.
    let foot_rows = rows.saturating_sub(super::FOOT_ISLAND_ROWS);
    while frame.len() < foot_rows.saturating_sub(nav_len) {
        frame.push(box_row(cols, &Ln::new(), theme, g, theme.pink));
    }
    frame.push(box_bottom(cols, g, theme.pink));
    out.extend(frame);
    out.truncate(foot_rows);
    out.extend(super::foot_island(cols, theme, g, t, t.tui_foot_traffic_detail));
    out
}

/// Column budgets. v0.9.17: while measuring, a USAGE column claims up to
/// 13 cells (the widest localized volume, «۹۹۹٫۹ مگابایت»); the
/// destination and process budgets fund it before anything shrinks below
/// its floor.
fn column_widths(avail: usize, measuring: bool) -> (usize, usize, usize, usize, usize, usize) {
    let mut uw = if measuring { 13usize } else { 0 };
    let (mut pw, mut dw, mut rw, mut prw, mut sw) = (16usize, 25usize, 12usize, 5usize, 6usize);
    if avail >= 52 {
        // Fund the usage column from the roomier columns first.
        let mut over = (pw + dw + rw + prw + sw + uw).saturating_sub(avail);
        let cut = dw.saturating_sub(12).min(over);
        dw -= cut;
        over -= cut;
        let cut = pw.saturating_sub(12).min(over);
        pw -= cut;
        over -= cut;
        let cut = rw.saturating_sub(10).min(over);
        rw -= cut;
        over -= cut;
        let cut = sw.saturating_sub(4).min(over);
        sw -= cut;
        over -= cut;
        let cut = uw.saturating_sub(9).min(over);
        uw -= cut;
        let mut extra = avail.saturating_sub(pw + dw + rw + prw + sw + uw);
        let add = (45usize.saturating_sub(dw)).min(extra);
        dw += add;
        extra -= add;
        let add = (24usize.saturating_sub(pw)).min(extra);
        pw += add;
        extra -= add;
        let add = (20usize.saturating_sub(rw)).min(extra);
        rw += add;
        extra -= add;
        let add = (10usize.saturating_sub(sw)).min(extra);
        sw += add;
        extra -= add;
        prw += extra;
    } else {
        uw = uw.min(10);
        pw = 10;
        rw = 8;
        prw = 3;
        sw = 4;
        dw = avail.saturating_sub(pw + rw + prw + sw + uw).max(3);
    }
    (
        pw.max(8),
        dw.max(3),
        rw.max(7),
        prw.max(3),
        sw.max(3),
        if measuring { uw.max(9) } else { 0 },
    )
}

/// The filtered row count the keyboard navigation uses — the same route
/// filter, applied prefix and search query the renderer applies.
fn visible_count(state: &AppState) -> usize {
    filtered_connections(state).len()
}

/// v0.9.92: the shared filtered view, exported for the Find page's
/// Process target — the GUI's SelectRow selects the first VISIBLE row of
/// the process, so the TUI rides the same filtered list.
pub fn visible_connections(state: &AppState) -> Vec<&TrafficConnection> {
    filtered_connections(state)
}

/// v0.9.92: the table's visible-row window, exported for the Find page's
/// scroll math (the same shared-geometry rule the keyboard uses).
pub fn table_rows_visible(state: &AppState, cols: usize, rows: usize) -> usize {
    page_geometry(state, cols, rows).rows_visible
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    if state.traffic_state.prefix_edit.is_some() {
        handle_prefix_edit_key(state, key)
    } else if state.traffic_state.search_page {
        // v0.9.92: the `/` search page owns the keyboard while open —
        // typed characters edit the live query, Enter applies the picked
        // row (the table keeps the query), Esc cancels back to the query
        // the page opened with.
        handle_search_page_key(state, key)
    } else if state.traffic_state.detail {
        // v0.9.91: the detail page owns the keyboard while open — any
        // back chord returns to the table.
        match key {
            TuiKey::Esc | TuiKey::Enter | TuiKey::Char('v') | TuiKey::Char('V') => {
                state.traffic_state.detail = false;
                Outcome::Redraw
            }
            _ => Outcome::Ignore,
        }
    } else {
        match state.traffic_state.focus {
            TrafficFocus::Table => handle_table_key(state, key),
            TrafficFocus::Presets => handle_presets_key(state, key),
        }
    }
}

/// Keep the selection inside the visible window (the shared geometry —
/// the same rows the renderer paints).
fn scroll_follow(state: &mut AppState, rows_visible: usize) {
    let total = visible_count(state);
    let selected = state.traffic_state.selected.min(total.saturating_sub(1));
    if selected < state.traffic_state.scroll {
        state.traffic_state.scroll = selected;
    }
    if rows_visible > 0 && selected >= state.traffic_state.scroll + rows_visible {
        state.traffic_state.scroll = selected + 1 - rows_visible;
    }
    let max_scroll = total.saturating_sub(1);
    state.traffic_state.scroll = state.traffic_state.scroll.min(max_scroll);
}

fn handle_table_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    let total = visible_count(state);
    let geo = page_geometry(state, state.cols, state.rows);
    let window = geo.rows_visible;
    match key {
        // An applied prefix clears FIRST (one level at a time); the bare
        // Esc leaves the screen.
        TuiKey::Esc | TuiKey::Char('v') | TuiKey::Char('V') => {
            if state.traffic_state.prefix_applied.take().is_some() {
                state.traffic_state.selected = 0;
                state.traffic_state.scroll = 0;
                Outcome::Redraw
            } else {
                state.traffic_active = false;
                Outcome::Back
            }
        }
        TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
            state.traffic_state.selected = state.traffic_state.selected.saturating_sub(1);
            scroll_follow(state, window);
            Outcome::Redraw
        }
        TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
            if state.traffic_state.selected + 1 < total {
                state.traffic_state.selected += 1;
            }
            scroll_follow(state, window);
            Outcome::Redraw
        }
        TuiKey::PageUp => {
            state.traffic_state.selected = state.traffic_state.selected.saturating_sub(window.max(1));
            scroll_follow(state, window);
            Outcome::Redraw
        }
        TuiKey::PageDown => {
            state.traffic_state.selected =
                (state.traffic_state.selected + window.max(1)).min(total.saturating_sub(1));
            scroll_follow(state, window);
            Outcome::Redraw
        }
        TuiKey::Home => {
            state.traffic_state.selected = 0;
            scroll_follow(state, window);
            Outcome::Redraw
        }
        TuiKey::End => {
            state.traffic_state.selected = total.saturating_sub(1);
            scroll_follow(state, window);
            Outcome::Redraw
        }
        // v0.9.91: Tab walks the focus ring — the preset island next.
        TuiKey::Tab => {
            state.traffic_state.focus = TrafficFocus::Presets;
            Outcome::Redraw
        }
        TuiKey::Left => {
            state.traffic_state.filter = (state.traffic_state.filter + FILTERS.len() - 1) % FILTERS.len();
            state.traffic_state.selected = 0;
            state.traffic_state.scroll = 0;
            Outcome::Redraw
        }
        TuiKey::Right => {
            state.traffic_state.filter = (state.traffic_state.filter + 1) % FILTERS.len();
            state.traffic_state.selected = 0;
            state.traffic_state.scroll = 0;
            Outcome::Redraw
        }
        // v0.9.91: Enter opens the selected connection's own detail page.
        TuiKey::Enter => {
            if total > 0 {
                state.traffic_state.detail = true;
                Outcome::Redraw
            } else {
                Outcome::Ignore
            }
        }
        TuiKey::Char('r') | TuiKey::Char('R') => {
            state.send(CoreMsg::RefreshTraffic);
            Outcome::Redraw
        }
        // v0.9.17: start/stop the usage measurement session — the TUI face
        // of the GUI's Measure button.
        TuiKey::Char('m') | TuiKey::Char('M') => {
            state.send(CoreMsg::ToggleUsageMeasure);
            Outcome::Redraw
        }
        // v0.9.92: `/` opens the SEARCH PAGE — a find-like page over the
        // connection inventory (the inline search island retired).
        TuiKey::Char('/') => {
            state.traffic_state.search_return = state.traffic_state.query.clone();
            state.traffic_state.search_page = true;
            state.traffic_state.search_selected = 0;
            state.traffic_state.search_top = 0;
            Outcome::Redraw
        }
        TuiKey::Space => {
            state.traffic_state.paused = !state.traffic_state.paused;
            Outcome::Redraw
        }
        TuiKey::Char('p') | TuiKey::Char('P') => {
            state.privacy = !state.privacy;
            Outcome::Redraw
        }
        _ => Outcome::Ignore,
    }
}

/// The search page's visible-row window — the same math the render
/// paints (nav island + the query island's three rows + the foot island),
/// so the keyboard's scroll can never drift from the screen.
fn search_page_visible(rows: usize) -> usize {
    rows.saturating_sub(super::NAV_ISLAND_ROWS + 3 + super::FOOT_ISLAND_ROWS)
        .max(4)
        .saturating_sub(2)
        .max(1)
}

/// v0.9.92: the `/` search page's keyboard — the query owns every
/// printable key (live filtering), ↑/↓/PageUp/PageDown/Home/End walk the
/// results, Enter applies the picked row back on the table (the query
/// stays applied, the row selects and scrolls into view), Esc restores
/// the query the page opened with.
fn handle_search_page_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    let total = visible_count(state);
    let visible = search_page_visible(state.rows);
    let follow = |state: &mut AppState| {
        let selected = state.traffic_state.search_selected.min(total.saturating_sub(1));
        if selected < state.traffic_state.search_top {
            state.traffic_state.search_top = selected;
        }
        if selected >= state.traffic_state.search_top + visible {
            state.traffic_state.search_top = selected + 1 - visible;
        }
    };
    match key {
        TuiKey::Esc => {
            state.traffic_state.query = state.traffic_state.search_return.clone();
            state.traffic_state.search_page = false;
            state.traffic_state.selected = 0;
            state.traffic_state.scroll = 0;
            Outcome::Redraw
        }
        TuiKey::Backspace => {
            state.traffic_state.query.pop();
            state.traffic_state.search_selected = 0;
            state.traffic_state.search_top = 0;
            Outcome::Redraw
        }
        TuiKey::Char(ch) => {
            state.traffic_state.query.push(*ch);
            state.traffic_state.search_selected = 0;
            state.traffic_state.search_top = 0;
            Outcome::Redraw
        }
        TuiKey::Up => {
            state.traffic_state.search_selected = state.traffic_state.search_selected.saturating_sub(1);
            follow(state);
            Outcome::Redraw
        }
        TuiKey::Down => {
            if state.traffic_state.search_selected + 1 < total.max(1) {
                state.traffic_state.search_selected += 1;
            }
            follow(state);
            Outcome::Redraw
        }
        TuiKey::PageUp => {
            state.traffic_state.search_selected =
                state.traffic_state.search_selected.saturating_sub(visible.max(1));
            follow(state);
            Outcome::Redraw
        }
        TuiKey::PageDown => {
            state.traffic_state.search_selected = (state.traffic_state.search_selected
                + visible.max(1))
                .min(total.saturating_sub(1));
            follow(state);
            Outcome::Redraw
        }
        TuiKey::Home => {
            state.traffic_state.search_selected = 0;
            state.traffic_state.search_top = 0;
            Outcome::Redraw
        }
        TuiKey::End => {
            state.traffic_state.search_selected = total.saturating_sub(1);
            follow(state);
            Outcome::Redraw
        }
        TuiKey::Enter => {
            // Apply the picked row: the query stays applied on the table,
            // the row selects and the table's own window scrolls to it.
            if total > 0 {
                let picked = state.traffic_state.search_selected.min(total - 1);
                state.traffic_state.search_page = false;
                state.traffic_state.selected = picked;
                let geo = page_geometry(state, state.cols, state.rows);
                scroll_follow(state, geo.rows_visible);
                Outcome::Redraw
            } else {
                Outcome::Ignore
            }
        }
        _ => Outcome::Ignore,
    }
}

fn handle_presets_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    let count = state.traffic_state.prefixes.len();
    match key {
        TuiKey::Tab => {
            state.traffic_state.focus = TrafficFocus::Table;
            Outcome::Redraw
        }
        TuiKey::Esc => {
            if state.traffic_state.prefix_applied.take().is_some() {
                state.traffic_state.selected = 0;
                state.traffic_state.scroll = 0;
                Outcome::Redraw
            } else {
                state.traffic_state.focus = TrafficFocus::Table;
                Outcome::Redraw
            }
        }
        TuiKey::Left | TuiKey::Char('h') | TuiKey::Char('H') => {
            if count > 0 {
                state.traffic_state.prefix_sel = state.traffic_state.prefix_sel.saturating_sub(1);
            }
            Outcome::Redraw
        }
        TuiKey::Right | TuiKey::Char('l') | TuiKey::Char('L') => {
            if count > 0 {
                state.traffic_state.prefix_sel =
                    (state.traffic_state.prefix_sel + 1).min(count - 1);
            }
            Outcome::Redraw
        }
        // Enter applies the selected chip (Enter again lifts it off).
        TuiKey::Enter => {
            if count > 0 {
                let index = state.traffic_state.prefix_sel.min(count - 1);
                state.traffic_state.prefix_applied =
                    if state.traffic_state.prefix_applied == Some(index) {
                        None
                    } else {
                        Some(index)
                    };
                state.traffic_state.selected = 0;
                state.traffic_state.scroll = 0;
                Outcome::Redraw
            } else {
                Outcome::Ignore
            }
        }
        TuiKey::Char('a') | TuiKey::Char('A') => {
            state.traffic_state.prefix_edit = Some(PrefixEdit {
                index: None,
                stage: 0,
                name: String::new(),
                address: String::new(),
                port: String::new(),
                kind: 0,
                icon: 0,
            });
            Outcome::Redraw
        }
        TuiKey::Char('e') | TuiKey::Char('E') => {
            if let Some(prefix) = state.traffic_state.prefixes.get(state.traffic_state.prefix_sel) {
                let edit = PrefixEdit {
                    index: Some(state.traffic_state.prefix_sel),
                    stage: 0,
                    name: prefix.name.clone(),
                    address: prefix.address.clone(),
                    port: prefix.port.clone(),
                    kind: PREFIX_KINDS
                        .iter()
                        .position(|kind| *kind == prefix.kind)
                        .unwrap_or(0),
                    icon: PREFIX_ICONS
                        .iter()
                        .position(|icon| *icon == prefix.icon)
                        .unwrap_or(0),
                };
                state.traffic_state.prefix_edit = Some(edit);
                Outcome::Redraw
            } else {
                Outcome::Ignore
            }
        }
        TuiKey::Char('x') | TuiKey::Char('X') => {
            if count == 0 {
                return Outcome::Ignore;
            }
            let index = state.traffic_state.prefix_sel.min(count - 1);
            state.traffic_state.prefixes.remove(index);
            // Fix the dependent indices: the applied chip lifts off if it
            // WAS the deleted one, and shifts down above it.
            let applied = state.traffic_state.prefix_applied;
            state.traffic_state.prefix_applied = match applied {
                Some(applied) if applied == index => None,
                Some(applied) if applied > index => Some(applied - 1),
                other => other,
            };
            let count = state.traffic_state.prefixes.len();
            state.traffic_state.prefix_sel = state.traffic_state.prefix_sel.min(count.saturating_sub(1));
            persist_prefixes(state);
            Outcome::Redraw
        }
        _ => Outcome::Ignore,
    }
}

fn handle_prefix_edit_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    if state.traffic_state.prefix_edit.is_none() {
        return Outcome::Ignore;
    }
    match key {
        TuiKey::Esc => {
            state.traffic_state.prefix_edit = None;
            Outcome::Redraw
        }
        TuiKey::Enter => {
            let Some(edit) = state.traffic_state.prefix_edit.clone() else {
                return Outcome::Redraw;
            };
            if edit.stage + 1 < PREFIX_EDIT_STAGES {
                if let Some(current) = state.traffic_state.prefix_edit.as_mut() {
                    current.stage += 1;
                }
                return Outcome::Redraw;
            }
            // The last stage: commit.
            let edit = state.traffic_state.prefix_edit.take().unwrap_or(edit);
            let mut prefix = TrafficPrefix {
                name: edit.name.clone(),
                address: edit.address.clone(),
                port: edit.port.clone(),
                kind: PREFIX_KINDS[edit.kind.min(PREFIX_KINDS.len() - 1)].to_string(),
                icon: PREFIX_ICONS[edit.icon.min(PREFIX_ICONS.len() - 1)].to_string(),
            };
            prefix.normalise();
            let index = edit.index;
            match index {
                Some(index) => {
                    if let Some(slot) = state.traffic_state.prefixes.get_mut(index) {
                        *slot = prefix;
                    }
                }
                None => {
                    state.traffic_state.prefixes.push(prefix);
                    state.traffic_state.prefix_sel =
                        state.traffic_state.prefixes.len().saturating_sub(1);
                }
            }
            persist_prefixes(state);
            Outcome::Redraw
        }
        TuiKey::Backspace => {
            if let Some(edit) = state.traffic_state.prefix_edit.as_mut() {
                match edit.stage {
                    0 => edit.name.pop(),
                    1 => edit.address.pop(),
                    2 => edit.port.pop(),
                    _ => None,
                };
            }
            Outcome::Redraw
        }
        TuiKey::Left => {
            if let Some(edit) = state.traffic_state.prefix_edit.as_mut() {
                match edit.stage {
                    3 => edit.kind = (edit.kind + PREFIX_KINDS.len() - 1) % PREFIX_KINDS.len(),
                    4 => edit.icon = (edit.icon + PREFIX_ICONS.len() - 1) % PREFIX_ICONS.len(),
                    _ => {}
                }
            }
            Outcome::Redraw
        }
        TuiKey::Right => {
            if let Some(edit) = state.traffic_state.prefix_edit.as_mut() {
                match edit.stage {
                    3 => edit.kind = (edit.kind + 1) % PREFIX_KINDS.len(),
                    4 => edit.icon = (edit.icon + 1) % PREFIX_ICONS.len(),
                    _ => {}
                }
            }
            Outcome::Redraw
        }
        TuiKey::Char(ch) => {
            if let Some(edit) = state.traffic_state.prefix_edit.as_mut() {
                match edit.stage {
                    0 => edit.name.push(*ch),
                    1 => edit.address.push(*ch),
                    2 => edit.port.push(*ch),
                    _ => {}
                }
            }
            Outcome::Redraw
        }
        _ => Outcome::Ignore,
    }
}

/// The prefixes persist beside the settings through the shared AppPaths
/// ledger (the GUI's own file), so both frontends read the same list.
fn persist_prefixes(state: &AppState) {
    let paths = sakura_netscope_core::persistence::AppPaths::discover();
    let _ = paths.save_traffic_prefixes(&state.traffic_state.prefixes);
}

#[cfg(test)]
mod tests {
    use super::*;
    use sakura_netscope_core::model::RouteClass;

    fn connection(process: &str, remote: &str, class: RouteClass) -> TrafficConnection {
        TrafficConnection {
            process: process.to_string(),
            pid: "1".to_string(),
            local: "10.0.0.2:5000".to_string(),
            remote: remote.to_string(),
            protocol: "TCP".to_string(),
            state: "ESTAB".to_string(),
            peer_app: None,
            route_class: class,
            route: "DIRECT (wlan0)".to_string(),
            interface: "wlan0".to_string(),
            proxy_owner: None,
            proxy_clients: Vec::new(),
            via_hops: Vec::new(),
            proxy_kind: None,
            proxy_source: Default::default(),
            fake_ip: false,
        }
    }

    fn state_with(connections: Vec<TrafficConnection>) -> AppState {
        let (mut state, _receiver) = crate::app::AppState::for_renderer_tests(
            sakura_netscope_core::model::Settings::default(),
            Vec::new(),
            crate::theme::ColorCap::TrueColor,
            false,
        );
        state.traffic.connections = connections;
        state
    }

    #[test]
    fn search_matches_process_destination_and_route() {
        let row = connection("firefox", "1.1.1.1:443", RouteClass::Direct);
        assert!(query_matches(&row, ""));
        assert!(query_matches(&row, "FIRE"));
        assert!(query_matches(&row, "firefox"));
        assert!(query_matches(&row, "1.1.1.1"));
        assert!(query_matches(&row, "wlan0"));
        assert!(!query_matches(&row, "chrome"));
        assert!(!query_matches(&row, "  "));
    }

    #[test]
    fn column_budgets_fund_the_usage_column() {
        // Without measuring the layout is unchanged.
        let (pw, dw, rw, prw, sw, uw) = column_widths(70, false);
        assert_eq!(uw, 0);
        assert!(pw + dw + rw + prw + sw <= 70);
        // Measuring at 80 columns: the usage column fits and the total
        // still lands exactly on the budget.
        let (pw, dw, rw, prw, sw, uw) = column_widths(70, true);
        assert!(uw >= 9);
        assert_eq!(pw + dw + rw + prw + sw + uw, 70);
        // Wide terminals hand the slack back to the destination column.
        let (_, dw_wide, _, _, _, uw_wide) = column_widths(110, true);
        assert!(dw_wide > 25);
        assert_eq!(uw_wide, 13);
        // Narrow layouts keep every floor.
        let (pw, dw, rw, prw, sw, uw) = column_widths(40, true);
        assert!(pw >= 8 && dw >= 3 && rw >= 7 && prw >= 3 && sw >= 3 && uw >= 9);
        assert!(pw + dw + rw + prw + sw + uw <= 40);
    }

    /// v0.9.91: the table's stable order — A→Z by process, then
    /// destination, then local (the GUI's own v0.9.29 rule; the discovery
    /// order used to reshuffle every refresh).
    #[test]
    fn the_table_sorts_alphabetically_and_stably() {
        let mut state = state_with(vec![
            connection("zephyr", "9.9.9.9:443", RouteClass::Direct),
            connection("brave", "2.2.2.2:443", RouteClass::Proxy),
            connection("brave", "1.1.1.1:443", RouteClass::Proxy),
            connection("Alpine", "3.3.3.3:443", RouteClass::Direct),
        ]);
        let sorted = filtered_connections(&mut state);
        let names: Vec<&str> = sorted.iter().map(|row| row.process.as_str()).collect();
        assert_eq!(names, vec!["Alpine", "brave", "brave", "zephyr"]);
        let remotes: Vec<&str> = sorted
            .iter()
            .filter(|row| row.process == "brave")
            .map(|row| row.remote.as_str())
            .collect();
        assert_eq!(remotes, vec!["1.1.1.1:443", "2.2.2.2:443"]);
    }

    /// v0.9.91: the APPLIED prefix rides the shared filter — its
    /// structured matcher (kind gate + address + port) narrows the table
    /// beside the route chips and the query.
    #[test]
    fn the_applied_prefix_owns_the_table_filter() {
        let mut state = state_with(vec![
            connection("brave", "127.7.7.1:3090", RouteClass::Proxy),
            connection("firefox", "1.1.1.1:443", RouteClass::Direct),
        ]);
        state.traffic_state.prefixes = vec![TrafficPrefix {
            name: "throne".into(),
            address: "127.7.7.1".into(),
            port: String::new(),
            kind: "all".into(),
            icon: "✿".into(),
        }];
        assert_eq!(filtered_connections(&state).len(), 2);
        state.traffic_state.prefix_applied = Some(0);
        let names: Vec<&str> = filtered_connections(&state)
            .iter()
            .map(|row| row.process.as_str())
            .collect();
        assert_eq!(names, vec!["brave"]);
    }

    /// v0.9.91: deleting a chip fixes the applied index (lifts off the
    /// deleted one, shifts the ones above it down).
    #[test]
    fn deleting_a_chip_fixes_the_applied_index() {
        let mut state = state_with(Vec::new());
        state.traffic_state.prefixes = vec![
            TrafficPrefix::from_legacy("a.test"),
            TrafficPrefix::from_legacy("b.test"),
            TrafficPrefix::from_legacy("c.test"),
        ];
        state.traffic_state.prefix_applied = Some(2);
        state.traffic_state.prefix_sel = 1;
        // Simulate the x key's index math directly (the TUI key harness
        // needs a live terminal).
        let index = state.traffic_state.prefix_sel.min(2);
        state.traffic_state.prefixes.remove(index);
        state.traffic_state.prefix_applied = match state.traffic_state.prefix_applied {
            Some(applied) if applied == index => None,
            Some(applied) if applied > index => Some(applied - 1),
            other => other,
        };
        assert_eq!(state.traffic_state.prefix_applied, Some(1));
        assert_eq!(state.traffic_state.prefixes.len(), 2);
    }

    /// v0.9.91→v0.9.92: the page geometry keeps every island's floor —
    /// the table and the preset island never collapse (the search island
    /// retired; the `/` page owns the search now). The PROVIDER island
    /// is retired whole.
    #[test]
    fn the_page_geometry_keeps_the_island_floors() {
        let state = state_with(Vec::new());
        for rows in [16usize, 20, 24, 30, 40] {
            let geo = page_geometry(&state, 100, rows);
            assert!(geo.table_h >= TABLE_MIN);
            assert!(geo.preset_h >= 3);
            assert!(geo.rows_visible >= 1);
            // v0.9.92: the table owns everything the preset island
            // leaves — the two islands close the page exactly.
            assert_eq!(
                geo.table_h + geo.preset_h,
                rows
                    .saturating_sub(super::super::FOOT_ISLAND_ROWS + super::super::NAV_ISLAND_ROWS)
                    .max(TABLE_MIN),
                "rows {rows}"
            );
        }
    }

    /// v0.9.92: the COUNTS LINE titles the table island — the report's
    /// own format, the ACTIVE filter braced, the pause word and the
    /// applied query riding the end; the plain `traffic` word retired.
    #[test]
    fn the_counts_line_is_the_table_header() {
        let mut state = state_with(vec![
            connection("brave", "127.7.7.1:3090", RouteClass::Proxy),
            connection("zephyr", "9.9.9.9:443", RouteClass::Direct),
        ]);
        state.traffic.counts = sakura_netscope_core::model::TrafficCounts {
            total: 2,
            proxy: 1,
            direct: 1,
            ..Default::default()
        };
        state.set_size(100, 30);
        state.screen = crate::screens::Screen::TrafficWatch;
        let rendered = render(&state, 100, 30)
            .iter()
            .map(Ln::plain)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(rendered.contains("{ALL · 2} ~ PROXY · 1"), "{rendered}");
        assert!(!rendered.contains("╭─ traffic"), "the plain title retired");
        // Walking the filter braces the walked segment instead.
        state.traffic_state.filter = 4;
        let rendered = render(&state, 100, 30)
            .iter()
            .map(Ln::plain)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(rendered.contains("ALL · 2 ~ PROXY · 1"), "{rendered}");
        assert!(rendered.contains("{DIRECT · 1}"), "{rendered}");
        // An applied query rides the title's end.
        state.traffic_state.query = "brave".into();
        let rendered = render(&state, 100, 30)
            .iter()
            .map(Ln::plain)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(rendered.contains("~ / brave"), "{rendered}");
    }

    /// v0.9.92: the `/` SEARCH PAGE — a find-like page over the same
    /// filtered view the table paints; Enter applies the picked row back
    /// on the table, Esc restores the query the page opened with.
    #[test]
    fn the_slash_search_page_filters_and_applies() {
        let mut state = state_with(vec![
            connection("brave", "127.7.7.1:3090", RouteClass::Proxy),
            connection("firefox", "1.1.1.1:443", RouteClass::Direct),
            connection("firefox", "198.18.7.21:443", RouteClass::Tun),
        ]);
        state.set_size(100, 30);
        state.screen = crate::screens::Screen::TrafficWatch;
        // `/` opens the page with the previous query banked.
        assert!(matches!(
            handle_key(&mut state, &TuiKey::Char('/')),
            super::Outcome::Redraw
        ));
        assert!(state.traffic_state.search_page);
        assert_eq!(state.traffic_state.search_return, "");
        for ch in "fire".chars() {
            handle_key(&mut state, &TuiKey::Char(ch));
        }
        let page = render(&state, 100, 30)
            .iter()
            .map(Ln::plain)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(page.contains("connections ~ 2"), "{page}");
        assert!(page.contains("firefox"), "{page}");
        assert!(!page.contains("brave"), "{page}");
        // Esc restores the banked query and returns to the table.
        assert!(matches!(
            handle_key(&mut state, &TuiKey::Esc),
            super::Outcome::Redraw
        ));
        assert!(!state.traffic_state.search_page);
        assert_eq!(state.traffic_state.query, "");
        // Re-open, type, and apply: the query stays, the row selects.
        handle_key(&mut state, &TuiKey::Char('/'));
        for ch in "fire".chars() {
            handle_key(&mut state, &TuiKey::Char(ch));
        }
        handle_key(&mut state, &TuiKey::Down);
        assert!(matches!(
            handle_key(&mut state, &TuiKey::Enter),
            super::Outcome::Redraw
        ));
        assert!(!state.traffic_state.search_page);
        assert_eq!(state.traffic_state.query, "fire");
        assert_eq!(state.traffic_state.selected, 1);
    }
}
