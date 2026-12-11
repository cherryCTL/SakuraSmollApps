//! v0.9.93: the dedicated INSTALL page — the terminal twin of the GUI's
//! shared InstallDialog (the About page and the first-run Setup both open
//! the same dialog there): the checkbox family the shared
//! `desktop_entry::perform_install` backend consumes, the folder choice,
//! the tidy-up and the "Keep updated" ladder, every choice worded by the
//! same catalogue.
//!
//! ```text
//! ┌─ ✿ Install ────────────────────────────────────────────────────┐
//! │ WHERE THE APP LANDS                                             │
//! │ [x] Copy the application into your home folder                 │
//! │      < ~/Applications >      (c choose a custom folder)         │
//! │ DESKTOP INTEGRATION                                             │
//! │ [x] Add to launcher                                             │
//! │ [ ] Put a shortcut on the desktop                               │
//! │ [x] Add to PATH — run the terminal version with sakura-netscope │
//! │ [x] Move the running copy to the trash after installing         │
//! │ KEEP UPDATED                                                    │
//! │ Look for updates < every 3 days >                               │
//! │                                        [ Cancel ]  [ Confirm ]  │
//! └──────────────────────────────────────────────────────────────────┘
//! ```
//!
//! v0.9.94 (Blueprint §22.10): Space AND Enter both toggle the focused
//! checkbox — neither ever runs the install. The install runs ONLY from
//! the explicit Confirm button on the actions row, and the pair opens
//! with CANCEL armed (the destructive primary is never implicitly
//! active because it is the last row).
//!
//! v0.9.96 (the report: «وقتی هم نصب میکنی نمیتونی انتخواب کنی کجا بره
//! فایل نصب»): the folder choice is a FIRST-CLASS ring entry now — the
//! walk is `~/Applications → ~/AppImages → <the custom folder when set>
//! → Choose installation folder…`, so the custom-folder door is VISIBLE
//! on the row itself instead of hiding behind the `c` chord (kept as an
//! alias). Parking on the Choose entry and pressing Space/Enter opens
//! the path prompt; a typed `~/…` expands through the same backend rule
//! the GUI's native picker implies (absolute paths), and the accepted
//! folder joins the ring as its own entry — the dialog's checked custom
//! radio row in terminal form.

use super::{Outcome, Screen, draw_screen_with_islands};
use crate::app::{AppState, CoreMsg};
use crate::glyphs::Glyphs;
use crate::line::Ln;
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;
use sakura_netscope_core::platform::desktop_entry::InstallFolder;

/// The focusable rows, in walk order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallRow {
    /// The copy switch (with its folder sub-choice).
    Copy,
    /// The folder choice under the copy switch.
    Folder,
    Entry,
    Desktop,
    Path,
    Trash,
    /// The "Keep updated" interval ladder.
    Interval,
    /// The trailing Cancel / Confirm pair.
    Actions,
}

const ROW_ORDER: [InstallRow; 8] = [
    InstallRow::Copy,
    InstallRow::Folder,
    InstallRow::Entry,
    InstallRow::Desktop,
    InstallRow::Path,
    InstallRow::Trash,
    InstallRow::Interval,
    InstallRow::Actions,
];

/// v0.9.93: the Install page's transient state — the checkbox family the
/// GUI dialog owns, the folder choice, the armed action button and the
/// page's own note. The defaults mirror the GUI dialog's own defaults;
/// v0.9.94 arms CANCEL by default (Blueprint §22.10 — the destructive
/// primary is never implicitly active). v0.9.96 adds the picker ring
/// position (`picker` — the ring parked on the Choose-folder entry).
#[derive(Clone, Debug)]
pub struct InstallState {
    pub copy: bool,
    pub folder: InstallFolder,
    /// v0.9.96: the ring parks on the "Choose installation folder…"
    /// entry — a transient position that never becomes the confirm's
    /// folder (Space/Enter there opens the path prompt instead).
    pub picker: bool,
    pub entry: bool,
    pub desktop: bool,
    pub path_command: bool,
    pub trash_source: bool,
    pub selected: InstallRow,
    pub action: usize,
    pub busy: bool,
    /// v0.9.97: the HANDLER's own in-flight flag — never reset by page
    /// navigation, so a second Confirm can never start a second install
    /// run (the GUI's locked-dialog-button equivalent).
    pub in_flight: bool,
    pub note: String,
    /// A custom-folder path prompt in progress.
    pub prompt: Option<String>,
}

