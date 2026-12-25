//! Multi-frontend parity contracts — the two renderers pinned to the ONE
//! shared Core.
//!
//! These tests inspect both frontends' sources the way the historical
//! NetScope battery did: the shared Core provides the runtime behaviour
//! (covered by `family_contracts.rs` and the in-file module batteries);
//! these source-level assertions pin the two renderers to the one shared
//! registry, the shared About action row, the one settings store, the one
//! handoff service, the shared update infrastructure, the one Find index
//! builder and the launcher's gate — the parity surface the Starter ships.

use sakura_starter_core::cli::{Frontend, BUILD_VARIANT, BuildVariant};
use std::path::{Path, PathBuf};

fn read_source(relative: &str) -> String {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../")
        .join(relative);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("reading {relative}: {error}"))
}

fn gui_app_source() -> String {
    read_source("starter-gui/src/app/mod.rs")
}

fn gui_pages_source() -> String {
    read_source("starter-gui/src/ui/pages.rs")
}

fn tui_app_source() -> String {
    read_source("starter-tui/src/app.rs")
}

fn tui_about_source() -> String {
    read_source("starter-tui/src/screens/about.rs")
}

fn tui_screens_source() -> String {
    read_source("starter-tui/src/screens/mod.rs")
}

fn tui_term_source() -> String {
    read_source("starter-tui/src/term.rs")
}

fn tui_lib_source() -> String {
    read_source("starter-tui/src/lib.rs")
}

fn launcher_source() -> String {
    read_source("starter-launcher/src/main.rs")
}

/// Remove formatting-only whitespace before checking source contracts.
/// `rustfmt` is free to wrap struct literals and calls across multiple
/// lines; these tests care about the shared call and its persistence
/// intent, not the renderer's line layout.
fn compact_rust_source(source: &str) -> String {
    source
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect()
}

