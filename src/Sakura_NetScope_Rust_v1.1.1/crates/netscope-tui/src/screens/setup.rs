//! v0.9.93: the in-app SETUP page — the terminal twin of the GUI's
//! first-run RequirementsScreen (`app/mod.rs`): ONE island titled `Setup`
//! carrying the requirement columns (one column per class, every row just
//! the name and its installed state — the network-environment island's own
//! reading), then the footer's CHOICES and the action pair.
//!
//! v0.9.94 (Blueprint §22.10, the field report): Space and Enter both work
//! the focused choice; neither records anything from a choice row.
//!
//! v0.9.95 (the report: «الان یه گذینه توی about گذاشتی به اسم setup این
//! احمقانه اس. ستاپ باید وقتی اجرا بشه که برنامه نصب نیست روی سیستم
//! کاربر نه اینکه یه گذینه باشه. ستاپ هم از اسمش معلومه باید بتونه نصب
//! کنه برنامه رو یا بزاره به صورت لایو استفاده بشه»): the page is the
//! NOT-INSTALLED GATE — it opens at BOOT while the program has no install
//! on the machine and the gate was never answered, and the About entry is
//! GONE (the gate is the page's only door). The action pair is the
//! GUI setup page's own grammar — `[ Install ] [ Live ]`: Install opens
//! the dedicated Install page (the GUI setup opens the SAME shared
//! InstallDialog flow), Live records the setup and enters the app without
//! installing. LIVE is armed on entry (§22.10: the install is the heavy
//! primary, never implicitly active).
//!
//! The port keeps ONLY what both frontends share (the report: «فقط
//! چیزایی رو پورت کن که به برنامه و بک اند مربوطه و جفتشون باید مشترک
//! داشته باشن»): the Theme ring and the Default interface choice persist
//! through the shared settings the launcher itself reads. The GUI-only
//! footer choices (Language — the TUI is English-only; Material style /
//! animations — the window composer's own) never ride the terminal twin.

use super::{Outcome, Screen, draw_screen_with_islands};
use crate::app::{AppState, CoreMsg};
use crate::glyphs::Glyphs;
use crate::line::{Ln, join_rows};
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;
use sakura_netscope_core::services::requirements::{
    self as requirement_service, Requirement, RequirementClass, RequirementStatus,
};
use sakura_netscope_core::services::updater;
use sakura_netscope_core::theme::catalog::themes;

/// v0.9.95: whether the NOT-INSTALLED setup gate opens at boot — the
/// program has no install on this machine (no desktop entry, no PATH
/// command, no home-folder AppImage — the updater's own discovery, the
/// same `is_installed` the About page's Install face reads) and the user
/// never answered the gate's Live action. An answered gate stays closed
/// until the settings file loses its marker; an INSTALLED program closes
/// it by itself.
pub fn gate_needed(settings: &sakura_netscope_core::model::Settings) -> bool {
    !settings.tui_setup_answered && !updater::is_installed()
}

/// v0.9.96: does the Default interface choice ride THIS build? The choice
/// means “which sibling binary starts” — a single-frontend AppImage
/// (`build.sh --gui` / `--tui`) carries no sibling, so the choice never
/// renders and the focus walk skips its stop (the report: «بهتره هم توی
/// ستاپ gui هم tui کاری کنه که تشیص بده که کامپایل کامله یا فقط یه بخش
/// مثلا tui یا gui عه»). The build's own frontend IS the answer, and the
/// shared validator repairs any stale saved value on load.
const INTERFACE_CHOICE_RIDES: bool =
    matches!(sakura_netscope_core::cli::BUILD_VARIANT, sakura_netscope_core::cli::BuildVariant::Both);

/// The Setup page's focus areas, in walk order: the Theme choice, the
/// Default interface choice, then the Install / Live action pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupFocus {
    Theme,
    Interface,
    Actions,
}

/// v0.9.93: the Setup page's transient state — the requirement manifest
/// (collected on entry), the armed action button (v0.9.95: 0 Install,
/// 1 Live) and the page's own note. LIVE is armed by default (Blueprint
/// §22.10 — the install is the heavy primary, never implicitly active).
#[derive(Clone, Debug)]
pub struct SetupState {
    pub requirements: Vec<Requirement>,
    pub focus: SetupFocus,
    pub action: usize,
    pub note: String,
    /// The top visible requirement row (the columns scroll together).
    pub top: usize,
}

