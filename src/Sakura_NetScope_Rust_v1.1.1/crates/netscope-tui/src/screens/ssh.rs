//! The SSH screen — server control, live sessions, key/access facts and the
//! device history table. v0.9.11: the top area is TWO side-by-side islands
//! — SSH (the action buttons, the narrow ~1/4 column) and SERVER
//! INFORMATION (the server/service/listen/client/agent/key facts plus the
//! live sessions, the wide ~3/4 column) — above the full-width Device
//! History island. Narrow terminals (<76 columns) keep the stacked
//! single-column composition. Actions run through the shared Core SSH
//! service; passwords are never persisted and history stores only
//! host/user/port/label/last-used.

use super::Outcome;
use crate::app::{AppState, CoreMsg};
use crate::glyphs::Glyphs;
use crate::line::{Ln, box_bottom, box_row, box_top, join_rows};
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;
use sakura_netscope_core::services::ssh::{SshHistoryEntry, SshServerStatus, load_ssh_history};

#[derive(Clone, Debug)]
pub struct SshState {
    pub focus: usize, // 0 = main, 1 = history
    pub selected: usize,
    pub history_selected: usize,
    pub overview: Option<SshServerStatus>,
    pub sessions: Vec<String>,
    pub keys: usize,
    pub authorized: usize,
    pub history: Vec<SshHistoryEntry>,
    pub note: String,
    /// A connect prompt in progress.
    pub prompt: Option<String>,
    /// v0.9.93: the ADVANCED menu is open — the GUI SSH page's own security
    /// section (the moved key-backup switch, the audits, the safe
    /// baseline) as the terminal's full-page advanced view.
    pub advanced: bool,
    /// The advanced menu's row cursor (0 key backups, 1 audit, 2 privileged
    /// audit, 3 safe baseline).
    pub advanced_sel: usize,
    /// v0.9.93: the last security audit's rows (the GUI's effective
    /// settings table).
    pub audit: Option<sakura_netscope_core::services::ssh::SshAudit>,
}

impl Default for SshState {
    fn default() -> Self {
        Self {
            focus: 0,
            selected: 0,
            history_selected: 0,
            overview: None,
            sessions: Vec::new(),
            keys: 0,
            authorized: 0,
            history: Vec::new(),
            note: String::new(),
            prompt: None,
            advanced: false,
            advanced_sel: 0,
            audit: None,
        }
    }
}

const ACTIONS: [&str; 6] = [
    "Start/Stop SSH server",
    "Enable/Disable start at boot",
    "Quick Connect",
    "Connect to SSH device",
    "Key & Access Manager",
    "Advanced settings",
];

/// v0.9.13: the localized action labels (the same wording the GUI's SSH
/// page uses); the key handling keeps matching by INDEX. v0.9.93: the last
/// action opens the ADVANCED menu — the GUI page's own security section
/// (key backups, the audits, the safe baseline) lives there now, not in
/// Settings.
fn actions(t: &sakura_netscope_core::i18n::Texts) -> [&'static str; 6] {
    [
        t.ssh_action_start_stop,
        t.ssh_action_boot_toggle,
        t.quick_connect,
        t.tui_connect_ssh,
        t.keys_access,
        t.advanced_settings,
    ]
}

/// v0.9.93: the ADVANCED menu's rows — the GUI SSH page's own sections:
/// the key-backup switch (moved out of Settings) and the three security
/// actions.
const ADVANCED_ROWS: usize = 4;

fn advanced_row_label(
    index: usize,
    t: &sakura_netscope_core::i18n::Texts,
) -> &'static str {
    match index {
        0 => t.key_backups,
        1 => t.run_audit,
        2 => t.run_privileged,
        _ => t.safe_baseline,
    }
}

pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());

    // v0.9.93: the ADVANCED menu replaces the whole page while it is open
    // — the GUI SSH page's own security section (the moved key-backup
    // switch, the audits, the safe baseline) with the effective-settings
    // table below, exactly like the GUI's own full section.
    if state.ssh_state.advanced {
        return render_advanced(state, cols, rows);
    }

    if cols < 48 || rows < 14 {
        return vec![Ln::styled(
            t.tui_too_small
                .replacen("{}", "48", 1)
                .replacen("{}", "14", 1)
                .replacen("{}", &t.num(cols), 1)
                .replacen("{}", &t.num(rows), 1),
            Style::new().fg(theme.red),
        )];
    }

    // v0.9.87→v0.9.89: the shared tabs island OPENS this screen's frame
    // at the top — the screen's own shortcut island (three rows) keeps
    // the bottom.
    let nav = super::nav_shortcut_rows(cols, theme, g, t, super::Screen::Ssh);
    let total_h = rows
        .saturating_sub(super::FOOT_ISLAND_ROWS + nav.len())
        .max(8);
    let main_w = cols.saturating_sub(2);

    // v0.9.11: the top area's composition. Wide terminals split it into TWO
    // side-by-side islands — SSH (actions, ~1/4 of the width) and SERVER
    // INFORMATION (facts + sessions, ~3/4); narrow ones keep the stacked
    // single-column layout under one SSH island.
    let side_by_side = cols >= 76;

    let overview = state.ssh_state.overview.clone().unwrap_or_else(|| {
        // Not collected yet — the Core refresh fills this on entry.
        SshServerStatus::default()
    });
    let status = &overview.state;
    let status_color = match status.as_str() {
        "ACTIVE" => theme.green,
        "INACTIVE" | "STOPPING" | "FAILED" => theme.yellow,
        "STARTING" => theme.cyan,
        _ => theme.gray,
    };

    // ── The SSH island's body: the action buttons (+ the action note). ──
    let mut ssh_body: Vec<Ln> = Vec::new();
    for (index, action) in actions(t).iter().enumerate() {
        let mut row = Ln::new();
        if index == state.ssh_state.selected && state.ssh_state.focus == 0 {
            row.push(g.mark, theme.selection_style(true));
            row.push(format!(" {action}"), theme.bold(theme.pink));
        } else {
            row.push("  ", Style::new());
            row.push(*action, Style::new());
        }
        ssh_body.push(row);
    }
    if !state.ssh_state.note.is_empty() {
        ssh_body.push(Ln::new());
        ssh_body.push(Ln::styled(
            state.ssh_state.note.clone(),
            Style::new().fg(theme.green),
        ));
    }

    // ── The SERVER INFORMATION island's body: the facts + live sessions. ──
    let mut info_body: Vec<Ln> = Vec::new();
    let status_shown = t.ssh_state(status);
    let facts = [
        (
            t.ssh_server,
            t.tui_ssh_facts
                .replacen("{}", &status_shown, 1)
                .replacen("{}", t.ssh_boot_state(&overview.boot_state), 1)
                .replacen("{}", &t.num(overview.port), 1),
        ),
        (
            t.service,
            format!("{} ({})", overview.unit, overview.manager),
        ),
        (t.listeners, overview.listeners.clone()),
        (
            t.tui_client,
            if overview.client_available {
                t.available.to_string()
            } else {
                t.missing.to_string()
            },
        ),
        (
            t.tui_agent,
            format!("{} ({})", overview.agent_state, overview.agent_keys),
        ),
        (
            t.keys_access,
            t.tui_public_authorized
                .replacen("{}", &t.num(state.ssh_state.keys), 1)
                .replacen("{}", &t.num(state.ssh_state.authorized), 1),
        ),
    ];
    for (label, value) in facts {
        let mut row = Ln::new();
        // v0.9.91 round two: the label pads to its column and ALWAYS
        // keeps one separating space before the value — the old
        // `{label:<10}` let a long label («Keys and access») run
        // straight into its value («…access0 public»).
        row.push(format!("{label:<10} "), Style::new().fg(theme.cyan));
        let value = if state.privacy {
            t.value_hidden_privacy.to_string()
        } else {
            value
        };
        row.push(&value, Style::new().fg(status_color));
        info_body.push(row);
    }
    info_body.push(Ln::new());
    info_body.push(Ln::styled(t.tui_active_sessions, theme.bold(theme.cyan)));
    if state.ssh_state.sessions.is_empty() {
        info_body.push(Ln::styled(
            t.no_sessions,
            Style::new().fg(theme.gray),
        ));
    } else {
        for session in state.ssh_state.sessions.iter().take(2) {
            let text = if state.privacy {
                t.value_hidden_privacy.to_string()
            } else {
                session.clone()
            };
            info_body.push(Ln::text(text));
        }
    }

    // v0.9.87: the navigation map opens the frame at the top; the
    // contextual row keeps the bottom line.
    let nav_len = nav.len();
    let mut out: Vec<Ln> = nav;
    if side_by_side {
        // ── The island pair: SSH ~1/4 (at least wide enough for the longest
        // action label), SERVER INFORMATION ~3/4, equal heights. ──
        let pair_w = cols;
        let ssh_w = (pair_w / 4).max(34).min(pair_w.saturating_sub(44));
        let info_w = pair_w - ssh_w - 1;
        // v0.9.90: the pair leaves the history island its floor (top +
        // bottom + one body row + the blank separator) — the page can
        // never push the history island under the foot island.
        let body_h = ssh_body
            .len()
            .max(info_body.len())
            .max(8)
            .min(total_h.saturating_sub(6));
        let pair_h = body_h + 2;

        let ssh_title = Ln::styled(t.tui_ssh_title, theme.bold(theme.pink));
        let mut ssh_frame = vec![box_top(ssh_w, &ssh_title, theme, g, theme.pink)];
        for row in ssh_body.iter().take(body_h) {
            ssh_frame.push(box_row(ssh_w, row, theme, g, theme.pink));
        }
        while ssh_frame.len() < pair_h.saturating_sub(1) {
            ssh_frame.push(box_row(ssh_w, &Ln::new(), theme, g, theme.pink));
        }
        ssh_frame.push(box_bottom(ssh_w, g, theme.pink));

        let info_title = Ln::styled(t.tui_server_information, theme.bold(theme.pink));
        let mut info_frame = vec![box_top(info_w, &info_title, theme, g, theme.pink)];
        for row in info_body.iter().take(body_h) {
            info_frame.push(box_row(info_w, row, theme, g, theme.pink));
        }
        while info_frame.len() < pair_h.saturating_sub(1) {
            info_frame.push(box_row(info_w, &Ln::new(), theme, g, theme.pink));
        }
        info_frame.push(box_bottom(info_w, g, theme.pink));

        out.extend(join_rows(&ssh_frame, &info_frame));
    } else {
        // ── Narrow fallback: one stacked SSH island (actions, facts,
        // sessions), exactly the pre-0.9.11 composition. ──
        // v0.9.90: the same history-island floor applies — the stacked
        // island leaves the table its minimum (top + bottom + one body
        // row + the blank separator).
        let main_h = total_h
            .saturating_sub(8)
            .min(ssh_body.len() + info_body.len() + 4)
            .max(8)
            .min(total_h.saturating_sub(4));
        let body_cap = main_h.saturating_sub(2);
        let mut body: Vec<Ln> = ssh_body;
        body.push(Ln::styled(
            g.h.repeat(main_w.saturating_sub(4).min(56)),
            Style::new().fg(theme.gray),
        ));
        body.extend(info_body);
        body.truncate(body_cap.max(1));
        let main_title = Ln::styled(t.tui_ssh_title, theme.bold(theme.pink));
        let mut main_frame = vec![box_top(main_w, &main_title, theme, g, theme.pink)];
        for row in &body {
            main_frame.push(box_row(main_w, row, theme, g, theme.pink));
        }
        while main_frame.len() < main_h.saturating_sub(1) {
            main_frame.push(box_row(main_w, &Ln::new(), theme, g, theme.pink));
        }
        main_frame.push(box_bottom(main_w, g, theme.pink));
        out.extend(main_frame);
    }

    // ── History island: the device table (full width, unchanged). ──
    // v0.9.92 («قرار بود استانداردشون کنی شبیه به dash بشن فاصله ی بین
    // جزیره ها»): the island takes the WHOLE space the pair leaves —
    // its interior pads with blank Island rows, exactly like the
    // dashboard's stacked panels, so the page closes flush against the
    // foot island (no trailing blank gap). The islands touch
    // edge-to-edge like everywhere else.
    let lower_budget = total_h.saturating_sub(out.len() - nav_len).max(3);
    let table_w = main_w.saturating_sub(6).max(36);
    let port_w = 10usize;
    let date_w = 16usize;
    let remaining = table_w.saturating_sub(port_w + date_w + 6);
    let real_w = (remaining * 58 / 100).max(12);
    let custom_w = remaining.saturating_sub(real_w).max(8);

    let mut history_body: Vec<Ln> = Vec::new();
    let mut header = Ln::new();
    header.push(
        format!(
            "{:<port_w$}  {:<date_w$}  {:<real_w$}  {:<custom_w$}",
            t.tui_port_header,
            t.tui_last_date,
            t.tui_real_name,
            t.tui_custom_name
        ),
        theme.bold(theme.cyan),
    );
    history_body.push(header);
    if state.ssh_state.history.is_empty() {
        history_body.push(Ln::styled(
            t.tui_no_devices_hint,
            Style::new().fg(theme.gray),
        ));
    } else {
        for (index, entry) in state.ssh_state.history.iter().enumerate() {
            let port_text = match entry.port_argument() {
                Some(port) if !port.is_empty() => port,
                _ => t.tui_default.to_string(),
            };
            let real_name = if state.privacy {
                t.host_hidden_privacy.to_string()
            } else {
                let base = entry.host.clone();
                if entry.user.is_empty() {
                    base
                } else {
                    format!("{}@{base}", entry.user)
                }
            };
            let custom_name = if state.privacy {
                t.host_hidden_privacy.to_string()
            } else {
                entry.display_name()
            };
            let mark = if index == state.ssh_state.history_selected && state.ssh_state.focus == 1 {
                ">"
            } else {
                " "
            };
            let row_text = format!(
                "{mark} {port_text:<port_w$}  {date:<date_w$}  {real:<real_w$}  {custom:<custom_w$}",
                date = entry.last_used,
                real = real_name,
                custom = custom_name,
            );
            if index == state.ssh_state.history_selected && state.ssh_state.focus == 1 {
                history_body.push(Ln::styled(row_text, theme.selection_style(true)));
            } else {
                history_body.push(Ln::text(row_text));
            }
        }
    }

    let history_title = Ln::styled(t.tui_device_history, theme.bold(theme.pink));
    let mut history_frame = vec![box_top(main_w, &history_title, theme, g, theme.pink)];
    // v0.9.92: the body takes its natural rows, then the interior pads
    // with blank Island rows to the page's own budget — the island
    // closes flush against the foot island (the dashboard's stacked
    // panels' own fill rule).
    let history_rows_budget = lower_budget.saturating_sub(2).max(1);
    for row in history_body.iter().take(history_rows_budget) {
        history_frame.push(box_row(main_w, row, theme, g, theme.pink));
    }
    while history_frame.len() < lower_budget.saturating_sub(1) {
        history_frame.push(box_row(main_w, &Ln::new(), theme, g, theme.pink));
    }
    history_frame.push(box_bottom(main_w, g, theme.pink));

    out.extend(history_frame);
    // v0.9.90: the sandwich clamp — the content above can never slide
    // under the foot island; the slack pads above it.
    let foot_block = super::foot_island(
        cols,
        theme,
        g,
        t,
        if state.ssh_state.focus == 0 {
            t.tui_foot_ssh_actions
        } else {
            t.tui_foot_ssh_history
        },
    );
    out.truncate(rows.saturating_sub(foot_block.len()));
    while out.len() < rows.saturating_sub(foot_block.len()) {
        out.push(Ln::new());
    }
    out.extend(foot_block);
    out
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    // Prompt mode: collect a host[:user@] endpoint for Quick Connect.
    if let Some(prompt) = state.ssh_state.prompt.clone() {
        match key {
            TuiKey::Esc => {
                state.ssh_state.prompt = None;
                Outcome::Redraw
            }
            TuiKey::Enter => {
                state.ssh_state.prompt = None;
                state.send(CoreMsg::SshConnect(prompt));
                Outcome::Redraw
            }
            TuiKey::Backspace => {
                let mut prompt = prompt;
                prompt.pop();
                state.ssh_state.prompt = Some(prompt);
                Outcome::Redraw
            }
            TuiKey::Char(character) => {
                let mut prompt = prompt;
                prompt.push(*character);
                state.ssh_state.prompt = Some(prompt);
                Outcome::Redraw
            }
            _ => Outcome::Ignore,
        }
    } else if state.ssh_state.advanced {
        // v0.9.93: the ADVANCED menu owns every key while it is open.
        handle_advanced_key(state, key)
    } else {
        match key {
            TuiKey::Esc | TuiKey::Char('h') | TuiKey::Char('H') => Outcome::Back,
            TuiKey::Tab => {
                state.ssh_state.focus = 1 - state.ssh_state.focus;
                Outcome::Redraw
            }
            TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
                if state.ssh_state.focus == 0 {
                    state.ssh_state.selected = state.ssh_state.selected.saturating_sub(1);
                } else {
                    state.ssh_state.history_selected =
                        state.ssh_state.history_selected.saturating_sub(1);
                }
                Outcome::Redraw
            }
            TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
                if state.ssh_state.focus == 0 {
                    if state.ssh_state.selected + 1 < ACTIONS.len() {
                        state.ssh_state.selected += 1;
                    }
                } else if state.ssh_state.history_selected + 1 < state.ssh_state.history.len() {
                    state.ssh_state.history_selected += 1;
                }
                Outcome::Redraw
            }
            TuiKey::Enter => {
                if state.ssh_state.focus == 0 {
                    match state.ssh_state.selected {
                        0 => state.send(CoreMsg::SshToggleServer),
                        1 => state.send(CoreMsg::SshToggleBoot),
                        2 => state.ssh_state.prompt = Some(String::new()),
                        3 => {
                            if let Some(entry) = state
                                .ssh_state
                                .history
                                .get(state.ssh_state.history_selected)
                            {
                                state.send(CoreMsg::SshConnectHistory(
                                    state.ssh_state.history_selected,
                                ));
                                let _ = entry;
                            }
                        }
                        4 => state.send(CoreMsg::SshKeyManager),
                        // v0.9.93: the last action opens the ADVANCED menu
                        // — the GUI page's own security section.
                        _ => {
                            state.ssh_state.advanced = true;
                            state.ssh_state.advanced_sel = 0;
                        }
                    }
                } else if let Some(entry) = state
                    .ssh_state
                    .history
                    .get(state.ssh_state.history_selected)
                    .cloned()
                {
                    state.send(CoreMsg::SshConnectDestination(
                        entry.host.clone(),
                        entry.user.clone(),
                        entry.port_argument().unwrap_or_default(),
                    ));
                }
                Outcome::Redraw
            }
            TuiKey::Char('d') | TuiKey::Char('D') if state.ssh_state.focus == 1 => {
                state.send(CoreMsg::SshDeleteHistory(state.ssh_state.history_selected));
                Outcome::Redraw
            }
            _ => Outcome::Ignore,
        }
    }
}