impl Default for InstallState {
    fn default() -> Self {
        Self {
            copy: true,
            folder: InstallFolder::Applications,
            picker: false,
            entry: true,
            desktop: false,
            path_command: true,
            trash_source: true,
            selected: InstallRow::Copy,
            action: 0,
            busy: false,
            in_flight: false,
            note: String::new(),
            prompt: None,
        }
    }
}

/// The rungs of the "Keep updated" ladder — the same 0/1/3/5/7-day family
/// the GUI dialog's dropdown and the TUI's update center share.
const UPDATE_INTERVAL_RUNGS: [u64; 5] = [0, 1, 3, 5, 7];

fn rung_label(days: u64, t: &sakura_netscope_core::i18n::Texts) -> String {
    t.update_interval_option(days)
}

/// The checkbox pair — the terminal-native `[x]` / `[ ]` (ASCII-safe in
/// every glyph mode).
fn checkbox(on: bool) -> &'static str {
    if on {
        "[x]"
    } else {
        "[ ]"
    }
}

pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());
    let install = &state.install;
    let mut body: Vec<Ln> = Vec::new();

    // ── WHERE THE APP LANDS ──
    body.push(Ln::styled(
        t.install_section_location,
        theme.bold(theme.cyan),
    ));
    body.push(option_row(
        checkbox(install.copy),
        t.install_option_home,
        install.selected == InstallRow::Copy,
        true,
        theme,
        g,
    ));
    if install.copy {
        let mut row = Ln::new();
        row.push("     ", Style::new());
        if install.selected == InstallRow::Folder {
            row.push(g.mark, Style::new().fg(theme.rose));
            row.push(" ", Style::new());
        } else {
            row.push("  ", Style::new());
        }
        // v0.9.96: the ring's own face — the two home folders, the custom
        // folder when one is set, or the Choose-folder entry the ring is
        // parked on (the dialog's file-picker door, visible on the row).
        let shown = if install.picker {
            format!("< {} >", t.install_choose_folder)
        } else {
            match &install.folder {
                InstallFolder::Applications => format!("< {} >", t.install_apps_folder),
                InstallFolder::AppImages => format!("< {} >", t.install_appimages_folder),
                InstallFolder::Custom(path) => format!("< {} >", path.display()),
            }
        };
        if install.selected == InstallRow::Folder {
            row.push(shown, theme.bold(theme.pink));
        } else {
            row.push(shown, Style::new().fg(theme.cyan));
        }
        row.push(
            format!("   (c {})", t.install_choose_folder),
            Style::new().fg(theme.gray),
        );
        body.push(row);
    }

    // ── DESKTOP INTEGRATION ──
    body.push(Ln::new());
    body.push(Ln::styled(
        t.install_section_integration,
        theme.bold(theme.cyan),
    ));
    body.push(option_row(
        checkbox(install.entry),
        t.install_option_entry,
        install.selected == InstallRow::Entry,
        true,
        theme,
        g,
    ));
    body.push(option_row(
        checkbox(install.desktop),
        t.install_option_desktop,
        install.selected == InstallRow::Desktop,
        true,
        theme,
        g,
    ));
    body.push(option_row(
        checkbox(install.path_command),
        t.install_option_path,
        install.selected == InstallRow::Path,
        true,
        theme,
        g,
    ));
    // The tidy-up rides with the copy — dimmed while no copy is asked for.
    body.push(option_row(
        checkbox(install.trash_source && install.copy),
        t.install_option_trash_source,
        install.selected == InstallRow::Trash,
        install.copy,
        theme,
        g,
    ));

    // ── KEEP UPDATED ──
    body.push(Ln::new());
    body.push(Ln::styled(
        t.install_section_updates,
        theme.bold(theme.cyan),
    ));
    {
        let days = state.settings.update_check_interval_days;
        let mut row = Ln::new();
        if install.selected == InstallRow::Interval {
            row.push(g.mark, Style::new().fg(theme.rose));
            row.push(" ", Style::new());
        } else {
            row.push("  ", Style::new());
        }
        row.push(
            format!("{} ", t.update_interval_label),
            Style::new().fg(theme.text),
        );
        let value = format!("< {} >", rung_label(days, t));
        row.push(
            value,
            if install.selected == InstallRow::Interval {
                theme.bold(theme.pink)
            } else {
                Style::new().fg(theme.cyan)
            },
        );
        body.push(row);
    }

    // ── The actions ──
    body.push(Ln::new());
    let mut actions = Ln::new();
    for (index, label) in [t.cancel, t.confirm].into_iter().enumerate() {
        if index > 0 {
            actions.push("   ", Style::new());
        }
        let armed = install.selected == InstallRow::Actions && install.action == index;
        if armed {
            actions.push(g.mark, Style::new().fg(theme.rose));
            actions.push(format!(" [ {label} ]"), theme.bold(theme.pink));
        } else if install.busy && index == 1 {
            actions.push(format!("   {label}…   "), Style::new().fg(theme.gray));
        } else {
            actions.push(format!("   {label}   "), Style::new().fg(theme.cyan));
        }
    }
    let inner = cols.max(40).saturating_sub(4);
    let mut centered = Ln::new();
    centered.gap(inner.saturating_sub(actions.width()) / 2, None);
    centered.push_ln(&actions);
    body.push(centered);

    if !install.note.is_empty() {
        body.push(Ln::styled(
            install.note.clone(),
            Style::new().fg(theme.green),
        ));
    }

    // The custom-folder prompt rides the page's last line while open.
    if let Some(typed) = &install.prompt {
        let mut prompt = Ln::new();
        prompt.push(t.install_choose_folder, Style::new());
        prompt.push(" ", Style::new());
        prompt.push(typed, Style::new().fg(theme.cyan));
        prompt.push("_", Style::new());
        body.push(Ln::new());
        body.push(prompt);
    }

    draw_screen_with_islands(
        t.install_title,
        t.tui_foot_install_page,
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
        Screen::Install,
    )
}