impl Default for SetupState {
    fn default() -> Self {
        Self {
            requirements: Vec::new(),
            focus: SetupFocus::Theme,
            action: 1,
            note: String::new(),
            top: 0,
        }
    }
}

impl SetupFocus {
    fn next(self) -> Self {
        // v0.9.96: the Interface stop disappears with its choice in a
        // single-frontend build — the walk goes Theme ↔ Actions directly.
        if INTERFACE_CHOICE_RIDES {
            match self {
                Self::Theme => Self::Interface,
                Self::Interface => Self::Actions,
                Self::Actions => Self::Theme,
            }
        } else {
            match self {
                Self::Theme => Self::Actions,
                _ => Self::Theme,
            }
        }
    }

    fn previous(self) -> Self {
        if INTERFACE_CHOICE_RIDES {
            match self {
                Self::Theme => Self::Actions,
                Self::Interface => Self::Theme,
                Self::Actions => Self::Interface,
            }
        } else {
            match self {
                Self::Theme => Self::Actions,
                _ => Self::Theme,
            }
        }
    }
}

/// v0.9.93: collect the requirement manifest on Setup entry — the same
/// typed manifest the GUI's RequirementsScreen and the launcher's gates
/// consume (`collect_requirements`), refreshed fresh on every visit.
pub fn refresh_requirements(state: &mut AppState) {
    state.setup.requirements = requirement_service::collect_requirements();
    state.setup.note.clear();
    state.setup.top = 0;
}

/// The ids of the requirements that block one frontend (the shared gate).
fn blocked_ids(state: &AppState, frontend: sakura_netscope_core::cli::Frontend) -> Vec<&'static str> {
    requirement_service::frontend_gate(frontend, &state.setup.requirements)
}

/// v0.9.96: the interface this gate will start — the saved choice when
/// it rides THIS build, else the build's own frontend. A single-frontend
/// AppImage IS its frontend (the report: the compile must answer
/// «کامله یا فقط یه بخش»), so a stale saved choice can never hand the
/// session to a sibling binary that is not there.
fn chosen_frontend(settings: &sakura_netscope_core::model::Settings) -> sakura_netscope_core::cli::Frontend {
    use sakura_netscope_core::cli::Frontend;
    let saved = if settings.default_interface == "tui" {
        Frontend::Tui
    } else {
        Frontend::Gui
    };
    if saved.rides_this_build() {
        saved
    } else if Frontend::Tui.rides_this_build() {
        Frontend::Tui
    } else {
        Frontend::Gui
    }
}

/// The blocked requirements' display names, comma-joined (the GUI's own
/// `unavailable_note` shape: "GUI: name1, name2").
fn blocked_note(state: &AppState, t: &sakura_netscope_core::i18n::Texts) -> String {
    let frontend = chosen_frontend(&state.settings);
    let blocked = blocked_ids(state, frontend);
    if blocked.is_empty() {
        return String::new();
    }
    let names: Vec<&str> = state
        .setup
        .requirements
        .iter()
        .filter(|requirement| blocked.contains(&requirement.id))
        .map(|requirement| requirement.name)
        .collect();
    let label = if frontend == sakura_netscope_core::cli::Frontend::Tui {
        t.setup_interface_tui
    } else {
        t.setup_interface_gui
    };
    format!("{label}: {}", names.join(", "))
}

/// The localized requirement-class column head (the GUI's own `class_label`).
fn class_label(class: RequirementClass, t: &sakura_netscope_core::i18n::Texts) -> &'static str {
    match class {
        RequirementClass::Must => t.req_class_must,
        RequirementClass::Better => t.req_class_better,
        RequirementClass::Optional => t.req_class_optional,
    }
}