/// Load the device history from the shared persistence (called on entry).
pub fn refresh_history(state: &mut AppState) {
    let paths = sakura_netscope_core::persistence::AppPaths::discover();
    state.ssh_state.history = load_ssh_history(&paths.ssh_history_file());
}

/// Reload history from disk after a Core mutation (used by the event loop).
pub fn reload_history(state: &mut AppState) {
    refresh_history(state);
}

// ── v0.9.93: the ADVANCED menu ──────────────────────────────────────────────

/// The ADVANCED menu's own page — the GUI SSH page's security section as
/// the terminal sees it: one island with the key-backup switch (moved out
/// of Settings) and the three security actions, the effective-settings
/// table below when an audit has run.
fn render_advanced(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());

    let nav = super::nav_shortcut_rows(cols, theme, g, t, super::Screen::Ssh);
    let foot = super::foot_island(cols, theme, g, t, t.tui_foot_ssh_advanced);
    let content_h = rows.saturating_sub(nav.len() + foot.len()).max(6);

    // ── The menu island: the switch + the three actions. ──
    let gpg_available = sakura_netscope_core::platform::command_exists("gpg");
    let mut menu: Vec<Ln> = Vec::new();
    // The key-backup switch — the moved Settings row, wearing the GUI's own
    // on/off wording (dimmed when gpg is missing, exactly like the GUI's
    // disabled toggle).
    {
        let index = 0;
        let focused = state.ssh_state.advanced_sel == index;
        let mut row = Ln::new();
        if focused {
            row.push(g.mark, Style::new().fg(theme.rose));
            row.push(" ", Style::new());
        } else {
            row.push("  ", Style::new());
        }
        let enabled = gpg_available;
        let label_style = if focused && enabled {
            theme.bold(theme.pink)
        } else if enabled {
            Style::new().fg(theme.text)
        } else {
            Style::new().fg(theme.gray)
        };
        row.push(advanced_row_label(index, t), label_style);
        row.push("  ", Style::new());
        let value = if state.settings.ssh_key_backup {
            t.tui_opt_gpg
        } else {
            t.tui_opt_gpg_off
        };
        row.push(
            format!("< {value} >"),
            Style::new().fg(if state.settings.ssh_key_backup && enabled {
                theme.green
            } else {
                theme.gray
            }),
        );
        menu.push(row);
        if !enabled {
            menu.push(Ln::styled(
                format!("    {}", t.key_backup_off),
                Style::new().fg(theme.gray),
            ));
        }
    }
    for index in 1..ADVANCED_ROWS {
        let focused = state.ssh_state.advanced_sel == index;
        let mut row = Ln::new();
        if focused {
            row.push(g.mark, Style::new().fg(theme.rose));
            row.push(" ", Style::new());
        } else {
            row.push("  ", Style::new());
        }
        row.push(
            advanced_row_label(index, t),
            if focused {
                theme.bold(theme.pink)
            } else {
                Style::new().fg(theme.text)
            },
        );
        menu.push(row);
    }
    if !state.ssh_state.note.is_empty() {
        menu.push(Ln::new());
        menu.push(Ln::styled(
            state.ssh_state.note.clone(),
            Style::new().fg(theme.green),
        ));
    }

    // ── The effective-settings island (the last audit's rows). ──
    let mut audit_body: Vec<Ln> = Vec::new();
    if let Some(audit) = &state.ssh_state.audit {
        if !audit.config_readable {
            audit_body.push(Ln::styled(
                t.config_unreadable,
                Style::new().fg(theme.yellow),
            ));
        } else {
            for row in &audit.rows {
                let mut line = Ln::new();
                line.push(
                    format!("{:<24} ", row.name),
                    Style::new().fg(theme.text),
                );
                let value = if row.note.is_empty() {
                    row.value.clone()
                } else {
                    format!("{} — {}", row.value, row.note)
                };
                line.push(format!("{:<28}", value), Style::new().fg(theme.gray));
                if !row.verdict.is_empty() {
                    let (word, color) = if row.verdict == "ok" {
                        (t.verdict_ok, theme.green)
                    } else {
                        (t.verdict_review, theme.yellow)
                    };
                    line.push(word, Style::new().fg(color));
                }
                audit_body.push(line);
            }
        }
        let key_rows = [
            (t.listeners, audit.listeners.clone()),
            (t.host_keys, audit.host_keys.clone()),
            (t.firewall, audit.firewall.clone()),
        ];
        for (label, value) in key_rows {
            let mut line = Ln::new();
            line.push(format!("{:<24} ", label), Style::new().fg(theme.cyan));
            line.push(value, Style::new().fg(theme.gray));
            audit_body.push(line);
        }
    } else {
        audit_body.push(Ln::styled(
            t.tui_ssh_audit_hint,
            Style::new().fg(theme.gray),
        ));
    }

    let menu_h = menu.len() + 2;
    // v0.9.95: the effective-settings island STRETCHES to close the page —
    // the dashboard's own fill convention (the v0.9.92 edge-to-edge rule;
    // the old natural-height clamp left a blank gap of raw rows above the
    // foot island).
    let audit_h = content_h.saturating_sub(menu_h).max(audit_body.len() + 2);
    let mut out = nav;
    out.extend(finish_ssh_island(
        t.advanced_settings,
        menu,
        cols,
        menu_h,
        theme,
        g,
    ));
    if audit_h >= 3 {
        out.extend(finish_ssh_island(
            t.effective_settings,
            audit_body,
            cols,
            audit_h,
            theme,
            g,
        ));
    }
    while out.len() < rows.saturating_sub(foot.len()) {
        out.push(Ln::new());
    }
    out.truncate(rows.saturating_sub(foot.len()));
    out.extend(foot);
    out
}

