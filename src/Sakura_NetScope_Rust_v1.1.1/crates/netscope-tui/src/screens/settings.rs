//! The Settings screen — the terminal presentation of the shared settings
//! schema (Blueprint 4.1.0 §22.9), grouped by category with Left/Right/Enter
//! editing, plus the shared Core save path. The schema and validation are
//! owned by the Core settings service; this screen only presents and
//! collects.
//!
//! v0.9.11: the menu is SECTIONED — a centred tab row (one button per
//! category, walked with Tab/Shift+Tab) and one category's rows at a time.
//! v0.9.12: the value rows render ONE PER LINE — with the tabbed sections
//! each list is short, so the old two-column pairing was retired — and the
//! frame fills the WHOLE terminal height like the other full pages
//! (`pin_bottom`: the island stretches down to the shortcut footer). The
//! GENERAL category is gone with its only row (Default interface): the
//! saved default changes only through the About page and F1. Appearance
//! gains the "terminal background" toggle (custom / default, stored per
//! appearance).
//!
//! v0.9.10: the VPN category mirrors the GUI Settings page's VPN tab — the
//! NetScope proxy rows (hostname/port/type/probes/speed-test mode, the old
//! `ROUTING & DNS` group), the `remove originals after converting` switch,
//! the local scan-folder manager (a add · d restore defaults · Enter/x
//! remove) and the remote subscription-source manager (s add · t toggle ·
//! f refresh · r refresh all · x remove) — all through the SAME
//! `configs::ConfigPreferences` persistence the GUI edits.
//!
//! v0.9.83: the LANGUAGE and Persian-font rows are RETIRED (the TUI is
//! English-only now) and the SOUND category arrives — the terminal face of
//! the GUI Personalization page's Sound island (master volume, the
//! task-finished switch, the notification switch) plus its Customize
//! sub-page: one row per notification/completion event with the chosen
//! theme sound, its own volume, a preview and a custom-file path. The click
//! family stays GUI-only (a terminal has no pointer events).
//!
//! v0.9.84: the MONITORING category mirrors the GUI's own page — the
//! intervals and history rows plus the MANAGE TARGETS sub-page (the GUI's
//! four manage islands: per-group prefix selection, item add/edit/delete,
//! prefix add/rename/delete and the live-metric sort) — and the VPN
//! category's old hostname/port/type compose rows are RETIRED for the
//! NetScope proxy-prefix sub-page (the GUI's saved chips: add/edit chains,
//! make default, delete). The IP family and DNS host rows are gone with
//! them — the GUI removed both long ago.

use super::{Outcome, Screen, draw_screen_with_islands};
use crate::app::{AppState, CatalogEvent, CoreMsg};
use crate::glyphs::Glyphs;
use crate::line::Ln;
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::{Language, Texts, texts};
use sakura_netscope_core::model::{ProbeStatus, ScanSnapshot, TargetGroup, TargetItem};
use sakura_netscope_core::services::configs;
use sakura_netscope_core::services::sound::{self, SoundEvent};
use sakura_netscope_core::theme::catalog::themes;

/// The stable identity of one adjustable value row — indices shift with the
/// layout, ids never do (v0.9.10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingId {
    Theme,
    Appearance,
    /// v0.9.12: the terminal background choice for the resolved appearance —
    /// "custom" paints the theme's own surfaces, "default" keeps the
    /// terminal's configured background. Stored per appearance.
    TerminalBackground,
    AsciiMode,
    /// v0.9.83: master volume for the event sounds (0..100, 5-step) — the
    /// terminal face of the GUI Sound island's slider.
    SoundVolume,
    /// v0.9.83: the task-finished completion switch.
    SoundCompletions,
    /// v0.9.83: the notify-send bridge switch (toasts + the notify sound).
    SoundNotify,
    /// v0.9.83: an ACTION row — Enter opens the customize sub-page (the
    /// GUI's Customize sound popup).
    SoundCustomize,
    RefreshInterval,
    HistoryWindow,
    ProbeTimeout,
    DegradedRtt,
    ParallelProbes,
    IpRefresh,
    /// v0.9.84: an ACTION row — Enter opens the Manage targets sub-page
    /// (the GUI Monitoring tab's four manage islands).
    ManageTargets,
    /// v0.9.84: an ACTION row — Enter opens the NetScope proxy-prefix
    /// sub-page (the GUI VPN tab's proxy island chips). The old
    /// hostname/port/type compose rows are gone with it — a proxy is a
    /// saved named prefix now, exactly like the GUI.
    ProxyPrefixes,
    ProxyForProbes,
    SpeedtestProxy,
    RemoveAfterConvert,
}

/// One selectable row target: an adjustable value, a VPN scan folder or a
/// remote subscription source (v0.9.10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowTarget {
    Value(SettingId),
    VpnFolder(usize),
    VpnSource(usize),
}

/// The ordered value rows: (id, label, category). v0.9.12: the rows render
/// ONE PER LINE, so the labels may use the full single-column width.
/// v0.9.93: the categories mirror the GUI Settings page's OWN three tabs —
/// PERSONALIZATION (the GUI's first tab: the shared theme/appearance rows
/// plus the Sound island's shared rows), MONITORING and VPN. The old
/// SCANNING and SECURITY categories are GONE (the report: «چیزای اضافه مثل
/// scaning هست که باید پاک بشه مثلا security هم باید پاک بشه»): the scan
/// flags live on the GUI's dashboard toggles, and the SSH key-backup row
/// moved into the SSH page's own Advanced menu.
const ROWS: &[(SettingId, &str, &str)] = &[
    // ── PERSONALIZATION (the GUI's first tab; the SHARED rows only — the
    //    GUI-only material/animation/font/window rows never port) ──
    (SettingId::Theme, "Theme", "appearance"),
    (SettingId::Appearance, "Appearance", "appearance"),
    (SettingId::TerminalBackground, "Terminal background", "appearance"),
    (SettingId::AsciiMode, "ASCII mode", "appearance"),
    // The Sound island's shared rows ride the same tab, exactly like the
    // GUI's Personalization page.
    (SettingId::SoundVolume, "Volume", "appearance"),
    (SettingId::SoundCompletions, "Task-finished sounds", "appearance"),
    (SettingId::SoundNotify, "System notifications", "appearance"),
    (SettingId::SoundCustomize, "Customize sound", "appearance"),
    // ── MONITORING ──
    (SettingId::RefreshInterval, "Refresh interval", "monitoring"),
    (SettingId::HistoryWindow, "History window", "monitoring"),
    (SettingId::ProbeTimeout, "Probe timeout", "monitoring"),
    (SettingId::DegradedRtt, "Degraded RTT", "monitoring"),
    (SettingId::ParallelProbes, "Parallel probes", "monitoring"),
    (SettingId::IpRefresh, "IP refresh every", "monitoring"),
    // v0.9.84: the GUI's four MANAGE islands ride a sub-page (a/n).
    (SettingId::ManageTargets, "Manage items", "monitoring"),
    // ── VPN (the GUI Settings VPN category) ──
    // v0.9.84: the hostname/port/type compose rows are retired — the
    // NetScope proxy is a saved named prefix now (the sub-page).
    (SettingId::ProxyPrefixes, "NetScope proxy", "vpn"),
    (SettingId::ProxyForProbes, "Prefix for monitoring", "vpn"),
    (SettingId::SpeedtestProxy, "Speed test proxy", "vpn"),
    (SettingId::RemoveAfterConvert, "Remove originals", "vpn"),
];

/// The category headers, in render order. v0.9.93: the TUI mirrors the
/// GUI's OWN three tabs — Personalization, Monitoring, VPN. The SCANNING
/// and SECURITY & SSH categories are gone (the scan flags are the GUI
/// dashboard's own toggles; the key-backup row lives in the SSH page's
/// Advanced menu now).
const CATEGORY_ORDER: &[(&str, &str)] = &[
    ("appearance", "PERSONALIZATION"),
    ("monitoring", "MONITORING"),
    ("vpn", "VPN"),
];

/// v0.9.13: the localized label of one row — the shared catalogue owns the
/// wording (the same fields the GUI Settings page uses), with the English
/// const above as the stable identity and the fallback.
fn row_label_lang(id: SettingId, t: &Texts) -> &'static str {
    match id {
        SettingId::Theme => t.theme_label,
        SettingId::Appearance => t.mode_label,
        SettingId::TerminalBackground => t.tui_terminal_background,
        SettingId::AsciiMode => t.tui_ascii_mode,
        SettingId::SoundVolume => t.sound_volume_label,
        SettingId::SoundCompletions => t.sound_completion_label,
        SettingId::SoundNotify => t.sound_notify_label,
        SettingId::SoundCustomize => t.sound_customize_button,
        SettingId::RefreshInterval => t.tui_row_interval,
        SettingId::HistoryWindow => t.history_label,
        SettingId::ProbeTimeout => t.timeout_label,
        SettingId::DegradedRtt => t.tui_row_degraded,
        SettingId::ParallelProbes => t.parallel_label,
        SettingId::IpRefresh => t.tui_row_ip_refresh,
        // v0.9.84: the two sub-page ACTION rows.
        SettingId::ManageTargets => t.manage_items,
        SettingId::ProxyPrefixes => t.proxy_island,
        // v0.9.82: the GUI renamed the pill ("Prefix for monitoring");
        // the TUI row wears the same caption now.
        SettingId::ProxyForProbes => t.use_proxy_tests,
        SettingId::SpeedtestProxy => t.tui_row_speedtest_proxy,
        SettingId::RemoveAfterConvert => t.tui_row_remove,
    }
}

/// v0.9.13: the localized section TAB captions, in CATEGORY_ORDER. v0.9.93:
/// the first tab wears the GUI's own renamed caption (Personalization) and
/// the Sound island rides it — the same three tabs the GUI Settings page
/// owns.
fn section_caption(index: usize, t: &Texts) -> &'static str {
    match CATEGORY_ORDER.get(index).map(|(key, _)| *key) {
        Some("monitoring") => t.category_monitoring,
        Some("vpn") => t.category_vpn,
        _ => t.category_appearance,
    }
}

fn row_category(id: SettingId) -> &'static str {
    ROWS.iter()
        .find(|(candidate, _, _)| *candidate == id)
        .map(|(_, _, category)| *category)
        .unwrap_or("")
}

/// The edit targets — STABLE codes carried by the bottom-line editor's row
/// slot (opaque to the app-level paste routing, which only compares them for
/// equality). Layout indices never leak into the editor.
const EDIT_VPN_FOLDER: usize = 9004;
const EDIT_VPN_SOURCE_NAME: usize = 9005;
const EDIT_VPN_SOURCE_URL: usize = 9006;

/// Settings list state.
#[derive(Clone, Debug)]
pub struct SettingsState {
    pub selected: usize,
    /// The top VISIBLE LINE of the two-column layout (not a flat row).
    pub top: usize,
    /// v0.9.11: the active section TAB — the index into CATEGORY_ORDER.
    /// Tab/Shift+Tab walk the categories; the page shows
    /// ONE category's rows at a time under the centred button row.
    pub section: usize,
    /// A text edit in progress: (stable target code, prompt, current value).
    pub edit: Option<(usize, String, String)>,
    /// v0.9.8: an in-screen validation note (invalid proxy host/port, a
    /// missing GPG, a blocked toggle) rendered INSIDE the Island — the
    /// footer's rows belong to the shortcuts, so errors surface where the
    /// edit happened instead of overwriting the footer.
    pub note: String,
    /// v0.9.10: the shared Configs preferences (VPN scan folders + remote
    /// sources) — loaded on Settings entry through the same persistence the
    /// GUI's Settings page reads, and kept in sync by the refresh messages.
    pub prefs: configs::ConfigPreferences,
    /// Whether the preferences were loaded for this session (renderer tests
    /// never load them, keeping their layout deterministic).
    pub prefs_loaded: bool,
    /// The pending source name between the add-source prompts.
    pub pending_source_name: Option<String>,
    /// v0.9.83: the Sound customize sub-page (the GUI's Customize sound
    /// popup) — Some while it is open; the event list replaces the tab rows
    /// and its own footer explains the keys.
    pub sound_customize: Option<SoundCustomizeState>,
    /// v0.9.84: the Manage targets sub-page (the GUI Monitoring tab's four
    /// manage islands) — Some while it is open.
    pub manage: Option<ManageState>,
    /// v0.9.84: the NetScope proxy-prefix sub-page (the GUI VPN tab's
    /// proxy island chips) — Some while it is open.
    pub proxy_prefixes: Option<ProxyPrefixState>,
    /// v0.9.84: the in-flight item/prefix draft of the manage prompt chain
    /// (name → host).
    pub manage_draft: Option<ManageDraft>,
    /// v0.9.84: the in-flight draft of the proxy-prefix prompt chain
    /// (name → host → port → type).
    pub px_draft: Option<PxDraft>,
    /// v0.9.84: per-group manage sort selections (the GUI's app-shell map;
    /// the shipped default is "fastest").
    pub manage_sorts: [String; 4],
}

