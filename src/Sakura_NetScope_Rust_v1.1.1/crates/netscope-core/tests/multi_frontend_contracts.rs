//! Multi-frontend parity contracts (Blueprint 4.2.0 §§9.4, 21.9, 21.10, 22).
//!
//! These tests inspect both frontends' sources the same way the historical
//! GUI contracts do: the shared Core provides the runtime behaviour (covered
//! by its unit tests); these source-level assertions pin the two renderers
//! to the one shared registry, the shared About action row, the shared
//! Settings schema, the first-run Requirements screen and the frontend
//! handoff — the exact parity surface 4.1.0 mandates.

use sakura_netscope_core::shortcuts::{ShortcutAction, app_shortcuts, chord_action_for};

fn gui_app_source() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../netscope-gui/src/app/mod.rs"
    ))
    .expect("reading the GUI app source")
}

fn gui_pages_source() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../netscope-gui/src/ui/pages.rs"
    ))
    .expect("reading the GUI pages source")
}

fn tui_app_source() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../netscope-tui/src/app.rs"
    ))
    .expect("reading the TUI app source")
}

fn tui_about_source() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../netscope-tui/src/screens/about.rs"
    ))
    .expect("reading the TUI About source")
}

fn tui_settings_source() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../netscope-tui/src/screens/settings.rs"
    ))
    .expect("reading the TUI Settings source")
}

/// Remove formatting-only whitespace before checking source contracts.
/// `rustfmt` is free to wrap struct literals and calls across multiple lines;
/// these tests care about the shared action and its persistence intent, not
/// the renderer's line layout.
fn compact_rust_source(source: &str) -> String {
    source
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect()
}

fn launcher_source() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../netscope-launcher/src/main.rs"
    ))
    .expect("reading the launcher source")
}

// ── §22.17: GUI five actions; TUI four actions, in the mandated order ────

#[test]
fn gui_about_action_row_is_the_mandated_five_in_order() {
    let source = gui_pages_source();
    let start = source
        .find("class: \"about-actions\"")
        .expect("the About action row");
    // A bounded window over the row (the first closing brace only ends the
    // first button; the row's own close is further down). v0.9.70: the
    // FIRST action is a three-face match (Install / Installed / Update),
    // so the row grew — the window follows it. v0.9.78: the FIFTH slot is
    // the `about_switch_button` call — the button itself moved into the
    // full-build-only helper below the component (the single-frontend
    // builds compile that slot out), but the ROW still renders exactly
    // five actions in the mandated order.
    let row = &source[start..(start + 2400).min(source.len())];
    // The exact order: Install → Uninstall → Shortcuts → Learn → Switch to TUI.
    // (The Install face itself is the match's Install arm.)
    let positions = [
        (
            "install",
            row.find("install_open.set(true)").expect("Install first"),
        ),
        (
            "uninstall",
            row.find("AppPage::Uninstall").expect("Uninstall second"),
        ),
        (
            "shortcuts",
            row.find("AppPage::Shortcuts").expect("Shortcuts third"),
        ),
        (
            "learn",
            row.find("AppPage::Glossary").expect("Learn fourth"),
        ),
        (
            "switch",
            row.find("about_switch_button(")
                .expect("Switch to TUI fifth (the v0.9.78 helper slot)"),
        ),
    ];
    for pair in positions.windows(2) {
        assert!(
            pair[0].1 < pair[1].1,
            "About action {} must come before {}",
            pair[0].0,
            pair[1].0
        );
    }
    // The fifth action is the shared handoff, not a settings rewrite: the
    // full-build-only helper renders it through the SAME prop and caption.
    // (v0.9.78: the slot compiles out of single-frontend builds — the
    // variant battery below pins the cfg pair.)
    assert!(source.contains("fn about_switch_button("));
    assert!(source.contains("on_switch_interface.call(())"));
    assert!(source.contains("{t.switch_to_tui}"));
}

#[test]
fn tui_about_action_row_matches_the_blueprint_order() {
    let source = tui_about_source();
    let start = source
        .find("const ACTIONS")
        .expect("the TUI About action table");
    let end = source[start..]
        .find("];")
        .map(|i| start + i + 2)
        .unwrap_or(source.len());
    let table = &source[start..end];
    // v0.9.95: the setup lead is RETIRED — the setup page is the
    // NOT-INSTALLED boot gate, never an About entry (the report: «الان یه
    // گذینه توی about گذاشتی به اسم setup این احمقانه اس»); the row is the
    // classic Install → Uninstall → Glossary → Switch to GUI again.
    for label in ["Install", "Uninstall", "Glossary", "Switch to GUI"] {
        assert!(
            table.contains(label),
            "the TUI About row must contain {label}"
        );
    }
    assert!(
        !table.contains("Setup"),
        "the setup entry never rides the TUI About row (v0.9.95)"
    );
    assert!(
        source.contains("const ACTIONS: [(&str, &str); 4]"),
        "the TUI ACTIONS table must list exactly four actions (v0.9.95: the Setup lead retired)"
    );
    let ordered: Vec<usize> = ["Install", "Uninstall", "Glossary", "Switch to GUI"]
        .iter()
        .map(|label| table.find(label).expect("action label present"))
        .collect();
    for pair in ordered.windows(2) {
        assert!(
            pair[0] < pair[1],
            "the four actions must keep the mandated order"
        );
    }
    // Shortcuts stays available through the shared Ctrl+Shift+S registry
    // chord; Learn is represented by the shared localized Glossary page.
    assert!(source.contains("app_shortcuts()"));
    let compact = compact_rust_source(&source);
    assert!(
        compact.contains("state.send(CoreMsg::SwitchFrontend);"),
        "About must send the same restart-switch message as F1"
    );
    // v0.9.93: the Install and Uninstall buttons open the dedicated PAGES
    // (the GUI's own faces), never the retired About sub-tabs. v0.9.95:
    // the Setup page left the row — the not-installed boot gate
    // (setup.rs) is its only door, so no About arm navigates to it.
    assert!(compact.contains("Outcome::Go(Screen::Install)"));
    assert!(compact.contains("Outcome::Go(Screen::Uninstall)"));
    assert!(
        !compact.contains("Outcome::Go(Screen::Setup)"),
        "no About action opens the setup gate page (v0.9.95)"
    );
    // v0.9.95: the gate itself lives in the TUI app boot — the
    // not-installed check opens the Setup screen before the first frame.
    let app = tui_app_source();
    assert!(
        app.contains("screens::setup::gate_needed(&state.settings)"),
        "the boot gate asks the setup page's own not-installed check"
    );
}

