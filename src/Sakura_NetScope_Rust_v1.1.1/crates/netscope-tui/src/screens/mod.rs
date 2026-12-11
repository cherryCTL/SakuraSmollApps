//! TUI screens: the terminal-native presentations of the shared Core
//! features. Every screen keeps only transient view state (selection,
//! scroll, focus); all domain data comes from the Core snapshots.

pub mod about;
pub mod configs;
pub mod details;
pub mod diag;
pub mod find;
pub mod glossary;
pub mod install;
pub mod mirrors;
pub mod settings;
pub mod setup;
pub mod speedtest;
pub mod ssh;
pub mod traffic;
pub mod uninstall;
pub mod update;

use crate::glyphs::Glyphs;
use crate::line::{Ln, box_bottom, box_row, box_top};
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::Texts;

/// Which logical screen is active.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Dashboard,
    Configs,
    Details,
    Diagnostics,
    Settings,
    Glossary,
    Shortcuts,
    About,
    Find,
    TrafficWatch,
    SpeedTest,
    Ssh,
    Mirrors,
    /// v0.9.93: the in-app SETUP page — the terminal twin of the GUI's
    /// first-run RequirementsScreen (the requirements columns, the SHARED
    /// choices only, the install/start actions).
    Setup,
    /// v0.9.93: the dedicated INSTALL page — the GUI install dialog's own
    /// checkbox family as its own screen (copy/folder, entry, shortcut,
    /// PATH, tidy-up, the update interval).
    Install,
    /// v0.9.93: the dedicated UNINSTALL page — the GUI Uninstall page's
    /// terminal twin (per-item selection, sizes, the backup switch).
    Uninstall,
}

/// The compact, layout-stable destination token used by the navigation
/// shortcut map — v0.9.13: localized through the shared catalogue so the
/// CTRL footer speaks the interface language (technical identifiers like
/// `ssh` stay as-is).
fn short_label(page: sakura_netscope_core::AppPage, t: &Texts) -> &'static str {
    use sakura_netscope_core::AppPage;
    match page {
        AppPage::Dashboard => t.tui_nav_dashboard,
        AppPage::Configs => t.tui_nav_configs,
        AppPage::Mirrors => t.tui_nav_mirrors,
        AppPage::SpeedTest => t.tui_nav_speedtest,
        AppPage::TrafficWatch => t.tui_nav_traffic,
        AppPage::SshControl => t.tui_nav_ssh,
        AppPage::Settings => t.tui_nav_settings,
        AppPage::About => t.tui_nav_about,
        _ => "page",
    }
}

/// The active-screen highlight for the navigation map — v0.9.87: the map
/// rides at the TOP of every frame now, and the page the user is on wears
/// braces around its name (`{dashboard}`) in the strong accent while the
/// other names keep the theme's label colour. `None` (the pre-app
/// bootstrap screens) highlights nothing; the Find screen highlights the
/// lead `find` word instead.
fn screen_page(screen: Screen) -> Option<sakura_netscope_core::AppPage> {
    use sakura_netscope_core::AppPage;
    Some(match screen {
        Screen::Dashboard => AppPage::Dashboard,
        Screen::Configs => AppPage::Configs,
        Screen::Mirrors => AppPage::Mirrors,
        Screen::SpeedTest => AppPage::SpeedTest,
        Screen::TrafficWatch => AppPage::TrafficWatch,
        Screen::Ssh => AppPage::SshControl,
        Screen::Settings => AppPage::Settings,
        // The shortcuts reference is the About page's own sub-tab.
        Screen::About | Screen::Shortcuts => AppPage::About,
        // v0.9.93: the uninstall page maps to its canonical page id; the
        // setup and install pages are TUI-side destinations that never
        // ride the shared sidebar map.
        Screen::Uninstall => AppPage::Uninstall,
        _ => return None,
    })
}

/// v0.9.8→v0.9.89: the persistent navigation shortcut map — ONE content
/// row inside its OWN island (the shared `tabs` island that opens every
/// frame):
///
/// ```text
/// CTRL + 1 dashboard ~ 2 mirrors ~ 3 configs ~ … ~ f find
/// ```
///
/// v0.9.89 («CTRL رو اول بذار تا کاربر بفهمه ترکیبشه»): the chord
/// family LEADS the row ONCE — a single `CTRL +` before the first
/// destination says that every key after it (the digits, the trailing
/// `f`) is a CTRL combo, and the separator became `~` so the row reads
/// as one chord family instead of an ordinary dot list.
/// v0.9.88 («ctrl + f find رو بزار آخر بعد از 7 setting»): the page
/// destinations lead with their digits and the global find chord
/// (`Ctrl+F`) closes the END of the row — every chord is still
/// advertised in one place. The map is generated from the shared
/// canonical `sidebar_pages()` registry (the exact order and digits the
/// GUI sidebar uses).
/// v0.9.88 («توی اندازه های کوچیک هم دیده میشه … 1 dashboard میشه 1
/// dash»): at small widths every page name ABBREVIATES so the
/// destinations stay readable — the full words come first, the
/// abbreviations take over when the full row cannot fit, and only then
/// do trailing entries give way behind an ASCII-safe ellipsis (an entry
/// is always dropped whole, never half-cut).
/// The ACTIVE page's name wears braces (`{dashboard}`) — the plain
/// twin of the styled island's highlight, so the row math can never
/// drift between the two builders.

// The shared layout's span kinds (below).

/// The span kinds the map's pieces carry — the plain twin maps them to
/// bare text, the styled island to the theme's colours, so the two
/// builders share ONE layout implementation and can never drift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NavKind {
    /// The separators and the ellipsis — the theme's muted gray.
    Muted,
    /// A page name — the theme's label colour (cyan).
    Label,
    /// The chords (the digits, `CTRL + f`) and the ACTIVE page's braced
    /// name — the theme's bold accent.
    Accent,
}

