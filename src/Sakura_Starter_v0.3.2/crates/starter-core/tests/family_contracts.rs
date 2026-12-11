//! Family contract tests — the Sakura Starter's SHARED capability surface.
//!
//! These tests pin the renderer-neutral contracts every member of the
//! Sakura family inherits from the shared Core (Blueprint §21): the theme
//! catalogue and resolver, the material system, the Settings schema and
//! its validator, the page registry, the one shortcut/action registry, the
//! Find index, the update/install infrastructure, the requirement
//! manifest, the one persistence store and the non-interactive CLI. The
//! per-frontend source parity contracts live in
//! `multi_frontend_contracts.rs`; the per-module engines carry their own
//! in-file batteries (i18n, search, shortcuts, material, release parsing,
//! the updater, the cleaner) — this file pins the CROSS-CUTTING family
//! rules, not their unit details.

use sakura_starter_core::cli::{
    BuildVariant, Frontend, NonInteractive, BUILD_VARIANT, parse_args, run_command,
};
use sakura_starter_core::i18n::{Language, texts};
use sakura_starter_core::model::Settings;
use sakura_starter_core::pages::{AppPage, PAGE_PARK_GRACE_SECS, page_alive_within};
use sakura_starter_core::persistence::AppPaths;
use sakura_starter_core::search::{
    SearchKind, SearchTarget, build_search_entries, entry_matches, kind_enabled,
};
use sakura_starter_core::APP_NAME;
use sakura_starter_core::services::release_check::{
    RELEASES_LIST_URL, ReleaseCheckOutcome, parse_release_list_check,
};
use sakura_starter_core::services::release_notes::{
    BUNDLED_CHANGELOG, changelog_notes, lines_for_language,
};
use sakura_starter_core::services::requirements::{
    Requirement, RequirementClass, RequirementScope, RequirementStatus, SetupRecord,
    collect_requirements, frontend_gate,
};
use sakura_starter_core::shortcuts::{
    ShortcutAction, app_shortcuts, chord_action_for, digit_destination, navigation_pages,
    sidebar_pages,
};
use sakura_starter_core::theme::catalog::{by_slug, themes};
use sakura_starter_core::theme::material::{
    MATERIAL_TRANSPARENCY_PERCENT, MaterialStyle, resolve_material,
};
use sakura_starter_core::theme::{Appearance, resolve_appearance_mode, resolve_theme};
use std::time::{Duration, Instant};

// ── §21.2: the canonical 24-theme catalogue ────────────────────────────────

/// Family rule: the catalogue ships exactly twenty-four themes, every slug
/// unique — the Theme dropdown, the Ctrl+←/→ ring and `--theme` all key on
/// this stable population.
#[test]
fn catalogue_carries_twenty_four_unique_theme_slugs() {
    let catalogue = themes();
    assert_eq!(catalogue.len(), 24);
    let mut slugs = catalogue.iter().map(|theme| theme.slug).collect::<Vec<_>>();
    slugs.sort_unstable();
    slugs.dedup();
    assert_eq!(slugs.len(), catalogue.len());
    // Every slug resolves back onto its own record.
    for theme in catalogue {
        assert_eq!(by_slug(theme.slug).map(|found| found.slug), Some(theme.slug));
        assert!(!theme.name.is_empty(), "{} has no display name", theme.slug);
    }
}

/// Family rule: every theme resolves ALL eight roles plus the button text
/// in BOTH appearances — a theme that cannot render one face is not a
/// member of the family catalogue.
#[test]
fn every_theme_resolves_all_roles_in_both_appearances() {
    for theme in themes() {
        for appearance in [Appearance::Dark, Appearance::Light] {
            let tokens = resolve_theme(theme.slug, appearance);
            assert!(!tokens.primary.is_empty(), "{} {:?}", theme.slug, appearance);
            assert!(!tokens.secondary.is_empty());
            assert!(!tokens.label.is_empty());
            assert!(!tokens.ok.is_empty());
            assert!(!tokens.warn.is_empty());
            assert!(!tokens.error.is_empty());
            assert!(!tokens.muted.is_empty());
            assert!(!tokens.trunk.is_empty());
            assert!(!tokens.button_text.is_empty());
        }
    }
}

/// Family rule: the window chrome is deliberately NEUTRAL and independent
/// of the palette — every theme paints the same chrome within one
/// appearance, so the borderless Sakura frame never shifts with the theme.
#[test]
fn window_chrome_is_theme_independent_per_appearance() {
    for appearance in [Appearance::Dark, Appearance::Light] {
        let base = resolve_theme("violet-purple", appearance);
        for theme in themes() {
            let tokens = resolve_theme(theme.slug, appearance);
            assert_eq!(
                tokens.window_chrome_background, base.window_chrome_background,
                "{} {:?} chrome background must stay neutral",
                theme.slug, appearance
            );
            assert_eq!(tokens.window_chrome_text, base.window_chrome_text);
            assert_eq!(tokens.window_chrome_border, base.window_chrome_border);
        }
    }
    // …but the two appearances still paint their own chrome.
    let dark = resolve_theme("violet-purple", Appearance::Dark);
    let light = resolve_theme("violet-purple", Appearance::Light);
    assert_ne!(dark.window_chrome_background, light.window_chrome_background);
}

/// Family rule: Light keeps the canvas and the major islands SEAMLESS (the
/// flat paper look) while inputs and selections stay visually distinct.
#[test]
fn light_canvas_is_seamless_but_inputs_and_selections_stay_distinct() {
    for theme in themes() {
        let tokens = resolve_theme(theme.slug, Appearance::Light);
        assert_eq!(tokens.canvas, tokens.island, "{} light canvas/island", theme.slug);
        assert_ne!(
            tokens.canvas, tokens.input,
            "input needs a distinct surface: {}",
            theme.slug
        );
        assert_ne!(
            tokens.canvas, tokens.selected,
            "selection needs a distinct surface: {}",
            theme.slug
        );
    }
}

/// Family rule: Dark surfaces are PALETTE-TINTED, never a flat neutral —
/// the accent washes through every surface, and the island sits a step
/// above the canvas.
#[test]
fn dark_surfaces_are_palette_tinted_with_restrained_elevation() {
    for theme in themes() {
        let tokens = resolve_theme(theme.slug, Appearance::Dark);
        assert_ne!(
            tokens.canvas, "#1A1820",
            "canvas must be palette tinted: {}",
            theme.slug
        );
        assert_ne!(
            tokens.island, tokens.canvas,
            "dark islands keep restrained elevation: {}",
            theme.slug
        );
    }
}

