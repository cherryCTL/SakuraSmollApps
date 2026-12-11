//! v0.9.93: the dedicated UNINSTALL page — the terminal twin of the GUI's
//! UninstallPage: the removable-items list with PER-ITEM selection (the
//! GUI's checkboxes), the size and the first path beside every row, the
//! v0.9.80 BACKUP switch («اپی که نصب شده رو کات میکنه میزاره توی
//! /Desktop»), the Clean action and the farewell line.
//!
//! v0.9.94 (Blueprint §22.10, the field report): the page walks three
//! focus areas — the item rows, the backup switch, then the trailing
//! `[ Cancel ] [ Confirm ]` pair. Space AND Enter toggle the focused
//! item / flip the switch; NEITHER ever runs the removal (the v0.9.93
//! page ran the clean the moment any item was selected — the report:
//! «الان وقتی enter رو میزنی درجا نصب میکنه»). The removal runs ONLY
//! from the explicit Confirm button, and the pair opens with CANCEL
//! armed — the destructive primary is never implicitly active.
//!
//! The page speaks the GUI's own design language: labelled sections
//! (REMOVABLE ITEMS / BACKUP), the rounded rows, the hairline footer —
//! no introductory copy, no warnings (the page is its controls plus the
//! farewell line).

use super::{Outcome, Screen, draw_screen_with_islands};
use crate::app::{AppState, CoreMsg};
use crate::glyphs::Glyphs;
use crate::line::Ln;
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;
use sakura_netscope_core::services::cleaner::CleanupItem;

/// v0.9.94: the page's focus areas, in walk order — the item rows, the
/// backup switch, then the Cancel / Confirm pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UninstallFocus {
    Items,
    Backup,
    Actions,
}

impl UninstallFocus {
    fn next(self) -> Self {
        match self {
            Self::Items => Self::Backup,
            Self::Backup => Self::Actions,
            Self::Actions => Self::Items,
        }
    }

    fn previous(self) -> Self {
        match self {
            Self::Items => Self::Actions,
            Self::Backup => Self::Items,
            Self::Actions => Self::Backup,
        }
    }
}

/// v0.9.93: the Uninstall page's transient state — the discovered items,
/// the per-item selection (the ids the GUI's checkboxes own), the backup
/// switch and the run's notes. v0.9.94 adds the focus walk and the armed
/// action button (CANCEL by default — §22.10).
#[derive(Clone, Debug)]
pub struct UninstallState {
    pub items: Vec<CleanupItem>,
    /// The selected item ids (the GUI's checkbox set; empty by default).
    pub selected: Vec<String>,
    /// The v0.9.80 backup switch — OFF by default (the GUI's own default).
    pub backup: bool,
    /// The focused area (items / backup / actions).
    pub focus: UninstallFocus,
    /// The item-row cursor.
    pub selected_row: usize,
    /// The armed action button — 0 Cancel, 1 Confirm.
    pub action: usize,
    /// The removal note after a run.
    pub note: String,
    /// The backup run's own note.
    pub backup_note: String,
    /// True while a removal run is in flight.
    pub busy: bool,
    /// v0.9.97: the HANDLER's own in-flight flag — unlike `busy` (the
    /// page's synchronous face) it is never reset by a page re-entry,
    /// so a second Confirm can never start a second removal run (the
    /// GUI's shell-level signal equivalent).
    pub in_flight: bool,
}

impl Default for UninstallState {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            selected: Vec::new(),
            backup: false,
            focus: UninstallFocus::Items,
            selected_row: 0,
            action: 0,
            note: String::new(),
            backup_note: String::new(),
            busy: false,
            in_flight: false,
        }
    }
}