/// v0.9.88: one page's token at the two width levels — the full word
/// and its abbreviation («1 dashboard میشه 1 dash»). `ssh` is its own
/// abbreviation at both levels.
fn nav_page_token(
    page: sakura_netscope_core::AppPage,
    t: &Texts,
    abbreviated: bool,
) -> &'static str {
    use sakura_netscope_core::AppPage;
    if !abbreviated {
        return short_label(page, t);
    }
    match page {
        AppPage::Dashboard => t.tui_nav_dash,
        AppPage::Mirrors => t.tui_nav_mirr,
        AppPage::Configs => t.tui_nav_cfg,
        AppPage::SpeedTest => t.tui_nav_speed,
        AppPage::TrafficWatch => t.tui_nav_traf,
        AppPage::SshControl => t.tui_nav_ssh,
        AppPage::Settings => t.tui_nav_set,
        AppPage::About => t.tui_nav_abt,
        // The non-sidebar pages (Diagnostics, Glossary, Shortcuts,
        // Uninstall) never ride the map — `sidebar_pages()` is the only
        // source — but the token stays total over `AppPage` exactly like
        // `short_label`'s own catch-all.
        _ => short_label(page, t),
    }
}

/// One candidate layout of the map's content row: the first `take`
/// destinations at `abbreviated` level, the find chord pinned at the
/// END. A candidate that cuts destinations carries the ASCII-safe
/// ellipsis after the last one kept.
struct NavCandidate {
    pieces: Vec<(String, NavKind)>,
    /// How many destinations survive.
    take: usize,
}

impl NavCandidate {
    fn width(&self) -> usize {
        self.pieces
            .iter()
            .map(|(text, _)| text.chars().count())
            .sum()
    }

    /// The plain-text twin — exactly what the styled island renders.
    fn plain(&self) -> String {
        self.pieces.iter().map(|(text, _)| text.as_str()).collect()
    }
}

/// Build one candidate: the leading `CTRL +` chord family, `take`
/// destinations joined with the `~` separator, the ellipsis only when
/// entries were cut, then the `f find` chord closing the row.
fn nav_candidate(
    take: usize,
    abbreviated: bool,
    t: &Texts,
    active: Screen,
) -> NavCandidate {
    let pages = sakura_netscope_core::shortcuts::sidebar_pages();
    let find_active = active == Screen::Find;
    let find_word = if find_active {
        format!("{{{}}}", t.tui_nav_find)
    } else {
        t.tui_nav_find.to_string()
    };
    let mut pieces: Vec<(String, NavKind)> = Vec::new();
    // v0.9.89: the chord family LEADS the row once — every key that
    // follows (the digits, the `f`) is a CTRL combo.
    pieces.push(("CTRL + ".to_string(), NavKind::Accent));
    for (index, page) in pages.iter().enumerate().take(take) {
        let label = nav_page_token(*page, t, abbreviated);
        let is_active = screen_page(active) == Some(*page);
        if index > 0 {
            pieces.push((" ~ ".to_string(), NavKind::Muted));
        }
        pieces.push((t.num(index + 1), NavKind::Accent));
        pieces.push((" ".to_string(), NavKind::Muted));
        if is_active {
            pieces.push((format!("{{{label}}}"), NavKind::Accent));
        } else {
            pieces.push((label.to_string(), NavKind::Label));
        }
    }
    // The ellipsis lands only when destinations were cut AND at least one
    // destination survives (a bare `CTRL + ... ~ f find` says nothing).
    if take > 0 && take < pages.len() {
        pieces.push((" ...".to_string(), NavKind::Muted));
    }
    // v0.9.88: the find chord rides the END — the destinations lead.
    if take > 0 {
        pieces.push((" ~ ".to_string(), NavKind::Muted));
    }
    pieces.push(("f".to_string(), NavKind::Accent));
    pieces.push((" ".to_string(), NavKind::Muted));
    pieces.push((
        find_word,
        if find_active {
            NavKind::Accent
        } else {
            NavKind::Label
        },
    ));
    NavCandidate { pieces, take }
}

/// The map's content row at `cols`: BOTH width levels are measured and
/// the one that keeps MORE destinations wins (full words win the tie),
/// so a narrower terminal ABBREVIATES instead of hiding entries behind
/// the ellipsis — «تا دیده بشه».
fn nav_best_candidate(cols: usize, t: &Texts, active: Screen) -> NavCandidate {
    let budget = cols.saturating_sub(4);
    let pages = sakura_netscope_core::shortcuts::sidebar_pages();
    let pick = |abbreviated: bool| -> NavCandidate {
        for take in (0..=pages.len()).rev() {
            let candidate = nav_candidate(take, abbreviated, t, active);
            if candidate.width() <= budget {
                return candidate;
            }
        }
        // A floor below every budget: the chord family alone.
        nav_candidate(0, abbreviated, t, active)
    };
    let full = pick(false);
    let short = pick(true);
    if short.take > full.take {
        short
    } else {
        full
    }
}

/// The plain-text content row — the layout twin the tests share with
/// the styled island (published so the test suite and any outside
/// verifier can read the exact row the island renders).
pub fn nav_map_line(cols: usize, t: &Texts, active: Screen) -> String {
    nav_best_candidate(cols, t, active).plain()
}

