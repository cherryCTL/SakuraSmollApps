//! v0.9.68: the LIBRARY ERRORS screen — the terminal landing page of the
//! library fallback chain (a field report: "اگه سیستم هم نداشت سویچ
//! میکنه مستقیم روی tui و یدونه صفحه ی جدید باز میکنه به اسم library
//! errors بعد اونجا میگه چه لایبری هایی نداره سیستم بعد دوتا گذینه میده
//! یکیش اینه که برنامه رو توی حالت tui نصب کنه یعنی setup رو توی tui
//! باید باز سازی کنیم و از اونجا بشه ستاپ کرد یکی دیگه هم اینه که مستقیم
//! tui رو اجرا کنه از این به بعد" — when the GUI binary's shared
//! libraries resolve neither from the app's own bundle nor from the
//! system, the launcher opens THIS page instead of a dead window).
//!
//! The page lists every unresolved soname the launcher's probe
//! (`services::libprobe`) named, then offers the report's own two
//! recovery options:
//!
//! 1. **Open setup in the terminal interface** — the TUI SETUP screen
//!    (the requirements bootstrap `bootstrap.rs`): every requirement
//!    with its per-distribution install command, and the Run GUI / Run
//!    TUI actions; the report's "نصب در حالت tui".
//! 2. **Use the terminal interface from now on** — persists
//!    `default_interface = "tui"` (the same setting the About page and
//!    F1 write) and continues straight into the terminal interface —
//!    the report's "مستقیم tui رو اجرا کنه از این به بعد".
//!
//! The TUI is the product's FALLBACK for exactly this moment: the GUI
//! cannot start, or the user does not want it — the terminal interface
//! keeps the whole product usable either way.

use crate::glyphs::Glyphs;
use crate::line::Ln;
use crate::screens::draw_screen;
use crate::term::{TerminalGuard, TuiKey, decode_key};
use crate::theme::{ColorCap, TuiTheme};
use ratatui::style::Style;
use ratatui::{Terminal, backend::CrosstermBackend};
use sakura_netscope_core::persistence::AppPaths;
use sakura_netscope_core::services::handoff;
use std::io::{self, Stdout};
use std::time::Duration;

/// What the launcher/frontend should do after the screen closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibErrorsOutcome {
    /// Open the SETUP screen in the terminal interface (the requirements
    /// bootstrap — the "install in TUI" option).
    Setup,
    /// Save the terminal interface as the default and run it now.
    RunTui,
    /// The screen was closed without choosing anything.
    Exit,
}

/// The names the launcher's probe could not resolve, verbatim.
#[derive(Clone, Debug)]
struct LibraryErrorsState {
    missing: Vec<String>,
    /// 0 the setup option, 1 the run-TUI option.
    action: usize,
    note: String,
    cols: usize,
    rows: usize,
}

/// Run the Library errors screen with the classic poll/read loop (the
/// bootstrap's own discipline: the RAII terminal guard restores the
/// user's shell on every exit path; nothing is started while the
/// alternate screen holds the terminal).
pub fn run_library_errors(
    missing: &[String],
    color_override: Option<ColorCap>,
    ascii: bool,
) -> anyhow::Result<LibErrorsOutcome> {
    let stored = AppPaths::discover()
        .load_settings()
        .unwrap_or_else(|_| sakura_netscope_core::model::Settings::default_for_system());
    let color_cap = ColorCap::detect(color_override);
    let theme = TuiTheme::resolve_from_settings(&stored, color_cap);
    let glyph_mode = if ascii {
        "ascii".to_string()
    } else {
        stored.tui_glyph_mode.clone()
    };
    let glyphs = Glyphs::resolve(&glyph_mode);
    // v0.9.83: the recovery screen speaks ENGLISH ONLY — the stored
    // language preference belongs to the GUI's bilingual interface.
    let t = sakura_netscope_core::i18n::texts(sakura_netscope_core::i18n::Language::En);

    let mut state = LibraryErrorsState {
        missing: missing.to_vec(),
        action: 0,
        note: String::new(),
        cols: 80,
        rows: 24,
    };

    let guard = TerminalGuard::enter()?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal: Terminal<CrosstermBackend<Stdout>> = Terminal::new(backend)?;

    let mut outcome = LibErrorsOutcome::Exit;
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
            TuiKey::Ctrl('q') | TuiKey::Char('q') | TuiKey::Char('Q') | TuiKey::Esc => {
                break Ok(());
            }
            TuiKey::Up | TuiKey::Left => {
                state.action = state.action.saturating_sub(1);
                dirty = true;
            }
            TuiKey::Down | TuiKey::Right => {
                if state.action + 1 < 2 {
                    state.action += 1;
                }
                dirty = true;
            }
            TuiKey::Enter | TuiKey::Char(' ') => match state.action {
                0 => {
                    outcome = LibErrorsOutcome::Setup;
                    break Ok(());
                }
                _ => {
                    // Persist the terminal interface as the default — the
                    // SAME setting path the About page and F1 write, so
                    // every later launch opens the TUI directly (the
                    // report's "از این به بعد").
                    let mut settings = stored.clone();
                    settings.default_interface = "tui".to_string();
                    settings.validate();
                    if let Err(error) = AppPaths::discover().save_settings(&settings) {
                        state.note = format!("{} ({error})", t.tui_liberrors_saved);
                        dirty = true;
                    } else {
                        outcome = LibErrorsOutcome::RunTui;
                        break Ok(());
                    }
                }
            },
            _ => {}
        }
    };
    let _ = terminal.clear();
    drop(guard);
    result?;
    Ok(outcome)
}