/// One checkbox row — the marker rides the focused row, the label beside
/// the box. `enabled = false` dims the row (the tidy-up while no copy is
/// asked for).
fn option_row(
    mark: &str,
    label: &str,
    focused: bool,
    enabled: bool,
    theme: &TuiTheme,
    g: &Glyphs,
) -> Ln {
    let mut row = Ln::new();
    if focused {
        row.push(g.mark, Style::new().fg(theme.rose));
        row.push(" ", Style::new());
    } else {
        row.push("  ", Style::new());
    }
    let value_color = if !enabled {
        theme.gray
    } else if focused {
        theme.pink
    } else {
        theme.text
    };
    row.push(mark, Style::new().fg(if enabled { theme.pink } else { theme.gray }));
    let style = if focused && enabled {
        theme.bold(value_color)
    } else {
        Style::new().fg(value_color)
    };
    row.push(format!(" {label}"), style);
    row
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    // The custom-folder prompt owns every key while it is open.
    if let Some(typed) = state.install.prompt.clone() {
        match key {
            TuiKey::Esc => {
                state.install.prompt = None;
                Outcome::Redraw
            }
            TuiKey::Enter => {
                state.install.prompt = None;
                if !typed.trim().is_empty() {
                    // v0.9.96: a typed `~/…` expands through the shared
                    // backend rule — the GUI's native picker hands back
                    // absolute paths, so the terminal's typed answer gets
                    // the same treatment before it joins the ring.
                    state.install.folder = InstallFolder::Custom(
                        sakura_netscope_core::platform::desktop_entry::expand_user_path(&typed),
                    );
                    state.install.picker = false;
                }
                Outcome::Redraw
            }
            TuiKey::Backspace => {
                let mut typed = typed;
                typed.pop();
                state.install.prompt = Some(typed);
                Outcome::Redraw
            }
            TuiKey::Char(character) => {
                let mut typed = typed;
                typed.push(*character);
                state.install.prompt = Some(typed);
                Outcome::Redraw
            }
            _ => Outcome::Ignore,
        }
    } else {
        match key {
            TuiKey::Esc | TuiKey::Char('a') | TuiKey::Char('A') => Outcome::Back,
            TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
                let current = ROW_ORDER
                    .iter()
                    .position(|row| *row == state.install.selected)
                    .unwrap_or(0);
                let mut next = current.saturating_sub(1);
                // The folder sub-choice only exists while the copy is on.
                if ROW_ORDER[next] == InstallRow::Folder && !state.install.copy {
                    next = next.saturating_sub(1);
                }
                state.install.selected = ROW_ORDER[next];
                Outcome::Redraw
            }
            TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
                let current = ROW_ORDER
                    .iter()
                    .position(|row| *row == state.install.selected)
                    .unwrap_or(0);
                let mut next = (current + 1).min(ROW_ORDER.len() - 1);
                if ROW_ORDER[next] == InstallRow::Folder && !state.install.copy {
                    next = (next + 1).min(ROW_ORDER.len() - 1);
                }
                state.install.selected = ROW_ORDER[next];
                Outcome::Redraw
            }
            TuiKey::Left | TuiKey::Char('h') | TuiKey::Char('H') => step(state, -1),
            TuiKey::Right | TuiKey::Char('l') | TuiKey::Char('L') => step(state, 1),
            TuiKey::Tab => {
                let current = ROW_ORDER
                    .iter()
                    .position(|row| *row == state.install.selected)
                    .unwrap_or(0);
                let mut next = (current + 1) % ROW_ORDER.len();
                if ROW_ORDER[next] == InstallRow::Folder && !state.install.copy {
                    next = (next + 1) % ROW_ORDER.len();
                }
                state.install.selected = ROW_ORDER[next];
                Outcome::Redraw
            }
            // Space toggles the focused checkbox; Enter toggles too (and
            // runs the armed action button on the actions row). v0.9.94:
            // the decoder delivers the spacebar as `TuiKey::Space` — the
            // old `Char(' ')` arm was dead code and the spacebar never
            // toggled (the field report: «باید با space بشه گذینه رو روشن
            // و خاموش کرد»).
            TuiKey::Space | TuiKey::Enter => activate(state),
            // `c` on the folder row opens the custom-path prompt (the GUI
            // dialog's file picker's terminal face).
            TuiKey::Char('c') | TuiKey::Char('C')
                if state.install.selected == InstallRow::Folder =>
            {
                state.install.prompt = Some(String::new());
                Outcome::Redraw
            }
            _ => Outcome::Ignore,
        }
    }
}