/// v0.9.84: the Manage targets sub-page's cursor — the active group tab
/// (an index into the dashboard's `PANEL_ORDER`) and the item-row cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManageState {
    pub group: usize,
    pub selected: usize,
}

/// v0.9.84: the proxy-prefix sub-page's cursor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProxyPrefixState {
    pub selected: usize,
}

/// v0.9.84: one step of the manage prompt chain — the group and prefix
/// being edited, the item being added (`None`) or edited (`Some(id)`), and
/// the name already collected.
#[derive(Clone, Debug)]
pub struct ManageDraft {
    pub group: TargetGroup,
    pub prefix: String,
    pub item: Option<String>,
    pub name: String,
}

/// v0.9.84: the proxy-prefix prompt chain's accumulator — the prefix being
/// created (`editing = None`) or edited, then name/host/port/type as they
/// are collected. An edit seeds every field from the saved row.
#[derive(Clone, Debug)]
pub struct PxDraft {
    pub editing: Option<String>,
    pub name: String,
    pub icon: String,
    pub host: String,
    pub port: String,
    pub proxy_type: String,
}

/// v0.9.83: the Sound customize sub-page's cursor — the selected event row
/// and the focused field (0 = the theme sound, 1 = the per-event volume).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoundCustomizeState {
    pub selected: usize,
    pub field: usize,
}

/// v0.9.83: the events the customize sub-page lists — every notification
/// and completion event; the click family is GUI-only (no pointer events in
/// a terminal) per the port's scope.
const CUSTOMIZE_EVENTS: [SoundEvent; 6] = [
    SoundEvent::Notify,
    SoundEvent::ConfigFetchDone,
    SoundEvent::SpeedTestDone,
    SoundEvent::MirrorTestDone,
    SoundEvent::UpdateAvailable,
    SoundEvent::UpdateInstalled,
];

/// v0.9.83: the edit target code of the customize sub-page's custom-path
/// prompt (the `c` key — the terminal's file picker).
const EDIT_SOUND_CUSTOM_PATH: usize = 9007;
/// v0.9.84: the Manage sub-page's prompt chain — item name, item host,
/// prefix name (add or rename).
const EDIT_MANAGE_ITEM_NAME: usize = 9008;
const EDIT_MANAGE_ITEM_HOST: usize = 9009;
const EDIT_MANAGE_PREFIX_NAME: usize = 9010;
/// v0.9.84: the proxy-prefix sub-page's prompt chain — name, host, port,
/// type.
const EDIT_PX_NAME: usize = 9011;
const EDIT_PX_HOST: usize = 9012;
const EDIT_PX_PORT: usize = 9013;
const EDIT_PX_TYPE: usize = 9014;

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            selected: 0,
            top: 0,
            section: 0,
            edit: None,
            note: String::new(),
            prefs: configs::ConfigPreferences::default(),
            prefs_loaded: false,
            pending_source_name: None,
            sound_customize: None,
            manage: None,
            proxy_prefixes: None,
            manage_draft: None,
            px_draft: None,
            // v0.9.81's shipped default: the manage rows open "fastest".
            manage_sorts: [
                "fastest".to_string(),
                "fastest".to_string(),
                "fastest".to_string(),
                "fastest".to_string(),
            ],
        }
    }
}

/// v0.9.10: load the shared Configs preferences on Settings entry — the same
/// `initialize_preferences` path the GUI runs at startup (idempotent: it
/// writes the defaults exactly once on a fresh profile).
pub fn load_prefs(state: &mut AppState) {
    let paths = sakura_netscope_core::persistence::AppPaths::discover();
    let home = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    match configs::initialize_preferences(&paths.configs_preferences_file(), &home) {
        Ok(prefs) => {
            state.settings_nav.prefs = prefs;
            state.settings_nav.prefs_loaded = true;
        }
        Err(error) => {
            state.settings_nav.note = texts(state.language())
                .tui_note_prefs_load_failed
                .replace("{}", &error.to_string());
        }
    }
}

/// Persist the current in-memory preferences through the shared writer.
fn save_prefs(state: &AppState) {
    let paths = sakura_netscope_core::persistence::AppPaths::discover();
    let _ = configs::save_preferences(&paths.configs_preferences_file(), &state.settings_nav.prefs);
}

/// The selectable rows in VISUAL order: the ACTIVE SECTION's value rows,
/// with the VPN scan folders and remote sources inserted after the VPN
/// value rows (where their blocks render). v0.9.11: the tabs mean only one
/// category's rows exist at a time.
pub fn row_targets(state: &AppState) -> Vec<RowTarget> {
    let section = state
        .settings_nav
        .section
        .min(CATEGORY_ORDER.len().saturating_sub(1));
    let (active, _) = CATEGORY_ORDER[section];
    let mut targets: Vec<RowTarget> = ROWS
        .iter()
        .filter(|(_, _, category)| *category == active)
        .map(|(id, _, _)| RowTarget::Value(*id))
        .collect();
    if active == "vpn" {
        let mut blocks: Vec<RowTarget> = (0..state.settings_nav.prefs.scan_directories.len())
            .map(RowTarget::VpnFolder)
            .collect();
        blocks.extend((0..state.settings_nav.prefs.remote_sources.len()).map(RowTarget::VpnSource));
        targets.extend(blocks);
    }
    targets
}

/// v0.9.92: the Find page's `Setting` target — the GUI's own activation
/// behaviour («opens the Settings view on one category and scrolls to
/// the exact control row»): jump to the category tab, select the row the
/// shared index's anchor names, and let the page's own window math
/// scroll it into view. Rows the TUI does not carry (the GUI-only
/// appearance controls) land on their category's lead row; a sub-page
/// that happens to be open closes first so the jump lands on the tabs.
pub fn focus_setting(state: &mut AppState, category: &str, anchor: &str) {
    let section = CATEGORY_ORDER
        .iter()
        .position(|(key, _)| *key == category)
        .unwrap_or(0);
    let id = setting_anchor_row(anchor);
    let (active, _) = CATEGORY_ORDER[section];
    let selected = ROWS
        .iter()
        .filter(|(_, _, row_category)| *row_category == active)
        .position(|(row_id, _, _)| Some(*row_id) == id)
        .unwrap_or(0);
    state.screen = crate::screens::Screen::Settings;
    state.settings_nav.section = section;
    state.settings_nav.selected = selected;
    state.settings_nav.top = 0;
    state.settings_nav.edit = None;
    state.settings_nav.note.clear();
    state.settings_nav.pending_source_name = None;
    state.settings_nav.sound_customize = None;
    state.settings_nav.manage = None;
    state.settings_nav.proxy_prefixes = None;
}

/// v0.9.92: the shared search index's setting anchors → the TUI's own
/// rows. The GUI-only appearance controls (density, language, font
/// metrics, the animation family) have no TUI row — `None` lets the
/// caller fall back to the category's lead row.
fn setting_anchor_row(anchor: &str) -> Option<SettingId> {
    use SettingId::*;
    Some(match anchor {
        // Appearance
        "theme" => Theme,
        "mode" => Appearance,
        // Sound (the GUI's Sound island rows)
        "sound-volume" => SoundVolume,
        "sound-completions" | "sound-clicks" => SoundCompletions,
        "sound-notify" => SoundNotify,
        "sound-customize" => SoundCustomize,
        // Monitoring
        "interval" => RefreshInterval,
        "timeout" => ProbeTimeout,
        "degraded" => DegradedRtt,
        "history" => HistoryWindow,
        "parallel" => ParallelProbes,
        "ip-refresh" | "ip-family" | "dns-host" => IpRefresh,
        // VPN
        "proxy-host" | "proxy-port" | "proxy-type" => ProxyPrefixes,
        "use-proxy" => ProxyForProbes,
        "speedtest-proxy" => SpeedtestProxy,
        // The GUI-only appearance controls — no TUI row of their own.
        _ => return None,
    })
}

/// One rendered line + the selectable row indices it hosts.
struct LayoutLine {
    ln: Ln,
    rows: Vec<usize>,
}

pub fn render(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t: &Texts = texts(state.language());
    // v0.9.83: the customize sub-page REPLACES the tab rows while it is
    // open (the GUI's Customize sound popup).
    if state.settings_nav.sound_customize.is_some() {
        return render_sound_customize(state, cols, rows);
    }
    // v0.9.84: the Manage targets sub-page (the GUI Monitoring tab's four
    // manage islands) and the proxy-prefix sub-page (the GUI VPN tab's
    // proxy island) own the whole page while open.
    if state.settings_nav.manage.is_some() {
        return render_manage(state, cols, rows);
    }
    if state.settings_nav.proxy_prefixes.is_some() {
        return render_proxy_prefixes(state, cols, rows);
    }
    let note = state.settings_nav.note.clone();
    let targets = row_targets(state);
    let selected = state
        .settings_nav
        .selected
        .min(targets.len().saturating_sub(1));
    let lines = layout_lines(state, &targets, selected, cols);

    // v0.9.11: the section TAB row — centred buttons like the About page's
    // action row, the active section armed, walked with Tab/Shift+Tab.
    let section = state
        .settings_nav
        .section
        .min(CATEGORY_ORDER.len().saturating_sub(1));
    let mut tab_row = Ln::new();
    // v0.9.13: the captions localize through the catalogue; the layout math
    // measures the ACTIVE language's strings, never the English fallback.
    let captions: Vec<&str> = (0..CATEGORY_ORDER.len())
        .map(|index| section_caption(index, t))
        .collect();
    let buttons_w: usize = captions
        .iter()
        .map(|label| label.chars().count() + 6)
        .sum::<usize>()
        + 3 * (captions.len().saturating_sub(1));
    let inner = cols.max(40).saturating_sub(4);
    if buttons_w + 2 <= inner {
        tab_row.gap((inner.saturating_sub(buttons_w)) / 2, None);
    }
    for (index, label) in captions.iter().enumerate() {
        if index > 0 {
            tab_row.push("   ", Style::new());
        }
        if index == section {
            tab_row.push(g.mark, Style::new().fg(theme.rose));
            tab_row.push(format!(" [ {label} ]"), theme.bold(theme.pink));
        } else {
            tab_row.push(format!("   {label}  "), Style::new().fg(theme.cyan));
        }
    }

    // The visible window: the frame stretches to the FULL terminal height
    // (v0.9.12, like the other full pages), so the budget is the frame's
    // own chrome — borders, the tab row + its padding, the shortcut
    // islands' whole chrome (the tabs island above, the foot island
    // below — v0.9.90 keeps both) — plus the in-frame note/editor rows.
    let footer_rows = crate::screens::nav_row_count(cols, t) + crate::screens::FOOT_ISLAND_ROWS;
    let reserved = 4
        + footer_rows
        + usize::from(!note.is_empty())
        + 2 * usize::from(state.settings_nav.edit.is_some());
    let visible = rows.saturating_sub(reserved).max(6).min(lines.len());

    // Keep the selected row's line inside the window.
    let selected_line = lines
        .iter()
        .position(|line| line.rows.contains(&selected))
        .unwrap_or(0);
    let mut top = state
        .settings_nav
        .top
        .min(lines.len().saturating_sub(visible));
    if selected_line < top {
        top = selected_line;
    }
    if selected_line >= top + visible {
        top = selected_line + 1 - visible;
    }

    let mut content: Vec<Ln> = Vec::new();
    content.push(tab_row);
    content.push(Ln::new());
    for line in lines.iter().skip(top).take(visible) {
        content.push(line.ln.clone());
    }

    // The bottom-line text editor.
    if let Some((_, prompt, current)) = &state.settings_nav.edit {
        let mut edit_line = Ln::new();
        edit_line.push(prompt, Style::new());
        edit_line.push(" ", Style::new());
        edit_line.push(current, Style::new().fg(theme.cyan));
        edit_line.push("_", Style::new());
        content.push(Ln::new());
        content.push(edit_line);
    }

    // v0.9.8: the in-screen validation note — errors surface inside the
    // Island, never on the shortcut footer.
    if !note.is_empty() {
        content.push(Ln::styled(note, Style::new().fg(theme.red)));
    }

    // v0.9.12: the frame fills the WHOLE terminal height — the main island
    // stretches down to the shortcut footer (`pin_bottom`), like the other
    // full pages — and stays full-width.
    draw_screen_with_islands(
        t.nav_settings,
        t.tui_foot_settings,
        &content,
        &[],
        true,
        cols,
        rows,
        theme,
        g,
        true,
        t,
        Screen::Settings,
    )
}

