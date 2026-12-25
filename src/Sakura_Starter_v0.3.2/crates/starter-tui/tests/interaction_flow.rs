//! The Starter's interaction battery — the key flows through
//! `AppState::dispatch_key_for_tests`, exactly the dispatch the event loop
//! runs, with the CoreMsg receiver asserting every message contract:
//!
//! * the product-lifecycle pages — the Install page's confirm flow (the
//!   run is REQUESTED through `CoreMsg::RunInstall`, never executed on
//!   the key path; Cancel/Esc walk away; a busy page never starts a
//!   second run), the Uninstall page's per-item selection + backup
//!   switch + explicit Confirm, and the custom-folder prompt as a real
//!   text surface (a typed `q` is a character, never quit);
//! * the Home page's destination list — arrows move the selection,
//!   Enter navigates, Esc pops exactly one level, `q` quits;
//! * the shared registry chords — Ctrl+L inert (English-only terminal),
//!   Ctrl+Q quits, F1 posts the restart handoff (full build), Ctrl+F
//!   opens Find;
//! * the theme ring — Ctrl+←/→ step the shared catalog AND persist
//!   through the settings file;
//! * the paste chord — Ctrl+V reads the REAL clipboard and answers on
//!   the message channel (no faked I/O);
//! * the Setup gate — the not-installed boot page's Install / Live pair.
//!
//! The old NetScope battery kept these contracts in a file named after a
//! Persian-font toggle that no longer exists; this is its Starter
//! replacement under the name the flows actually serve.

use sakura_starter_core::model::Settings;
use sakura_starter_core::services::cleaner::CleanupItem;
use sakura_starter_tui::app::{AppState, CoreMsg};
use sakura_starter_tui::screens::Screen;
use sakura_starter_tui::theme::ColorCap;
use sakura_starter_tui::term::TuiKey;
use std::path::PathBuf;
use tokio::sync::mpsc::error::TryRecvError;
use tokio::sync::mpsc::UnboundedReceiver;

/// The interaction state on a wide terminal, with the CoreMsg receiver
/// the assertions read.
fn starter() -> (AppState, UnboundedReceiver<CoreMsg>) {
    let (mut state, rx) = AppState::for_renderer_tests(Settings::default(), ColorCap::TrueColor, false);
    state.set_size(120, 40);
    (state, rx)
}

/// Dispatch one key through the real event-loop path.
fn press(state: &mut AppState, key: TuiKey) -> bool {
    state.dispatch_key_for_tests(key)
}

/// Type a run of characters (the prompt/editor surfaces eat them verbatim).
fn type_text(state: &mut AppState, text: &str) {
    for character in text.chars() {
        press(state, TuiKey::Char(character));
    }
}

/// The channel must be quiet.
fn assert_quiet(rx: &mut UnboundedReceiver<CoreMsg>) {
    assert!(
        matches!(rx.try_recv(), Err(TryRecvError::Empty)),
        "no CoreMsg was expected"
    );
}

/// Two deterministic cleanup items — the Uninstall page's walk never
/// touches the real disk in this battery.
fn seeded_items() -> Vec<CleanupItem> {
    vec![
        CleanupItem {
            id: "config".to_string(),
            paths: vec![PathBuf::from("/home/tester/.config/SakuraSuit/sakura_starter")],
            exists: true,
            size_bytes: 842,
        },
        CleanupItem {
            id: "cache".to_string(),
            paths: vec![PathBuf::from("/home/tester/.cache/SakuraSuit/sakura_starter")],
            exists: true,
            size_bytes: 64,
        },
    ]
}