// ── §22.9 (v0.9.1): the shared Settings schema — Appearance → Monitoring → VPN

#[test]
fn gui_settings_categories_are_appearance_monitoring_then_vpn() {
    let source = gui_pages_source();
    let start = source
        .find("let categories = [")
        .expect("the GUI category list");
    let end = source[start..]
        .find("];")
        .map(|i| start + i + 2)
        .unwrap_or(source.len());
    let list = &source[start..end];
    let appearance = list.find("\"appearance\"").expect("Appearance category");
    let monitoring = list.find("\"monitoring\"").expect("Monitoring category");
    let vpn = list.find("\"vpn\"").expect("VPN category");
    assert!(appearance < monitoring, "Appearance is the first category");
    assert!(monitoring < vpn, "VPN is the last category");
    // v0.9.1: the General (Default Interface) and Proxy categories were
    // removed from the GUI settings; the NetScope proxy island now lives at
    // the top of VPN, and the frontend switch stays on About/F1.
    assert!(!source.contains("\"general\", t.category_general"));
    assert!(!source.contains("fn GeneralSettings("));
    assert!(!source.contains("fn ScanningSettings("));
    assert!(source.contains("fn ProxyIsland("));
}

#[test]
fn tui_settings_keep_appearance_first_and_omit_gui_window_editors() {
    let source = tui_settings_source();
    // v0.9.12: the rows carry stable ids — `(SettingId, label, category)` —
    // and the section headers live in CATEGORY_ORDER. Appearance is still
    // the first group (Theme first, then the terminal background toggle),
    // then Sound (v0.9.83, replacing the retired language and Persian-font
    // rows), then Monitoring. The GENERAL category and its Default
    // interface row are GONE: the saved default changes only through the
    // About page and F1, never from Settings.
    let appearance = source
        .find("(SettingId::Theme, \"Theme\", \"appearance\")")
        .expect("Appearance group first");
    let terminal_background = source
        .find("(SettingId::TerminalBackground, \"Terminal background\", \"appearance\")")
        .expect("the v0.9.12 terminal background toggle in Appearance");
    let sound = source
        .find("(SettingId::SoundVolume, \"Volume\", \"appearance\")")
        .expect("the v0.9.83 Sound rows");
    let monitoring = source
        .find("(SettingId::RefreshInterval, \"Refresh interval\", \"monitoring\")")
        .expect("Monitoring group");
    assert!(appearance < terminal_background && terminal_background < sound);
    assert!(sound < monitoring, "MONITORING follows the Sound rows");
    assert!(
        !source.contains("SettingId::DefaultInterface"),
        "the Default interface row is gone from the TUI settings"
    );
    // The sectioned category order (v0.9.93: the TUI mirrors the GUI's OWN
    // three tabs — Personalization, Monitoring, VPN; the SCANNING and
    // SECURITY & SSH categories are gone: the scan flags are the GUI
    // dashboard's own toggles and the key-backup row lives in the SSH
    // page's Advanced menu). The Sound rows ride the FIRST tab, exactly
    // like the GUI's Personalization page.
    let order_start = source.find("const CATEGORY_ORDER").expect("category order");
    let order = &source[order_start..];
    let mut cursor = 0usize;
    for (key, header) in [
        ("appearance", "PERSONALIZATION"),
        ("monitoring", "MONITORING"),
        ("vpn", "VPN"),
    ] {
        let entry = order[cursor..]
            .find(&format!("(\"{key}\", \"{header}\")"))
            .unwrap_or_else(|| panic!("the {key} category in CATEGORY_ORDER"));
        cursor += entry + 1;
    }
    let order_end = order.find("];").unwrap_or(order.len());
    assert!(
        !order[..order_end].contains("\"general\""),
        "no GENERAL category remains"
    );
    assert!(
        !order[..order_end].contains("\"scanning\""),
        "v0.9.93: the SCANNING category is gone (the report's own cut)"
    );
    assert!(
        !order[..order_end].contains("\"security\""),
        "v0.9.93: the SECURITY category is gone — the row lives in the SSH page"
    );
    assert!(
        !source.contains("SettingId::ScanGlobalProviders"),
        "the scan-flag rows left the TUI settings"
    );
    assert!(
        !source.contains("SettingId::SshKeyBackup"),
        "the key-backup row left the TUI settings (the SSH Advanced menu owns it)"
    );
    assert!(
        source.contains("(SettingId::SoundVolume, \"Volume\", \"appearance\")"),
        "the Sound island's rows ride the Personalization tab, like the GUI"
    );
    // v0.9.84: the proxy compose rows retired — the NetScope proxy is a
    // saved prefix (the sub-page) exactly like the GUI, and the renamed
    // monitoring pill rides the tab with the GUI's own caption.
    assert!(
        source.contains("(SettingId::ProxyPrefixes, \"NetScope proxy\", \"vpn\")"),
        "the NetScope proxy row rides the VPN category"
    );
    assert!(
        source.contains("(SettingId::ProxyForProbes, \"Prefix for monitoring\", \"vpn\")"),
        "the monitoring pill keeps the GUI's renamed caption"
    );
    assert!(
        source.contains("(SettingId::ManageTargets, \"Manage items\", \"monitoring\")"),
        "the manage action row rides the Monitoring category"
    );
    assert!(!source.contains("SettingId::ProxyHost"));
    assert!(!source.contains("SettingId::ProxyType"));
    // GUI-window preferences remain owned and editable only by the GUI. The
    // TUI shows terminal-relevant settings, not duplicate window controls.
    let rows_start = source.find("const ROWS").expect("TUI Settings rows");
    let rows_end = source[rows_start..]
        .find("];")
        .map(|i| rows_start + i + 2)
        .unwrap_or(source.len());
    let rows = &source[rows_start..rows_end];
    for scoped in [
        "UI scale · GUI window",
        "Density · GUI window",
        "Font family · GUI window",
        "Font size · GUI window",
        "Line height · GUI window",
        "Native title bars · GUI window",
        "Built-in window controls · GUI window",
        "Control size · GUI window",
        "Control gap · GUI window",
        "Control order · GUI window",
        "Control style · GUI window",
        "Animation level · GUI window",
        "Reduced motion · GUI window",
    ] {
        assert!(
            !rows.contains(scoped),
            "the TUI must not create a duplicate editor for '{scoped}'"
        );
    }
}