/// Family rule: crystal-rose is the record the family calls "Wedding Rose"
/// — the slug and its display name are the shipped identity pair.
#[test]
fn crystal_rose_is_the_wedding_rose_theme() {
    let theme = by_slug("crystal-rose").expect("crystal-rose rides the catalogue");
    assert_eq!(theme.name, "Wedding Rose");
    // It resolves in both appearances like every other member.
    assert_eq!(
        resolve_theme("crystal-rose", Appearance::Dark).theme_slug,
        "crystal-rose"
    );
}

/// Family rule: solar-fury (the renamed "Anta Baka") rides the catalogue —
/// the v0.9.44 rename kept the slug stable for every stored selection.
#[test]
fn solar_fury_rides_the_catalogue() {
    let theme = by_slug("solar-fury").expect("solar-fury rides the catalogue");
    assert_eq!(theme.name, "Solar Fury");
    assert!(!resolve_theme("solar-fury", Appearance::Light).primary.is_empty());
}

/// Family rule: violet-purple is the family default — the validator's
/// theme fallback and the resolver's unknown-slug fallback both land on
/// it, so a stale or hand-edited theme value can never render nothing.
#[test]
fn unknown_theme_slugs_fall_back_on_violet_purple() {
    assert!(by_slug("violet-purple").is_some(), "the default rides the catalogue");
    for appearance in [Appearance::Dark, Appearance::Light] {
        let fallback = resolve_theme("no-such-theme", appearance);
        assert_eq!(fallback.theme_slug, "violet-purple");
        assert_eq!(fallback.theme_name, "Violet Purple");
        assert_eq!(
            fallback.primary,
            resolve_theme("violet-purple", appearance).primary
        );
    }
}

// ── §21.2: the material system ─────────────────────────────────────────────

/// Family rule: Default IS the baseline — no material layer, no CSS
/// variable block — while Aero and Aqua resolve their own variable
/// vocabulary overriding the shared surface tokens.
#[test]
fn default_material_is_the_baseline_and_aero_aqua_paint_their_layers() {
    for slug in ["violet-purple", "crystal-rose", "solar-fury"] {
        for appearance in [Appearance::Dark, Appearance::Light] {
            let tokens = resolve_theme(slug, appearance);
            let baseline =
                resolve_material(&tokens, appearance, MaterialStyle::Default, MATERIAL_TRANSPARENCY_PERCENT);
            assert!(baseline.css_vars.is_empty(), "{slug} {appearance:?} Default");
            for material in [MaterialStyle::Aero, MaterialStyle::Aqua] {
                let resolved = resolve_material(&tokens, appearance, material, MATERIAL_TRANSPARENCY_PERCENT);
                assert_eq!(resolved.style, material);
                assert!(!resolved.css_vars.is_empty(), "{slug} {appearance:?} {material:?}");
                assert!(resolved.css_vars.contains("--island:"));
                assert!(resolved.css_vars.contains("--hover:"));
                assert!(resolved.css_vars.contains("--selected:"));
            }
        }
    }
}

/// Family rule (v0.9.54): the material transparency is the FIXED shipped
/// fifty percent — the slider retired, the glass and the enamel fly one
/// half-and-half value everywhere.
#[test]
fn the_material_transparency_is_the_fixed_fifty_percent() {
    assert_eq!(MATERIAL_TRANSPARENCY_PERCENT, 50);
    // The slugs round-trip and unknown values fold onto the baseline.
    assert_eq!(MaterialStyle::from_str("aero"), MaterialStyle::Aero);
    assert_eq!(MaterialStyle::from_str("aqua"), MaterialStyle::Aqua);
    assert_eq!(MaterialStyle::from_str("default"), MaterialStyle::Default);
    assert_eq!(MaterialStyle::from_str("frosted"), MaterialStyle::Default);
}

// ── §21.6: the Settings schema and its validator ──────────────────────────

/// Family rule: the appearance, material and waterfall allowlists fold
/// every unknown stored value onto their defaults (dark / default /
/// flower) — a hand-edited config can never freeze the UI on a value the
/// pickers cannot show.
#[test]
fn appearance_material_and_waterfall_allowlists_fold_unknown_values() {
    let mut settings = Settings::default();
    settings.appearance = "midnight".into();
    settings.material_style = "plasma".into();
    settings.waterfall_animation = "cats".into();
    settings.validate();
    assert_eq!(settings.appearance, "dark");
    assert_eq!(settings.material_style, "default");
    assert_eq!(settings.waterfall_animation, "flower");
    // The five canonical waterfall families and "system" appearance survive.
    settings.appearance = "system".into();
    for family in ["flower", "bubble", "blink", "rain", "snow"] {
        settings.waterfall_animation = family.into();
        settings.validate();
        assert_eq!(settings.waterfall_animation, family);
    }
    assert_eq!(settings.appearance, "system");
    // …and the stored appearance mode resolves through the one resolver.
    assert_eq!(resolve_appearance_mode("system", Appearance::Light), Appearance::Light);
    assert_eq!(resolve_appearance_mode("sepia", Appearance::Light), Appearance::Dark);
}

/// Family rule (the three-family re-cut): the window-control FAMILY
/// allowlist is normal / classic / traffic; every legacy value folds —
/// "flower" onto "normal", "mac" onto "traffic", "rainbow" and anything
/// unknown onto "normal".
#[test]
fn window_control_families_fold_their_legacy_values() {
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
    // The retired rainbow flag is force-cleared by the validator.
    let mut settings = Settings::default();
    settings.rainbow_window_controls = true;
    settings.validate();
    assert!(!settings.rainbow_window_controls);
}

/// Family rule: the animation ladder keeps every rung (full / half /
/// minimum / off) and the two per-surface waterfall switches ship ON.
#[test]
fn the_animation_ladder_keeps_every_rung() {
    for level in ["full", "half", "minimum", "off"] {
        let mut settings = Settings::default();
        settings.animation_level = level.into();
        settings.validate();
        assert_eq!(settings.animation_level, level);
    }
    let mut settings = Settings::default();
    settings.animation_level = "ludicrous".into();
    settings.validate();
    assert_eq!(settings.animation_level, "full");
    let defaults = Settings::default();
    assert!(defaults.sidebar_waterfall);
    assert!(defaults.content_waterfall);
}