/// One deterministic HOME sandbox for the interaction tests (the settings
/// writer must never touch the real profile): a fresh tempdir per call,
/// XDG_CONFIG_HOME, XDG_DATA_HOME and HOME itself pointed at it, restored
/// after the closure. HOME rides the redirect because the install
/// discovery (`~/.local/bin`, `~/Applications`, `~/AppImages`) reads
/// `dirs::home_dir()`, which the XDG vars never cover. The lock
/// serialises every sandboxed test — the env vars are process-global, so
/// two of these running in parallel would race each other's restores.
static SANDBOX_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn with_sandbox_home<T>(body: impl FnOnce() -> T) -> T {
    let _guard = SANDBOX_LOCK
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    let temp = tempfile::TempDir::new().expect("tempdir");
    let previous_config = std::env::var_os("XDG_CONFIG_HOME");
    let previous_data = std::env::var_os("XDG_DATA_HOME");
    let previous_home = std::env::var_os("HOME");
    unsafe {
        std::env::set_var("XDG_CONFIG_HOME", temp.path());
        std::env::set_var("XDG_DATA_HOME", temp.path());
        std::env::set_var("HOME", temp.path());
    }
    let result = body();
    unsafe {
        match previous_config {
            Some(value) => std::env::set_var("XDG_CONFIG_HOME", value),
            None => std::env::remove_var("XDG_CONFIG_HOME"),
        }
        match previous_data {
            Some(value) => std::env::set_var("XDG_DATA_HOME", value),
            None => std::env::remove_var("XDG_DATA_HOME"),
        }
        match previous_home {
            Some(value) => std::env::set_var("HOME", value),
            None => std::env::remove_var("HOME"),
        }
    }
    result
}

// ── 1. The Install page ────────────────────────────────────────────────────

#[test]
fn the_install_confirm_posts_the_run_and_cancel_walks_away() {
    // v0.9.94 (§22.10): Space and Enter TOGGLE the focused checkbox and
    // NEITHER ever runs the install — the run is REQUESTED only from the
    // explicit Confirm button on the actions row (through
    // `CoreMsg::RunInstall`, never executed on the key path), Cancel is
    // armed by default and walks away quietly, and a busy page never
    // starts a second run (the GUI's locked-dialog-button rule).
    let (mut state, mut rx) = starter();
    state.screen = Screen::Install;

    // Enter toggles the copy checkbox — no message, nothing requested.
    let copy_before = state.install.copy;
    assert!(press(&mut state, TuiKey::Enter));
    assert_ne!(state.install.copy, copy_before, "Enter toggles the checkbox");
    assert!(press(&mut state, TuiKey::Space));
    assert_eq!(state.install.copy, copy_before, "Space toggles it back");
    assert_quiet(&mut rx);

    // Walk to the actions row (Copy → Folder → Entry → Desktop → Path →
    // Trash → Interval → Actions) — CANCEL is armed on entry.
    for _ in 0..7 {
        assert!(press(&mut state, TuiKey::Down));
    }
    assert_eq!(
        state.install.selected,
        sakura_starter_tui::screens::install::InstallRow::Actions
    );
    assert_eq!(state.install.action, 0, "cancel is armed by default");
    assert!(press(&mut state, TuiKey::Enter));
    assert_eq!(state.screen, Screen::Home, "cancel walks back quietly");
    assert_quiet(&mut rx);

    // Confirm is the ONE path that requests the install.
    state.screen = Screen::Install;
    state.install.selected = sakura_starter_tui::screens::install::InstallRow::Actions;
    state.install.action = 1;
    assert!(press(&mut state, TuiKey::Enter));
    assert!(state.install.busy, "the page shows its busy face");
    assert!(matches!(
        rx.try_recv(),
        Ok(CoreMsg::RunInstall(_))
    ));

    // A busy page never starts a second run — the armed Confirm stays
    // inert while the first request is in flight.
    assert!(press(&mut state, TuiKey::Enter));
    assert!(state.install.busy);
    assert_quiet(&mut rx);
}

