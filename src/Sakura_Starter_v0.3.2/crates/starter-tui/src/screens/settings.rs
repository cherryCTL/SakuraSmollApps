//! The Settings screen — the terminal presentation of the shared settings
//! schema (Blueprint 4.1.0 §22.9), grouped by category with Left/Right/Enter
//! editing, plus the shared Core save path. The schema and validation are
//! owned by the Core settings service; this screen only presents and
//! collects.
//!
//! The Starter's page carries the shared PERSONALIZATION family alone —
//! the Appearance tab, the same rows the GUI Settings page's first tab
//! owns: the theme/appearance/material/control-style rows, the animation
//! ladder with its waterfall family, and the font & language dials, plus
//! the terminal's own presentation rows (the terminal background and the
//! glyph mode). The tab machinery stays exactly as the reference built it:
//! a product built on the Starter adds its own categories to
//! `CATEGORY_ORDER` and its rows to `ROWS` with the category key, and the
//! centred tab row, the Tab/Shift+Tab walk and the per-section layout all
//! keep working unchanged.
//!
//! v0.9.11: the menu is SECTIONED — a centred tab row (one button per
//! category, walked with Tab/Shift+Tab) and one category's rows at a time.
//! v0.9.12: the value rows render ONE PER LINE — with the tabbed sections
//! each list is short, so the old two-column pairing was retired — and the
//! frame fills the WHOLE terminal height like the other full pages
//! (`pin_bottom`: the island stretches down to the shortcut footer).
//! v0.9.13: the labels and captions localize through the shared catalogue
//! (the same fields the GUI Settings page uses), with the English consts
//! below as the stable identity and the fallback.

use super::{Outcome, Screen, draw_screen_with_islands};
use crate::app::AppState;
use crate::glyphs::Glyphs;
use crate::line::Ln;
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_starter_core::i18n::{Language, Texts, texts};
use sakura_starter_core::services::sound::{self, SoundEvent, ALL_EVENTS};
use sakura_starter_core::theme::catalog::themes;

/// The stable identity of one adjustable value row — indices shift with the
/// layout, ids never do (v0.9.10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingId {
    Theme,
    Appearance,
    /// The MATERIAL STYLE — the physical character of the surfaces
    /// (Default / Aero / Aqua). Picking one writes the material ALONE (the
    /// family rule); the waterfall and window-control families keep
    /// whatever the user set.
    MaterialStyle,
    /// The window-control FAMILY — "normal" (the historical sakura ✿),
    /// "classic" (the Windows-style caption buttons) or "traffic" (the
    /// macOS traffic lights). The buttons' geometry never changes with the
    /// family; the material repaints whichever family is active.
    WindowControlStyle,
    /// v0.9.12: the terminal background choice for the resolved appearance —
    /// "custom" paints the theme's own surfaces, "default" keeps the
    /// terminal's configured background. Stored per appearance.
    TerminalBackground,
    /// v0.9.13: the glyph set — "on" is the ASCII fallback set, "off" (the
    /// default) the Unicode reference set. A plain on/off, no "auto".
    AsciiMode,
    /// The animation ladder — full / half / minimum / off. Every rung is a
    /// PRESET WRITER that also syncs the two per-surface waterfall toggles
    /// so the ladder and the toggles never tell two different stories.
    AnimationLevel,
    /// The waterfall ANIMATION FAMILY — which family BOTH waterfall
    /// surfaces fly (flower / bubble / blink / rain / snow). ONE choice
    /// speaks for both surfaces: they are one waterfall system.
    WaterfallAnimation,
    /// "Reduce motion" — the UI micro-animations switch.
    ReducedMotion,
    /// The SIDEBAR island's waterfall toggle — one of the two per-surface
    /// switches, gated by the animation ladder's OFF rung.
    SidebarWaterfall,
    /// The CONTENT panel's waterfall toggle — the per-surface switch for
    /// the content page's own midground.
    ContentWaterfall,
    /// The UI language — the stored preference is the GUI's own bilingual
    /// interface choice; the TUI itself stays English (English-only).
    Language,
    /// The UI DENSITY — compact / normal / comfortable.
    UiDensity,
    /// The base font size in px (11..20) — a NUMERIC dial: Left/Right step
    /// it, Enter opens the bottom-line editor seeded with the value.
    FontSize,
    /// The line height (1.20..1.80) — a numeric dial like the font size.
    LineHeight,
    /// The UI scale (0.80..1.40) — a numeric dial like the font size.
    UiScale,
    // ── v0.2.0: the Sound island's rows (the GUI Appearance tab's own
    // fourth island, presented here as the same category's rows) ──
    /// The master volume percent (0..100, five-step dial; Enter types an
    /// exact value).
    SoundVolume,
    /// The click family's switch.
    SoundClicks,
    /// The completion family's switch.
    SoundCompletions,
    /// The notify-send bridge's switch.
    SoundNotify,
    /// One row per sound EVENT — the per-event volume dial (←/→ steps);
    /// Enter opens the bottom-line editor to type the «کاستوم» file path
    /// (an empty line clears the binding back to the theme chain).
    SoundEventNotify,
    SoundEventUpdateAvailable,
    SoundEventUpdateInstalled,
    SoundEventClick,
    SoundEventToggleOn,
    SoundEventToggleOff,
}