/// Family rule: the numeric ranges clamp — font size 11–20, UI scale
/// 0.80–1.40, line height 1.20–1.80, control size 18–40 and gap 0–16 —
/// and non-finite floats repair to their defaults rather than poisoning
/// the layout.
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
    let mut inverted = Settings::default();
    inverted.font_size = 1;
    inverted.ui_scale = 0.1;
    inverted.line_height = 9.0;
    inverted.validate();
    assert_eq!(inverted.font_size, 11);
    assert!((inverted.ui_scale - 0.80).abs() < f32::EPSILON);
    assert!((inverted.line_height - 1.80).abs() < f32::EPSILON);
    let mut nan = Settings::default();
    nan.ui_scale = f32::NAN;
    nan.line_height = f32::INFINITY;
    nan.validate();
    assert!((nan.ui_scale - 1.0).abs() < f32::EPSILON);
    assert!((nan.line_height - 1.45).abs() < f32::EPSILON);
}

/// Family rule: the scheduled-check interval snaps onto its five rungs
/// (never / 1 / 3 / 5 / 7 days) and a nonsense negative stamp folds to
/// "never checked" — a hand-edited schedule the dialog cannot show never
/// survives a load. v0.3.2: the shipped default is the DAILY rung (the
/// what's-new popup can no longer be off by default).
#[test]
fn the_update_interval_snaps_onto_its_five_rungs() {
    let defaults = Settings::default();
    assert_eq!(defaults.update_check_interval_days, 1);
    for rung in [0u64, 1, 3, 5, 7] {
        let mut settings = Settings::default();
        settings.update_check_interval_days = rung;
        settings.validate();
        assert_eq!(settings.update_check_interval_days, rung);
    }
    let mut settings = Settings::default();
    settings.update_check_interval_days = 2;
    settings.update_last_checked_unix = -5;
    settings.validate();
    assert_eq!(settings.update_check_interval_days, 1);
    assert_eq!(settings.update_last_checked_unix, 0);
    settings.update_check_interval_days = 90;
    settings.validate();
    assert_eq!(settings.update_check_interval_days, 7);
}

/// Family rule: the saved default interface must name a frontend THIS
/// build carries — unknown values fold onto the GUI default, and a
/// single-frontend build repairs even a valid stale saved choice.
#[test]
fn the_default_interface_repairs_to_the_builds_own_frontends() {
    let mut settings = Settings::default();
    settings.default_interface = "qt".into();
    settings.validate();
    assert_eq!(settings.default_interface, "gui");
    let mut stale = Settings::default();
    stale.default_interface = "tui".into();
    stale.validate();
    match BUILD_VARIANT {
        BuildVariant::Both => assert_eq!(stale.default_interface, "tui"),
        BuildVariant::GuiOnly => assert_eq!(stale.default_interface, "gui"),
        BuildVariant::TuiOnly => assert_eq!(stale.default_interface, "tui"),
    }
}

/// Family rule: the TUI-owned preferences validate through the same one
/// validator — glyph mode is a plain unicode/ascii choice (the retired
/// "auto" resets), and both terminal backgrounds are custom/default with
/// BOTH appearances shipping the painted "custom" default.
#[test]
fn tui_glyph_mode_and_terminal_backgrounds_validate() {
    let defaults = Settings::default();
    assert_eq!(defaults.tui_glyph_mode, "unicode");
    assert_eq!(defaults.tui_terminal_background_light, "custom");
    assert_eq!(defaults.tui_terminal_background_dark, "custom");
    let mut settings = Settings::default();
    settings.tui_glyph_mode = "auto".into();
    settings.tui_terminal_background_dark = "transparent".into();
    settings.tui_terminal_background_light = "default".into();
    settings.validate();
    assert_eq!(settings.tui_glyph_mode, "unicode");
    assert_eq!(settings.tui_terminal_background_dark, "custom");
    assert_eq!(settings.tui_terminal_background_light, "default");
}

/// Family rule (v0.9.80): picking a material touches the material ALONE —
/// the waterfall family and the window-control family keep whatever the
/// user set.
#[test]
fn a_material_choice_touches_the_material_alone() {
    let mut settings = Settings::default();
    settings.waterfall_animation = "rain".into();
    settings.window_control_style = "classic".into();
    settings.apply_material_preset("aero");
    assert_eq!(settings.material_style, "aero");
    assert_eq!(settings.waterfall_animation, "rain");
    assert_eq!(settings.window_control_style, "classic");
    settings.validate();
    assert_eq!(settings.material_style, "aero");
    assert_eq!(settings.waterfall_animation, "rain");
    assert_eq!(settings.window_control_style, "classic");
}

/// Family rule: unknown future keys survive read/write round trips through
/// the flattened `extra` map — an older build never drops a newer
/// config's data.
#[test]
fn unknown_keys_survive_the_toml_round_trip() {
    let mut settings = Settings::default();
    settings
        .extra
        .insert("future_key".into(), toml::Value::Integer(42));
    settings
        .extra
        .insert("nested.table".into(), toml::Value::String("kept".into()));
    let rendered = toml::to_string(&settings).unwrap();
    let reloaded: Settings = toml::from_str(&rendered).unwrap();
    assert_eq!(reloaded.extra.get("future_key"), Some(&toml::Value::Integer(42)));
    assert_eq!(
        reloaded.extra.get("nested.table"),
        Some(&toml::Value::String("kept".into()))
    );
}

// ── §21.4: the page registry ───────────────────────────────────────────────

/// Family rule: the sidebar is Home → Settings → About, in that order —
/// the Ctrl+digit row, the GUI sidebar and the TUI navigation island all
/// render exactly these destinations.
#[test]
fn sidebar_pages_are_home_settings_about_in_order() {
    assert_eq!(
        sidebar_pages(),
        vec![AppPage::Home, AppPage::Settings, AppPage::About]
    );
}

/// Family rule: navigation_pages() adds the off-sidebar Shortcuts page to
/// the sidebar list — and the Uninstall page NEVER rides the navigation
/// map; its only entry point is the About action row's explicit button.
#[test]
fn navigation_pages_add_shortcuts_but_never_uninstall() {
    let pages = navigation_pages();
    assert_eq!(pages.len(), 4);
    assert_eq!(pages[0], AppPage::Home);
    assert_eq!(pages[3], AppPage::Shortcuts);
    assert!(!pages.contains(&AppPage::Uninstall));
}

/// Family rule (v0.9.61): the tab-away parking grace — a page left within
/// the 30-second window keeps its automatic work running; past it the
/// page parks, and a page never opened is never alive.
#[test]
fn page_alive_within_keeps_the_thirty_second_parking_grace() {
    assert_eq!(PAGE_PARK_GRACE_SECS, 30);
    let now = Instant::now();
    assert!(page_alive_within(Some(now), now));
    assert!(page_alive_within(Some(now - Duration::from_secs(5)), now));
    // The window is half-open: exactly the grace ago is already parked.
    assert!(!page_alive_within(
        Some(now - Duration::from_secs(PAGE_PARK_GRACE_SECS)),
        now
    ));
    assert!(!page_alive_within(Some(now - Duration::from_secs(60)), now));
    assert!(!page_alive_within(None, now));
}