#[test]
fn the_install_folder_prompt_owns_its_plain_keys() {
    // v0.9.96: the folder choice is a FIRST-CLASS ring entry — parking on
    // the Choose entry and pressing Space/Enter (or the `c` alias, either
    // case) opens the path prompt, and the prompt is a real TEXT SURFACE:
    // a plain `q` types into the path (it used to hit the quick-quit
    // alias and kill the app), double letters land verbatim, Enter
    // accepts the typed path onto the ring and Esc cancels without
    // touching it.
    let (mut state, mut rx) = starter();
    state.screen = Screen::Install;
    state.install.selected = sakura_starter_tui::screens::install::InstallRow::Folder;
    state.install.picker = true;
    assert!(
        !state.text_input_active(),
        "the install page without a prompt is not a text surface"
    );

    // The `c` alias opens the prompt (uppercase too).
    assert!(press(&mut state, TuiKey::Char('C')));
    assert!(state.install.prompt.is_some(), "the path prompt opened");
    assert!(
        state.text_input_active(),
        "the open folder prompt owns text focus"
    );
    assert!(press(&mut state, TuiKey::Esc), "Esc closes the prompt");
    assert!(state.install.prompt.is_none());

    assert!(press(&mut state, TuiKey::Char('c')));
    // A path with a q and double letters — none of it quits, all of it
    // types (the quick-quit alias is suppressed while editing).
    type_text(&mut state, "/opt/quick-apps");
    assert!(!state.quit, "typing a q in the prompt must never quit");
    assert_eq!(state.install.prompt.as_deref(), Some("/opt/quick-apps"));

    // Enter accepts; the ring carries the typed path.
    assert!(press(&mut state, TuiKey::Enter));
    assert!(state.install.prompt.is_none());
    assert!(!state.text_input_active());
    assert!(matches!(
        state.install.folder,
        sakura_starter_core::platform::desktop_entry::InstallFolder::Custom(ref path)
            if path == std::path::Path::new("/opt/quick-apps")
    ));
    assert!(
        !state.install.picker,
        "the accepted folder replaces the picker entry"
    );
    assert_quiet(&mut rx);
}

// ── 2. The Uninstall page ──────────────────────────────────────────────────

#[test]
fn the_uninstall_confirm_runs_the_selected_ids_with_the_backup_switch() {
    // v0.9.94 (the field report: «الان وقتی enter رو میزنی درجا نصب میکنه»):
    // Space/Enter SELECT the focused item — the removal runs ONLY from
    // the explicit Confirm button, and the run carries the SELECTED ids
    // and the BACKUP switch (the v0.9.80 cut-to-Desktop rule) through
    // `CoreMsg::RunUninstall`. A busy page never starts a second run and
    // a confirm with nothing selected stays inert.
    let (mut state, mut rx) = starter();
    state.screen = Screen::Uninstall;
    state.uninstall.items = seeded_items();

    // Enter selects the first item — STILL no removal.
    assert!(press(&mut state, TuiKey::Enter));
    assert_eq!(state.uninstall.selected, vec!["config".to_string()]);
    assert!(!state.uninstall.busy, "Enter NEVER runs the removal");

    // The backup quick chord flips the switch from anywhere on the page.
    assert!(press(&mut state, TuiKey::Char('b')));
    assert!(state.uninstall.backup);
    assert!(press(&mut state, TuiKey::Char('B')));
    assert!(!state.uninstall.backup, "uppercase B flips it back");
    press(&mut state, TuiKey::Char('b')); // back on for the run

    // Down + Enter selects the second item — still nothing requested.
    assert!(press(&mut state, TuiKey::Down));
    assert!(press(&mut state, TuiKey::Enter));
    assert_eq!(
        state.uninstall.selected,
        vec!["config".to_string(), "cache".to_string()]
    );
    assert_quiet(&mut rx);

    // Walk to the buttons (items → backup → actions), arm Confirm and run
    // — the message carries BOTH selected ids and the backup switch.
    assert!(press(&mut state, TuiKey::Down)); // → Backup
    assert_eq!(
        state.uninstall.focus,
        sakura_starter_tui::screens::uninstall::UninstallFocus::Backup
    );
    assert!(press(&mut state, TuiKey::Down)); // → Actions
    assert!(press(&mut state, TuiKey::Right)); // arm Confirm
    assert_eq!(state.uninstall.action, 1);
    assert!(press(&mut state, TuiKey::Enter));
    assert!(state.uninstall.busy, "the removal shows its busy face");
    assert!(matches!(
        rx.try_recv(),
        Ok(CoreMsg::RunUninstall(ids, backup)) if ids == vec!["config".to_string(), "cache".to_string()] && backup
    ));

    // A busy page never starts a second removal.
    assert!(press(&mut state, TuiKey::Enter));
    assert!(state.uninstall.busy);
    assert_quiet(&mut rx);
}