/// v0.9.93: (re)discover the cleanup items on page entry — the same
/// `discover_cleanup_items` walk the GUI page runs on every visit.
/// v0.9.94: the focus walk restarts on the item rows with CANCEL armed.
/// v0.9.97: a run IN FLIGHT survives the re-entry — the busy flag is
/// cleared only by `UninstallDone`, never here (the GUI's own rule: its
/// cleanup signal is shell-level and navigation never resets it, so
/// re-opening the page mid-run could never re-arm a second Confirm).
pub fn refresh_items(state: &mut AppState) {
    state.uninstall.items = sakura_netscope_core::services::cleaner::discover_cleanup_items();
    // Drop selections that no longer exist; keep the rest.
    let ids: Vec<String> = state
        .uninstall
        .items
        .iter()
        .filter(|item| item.exists)
        .map(|item| item.id.clone())
        .collect();
    state.uninstall.selected.retain(|id| ids.contains(id));
    state.uninstall.selected_row = 0;
    state.uninstall.focus = UninstallFocus::Items;
    state.uninstall.action = 0;
}

/// True when at least one existing item is selected for removal.
fn any_selected(state: &AppState) -> bool {
    state
        .uninstall
        .items
        .iter()
        .any(|item| item.exists && state.uninstall.selected.contains(&item.id))
}

pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());
    let uninstall = &state.uninstall;
    let mut body: Vec<Ln> = Vec::new();

    // ── REMOVABLE ITEMS ──
    body.push(Ln::styled(
        t.uninstall_section_items,
        theme.bold(theme.cyan),
    ));
    if uninstall.items.is_empty() {
        body.push(Ln::styled(
            t.tui_collecting_tools,
            Style::new().fg(theme.gray),
        ));
    }
    for (index, item) in uninstall.items.iter().enumerate() {
        let checked = item.exists && uninstall.selected.contains(&item.id);
        let focused = uninstall.focus == UninstallFocus::Items && index == uninstall.selected_row;
        let mut row = Ln::new();
        if focused {
            row.push(g.mark, Style::new().fg(theme.rose));
            row.push(" ", Style::new());
        } else {
            row.push("  ", Style::new());
        }
        // The checkbox — dimmed for a missing item.
        row.push(
            if checked { "[x]" } else { "[ ]" },
            Style::new().fg(if item.exists { theme.pink } else { theme.gray }),
        );
        let label = t.cleanup_item_label(&item.id);
        let size_label = if item.exists {
            t.byte_size(item.size_bytes)
        } else {
            t.uninstall_missing.to_string()
        };
        if focused && item.exists {
            row.push(format!(" {label}"), theme.bold(theme.pink));
        } else {
            row.push(
                format!(" {label}"),
                Style::new().fg(if item.exists { theme.text } else { theme.gray }),
            );
        }
        // The size rides the right side of the label column.
        row.push(format!("  {size_label}"), Style::new().fg(theme.cyan));
        if let Some(path) = item.paths.first() {
            row.push(
                format!("  {}", path.display()),
                Style::new().fg(theme.gray),
            );
        }
        body.push(row);
    }

    // ── BACKUP ──
    body.push(Ln::new());
    body.push(Ln::styled(
        t.uninstall_section_backup,
        theme.bold(theme.cyan),
    ));
    {
        let focused = uninstall.focus == UninstallFocus::Backup;
        let mut row = Ln::new();
        if focused {
            row.push(g.mark, Style::new().fg(theme.rose));
            row.push(" ", Style::new());
        } else {
            row.push("  ", Style::new());
        }
        let switch = format!("[ ] {} ", t.uninstall_backup_label);
        if focused {
            row.push(switch, theme.bold(theme.pink));
        } else {
            row.push(switch, theme.bold(theme.pink));
        }
        if uninstall.backup {
            row.push(t.state_on, Style::new().fg(theme.green));
        } else {
            row.push(t.state_off, Style::new().fg(theme.gray));
        }
        row.push(
            format!("   (b)"),
            Style::new().fg(theme.gray),
        );
        body.push(row);
    }

    // ── The Cancel / Confirm pair + the notes ──
    body.push(Ln::new());
    let mut actions = Ln::new();
    for (index, label) in [t.cancel, t.confirm].into_iter().enumerate() {
        if index > 0 {
            actions.push("   ", Style::new());
        }
        let armed = uninstall.focus == UninstallFocus::Actions && uninstall.action == index;
        let enabled = index == 0 || (any_selected(state) && !uninstall.busy);
        if armed {
            actions.push(g.mark, Style::new().fg(theme.rose));
            actions.push(format!(" [ {label} ]"), theme.bold(theme.pink));
        } else if index == 1 && uninstall.busy {
            actions.push(format!("   {label}…   "), Style::new().fg(theme.gray));
        } else if enabled {
            actions.push(format!("   {label}   "), Style::new().fg(theme.cyan));
        } else {
            actions.push(format!("   {label}   "), Style::new().fg(theme.gray));
        }
    }
    let inner = cols.max(40).saturating_sub(4);
    let mut centered = Ln::new();
    centered.gap(inner.saturating_sub(actions.width()) / 2, None);
    centered.push_ln(&actions);
    body.push(centered);

    if !uninstall.note.is_empty() {
        body.push(Ln::styled(
            uninstall.note.clone(),
            Style::new().fg(theme.green),
        ));
    }
    if !uninstall.backup_note.is_empty() {
        body.push(Ln::styled(
            uninstall.backup_note.clone(),
            Style::new().fg(theme.green),
        ));
    }
    body.push(Ln::new());
    body.push(Ln::styled(
        t.uninstall_farewell,
        Style::new().fg(theme.gray),
    ));

    draw_screen_with_islands(
        t.nav_uninstall,
        t.tui_foot_uninstall_page,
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
        Screen::Uninstall,
    )
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    match key {
        TuiKey::Esc | TuiKey::Char('a') | TuiKey::Char('A') => Outcome::Back,
        // The backup quick chord stays live from anywhere on the page.
        TuiKey::Char('b') | TuiKey::Char('B') => {
            state.uninstall.backup = !state.uninstall.backup;
            Outcome::Redraw
        }
        // v0.9.94: Up/Down walks the three focus areas vertically — the
        // item cursor inside Items, then the backup switch, then the
        // buttons.
        TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
            match state.uninstall.focus {
                UninstallFocus::Items => {
                    if state.uninstall.selected_row > 0 {
                        state.uninstall.selected_row -= 1;
                    } else {
                        state.uninstall.focus = state.uninstall.focus.previous();
                    }
                }
                _ => state.uninstall.focus = state.uninstall.focus.previous(),
            }
            Outcome::Redraw
        }
        TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
            match state.uninstall.focus {
                UninstallFocus::Items => {
                    if state.uninstall.selected_row + 1 < state.uninstall.items.len() {
                        state.uninstall.selected_row += 1;
                    } else {
                        state.uninstall.focus = state.uninstall.focus.next();
                    }
                }
                _ => state.uninstall.focus = state.uninstall.focus.next(),
            }
            Outcome::Redraw
        }
        TuiKey::Tab => {
            state.uninstall.focus = state.uninstall.focus.next();
            Outcome::Redraw
        }
        TuiKey::BackTab => {
            state.uninstall.focus = state.uninstall.focus.previous();
            Outcome::Redraw
        }
        // Left/Right walks the buttons while the actions row is focused.
        TuiKey::Left | TuiKey::Char('h') | TuiKey::Char('H') => step(state, -1),
        TuiKey::Right | TuiKey::Char('l') | TuiKey::Char('L') => step(state, 1),
        // v0.9.94 (the field report): Space AND Enter toggle the focused
        // item / flip the backup switch — the real decoder delivers the
        // spacebar as `TuiKey::Space` (the old `Char(' ')` arm was dead
        // code). NEITHER runs the removal: the clean runs only from the
        // explicit Confirm button on the actions row.
        TuiKey::Space | TuiKey::Enter => activate(state),
        _ => Outcome::Ignore,
    }
}