/// v0.9.8→v0.9.89: the navigation shortcut map as its OWN ISLAND at the
/// TOP of every frame — «اینا میاد توی جزیره ی خودشون» — titled `tabs`
/// (v0.9.89: «اسم گلوبال شورتکاتس رو بزار tabs»), the content row
/// CENTERED inside («وسط اون جزیره ی خودشون بزرای وسط چین بشن»),
/// exactly like every other island's chrome:
///
/// ```text
/// ┌─ tabs ───────────────────────────────────────────────────────┐
/// │   CTRL + 1 {dashboard} ~ 2 mirrors ~ … ~ 8 about ~ f find     │
/// └───────────────────────────────────────────────────────────────┘
/// ```
///
/// The ACTIVE page's name wears braces (`{dashboard}`) in the bold
/// accent; the other names carry the theme's label colour (cyan) so
/// they read apart from every screen's gray contextual footer row
/// while staying inside the theme; the chords (the `CTRL +` family,
/// the digits, the `f`) keep the bold accent they always had. v0.9.88:
/// the page names abbreviate at small widths so every destination
/// stays visible.
pub fn nav_shortcut_rows(
    cols: usize,
    theme: &TuiTheme,
    g: &Glyphs,
    t: &Texts,
    active: Screen,
) -> Vec<Ln> {
    let w = cols;
    // The island's title: `tabs`.
    let mut title = Ln::new();
    title.push(t.tui_nav_tabs, theme.bold(theme.pink));
    // The centered content row: the leading gap centres the row inside
    // the island's inner width (box_row's own fit pads the tail).
    let candidate = nav_best_candidate(w, t, active);
    let inner = w.saturating_sub(4);
    let mut content = Ln::new();
    content.gap(inner.saturating_sub(candidate.width()) / 2, None);
    for (text, kind) in &candidate.pieces {
        let style = match kind {
            NavKind::Muted => Style::new().fg(theme.gray),
            NavKind::Label => Style::new().fg(theme.cyan),
            NavKind::Accent => theme.bold(theme.pink),
        };
        content.push(text.as_str(), style);
    }
    vec![
        box_top(w, &title, theme, g, theme.pink),
        box_row(w, &content, theme, g, theme.pink),
        box_bottom(w, g, theme.pink),
    ]
}

/// The navigation island's whole row budget — the chrome (the top edge,
/// the one content row, the bottom edge). Three rows at EVERY width and
/// glyph mode: the abbreviation ladder swaps words inside the same row,
/// so the count never moves. v0.9.83: the map was ONE bare row; v0.9.88
/// owns its island.
pub const NAV_ISLAND_ROWS: usize = 3;

/// How many terminal rows the navigation island occupies at `cols` —
/// the row budget every screen's layout math must reserve for it.
pub fn nav_row_count(_cols: usize, _t: &Texts) -> usize {
    NAV_ISLAND_ROWS
}

// ── v0.9.89: the per-screen shortcut island ────────────────────────────

/// The foot island's whole row budget — its chrome (the top edge, the
/// ONE content row, the bottom edge). Every screen's own shortcuts ride
/// EXACTLY one line («شورتکات‌های هر تب توی یه خط جا بشه بیشتر نگیره»)
/// at every width: trailing pairs give way behind the ellipsis instead
/// of wrapping.
pub const FOOT_ISLAND_ROWS: usize = 3;

/// One parsed footer pair — the key chord (`Tab`, `Up/Down`, `b`) and
/// its action word (`panels`, `select`, `backup on/off`).
struct FootItem {
    chord: String,
    desc: String,
}

/// Split one footer row into its chord/action pairs — the row's own
/// `·` or triple-space separators become `~` in the island, and each
/// pair splits at the leading key-like tokens (`Tab panels` →
/// `Tab` + `panels`; `Esc / t back` → `Esc / t` + `back`).
fn foot_items(foot: &str) -> Vec<FootItem> {
    // The separators the catalogue rows use: ` · ` or runs of 3+ spaces —
    // a character scan, so the single spaces INSIDE a pair survive.
    let chars: Vec<char> = foot.chars().collect();
    let mut raw: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] == ' ' {
            let mut run = 0usize;
            while index + run < chars.len() && chars[index + run] == ' ' {
                run += 1;
            }
            // ` · ` — the space run, the dot, then the space after it.
            let dot_sep = run < 3
                && chars.get(index + run) == Some(&'·')
                && chars.get(index + run + 1) == Some(&' ');
            if (run >= 3 || dot_sep) && !current.is_empty() {
                raw.push(std::mem::take(&mut current));
                index += if dot_sep { run + 2 } else { run };
            } else {
                for _ in 0..run {
                    current.push(' ');
                }
                index += run;
            }
        } else {
            current.push(chars[index]);
            index += 1;
        }
    }
    if !current.is_empty() {
        raw.push(current);
    }
    // Each item: the leading key-like tokens are the chord, the rest is
    // the action.
    raw.into_iter()
        .map(|item| {
            let tokens: Vec<&str> = item.split(' ').collect();
            let mut split = 0usize;
            for token in &tokens {
                if is_key_token(token) {
                    split += 1;
                } else {
                    break;
                }
            }
            FootItem {
                chord: tokens[..split].join(" "),
                desc: tokens[split..].join(" "),
            }
        })
        .collect()
}

/// A token belongs to a key chord: a single character (`f`, `m`, `/`),
/// a bracket pair (`[ ]`, `[/]`), a colon-marked word (`b:`, `Esc:`)
/// or one of the multi-word key names the footers use.
fn is_key_token(token: &str) -> bool {
    if token.chars().count() == 1 {
        return true;
    }
    if token.starts_with('[') || token.ends_with(']') {
        return true;
    }
    if token.ends_with(':') {
        return true;
    }
    matches!(
        token,
        "Tab" | "Enter" | "Esc" | "Esc/h" | "Esc/q" | "Space" | "Any" | "Up/Down"
            | "PgUp/PgDn" | "Left/Right" | "Up/Down/Left/Right" | "Tab/L-R" | "←/→"
            | "↑/↓" | "+/-"
    )
}

