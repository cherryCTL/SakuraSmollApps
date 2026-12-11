//! The first-run Requirements/Setup screen — the Rust-owned TUI bootstrap
//! (Blueprint 4.1.0 §21.9), rendered in the exact Sakura NetScope terminal
//! language (framed Island, integrated title, grouped rows, Hints footer).
//!
//! Information hierarchy, straight from the reference panel:
//!
//! 1. `MUST BE INSTALLED` — requirements without which the shared launcher,
//!    Core or a specific frontend cannot start safely.
//! 2. `BETTER TO INSTALL` — recommended dependencies that improve capabilities.
//! 3. `OPTIONAL` — integrations that unlock one optional feature only.
//! 4. `RUN` — enabled only for a frontend whose mandatory requirements pass.
//!
//! v0.9.12: the DEFAULT INTERFACE section and the Recheck action are GONE.
//! The saved default interface changes only through the About page and F1
//! — running a frontend from here never rewrites it — so the actions row is
//! just `Run GUI` and `Run TUI`, one beside the other. The screen reuses the
//! same typed requirement manifest the Diagnostics page and the launcher
//! capability checks consume, shows copyable per-distribution install
//! commands (never running a package manager itself), and stays available
//! from `app --requirements`.

use crate::glyphs::Glyphs;
use crate::line::Ln;
use crate::screens::draw_screen;
use crate::term::{TerminalGuard, TuiKey, decode_key};
use crate::theme::{ColorCap, TuiTheme};
use ratatui::style::Style;
use ratatui::{Terminal, backend::CrosstermBackend};
use sakura_netscope_core::cli::Frontend;
use sakura_netscope_core::services::handoff;
use sakura_netscope_core::services::requirements::{
    self as requirement_service, Requirement, RequirementClass, RequirementStatus,
};
use std::io::{self, Stdout};
use std::time::Duration;

/// What the launcher/frontends should do after the screen closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BootstrapOutcome {
    /// Run the terminal interface in this process.
    RunTui,
    /// The graphical interface was started (spawned); exit cleanly.
    RunGui,
    /// The screen was closed without running anything.
    Exit,
}

/// One addressable row of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    Requirement(usize),
    Actions,
}

struct BootstrapState {
    requirements: Vec<Requirement>,
    distro: requirement_service::DistroFamily,
    /// Which focusable row owns the cursor (requirement rows and the actions
    /// row — the interface choice is gone, v0.9.12).
    focus: usize,
    /// Which of the two action buttons is armed: 0 Run GUI, 1 Run TUI.
    action: usize,
    note: String,
    cols: usize,
    rows: usize,
}

impl BootstrapState {
    fn new() -> Self {
        Self {
            requirements: requirement_service::collect_requirements(),
            distro: requirement_service::detect_distro(),
            focus: 0,
            action: 0,
            note: String::new(),
            cols: 80,
            rows: 24,
        }
    }

    /// The focusable row under the current focus index.
    fn focused_row(&self) -> Row {
        if self.focus < self.requirements.len() {
            Row::Requirement(self.focus)
        } else {
            Row::Actions
        }
    }

    fn focusable_count(&self) -> usize {
        self.requirements.len() + 1
    }

    fn gui_blocked(&self) -> Vec<&'static str> {
        requirement_service::frontend_gate(Frontend::Gui, &self.requirements)
    }

    fn tui_blocked(&self) -> Vec<&'static str> {
        requirement_service::frontend_gate(Frontend::Tui, &self.requirements)
    }

    fn missing_names(&self, ids: &[&str]) -> String {
        let names: Vec<&str> = self
            .requirements
            .iter()
            .filter(|requirement| ids.contains(&requirement.id))
            .map(|requirement| requirement.name)
            .collect();
        if names.is_empty() {
            ids.join(", ")
        } else {
            names.join(", ")
        }
    }
}