/// The localized requirement-status word (the GUI's own `status_label`).
fn status_label(status: &RequirementStatus, t: &sakura_netscope_core::i18n::Texts) -> &'static str {
    match status {
        RequirementStatus::Installed => t.available,
        RequirementStatus::Missing => t.missing,
        RequirementStatus::Incompatible => t.vpn_status_unsupported,
        RequirementStatus::NotApplicable => t.value_na,
        RequirementStatus::Unknown => t.tui_unknown,
    }
}

pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());

    // The requirement columns — the GUI's own reading: one column per
    // class, each row just the name and its installed state.
    let groups: Vec<(RequirementClass, Vec<&Requirement>)> =
        RequirementClass::DISPLAY_ORDER
            .into_iter()
            .map(|class| {
                (
                    class,
                    state
                        .setup
                        .requirements
                        .iter()
                        .filter(|requirement| requirement.class == class)
                        .collect::<Vec<_>>(),
                )
            })
            .filter(|(_, group)| !group.is_empty())
            .collect();

    let mut body: Vec<Ln> = Vec::new();
    let side_by_side = cols >= 100 && groups.len() > 1;
    // v0.9.95: the CHOICES and the Install / Live pair are the gate's
    // point — the requirement columns give ground FIRST on short
    // terminals so the pair always renders. The body budget is the rows
    // between the two shortcut islands minus the island's own chrome
    // (`rows - 8`); the tail (a blank, the choices row, a blank, the
    // pair) owns the last 4 of them.
    let req_budget = rows.saturating_sub(8 + 4);
    if side_by_side {
        // Wide terminal: the three class columns sit SIDE BY SIDE, exactly
        // like the GUI's env-columns — the network-environment island's own
        // composition. Every column leads with its class head, then its
        // rows (name + installed state); the join pads the shorter columns.
        let per_column = req_budget.saturating_sub(1);
        let columns: Vec<Vec<Ln>> = groups
            .iter()
            .map(|(class, group)| {
                let mut column: Vec<Ln> = Vec::new();
                column.push(Ln::styled(class_label(*class, t), theme.bold(theme.cyan)));
                for requirement in group.iter().take(per_column) {
                    let mut row = Ln::new();
                    row.push(requirement.name, Style::new().fg(theme.text));
                    row.push(
                        format!("  {}", status_label(&requirement.status, t)),
                        match requirement.status {
                            RequirementStatus::Installed => Style::new().fg(theme.green),
                            RequirementStatus::Missing => Style::new().fg(theme.red),
                            _ => Style::new().fg(theme.gray),
                        },
                    );
                    column.push(row);
                }
                // Every row pads to the column's own width so the joined
                // columns ALIGN, exactly like the GUI's env-columns.
                let width = column.iter().map(Ln::width).max().unwrap_or(0);
                for row in column.iter_mut() {
                    let pad = width.saturating_sub(row.width());
                    if pad > 0 {
                        row.push(" ".repeat(pad), Style::new());
                    }
                }
                column
            })
            .collect();
        let mut joined: Vec<Ln> = columns
            .into_iter()
            .reduce(|left, right| join_rows(&left, &right))
            .unwrap_or_default();
        for row in joined.iter_mut() {
            row.fit(cols.saturating_sub(2), None);
        }
        body.extend(joined);
    } else {
        // Narrow terminal: the class groups stack, head first — every row
        // keeps its name + state pair. The walk stops at the requirement
        // budget so the choices and the pair keep their rows (v0.9.95).
        let mut remaining = req_budget;
        for (class, group) in &groups {
            if remaining == 0 {
                break;
            }
            body.push(Ln::styled(
                class_label(*class, t),
                theme.bold(theme.cyan),
            ));
            remaining -= 1;
            for requirement in group {
                if remaining == 0 {
                    break;
                }
                let mut row = Ln::new();
                row.push("  ", Style::new());
                row.push(requirement.name, Style::new().fg(theme.text));
                row.push(
                    format!("  {}", status_label(&requirement.status, t)),
                    match requirement.status {
                        RequirementStatus::Installed => Style::new().fg(theme.green),
                        RequirementStatus::Missing => Style::new().fg(theme.red),
                        _ => Style::new().fg(theme.gray),
                    },
                );
                body.push(row);
                remaining -= 1;
            }
            if remaining > 0 {
                body.push(Ln::new());
                remaining -= 1;
            }
        }
    }

    // ── The footer: the SHARED choices, then the actions ──
    body.push(Ln::new());
    body.push(choices_row(state, t, theme, g));
    body.push(Ln::new());
    let mut actions = Ln::new();
    // v0.9.95: the GUI setup page's own pair — Install (opens the
    // dedicated Install page, the GUI's shared InstallDialog flow) and
    // Live (record the setup, enter the app without installing).
    for (index, label) in [t.open_install, t.setup_action_live].into_iter().enumerate() {
        if index > 0 {
            actions.push("   ", Style::new());
        }
        let armed = state.setup.focus == SetupFocus::Actions && state.setup.action == index;
        if armed {
            actions.push(g.mark, Style::new().fg(theme.rose));
            actions.push(format!(" [ {label} ]"), theme.bold(theme.pink));
        } else {
            actions.push(format!("   {label}   "), Style::new().fg(theme.cyan));
        }
    }
    // The actions sit centered on their own row, exactly like the Install
    // and Uninstall pages' own action pairs.
    let inner = cols.max(40).saturating_sub(4);
    let mut centered = Ln::new();
    centered.gap(inner.saturating_sub(actions.width()) / 2, None);
    centered.push_ln(&actions);
    body.push(centered);

    let unavailable = blocked_note(state, t);
    if !unavailable.is_empty() {
        body.push(Ln::styled(
            format!("  {unavailable}"),
            Style::new().fg(theme.red),
        ));
    }
    if !state.setup.note.is_empty() {
        body.push(Ln::styled(
            state.setup.note.clone(),
            Style::new().fg(theme.green),
        ));
    }

    draw_screen_with_islands(
        t.setup_island,
        t.tui_foot_setup,
        &body,
        &[],
        // v0.9.95: the island STRETCHES to close the page — the dashboard's
        // own fill convention (the v0.9.92 edge-to-edge rule; the old
        // natural-height layout left a blank gap above the foot island).
        true,
        cols,
        rows,
        theme,
        g,
        true,
        t,
        Screen::Setup,
    )
}

