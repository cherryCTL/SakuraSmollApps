//! The shared Settings model — the single persisted owner of the Sakura
//! family's shared application-shell preferences (Blueprint §13, §21.6).
//!
//! Every field declares its scope: `shared` (both frontends read and write
//! it through one save path), `gui_only` (the GUI's own presentation) or
//! `tui_only` (the terminal's own presentation). A product built on the
//! Starter adds ITS settings beside these, in the same model, with the same
//! scope discipline — the shared fields below are never moved, renamed or
//! re-owned.
//!
//! Unknown future keys survive read/write round trips through the flattened
//! `extra` map, so a newer config opened by an older build never loses data.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Current settings schema. The schema number is independent of the
/// application SemVer and only moves when a stored field's meaning changes;
/// a bump ships with its migration inside `validate()`.
const SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    /// Persisted settings schema. This is independent of the application SemVer.
    pub schema_version: u32,
    /// Unknown future-compatible TOML keys survive read/write migrations.
    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,

    // ── shared: multi-frontend (Blueprint §21.7) ─────────────────────────
    /// Which frontend the no-argument launcher starts: "gui" or "tui".
    /// A `--gui` / `--tui` override is ephemeral and never rewrites this.
    pub default_interface: String,
    /// TUI-owned glyph preference (§21.6: terminal-only options are
    /// frontend-specific): "unicode" (the default) or "ascii". The GUI
    /// never edits or displays this field.
    pub tui_glyph_mode: String,
    /// TUI-owned terminal background preference, kept PER APPEARANCE so
    /// each mode keeps its own choice. "custom" paints the theme's own
    /// background for that appearance; "default" leaves it transparent so
    /// the terminal's configured background colour shows through. BOTH
    /// appearances ship "custom" — the light/dark toggle (Ctrl+↑/↓) flips
    /// the palette only, it never flips the painting on and off. The GUI
    /// never edits or displays these fields.
    pub tui_terminal_background_light: String,
    pub tui_terminal_background_dark: String,

    // ── shared: appearance — the sole persisted owner of visual prefs ────
    pub theme: String,
    pub appearance: String,
    /// The MATERIAL STYLE — the physical character of the surfaces
    /// ("default" — the historical opaque Sakura surfaces / "aero" —
    /// translucent theme-tinted glass / "aqua" — glossy polished enamel).
    /// Independent of the theme slug and the appearance mode: the material
    /// says WHAT the surfaces are made of, the theme says their colours,
    /// and every combination resolves. Picking a material writes the
    /// material ALONE (the v0.9.80 family rule).
    pub material_style: String,
    /// Which ANIMATION FAMILY the waterfalls fly — "flower" (the historical
    /// falling blossoms, the default), "bubble" (glossy bubbles rising),
    /// "blink" (stars and meteor streaks), "rain" or "snow". ONE choice
    /// speaks for BOTH waterfall surfaces (the sidebar island's and the
    /// content panel's): they are one waterfall system. Aero and Aqua fly
    /// the FIXED 50% material transparency
    /// (theme::material::MATERIAL_TRANSPARENCY_PERCENT).
    pub waterfall_animation: String,
    /// UI language: "en" (English) or "fa" (Persian, RTL).
    pub language: String,
    pub ui_scale: f32,
    pub ui_density: String,
    pub font_family: String,
    pub font_size: u8,
    pub line_height: f32,
    /// Use the desktop environment's own title bar instead of the
    /// borderless Sakura chrome (forced by the platform policy below).
    pub use_native_title_bars: bool,
    pub custom_window_controls: bool,
    pub window_control_size: u8,
    pub window_control_gap: u8,
    pub window_control_alignment: String,
    pub window_control_order: String,
    pub rainbow_window_controls: bool,
    pub window_control_style: String,
    pub custom_window_icon_set: String,
    /// The animation ladder: "full" / "half" / "minimum" / "off" — every
    /// rung is a PRESET WRITER that also syncs the two per-surface
    /// waterfall toggles so the select and the toggles never tell two
    /// different stories.
    pub animation_level: String,
    /// "Reduce motion" governs the UI MICRO-animations alone — dropdown
    /// open/close, the sidebar's hide/unhide slide and the button motion
    /// turn instant while the falling-blossom waterfalls keep speaking
    /// through their own controls.
    pub reduced_motion: bool,
    /// The SIDEBAR island's waterfall toggle — one of the two per-surface
    /// switches. Gated by the animation level's OFF rung (a hard master
    /// gate); the level select writes it as a preset.
    pub sidebar_waterfall: bool,
    /// The CONTENT panel's waterfall toggle — the same per-surface switch
    /// for the content page's own midground.
    pub content_waterfall: bool,

    // ── shared: the Sound island (services/sound.rs) ───────────────────
    /// Master volume percent for event sounds, 0..100. 0 is a hard mute
    /// (nothing spawns at all — see [`crate::services::sound`]). The
    /// slider in the Appearance page's Sound island owns the choice.
    pub sound_volume_percent: u64,
    /// Click/toggle feedback sounds — the island's own row. The click
    /// family ships OFF (the reference product's own shipped default).
    pub sound_click_enabled: bool,
    /// Completion sounds for finished background jobs (an installed
    /// update, a found release) — the island's own row.
    pub sound_completion_enabled: bool,
    /// The notify-send bridge — finished jobs post a desktop
    /// notification, and the notification rides its own choosable sound.
    pub sound_notify_enabled: bool,
    /// Per-event sound CHOICE — event key (see
    /// [`crate::services::sound::SoundEvent::event_key`]) → a catalog
    /// sound name OR an absolute path to the user's own audio file (the
    /// «کاستوم» pick, which plays verbatim and outranks the catalog).
    #[serde(default)]
    pub sound_event_sounds: BTreeMap<String, String>,
    /// Per-event volume on top of the master slider (event key → 0..100;
    /// missing = 100).
    #[serde(default)]
    pub sound_event_volumes: BTreeMap<String, u64>,

    // ── shared: the update flow's scheduled check ────────────────────────
    /// How often the app looks for a newer release at startup:
    /// 0 = never (an explicit choice), else one of 1 / 3 / 5 / 7 days.
    /// v0.3.2: ships at 1 (daily) — the field report: «اون pop up که باید
    /// برای گفتن اینکه چیا اپدیت شده رو هم نشون نمیده» — a check that
    /// never runs by default can never pop the what's-new list. The
    /// install dialog's "Keep updated" dropdown owns the choice; a
    /// launch whose stored stamp is older than the interval runs the check
    /// quietly.
    pub update_check_interval_days: u64,
    /// When the scheduled check last completed (unix seconds, 0 = never).
    /// Written only after a check ANSWERED — a network failure leaves the
    /// stamp alone so the next launch retries instead of silently skipping
    /// a day.
    pub update_last_checked_unix: i64,

    // ── tui_only: the not-installed setup gate ───────────────────────────
    /// The TUI's NOT-INSTALLED setup gate marker — the user answered the
    /// terminal frontend's first-run gate (the Live action) while the
    /// program was not installed on the machine, so the gate stays closed
    /// on later launches until an install changes the state the gate asks
    /// about. TUI-owned exactly like `tui_glyph_mode`; the GUI never edits
    /// or displays this field (its own first-run wizard rides the
    /// launcher's setup record instead).
    #[serde(default)]
    pub tui_setup_answered: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            extra: BTreeMap::new(),
            default_interface: "gui".into(),
            tui_glyph_mode: "unicode".into(),
            tui_terminal_background_light: "custom".into(),
            tui_terminal_background_dark: "custom".into(),
            theme: "violet-purple".into(),
            appearance: "dark".into(),
            // The material ships as AQUA (the glossy polished enamel) — the
            // family's shipped default. Aero and Aqua fly the FIXED 50%
            // material transparency (MATERIAL_TRANSPARENCY_PERCENT).
            material_style: "aqua".into(),
            // The waterfalls ship as the historical Flower family (the
            // falling blossoms).
            waterfall_animation: "flower".into(),
            language: "en".into(),
            ui_scale: 1.0,
            ui_density: "normal".into(),
            // When custom fonts are bundled into the binary they are the
            // default family; otherwise the pure system stack is used.
            font_family: if cfg!(embedded_custom_fonts) {
                "custom".into()
            } else {
                "system".into()
            },
            font_size: 18,
            line_height: 1.45,
            use_native_title_bars: false,
            // Sakura custom window controls are the default on supported desktop targets.
            custom_window_controls: true,
            // The default chrome — 40px buttons with 16px gaps in a
            // close-first order, matching the spacing scale of the rest of
            // the UI.
            window_control_size: 40,
            window_control_gap: 16,
            window_control_alignment: "center".into(),
            window_control_order: "close-maximise-minimise".into(),
            rainbow_window_controls: false,
            // The default family is the historical sakura ✿ look.
            window_control_style: "normal".into(),
            custom_window_icon_set: "flower".into(),
            // The ladder — full (everything, the default) / half (the
            // content waterfall falls silent) / minimum (both waterfalls
            // off, the necessary UI animations stay) / off (everything
            // off) — and the two per-surface waterfall switches ship ON.
            animation_level: "full".into(),
            reduced_motion: false,
            sidebar_waterfall: true,
            content_waterfall: true,
            // The Sound island ships with a comfortable master volume,
            // the click family OFF (the reference product's own default:
            // «به صورت دیفالت صدای کلیک رو خاموش کنی»), and the
            // completions + notify bridge ON.
            sound_volume_percent: 60,
            sound_click_enabled: false,
            sound_completion_enabled: true,
            sound_notify_enabled: true,
            sound_event_sounds: BTreeMap::new(),
            sound_event_volumes: BTreeMap::new(),
            // v0.3.2: the scheduled check ships DAILY (it used to ship
            // "never", so the what's-new popup could never appear), and
            // no check has run yet.
            update_check_interval_days: 1,
            update_last_checked_unix: 0,
            // The TUI's not-installed gate has not been answered.
            tui_setup_answered: false,
        }
    }
}