// ── §9.4: one shared shortcut registry drives both input adapters ───────────

#[test]
fn every_shared_chord_resolves_through_the_one_registry() {
    // The TUI resolves Ctrl chords through `TuiKey::shared_action`, which
    // calls the same `chord_action_for` the GUI's WebView listener matches
    // against. Every modifier binding in the registry must therefore resolve
    // here — a binding that does not would be unreachable in the TUI.
    for binding in app_shortcuts() {
        if binding.needs_modifier && !binding.shift {
            assert_eq!(
                chord_action_for(binding.browser_code, true),
                Some(binding.action),
                "the shared chord {} must resolve through the registry",
                binding.id
            );
        }
    }
}

#[test]
fn the_4_1_0_shared_chord_set_is_registered() {
    let registry = app_shortcuts();
    let has = |id: &str| registry.iter().any(|binding| binding.id == id);
    // v0.9.97: the switch entry rides the FULL build only — a
    // single-frontend build has no sibling to switch to (v0.9.78), so
    // the battery asserts its presence under Both and its ABSENCE
    // under the single variants (the same runtime const the TUI's own
    // render battery reads).
    let full_build = sakura_netscope_core::cli::BUILD_VARIANT
        == sakura_netscope_core::cli::BuildVariant::Both;
    let mut expected = vec![
        "open-search",           // Ctrl+F
        "quit-application",      // Ctrl+Q
        "open-about",            // Ctrl+0
        "open-settings",         // Ctrl+,
        "paste",                 // Ctrl+V
        "copy-row-address",      // Ctrl+C
        "theme-previous",        // Ctrl+←
        "theme-next",            // Ctrl+→
        "appearance-toggle",     // Ctrl+↑
        "appearance-toggle-alt", // Ctrl+↓
        "language-toggle",       // Ctrl+L
    ];
    if full_build {
        // F1 (v0.8.0: the frontend switch) — both-builds only.
        expected.push("switch-interface");
    }
    for id in expected {
        assert!(has(id), "the shared registry must contain {id}");
    }
    // Ctrl+1…Ctrl+9 cover the canonical page order (and only that).
    let sidebar = sakura_netscope_core::shortcuts::sidebar_pages();
    for (index, page) in sidebar.iter().enumerate() {
        assert_eq!(
            chord_action_for(&format!("Digit{}", index + 1), true),
            Some(ShortcutAction::NavigatePage { page: *page })
        );
    }
}

#[test]
fn tui_dispatches_through_the_shared_registry_and_owns_the_q_alias() {
    let source = tui_app_source();
    // The shared registry is consulted before any screen-local handling.
    assert!(
        source.contains("key.shared_action()"),
        "the TUI must resolve chords through the shared registry"
    );
    // The q/Q quick-quit alias exists and is suppressed while text input owns
    // focus (Blueprint 4.1.0 §22.7).
    let alias = source
        .find("matches!(key, TuiKey::Char('q') | TuiKey::Char('Q'))")
        .expect("the q quick-quit alias");
    let text_guard = source
        .find("let text_input =")
        .expect("the text-input guard");
    assert!(
        text_guard < alias,
        "the text-input guard runs before the q alias"
    );
    // The legacy renderer-specific theme keys are retired for good.
    assert!(
        !source.contains("TuiKey::Char(',') =>"),
        "the legacy ',' theme key must not be bound"
    );
    assert!(
        !source.contains("TuiKey::Char('.') =>"),
        "the legacy '.' theme key must not be bound"
    );
    assert!(
        !source.contains("TuiKey::Char('/') =>"),
        "the legacy '/' appearance key must not be bound"
    );
}

#[test]
fn gui_dispatches_the_new_shared_chords() {
    let source = gui_app_source();
    for case in [
        "\"quit-application\"",
        "\"open-about\"",
        "\"switch-interface\"",
    ] {
        assert!(
            source.contains(case),
            "the GUI shortcut listener must dispatch {case}"
        );
    }
}

// ── v0.9.83: the English-only terminal ───────────────────────────────────

#[test]
fn tui_is_english_only_with_no_rtl_pipeline() {
    // v0.9.83: the Persian terminal is RETIRED — the TUI renders the
    // English catalogue no matter what the shared settings say (the
    // `language` preference belongs to the GUI's bilingual interface).
    // The shaping modules, the RTL mirror and the embedded kitty-font
    // pack are gone from the tree, and the language row is gone from the
    // Settings screen.
    let tui_lib = include_str!("../../netscope-tui/src/lib.rs");
    assert!(!tui_lib.contains("pub mod rtl"));
    assert!(!tui_lib.contains("pub mod persian_shaper"));
    assert!(!tui_lib.contains("pub mod persian_font"));
    let app = tui_app_source();
    assert!(
        app.contains("pub fn language(&self) -> sakura_netscope_core::i18n::Language {\n        sakura_netscope_core::i18n::Language::En\n    }"),
        "language() answers English for the whole terminal, unconditionally"
    );
    assert!(!app.contains("mirror_frame"), "the RTL mirror is retired");
    // The settings rows carry the stable English identity, with no
    // language or Persian-font row anywhere.
    let settings = tui_settings_source();
    assert!(!settings.contains("(SettingId::Language,"));
    assert!(!settings.contains("(SettingId::PersianFontKitty,"));
    assert!(!settings.contains("Language::Fa"));
    // The workspace keeps both language catalogues for the GUI.
    let i18n = include_str!("../src/i18n.rs");
    assert!(i18n.contains("pub const EN: Texts"));
    assert!(i18n.contains("pub const FA: Texts"));
}