// ── §21.4: the one shortcut/action registry ────────────────────────────────

/// Family rule: the registry's ids and key combinations are unique — the
/// modifier state is part of the combination (Ctrl+↑ and plain ↑ are
/// different chords on one physical key).
#[test]
fn registry_ids_and_key_combinations_are_unique() {
    let registry = app_shortcuts();
    assert!(registry.len() >= 15);
    for (index, binding) in registry.iter().enumerate() {
        assert!(!binding.id.is_empty());
        assert!(!binding.browser_code.is_empty());
        assert!(!binding.label_windows_linux.is_empty());
        assert!(!binding.label_macos.is_empty());
        assert!(
            registry[..index].iter().all(|other| other.id != binding.id),
            "duplicate id {}",
            binding.id
        );
        assert!(
            registry[..index].iter().all(|other| {
                other.browser_code != binding.browser_code
                    || other.shift != binding.shift
                    || other.needs_modifier != binding.needs_modifier
            }),
            "duplicate key combination for {}",
            binding.id
        );
    }
}

/// Family rule: an action repeats ONLY with a documented second key — the
/// row-menu pair (Shift+F10 / Menu) and the appearance toggle
/// (Ctrl+↑ / Ctrl+↓).
#[test]
fn repeated_actions_are_only_the_documented_second_keys() {
    let registry = app_shortcuts();
    for (index, binding) in registry.iter().enumerate() {
        if registry[..index]
            .iter()
            .any(|other| other.action == binding.action)
        {
            assert!(
                matches!(
                    binding.action,
                    ShortcutAction::OpenRowMenu | ShortcutAction::ToggleAppearance
                ),
                "action repeated without a documented second key: {:?}",
                binding.action
            );
        }
    }
}

/// Family rule: chords resolve on the PHYSICAL KeyboardEvent.code — the
/// single lookup both input adapters call — and plain navigation keys
/// never resolve here (they are renderer-local control navigation).
#[test]
fn chords_resolve_on_physical_codes() {
    assert_eq!(chord_action_for("KeyF", true), Some(ShortcutAction::OpenSearch));
    assert_eq!(chord_action_for("Comma", true), Some(ShortcutAction::OpenSettings));
    assert_eq!(chord_action_for("KeyQ", true), Some(ShortcutAction::QuitApplication));
    assert_eq!(chord_action_for("Digit0", true), Some(ShortcutAction::OpenAbout));
    assert_eq!(chord_action_for("KeyV", true), Some(ShortcutAction::Paste));
    assert_eq!(chord_action_for("KeyF", false), None);
    assert_eq!(chord_action_for("ArrowUp", false), None);
    assert_eq!(chord_action_for("Enter", false), None);
    // The off-sidebar Shortcuts chord carries Shift — it never resolves
    // through the plain modifier lookup.
    assert_eq!(chord_action_for("KeyS", true), None);
}

/// Family rule: F1 is the frontend switch — the character-free function
/// key resolves through the registry's no-modifier lookup in the FULL
/// build only (a single-frontend AppImage has no sibling to switch to).
#[test]
fn f1_resolves_the_switch_action_in_the_full_build_only() {
    assert_eq!(
        chord_action_for("F1", false),
        if BUILD_VARIANT == BuildVariant::Both {
            Some(ShortcutAction::SwitchInterface)
        } else {
            None
        }
    );
    // With a modifier held F1 is nothing — the registry's no-modifier arm
    // alone owns it.
    assert_eq!(chord_action_for("F1", true), None);
}

/// Family rule: Ctrl+1…Ctrl+N follow the sidebar top-to-bottom and
/// nothing else — digits past the visible sidebar and Digit0 (About's own
/// chord) have no digit destination.
#[test]
fn digit_destinations_follow_the_sidebar_order() {
    assert_eq!(digit_destination("Digit1"), Some(AppPage::Home));
    assert_eq!(digit_destination("Digit2"), Some(AppPage::Settings));
    assert_eq!(digit_destination("Digit3"), Some(AppPage::About));
    assert_eq!(digit_destination("Digit4"), None);
    assert_eq!(digit_destination("Digit0"), None);
    assert_eq!(digit_destination("Key1"), None);
    assert_eq!(digit_destination("Digit10"), None);
}

/// Family rule: labels render per language from the ONE physical-code
/// definition — English "Ctrl+F" versus the Persian key-cap glyphs
/// "کنترل + ب" — so adding a language needs no per-language binding table.
#[test]
fn display_labels_render_per_language_from_one_definition() {
    let registry = app_shortcuts();
    let find = |id: &str| registry.iter().find(|item| item.id == id).unwrap();
    assert_eq!(find("open-search").display_label(Language::En), "Ctrl+F");
    assert_eq!(find("open-search").display_label(Language::Fa), "کنترل + ب");
    assert_eq!(find("language-toggle").display_label(Language::En), "Ctrl+L");
    assert_eq!(find("language-toggle").display_label(Language::Fa), "کنترل + م");
    assert_eq!(
        find("open-shortcuts-page").display_label(Language::En),
        "Ctrl+Shift+S"
    );
    // Symbol keys render identically in both languages.
    assert_eq!(find("theme-previous").display_label(Language::En), "Ctrl+←");
    assert_eq!(find("theme-previous").display_label(Language::Fa), "کنترل + ←");
}

/// Family rule: the registry carries the cross-frontend chord set — the
/// Find/quit/about/settings/paste chords in every build, plus the F1
/// frontend switch in the full build.
#[test]
fn the_registry_carries_the_cross_frontend_chords() {
    let registry = app_shortcuts();
    let has = |id: &str| registry.iter().any(|binding| binding.id == id);
    for id in [
        "open-search",
        "open-settings",
        "quit-application",
        "open-about",
        "paste",
        "copy-row-address",
        "theme-previous",
        "theme-next",
        "appearance-toggle",
        "appearance-toggle-alt",
        "language-toggle",
        "open-shortcuts-page",
        "escape",
    ] {
        assert!(has(id), "the shared registry must contain {id}");
    }
    assert_eq!(has("switch-interface"), BUILD_VARIANT == BuildVariant::Both);
    // The JSON projection the GUI listener consumes serialises every id.
    let json = sakura_starter_core::shortcuts::browser_bindings_json();
    for id in ["open-search", "quit-application", "open-shortcuts-page"] {
        assert!(json.contains(&format!("\"{id}\"")), "the listener JSON names {id}");
    }
}