/// The footer's choice pair — Theme (the shared ring) and Default
/// interface (the shared launcher setting). Each renders as the GUI
/// dropdown's terminal face: `Theme < Sakura >`, focused row bold.
/// v0.9.96: the interface choice rides the FULL build only — a
/// single-frontend AppImage has no sibling to choose, so the segment
/// never renders there.
fn choices_row(
    state: &AppState,
    t: &sakura_netscope_core::i18n::Texts,
    theme: &TuiTheme,
    g: &Glyphs,
) -> Ln {
    let catalog = themes();
    let current_theme = catalog
        .iter()
        .find(|candidate| candidate.slug == state.settings.theme)
        .map(|candidate| t.theme_name(candidate.name))
        .unwrap_or_default();
    let interface_word = if state.settings.default_interface == "tui" {
        t.setup_interface_tui
    } else {
        t.setup_interface_gui
    };
    let mut row = Ln::new();
    // Theme choice.
    if state.setup.focus == SetupFocus::Theme {
        row.push(g.mark, Style::new().fg(theme.rose));
    } else {
        row.push(" ", Style::new());
    }
    row.push(" ", Style::new());
    if state.setup.focus == SetupFocus::Theme {
        row.push(format!("{} ", t.theme_label), theme.bold(theme.pink));
        row.push(format!("< {} >", current_theme), theme.bold(theme.pink));
    } else {
        row.push(format!("{} ", t.theme_label), Style::new().fg(theme.text));
        row.push(format!("< {} >", current_theme), Style::new().fg(theme.cyan));
    }
    // Default interface choice — the full build's own segment.
    if INTERFACE_CHOICE_RIDES {
        row.push("      ", Style::new());
        if state.setup.focus == SetupFocus::Interface {
            row.push(g.mark, Style::new().fg(theme.rose));
        } else {
            row.push(" ", Style::new());
        }
        row.push(" ", Style::new());
        if state.setup.focus == SetupFocus::Interface {
            row.push(
                format!("{} ", t.default_interface_label),
                theme.bold(theme.pink),
            );
            row.push(format!("< {} >", interface_word), theme.bold(theme.pink));
        } else {
            row.push(
                format!("{} ", t.default_interface_label),
                Style::new().fg(theme.text),
            );
            row.push(format!("< {} >", interface_word), Style::new().fg(theme.cyan));
        }
    }
    row
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    match key {
        // v0.9.97: the GATE is unskippable — the GUI's first-run setup
        // has no skip either (closing its window exits). While the
        // machine is not installed and the gate unanswered, Esc/a stays
        // put; the only doors are answering (Install / Live) or quitting
        // the app outright. Once answered, the page behaves like any
        // other and Back walks away.
        TuiKey::Esc | TuiKey::Char('a') | TuiKey::Char('A') => {
            if gate_needed(&state.settings) {
                Outcome::Redraw
            } else {
                Outcome::Back
            }
        }
        TuiKey::Tab => {
            state.setup.focus = state.setup.focus.next();
            Outcome::Redraw
        }
        TuiKey::BackTab => {
            state.setup.focus = state.setup.focus.previous();
            Outcome::Redraw
        }
        TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
            state.setup.focus = state.setup.focus.previous();
            Outcome::Redraw
        }
        TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
            state.setup.focus = state.setup.focus.next();
            Outcome::Redraw
        }
        TuiKey::Left | TuiKey::Char('h') | TuiKey::Char('H') => step(state, -1),
        TuiKey::Right | TuiKey::Char('l') | TuiKey::Char('L') => step(state, 1),
        // v0.9.94 (the field report): Space AND Enter both work the
        // focused choice (the real decoder delivers the spacebar as
        // `TuiKey::Space`); neither ever records the setup from a choice
        // row — the pair runs only from the actions row. v0.9.95: the pair
        // is Install (opens the Install page) / Live (records + enters).
        TuiKey::Space | TuiKey::Enter => activate(state),
        _ => Outcome::Ignore,
    }
}