/// Left/Right on the focused area: only the action pair walks its buttons.
fn step(state: &mut AppState, direction: i32) -> Outcome {
    match state.uninstall.focus {
        UninstallFocus::Actions => {
            state.uninstall.action =
                (state.uninstall.action as i32 + direction).rem_euclid(2) as usize;
            Outcome::Redraw
        }
        _ => Outcome::Ignore,
    }
}

/// Space / Enter on the focused area: the item checkbox flips, the backup
/// switch flips, the action pair runs the armed button.
fn activate(state: &mut AppState) -> Outcome {
    match state.uninstall.focus {
        UninstallFocus::Items => {
            toggle_focused(state);
            Outcome::Redraw
        }
        UninstallFocus::Backup => {
            state.uninstall.backup = !state.uninstall.backup;
            Outcome::Redraw
        }
        UninstallFocus::Actions => {
            if state.uninstall.action == 0 {
                // Cancel — back to where the page was opened from.
                // v0.9.97: INERT while a run is in flight (the GUI locks
                // its dialog buttons mid-run); Esc stays the terminal's
                // own walk-away and the in-flight guard keeps that safe.
                if state.uninstall.busy {
                    Outcome::Redraw
                } else {
                    Outcome::Back
                }
            } else if state.uninstall.busy || !any_selected(state) {
                // Nothing selected (or a run already in flight): the
                // confirm stays inert.
                Outcome::Redraw
            } else {
                // Confirm — the selected ids and the backup switch, run
                // through the SAME shared cleaner the GUI page rides.
                // v0.9.97: `busy` is the page's synchronous face (set
                // here, cleared by `UninstallDone`); the handler's own
                // `in_flight` flag is what enforces ONE run at a time.
                state.uninstall.busy = true;
                state.uninstall.note.clear();
                state.uninstall.backup_note.clear();
                let ids = state.uninstall.selected.clone();
                let backup = state.uninstall.backup;
                state.send(CoreMsg::RunUninstall(ids, backup));
                Outcome::Redraw
            }
        }
    }
}