fn render(
    state: &BootstrapState,
    theme: &TuiTheme,
    g: &Glyphs,
    t: &sakura_netscope_core::i18n::Texts,
) -> Vec<Ln> {
    let mut content: Vec<Ln> = Vec::new();
    let mut last_class: Option<RequirementClass> = None;

    for (index, requirement) in state.requirements.iter().enumerate() {
        if last_class != Some(requirement.class) {
            content.push(Ln::new());
            content.push(Ln::styled(
                class_label(requirement.class, t),
                theme.bold(theme.pink),
            ));
            last_class = Some(requirement.class);
        }
        content.push(requirement_row(
            requirement,
            state.focused_row() == Row::Requirement(index),
            state,
            theme,
            g,
            t,
        ));
    }

    // RUN (§21.9 hierarchy, now directly after the requirements — v0.9.12
    // dropped the DEFAULT INTERFACE section that used to sit here), enabled
    // only for available frontends.
    let gui_blocked = state.gui_blocked();
    let tui_blocked = state.tui_blocked();
    content.push(Ln::new());
    content.push(Ln::styled(t.tui_run, theme.bold(theme.pink)));
    content.push(actions_row(
        state,
        theme,
        g,
        state.focused_row() == Row::Actions,
        t,
    ));
    let unavailable_line = |pattern: &str, names: &str| -> String {
        // "GUI unavailable — missing: {}. Install it and reopen the app."
        // → the short on-screen form without the trailing sentence.
        let filled = pattern.replacen("{}", names, 1);
        filled
            .split(". ")
            .next()
            .unwrap_or_default()
            .to_string()
    };
    if !gui_blocked.is_empty() {
        content.push(Ln::styled(
            format!(
                "  {}",
                unavailable_line(t.tui_note_gui_blocked, &state.missing_names(&gui_blocked))
            ),
            Style::new().fg(theme.red),
        ));
    }
    if !tui_blocked.is_empty() {
        content.push(Ln::styled(
            format!(
                "  {}",
                unavailable_line(t.tui_note_tui_blocked, &state.missing_names(&tui_blocked))
            ),
            Style::new().fg(theme.red),
        ));
    }
    if !gui_blocked.is_empty() || !tui_blocked.is_empty() {
        content.push(Ln::styled(
            format!("  {}", t.tui_run_blocked),
            Style::new().fg(theme.gray),
        ));
    }
    content.push(Ln::styled(
        format!("  {}", t.tui_default_note),
        Style::new().fg(theme.gray),
    ));
    if !state.note.is_empty() {
        content.push(Ln::new());
        content.push(Ln::styled(state.note.clone(), Style::new().fg(theme.green)));
    }

    draw_screen(
        t.requirements,
        t.tui_foot_requirements,
        &content,
        state.cols,
        state.rows,
        theme,
        g,
        true,
        t,
        // The pre-app bootstrap screens highlight nothing in the map.
        crate::screens::Screen::Diagnostics,
    )
}

/// v0.9.13: the localized requirement-class header.
fn class_label(class: RequirementClass, t: &sakura_netscope_core::i18n::Texts) -> &'static str {
    match class {
        RequirementClass::Must => t.req_class_must,
        RequirementClass::Better => t.req_class_better,
        RequirementClass::Optional => t.req_class_optional,
    }
}

/// v0.9.13: the localized requirement-scope caption.
fn scope_label(
    scope: &sakura_netscope_core::services::requirements::RequirementScope,
    t: &sakura_netscope_core::i18n::Texts,
) -> &'static str {
    use sakura_netscope_core::services::requirements::RequirementScope;
    match scope {
        RequirementScope::Shared => t.req_scope_shared,
        RequirementScope::Gui => t.req_scope_gui,
        RequirementScope::Tui => t.req_scope_tui,
        RequirementScope::Feature(_) => t.req_scope_feature,
    }
}

/// v0.9.13: the localized requirement-status word.
fn status_label(status: &RequirementStatus, t: &sakura_netscope_core::i18n::Texts) -> String {
    match status {
        RequirementStatus::Installed => t.tui_group_available.to_string(),
        RequirementStatus::Missing => t.tui_group_missing.to_string(),
        RequirementStatus::Incompatible => t.vpn_status_unsupported.to_string(),
        RequirementStatus::NotApplicable => t.value_na.to_string(),
        RequirementStatus::Unknown => t.tui_unknown.to_string(),
    }
}

fn requirement_row(
    requirement: &Requirement,
    focused: bool,
    state: &BootstrapState,
    theme: &TuiTheme,
    g: &Glyphs,
    t: &sakura_netscope_core::i18n::Texts,
) -> Ln {
    let mut row = Ln::new();
    if focused {
        row.push(g.mark, Style::new().fg(theme.rose));
        row.push(" ", Style::new());
    } else {
        row.push("  ", Style::new());
    }
    let status_style = match requirement.status {
        RequirementStatus::Installed => Style::new().fg(theme.green),
        RequirementStatus::Missing => Style::new().fg(theme.red),
        _ => Style::new().fg(theme.gray),
    };
    row.push(
        format!("{:<26}", requirement.name),
        if focused {
            theme.bold(theme.pink)
        } else {
            Style::new()
        },
    );
    row.push(
        format!("{:<8}", scope_label(&requirement.scope, t)),
        Style::new().fg(theme.cyan),
    );
    row.push(
        format!("{:<15}", status_label(&requirement.status, t)),
        status_style,
    );
    row.push(
        t.tool_purpose(requirement.name),
        Style::new().fg(theme.gray),
    );
    // The copyable install command for blocking rows (never executed here).
    if requirement.status == RequirementStatus::Missing
        && requirement.class == RequirementClass::Must
    {
        row.push(
            format!(
                "  {}",
                t.tui_install_hint
                    .replace("{}", &requirement.install_hint(state.distro))
            ),
            Style::new().fg(theme.yellow),
        );
    }
    row
}

