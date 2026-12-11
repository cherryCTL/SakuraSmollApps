//! TUI projection of the shared Core Configs scanner — the terminal face of
//! the GUI Configs page: the TOOLS island (the action buttons in TWO
//! COLUMNS), the STATS island beside it (the counters in at most TWO
//! columns, spread across their island), the PROGRESS island third on
//! the same row (the GUI's own busy island: the spinner, the current
//! directory, the live counts, the centered fetch bar), and the big
//! OUTPUTS island with the links browser and the per-file conversion
//! results spanning the width below.
//!
//! v0.9.92 («سه تا جزیریه tools stats progress باید کنار هم باشن»):
//! the wide grid carries the THREE islands side by side on ONE row —
//! tools small on the left, stats (its counters spread, at most TWO
//! columns) in the middle, progress on the far right — with the outputs
//! island closing the page. Narrow terminals keep the stacked shrink
//! ladder exactly as v0.9.90 left it («توی صفحه های کوچیک اوکین
//! ولی»).

use super::Outcome;
use crate::app::{AppState, CoreMsg};
use crate::glyphs::Glyphs;
use crate::line::{Ln, box_bottom, box_row, box_top};
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;
use sakura_netscope_core::services::configs::ScanProgress;
use sakura_netscope_core::services::npvs_unlock::NpvPassphrase;
use std::sync::Arc;

/// The v0.9.85 focus areas — Tab cycles action row → links browser → file
/// results (the old layout owned every arrow for the links alone).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConfigsFocus {
    #[default]
    Actions,
    Links,
    Files,
}

/// One per-file conversion row, v0.9.85: the trash needs the full state
/// (a trashed row flips to the GUI's "Deleted" chip and stops offering
/// the delete action). v0.9.86: the row carries the GUI's own NPV
/// extras — the passphrase label that unlocked the container and the
/// load-time author information.
#[derive(Clone, Debug)]
pub struct ConfigFileRow {
    pub status: String,
    pub path: String,
    pub message: String,
    pub trashed: bool,
    /// v0.9.86: the label of the user passphrase that unlocked this file
    /// (the GUI row's «label» chip — the name only, never the secret).
    pub unlocked_with: Option<String>,
    /// v0.9.86: the locked NPVS container's load-time author information
    /// (generation · version · unlock methods · the note fields).
    pub author: Option<sakura_netscope_core::services::npvs_unlock::NpvsAuthorInfo>,
}

/// v0.9.85: the NPV passphrase add draft — the two-field chain the GUI
/// dialog collects (Name, then the secret), with the icon row.
#[derive(Clone, Debug)]
pub struct PasswordDraft {
    /// 0 = the name field, 1 = the secret field.
    pub field: u8,
    pub label: String,
    pub secret: String,
    pub icon: String,
}

#[derive(Clone, Debug, Default)]
pub struct ConfigsState {
    /// A local scan is running.
    pub busy: bool,
    /// A remote fetch is running.
    pub fetching: bool,
    pub links: Vec<String>,
    /// Extracted-link origins (local scan vs remote fetch).
    pub local: usize,
    pub remote: usize,
    /// Per-file conversion rows.
    pub files: Vec<ConfigFileRow>,
    pub files_discovered: usize,
    pub files_converted: usize,
    pub files_failed: usize,
    pub files_locked: usize,
    pub files_unsupported: usize,
    pub directories: usize,
    /// Selected row in the links browser.
    pub selected: usize,
    /// Top visible row of the links browser.
    pub top: usize,
    /// Selected button in the action row.
    pub action: usize,
    /// The last operation's note (scan/fetch outcome).
    pub note: String,
    /// v0.9.85: the live progress snapshot while a scan runs (the GUI's
    /// progress island data, polled off the scan's shared handle).
    pub progress: ScanProgress,
    /// v0.9.85: the running scan/fetch's cancel flag — the Cancel action
    /// sets it and the spawned task folds at once.
    pub cancel_flag: Option<Arc<std::sync::atomic::AtomicBool>>,
    /// v0.9.85: the persisted NPV passphrase list — the scan's unlock
    /// source, owned and edited on the Passwords sub-page.
    pub passwords: Vec<NpvPassphrase>,
    /// v0.9.85: the Passwords sub-page is open.
    pub passwords_open: bool,
    /// Selected row on the Passwords sub-page.
    pub password_sel: usize,
    /// The add draft (name → secret chain), None while browsing.
    pub password_draft: Option<PasswordDraft>,
    /// v0.9.85: the focus area (Tab cycles).
    pub focus: ConfigsFocus,
    /// Selected row in the file results.
    pub file_sel: usize,
    /// v0.9.89: the progress island's animation frame (advanced by the
    /// 250 ms event-loop tick while a scan or a fetch runs).
    pub spinner: u8,
    /// v0.9.89: the fetch's own progress — how many of the enabled
    /// sources were processed (the GUI's busy-island bar numbers).
    pub fetch_total: usize,
    pub fetch_done: usize,
    pub fetch_failed: usize,
    /// v0.9.86: the links window's height as the LAST render measured it
    /// (the outputs island sizes the browser; the scroll clamp follows it).
    pub link_window: usize,
    /// v0.9.90: a scan or fetch has FINISHED (and nothing new started) —
    /// the progress island's title rests on `Progress ✿ Finished` until
    /// the next run arms it again.
    pub done: bool,
}

impl ConfigsFocus {
    /// The next focus area on the Tab ring.
    fn next(self) -> Self {
        match self {
            ConfigsFocus::Actions => ConfigsFocus::Links,
            ConfigsFocus::Links => ConfigsFocus::Files,
            ConfigsFocus::Files => ConfigsFocus::Actions,
        }
    }
}

/// The action-row buttons in the GUI toolbar order; Cancel appears only
/// while work runs (the GUI's own conditional button). The indices into
/// the returned labels are what `Enter` runs.
fn action_labels(c: &ConfigsState, t: &sakura_netscope_core::i18n::Texts) -> Vec<&'static str> {
    let mut labels = vec![
        t.configs_scan_local,
        t.configs_passwords,
        t.configs_copy_all,
        t.configs_fetch_remote,
    ];
    if c.busy || c.fetching {
        labels.push(t.configs_cancel);
    }
    labels.push(t.configs_clear);
    labels
}