/// Build the ACTIVE SECTION's layout: the section's value rows ONE PER
/// LINE (v0.9.12 — the two-column pairing was retired with the tabbed
/// sections, whose lists are short), and, for the VPN section, the
/// folder/source blocks full-width after the VPN value rows.
fn layout_lines(
    state: &AppState,
    targets: &[RowTarget],
    selected: usize,
    cols: usize,
) -> Vec<LayoutLine> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t: &Texts = texts(state.language());
    let inner = cols.max(40).saturating_sub(4);
    let mut lines: Vec<LayoutLine> = Vec::new();

    let section = state
        .settings_nav
        .section
        .min(CATEGORY_ORDER.len().saturating_sub(1));
    let (category, _header) = CATEGORY_ORDER[section];
    let category_rows: Vec<usize> = targets
        .iter()
        .enumerate()
        .filter(
            |(_, target)| matches!(target, RowTarget::Value(id) if row_category(*id) == category),
        )
        .map(|(index, _)| index)
        .collect();
    if !category_rows.is_empty() {
        // v0.9.12: one value row per visual line — the tabbed sections are
        // short, so the single column reads cleaner than the old pairing.
        for &index in &category_rows {
            let cell = value_cell(state, targets[index], index == selected, 26, inner, t);
            lines.push(LayoutLine {
                ln: cell,
                rows: vec![index],
            });
        }

        // ── The VPN blocks: folders, then sources (full width). ──
        if category == "vpn" {
            let prefs = &state.settings_nav.prefs;
            lines.push(LayoutLine {
                ln: Ln::new(),
                rows: Vec::new(),
            });
            let mut folders_label = Ln::new();
            folders_label.push(t.tui_scan_folders, theme.bold(theme.pink));
            folders_label.push("   ", Style::new());
            folders_label.push(t.tui_vpn_folders_hint, Style::new().fg(theme.gray));
            lines.push(LayoutLine {
                ln: folders_label,
                rows: Vec::new(),
            });
            if prefs.scan_directories.is_empty() {
                lines.push(LayoutLine {
                    ln: Ln::styled(
                        format!("  {}", t.tui_no_folders_hint),
                        Style::new().fg(theme.gray),
                    ),
                    rows: Vec::new(),
                });
            } else {
                for (slot, path) in prefs.scan_directories.iter().enumerate() {
                    let index = targets
                        .iter()
                        .position(|target| *target == RowTarget::VpnFolder(slot))
                        .unwrap_or(usize::MAX);
                    let is_selected = index == selected;
                    let exists = path.is_dir();
                    let mut row = Ln::new();
                    if is_selected {
                        row.push(g.mark, Style::new().fg(theme.rose));
                    } else {
                        row.push(" ", Style::new());
                    }
                    row.push(
                        if exists { g.ok } else { g.bad },
                        Style::new().fg(if exists { theme.green } else { theme.red }),
                    );
                    row.push(" ", Style::new());
                    let path_text = path.display().to_string();
                    if is_selected {
                        row.push(path_text, theme.bold(theme.pink));
                    } else {
                        row.push(path_text, Style::new().fg(theme.text));
                    }
                    if !exists {
                        row.push(
                            format!("  ({})", t.vpn_missing_dir),
                            Style::new().fg(theme.gray),
                        );
                    }
                    row.fit(cols, None);
                    lines.push(LayoutLine {
                        ln: row,
                        rows: vec![index],
                    });
                }
            }

            lines.push(LayoutLine {
                ln: Ln::new(),
                rows: Vec::new(),
            });
            let mut sources_label = Ln::new();
            sources_label.push(t.tui_remote_sources, theme.bold(theme.pink));
            sources_label.push("   ", Style::new());
            sources_label.push(t.tui_vpn_sources_hint, Style::new().fg(theme.gray));
            lines.push(LayoutLine {
                ln: sources_label,
                rows: Vec::new(),
            });
            if prefs.remote_sources.is_empty() {
                lines.push(LayoutLine {
                    ln: Ln::styled(
                        format!("  {}", t.tui_no_sources_hint),
                        Style::new().fg(theme.gray),
                    ),
                    rows: Vec::new(),
                });
            } else {
                for (slot, source) in prefs.remote_sources.iter().enumerate() {
                    let index = targets
                        .iter()
                        .position(|target| *target == RowTarget::VpnSource(slot))
                        .unwrap_or(usize::MAX);
                    let is_selected = index == selected;
                    let (status_color, status_text) = source_status(source, theme, t);
                    let mut row = Ln::new();
                    if is_selected {
                        row.push(g.mark, Style::new().fg(theme.rose));
                    } else {
                        row.push(" ", Style::new());
                    }
                    row.push(
                        if source.enabled { g.ok } else { g.unk },
                        Style::new().fg(if source.enabled {
                            theme.green
                        } else {
                            theme.gray
                        }),
                    );
                    row.push(" ", Style::new());
                    let name = format!("{:<14}", source.name);
                    if is_selected {
                        row.push(name, theme.bold(theme.pink));
                    } else {
                        row.push(name, Style::new().fg(theme.text));
                    }
                    row.push(format!("[{status_text}] "), Style::new().fg(status_color));
                    row.push(source.url.clone(), Style::new().fg(theme.gray));
                    row.fit(cols, None);
                    lines.push(LayoutLine {
                        ln: row,
                        rows: vec![index],
                    });
                }
            }
        }
    }
    lines
}

/// The (colour, word) pair for one source's live status — the same states
/// the GUI's status pill renders.
fn source_status(
    source: &configs::RemoteSource,
    theme: &TuiTheme,
    t: &Texts,
) -> (ratatui::style::Color, String) {
    match source.last_status.as_str() {
        "ok" => (theme.green, t.vpn_status_ok.into()),
        "error" if !source.error.trim().is_empty() => {
            (theme.red, source.error.trim().chars().take(24).collect())
        }
        "error" => (theme.red, t.vpn_status_error.into()),
        "empty" => (theme.yellow, t.vpn_status_empty.into()),
        "partial" => (theme.yellow, t.vpn_status_partial.into()),
        "disabled" => (theme.gray, t.vpn_status_disabled.into()),
        "unsupported" => (theme.gray, t.vpn_status_unsupported.into()),
        _ => (theme.gray, t.vpn_status_not_checked.into()),
    }
}

/// One value cell: the selection marker, the padded label and the value.
fn value_cell(
    state: &AppState,
    target: RowTarget,
    is_selected: bool,
    label_width: usize,
    cell_width: usize,
    t: &Texts,
) -> Ln {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let RowTarget::Value(id) = target else {
        return Ln::new();
    };
    let (value, color) = value_for(state, id, t);
    let mut cell = Ln::new();
    if is_selected {
        cell.push(g.mark, Style::new().fg(theme.rose));
    } else {
        cell.push(" ", Style::new());
    }
    cell.push(" ", Style::new());
    let label = format!("{:<width$}", row_label_lang(id, t), width = label_width);
    if is_selected {
        cell.push(label, theme.bold(theme.pink));
    } else {
        cell.push(label, Style::new());
    }
    cell.push(" ", Style::new());
    cell.push(value, Style::new().fg(color));
    cell.fit(cell_width, None);
    cell
}

/// The rendered value of one settings row, for the integration tests
/// (the sound switches and the customize action).
#[doc(hidden)]
pub fn row_value_for_tests(state: &AppState, id: SettingId) -> String {
    let t = texts(state.language());
    value_for(state, id, &t).0
}

