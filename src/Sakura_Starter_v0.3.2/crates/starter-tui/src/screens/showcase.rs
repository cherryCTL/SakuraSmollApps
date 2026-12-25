//! The shared shell's SHOWCASE screen — the FIRST tab's live reference of
//! every shared visual element, in BOTH frontends (this terminal twin and
//! the GUI's `ShowcasePage`).
//!
//! WHY IT EXISTS: a product built on the Starter (or the AI building it)
//! must SEE how each family element is constructed before replacing this
//! page — one live, interactive sample per element, one screen, nothing
//! crowded:
//!
//! * the ISLAND — the titled, bordered surface every screen is made of
//!   (the nested box below is built with the same `box_top`/`box_row`/
//!   `box_bottom` helpers the frame itself uses; its title strip is the
//!   "title bar" sample);
//! * the BUTTON row — the About page's action-row pattern (Enter presses);
//! * the TOGGLE row — the on/off switch the settings rows use;
//! * the SLIDER row — the numeric dial (bar + percent, ←/→ steps, Enter
//!   types an exact value);
//! * the INPUT box — the bottom-line editor (Enter opens, type, Enter
//!   commits, Esc cancels);
//! * the DROPDOWN row — the `< option >` picker ring (←/→ steps);
//! * the PROGRESS row — the read-only progress bar (`make_bar`).
//!
//! A product built on the Starter READS this screen (and the GUI twin),
//! then DELETES it and puts its own home page in the first tab — the
//! family rule the Blueprint's Showcase protocol records.

use super::{Outcome, Screen, draw_screen};
use crate::app::AppState;
use crate::line::{Ln, box_bottom, box_row, box_top, make_bar};
use crate::term::TuiKey;
use ratatui::style::Style;
use sakura_starter_core::i18n::{Texts, texts};
use sakura_starter_core::services::sound::{self, SoundEvent};

/// The showcase's transient view state — nothing here persists; the
/// samples are live controls over their own local values.
#[derive(Clone, Debug, Default)]
pub struct ShowcaseState {
    pub selected: usize,
    /// The toggle sample's own on/off.
    pub toggle_on: bool,
    /// The dropdown sample's picker index (0..3).
    pub picker: usize,
    /// The slider sample's percent (0..100, ten-step).
    pub slider: i32,
    /// The input-box sample's committed text.
    pub input_text: String,
    /// Whether the button sample was pressed this session.
    pub button_pressed: bool,
    /// The input sample's open editor: (prompt, current).
    pub edit: Option<(String, String)>,
    /// An in-screen note (the button's "pressed!" feedback).
    pub note: String,
}

/// The selectable sample rows, in list order.
const ROWS: usize = 6;
const ROW_BUTTON: usize = 0;
const ROW_TOGGLE: usize = 1;
const ROW_SLIDER: usize = 2;
const ROW_INPUT: usize = 3;
const ROW_DROPDOWN: usize = 4;
const ROW_PROGRESS: usize = 5;

fn row_label(index: usize, t: &Texts) -> &'static str {
    match index {
        ROW_BUTTON => t.show_button,
        ROW_TOGGLE => t.show_toggle,
        ROW_SLIDER => t.show_slider,
        ROW_INPUT => t.show_input,
        ROW_DROPDOWN => t.show_select,
        _ => t.show_progress,
    }
}

fn picker_options(t: &Texts) -> [&'static str; 3] {
    [t.show_opt_one, t.show_opt_two, t.show_opt_three]
}

pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let t = texts(state.language());
    let theme = &state.theme;
    let g = &state.glyphs;
    let inner = cols.max(40).saturating_sub(4);
    let showcase = &state.showcase;
    let mut content: Vec<Ln> = Vec::new();

    // ── The ISLAND sample: a nested titled box, the family's one surface ──
    // Built with the SAME helpers the outer frame uses, at the frame's
    // inner width — this is exactly what an island is.
    let mut island_title = Ln::new();
    island_title.push(t.show_island.to_string(), theme.bold(theme.pink));
    content.push(box_top(inner, &island_title, theme, g, theme.pink));
    let mut island_body = Ln::new();
    island_body.push(" ", Style::new());
    island_body.push(t.show_intro.to_string(), Style::new().fg(theme.cyan));
    content.push(box_row(inner, &island_body, theme, g, theme.pink));
    content.push(box_bottom(inner, g, theme.pink));
    content.push(Ln::new());

    // ── The six interactive sample rows ──────────────────────────────────
    for index in 0..ROWS {
        let selected = index == showcase.selected;
        let mark = if selected {
            g.mark.to_string()
        } else {
            " ".to_string()
        };
        let mut row = Ln::new();
        row.push(
            format!("{mark} {:<24}", row_label(index, t)),
            if selected {
                theme.bold(theme.pink)
            } else {
                Style::new()
            },
        );
        row.push(" ", Style::new());
        match index {
            ROW_BUTTON => {
                if showcase.button_pressed {
                    row.push(format!("✓ {}", t.show_pressed), Style::new().fg(theme.green));
                } else {
                    row.push("Enter", Style::new().fg(theme.gray));
                }
            }
            ROW_TOGGLE => {
                row.push(
                    if showcase.toggle_on {
                        t.tui_opt_on
                    } else {
                        t.tui_opt_off
                    },
                    if showcase.toggle_on {
                        Style::new().fg(theme.green)
                    } else {
                        Style::new().fg(theme.gray)
                    },
                );
            }
            ROW_SLIDER => {
                let bar = make_bar(
                    inner.saturating_sub(38).max(10),
                    showcase.slider,
                    theme.green,
                    theme,
                    g,
                );
                row.push_ln(&bar);
                row.push(" ", Style::new());
                row.push(
                    t.percent(showcase.slider as f64),
                    Style::new().fg(theme.green),
                );
            }
            ROW_INPUT => {
                if showcase.input_text.is_empty() {
                    row.push(t.show_input_placeholder, Style::new().fg(theme.gray));
                } else {
                    row.push(
                        format!("\"{}\"", showcase.input_text),
                        Style::new().fg(theme.green),
                    );
                }
            }
            ROW_DROPDOWN => {
                row.push(
                    format!("< {} >", picker_options(t)[showcase.picker]),
                    Style::new().fg(theme.green),
                );
            }
            // The read-only progress sample — the update screen's own bar.
            ROW_PROGRESS => {
                let bar = make_bar(
                    inner.saturating_sub(38).max(10),
                    60,
                    theme.rose,
                    theme,
                    g,
                );
                row.push_ln(&bar);
                row.push(" ", Style::new());
                row.push(t.percent(60.0), Style::new().fg(theme.rose));
            }
            // The row list ends at ROW_PROGRESS — a future sample adds its
            // own arm above.
            _ => unreachable!("the showcase row list ends at ROW_PROGRESS"),
        }
        row.fit(inner, None);
        content.push(row);
    }

    // The bottom-line editor — the input-box sample's open state.
    if let Some((prompt, current)) = &showcase.edit {
        let mut edit_line = Ln::new();
        edit_line.push(prompt.clone(), Style::new());
        edit_line.push(" ", Style::new());
        edit_line.push(current.clone(), Style::new().fg(theme.cyan));
        edit_line.push("_", Style::new());
        content.push(Ln::new());
        content.push(edit_line);
    }

    // The in-screen note — the button sample's feedback line.
    if !showcase.note.is_empty() {
        content.push(Ln::styled(
            showcase.note.clone(),
            Style::new().fg(theme.green),
        ));
    }

    draw_screen(
        t.nav_showcase,
        t.show_foot,
        &content,
        cols,
        rows,
        theme,
        g,
        false,
        t,
        Screen::Home,
    )
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    // The input-box sample's editor owns every key while it is open.
    if let Some((prompt, mut current)) = state.showcase.edit.clone() {
        match key {
            TuiKey::Esc => {
                state.showcase.edit = None;
                return Outcome::Redraw;
            }
            TuiKey::Enter => {
                state.showcase.input_text = current.clone();
                state.showcase.edit = None;
                return Outcome::Redraw;
            }
            TuiKey::Backspace => {
                current.pop();
                state.showcase.edit = Some((prompt, current));
                return Outcome::Redraw;
            }
            TuiKey::Char(character) => {
                current.push(*character);
                state.showcase.edit = Some((prompt, current));
                return Outcome::Redraw;
            }
            _ => return Outcome::Ignore,
        }
    }

    let selected = state.showcase.selected.min(ROWS - 1);
    match key {
        TuiKey::Up | TuiKey::Char('k') => {
            state.showcase.selected = selected.saturating_sub(1);
            Outcome::Redraw
        }
        TuiKey::Down | TuiKey::Char('j') => {
            state.showcase.selected = (selected + 1).min(ROWS - 1);
            Outcome::Redraw
        }
        TuiKey::Enter => match selected {
            ROW_BUTTON => {
                state.showcase.button_pressed = true;
                let t = texts(state.language());
                state.showcase.note = t.show_pressed.to_string();
                Outcome::Redraw
            }
            ROW_TOGGLE => {
                state.showcase.toggle_on = !state.showcase.toggle_on;
                // The toggle family speaks — the same event the GUI's
                // checkbox shim fires.
                sound::play(
                    if state.showcase.toggle_on {
                        SoundEvent::ToggleOn
                    } else {
                        SoundEvent::ToggleOff
                    },
                    &state.settings,
                );
                Outcome::Redraw
            }
            ROW_INPUT => {
                let t = texts(state.language());
                state.showcase.note.clear();
                state.showcase.edit = Some((
                    format!("{}:", t.show_input),
                    state.showcase.input_text.clone(),
                ));
                Outcome::Redraw
            }
            // The slider and dropdown answer Enter like a step right.
            ROW_SLIDER => {
                state.showcase.slider = (state.showcase.slider + 10).min(100);
                Outcome::Redraw
            }
            ROW_DROPDOWN => {
                state.showcase.picker = (state.showcase.picker + 1) % 3;
                Outcome::Redraw
            }
            _ => Outcome::Ignore,
        },
        TuiKey::Left | TuiKey::Char('h') | TuiKey::Char('-') => match selected {
            ROW_SLIDER => {
                state.showcase.slider = (state.showcase.slider - 10).max(0);
                Outcome::Redraw
            }
            ROW_DROPDOWN => {
                state.showcase.picker = (state.showcase.picker + 2) % 3;
                Outcome::Redraw
            }
            _ => Outcome::Ignore,
        },
        TuiKey::Right | TuiKey::Char('l') | TuiKey::Char('+') | TuiKey::Char('=') => match selected
        {
            ROW_SLIDER => {
                state.showcase.slider = (state.showcase.slider + 10).min(100);
                Outcome::Redraw
            }
            ROW_DROPDOWN => {
                state.showcase.picker = (state.showcase.picker + 1) % 3;
                Outcome::Redraw
            }
            _ => Outcome::Ignore,
        },
        TuiKey::Esc => Outcome::Back,
        _ => Outcome::Ignore,
    }
}