/// Every `.rs` file under one crate's `src` tree, concatenated — used by
/// the tree-wide "no removed product modules" scan.
fn crate_source_tree(crate_dir: &str) -> String {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let entries = std::fs::read_dir(dir).unwrap_or_else(|error| {
            panic!("reading {}: {error}", dir.display())
        });
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                out.push(path);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../").join(crate_dir);
    let mut files = Vec::new();
    walk(&root, &mut files);
    assert!(!files.is_empty(), "no sources found under {crate_dir}");
    files
        .into_iter()
        .map(|path| {
            std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("reading {}: {error}", path.display()))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// ── The shared About action row, in the mandated order ─────────────────────

/// Family rule: the GUI About action row renders the shared utility
/// actions in the mandated order — Install (its three faces) → Uninstall →
/// Shortcuts → Switch to TUI — with the switch riding the full build's
/// helper slot.
#[test]
fn gui_about_action_row_is_the_shared_four_in_order() {
    let source = gui_pages_source();
    // The ABOUT page's row is the LAST "about-actions" island in the file
    // (the Home page's quick-actions row shares the class).
    let start = source
        .rfind("class: \"about-actions\"")
        .expect("the About action row");
    let row = &source[start..(start + 2200).min(source.len())];
    let positions = [
        (
            "install",
            row.find("install_open.set(true)")
                .expect("Install (or a face) first"),
        ),
        (
            "uninstall",
            row.find("AppPage::Uninstall").expect("Uninstall second"),
        ),
        (
            "shortcuts",
            row.find("AppPage::Shortcuts")
                .expect("Shortcuts third"),
        ),
        (
            "switch",
            row.find("about_switch_button(")
                .expect("Switch to TUI fourth (the full-build helper slot)"),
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
    // The switch action is the shared handoff, rendered through the same
    // prop and caption the shell passes down.
    assert!(source.contains("fn about_switch_button("));
    assert!(source.contains("on_switch_interface.call(())"));
    assert!(source.contains("{t.switch_to_tui}"));
}

/// Family rule: the TUI About action row carries the SAME shared actions
/// in the SAME order — Install → Uninstall → Switch to GUI — with the
/// switch entry riding the full build only, and the Shortcuts reference
/// reached through its shared chord instead of a row entry.
#[test]
fn tui_about_action_row_matches_the_gui_order() {
    let source = tui_about_source();
    // The full-build row is three actions; the single-frontend build keeps
    // the first two.
    assert!(source.contains("#[cfg(sakura_variant_both)]\nconst ACTIONS: [(&str, &str); 3]"));
    assert!(
        source.contains("#[cfg(not(sakura_variant_both))]\nconst ACTIONS: [(&str, &str); 2]")
    );
    let table_start = source.find("const ACTIONS").expect("the TUI action table");
    let table_end = source[table_start..]
        .find("];")
        .map(|index| table_start + index + 2)
        .unwrap_or(source.len());
    let table = &source[table_start..table_end];
    let ordered: Vec<usize> = ["Install", "Uninstall", "Switch to GUI"]
        .iter()
        .map(|label| table.find(label).unwrap_or_else(|| {
            panic!("the TUI About row must contain {label}")
        }))
        .collect();
    for pair in ordered.windows(2) {
        assert!(pair[0] < pair[1], "the actions keep the mandated order");
    }
    // The Enter handler walks the same order: Install opens the dedicated
    // Install page (or its update faces), Uninstall its page, the last
    // entry runs the SAME restart-switch message as F1.
    let compact = compact_rust_source(&source);
    assert!(compact.contains("Outcome::Go(Screen::Install)"));
    assert!(compact.contains("Outcome::Go(Screen::Uninstall)"));
    assert!(compact.contains("state.send(CoreMsg::SwitchFrontend);"));
    // The captions localize through the shared catalogue, and the row never
    // grows a setup entry (v0.9.95 — the boot gate owns that page).
    assert!(source.contains("t.open_uninstall"));
    assert!(source.contains("t.tui_switch_gui"));
    assert!(!table.contains("Setup"));
    // The Shortcuts reference lists the SAME shared registry the GUI page
    // renders from.
    assert!(source.contains("app_shortcuts()"));
}

// ── §9.4: one shared shortcut registry drives both input adapters ─────────

/// Family rule: the GUI listener consumes the registry's own JSON
/// projection (`browser_bindings_json()`) and dispatches the shared action
/// ids — including the full-build-only switch.
#[test]
fn gui_dispatches_the_one_shared_registry() {
    let source = gui_app_source();
    assert!(
        source.contains("browser_bindings_json()"),
        "the GUI listener must be configured from the shared registry"
    );
    for id in [
        "\"open-search\"",
        "\"open-settings\"",
        "\"quit-application\"",
        "\"open-about\"",
    ] {
        assert!(
            source.contains(id),
            "the GUI shortcut listener must dispatch {id}"
        );
    }
    // The switch dispatch rides the full build's chord.
    if BUILD_VARIANT == BuildVariant::Both {
        assert!(source.contains("\"switch-interface\""));
    }
}

/// Family rule: the TUI decodes its native keys onto the SAME physical-code
/// vocabulary and resolves them through the one registry lookup
/// (`chord_action_for`) — never a renderer-local chord table.
#[test]
fn tui_dispatches_through_the_one_shared_registry() {
    let term = tui_term_source();
    assert!(
        term.contains("chord_action_for(code, true)"),
        "the TUI key adapter resolves chords through the shared registry"
    );
    assert!(term.contains("chord_action_for(code, false)"));
    let app = tui_app_source();
    assert!(
        app.contains("key.shared_action()"),
        "the TUI dispatch consults the shared registry first"
    );
    // The shared actions route to the same destinations the GUI uses.
    assert!(app.contains("ShortcutAction::SwitchInterface"));
    assert!(app.contains("ShortcutAction::QuitApplication"));
}

// ── §21.6: one settings store, one save path ───────────────────────────────

/// Family rule: both frontends persist through the ONE shared save path —
/// every settings write goes through `AppPaths::save_settings`, so a
/// shared setting saved in one frontend is exactly what the other reads
/// next.
#[test]
fn both_frontends_save_through_the_one_settings_store() {
    let gui = gui_app_source();
    assert!(
        gui.matches(".save_settings(").count() >= 3,
        "the GUI must persist every settings change through AppPaths::save_settings"
    );
    let tui = tui_app_source();
    assert!(
        tui.contains("pub fn save_settings(&self)"),
        "the TUI owns one save entry point"
    );
    assert!(
        tui.contains("paths.save_settings(&settings)"),
        "the TUI's save path is the shared AppPaths store"
    );
    // Neither frontend hand-rolls its own settings file.
    assert!(!gui.contains("settings.json"));
    assert!(!tui.contains("settings.json"));
}

// ── §21.10: the frontend switch is the ONE Core service ───────────────────

/// Family rule: both frontends carry the frontend switch through the same
/// Core restart routine (`restart_in_frontend`) — the GUI's About action
/// and F1 chord, the TUI's About action and F1 chord, all four doors into
/// the one transaction.
#[test]
fn both_frontends_switch_through_the_one_core_service() {
    let gui = gui_app_source();
    assert!(
        gui.contains("fn switch_to_tui"),
        "the GUI implements the shared restart switch"
    );
    assert!(
        gui.contains("restart_in_frontend(Frontend::Tui)"),
        "the GUI runs the shared Core restart routine"
    );
    // About and F1 use the SAME helper — the persistent intent.
    assert_eq!(
        gui.matches("switch_to_tui(&settings_snapshot, true)").count(),
        2,
        "About and F1 must use the same restart switch helper"
    );
    let tui = tui_app_source();
    assert!(
        tui.contains("fn start_interface_switch"),
        "the TUI implements the shared restart switch"
    );
    assert!(
        tui.contains("handoff::restart_in_frontend(Frontend::Gui)"),
        "the TUI runs the shared Core restart routine"
    );
    // The switch message is one value, not two ad-hoc paths.
    assert!(tui.contains("CoreMsg::SwitchFrontend"));
}

// ── v0.9.70+: the update flows route through the shared services ──────────

/// Family rule: both update centers ride the SAME shared services — the
/// release check, the asset download and the updater's plan/perform
/// routines. Neither frontend ships its own update logic.
#[test]
fn both_update_flows_route_through_the_shared_core_services() {
    let gui = gui_app_source();
    for anchor in [
        "services::release_check::check_latest_release",
        "services::release_check::download_release_asset",
        "services::updater::find_update_plan",
        "services::updater::perform_update",
        "services::updater::remote_update_plan",
        "services::updater::is_installed",
    ] {
        assert!(
            gui.contains(anchor),
            "the GUI update flow must call the shared {anchor}"
        );
    }
    let tui = tui_app_source();
    for anchor in [
        "check_latest_release",
        "download_release_asset",
        "updater::find_update_plan",
        "updater::perform_update",
        "updater::remote_update_plan",
        "services::updater::is_installed",
    ] {
        assert!(
            tui.contains(anchor),
            "the TUI update flow must call the shared {anchor}"
        );
    }
}

// ── §21.4 / §22.8: one Find index builder ─────────────────────────────────

/// Family rule: the Find overlay in both frontends is built from the ONE
/// core builder (`build_search_entries`) — neither renderer owns its own
/// index or matching rule.
#[test]
fn both_find_indexes_come_from_the_one_core_builder() {
    let gui = gui_app_source();
    assert!(
        gui.contains("build_search_entries("),
        "the GUI Find overlay must be built by the shared core builder"
    );
    let tui = tui_app_source();
    assert!(
        tui.contains("build_search_entries("),
        "the TUI Find view must be built by the shared core builder"
    );
    // The GUI opens the overlay through the shared Ctrl+F chord id.
    assert!(gui.contains("\"open-search\""));
}

// ── The pruned tree: no removed NetScope product modules ───────────────────

/// Family rule: the Starter's frontends carry NONE of the removed NetScope
/// product modules — the exact module-path forms must not appear anywhere
/// in either frontend source tree (plain words may ride comments; the
/// path forms are unambiguous).
#[test]
fn no_removed_product_modules_ride_the_frontend_sources() {
    for (name, tree) in [
        ("starter-gui", crate_source_tree("starter-gui/src")),
        ("starter-tui", crate_source_tree("starter-tui/src")),
    ] {
        for removed in [
            "services::ssh",
            "services::speedtest",
            "services::traffic",
            "services::system_mirrors",
            "model::traffic",
            "model::provider",
        ] {
            assert!(
                !tree.contains(removed),
                "{name} still references the removed product module {removed}"
            );
        }
    }
}

/// Family rule (v0.9.83): the TUI is the English-only terminal — the
/// retired Persian RTL pipeline stays out of the compiled tree (the files
/// are retained as historical source only) and the language accessor
/// answers English unconditionally, while the workspace keeps both
/// catalogues for the GUI.
#[test]
fn the_tui_stays_the_english_only_terminal() {
    let tui_lib = tui_lib_source();
    assert!(!tui_lib.contains("pub mod rtl"));
    assert!(!tui_lib.contains("pub mod persian_shaper"));
    assert!(!tui_lib.contains("pub mod persian_font"));
    let app = tui_app_source();
    assert!(
        app.contains("sakura_starter_core::i18n::Language::En\n    }"),
        "language() answers English for the whole terminal, unconditionally"
    );
    // The workspace keeps both language catalogues for the GUI.
    let i18n = read_source("starter-core/src/i18n.rs");
    assert!(i18n.contains("pub const EN: Texts"));
    assert!(i18n.contains("pub const FA: Texts"));
}

// ── The launcher: gates, binaries and the shipped names ────────────────────

/// Family rule: the launcher gates the first run on the shared requirement
/// record, never starts a frontend whose mandatory requirements are
/// missing, and dispatches the shared flag vocabulary.
#[test]
fn the_launcher_gates_first_run_and_frontends_on_requirements() {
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
    // The launches route through the shared handoff's binary discovery.
    assert!(
        source.contains("handoff::find_frontend_binary(frontend)"),
        "the launcher starts the frontends through the shared handoff"
    );
}

/// Family rule: the launcher names the shipped binaries — the shared
/// `Frontend::binary_name()` pair is the AppImage's own binary population,
/// and every frontend the build carries is discoverable by that name.
#[test]
fn the_launcher_names_the_shipped_binaries() {
    assert_eq!(Frontend::Gui.binary_name(), "sakura-starter-gui");
    assert_eq!(Frontend::Tui.binary_name(), "sakura-starter-tui");
    let handoff = read_source("starter-core/src/services/handoff.rs");
    assert!(
        handoff.contains("pub const LAUNCHER_BINARY_NAME: &str = \"sakura-starter\";"),
        "the launcher's own name is the family's shared identity"
    );
    assert!(
        handoff.contains("pub fn find_frontend_binary(frontend: Frontend)"),
        "the handoff discovers the frontends by their shared binary names"
    );
}

// ── §22: the TUI navigation island rides the shared sidebar registry ───────

/// Family rule: the TUI's navigation island is GENERATED from the shared
/// `sidebar_pages()` registry — the destination tokens, the Ctrl+digit
/// mapping and the abbreviating width walk all derive from the one
/// canonical order, never a terminal-local copy of the page list.
#[test]
fn the_tui_nav_island_rides_the_shared_sidebar_registry() {
    let source = tui_screens_source();
    let uses = source.matches("sidebar_pages()").count();
    assert!(
        uses >= 2,
        "the navigation map must derive from the shared sidebar registry (found {uses} uses)"
    );
    // The digit mapping and the destination tokens both walk the registry.
    assert!(source.contains("for (index, page) in pages.iter().enumerate()"));
    // The island is a fixed three-row chrome band above the frame.
    assert!(source.contains("pub const NAV_ISLAND_ROWS: usize = 3;"));
}

// ── §21.6 + §23.9/§23.10: the Sound island and the Showcase, once, in both
// frontends ────────────────────────────────────────────────────────────────

/// Family rule: the Sound system ships ONCE in the Core (`services/sound`)
/// and both frontends present it inside their Appearance family — the GUI's
/// island + customize page, the TUI's settings rows. The GUI's island must
/// carry the four controls (volume, clicks, completions, notify) and open
/// the customize page; the TUI's settings must carry the same family.
#[test]
fn the_sound_system_lives_once_in_the_core_and_reaches_both_frontends() {
    // The GUI's Appearance tab carries the Sound island with its four
    // controls and the customize page behind them.
    let pages = gui_pages_source();
    assert!(
        pages.contains("SoundCustomizePage"),
        "the GUI carries the Sound customize page"
    );
    for anchor in [
        "\"sound-volume\"",
        "\"sound-clicks\"",
        "\"sound-completions\"",
        "\"sound-notify\"",
    ] {
        assert!(
            pages.contains(anchor),
            "the Sound island carries the {anchor} row"
        );
    }
    // The GUI's shell plays the click family through the shared engine (the
    // pointerdown shim routes into `services::sound::play`).
    let app = gui_app_source();
    assert!(
        app.contains("\"sound-click\" => {")
            && app.contains("services::sound::play"),
        "the GUI's click shim speaks through the shared sound engine"
    );
    // The TUI's settings screen carries the same family: the master volume,
    // the three switches and the per-event rows with the custom-path editor.
    let settings = read_source("starter-tui/src/screens/settings.rs");
    for anchor in [
        "SettingId::SoundVolume",
        "SettingId::SoundClicks",
        "SettingId::SoundCompletions",
        "SettingId::SoundNotify",
        "EDIT_SOUND_EVENT_BASE",
    ] {
        assert!(
            settings.contains(anchor),
            "the TUI settings carry the Sound family ({anchor})"
        );
    }
    // The engine itself lives ONCE, in the Core: the frontends route
    // through `services::sound` and never spawn the player themselves
    // (no frontend source contains a `Command::new` of its own).
    let engine = read_source("starter-core/src/services/sound.rs");
    assert!(engine.contains("pub const PLAYER_PROGRAM"));
    assert!(pages.contains("sakura_starter_core::services::sound::"));
    assert!(settings.contains("use sakura_starter_core::services::sound"));
    assert!(
        !pages.contains("Command::new") && !settings.contains("Command::new"),
        "the frontends never spawn the player themselves — the engine owns playback"
    );
}

/// Family rule (§23.9): the FIRST tab is the element Showcase in BOTH
/// frontends — one live sample per shared element — and both are the pages
/// a product reads and then REPLACES with its own home.
#[test]
fn the_showcase_is_the_first_tab_in_both_frontends() {
    let pages = gui_pages_source();
    assert!(
        pages.contains("pub fn ShowcasePage"),
        "the GUI's first tab is the ShowcasePage"
    );
    // The GUI's sample set: one island per element, the dialog included.
    for element in [
        "show_island",
        "show_button",
        "show_toggle",
        "show_slider",
        "show_input",
        "show_select",
        "show_stepper",
        "show_dialog",
    ] {
        assert!(
            pages.contains(element),
            "the GUI showcase carries the {element} sample"
        );
    }
    // The TUI's twin screen exists and samples the terminal elements.
    let showcase = read_source("starter-tui/src/screens/showcase.rs");
    assert!(
        showcase.contains("pub fn render"),
        "the TUI's showcase screen exists"
    );
    for element in [
        "show_island",
        "show_button",
        "show_toggle",
        "show_slider",
        "show_input",
        "show_select",
        "show_progress",
    ] {
        assert!(
            showcase.contains(element),
            "the TUI showcase carries the {element} sample"
        );
    }
    // The old home screen is gone — the slot was replaced, not duplicated.
    assert!(
        !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../starter-tui/src/screens/home.rs")
            .exists(),
        "the retired home screen must not ride beside the showcase"
    );
}

/// Family rule (§23.10): the AppID coherence — every desktop identity
/// constant derives from the product name's second word, and the desktop
/// entry writer, the persistence paths and the AppID constants agree. (The
/// coherence itself is pinned in the Core's own battery; this lock pins the
/// derivation's REACH into the frontends' identity consumers.)
#[test]
fn the_appid_reaches_every_identity_consumer() {
    let desktop = read_source("starter-core/src/platform/desktop_entry.rs");
    assert!(
        desktop.contains("crate::APP_SLUG"),
        "the desktop identity constants cite the AppID derivation"
    );
    let persistence = read_source("starter-core/src/persistence/mod.rs");
    assert!(
        persistence.contains("crate::APP_DIR_KEY"),
        "the config/data/cache folders key off the AppID"
    );
    let gui_main = read_source("starter-gui/src/main.rs");
    assert!(
        gui_main.contains("pub use sakura_starter_core::"),
        "the GUI re-exports the Core (the identity's single source) at its root"
    );
}