// ── §21.4 / §22.8: the shared Find index ──────────────────────────────────

/// Family rule: the index covers EVERY navigation page — searching a
/// page's label lands on that page in either frontend.
#[test]
fn the_index_covers_every_navigation_page() {
    let settings = Settings::default();
    for lang in [Language::En, Language::Fa] {
        let t = texts(lang);
        let entries = build_search_entries(&settings, t);
        for page in navigation_pages() {
            assert!(
                entries.iter().any(|entry| entry.target == SearchTarget::Page(page)),
                "{lang:?} index misses the {} page",
                page.label(t)
            );
        }
    }
}

/// Family rule: every appearance setting anchor from the Settings view's
/// index has an entry whose target navigates to the appearance category —
/// searching "theme" lands on the theme setting row, in both languages.
#[test]
fn every_appearance_setting_anchor_is_indexed() {
    let settings = Settings::default();
    let anchors = [
        "theme",
        "mode",
        "material-style",
        "window-control-style",
        "animation-level",
        "waterfall-animation",
        "reduced-motion",
        "sidebar-waterfall",
        "content-waterfall",
        "language",
        "density",
        "font-size",
        "line-height",
    ];
    for lang in [Language::En, Language::Fa] {
        let t = texts(lang);
        let entries = build_search_entries(&settings, t);
        for anchor in anchors {
            let hit = entries.iter().find(|entry| {
                matches!(
                    &entry.target,
                    SearchTarget::Setting { category, anchor: a }
                        if category == "appearance" && a == anchor
                )
            });
            assert!(hit.is_some(), "{lang:?} index misses the {anchor} anchor");
            assert!(!hit.unwrap().label.is_empty());
        }
    }
}

/// Family rule: matching is the ONE shared rule — case-insensitive
/// substring over label/detail/context; an empty needle matches
/// everything and an uninitialised filter list means "all kinds on".
#[test]
fn matching_is_case_insensitive_and_an_empty_filter_shows_all_kinds() {
    let settings = Settings::default();
    let t = texts(Language::En);
    let entries = build_search_entries(&settings, t);
    assert!(entries
        .iter()
        .all(|entry| entry_matches(entry, "")));
    let theme_hits = |needle: &str| {
        entries
            .iter()
            .filter(|entry| entry_matches(entry, needle))
            .count()
    };
    assert!(theme_hits("theme") > 0);
    assert_eq!(theme_hits("THEME"), theme_hits("theme"));
    assert!(theme_hits("Theme") > 0);
    // A needle that names nothing matches nothing (no false positives).
    assert_eq!(theme_hits("no-such-setting-word"), 0);
    assert!(kind_enabled(&[], SearchKind::Page));
    assert!(kind_enabled(&[SearchKind::Page], SearchKind::Page));
    assert_eq!(SearchKind::ALL, [SearchKind::Page]);
    assert_eq!(SearchKind::Page.css(), "page");
}

// ── v0.9.70+: the update infrastructure ────────────────────────────────────

/// Family rule (§23.12 revision 4.7.0, the family release repository
/// law): the product's DEFAULT update source is the family's ONE shared
/// release repository — `cherryCTL/SakuraSmollApps` — asked through the
/// release-LIST endpoint (never `releases/latest`, which answers for the
/// whole repository and may name a sibling product's release). A
/// different repository is an owner-granted exception at the requesting
/// user's demand; no assistant re-points the seam on its own initiative.
/// (The check itself stays off the network in tests — the pure core
/// below answers the fixtures.)
#[test]
fn the_release_source_is_the_family_release_repository() {
    let url = RELEASES_LIST_URL.expect("the shipped Starter configures its release source");
    assert!(
        url.starts_with("https://api.github.com/repos/"),
        "the release source is GitHub's API: {url}"
    );
    assert!(
        url.contains("cherryCTL/SakuraSmollApps/releases?per_page="),
        "the release source is the FAMILY release repository's release list: {url}"
    );
    assert!(
        !url.contains("/releases/latest"),
        "the shared repository is walked through the LIST endpoint, not releases/latest: {url}"
    );
}

/// Family rule (§23.12): the asset picker only ever accepts THIS product's
/// own assets — a sibling product's release (the shared repository's
/// newest may well be one) carries no asset of ours and is SKIPPED, never
/// an install; a list with only sibling releases answers `NoReleases`.
#[test]
fn a_foreign_products_release_is_never_downloaded() {
    let sibling = r#"{
        "tag_name": "v1.0.0",
        "body": "another product's release",
        "assets": [
            {"name": "SakuraNetScope-1.0.0-x86_64.AppImage", "browser_download_url": "https://example.com/netscope.AppImage", "size": 42}
        ]
    }"#;
    let list = format!("[{sibling}]");
    assert_eq!(
        parse_release_list_check(&list, "0.3.1", "x86_64").unwrap(),
        ReleaseCheckOutcome::NoReleases
    );
    // And a sibling's newer release never masks OUR update sitting deeper
    // in the list.
    let ours = r#"{
        "tag_name": "starter-v0.4.0",
        "body": "our update",
        "assets": [
            {"name": "SakuraStarter-0.4.0-x86_64.AppImage", "browser_download_url": "https://example.com/ours.AppImage", "size": 7}
        ]
    }"#;
    let mixed = format!("[{sibling},{ours}]");
    let outcome = parse_release_list_check(&mixed, "0.3.1", "x86_64").unwrap();
    let ReleaseCheckOutcome::Available(release) = outcome else {
        panic!("the sibling's newer release must not mask ours, got {outcome:?}");
    };
    assert_eq!(release.version, "0.4.0");
    assert_eq!(release.asset_url, "https://example.com/ours.AppImage");
}