/// The v0.9.89→v0.9.92 island layout — the report's own words:
/// «جزیره ی stats رو کوچیک تر کن عمودی … افقی هم کوچیک ترش کن … دو ستونه
/// نشون بده اپشن هاشونو … جزیره ی stats رو نصف کن و یدونه جزیره ی دیگه بزار
/// سمت راستش که توش لودینگ نشون بده» + v0.9.92's «سه تا جزیریه tools
/// stats progress باید کنار هم باشن»:
///
/// ```text
/// ┌─ TOOLS ──────────┐ ┌─ STATS ──────────┐ ┌─ Progress ───────┐
/// │ ▶ NPV    Passwords│ │ links 170  failed│ │ ◓ Scanning local… │
/// │   Copy all Remote │ │ local 120  locked│ │ Scanning: ~/.conf│
/// │   Cancel  Clear   │ │ …two columns max │ │ dirs 4 · files 9 …│
/// └───────────────────┘ └──────────────────┘ └──────────────────┘
/// ┌─ Outputs ~ 170 links ─────────────────────────────────────────────┐
/// │  the links browser, the NPV live progress, the file results       │
/// └───────────────────────────────────────────────────────────────────┘
/// ```
///
/// The TOP row carries THREE islands side by side on a wide terminal
/// (≥ 96 columns): the TOOLS island owns the LEFT edge (the buttons
/// in TWO COLUMNS), the STATS island takes the middle share — its
/// counters lay AT MOST TWO COLUMNS (v0.9.92: «دو ستونه بیشتر نباشه
/// … مخصوصا stats») — and the PROGRESS island owns the far right (the
/// GUI's busy island: the animated spinner, the current directory, the
/// live counts, the fetch bar, and `✿ Ready` while idle). The trio
/// keeps its NATURAL height (never a stretched blank pad). The big
/// OUTPUTS island sits ALONE below all three, spanning the full width
/// with the page's larger share. Narrow terminals stack the tools,
/// stats and progress islands full-width (the progress island ALWAYS
/// rides the page — v0.9.90: «توی اندازه‌ی کوچیک جزیره‌ی progress نشون
/// داده نمی‌شه، درست کن» — its title carries the state, so it never
/// disappears), and the outputs island closes the page with the
/// leftover rows.
pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());
    let c = &state.configs;

    // The Passwords sub-page replaces the whole content area.
    if c.passwords_open {
        return render_passwords(state, cols, rows);
    }

    // v0.9.89: the tabs island OPENS the frame at the top — the page's
    // own shortcut island (three rows) keeps the bottom.
    let nav = super::nav_shortcut_rows(cols, theme, g, t, super::Screen::Configs);
    let foot = super::foot_island(cols, theme, g, t, t.tui_foot_configs_full);
    let content_h = rows.saturating_sub(nav.len() + foot.len()).max(6);

    let mut out: Vec<Ln> = nav;
    if cols >= WIDE_GRID_COLS {
        // ── v0.9.92: the TRIO side by side — tools | stats | progress on
        //    ONE row («سه تا جزیریه tools stats progress باید کنار هم
        //    باشن»), the outputs island spanning the whole width below
        //    with the page's larger share. ──
        let (top_h, outputs_h, tools_w, stats_w, progress_w) =
            island_geometry(state, cols, rows);
        let tools = finish_island(
            t.tui_tools,
            tools_body(state, t, theme, g, tools_w.saturating_sub(4)),
            tools_w,
            top_h,
            theme,
            g,
        );
        let stats = finish_island(
            t.tui_stats_header,
            stats_body(state, t, theme, stats_w.saturating_sub(4)),
            stats_w,
            top_h,
            theme,
            g,
        );
        // v0.9.90: the island's TITLE carries the live state
        // (`Progress ✿ Ready` / `◓ Scanning…` / `✿ Finished`); v0.9.92
        // puts it BESIDE the pair — its own column, the bar centered.
        // v0.9.93: the island's CONTENT rides mid-island too (the bar
        // and its outcome pair centered on BOTH axes).
        let progress = finish_island_centered(
            &progress_title(state, t),
            progress_body(state, t, theme, g, progress_w.saturating_sub(4)),
            progress_w,
            top_h,
            theme,
            g,
        );
        out.extend(crate::dashboard::join_rows(
            &crate::dashboard::join_rows(&tools, &stats),
            &progress,
        ));
        // ── The outputs island: alone below, spanning the width
        //    (v0.9.91: the dashboard's own spacing — islands touch
        //    edge-to-edge, no blank separator row). ──
        out.extend(finish_island(
            &outputs_title(state, t),
            outputs_body(state, t, theme, g, outputs_h.saturating_sub(2)),
            cols,
            outputs_h,
            theme,
            g,
        ));
    } else {
        // Narrow: stack the tools, stats and progress islands full-width
        // (the progress island ALWAYS present — its title says the state
        // even at rest), and the outputs island closes the page with the
        // leftover rows.
        //
        // v0.9.90: the SHRINK LADDER — the tools grid never shrinks (its
        // buttons are the page's controls); the progress island keeps at
        // least its titled chrome (the report's own rule that it never
        // disappears at any size); then the stats island and the outputs
        // island share whatever remains, each keeping its own closing
        // edge (v0.9.91: the dashboard's own spacing — the islands touch
        // edge-to-edge; the blank separators retired). A terminal too
        // tiny for an island's own chrome skips it whole — never a stray
        // half-cut edge. v0.9.92: the LAST island present absorbs the
        // slack (the dashboard's own fill convention — no trailing blank
        // gap above the foot island).
        let tools_h = tools_body(state, t, theme, g, cols.saturating_sub(4)).len() + 2;
        let stats_natural = stats_body(state, t, theme, cols.saturating_sub(4)).len() + 2;
        let progress_natural = progress_body(state, t, theme, g, cols.saturating_sub(4)).len() + 2;
        let mut left = content_h.saturating_sub(tools_h);
        let progress_h = if left >= 2 {
            progress_natural.clamp(2, left)
        } else {
            0
        };
        left = left.saturating_sub(progress_h);
        let stats_h = if left >= 2 { stats_natural.clamp(2, left) } else { 0 };
        left = left.saturating_sub(stats_h);
        let outputs_h = left;
        out.extend(finish_island(
            t.tui_tools,
            tools_body(state, t, theme, g, cols.saturating_sub(4)),
            cols,
            tools_h,
            theme,
            g,
        ));
        if stats_h >= 2 {
            out.extend(finish_island(
                t.tui_stats_header,
                stats_body(state, t, theme, cols.saturating_sub(4)),
                cols,
                stats_h,
                theme,
                g,
            ));
        }
        if progress_h >= 2 {
            out.extend(finish_island_centered(
                &progress_title(state, t),
                progress_body(state, t, theme, g, cols.saturating_sub(4)),
                cols,
                progress_h,
                theme,
                g,
            ));
        }
        if outputs_h >= 2 {
            out.extend(finish_island(
                &outputs_title(state, t),
                outputs_body(state, t, theme, g, outputs_h.saturating_sub(2)),
                cols,
                outputs_h,
                theme,
                g,
            ));
        } else {
            // v0.9.92: no room for the outputs island — the slack pads
            // the LAST island present so the page still closes flush
            // against the foot island (the dashboard's own fill rule).
            while out.len() < rows.saturating_sub(foot.len()) {
                if let Some(last) = out.last_mut() {
                    let closing = last.clone();
                    *last = box_row(cols, &Ln::new(), theme, g, theme.pink);
                    out.push(closing);
                } else {
                    break;
                }
            }
        }
    }

    while out.len() < rows.saturating_sub(foot.len()) {
        out.push(Ln::new());
    }
    out.truncate(rows.saturating_sub(foot.len()));
    out.extend(foot);
    out
}