fn actions_row(
    state: &BootstrapState,
    theme: &TuiTheme,
    g: &Glyphs,
    focused: bool,
    t: &sakura_netscope_core::i18n::Texts,
) -> Ln {
    let mut row = Ln::new();
    if focused {
        row.push(g.mark, Style::new().fg(theme.rose));
        row.push(" ", Style::new());
    } else {
        row.push("  ", Style::new());
    }
    // v0.9.12: two actions, no Recheck — and both Run buttons share ONE
    // treatment (available: bold green; blocked: muted gray).
    let labels = [
        (
            t.tui_run_gui,
            state.action == 0,
            if state.gui_blocked().is_empty() {
                theme.bold(theme.green)
            } else {
                Style::new().fg(theme.gray)
            },
        ),
        (
            t.tui_run_tui,
            state.action == 1,
            if state.tui_blocked().is_empty() {
                theme.bold(theme.green)
            } else {
                Style::new().fg(theme.gray)
            },
        ),
    ];
    for (label, armed, style) in labels {
        let shown = if armed {
            format!("[ {label} ]")
        } else {
            format!("  {label}  ")
        };
        row.push(shown, style);
        row.push("  ", Style::new());
    }
    row
}

/// Record the completed setup through the shared requirements service —
/// and NOTHING else (v0.9.12): the saved default interface is no longer
/// written from the bootstrap; only the About page and F1 change it.
fn persist_completion() {
    let _ = requirement_service::complete_setup(&requirement_service::collect_requirements());
}