impl Settings {
    /// Defaults with the UI language suggested by the system locale — a
    /// Persian system starts in Persian without touching an explicit choice.
    pub fn default_for_system() -> Self {
        let mut settings = Self::default();
        settings.language = crate::platform::system_language_code().into();
        settings
    }

    /// Apply a MATERIAL choice — the material alone. The waterfall family
    /// and the window-control family keep whatever the user set (the family
    /// rule: picking a material never re-cuts other settings).
    pub fn apply_material_preset(&mut self, material: &str) {
        self.material_style = material.to_string();
    }

    /// Normalise every field: fold unknown/retired values onto their
    /// defaults, clamp numeric ranges, and repair values the current build
    /// cannot honour (a single-frontend build repairs a stale saved
    /// interface). Idempotent — every load and every save runs it.
    pub fn validate(&mut self) {
        self.schema_version = self.schema_version.max(SCHEMA_VERSION);
        // The Sakura chrome is ALWAYS the built-in one: on the platforms
        // that can host the borderless chrome the window is borderless with
        // the built-in sakura controls for good; everywhere else the native
        // frame stays the only mode.
        if crate::platform::custom_window_controls_supported() {
            self.use_native_title_bars = false;
            self.custom_window_controls = true;
        } else {
            // Without the borderless adapter the native frame is the only mode.
            self.use_native_title_bars = true;
            self.custom_window_controls = false;
        }
        // The scheduled-check interval snaps onto its five rungs
        // (never / 1 / 3 / 5 / 7 days) — a hand-edited value never survives
        // as a schedule the dialog cannot show.
        self.update_check_interval_days = match self.update_check_interval_days {
            0 | 1 | 3 | 5 | 7 => self.update_check_interval_days,
            other if other > 7 => 7,
            other if other > 5 => 5,
            other if other > 3 => 3,
            other if other > 1 => 1,
            _ => 0,
        };
        // The stamp is a unix timestamp; a nonsense negative folds to
        // "never checked".
        self.update_last_checked_unix = self.update_last_checked_unix.max(0);
        // The Sound island's master volume clamps onto its slider range;
        // every stored per-event volume clamps the same way (0 = a hard
        // per-event mute, 100 = the master level alone).
        self.sound_volume_percent = self.sound_volume_percent.min(100);
        self.sound_event_volumes.iter_mut().for_each(|(_, value)| {
            *value = (*value).min(100);
        });
        self.font_size = self.font_size.clamp(11, 20);
        self.window_control_size = self.window_control_size.clamp(18, 40);
        self.window_control_gap = self.window_control_gap.clamp(0, 16);
        self.ui_scale = if self.ui_scale.is_finite() {
            self.ui_scale.clamp(0.80, 1.40)
        } else {
            1.0
        };
        self.line_height = if self.line_height.is_finite() {
            self.line_height.clamp(1.20, 1.80)
        } else {
            1.45
        };

        // "system" follows the desktop's light/dark preference at runtime;
        // unknown values still fall back to the dark default.
        if !matches!(self.appearance.as_str(), "dark" | "light" | "system") {
            self.appearance = "dark".into();
        }
        // The material style allowlist — Default / Aero / Aqua. Unknown
        // stored values (including a retired future slug) fold back onto
        // the Default baseline, exactly like the theme fallback.
        if !matches!(self.material_style.as_str(), "default" | "aero" | "aqua") {
            self.material_style = "default".into();
        }
        // The waterfall ANIMATION FAMILY allowlist — flower / bubble /
        // blink / rain / snow. Unknown stored values fold back onto the
        // historical flower default.
        if !matches!(
            self.waterfall_animation.as_str(),
            "flower" | "bubble" | "blink" | "rain" | "snow"
        ) {
            self.waterfall_animation = "flower".into();
        }
        if !matches!(self.language.as_str(), "en" | "fa") {
            self.language = "en".into();
        }
        if !matches!(
            self.ui_density.as_str(),
            "compact" | "normal" | "comfortable"
        ) {
            self.ui_density = "normal".into();
        }
        if !matches!(
            self.font_family.as_str(),
            "system" | "sans" | "serif" | "mono" | "custom"
        ) {
            self.font_family = "system".into();
        }
        // "custom" only exists while fonts are actually bundled; a build
        // without assets/custom_fonts falls back to the system stack.
        if self.font_family == "custom" && !cfg!(embedded_custom_fonts) {
            self.font_family = "system".into();
        }
        // Preserve the user's choice; the platform adapter only gates targets
        // whose native borderless move/resize integration is not implemented.
        if !matches!(
            self.window_control_alignment.as_str(),
            "left" | "center" | "right"
        ) {
            self.window_control_alignment = "center".into();
        }
        if !matches!(
            self.window_control_order.as_str(),
            "minimise-maximise-close" | "close-maximise-minimise" | "maximise-minimise-close"
        ) {
            self.window_control_order = "minimise-maximise-close".into();
        }
        // The rainbow control mode is retired; legacy configs that still
        // carry it fall back to the normal family (the flag itself is
        // unused).
        if self.window_control_style == "rainbow" {
            self.window_control_style = "normal".into();
        }
        self.rainbow_window_controls = false;
        // The window-control FAMILY allowlist — "normal" is the historical
        // sakura ✿ look (the "flower" value folds onto it), "classic" is
        // the Windows-style caption-button family and "traffic" is the
        // macOS traffic-light family (the "mac" value folds onto it). Every
        // retired legacy value normalises onto the "normal" default. The
        // material (Default / Aero / Aqua) repaints whichever family is
        // active; it never replaces the choice.
        if self.window_control_style == "flower" {
            self.window_control_style = "normal".into();
        }
        if self.window_control_style == "mac" {
            self.window_control_style = "traffic".into();
        }
        if !matches!(
            self.window_control_style.as_str(),
            "normal" | "classic" | "traffic"
        ) {
            self.window_control_style = "normal".into();
        }
        if !matches!(
            self.custom_window_icon_set.as_str(),
            "flower" | "geometric" | "minimal"
        ) {
            self.custom_window_icon_set = "flower".into();
        }
        if !matches!(
            self.animation_level.as_str(),
            "full" | "half" | "minimum" | "off"
        ) {
            self.animation_level = "full".into();
        }
        // Multi-frontend: the saved default interface must be one of the two
        // shipped frontends; anything unknown falls back to the GUI default.
        if !matches!(self.default_interface.as_str(), "gui" | "tui") {
            self.default_interface = "gui".into();
        }
        // A single-frontend build IS its frontend — the saved default can
        // never point at the sibling the AppImage does not carry. The full
        // build keeps whatever the user chose; validate() normalises the
        // value on every load, so the very next run of a single-frontend
        // build repairs a stale saved choice by itself.
        match crate::cli::BUILD_VARIANT {
            crate::cli::BuildVariant::GuiOnly => self.default_interface = "gui".into(),
            crate::cli::BuildVariant::TuiOnly => self.default_interface = "tui".into(),
            crate::cli::BuildVariant::Both => {}
        }
        // TUI glyph mode is a terminal-only preference; the choice is a
        // plain on/off — "unicode" (the default) or "ascii" (on). The
        // retired "auto" value and anything unknown reset to Unicode.
        if !matches!(self.tui_glyph_mode.as_str(), "unicode" | "ascii") {
            self.tui_glyph_mode = "unicode".into();
        }
        // The per-appearance terminal background choices. Unknown values
        // fall back to that appearance's shipped default (BOTH appearances
        // ship "custom" — the light/dark toggle flips the palette, never
        // the painting).
        if !matches!(
            self.tui_terminal_background_light.as_str(),
            "custom" | "default"
        ) {
            self.tui_terminal_background_light = "custom".into();
        }
        if !matches!(
            self.tui_terminal_background_dark.as_str(),
            "custom" | "default"
        ) {
            self.tui_terminal_background_dark = "custom".into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_gui_defaults_enable_builtin_flower_window_controls() {
        let defaults = Settings::default();
        assert!(defaults.custom_window_controls);
        assert!(!defaults.use_native_title_bars);
        assert_eq!(defaults.window_control_style, "normal");
        assert_eq!(defaults.custom_window_icon_set, "flower");
    }

    #[test]
    fn the_scheduled_update_check_defaults_to_daily_and_snaps_its_rungs() {
        let defaults = Settings::default();
        assert_eq!(defaults.update_check_interval_days, 1);
        assert_eq!(defaults.update_last_checked_unix, 0);
        let mut settings = defaults.clone();
        settings.update_check_interval_days = 2;
        settings.update_last_checked_unix = -5;
        settings.validate();
        assert_eq!(settings.update_check_interval_days, 1);
        assert_eq!(settings.update_last_checked_unix, 0);
        settings.update_check_interval_days = 90;
        settings.validate();
        assert_eq!(settings.update_check_interval_days, 7);
    }

    #[test]
    fn new_gui_defaults_use_the_large_close_first_control_cluster() {
        let defaults = Settings::default();
        assert_eq!(defaults.window_control_size, 40);
        assert_eq!(defaults.window_control_gap, 16);
        assert_eq!(defaults.window_control_order, "close-maximise-minimise");
    }

    #[test]
    fn unknown_settings_survive_round_trip() {
        // A future config's unknown keys ride the flattened extra map and
        // are written back untouched — an older build never drops them.
        let mut settings = Settings::default();
        settings
            .extra
            .insert("future_key".into(), toml::Value::Integer(42));
        let rendered = toml::to_string(&settings).unwrap();
        let reloaded: Settings = toml::from_str(&rendered).unwrap();
        assert_eq!(reloaded.extra.get("future_key"), Some(&toml::Value::Integer(42)));
    }

    #[test]
    fn appearance_values_are_bounded_and_allowlisted() {
        let mut settings = Settings::default();
        settings.appearance = "midnight".into();
        settings.material_style = "plasma".into();
        settings.waterfall_animation = "cats".into();
        settings.validate();
        assert_eq!(settings.appearance, "dark");
        assert_eq!(settings.material_style, "default");
        assert_eq!(settings.waterfall_animation, "flower");
    }

    #[test]
    fn window_control_style_accepts_the_three_families_and_folds_every_legacy_value() {
        for (stored, expected) in [
            ("normal", "normal"),
            ("classic", "classic"),
            ("traffic", "traffic"),
            ("flower", "normal"),
            ("mac", "traffic"),
            ("rainbow", "normal"),
            ("square", "normal"),
        ] {
            let mut settings = Settings::default();
            settings.window_control_style = stored.into();
            settings.validate();
            assert_eq!(settings.window_control_style, expected, "stored {stored}");
        }
    }

    #[test]
    fn system_appearance_mode_survives_validation() {
        let mut settings = Settings::default();
        settings.appearance = "system".into();
        settings.validate();
        assert_eq!(settings.appearance, "system");
    }

    #[test]
    fn default_for_system_follows_locale_variables() {
        // The shared platform adapter answers the locale question; the
        // default-for-system path only applies it.
        let settings = Settings::default_for_system();
        assert!(matches!(settings.language.as_str(), "en" | "fa"));
    }

    #[test]
    fn custom_font_family_survives_only_when_fonts_are_bundled() {
        let mut settings = Settings::default();
        settings.font_family = "custom".into();
        settings.validate();
        if cfg!(embedded_custom_fonts) {
            assert_eq!(settings.font_family, "custom");
        } else {
            assert_eq!(settings.font_family, "system");
        }
    }

    #[test]
    fn default_interface_and_tui_glyph_mode_have_safe_defaults() {
        let mut settings = Settings::default();
        settings.default_interface = "qt".into();
        settings.tui_glyph_mode = "auto".into();
        settings.validate();
        assert_eq!(settings.default_interface, "gui");
        assert_eq!(settings.tui_glyph_mode, "unicode");
    }

    #[test]
    fn a_single_frontend_build_repairs_a_stale_saved_interface() {
        let mut settings = Settings::default();
        settings.default_interface = "tui".into();
        settings.validate();
        match crate::cli::BUILD_VARIANT {
            crate::cli::BuildVariant::GuiOnly => {
                assert_eq!(settings.default_interface, "gui");
            }
            crate::cli::BuildVariant::TuiOnly => {
                assert_eq!(settings.default_interface, "tui");
            }
            crate::cli::BuildVariant::Both => {
                assert_eq!(settings.default_interface, "tui");
            }
        }
    }

    #[test]
    fn tui_terminal_background_keeps_per_appearance_defaults() {
        let defaults = Settings::default();
        assert_eq!(defaults.tui_terminal_background_light, "custom");
        assert_eq!(defaults.tui_terminal_background_dark, "custom");
        let mut settings = defaults;
        settings.tui_terminal_background_dark = "transparent".into();
        settings.validate();
        assert_eq!(settings.tui_terminal_background_dark, "custom");
    }

    #[test]
    fn v0946_blossom_switches_default_on_and_survive_round_trips() {
        let defaults = Settings::default();
        assert!(defaults.sidebar_waterfall);
        assert!(defaults.content_waterfall);
        assert_eq!(defaults.animation_level, "full");
    }

    #[test]
    fn v0948_animation_ladder_allows_every_rung() {
        for level in ["full", "half", "minimum", "off"] {
            let mut settings = Settings::default();
            settings.animation_level = level.into();
            settings.validate();
            assert_eq!(settings.animation_level, level);
        }
    }

    #[test]
    fn v0949_material_style_round_trips() {
        for material in ["default", "aero", "aqua"] {
            let mut settings = Settings::default();
            settings.apply_material_preset(material);
            settings.validate();
            assert_eq!(settings.material_style, material);
            assert_eq!(settings.waterfall_animation, "flower");
            assert_eq!(settings.window_control_style, "normal");
        }
    }

    #[test]
    fn v0954_waterfall_animation_round_trips() {
        for family in ["flower", "bubble", "blink", "rain", "snow"] {
            let mut settings = Settings::default();
            settings.waterfall_animation = family.into();
            settings.validate();
            assert_eq!(settings.waterfall_animation, family);
        }
    }

    #[test]
    fn material_choice_touches_the_material_alone() {
        // The family rule: picking a material never re-cuts other settings.
        let mut settings = Settings::default();
        settings.waterfall_animation = "rain".into();
        settings.window_control_style = "classic".into();
        settings.apply_material_preset("aero");
        assert_eq!(settings.material_style, "aero");
        assert_eq!(settings.waterfall_animation, "rain");
        assert_eq!(settings.window_control_style, "classic");
    }

    #[test]
    fn numeric_ranges_clamp_on_validate() {
        let mut settings = Settings::default();
        settings.font_size = 99;
        settings.ui_scale = 9.0;
        settings.line_height = 0.1;
        settings.window_control_size = 4;
        settings.window_control_gap = 200;
        settings.validate();
        assert_eq!(settings.font_size, 20);
        assert!((settings.ui_scale - 1.40).abs() < f32::EPSILON);
        assert!((settings.line_height - 1.20).abs() < f32::EPSILON);
        assert_eq!(settings.window_control_size, 18);
        assert_eq!(settings.window_control_gap, 16);
    }
}