#[test]
fn an_uninstall_confirm_with_nothing_selected_stays_inert() {
    // The v0.9.93 bug ran the clean the moment ANY item was selected; the
    // explicit pair means a Confirm with an EMPTY selection is a quiet
    // no-op — nothing requested, no busy face.
    let (mut state, mut rx) = starter();
    state.screen = Screen::Uninstall;
    state.uninstall.items = seeded_items();
    state.uninstall.focus = sakura_starter_tui::screens::uninstall::UninstallFocus::Actions;
    state.uninstall.action = 1;
    assert!(press(&mut state, TuiKey::Enter));
    assert!(!state.uninstall.busy, "nothing selected never runs");
    assert_quiet(&mut rx);
}

// ── 3. The Showcase page (the first tab) ──────────────────────────────

#[test]
fn the_showcase_page_walks_its_samples() {
    // The first tab's live element reference: the arrows move the
    // selection across the SIX sample rows (clamped at both ends), Enter
    // presses/flips/opens the samples, ←/→ steps the slider and the
    // dropdown ring, and the input editor commits its typed text.
    let (mut state, _rx) = starter();

    // Down walks the six samples and clamps at the last.
    for expected in 1..=5 {
        assert!(press(&mut state, TuiKey::Down));
        assert_eq!(state.showcase.selected, expected);
    }
    assert!(press(&mut state, TuiKey::Down));
    assert_eq!(state.showcase.selected, 5, "the walk clamps at the last row");
    assert!(press(&mut state, TuiKey::Up));
    assert_eq!(state.showcase.selected, 4);
    for _ in 0..6 {
        press(&mut state, TuiKey::Up);
    }
    assert_eq!(state.showcase.selected, 0, "the walk clamps at the first row");

    // Enter on the BUTTON row presses it — the pressed note appears.
    assert!(press(&mut state, TuiKey::Enter));
    assert!(state.showcase.button_pressed);
    assert!(!state.showcase.note.is_empty());

    // The TOGGLE row flips on Enter (and speaks the toggle family).
    press(&mut state, TuiKey::Down);
    let toggle_before = state.showcase.toggle_on;
    assert!(press(&mut state, TuiKey::Enter));
    assert_ne!(state.showcase.toggle_on, toggle_before);

    // The SLIDER row steps with ←/→ and clamps onto 0..100.
    press(&mut state, TuiKey::Down);
    let slider_before = state.showcase.slider;
    assert!(press(&mut state, TuiKey::Right));
    assert_eq!(state.showcase.slider, (slider_before + 10).min(100));
    assert!(press(&mut state, TuiKey::Left));
    assert_eq!(state.showcase.slider, slider_before);

    // The INPUT row opens the bottom-line editor; typing commits.
    press(&mut state, TuiKey::Down);
    assert!(press(&mut state, TuiKey::Enter));
    assert!(state.showcase.edit.is_some(), "the editor owns the keys");
    assert!(press(&mut state, TuiKey::Char('h')));
    assert!(press(&mut state, TuiKey::Char('i')));
    assert!(press(&mut state, TuiKey::Enter));
    assert_eq!(state.showcase.input_text, "hi");
    assert!(state.showcase.edit.is_none());

    // The DROPDOWN row steps its ring with ←/→.
    press(&mut state, TuiKey::Down);
    let picker_before = state.showcase.picker;
    assert!(press(&mut state, TuiKey::Right));
    assert_eq!(state.showcase.picker, (picker_before + 1) % 3);
    assert!(press(&mut state, TuiKey::Left));
    assert_eq!(state.showcase.picker, picker_before);

    // Esc on the root screen with an empty stack stays put.
    press(&mut state, TuiKey::Up);
    press(&mut state, TuiKey::Up);
    assert!(press(&mut state, TuiKey::Esc));
    assert_eq!(state.screen, Screen::Home, "the root destination stays");
}

