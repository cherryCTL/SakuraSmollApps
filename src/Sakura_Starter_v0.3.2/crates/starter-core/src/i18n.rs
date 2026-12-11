//! UI text catalogue.
//!
//! Every user-visible string lives here, once per language. `Texts` is a
//! `Copy` struct of `&'static str` (plus small compose helpers) that is passed
//! down through the component tree, so pages never hard-code copy.
//!
//! Adding a language: append a new `const XX: Texts` block and extend
//! `texts()` / `Language` — no other file needs to know about it.
//!
//! Persian (fa) flips the whole interface to RTL; see `Language::dir`.


/// Supported UI languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    En,
    Fa,
}

impl Language {
    /// Parse a persisted settings value.
    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "fa" | "persian" | "farsi" => Self::Fa,
            _ => Self::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fa => "fa",
        }
    }

    /// Name shown in the language picker, written in its own script.
    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Fa => "فارسی",
        }
    }

    /// HTML `dir` value for the app shell.
    pub fn dir(self) -> &'static str {
        match self {
            Self::En => "ltr",
            Self::Fa => "rtl",
        }
    }

    pub fn is_rtl(self) -> bool {
        matches!(self, Self::Fa)
    }

    /// Font stack. When custom fonts were bundled at build time
    /// (`assets/custom_fonts/`, alias `Sakura Custom Font`) they are preferred
    /// for Persian so rendering never falls back to an Arabic system font;
    /// English opts in through the "custom" font-family setting.
    pub fn font_stack(self, family: &str) -> String {
        let base = match family {
            "sans" => "Arial, sans-serif",
            "serif" => "Georgia, serif",
            "mono" => "ui-monospace, monospace",
            _ => "system-ui, sans-serif",
        };
        let custom_prefix = if crate::platform::fonts::fonts_embedded() {
            format!("'{}', ", crate::platform::fonts::CUSTOM_FONT_FAMILY)
        } else {
            String::new()
        };
        match self {
            Self::En if family == "custom" => format!("{custom_prefix}{base}"),
            Self::En => base.to_string(),
            // Persian text must always resolve to the bundled Persian font
            // first — otherwise the webview falls back to whatever Arabic
            // glyph set the OS ships, which renders Persian poorly.
            Self::Fa => {
                format!("{custom_prefix}Vazirmatn, 'Noto Naskh Arabic', 'IRANSans', {base}")
            }
        }
    }
}