/// Family rule: the check's pure core stays deterministic against fixture
/// JSON — a strictly newer release of ours with an architecture-matching
/// AppImage is Available, a same-or-older tag is UpToDate, and a
/// repository without releases says so honestly.
#[test]
fn the_pure_check_parses_available_uptodate_and_no_releases_fixtures() {
    let latest = r#"{
        "tag_name": "v0.4.0",
        "body": "- **Fresh paint**: the second release\n- fa: رنگ تازه",
        "assets": [
            {"name": "SakuraStarter-0.4.0-x86_64.AppImage", "browser_download_url": "https://example.com/x86.AppImage", "size": 1234},
            {"name": "SakuraStarter-0.4.0-aarch64.AppImage", "browser_download_url": "https://example.com/arm.AppImage", "size": 99}
        ]
    }"#;
    let list = format!("[{latest}]");
    let outcome = parse_release_list_check(&list, "0.3.1", "x86_64").unwrap();
    let ReleaseCheckOutcome::Available(release) = outcome else {
        panic!("a newer release must be available, got {outcome:?}");
    };
    assert_eq!(release.version, "0.4.0");
    assert_eq!(release.asset_name, "SakuraStarter-0.4.0-x86_64.AppImage");
    assert_eq!(release.asset_size, Some(1234));
    // The same JSON on an aarch64 host picks the aarch64 asset.
    let arm = parse_release_list_check(&list, "0.3.1", "aarch64").unwrap();
    let ReleaseCheckOutcome::Available(arm_release) = arm else {
        panic!("aarch64 must also get its update");
    };
    assert_eq!(arm_release.asset_name, "SakuraStarter-0.4.0-aarch64.AppImage");
    // Same or older tags are honestly up to date.
    let same = r#"[{"tag_name": "v0.3.1", "assets": [{"name": "SakuraStarter-0.3.1.AppImage", "browser_download_url": "u", "size": 1}]}]"#;
    assert_eq!(
        parse_release_list_check(same, "0.3.1", "x86_64").unwrap(),
        ReleaseCheckOutcome::UpToDate
    );
    // The API's documented "no releases yet" body.
    assert_eq!(
        parse_release_list_check(
            r#"{"message": "Not Found", "documentation_url": "https://docs.github.com/rest"}"#,
            "0.3.1",
            "x86_64"
        )
        .unwrap(),
        ReleaseCheckOutcome::NoReleases
    );
    // Garbage is an error, never a silent "up to date".
    assert!(parse_release_list_check("not json", "0.3.1", "x86_64").is_err());
}

/// Family rule (v0.9.74/v0.9.77): the REAL bundled changelog answers this
/// build in BOTH languages — the first line names the running version,
/// and the cut is language-aware.
#[test]
fn the_bundled_changelog_answers_this_build_in_both_languages() {
    let current = env!("CARGO_PKG_VERSION");
    let en = changelog_notes(BUNDLED_CHANGELOG, "0.0.1", current, Language::En);
    assert!(!en.is_empty());
    assert!(
        en[0].starts_with(&format!("{current} — ")),
        "the English cut names this build first: {:?}",
        en.first()
    );
    let fa = changelog_notes(BUNDLED_CHANGELOG, "0.0.1", current, Language::Fa);
    assert!(!fa.is_empty());
    assert_eq!(fa.len(), en.len());
    // The shipped changelog carries the bilingual bullet markers.
    assert!(BUNDLED_CHANGELOG.contains("- fa:"));
    assert!(BUNDLED_CHANGELOG.contains("- en:"));
}

/// Family rule (v0.9.77): a remote note list filters by its `fa:` / `en:`
/// markers — each interface sees its own half, unmarked lines pass
/// through untouched.
#[test]
fn remote_note_lines_filter_by_their_language_markers() {
    let cleaned = vec![
        "fa: فچِ کانفیگ‌ها تمام شد".to_string(),
        "en: The config fetch finished".to_string(),
        "Auto-generated release notes line".to_string(),
    ];
    assert_eq!(
        lines_for_language(&cleaned, Language::Fa),
        vec![
            "فچِ کانفیگ‌ها تمام شد".to_string(),
            "Auto-generated release notes line".to_string(),
        ]
    );
    assert_eq!(
        lines_for_language(&cleaned, Language::En),
        vec![
            "The config fetch finished".to_string(),
            "Auto-generated release notes line".to_string(),
        ]
    );
}

// ── §21.9: the requirement manifest ────────────────────────────────────────

/// Family rule: the Starter's manifest is exactly the four shared rows —
/// the GUI runtime pair (Must/Gui), the terminal condition (Must/Tui) and
/// the shared clipboard bridge (Better/Shared).
#[test]
fn the_manifest_is_exactly_the_four_shared_rows() {
    let requirements = collect_requirements();
    let mut ids: Vec<&str> = requirements.iter().map(|item| item.id).collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        vec!["better-clipboard", "gui-gtk3", "gui-webkit2gtk", "tui-terminal"]
    );
    // Every row is complete and stable.
    for requirement in &requirements {
        assert!(!requirement.name.is_empty());
        assert!(!requirement.purpose.is_empty());
        assert!(!requirement.feature.is_empty());
        assert!(!requirement.packages.is_empty());
    }
    let row = |id: &str| requirements.iter().find(|item| item.id == id).unwrap();
    assert_eq!(row("gui-webkit2gtk").class, RequirementClass::Must);
    assert_eq!(row("gui-webkit2gtk").scope, RequirementScope::Gui);
    assert_eq!(row("gui-gtk3").class, RequirementClass::Must);
    assert_eq!(row("gui-gtk3").scope, RequirementScope::Gui);
    assert_eq!(row("tui-terminal").class, RequirementClass::Must);
    assert_eq!(row("tui-terminal").scope, RequirementScope::Tui);
    assert_eq!(row("better-clipboard").class, RequirementClass::Better);
    assert_eq!(row("better-clipboard").scope, RequirementScope::Shared);
}

/// Family rule: the frontend gate filters by scope — a missing GUI runtime
/// closes only the GUI gate, the TUI's terminal condition
/// (NotApplicable without a TTY) never blocks a desktop launch, and a
/// Better row never blocks anything.
#[test]
fn the_frontend_gate_filters_by_scope() {
    let mut requirements = collect_requirements();
    for requirement in &mut requirements {
        if requirement.class == RequirementClass::Must {
            requirement.status = RequirementStatus::Installed;
        }
    }
    assert!(frontend_gate(Frontend::Gui, &requirements).is_empty());
    assert!(frontend_gate(Frontend::Tui, &requirements).is_empty());
    // A missing GUI runtime closes only the GUI gate.
    for requirement in &mut requirements {
        if requirement.id == "gui-webkit2gtk" {
            requirement.status = RequirementStatus::Missing;
        }
    }
    assert_eq!(
        frontend_gate(Frontend::Gui, &requirements),
        vec!["gui-webkit2gtk"]
    );
    assert!(frontend_gate(Frontend::Tui, &requirements).is_empty());
    // The TUI row without a controlling TTY is NotApplicable and never
    // blocks the TUI's own gate.
    for requirement in &mut requirements {
        if requirement.id == "gui-webkit2gtk" {
            requirement.status = RequirementStatus::Installed;
        }
        if requirement.id == "tui-terminal" {
            requirement.status = RequirementStatus::NotApplicable;
        }
    }
    assert!(frontend_gate(Frontend::Tui, &requirements).is_empty());
    assert!(frontend_gate(Frontend::Gui, &requirements).is_empty());
    // A missing Better row never blocks a launch.
    for requirement in &mut requirements {
        if requirement.id == "better-clipboard" {
            requirement.status = RequirementStatus::Missing;
        }
    }
    assert!(frontend_gate(Frontend::Gui, &requirements).is_empty());
    assert!(frontend_gate(Frontend::Tui, &requirements).is_empty());
}