#[test]
fn q_quits_the_showcase_page_but_types_into_find() {
    // `q`/`Q` is the terminal-only quick-quit alias of the shared
    // QuitApplication action — suppressed while an editable surface owns
    // focus (the Find field's plain keys are characters).
    let (mut state, _rx) = starter();
    assert!(press(&mut state, TuiKey::Char('q')));
    assert!(state.quit, "q quits from the first tab");

    let (mut state, _rx) = starter();
    state.screen = Screen::Find;
    assert!(press(&mut state, TuiKey::Char('q')));
    assert!(!state.quit, "the Find field eats the q as a character");
    assert_eq!(state.find.query, "q");
}

// ── 4. The shared chords ───────────────────────────────────────────────────

#[test]
fn ctrl_l_is_inert_in_the_english_only_terminal() {
    // The TUI is ENGLISH-ONLY — the shared Ctrl+L language chord stays
    // registered (the GUI dispatches it) but the terminal consumes it
    // inertly: no language flip, no message, no fall-through to the
    // screen (the dispatch still reports a handled repaint).
    let (mut state, mut rx) = starter();
    let screen_before = state.screen;
    assert!(press(&mut state, TuiKey::Ctrl('l')));
    assert_eq!(state.screen, screen_before, "nothing navigates");
    assert_eq!(
        state.language(),
        sakura_starter_core::i18n::Language::En,
        "the terminal never flips its language"
    );
    assert_quiet(&mut rx);
    assert!(!state.quit);
}

#[test]
fn ctrl_q_sets_the_quit_flag() {
    // The shared safe-shutdown chord — the same QuitApplication action
    // the GUI dispatches.
    let (mut state, _rx) = starter();
    assert!(press(&mut state, TuiKey::Ctrl('q')));
    assert!(state.quit);
}

#[test]
fn f1_posts_the_restart_handoff_in_the_full_build() {
    // F1 resolves through the shared registry — the exact same
    // `SwitchFrontend` message the About `Switch to GUI` action sends, so
    // every entry point shares the ONE restart-based switch. The chord is
    // a FULL-BUILD affordance: a single-frontend AppImage has no sibling
    // to hand off to, so nothing resolves there.
    let (mut state, mut rx) = starter();
    assert!(press(&mut state, TuiKey::F(1)));
    if sakura_starter_core::cli::BUILD_VARIANT == sakura_starter_core::cli::BuildVariant::Both {
        assert!(
            matches!(rx.try_recv(), Ok(CoreMsg::SwitchFrontend)),
            "F1 posts the restart handoff"
        );
    } else {
        assert!(
            !matches!(rx.try_recv(), Ok(CoreMsg::SwitchFrontend)),
            "a single-frontend build carries no switch chord"
        );
    }
    assert!(!state.quit, "the switch itself is the handler's business");
}

#[test]
fn ctrl_f_opens_the_find_overlay() {
    // The shared find chord opens the overlay from every page, with a
    // fresh selection.
    let (mut state, _rx) = starter();
    state.screen = Screen::Settings;
    assert!(press(&mut state, TuiKey::Ctrl('f')));
    assert_eq!(state.screen, Screen::Find);
    assert_eq!(state.find.selected, 0);
}

// ── 5. The theme ring ──────────────────────────────────────────────────────