#[test]
fn tui_sound_and_notifications_arrive_with_the_english_only_rework() {
    // v0.9.83: the TUI joins the sound system — the announce_done moments
    // (a finished fetch/speed/mirror round), the Sound settings category
    // and the customize sub-page (no click family — a terminal has no
    // pointer events).
    let app = tui_app_source();
    for anchor in [
        "sound::announce_done(\n                SoundEvent::ConfigFetchDone,",
        "SoundEvent::SpeedTestDone,",
        "SoundEvent::MirrorTestDone,",
        "RunSoundCatalogRefresh",
        "RunUpdateCheck {",
    ] {
        assert!(app.contains(anchor), "the app shell must wire {anchor}");
    }
    let settings = tui_settings_source();
    // v0.9.93: the Sound rows ride the PERSONALIZATION tab (the GUI's own
    // first Settings tab carries the Sound island) — the standalone Sound
    // category retired with the GUI-mirroring cut.
    assert!(
        settings.contains("(SettingId::SoundVolume, \"Volume\", \"appearance\")"),
        "the Personalization tab carries the master volume row"
    );
    assert!(
        settings.contains("(SettingId::SoundCustomize, \"Customize sound\", \"appearance\")"),
        "the customize action row rides the Personalization tab"
    );
    assert!(
        settings.contains("const CUSTOMIZE_EVENTS: [SoundEvent; 6]"),
        "the customize sub-page lists the six notification/completion events"
    );
    assert!(!settings.contains("SoundEvent::Click"));
    // The dashboard rework: the one-row map and the stretched panels
    // (v0.9.84: the stretch rule lives on in the four-preset grid — the
    // islands still own the whole screen, only the two-row footer stays).
    // v0.9.88 reworded the header comment (the footer became the shared
    // global-shortcuts island opening the frame) — the anchor follows.
    let dashboard = include_str!("../../netscope-tui/src/dashboard.rs");
    assert!(
        dashboard.contains("the panels STRETCH — the content page and the islands own the"),
        "the panels fill the whole screen"
    );
    assert!(
        dashboard.contains("the 2×2 preset grid"),
        "the four preset islands lay out as a 2×2 grid on wide terminals"
    );
    let screens = include_str!("../../netscope-tui/src/screens/mod.rs");
    assert!(
        screens.contains("pub const NAV_ISLAND_ROWS: usize = 3;"),
        "the navigation map owns its three-row island (v0.9.88)"
    );
    // The About page carries the update center (the three-face button,
    // the interval ladder); v0.9.86 moved the offer/download flow into
    // the shared update popup (`screens/update.rs`) — the About page
    // opens it, the popup drives the install.
    let about = include_str!("../../netscope-tui/src/screens/about.rs");
    assert!(about.contains("fn first_action_label"));
    assert!(about.contains("UpdatePopupPhase::Offer"));
    // v0.9.93: the interval ladder moved with the install tab into the
    // dedicated Install page (the GUI dialog's own row).
    let install_page = include_str!("../../netscope-tui/src/screens/install.rs");
    assert!(install_page.contains("const UPDATE_INTERVAL_RUNGS"));
    let update_popup = include_str!("../../netscope-tui/src/screens/update.rs");
    assert!(
        update_popup.contains("CoreMsg::RunUpdateInstall"),
        "the popup's accept drives the remote install"
    );
    assert!(
        update_popup.contains("CoreMsg::RunUpdateLocalInstall"),
        "the popup's accept drives the local install"
    );
}

#[test]
fn tui_glyph_mode_is_a_plain_on_off_shipping_unicode() {
    let model = include_str!("../src/model/settings.rs");
    assert!(
        model.contains("tui_glyph_mode: \"unicode\".into()"),
        "the shipped glyph default is Unicode (ASCII art off)"
    );
    assert!(
        !model.contains("\"auto\" | \"unicode\" | \"ascii\""),
        "the retired auto detection is not a valid value any more"
    );
    let glyphs = include_str!("../../netscope-tui/src/glyphs.rs");
    assert!(
        glyphs.contains("eq_ignore_ascii_case(\"ascii\")"),
        "resolve is a plain two-way choice"
    );
    assert!(
        !glyphs.contains("unicode_likely"),
        "the locale auto detection is gone"
    );
}

#[test]
fn terminal_background_ships_one_painted_custom_surface() {
    let model = include_str!("../src/model/settings.rs");
    assert!(
        model.contains("tui_terminal_background_dark: \"custom\".into()"),
        "Dark ships the painted custom background (v0.9.13), so the light/dark toggle flips the palette only"
    );
    let theme = include_str!("../../netscope-tui/src/theme.rs");
    assert!(
        theme.contains("v0.9.13: one painted background everywhere"),
        "every painted surface carries the ONE canvas colour"
    );
    assert!(
        theme.contains(
            "pub fn shipped_default(_appearance: Appearance) -> Self {\n        Self::Custom\n    }"
        ),
        "the shipped default is Custom for BOTH appearances"
    );
}

// ── §9.4: Esc returns exactly one navigation level ──────────────────────────

#[test]
fn tui_esc_pops_the_navigation_stack_instead_of_jumping_home() {
    let source = tui_app_source();
    assert!(
        source.contains("pub nav_stack: Vec<Screen>"),
        "the TUI keeps a navigation return stack"
    );
    assert!(
        source.contains("Outcome::Back => {\n            state.pop_navigation();"),
        "Back pops exactly one navigation level"
    );
    assert!(
        !source.contains(
            "state.screen = Screen::Dashboard;\n                screens::Outcome::Redraw"
        ),
        "no unconditional jump home may remain"
    );
}

// ── §§21.9–21.10: first-run Requirements, gates and the handoff ─────────────