fn value_for(state: &AppState, id: SettingId, t: &Texts) -> (String, ratatui::style::Color) {
    let settings = &state.settings;
    let theme = &state.theme;
    match id {
        SettingId::Theme => {
            let name = themes()
                .iter()
                .find(|theme| theme.slug == settings.theme)
                .map(|theme| theme.name)
                .unwrap_or("Violet Purple");
            (
                format!(
                    "< {} >  {}{}",
                    t.theme_name(name),
                    state.glyphs.bar_full,
                    state.glyphs.bar_full
                ),
                theme.pink,
            )
        }
        // v0.7.0: the same three stored modes the GUI offers — dark, light
        // and system (resolved against the desktop preference by the Core
        // appearance service when the GUI renders).
        SettingId::Appearance => (
            format!(
                "< {} >",
                match settings.appearance.as_str() {
                    "light" => t.opt_light,
                    "system" => t.opt_system,
                    _ => t.opt_dark,
                }
            ),
            theme.green,
        ),
        // v0.9.12: the terminal background choice for the RESOLVED appearance
        // — custom paints the theme's own surfaces, default keeps the
        // terminal's configured background (each appearance stores its own).
        SettingId::TerminalBackground => {
            let stored = if state.theme.appearance == sakura_netscope_core::theme::Appearance::Light
            {
                settings.tui_terminal_background_light.as_str()
            } else {
                settings.tui_terminal_background_dark.as_str()
            };
            let shown = if stored == "custom" {
                t.tui_opt_custom
            } else {
                t.tui_opt_default
            };
            (format!("< {shown} >"), theme.green)
        }
        // v0.9.13: a plain on/off — "on" means the ASCII fallback glyph set,
        // "off" (the default) means the Unicode reference set. The inverted
        // v0.9.12 display (unicode shown as "on") and the retired "auto"
        // detection value are gone.
        SettingId::AsciiMode => (
            if settings.tui_glyph_mode == "ascii" {
                t.tui_opt_on
            } else {
                t.tui_opt_off
            }
            .to_string(),
            theme.green,
        ),
        // v0.9.83: the master volume — the GUI Sound island's slider. The
        // value carries the catalogue's own percent formatting.
        SettingId::SoundVolume => (
            format!(
                "< {} > {}",
                t.num(settings.sound_volume_percent),
                t.sound_volume_unit
            ),
            theme.green,
        ),
        // v0.9.83: the task-finished completion switch — the same shared
        // field the GUI island toggles.
        SettingId::SoundCompletions => (
            if settings.sound_completion_enabled {
                t.tui_opt_on.to_string()
            } else {
                t.tui_opt_off.to_string()
            },
            if settings.sound_completion_enabled {
                theme.green
            } else {
                theme.gray
            },
        ),
        // v0.9.83: the notify-send bridge (toasts + the notify sound).
        SettingId::SoundNotify => (
            if settings.sound_notify_enabled {
                t.tui_opt_on.to_string()
            } else {
                t.tui_opt_off.to_string()
            },
            if settings.sound_notify_enabled {
                theme.green
            } else {
                theme.gray
            },
        ),
        // v0.9.83: the ACTION row — Enter opens the customize sub-page.
        SettingId::SoundCustomize => (format!("< {} >", t.tui_open_value), theme.cyan),
        SettingId::RefreshInterval => (t.seconds_short(settings.interval_secs), theme.green),
        SettingId::HistoryWindow => (
            format!("{} {}", t.num(settings.history_window), t.tui_cycles),
            theme.green,
        ),
        SettingId::ProbeTimeout => (t.ms_short(settings.probe_timeout_secs), theme.green),
        SettingId::DegradedRtt => (t.ms_short(settings.degraded_rtt_ms), theme.green),
        SettingId::ParallelProbes => (t.num(settings.max_parallel_probes), theme.green),
        SettingId::IpRefresh => (
            format!("{}{}", t.num(settings.ip_refresh_interval_secs), t.unit_s),
            theme.green,
        ),
        // v0.9.84: the ACTION rows — Enter opens the sub-page; the value
        // counts what waits inside (the manage rows carry the four groups'
        // item counts, the proxy row the saved prefixes).
        SettingId::ManageTargets => {
            let count: usize = crate::dashboard::PANEL_ORDER
                .iter()
                .map(|group| {
                    state
                        .target_catalog
                        .selected_prefix(*group)
                        .map(|prefix| prefix.items.len())
                        .unwrap_or(0)
                })
                .sum();
            (
                format!("< {} >  ~ {}", t.tui_open_value, t.num(count)),
                theme.cyan,
            )
        }
        SettingId::ProxyPrefixes => (
            format!(
                "< {} >  ~ {}",
                t.tui_open_value,
                t.num(settings.proxy_prefixes.len())
            ),
            theme.cyan,
        ),
        SettingId::ProxyForProbes => (
            if settings.use_proxy_for_tests {
                t.tui_opt_on.to_string()
            } else {
                t.tui_opt_off.to_string()
            },
            theme.green,
        ),
        SettingId::SpeedtestProxy => (
            match settings.speedtest_proxy_mode.as_str() {
                "everything" => format!("< {} >", t.opt_speed_proxy_everything),
                "failed" => format!("< {} >", t.opt_speed_proxy_failed),
                _ => format!("< {} >", t.opt_speed_proxy_off),
            },
            theme.green,
        ),
        // The VPN folder switch rides the Configs preferences, not Settings.
        SettingId::RemoveAfterConvert => (
            if state.settings_nav.prefs.remove_after_converting {
                t.tui_opt_trash.to_string()
            } else {
                t.tui_opt_keep.to_string()
            },
            theme.green,
        ),
    }
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    // Text editing mode captures every key.
    if let Some((code, _, current)) = state.settings_nav.edit.clone() {
        let mut current = current;
        match key {
            TuiKey::Esc => {
                state.settings_nav.edit = None;
                state.settings_nav.pending_source_name = None;
                return Outcome::Redraw;
            }
            TuiKey::Enter => {
                let value = current.clone();
                state.settings_nav.edit = None;
                apply_edit(state, code, &value);
                return Outcome::Redraw;
            }
            TuiKey::Backspace => {
                current.pop();
                let language = state.language();
                state.settings_nav.edit = Some((code, prompt_for(code, language), current));
                return Outcome::Redraw;
            }
            TuiKey::Char(character) => {
                current.push(*character);
                let language = state.language();
                state.settings_nav.edit = Some((code, prompt_for(code, language), current));
                return Outcome::Redraw;
            }
            _ => return Outcome::Ignore,
        }
    }

    let targets = row_targets(state);
    let selected = state
        .settings_nav
        .selected
        .min(targets.len().saturating_sub(1));
    let target = targets.get(selected).copied();
    let section = state
        .settings_nav
        .section
        .min(CATEGORY_ORDER.len().saturating_sub(1));
    let (active_category, _) = CATEGORY_ORDER[section];

    // v0.9.83: the SOUND CUSTOMIZE sub-page owns every key while it is
    // open (the GUI's Customize sound popup): Up/Down walk the events,
    // Left/Right change the focused field (Tab flips sound/volume), Enter
    // previews, `c` opens the custom-file editor, `d` resets every binding
    // and volume to the default, Esc returns to the Sound tab.
    if state.settings_nav.sound_customize.is_some() {
        return handle_sound_customize_key(state, key);
    }
    // v0.9.84: the MANAGE and PROXY-PREFIX sub-pages own every key while
    // open — see their own footers.
    if state.settings_nav.manage.is_some() {
        return handle_manage_key(state, key);
    }
    if state.settings_nav.proxy_prefixes.is_some() {
        return handle_proxy_prefixes_key(state, key);
    }

    // v0.9.11: Tab / Shift+Tab walk the section TABS — the centred category
    // buttons at the top of the page — resetting the row selection into the
    // new section.
    match key {
        TuiKey::Tab => {
            state.settings_nav.section = (state.settings_nav.section + 1) % CATEGORY_ORDER.len();
            state.settings_nav.selected = 0;
            state.settings_nav.top = 0;
            state.settings_nav.note.clear();
            return Outcome::Redraw;
        }
        TuiKey::BackTab => {
            state.settings_nav.section =
                (state.settings_nav.section + CATEGORY_ORDER.len() - 1) % CATEGORY_ORDER.len();
            state.settings_nav.selected = 0;
            state.settings_nav.top = 0;
            state.settings_nav.note.clear();
            return Outcome::Redraw;
        }
        _ => {}
    }

    // The VPN manager letters work from anywhere INSIDE the VPN section
    // (v0.9.11: the tabs scope them — no folder prompt while editing the
    // Appearance section).
    if active_category == "vpn" {
        match key {
            // v0.9.10: `a` adds a scan folder (it is no longer a back alias —
            // Esc owns back, and the footer says so).
            TuiKey::Char('a') | TuiKey::Char('A') => {
                state.settings_nav.note.clear();
                let language = state.language();
                state.settings_nav.edit = Some((
                    EDIT_VPN_FOLDER,
                    prompt_for(EDIT_VPN_FOLDER, language),
                    String::new(),
                ));
                return Outcome::Redraw;
            }
            TuiKey::Char('d') | TuiKey::Char('D') => {
                let home = std::env::var_os("HOME")
                    .map(std::path::PathBuf::from)
                    .unwrap_or_default();
                state.settings_nav.prefs.restore_default_directories(&home);
                save_prefs(state);
                state.settings_nav.note = texts(state.language()).tui_note_folders_restored.into();
                return Outcome::Redraw;
            }
            TuiKey::Char('s') | TuiKey::Char('S') => {
                state.settings_nav.note.clear();
                let language = state.language();
                state.settings_nav.edit = Some((
                    EDIT_VPN_SOURCE_NAME,
                    prompt_for(EDIT_VPN_SOURCE_NAME, language),
                    String::new(),
                ));
                return Outcome::Redraw;
            }
            TuiKey::Char('r') | TuiKey::Char('R') => {
                state.send(CoreMsg::RefreshVpnSources { only: None });
                return Outcome::Redraw;
            }
            TuiKey::Char('f') | TuiKey::Char('F') => {
                if let Some(RowTarget::VpnSource(slot)) = target {
                    if let Some(source) = state.settings_nav.prefs.remote_sources.get(slot) {
                        let id = source.id.clone();
                        state.send(CoreMsg::RefreshVpnSources { only: Some(id) });
                    }
                }
                return Outcome::Redraw;
            }
            TuiKey::Char('t') | TuiKey::Char('T') => {
                if let Some(RowTarget::VpnSource(slot)) = target {
                    if let Some(source) = state.settings_nav.prefs.remote_sources.get(slot) {
                        let id = source.id.clone();
                        let enabled = source.enabled;
                        state
                            .settings_nav
                            .prefs
                            .set_remote_source_enabled(&id, !enabled);
                        save_prefs(state);
                        return Outcome::Redraw;
                    }
                }
                return Outcome::Redraw;
            }
            TuiKey::Char('x') | TuiKey::Char('X') => {
                match target {
                    Some(RowTarget::VpnFolder(slot)) => {
                        if let Some(path) =
                            state.settings_nav.prefs.scan_directories.get(slot).cloned()
                        {
                            state.settings_nav.prefs.remove_scan_directory(&path);
                            save_prefs(state);
                            state.settings_nav.note =
                                texts(state.language()).tui_note_folder_removed.into();
                        }
                    }
                    Some(RowTarget::VpnSource(slot)) => {
                        if let Some(source) = state.settings_nav.prefs.remote_sources.get(slot) {
                            let id = source.id.clone();
                            state.settings_nav.prefs.remove_remote_source(&id);
                            save_prefs(state);
                            state.settings_nav.note =
                                texts(state.language()).tui_note_source_removed.into();
                        }
                    }
                    _ => {}
                }
                return Outcome::Redraw;
            }
            _ => {}
        }
    }

    let direction = match key {
        TuiKey::Left | TuiKey::Char('-') | TuiKey::Char('h') | TuiKey::Char('H') => -1i32,
        _ => 1,
    };
    match key {
        TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
            state.settings_nav.selected = selected.saturating_sub(1);
            Outcome::Redraw
        }
        TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
            if selected + 1 < targets.len() {
                state.settings_nav.selected = selected + 1;
            }
            Outcome::Redraw
        }
        TuiKey::Esc => {
            // Save through the shared settings service.
            state.save_settings();
            Outcome::Back
        }
        // v0.9.10: folder rows remove on Enter; source rows toggle on Enter.
        TuiKey::Enter => {
            match target {
                Some(RowTarget::VpnFolder(slot)) => {
                    if let Some(path) = state.settings_nav.prefs.scan_directories.get(slot).cloned()
                    {
                        state.settings_nav.prefs.remove_scan_directory(&path);
                        save_prefs(state);
                        state.settings_nav.note = "folder removed.".into();
                    }
                }
                Some(RowTarget::VpnSource(slot)) => {
                    if let Some(source) = state.settings_nav.prefs.remote_sources.get(slot) {
                        let id = source.id.clone();
                        let enabled = source.enabled;
                        state
                            .settings_nav
                            .prefs
                            .set_remote_source_enabled(&id, !enabled);
                        save_prefs(state);
                    }
                }
                // v0.9.83: the Customize sound ACTION row — Enter opens the
                // sub-page and refreshes the system sound-theme catalog off
                // the event loop (the first snapshot renders immediately).
                Some(RowTarget::Value(SettingId::SoundCustomize)) => {
                    state.settings_nav.note.clear();
                    state.settings_nav.sound_customize = Some(SoundCustomizeState::default());
                    state.send(CoreMsg::RunSoundCatalogRefresh);
                }
                // v0.9.84: the Manage targets ACTION row — Enter opens the
                // sub-page (the GUI Monitoring tab's manage islands).
                Some(RowTarget::Value(SettingId::ManageTargets)) => {
                    state.settings_nav.note.clear();
                    state.settings_nav.manage = Some(ManageState {
                        group: 0,
                        selected: 0,
                    });
                }
                // v0.9.84: the NetScope proxy ACTION row — Enter opens the
                // prefix sub-page (the GUI VPN tab's proxy island chips).
                Some(RowTarget::Value(SettingId::ProxyPrefixes)) => {
                    state.settings_nav.note.clear();
                    state.settings_nav.proxy_prefixes = Some(ProxyPrefixState::default());
                }
                Some(RowTarget::Value(id)) => {
                    adjust(state, id, direction, true);
                }
                None => {}
            }
            Outcome::Redraw
        }
        TuiKey::Left
        | TuiKey::Right
        | TuiKey::Char('+')
        | TuiKey::Char('=')
        | TuiKey::Char('-')
        | TuiKey::Char('_')
        | TuiKey::Char('h')
        | TuiKey::Char('l') => {
            if let Some(RowTarget::Value(id)) = target {
                adjust(state, id, direction, false);
            }
            Outcome::Redraw
        }
        _ => Outcome::Ignore,
    }
}

fn prompt_for(code: usize, language: Language) -> String {
    let t = texts(language);
    match code {
        EDIT_VPN_FOLDER => t.tui_prompt_folder.into(),
        EDIT_MANAGE_ITEM_NAME => t.tui_prompt_item_name.into(),
        EDIT_MANAGE_ITEM_HOST => t.tui_prompt_item_host.into(),
        EDIT_MANAGE_PREFIX_NAME => t.tui_prompt_prefix_name.into(),
        EDIT_PX_NAME => t.tui_prompt_px_name.into(),
        EDIT_PX_HOST => t.tui_prompt_px_host.into(),
        EDIT_PX_PORT => t.tui_prompt_px_port.into(),
        EDIT_PX_TYPE => t.tui_prompt_px_type.into(),
        EDIT_VPN_SOURCE_NAME => t.tui_prompt_source_name.into(),
        EDIT_VPN_SOURCE_URL => t.tui_prompt_source_url.into(),
        EDIT_SOUND_CUSTOM_PATH => t.tui_prompt_sound_file.into(),
        _ => t.tui_prompt_edit.into(),
    }
}