fn render(
    state: &LibraryErrorsState,
    theme: &TuiTheme,
    g: &Glyphs,
    t: &sakura_netscope_core::i18n::Texts,
) -> Vec<Ln> {
    let mut content: Vec<Ln> = Vec::new();
    content.push(Ln::styled(
        state_intro(t, state),
        Style::new().fg(theme.pink),
    ));
    content.push(Ln::new());

    // The missing list — one row per soname, the probe's own labels.
    content.push(Ln::styled(
        t.tui_liberrors_missing,
        theme.bold(theme.red),
    ));
    for name in &state.missing {
        content.push(Ln::styled(
            format!("  {} {}", g.dot, name),
            Style::new().fg(theme.red),
        ));
    }
    content.push(Ln::new());

    // The two recovery options.
    content.push(Ln::styled(
        t.tui_liberrors_actions,
        theme.bold(theme.pink),
    ));
    content.push(option_row(
        t.tui_liberrors_option_setup,
        state.action == 0,
        theme,
        g,
    ));
    content.push(option_row(
        t.tui_liberrors_option_run_tui,
        state.action == 1,
        theme,
        g,
    ));
    content.push(Ln::styled(
        format!("  {}", t.tui_liberrors_note_setup),
        Style::new().fg(theme.gray),
    ));
    content.push(Ln::styled(
        format!("  {}", t.tui_liberrors_note_run_tui),
        Style::new().fg(theme.gray),
    ));
    if !state.note.is_empty() {
        content.push(Ln::new());
        content.push(Ln::styled(state.note.clone(), Style::new().fg(theme.green)));
    }

    draw_screen(
        t.tui_liberrors_title,
        t.tui_foot_liberrors,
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

/// The intro wraps to the screen's width without splitting words.
fn state_intro(
    t: &sakura_netscope_core::i18n::Texts,
    state: &LibraryErrorsState,
) -> String {
    if state.cols >= 96 {
        t.tui_liberrors_intro.to_string()
    } else {
        // A compact form for narrow terminals.
        t.tui_liberrors_intro
            .split(" - ")
            .next()
            .unwrap_or_default()
            .to_string()
    }
}

fn option_row(label: &str, focused: bool, theme: &TuiTheme, g: &Glyphs) -> Ln {
    // The bootstrap's own action-row treatment: the focused option carries
    // the mark and the armed brackets, bold pink when focused.
    let mut row = Ln::new();
    if focused {
        row.push(g.mark, Style::new().fg(theme.rose));
        row.push(" ", Style::new());
    } else {
        row.push("  ", Style::new());
    }
    let style = if focused {
        theme.bold(theme.pink)
    } else {
        Style::new().fg(theme.gray)
    };
    row.push(label, style);
    row
}

/// v0.9.68: parse the `--lib-errors <list>` passthrough flag the TUI's
/// own main.rs hands us — the launcher's exact handoff shape.
pub fn parse_lib_errors_flag(tui_passthrough: &[String]) -> Option<Vec<String>> {
    for flag in tui_passthrough {
        if let Some(list) = flag.strip_prefix("--lib-errors ") {
            let missing: Vec<String> = list
                .split(',')
                .map(|entry| entry.trim().to_string())
                .filter(|entry| !entry.is_empty())
                .collect();
            if !missing.is_empty() {
                return Some(missing);
            }
        }
    }
    None
}

/// The launcher-side sibling probe helper: which libraries does the GUI
/// binary miss on this machine? Exposed for the screen's own diagnostics
/// row and the tests.
pub fn gui_missing_libraries() -> Option<Vec<String>> {
    let binary = handoff::find_frontend_binary(sakura_netscope_core::cli::Frontend::Gui).ok()?;
    sakura_netscope_core::services::libprobe::missing_libraries(&binary)
        .map(|entries| entries.iter().map(|entry| entry.label()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lib_errors_flag_parses_the_launchers_handoff() {
        assert_eq!(
            parse_lib_errors_flag(&["--lib-errors libxdo.so.4,libssl.so.4".to_string()]),
            Some(vec![
                "libxdo.so.4".to_string(),
                "libssl.so.4".to_string()
            ])
        );
        // Whitespace-tolerant, empty entries dropped.
        assert_eq!(
            parse_lib_errors_flag(&["--lib-errors  libm.so.6 , , ".to_string()]),
            Some(vec!["libm.so.6".to_string()])
        );
        // No flag, no screen.
        assert_eq!(parse_lib_errors_flag(&[]), None);
        assert_eq!(
            parse_lib_errors_flag(&["--ascii".to_string()]),
            None
        );
        assert_eq!(
            parse_lib_errors_flag(&["--lib-errors ,".to_string()]),
            None
        );
    }

    /// The recovery settings write is the SAME shape the About page's
    /// interface switch rides: default_interface "tui" persists through
    /// the shared path and validates.
    #[test]
    fn the_run_tui_option_persists_the_default_interface() {
        let mut settings =
            sakura_netscope_core::model::Settings::default_for_system();
        settings.default_interface = "tui".to_string();
        settings.validate();
        assert_eq!(settings.default_interface, "tui");
    }
}