/// Run the Requirements screen with a classic poll/read loop (no async
/// needed). The RAII terminal guard restores the user's shell on every exit
/// path; the graphical interface, when chosen, is started only after the
/// screen has closed and the terminal state was restored.
pub fn run_requirements(
    color_override: Option<ColorCap>,
    ascii: bool,
) -> anyhow::Result<BootstrapOutcome> {
    // Before preferences exist, the family default theme and Dark appearance
    // apply (Blueprint §21.9 bootstrap rendering); a stored preference is
    // honoured when one exists — including the per-appearance terminal
    // background choice (v0.9.12).
    let stored = sakura_netscope_core::persistence::AppPaths::discover()
        .load_settings()
        .unwrap_or_else(|_| sakura_netscope_core::model::Settings::default_for_system());
    let mut state = BootstrapState::new();

    let color_cap = ColorCap::detect(color_override);
    let theme = TuiTheme::resolve_from_settings(&stored, color_cap);
    let glyph_mode = if ascii {
        "ascii".to_string()
    } else {
        stored.tui_glyph_mode.clone()
    };
    let glyphs = Glyphs::resolve(&glyph_mode);
    // v0.9.83: the bootstrap speaks ENGLISH ONLY — the stored language
    // preference belongs to the GUI's bilingual interface.
    let t = sakura_netscope_core::i18n::texts(sakura_netscope_core::i18n::Language::En);

    let mut guard = TerminalGuard::enter()?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal: Terminal<CrosstermBackend<Stdout>> = Terminal::new(backend)?;

    let mut outcome = BootstrapOutcome::Exit;
    let mut dirty = true;
    let result = loop {
        if let Ok(area) = terminal.size() {
            let (cols, rows) = (area.width as usize, area.height as usize);
            if state.cols != cols || state.rows != rows {
                state.cols = cols;
                state.rows = rows;
                dirty = true;
            }
        }
        if dirty {
            let frame = render(&state, &theme, &glyphs, t);
            let painted = terminal.draw(|surface| {
                let area = surface.area();
                for (index, line) in frame.iter().enumerate().take(area.height as usize) {
                    surface.render_widget(
                        line.render(),
                        ratatui::layout::Rect {
                            x: 0,
                            y: index as u16,
                            width: area.width,
                            height: 1,
                        },
                    );
                }
            });
            if let Err(error) = painted {
                break Err(anyhow::anyhow!("painting: {error}"));
            }
            dirty = false;
        }

        // Poll instead of blocking forever so a stuck stream can never
        // freeze the screen; resize events arrive through the same read.
        if !crossterm::event::poll(Duration::from_millis(250))? {
            continue;
        }
        let event = crossterm::event::read()?;
        let crossterm::event::Event::Key(key_event) = event else {
            continue;
        };
        let Some(key) = decode_key(key_event) else {
            continue;
        };
        match key {
            // The shared quit chord and the quick-quit alias close the
            // screen; the launcher re-opens it on the next no-argument
            // launch until a valid setup record exists.
            TuiKey::Ctrl('q') | TuiKey::Char('q') | TuiKey::Char('Q') | TuiKey::Esc => {
                break Ok(());
            }
            TuiKey::Up => {
                state.focus = state.focus.saturating_sub(1);
                dirty = true;
            }
            TuiKey::Down => {
                if state.focus + 1 < state.focusable_count() {
                    state.focus += 1;
                }
                dirty = true;
            }
            TuiKey::Left | TuiKey::Right => {
                let direction = if matches!(key, TuiKey::Left) {
                    -1i32
                } else {
                    1
                };
                if matches!(state.focused_row(), Row::Actions) {
                    state.action = ((state.action as i32 + direction).rem_euclid(2)) as usize;
                    dirty = true;
                }
            }
            TuiKey::Enter => match state.focused_row() {
                Row::Requirement(index) => {
                    let requirement = &state.requirements[index];
                    state.note = format!(
                        "{} — {} ({})",
                        requirement.name,
                        requirement.install_hint(state.distro),
                        requirement.feature
                    );
                    dirty = true;
                }
                Row::Actions => match state.action {
                    0 => {
                        let blocked = state.gui_blocked();
                        if blocked.is_empty() {
                            persist_completion();
                            outcome = BootstrapOutcome::RunGui;
                            break Ok(());
                        }
                        state.note = t
                            .tui_note_gui_blocked
                            .replacen("{}", &state.missing_names(&blocked), 1);
                        dirty = true;
                    }
                    _ => {
                        let blocked = state.tui_blocked();
                        if blocked.is_empty() {
                            persist_completion();
                            outcome = BootstrapOutcome::RunTui;
                            break Ok(());
                        }
                        state.note = t
                            .tui_note_tui_blocked
                            .replacen("{}", &state.missing_names(&blocked), 1);
                        dirty = true;
                    }
                },
            },
            _ => {}
        }
    };

    // Restore the terminal on every exit path before anything else runs.
    guard.leave();
    let _ = terminal.show_cursor();
    result?;

    // Start the graphical interface only after the screen closed and the
    // terminal state was restored.
    if matches!(outcome, BootstrapOutcome::RunGui) {
        let binary = handoff::find_frontend_binary(Frontend::Gui)?;
        // v0.9.67: under the AppImage's bundled runtime loader the GUI
        // rides the same loader (a plain kernel exec would give it the
        // HOST's ld.so — the GLIBC_2.43 wall on a Mint friend).
        let child = sakura_netscope_core::platform::rtld::command(&binary)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|error| anyhow::anyhow!("starting {}: {error}", binary.display()))?;
        // The GUI owns its own lifecycle now; do not wait for it here.
        std::mem::forget(child);
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sakura_netscope_core::theme::Appearance;

    /// v0.9.12: the bootstrap's structural contract — no DEFAULT INTERFACE
    /// section, no Recheck action, both Run actions sharing one treatment,
    /// and the About/F1 hint naming the default's only owners.
    #[test]
    fn bootstrap_shows_run_only_with_no_interface_choice_or_recheck() {
        let mut state = BootstrapState::new();
        // A tall terminal: the requirement manifest is long, and the frame
        // clips from the bottom on a short one (the footer keeps its rows).
        state.cols = 120;
        state.rows = 70;
        let theme = TuiTheme::resolve("violet-purple", Appearance::Dark, ColorCap::TrueColor);
        let g = Glyphs::unicode();
        let frame = render(&state, &theme, &g, &sakura_netscope_core::i18n::EN);
        let plain: Vec<String> = frame.iter().map(Ln::plain).collect();
        let all = plain.join("\n");

        // The RUN section with exactly two actions, Run GUI armed first.
        assert!(all.contains("RUN"));
        assert!(all.contains("[ Run GUI ]"));
        assert!(all.contains("Run TUI"));
        assert!(!all.contains("Recheck"), "the Recheck action is gone");
        // The interface choice is gone, together with its stale hint.
        assert!(
            !all.contains("DEFAULT INTERFACE"),
            "the DEFAULT INTERFACE section is gone"
        );
        assert!(
            !all.contains("Interface used on launch"),
            "the interface row is gone"
        );
        assert!(
            !all.contains("Settings → General"),
            "the stale settings hint is gone"
        );
        // The new hint names the default's only owners.
        assert!(all.contains("F1 or on the About page"));
        // Two focusable kinds only: requirement rows + the actions row.
        assert_eq!(state.focusable_count(), state.requirements.len() + 1);
        // The footer no longer advertises `r recheck`.
        assert!(!all.contains("r recheck"));
    }
}