fn apply_edit(state: &mut AppState, code: usize, value: &str) {
    let value = value.trim();
    let t = texts(state.language());
    state.settings_nav.note.clear();
    match code {
        EDIT_VPN_FOLDER => {
            if value.is_empty() {
                return;
            }
            let path = std::path::PathBuf::from(value);
            if state.settings_nav.prefs.add_scan_directory(&path) {
                save_prefs(state);
                state.settings_nav.note = t.tui_note_folder_added.into();
            } else if !path.is_dir() {
                state.settings_nav.note = t.tui_note_folder_missing.into();
            } else {
                state.settings_nav.note = t.tui_note_folder_duplicate.into();
            }
        }
        EDIT_VPN_SOURCE_NAME => {
            // First half of the two-step add: stash the name, ask for the URL.
            state.settings_nav.pending_source_name = Some(value.to_string());
            let language = state.language();
            state.settings_nav.edit = Some((
                EDIT_VPN_SOURCE_URL,
                prompt_for(EDIT_VPN_SOURCE_URL, language),
                String::new(),
            ));
            return;
        }
        EDIT_VPN_SOURCE_URL => {
            let name = state
                .settings_nav
                .pending_source_name
                .take()
                .unwrap_or_default();
            if state.settings_nav.prefs.add_remote_source(&name, value) {
                save_prefs(state);
                state.settings_nav.note = t.tui_note_source_added.into();
            } else {
                state.settings_nav.note = t.tui_note_invalid_url.into();
            }
        }
        // v0.9.83: the custom-file binding for one customize event (the
        // `c` prompt) — an absolute path to an existing audio file, the
        // same rule `custom_file_binding` plays by. An empty value clears
        // the binding back to the theme chain. (The guard is the ONE code
        // itself, not a range — v0.9.84's manage/proxy chains live above
        // it and must keep their own arms.)
        EDIT_SOUND_CUSTOM_PATH => {
            let index = code - EDIT_SOUND_CUSTOM_PATH;
            let Some(event) = CUSTOMIZE_EVENTS.get(index).copied() else {
                return;
            };
            if value.is_empty() {
                state.settings.sound_event_sounds.remove(event.event_key());
            } else {
                let path = std::path::PathBuf::from(value);
                if path.is_absolute() && path.is_file() {
                    state
                        .settings
                        .sound_event_sounds
                        .insert(event.event_key().into(), value.to_string());
                } else {
                    state.settings_nav.note = t.tui_note_folder_missing.into();
                }
            }
        }
        // v0.9.84: the MANAGE chain — item name first (seeded when
        // editing), then the host prompt; the prefix rides the in-memory
        // draft.
        EDIT_MANAGE_ITEM_NAME => {
            let Some(mut draft) = state.settings_nav.manage_draft.take() else {
                return;
            };
            if value.is_empty() {
                state.settings_nav.note = t.tui_note_name_required.into();
                state.settings_nav.manage_draft = Some(draft);
                let language = state.language();
                state.settings_nav.edit = Some((
                    EDIT_MANAGE_ITEM_NAME,
                    prompt_for(EDIT_MANAGE_ITEM_NAME, language),
                    String::new(),
                ));
                return;
            }
            draft.name = value.to_string();
            state.settings_nav.manage_draft = Some(draft);
            let language = state.language();
            state.settings_nav.edit = Some((
                EDIT_MANAGE_ITEM_HOST,
                prompt_for(EDIT_MANAGE_ITEM_HOST, language),
                String::new(),
            ));
            return;
        }
        EDIT_MANAGE_ITEM_HOST => {
            let Some(draft) = state.settings_nav.manage_draft.take() else {
                return;
            };
            // An empty host keeps the edited row's stored one (Enter through
            // the prompt); an add needs a real host either way.
            let draft_host = if draft.item.is_some() {
                state
                    .target_catalog
                    .prefixes(draft.group)
                    .iter()
                    .find(|prefix| prefix.id == draft.prefix)
                    .and_then(|prefix| {
                        prefix
                            .items
                            .iter()
                            .find(|item| Some(item.id.as_str()) == draft.item.as_deref())
                            .map(|item| item.host.clone())
                    })
                    .unwrap_or_default()
            } else {
                String::new()
            };
            let host = if value.is_empty() {
                draft_host
            } else {
                value.to_string()
            };
            if host.is_empty() {
                state.settings_nav.note = t.tui_note_invalid_host.into();
                return;
            }
            let editing = draft.item.is_some();
            let event = match draft.item.clone() {
                Some(item) => CatalogEvent::UpdateItem {
                    group: draft.group,
                    prefix: draft.prefix,
                    item,
                    name: draft.name.clone(),
                    host,
                },
                None => CatalogEvent::AddItem {
                    group: draft.group,
                    prefix: draft.prefix,
                    name: draft.name.clone(),
                    host,
                },
            };
            state.apply_catalog_event(event);
            state.settings_nav.note = if editing {
                t.tui_note_item_updated
            } else {
                t.tui_note_item_added
            }
            .into();
        }
        EDIT_MANAGE_PREFIX_NAME => {
            let Some(draft) = state.settings_nav.manage_draft.take() else {
                return;
            };
            if value.is_empty() {
                state.settings_nav.note = t.tui_note_name_required.into();
                return;
            }
            // A draft WITHOUT a prefix id adds; with one it renames.
            // Duplicate-name guard first — the shared catalog helpers
            // reject silently, so the note explains (an empty draft.prefix
            // never equals a real id, so adding checks every row while a
            // rename skips its own).
            let taken = state
                .target_catalog
                .prefixes(draft.group)
                .iter()
                .any(|prefix| prefix.id != draft.prefix && prefix.name.eq_ignore_ascii_case(value));
            if taken {
                state.settings_nav.note = t.tui_note_prefix_exists.into();
                state.settings_nav.manage_draft = Some(draft);
                let language = state.language();
                state.settings_nav.edit = Some((
                    EDIT_MANAGE_PREFIX_NAME,
                    prompt_for(EDIT_MANAGE_PREFIX_NAME, language),
                    value.to_string(),
                ));
                return;
            }
            let event = match draft.prefix.clone() {
                prefix if prefix.is_empty() => CatalogEvent::AddPrefix {
                    group: draft.group,
                    name: value.to_string(),
                },
                prefix => CatalogEvent::RenamePrefix {
                    group: draft.group,
                    prefix,
                    name: value.to_string(),
                },
            };
            state.apply_catalog_event(event);
            state.settings_nav.note = if draft.prefix.is_empty() {
                t.tui_note_prefix_added
            } else {
                t.tui_note_prefix_renamed
            }
            .into();
        }
        // v0.9.84: the PROXY-PREFIX chain — name → host → port → type, the
        // draft seeded from the edited row (an edit keeps its id, icon and
        // default flag).
        EDIT_PX_NAME => {
            let Some(mut draft) = state.settings_nav.px_draft.take() else {
                return;
            };
            if value.is_empty() {
                state.settings_nav.note = t.tui_note_name_required.into();
                state.settings_nav.px_draft = Some(draft);
                let language = state.language();
                state.settings_nav.edit = Some((
                    EDIT_PX_NAME,
                    prompt_for(EDIT_PX_NAME, language),
                    String::new(),
                ));
                return;
            }
            let taken = state.settings.proxy_prefixes.iter().any(|prefix| {
                Some(prefix.id.as_str()) != draft.editing.as_deref()
                    && prefix.name.eq_ignore_ascii_case(value)
            });
            if taken {
                state.settings_nav.note = t.tui_note_prefix_exists.into();
                return;
            }
            draft.name = value.to_string();
            state.settings_nav.px_draft = Some(draft);
            let language = state.language();
            state.settings_nav.edit = Some((
                EDIT_PX_HOST,
                prompt_for(EDIT_PX_HOST, language),
                state
                    .settings_nav
                    .px_draft
                    .as_ref()
                    .map(|draft| draft.host.clone())
                    .unwrap_or_default(),
            ));
            return;
        }
        EDIT_PX_HOST => {
            let Some(mut draft) = state.settings_nav.px_draft.take() else {
                return;
            };
            if !is_valid_host(value) {
                state.settings_nav.note = t.tui_note_invalid_host.into();
                state.settings_nav.px_draft = Some(draft);
                let language = state.language();
                state.settings_nav.edit = Some((
                    EDIT_PX_HOST,
                    prompt_for(EDIT_PX_HOST, language),
                    value.to_string(),
                ));
                return;
            }
            draft.host = value.to_string();
            state.settings_nav.px_draft = Some(draft);
            let seeded = state
                .settings_nav
                .px_draft
                .as_ref()
                .map(|draft| draft.port.clone())
                .unwrap_or_default();
            let language = state.language();
            state.settings_nav.edit =
                Some((EDIT_PX_PORT, prompt_for(EDIT_PX_PORT, language), seeded));
            return;
        }
        EDIT_PX_PORT => {
            let Some(mut draft) = state.settings_nav.px_draft.take() else {
                return;
            };
            if !value.is_empty() && !value.chars().all(|c| c.is_ascii_digit()) {
                state.settings_nav.note = t.tui_note_invalid_port.into();
                state.settings_nav.px_draft = Some(draft);
                let language = state.language();
                state.settings_nav.edit = Some((
                    EDIT_PX_PORT,
                    prompt_for(EDIT_PX_PORT, language),
                    value.to_string(),
                ));
                return;
            }
            draft.port = value.to_string();
            state.settings_nav.px_draft = Some(draft);
            let seeded = state
                .settings_nav
                .px_draft
                .as_ref()
                .map(|draft| draft.proxy_type.clone())
                .unwrap_or_default();
            let language = state.language();
            state.settings_nav.edit =
                Some((EDIT_PX_TYPE, prompt_for(EDIT_PX_TYPE, language), seeded));
            return;
        }
        EDIT_PX_TYPE => {
            let Some(mut draft) = state.settings_nav.px_draft.take() else {
                return;
            };
            if !value.is_empty() {
                let lowered = value.to_ascii_lowercase();
                if !["http", "https", "socks5", "socks4"].contains(&lowered.as_str()) {
                    state.settings_nav.note = t.tui_note_invalid_type.into();
                    state.settings_nav.px_draft = Some(draft);
                    let language = state.language();
                    state.settings_nav.edit = Some((
                        EDIT_PX_TYPE,
                        prompt_for(EDIT_PX_TYPE, language),
                        value.to_string(),
                    ));
                    return;
                }
                draft.proxy_type = lowered;
            }
            apply_px_draft(state, draft);
        }
        _ => {}
    }
    state.settings.validate();
    state.save_settings();
}

/// v0.9.84: commit the proxy-prefix draft — upsert (add or update) the row,
/// mirroring the GUI's `proxy_prefix_upsert` rules: the id and default flag
/// survive an edit, a first-ever prefix is BORN default, and the default's
/// endpoint lands in `proxy_url` through the shared mirror.
fn apply_px_draft(state: &mut AppState, draft: PxDraft) {
    let t = texts(state.language());
    let prefix = sakura_netscope_core::model::ProxyPrefix {
        id: draft.editing.clone().unwrap_or_else(|| {
            format!(
                "px{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|stamp| stamp.as_millis())
                    .unwrap_or_default()
            )
        }),
        name: draft.name.trim().to_string(),
        icon: if draft.icon.is_empty() {
            "✿".into()
        } else {
            draft.icon
        },
        host: draft.host.trim().to_string(),
        port: draft.port.trim().to_string(),
        proxy_type: if draft.proxy_type.is_empty() {
            "http".to_string()
        } else {
            draft.proxy_type
        },
        is_default: state
            .settings
            .proxy_prefixes
            .iter()
            .find(|candidate| Some(candidate.id.as_str()) == draft.editing.as_deref())
            .map(|candidate| candidate.is_default)
            .unwrap_or(false),
    };
    match state
        .settings
        .proxy_prefixes
        .iter()
        .position(|candidate| candidate.id == prefix.id)
    {
        Some(index) => state.settings.proxy_prefixes[index] = prefix,
        None => state.settings.proxy_prefixes.push(prefix),
    }
    // A first-ever prefix is BORN default.
    if !state
        .settings
        .proxy_prefixes
        .iter()
        .any(|candidate| candidate.is_default)
    {
        if let Some(first) = state.settings.proxy_prefixes.first_mut() {
            first.is_default = true;
        }
    }
    state.settings.apply_default_proxy_prefix();
    state.settings.validate();
    state.save_settings();
    state.settings_nav.note = t.tui_note_px_saved.into();
}

fn is_valid_host(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | ':' | '-' | '[' | ']'))
}