/// The wide three-island top row kicks in at this terminal width — the
/// tools, stats and progress islands need room to breathe side by side.
const WIDE_GRID_COLS: usize = 96;

/// v0.9.89→v0.9.92: the wide grid's geometry at the current terminal —
/// ONE shared computation for the render and the scroll clamp (they can
/// never drift): the trio row's height (the tallest of the three
/// bodies, bounded so the OUTPUTS island keeps the page's larger
/// share), the outputs island's height, and the trio's widths (tools
/// small on the left, stats in the middle, progress on the far right).
fn island_geometry(
    state: &AppState,
    cols: usize,
    rows: usize,
) -> (usize, usize, usize, usize, usize) {
    let t = texts(state.language());
    let nav = super::nav_row_count(cols, t);
    let content_h = rows
        .saturating_sub(nav + super::FOOT_ISLAND_ROWS)
        .max(6);
    // The tools island stays SMALL — wide enough for its two-column
    // button grid, never a wide column (the report: «کوچیک»).
    let tools_w = (cols * 24 / 100).clamp(26, 34);
    // v0.9.93: the TRIO — stats takes the FLEX share of the remainder (its
    // nine counters lay TWO rows when the width allows: «وقتی جا زیاد
    // داره صفحه به صورت دو ردیفه»), progress keeps its own right column
    // (the GUI's busy island, «یکم بزرگ تر» — wide enough for its bar).
    let remaining = cols.saturating_sub(tools_w + 2);
    let progress_w = (remaining * 34 / 100).clamp(26, 44);
    let stats_w = remaining.saturating_sub(progress_w).max(24);
    let tools_rows =
        tools_body(state, t, &state.theme, &state.glyphs, tools_w.saturating_sub(4)).len();
    let stats_rows =
        stats_body(state, t, &state.theme, stats_w.saturating_sub(4)).len();
    let progress_rows =
        progress_body(state, t, &state.theme, &state.glyphs, progress_w.saturating_sub(4)).len();
    // The trio keeps its natural height (never a stretched blank pad —
    // the report: «الان جای اضافه داره»), bounded so the outputs island
    // keeps its own floor of three rows.
    let trio_natural = tools_rows.max(stats_rows).max(progress_rows) + 2;
    let top_h = trio_natural.min(content_h.saturating_sub(3).max(2));
    let outputs_h = content_h.saturating_sub(top_h).max(3);
    (top_h, outputs_h, tools_w, stats_w, progress_w)
}

/// The outputs island's TITLE — the live count of extracted configs
/// (`outputs ~ 170 links`), or `outputs ~ empty` while nothing landed.
fn outputs_title(state: &AppState, t: &sakura_netscope_core::i18n::Texts) -> String {
    let count = state.configs.links.len();
    let word = t.tui_outputs_word;
    if count == 0 {
        format!("{word} ~ empty")
    } else {
        format!("{word} ~ {} links", t.num(count))
    }
}

/// The TOOLS island body — v0.9.89 («جفت جزیره‌های tools و stats دو ستونه
/// نشون بده اپشن‌هاشونو»): the buttons ride a TWO-COLUMN grid (pairs
/// per row, the selection marker on the armed button), the busy state
/// and the last note below them. Up/Down walk the grid's ROWS (±2),
/// Left/Right its columns (±1).
fn tools_body(
    state: &AppState,
    t: &sakura_netscope_core::i18n::Texts,
    theme: &TuiTheme,
    g: &Glyphs,
    width: usize,
) -> Vec<Ln> {
    let c = &state.configs;
    let mut body: Vec<Ln> = Vec::new();
    let labels = action_labels(c, t);
    // The two-column grid: the column widths are the widest armed cell
    // of each column (the marker adds its own two cells).
    let cell = |index: usize| -> usize {
        labels
            .get(index)
            .map(|label| label.chars().count() + 2)
            .unwrap_or(0)
    };
    let col_w = |column: usize| -> usize {
        (column..labels.len())
            .step_by(2)
            .map(cell)
            .max()
            .unwrap_or(0)
    };
    let (left_w, right_w) = (col_w(0), col_w(1));
    for row_start in (0..labels.len()).step_by(2) {
        let mut row = Ln::new();
        for (column, index) in [row_start, row_start + 1].into_iter().enumerate() {
            if column == 1 {
                row.push("  ", Style::new());
            }
            let Some(label) = labels.get(index) else {
                break;
            };
            let selected = index == c.action;
            let cell_w = if column == 0 { left_w } else { right_w };
            if selected {
                if c.focus == ConfigsFocus::Actions {
                    row.push(g.mark, Style::new().fg(theme.rose));
                } else {
                    row.push(g.mark, Style::new().fg(theme.gray));
                }
                row.push(" ", Style::new());
                row.push(*label, theme.bold(theme.pink));
            } else {
                row.push("  ", Style::new());
                row.push(*label, Style::new().fg(theme.cyan));
            }
            // Pad the cell to its column width so both columns align.
            let pad = cell_w.saturating_sub(label.chars().count() + 2);
            if pad > 0 {
                row.push(" ".repeat(pad), Style::new());
            }
        }
        body.push(row);
    }
    if !c.note.is_empty() {
        body.push(Ln::new());
        let mut wrapped: Vec<Ln> = Vec::new();
        super::wrap_text(&c.note, width.max(8), "  ", &mut wrapped);
        body.extend(wrapped.into_iter().take(3));
    }
    body
}