pub fn texts(language: Language) -> &'static Texts {
    match language {
        Language::En => &EN,
        Language::Fa => &FA,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Texts {
    /// Owning language; used by the compose helpers.
    pub lang: Language,

    /// v0.9.16: the localized product name. The terminal brand rows (the
    /// dashboard's title bar, the About identity block, the logo tree) read
    /// it instead of the Latin `APP_NAME` so the Persian interface carries
    /// «پایهٔ ساکورا» — with the blossom mark on its RIGHT, the way RTL
    /// brand lockups read. The GUI keeps using `brand_name` (the long
    /// descriptive translation) for its window title.
    pub product_name: &'static str,

    // ── Navigation ────────────────────────────────────────────────────────
    /// The FIRST tab's label. The Starter ships the element SHOWCASE here
    /// (one live sample of every shared visual element); a product built
    /// on the Starter replaces the showcase with its own home page and
    /// renames this label to that home's own name.
    pub nav_showcase: &'static str,
    pub nav_settings: &'static str,
    pub nav_shortcuts: &'static str,
    pub nav_about: &'static str,

    pub test: &'static str,
    pub cancel: &'static str,
    pub confirm: &'static str,
    pub copy: &'static str,
    pub close: &'static str,



    pub vpn_status_unsupported: &'static str,

    pub offline: &'static str,
    pub section_sites: &'static str,



    pub process: &'static str,
    pub local: &'static str,
    pub destination: &'static str,
    pub interface: &'static str,



    // ── Settings ──────────────────────────────────────────────────────────
    pub category_appearance: &'static str,
    /// The canonical Default Interface label shared by the TUI General
    /// setting and the GUI first-run setup screen.
    pub default_interface_label: &'static str,
    pub theme_surfaces: &'static str,
    pub typography: &'static str,
    pub language_label: &'static str,
    pub theme_label: &'static str,
    pub mode_label: &'static str,
    pub density_label: &'static str,
    pub font_size_label: &'static str,
    pub line_height_label: &'static str,
    pub use_native_title_bars: &'static str,
    pub control_style_label: &'static str,
    /// v0.9.49: the MATERIAL STYLE setting — the physical character of
    /// the surfaces (Default / Aero glass / Aqua enamel), independent of
    /// the theme and the appearance mode.
    pub material_style_label: &'static str,
    /// v0.9.49: the three material options. "Aero" and "Aqua" are
    /// product names — they stay untranslated in both languages.
    pub opt_material_default: &'static str,
    pub opt_material_aero: &'static str,
    pub opt_material_aqua: &'static str,
    pub animation_label: &'static str,
    pub reduced_motion: &'static str,
    /// v0.9.48: the reduce-motion row's scope line — the toggle governs
    /// the UI micro-animations alone now.
    pub reduced_motion_detail: &'static str,
    /// v0.9.48: the Animations island's rows — the re-cut ladder select
    /// (full / half / minimum / off) and the two PER-SURFACE backdrop
    /// switches (the sidebar's and the content panel's — separate, per
    /// the field report). v0.9.62: the rows renamed off "waterfall"
    /// (a field report: "rename the waterfall animations to something
    /// like background animations — and give the content and sidebar
    /// waterfalls new names too") — the sidebar's row and the content
    /// panel's row now speak as "backdrops".
    pub animation_level_label: &'static str,
    pub sidebar_waterfall_label: &'static str,
    pub sidebar_waterfall_detail: &'static str,
    pub content_waterfall_label: &'static str,
    pub content_waterfall_detail: &'static str,
    /// v0.9.54→v0.9.62: the BACKGROUND ANIMATION picker — the family BOTH
    /// surfaces fly, and its three options (flower / ocean / blink).
    /// v0.9.62 renamed the picker off "waterfall" (a field report:
    /// "rename the waterfall animations to something like background
    /// animations") and the Bubble family became OCEAN (a field report:
    /// "rename bubble to ocean") — the persisted slugs stay untouched.
    /// The v0.9.49 Transparency labels retired with the slider
    /// (a field report: "remove the transparency slider from the
    /// settings and just apply 50% on both Aqua and Aero").
    pub waterfall_animation_label: &'static str,
    pub opt_waterfall_flower: &'static str,
    pub opt_waterfall_bubble: &'static str,
    pub opt_waterfall_blink: &'static str,
    /// v0.9.97: the Rain and Snow families (the field report's own two
    /// new weathers — v0.9.100: both fly the shared three-mood sky).
    pub opt_waterfall_rain: &'static str,
    pub opt_waterfall_snow: &'static str,
    /// v0.9.81: the two state pills' on/off suffix («remove originals ~ on»)
    /// — one pair of words shared by every pill button.
    pub state_on: &'static str,
    pub state_off: &'static str,
    pub save_failed: &'static str,

    // ── Diagnostics & About ───────────────────────────────────────────────
    pub requirements: &'static str,
    /// v0.9.19: the first-run setup island's title.
    pub setup_island: &'static str,
    /// v0.9.19: the single start action on the setup island — starts the
    /// interface chosen in the Default interface dropdown.
    pub setup_start: &'static str,
    /// v0.9.95: the TUI setup gate's LIVE action — use the program as it
    /// runs now, without installing it (the gate's safe default).
    pub setup_action_live: &'static str,
    /// v0.9.19: the Default interface dropdown's two option labels.
    pub setup_interface_gui: &'static str,
    pub setup_interface_tui: &'static str,
    pub available: &'static str,
    pub missing: &'static str,
    pub info: &'static str,
    pub app_version: &'static str,
    pub operating_system: &'static str,
    pub architecture: &'static str,
    pub gui_toolkit: &'static str,
    pub display_backend: &'static str,
    pub distribution: &'static str,
    pub open_shortcuts: &'static str,
    // v0.4.3: Uninstall / cleanup page reached from About.
    pub open_uninstall: &'static str,
    pub nav_uninstall: &'static str,
    pub uninstall_clean: &'static str,
    pub uninstall_farewell: &'static str,
    pub uninstall_missing: &'static str,
    /// v0.9.80: the uninstall page's restyled section headings (the
    /// install/update pages' own look — the report: «ظاهر این صفحه رو
    /// هم به روز کن مثل همون کاری که با صفحه ی نصب و اپدیت کردی»).
    pub uninstall_section_items: &'static str,
    /// v0.9.80: the backup section's heading.
    pub uninstall_section_backup: &'static str,
    /// v0.9.80: the "Backup this version" checkbox — OFF by default (the
    /// report: «به صورت دیفالت هم تیکشو خاموش کن»); ticked, the app's
    /// files are CUT to the Desktop instead of deleted («برای تست»).
    pub uninstall_backup_label: &'static str,
    pub uninstall_item_settings: &'static str,
    pub uninstall_item_data: &'static str,
    pub uninstall_item_cache: &'static str,
    pub uninstall_item_launcher: &'static str,
    pub uninstall_item_icon: &'static str,
    pub uninstall_item_suite: &'static str,
    pub uninstall_item_binary: &'static str,
    /// v0.5.3: desktop shortcut written by the Install flow (~/Desktop).
    pub uninstall_item_desktop_shortcut: &'static str,
    /// v0.5.3: AppImage copy in ~/Applications or ~/AppImages.
    pub uninstall_item_home_copy: &'static str,
    /// The `sakura-starter` terminal command in ~/.local/bin.
    pub uninstall_item_path_command: &'static str,

    // ── Install flow (About page, v0.5.3) ────────────────────────────────
    pub open_install: &'static str,
    /// v0.7.0 (Blueprint 4.1.0 §21.10): the fifth About action — the safe
    /// persistent restart switch to the other frontend.
    pub switch_to_tui: &'static str,
    pub install_title: &'static str,
    /// Option A: copy the AppImage into a home folder.
    pub install_option_home: &'static str,
    /// Option B: write the .desktop entry.
    pub install_option_entry: &'static str,
    /// Option C: create a desktop shortcut.
    pub install_option_desktop: &'static str,
    /// Option D — the `sakura-starter` terminal command in
    /// ~/.local/bin (always launches the TUI frontend).
    pub install_option_path: &'static str,
    pub install_apps_folder: &'static str,
    pub install_appimages_folder: &'static str,
    pub install_confirm: &'static str,
    pub install_cancel: &'static str,
    /// Shown when nothing was selected in the install dialog.
    pub install_nothing_selected: &'static str,
    /// Shown when the app is not running from an AppImage.
    pub install_needs_appimage: &'static str,
    /// Where the copied AppImage lives (label prefix in the dialog).
    pub install_location_label: &'static str,

    // ── Self-update (v0.9.63) ────────────────────────────────────────────
    /// The self-update popup's title.
    pub update_title: &'static str,
    /// The ✓ button: run the update.
    pub update_confirm: &'static str,
    /// The ✗ button: decline this run's update.
    pub update_decline: &'static str,
    /// Shown while the update runs.
    pub update_busy: &'static str,
    /// The ✗ button after the update ran (done or failed).
    pub update_close: &'static str,
    /// Prefix of the failure note.
    pub update_failed: &'static str,
    /// v0.9.64: the mini change summary's heading in the popup.
    pub update_notes_heading: &'static str,

    // ── v0.9.70: the update center (check · download · three-state button) ──
    /// The About install button while an install exists (opens the check).
    pub about_button_installed: &'static str,
    /// The About install button while an update waits (re-opens the offer).
    pub about_button_update: &'static str,
    /// The check dialog's title (also the offer's, as before).
    pub update_check_title: &'static str,
    /// Under the spinning blossom while GitHub is asked.
    pub update_check_looking: &'static str,
    /// The clickable headline when the check found a newer release.
    pub update_available_headline: &'static str,
    /// The note when the newest release is not newer than this build.
    pub update_check_uptodate: &'static str,
    /// The note when the repository has no releases yet.
    pub update_check_no_releases: &'static str,
    pub update_check_not_configured: &'static str,
    // ── v0.2.0: the Showcase — the first tab's live element samples ────
    /// The one-line intro under the Showcase page's title.
    pub show_intro: &'static str,
    /// The showcase screen's footer shortcuts row (TUI).
    pub show_foot: &'static str,
    /// "Island & title bar" — the showcase sample island's label.
    pub show_island: &'static str,
    pub show_button: &'static str,
    pub show_toggle: &'static str,
    pub show_slider: &'static str,
    pub show_input: &'static str,
    pub show_select: &'static str,
    pub show_stepper: &'static str,
    /// The TUI-only progress-bar sample row.
    pub show_progress: &'static str,
    /// The GUI-only dialog sample island's label.
    pub show_dialog: &'static str,
    /// What the sample button says after a press.
    pub show_pressed: &'static str,
    /// The sample input box's placeholder text.
    pub show_input_placeholder: &'static str,
    /// The sample dropdown's three options.
    pub show_opt_one: &'static str,
    pub show_opt_two: &'static str,
    pub show_opt_three: &'static str,
    // ── v0.2.0: the Sound island (services/sound.rs) ──────────────
    pub sound_island: &'static str,
    pub sound_volume_label: &'static str,
    pub sound_volume_unit: &'static str,
    pub sound_click_label: &'static str,
    pub sound_completion_label: &'static str,
    pub sound_notify_label: &'static str,
    /// The notify-send toast's summary line.
    pub sound_notify_summary: &'static str,
    /// The toast's body when an update finished installing.
    pub sound_notify_update: &'static str,
    /// The toast's body when a newer release was found.
    pub sound_notify_update_found: &'static str,
    // ── the Sound customize page ───────────────────────────────────
    pub sound_customize_button: &'static str,
    pub sound_customize_back: &'static str,
    pub sound_customize_preview: &'static str,
    pub sound_customize_custom: &'static str,
    pub sound_customize_reset: &'static str,
    pub sound_event_click: &'static str,
    pub sound_event_toggle_on: &'static str,
    pub sound_event_toggle_off: &'static str,
    pub sound_event_notify: &'static str,
    pub sound_event_update_installed: &'static str,
    pub sound_event_update_available: &'static str,
    pub frontends_label: &'static str,
    /// Prefix of a failed check / download note.
    pub update_check_failed: &'static str,
    /// Heading of the remote release's patch list.
    pub update_remote_notes_heading: &'static str,
    /// Under the spinner while the update downloads.
    pub update_download_busy: &'static str,
    /// Under the spinner while the downloaded update installs.
    pub update_install_busy: &'static str,
    /// The small hint under the check's spinner (which repo is asked).
    pub update_check_source: &'static str,

    // ── v0.9.71: the install dialog's second bloom (sections · picker · tidy-up · schedule) ──
    /// The refreshed install dialog's subtitle line under the title.
    pub install_subtitle: &'static str,
    /// The "where the app lands" section's heading.
    pub install_section_location: &'static str,
    /// The "desktop integration" section's heading.
    pub install_section_integration: &'static str,
    /// The "keep updated" section's heading.
    pub install_section_updates: &'static str,
    /// The file-picker option — the report's own "choose installation
    /// folder" ask («فایل پیکر سیستم رو باز کنه و بپرسه کدوم پوشه نصب شه").
    pub install_choose_folder: &'static str,
    /// The tidy-up checkbox — trash the RUNNING copy after the copy lands.
    pub install_option_trash_source: &'static str,
    /// Label of the scheduled-check dropdown in the install dialog.
    pub update_interval_label: &'static str,
    /// The caption under the dropdown (what the scheduled check does).
    pub update_interval_caption: &'static str,
    /// The dropdown's "never" rung (0 = the explicit opt-out; v0.3.2 ships
    /// the default at the daily rung instead).
    pub update_interval_never: &'static str,
    /// The dropdown's "every day" rung.
    pub update_interval_every_day: &'static str,
    /// The dropdown's "every N days" rung template ({days}).
    pub update_interval_every_days: &'static str,


    pub registered_shortcuts: &'static str,
    pub shortcuts_macos_note: &'static str,

    // ── Finding menu (Ctrl+F) ───────────────────────────────────────────────
    pub search_and_filter: &'static str,
    pub search_placeholder: &'static str,
    /// v0.5.1: the active placeholder shown while the empty field is focused.
    pub search_placeholder_active: &'static str,
    pub search_no_results: &'static str,
    pub search_no_results_detail: &'static str,
    // v0.4.3: the bottom hint row was replaced by per-kind toggle boxes
    // (page / target / mirror / process / term) that filter the results.
    pub search_kind_page: &'static str,


    // ── Branding & window chrome ──────────────────────────────────────────
    pub brand_name: &'static str,
    pub window_title: &'static str,
    pub ui_scale_label: &'static str,
    pub tooltip_minimise: &'static str,
    pub tooltip_maximise: &'static str,
    pub tooltip_restore: &'static str,
    pub tooltip_close: &'static str,
    /// v0.9.36: the dock-side search launcher's tooltip / aria label (the
    /// magnifier beside the window-controls dock opens the finding menu).
    pub tooltip_search: &'static str,
    /// v0.9.22: tooltip on the small drag strip above the content area.
    pub window_drag_hint: &'static str,
    /// v0.9.31: tooltips on the sidebar collapse toggle — the button that
    /// slides the left panel away and back.
    pub sidebar_collapse: &'static str,
    pub sidebar_expand: &'static str,

    pub value_na: &'static str,


    /// v0.9.24: the details-dialog row with the FULL onward path of a
    /// connection — every relay, chain hop and tunnel exit the app's
    /// traffic takes ("by what route does this app reach the other
    /// side?").
    pub path: &'static str,


    // ── Settings option labels ────────────────────────────────────────────
    pub opt_dark: &'static str,
    pub opt_light: &'static str,
    /// v0.4.3: appearance mode that follows the desktop's light/dark scheme.
    pub opt_system: &'static str,
    pub opt_compact: &'static str,
    pub opt_normal: &'static str,
    pub opt_comfortable: &'static str,
    /// v0.9.51: the three window-control FAMILIES the Settings →
    /// Theme & surfaces picker offers (a field report: "in control style
    /// three modes — normal / classic / traffic light") — "normal" (the
    /// historical sakura ✿ look), "classic" (Windows-style caption
    /// buttons) and "traffic" (the macOS traffic-light family). The
    /// material repaints whichever family is active.
    pub opt_control_normal: &'static str,
    pub opt_control_classic: &'static str,
    pub opt_control_traffic: &'static str,
    pub opt_font_system: &'static str,
    pub opt_anim_full: &'static str,
    pub opt_anim_half: &'static str,
    pub opt_anim_minimum: &'static str,
    pub opt_anim_off: &'static str,

    // ── Units ─────────────────────────────────────────────────────────────
    pub unit_px: &'static str,
    pub unit_mb: &'static str,
    /// v0.9.17: data-volume units for the usage measurements.
    pub unit_b: &'static str,
    pub unit_kb: &'static str,
    pub unit_gb: &'static str,

    // ── About ─────────────────────────────────────────────────────────────
    pub distribution_portable: &'static str,



    // ── TUI terminal presentation (v0.9.13) ───────────────────────────────
    // The terminal frontend's own chrome: title-bar fragments, terse row
    // labels, per-screen footer hint rows, editor prompts and transient
    // notes. Shared page content (tiles, columns, statuses, routes,
    // settings rows) reuses the fields above so both frontends speak one
    // language; only terminal-specific wording lives here.

    // Terse dashboard/details row labels.
    pub tui_internet: &'static str,
    pub tui_unknown: &'static str,
    // Settings rows (terminal-only) and section tabs.
    pub tui_terminal_background: &'static str,
    pub tui_ascii_mode: &'static str,
    // v0.9.19: the Persian kitty font pack installer row (an action row).
    // v0.9.21: the row became an install/REMOVE toggle — the value names
    // the action the current state calls for.
    pub tui_opt_on: &'static str,
    pub tui_opt_off: &'static str,
    pub tui_opt_custom: &'static str,
    pub tui_opt_default: &'static str,
    pub tui_foot_settings: &'static str,
    pub tui_prompt_edit: &'static str,
    pub tui_foot_find: &'static str,
    pub tui_foot_glossary: &'static str,
    pub tui_find_title: &'static str,
    /// v0.9.86: the update popup's patch-list tail ("… and N more").
    pub tui_more_notes: &'static str,
    pub tui_switch_gui: &'static str,
    pub tui_actions_header: &'static str,
    pub tui_platform: &'static str,
    pub tui_frontends_value: &'static str,
    pub tui_toolkit: &'static str,
    pub tui_renderer_local_note: &'static str,
    pub tui_quit_alias_note: &'static str,
    /// v0.9.93: the in-app SETUP page's footer — v0.9.95 re-cut it for the
    /// NOT-INSTALLED gate: the requirement columns, the shared choices and
    /// the Install / Live pair.
    pub tui_foot_setup: &'static str,
    /// v0.9.93: the dedicated INSTALL page's footer — the GUI install
    /// dialog's checkbox family as its own screen.
    pub tui_foot_install_page: &'static str,
    /// v0.9.93: the dedicated UNINSTALL page's footer — the GUI uninstall
    /// page's per-item checkboxes and the backup switch.
    pub tui_foot_uninstall_page: &'static str,
    pub tui_foot_about_main: &'static str,
    pub tui_collecting_tools: &'static str,
    pub tui_group_missing: &'static str,
    pub tui_group_available: &'static str,
    pub tui_frontends: &'static str,
    // Transient controller notes (single-{} patterns).
    pub tui_note_nothing_removed: &'static str,
    pub tui_note_clipboard: &'static str,
    pub tui_note_save_failed: &'static str,
    pub tui_version: &'static str,
    pub tui_results_title: &'static str,
    // Requirements bootstrap.
    pub req_class_must: &'static str,
    pub req_class_better: &'static str,
    pub req_class_optional: &'static str,
    pub req_scope_shared: &'static str,
    pub req_scope_gui: &'static str,
    pub req_scope_tui: &'static str,
    pub req_scope_feature: &'static str,
    pub tui_run: &'static str,
    pub tui_run_gui: &'static str,
    pub tui_run_tui: &'static str,
    pub tui_run_blocked: &'static str,
    pub tui_default_note: &'static str,
    pub tui_install_hint: &'static str,
    pub tui_foot_requirements: &'static str,
    pub tui_note_gui_blocked: &'static str,
    pub tui_note_tui_blocked: &'static str,
    // v0.9.68: the Library errors recovery screen (the launcher's
    // library-fallback landing page — see services::libprobe).
    pub tui_liberrors_title: &'static str,
    pub tui_liberrors_intro: &'static str,
    pub tui_liberrors_missing: &'static str,
    pub tui_liberrors_option_setup: &'static str,
    pub tui_liberrors_option_run_tui: &'static str,
    pub tui_liberrors_note_setup: &'static str,
    pub tui_liberrors_note_run_tui: &'static str,
    pub tui_liberrors_saved: &'static str,
    pub tui_liberrors_actions: &'static str,
    pub tui_foot_liberrors: &'static str,
    // Compact navigation-map tokens (the CTRL footer row).
    pub tui_nav_find: &'static str,
    pub tui_nav_showcase: &'static str,
    pub tui_nav_settings: &'static str,
    pub tui_nav_about: &'static str,
    // v0.9.88→v0.9.89: the tabs island — its own title (renamed from
    // `global shortcuts` to `tabs`) and the compact-width page
    // abbreviations («1 dashboard میشه 1 dash»).
    pub tui_nav_tabs: &'static str,
    /// v0.9.90: the per-page shortcut island's own title — «tab
    /// shortcuts» («به جای اسم صفحه بنویس tab shortcuts»).
    pub tui_tab_shortcuts: &'static str,
    pub tui_nav_set: &'static str,
    pub tui_nav_abt: &'static str,
}

impl Texts {
    // ── Persian digits ────────────────────────────────────────────────────

    /// Map ASCII digits to Persian digits (۰-۹) when the UI language is
    /// Persian; English returns the input unchanged. Everything user-visible
    /// that contains numbers flows through here so the whole interface uses
    /// Persian numerals.
    pub fn digits(&self, text: impl AsRef<str>) -> String {
        let text = text.as_ref();
        if self.lang == Language::En {
            return text.to_string();
        }
        const PERSIAN: [&str; 10] = ["۰", "۱", "۲", "۳", "۴", "۵", "۶", "۷", "۸", "۹"];
        let mut out = String::with_capacity(text.len());
        for ch in text.chars() {
            if ch.is_ascii_digit() {
                out.push_str(PERSIAN[(ch as u8 - b'0') as usize]);
            } else {
                out.push(ch);
            }
        }
        out
    }

    /// Localised rendering of any numeric value.
    pub fn num(&self, value: impl std::fmt::Display) -> String {
        self.digits(value.to_string())
    }

    /// Integer percentage with the locale's percent sign.
    pub fn percent(&self, value: f64) -> String {
        match self.lang {
            Language::En => format!("{value:.0}%"),
            Language::Fa => format!("{}٪", self.digits(format!("{value:.0}"))),
        }
    }

    /// Localised "N.N MB" volume.
    pub fn mb(&self, value: f64) -> String {
        self.decimal(value, 1, self.unit_mb, "MB")
    }

    /// v0.9.17: auto-scaled data volume for the usage measurements —
    /// plain bytes below one KiB, one decimal from KB upward.
    pub fn data_bytes(&self, bytes: u64) -> String {
        const KIB: f64 = 1024.0;
        let value = bytes as f64;
        if bytes < 1024 {
            return match self.lang {
                Language::En => format!("{bytes} B"),
                Language::Fa => format!("{} {}", self.num(bytes), self.unit_b),
            };
        }
        if value < KIB * KIB {
            return self.decimal(value / KIB, 1, self.unit_kb, "KB");
        }
        if value < KIB * KIB * KIB {
            return self.decimal(value / (KIB * KIB), 1, self.unit_mb, "MB");
        }
        self.decimal(value / (KIB * KIB * KIB), 2, self.unit_gb, "GB")
    }

    fn decimal(&self, value: f64, places: usize, fa_unit: &str, en_unit: &str) -> String {
        let text = match places {
            1 => format!("{value:.1}"),
            _ => format!("{value:.2}"),
        };
        match self.lang {
            Language::En => format!("{text} {en_unit}"),
            Language::Fa => format!("{} {}", self.digits(text.replace('.', "٫")), fa_unit),
        }
    }

    // ── Theme names ───────────────────────────────────────────────────────

    /// Localised theme display name (catalog names are English proper nouns).
    pub fn theme_name<'a>(&self, english_name: &'a str) -> &'a str {
        if self.lang == Language::En {
            return english_name;
        }
        match english_name {
            "Hanakage" => "سایهٔ گل",
            "Joyful Sea" => "دریای شاد",
            "Emerald Green" => "سبز زمرد",
            "Sunset Yellow" => "زرد غروب",
            "Clean White" => "سفید خالص",
            "Aqualume" => "درخشش آب",
            "Violet Purple" => "بنفش یاسی",
            "Coffee Brown" => "قهوه‌ای لاته",
            "Kōhaku" => "کهربا",
            "Matcha Garden" => "باغ ماتچا",
            "Midnight Tide" => "جزر و مد نیمه‌شب",
            "Momiji Ember" => "اخگر افرا",
            "Neon Shibuya" => "نئون شیبویا",
            "Wisteria Dream" => "رؤیای ویستریا",
            "Indigo Washi" => "کاغذ نیلی",
            "Jade Dynasty" => "سلطنت یشم",
            "Frostbite" => "سرمازدگی",
            "Cyberneon" => "سایبرنئون",
            // v0.9.44: the renamed theme (was "Anta Baka" / «آنتا باکا») —
            // same palette, new name.
            "Solar Fury" => "خشم خورشید",
            "Soulless Moon" => "ماه بی‌روح",
            "Calm Whisper" => "نجوای آرام",
            "Retro Bit" => "بیت رترو",
            "Wedding Rose" => "رز عروسی",
            "Galactic Silence" => "سکوت کهکشانی",
            _ => english_name,
        }
    }

    // ── Probe status badges ───────────────────────────────────────────────

    // ── Route classification (Traffic Watch) ───────────────────────────────

    // ── SSH server states and actions ─────────────────────────────────────

    // ── Diagnostics tool purposes ────────────────────────────────────────

    // ── v0.9.61: the diagnostics hover card ───────────────────────────────

    // ── System-mirrors notes ─────────────────────────────────────────────

    // ── Composed strings ──────────────────────────────────────────────────

    /// v0.4.3: "N item(s) removed" confirmation after an uninstaller run.
    /// v0.9.80: a run that BACKED UP the app files appends the backup
    /// note (below) instead of counting them as plain removals.
    pub fn uninstalled_count(&self, removed: usize) -> String {
        match self.language_hint() {
            Lang::Fa => format!("{} مورد پاک شد", self.num(removed)),
            Lang::En => format!(
                "{removed} item{} removed",
                if removed == 1 { "" } else { "s" }
            ),
        }
    }

    /// v0.9.80: "N file(s) moved to Desktop" — the backup run's own
    /// result note (the report's «اپی که نصب شده رو کات میکنه میزاره توی
    /// /Desktop به جای حذف کردن فایلش»).
    pub fn uninstall_backup_note(&self, moved: usize) -> String {
        match self.language_hint() {
            Lang::Fa => format!("{} فایل به دسکتاپ منتقل شد", self.num(moved)),
            Lang::En => format!(
                "{moved} file{} moved to Desktop",
                if moved == 1 { "" } else { "s" }
            ),
        }
    }

    /// v0.4.3: localised checkbox label for one uninstaller cleanup item.
    pub fn cleanup_item_label(&self, id: &str) -> &'static str {
        match id {
            "settings" => self.uninstall_item_settings,
            "data" => self.uninstall_item_data,
            "cache" => self.uninstall_item_cache,
            "suite" => self.uninstall_item_suite,
            "launcher" => self.uninstall_item_launcher,
            "icon" => self.uninstall_item_icon,
            "binary" => self.uninstall_item_binary,
            "desktop-shortcut" => self.uninstall_item_desktop_shortcut,
            "home-copy" => self.uninstall_item_home_copy,
            "path-command" => self.uninstall_item_path_command,
            _ => self.uninstall_item_settings,
        }
    }

    /// v0.5.3→v0.9.71: "Installed to {path}" note after a successful run;
    /// v0.9.71 appends the tidy-up line when the RUNNING copy went to
    /// the freedesktop trash.
    pub fn install_done_note(&self, path: &str, trashed: bool) -> String {
        match self.language_hint() {
            Lang::Fa => {
                let mut note = format!("در {} نصب شد", path);
                if trashed {
                    note.push_str(" · نسخهٔ در حال اجرا به سطل زباله رفت");
                }
                note
            }
            Lang::En => {
                let mut note = format!("Installed to {path}");
                if trashed {
                    note.push_str(" · the running copy went to the trash");
                }
                note
            }
        }
    }

    /// v0.9.71: the scheduled-check dropdown's rung labels — 0 = never
    /// ("هیچ‌وقت"), 1 = every day, N = "هر N روز" with localised digits.
    pub fn update_interval_option(&self, days: u64) -> String {
        match self.language_hint() {
            Lang::Fa => match days {
                0 => self.update_interval_never.to_string(),
                1 => self.update_interval_every_day.to_string(),
                _ => self
                    .update_interval_every_days
                    .replace("{days}", &self.num(days)),
            },
            Lang::En => match days {
                0 => self.update_interval_never.to_string(),
                1 => self.update_interval_every_day.to_string(),
                _ => self
                    .update_interval_every_days
                    .replace("{days}", &days.to_string()),
            },
        }
    }

    /// v0.9.63: the self-update popup's one question — the OLDER installed
    /// version against this running build's version, digits localised.
    pub fn update_prompt(&self, old: &str, new: &str) -> String {
        match self.language_hint() {
            Lang::Fa => format!(
                "نسخهٔ {} روی این سیستم نصب است؛ اجرای فعلی نسخهٔ {} است. نسخهٔ نصب‌شده به‌روزرسانی شود؟",
                self.digits(old),
                self.digits(new)
            ),
            Lang::En => format!(
                "Version {old} is installed on this computer; this run is version {new}. Update the installed copy?"
            ),
        }
    }

    /// v0.9.74: the LOCAL update offer's patch list — the REAL notes of
    /// every version strictly between the installed `old` one and this
    /// running `new` build, cut from the changelog bundled INTO the
    /// binary at build time. Every release ships its own changelog, so
    /// the list updates itself with the app (the field report: "بهتره هر
    /// بار که اپدیت میکنی اپ رو اون پیام اپدیت که مینویسه change log رو
    /// بنویسی"). Digits localise for Persian; an empty cut (a dev tree
    /// without sections in range) falls back to the static hand-cut list.
    /// v0.9.77: the cut is LANGUAGE-AWARE — the changelog's bilingual
    /// format (per-bullet `fa:`/`en:` markers, `fa | en` titles) answers
    /// each interface in its own words, so an English popup no longer
    /// shows Persian bullets.
    pub fn update_notes_between(&self, old: &str, new: &str) -> Vec<String> {
        let lines = crate::services::release_notes::changelog_notes(
            crate::services::release_notes::BUNDLED_CHANGELOG,
            old,
            new,
            self.lang,
        );
        // An empty range answers empty — the popup shows the question
        // without a notes block; no static hand-cut list ships anymore.
        // digits() localises for Persian and is a no-op for English.
        lines.iter().map(|line| self.digits(line)).collect()
    }

    /// v0.9.70: the version line under the check's clickable headline —
    /// WHICH version is available and that clicking downloads and installs.
    pub fn update_available_version(&self, version: &str) -> String {
        match self.language_hint() {
            Lang::Fa => format!(
                "نسخهٔ {} در دسترس است — برای دانلود و نصب، روی نوشتهٔ بالا کلیک کن",
                self.digits(version)
            ),
            Lang::En => format!(
                "Version {version} is available — click the line above to download and install it"
            ),
        }
    }

    /// v0.9.70: the remote offer's question — the ✓/✗ view opened from the
    /// Update button while a deferred release waits.
    pub fn update_remote_offer(&self, installed: &str, remote: &str) -> String {
        match self.language_hint() {
            Lang::Fa => format!(
                "نسخهٔ {} نصب است و نسخهٔ {} در دسترس است. به‌روزرسانی انجام شود؟",
                self.digits(installed),
                self.digits(remote)
            ),
            Lang::En => format!(
                "Version {installed} is installed; version {remote} is available. Update now?"
            ),
        }
    }

    /// v0.9.70: the download progress line — MB received of MB total,
    /// digits localised.
    pub fn update_progress_note(&self, received_bytes: u64, total_bytes: Option<u64>) -> String {
        let megabytes = |bytes: u64| format!("{:.1}", bytes as f64 / 1_048_576.0);
        match self.language_hint() {
            Lang::Fa => match total_bytes {
                Some(total) => format!(
                    "{} از {} مگابایت",
                    self.digits(megabytes(received_bytes)),
                    self.digits(megabytes(total))
                ),
                None => format!("{} مگابایت", self.digits(megabytes(received_bytes))),
            },
            Lang::En => match total_bytes {
                Some(total) => format!("{} of {} MB", megabytes(received_bytes), megabytes(total)),
                None => format!("{} MB", megabytes(received_bytes)),
            },
        }
    }

    /// v0.9.63→v0.9.64: the note after a successful update — new version
    /// in place of the old one, every desktop integration the run
    /// refreshed named in its own clause (a field report: "the update
    /// updates the .desktop file but not the desktop shortcut — and the
    /// add-to-path should be updated too, I think, so its execution never
    /// hits a problem": the flow ALREADY refreshes them wherever they
    /// exist, and the note now SAYS so, listing exactly what was
    /// rewritten), and the old file trashed.
    ///
    /// v0.9.74: `source_trashed` names the field report's own ask — after
    /// the ✓ the RUNNING copy (the file the update was offered FROM, e.g.
    /// the one in the Downloads folder) also went to the trash once the
    /// new build landed, exactly like the install dialog's own checkbox.
    pub fn update_done_note(
        &self,
        old: &str,
        new: &str,
        path: &str,
        shortcut_refreshed: bool,
        path_command_refreshed: bool,
        source_trashed: bool,
    ) -> String {
        let integrations: Vec<String> = match self.language_hint() {
            Lang::Fa => {
                let mut parts = vec!["راه‌انداز .desktop از نو ساخته شد".to_string()];
                if shortcut_refreshed {
                    parts.push("شورتکات دسکتاپ از نو نوشته شد".to_string());
                }
                if path_command_refreshed {
                    parts.push("فرمان sakura-starter به فایل جدید اشاره می‌کند".to_string());
                }
                parts
            }
            Lang::En => {
                let mut parts = vec!["the .desktop launcher was rebuilt".to_string()];
                if shortcut_refreshed {
                    parts.push("the desktop shortcut was refreshed".to_string());
                }
                if path_command_refreshed {
                    parts
                        .push("the sakura-starter command now points at the new file".to_string());
                }
                parts
            }
        };
        let integrations = integrations.join(", ");
        let source_clause = |trashed: bool| match self.language_hint() {
            Lang::Fa if trashed => "؛ نسخهٔ در حال اجرا هم به سطل زباله رفت",
            Lang::En if trashed => "; the running copy was moved to the trash too",
            _ => "",
        };
        match self.language_hint() {
            Lang::Fa => format!(
                "نسخهٔ {} به‌جای نسخهٔ {} در {} نصب شد؛ {}؛ نسخهٔ قدیمی به سطل زباله رفت{}.",
                self.digits(new),
                self.digits(old),
                path,
                integrations,
                source_clause(source_trashed)
            ),
            Lang::En => format!(
                "Version {new} replaced {old} at {path}; {integrations}; the old file was moved to the trash{}.",
                source_clause(source_trashed)
            ),
        }
    }

    /// v0.4.3: human byte size with localised digits (B / KB / MB / GB).
    pub fn byte_size(&self, bytes: u64) -> String {
        const KB: f64 = 1024.0;
        const MB: f64 = KB * KB;
        const GB: f64 = MB * KB;
        let value = bytes as f64;
        let (number, unit) = if value >= GB {
            (value / GB, "GB")
        } else if value >= MB {
            (value / MB, "MB")
        } else if value >= KB {
            (value / KB, "KB")
        } else {
            (value, "B")
        };
        let shown = if number >= 10.0 || unit == "B" {
            format!("{number:.0}")
        } else {
            format!("{number:.1}")
        };
        format!("{} {}", self.digits(shown), unit)
    }

    fn language_hint(&self) -> Lang {
        match self.lang {
            Language::Fa => Lang::Fa,
            Language::En => Lang::En,
        }
    }

    /// Shortcuts reference descriptions.
    pub fn shortcut_description(&self, action: &crate::shortcuts::ShortcutAction) -> &'static str {
        use crate::shortcuts::ShortcutAction as A;
        match (self.language_hint(), action) {
            (Lang::En, A::OpenSettings) => "Open the Settings page",
            (Lang::Fa, A::OpenSettings) => "رفتن به تنظیمات",
            (Lang::En, A::PreviousTheme) => "Switch to the previous theme",
            (Lang::Fa, A::PreviousTheme) => "تم قبلی",
            (Lang::En, A::NextTheme) => "Switch to the next theme",
            (Lang::Fa, A::NextTheme) => "تم بعدی",
            (Lang::En, A::ToggleAppearance) => "Toggle light/dark appearance",
            (Lang::Fa, A::ToggleAppearance) => "تغییر حالت روشن/تاریک",
            (Lang::En, A::ToggleLanguage) => "Switch the interface language",
            (Lang::Fa, A::ToggleLanguage) => "تعویض زبان رابط",
            (Lang::En, A::Escape) => {
                "Close the finding menu, menus and dialogs; cancel a running speed test"
            }
            (Lang::Fa, A::Escape) => "بستن جستجو، منو و دیالوگ؛ لغو تست سرعت در حال اجرا",
            (Lang::En, A::OpenSearch) => {
                "Open the finding menu (pages, settings, targets, mirrors, processes)"
            }
            (Lang::Fa, A::OpenSearch) => {
                "باز کردن منوی جستجو (صفحه‌ها، تنظیمات، هدف‌ها، میرورها، پروسه‌ها)"
            }
            (Lang::En, A::QuitApplication) => "Quit Sakura Starter safely",
            (Lang::Fa, A::QuitApplication) => "خروج ایمن از برنامه",
            (Lang::En, A::OpenAbout) => "Open the About page",
            (Lang::Fa, A::OpenAbout) => "رفتن به صفحهٔ درباره",
            (Lang::En, A::SwitchInterface) => {
                "Switch to the other frontend and make it the default for future launches"
            }
            (Lang::Fa, A::SwitchInterface) => {
                "رفتن به رابط دیگر و ثبت آن به‌عنوان پیش‌فرض اجراهای بعدی"
            }
            (Lang::En, A::Paste) => "Paste into the focused editable field",
            (Lang::Fa, A::Paste) => "چسباندن در فیلد قابل‌ویرایش فعال",
            (Lang::En, A::ListUp) => "Move the row selection up",
            (Lang::Fa, A::ListUp) => "رفتن به سطر بالاتر",
            (Lang::En, A::ListDown) => "Move the row selection down",
            (Lang::Fa, A::ListDown) => "رفتن به سطر پایین‌تر",
            (Lang::En, A::OpenSelected) => "Open the details of the selected row",
            (Lang::Fa, A::OpenSelected) => "باز کردن جزئیات سطر انتخاب‌شده",
            (Lang::En, A::CopyRowAddress) => "Copy the address of the selected row",
            (Lang::Fa, A::CopyRowAddress) => "کپی آدرس سطر انتخاب‌شده",
            (Lang::En, A::OpenRowMenu) => "Open the context menu of the selected row",
            (Lang::Fa, A::OpenRowMenu) => "باز کردن منوی سطر انتخاب‌شده",
            (_, A::NavigatePage { .. }) => "",
        }
    }
}

