//! The About screen and the Shortcuts list — the terminal presentation of the
//! shared utility actions (Blueprint 4.1.0 §22.17/§21.10).
//!
//! v0.9.6: the action row mirrors the GUI About page — an identity block
//! (brand, version, platform, frontends, toolkit, language) above the
//! action buttons: `Install` → `Uninstall` → `Glossary` → `Switch to
//! GUI`. The Shortcuts reference is reached through the shared
//! registry chords (`Ctrl+Shift+S`) and global Find instead of a fifth
//! button; `Switch to GUI` invokes the same persistent restart handoff as F1.
//! v0.9.95: the v0.9.93 setup LEAD is retired — the setup page is the
//! NOT-INSTALLED boot gate now, never an About entry (the report:
//! «الان یه گذینه توی about گذاشتی به اسم setup این احمقانه اس»).
//! v0.9.10: the page renders FULL-WIDTH like every other screen and closes
//! with the Diagnostics manifest — the terminal face of the GUI About
//! page's Diagnostics island, showing which optional tools are installed
//! and which are missing (`r` rechecks).
//! v0.9.12: the picture is GONE — the identity block leads with the brand
//! line (`✿ Sakura NetScope`, read from the shared catalogue's localized
//! `product_name` — «ساکورا نت‌اسکوپ» in Persian — never hardcoded) and the
//! FRAME TITLE is the product name too, so the top-left corner names the
//! program instead of saying "About". The Kitty graphics adapter that
//! placed the old icon image was retired with it.

use super::{Outcome, Screen, draw_screen_with_islands};
use crate::app::{AppState, CoreMsg};
use crate::glyphs::Glyphs;
use crate::line::Ln;
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;
use sakura_netscope_core::services::diagnostics::{ToolStatus, alternative_installed};
use sakura_netscope_core::shortcuts::app_shortcuts;

#[derive(Clone, Debug, Default)]
pub struct AboutState {
    /// 0: about · 1: Shortcuts. v0.9.93: the Install and Uninstall faces
    /// left the tab row — each is its own full page now (Screen::Install /
    /// Screen::Uninstall), opened from the action buttons.
    pub selected: usize,
    /// 0-3: the About action buttons, in row order (v0.9.95: the setup
    /// entry retired — the row is Install · Uninstall · Glossary · Switch
    /// to GUI again).
    pub focus_row: usize,
    pub note: String,
    /// v0.9.10: the cached diagnostics tool manifest — collected once on
    /// screen entry and rechecked with `r` (the GUI page's Recheck action).
    pub diagnostic_tools: Vec<ToolStatus>,
    /// v0.9.97: the install-discovery answer, refreshed on page entry and
    /// after every install/uninstall run — the GUI caches the same probe
    /// in a shell signal instead of hitting the disk on every render, so
    /// the terminal face reads THIS cache (the three-face rule below and
    /// the Enter handler both consult it).
    pub installed: bool,
    /// v0.9.108: the diagnostics island's scroll offset — j/k (and the
    /// Page/Home family) walk the manifest window when even the
    /// two-column body overflows the island's row budget. The render
    /// clamps it against the live ceiling, so a stale value can never
    /// overshoot what the screen shows.
    pub diag_offset: usize,
}

/// The About action buttons, in the row order the GUI page uses.
/// v0.9.13: the English const keeps the cross-frontend contract identity;
/// the SHOWN captions localize through the catalogue (`actions_lang`).
/// v0.9.78: the fourth button (Switch to GUI) is a FULL-BUILD action — a
/// single-frontend AppImage ships no sibling to hand off to, so its row,
/// like the GUI's switch button and the shared F1 chord, compiles out
/// entirely («این دوتا دکمه و شورتکات رو فقط برای full build میزاریم»).
/// v0.9.93: the row gains the SETUP lead — the GUI's first-run setup page
/// has its own terminal screen now; Install and Uninstall open the new
/// dedicated pages. v0.9.95: the SETUP lead is RETIRED — the setup page
/// is the NOT-INSTALLED boot gate now, never an About entry (the report:
/// «الان یه گذینه توی about گذاشتی به اسم setup این احمقانه اس»).
#[cfg(sakura_variant_both)]
const ACTIONS: [(&str, &str); 4] = [
    ("Install", "install the user-local desktop integration"),
    (
        "Uninstall",
        "remove app-owned configuration and integration files",
    ),
    ("Glossary", "open the localized product glossary"),
    (
        "Switch to GUI",
        "hand this session over to the graphical interface",
    ),
];