/// Box one advanced island body into its frame (the page's own twin of the
/// configs `finish_island`).
fn finish_ssh_island(
    title: &str,
    body: Vec<Ln>,
    w: usize,
    height: usize,
    theme: &TuiTheme,
    g: &Glyphs,
) -> Vec<Ln> {
    let mut title_row = Ln::new();
    title_row.push(title, theme.bold(theme.pink));
    let mut out = vec![box_top(w, &title_row, theme, g, theme.pink)];
    if height <= 1 {
        return out;
    }
    let inner = w.saturating_sub(4);
    for row in &body {
        if out.len() >= height.saturating_sub(1) {
            break;
        }
        let mut row = row.clone();
        row.fit(inner, None);
        out.push(box_row(w, &row, theme, g, theme.pink));
    }
    while out.len() < height.saturating_sub(1) {
        out.push(box_row(w, &Ln::new(), theme, g, theme.pink));
    }
    out.truncate(height.saturating_sub(1));
    out.push(box_bottom(w, g, theme.pink));
    out
}

/// The ADVANCED menu's keys — Up/Down walk the rows, Enter runs, the
/// switch answers Left/Right too, Esc returns to the actions.
fn handle_advanced_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    match key {
        TuiKey::Esc | TuiKey::Char('a') | TuiKey::Char('A') | TuiKey::Char('h') | TuiKey::Char('H') => {
            state.ssh_state.advanced = false;
            Outcome::Redraw
        }
        TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
            state.ssh_state.advanced_sel = state.ssh_state.advanced_sel.saturating_sub(1);
            Outcome::Redraw
        }
        TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
            if state.ssh_state.advanced_sel + 1 < ADVANCED_ROWS {
                state.ssh_state.advanced_sel += 1;
            }
            Outcome::Redraw
        }
        TuiKey::Left | TuiKey::Right | TuiKey::Char('l') | TuiKey::Char('L')
            if state.ssh_state.advanced_sel == 0 =>
        {
            toggle_key_backup(state);
            Outcome::Redraw
        }
        TuiKey::Enter | TuiKey::Char(' ') => match state.ssh_state.advanced_sel {
            0 => {
                toggle_key_backup(state);
                Outcome::Redraw
            }
            1 => {
                state.send(CoreMsg::SshRunAudit);
                Outcome::Redraw
            }
            2 => {
                state.send(CoreMsg::SshRunPrivilegedAudit);
                Outcome::Redraw
            }
            _ => {
                state.send(CoreMsg::SshSecurityWizard);
                Outcome::Redraw
            }
        },
        _ => Outcome::Ignore,
    }
}

/// The moved key-backup switch — the same GPG gate the Settings row wore
/// (a missing gpg explains itself instead of flipping).
fn toggle_key_backup(state: &mut AppState) {
    let t = texts(state.language());
    if !state.settings.ssh_key_backup
        && !sakura_netscope_core::platform::command_exists("gpg")
    {
        state.ssh_state.note = t.tui_note_gpg_required.to_string();
        return;
    }
    state.settings.ssh_key_backup = !state.settings.ssh_key_backup;
    state.settings.validate();
    state.save_settings();
    state.ssh_state.note.clear();
}

const _: () = {
    // The Core `SshHistoryEntry` API (display_name, port_argument,
    // destination) is exercised in the core crate's tests.
};