/// v0.9.89→v0.9.90: the page's OWN contextual shortcuts as their own
/// island closing every frame. v0.9.90 («اندازه‌ی خود جزیره دقیقا مثل
/// جزیره‌ی tabs کن … جزیره باید یه اندازه بمونه ولی آیتم‌های داخلش
/// وسط‌چین اندازشون عوض شه»): the island is the FULL-WIDTH twin of the
/// tabs island that opens the frame — ONE fixed size at every width (the
/// terminal's own width), titled `tab shortcuts`, the pairs CENTERED
/// inside it:
///
/// ```text
/// ┌─ tab shortcuts ────────────────────────────────────────────────────┐
/// │    Tab area ~ ←/→ tool ~ ↑/↓ list ~ y copy all ~ d delete ~ …      │
/// └──────────────────────────────────────────────────────────────────────┘
/// ```
///
/// The pairs carry the tabs island's own theme — the chords the bold
/// accent, the action words the label colour, the `~` separators the
/// muted gray. ONE content row at every width: pairs that cannot fit
/// give way behind the ellipsis exactly like the tabs map's own ladder,
/// never a second line, so the island's size never moves — only its
/// contents adapt («آیتم‌ها اندازشون عوض شه بسته به اینکه جا میشن یا نه»).
pub fn foot_island(
    cols: usize,
    theme: &TuiTheme,
    g: &Glyphs,
    t: &Texts,
    foot: &str,
) -> Vec<Ln> {
    let items = foot_items(foot);
    // The joined width of the first `take` pairs plus the ` ~ `
    // separators, and the trailing ` ~ ...` when pairs were cut — the
    // exact width the rendered row carries.
    let measure = |take: usize| -> usize {
        let pairs: usize = items
            .iter()
            .take(take)
            .map(|item| {
                if item.chord.is_empty() {
                    item.desc.chars().count()
                } else {
                    item.chord.chars().count() + 1 + item.desc.chars().count()
                }
            })
            .sum();
        pairs + 3 * take.saturating_sub(1) + if take < items.len() { 6 } else { 0 }
    };
    // v0.9.90: the island keeps the tabs island's OWN size — the full
    // terminal width, never a hug of its content; the ladder decides how
    // many pairs live inside, the centering gap keeps them mid-island.
    let w = cols.max(40);
    let inner = w.saturating_sub(4);
    // The ladder: keep as many pairs as the island's inner width holds,
    // never less than one (box_row's fit clips a hopeless floor).
    let mut take = items.len();
    while take > 1 && measure(take) > inner {
        take -= 1;
    }
    let mut content = Ln::new();
    content.gap(inner.saturating_sub(measure(take)) / 2, None);
    for (index, item) in items.iter().enumerate().take(take) {
        if index > 0 {
            content.push(" ~ ", Style::new().fg(theme.gray));
        }
        if item.chord.is_empty() {
            content.push(&item.desc, Style::new().fg(theme.gray));
        } else {
            content.push(&item.chord, theme.bold(theme.pink));
            content.push(" ", Style::new().fg(theme.gray));
            content.push(&item.desc, Style::new().fg(theme.cyan));
        }
    }
    if take < items.len() {
        content.push(" ~ ...", Style::new().fg(theme.gray));
    }
    let mut title = Ln::new();
    title.push(t.tui_tab_shortcuts, theme.bold(theme.pink));
    vec![
        box_top(w, &title, theme, g, theme.pink),
        box_row(w, &content, theme, g, theme.pink),
        box_bottom(w, g, theme.pink),
    ]
}

/// What a screen asks the event loop to do after handling a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing changed.
    Ignore,
    /// State changed — redraw.
    Redraw,
    /// Leave this screen and return to the dashboard.
    Back,
    /// Leave this screen and jump to another screen.
    Go(Screen),
    /// Quit the whole application.
    Quit,
}

/// v0.9.7: the measurable geometry of a `draw_screen` frame — extracted so
/// callers that need to know WHERE the content landed (the About screen's
/// Kitty icon block) compute the exact same layout the painter used.
pub struct ScreenGeometry {
    /// The frame's outer width in cells.
    pub width: usize,
    /// The terminal row the first content row lands on.
    pub content_y: usize,
    /// The terminal column the content's first cell lands on.
    pub content_x: usize,
}

/// Resolve the frame geometry for given content metrics. Mirrors the
/// branching inside `draw_screen` exactly. v0.9.87: the navigation map
/// sits at the TOP of every frame, so a centred frame's content starts one
/// row lower (the map's own row is reserved above the top padding).
pub fn screen_geometry(
    cols: usize,
    rows: usize,
    content_len: usize,
    maxline: usize,
    full_requested: bool,
) -> ScreenGeometry {
    let full = full_requested || content_len >= rows / 2 || maxline > 100;
    if full {
        return ScreenGeometry {
            width: cols.max(40),
            content_y: 1,
            content_x: 2,
        };
    }
    let width = (maxline + 4).clamp(40, 110).min(cols.max(40));
    // v0.9.8→v0.9.89: the navigation ISLAND sits ABOVE the frame (three
    // rows — its chrome) and the screen's own shortcut ISLAND sits
    // below it (three rows too) — the centring math reserves their
    // exact height, the same budget `draw_screen` paints with.
    let footer = nav_row_count(cols, &sakura_netscope_core::i18n::EN) + FOOT_ISLAND_ROWS;
    let top = (rows.saturating_sub(content_len + 2 + footer)) / 2;
    let padx = (cols.saturating_sub(width)) / 2;
    ScreenGeometry {
        width,
        content_y: 1 + top + 1,
        content_x: padx + 2,
    }
}

/// The generic responsive frame — the `draw_screen` port. Small screens are
/// centred; long/list screens use the full terminal width. v0.9.10: every
/// screen closes with its own contextual footer row. v0.9.87: the shared
/// navigation map moved to the TOP of every frame — the map opens the
/// frame, the screen's own contextual row keeps the bottom line, exactly
/// like every other screen. v0.9.89: that contextual row became its OWN
/// small centered island (`foot_island`).
///
/// ```text
/// ┌─ tabs ────────────────────────────────────────────────────────┐
/// │   CTRL + 1 {dashboard} ~ 2 mirrors ~ … ~ 8 about ~ f find       │
/// └─────────────────────────────────────────────────────────────┘
/// … the screen's content …
///              ┌─ mirrors ─────────────────────────────────────────┐
///              │ Space test mirrors ~ ↑/↓ scroll ~ Esc / t back    │
///              └───────────────────────────────────────────────────┘
/// ```
pub fn draw_screen(
    title: &str,
    foot: &str,
    content: &[Ln],
    cols: usize,
    rows: usize,
    theme: &TuiTheme,
    g: &Glyphs,
    full: bool,
    t: &Texts,
    active: Screen,
) -> Vec<Ln> {
    draw_screen_with_islands(
        title, foot, content, &[], false, cols, rows, theme, g, full, t, active,
    )
}