/// v0.9.78: the single-frontend (TUI-only) build's button row (v0.9.95:
/// three buttons — the setup entry retired with the boot gate).
#[cfg(not(sakura_variant_both))]
const ACTIONS: [(&str, &str); 3] = [
    ("Install", "install the user-local desktop integration"),
    (
        "Uninstall",
        "remove app-owned configuration and integration files",
    ),
    ("Glossary", "open the localized product glossary"),
];

/// The localized action captions, in the same row order as ACTIONS.
/// v0.9.83: the FIRST caption is computed live (the GUI's three-face
/// button): "Update" while a release waits, "Installed" while the AppImage
/// lives in a home folder, "Install" otherwise. v0.9.95: the row leads
/// with the Install face again — the setup entry retired with the boot
/// gate.
#[cfg(sakura_variant_both)]
fn actions_lang(state: &AppState, t: &sakura_netscope_core::i18n::Texts) -> [&'static str; 4] {
    [
        first_action_label(state, t),
        t.open_uninstall,
        t.nav_glossary,
        t.tui_switch_gui,
    ]
}

/// v0.9.78: the single-frontend (TUI-only) build's captions (v0.9.95:
/// three — the setup entry retired).
#[cfg(not(sakura_variant_both))]
fn actions_lang(state: &AppState, t: &sakura_netscope_core::i18n::Texts) -> [&'static str; 3] {
    [first_action_label(state, t), t.open_uninstall, t.nav_glossary]
}

/// v0.9.83: the FIRST action button's face — the same three faces the GUI
/// About page's Install button wears (a waiting update, an installed copy,
/// or a fresh install offer). v0.9.86: the waiting subject lives on the
/// shared update center (the popup's declined plan or deferred release).
fn first_action_label(state: &AppState, t: &sakura_netscope_core::i18n::Texts) -> &'static str {
    if state.update.waits() {
        t.about_button_update
    } else if state.about.installed {
        t.about_button_installed
    } else {
        t.open_install
    }
}

pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());
    let mut content: Vec<Ln> = Vec::new();

    match state.about.selected {
        1 => {
            content.push(Ln::styled(
                t.registered_shortcuts.to_uppercase(),
                theme.bold(theme.pink),
            ));
            // v0.7.0: the same shared registry the GUI lists — identical key
            // bindings, action ids and descriptions. Renderer-local gestures
            // are labelled as such instead of being omitted.
            for binding in app_shortcuts() {
                let mut row = Ln::new();
                row.push(
                    format!("{:<22}", binding.key_label()),
                    theme.bold(theme.pink),
                );
                row.push(format!("{:<44}", binding.action.describe(t)), Style::new());
                content.push(row);
            }
            let mut alias = Ln::new();
            alias.push(format!("{:<22}", "q"), theme.bold(theme.pink));
            alias.push(t.tui_quit_alias_note, Style::new());
            content.push(alias);
            content.push(Ln::new());
            content.push(Ln::styled(
                t.tui_renderer_local_note,
                Style::new().fg(theme.gray),
            ));
        }
        // v0.9.93: the Install and Uninstall TABS are gone — each is its own
        // full page now (Screen::Install / Screen::Uninstall), opened from
        // the action row's buttons.
        _ => {
            // ── The whole identity + actions block comes from one builder so
            // the Kitty icon placement math and the painted frame can never
            // drift apart.
            content.extend(about_main_content(state, cols));
        }
    }

    // v0.9.11: the diagnostics manifest rides in its OWN ISLAND below the
    // identity island — stacked under the main frame, above the shortcut
    // footer. Only the main tab carries it. v0.9.108: the island is
    // RESPONSIVE — it windows itself against the painter's own row budget
    // (scrolling when needed) and lays out in two columns on a wide
    // terminal.
    let islands: Vec<(Ln, Vec<Ln>)> = if state.about.selected == 0 {
        vec![diagnostics_island(state, cols, rows, content.len())]
    } else {
        Vec::new()
    };

    // v0.9.12: every tab's title is the product name — the main tab plain,
    // the sub-tab with its section.
    let title = match state.about.selected {
        1 => format!("{}  ·  {}", t.product_name, t.nav_shortcuts),
        _ => t.product_name.to_string(),
    };
    draw_screen_with_islands(
        &title,
        match state.about.selected {
            1 => t.tui_foot_glossary,
            // v0.9.10: `r` rechecks the diagnostics manifest (the GUI
            // page's Recheck action). v0.9.86: `u` opens the update
            // center's popup in its Checking phase (the Installed face).
            _ => t.tui_foot_about_main,
        },
        &content,
        &islands,
        false,
        cols,
        rows,
        theme,
        g,
        // v0.9.10: full-width like every other screen — the identity block
        // and the actions own the whole terminal, the diagnostics island
        // stacks below them (v0.9.11).
        true,
        t,
        Screen::About,
    )
}