/// Left/Right on the focused row: the folder choice and the interval
/// ladder step, the action pair walks its buttons.
/// v0.9.96: the folder ring is `~/Applications → ~/AppImages → <the
/// custom folder when set> → Choose installation folder…` — the picker
/// door is a first-class entry, so the choice is visible on the row
/// itself (the GUI dialog's file-picker button in terminal form).
fn step(state: &mut AppState, direction: i32) -> Outcome {
    match state.install.selected {
        InstallRow::Folder => {
            // Applications → AppImages → Custom (when one is set) → the
            // Choose-folder entry → back.
            let custom = match &state.install.folder {
                InstallFolder::Custom(path) => Some(path.clone()),
                _ => None,
            };
            let mut ring: Vec<InstallFolder> = vec![
                InstallFolder::Applications,
                InstallFolder::AppImages,
            ];
            if let Some(path) = custom {
                ring.push(InstallFolder::Custom(path));
            }
            // The picker entry rides the ring's tail; the walk parks on
            // it instead of consuming a folder.
            let picker_stop = ring.len();
            let current = if state.install.picker {
                picker_stop
            } else {
                ring.iter()
                    .position(|candidate| *candidate == state.install.folder)
                    .unwrap_or(0)
            };
            let next = (current as i32 + direction).rem_euclid(ring.len() as i32 + 1) as usize;
            if next == picker_stop {
                state.install.picker = true;
            } else {
                state.install.picker = false;
                state.install.folder = ring[next].clone();
            }
            Outcome::Redraw
        }
        InstallRow::Interval => {
            let current = UPDATE_INTERVAL_RUNGS
                .iter()
                .position(|rung| *rung == state.settings.update_check_interval_days)
                .unwrap_or(0);
            let next = ((current as i32 + direction).clamp(
                0,
                UPDATE_INTERVAL_RUNGS.len() as i32 - 1,
            )) as usize;
            state.settings.update_check_interval_days = UPDATE_INTERVAL_RUNGS[next];
            state.settings.validate();
            state.save_settings();
            Outcome::Redraw
        }
        InstallRow::Actions => {
            state.install.action =
                (state.install.action as i32 + direction).rem_euclid(2) as usize;
            Outcome::Redraw
        }
        _ => Outcome::Ignore,
    }
}