/// The ordered value rows: (id, label, category). v0.9.12: the rows render
/// ONE PER LINE, so the labels may use the full single-column width. The
/// Starter's rows are the shared personalization family — the GUI Settings
/// page's own Appearance tab — grouped like the GUI's three islands
/// (Theme & surfaces → Animations → Font & language) with the terminal's
/// own presentation rows riding the first group. A product adds its rows
/// beside these with their own category key.
const ROWS: &[(SettingId, &str, &str)] = &[
    // ── Theme & surfaces ──
    (SettingId::Theme, "Theme", "appearance"),
    (SettingId::Appearance, "Appearance", "appearance"),
    (SettingId::MaterialStyle, "Material style", "appearance"),
    (SettingId::WindowControlStyle, "Control style", "appearance"),
    (SettingId::TerminalBackground, "Terminal background", "appearance"),
    (SettingId::AsciiMode, "ASCII mode", "appearance"),
    // ── Animations ──
    (SettingId::AnimationLevel, "Animation level", "appearance"),
    (SettingId::WaterfallAnimation, "Background animation", "appearance"),
    (SettingId::ReducedMotion, "Reduce motion", "appearance"),
    (SettingId::SidebarWaterfall, "Sidebar backdrop", "appearance"),
    (SettingId::ContentWaterfall, "Content backdrop", "appearance"),
    // ── Font & language ──
    (SettingId::Language, "Language", "appearance"),
    (SettingId::UiDensity, "UI density", "appearance"),
    (SettingId::FontSize, "Font size", "appearance"),
    (SettingId::LineHeight, "Line height", "appearance"),
    (SettingId::UiScale, "UI scale", "appearance"),
    // ── Sound (the GUI Appearance tab's own fourth island) ──
    (SettingId::SoundVolume, "Sound volume", "appearance"),
    (SettingId::SoundClicks, "Click sounds", "appearance"),
    (SettingId::SoundCompletions, "Completion sounds", "appearance"),
    (SettingId::SoundNotify, "Notification sounds", "appearance"),
    (SettingId::SoundEventNotify, "Notification sound", "appearance"),
    (
        SettingId::SoundEventUpdateAvailable,
        "Update-found sound",
        "appearance",
    ),
    (
        SettingId::SoundEventUpdateInstalled,
        "Update-installed sound",
        "appearance",
    ),
    (SettingId::SoundEventClick, "Click sound", "appearance"),
    (SettingId::SoundEventToggleOn, "Toggle-on sound", "appearance"),
    (SettingId::SoundEventToggleOff, "Toggle-off sound", "appearance"),
];

/// The category headers, in render order. The Starter ships ONE tab — the
/// shared Appearance (Personalization) family; a product's own categories
/// append here and the tab row, the Tab/Shift+Tab walk and `row_targets`
/// follow.
const CATEGORY_ORDER: &[(&str, &str)] = &[("appearance", "PERSONALIZATION")];