/// v0.9.10: (re)collect the diagnostics tool manifest into the screen
/// state — called on About entry and by the `r` recheck key, mirroring the
/// GUI page's on-mount collection and Recheck button.
pub fn refresh_diagnostics(state: &mut AppState) {
    state.about.diagnostic_tools =
        sakura_netscope_core::services::diagnostics::collect_diagnostics();
    // v0.9.97: the install probe rides the SAME entry hook — once per
    // visit, never per render (the GUI's cached-signal rule).
    state.about.installed = sakura_netscope_core::services::updater::is_installed();
}

/// v0.9.12: the identity block rows — the brand line FIRST (the blossom
/// mark and the localized product name from the shared catalogue, never a
/// hardcoded string), the fact rows below it. v0.9.16: the Persian brand
/// line reads «✿ ساکورا نت‌اسکوپ» with the blossom on its RIGHT after the
/// RTL placement. The v0.9.8–0.9.11 Kitty graphics icon block (its
/// reserved blank cells and placement anchor) is gone: the top-left corner
/// is the frame title, which carries the same product name.
fn identity_content(state: &AppState) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let mut content: Vec<Ln> = Vec::new();
    let mut brand = Ln::new();
    let t = texts(state.language());
    brand.push(
        format!("{} {}", g.blossom, t.product_name),
        theme.bold(theme.pink),
    );
    content.push(brand);
    let version = env!("CARGO_PKG_VERSION");
    // v0.9.83: the GUI About page's Info island rows — the version, the
    // platform (OS + architecture), the frontends, the toolkit, the
    // language and the distribution (the portable AppImage answer).
    let facts = [
        (t.tui_version, version.to_string()),
        (
            t.tui_platform,
            format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH),
        ),
        (t.tui_frontends, t.tui_frontends_value.into()),
        (t.tui_toolkit, "Dioxus 0.7.10 / Ratatui 0.30.2".into()),
        (t.language_label, state.language().native_name().to_string()),
        (t.distribution, t.distribution_portable.into()),
    ];
    for (label, value) in facts {
        let mut row = Ln::new();
        row.push(format!("{:<10}", label), Style::new().fg(theme.cyan));
        row.push(&value, Style::new());
        content.push(row);
    }
    content
}

/// The complete About main-tab content: the brand line, the identity facts
/// below it and the action row (v0.9.12 — no icon block). The diagnostics
/// manifest moved to its OWN island below this frame in v0.9.11.
fn about_main_content(state: &AppState, cols: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let mut content = identity_content(state);
    // ── The action buttons — one horizontal row like the GUI's
    // `about-actions`, wrapping vertically only when too narrow.
    content.push(Ln::new());
    let t = texts(state.language());
    content.push(Ln::styled(t.tui_actions_header, theme.bold(theme.pink)));
    let buttons = action_buttons(state, theme, g);
    let button_width: usize =
        buttons.iter().map(Ln::width).sum::<usize>() + 2 * (ACTIONS.len().saturating_sub(1));
    if button_width + 4 <= cols {
        let mut row = Ln::new();
        for (index, button) in buttons.iter().enumerate() {
            if index > 0 {
                row.push("  ", Style::new());
            }
            row.push_ln(button);
        }
        content.push(row);
    } else {
        // Narrow terminal: one button per row (§22.17 wrapping).
        for button in buttons {
            content.push(button);
        }
    }
    if !state.about.note.is_empty() {
        content.push(Ln::new());
        content.push(Ln::styled(
            state.about.note.clone(),
            Style::new().fg(theme.green),
        ));
    }
    content
}