fn adjust(state: &mut AppState, id: SettingId, direction: i32, _enter: bool) {
    state.settings_nav.note.clear();
    let t = texts(state.language());
    let settings = &mut state.settings;
    match id {
        SettingId::Theme => {
            let list: Vec<&str> = themes().iter().map(|t| t.slug).collect();
            let current = list
                .iter()
                .position(|slug| *slug == settings.theme)
                .unwrap_or(0);
            let next = (current as i32 + direction).rem_euclid(list.len() as i32) as usize;
            settings.theme = list[next].to_string();
            state.refresh_theme();
        }
        SettingId::Appearance => {
            // v0.7.0: cycle the same three stored modes as the GUI —
            // dark → light → system → dark.
            settings.appearance = match settings.appearance.as_str() {
                "dark" => "light".into(),
                "light" => "system".into(),
                _ => "dark".into(),
            };
            state.refresh_theme();
        }
        // v0.9.12: flip the terminal background choice for the RESOLVED
        // appearance between custom and default; the theme re-resolves
        // immediately, so the whole frame repaints with (or without) the
        // painted surfaces.
        SettingId::TerminalBackground => {
            let light = state.theme.appearance == sakura_netscope_core::theme::Appearance::Light;
            if light {
                settings.tui_terminal_background_light =
                    if settings.tui_terminal_background_light == "custom" {
                        "default".into()
                    } else {
                        "custom".into()
                    };
            } else {
                settings.tui_terminal_background_dark =
                    if settings.tui_terminal_background_dark == "custom" {
                        "default".into()
                    } else {
                        "custom".into()
                    };
            }
            state.refresh_theme();
        }
        // v0.9.13: the plain on/off — on is the ASCII fallback set, off is
        // the Unicode reference set (the shipped default). No "auto".
        SettingId::AsciiMode => {
            settings.tui_glyph_mode = if settings.tui_glyph_mode == "ascii" {
                "unicode".into()
            } else {
                "ascii".into()
            };
            state.glyphs = crate::glyphs::Glyphs::resolve(&settings.tui_glyph_mode);
        }
        // v0.9.83: the master volume slider — the same 5-step, 0..100 walk
        // the GUI's slider makes (0 is a hard mute).
        SettingId::SoundVolume => {
            settings.sound_volume_percent =
                ((settings.sound_volume_percent as i32 + 5 * direction).clamp(0, 100)) as u64;
        }
        // v0.9.83: the completion switch — the shared field the GUI island
        // toggles.
        SettingId::SoundCompletions => {
            settings.sound_completion_enabled = !settings.sound_completion_enabled;
        }
        // v0.9.83: the notify-send bridge switch.
        SettingId::SoundNotify => {
            settings.sound_notify_enabled = !settings.sound_notify_enabled;
        }
        // v0.9.83: the action row has no adjustable value — Enter owns the
        // sub-page (Left/Right do nothing).
        SettingId::SoundCustomize => {}
        SettingId::RefreshInterval => {
            settings.interval_secs =
                (settings.interval_secs as i32 + direction).clamp(2, 60) as u64;
        }
        SettingId::HistoryWindow => {
            settings.history_window =
                ((settings.history_window as i32 + 5 * direction).clamp(5, 100)) as usize;
        }
        SettingId::ProbeTimeout => {
            settings.probe_timeout_secs =
                (settings.probe_timeout_secs as i32 + direction).clamp(1, 10) as u64;
        }
        SettingId::DegradedRtt => {
            settings.degraded_rtt_ms =
                (settings.degraded_rtt_ms as i32 + 25 * direction).clamp(25, 1000) as u64;
        }
        SettingId::ParallelProbes => {
            settings.max_parallel_probes =
                (settings.max_parallel_probes as i32 + direction).clamp(1, 12) as usize;
        }
        SettingId::IpRefresh => {
            settings.ip_refresh_interval_secs =
                (settings.ip_refresh_interval_secs as i32 + 5 * direction).clamp(10, 600) as u64;
        }
        // v0.9.84: the action rows have no adjustable value — Enter owns
        // the sub-page (Left/Right do nothing).
        SettingId::ManageTargets | SettingId::ProxyPrefixes => {}
        SettingId::ProxyForProbes => {
            if !settings.use_proxy_for_tests {
                if settings.proxy_url.trim().is_empty() {
                    state.settings_nav.note = t.tui_note_proxy_required.into();
                } else {
                    settings.use_proxy_for_tests = true;
                }
            } else {
                settings.use_proxy_for_tests = false;
            }
        }
        SettingId::SpeedtestProxy => {
            let order = ["everything", "failed", "off"];
            let current = order
                .iter()
                .position(|o| *o == settings.speedtest_proxy_mode.as_str())
                .unwrap_or(2);
            let next = (current as i32 + direction).rem_euclid(order.len() as i32) as usize;
            settings.speedtest_proxy_mode = order[next].into();
        }
        SettingId::RemoveAfterConvert => {
            // The VPN switch rides the Configs preferences, not Settings.
            let next = !state.settings_nav.prefs.remove_after_converting;
            state.settings_nav.prefs.remove_after_converting = next;
            save_prefs(state);
        }
        // v0.9.93: the SCANNING flags and the SSH key-backup row are gone
        // from Settings (the report's own cut) — the scan flags are the
        // dashboard's toggles and the key-backup switch lives in the SSH
        // page's Advanced menu now.
    }
    state.settings.validate();
    state.schedule.rescan_needed = true;
    state.save_settings();
}

// ── v0.9.83: the Sound customize sub-page ──────────────────────────────────

/// The binding one customize row shows: the custom file's name when a
/// custom path is bound, the theme chain's effective name otherwise.
fn binding_display(event: SoundEvent, state: &AppState) -> String {
    if let Some(path) = sound::custom_file_binding(event, &state.settings) {
        return path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string());
    }
    sound::effective_binding_name(event, &state.settings)
}

/// The Sound customize sub-page (the GUI's Customize sound popup, the
/// terminal way): one row per notification/completion event — the event
/// name, the chosen theme sound and the event's own volume. Up/Down walk
/// the rows, Left/Right change the focused field, Tab flips sound/volume,
/// Enter previews, `c` binds a custom file, `d` resets everything, Esc
/// returns to the Sound tab.
fn render_sound_customize(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t: &Texts = texts(state.language());
    let customize = state
        .settings_nav
        .sound_customize
        .unwrap_or(SoundCustomizeState::default());
    let selected = customize
        .selected
        .min(CUSTOMIZE_EVENTS.len().saturating_sub(1));
    let field = customize.field.min(1);

    let mut content: Vec<Ln> = Vec::new();
    content.push(Ln::styled(
        t.sound_customize_button.to_uppercase(),
        theme.bold(theme.pink),
    ));
    content.push(Ln::new());
    for (index, event) in CUSTOMIZE_EVENTS.iter().enumerate() {
        let is_selected = index == selected;
        let volume = state
            .settings
            .sound_event_volumes
            .get(event.event_key())
            .copied()
            .unwrap_or(100);
        let mut row = Ln::new();
        if is_selected {
            row.push(g.mark, Style::new().fg(theme.rose));
        } else {
            row.push(" ", Style::new());
        }
        row.push(" ", Style::new());
        let name = format!("{:<22}", event.localized_name(t));
        if is_selected {
            row.push(name, theme.bold(theme.pink));
        } else {
            row.push(name, Style::new());
        }
        // The sound field.
        let sound_label = format!("{}: ", t.sound_customize_pick);
        let sound_value = format!("{}", binding_display(*event, state));
        if is_selected && field == 0 {
            row.push(sound_label, theme.bold(theme.cyan));
            row.push(format!("< {sound_value} >"), theme.bold(theme.pink));
        } else {
            row.push(sound_label, Style::new().fg(theme.cyan));
            row.push(sound_value, Style::new().fg(theme.gray));
        }
        row.push("   ", Style::new());
        // The volume field.
        let volume_label = format!("{}: ", t.sound_volume_label);
        let volume_value = format!("{}{}", t.num(volume), t.sound_volume_unit);
        if is_selected && field == 1 {
            row.push(volume_label, theme.bold(theme.cyan));
            row.push(format!("< {volume_value} >"), theme.bold(theme.pink));
        } else {
            row.push(volume_label, Style::new().fg(theme.cyan));
            row.push(volume_value, Style::new().fg(theme.gray));
        }
        row.fit(cols.max(40).saturating_sub(4), None);
        content.push(row);
    }

    content.push(Ln::new());
    // v0.9.84: the bottom-line editor and the in-screen note ride the
    // sub-page too — the v0.9.83 customize `c` prompt was typed BLIND
    // (the main tab renderer never ran while the sub-page owned the
    // screen). Every sub-page now paints its own editor row.
    if let Some((_, prompt, current)) = &state.settings_nav.edit {
        let mut edit_line = Ln::new();
        edit_line.push(prompt, Style::new());
        edit_line.push(" ", Style::new());
        edit_line.push(current, Style::new().fg(theme.cyan));
        edit_line.push("_", Style::new());
        content.push(Ln::new());
        content.push(edit_line);
    }
    if !state.settings_nav.note.is_empty() {
        content.push(Ln::styled(
            state.settings_nav.note.clone(),
            Style::new().fg(theme.red),
        ));
    }

    let title = format!("{}  ·  {}", t.nav_settings, t.sound_customize_button);
    draw_screen_with_islands(
        &title,
        t.tui_foot_sound_customize,
        &content,
        &[],
        true,
        cols,
        rows,
        theme,
        g,
        true,
        t,
        Screen::Settings,
    )
}

/// The sub-page's key map — see [`render_sound_customize`].
fn handle_sound_customize_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    let customize = state
        .settings_nav
        .sound_customize
        .unwrap_or(SoundCustomizeState::default());
    let selected = customize
        .selected
        .min(CUSTOMIZE_EVENTS.len().saturating_sub(1));
    let Some(event) = CUSTOMIZE_EVENTS.get(selected).copied() else {
        state.settings_nav.sound_customize = None;
        return Outcome::Redraw;
    };
    match key {
        TuiKey::Esc => {
            state.settings_nav.sound_customize = None;
            state.settings_nav.note.clear();
            Outcome::Redraw
        }
        TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
            let next = customize.selected.saturating_sub(1);
            state.settings_nav.sound_customize = Some(SoundCustomizeState {
                selected: next,
                field: customize.field,
            });
            Outcome::Redraw
        }
        TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
            if selected + 1 < CUSTOMIZE_EVENTS.len() {
                state.settings_nav.sound_customize = Some(SoundCustomizeState {
                    selected: selected + 1,
                    field: customize.field,
                });
            }
            Outcome::Redraw
        }
        TuiKey::Tab | TuiKey::BackTab => {
            state.settings_nav.sound_customize = Some(SoundCustomizeState {
                selected: customize.selected,
                field: 1 - customize.field.min(1),
            });
            Outcome::Redraw
        }
        // The focused field's value: the theme sound cycles through the
        // catalog (default → the theme's entries), the volume walks the
        // same 5-step 0..100 range the per-event slider uses.
        TuiKey::Left
        | TuiKey::Char('h')
        | TuiKey::Char('H')
        | TuiKey::Char('-')
        | TuiKey::Char('_')
        | TuiKey::Right
        | TuiKey::Char('l')
        | TuiKey::Char('L')
        | TuiKey::Char('+')
        | TuiKey::Char('=') => {
            let direction = match key {
                TuiKey::Left
                | TuiKey::Char('h')
                | TuiKey::Char('H')
                | TuiKey::Char('-')
                | TuiKey::Char('_') => -1,
                _ => 1,
            };
            if customize.field == 0 {
                adjust_sound_binding(state, event, direction);
            } else {
                adjust_sound_volume(state, event, direction);
            }
            Outcome::Redraw
        }
        // Preview — the same explicit sample the GUI's Preview button
        // plays (switches ignored, volume honoured).
        TuiKey::Enter => {
            sound::force_play(event, &state.settings);
            Outcome::Redraw
        }
        // Custom — the terminal's file picker: type the absolute path of
        // an audio file into the bottom-line editor.
        TuiKey::Char('c') | TuiKey::Char('C') => {
            state.settings_nav.note.clear();
            let language = state.language();
            state.settings_nav.edit = Some((
                EDIT_SOUND_CUSTOM_PATH + selected,
                prompt_for(EDIT_SOUND_CUSTOM_PATH + selected, language),
                state
                    .settings
                    .sound_event_sounds
                    .get(event.event_key())
                    .cloned()
                    .filter(|value| std::path::Path::new(value).is_absolute())
                    .unwrap_or_default(),
            ));
            Outcome::Redraw
        }
        // Default — every binding and every per-event volume returns to
        // the theme chain (the GUI's Default button).
        TuiKey::Char('d') | TuiKey::Char('D') => {
            state.settings.sound_event_sounds.clear();
            state.settings.sound_event_volumes.clear();
            state.settings.validate();
            state.save_settings();
            Outcome::Redraw
        }
        _ => Outcome::Ignore,
    }
}

/// Cycle one event's theme sound through the catalog: `default` (the
/// theme chain's own resolution) first, then every catalog entry.
fn adjust_sound_binding(state: &mut AppState, event: SoundEvent, direction: i32) {
    let catalog = sound::catalog_snapshot();
    let mut options: Vec<String> = vec![String::new()];
    options.extend(catalog.iter().map(|entry| entry.name.clone()));
    let stored = state
        .settings
        .sound_event_sounds
        .get(event.event_key())
        .cloned();
    let current = match &stored {
        Some(stored) => options
            .iter()
            .position(|option| option == stored)
            .unwrap_or(0),
        None => 0,
    };
    let next = ((current as i32 + direction).rem_euclid(options.len() as i32)) as usize;
    if next == 0 {
        state.settings.sound_event_sounds.remove(event.event_key());
    } else {
        state
            .settings
            .sound_event_sounds
            .insert(event.event_key().into(), options[next].clone());
    }
    state.settings.validate();
    state.save_settings();
}