/// Family rule (v0.9.9): the setup record tracks the MANIFEST, not the
/// app version — a version bump alone never re-runs the first-run
/// screen, but a genuinely new mandatory requirement id does.
#[test]
fn the_setup_record_tracks_the_manifest_not_the_version() {
    let requirements = collect_requirements();
    let mut record = SetupRecord {
        completed: true,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        verified_must_ids: requirements
            .iter()
            .filter(|item| item.class == RequirementClass::Must)
            .map(|item| item.id.to_string())
            .collect(),
        ..SetupRecord::default()
    };
    assert!(record.is_valid(&requirements));
    record.app_version = "0.0.1".into();
    assert!(record.is_valid(&requirements), "a version bump alone is valid");
    record.completed = false;
    assert!(!record.is_valid(&requirements));
    record.completed = true;
    let mut grown = requirements.clone();
    grown.push(Requirement {
        id: "shared-future-dep",
        name: "future-dep",
        scope: RequirementScope::Shared,
        class: RequirementClass::Must,
        status: RequirementStatus::Missing,
        version: None,
        purpose: "introduced by a future update",
        feature: "invalidation test",
        packages: &[("upstream", "future-dep")],
    });
    assert!(
        !record.is_valid(&grown),
        "a new mandatory dependency must re-run the Requirements screen"
    );
}

// ── §21.6: the one persistence store ───────────────────────────────────────

fn test_paths(dir: &tempfile::TempDir) -> AppPaths {
    AppPaths {
        config_dir: dir.path().join("config"),
        data_dir: dir.path().join("data"),
        cache_dir: dir.path().join("cache"),
        settings_file: dir.path().join("config").join("settings.toml"),
        log_file: dir.path().join("data").join("starter.log"),
    }
}

/// Family rule: ONE shared save path for both frontends — a settings file
/// written through AppPaths round-trips every shared field, keeps unknown
/// future keys, lands atomically (no temp file survives) and is
/// owner-only.
#[test]
fn settings_round_trip_through_the_shared_store() {
    let dir = tempfile::tempdir().unwrap();
    let paths = test_paths(&dir);
    let mut settings = Settings::default();
    settings.theme = "crystal-rose".into();
    settings.appearance = "light".into();
    settings.material_style = "aero".into();
    settings.language = "fa".into();
    settings.update_check_interval_days = 3;
    settings
        .extra
        .insert("product_future_key".into(), toml::Value::Boolean(true));
    paths.save_settings(&settings).unwrap();
    let reloaded = paths.load_settings().unwrap();
    assert_eq!(reloaded.theme, "crystal-rose");
    assert_eq!(reloaded.appearance, "light");
    assert_eq!(reloaded.material_style, "aero");
    assert_eq!(reloaded.language, "fa");
    assert_eq!(reloaded.update_check_interval_days, 3);
    assert_eq!(
        reloaded.extra.get("product_future_key"),
        Some(&toml::Value::Boolean(true))
    );
    // The write was atomic: no temp file survives beside the settings.
    let leftovers: Vec<_> = std::fs::read_dir(dir.path().join("config"))
        .unwrap()
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().contains(".tmp"))
        .collect();
    assert!(leftovers.is_empty(), "atomic write left a temp file behind");
    // The file is owner-only.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&paths.settings_file)
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}

/// Family rule: a missing settings file answers the SYSTEM defaults (the
/// locale-suggested language), never an error — first run just works.
#[test]
fn a_missing_settings_file_answers_system_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let paths = test_paths(&dir);
    let settings = paths.load_settings().unwrap();
    assert!(matches!(settings.language.as_str(), "en" | "fa"));
    assert_eq!(settings.theme, "violet-purple");
    assert!(!paths.settings_file.exists());
}

/// Family rule: the AppPaths shape is the family's one identity tree —
/// the terminal tasks work area lives inside the config dir, beside the
/// settings file.
#[test]
fn terminal_tasks_live_inside_the_config_dir() {
    let paths = AppPaths::discover();
    assert!(paths.terminal_tasks_dir().starts_with(&paths.config_dir));
    assert!(paths.settings_file.starts_with(&paths.config_dir));
    assert!(paths.log_file.starts_with(&paths.data_dir));
}

// ── §22.16: the non-interactive CLI ────────────────────────────────────────

/// Family rule: the launcher flag vocabulary parses — frontend overrides,
/// the requirements screen, the theme/appearance overrides (through the
/// normal save path), and the TUI render flags ride the passthrough.
#[test]
fn the_flag_vocabulary_parses() {
    let args: Vec<String> = [
        "--gui",
        "--requirements",
        "--list-themes",
        "--theme",
        "crystal-rose",
        "--appearance",
        "light",
        "--ascii",
        "--no-color",
        "--cols",
        "100",
        "--rows",
        "30",
        "--lib-errors",
        "libwebkit2gtk-4.1.so.0",
    ]
    .iter()
    .map(|flag| flag.to_string())
    .collect();
    let parsed = parse_args(&args).unwrap();
    assert_eq!(parsed.frontend_override, Some(Frontend::Gui));
    assert!(parsed.requirements);
    assert_eq!(parsed.command, Some(NonInteractive::ListThemes));
    assert!(parsed.settings.is_some());
    // The theme override names a valid catalogue slug; a bogus one is
    // rejected with the slug in the message.
    assert!(parse_args(&["--theme".into(), "no-such-theme".into()])
        .unwrap_err()
        .to_string()
        .contains("no-such-theme"));
    assert!(parse_args(&["--appearance".into(), "sepia".into()]).is_err());
    // Unknown flags are rejected.
    assert!(parse_args(&["--wat".into()]).is_err());
    // The render flags ride the passthrough verbatim (each flag+value pair
    // collapses into one passthrough entry).
    let passthrough: Vec<String> = ["--ascii", "--no-color", "--cols", "100", "--rows", "30"]
        .iter()
        .map(|flag| flag.to_string())
        .collect();
    let parsed = parse_args(&passthrough).unwrap();
    assert_eq!(parsed.tui_passthrough.len(), 4);
    assert_eq!(parsed.tui_passthrough[2], "--cols 100");
    assert_eq!(parsed.tui_passthrough[3], "--rows 30");
}