/// Toggle the focused item's checkbox — a missing item never selects (the
/// GUI's own disabled checkbox).
fn toggle_focused(state: &mut AppState) {
    let Some(item) = state
        .uninstall
        .items
        .get(state.uninstall.selected_row)
        .cloned()
    else {
        return;
    };
    if !item.exists {
        return;
    }
    if state.uninstall.selected.contains(&item.id) {
        state.uninstall.selected.retain(|id| *id != item.id);
    } else {
        state.uninstall.selected.push(item.id.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The page's own contract: per-item selection, the backup switch and
    /// the Cancel / Confirm pair — the GUI Uninstall page's control set.
    #[test]
    fn the_uninstall_page_carries_the_gui_controls() {
        let settings = sakura_netscope_core::model::Settings::default_for_system();
        let (mut app, _rx) = crate::app::AppState::for_renderer_tests(
            settings,
            Vec::new(),
            crate::theme::ColorCap::TrueColor,
            false,
        );
        app.uninstall.items =
            sakura_netscope_core::services::cleaner::discover_cleanup_items();
        app.cols = 120;
        app.rows = 44;
        let frame = render(&app, app.cols, app.rows);
        let all = frame.iter().map(Ln::plain).collect::<Vec<_>>().join("\n");
        assert!(
            all.contains(sakura_netscope_core::i18n::EN.uninstall_section_items),
            "the removable-items section renders"
        );
        assert!(
            all.contains(sakura_netscope_core::i18n::EN.uninstall_backup_label),
            "the backup switch renders"
        );
        // v0.9.94: the actions row is the shared Cancel / Confirm pair.
        assert!(all.contains(sakura_netscope_core::i18n::EN.cancel));
        assert!(all.contains(sakura_netscope_core::i18n::EN.confirm));
        // The selection is per-item: toggling one row selects exactly it.
        let first_existing = app
            .uninstall
            .items
            .iter()
            .position(|item| item.exists);
        if let Some(index) = first_existing {
            app.uninstall.selected_row = index;
            toggle_focused(&mut app);
            assert_eq!(app.uninstall.selected.len(), 1);
            assert_eq!(
                app.uninstall.selected[0],
                app.uninstall.items[index].id
            );
        }
    }

    /// v0.9.94 (the field report): Enter on an item row NEVER runs the
    /// removal — not even with items already selected (the v0.9.93 page
    /// cleaned the moment anything was selected). The removal runs only
    /// from the explicit Confirm button, and Cancel is armed by default.
    #[test]
    fn enter_never_cleans_and_confirm_is_explicit() {
        let settings = sakura_netscope_core::model::Settings::default_for_system();
        let (mut app, mut rx) = crate::app::AppState::for_renderer_tests(
            settings,
            Vec::new(),
            crate::theme::ColorCap::TrueColor,
            false,
        );
        app.screen = Screen::Uninstall;
        // Two fake existing items drive the walk without touching disk.
        app.uninstall.items = vec![
            CleanupItem {
                id: "config".to_string(),
                exists: true,
                size_bytes: 10,
                paths: vec![std::path::PathBuf::from("/tmp/a")],
            },
            CleanupItem {
                id: "cache".to_string(),
                exists: true,
                size_bytes: 20,
                paths: vec![std::path::PathBuf::from("/tmp/b")],
            },
        ];

        // Enter selects the first item (the old bug ran the clean here).
        assert_eq!(handle_key(&mut app, &TuiKey::Enter), Outcome::Redraw);
        assert_eq!(app.uninstall.selected.len(), 1);

        // Down + Enter selects the second — STILL no removal.
        assert_eq!(handle_key(&mut app, &TuiKey::Down), Outcome::Redraw);
        assert_eq!(handle_key(&mut app, &TuiKey::Enter), Outcome::Redraw);
        assert_eq!(app.uninstall.selected.len(), 2);
        assert!(
            rx.try_recv().is_err(),
            "Enter on the item rows never queues a removal"
        );

        // Space toggles the focused item off (the real decoder delivers
        // `TuiKey::Space`, not `Char(' ')`).
        assert_eq!(handle_key(&mut app, &TuiKey::Space), Outcome::Redraw);
        assert_eq!(app.uninstall.selected.len(), 1);
        assert!(rx.try_recv().is_err());

        // Walk to the buttons: Cancel is armed by default (§22.10) and
        // sends nothing.
        assert_eq!(handle_key(&mut app, &TuiKey::Down), Outcome::Redraw);
        assert_eq!(app.uninstall.focus, UninstallFocus::Backup);
        assert_eq!(handle_key(&mut app, &TuiKey::Enter), Outcome::Redraw);
        assert!(app.uninstall.backup, "Enter flips the backup switch");
        assert_eq!(handle_key(&mut app, &TuiKey::Down), Outcome::Redraw);
        assert_eq!(app.uninstall.focus, UninstallFocus::Actions);
        assert_eq!(app.uninstall.action, 0, "cancel is armed by default");
        assert_eq!(handle_key(&mut app, &TuiKey::Enter), Outcome::Back);
        assert!(rx.try_recv().is_err(), "cancel sends nothing");

        // Confirm on the actions row is the ONE path that cleans.
        app.uninstall.focus = UninstallFocus::Actions;
        app.uninstall.action = 1;
        assert_eq!(handle_key(&mut app, &TuiKey::Enter), Outcome::Redraw);
        assert!(app.uninstall.busy, "the removal is in flight");
        assert!(matches!(
            rx.try_recv(),
            Ok(CoreMsg::RunUninstall(ids, _)) if ids.len() == 1
        ));
    }
}