/// The OUTPUTS island body — the extracted-link browser and the
/// per-file conversion results with their NPV extras. v0.9.89: the
/// LIVE PROGRESS moved into its own island beside the stats (the
/// outputs island keeps the links and the file rows alone).
/// `budget` bounds the whole body (the island's inner height); the links
/// window takes whatever the fixed sections leave.
fn outputs_body(
    state: &AppState,
    t: &sakura_netscope_core::i18n::Texts,
    theme: &TuiTheme,
    g: &Glyphs,
    budget: usize,
) -> Vec<Ln> {
    let c = &state.configs;
    let mut body: Vec<Ln> = Vec::new();

    // ── The extracted-link browser (the page's scrollable content).
    let total = c.links.len();
    let window = budget
        .saturating_sub(outputs_fixed_rows(c))
        .max(1);
    if total == 0 && !c.busy && !c.fetching {
        body.push(Ln::styled(
            t.tui_no_links_hint,
            Style::new().fg(theme.gray),
        ));
    } else {
        let top = c.top.min(c.selected).min(total.saturating_sub(1));
        for (index, link) in c.links.iter().enumerate().skip(top).take(window) {
            let mut row = Ln::new();
            if index == c.selected {
                if c.focus == ConfigsFocus::Links {
                    row.push(g.mark, Style::new().fg(theme.rose));
                } else {
                    row.push(g.mark, Style::new().fg(theme.gray));
                }
                row.push(" ", Style::new());
                row.push(link, theme.bold(theme.pink));
            } else {
                row.push("  ", Style::new());
                row.push(link, Style::new().fg(theme.text));
            }
            body.push(row);
        }
        if total > window {
            let range = format!("{}-{}/{}", t.num(top + 1), t.num(top + window), t.num(total));
            body.push(Ln::styled(range, Style::new().fg(theme.gray)));
        }
    }

    // ── The per-file conversion results with the NPV extras (the
    // passphrase label that unlocked the container, the load-time author
    // information — the GUI rows' own chips and dialog facts).
    if !c.files.is_empty() {
        let mut head = Ln::new();
        head.push(t.configs_file_results, theme.bold(theme.pink));
        head.push(
            format!(" {}-{}", t.num(1), t.num(c.files.len())),
            Style::new().fg(theme.gray),
        );
        if c.focus == ConfigsFocus::Files {
            head.push(format!("  {}", g.mark), Style::new().fg(theme.rose));
        }
        body.push(head);
        for (index, file) in c.files.iter().enumerate().take(4) {
            let selected = index == c.file_sel && c.focus == ConfigsFocus::Files;
            let (color, shown) = match file.status.as_str() {
                "converted" => (theme.green, t.configs_status_converted),
                "partiallyconverted" => (theme.yellow, t.configs_status_partially),
                _ => (theme.red, t.configs_status_invalid),
            };
            let mut row = Ln::new();
            if selected {
                row.push(g.mark, Style::new().fg(theme.rose));
            } else {
                row.push(" ", Style::new());
            }
            row.push(
                if file.trashed { g.unk } else { g.ok },
                Style::new().fg(color),
            );
            row.push(format!(" {shown:<18}"), Style::new().fg(color));
            row.push(file.path.clone(), Style::new().fg(theme.text));
            if let Some(label) = &file.unlocked_with {
                row.push(format!("  «{label}»"), Style::new().fg(theme.cyan));
            }
            if file.trashed {
                row.push(
                    format!("  ({})", t.configs_file_deleted),
                    Style::new().fg(theme.gray),
                );
            }
            if !file.message.is_empty() {
                row.push(format!("  ({})", file.message), Style::new().fg(theme.gray));
            }
            body.push(row);
            // The locked container's own load-time message — the NPV
            // author line (generation, NPVS version, unlock methods and
            // the note fields), one gray row under the file.
            if let Some(author) = &file.author {
                let mut author_row = Ln::new();
                author_row.push(
                    format!(
                        "  gen {} {} NPVS v{}",
                        author.generation, g.dot, author.version
                    ),
                    Style::new().fg(theme.gray),
                );
                if !author.unlock_methods.is_empty() {
                    author_row.push(
                        format!(" {} {}", g.dot, author.unlock_methods.join(", ")),
                        Style::new().fg(theme.gray),
                    );
                }
                if let Some((key, value)) = author.fields.first() {
                    let note = format!(" {} {key}: {value}", g.dot);
                    author_row.push(note, Style::new().fg(theme.gray));
                }
                body.push(author_row);
            }
        }
        if c.files.len() > 4 {
            body.push(Ln::styled(
                t.tui_more_files.replace("{}", &t.num(c.files.len() - 4)),
                Style::new().fg(theme.gray),
            ));
        }
    }
    body
}