#[derive(Clone, Copy)]
enum Lang {
    En,
    Fa,
}

/// v0.5.3: glyph printed on one PHYSICAL key for the active language's
/// keyboard layout. Shortcuts bind to `KeyboardEvent.code` (layout
/// independent), and this table renders the label from the same code so each
/// language shows its own key cap: EN "Ctrl+F", FA "کنترل + ب". A new
/// language only adds its modifier word and its glyph table — no binding is
/// ever defined per language.
///
/// Persian glyphs follow the standard ISIRI 9147 layout base layer.
pub fn physical_key_glyph(code: &str, lang: Language) -> String {
    let fa = matches!(lang, Language::Fa);
    // Symbol / function / navigation keys render the same in every language.
    let universal = match code {
        "ArrowUp" => Some("↑"),
        "ArrowDown" => Some("↓"),
        "ArrowLeft" => Some("←"),
        "ArrowRight" => Some("→"),
        "Enter" => Some("Enter"),
        "Escape" => Some("Esc"),
        "Space" => Some(if fa { "اسپیس" } else { "Space" }),
        "ContextMenu" => Some(if fa { "منو" } else { "Menu" }),
        "Comma" => Some(if fa { "و" } else { "," }),
        "Period" => Some("."),
        "Slash" => Some("/"),
        "BracketLeft" => Some("["),
        "BracketRight" => Some("]"),
        "Semicolon" => Some(";"),
        "Quote" => Some("'"),
        "Backquote" => Some("`"),
        "Minus" => Some("-"),
        "Equal" => Some("="),
        _ => None,
    };
    if let Some(glyph) = universal {
        return glyph.to_string();
    }
    // Digits render as Persian numerals.
    if let Some(digit) = code.strip_prefix("Digit") {
        let persian = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'];
        let shown: String = digit
            .chars()
            .map(|ch| {
                persian
                    .get(ch.to_digit(10).unwrap_or(0) as usize)
                    .copied()
                    .unwrap_or(ch)
            })
            .collect();
        return if fa { shown } else { digit.to_string() };
    }
    // F-row keys stay Latin.
    if code.starts_with('F') && code.len() <= 3 {
        return code.to_string();
    }
    // Letter keys: the Persian base-layer glyph for the same physical key.
    if let Some(letter) = code.strip_prefix("Key") {
        if fa {
            let glyph = match letter {
                "Q" => "ض",
                "W" => "ص",
                "E" => "ث",
                "R" => "ق",
                "T" => "ف",
                "Y" => "غ",
                "U" => "ع",
                "I" => "ه",
                "O" => "خ",
                "P" => "ح",
                "A" => "ش",
                "S" => "س",
                "D" => "ی",
                "F" => "ب",
                "G" => "ل",
                "H" => "ا",
                "J" => "ت",
                "K" => "ن",
                "L" => "م",
                "Z" => "ظ",
                "X" => "ط",
                "C" => "ز",
                "V" => "ر",
                "B" => "ذ",
                "N" => "د",
                "M" => "پ",
                _ => return letter.to_string(),
            };
            return glyph.to_string();
        }
        return letter.to_string();
    }
    // Unknown codes pass through unchanged.
    code.to_string()
}