/// Walk one event's own volume in 5-step 0..100 (missing = 100; 100 stays
/// out of the map so the file keeps only real overrides — the GUI's rule).
fn adjust_sound_volume(state: &mut AppState, event: SoundEvent, direction: i32) {
    let current = state
        .settings
        .sound_event_volumes
        .get(event.event_key())
        .copied()
        .unwrap_or(100);
    let next = ((current as i32 + 5 * direction).clamp(0, 100)) as u64;
    if next == 100 {
        state.settings.sound_event_volumes.remove(event.event_key());
    } else {
        state
            .settings
            .sound_event_volumes
            .insert(event.event_key().into(), next);
    }
    state.settings.validate();
    state.save_settings();
}

// ── v0.9.84: the Manage targets sub-page ────────────────────────────────────

/// The live metrics one manage row sorts by — the TUI twin of the GUI's
/// `ManageItemMetrics`, computed from the same snapshot fields (mean rtt,
/// latest rtt, responding ratio, fastest successful check). `None` fields
/// mean "not measured (yet)" and such rows sink to the end whatever the
/// direction.
#[derive(Clone, Copy, Debug, Default)]
struct ManageMetrics {
    mean_rtt: Option<u64>,
    latest_rtt: Option<u64>,
    reach_permille: Option<u64>,
    response_ms: Option<u64>,
}

/// One item's live record, keyed by the provider id the catalog mints
/// (`{prefix id}-{item id}`).
fn item_metrics(snapshot: &ScanSnapshot, provider_id: &str) -> ManageMetrics {
    let mean_rtt = snapshot.rtt_stats(provider_id).map(|(mean, _, _, _)| mean);
    let reach_permille = snapshot.history.get(provider_id).and_then(|samples| {
        if samples.is_empty() {
            return None;
        }
        let responding = samples
            .iter()
            .filter(|status| matches!(status, ProbeStatus::Up | ProbeStatus::Degraded))
            .count();
        Some(responding as u64 * 1000 / samples.len() as u64)
    });
    let (latest_rtt, response_ms) = match snapshot.results.get(provider_id) {
        Some(result) => (
            result.latency_ms,
            result
                .checks
                .iter()
                .filter(|check| check.success)
                .filter_map(|check| check.latency_ms)
                .min(),
        ),
        None => (None, None),
    };
    ManageMetrics {
        mean_rtt,
        latest_rtt,
        reach_permille,
        response_ms,
    }
}

/// Stable in-place sort of one prefix's items by the selected mode — the
/// TUI twin of the GUI's `sort_manage_items` (unmeasured rows sink to the
/// end in both directions; "default" keeps the manual order).
fn sort_manage_rows(items: &mut [TargetItem], sort: &str, snapshot: &ScanSnapshot, prefix: &str) {
    let metric_of = |item: &TargetItem| -> ManageMetrics {
        item_metrics(snapshot, &format!("{prefix}-{}", item.id))
    };
    let mut order_by = |extract: fn(ManageMetrics) -> Option<u64>, worst: bool| {
        items.sort_by(|a, b| {
            let (left, right) = (extract(metric_of(a)), extract(metric_of(b)));
            match (left, right) {
                (Some(x), Some(y)) => {
                    if worst {
                        y.cmp(&x)
                    } else {
                        x.cmp(&y)
                    }
                }
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            }
        });
    };
    match sort {
        "fastest" => order_by(|m| m.mean_rtt, false),
        "slowest" => order_by(|m| m.mean_rtt, true),
        "best-ping" => order_by(|m| m.latest_rtt, false),
        "worst-ping" => order_by(|m| m.latest_rtt, true),
        // Best reachability = HIGHEST ratio first; worst = lowest first.
        "best-reachability" => order_by(|m| m.reach_permille, true),
        "worst-reachability" => order_by(|m| m.reach_permille, false),
        "best-response" => order_by(|m| m.response_ms, false),
        "worst-response" => order_by(|m| m.response_ms, true),
        _ => {}
    }
}

/// The sort ring the `s` key walks — the GUI dropdown's own option list.
const MANAGE_SORTS: [&str; 9] = [
    "default",
    "fastest",
    "slowest",
    "best-ping",
    "worst-ping",
    "best-reachability",
    "worst-reachability",
    "best-response",
    "worst-response",
];

fn manage_sort_label(sort: &str, t: &Texts) -> String {
    match sort {
        "fastest" => t.sort_fastest.into(),
        "slowest" => t.sort_slowest.into(),
        "best-ping" => t.sort_best_ping.into(),
        "worst-ping" => t.sort_worst_ping.into(),
        "best-reachability" => t.sort_best_reachability.into(),
        "worst-reachability" => t.sort_worst_reachability.into(),
        "best-response" => t.sort_best_response.into(),
        "worst-response" => t.sort_worst_response.into(),
        _ => t.sort_default.into(),
    }
}

/// The Manage targets sub-page (the GUI Monitoring tab's four manage
/// islands, the terminal way): a group tab row (Tab walks the four groups),
/// the selected prefix's name beside the `[/]` ring hint, the item rows in
/// the selected sort order, and the sort row at the bottom. `a` adds an
/// item (name → host prompt chain), `p` adds a prefix, Enter edits the
/// selected item, `x` deletes it, `X` deletes the whole prefix (never the
/// last one), `r` renames, `s` cycles the sort, Esc returns to Monitoring.
fn render_manage(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t: &Texts = texts(state.language());
    let manage = state.settings_nav.manage.unwrap_or(ManageState {
        group: 0,
        selected: 0,
    });
    let group_index = manage.group.min(crate::dashboard::PANEL_ORDER.len() - 1);
    let group = crate::dashboard::PANEL_ORDER[group_index];
    let selected_prefix = state.target_catalog.selected_prefix(group).cloned();

    let mut content: Vec<Ln> = Vec::new();

    // The group tab row — the GUI's four manage islands as tabs.
    let mut tab_row = Ln::new();
    let captions = [
        t.international_network,
        t.local_network,
        t.international_sites,
        t.local_sites,
    ];
    for (index, label) in captions.iter().enumerate() {
        if index > 0 {
            tab_row.push("   ", Style::new());
        }
        if index == group_index {
            tab_row.push(g.mark, Style::new().fg(theme.rose));
            tab_row.push(format!(" [ {label} ]"), theme.bold(theme.pink));
        } else {
            tab_row.push(format!("   {label}  "), Style::new().fg(theme.cyan));
        }
    }
    tab_row.fit(cols.max(40).saturating_sub(4), None);
    content.push(tab_row);

    // The prefix line — the selected prefix's name with the ring hint.
    let mut prefix_row = Ln::new();
    prefix_row.push("  ", Style::new());
    prefix_row.push(t.prefix_label, Style::new().fg(theme.cyan));
    prefix_row.push(": ", Style::new().fg(theme.cyan));
    match &selected_prefix {
        Some(prefix) => {
            prefix_row.push(&prefix.name, theme.bold(theme.pink));
            prefix_row.push(
                format!(
                    "   ~ {} {}",
                    t.num(prefix.items.len()),
                    t.manage_items.to_lowercase()
                ),
                Style::new().fg(theme.gray),
            );
        }
        None => {
            prefix_row.push(t.no_prefixes, Style::new().fg(theme.gray));
        }
    }
    content.push(prefix_row);
    content.push(Ln::new());

    // The item rows in the selected sort order.
    if let Some(prefix) = &selected_prefix {
        if prefix.items.is_empty() {
            content.push(Ln::styled(
                format!("  {}", t.no_items),
                Style::new().fg(theme.gray),
            ));
        } else {
            let sort = state.settings_nav.manage_sorts[group_index].clone();
            let mut sorted_items = prefix.items.clone();
            sort_manage_rows(&mut sorted_items, &sort, &state.snapshot, &prefix.id);
            for (slot, item) in sorted_items.iter().enumerate() {
                let is_selected = slot == manage.selected;
                let mut row = Ln::new();
                if is_selected {
                    row.push(g.mark, Style::new().fg(theme.rose));
                } else {
                    row.push(" ", Style::new());
                }
                row.push(" ", Style::new());
                let name = format!("{:<20}", item.name);
                if is_selected {
                    row.push(name, theme.bold(theme.pink));
                } else {
                    row.push(name, Style::new());
                }
                row.push(" ", Style::new());
                row.push(&item.host, Style::new().fg(theme.gray));
                row.fit(cols.max(40).saturating_sub(4), None);
                content.push(row);
            }
        }
    }

    // The sort row closes the body (the GUI island's own bottom row).
    content.push(Ln::new());
    let sort = state.settings_nav.manage_sorts[group_index].clone();
    let mut sort_row = Ln::new();
    sort_row.push("  ", Style::new());
    sort_row.push(t.sort_label, Style::new().fg(theme.cyan));
    sort_row.push(": ", Style::new().fg(theme.cyan));
    sort_row.push(
        format!("< {} >", manage_sort_label(&sort, t)),
        theme.bold(theme.pink),
    );
    content.push(sort_row);

    // v0.9.84: the bottom-line editor and the in-screen note ride the
    // sub-page too — the v0.9.83 customize `c` prompt was typed BLIND
    // (the main tab renderer never ran while the sub-page owned the
    // screen). Every sub-page now paints its own editor row.
    if let Some((_, prompt, current)) = &state.settings_nav.edit {
        let mut edit_line = Ln::new();
        edit_line.push(prompt, Style::new());
        edit_line.push(" ", Style::new());
        edit_line.push(current, Style::new().fg(theme.cyan));
        edit_line.push("_", Style::new());
        content.push(Ln::new());
        content.push(edit_line);
    }
    if !state.settings_nav.note.is_empty() {
        content.push(Ln::styled(
            state.settings_nav.note.clone(),
            Style::new().fg(theme.red),
        ));
    }

    let title = format!("{}  ·  {}", t.nav_settings, t.manage_items);
    draw_screen_with_islands(
        &title,
        t.tui_foot_manage,
        &content,
        &[],
        true,
        cols,
        rows,
        theme,
        g,
        true,
        t,
        Screen::Settings,
    )
}