/// v0.9.13: the localized label of one row — the shared catalogue owns the
/// wording (the same fields the GUI Settings page uses), with the English
/// const above as the stable identity and the fallback.
fn row_label_lang(id: SettingId, t: &Texts) -> &'static str {
    match id {
        SettingId::Theme => t.theme_label,
        SettingId::Appearance => t.mode_label,
        SettingId::MaterialStyle => t.material_style_label,
        SettingId::WindowControlStyle => t.control_style_label,
        SettingId::TerminalBackground => t.tui_terminal_background,
        SettingId::AsciiMode => t.tui_ascii_mode,
        SettingId::AnimationLevel => t.animation_level_label,
        SettingId::WaterfallAnimation => t.waterfall_animation_label,
        SettingId::ReducedMotion => t.reduced_motion,
        SettingId::SidebarWaterfall => t.sidebar_waterfall_label,
        SettingId::ContentWaterfall => t.content_waterfall_label,
        SettingId::Language => t.language_label,
        SettingId::UiDensity => t.density_label,
        SettingId::FontSize => t.font_size_label,
        SettingId::LineHeight => t.line_height_label,
        SettingId::UiScale => t.ui_scale_label,
        SettingId::SoundVolume => t.sound_volume_label,
        SettingId::SoundClicks => t.sound_click_label,
        SettingId::SoundCompletions => t.sound_completion_label,
        SettingId::SoundNotify => t.sound_notify_label,
        SettingId::SoundEventNotify => t.sound_event_notify,
        SettingId::SoundEventUpdateAvailable => t.sound_event_update_available,
        SettingId::SoundEventUpdateInstalled => t.sound_event_update_installed,
        SettingId::SoundEventClick => t.sound_event_click,
        SettingId::SoundEventToggleOn => t.sound_event_toggle_on,
        SettingId::SoundEventToggleOff => t.sound_event_toggle_off,
    }
}

/// v0.9.13: the localized section TAB captions, in CATEGORY_ORDER. The
/// Starter's single tab wears the GUI's own Personalization caption; a
/// product's own categories add their caption arms here.
fn section_caption(index: usize, t: &Texts) -> &'static str {
    match CATEGORY_ORDER.get(index).map(|(key, _)| *key) {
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
const EDIT_FONT_SIZE: usize = 9004;
const EDIT_LINE_HEIGHT: usize = 9005;
const EDIT_UI_SCALE: usize = 9006;
/// v0.2.0: the Sound island's own editor codes — the master volume dial
/// and one per-event «کاستوم» path (the base plus the event's index in the
/// shared ALL_EVENTS registry).
const EDIT_SOUND_VOLUME: usize = 9007;
const EDIT_SOUND_EVENT_BASE: usize = 9010;

/// The sound EVENT one of the per-event rows carries, if any.
fn sound_event_of(id: SettingId) -> Option<SoundEvent> {
    match id {
        SettingId::SoundEventClick => Some(SoundEvent::Click),
        SettingId::SoundEventToggleOn => Some(SoundEvent::ToggleOn),
        SettingId::SoundEventToggleOff => Some(SoundEvent::ToggleOff),
        SettingId::SoundEventNotify => Some(SoundEvent::Notify),
        SettingId::SoundEventUpdateAvailable => Some(SoundEvent::UpdateAvailable),
        SettingId::SoundEventUpdateInstalled => Some(SoundEvent::UpdateInstalled),
        _ => None,
    }
}

/// The stable editor code of one event's «کاستوم» path row.
fn event_edit_code(event: SoundEvent) -> usize {
    EDIT_SOUND_EVENT_BASE
        + ALL_EVENTS
            .iter()
            .position(|candidate| *candidate == event)
            .expect("the event rides the shared registry")
}

/// Settings list state.
#[derive(Clone, Debug)]
pub struct SettingsState {
    pub selected: usize,
    /// The top VISIBLE LINE of the layout (not a flat row).
    pub top: usize,
    /// v0.9.11: the active section TAB — the index into CATEGORY_ORDER.
    /// Tab/Shift+Tab walk the categories; the page shows
    /// ONE category's rows at a time under the centred button row.
    pub section: usize,
    /// A text edit in progress: (stable target code, prompt, current value).
    pub edit: Option<(usize, String, String)>,
    /// v0.9.8: an in-screen validation note (an unparsable number) rendered
    /// INSIDE the Island — the footer's rows belong to the shortcuts, so
    /// errors surface where the edit happened instead of overwriting the
    /// footer.
    pub note: String,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            selected: 0,
            top: 0,
            section: 0,
            edit: None,
            note: String::new(),
        }
    }
}

/// The selectable rows in VISUAL order: the ACTIVE SECTION's value rows.
/// v0.9.11: the tabs mean only one category's rows exist at a time.
pub fn row_targets(state: &AppState) -> Vec<SettingId> {
    let section = state
        .settings_nav
        .section
        .min(CATEGORY_ORDER.len().saturating_sub(1));
    let (active, _) = CATEGORY_ORDER[section];
    ROWS.iter()
        .filter(|(_, _, category)| *category == active)
        .map(|(id, _, _)| *id)
        .collect()
}