pub const EN: Texts = Texts {
    lang: Language::En,
    product_name: "Sakura Starter",
    nav_showcase: "Showcase",
    nav_settings: "Settings",
    nav_shortcuts: "Shortcuts",
    nav_about: "About",

    test: "Test",
    cancel: "Cancel",
    confirm: "Confirm",
    copy: "Copy",
    close: "Close",



    vpn_status_unsupported: "Unsupported",

    offline: "offline",
    section_sites: "SITES",



    process: "Process",
    local: "Local",
    destination: "Destination",
    interface: "Interface",



    category_appearance: "Personalization",
    default_interface_label: "Default interface",
    theme_surfaces: "Theme and surfaces",
    typography: "Font & language",
    language_label: "Language",
    theme_label: "Theme",
    mode_label: "Mode",
    density_label: "UI density",
    font_size_label: "Font size",
    line_height_label: "Line height",
    use_native_title_bars: "Native window controls",
    control_style_label: "Control style",
    material_style_label: "Material style",
    opt_material_default: "Default",
    opt_material_aero: "Aero",
    opt_material_aqua: "Aqua",
    animation_label: "Animations",
    reduced_motion: "Reduce motion",
    reduced_motion_detail: "Dropdowns, the sidebar slide and button motion turn instant",
    animation_level_label: "Animation level",
    sidebar_waterfall_label: "Sidebar backdrop",
    sidebar_waterfall_detail: "The drifting animation inside the sidebar island",
    content_waterfall_label: "Content backdrop",
    content_waterfall_detail: "The drifting animation behind the content page",
    // v0.9.62: the background-animation family picker — renamed off
    // "waterfall" (a field report), the Bubble family renamed OCEAN.
    waterfall_animation_label: "Background animation",
    opt_waterfall_flower: "Flower",
    opt_waterfall_bubble: "Ocean",
    opt_waterfall_blink: "Blink",
    opt_waterfall_rain: "Rain",
    opt_waterfall_snow: "Snow",
    state_on: "on",
    state_off: "off",
    save_failed: "Could not save settings",

    requirements: "Requirements",
    setup_island: "Setup",
    setup_start: "Start",
    setup_action_live: "Live",
    setup_interface_gui: "GUI",
    setup_interface_tui: "TUI",
    available: "AVAILABLE",
    missing: "MISSING",
    info: "Info",
    app_version: "Application version",
    operating_system: "Operating system",
    architecture: "Architecture",
    gui_toolkit: "GUI toolkit",
    display_backend: "Display backend preference",
    distribution: "Distribution",
    open_shortcuts: "Open shortcuts",
    open_uninstall: "Uninstall",
    nav_uninstall: "Uninstall",
    uninstall_clean: "Clean selected",
    uninstall_farewell: "Sad to see you go — come back soon.",
    uninstall_missing: "already gone",
    // v0.9.80: the restyled page's sections + the backup checkbox.
    uninstall_section_items: "Removable items",
    uninstall_section_backup: "Backup",
    uninstall_backup_label: "Backup this version",
    uninstall_item_settings: "Settings (providers, keys, preferences)",
    uninstall_item_data: "Data (logs, speed-test lists, SSH history)",
    uninstall_item_cache: "Cache",
    uninstall_item_launcher: "Application launcher (.desktop)",
    uninstall_item_icon: "Launcher icon",
    uninstall_item_suite: "SakuraSuit suite folders (config + data + cache)",
    uninstall_item_binary: "The application file itself",
    uninstall_item_desktop_shortcut: "Desktop shortcut",
    uninstall_item_home_copy: "AppImage copy in the home folder (~/Applications or ~/AppImages)",
    uninstall_item_path_command: "Terminal command (~/.local/bin/sakura-starter)",

    // v0.5.3: Install flow (About page).
    open_install: "Install",
    switch_to_tui: "Switch to TUI",
    install_title: "Install Sakura Starter",
    install_option_home: "Copy the application into your home folder",
    install_option_entry: "Add to launcher",
    install_option_desktop: "Put a shortcut on the desktop",
    install_option_path: "Add to PATH — run the terminal version with sakura-starter",
    install_apps_folder: "~/Applications",
    install_appimages_folder: "~/AppImages",
    install_confirm: "Install",
    install_cancel: "Cancel",
    install_nothing_selected: "Pick at least one option first.",
    install_needs_appimage: "Installing needs the AppImage build — copy it into a home folder first.",
    install_location_label: "Application folder",

    // v0.9.63: self-update popup.
    update_title: "Update the installed version",
    update_confirm: "Update",
    update_decline: "No",
    update_busy: "Updating…",
    update_close: "Close",
    update_failed: "The update could not run.",
    update_notes_heading: "What's new",

    // v0.9.70: the update center.
    about_button_installed: "Installed",
    about_button_update: "Update",
    update_check_title: "Check for updates",
    update_check_looking: "Looking for an update…",
    update_available_headline: "An update is available",
    update_check_uptodate: "You are up to date — no newer release was found.",
    update_check_no_releases: "No release has been published on GitHub yet.",
    update_check_not_configured: "The update source is not configured for this product yet.",
    // v0.2.0: the Showcase — one live sample of every shared element.
    show_intro: "One live sample of every shared element — build the product's pages from these.",
    show_foot: "↑/↓ select ~ ←/→ adjust ~ Enter try ~ Esc back",
    show_island: "Island & title bar",
    show_button: "Button",
    show_toggle: "Toggle",
    show_slider: "Slider",
    show_input: "Input box",
    show_select: "Dropdown",
    show_stepper: "Stepper",
    show_progress: "Progress",
    show_dialog: "Dialog",
    show_pressed: "pressed!",
    show_input_placeholder: "type here…",
    show_opt_one: "First option",
    show_opt_two: "Second option",
    show_opt_three: "Third option",
    // v0.2.0: the Sound island.
    sound_island: "Sound",
    sound_volume_label: "Volume",
    sound_volume_unit: "%",
    sound_click_label: "Click sounds",
    sound_completion_label: "Task-finished sounds",
    sound_notify_label: "System notifications",
    sound_notify_summary: "A background task finished",
    sound_notify_update: "The update finished installing",
    sound_notify_update_found: "A newer release was found",
    sound_customize_button: "Customize sound",
    sound_customize_back: "Back",
    sound_customize_preview: "Preview",
    sound_customize_custom: "Custom",
    sound_customize_reset: "Default",
    sound_event_click: "Click",
    sound_event_toggle_on: "Toggle on",
    sound_event_toggle_off: "Toggle off",
    sound_event_notify: "Notification",
    sound_event_update_installed: "Update installed",
    sound_event_update_available: "Update found",
    frontends_label: "Interfaces",
    update_check_failed: "The update check failed.",
    update_remote_notes_heading: "What changes",
    update_download_busy: "Downloading the update…",
    update_install_busy: "Installing the update…",
    update_check_source: "asking GitHub · cherryCTL/SakuraSmollApps",

    // v0.9.71: the install dialog's second bloom.
    install_subtitle: "Choose what the install creates on this computer",
    install_section_location: "Where the app lands",
    install_section_integration: "Desktop integration",
    install_section_updates: "Keep updated",
    install_choose_folder: "Choose installation folder…",
    install_option_trash_source: "Move the running copy to the trash after installing",
    update_interval_label: "Look for updates",
    update_interval_caption: "at startup · GitHub releases",
    update_interval_never: "Never",
    update_interval_every_day: "Every day",
    update_interval_every_days: "Every {days} days",


    registered_shortcuts: "Registered shortcuts",
    shortcuts_macos_note: "On macOS the Ctrl (⌃) modifier is replaced by ⌘. Standard text-editing chords like Ctrl+C / Ctrl+V are always left to the focused field; Ctrl+C copies a row address only when a row is selected, otherwise the browser's normal copy runs. Keys follow the physical layout, so the labels match what is printed on your keyboard in each language.",

    search_and_filter: "Search and filter",
    search_placeholder: "find",
    search_placeholder_active: "finding…",
    search_no_results: "Nothing matches",
    search_no_results_detail: "Try another word — pages, settings, targets, mirrors, processes and glossary terms are searched.",
    search_kind_page: "PAGE",


    brand_name: "Sakura Starter",
    window_title: "Sakura Starter",
    ui_scale_label: "UI scale",
    tooltip_minimise: "Minimise",
    tooltip_maximise: "Maximise",
    tooltip_restore: "Restore",
    tooltip_close: "Close",
    tooltip_search: "Open find",
    window_drag_hint: "Drag to move the window",
    sidebar_collapse: "Hide the sidebar",
    sidebar_expand: "Show the sidebar",


    value_na: "N/A",


    path: "Path",


    opt_dark: "dark",
    opt_light: "light",
    opt_system: "system (follows the desktop)",
    opt_compact: "Compact",
    opt_normal: "Normal",
    opt_comfortable: "Comfortable",
    opt_control_normal: "Normal",
    opt_control_classic: "Classic",
    opt_control_traffic: "Traffic light",
    opt_font_system: "System",
    opt_anim_full: "Full",
    opt_anim_half: "Half",
    opt_anim_minimum: "Minimum",
    opt_anim_off: "Off",

    unit_px: "px",
    unit_mb: "MB",
    unit_b: "B",
    unit_kb: "KB",
    unit_gb: "GB",

    distribution_portable: "Portable (AppImage-ready, nothing installed)",



    tui_internet: "Internet",
    tui_unknown: "UNKNOWN",
    tui_terminal_background: "Terminal background",
    tui_ascii_mode: "ASCII mode",
    tui_opt_on: "on",
    tui_opt_off: "off",
    tui_opt_custom: "custom",
    tui_opt_default: "default",
    tui_foot_settings: "Tab section   Up/Down select   Left/Right change   Enter edit/toggle   Esc back",
    tui_prompt_edit: "Edit:",
    tui_foot_find: "Type to search   ←/→ kind   Space toggle   Up/Down select   Enter open   Esc close",
    tui_foot_glossary: "q / Esc: back",
    tui_find_title: "Find",
    tui_more_notes: "... and {} more",
    tui_switch_gui: "Switch to GUI",
    tui_actions_header: "ACTIONS",
    tui_platform: "Platform",
    tui_frontends_value: "GUI + TUI from one shared Rust core",
    tui_toolkit: "Toolkit",
    tui_renderer_local_note: "Renderer-local: arrows/Enter select rows; Tab switches panels; Space pauses; +/- change the interval; p toggles privacy.",
    tui_quit_alias_note: "Quit Sakura Starter safely (terminal quick-quit alias of Ctrl+Q)",
    tui_foot_setup: "Up/Down rows   Left/Right/Space/Enter change   Enter runs the armed action   Esc skip",
    tui_foot_install_page: "Up/Down rows   Space/Enter toggle   Left/Right change   Esc back",
    tui_foot_uninstall_page: "Up/Down rows   Space/Enter select   b backup   Left/Right change   Esc back",
    tui_foot_about_main: "Up/Down/Left/Right select   Enter open   u update   Esc back",
    tui_collecting_tools: "collecting the tool manifest... (r rechecks)",
    tui_group_missing: "MISSING",
    tui_group_available: "AVAILABLE",
    tui_frontends: "Frontends",
    tui_note_nothing_removed: "Nothing to remove.",
    tui_note_clipboard: "clipboard unavailable: {}",
    tui_note_save_failed: "settings save failed: {}",
    tui_version: "Version",
    tui_results_title: "Results",
    req_class_must: "MUST BE INSTALLED",
    req_class_better: "BETTER TO INSTALL",
    req_class_optional: "OPTIONAL",
    req_scope_shared: "Shared",
    req_scope_gui: "GUI",
    req_scope_tui: "TUI",
    req_scope_feature: "Feature",
    tui_run: "RUN",
    tui_run_gui: "Run GUI",
    tui_run_tui: "Run TUI",
    tui_run_blocked: "A Run action stays disabled until its mandatory requirements pass.",
    tui_default_note: "The default interface changes only with F1 or on the About page.",
    tui_install_hint: "- install: {}",
    tui_foot_requirements: "Up/Down select   Left/Right change   Enter activate   Esc close",
    tui_note_gui_blocked: "GUI unavailable - missing: {}. Install it and reopen the app.",
    tui_note_tui_blocked: "TUI unavailable - missing: {}. Install it and reopen the app.",
    tui_liberrors_title: "Library errors",
    tui_liberrors_intro: "The graphical interface cannot start - these libraries resolve nowhere (neither the app's own bundle nor this system):",
    tui_liberrors_missing: "MISSING LIBRARIES",
    tui_liberrors_option_setup: "Open setup in the terminal interface",
    tui_liberrors_option_run_tui: "Use the terminal interface from now on",
    tui_liberrors_note_setup: "Setup lists every requirement with its install command; complete it, then run either interface.",
    tui_liberrors_note_run_tui: "Saves the terminal interface as the default and opens it right away.",
    tui_liberrors_saved: "The terminal interface is now the default. Use F1 or the About page to switch back later.",
    tui_liberrors_actions: "RECOVERY",
    tui_foot_liberrors: "Up/Down select   Enter activate   Esc close",
    tui_nav_find: "find",
    tui_nav_showcase: "show",
    tui_nav_settings: "settings",
    tui_nav_about: "about",
    tui_nav_tabs: "tabs",
    tui_tab_shortcuts: "tab shortcuts",
    tui_nav_set: "set",
    tui_nav_abt: "abt",
};