#[test]
fn launcher_gates_first_run_and_frontends_on_requirements() {
    let source = launcher_source();
    assert!(
        source.contains("first_run_needed(&requirements)"),
        "the launcher validates the persisted setup record"
    );
    assert!(
        source.contains("should_show_gui_first_run_setup"),
        "automatic first-run onboarding is GUI-only"
    );
    assert!(
        source.contains("open_gui_first_run_setup(&requirements)"),
        "the GUI owns the automatic first-run setup screen"
    );
    assert!(
        source.contains("frontend_gate(frontend, &requirements)"),
        "a frontend with missing mandatory requirements never starts"
    );
    assert!(
        source.contains("open_requirements_screen(&requirements)"),
        "the recovery route opens the Requirements screen"
    );
    assert!(
        source.contains("\"--requirements\""),
        "the launcher dispatches the --requirements flag"
    );
}

#[test]
fn both_frontends_switch_through_the_one_restart_routine() {
    let gui = gui_app_source();
    let tui = tui_app_source();
    // v0.9.7: the switch is a restart. Both frontends call the ONE shared
    // Core routine; no frontend consumes records or acknowledges readiness
    // anymore — the persisted default is the transaction.
    assert!(
        !tui.contains("handoff::consume_handoff()"),
        "the TUI consumes no handoff record"
    );
    assert!(
        !gui.contains("handoff::consume_handoff()"),
        "the GUI consumes no handoff record"
    );
    assert!(
        tui.contains("fn start_interface_switch"),
        "the TUI implements the restart-based switch"
    );
    assert!(
        tui.contains("handoff::restart_in_frontend(Frontend::Gui)"),
        "the TUI runs the shared Core restart routine"
    );
    assert!(
        gui.contains("fn switch_to_tui"),
        "the GUI implements the Switch to TUI restart"
    );
    // The shared action id is one value, not two ad-hoc paths.
    let handoff_source = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/services/handoff.rs"
    ))
    .unwrap();
    assert!(
        handoff_source.contains("pub const ACTION_SWITCH_FRONTEND: &str = \"switch-frontend\";")
    );
    // The Core routine owns the whole transaction: gate, flip, persist,
    // detached launcher spawn, rollback on failure.
    assert!(
        handoff_source.contains("pub fn restart_in_frontend(target: Frontend)"),
        "the Core owns the one restart routine"
    );
    assert!(
        handoff_source.contains("fn spawn_detached"),
        "the restart spawn is detached from the caller's terminal lifecycle"
    );
    assert!(!handoff_source.contains("wait_for_ack"));
    assert!(!handoff_source.contains("write_handoff"));
}

#[test]
fn setup_record_invalidates_when_the_mandatory_manifest_grows() {
    use sakura_netscope_core::services::requirements::{
        Requirement, RequirementClass, RequirementScope, RequirementStatus, SetupRecord,
        collect_requirements,
    };
    let requirements = collect_requirements();
    let must_ids = || {
        requirements
            .iter()
            .filter(|item| item.class == RequirementClass::Must)
            .map(|item| item.id.to_string())
            .collect::<Vec<_>>()
    };
    let record = SetupRecord {
        schema_version: 1,
        completed: true,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        verified_must_ids: must_ids(),
    };
    assert!(record.is_valid(&requirements));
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

// ── v0.8.0: F1 is the shared frontend switch in BOTH frontends ──────────────

#[test]
fn f1_resolves_the_shared_switch_action_in_the_one_registry() {
    // The single registry lookup both input adapters call resolves the plain
    // F1 function key to the switch action — never a renderer-local branch.
    // v0.9.97: the switch rides the FULL build only (v0.9.78 — a
    // single-frontend build has no sibling), so F1 resolves to the
    // action under Both and to NOTHING under the single variants.
    let full_build = sakura_netscope_core::cli::BUILD_VARIANT
        == sakura_netscope_core::cli::BuildVariant::Both;
    assert_eq!(
        chord_action_for("F1", false),
        if full_build {
            Some(ShortcutAction::SwitchInterface)
        } else {
            None
        }
    );
    assert_eq!(chord_action_for("F1", true), None);
}

#[test]
fn tui_dispatches_f1_through_the_registry_without_a_local_branch() {
    let source = tui_app_source();
    let compact = compact_rust_source(&source);
    assert!(
        compact.contains(
            "ShortcutAction::SwitchInterface=>{state.send(CoreMsg::SwitchFrontend);true}"
        ),
        "the TUI dispatches F1 through the shared restart-switch message"
    );
    // The renderer-local F1 branch is gone: the chord resolves through
    // `TuiKey::shared_action` like every other cross-frontend chord.
    assert!(
        !source.contains("if key == TuiKey::F(1) {"),
        "no renderer-local F1 branch may remain in the TUI"
    );
    // The restart switch has no in-flight acknowledgement state anymore —
    // the flip, spawn and quit are one synchronous transaction.
    assert!(
        !source.contains("pub handoff_in_flight: bool"),
        "no handoff wait state may remain in the TUI"
    );
}

#[test]
fn the_tui_switch_paths_are_about_and_f1_only() {
    let source = tui_settings_source();
    let compact = compact_rust_source(&source);
    // v0.9.12: Settings no longer switches frontends at all — the Default
    // interface row is gone and every settings change just persists.
    assert!(
        !compact.contains("state.send(CoreMsg::SwitchFrontend);"),
        "Settings must not switch frontends any more — About/F1 own that"
    );
    assert!(
        !source.contains("SettingId::DefaultInterface"),
        "no Default interface row may remain in the TUI settings"
    );
    assert!(
        !source.contains("handoff_previous_default"),
        "no handoff rollback slots may remain — the Core routine owns rollback"
    );
    assert!(
        source.contains("state.save_settings();"),
        "settings changes still use the shared persistence path"
    );
    // The About action and F1 remain the two switch paths.
    let about = include_str!("../../netscope-tui/src/screens/about.rs");
    assert!(
        compact_rust_source(&about).contains("state.send(CoreMsg::SwitchFrontend);"),
        "the About action still runs the shared restart switch"
    );
    assert!(
        tui_app_source().contains("start_interface_switch(state)"),
        "all TUI switches use the one shared restart implementation"
    );
}

#[test]
fn the_gui_about_and_f1_switches_use_the_same_persistent_intent() {
    // About and F1 both persist the target frontend as the next
    // ordinary-launch default through the same restart helper.
    let source = gui_pages_source();
    assert!(
        source.contains("on_switch_interface.call(())"),
        "the About action still invokes the shared restart switch"
    );
    let app = gui_app_source();
    assert_eq!(
        app.matches("switch_to_tui(&settings_snapshot, true)")
            .count(),
        2,
        "About and F1 must use the same restart switch helper"
    );
    assert!(
        app.contains("restart_in_frontend(Frontend::Tui)"),
        "the GUI runs the shared Core restart routine"
    );
}

// ── v0.8.0: one window identity for both frontends' windows ─────────────────

#[test]
fn every_frontend_window_carries_the_one_product_identity() {
    use sakura_netscope_core::platform::{APP_WINDOW_IDENTITY, desktop_entry_contents};
    let gui_main = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../netscope-gui/src/main.rs"
    ))
    .unwrap();
    // The GUI window: GTK3 derives Wayland app_id / X11 WM_CLASS from the
    // prgname, which the GUI sets to the canonical identity.
    assert!(
        gui_main.contains("glib::set_prgname(Some(platform::APP_WINDOW_IDENTITY))"),
        "the GUI sets its window identity before the first window is realized"
    );
    // The desktop entry groups matching windows under the app icon; the icon
    // reference is either an absolute path (v0.9.4 install flow) or the bare
    // theme name — both identify the same artwork.
    let entry = desktop_entry_contents("/opt/SakuraNetScope.AppImage", None);
    assert!(entry.contains(&format!("StartupWMClass={APP_WINDOW_IDENTITY}")));
    assert!(entry.contains("Icon=sakura-netscope"));
    let entry_with_icon = desktop_entry_contents(
        "/opt/SakuraNetScope.AppImage",
        Some(std::path::Path::new(
            "/home/u/.local/share/icons/hicolor/256x256/apps/sakura-netscope.png",
        )),
    );
    assert!(entry_with_icon.contains("Icon=/home/u/.local/share/icons"));
    // The terminal launcher asks supported terminals for the same class.
    let platform_source =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/platform/mod.rs"))
            .unwrap();
    assert!(
        platform_source.contains("fn terminal_identity_args(terminal: &str)"),
        "terminal windows carry the product identity through class flags"
    );
    for flag in ["--class", "--app-id"] {
        assert!(
            platform_source.contains(flag),
            "the terminal identity mapping uses {flag}"
        );
    }
}