/// v0.9.92: the Find page's `Setting` target — the GUI's own activation
/// behaviour («opens the Settings view on one category and scrolls to
/// the exact control row»): jump to the category tab, select the row the
/// shared index's anchor names, and let the page's own window math
/// scroll it into view. An anchor the page does not carry lands on the
/// category's lead row.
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
}

/// The shared search index's setting anchors → the TUI's own rows — the
/// same anchors the Core's index emits for the appearance family. An
/// anchor without a TUI row returns `None` and the caller falls back to
/// the category's lead row.
fn setting_anchor_row(anchor: &str) -> Option<SettingId> {
    use SettingId::*;
    Some(match anchor {
        // Theme & surfaces
        "theme" => Theme,
        "mode" => Appearance,
        "material-style" => MaterialStyle,
        "window-control-style" => WindowControlStyle,
        // Animations
        "animation-level" => AnimationLevel,
        "waterfall-animation" => WaterfallAnimation,
        "reduced-motion" => ReducedMotion,
        "sidebar-waterfall" => SidebarWaterfall,
        "content-waterfall" => ContentWaterfall,
        // Font & language
        "language" => Language,
        "density" => UiDensity,
        "font-size" => FontSize,
        "line-height" => LineHeight,
        // Sound (the customize anchor lands on the volume row — the
        // per-event rows ARE the TUI's customize page).
        "sound-volume" | "sound-customize" => SoundVolume,
        "sound-clicks" => SoundClicks,
        "sound-completions" => SoundCompletions,
        "sound-notify" => SoundNotify,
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
/// sections, whose lists are short).
fn layout_lines(
    state: &AppState,
    targets: &[SettingId],
    selected: usize,
    cols: usize,
) -> Vec<LayoutLine> {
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
        .filter(|(_, id)| row_category(**id) == category)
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
    }
    lines
}

/// One value cell: the selection marker, the padded label and the value.
fn value_cell(
    state: &AppState,
    id: SettingId,
    is_selected: bool,
    label_width: usize,
    cell_width: usize,
    t: &Texts,
) -> Ln {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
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

/// The rendered value of one settings row, for the integration tests.
#[doc(hidden)]
pub fn row_value_for_tests(state: &AppState, id: SettingId) -> String {
    let t = texts(state.language());
    value_for(state, id, &t).0
}

/// The MATERIAL STYLE ring — the same three options the GUI's select
/// carries, in the model's own allowlist order.
fn material_options(t: &Texts) -> [(&'static str, &'static str); 3] {
    [
        ("default", t.opt_material_default),
        ("aero", t.opt_material_aero),
        ("aqua", t.opt_material_aqua),
    ]
}

/// The window-control FAMILY ring — normal (the sakura ✿) / classic (the
/// Windows-style caption family) / traffic (the macOS traffic lights).
fn control_style_options(t: &Texts) -> [(&'static str, &'static str); 3] {
    [
        ("normal", t.opt_control_normal),
        ("classic", t.opt_control_classic),
        ("traffic", t.opt_control_traffic),
    ]
}

/// The animation ladder ring — full / half / minimum / off.
fn animation_options(t: &Texts) -> [(&'static str, &'static str); 4] {
    [
        ("full", t.opt_anim_full),
        ("half", t.opt_anim_half),
        ("minimum", t.opt_anim_minimum),
        ("off", t.opt_anim_off),
    ]
}

/// The waterfall ANIMATION FAMILY ring — which family BOTH waterfall
/// surfaces fly.
fn waterfall_options(t: &Texts) -> [(&'static str, &'static str); 5] {
    [
        ("flower", t.opt_waterfall_flower),
        ("bubble", t.opt_waterfall_bubble),
        ("blink", t.opt_waterfall_blink),
        ("rain", t.opt_waterfall_rain),
        ("snow", t.opt_waterfall_snow),
    ]
}

/// The UI DENSITY ring — compact / normal / comfortable.
fn density_options(t: &Texts) -> [(&'static str, &'static str); 3] {
    [
        ("compact", t.opt_compact),
        ("normal", t.opt_normal),
        ("comfortable", t.opt_comfortable),
    ]
}

/// The caption one picker row shows for the stored slug — the same option
/// lists the GUI Settings page's selects carry. Unknown slugs (impossible
/// once `validate()` folded the allowlists) fall back to the ring's lead.
fn picker_caption(options: &[(&str, &'static str)], stored: &str) -> &'static str {
    options
        .iter()
        .find(|(slug, _)| *slug == stored)
        .map(|(_, caption)| *caption)
        .unwrap_or(options[0].1)
}

/// Walk one picker ring one step — the stored slug's neighbour, wrapping
/// around both ends (the same ring walk the Theme row makes).
fn step_picker<'a>(
    options: &'a [(&'a str, &'static str)],
    stored: &str,
    direction: i32,
) -> &'a str {
    let current = options
        .iter()
        .position(|(slug, _)| *slug == stored)
        .unwrap_or(0);
    let next = (current as i32 + direction).rem_euclid(options.len() as i32) as usize;
    options[next].0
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
        // The MATERIAL STYLE picker — the same ring the GUI's select
        // carries; picking one writes the material ALONE (the family
        // rule).
        SettingId::MaterialStyle => (
            format!(
                "< {} >",
                picker_caption(&material_options(t), &settings.material_style)
            ),
            theme.green,
        ),
        // The window-control FAMILY picker — the look swaps live, the
        // buttons' geometry never does.
        SettingId::WindowControlStyle => (
            format!(
                "< {} >",
                picker_caption(&control_style_options(t), &settings.window_control_style)
            ),
            theme.green,
        ),
        // v0.9.12: the terminal background choice for the RESOLVED appearance
        // — custom paints the theme's own surfaces, default keeps the
        // terminal's configured background (each appearance stores its own).
        SettingId::TerminalBackground => {
            let stored = if state.theme.appearance == sakura_starter_core::theme::Appearance::Light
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
        // The animation ladder — every rung is a preset writer that syncs
        // the two per-surface waterfall toggles.
        SettingId::AnimationLevel => (
            format!(
                "< {} >",
                picker_caption(&animation_options(t), &settings.animation_level)
            ),
            theme.green,
        ),
        // The waterfall ANIMATION FAMILY — one choice speaks for BOTH
        // waterfall surfaces.
        SettingId::WaterfallAnimation => (
            format!(
                "< {} >",
                picker_caption(&waterfall_options(t), &settings.waterfall_animation)
            ),
            theme.green,
        ),
        // The toggle rows — the same shared fields the GUI's toggle rows
        // flip.
        SettingId::ReducedMotion => (
            if settings.reduced_motion {
                t.tui_opt_on.to_string()
            } else {
                t.tui_opt_off.to_string()
            },
            if settings.reduced_motion {
                theme.green
            } else {
                theme.gray
            },
        ),
        SettingId::SidebarWaterfall => (
            if settings.sidebar_waterfall {
                t.tui_opt_on.to_string()
            } else {
                t.tui_opt_off.to_string()
            },
            if settings.sidebar_waterfall {
                theme.green
            } else {
                theme.gray
            },
        ),
        SettingId::ContentWaterfall => (
            if settings.content_waterfall {
                t.tui_opt_on.to_string()
            } else {
                t.tui_opt_off.to_string()
            },
            if settings.content_waterfall {
                theme.green
            } else {
                theme.gray
            },
        ),
        // v0.9.13: the picker names each language in its own script — the
        // stored preference is the GUI's own bilingual interface choice
        // (the TUI itself stays English).
        SettingId::Language => (
            Language::from_code(&settings.language).native_name().to_string(),
            theme.green,
        ),
        SettingId::UiDensity => (
            format!(
                "< {} >",
                picker_caption(&density_options(t), &settings.ui_density)
            ),
            theme.green,
        ),
        // The numeric dials — the values the bottom-line editor seeds and
        // `validate()` clamps (font 11..20 px, line height 1.20..1.80,
        // scale 0.80..1.40).
        SettingId::FontSize => (
            format!("< {} {} >", t.num(settings.font_size), t.unit_px),
            theme.green,
        ),
        SettingId::LineHeight => (
            format!("< {} >", t.digits(format!("{:.2}", settings.line_height))),
            theme.green,
        ),
        SettingId::UiScale => (
            format!("< {} >", t.percent((settings.ui_scale * 100.0) as f64)),
            theme.green,
        ),
        // ── The Sound island's rows ──
        SettingId::SoundVolume => (
            format!("< {} >", t.percent(settings.sound_volume_percent as f64)),
            theme.green,
        ),
        SettingId::SoundClicks => (
            if settings.sound_click_enabled {
                t.tui_opt_on.to_string()
            } else {
                t.tui_opt_off.to_string()
            },
            if settings.sound_click_enabled {
                theme.green
            } else {
                theme.gray
            },
        ),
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
        // One per-event row: the event's own volume (on top of the master)
        // and the binding it resolves to — the «کاستوم» file's name when a
        // custom file is bound, else the theme chain's own answer.
        SettingId::SoundEventNotify
        | SettingId::SoundEventUpdateAvailable
        | SettingId::SoundEventUpdateInstalled
        | SettingId::SoundEventClick
        | SettingId::SoundEventToggleOn
        | SettingId::SoundEventToggleOff => {
            let event = sound_event_of(id).expect("one of the six event rows");
            let volume = settings
                .sound_event_volumes
                .get(event.event_key())
                .copied()
                .unwrap_or(100);
            let binding = match sound::custom_file_binding(event, settings) {
                Some(path) => path
                    .file_name()
                    .map(|name| name.to_string_lossy().to_string())
                    .unwrap_or_default(),
                None => sound::effective_binding_name(event, settings),
            };
            (
                format!("< {} · {} >", t.percent(volume as f64), binding),
                theme.green,
            )
        }
    }
}

pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    // Text editing mode captures every key.
    if let Some((code, _, current)) = state.settings_nav.edit.clone() {
        let mut current = current;
        match key {
            TuiKey::Esc => {
                state.settings_nav.edit = None;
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

    // v0.9.11: Tab / Shift+Tab walk the section TABS — the centred category
    // buttons at the top of the page — resetting the row selection into the
    // new section. (The Starter ships one tab, so the walk wraps onto
    // itself; the machinery stays for the products that add categories.)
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
        TuiKey::Enter => {
            match target {
                // The numeric dials open the bottom-line editor seeded with
                // the current value; every other row adjusts by one step
                // (pickers step their ring, switches toggle).
                Some(SettingId::FontSize) => {
                    state.settings_nav.note.clear();
                    let language = state.language();
                    state.settings_nav.edit = Some((
                        EDIT_FONT_SIZE,
                        prompt_for(EDIT_FONT_SIZE, language),
                        state.settings.font_size.to_string(),
                    ));
                }
                Some(SettingId::LineHeight) => {
                    state.settings_nav.note.clear();
                    let language = state.language();
                    state.settings_nav.edit = Some((
                        EDIT_LINE_HEIGHT,
                        prompt_for(EDIT_LINE_HEIGHT, language),
                        format!("{:.2}", state.settings.line_height),
                    ));
                }
                Some(SettingId::UiScale) => {
                    state.settings_nav.note.clear();
                    let language = state.language();
                    state.settings_nav.edit = Some((
                        EDIT_UI_SCALE,
                        prompt_for(EDIT_UI_SCALE, language),
                        format!("{:.2}", state.settings.ui_scale),
                    ));
                }
                // The Sound island's master volume — the same numeric dial.
                Some(SettingId::SoundVolume) => {
                    state.settings_nav.note.clear();
                    let language = state.language();
                    state.settings_nav.edit = Some((
                        EDIT_SOUND_VOLUME,
                        prompt_for(EDIT_SOUND_VOLUME, language),
                        state.settings.sound_volume_percent.to_string(),
                    ));
                }
                // A per-event row — Enter opens the «کاستوم» path editor
                // seeded with the current binding (empty = the theme
                // chain); ←/→ adjust the event's own volume instead.
                Some(id) if sound_event_of(id).is_some() => {
                    let event = sound_event_of(id).expect("checked above");
                    state.settings_nav.note.clear();
                    let language = state.language();
                    let seeded = sound::custom_file_binding(event, &state.settings)
                        .map(|path| path.display().to_string())
                        .unwrap_or_default();
                    let code = event_edit_code(event);
                    state.settings_nav.edit =
                        Some((code, prompt_for(code, language), seeded));
                }
                Some(id) => {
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
            if let Some(id) = target {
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
        // The numeric dials state their accepted range beside the localized
        // label, so the editor line explains what it accepts.
        EDIT_FONT_SIZE => format!("{} (11-20):", t.font_size_label),
        EDIT_LINE_HEIGHT => format!("{} (1.20-1.80):", t.line_height_label),
        EDIT_UI_SCALE => format!("{} (0.80-1.40):", t.ui_scale_label),
        EDIT_SOUND_VOLUME => format!("{} (0-100):", t.sound_volume_label),
        code if code >= EDIT_SOUND_EVENT_BASE => {
            // The per-event «کاستوم» path editor — the event's own localized
            // name names the row (the TUI is English-only, so the English
            // labels read).
            let event = ALL_EVENTS[code - EDIT_SOUND_EVENT_BASE];
            format!("{} (file path):", event.localized_name(&texts(Language::En)))
        }
        _ => t.tui_prompt_edit.into(),
    }
}

fn apply_edit(state: &mut AppState, code: usize, value: &str) {
    let value = value.trim();
    state.settings_nav.note.clear();
    // An empty edit changes nothing (Esc cancels; Enter on an empty line
    // keeps the stored value).
    if value.is_empty() {
        return;
    }
    match code {
        // The numeric dials: a typed value parses or the red in-screen note
        // explains (the TUI is English-only, so the note is plain English);
        // `validate()` then clamps the stored field onto its range.
        EDIT_FONT_SIZE => match value.parse::<u8>() {
            Ok(size) => state.settings.font_size = size,
            Err(_) => state.settings_nav.note = "invalid number.".into(),
        },
        EDIT_LINE_HEIGHT => match value.parse::<f32>() {
            Ok(height) if height.is_finite() => state.settings.line_height = height,
            _ => state.settings_nav.note = "invalid number.".into(),
        },
        EDIT_UI_SCALE => match value.parse::<f32>() {
            Ok(scale) if scale.is_finite() => state.settings.ui_scale = scale,
            _ => state.settings_nav.note = "invalid number.".into(),
        },
        // The Sound island's master volume — a typed percent clamps onto
        // the slider's own range through `validate()`.
        EDIT_SOUND_VOLUME => match value.parse::<u64>() {
            Ok(volume) => state.settings.sound_volume_percent = volume,
            Err(_) => state.settings_nav.note = "invalid number.".into(),
        },
        // A per-event «کاستوم» path — an empty line clears the binding back
        // to the theme chain; a real file binds verbatim; anything else
        // explains itself and keeps the previous binding.
        code if code >= EDIT_SOUND_EVENT_BASE => {
            let event = ALL_EVENTS[code - EDIT_SOUND_EVENT_BASE];
            if value.is_empty() {
                state.settings.sound_event_sounds.remove(event.event_key());
            } else {
                let path = std::path::PathBuf::from(value);
                if path.is_absolute() && path.is_file() {
                    state
                        .settings
                        .sound_event_sounds
                        .insert(event.event_key().to_string(), value.to_string());
                } else {
                    state.settings_nav.note = "file not found.".into();
                }
            }
        }
        _ => {}
    }
    state.settings.validate();
    state.save_settings();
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
        // The MATERIAL STYLE — picking one applies the material ALONE
        // through the model's own preset writer (the waterfall and
        // window-control families keep whatever the user set).
        SettingId::MaterialStyle => {
            settings.apply_material_preset(step_picker(
                &material_options(t),
                &settings.material_style,
                direction,
            ));
        }
        SettingId::WindowControlStyle => {
            settings.window_control_style = step_picker(
                &control_style_options(t),
                &settings.window_control_style,
                direction,
            )
            .into();
        }
        // v0.9.12: flip the terminal background choice for the RESOLVED
        // appearance between custom and default; the theme re-resolves
        // immediately, so the whole frame repaints with (or without) the
        // painted surfaces.
        SettingId::TerminalBackground => {
            let light = state.theme.appearance == sakura_starter_core::theme::Appearance::Light;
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
        // The ladder — every rung is a PRESET WRITER: picking one also
        // writes the per-surface waterfall toggles so the ladder and the
        // toggles never tell two different stories (the GUI select's own
        // rule): full → both waterfalls on, half → only the sidebar's,
        // minimum / off → both off.
        SettingId::AnimationLevel => {
            let options = animation_options(t);
            let level = step_picker(&options, &settings.animation_level, direction);
            settings.animation_level = level.into();
            match level {
                "full" => {
                    settings.sidebar_waterfall = true;
                    settings.content_waterfall = true;
                }
                "half" => {
                    settings.sidebar_waterfall = true;
                    settings.content_waterfall = false;
                }
                _ => {
                    settings.sidebar_waterfall = false;
                    settings.content_waterfall = false;
                }
            }
        }
        SettingId::WaterfallAnimation => {
            settings.waterfall_animation = step_picker(
                &waterfall_options(t),
                &settings.waterfall_animation,
                direction,
            )
            .into();
        }
        // The toggle rows. The ladder's OFF rung is a hard master gate, so
        // a waterfall turned back on while everything is off lifts the
        // ladder to MINIMUM first — the GUI's own rule.
        SettingId::ReducedMotion => {
            settings.reduced_motion = !settings.reduced_motion;
        }
        SettingId::SidebarWaterfall => {
            settings.sidebar_waterfall = !settings.sidebar_waterfall;
            if settings.sidebar_waterfall && settings.animation_level == "off" {
                settings.animation_level = "minimum".into();
            }
        }
        SettingId::ContentWaterfall => {
            settings.content_waterfall = !settings.content_waterfall;
            if settings.content_waterfall && settings.animation_level == "off" {
                settings.animation_level = "minimum".into();
            }
        }
        // The stored preference is the GUI's own bilingual choice; the TUI
        // itself stays English (AppState::language is English-only).
        SettingId::Language => {
            settings.language = match settings.language.as_str() {
                "fa" => "en".into(),
                _ => "fa".into(),
            };
        }
        SettingId::UiDensity => {
            settings.ui_density =
                step_picker(&density_options(t), &settings.ui_density, direction).into();
        }
        // The numeric dials — the same steps the GUI's sliders make (font
        // 1 px, line height 0.05, scale 5%); Enter opens the editor for
        // typing an exact value instead.
        SettingId::FontSize => {
            settings.font_size = ((settings.font_size as i32 + direction).clamp(11, 20)) as u8;
        }
        SettingId::LineHeight => {
            let steps = ((settings.line_height * 20.0).round() as i32 + direction).clamp(24, 36);
            settings.line_height = steps as f32 / 20.0;
        }
        SettingId::UiScale => {
            let percent =
                ((settings.ui_scale * 100.0).round() as i32 + 5 * direction).clamp(80, 140);
            settings.ui_scale = percent as f32 / 100.0;
        }
        // ── The Sound island's rows ──
        // The master volume — a five-step dial like the GUI's slider
        // (Enter types an exact value).
        SettingId::SoundVolume => {
            let stepped = (settings.sound_volume_percent as i32 + 5 * direction).clamp(0, 100);
            settings.sound_volume_percent = stepped as u64;
        }
        // The three category switches — the click family, the completions
        // and the notify bridge. Flipping one speaks through the toggle
        // family, exactly like the GUI's checkbox shim.
        SettingId::SoundClicks => {
            settings.sound_click_enabled = !settings.sound_click_enabled;
            sound::play(
                if settings.sound_click_enabled {
                    SoundEvent::ToggleOn
                } else {
                    SoundEvent::ToggleOff
                },
                settings,
            );
        }
        SettingId::SoundCompletions => {
            settings.sound_completion_enabled = !settings.sound_completion_enabled;
            sound::play(
                if settings.sound_completion_enabled {
                    SoundEvent::ToggleOn
                } else {
                    SoundEvent::ToggleOff
                },
                settings,
            );
        }
        SettingId::SoundNotify => {
            settings.sound_notify_enabled = !settings.sound_notify_enabled;
            sound::play(
                if settings.sound_notify_enabled {
                    SoundEvent::ToggleOn
                } else {
                    SoundEvent::ToggleOff
                },
                settings,
            );
        }
        // A per-event row — ←/→ steps the event's OWN volume (missing =
        // 100); the «کاستوم» path rides Enter's editor instead.
        SettingId::SoundEventNotify
        | SettingId::SoundEventUpdateAvailable
        | SettingId::SoundEventUpdateInstalled
        | SettingId::SoundEventClick
        | SettingId::SoundEventToggleOn
        | SettingId::SoundEventToggleOff => {
            let event = sound_event_of(id).expect("one of the six event rows");
            let current = settings
                .sound_event_volumes
                .get(event.event_key())
                .copied()
                .unwrap_or(100);
            let stepped = (current as i32 + 5 * direction).clamp(0, 100);
            settings
                .sound_event_volumes
                .insert(event.event_key().to_string(), stepped as u64);
        }
    }
    state.settings.validate();
    state.save_settings();
}