/// The STATS island body — v0.9.93: the counters lay out on a ROW-FIRST
/// ladder («وقتی جا زیاد داره صفحه به صورت دو ردیفه نشون داده بشه نه ۵
/// ردیفه فقط وقتی جا کم بود یا صفحه کوچیک بود تعداد ردیف ها بیشتر بشه»):
/// the WIDEST terminal the island holds lays the nine counters in as many
/// COLUMNS as fit — TWO rows when there is room (five columns) — and the
/// row count only GROWS as the island narrows (three rows, then five,
/// then the vertical stack). Each column keeps its own ragged width (the
/// widest item of THAT column, not the global max), so a short `files 9`
/// never wastes the cells a long `unsupported 0` needs. The localized
/// templates stay the single source — their composed ` · `-joined string
/// is split back into its items, so the TUI can never drift from the
/// catalogue's wording.
fn stats_body(
    state: &AppState,
    t: &sakura_netscope_core::i18n::Texts,
    theme: &TuiTheme,
    width: usize,
) -> Vec<Ln> {
    let c = &state.configs;
    let first = t
        .tui_stats_links
        .replacen("{}", &t.num(c.links.len()), 1)
        .replacen("{}", &t.num(c.local), 1)
        .replacen("{}", &t.num(c.remote), 1)
        .replacen("{}", &t.num(c.files_discovered), 1)
        .replacen("{}", &t.num(c.files_converted), 1);
    let second = t
        .tui_stats_files
        .replacen("{}", &t.num(c.files_failed), 1)
        .replacen("{}", &t.num(c.files_locked), 1)
        .replacen("{}", &t.num(c.files_unsupported), 1)
        .replacen("{}", &t.num(c.directories), 1);
    let items: Vec<String> = format!("{first} · {second}")
        .split(" · ")
        .map(|item| item.to_string())
        .collect();
    let stack = || -> Vec<Ln> {
        items
            .iter()
            .map(|item| Ln::styled(item.as_str(), Style::new().fg(theme.cyan)))
            .collect()
    };
    // The row-first ladder: try the FEWEST rows first (the most columns —
    // two rows on a wide island), then more rows (fewer columns) as the
    // width shrinks. The fill is ROW-MAJOR, so the first template's five
    // counters ride the first row and the second template's four the
    // second — the catalogue's own grouping. A rung that cannot fit its
    // ragged cells plus the two-cell gaps falls through to the next; the
    // vertical stack is the floor.
    let base_gap = 2usize;
    let mut seen_layouts: Vec<(usize, usize)> = Vec::new();
    for target_rows in 2..=items.len() {
        let columns = items.len().div_ceil(target_rows);
        if seen_layouts.contains(&(columns, target_rows)) || columns < 1 {
            continue;
        }
        seen_layouts.push((columns, target_rows));
        let column_widths: Vec<usize> = (0..columns)
            .map(|column| {
                (0..target_rows)
                    .map(|row| row * columns + column)
                    .filter_map(|index| items.get(index))
                    .map(|item| item.chars().count())
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        let needed: usize =
            column_widths.iter().sum::<usize>() + base_gap * columns.saturating_sub(1);
        if needed > width {
            continue;
        }
        // The leftover width spreads across the gaps (up to eight cells
        // each) — «ایتم ها یکم پخش تر باشن».
        let slack = width.saturating_sub(needed);
        let gap = if columns > 1 {
            (slack / (columns - 1)).clamp(base_gap, 8)
        } else {
            base_gap
        };
        let mut body: Vec<Ln> = Vec::new();
        for row in 0..target_rows {
            let mut line = Ln::new();
            for column in 0..columns {
                let index = row * columns + column;
                let Some(item) = items.get(index) else {
                    continue;
                };
                if column > 0 {
                    line.push(" ".repeat(gap), Style::new());
                }
                line.push(item.as_str(), Style::new().fg(theme.cyan));
                let pad = column_widths[column].saturating_sub(item.chars().count());
                if pad > 0 && column + 1 < columns {
                    line.push(" ".repeat(pad), Style::new());
                }
            }
            body.push(line);
        }
        return body;
    }
    stack()
}

/// The spinner frames the progress island animates through — the 250 ms
/// event-loop tick advances them while a scan or a fetch runs (the
/// terminal twin of the GUI's spinning blossom). The ASCII set keeps its
/// own pure-ASCII frames.
fn spinner_frame(g: &Glyphs, phase: u8) -> &'static str {
    const UNICODE: [&str; 4] = ["◐", "◓", "◑", "◒"];
    const ASCII: [&str; 4] = ["|", "/", "-", "\\"];
    let frames = if g.is_ascii { ASCII } else { UNICODE };
    frames[phase as usize % frames.len()]
}

/// v0.9.90: the PROGRESS island's TITLE carries the live state —
/// «کنار progress اینطوری بنویس Progress ✿ Ready یا Finished یا
/// Fetching»: the resting states wear the blossom (`Progress ✿ Ready`,
/// `Progress ✿ Finished`), the busy ones animate the spinner beside
/// their word (`Progress ◓ Scanning…`, `Progress ◓ Fetching…`).
fn progress_title(state: &AppState, t: &sakura_netscope_core::i18n::Texts) -> String {
    let c = &state.configs;
    if c.busy {
        format!(
            "{} {} {}",
            t.configs_progress,
            spinner_frame(&state.glyphs, c.spinner),
            t.configs_scanning_short
        )
    } else if c.fetching {
        format!(
            "{} {} {}",
            t.configs_progress,
            spinner_frame(&state.glyphs, c.spinner),
            t.configs_fetching_short
        )
    } else if c.done {
        format!(
            "{} {} {}",
            t.configs_progress,
            state.glyphs.blossom,
            t.configs_finished
        )
    } else {
        format!("{} {} {}", t.configs_progress, state.glyphs.blossom, t.configs_ready)
    }
}

/// The PROGRESS island body — v0.9.89→v0.9.93: the title carries the
/// state (`Progress ✿ Ready`), so the IDLE body is EMPTY. A fetch keeps
/// its live bar — CENTERED inside the island («قرار بود progress هم که
/// progress bar داره وسط جزیره ی خودش باشه») — with the outcome pair
/// under it («faild 0 ~ succsed 14»); a scan keeps its live facts (the
/// current directory, the compact counts) with the same outcome pair
/// under them. The bare `failed: N` word retired with the report.
fn progress_body(
    state: &AppState,
    t: &sakura_netscope_core::i18n::Texts,
    theme: &TuiTheme,
    g: &Glyphs,
    width: usize,
) -> Vec<Ln> {
    let c = &state.configs;
    if !c.busy && !c.fetching {
        // The title says it all — Ready or Finished.
        return Vec::new();
    }
    let mut body: Vec<Ln> = Vec::new();
    if c.fetching {
        // The fetch bar — processed of total sources (the GUI's rail),
        // centered inside the island.
        let (done, total) = (c.fetch_done, c.fetch_total.max(c.fetch_done));
        let counter = format!(" {}/{}", t.num(done), t.num(total));
        // v0.9.92: the bar fills its own column (the report: «بخش
        // progress رو میتونی یکم بزرگ تر کنی»), centered inside the
        // island.
        let bar_w = width
            .saturating_sub(counter.chars().count())
            .saturating_sub(4)
            .clamp(8, 48);
        let filled = if total == 0 {
            0
        } else {
            (bar_w * done / total).min(bar_w)
        };
        let lead = width.saturating_sub(bar_w + counter.chars().count()) / 2;
        let mut bar = Ln::new();
        bar.gap(lead, None);
        bar.push(g.bar_full.repeat(filled), Style::new().fg(theme.pink));
        bar.push(
            g.bar_empty.repeat(bar_w - filled),
            Style::new().fg(theme.gray),
        );
        bar.push(counter, Style::new().fg(theme.cyan));
        body.push(bar);
        // v0.9.93: the outcome pair UNDER the bar — «faild 0 ~ succsed 14»
        // — the bare `failed: N` word retired with the report.
        let outcome = Ln::styled(
            t.tui_progress_outcome
                .replacen("{}", &t.num(c.fetch_failed), 1)
                .replacen("{}", &t.num(done), 1),
            Style::new().fg(if c.fetch_failed > 0 {
                theme.yellow
            } else {
                theme.gray
            }),
        );
        body.push(center_row(width, &outcome));
        return body;
    }
    // The scan's live facts: the current directory, the compact counts and
    // the outcome pair (the GUI's own progress island rows, minus the
    // failed cell the pair carries now).
    if !c.progress.current_directory.is_empty() {
        let mut row = Ln::new();
        row.push(
            format!("{}: ", t.configs_current_dir),
            Style::new().fg(theme.cyan),
        );
        row.push(
            c.progress.current_directory.clone(),
            Style::new().fg(theme.gray),
        );
        body.push(row);
    }
    body.push(Ln::styled(
        t.tui_progress_counts
            .replacen("{}", &t.num(c.progress.directories_visited), 1)
            .replacen("{}", &t.num(c.progress.files_discovered), 1)
            .replacen("{}", &t.num(c.progress.files_converted), 1),
        Style::new().fg(theme.gray),
    ));
    // v0.9.93: the outcome pair under the counts — the same shape the
    // fetch bar wears.
    let outcome = Ln::styled(
        t.tui_progress_outcome
            .replacen("{}", &t.num(c.progress.files_failed), 1)
            .replacen("{}", &t.num(c.progress.files_converted), 1),
        Style::new().fg(if c.progress.files_failed > 0 {
            theme.yellow
        } else {
            theme.gray
        }),
    );
    body.push(center_row(width, &outcome));
    if c.progress.passphrase_total > 0 {
        body.push(Ln::styled(
            t.configs_passphrase_progress(
                c.progress.passphrase_attempts,
                c.progress.passphrase_total,
                &c.progress.passphrase_file,
            ),
            Style::new().fg(theme.gray),
        ));
    }
    body
}

/// v0.9.93: one row centered horizontally inside `width` cells (the
/// progress island's own outcome pair).
fn center_row(width: usize, row: &Ln) -> Ln {
    let mut centered = Ln::new();
    centered.gap(width.saturating_sub(row.width()) / 2, None);
    centered.push_ln(row);
    centered
}

/// v0.9.89: the OUTPUTS island's inner budget for the current terminal —
/// the exact same math the render runs (one shared geometry computation),
/// shared so the scroll clamp can never drift from what the screen shows:
/// the wide grid gives the outputs island the content rows below the top
/// trio (tools | stats | progress); the narrow stack keeps its own budget.
fn outputs_budget(state: &AppState) -> usize {
    let t = texts(state.language());
    let nav = super::nav_row_count(state.cols, t);
    let content_h = state
        .rows
        .saturating_sub(nav + super::FOOT_ISLAND_ROWS)
        .max(6);
    if state.cols >= WIDE_GRID_COLS {
        let (_top_h, _progress_h, outputs_h, _tools_w, _stats_w) =
            island_geometry(state, state.cols, state.rows);
        outputs_h.saturating_sub(2).max(3)
    } else {
        let tools_h =
            tools_body(state, t, &state.theme, &state.glyphs, state.cols.saturating_sub(4)).len()
                + 2;
        let stats_natural =
            stats_body(state, t, &state.theme, state.cols.saturating_sub(4)).len() + 2;
        // v0.9.90: the progress island rides the narrow page ALWAYS —
        // its title says the state at rest too.
        let progress_natural =
            progress_body(state, t, &state.theme, &state.glyphs, state.cols.saturating_sub(4))
                .len()
                + 2;
        // The SAME shrink ladder the render runs (v0.9.90: the tools
        // grid never shrinks, the progress island keeps its titled
        // chrome, then the stats and outputs islands share the rest) —
        // one shared budget so the clamp can never drift from what the
        // screen shows.
        let mut left = content_h.saturating_sub(tools_h);
        let progress_h = if left >= 2 {
            progress_natural.clamp(2, left)
        } else {
            0
        };
        left = left.saturating_sub(progress_h);
        let stats_h = if left >= 2 { stats_natural.clamp(2, left) } else { 0 };
        left = left.saturating_sub(stats_h);
        let outputs_h = if left >= 2 && left.saturating_sub(3) >= 2 {
            left - 3
        } else if left >= 2 {
            left
        } else {
            0
        };
        if outputs_h < 2 {
            return 0;
        }
        outputs_h.saturating_sub(2)
    }
}

/// The FIXED rows the outputs body carries before the links window —
/// the file-results section (the live progress moved to its own island).
fn outputs_fixed_rows(c: &ConfigsState) -> usize {
    let files = if c.files.is_empty() {
        0
    } else {
        1 + c.files.iter().take(4).filter(|file| file.author.is_some()).count()
            + c.files.len().min(4)
            + usize::from(c.files.len() > 4)
    };
    files + 1
}

/// Box one island body into its frame, stretching it to `height` (the
/// blank interior rows pad above the bottom edge).
fn finish_island(
    title: &str,
    body: Vec<Ln>,
    w: usize,
    height: usize,
    theme: &TuiTheme,
    g: &Glyphs,
) -> Vec<Ln> {
    finish_island_padded(title, body, w, height, theme, g, 0)
}

/// v0.9.93: the vertically CENTERED island twin — the blank interior rows
/// pad ABOVE the body so the content sits mid-island (the progress
/// island's own rule: «قرار بود progress هم که progress bar داره وسط
/// جزیره ی خودش باشه»). A body taller than the interior keeps the plain
/// top-aligned behaviour (nothing is ever lost to the padding).
fn finish_island_centered(
    title: &str,
    body: Vec<Ln>,
    w: usize,
    height: usize,
    theme: &TuiTheme,
    g: &Glyphs,
) -> Vec<Ln> {
    let inner = height.saturating_sub(2);
    let lead = inner.saturating_sub(body.len()) / 2;
    finish_island_padded(title, body, w, height, theme, g, lead)
}

/// The shared island builder — `lead` blank rows ride above the body.
fn finish_island_padded(
    title: &str,
    body: Vec<Ln>,
    w: usize,
    height: usize,
    theme: &TuiTheme,
    g: &Glyphs,
    lead: usize,
) -> Vec<Ln> {
    let mut title_row = Ln::new();
    title_row.push(title, theme.bold(theme.pink));
    let mut out = vec![box_top(w, &title_row, theme, g, theme.pink)];
    if height <= 1 {
        return out;
    }
    let inner = w.saturating_sub(4);
    for _ in 0..lead {
        if out.len() >= height.saturating_sub(1) {
            break;
        }
        out.push(box_row(w, &Ln::new(), theme, g, theme.pink));
    }
    for row in &body {
        if out.len() >= height.saturating_sub(1) {
            break;
        }
        let mut row = row.clone();
        row.fit(inner, None);
        out.push(box_row(w, &row, theme, g, theme.pink));
    }
    while out.len() < height.saturating_sub(1) {
        out.push(box_row(w, &Ln::new(), theme, g, theme.pink));
    }
    out.truncate(height.saturating_sub(1));
    out.push(box_bottom(w, g, theme.pink));
    out
}

/// v0.9.85: the NPV PASSPHRASES sub-page — the list the scan tries on
/// every locked container, with the two-field add chain (Name, then the
/// secret), the icon ring and the remove action. The secrets never
/// render — only the name you chose.
fn render_passwords(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());
    let c = &state.configs;
    let mut content: Vec<Ln> = Vec::new();

    if c.passwords.is_empty() {
        content.push(Ln::styled(
            t.configs_passwords_empty.to_string(),
            Style::new().fg(theme.gray),
        ));
    }
    for (index, entry) in c.passwords.iter().enumerate() {
        let selected = index == c.password_sel;
        let mut row = Ln::new();
        if selected {
            row.push(g.mark, Style::new().fg(theme.rose));
            row.push(" ", Style::new());
        } else {
            row.push("  ", Style::new());
        }
        row.push(entry.icon.clone(), Style::new().fg(theme.pink));
        row.push(" ", Style::new());
        row.push(entry.label.clone(), theme.bold(theme.pink));
        row.push("  ••••••••", Style::new().fg(theme.gray));
        content.push(row);
    }

    // The add draft — the two-field chain, one field per line.
    if let Some(draft) = &c.password_draft {
        content.push(Ln::new());
        let field_label = if draft.field == 0 {
            t.configs_passwords_name
        } else {
            t.configs_passwords_secret
        };
        let mut head = Ln::new();
        head.push(
            format!("{} {} ", g.mark, field_label),
            Style::new().fg(theme.rose),
        );
        head.push(
            if draft.field == 0 {
                draft.label.clone()
            } else {
                "•".repeat(draft.secret.chars().count())
            },
            Style::new().fg(theme.cyan),
        );
        head.push("_", Style::new().fg(theme.gray));
        content.push(head);
        let mut icons = Ln::new();
        for icon in sakura_netscope_core::model::PREFIX_ICONS {
            if *icon == draft.icon {
                icons.push(format!("[{icon}]"), theme.bold(theme.pink));
            } else {
                icons.push(format!(" {icon} "), Style::new().fg(theme.gray));
            }
        }
        content.push(icons);
        content.push(Ln::styled(
            t.configs_passwords_limit.to_string(),
            Style::new().fg(theme.gray),
        ));
    }

    super::draw_screen_with_islands(
        t.configs_passwords_title,
        t.tui_foot_configs_passwords,
        &content,
        &[],
        // v0.9.92: the main island STRETCHES — it eats the remaining rows
        // and closes flush against the foot island (the dashboard's own
        // fill convention; the centred card left a blank gap above the
        // foot).
        true,
        cols,
        rows,
        theme,
        g,
        true,
        t,
        super::Screen::Configs,
    )
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    // The Passwords sub-page owns every key while it is open.
    if state.configs.passwords_open {
        return handle_passwords_key(state, key);
    }
    match key {
        TuiKey::Esc => Outcome::Back,
        // v0.9.85: Tab cycles the focus areas (action row → links →
        // files); the selection markers follow the focus.
        TuiKey::Tab | TuiKey::BackTab => {
            state.configs.focus = state.configs.focus.next();
            state.configs.action = 0;
            state.configs.file_sel = state
                .configs
                .file_sel
                .min(state.configs.files.len().saturating_sub(1));
            Outcome::Redraw
        }
        // v0.9.89: the tools buttons ride a TWO-COLUMN grid — Left/Right
        // walk the columns (±1), Up/Down the rows (±2), both CLAMPED at
        // the grid's edges (no wrap: the grid stays put).
        TuiKey::Left | TuiKey::Char('h') | TuiKey::Char('H') => {
            let count = action_labels(&state.configs, texts(state.language())).len();
            state.configs.action = state.configs.action.saturating_sub(1).min(count - 1);
            Outcome::Redraw
        }
        TuiKey::Right | TuiKey::Char('l') | TuiKey::Char('L') => {
            let count = action_labels(&state.configs, texts(state.language())).len();
            state.configs.action = (state.configs.action + 1).min(count - 1);
            Outcome::Redraw
        }
        // Links browser movement + the tools buttons (v0.9.89: the tools
        // island grids its buttons in two columns — Up/Down walk the
        // grid's ROWS (±2) while the action row owns the focus).
        TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
            match state.configs.focus {
                ConfigsFocus::Actions => {
                    state.configs.action = state.configs.action.saturating_sub(2);
                }
                ConfigsFocus::Files => {
                    state.configs.file_sel = state.configs.file_sel.saturating_sub(1);
                }
                _ => {
                    state.configs.selected = state.configs.selected.saturating_sub(1);
                    clamp_scroll(state);
                }
            }
            Outcome::Redraw
        }
        TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
            match state.configs.focus {
                ConfigsFocus::Actions => {
                    let count =
                        action_labels(&state.configs, texts(state.language())).len();
                    state.configs.action =
                        (state.configs.action + 2).min(count - 1);
                }
                ConfigsFocus::Files => {
                    if state.configs.file_sel + 1 < state.configs.files.len() {
                        state.configs.file_sel += 1;
                    }
                }
                _ => {
                    if state.configs.selected + 1 < state.configs.links.len() {
                        state.configs.selected += 1;
                        clamp_scroll(state);
                    }
                }
            }
            Outcome::Redraw
        }
        TuiKey::PageUp => {
            state.configs.selected = state.configs.selected.saturating_sub(10);
            clamp_scroll(state);
            Outcome::Redraw
        }
        TuiKey::PageDown => {
            state.configs.selected =
                (state.configs.selected + 10).min(state.configs.links.len().saturating_sub(1));
            clamp_scroll(state);
            Outcome::Redraw
        }
        // Run the selected action.
        TuiKey::Enter => {
            run_action(state, state.configs.action);
            Outcome::Redraw
        }
        // Quick aliases for the footer-documented actions.
        TuiKey::Char('c') | TuiKey::Char('C') => {
            if let Some(link) = state.configs.links.get(state.configs.selected).cloned() {
                state.send(CoreMsg::CopyText(link));
            }
            Outcome::Redraw
        }
        TuiKey::Char('y') | TuiKey::Char('Y') => {
            run_action(state, 2);
            Outcome::Redraw
        }
        TuiKey::Char('x') | TuiKey::Char('X') => {
            let last = action_labels(&state.configs, texts(state.language())).len() - 1;
            run_action(state, last);
            Outcome::Redraw
        }
        // v0.9.85: trash the selected converted file (the GUI's per-row
        // Delete button — kept originals only; a trashed row is done).
        TuiKey::Char('d') | TuiKey::Char('D') | TuiKey::Delete => {
            let index = state.configs.file_sel;
            if state.configs.focus == ConfigsFocus::Files {
                let trashable = state
                    .configs
                    .files
                    .get(index)
                    .map(|file| {
                        !file.trashed
                            && matches!(
                                file.status.as_str(),
                                "converted" | "partiallyconverted"
                            )
                    })
                    .unwrap_or(false);
                if trashable {
                    state.send(CoreMsg::RunConfigsTrashFile(index));
                }
            }
            Outcome::Redraw
        }
        _ => Outcome::Ignore,
    }
}