// ── v0.9.78: the FRONTEND VARIANTS — both / gui / tui, one tree ─────────────
//
// The field report: «موقع بیلد کردن با build.sh برنامه بیاد بپرسه کامل باشه
// برنامه یا فقط gui رو داشته باشه یا tui یعنی جدا جدا بشه کامپایل کرد
// برنامه رو» + «توی gui و tui توی بخش about قراره یه دکمه باشه به اسم
// switch to که بین gui و tui سویچ میکنه کاربر رو همین کارو f1 هم میکنه.
// ما میایم این دوتا دکمه و شورتکات رو فقط برای full build میزاریم».

#[test]
fn v0978_frontend_variants_are_compile_time_and_both_is_the_default() {
    let core_build = include_str!("../../netscope-core/build.rs");
    let gui_build = include_str!("../../netscope-gui/build.rs");
    let tui_build = include_str!("../../netscope-tui/build.rs");
    let launcher_build = include_str!("../../netscope-launcher/build.rs");
    // Every crate's build script emits the SAME three cfgs from the one
    // SAKURA_VARIANT env, and an unknown/unset value folds to "both".
    for (name, source) in [
        ("core", core_build),
        ("gui", gui_build),
        ("tui", tui_build),
        ("launcher", launcher_build),
    ] {
        assert!(
            source.contains("cargo:rerun-if-env-changed=SAKURA_VARIANT"),
            "{name} build.rs watches SAKURA_VARIANT"
        );
        assert!(
            source.contains("cargo:rustc-cfg=sakura_variant_{variant}"),
            "{name} build.rs emits the variant cfg"
        );
        assert!(
            source.contains("_ => \"both\","),
            "{name} build.rs defaults an unknown variant to BOTH (the full build)"
        );
    }
    // The check-cfg lint lists accept the new cfgs in every crate.
    for (name, source) in [
        ("core", include_str!("../../netscope-core/Cargo.toml")),
        ("gui", include_str!("../../netscope-gui/Cargo.toml")),
        ("tui", include_str!("../../netscope-tui/Cargo.toml")),
        (
            "launcher",
            include_str!("../../netscope-launcher/Cargo.toml"),
        ),
    ] {
        assert!(
            source.contains("'cfg(sakura_variant_both, sakura_variant_gui, sakura_variant_tui)'"),
            "{name} Cargo.toml declares the variant cfgs to the lint"
        );
    }
}

#[test]
fn v0978_the_switch_affordances_are_full_build_only() {
    // GUI: the About fifth slot is a cfg-gated helper (button + caption
    // inside `sakura_variant_both`, an empty node otherwise).
    let gui_pages = gui_pages_source();
    assert!(gui_pages.contains("#[cfg(sakura_variant_both)]\nfn about_switch_button"));
    assert!(gui_pages.contains("#[cfg(not(sakura_variant_both))]\nfn about_switch_button"));
    assert!(gui_pages.contains("VNode::empty()"));
    // TUI: the fourth ACTIONS row (Switch to GUI) exists only in the full
    // build; the single-frontend table keeps the first three (v0.9.95: the
    // Setup lead retired with the not-installed boot gate, so the pair is
    // 4/3).
    let tui_about = tui_about_source();
    assert!(tui_about.contains("#[cfg(sakura_variant_both)]\nconst ACTIONS: [(&str, &str); 4]"));
    assert!(
        tui_about.contains("#[cfg(not(sakura_variant_both))]\nconst ACTIONS: [(&str, &str); 3]")
    );
    assert!(tui_about.contains("#[cfg(sakura_variant_both)]\nfn actions_lang"));
    assert!(tui_about.contains("#[cfg(not(sakura_variant_both))]\nfn actions_lang"));
    // Core: the shared F1 binding is pushed ONLY in the full build.
    let shortcuts = include_str!("../src/shortcuts.rs");
    assert!(
        shortcuts.contains("#[cfg(sakura_variant_both)]\n    list.push(ShortcutBinding {\n        id: \"switch-interface\","),
        "the F1 switch chord is full-build only"
    );
    // Launcher: a single-frontend build IS its frontend — the saved
    // default cannot point at a binary the AppImage does not carry.
    let launcher = launcher_source();
    assert!(launcher.contains("#[cfg(sakura_variant_gui)]"));
    assert!(launcher.contains("#[cfg(sakura_variant_tui)]"));
    assert!(launcher.contains("#[cfg(sakura_variant_both)]"));
}