/// v0.9.108: the row budget the About page's diagnostics island may show —
/// the exact slice of the sandwich `draw_screen_with_islands` gives the ONE
/// stacked island of a full-layout page (the shared `body_total` minus the
/// main frame's own share), shared so the About screen can window and
/// SCROLL its manifest against the same number the painter caps it at (the
/// field report: «از جزیره اش اون محتوا بیشتره و بزرگ تره و میره بیرون و
/// چون اسکرول نداریم نمیشه بقیه ی چیزارو دید»). Mirrors the painter's
/// own arithmetic for `full = true`, one island, `pin_bottom = false` —
/// the About page's exact shape.
pub fn about_island_body_budget(rows: usize, main_content_len: usize) -> usize {
    let body_total = rows.saturating_sub(NAV_ISLAND_ROWS + FOOT_ISLAND_ROWS + 2 + 2);
    let main_budget = main_content_len.min(body_total / 2).max(1);
    body_total.saturating_sub(main_budget).max(1)
}

/// v0.9.11: `draw_screen` plus SEPARATE ISLANDS below the main frame —
/// `(title, body)` pairs boxed with the same Island chrome. Two placements:
///
/// * `pin_bottom` — the islands sit directly above the screen's
///   contextual footer row and the MAIN island stretches to eat the
///   remaining rows (the Configs page's stats island under its links
///   browser).
/// * stacked (`pin_bottom = false`) — the main island fits its content, the
///   islands follow right below it and the slack pads the bottom (the About
///   page's diagnostics island under the identity block).
///
/// A blank line separates the main island and every island from its
/// neighbour, exactly like the hand-stacked reference layouts. v0.9.87: the
/// navigation map opens the frame at the TOP (see `draw_screen`).
pub fn draw_screen_with_islands(
    title: &str,
    foot: &str,
    content: &[Ln],
    islands: &[(Ln, Vec<Ln>)],
    pin_bottom: bool,
    cols: usize,
    rows: usize,
    theme: &TuiTheme,
    g: &Glyphs,
    full: bool,
    t: &Texts,
    active: Screen,
) -> Vec<Ln> {
    // v0.9.87→v0.9.90: the persistent navigation map OPENS the frame —
    // its island at the very top; the screen's own shortcut ISLAND
    // closes it at the bottom. `frame_len` carries BOTH shortcut areas'
    // budgets.
    let nav = nav_shortcut_rows(cols, theme, g, t, active);
    let foot_block = foot_island(cols, theme, g, t, foot);
    let frame_len = nav.len() + foot_block.len();

    let maxline = content.iter().map(Ln::width).max().unwrap_or(0);
    let mut full = full || content.len() >= rows / 2 || maxline > 100;
    // v0.9.90: the SANDWICH guard — a centred frame whose own box plus
    // its islands cannot close between the two shortcut islands
    // promotes to the full layout, which clips body rows and keeps
    // every edge above the foot island («محتوا باید بین این دو تا
    // شورتکات ساندویچ بشه»). v0.9.91: the islands touch the frame and
    // each other edge-to-edge (the dashboard's own spacing — no blank
    // separator rows).
    let centered_boxh = content.len() + 2
        + islands
            .iter()
            .map(|(_, body)| body.len() + 2)
            .sum::<usize>();
    if !full && frame_len + centered_boxh > rows {
        full = true;
    }
    let w = if full {
        cols.max(40)
    } else {
        (maxline + 4).clamp(40, 110).min(cols.max(40))
    };

    // v0.9.90: the island bodies are capped so the WHOLE page closes
    // above the foot island — the sandwich rule. The full layout splits
    // the body rows between the main frame and the island block (the
    // main frame keeps at least half of what it wants, or everything it
    // has when its content is short); a centred layout keeps its
    // islands whole (the guard above already promoted anything tight).
    let body_total = rows.saturating_sub(frame_len + 2 + islands.len() * 2);
    let main_body_budget = if full {
        if islands.is_empty() {
            body_total
        } else {
            content.len().min(body_total / 2).max(1)
        }
    } else {
        content.len()
    };
    let mut island_room = body_total.saturating_sub(main_body_budget);
    let boxed_islands: Vec<Vec<Ln>> = islands
        .iter()
        .map(|(island_title, body)| {
            let take = if full {
                body.len().min(island_room.max(1))
            } else {
                body.len()
            };
            if full {
                island_room = island_room.saturating_sub(take);
            }
            let mut frame = vec![box_top(cols.max(40), island_title, theme, g, theme.pink)];
            for row in body.iter().take(take) {
                frame.push(box_row(cols.max(40), row, theme, g, theme.pink));
            }
            frame.push(box_bottom(cols.max(40), g, theme.pink));
            frame
        })
        .collect();
    let islands_h: usize = boxed_islands.iter().map(Vec::len).sum::<usize>();

    let mut frame_title = Ln::new();
    frame_title.push(format!("{} {title}", g.blossom), Style::new());
    let mut out: Vec<Ln> = Vec::new();
    let mut framed: Vec<Ln> = vec![box_top(w, &frame_title, theme, g, theme.pink)];
    if full {
        // v0.9.90: the body budget reserves the frame's OWN bottom edge
        // (top + body + bottom + the island block = exactly the rows
        // between the two shortcut islands) — the final truncate can
        // never cut the frame's closing edge again.
        let body_limit = main_body_budget;
        for row in content.iter().take(body_limit) {
            framed.push(box_row(w, row, theme, g, theme.pink));
        }
        let frame_target = if pin_bottom {
            // The main island stretches: everything between the content and
            // the island block is blank Island rows. The budget reserves
            // the frame's OWN bottom edge too (`+1`) so the final truncate
            // can never cut it off (v0.9.89: the frame always closes).
            rows.saturating_sub(frame_len + islands_h + 1)
        } else {
            // The main island fits its content; the slack moves below the
            // islands. Same bottom-edge reservation.
            (framed.len() + 1).min(rows.saturating_sub(frame_len + islands_h + 1))
        };
        while framed.len() < frame_target {
            framed.push(box_row(w, &Ln::new(), theme, g, theme.pink));
        }
        framed.push(box_bottom(w, g, theme.pink));
        out.extend(framed);
        // v0.9.91: the islands close DIRECTLY under the frame — the
        // dashboard's own spacing (no blank separator rows).
        for island in &boxed_islands {
            out.extend(island.iter().cloned());
        }
        if !pin_bottom {
            while out.len() < rows.saturating_sub(frame_len) {
                out.push(Ln::new());
            }
        }
        // A very tall island block on a short terminal clips from the
        // bottom — the footer island always keeps its place
        // (v0.9.11). `frame_len` already carries BOTH islands' budgets
        // (the nav above, the foot below).
        out.truncate(rows.saturating_sub(frame_len));
        // v0.9.87: the map first, the screen's own island last.
        let mut with_nav = nav;
        with_nav.extend(out);
        out = with_nav;
        out.extend(foot_block);
    } else {
        for row in content {
            framed.push(box_row(w, row, theme, g, theme.pink));
        }
        framed.push(box_bottom(w, g, theme.pink));
        let boxh = framed.len() + islands_h;
        // v0.9.90: the centring math reserves BOTH shortcut islands'
        // whole chrome (the tabs island above, the foot island below) —
        // the frame centers inside what truly remains.
        let top = rows.saturating_sub(frame_len + boxh) / 2;
        let padx = (cols.saturating_sub(w)) / 2;
        out.extend(nav);
        for _ in 0..top {
            out.push(Ln::new());
        }
        for row in framed {
            let mut padded = Ln::new();
            padded.gap(padx, None);
            padded.push_ln(&row);
            out.push(padded);
        }
        // v0.9.11: the islands ride under the centred frame too (padded
        // like the frame itself, edge-to-edge — v0.9.91).
        for island in &boxed_islands {
            for row in island {
                let mut padded = Ln::new();
                padded.gap(padx, None);
                padded.push_ln(row);
                out.push(padded);
            }
        }
        // v0.9.90: the centered layout CLOSES like every other — the
        // slack pads BELOW the content (the frame stays visually
        // centered between the two shortcut islands) and the foot
        // island owns the terminal's very last rows, exactly like the
        // full layout («محتوا بین این دو تا ساندویچ بشه» — the island
        // never floats mid-screen after a short page).
        out.truncate(rows.saturating_sub(foot_block.len()));
        while out.len() < rows.saturating_sub(foot_block.len()) {
            out.push(Ln::new());
        }
        out.extend(foot_block);
    }
    out
}