/// v0.9.85: the Passwords sub-page keys — the list walk, the remove
/// action, the add chain (Name → Enter → Passphrase → Enter), the icon
/// ring while a draft is open, and Esc back (a draft first, the page
/// second).
fn handle_passwords_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    let t = texts(state.language());
    // The add draft owns the keyboard first.
    if let Some(mut draft) = state.configs.password_draft.clone() {
        match key {
            TuiKey::Esc => {
                state.configs.password_draft = None;
                Outcome::Redraw
            }
            TuiKey::Backspace => {
                if draft.field == 0 {
                    draft.label.pop();
                } else {
                    draft.secret.pop();
                }
                state.configs.password_draft = Some(draft);
                Outcome::Redraw
            }
            TuiKey::Tab => {
                // v0.9.85: Tab flips between the draft's two fields.
                draft.field = 1 - draft.field;
                state.configs.password_draft = Some(draft);
                Outcome::Redraw
            }
            // The icon ring rides [/] while a draft is open (a bare
            // letter would collide with typing — 'i' ate a letter of the
            // name in the field test).
            TuiKey::Char('[') | TuiKey::Char(']') => {
                let icons = sakura_netscope_core::model::PREFIX_ICONS;
                let current = icons
                    .iter()
                    .position(|icon| *icon == draft.icon)
                    .unwrap_or(0);
                let step = if matches!(key, TuiKey::Char(']')) {
                    1
                } else {
                    icons.len() - 1
                };
                draft.icon = icons[(current + step) % icons.len()].to_string();
                state.configs.password_draft = Some(draft);
                Outcome::Redraw
            }
            TuiKey::Enter => {
                if draft.field == 0 {
                    if draft.label.trim().is_empty() {
                        return Outcome::Redraw;
                    }
                    draft.field = 1;
                    state.configs.password_draft = Some(draft);
                    return Outcome::Redraw;
                }
                // Save: validate the secret, cap the list, persist.
                let secret = draft.secret.trim().to_string();
                let label = draft.label.trim().to_string();
                if !NpvPassphrase::valid_secret(&secret)
                    || (state.configs.passwords.len()
                        >= sakura_netscope_core::services::npvs_unlock::PASSPHRASE_LIST_MAX)
                {
                    state.configs.note = t.configs_passwords_invalid.to_string();
                    return Outcome::Redraw;
                }
                let entry = NpvPassphrase {
                    label,
                    icon: draft.icon.clone(),
                    secret,
                };
                state.configs.passwords.push(entry);
                state.configs.password_sel = state.configs.passwords.len() - 1;
                state.configs.password_draft = None;
                persist_passwords(state);
                Outcome::Redraw
            }
            TuiKey::Char(character) => {
                if draft.field == 0 {
                    draft.label.push(*character);
                } else {
                    draft.secret.push(*character);
                }
                state.configs.password_draft = Some(draft);
                Outcome::Redraw
            }
            _ => Outcome::Ignore,
        }
    } else {
        match key {
            TuiKey::Esc | TuiKey::Char('p') | TuiKey::Char('P') => {
                state.configs.passwords_open = false;
                Outcome::Redraw
            }
            TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
                state.configs.password_sel = state.configs.password_sel.saturating_sub(1);
                Outcome::Redraw
            }
            TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
                if state.configs.password_sel + 1 < state.configs.passwords.len() {
                    state.configs.password_sel += 1;
                }
                Outcome::Redraw
            }
            TuiKey::Char('a') | TuiKey::Char('A') | TuiKey::Enter => {
                state.configs.password_draft = Some(PasswordDraft {
                    field: 0,
                    label: String::new(),
                    secret: String::new(),
                    icon: sakura_netscope_core::model::PREFIX_ICONS[0].to_string(),
                });
                Outcome::Redraw
            }
            TuiKey::Char('d') | TuiKey::Char('D') | TuiKey::Delete => {
                if !state.configs.passwords.is_empty() {
                    let index = state
                        .configs
                        .password_sel
                        .min(state.configs.passwords.len() - 1);
                    state.configs.passwords.remove(index);
                    state.configs.password_sel =
                        state.configs.password_sel.min(state.configs.passwords.len().saturating_sub(1));
                    persist_passwords(state);
                }
                Outcome::Redraw
            }
            _ => Outcome::Ignore,
        }
    }
}