#[test]
fn v0978_build_sh_asks_the_variant_and_packages_it() {
    let build = include_str!("../../../build.sh");
    // The three flags + the both default.
    for flag in ["--both", "--gui", "--tui"] {
        assert!(
            build.contains(&format!("{flag})")),
            "build.sh accepts {flag}"
        );
    }
    assert!(build.contains("FRONTEND_VARIANT=\"both\""));
    // The interactive menu asks, and 1 = both (the report: «با زدن ۱ both
    // کامپایل کنه»).
    assert!(build.contains("── Frontend variant ─"));
    assert!(build.contains("VARIANT_PICK=\"$(ask_choice 'Your choice' 1 1 2 3)\""));
    // The compile and the AppDir carry ONLY the chosen pair, and the
    // variant rides the cargo invocation (the compile-time cfg).
    assert!(build.contains("SAKURA_VARIANT=\"$FRONTEND_VARIANT\" cargo build"));
    assert!(build.contains("for B in \"${BINS[@]}\"; do"));
    // Tests stay full-build (the contract batteries pin the complete
    // product; a headless TUI-only build cannot compile the GUI crate).
    assert!(build.contains("-p sakura-netscope-core -p sakura-netscope-tui"));
    assert!(build.contains("-p sakura-netscope-core -p sakura-netscope-gui"));
    // A TUI-only AppImage launches inside a terminal (Terminal=true).
    assert!(build.contains("DESKTOP_TUI"));
    assert!(build.contains("Terminal=true"));
    // The single-frontend artifacts name themselves (-gui / -tui).
    assert!(build.contains("MODE_SUFFIX=\"${MODE_SUFFIX}-gui\""));
    assert!(build.contains("MODE_SUFFIX=\"${MODE_SUFFIX}-tui\""));
    // The GTK/WebKit preflight is skipped for a TUI-only build (a headless
    // machine may build it).
    assert!(build.contains("[[ \"$FRONTEND_VARIANT\" != \"tui\" ]]"));
}

// ── v0.9.96: the build variant answers before the question is asked ─────────

/// v0.9.96 (the report: «وقتی برنامه رو gui یا tui خالی کامپایل میکنی هنوز
/// گذینه ی chose tui یا chose gui هست … بهتره هم توی ستاپ gui هم tui کاری
/// کنه که تشیص بده که کامپایل کامله یا فقط یه بخش»): ONE shared build
/// identity answers "which frontends ride this AppImage", both setup pages
/// hide the Default-interface choice when the answer is a single frontend,
/// and the shared validator repairs even a VALID stale saved value.
#[test]
fn v0996_the_setup_interface_choice_rides_the_full_build_only() {
    // Core: the ONE shared identity — the enum, the const, the per-frontend
    // question — plus the validator's repair of a stale saved default.
    let cli = include_str!("../src/cli.rs");
    assert!(cli.contains("pub enum BuildVariant"));
    assert!(cli.contains("pub const BUILD_VARIANT: BuildVariant"));
    assert!(cli.contains("pub fn rides_this_build(self) -> bool"));
    let model = include_str!("../src/model/settings.rs");
    assert!(
        model.contains("BuildVariant::GuiOnly => self.default_interface = \"gui\".into()"),
        "a GUI-only build repairs a stale saved default"
    );
    assert!(
        model.contains("BuildVariant::TuiOnly => self.default_interface = \"tui\".into()"),
        "a TUI-only build repairs a stale saved default"
    );
    // GUI: the setup footer's Default-interface dropdown renders only
    // inside the full-build conditional.
    let gui = gui_app_source();
    assert!(
        gui.contains("if sakura_netscope_core::cli::BUILD_VARIANT\n                                    == sakura_netscope_core::cli::BuildVariant::Both {"),
        "the GUI setup gates the interface choice on the shared build variant"
    );
    // TUI: the same gate — a const the choices row and the focus walk read.
    let tui_setup = include_str!("../../netscope-tui/src/screens/setup.rs");
    assert!(
        tui_setup.contains("const INTERFACE_CHOICE_RIDES: bool ="),
        "the TUI setup names its own variant gate"
    );
    assert!(
        tui_setup.contains("if INTERFACE_CHOICE_RIDES {"),
        "the TUI setup's choices row gates the interface segment"
    );
}

/// v0.9.96 (the report: «وقتی حذف میکنی دیگه setup نشون نمیده انگار هنوز
/// فایل هایی هست از این برنامه توی جایی که کانفیگ هاشو سیو میکنه»): an
/// uninstall that dismantles the install footprint re-arms BOTH first-run
/// gates — the requirements setup record and the TUI's answered marker —
/// through the ONE shared cleaner both frontends ride.
#[test]
fn v0996_uninstall_rearms_the_first_run_gates() {
    let cleaner = include_str!("../src/services/cleaner.rs");
    // The footprint membership, the pure decision and the re-arm itself.
    assert!(cleaner.contains("fn is_install_footprint_item(id: &str) -> bool"));
    assert!(cleaner.contains("fn should_rearm_setup_gates("));
    assert!(cleaner.contains("fn rearm_setup_gates_at(record: &Path"));
    assert!(cleaner.contains("fn rearm_setup_gates_if_uninstalled("));
    // Both markers are cleared: the requirements record file…
    assert!(cleaner.contains("setup_record_path()"));
    // …and the TUI's answered gate marker inside the settings.
    assert!(cleaner.contains("tui_setup_answered = false"));
    // BOTH removal runs keep the watch and fire the re-arm (the GUI and
    // the TUI share these two doors into the same backend).
    assert!(cleaner.contains("rearm_setup_gates_if_uninstalled(footprint_removed);\n    (removed, backed_up)"));
    assert!(cleaner.contains("rearm_setup_gates_if_uninstalled(footprint_removed);\n    removed"));
    // A data-only clean can never re-arm anything: the footprint list
    // names the integration items and excludes the data items.
    assert!(cleaner.contains("fn the_install_footprint_covers_the_integration_items_only()"));
}