/// Family rule: the non-interactive commands run against the shared Core
/// and answer their exit codes — --version names the product, --list-
/// themes lists the catalogue, --help prints the vocabulary.
#[test]
fn the_non_interactive_commands_run() {
    assert_eq!(run_command(&NonInteractive::Version).unwrap(), 0);
    assert_eq!(run_command(&NonInteractive::ListThemes).unwrap(), 0);
    assert_eq!(run_command(&NonInteractive::Help).unwrap(), 0);
    // The frontend binary names are the shipped pair.
    assert_eq!(Frontend::Gui.binary_name(), "sakura-starter-gui");
    assert_eq!(Frontend::Tui.binary_name(), "sakura-starter-tui");
    // And the build variant answers exactly the frontends that ride it.
    match BUILD_VARIANT {
        BuildVariant::Both => {
            assert!(Frontend::Gui.rides_this_build());
            assert!(Frontend::Tui.rides_this_build());
        }
        BuildVariant::GuiOnly => {
            assert!(Frontend::Gui.rides_this_build());
            assert!(!Frontend::Tui.rides_this_build());
        }
        BuildVariant::TuiOnly => {
            assert!(!Frontend::Gui.rides_this_build());
            assert!(Frontend::Tui.rides_this_build());
        }
    }
}

// ── §21.5: the bilingual catalogue ─────────────────────────────────────────

/// Family rule: EN and FA stay in parity for the fields the shared shell
/// renders — every spot-checked field is non-empty in BOTH languages.
#[test]
fn the_shared_shell_fields_exist_in_both_languages() {
    for lang in [Language::En, Language::Fa] {
        let t = texts(lang);
        for (name, value) in [
            ("nav_showcase", t.nav_showcase),
            ("nav_settings", t.nav_settings),
            ("nav_shortcuts", t.nav_shortcuts),
            ("nav_about", t.nav_about),
            ("nav_uninstall", t.nav_uninstall),
            ("brand_name", t.brand_name),
            ("window_title", t.window_title),
            ("show_intro", t.show_intro),
            ("sound_island", t.sound_island),
            ("sound_event_notify", t.sound_event_notify),
            ("product_name", t.product_name),
            ("update_check_not_configured", t.update_check_not_configured),
            ("open_install", t.open_install),
            ("open_uninstall", t.open_uninstall),
            ("search_kind_page", t.search_kind_page),
            ("category_appearance", t.category_appearance),
            ("app_version", t.app_version),
        ] {
            assert!(!value.is_empty(), "{lang:?} catalogue misses {name}");
        }
    }
    // The shipped identities are the Starter's own bilingual pair.
    assert_eq!(texts(Language::En).brand_name, "Sakura Starter");
    assert_eq!(texts(Language::Fa).brand_name, "پایهٔ ساکورا");
}

/// Family rule: language codes round-trip and Persian flips the direction
/// — from_code(code(lang)) is the identity, unknown codes fold to English.
#[test]
fn language_codes_round_trip_and_persian_flips_direction() {
    for lang in [Language::En, Language::Fa] {
        assert_eq!(Language::from_code(lang.code()), lang);
    }
    assert_eq!(Language::from_code("fa"), Language::Fa);
    assert_eq!(Language::from_code("FA"), Language::Fa);
    assert_eq!(Language::from_code("farsi"), Language::Fa);
    assert_eq!(Language::from_code("de"), Language::En);
    assert_eq!(Language::Fa.dir(), "rtl");
    assert!(Language::Fa.is_rtl());
    assert_eq!(Language::En.dir(), "ltr");
    assert!(!Language::En.is_rtl());
}

/// Family rule: the font stack serves the system and custom families —
/// Persian always resolves to the Persian-first stack, English keeps the
/// plain base stacks.
#[test]
fn the_font_stack_serves_system_and_custom_families() {
    assert!(Language::Fa.font_stack("system").contains("Vazirmatn"));
    assert!(Language::Fa.font_stack("custom").contains("Vazirmatn"));
    assert!(!Language::En.font_stack("system").contains("Vazirmatn"));
    assert!(Language::En.font_stack("system").contains("system-ui"));
    assert!(Language::En.font_stack("mono").contains("monospace"));
    // A custom family only resolves while fonts are actually bundled.
    let settings = Settings::default();
    if !cfg!(embedded_custom_fonts) {
        assert_eq!(settings.font_family, "system");
    }
}

// ── v0.9.96: the cleanup backend rides the one store ──────────────────────

/// Family rule: the cleaner's discovery rides the SAME AppPaths roots the
/// persistence layer owns — the settings/data/cache items are exactly the
/// shared store's directories, so an uninstall dismantles the store it
/// actually reads. (The item population, the backup cut and the re-arm
/// gate battery live in `services::cleaner`'s own test module.)
#[test]
fn cleanup_items_ride_the_shared_persistence_roots() {
    use sakura_starter_core::services::cleaner::discover_cleanup_items;
    let paths = AppPaths::discover();
    let items = discover_cleanup_items();
    let item = |id: &str| items.iter().find(|item| item.id == id).unwrap();
    assert!(item("settings").paths.contains(&paths.config_dir));
    assert!(item("data").paths.contains(&paths.data_dir));
    assert!(item("cache").paths.contains(&paths.cache_dir));
    // The ids stay unique — the UI keys its checkboxes on them.
    let mut ids: Vec<&str> = items.iter().map(|item| item.id.as_str()).collect();
    ids.sort_unstable();
    let count = ids.len();
    ids.dedup();
    assert_eq!(ids.len(), count);
}

// ── Version identity ────────────────────────────────────────────────────────

/// Family rule: the workspace manifest and the crate agree on the one
/// version — every crate in the family reads the same workspace value.
#[test]
fn the_workspace_version_is_the_crate_version() {
    let manifest: toml::Value = toml::from_str(include_str!("../../../Cargo.toml")).unwrap();
    let manifest_version = manifest["workspace"]["package"]["version"]
        .as_str()
        .unwrap();
    assert_eq!(manifest_version, env!("CARGO_PKG_VERSION"));
    // The updater's identity constant is the same value.
    assert_eq!(
        sakura_starter_core::services::updater::CURRENT_VERSION,
        env!("CARGO_PKG_VERSION")
    );
}