/// Left/Right on the focused area: the Theme choice steps the shared ring,
/// the Interface choice flips GUI/TUI, the action pair walks its buttons.
fn step(state: &mut AppState, direction: i32) -> Outcome {
    match state.setup.focus {
        SetupFocus::Theme => {
            let catalog = themes();
            let current = catalog
                .iter()
                .position(|candidate| candidate.slug == state.settings.theme)
                .unwrap_or(0);
            let next =
                (current as i32 + direction).rem_euclid(catalog.len() as i32) as usize;
            state.settings.theme = catalog[next].slug.to_string();
            // The choice applies LIVE, exactly like the GUI's setup footer:
            // this very island re-themes the moment the ring steps.
            state.refresh_theme();
            state.save_settings();
            Outcome::Redraw
        }
        SetupFocus::Interface => {
            // The choice persists immediately — the launcher reads it on
            // every launch, whatever happens next (the GUI's own rule).
            state.settings.default_interface = if state.settings.default_interface == "tui" {
                "gui".to_string()
            } else {
                "tui".to_string()
            };
            state.settings.validate();
            state.save_settings();
            Outcome::Redraw
        }
        SetupFocus::Actions => {
            state.setup.action = (state.setup.action as i32 + direction).rem_euclid(2) as usize;
            Outcome::Redraw
        }
    }
}

/// Enter / Space on the focused area: the choices step forward, the
/// action pair runs the armed button — v0.9.95: Install opens the
/// dedicated Install page (the GUI setup's own InstallDialog flow), Live
/// records the setup and enters the app.
fn activate(state: &mut AppState) -> Outcome {
    match state.setup.focus {
        SetupFocus::Theme => step(state, 1),
        SetupFocus::Interface => step(state, 1),
        SetupFocus::Actions => {
            if state.setup.action == 0 {
                // Install — the dedicated Install page (the shared
                // checkbox family the GUI's setup dialog owns); its own
                // Confirm runs the install, and Esc walks back here.
                Outcome::Go(Screen::Install)
            } else {
                // Live — record the setup and enter the app.
                live(state)
            }
        }
    }
}

