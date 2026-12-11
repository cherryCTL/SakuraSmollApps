//! The About screen and the Shortcuts list — the terminal presentation of the
//! shared utility actions (Blueprint 4.1.0 §22.17/§21.10).
//!
//! v0.9.6: the action row mirrors the GUI About page — an identity block
//! (brand, version, platform, frontends, toolkit, language) above the
//! action buttons: `Install` → `Uninstall` → `Switch to GUI`. The
//! Shortcuts reference is reached through the shared registry chords
//! (`Ctrl+Shift+S`) and global Find instead of a fourth button;
//! `Switch to GUI` invokes the same persistent restart handoff as F1.
//! v0.9.95: the v0.9.93 setup LEAD is retired — the setup page is the
//! NOT-INSTALLED boot gate now, never an About entry (the report:
//! «الان یه گذینه توی about گذاشتی به اسم setup این احمقانه اس»).
//! v0.9.12: the picture is GONE — the identity block leads with the brand
//! line (`✿ Sakura Starter`, read from the shared catalogue's localized
//! `product_name` — «پایهٔ ساکورا» in Persian — never hardcoded) and the
//! FRAME TITLE is the product name too, so the top-left corner names the
//! program instead of saying "About". The Kitty graphics adapter that
//! placed the old icon image was retired with it.

use super::{Outcome, Screen, draw_screen};
use crate::app::{AppState, CoreMsg};
use crate::glyphs::Glyphs;
use crate::line::Ln;
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_starter_core::i18n::texts;
use sakura_starter_core::shortcuts::app_shortcuts;

#[derive(Clone, Debug, Default)]
pub struct AboutState {
    /// 0: about · 1: Shortcuts. v0.9.93: the Install and Uninstall faces
    /// left the tab row — each is its own full page now (Screen::Install /
    /// Screen::Uninstall), opened from the action buttons.
    pub selected: usize,
    /// 0-2: the About action buttons, in row order — the row is Install ·
    /// Uninstall · Switch to GUI (the single-frontend build drops the
    /// switch).
    pub focus_row: usize,
    pub note: String,
    /// v0.9.97: the install-discovery answer, refreshed on page entry and
    /// after every install/uninstall run — the GUI caches the same probe
    /// in a shell signal instead of hitting the disk on every render, so
    /// the terminal face reads THIS cache (the three-face rule below and
    /// the Enter handler both consult it).
    pub installed: bool,
}

/// The About action buttons, in the row order the GUI page uses.
/// v0.9.13: the English const keeps the cross-frontend contract identity;
/// the SHOWN captions localize through the catalogue (`actions_lang`).
/// v0.9.78: the third button (Switch to GUI) is a FULL-BUILD action — a
/// single-frontend AppImage ships no sibling to hand off to, so its row,
/// like the GUI's switch button and the shared F1 chord, compiles out
/// entirely («این دوتا دکمه و شورتکات رو فقط برای full build میزاریم»).
#[cfg(sakura_variant_both)]
const ACTIONS: [(&str, &str); 3] = [
    ("Install", "install the user-local desktop integration"),
    (
        "Uninstall",
        "remove app-owned configuration and integration files",
    ),
    (
        "Switch to GUI",
        "hand this session over to the graphical interface",
    ),
];

/// v0.9.78: the single-frontend (TUI-only) build's button row.
#[cfg(not(sakura_variant_both))]
const ACTIONS: [(&str, &str); 2] = [
    ("Install", "install the user-local desktop integration"),
    (
        "Uninstall",
        "remove app-owned configuration and integration files",
    ),
];

/// The localized action captions, in the same row order as ACTIONS.
/// v0.9.83: the FIRST caption is computed live (the GUI's three-face
/// button): "Update" while a release waits, "Installed" while the AppImage
/// lives in a home folder, "Install" otherwise.
#[cfg(sakura_variant_both)]
fn actions_lang(state: &AppState, t: &sakura_starter_core::i18n::Texts) -> [&'static str; 3] {
    [
        first_action_label(state, t),
        t.open_uninstall,
        t.tui_switch_gui,
    ]
}

/// v0.9.78: the single-frontend (TUI-only) build's captions.
#[cfg(not(sakura_variant_both))]
fn actions_lang(state: &AppState, t: &sakura_starter_core::i18n::Texts) -> [&'static str; 2] {
    [first_action_label(state, t), t.open_uninstall]
}

/// v0.9.83: the FIRST action button's face — the same three faces the GUI
/// About page's Install button wears (a waiting update, an installed copy,
/// or a fresh install offer). v0.9.86: the waiting subject lives on the
/// shared update center (the popup's declined plan or deferred release).
fn first_action_label(state: &AppState, t: &sakura_starter_core::i18n::Texts) -> &'static str {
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
            // ── The whole identity + actions block comes from one builder
            // so the fact rows and the action row can never drift apart.
            content.extend(about_main_content(state, cols));
        }
    }

    // v0.9.12: every tab's title is the product name — the main tab plain,
    // the sub-tab with its section.
    let title = match state.about.selected {
        1 => format!("{}  ·  {}", t.product_name, t.nav_shortcuts),
        _ => t.product_name.to_string(),
    };
    draw_screen(
        &title,
        match state.about.selected {
            1 => t.tui_foot_glossary,
            // v0.9.86: `u` opens the update center's popup in its Checking
            // phase (the Installed face).
            _ => t.tui_foot_about_main,
        },
        &content,
        cols,
        rows,
        theme,
        g,
        // v0.9.10: full-width like every other screen — the identity block
        // and the actions own the whole terminal.
        true,
        t,
        Screen::About,
    )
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
/// below it and the action row (v0.9.12 — no icon block).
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

/// The action buttons, each highlighted when armed (the same selected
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