/// v0.9.11: the diagnostics manifest as its OWN ISLAND — the terminal face
/// of the GUI About page's Diagnostics island. The verdict groups render
/// in ATTENTION ORDER (v0.9.11): MISSING first, then ALTERNATIVE INSTALLED,
/// then AVAILABLE — each with a coloured group header — under a summary
/// line (`N of M tools available`, counting installed tools plus
/// covered-by-alternative ones exactly like the GUI). `r` on the About tab
/// rechecks. v0.9.108: the island is RESPONSIVE (the field report:
/// «بخش diagnostics رو کامل نشون نمیده … از جزیره اش اون محتوا بیشتره و
/// بزرگ تره و میره بیرون و چون اسکرول نداریم نمیشه بقیه ی چیزارو دید …
/// هم بهش اسکرول رو اضافه کن هم اگه صفحه جا داشت دو ردیفه نشون داده
/// بشه») — a WIDE terminal (≥ 100 columns) lays the verdict groups out in
/// TWO balanced columns (each group block stays whole), and when even the
/// two-column body overflows the island's row budget the window SCROLLS
/// (j/k, PageUp/PageDown, Home/End) with a position hint riding the
/// window's last row.
fn diagnostics_island(
    state: &AppState,
    cols: usize,
    rows: usize,
    main_rows: usize,
) -> (Ln, Vec<Ln>) {
    let theme: &TuiTheme = &state.theme;
    let t = texts(state.language());
    let title = Ln::styled(t.nav_diagnostics.to_uppercase(), theme.bold(theme.pink));
    let tools = &state.about.diagnostic_tools;
    if tools.is_empty() {
        // Not collected yet (direct render before entry): the row keeps the
        // block's shape so the layout cannot jump once it loads.
        let mut body: Vec<Ln> = Vec::new();
        body.push(Ln::styled(
            t.tui_collecting_tools,
            Style::new().fg(theme.gray),
        ));
        return (title, body);
    }
    let (head, blocks) = diagnostics_blocks(state, &t);
    let (body, _max_offset) = arrange_diagnostics_body(
        state.about.diag_offset,
        cols,
        rows,
        main_rows,
        &head,
        &blocks,
        &t,
        theme,
    );
    (title, body)
}

