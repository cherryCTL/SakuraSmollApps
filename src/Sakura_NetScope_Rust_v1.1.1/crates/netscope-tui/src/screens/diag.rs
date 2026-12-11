//! The diagnostics screen (the reference's `build_diag` + `diag_screen`) —
//! tools, capabilities, application and configuration facts from the
//! shared diagnostics service.

use super::{Outcome, Screen, draw_screen};
use crate::app::AppState;
use crate::glyphs::Glyphs;
use crate::line::Ln;
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;
use sakura_netscope_core::services::diagnostics::{ToolGroup, collect_diagnostics};

/// The scrolling diagnostics screen state.
#[derive(Clone, Debug, Default)]
pub struct DiagState {
    pub offset: usize,
}

pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let content = build_diag(state);
    let vis = rows.saturating_sub(4).max(6);
    let total = content.len();
    let mut offset = state.diag.offset.min(total.saturating_sub(vis));
    if total <= vis {
        offset = 0;
    }
    let window: Vec<Ln> = content.into_iter().skip(offset).take(vis).collect();
    let t = texts(state.language());
    draw_screen(
        t.nav_diagnostics,
        t.tui_foot_diag,
        &window,
        cols,
        rows,
        theme,
        g,
        true,
        t,
        // The off-sidebar diagnostics page owns no map entry — nothing
        // highlights in the map while it is open.
        Screen::Diagnostics,
    )
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    let content_len = build_diag(state).len();
    let vis = state.rows.saturating_sub(4).max(6);
    let max_offset = content_len.saturating_sub(vis);
    match key {
        TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
            state.diag.offset = state.diag.offset.saturating_sub(1).min(max_offset);
            Outcome::Redraw
        }
        TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
            state.diag.offset = (state.diag.offset + 1).min(max_offset);
            Outcome::Redraw
        }
        TuiKey::PageUp => {
            state.diag.offset = state.diag.offset.saturating_sub(vis).min(max_offset);
            Outcome::Redraw
        }
        TuiKey::PageDown | TuiKey::Space => {
            state.diag.offset = (state.diag.offset + vis).min(max_offset);
            Outcome::Redraw
        }
        TuiKey::Home => {
            state.diag.offset = 0;
            Outcome::Redraw
        }
        TuiKey::End => {
            state.diag.offset = max_offset;
            Outcome::Redraw
        }
        _ => Outcome::Back,
    }
}

fn build_diag(state: &AppState) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());
    let mut screen: Vec<Ln> = Vec::new();

    screen.push(Ln::styled(t.tui_tools, theme.bold(theme.pink)));
    for tool in collect_diagnostics() {
        let mut row = Ln::new();
        if tool.installed {
            row.push(g.ok, Style::new().fg(theme.green));
            row.push(format!(" {:<10} ", tool.name), Style::new());
            row.push(t.tool_purpose(tool.name), Style::new());
        } else {
            row.push(g.bad, Style::new().fg(theme.yellow));
            row.push(
                format!(
                    " {}",
                    t.tui_diag_missing_tool
                        .replacen("{}", tool.name, 1)
                        .replacen("{}", tool.package, 1)
                ),
                Style::new().fg(theme.yellow),
            );
        }
        screen.push(row);
    }

    screen.push(Ln::new());
    screen.push(Ln::styled(t.tui_capabilities, theme.bold(theme.pink)));
    let mut caps = Ln::new();
    caps.push(g.ok, Style::new().fg(theme.green));
    caps.push(t.tui_builtin_engines, Style::new());
    screen.push(caps);
    let icmp = if sakura_netscope_core::platform::command_exists("ping") {
        (g.ok, theme.green, t.tui_icmp_ok)
    } else {
        (g.warn, theme.yellow, t.tui_icmp_needs_ping)
    };
    let mut row = Ln::new();
    row.push(icmp.0, Style::new().fg(icmp.1));
    row.push(format!(" {}", icmp.2), Style::new());
    screen.push(row);

    screen.push(Ln::new());
    screen.push(Ln::styled(t.tui_application, theme.bold(theme.pink)));
    let paths = sakura_netscope_core::persistence::AppPaths::discover();
    let version = env!("CARGO_PKG_VERSION");
    let facts = [
        (t.app_version, format!("sakura-netscope {version}")),
        (
            t.tui_frontends,
            "GUI (sakura-netscope-gui) + TUI (sakura-netscope-tui) via sakura-netscope".into(),
        ),
        (
            t.tui_config_folder,
            paths.config_dir.display().to_string(),
        ),
        (
            t.nav_settings,
            paths.settings_file.display().to_string(),
        ),
        (
            t.section_providers,
            format!("{}", paths.providers_file.display()),
        ),
        (t.tui_data_folder, paths.data_dir.display().to_string()),
        (t.tui_log_file, paths.log_file.display().to_string()),
        (t.tui_suggested_size, t.tui_suggested_value.into()),
    ];
    for (label, value) in facts {
        let mut row = Ln::new();
        row.push(format!("{:<13}", label), Style::new().fg(theme.cyan));
        row.push(&value, Style::new());
        screen.push(row);
    }

    screen.push(Ln::new());
    screen.push(Ln::styled(t.tui_environment, theme.bold(theme.pink)));
    let glyph_mode = match state.glyphs.blossom {
        "✿" => t.tui_unicode,
        _ => t.tui_ascii_fallback,
    };
    let env_facts = [
        (
            t.tui_terminal,
            t.tui_terminal_fact
                .replacen("{}", &t.num(state.cols), 1)
                .replacen("{}", &t.num(state.rows), 1)
                .replacen("{}", glyph_mode, 1)
                .replacen(
                    "{}",
                    &std::env::var("TERM").unwrap_or_else(|_| t.tui_unset.into()),
                    1,
                ),
        ),
        (
            t.tui_proxy,
            if state.settings.proxy_url.trim().is_empty() {
                t.value_not_configured.to_string()
            } else if state.privacy {
                t.value_hidden_privacy.to_string()
            } else {
                state.settings.proxy_url.trim().to_string()
            },
        ),
        (t.tui_resolvers, state.environment.dns.clone()),
    ];
    for (label, value) in env_facts {
        let mut row = Ln::new();
        row.push(format!("{:<13}", label), Style::new().fg(theme.cyan));
        row.push(&value, Style::new());
        screen.push(row);
    }
    let _ = ToolGroup::Must;
    screen
}