pub const FA: Texts = Texts {
    lang: Language::Fa,
    // The terminal-facing product name. Written with the ZWNJ as proper
    // Persian orthography demands; the TUI's intake (`Ln::push`) renders it
    // as «پایهٔ ساکورا» — see rtl.rs for why the mark never reaches the
    // cells. The GUI renders the raw catalogue string with full shaping.
    product_name: "پایهٔ ساکورا",
    nav_showcase: "ویترین",
    nav_settings: "تنظیمات",
    nav_shortcuts: "میانبرها",
    nav_about: "درباره",

    test: "تست",
    cancel: "لغو",
    confirm: "تأیید",
    copy: "کپی",
    close: "بستن",



    vpn_status_unsupported: "پشتیبانی‌نشده",

    offline: "آفلاین",
    section_sites: "سایت‌ها",



    process: "برنامه",
    local: "محلی",
    destination: "مقصد",
    interface: "اینترفیس",



    category_appearance: "شخصی‌سازی",
    default_interface_label: "رابط پیش‌فرض",
    theme_surfaces: "تم و رنگ‌ها",
    typography: "فونت و زبان",
    language_label: "زبان",
    theme_label: "تم",
    mode_label: "حالت",
    density_label: "تراکم UI",
    font_size_label: "اندازه فونت",
    line_height_label: "ارتفاع خط",
    use_native_title_bars: "کنترل‌های بومی پنجره",
    control_style_label: "سبک کنترل‌ها",
    material_style_label: "سبک متریال",
    opt_material_default: "پیش‌فرض",
    opt_material_aero: "آئرو",
    opt_material_aqua: "آکوا",
    animation_label: "انیمیشن‌ها",
    reduced_motion: "کاهش حرکت",
    reduced_motion_detail: "دراپ‌داون‌ها، اسلایدِ سایدبار و حرکتِ دکمه‌ها بی‌درنگ می‌شوند",
    animation_level_label: "شدت انیمیشن",
    sidebar_waterfall_label: "پس‌زمینهٔ سایدبار",
    sidebar_waterfall_detail: "انیمیشنِ شناورِ داخلِ جزیرهٔ سایدبار",
    content_waterfall_label: "پس‌زمینهٔ محتوا",
    content_waterfall_detail: "انیمیشنِ شناورِ پشتِ صفحهٔ محتوا",
    // v0.9.62: انیمیشنِ پس‌زمینه — گلبرگ / اقیانوس / چشمک.
    waterfall_animation_label: "انیمیشنِ پس‌زمینه",
    opt_waterfall_flower: "گلبرگ",
    opt_waterfall_bubble: "اقیانوس",
    opt_waterfall_blink: "چشمک",
    opt_waterfall_rain: "باران",
    opt_waterfall_snow: "برف",
    state_on: "روشن",
    state_off: "خاموش",
    save_failed: "ذخیرهٔ تنظیمات نشد",

    requirements: "پیش‌نیازها",
    setup_island: "راه‌اندازی",
    setup_start: "شروع",
    setup_action_live: "لایو",
    setup_interface_gui: "رابط گرافیکی",
    setup_interface_tui: "رابط ترمینال",
    available: "موجود",
    missing: "نصب نیست",
    info: "اطلاعات",
    app_version: "نسخه برنامه",
    operating_system: "سیستم‌عامل",
    architecture: "معماری",
    gui_toolkit: "تولکیت GUI",
    display_backend: "بک‌اند نمایش",
    distribution: "توزیع",
    open_shortcuts: "میانبرها",
    open_uninstall: "حذف برنامه",
    nav_uninstall: "حذف برنامه",
    uninstall_clean: "پاک کردن انتخاب‌شده‌ها",
    uninstall_farewell: "از رفتنت ناراحت شدم، زود برگرد.",
    uninstall_missing: "وجود ندارد",
    // v0.9.80: بخش‌بندی صفحهٔ حذف + گذینهٔ بکاپ.
    uninstall_section_items: "اقلام قابل حذف",
    uninstall_section_backup: "بکاپ",
    uninstall_backup_label: "بکاپ این نسخه",
    uninstall_item_settings: "تنظیمات و پیکربندی",
    uninstall_item_data: "داده‌های برنامه",
    uninstall_item_cache: "کش",
    uninstall_item_launcher: "راه‌انداز برنامه (.desktop)",
    uninstall_item_icon: "آیکون راه‌انداز",
    uninstall_item_suite: "پوشه‌های SakuraSuit (کل سوئیت)",
    uninstall_item_binary: "فایل برنامه",
    uninstall_item_desktop_shortcut: "میان‌بر دسکتاپ",
    uninstall_item_home_copy: "کپی AppImage در پوشهٔ خانه (~/Applications یا ~/AppImages)",
    uninstall_item_path_command: "فرمان ترمینال (~/.local/bin/sakura-starter)",

    // v0.5.3: نصب برنامه (صفحهٔ درباره).
    open_install: "نصب",
    switch_to_tui: "رفتن به رابط ترمینال",
    install_title: "نصب پایهٔ ساکورا",
    install_option_home: "کپی برنامه داخل پوشهٔ خانه",
    install_option_entry: "اضافه کردن به لانچر",
    install_option_desktop: "گذاشتن میان‌بر روی دسکتاپ",
    install_option_path: "افزودن به PATH — اجرای نسخهٔ ترمینالی با فرمان sakura-starter",
    install_apps_folder: "~/Applications",
    install_appimages_folder: "~/AppImages",
    install_confirm: "نصب",
    install_cancel: "لغو",
    install_nothing_selected: "حداقل یک گزینه را انتخاب کن.",
    install_needs_appimage: "نصب نسخهٔ AppImage ممکن است — اول آن را داخل پوشهٔ خانه کپی کن.",
    install_location_label: "پوشهٔ برنامه",

    // v0.9.63: پاپ‌آپ به‌روزرسانی.
    update_title: "به‌روزرسانی نسخهٔ نصب‌شده",
    update_confirm: "به‌روزرسانی",
    update_decline: "نه",
    update_busy: "در حال به‌روزرسانی…",
    update_close: "بستن",
    update_failed: "به‌روزرسانی انجام نشد.",
    update_notes_heading: "تازه‌های این نسخه",

    // v0.9.70: مرکز به‌روزرسانی.
    about_button_installed: "نصب‌شده",
    about_button_update: "به‌روزرسانی",
    update_check_title: "بررسی به‌روزرسانی",
    update_check_looking: "در حال جستجوی به‌روزرسانی…",
    update_available_headline: "یک به‌روزرسانی در دسترس است",
    update_check_uptodate: "به‌روز هستید — نسخهٔ جدیدتری پیدا نشد.",
    update_check_no_releases: "هنوز هیچ نسخه‌ای روی GitHub منتشر نشده است.",
    update_check_not_configured: "منبع به‌روزرسانی برای این محصول هنوز پیکربندی نشده است.",
    // v0.2.0: نمایشگاه — یک نمونهٔ زنده از هر المان مشترک.
    show_intro: "یک نمونهٔ زنده از هر المان مشترک — صفحه‌های محصول را از همین‌ها بسازید.",
    show_foot: "↑/↓ انتخاب ~ ←/→ تنظیم ~ Enter امتحان ~ Esc برگشت",
    show_island: "جزیره و نوار عنوان",
    show_button: "دکمه",
    show_toggle: "کلید",
    show_slider: "اسلایدر",
    show_input: "جعبه ورودی",
    show_select: "دراپ‌داون",
    show_stepper: "استپر",
    show_progress: "پیشرفت",
    show_dialog: "دیالوگ",
    show_pressed: "کلیک شد!",
    show_input_placeholder: "اینجا بنویسید…",
    show_opt_one: "گزینهٔ اول",
    show_opt_two: "گزینهٔ دوم",
    show_opt_three: "گزینهٔ سوم",
    // v0.2.0: جزیرهٔ صدا.
    sound_island: "صدا",
    sound_volume_label: "بلندی صدا",
    sound_volume_unit: "درصد",
    sound_click_label: "صدای کلیک",
    sound_completion_label: "صدای تمام‌شدن کار",
    sound_notify_label: "نوتفیکیشن سیستم",
    sound_notify_summary: "یک کارِ پس‌زمینه تمام شد",
    sound_notify_update: "نصبِ بروزرسانی تمام شد",
    sound_notify_update_found: "یک نسخهٔ جدیدتر پیدا شد",
    sound_customize_button: "کاستومایز صدا",
    sound_customize_back: "برگشت",
    sound_customize_preview: "پخش",
    sound_customize_custom: "کاستوم",
    sound_customize_reset: "پیش‌فرض",
    sound_event_click: "کلیک",
    sound_event_toggle_on: "روشن‌شدن کلید",
    sound_event_toggle_off: "خاموش‌شدن کلید",
    sound_event_notify: "نوتفیکیشن",
    sound_event_update_installed: "نصب‌شدن بروزرسانی",
    sound_event_update_available: "پیدا‌شدن بروزرسانی",
    frontends_label: "رابط‌ها",
    update_check_failed: "بررسی به‌روزرسانی انجام نشد.",
    update_remote_notes_heading: "چه چیزهایی عوض می‌شود",
    update_download_busy: "در حال دانلود به‌روزرسانی…",
    update_install_busy: "در حال نصب به‌روزرسانی…",
    update_check_source: "پرس‌وجو از گیتهاب · cherryCTL/SakuraSmollApps",

    // v0.9.71: شکوفایی دومِ دیالوگِ نصب.
    install_subtitle: "انتخاب کن نصب چه چیزهایی روی این سیستم بسازد",
    install_section_location: "برنامه کجا نصب شود",
    install_section_integration: "یکپارچه‌سازی با دسکتاپ",
    install_section_updates: "به‌روز نگه‌داشتن",
    install_choose_folder: "انتخاب پوشهٔ نصب…",
    install_option_trash_source: "بعد از نصب، نسخهٔ در حال اجرا را به سطل زباله بینداز",
    update_interval_label: "بررسی نسخهٔ جدید",
    update_interval_caption: "در شروع برنامه · ریلیزهای گیتهاب",
    update_interval_never: "هیچ‌وقت",
    update_interval_every_day: "هر روز",
    update_interval_every_days: "هر {days} روز",


    registered_shortcuts: "میانبرهای ثبت‌شده",
    shortcuts_macos_note: "در مک، ⌘ جای Ctrl را می‌گیرد. میانبرهای معمول ویرایش مثل Ctrl+C/V برای فیلد فعال می‌مانند؛ Ctrl+C فقط وقتی سطری انتخاب شده آدرسش را کپی می‌کند. کلیدها از چیدمان فیزیکی خوانده می‌شوند، پس برچسب هر زبان با حرف روی همان کلید کیبورد خودت نشان داده می‌شود.",

    search_and_filter: "جستجو و فیلتر",
    search_placeholder: "جستجو",
    search_placeholder_active: "در حال جستجو…",
    search_no_results: "چیزی پیدا نشد",
    search_no_results_detail: "کلمهٔ دیگری را امتحان کنید — صفحه‌ها، تنظیمات، هدف‌ها، میرورها، پروسه‌ها و واژه‌های راهنما جستجو می‌شوند.",
    search_kind_page: "صفحه",


    brand_name: "پایهٔ ساکورا",
    window_title: "پایهٔ ساکورا",
    ui_scale_label: "مقیاس رابط",
    tooltip_minimise: "کمینه‌کردن",
    tooltip_maximise: "بیشینه‌کردن",
    tooltip_restore: "بازگردانی",
    tooltip_close: "بستن",
    tooltip_search: "باز کردن یافتن",
    window_drag_hint: "برای جابه‌جایی پنجره بکشید",
    sidebar_collapse: "جمع کردن نوار کناری",
    sidebar_expand: "نمایش نوار کناری",


    value_na: "—",


    path: "مسیر",


    opt_dark: "تاریک",
    opt_light: "روشن",
    opt_system: "سیستم (همانند دسکتاپ)",
    opt_compact: "فشرده",
    opt_normal: "معمولی",
    opt_comfortable: "راحت",
    opt_control_normal: "نرمال",
    opt_control_classic: "کلاسیک",
    opt_control_traffic: "ترافیک لایت",
    opt_font_system: "سیستمی",
    opt_anim_full: "کامل",
    opt_anim_half: "نیمه",
    opt_anim_minimum: "حداقلی",
    opt_anim_off: "خاموش",

    unit_px: "پیکسل",
    unit_mb: "مگابایت",
    unit_b: "بایت",
    unit_kb: "کیلوبایت",
    unit_gb: "گیگابایت",

    distribution_portable: "قابل‌حمل (آمادهٔ AppImage؛ چیزی نصب نمی‌شود)",



    tui_internet: "اینترنت",
    tui_unknown: "نامشخص",
    tui_terminal_background: "پس‌زمینهٔ ترمینال",
    tui_ascii_mode: "حالت ASCII",
    tui_opt_on: "روشن",
    tui_opt_off: "خاموش",
    tui_opt_custom: "سفارشی",
    tui_opt_default: "پیش‌فرض",
    tui_foot_settings: "Tab بخش · ↑/↓ انتخاب · ←/→ تغییر · Enter ویرایش · Esc بازگشت",
    tui_prompt_edit: "ویرایش:",
    tui_foot_find: "برای صافی بنویسید · ←/→ نوع · Space روشن/خاموش · ↑/↓ انتخاب · Enter باز کردن · Esc بازگشت",
    tui_foot_glossary: "q / Esc بازگشت",
    tui_find_title: "جستجو",
    tui_more_notes: "… و {} مورد دیگر",
    tui_switch_gui: "رفتن به GUI",
    tui_actions_header: "اقدام‌ها",
    tui_platform: "پلتفرم",
    tui_frontends_value: "GUI و TUI از یک هستهٔ مشترک Rust",
    tui_toolkit: "تولکیت",
    tui_renderer_local_note: "محلی راستر: جهت‌نماها/Enter انتخاب ردیفها؛ Tab جابه‌جایی پنل‌ها؛ Space مکوف؛ +/- تغییر بازه؛ p حریم خصوصی.",
    tui_quit_alias_note: "خروج امن از Sakura Starter (معادل ترمینالی سریع Ctrl+Q)",
    tui_foot_setup: "↑/↓ ردیف‌ها · ←/→/Space/Enter تغییر · Enter دکمهٔ فعال را اجرا می‌کند · Esc رد شدن",
    tui_foot_install_page: "↑/↓ ردیف‌ها · Space/Enter روشن/خاموش · ←/→ تغییر · Esc بازگشت",
    tui_foot_uninstall_page: "↑/↓ ردیف‌ها · Space/Enter انتخاب · b بکاپ · ←/→ تغییر · Esc بازگشت",
    tui_foot_about_main: "↑/↓/←/→ انتخاب · Enter باز کردن · u بروزرسانی · Esc بازگشت",
    tui_collecting_tools: "در حال جمع‌آوری فهرست ابزارها… (r بررسی می‌کند)",
    tui_group_missing: "مفقود",
    tui_group_available: "در دسترس",
    tui_frontends: "رابط‌ها",
    tui_note_nothing_removed: "چیزی برای حذف نیست.",
    tui_note_clipboard: "دسترسی به کلیپ‌بورد ممکن نیست: {}",
    tui_note_save_failed: "ذخیرهٔ تنظیمات ناموفق بود: {}",
    tui_version: "نسخه",
    tui_results_title: "نتایج",
    req_class_must: "باید نصب باشد",
    req_class_better: "بهتر است نصب باشد",
    req_class_optional: "اختیاری",
    req_scope_shared: "مشترک",
    req_scope_gui: "GUI",
    req_scope_tui: "TUI",
    req_scope_feature: "ویژگی",
    tui_run: "اجرا",
    tui_run_gui: "اجرای رابط گرافیکی",
    tui_run_tui: "اجرای رابط ترمینال",
    tui_run_blocked: "تا وقتی نیازهای اجباری برآورده نشوند، دکمهٔ اجرا فعال نمی‌شود.",
    tui_default_note: "رابط پیش‌فرض فقط با F1 یا از صفحهٔ درباره تغییر می‌کند.",
    tui_install_hint: "— نصب: {}",
    tui_foot_requirements: "↑/↓ انتخاب · ←/→ تغییر · Enter اجرا · Esc بستن",
    tui_note_gui_blocked: "رابط گرافیکی در دسترس نیست — نیازمند: {}. نصب کنید و برنامه را دوباره باز کنید.",
    tui_note_tui_blocked: "رابط ترمینال در دسترس نیست — نیازمند: {}. نصب کنید و برنامه را دوباره باز کنید.",
    tui_liberrors_title: "خطاهای کتابخانه",
    tui_liberrors_intro: "رابط گرافیکی اجرا نمی‌شود — این کتابخانه‌ها نه در بستهٔ خود برنامه و نه روی سیستم شما پیدا شدند:",
    tui_liberrors_missing: "کتابخانه‌های گمشده",
    tui_liberrors_option_setup: "باز کردن نصب و راه‌اندازی در رابط ترمینال",
    tui_liberrors_option_run_tui: "از این به بعد رابط ترمینال را استفاده کن",
    tui_liberrors_note_setup: "صفحهٔ نصب، همهٔ نیازها را با فرمان نصبشان نشان می‌دهد؛ کاملش کنید و بعد هر رابطی را که خواستید اجرا کنید.",
    tui_liberrors_note_run_tui: "رابط ترمینال را به‌عنوان پیش‌فرض ذخیره می‌کند و همین حالا بازش می‌کند.",
    tui_liberrors_saved: "رابط ترمینال از الان پیش‌فرض است. برای برگشت، بعداً F1 یا صفحهٔ درباره را ببینید.",
    tui_liberrors_actions: "بازیابی",
    tui_foot_liberrors: "↑/↓ انتخاب · Enter اجرا · Esc بستن",
    tui_nav_find: "جستجو",
    tui_nav_showcase: "نمایش",
    tui_nav_settings: "تنظیمات",
    tui_nav_about: "درباره",
    tui_nav_tabs: "تب‌ها",
    tui_tab_shortcuts: "شورتکات همین تب",
    tui_nav_set: "تنظ",
    tui_nav_abt: "درب",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_parse_from_settings_codes() {
        assert_eq!(Language::from_code("en"), Language::En);
        assert_eq!(Language::from_code("fa"), Language::Fa);
        assert_eq!(Language::from_code("FA"), Language::Fa);
        assert_eq!(Language::from_code("farsi"), Language::Fa);
        assert_eq!(Language::from_code("de"), Language::En);
    }

    #[test]
    fn persian_flips_direction_and_font_stack() {
        assert_eq!(Language::Fa.dir(), "rtl");
        assert!(Language::Fa.is_rtl());
        assert_eq!(Language::En.dir(), "ltr");
        assert!(Language::Fa.font_stack("system").contains("Vazirmatn"));
        assert!(!Language::En.font_stack("system").contains("Vazirmatn"));
        // Bundled fonts are preferred for every Persian family choice.
        for family in ["system", "sans", "serif", "mono", "custom"] {
            if crate::platform::fonts::fonts_embedded() {
                assert!(
                    Language::Fa
                        .font_stack(family)
                        .contains(crate::platform::fonts::CUSTOM_FONT_FAMILY),
                    "Persian stack must prefer the bundled font for {family}"
                );
            }
        }
    }

    #[test]
    fn persian_digits_replace_arabic_numerals_everywhere() {
        let fa = texts(Language::Fa);
        assert_eq!(fa.digits("0123456789"), "۰۱۲۳۴۵۶۷۸۹");
        assert_eq!(fa.num(42), "۴۲");
        assert_eq!(fa.num(1234), "۱۲۳۴");
        assert_eq!(fa.digits("18:52:04"), "۱۸:۵۲:۰۴");
        assert_eq!(fa.percent(12.5), "۱۲٪");
        // English is untouched.
        let en = texts(Language::En);
        assert_eq!(en.digits("0123456789"), "0123456789");
    }

    #[test]
    fn product_name_localizes_for_the_terminal_brand_rows() {
        // v0.9.16: the dashboard title bar, the About identity block and the
        // logo tree read the localized product name — the Persian interface
        // brands itself in Persian, not "Sakura Starter".
        assert_eq!(texts(Language::En).product_name, "Sakura Starter");
        assert_eq!(texts(Language::Fa).product_name, "پایهٔ ساکورا");
    }

    #[test]
    fn option_labels_are_localised_for_both_languages() {
        let fa = texts(Language::Fa);
        assert_eq!(fa.opt_font_system, "سیستمی");
        assert_eq!(fa.opt_normal, "معمولی");
        assert_eq!(fa.ui_scale_label, "مقیاس رابط");
        assert_eq!(fa.brand_name, "پایهٔ ساکورا");
        let en = texts(Language::En);
        assert_eq!(en.opt_font_system, "System");
        assert_eq!(en.opt_normal, "Normal");
        assert_eq!(en.ui_scale_label, "UI scale");
    }

    #[test]
    fn v0949_material_labels_and_v0954_waterfall_animation_labels_exist_in_both_languages() {
        // v0.9.49: the Material Style setting and its three options —
        // every string localised for both languages, "Aero"/"Aqua" riding
        // as product names. v0.9.54: the Transparency labels retired with
        // the slider (the material engine flies the fixed 50% now); the
        // animation-family picker's label and its three family options
        // join the battery. v0.9.62: the picker renamed BACKGROUND
        // ANIMATION and the Bubble family renamed OCEAN; the per-surface
        // rows renamed backdrops (a field report: "rename the waterfall
        // animations to something like background animations — and give
        // the content and sidebar waterfalls new names too").
        let en = texts(Language::En);
        assert_eq!(en.material_style_label, "Material style");
        assert_eq!(en.opt_material_default, "Default");
        assert_eq!(en.opt_material_aero, "Aero");
        assert_eq!(en.opt_material_aqua, "Aqua");
        assert_eq!(en.waterfall_animation_label, "Background animation");
        assert_eq!(en.opt_waterfall_flower, "Flower");
        assert_eq!(en.opt_waterfall_bubble, "Ocean");
        assert_eq!(en.opt_waterfall_blink, "Blink");
        assert_eq!(en.opt_waterfall_rain, "Rain");
        assert_eq!(en.opt_waterfall_snow, "Snow");
        assert_eq!(en.sidebar_waterfall_label, "Sidebar backdrop");
        assert_eq!(en.content_waterfall_label, "Content backdrop");
        let fa = texts(Language::Fa);
        assert_eq!(fa.material_style_label, "سبک متریال");
        assert_eq!(fa.opt_material_default, "پیش‌فرض");
        assert_eq!(fa.opt_material_aero, "آئرو");
        assert_eq!(fa.opt_material_aqua, "آکوا");
        assert_eq!(fa.waterfall_animation_label, "انیمیشنِ پس‌زمینه");
        assert_eq!(fa.opt_waterfall_flower, "گلبرگ");
        assert_eq!(fa.opt_waterfall_bubble, "اقیانوس");
        assert_eq!(fa.opt_waterfall_blink, "چشمک");
        assert_eq!(fa.opt_waterfall_rain, "باران");
        assert_eq!(fa.opt_waterfall_snow, "برف");
        assert_eq!(fa.sidebar_waterfall_label, "پس‌زمینهٔ سایدبار");
        assert_eq!(fa.content_waterfall_label, "پس‌زمینهٔ محتوا");
    }

    #[test]
    fn every_catalog_theme_has_a_persian_name() {
        let fa = texts(Language::Fa);
        for theme in crate::theme::catalog::themes() {
            let persian = fa.theme_name(theme.name);
            assert!(
                persian
                    .chars()
                    .any(|c| c as u32 >= 0x0600 && c as u32 <= 0x06FF),
                "theme {} needs a Persian name",
                theme.name
            );
        }
        let en = texts(Language::En);
        assert_eq!(en.theme_name("Hanakage"), "Hanakage");
    }

    #[test]
    fn data_bytes_scales_and_localises() {
        let fa = texts(Language::Fa);
        assert_eq!(fa.data_bytes(512), "۵۱۲ بایت");
        assert_eq!(fa.data_bytes(2048), "۲٫۰ کیلوبایت");
        assert_eq!(fa.data_bytes(5 * 1024 * 1024), "۵٫۰ مگابایت");
        assert!(fa.data_bytes(3 * 1024 * 1024 * 1024).contains("گیگابایت"));
        let en = texts(Language::En);
        assert_eq!(en.data_bytes(512), "512 B");
        assert_eq!(en.data_bytes(2048), "2.0 KB");
        assert_eq!(en.data_bytes(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(en.data_bytes(3 * 1024 * 1024 * 1024), "3.00 GB");
    }
    #[test]
    fn shortcut_descriptions_exist_in_both_languages() {
        use crate::shortcuts::ShortcutAction;
        for action in [
            ShortcutAction::OpenSettings,
            ShortcutAction::OpenSearch,
            ShortcutAction::Escape,
            ShortcutAction::ListUp,
            ShortcutAction::CopyRowAddress,
            ShortcutAction::OpenRowMenu,
            ShortcutAction::ToggleLanguage,
        ] {
            assert!(!texts(Language::En).shortcut_description(&action).is_empty());
            assert!(!texts(Language::Fa).shortcut_description(&action).is_empty());
        }
    }

    #[test]
    fn physical_key_glyphs_follow_the_language_key_caps() {
        // v0.5.3: the same physical code renders the glyph printed on that
        // key for the active layout — QWERTY letters in English, ISIRI 9147
        // base-layer letters in Persian.
        assert_eq!(physical_key_glyph("KeyF", Language::En), "F");
        assert_eq!(physical_key_glyph("KeyF", Language::Fa), "ب");
        assert_eq!(physical_key_glyph("KeyL", Language::En), "L");
        assert_eq!(physical_key_glyph("KeyL", Language::Fa), "م");
        assert_eq!(physical_key_glyph("KeyD", Language::En), "D");
        assert_eq!(physical_key_glyph("KeyD", Language::Fa), "ی");
        assert_eq!(physical_key_glyph("Comma", Language::En), ",");
        assert_eq!(physical_key_glyph("Comma", Language::Fa), "و");
        // Digits localise.
        assert_eq!(physical_key_glyph("Digit3", Language::En), "3");
        assert_eq!(physical_key_glyph("Digit3", Language::Fa), "۳");
        // Arrows and function keys are universal.
        assert_eq!(physical_key_glyph("ArrowLeft", Language::Fa), "←");
        assert_eq!(physical_key_glyph("F5", Language::Fa), "F5");
        assert_eq!(physical_key_glyph("Enter", Language::En), "Enter");
        // Unknown codes pass through.
        assert_eq!(
            physical_key_glyph("AudioVolumeUp", Language::En),
            "AudioVolumeUp"
        );
    }

    #[test]
    fn install_flow_copy_exists_in_both_languages() {
        let en = texts(Language::En);
        let fa = texts(Language::Fa);
        assert!(!en.open_install.is_empty() && !fa.open_install.is_empty());
        assert!(!en.install_option_home.is_empty() && !fa.install_option_home.is_empty());
        assert!(!en.install_option_entry.is_empty() && !fa.install_option_entry.is_empty());
        assert!(!en.install_option_desktop.is_empty() && !fa.install_option_desktop.is_empty());
        // v0.9.22: the Add-to-PATH checkbox and its uninstall counterpart.
        assert!(!en.install_option_path.is_empty() && !fa.install_option_path.is_empty());
        assert!(
            !en.uninstall_item_path_command.is_empty()
                && !fa.uninstall_item_path_command.is_empty()
        );
        assert_eq!(
            en.cleanup_item_label("path-command"),
            en.uninstall_item_path_command
        );
        assert_eq!(
            fa.cleanup_item_label("path-command"),
            fa.uninstall_item_path_command
        );
        assert!(
            !en.uninstall_item_desktop_shortcut.is_empty()
                && !fa.uninstall_item_desktop_shortcut.is_empty()
        );
        assert!(!en.uninstall_item_home_copy.is_empty() && !fa.uninstall_item_home_copy.is_empty());
        assert_eq!(
            en.cleanup_item_label("home-copy"),
            en.uninstall_item_home_copy
        );
        assert_eq!(
            fa.cleanup_item_label("home-copy"),
            fa.uninstall_item_home_copy
        );
        assert_eq!(
            en.cleanup_item_label("desktop-shortcut"),
            en.uninstall_item_desktop_shortcut
        );
        assert_eq!(
            en.install_done_note("/home/u/Applications", false),
            "Installed to /home/u/Applications"
        );
        assert_eq!(
            fa.install_done_note("/home/u/Applications", false),
            "در /home/u/Applications نصب شد"
        );
        // v0.9.71: the tidy-up line rides the note only when the running
        // copy really went to the trash.
        assert_eq!(
            en.install_done_note("/home/u/Applications", true),
            "Installed to /home/u/Applications · the running copy went to the trash"
        );
        assert_eq!(
            fa.install_done_note("/home/u/Applications", true),
            "در /home/u/Applications نصب شد · نسخهٔ در حال اجرا به سطل زباله رفت"
        );
    }

    /// v0.9.71: the install dialog's second bloom — the sections, the file
    /// picker option, the tidy-up checkbox and the scheduled-check
    /// dropdown's five rungs, all present and honest in both languages.
    #[test]
    fn install_dialog_second_bloom_copy_exists_in_both_languages() {
        let en = texts(Language::En);
        let fa = texts(Language::Fa);
        for texts in [en, fa] {
            assert!(!texts.install_subtitle.is_empty());
            assert!(!texts.install_section_location.is_empty());
            assert!(!texts.install_section_integration.is_empty());
            assert!(!texts.install_section_updates.is_empty());
            assert!(!texts.install_choose_folder.is_empty());
            assert!(!texts.install_option_trash_source.is_empty());
            assert!(!texts.update_interval_label.is_empty());
            assert!(!texts.update_interval_caption.is_empty());
            assert!(!texts.update_interval_never.is_empty());
            assert!(!texts.update_interval_every_day.is_empty());
            assert!(!texts.update_interval_every_days.is_empty());
            // The template really carries its placeholder.
            assert!(texts.update_interval_every_days.contains("{days}"));
        }
        // The five rungs read as five distinct choices.
        for texts in [en, fa] {
            let rungs: Vec<String> = [0, 1, 3, 5, 7]
                .into_iter()
                .map(|days| texts.update_interval_option(days))
                .collect();
            let mut unique = rungs.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(unique.len(), rungs.len(), "the five rungs must differ");
        }
        assert_eq!(en.update_interval_option(0), "Never");
        assert_eq!(en.update_interval_option(1), "Every day");
        assert_eq!(en.update_interval_option(3), "Every 3 days");
        assert_eq!(fa.update_interval_option(0), "هیچ‌وقت");
        assert_eq!(fa.update_interval_option(1), "هر روز");
        // Persian digits localise: «هر ۳ روز».
        assert_eq!(fa.update_interval_option(3), "هر ۳ روز");
        assert_eq!(fa.update_interval_option(7), "هر ۷ روز");
    }

    #[test]
    fn update_center_copy_exists_in_both_languages() {
        let en = texts(Language::En);
        let fa = texts(Language::Fa);
        for texts in [en, fa] {
            assert!(!texts.about_button_installed.is_empty());
            assert!(!texts.about_button_update.is_empty());
            assert!(!texts.update_check_title.is_empty());
            assert!(!texts.update_check_looking.is_empty());
            assert!(!texts.update_available_headline.is_empty());
            assert!(!texts.update_check_uptodate.is_empty());
            assert!(!texts.update_check_no_releases.is_empty());
            assert!(!texts.update_check_failed.is_empty());
            assert!(!texts.update_remote_notes_heading.is_empty());
            assert!(!texts.update_download_busy.is_empty());
            assert!(!texts.update_install_busy.is_empty());
            assert!(!texts.update_check_source.is_empty());
        }
        // The two button faces are distinct in both languages (three states
        // the user can tell apart at a glance).
        assert_ne!(en.open_install, en.about_button_installed);
        assert_ne!(en.about_button_installed, en.about_button_update);
        assert_ne!(fa.open_install, fa.about_button_installed);
        assert_ne!(fa.about_button_installed, fa.about_button_update);
        // The three compose helpers carry the versions they were given.
        assert!(en.update_available_version("0.9.71").contains("0.9.71"));
        assert!(fa.update_available_version("0.9.71").contains('۷'));
        assert!(
            en.update_remote_offer("0.9.70", "0.9.71")
                .contains("0.9.71")
        );
        assert!(
            fa.update_remote_offer("0.9.70", "0.9.71")
                .contains("۰.۹.۷۱")
        );
        // The progress line localises digits and honours the unknown total.
        assert_eq!(
            en.update_progress_note(2 * 1_048_576, Some(4 * 1_048_576)),
            "2.0 of 4.0 MB"
        );
        assert!(fa.update_progress_note(1_048_576, None).contains("۱"));
    }

    #[test]
    fn the_local_offer_cuts_its_notes_from_the_bundled_changelog() {
        // v0.9.74: the popup's patch list is the REAL changelog — every
        // version between the old install and this build, from the file
        // embedded at compile time. The first line names THIS version in
        // localised digits; an empty range falls back to the static list.
        let current = env!("CARGO_PKG_VERSION");
        let en = texts(Language::En);
        let fa = texts(Language::Fa);
        let en_notes = en.update_notes_between("0.0.1", current);
        assert!(!en_notes.is_empty());
        assert!(en_notes[0].starts_with(&format!("{current} — ")));
        assert!(en_notes.iter().all(|line| line.chars().count() <= 221));
        // Persian: the version digits localise on every line they touch.
        let fa_notes = fa.update_notes_between("0.0.1", current);
        assert_eq!(fa_notes.len(), en_notes.len());
        assert!(
            fa_notes[0].contains('۰') || fa_notes[0].contains('۱') || fa_notes[0].contains('۹')
        );
        assert!(!fa_notes.iter().any(|line| line.contains("0.9.")));
        // A range with nothing in range answers empty — the honest no-news
        // fallback (no static hand-cut list ships anymore).
        assert!(en.update_notes_between("9.9.9", "9.9.10").is_empty());
        // The done note names the trashed running copy only when it happened.
        let without = en.update_done_note(
            "0.9.70",
            "0.9.71",
            "/home/x/Applications/a.AppImage",
            true,
            false,
            false,
        );
        assert!(!without.contains("running copy"));
        let with = en.update_done_note(
            "0.9.70",
            "0.9.71",
            "/home/x/Applications/a.AppImage",
            true,
            false,
            true,
        );
        assert!(with.contains("the running copy was moved to the trash too"));
        let fa_with = fa.update_done_note(
            "0.9.70",
            "0.9.71",
            "/home/x/Applications/a.AppImage",
            false,
            false,
            true,
        );
        assert!(fa_with.contains("نسخهٔ در حال اجرا هم به سطل زباله رفت"));
    }}