/// v0.9.108: the diagnostics manifest's building blocks — the summary
/// line plus one WHOLE block per verdict group (its header and its member
/// rows), in the attention order. Shared by the island painter and the
/// scroll-ceiling walk so the two can never drift apart.
fn diagnostics_blocks(
    state: &AppState,
    t: &sakura_netscope_core::i18n::Texts,
) -> (Ln, Vec<Vec<Ln>>) {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let tools = &state.about.diagnostic_tools;
    let covered = tools
        .iter()
        .filter(|tool| !tool.installed && alternative_installed(tools, tool))
        .count();
    let installed = tools.iter().filter(|tool| tool.installed).count();
    let head = Ln::styled(
        t.tui_tools_available_line
            .replacen("{}", &t.num(installed + covered), 1)
            .replacen("{}", &t.num(tools.len()), 1),
        Style::new().fg(theme.cyan),
    );
    // The three verdict groups, most-attention-first. The internal group
    // keys keep driving the membership filters; the shown headers
    // localize.
    let groups: [(&str, &str, ratatui::style::Color); 3] = [
        ("MISSING", t.tui_group_missing, theme.red),
        ("ALTERNATIVE INSTALLED", t.tui_group_alt, theme.yellow),
        ("AVAILABLE", t.tui_group_available, theme.green),
    ];
    let mut blocks: Vec<Vec<Ln>> = Vec::new();
    for (key, label, color) in groups {
        let members: Vec<&sakura_netscope_core::services::diagnostics::ToolStatus> = tools
            .iter()
            .filter(|tool| match key {
                "MISSING" => !tool.installed && !alternative_installed(tools, tool),
                "ALTERNATIVE INSTALLED" => {
                    !tool.installed && alternative_installed(tools, tool)
                }
                _ => tool.installed,
            })
            .collect();
        if members.is_empty() {
            continue;
        }
        let mut block: Vec<Ln> = Vec::new();
        let mut header = Ln::new();
        header.push(
            format!("{} · {}", label, t.num(members.len())),
            theme.bold(color),
        );
        block.push(header);
        for tool in members {
            let (glyph, verdict) = if tool.installed {
                (g.ok, t.tui_group_available)
            } else if alternative_installed(tools, tool) {
                (g.ok, t.tui_group_alt)
            } else {
                (g.bad, t.tui_group_missing)
            };
            let mut row = Ln::new();
            row.push(glyph, Style::new().fg(color));
            row.push(format!(" {:<14}", tool.name), Style::new().fg(theme.text));
            row.push(verdict, Style::new().fg(color));
            row.push(
                format!("   · {}", t.tool_purpose(tool.name)),
                Style::new().fg(theme.gray),
            );
            block.push(row);
        }
        blocks.push(block);
    }
    (head, blocks)
}

/// v0.9.108: the diagnostics island's scroll ceiling at the CURRENT
/// terminal size — the key handler clamps against this (and the render
/// clamps the same way), so the offset always matches what is on screen.
fn diagnostics_scroll_max(state: &AppState) -> usize {
    let t = texts(state.language());
    let (head, blocks) = diagnostics_blocks(state, &t);
    let main_rows = about_main_content(state, state.cols).len();
    let (_body, max_offset) = arrange_diagnostics_body(
        state.about.diag_offset,
        state.cols,
        state.rows,
        main_rows,
        &head,
        &blocks,
        &t,
        &state.theme,
    );
    max_offset
}

/// v0.9.108: arrange the diagnostics body for the terminal's width and
/// height, then window it against the island's row budget (the painter's
/// own `about_island_body_budget`). Returns the painted rows plus the
/// scroll ceiling (0 when everything fits — no offset, no hint line).
fn arrange_diagnostics_body(
    offset: usize,
    cols: usize,
    rows: usize,
    main_rows: usize,
    head: &Ln,
    blocks: &[Vec<Ln>],
    t: &sakura_netscope_core::i18n::Texts,
    theme: &TuiTheme,
) -> (Vec<Ln>, usize) {
    let full = if cols >= TWO_COLUMN_MIN_COLS {
        two_column_body(head, blocks, cols)
    } else {
        single_column_body(head, blocks)
    };
    let cap = super::about_island_body_budget(rows, main_rows).max(1);
    let total = full.len();
    if total <= cap {
        return (full, 0);
    }
    // The window: the hint line eats one row of the budget.
    let vis = cap.saturating_sub(1).max(1);
    let max_offset = total.saturating_sub(vis);
    let offset = offset.min(max_offset);
    let mut body: Vec<Ln> = full.into_iter().skip(offset).take(vis).collect();
    let hint = Ln::styled(
        t.tui_diag_scroll
            .replacen("{}", &t.num(offset + 1), 1)
            .replacen("{}", &t.num((offset + vis).min(total)), 1)
            .replacen("{}", &t.num(total), 1),
        Style::new().fg(theme.gray),
    );
    body.push(hint);
    (body, max_offset)
}

/// v0.9.108: the narrow layout — the historical single column: the
/// summary, then every block with a blank line before it.
fn single_column_body(head: &Ln, blocks: &[Vec<Ln>]) -> Vec<Ln> {
    let mut body = vec![head.clone()];
    for block in blocks {
        body.push(Ln::new());
        body.extend(block.iter().cloned());
    }
    body
}