#[test]
fn the_theme_chords_step_the_shared_catalog_and_persist() {
    // Ctrl+←/→ step the theme ring in the shared catalog's own order and
    // PERSIST through the settings file (the file the GUI and the
    // launcher read) — the ring wraps at both ends. The settings writer
    // runs inside the HOME sandbox so the real profile is never touched.
    with_sandbox_home(|| {
        let (mut state, _rx) = starter();
        let catalog = sakura_starter_core::theme::catalog::themes();
        assert_eq!(
            state.settings.theme, "violet-purple",
            "the default profile rides the family's historical default"
        );
        let violet = catalog
            .iter()
            .position(|theme| theme.slug == "violet-purple")
            .unwrap();

        // Ctrl+→ steps FORWARD one catalog entry and saves the file.
        assert!(press(&mut state, TuiKey::CtrlArrow(sakura_starter_tui::term::ArrowDir::Right)));
        assert_eq!(
            state.settings.theme,
            catalog[violet + 1].slug,
            "Ctrl+→ steps the ring forward"
        );
        let saved = sakura_starter_core::persistence::AppPaths::discover()
            .load_settings()
            .expect("the settings file round-trips");
        assert_eq!(
            saved.theme, catalog[violet + 1].slug,
            "the stepped theme persisted through the settings file"
        );

        // Ctrl+← steps BACK and saves again.
        assert!(press(&mut state, TuiKey::CtrlArrow(sakura_starter_tui::term::ArrowDir::Left)));
        assert_eq!(state.settings.theme, "violet-purple");
        let saved = sakura_starter_core::persistence::AppPaths::discover()
            .load_settings()
            .expect("reload");
        assert_eq!(saved.theme, "violet-purple", "the step back persisted too");

        // The ring WRAPS at both ends: the first theme's ← is the last.
        state.settings.theme = catalog[0].slug.to_string();
        assert!(press(&mut state, TuiKey::CtrlArrow(sakura_starter_tui::term::ArrowDir::Left)));
        assert_eq!(
            state.settings.theme,
            catalog[catalog.len() - 1].slug,
            "the ring wraps at its head"
        );
    });
}

// ── 6. The paste chord ─────────────────────────────────────────────────────

#[tokio::test]
async fn the_paste_chord_reads_the_real_clipboard_and_answers_on_the_channel() {
    // Ctrl+V routes through the shared registry: without an editable
    // target it is the deliberate no-op (nothing spawned, nothing sent);
    // with a settings edit open the REAL clipboard is read (no faked
    // I/O) and whatever the adapter answers lands on the CoreMsg channel
    // the event loop consumes — a `PasteIntoField` message when a
    // provider pastes, or the precise "clipboard unavailable" note when
    // the machine has none. (The merge itself lives in the loop's private
    // message handler; this pins the routing and the channel contract.)
    let (mut state, mut rx) = starter();

    // No editable target: the deliberate no-op — quiet after the chord.
    assert!(press(&mut state, TuiKey::Ctrl('v')));
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
    assert_quiet(&mut rx);

    // Open the Settings font-size editor through the real keys (Ctrl+2,
    // walk to the Font size row, Enter) — the paste target is live.
    assert!(press(&mut state, TuiKey::CtrlDigit(2)));
    assert_eq!(state.screen, Screen::Settings);
    for _ in 0..13 {
        assert!(press(&mut state, TuiKey::Down));
    }
    assert!(press(&mut state, TuiKey::Enter));
    assert!(
        state.settings_nav.edit.is_some(),
        "the numeric dial's editor owns the paste target"
    );
    assert!(press(&mut state, TuiKey::Ctrl('v')));
    // Let the spawned clipboard read run to completion.
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    match rx.try_recv() {
        // A working clipboard provider pasted real text into the field's
        // message — the merge target row must match the open editor.
        Ok(CoreMsg::PasteIntoField { row, text }) => {
            assert_eq!(Some(row), state.settings_nav.edit.as_ref().map(|(r, _, _)| *r));
            assert!(!text.is_empty(), "a paste carries text");
        }
        // A headless machine has no provider — the honest note lands.
        Ok(CoreMsg::Note(note)) => {
            assert!(
                note.contains("clipboard"),
                "the unavailable report names the clipboard: {note}"
            );
        }
        other => {
            let what = match other {
                Err(TryRecvError::Empty) => "an empty channel",
                Err(TryRecvError::Disconnected) => "a disconnected channel",
                Ok(_) => "an unexpected message",
            };
            panic!("the paste chord must answer on the channel, got {what}");
        }
    }
    assert!(!state.quit, "the paste chord never quits");
}