/// Space / Enter on the focused row: the checkboxes flip, the actions run.
/// v0.9.94: an option row NEVER runs the install — only the armed button
/// on the actions row does (Blueprint §22.10).
fn activate(state: &mut AppState) -> Outcome {
    let install = &mut state.install;
    match install.selected {
        InstallRow::Copy => {
            install.copy = !install.copy;
            Outcome::Redraw
        }
        InstallRow::Folder => {
            // v0.9.96: parked on the Choose-folder entry, Space/Enter
            // opens the path prompt (the GUI dialog's picker); anywhere
            // else the ring steps forward like every other ring choice.
            if state.install.picker {
                state.install.prompt = Some(String::new());
                Outcome::Redraw
            } else {
                step(state, 1)
            }
        }
        InstallRow::Entry => {
            install.entry = !install.entry;
            Outcome::Redraw
        }
        InstallRow::Desktop => {
            install.desktop = !install.desktop;
            Outcome::Redraw
        }
        InstallRow::Path => {
            install.path_command = !install.path_command;
            Outcome::Redraw
        }
        InstallRow::Trash => {
            // The tidy-up only answers while a copy is asked for.
            if install.copy {
                install.trash_source = !install.trash_source;
            }
            Outcome::Redraw
        }
        InstallRow::Interval => step(state, 1),
        InstallRow::Actions => {
            if install.action == 0 {
                // Cancel — back to where the page was opened from.
                // v0.9.97: INERT while a run is in flight (the GUI locks
                // its dialog buttons mid-run); Esc stays the terminal's
                // own walk-away and the in-flight guard keeps that safe.
                if install.busy {
                    Outcome::Redraw
                } else {
                    Outcome::Back
                }
            } else if install.busy {
                Outcome::Redraw
            } else {
                // Confirm — the exact options the GUI dialog collects, run
                // through the SAME shared backend.
                let options = sakura_netscope_core::platform::desktop_entry::InstallOptions {
                    copy_destination: if install.copy {
                        Some(install.folder.clone())
                    } else {
                        None
                    },
                    desktop_entry: install.entry,
                    desktop_shortcut: install.desktop,
                    add_to_path: install.path_command,
                    trash_source: install.trash_source && install.copy,
                };
                // v0.9.97: `busy` is the page's synchronous face (set
                // here, cleared by `InstallDone`); the handler's own
                // `in_flight` flag enforces ONE run at a time.
                install.busy = true;
                install.note.clear();
                state.send(CoreMsg::RunInstall(options));
                Outcome::Redraw
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Install page carries the GUI dialog's own checkbox family —
    /// every shared option renders, and the confirm builds the exact
    /// `InstallOptions` the GUI dialog collects.
    #[test]
    fn the_install_page_carries_the_dialogs_options() {
        let settings = sakura_netscope_core::model::Settings::default_for_system();
        let (mut app, _rx) = crate::app::AppState::for_renderer_tests(
            settings,
            Vec::new(),
            crate::theme::ColorCap::TrueColor,
            false,
        );
        app.cols = 120;
        app.rows = 40;
        let frame = render(&app, app.cols, app.rows);
        let all = frame.iter().map(Ln::plain).collect::<Vec<_>>().join("\n");
        assert!(all.contains(sakura_netscope_core::i18n::EN.install_option_home));
        assert!(all.contains(sakura_netscope_core::i18n::EN.install_option_entry));
        assert!(all.contains(sakura_netscope_core::i18n::EN.install_option_path));
        assert!(
            all.contains(sakura_netscope_core::i18n::EN.install_option_trash_source),
            "the tidy-up option renders"
        );
        // v0.9.94: the actions row is the shared Cancel / Confirm pair.
        assert!(all.contains(sakura_netscope_core::i18n::EN.cancel));
        assert!(all.contains(sakura_netscope_core::i18n::EN.confirm));
    }

    /// v0.9.94 (the field report): the spacebar TOGGLES the focused
    /// checkbox, Enter toggles too, and NEITHER ever starts the install
    /// from an option row — the install runs only from the explicit
    /// Confirm button on the actions row.
    #[test]
    fn space_and_enter_toggle_and_never_install() {
        let settings = sakura_netscope_core::model::Settings::default_for_system();
        let (mut app, mut rx) = crate::app::AppState::for_renderer_tests(
            settings,
            Vec::new(),
            crate::theme::ColorCap::TrueColor,
            false,
        );
        app.screen = Screen::Install;

        // Space toggles the copy checkbox (the real decoder delivers
        // `TuiKey::Space`, not `Char(' ')`).
        let before = app.install.copy;
        assert_eq!(handle_key(&mut app, &TuiKey::Space), Outcome::Redraw);
        assert_ne!(app.install.copy, before, "Space toggles the checkbox");

        // Enter toggles it back — still no install.
        assert_eq!(handle_key(&mut app, &TuiKey::Enter), Outcome::Redraw);
        assert_eq!(app.install.copy, before, "Enter toggles the checkbox back");

        // Enter and Space on EVERY option row never queue an install (the
        // interval ladder is skipped here — its step persists settings).
        for row in [
            InstallRow::Copy,
            InstallRow::Folder,
            InstallRow::Entry,
            InstallRow::Desktop,
            InstallRow::Path,
            InstallRow::Trash,
        ] {
            app.install.selected = row;
            let _ = handle_key(&mut app, &TuiKey::Enter);
            let _ = handle_key(&mut app, &TuiKey::Space);
        }
        assert!(
            rx.try_recv().is_err(),
            "no CoreMsg was sent while toggling the option rows"
        );

        // The actions row: CANCEL is armed by default (§22.10 — the
        // destructive primary is never implicitly active).
        app.install.selected = InstallRow::Actions;
        app.install.action = 0;
        assert_eq!(handle_key(&mut app, &TuiKey::Enter), Outcome::Back);
        assert!(rx.try_recv().is_err(), "cancel sends nothing");

        // Confirm on the actions row is the ONE path that installs.
        app.install.selected = InstallRow::Actions;
        app.install.action = 1;
        assert_eq!(handle_key(&mut app, &TuiKey::Enter), Outcome::Redraw);
        assert!(app.install.busy, "the install is in flight");
        assert!(matches!(
            rx.try_recv(),
            Ok(CoreMsg::RunInstall(_))
        ));
    }

    /// v0.9.96 (the report: «وقتی هم نصب میکنی نمیتونی انتخواب کنی کجا
    /// بره فایل نصب»): the folder ring walks `~/Applications → ~/AppImages
    /// → Choose installation folder…`, Space/Enter parked on the Choose
    /// entry opens the path prompt, a typed `~/…` path EXPANDS like the
    /// GUI's native picker answer, and the accepted folder rides the
    /// confirm as the custom destination.
    #[test]
    fn the_folder_ring_carries_the_choose_entry_and_expands_tilde() {
        let settings = sakura_netscope_core::model::Settings::default_for_system();
        let (mut app, mut rx) = crate::app::AppState::for_renderer_tests(
            settings,
            Vec::new(),
            crate::theme::ColorCap::TrueColor,
            false,
        );
        app.screen = Screen::Install;
        app.cols = 120;
        app.rows = 40;
        app.install.selected = InstallRow::Folder;
        assert!(
            !app.install.picker,
            "the ring opens on the real folder, never the picker entry"
        );

        // Right walks the ring: Applications → AppImages → the Choose entry.
        assert_eq!(handle_key(&mut app, &TuiKey::Right), Outcome::Redraw);
        assert!(matches!(app.install.folder, InstallFolder::AppImages));
        assert!(!app.install.picker);
        assert_eq!(handle_key(&mut app, &TuiKey::Right), Outcome::Redraw);
        assert!(
            app.install.picker,
            "the ring parks on the Choose-folder entry — the visible door"
        );

        // Space on the Choose entry opens the prompt (still no install).
        assert_eq!(handle_key(&mut app, &TuiKey::Space), Outcome::Redraw);
        assert!(app.install.prompt.is_some(), "the path prompt opened");
        assert!(rx.try_recv().is_err(), "opening the prompt installs nothing");

        // Type ~/MyApps and accept — the tilde expands through the shared
        // backend rule, exactly like the GUI picker's absolute answer.
        for character in "~/MyApps".chars() {
            assert_eq!(
                handle_key(&mut app, &TuiKey::Char(character)),
                Outcome::Redraw
            );
        }
        assert_eq!(handle_key(&mut app, &TuiKey::Enter), Outcome::Redraw);
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        match &app.install.folder {
            InstallFolder::Custom(path) => {
                assert_eq!(path, &home.join("MyApps"), "the typed ~ expanded");
            }
            other => panic!("the typed folder joined the ring: {other:?}"),
        }
        assert!(!app.install.picker, "the ring left the picker entry");

        // The custom folder renders on the row — the dialog's checked
        // custom radio row in terminal form.
        let frame = render(&app, app.cols, app.rows);
        let all = frame.iter().map(Ln::plain).collect::<Vec<_>>().join("\n");
        assert!(all.contains("MyApps"), "the custom folder shows: {all}");

        // Confirm builds the custom destination — the exact options the
        // GUI dialog collects for its picked folder.
        app.install.selected = InstallRow::Actions;
        app.install.action = 1;
        assert_eq!(handle_key(&mut app, &TuiKey::Enter), Outcome::Redraw);
        assert!(matches!(
            rx.try_recv(),
            Ok(CoreMsg::RunInstall(options))
                if matches!(options.copy_destination, Some(InstallFolder::Custom(_)))
        ));

        // The custom folder is followed by the Choose entry, and walking
        // past it returns to the two home folders (the custom row retires
        // with the walk exactly like the GUI dialog's radio group, where
        // picking another folder replaces the picked path).
        app.install.selected = InstallRow::Folder;
        assert_eq!(handle_key(&mut app, &TuiKey::Right), Outcome::Redraw);
        assert!(
            app.install.picker,
            "the custom folder is followed by the Choose entry"
        );
        assert_eq!(handle_key(&mut app, &TuiKey::Right), Outcome::Redraw);
        assert!(matches!(app.install.folder, InstallFolder::Applications));
        assert!(!app.install.picker, "the ring wraps back around");
        assert_eq!(handle_key(&mut app, &TuiKey::Right), Outcome::Redraw);
        assert!(matches!(app.install.folder, InstallFolder::AppImages));
        assert_eq!(handle_key(&mut app, &TuiKey::Right), Outcome::Redraw);
        assert!(
            app.install.picker,
            "the home folders are still followed by the Choose entry"
        );
    }
}