/// v0.9.108: the wide layout — TWO balanced columns («اگه صفحه جا داشت دو
/// ردیفه نشون داده بشه»): the summary stays full-width, the group blocks
/// split at the boundary that best halves the height (a block never
/// straddles the columns), and each island row carries the left cell then
/// the right one, each truncated to its own column width.
fn two_column_body(head: &Ln, blocks: &[Vec<Ln>], cols: usize) -> Vec<Ln> {
    let mut body = vec![head.clone(), Ln::new()];
    if blocks.is_empty() {
        return body;
    }
    // The cut: the block boundary whose left/right height split is the
    // most balanced (a block plus its leading separator counts n+1).
    let block_height = |block: &Vec<Ln>| block.len() + 1;
    let total: usize = blocks.iter().map(block_height).sum();
    let mut best_cut = blocks.len();
    let mut best_diff = usize::MAX;
    let mut left = 0usize;
    for (index, block) in blocks.iter().enumerate() {
        left += block_height(block);
        let diff = left.abs_diff(total - left);
        if diff < best_diff {
            best_diff = diff;
            best_cut = index + 1;
        }
    }
    let (left_blocks, right_blocks) = blocks.split_at(best_cut);
    let left_lines = column_lines(left_blocks);
    let right_lines = column_lines(right_blocks);
    // Column geometry: the island row's inner width, halved with a gap.
    let inner = cols.saturating_sub(6).max(20);
    let col_width = inner / 2;
    let height = left_lines.len().max(right_lines.len());
    for index in 0..height {
        let mut merged = Ln::new();
        if let Some(left_row) = left_lines.get(index) {
            let mut cell = left_row.clone();
            cell.truncate(col_width);
            merged.push_ln(&cell);
        }
        merged.pad_to(col_width, None);
        merged.gap(2, None);
        if let Some(right_row) = right_lines.get(index) {
            let mut cell = right_row.clone();
            cell.truncate(col_width);
            merged.push_ln(&cell);
        }
        body.push(merged);
    }
    body
}

/// v0.9.108: one column's own rows — every block after the first opens
/// with a blank separator line (the first block rides directly under the
/// summary's blank).
fn column_lines(blocks: &[Vec<Ln>]) -> Vec<Ln> {
    let mut lines: Vec<Ln> = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        if index > 0 {
            lines.push(Ln::new());
        }
        lines.extend(block.iter().cloned());
    }
    lines
}

/// v0.9.108: the diagnostics island goes two-column at this terminal
/// width — below it the columns would be too narrow for a verdict row
/// (glyph + name + verdict + purpose), so the single column stands.
const TWO_COLUMN_MIN_COLS: usize = 100;