// ── 7. The Setup gate ──────────────────────────────────────────────────────

#[test]
fn the_setup_gate_answers_live_and_opens_the_install_page() {
    // v0.9.95: the Setup page is the NOT-INSTALLED boot gate — the pair
    // is the GUI setup page's own grammar: Install OPENS the dedicated
    // Install page (never the install itself), Live records the setup
    // marker, closes the gate and enters the app — in the TUI on the
    // home screen with an emptied navigation stack, or through the
    // restart handoff when the chosen interface is the GUI. The gate
    // writes through the shared settings service, so the run rides the
    // HOME sandbox.
    with_sandbox_home(|| {
        // ── LIVE: armed on entry (§22.10 — the install is the heavy
        // primary). The chosen interface decides where the session goes:
        // the full build walks the Interface choice onto TUI through the
        // real keys first; a TUI-only build IS its frontend; a GUI-only
        // build hands the session over through the restart message.
        let (mut state, mut rx) = starter();
        state.screen = Screen::Setup;
        state.setup.focus = sakura_starter_tui::screens::setup::SetupFocus::Actions;
        assert_eq!(state.setup.action, 1, "Live is armed by default");
        assert!(!state.settings.tui_setup_answered, "not yet answered");
        if sakura_starter_core::cli::BUILD_VARIANT
            == sakura_starter_core::cli::BuildVariant::Both
        {
            // Theme → Interface: flip the choice onto TUI (it persists
            // immediately — the launcher reads it on every launch), then
            // walk to the actions.
            state.setup.focus = sakura_starter_tui::screens::setup::SetupFocus::Theme;
            assert!(press(&mut state, TuiKey::Down)); // → Interface
            assert!(press(&mut state, TuiKey::Space)); // GUI → TUI
            assert_eq!(state.settings.default_interface, "tui");
            assert!(press(&mut state, TuiKey::Down)); // → Actions
        }
        assert!(press(&mut state, TuiKey::Enter));
        if sakura_starter_core::cli::BUILD_VARIANT == sakura_starter_core::cli::BuildVariant::Both
            || sakura_starter_core::cli::BUILD_VARIANT
                == sakura_starter_core::cli::BuildVariant::TuiOnly
        {
            // The terminal keeps the session: the app is entered on the
            // home screen with an emptied navigation stack.
            assert_eq!(state.screen, Screen::Home, "Live enters the app on home");
            assert!(
                state.nav_stack.is_empty(),
                "the gate never rides the navigation stack"
            );
            assert_quiet(&mut rx);
        } else {
            // A GUI-only AppImage hands the session to the graphical
            // interface — the same restart message F1 rides.
            assert_eq!(state.screen, Screen::Setup, "the handoff owns the exit");
            assert!(matches!(rx.try_recv(), Ok(CoreMsg::SwitchFrontend)));
        }
        assert!(
            state.settings.tui_setup_answered,
            "Live saves the gate marker"
        );
        assert!(
            !sakura_starter_tui::screens::setup::gate_needed(&state.settings),
            "an answered gate never opens again"
        );
        // The marker survived the settings file round-trip.
        let saved = sakura_starter_core::persistence::AppPaths::discover()
            .load_settings()
            .expect("the settings file round-trips");
        assert!(saved.tui_setup_answered, "the gate marker persisted");

        // ── INSTALL: the arm OPENS the dedicated Install page — never
        // the install itself — and Esc walks back to the gate.
        let (mut state, _rx) = starter();
        state.screen = Screen::Setup;
        state.setup.focus = sakura_starter_tui::screens::setup::SetupFocus::Actions;
        state.setup.action = 0; // Install
        assert!(press(&mut state, TuiKey::Enter));
        assert_eq!(
            state.screen, Screen::Install,
            "the Install arm opens the Install page"
        );
        assert!(!state.install.busy, "nothing installed from the gate");
        assert!(press(&mut state, TuiKey::Esc));
        assert_eq!(state.screen, Screen::Setup, "Esc walks back to the gate");
    });
}