/// Wrap plain text at a width (the `gloss_wrap` port).
pub fn wrap_text(text: &str, width: usize, indent: &str, out: &mut Vec<Ln>) {
    let mut line = String::new();
    let indent_width = indent.chars().count();
    for word in text.split_whitespace() {
        let word_width = word.chars().count();
        if !line.is_empty() && indent_width + line.chars().count() + word_width + 1 > width {
            let mut row = Ln::text(indent);
            row.push(std::mem::take(&mut line), Style::new());
            out.push(row);
            line = word.to_string();
        } else if line.is_empty() {
            line = word.to_string();
        } else {
            line.push(' ');
            line.push_str(word);
        }
    }
    if !line.is_empty() {
        let mut row = Ln::text(indent);
        row.push(line, Style::new());
        out.push(row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ColorCap;
    use sakura_netscope_core::theme::Appearance;

    #[test]
    fn wrap_text_respects_the_width() {
        let mut out: Vec<Ln> = Vec::new();
        wrap_text(
            "one two three four five six seven eight nine ten eleven twelve",
            20,
            "  ",
            &mut out,
        );
        assert!(!out.is_empty());
        for line in &out {
            assert!(
                line.width() <= 20,
                "wrapped line too wide: {}",
                line.plain()
            );
        }
    }

    #[test]
    fn centered_screen_is_bounded_by_the_terminal() {
        let theme = TuiTheme::resolve("violet-purple", Appearance::Dark, ColorCap::TrueColor);
        let g = Glyphs::unicode();
        let content = vec![Ln::text("hello world")];
        let out = draw_screen(
            "Test",
            "foot",
            &content,
            80,
            24,
            &theme,
            &g,
            false,
            &sakura_netscope_core::i18n::EN,
            Screen::Dashboard,
        );
        assert!(out.len() <= 24);
        for row in &out {
            assert!(row.width() <= 80);
        }
    }

    #[test]
    fn geometry_matches_the_centered_frame_layout() {
        // v0.9.87: the map sits at the TOP of every frame — the content of
        // a centred frame starts under the map row, its top padding and the
        // frame's own top edge.
        let geometry = screen_geometry(80, 24, 8, 30, false);
        assert!(geometry.content_y >= 2);
        assert!(geometry.content_x >= 2);
        assert!(geometry.width >= 40);
        // Full frames pin to the terminal origin.
        let full = screen_geometry(80, 24, 8, 30, true);
        assert_eq!((full.content_y, full.content_x), (1, 2));
        assert_eq!(full.width, 80);
    }

    #[test]
    fn nav_map_leads_with_ctrl_and_closes_with_find() {
        // v0.9.89: the chord family LEADS the row ONCE («CTRL رو اول بذار تا
        // کاربر بفهمه ترکیبشه») — `CTRL + 1 dashboard ~ … ~ f find`, the
        // `~` separator — and the ACTIVE page wears braces around its
        // name; full words fit at a wide terminal, so no ellipsis lands.
        let line = nav_map_line(120, &sakura_netscope_core::i18n::EN, Screen::Dashboard);
        assert!(line.starts_with("CTRL + 1 {dashboard} ~ 2 mirrors"));
        assert!(line.ends_with("7 settings ~ 8 about ~ f find"));
        // The CTRL never rides a bare separator — every key after it is
        // a member of the chord family.
        assert!(!line.contains("CTRL ~"));
        assert!(!line.contains("..."));
    }

    #[test]
    fn nav_map_abbreviates_before_dropping_entries() {
        // v0.9.88: at 80 columns the names ABBREVIATE («1 dashboard میشه
        // 1 dash») so MORE destinations stay visible; only then do
        // trailing entries give way behind the ellipsis (dropped whole,
        // never half-cut). The island's row budget stays three rows at
        // every width and glyph mode.
        let line = nav_map_line(80, &sakura_netscope_core::i18n::EN, Screen::Mirrors);
        assert!(line.starts_with("CTRL + 1 dash"));
        assert!(line.contains("2 {mirr}"));
        assert!(line.contains("ssh"));
        assert!(line.ends_with("... ~ f find"));
        assert_eq!(nav_row_count(80, &sakura_netscope_core::i18n::EN), 3);
        assert_eq!(nav_row_count(120, &sakura_netscope_core::i18n::EN), 3);
        // A very narrow terminal keeps the content row bounded inside
        // the island's inner width.
        let narrow = nav_map_line(44, &sakura_netscope_core::i18n::EN, Screen::Configs);
        assert!(narrow.chars().count() <= 40);
    }

    #[test]
    fn nav_island_rows_use_the_theme_accent_and_footer_gray() {
        // v0.9.88→v0.9.89: the map is its OWN island — the top edge carries
        // the `tabs` title, the content row CENTERS inside, and the chords
        // (`CTRL +`, the digits, the `f`) keep the theme's bold-pink
        // accent while the page NAMES carry the theme's LABEL colour
        // (cyan) — the map reads apart from every screen's gray
        // contextual footer row while staying inside the theme. The
        // ACTIVE page's braced name carries the accent.
        let theme = TuiTheme::resolve("violet-purple", Appearance::Dark, ColorCap::TrueColor);
        let g = Glyphs::unicode();
        let mut saw_accent = false;
        let rows = nav_shortcut_rows(
            120,
            &theme,
            &g,
            &sakura_netscope_core::i18n::EN,
            Screen::Dashboard,
        );
        assert_eq!(
            rows.len(),
            3,
            "the island: top edge, one content row, bottom edge"
        );
        assert!(
            rows[0].plain().contains("tabs"),
            "the island's own title: {}",
            rows[0].plain()
        );
        let content = &rows[1];
        let plain = content.plain();
        assert!(plain.contains("{dashboard}"), "the active page is braced");
        // The content row is CENTERED inside the island: measure INSIDE
        // the box edges (`box_row` wraps the row in `│…│`) — the leading
        // gap and the trailing pad differ by at most one cell.
        let chars: Vec<char> = plain.chars().collect();
        let inner: &[char] = if chars.first() == Some(&'│') && chars.last() == Some(&'│') {
            &chars[1..chars.len() - 1]
        } else {
            &chars
        };
        let lead = inner.iter().take_while(|c| c.is_whitespace()).count();
        let tail = inner.iter().rev().take_while(|c| c.is_whitespace()).count();
        assert!(lead >= 1, "centered content carries a leading gap: {plain:?}");
        assert!(
            (lead as i32 - tail as i32).abs() <= 1,
            "the content row centers inside the island: {plain:?}"
        );
        for span in &content.spans {
            let text: &str = span.text.as_str();
            if text.trim().is_empty() {
                continue;
            }
            // `box_row` closes the island with its own edge spans (`│`)
            // — they carry the island's frame colour, not the map's.
            if text.trim() == "│" {
                continue;
            }
            let is_chord = text.trim().starts_with("CTRL")
                || text.trim() == "f"
                || text.trim() == "{dashboard}"
                || (text.trim().chars().all(|c| c.is_ascii_digit())
                    && !text.trim().is_empty());
            if is_chord {
                assert_eq!(
                    span.style.fg,
                    Some(theme.pink),
                    "the chord {text:?} must carry the theme accent: {plain:?}"
                );
                saw_accent = true;
            } else {
                assert!(
                    span.style.fg == Some(theme.cyan)
                        || span.style.fg == Some(theme.gray)
                        || span.style.fg.is_none(),
                    "unexpected span colour in the navigation map: {text:?} in {plain:?}"
                );
            }
        }
        assert!(
            saw_accent,
            "the map must carry at least the chord accent"
        );
        // The chord family opens the row and the find chord closes it,
        // and the row count agrees with the shared budget.
        assert!(plain.contains("CTRL + 1"));
        assert!(plain.contains("f find"));
        assert_eq!(rows.len(), nav_row_count(120, &sakura_netscope_core::i18n::EN));
    }

    #[test]
    fn foot_island_is_the_full_width_twin_of_the_tabs_island() {
        // v0.9.90: every screen's OWN shortcuts close the frame as their
        // own island — the FULL-WIDTH twin of the tabs island that opens
        // it («اندازه‌ش دقیقا مثل جزیره‌ی tabs»): ONE fixed size (the
        // terminal's width) at every pair count, titled `tab shortcuts`,
        // the pairs CENTERED inside, and the chords accented apart from
        // the action words.
        let theme = TuiTheme::resolve("violet-purple", Appearance::Dark, ColorCap::TrueColor);
        let g = Glyphs::unicode();
        let foot = "Tab panels   Up/Down select   Enter details   [ ] prefix   Space pause   +/- interval";
        let rows = foot_island(
            120,
            &theme,
            &g,
            &sakura_netscope_core::i18n::EN,
            foot,
        );
        assert_eq!(
            rows.len(),
            FOOT_ISLAND_ROWS,
            "the island: top edge, ONE content row, bottom edge"
        );
        let joined: String = rows.iter().map(Ln::plain).collect::<Vec<_>>().join("\n");
        // The title is the shared `tab shortcuts` word — never the page
        // name, never the theme name.
        assert!(
            rows[0].plain().contains("tab shortcuts"),
            "titled `tab shortcuts`: {}",
            rows[0].plain()
        );
        // All six pairs fit ONE line at a wide terminal — nothing is cut.
        assert!(joined.contains("Tab panels"));
        assert!(joined.contains("Enter details"));
        assert!(joined.contains("+/- interval"));
        assert!(!joined.contains("..."));
        // The pairs are re-joined with the shared `~` separator.
        assert!(joined.contains("~ Enter details ~"));
        // The island keeps the tabs island's OWN size — the full terminal
        // width on EVERY row, never a hug of its content.
        for row in &rows {
            assert!(
                row.width() <= 120,
                "the island stays inside the terminal: {}",
                row.plain()
            );
        }
        assert!(
            rows[0].width() >= 118,
            "the island spans the terminal, it does not hug its content: {}",
            rows[0].width()
        );
        // The pairs CENTER inside: the leading gap and the trailing pad
        // inside the box edges differ by at most one cell.
        let plain = rows[1].plain();
        let chars: Vec<char> = plain.chars().collect();
        let inner: &[char] = if chars.first() == Some(&'│') && chars.last() == Some(&'│') {
            &chars[1..chars.len() - 1]
        } else {
            &chars
        };
        let lead = inner.iter().take_while(|c| c.is_whitespace()).count();
        let tail = inner.iter().rev().take_while(|c| c.is_whitespace()).count();
        assert!(lead >= 1, "centered pairs carry a leading gap: {plain:?}");
        assert!(
            (lead as i32 - tail as i32).abs() <= 1,
            "the pairs center inside the island: {plain:?}"
        );
        // The chords carry the accent, the action words the label colour.
        let content = &rows[1];
        for span in &content.spans {
            if span.text.trim() == "Tab" || span.text.trim() == "Enter" || span.text.trim() == "+/-" {
                assert_eq!(
                    span.style.fg,
                    Some(theme.pink),
                    "the chord {} must carry the accent: {plain:?}",
                    span.text
                );
            }
        }
        // A narrow terminal drops trailing pairs behind the ellipsis —
        // ONE line always, the island's own size never moving.
        let narrow = foot_island(
            60,
            &theme,
            &g,
            &sakura_netscope_core::i18n::EN,
            foot,
        );
        assert_eq!(narrow.len(), FOOT_ISLAND_ROWS);
        let narrow_joined: String = narrow.iter().map(Ln::plain).collect::<Vec<_>>().join("\n");
        assert!(
            narrow_joined.contains("..."),
            "the ladder cuts trailing pairs: {narrow_joined:?}"
        );
        assert!(narrow_joined.contains("Tab panels"), "the first pair survives");
        for row in &narrow {
            assert!(row.width() <= 60, "the narrow island stays inside: {}", row.plain());
        }
        assert!(
            narrow[0].width() >= 58,
            "the narrow island still spans its terminal: {}",
            narrow[0].width()
        );
        // v0.9.90: a SHORT pair list keeps the SAME island size — the
        // island never shrinks with its content («جزیره باید یه اندازه
        // بمونه، آیتم‌هاش اندازه‌شون عوض شه»).
        let short = foot_island(
            120,
            &theme,
            &g,
            &sakura_netscope_core::i18n::EN,
            "Esc back",
        );
        assert_eq!(short.len(), FOOT_ISLAND_ROWS);
        assert!(
            short[0].width() >= 118,
            "a one-pair island keeps the full width: {}",
            short[0].width()
        );
    }

    #[test]
    fn every_screen_frame_opens_with_the_map_and_closes_with_the_foot() {
        // v0.9.87→v0.9.90: the generic frame OPENS with the tabs ISLAND
        // (its titled top edge, then the centered content row) and CLOSES
        // with the screen's OWN shortcut island (`tab shortcuts`) — the
        // map moved up, the page-specific keys keep the bottom in their
        // own island, and the content sits SANDWICHED between the two.
        let theme = TuiTheme::resolve("violet-purple", Appearance::Dark, ColorCap::TrueColor);
        let g = Glyphs::unicode();
        let content = vec![Ln::text("hello world")];
        for full in [false, true] {
            let out = draw_screen(
                "Test",
                "r test mirrors   Esc / t back",
                &content,
                120,
                24,
                &theme,
                &g,
                full,
                &sakura_netscope_core::i18n::EN,
                Screen::Mirrors,
            );
            let island_title = out[0].plain();
            let nav = out[1].plain();
            let foot_island_title = out[out.len() - FOOT_ISLAND_ROWS].plain();
            let foot = out[out.len() - FOOT_ISLAND_ROWS + 1].plain();
            assert!(
                island_title.contains("tabs"),
                "full={full}: the tabs island's title opens the frame: {island_title}"
            );
            assert!(
                nav.contains("{mirrors}"),
                "full={full}: the active page is braced: {nav}"
            );
            assert!(
                nav.contains("CTRL +"),
                "full={full}: the chord family leads the map's row: {nav}"
            );
            assert!(
                nav.contains("f find"),
                "full={full}: the find chord closes the map's row: {nav}"
            );
            assert!(
                foot_island_title.contains("tab shortcuts"),
                "full={full}: the foot island is titled `tab shortcuts` (v0.9.90): {foot_island_title}"
            );
            assert!(
                foot.contains("r test mirrors"),
                "full={full}: the page's own island closes the frame: {foot}"
            );
            for row in &out {
                assert!(row.width() <= 120);
            }
        }
    }
}