/// The Manage sub-page's key map — see [`render_manage`].
fn handle_manage_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    let manage = state.settings_nav.manage.unwrap_or(ManageState {
        group: 0,
        selected: 0,
    });
    let group_index = manage.group.min(crate::dashboard::PANEL_ORDER.len() - 1);
    let group = crate::dashboard::PANEL_ORDER[group_index];
    let prefixes = state.target_catalog.prefixes(group).to_vec();
    let selected_prefix = state.target_catalog.selected_prefix(group).cloned();
    let item_count = selected_prefix
        .as_ref()
        .map(|prefix| prefix.items.len())
        .unwrap_or(0);
    let t = texts(state.language());
    match key {
        TuiKey::Esc => {
            state.settings_nav.manage = None;
            state.settings_nav.note.clear();
            Outcome::Redraw
        }
        // Tab / Shift+Tab walk the four group tabs.
        TuiKey::Tab => {
            let next = (group_index + 1) % crate::dashboard::PANEL_ORDER.len();
            state.settings_nav.manage = Some(ManageState {
                group: next,
                selected: 0,
            });
            Outcome::Redraw
        }
        TuiKey::BackTab => {
            let previous = (group_index + crate::dashboard::PANEL_ORDER.len() - 1)
                % crate::dashboard::PANEL_ORDER.len();
            state.settings_nav.manage = Some(ManageState {
                group: previous,
                selected: 0,
            });
            Outcome::Redraw
        }
        TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
            let selected = manage.selected.saturating_sub(1);
            state.settings_nav.manage = Some(ManageState {
                group: group_index,
                selected,
            });
            Outcome::Redraw
        }
        TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
            let selected = (manage.selected + 1).min(item_count.saturating_sub(1));
            state.settings_nav.manage = Some(ManageState {
                group: group_index,
                selected,
            });
            Outcome::Redraw
        }
        // The prefix ring — same keys as the dashboard islands.
        TuiKey::Char('[') | TuiKey::Char(']') => {
            let direction = if matches!(key, TuiKey::Char('[')) {
                -1isize
            } else {
                1isize
            };
            if prefixes.len() > 1 {
                let current = state.target_catalog.selected_id(group).unwrap_or_default();
                let index = prefixes
                    .iter()
                    .position(|prefix| prefix.id == current)
                    .unwrap_or(0) as isize;
                let next = (index + direction).rem_euclid(prefixes.len() as isize) as usize;
                let prefix = prefixes[next].id.clone();
                state.apply_catalog_event(CatalogEvent::SelectPrefix { group, prefix });
                let selected = 0;
                state.settings_nav.manage = Some(ManageState {
                    group: group_index,
                    selected,
                });
            }
            Outcome::Redraw
        }
        // Add item — the name → host prompt chain (a missing prefix opens
        // the prefix chain instead, exactly like the GUI).
        TuiKey::Char('a') | TuiKey::Char('A') => {
            state.settings_nav.note.clear();
            let prefix = match selected_prefix.clone() {
                Some(prefix) => prefix,
                None => {
                    state.settings_nav.manage_draft = Some(ManageDraft {
                        group,
                        prefix: String::new(),
                        item: None,
                        name: String::new(),
                    });
                    let language = state.language();
                    state.settings_nav.edit = Some((
                        EDIT_MANAGE_PREFIX_NAME,
                        prompt_for(EDIT_MANAGE_PREFIX_NAME, language),
                        String::new(),
                    ));
                    return Outcome::Redraw;
                }
            };
            state.settings_nav.manage_draft = Some(ManageDraft {
                group,
                prefix: prefix.id.clone(),
                item: None,
                name: String::new(),
            });
            let language = state.language();
            state.settings_nav.edit = Some((
                EDIT_MANAGE_ITEM_NAME,
                prompt_for(EDIT_MANAGE_ITEM_NAME, language),
                String::new(),
            ));
            Outcome::Redraw
        }
        // Add prefix (or rename with `r`).
        TuiKey::Char('p') | TuiKey::Char('P') => {
            state.settings_nav.note.clear();
            state.settings_nav.manage_draft = Some(ManageDraft {
                group,
                prefix: String::new(),
                item: None,
                name: String::new(),
            });
            let language = state.language();
            state.settings_nav.edit = Some((
                EDIT_MANAGE_PREFIX_NAME,
                prompt_for(EDIT_MANAGE_PREFIX_NAME, language),
                String::new(),
            ));
            Outcome::Redraw
        }
        TuiKey::Char('r') | TuiKey::Char('R') => {
            let Some(prefix) = selected_prefix.clone() else {
                return Outcome::Redraw;
            };
            state.settings_nav.note.clear();
            state.settings_nav.manage_draft = Some(ManageDraft {
                group,
                prefix: prefix.id.clone(),
                item: None,
                name: String::new(),
            });
            let language = state.language();
            state.settings_nav.edit = Some((
                EDIT_MANAGE_PREFIX_NAME,
                prompt_for(EDIT_MANAGE_PREFIX_NAME, language),
                prefix.name.clone(),
            ));
            Outcome::Redraw
        }
        // Delete the selected prefix — never the last living one.
        TuiKey::Char('X') => {
            let Some(prefix) = selected_prefix.clone() else {
                return Outcome::Redraw;
            };
            if prefixes.len() <= 1 {
                state.settings_nav.note = t.tui_note_last_prefix.into();
                return Outcome::Redraw;
            }
            state.apply_catalog_event(CatalogEvent::RemovePrefix {
                group,
                prefix: prefix.id.clone(),
            });
            state.settings_nav.note = t.tui_note_prefix_removed.into();
            let selected = 0;
            state.settings_nav.manage = Some(ManageState {
                group: group_index,
                selected,
            });
            Outcome::Redraw
        }
        // Edit the selected item (Enter or `e`) — the seeded name → host
        // chain.
        TuiKey::Enter | TuiKey::Char('e') | TuiKey::Char('E') => {
            let Some(prefix) = selected_prefix.clone() else {
                return Outcome::Redraw;
            };
            let Some(item) = prefix.items.get(manage.selected.min(item_count)) else {
                return Outcome::Redraw;
            };
            state.settings_nav.note.clear();
            state.settings_nav.manage_draft = Some(ManageDraft {
                group,
                prefix: prefix.id.clone(),
                item: Some(item.id.clone()),
                name: item.name.clone(),
            });
            let language = state.language();
            state.settings_nav.edit = Some((
                EDIT_MANAGE_ITEM_NAME,
                prompt_for(EDIT_MANAGE_ITEM_NAME, language),
                item.name.clone(),
            ));
            Outcome::Redraw
        }
        // Delete the selected item.
        TuiKey::Char('x') => {
            let Some(prefix) = selected_prefix.clone() else {
                return Outcome::Redraw;
            };
            let Some(item) = prefix.items.get(manage.selected.min(item_count)) else {
                return Outcome::Redraw;
            };
            state.apply_catalog_event(CatalogEvent::RemoveItem {
                group,
                prefix: prefix.id.clone(),
                item: item.id.clone(),
            });
            state.settings_nav.note = t.tui_note_item_removed.into();
            let count = item_count.saturating_sub(1);
            let selected = manage.selected.min(count.saturating_sub(1));
            state.settings_nav.manage = Some(ManageState {
                group: group_index,
                selected,
            });
            Outcome::Redraw
        }
        // Cycle the group's sort.
        TuiKey::Char('s') | TuiKey::Char('S') => {
            let current = state.settings_nav.manage_sorts[group_index].clone();
            let index = MANAGE_SORTS
                .iter()
                .position(|sort| *sort == current)
                .unwrap_or(1);
            let next = MANAGE_SORTS[(index + 1) % MANAGE_SORTS.len()];
            state.settings_nav.manage_sorts[group_index] = next.to_string();
            Outcome::Redraw
        }
        _ => Outcome::Ignore,
    }
}

// ── v0.9.84: the NetScope proxy-prefix sub-page ─────────────────────────────

/// The proxy-prefix sub-page (the GUI VPN tab's proxy island, the terminal
/// way): one row per saved prefix chip — the icon, the name, the endpoint
/// and the DEFAULT highlight (the GUI's chip paint). `a` starts the
/// name → host → port → type chain, Enter edits the selected chip (same
/// chain seeded), `m` makes it the default, `x` deletes it, Esc returns to
/// the VPN tab.
fn render_proxy_prefixes(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t: &Texts = texts(state.language());
    let page = state.settings_nav.proxy_prefixes.unwrap_or_default();
    let selected = page
        .selected
        .min(state.settings.proxy_prefixes.len().saturating_sub(1));

    let mut content: Vec<Ln> = Vec::new();
    content.push(Ln::styled(
        t.proxy_island.to_uppercase(),
        theme.bold(theme.pink),
    ));
    content.push(Ln::new());
    if state.settings.proxy_prefixes.is_empty() {
        content.push(Ln::styled(
            format!("  {}", t.proxy_no_prefixes),
            Style::new().fg(theme.gray),
        ));
    }
    for (slot, prefix) in state.settings.proxy_prefixes.iter().enumerate() {
        let is_selected = slot == selected;
        let mut row = Ln::new();
        if is_selected {
            row.push(g.mark, Style::new().fg(theme.rose));
        } else {
            row.push(" ", Style::new());
        }
        row.push(" ", Style::new());
        row.push(&prefix.icon, Style::new().fg(theme.pink));
        row.push(" ", Style::new());
        let name = format!("{:<16}", prefix.name);
        if is_selected {
            row.push(name, theme.bold(theme.pink));
        } else {
            row.push(name, Style::new());
        }
        row.push(" ", Style::new());
        row.push(&prefix.endpoint(), Style::new().fg(theme.gray));
        if prefix.is_default {
            row.push(
                format!("   {} {}", g.dot, t.proxy_make_default.to_uppercase()),
                Style::new().fg(theme.green),
            );
        }
        row.fit(cols.max(40).saturating_sub(4), None);
        content.push(row);
    }
    content.push(Ln::new());
    // v0.9.84: the bottom-line editor and the in-screen note ride the
    // sub-page too — the v0.9.83 customize `c` prompt was typed BLIND
    // (the main tab renderer never ran while the sub-page owned the
    // screen). Every sub-page now paints its own editor row.
    if let Some((_, prompt, current)) = &state.settings_nav.edit {
        let mut edit_line = Ln::new();
        edit_line.push(prompt, Style::new());
        edit_line.push(" ", Style::new());
        edit_line.push(current, Style::new().fg(theme.cyan));
        edit_line.push("_", Style::new());
        content.push(Ln::new());
        content.push(edit_line);
    }
    if !state.settings_nav.note.is_empty() {
        content.push(Ln::styled(
            state.settings_nav.note.clone(),
            Style::new().fg(theme.red),
        ));
    }

    let title = format!("{}  ·  {}", t.nav_settings, t.proxy_island);
    draw_screen_with_islands(
        &title,
        t.tui_foot_proxy_prefixes,
        &content,
        &[],
        true,
        cols,
        rows,
        theme,
        g,
        true,
        t,
        Screen::Settings,
    )
}

/// The proxy-prefix sub-page's key map — see [`render_proxy_prefixes`].
fn handle_proxy_prefixes_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    let page = state.settings_nav.proxy_prefixes.unwrap_or_default();
    let selected = page
        .selected
        .min(state.settings.proxy_prefixes.len().saturating_sub(1));
    let t = texts(state.language());
    match key {
        TuiKey::Esc => {
            state.settings_nav.proxy_prefixes = None;
            state.settings_nav.note.clear();
            Outcome::Redraw
        }
        TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
            let next = selected.saturating_sub(1);
            state.settings_nav.proxy_prefixes = Some(ProxyPrefixState { selected: next });
            Outcome::Redraw
        }
        TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
            if selected + 1 < state.settings.proxy_prefixes.len() {
                state.settings_nav.proxy_prefixes = Some(ProxyPrefixState {
                    selected: selected + 1,
                });
            }
            Outcome::Redraw
        }
        // Add prefix — the name → host → port → type chain (a fresh draft).
        TuiKey::Char('a') | TuiKey::Char('A') => {
            state.settings_nav.note.clear();
            state.settings_nav.px_draft = Some(PxDraft {
                editing: None,
                name: String::new(),
                icon: "✿".into(),
                host: String::new(),
                port: String::new(),
                proxy_type: "http".into(),
            });
            let language = state.language();
            state.settings_nav.edit = Some((
                EDIT_PX_NAME,
                prompt_for(EDIT_PX_NAME, language),
                String::new(),
            ));
            Outcome::Redraw
        }
        // Edit the selected chip — the chain seeded from the saved row.
        TuiKey::Enter | TuiKey::Char('e') | TuiKey::Char('E') => {
            let Some(prefix) = state.settings.proxy_prefixes.get(selected) else {
                return Outcome::Redraw;
            };
            state.settings_nav.note.clear();
            state.settings_nav.px_draft = Some(PxDraft {
                editing: Some(prefix.id.clone()),
                name: prefix.name.clone(),
                icon: prefix.icon.clone(),
                host: prefix.host.clone(),
                port: prefix.port.clone(),
                proxy_type: prefix.proxy_type.clone(),
            });
            let language = state.language();
            state.settings_nav.edit = Some((
                EDIT_PX_NAME,
                prompt_for(EDIT_PX_NAME, language),
                prefix.name.clone(),
            ));
            Outcome::Redraw
        }
        // Make default — the exclusive flag flips, the endpoint mirrors
        // into proxy_url, everything downstream follows.
        TuiKey::Char('m') | TuiKey::Char('M') => {
            let Some(target) = state.settings.proxy_prefixes.get(selected) else {
                return Outcome::Redraw;
            };
            let id = target.id.clone();
            let already = state
                .settings
                .proxy_prefixes
                .iter()
                .find(|prefix| prefix.is_default)
                .map(|prefix| prefix.id.as_str())
                .unwrap_or_default();
            if already != id {
                for prefix in &mut state.settings.proxy_prefixes {
                    prefix.is_default = prefix.id == id;
                }
                state.settings.apply_default_proxy_prefix();
                state.settings.validate();
                state.save_settings();
                state.settings_nav.note = t.tui_note_px_default.into();
            }
            Outcome::Redraw
        }
        // Delete — a deleted default promotes the first survivor; the LAST
        // deletion empties the proxy with it (the GUI's own rules).
        TuiKey::Char('x') | TuiKey::Char('X') => {
            let Some(target) = state.settings.proxy_prefixes.get(selected) else {
                return Outcome::Redraw;
            };
            let id = target.id.clone();
            state
                .settings
                .proxy_prefixes
                .retain(|prefix| prefix.id != id);
            if state
                .settings
                .proxy_prefixes
                .iter()
                .all(|prefix| !prefix.is_default)
            {
                if let Some(first) = state.settings.proxy_prefixes.first_mut() {
                    first.is_default = true;
                }
            }
            if state.settings.proxy_prefixes.is_empty() {
                state.settings.proxy_url = String::new();
            }
            state.settings.apply_default_proxy_prefix();
            state.settings.validate();
            state.save_settings();
            state.settings_nav.note = t.tui_note_px_removed.into();
            let count = state.settings.proxy_prefixes.len();
            let next = selected.min(count.saturating_sub(1));
            state.settings_nav.proxy_prefixes = Some(ProxyPrefixState { selected: next });
            Outcome::Redraw
        }
        _ => Outcome::Ignore,
    }
}
