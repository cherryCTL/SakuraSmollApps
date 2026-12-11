//! The Glossary (Learn) screen — the same shared localized records the GUI
//! renders, presented with terminal wrapping and scrolling (Blueprint
//! §22.17: never a second terminal-only copy of the content).

use super::{Outcome, Screen, draw_screen, wrap_text};
use crate::app::AppState;
use crate::glyphs::Glyphs;
use crate::line::Ln;
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;

#[derive(Clone, Debug, Default)]
pub struct GlossaryState {
    pub offset: usize,
}

pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());
    let width = cols.max(40);
    let inner = width.saturating_sub(4);

    let mut content: Vec<Ln> = Vec::new();
    let sep = g.h.repeat(inner.min(34).max(12));
    for (term, explanation) in t.glossary {
        content.push(Ln::styled(*term, theme.bold(theme.cyan)));
        wrap_text(explanation, inner.saturating_sub(2), "  ", &mut content);
        content.push(Ln::styled(sep.clone(), Style::new().fg(theme.gray)));
        content.push(Ln::new());
    }
    let total = content.len();
    let vis = rows.saturating_sub(4).max(5);
    let offset = state.glossary.offset.min(total.saturating_sub(vis));
    let window: Vec<Ln> = content.into_iter().skip(offset).take(vis).collect();
    let end = (offset + window.len()).min(total);
    draw_screen(
        &format!(
            "{}  ({}-{} / {})",
            t.glossary_title,
            t.num(offset + 1),
            t.num(end),
            t.num(total)
        ),
        t.tui_foot_glossary,
        &window,
        cols,
        rows,
        theme,
        g,
        true,
        t,
        // The off-sidebar glossary page owns no map entry.
        Screen::Glossary,
    )
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    let t = texts(state.language());
    let total = build_total(&state, t.glossary.len());
    let vis = state.rows.saturating_sub(4).max(5);
    let max_offset = total.saturating_sub(vis);
    match key {
        TuiKey::Up => {
            state.glossary.offset = state.glossary.offset.saturating_sub(1);
            Outcome::Redraw
        }
        TuiKey::Down => {
            state.glossary.offset = (state.glossary.offset + 1).min(max_offset);
            Outcome::Redraw
        }
        TuiKey::PageUp => {
            state.glossary.offset = state.glossary.offset.saturating_sub(vis);
            Outcome::Redraw
        }
        TuiKey::PageDown => {
            state.glossary.offset = (state.glossary.offset + vis).min(max_offset);
            Outcome::Redraw
        }
        TuiKey::Home => {
            state.glossary.offset = 0;
            Outcome::Redraw
        }
        TuiKey::End => {
            state.glossary.offset = max_offset;
            Outcome::Redraw
        }
        _ => Outcome::Back,
    }
}

fn build_total(_state: &AppState, entries: usize) -> usize {
    // Each glossary entry renders its term row, at least one wrapped row,
    // a separator and a blank row.
    entries * 4
}