/// The Live action — use the program as it runs now, without installing:
/// the shared setup record is written (the launcher's first-run gate),
/// the NOT-INSTALLED gate marker is saved (this gate never opens again
/// for this settings file), and the chosen interface starts — a GUI
/// choice hands the session to the graphical interface (the same restart
/// switch F1 and the About page ride), a TUI choice enters the app on
/// the home screen.
fn live(state: &mut AppState) -> Outcome {
    let t = texts(state.language());
    // v0.9.96: the build answers first — a stale saved choice never
    // hands the session to a frontend this AppImage does not carry.
    let frontend = chosen_frontend(&state.settings);
    let blocked = blocked_ids(state, frontend);
    if !blocked.is_empty() {
        // A blocked interface never starts — the note names the missing
        // pieces, exactly like the GUI's disabled Start button.
        state.setup.note = blocked_note(state, &t);
        return Outcome::Redraw;
    }
    state.settings.validate();
    state.settings.tui_setup_answered = true;
    state.save_settings();
    let _ = requirement_service::complete_setup(&requirement_service::collect_requirements());
    if frontend == sakura_netscope_core::cli::Frontend::Gui {
        // The chosen interface is the graphical one — the SAME restart
        // handoff F1 and the About switch ride.
        state.send(CoreMsg::SwitchFrontend);
        Outcome::Redraw
    } else {
        // Already inside the terminal interface: enter the app on the
        // home screen — the gate is answered and will not return.
        state.enter_app();
        Outcome::Redraw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Setup footer keeps ONLY the shared choices — the GUI-only
    /// footer controls (Language, Material style) never ride the terminal
    /// twin (the report: «تنظیماتی که مخصوص gui هستن رو نیاری توی tui»).
    /// v0.9.95: the pair is the gate's own Install / Live.
    /// v0.9.96: the Default interface choice rides the FULL build only —
    /// a single-frontend AppImage has no sibling to choose, so its segment
    /// never renders and the walk never stops on it.
    #[test]
    fn the_setup_footer_carries_only_the_shared_choices() {
        let settings = sakura_netscope_core::model::Settings::default_for_system();
        let (state, _rx) = crate::app::AppState::for_renderer_tests(
            settings,
            Vec::new(),
            crate::theme::ColorCap::TrueColor,
            false,
        );
        let mut app = state;
        app.setup.requirements = requirement_service::collect_requirements();
        app.cols = 120;
        app.rows = 40;
        let frame = render(&app, app.cols, app.rows);
        let plain: Vec<String> = frame.iter().map(Ln::plain).collect();
        let all = plain.join("\n");
        assert!(all.contains("Theme <"), "the Theme choice renders");
        if INTERFACE_CHOICE_RIDES {
            assert!(
                all.contains("Default interface <"),
                "the Default interface choice renders in the full build"
            );
            // The walk stops on the interface choice in the full build.
            assert_eq!(SetupFocus::Theme.next(), SetupFocus::Interface);
            assert_eq!(SetupFocus::Interface.next(), SetupFocus::Actions);
        } else {
            assert!(
                !all.contains("Default interface"),
                "a single-frontend build offers no interface choice"
            );
            // The walk skips the interface stop entirely.
            assert_eq!(
                SetupFocus::Theme.next(),
                SetupFocus::Actions,
                "Theme walks straight to the actions"
            );
            assert_eq!(
                SetupFocus::Actions.next(),
                SetupFocus::Theme,
                "Actions walks straight back to Theme"
            );
        }
        assert!(
            !all.contains("Material style"),
            "the GUI-only material choice never rides the TUI setup"
        );
        assert!(
            !all.contains("Language"),
            "the GUI-only language choice never rides the TUI setup (English-only terminal)"
        );
        // v0.9.95: the gate's own pair — Install (opens the Install page)
        // and Live (records + enters), with LIVE armed on entry.
        assert!(all.contains("Install"), "the Install action renders");
        assert!(all.contains("Live"), "the Live action renders");
        assert_eq!(
            app.setup.action, 1,
            "Live is armed by default (the install is never implicitly active)"
        );
    }
}

// The v0.9.94/v0.9.95 interaction contracts (Space works the choices,
// the pair runs only from the actions row, Live is armed by default, the
// gate writes its marker) live in `tests/tui_render.rs` — the choice
// steps persist settings, so they ride that binary's XDG sandbox.