/// v0.9.96 (the report: «وقتی هم نصب میکنی نمیتونی انتخواب کنی کجا بره فایل
/// نصب»): the TUI install page's folder choice carries the Choose-folder
/// door as a FIRST-CLASS ring entry, and a typed `~/…` path expands through
/// the shared backend rule the GUI's native picker implies.
#[test]
fn v0996_the_tui_install_folder_ring_carries_the_picker_entry() {
    let install = include_str!("../../netscope-tui/src/screens/install.rs");
    // The ring's own picker position…
    assert!(install.contains("pub picker: bool"));
    assert!(
        install.contains("format!(\"< {} >\", t.install_choose_folder)"),
        "the Choose-folder entry renders as the ring's own face"
    );
    // …opened by Space/Enter while parked on it…
    assert!(
        install.contains("if state.install.picker {\n                state.install.prompt = Some(String::new());"),
        "Space/Enter parked on the Choose entry opens the path prompt"
    );
    // …and the typed answer expands through the shared backend.
    assert!(install.contains("expand_user_path(&typed)"));
    let entry = include_str!("../src/platform/desktop_entry.rs");
    assert!(entry.contains("pub fn expand_user_path_in(input: &str, home: Option<&Path>) -> PathBuf"));
    assert!(entry.contains("pub fn expand_user_path(input: &str) -> PathBuf"));
}

/// v0.9.97 (the report: «یه چک بکنی سیستم اپدیت رو توی tui سیستم نصب و
/// حذف هم نگاه کنی ببینی دقیقا وصله به backend توش دنبال باگ بگرد چون
/// باگیه همه اینایی که گفتم توی tui»): the audit's own finds — every fix
/// pinned so no later session can silently drop it.
#[test]
fn v0997_the_lifecycle_audit_pins_the_double_run_and_the_check_rules() {
    let tui_app = include_str!("../../netscope-tui/src/app.rs");
    let uninstall = include_str!("../../netscope-tui/src/screens/uninstall.rs");
    let install = include_str!("../../netscope-tui/src/screens/install.rs");
    let update = include_str!("../../netscope-tui/src/screens/update.rs");
    let about = include_str!("../../netscope-tui/src/screens/about.rs");
    let setup = include_str!("../../netscope-tui/src/screens/setup.rs");

    // ── 1. The double-run race ─────────────────────────────────────────
    // The HANDLER owns an in-flight flag that a page re-entry can never
    // reset (the GUI's shell-level signal rule)…
    assert!(uninstall.contains("pub in_flight: bool"), "the uninstall state carries the handler's in-flight flag");
    assert!(install.contains("pub in_flight: bool"), "the install state carries the handler's in-flight flag");
    assert!(
        tui_app.contains("if state.uninstall.in_flight || ids.is_empty()"),
        "the removal handler refuses a second concurrent run"
    );
    assert!(
        tui_app.contains("if state.install.in_flight {"),
        "the install handler refuses a second concurrent run"
    );
    // …`refresh_items` never clears the busy face (only `UninstallDone`
    // does, together with the in-flight flag)…
    assert!(
        !uninstall.contains("uninstall.busy = false"),
        "no page-level busy reset survives a re-entry"
    );
    assert!(tui_app.contains("state.uninstall.in_flight = false"));
    assert!(tui_app.contains("state.install.in_flight = false"));
    // …and the Cancel button locks mid-run like the GUI's disabled dialog.
    assert!(
        uninstall.contains("if state.uninstall.busy {"),
        "Cancel is inert while a removal runs"
    );
    assert!(
        install.contains("if install.busy {"),
        "Cancel is inert while an install runs"
    );

    // ── 2. The check rules (the GUI's two arms) ────────────────────────
    // Only the SCHEDULED check stamps the cadence…
    assert!(
        tui_app.contains("if silent && outcome.is_ok()"),
        "only the scheduled check writes the update stamp"
    );
    // …a parked release arrives through the shared parking helper (the
    // sound and the phase split live in the arms around it)…
    assert!(tui_app.contains("fn park_remote_release"), "the release parks through one helper");

    // ── 3. The pinned remote plan ──────────────────────────────────────
    // Computed once off the event loop, pinned against the still-waiting
    // release, read by the render path (never a disk walk per frame)…
    assert!(update.contains("pub remote_plan: Option<UpdatePlan>"));
    assert!(tui_app.contains("CoreMsg::RemotePlanDiscovered(plan)"));
    assert!(
        !update.contains("remote_update_plan(&release.version)"),
        "the render path never re-walks the install destinations"
    );
    // …the Offer question reads the plan's own old version…
    assert!(update.contains("fn offer_question"));
    // …and the accept flow reports the PLAN's old version with the
    // report's own source_trashed flag (the GUI's own arguments).
    assert!(tui_app.contains("let old_version = plan.old_version.clone();"));
    assert!(tui_app.contains("report.source_trashed,"));

    // ── 4. The About face's cached install probe ───────────────────────
    assert!(about.contains("pub installed: bool"), "the About state caches the probe");
    assert!(
        about.contains("} else if state.about.installed {"),
        "the three-face rule reads the cache, never the disk"
    );
    assert!(
        about.contains("state.about.installed = sakura_netscope_core::services::updater::is_installed();"),
        "the cache refreshes on the entry hook"
    );

    // ── 5. The offer stays visible through the busy phase ──────────────
    assert!(
        update.contains("UpdatePopupPhase::Offer | UpdatePopupPhase::Busy"),
        "the patch list keeps rendering while the updater runs"
    );

    // ── 6. The unskippable gate ────────────────────────────────────────
    assert!(
        setup.contains("if gate_needed(&state.settings) {\n                Outcome::Redraw"),
        "Esc cannot walk past an unanswered, not-installed gate"
    );
}