/// Persist the passphrase list through the shared owner-only writer (the
/// same path the GUI's on_passwords_change takes).
fn persist_passwords(state: &AppState) {
    let paths = sakura_netscope_core::persistence::AppPaths::discover();
    let _ = paths.save_npv_passphrases(&state.configs.passwords);
}

/// Run one action-row button by index.
fn run_action(state: &mut AppState, action: usize) {
    let t = texts(state.language());
    let labels = action_labels(&state.configs, t);
    let Some(label) = labels.get(action).copied() else {
        return;
    };
    if label == t.configs_scan_local {
        if !state.configs.busy && !state.configs.fetching {
            // v0.9.90: the bare scan-start note retired — the progress
            // island's own title says the state now («متن‌های اضاف پاک
            // شه»).
            state.send(CoreMsg::RunConfigsScan);
        }
    } else if label == t.configs_passwords {
        state.configs.passwords_open = true;
        state.configs.password_sel = 0;
        state.configs.password_draft = None;
    } else if label == t.configs_copy_all {
        if !state.configs.links.is_empty() {
            state.send(CoreMsg::RunConfigsCopyAll);
        }
    } else if label == t.configs_fetch_remote {
        if !state.configs.busy && !state.configs.fetching {
            if !state.settings_nav.prefs_loaded {
                super::settings::load_prefs(state);
            }
            state.configs.fetching = true;
            // v0.9.90: the bare fetch-start note retired — the progress
            // island's own title says the state.
            state.send(CoreMsg::RefreshVpnSourcesWithCancel);
        }
    } else if label == t.configs_cancel {
        // The flag flips at once (the GUI's own synchronous handler); the
        // running task folds on its next watcher beat.
        if let Some(flag) = &state.configs.cancel_flag {
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
            state.configs.note = t.configs_cancelled.to_string();
        }
    } else if label == t.configs_clear {
        state.configs.links.clear();
        state.configs.files.clear();
        state.configs.local = 0;
        state.configs.remote = 0;
        state.configs.files_discovered = 0;
        state.configs.files_converted = 0;
        state.configs.files_failed = 0;
        state.configs.files_locked = 0;
        state.configs.files_unsupported = 0;
        state.configs.directories = 0;
        state.configs.selected = 0;
        state.configs.top = 0;
        state.configs.file_sel = 0;
        state.configs.progress = ScanProgress::default();
        state.configs.note.clear();
        // v0.9.90: a cleared page rests the island back at Ready.
        state.configs.done = false;
    }
}

/// Keep the browser window anchored around the selected row — the window
/// is the SAME height the outputs island measured (v0.9.86: the budget
/// math lives in one shared helper so the clamp can never drift from
/// what the screen shows).
fn clamp_scroll(state: &mut AppState) {
    let total = state.configs.links.len();
    if total == 0 {
        state.configs.top = 0;
        state.configs.selected = 0;
        state.configs.link_window = 0;
        return;
    }
    let selected = state.configs.selected.min(total - 1);
    state.configs.selected = selected;
    let window = outputs_budget(state)
        .saturating_sub(outputs_fixed_rows(&state.configs))
        .max(1);
    state.configs.link_window = window;
    // The selection stays at least one row inside the window.
    if selected < state.configs.top {
        state.configs.top = selected;
    } else if selected >= state.configs.top + window {
        state.configs.top = selected + 1 - window;
    }
}