/// The four action buttons, each highlighted when armed (the same selected
/// treatment the GUI's focused action button gets).
fn action_buttons(state: &AppState, theme: &TuiTheme, g: &Glyphs) -> Vec<Ln> {
    let t = texts(state.language());
    actions_lang(state, t)
        .iter()
        .enumerate()
        .map(|(index, label)| {
            let armed = state.about.focus_row == index;
            let mut button = Ln::new();
            if armed {
                button.push(g.mark, Style::new().fg(theme.rose));
                button.push(format!(" [ {label} ]"), theme.bold(theme.pink));
            } else {
                button.push(format!("   {label}   "), Style::new().fg(theme.cyan));
            }
            button
        })
        .collect()
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    match state.about.selected {
        // v0.9.93: the Shortcuts sub-tab is the only remaining tab — the
        // Install and Uninstall faces are their own full pages now.
        1 => match key {
            TuiKey::Esc | TuiKey::Char('a') | TuiKey::Char('A') => {
                state.about.selected = 0;
                Outcome::Redraw
            }
            _ => Outcome::Ignore,
        },
        _ => match key {
            // The button row moves in both axes — arrows and Tab cycle the
            // buttons like the GUI's action row.
            TuiKey::Up | TuiKey::Left | TuiKey::BackTab => {
                state.about.focus_row = (state.about.focus_row + ACTIONS.len() - 1) % ACTIONS.len();
                Outcome::Redraw
            }
            TuiKey::Down | TuiKey::Right | TuiKey::Tab => {
                state.about.focus_row = (state.about.focus_row + 1) % ACTIONS.len();
                Outcome::Redraw
            }
            // v0.9.108: the diagnostics island scrolls — j/k (and the
            // Page/Home family) walk the manifest window when it overflows
            // the island's row budget; the arrows keep driving the action
            // buttons, exactly like the Diagnostics screen's own keys.
            TuiKey::Char('j') | TuiKey::Char('J') | TuiKey::PageDown => {
                let max = diagnostics_scroll_max(state);
                state.about.diag_offset = (state.about.diag_offset + 1).min(max);
                Outcome::Redraw
            }
            TuiKey::Char('k') | TuiKey::Char('K') | TuiKey::PageUp => {
                let max = diagnostics_scroll_max(state);
                state.about.diag_offset = state.about.diag_offset.saturating_sub(1).min(max);
                Outcome::Redraw
            }
            TuiKey::Home => {
                state.about.diag_offset = 0;
                Outcome::Redraw
            }
            TuiKey::End => {
                state.about.diag_offset = diagnostics_scroll_max(state);
                Outcome::Redraw
            }
            // v0.9.10: recheck the diagnostics manifest — the GUI page's
            // Recheck action. v0.9.108: the scroll window resets too (the
            // manifest may have grown or shrunk).
            TuiKey::Char('r') | TuiKey::Char('R') => {
                refresh_diagnostics(state);
                state.about.diag_offset = 0;
                let t = texts(state.language());
                let available = state
                    .about
                    .diagnostic_tools
                    .iter()
                    .filter(|tool| tool.installed)
                    .count()
                    + state
                        .about
                        .diagnostic_tools
                        .iter()
                        .filter(|tool| {
                            !tool.installed
                                && alternative_installed(&state.about.diagnostic_tools, tool)
                        })
                        .count();
                state.about.note = t
                    .tui_note_rechecked
                    .replacen("{}", &t.num(available), 1)
                    .replacen("{}", &t.num(state.about.diagnostic_tools.len()), 1);
                Outcome::Redraw
            }
            // v0.9.83: `u` asks GitHub for a newer release — the GUI About
            // page's Installed face action (the update center's check).
            // v0.9.86: the check opens the update POPUP (the GUI opens the
            // same dialog).
            TuiKey::Char('u') | TuiKey::Char('U') => {
                if !state.update.busy() {
                    send_update_check(state);
                }
                Outcome::Redraw
            }
            TuiKey::Enter => match state.about.focus_row {
                // v0.9.83→v0.9.86: the Install button's three faces — a
                // waiting update opens the POPUP's offer (the GUI's
                // Update face), an installed copy runs the check (the
                // popup's Checking phase), a fresh install opens the
                // dedicated Install page.
                0 => {
                    if state.update.waits() {
                        state.update.notes_offset = 0;
                        state.update.phase = crate::screens::update::UpdatePopupPhase::Offer;
                        Outcome::Redraw
                    } else if state.about.installed {
                        send_update_check(state);
                        Outcome::Redraw
                    } else {
                        Outcome::Go(Screen::Install)
                    }
                }
                // v0.9.93: the dedicated Uninstall page — the GUI's own
                // full page.
                1 => Outcome::Go(Screen::Uninstall),
                2 => {
                    state.screen = Screen::Glossary;
                    state.glossary.offset = 0;
                    Outcome::Redraw
                }
                // The last action runs the SAME restart-based switch as
                // F1: flip the saved default, spawn the launcher, quit; the
                // app reopens in the graphical interface on its home screen.
                // v0.9.78: in a single-frontend build the row itself is
                // compiled out, so this arm can never fire — it stays
                // inert and the key falls through untouched.
                _ => {
                    state.send(CoreMsg::SwitchFrontend);
                    Outcome::Redraw
                }
            },
            TuiKey::Esc | TuiKey::Char('a') | TuiKey::Char('A') => Outcome::Back,
            _ => Outcome::Ignore,
        },
    }
}

/// v0.9.86: post the update-check message — the POPUP opens its Checking
/// phase while the request flies (the busy phase explains itself).
fn send_update_check(state: &mut AppState) {
    state.send(CoreMsg::RunUpdateCheck { silent: false });
}

