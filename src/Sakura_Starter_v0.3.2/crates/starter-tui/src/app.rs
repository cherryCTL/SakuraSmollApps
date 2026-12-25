//! The TUI application state and event loop — the terminal frontend's core.
//!
//! Everything here is shared family infrastructure, carried over from the
//! reference implementation: the CoreMsg channel (the terminal face of the
//! update/install/uninstall/switch flows), the AppState, the Hamburger
//! Navigation frame contract (the tabs island that opens every frame and the
//! per-screen foot island that closes it — see `screens::mod`), the shared
//! shortcut dispatch and the not-installed Setup gate. A product built on
//! the Starter adds ITS screens, messages and state beside these — the
//! shared pieces stay exactly as they are.

use crate::glyphs::Glyphs;
use crate::screens::{self, Outcome, Screen};
use crate::term::{RepeatGate, TerminalGuard, TuiKey};
use crate::theme::{ColorCap, TuiTheme};
use futures_util::StreamExt;
use ratatui::{Terminal, backend::CrosstermBackend, layout::Rect};
use sakura_starter_core::cli::Frontend;
use sakura_starter_core::services::handoff;
use sakura_starter_core::services::release_check::{
    ReleaseCheckOutcome, RemoteRelease, check_latest_release,
};
use sakura_starter_core::services::updater;
use sakura_starter_core::services::sound::{self, SoundEvent};
use sakura_starter_core::shortcuts::ShortcutAction;
use std::io::{self, Stdout};
use std::time::{Duration, Instant};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

/// The messages the event loop handles. One bounded channel carries every
/// background answer back into the UI state; nothing blocks the render path.
#[allow(clippy::large_enum_variant)]
pub enum CoreMsg {
    /// The transient status line (save failures, clipboard notes) — the
    /// terminal's one note channel, shown for three seconds in red.
    Note(String),
    /// Copy text through the Linux clipboard adapter.
    CopyText(String),
    /// The uninstall run carries the SELECTED item ids and the BACKUP
    /// switch — the app's own files CUT to the Desktop instead of being
    /// deleted.
    RunUninstall(Vec<String>, bool),
    UninstallDone(Vec<String>, Vec<std::path::PathBuf>),
    /// The dedicated Install page's run — the exact options the GUI install
    /// dialog collects, through the SAME shared backend (`perform_install`).
    RunInstall(sakura_starter_core::platform::desktop_entry::InstallOptions),
    /// The install run's outcome — the localized note lands on the Install
    /// page.
    InstallDone(sakura_starter_core::platform::desktop_entry::InstallOutcome),
    /// The restart-based frontend switch. F1, the About `Switch to GUI`
    /// action and the Settings default-interface row all send this one
    /// message; the handler flips the saved default, spawns the launcher
    /// detached and quits — the app closes once and reopens in the new
    /// default on its home screen (Blueprint §21.10).
    SwitchFrontend,
    /// Clipboard text routed into the focused editable field by the shared
    /// Ctrl+V paste action.
    PasteIntoField {
        row: usize,
        text: String,
    },
    /// Run the release-source check OFF the event loop — the About `u` key
    /// and the scheduled startup check both send this; the answer lands as
    /// [`CoreMsg::UpdateCheckDone`] (the terminal face of the GUI About
    /// page's update center). The MANUAL check opens the update page in its
    /// Checking phase (the GUI's Installed face); the scheduled check stays
    /// silent and only a FOUND release announces itself.
    RunUpdateCheck {
        /// True for the silent scheduled check (no "looking" phase; only a
        /// found release announces itself, exactly like the GUI).
        silent: bool,
    },
    /// The check's answer — a found release parks itself on the update
    /// center and the page shows its Available view.
    UpdateCheckDone {
        silent: bool,
        outcome: Result<ReleaseCheckOutcome, String>,
    },
    /// Accept the waiting release — download the AppImage asset (progress
    /// through [`CoreMsg::UpdateProgress`]) and install it over the running
    /// copy through the shared updater.
    RunUpdateInstall(Box<RemoteRelease>),
    /// Download progress (bytes received, total when known).
    UpdateProgress(u64, Option<u64>),
    /// The downloaded asset is moving into place — the update page's
    /// Installing phase.
    UpdateInstalling,
    /// The download+install finished — the note explains the outcome.
    UpdateInstallDone(Result<String, String>),
    /// The remote plan for a parked release was computed off the event
    /// loop — the render path reads the PIN (the GUI's own
    /// `UpdateSubject::Remote(release, plan)`; this never re-walks the
    /// install destinations on EVERY repaint).
    RemotePlanDiscovered(updater::UpdatePlan),
    /// The STARTUP local-offer discovery — is an OLDER copy installed than
    /// this running build? (the GUI's mount hook; a found plan opens the
    /// update page in its Offer phase with the bundled changelog's patch
    /// list).
    UpdatePlanDiscovered(Option<updater::UpdatePlan>),
    /// Accept the local plan — the update page's Busy phase while the
    /// shared updater runs the copy over the old install.
    RunUpdateLocalInstall(updater::UpdatePlan),
    /// The local update run's outcome (the done note explains every
    /// integration the run refreshed, like the GUI's).
    UpdateLocalInstallDone(Result<String, String>),
}

/// Scheduler timing state (rescan requests come from the settings screen).
///
/// The tab-away parking clock is the family pattern: the last instant each
/// page id was the ACTIVE page. A page stays "alive" for
/// [`crate::PARK_GRACE`] after it was last active; its automatic cadences
/// park once the grace elapses and resume the moment the user returns. The
/// Starter itself runs no background cadence — a product's screens hook
/// their cadence gates onto this same clock.
#[derive(Clone, Debug)]
pub struct Schedule {
    pub page_seen: std::collections::HashMap<&'static str, Instant>,
}

impl Schedule {
    /// Mark one page id as active at `now` (the tick's own bookkeeping).
    pub fn mark_page(&mut self, page: &'static str, now: Instant) {
        self.page_seen.insert(page, now);
    }

    /// Is one page still inside the parking grace at `now`? Uses the shared
    /// core helper so the TUI and the GUI can never disagree about the
    /// 30-second window.
    pub fn page_alive(&self, page: &str, now: Instant) -> bool {
        sakura_starter_core::pages::page_alive_within(self.page_seen.get(page).copied(), now)
    }
}

/// The full TUI application state: shared Core snapshots + transient view
/// state. Every screen keeps only transient view state (selection, scroll,
/// focus); all domain data comes from the Core.
pub struct AppState {
    pub settings: sakura_starter_core::model::Settings,
    pub screen: Screen,
    /// The shared UPDATE CENTER — the page's phase plus the subjects that
    /// wait (a declined local plan, a deferred release); the About button's
    /// Update face lights while any subject waits.
    pub update: screens::update::UpdateCenter,
    /// The navigation return stack. `Esc` pops exactly one level — never an
    /// unconditional jump to the home screen.
    pub nav_stack: Vec<Screen>,
    pub cols: usize,
    pub rows: usize,
    pub theme: TuiTheme,
    pub glyphs: Glyphs,
    pub color_cap: ColorCap,
    pub schedule: Schedule,
    pub showcase: screens::showcase::ShowcaseState,
    pub settings_nav: screens::settings::SettingsState,
    pub find: screens::find::FindState,
    pub about: screens::about::AboutState,
    /// The in-app Setup page's own state (the GUI first-run setup's
    /// terminal twin).
    pub setup: screens::setup::SetupState,
    /// The dedicated Install page's own state (the GUI install dialog's
    /// terminal twin).
    pub install: screens::install::InstallState,
    /// The dedicated Uninstall page's own state (the GUI uninstall page's
    /// terminal twin).
    pub uninstall: screens::uninstall::UninstallState,
    status: Option<(String, Instant)>,
    tx: UnboundedSender<CoreMsg>,
    /// Set when the loop should exit cleanly.
    pub quit: bool,
}

impl AppState {
    /// A deterministic state for `TestBackend` renderer tests: the same
    /// construction path as `run_async`, with no Core tasks attached and a
    /// receiver for anything the render path emits.
    #[doc(hidden)]
    pub fn for_renderer_tests(
        settings: sakura_starter_core::model::Settings,
        color_cap: ColorCap,
        ascii: bool,
    ) -> (Self, UnboundedReceiver<CoreMsg>) {
        // The theme follows the stored per-appearance terminal background
        // choice.
        let theme = TuiTheme::resolve_from_settings(&settings, color_cap);
        let glyph_mode = if ascii {
            "ascii".to_string()
        } else {
            settings.tui_glyph_mode.clone()
        };
        let glyphs = Glyphs::resolve(&glyph_mode);
        let (tx, rx) = unbounded_channel();
        (
            Self {
                settings,
                screen: Screen::Home,
                update: Default::default(),
                nav_stack: Vec::new(),
                cols: 80,
                rows: 24,
                theme,
                glyphs,
                color_cap,
                schedule: Schedule {
                    page_seen: Default::default(),
                },
                showcase: Default::default(),
                settings_nav: Default::default(),
                find: Default::default(),
                about: Default::default(),
                setup: Default::default(),
                install: Default::default(),
                uninstall: Default::default(),
                status: None,
                tx: tx.clone(),
                quit: false,
            },
            rx,
        )
    }

    /// The deterministic interaction hook for renderer tests — the same
    /// dispatch the event loop runs (returns whether the frame needs a
    /// repaint). Never called by the real frontend.
    #[doc(hidden)]
    pub fn dispatch_key_for_tests(&mut self, key: TuiKey) -> bool {
        handle_key(self, key)
    }

    /// Resize the test state.
    #[doc(hidden)]
    pub fn set_size(&mut self, cols: usize, rows: usize) {
        self.cols = cols;
        self.rows = rows;
    }

    /// Push the current screen onto the navigation return stack and switch.
    /// The same destination twice in a row replaces instead of stacking a
    /// duplicate.
    pub fn navigate(&mut self, screen: Screen) {
        if screen != self.screen {
            self.nav_stack.push(self.screen);
            // Keep the stack bounded: deep chains collapse to their tail.
            if self.nav_stack.len() > 32 {
                self.nav_stack.remove(0);
            }
            self.screen = screen;
        }
        self.entered_screen();
    }

    /// Pop exactly one navigation level; an empty stack lands on the home
    /// screen (the root destination), never a hidden jump.
    pub fn pop_navigation(&mut self) {
        self.screen = self.nav_stack.pop().unwrap_or(Screen::Home);
        self.entered_screen();
    }

    /// The clean entry into the app from the NOT-INSTALLED setup gate — the
    /// Live action empties the navigation stack and opens the home screen,
    /// so Esc from the home page can never fall back onto the gate page it
    /// came from.
    pub fn enter_app(&mut self) {
        self.nav_stack.clear();
        self.screen = Screen::Home;
        self.entered_screen();
    }

    /// Does an editable surface own text focus right now? The reader loop,
    /// the shared-chord gate and the quick-quit alias all ask this ONE
    /// question — a text surface owns its plain keys: double letters are
    /// typing, not auto-repeat (the RepeatGate's editing twin), `q` is a
    /// character, never quit, and the reserved chords fall through to the
    /// field.
    pub fn text_input_active(&self) -> bool {
        self.settings_nav.edit.is_some() || self.screen == Screen::Find || self.install.prompt.is_some()
    }

    /// Per-screen side effects after a transition (refresh triggers and
    /// collector gates).
    fn entered_screen(&mut self) {
        // Entering About caches the installed state its action row reads.
        if self.screen == Screen::About {
            self.about.installed =
                sakura_starter_core::services::updater::is_installed();
        }
        // The Setup page collects its requirement manifest fresh on every
        // visit — the same typed collect the GUI's RequirementsScreen runs.
        if self.screen == Screen::Setup {
            screens::setup::refresh_requirements(self);
        }
        // The Uninstall page re-discovers its cleanup items on every visit —
        // the same walk the GUI page runs.
        if self.screen == Screen::Uninstall {
            screens::uninstall::refresh_items(self);
        }
    }

    /// Navigate to a canonical page id from the shared registry context
    /// (`home`, `settings`, `about`, …).
    pub fn navigate_to_page_id(&mut self, page_id: &str) {
        if let Some(screen) = screen_for_page_id(page_id) {
            if screen == Screen::Shortcuts {
                self.about.selected = 1;
            } else if screen == Screen::About {
                self.about.selected = 0;
            }
            self.navigate(screen);
        }
    }

    /// The canonical page id of the current screen (the same stable id the
    /// GUI uses for its destinations).
    pub fn page_id(&self) -> &'static str {
        page_id_for_screen(self.screen)
    }

    /// The shared registry's page for a Ctrl+digit destination.
    pub fn navigate_registry_page(&mut self, page: sakura_starter_core::AppPage) {
        match page {
            sakura_starter_core::AppPage::Home => self.navigate(Screen::Home),
            sakura_starter_core::AppPage::Settings => self.navigate(Screen::Settings),
            sakura_starter_core::AppPage::Shortcuts => {
                self.about.selected = 1;
                self.navigate(Screen::Shortcuts);
            }
            sakura_starter_core::AppPage::About => {
                self.about.selected = 0;
                self.navigate(Screen::About);
            }
            // Uninstall is its own dedicated screen — the registry's
            // destination opens the page itself, exactly like the GUI's own
            // Uninstall page.
            sakura_starter_core::AppPage::Uninstall => self.navigate(Screen::Uninstall),
        }
    }

    /// The TUI speaks ENGLISH ONLY — the stored `language` preference
    /// belongs to the GUI's bilingual interface and is honoured there; the
    /// terminal ignores it (the Persian shaping pipeline is retained in-tree
    /// as historical source, never compiled).
    pub fn language(&self) -> sakura_starter_core::i18n::Language {
        sakura_starter_core::i18n::Language::En
    }

    pub fn send(&self, message: CoreMsg) {
        let _ = self.tx.send(message);
    }

    pub fn status_message(&mut self, message: impl Into<String>) {
        self.status = Some((message.into(), Instant::now() + Duration::from_secs(3)));
    }

    /// Save through the shared settings service (the same path the GUI uses).
    pub fn save_settings(&self) {
        let paths = sakura_starter_core::persistence::AppPaths::discover();
        let mut settings = self.settings.clone();
        settings.validate();
        if let Err(error) = paths.save_settings(&settings) {
            let _ = self.tx.send(CoreMsg::Note(
                sakura_starter_core::i18n::texts(self.language())
                    .tui_note_save_failed
                    .replace("{}", &error.to_string()),
            ));
        }
    }

    /// Re-resolve the theme from the stored slug, appearance and per-
    /// appearance terminal background choice.
    pub fn refresh_theme(&mut self) {
        self.theme = TuiTheme::resolve_from_settings(&self.settings, self.color_cap);
    }

    /// The shared search index for the Find view.
    pub fn search_entries(&self) -> Vec<sakura_starter_core::search::SearchEntry> {
        let t = sakura_starter_core::i18n::texts(self.language());
        sakura_starter_core::search::build_search_entries(&self.settings, t)
    }

    /// The transient status line is ERROR-ONLY. When an error lands, it
    /// replaces the screen's CONTEXTUAL footer row — the line directly
    /// above the global CTRL map — for three seconds, so the map itself
    /// stays visible under every error; the contextual row returns on its
    /// own.
    pub fn render_screen(&self) -> Vec<crate::line::Ln> {
        // The update-center PAGE — an open phase OWNS the whole screen (its
        // own dedicated, centered page, exactly like every other screen)
        // instead of overlaying the live home; the error toast never paints
        // over the update's own explanations.
        if self.update.phase.open() {
            return screens::update::render_page(self, self.cols, self.rows);
        }
        let mut frame = match self.screen {
            Screen::Home => screens::showcase::render(self, self.cols, self.rows),
            Screen::Settings => screens::settings::render(self, self.cols, self.rows),
            Screen::About | Screen::Shortcuts => screens::about::render(self, self.cols, self.rows),
            Screen::Find => screens::find::render(self, self.cols, self.rows),
            // The three product-lifecycle pages — the GUI's setup, install
            // and uninstall faces as their own screens.
            Screen::Setup => screens::setup::render(self, self.cols, self.rows),
            Screen::Install => screens::install::render(self, self.cols, self.rows),
            Screen::Uninstall => screens::uninstall::render(self, self.cols, self.rows),
        };
        if let Some((message, _)) = &self.status {
            let status_line = crate::line::Ln::styled(
                message.clone(),
                ratatui::style::Style::new().fg(self.theme.red),
            );
            // The error replaces the CONTEXTUAL row — the frame's LAST line
            // (the map sits at the TOP now) — so the CTRL map itself stays
            // visible under every error; the contextual row returns on its
            // own.
            if !frame.is_empty() {
                let last = frame.len() - 1;
                frame[last] = status_line;
            } else {
                frame.push(status_line);
            }
        }
        frame
    }
}

/// Launch options from the command line.
#[derive(Clone, Debug, Default)]
pub struct RunOptions {
    /// `--no-color` / `--color` override.
    pub color_override: Option<ColorCap>,
    /// `--ascii` forces the ASCII glyph set for this session.
    pub ascii: bool,
    /// Open the first-run Requirements bootstrap screen instead of the home
    /// screen (§21.9).
    pub requirements: bool,
    /// The sonames the GUI binary could not resolve (the launcher's
    /// `--lib-errors` handoff) — opens the Library errors recovery screen
    /// instead of the home screen.
    pub lib_errors: Option<Vec<String>>,
}

/// Run the TUI frontend.
pub fn run(options: RunOptions) -> anyhow::Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    runtime.block_on(async {
        // §21.9: the Requirements bootstrap screen runs first when requested.
        // It restores the terminal before returning; choosing "Run TUI"
        // continues into the ordinary terminal interface below.
        if options.requirements {
            match crate::bootstrap::run_requirements(options.color_override, options.ascii)? {
                crate::bootstrap::BootstrapOutcome::RunTui => {}
                crate::bootstrap::BootstrapOutcome::RunGui
                | crate::bootstrap::BootstrapOutcome::Exit => return Ok(()),
            }
        }
        // The LIBRARY ERRORS recovery screen — the launcher's library
        // fallback landing page. "Open setup in TUI" chains into the same
        // Requirements bootstrap above; "Use TUI from now on" already
        // persisted the default interface and simply continues into the
        // terminal interface below.
        if let Some(missing) = options.lib_errors.clone() {
            match crate::liberrors::run_library_errors(
                &missing,
                options.color_override,
                options.ascii,
            )? {
                crate::liberrors::LibErrorsOutcome::RunTui => {}
                crate::liberrors::LibErrorsOutcome::Setup => {
                    match crate::bootstrap::run_requirements(options.color_override, options.ascii)? {
                        crate::bootstrap::BootstrapOutcome::RunTui => {}
                        crate::bootstrap::BootstrapOutcome::RunGui
                        | crate::bootstrap::BootstrapOutcome::Exit => return Ok(()),
                    }
                }
                crate::liberrors::LibErrorsOutcome::Exit => return Ok(()),
            }
        }
        run_async(options).await
    })
}

async fn run_async(options: RunOptions) -> anyhow::Result<()> {
    let paths = sakura_starter_core::persistence::AppPaths::discover();
    let mut settings = paths
        .load_settings()
        .unwrap_or_else(|_| sakura_starter_core::model::Settings::default_for_system());
    settings.validate();

    let color_cap = ColorCap::detect(options.color_override);
    // The theme follows the stored per-appearance terminal background
    // choice.
    let theme = TuiTheme::resolve_from_settings(&settings, color_cap);
    let glyph_mode = if options.ascii {
        "ascii".to_string()
    } else {
        settings.tui_glyph_mode.clone()
    };
    let glyphs = Glyphs::resolve(&glyph_mode);

    let (tx, mut rx) = unbounded_channel::<CoreMsg>();

    let mut state = AppState {
        schedule: Schedule {
            page_seen: Default::default(),
        },
        settings,
        screen: Screen::Home,
        update: Default::default(),
        nav_stack: Vec::new(),
        cols: 80,
        rows: 24,
        theme,
        glyphs,
        color_cap,
        showcase: Default::default(),
        settings_nav: Default::default(),
        find: Default::default(),
        about: Default::default(),
        setup: Default::default(),
        install: Default::default(),
        uninstall: Default::default(),
        status: None,
        tx: tx.clone(),
        quit: false,
    };

    // The SCHEDULED update check — the terminal face of the GUI About
    // page's "Keep updated" choice. When the user picked an interval and
    // enough days passed since the last stored check, ask the release
    // source quietly; only a FOUND release announces itself (the update
    // page's Available view + the transient status line) — every other
    // answer stays silent. A product without a configured source answers
    // NotConfigured without any network traffic at all.
    if state.settings.update_check_interval_days > 0 {
        let now = chrono::Utc::now().timestamp();
        let last_checked = state.settings.update_last_checked_unix;
        let due =
            now.saturating_sub(last_checked.max(0)) >= (state.settings.update_check_interval_days as i64) * 86_400;
        if due {
            state.send(CoreMsg::RunUpdateCheck { silent: true });
        }
    }
    // The STARTUP LOCAL OFFER — is an OLDER copy installed than this
    // running build? The GUI asks the same question at mount; a found plan
    // opens the update page in its Offer phase with the bundled changelog's
    // patch list (every version between the old install and this build).
    {
        let tx = state.tx.clone();
        tokio::task::spawn_blocking(move || {
            let plan = updater::find_update_plan();
            let _ = tx.send(CoreMsg::UpdatePlanDiscovered(plan));
        });
    }

    // Interface switches are restarts — there is no pending handoff record
    // to consume. A fresh start always opens the home screen; theme,
    // appearance and language arrive through the shared settings file.
    // EXCEPT through the NOT-INSTALLED setup gate — the program has no
    // install on this machine (no desktop entry, no PATH command, no
    // home-folder AppImage — the updater's own discovery) and the user
    // never answered the gate's Live action, so the terminal opens on the
    // Setup page offering the install flow or live use instead of the home
    // screen.
    if screens::setup::gate_needed(&state.settings) {
        state.screen = Screen::Setup;
        screens::setup::refresh_requirements(&mut state);
    }

    // Terminal lifecycle.
    let mut guard = TerminalGuard::enter()?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    // No explicit clear(): the alternate screen starts blank and the first
    // diffed draw repaints everything. Avoiding the extra cursor-position
    // query also keeps startup robust on terminals that answer slowly.

    let mut events = crossterm::event::EventStream::new();
    let mut tick = tokio::time::interval(Duration::from_millis(250));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut repeat = RepeatGate::default();
    let mut dirty = true;

    let result = loop {
        let size = terminal.size();
        match size {
            Ok(area) => {
                let (cols, rows) = (area.width as usize, area.height as usize);
                if state.cols != cols || state.rows != rows {
                    state.cols = cols;
                    state.rows = rows;
                    dirty = true;
                }
            }
            Err(error) => break Err(anyhow::anyhow!("reading terminal size: {error}")),
        }
        if dirty {
            let frame = state.render_screen();
            if let Err(error) = paint(&mut terminal, &frame, &state.theme) {
                break Err(anyhow::anyhow!("painting: {error}"));
            }
            dirty = false;
        }

        tokio::select! {
            maybe_event = events.next() => {
                match maybe_event {
                    Some(Ok(event)) => {
                        if let crossterm::event::Event::Resize(cols, rows) = event {
                            state.cols = cols as usize;
                            state.rows = rows as usize;
                            dirty = true;
                        } else if let crossterm::event::Event::Key(key_event) = event {
                            if let Some(key) = crate::term::decode_key(key_event) {
                                // A text surface owns its plain keys — double
                                // letters are typing, never auto-repeat, so
                                // the gate's editing twin answers while an
                                // editable field has focus (the action gate
                                // keeps its own rhythm everywhere else).
                                let allowed = if state.text_input_active() {
                                    repeat.process_while_editing(key, key_event.kind)
                                } else {
                                    repeat.process(key, key_event.kind)
                                };
                                if allowed {
                                    if handle_key(&mut state, key) {
                                        dirty = true;
                                    }
                                    if state.quit {
                                        break Ok(());
                                    }
                                }
                            }
                        }
                        // Mouse events: not captured; keyboard-only operation.
                    }
                    Some(Err(error)) => {
                        break Err(anyhow::anyhow!("terminal event stream: {error}"));
                    }
                    None => break Ok(()),
                }
            }
            _ = tick.tick() => {
                if let Some((_, until)) = state.status {
                    if Instant::now() >= until {
                        state.status = None;
                        dirty = true;
                    }
                }
                // The tab-away parking clock — mark the ACTIVE page as
                // just-seen every tick. The Starter itself runs no
                // background cadence; a product's cadence gates ask
                // `schedule.page_alive` the same way.
                state
                    .schedule
                    .mark_page(state.page_id(), Instant::now());
            }
            message = rx.recv() => {
                match message {
                    Some(message) => {
                        if handle_message(&mut state, message) {
                            dirty = true;
                        }
                        // A successful interface switch sets `quit` directly
                        // from the message handler: exit here so this
                        // frontend relinquishes its terminal the moment the
                        // restart has been spawned.
                        if state.quit {
                            break Ok(());
                        }
                    }
                    None => break Ok(()),
                }
            }
        }
    };

    // Restore the terminal on every exit path.
    guard.leave();
    let _ = terminal.show_cursor();
    result
}

/// Paint the composed lines onto the Ratatui buffer (diffed, no flicker).
fn paint(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    lines: &[crate::line::Ln],
    theme: &TuiTheme,
) -> io::Result<()> {
    terminal
        .draw(|frame| {
            let area = frame.area();
            for (index, line) in lines.iter().enumerate().take(area.height as usize) {
                frame.render_widget(
                    line.render(),
                    Rect {
                        x: 0,
                        y: index as u16,
                        width: area.width,
                        height: 1,
                    },
                );
            }
            // Apply the canvas fallback after row rendering. Some spacer spans
            // intentionally carry Color::Reset and would otherwise erase a
            // background set before rendering; explicit surface colours stay.
            // Light appearance additionally repaints every cell that still
            // carries the terminal's DEFAULT foreground with the resolved
            // text colour — a dark-session terminal default fg is invisible
            // against the painted light canvas.
            if let Some(canvas_bg) = theme.canvas_bg {
                crate::line::paint_canvas_background(frame.buffer_mut(), area, canvas_bg);
                crate::line::paint_default_foreground(frame.buffer_mut(), area, theme.text);
            }
        })
        .map(|_| ())
}

/// The ONE restart-based interface switch (Blueprint §21.10): gate the
/// destination's requirements, flip the saved default, spawn the restart
/// vehicle detached and quit. A blocked or failed switch explains itself on
/// the status line and the TUI stays exactly as it was.
fn start_interface_switch(state: &mut AppState) {
    match handoff::restart_in_frontend(Frontend::Gui) {
        Ok(()) => {
            // The launcher now owns the restart; this frontend is done. The
            // RAII guard restores the terminal on the exit path.
            state.quit = true;
        }
        Err(note) => {
            // The Core routine restored the saved default on every failure
            // path; reload it so the Settings row shows the truth again.
            if let Ok(saved) =
                sakura_starter_core::persistence::AppPaths::discover().load_settings()
            {
                state.settings.default_interface = saved.default_interface;
            }
            state.about.note = note.clone();
            state.status_message(note);
        }
    }
}

fn handle_message(state: &mut AppState, message: CoreMsg) -> bool {
    match message {
        CoreMsg::Note(note) => {
            state.status_message(note);
            true
        }
        CoreMsg::CopyText(text) => {
            let tx = state.tx.clone();
            let language = state.language();
            tokio::spawn(async move {
                let t = sakura_starter_core::i18n::texts(language);
                let note = match sakura_starter_core::platform::copy_text_to_clipboard(&text).await {
                    Ok(()) => t.copy.to_string(),
                    Err(error) => t.tui_note_clipboard.replace("{}", &error.to_string()),
                };
                let _ = tx.send(CoreMsg::Note(note));
            });
            false
        }
        CoreMsg::RunUninstall(ids, backup) => {
            // The handler's own in-flight guard (the GUI's shell-level
            // signal rule) — a run already in flight (or an empty
            // selection) never starts a SECOND removal, even if the page was
            // re-entered and its `busy` face re-armed.
            if state.uninstall.in_flight || ids.is_empty() {
                return false;
            }
            state.uninstall.in_flight = true;
            state.uninstall.busy = true;
            let tx = state.tx.clone();
            tokio::spawn(async move {
                // The run honours the page's own per-item selection — only
                // the ids the checkboxes picked, through the same
                // backup-aware shared backend the GUI page rides. The
                // discovery walk rides `spawn_blocking` like every GUI disk
                // walk (never on the async executor).
                let items = tokio::task::spawn_blocking(
                    sakura_starter_core::services::cleaner::discover_cleanup_items,
                )
                .await
                .unwrap_or_default();
                let chosen: Vec<String> = items
                    .iter()
                    .filter(|item| item.exists && ids.contains(&item.id))
                    .map(|item| item.id.clone())
                    .collect();
                let (removed, backed_up) =
                    sakura_starter_core::services::cleaner::remove_cleanup_items_with_backup(
                        &chosen, backup,
                    )
                    .await;
                let _ = tx.send(CoreMsg::UninstallDone(removed, backed_up));
            });
            false
        }
        CoreMsg::UninstallDone(removed, backed_up) => {
            // Both notes land on the UNINSTALL page itself — the same pair
            // the GUI surfaces beside its Clean button.
            let t = sakura_starter_core::i18n::texts(state.language());
            let note = if removed.is_empty() {
                String::new()
            } else {
                t.uninstalled_count(removed.len())
            };
            let backup_note = if backed_up.is_empty() {
                String::new()
            } else {
                t.uninstall_backup_note(backed_up.len())
            };
            state.uninstall.busy = false;
            state.uninstall.in_flight = false;
            state.about.installed = sakura_starter_core::services::updater::is_installed();
            state.uninstall.note = if note.is_empty() {
                t.tui_note_nothing_removed.to_string()
            } else {
                note
            };
            state.uninstall.backup_note = backup_note;
            // The items re-discover so every removed row flips to its
            // "already gone" face at once.
            screens::uninstall::refresh_items(state);
            true
        }
        CoreMsg::RunInstall(options) => {
            // The same in-flight guard as the removal — one install at a
            // time (the GUI locks its dialog buttons while the run is on).
            if state.install.in_flight {
                return false;
            }
            state.install.in_flight = true;
            state.install.busy = true;
            let tx = state.tx.clone();
            tokio::task::spawn_blocking(move || {
                let outcome =
                    sakura_starter_core::platform::desktop_entry::perform_install(options);
                let _ = tx.send(CoreMsg::InstallDone(outcome));
            });
            false
        }
        CoreMsg::InstallDone(outcome) => {
            // The localized note — the exact wording the GUI's install
            // dialog feeds back after a run.
            let t = sakura_starter_core::i18n::texts(state.language());
            state.install.busy = false;
            state.install.in_flight = false;
            // The install footprint just changed — the About face's cache
            // refreshes the same moment the GUI's signal does.
            state.about.installed = sakura_starter_core::services::updater::is_installed();
            state.install.note = match outcome {
                sakura_starter_core::platform::desktop_entry::InstallOutcome::Done {
                    path,
                    trashed_original,
                } => t.install_done_note(&path, trashed_original.is_some()),
                sakura_starter_core::platform::desktop_entry::InstallOutcome::NothingSelected => {
                    t.install_nothing_selected.to_string()
                }
                sakura_starter_core::platform::desktop_entry::InstallOutcome::NeedsAppImage => {
                    t.install_needs_appimage.to_string()
                }
            };
            true
        }
        CoreMsg::SwitchFrontend => {
            // The ONE restart-based switch. F1, the About `Switch to GUI`
            // action and the Settings default-interface row all land here:
            // flip the saved default, spawn the launcher detached, quit. A
            // blocked or failed switch explains itself and the TUI stays
            // exactly as it was (Blueprint §21.10).
            start_interface_switch(state);
            true
        }
        CoreMsg::PasteIntoField { row, text } => {
            if let Some((edit_row, prompt, current)) = state.settings_nav.edit.clone() {
                if edit_row == row {
                    let merged = format!("{current}{text}");
                    state.settings_nav.edit = Some((row, prompt, merged));
                }
            } else if state.install.prompt.is_some() {
                let merged = format!(
                    "{}{text}",
                    state.install.prompt.clone().unwrap_or_default()
                );
                state.install.prompt = Some(merged);
            }
            true
        }
        // The release-source check runs OFF the event loop. The MANUAL check
        // opens the update page's Checking phase (the GUI's Installed
        // face); the scheduled check stays silent.
        CoreMsg::RunUpdateCheck { silent } => {
            state.update.check_busy = true;
            if !silent {
                state.update.phase = crate::screens::update::UpdatePopupPhase::Checking;
                state.update.notes_offset = 0;
            }
            let tx = state.tx.clone();
            tokio::spawn(async move {
                let outcome = check_latest_release().await;
                let _ = tx.send(CoreMsg::UpdateCheckDone { silent, outcome });
            });
            true
        }
        CoreMsg::UpdateCheckDone { silent, outcome } => {
            state.update.check_busy = false;
            let t = sakura_starter_core::i18n::texts(state.language());
            // Only the SCHEDULED check writes its stamp (the GUI's own rule
            // — its manual About check never stamps, so a manual answer
            // never postpones the next scheduled one). A network failure
            // still leaves it alone, so the next launch retries instead of
            // silently skipping a day.
            if silent && outcome.is_ok() {
                state.settings.update_last_checked_unix = chrono::Utc::now().timestamp();
                state.save_settings();
            }
            // The manual check's answer lands on the UPDATE PAGE — a
            // dismissed spinner drops it ENTIRELY (the GUI's own rule: the
            // result applies only while the page still shows its Checking
            // phase — no parked release, no Update face).
            let page_still_checking = !silent
                && state.update.phase == crate::screens::update::UpdatePopupPhase::Checking;
            match outcome {
                Ok(ReleaseCheckOutcome::Available(release)) => {
                    // The found release speaks — the same event the GUI's
                    // startup check plays (the completion family, gated by
                    // the Sound island's own switch).
                    sound::play(SoundEvent::UpdateAvailable, &state.settings);
                    if silent {
                        park_remote_release(state, release);
                        // The scheduled check found news: the update page
                        // claims the stage only when nothing else has it
                        // (the GUI's own rule) and the transient status line
                        // carries it to whatever screen is open.
                        state.status_message(t.update_available_headline);
                        if !state.update.phase.open() {
                            state.update.phase =
                                crate::screens::update::UpdatePopupPhase::Available;
                        }
                    } else if page_still_checking {
                        park_remote_release(state, release);
                        state.update.phase = crate::screens::update::UpdatePopupPhase::Available;
                    }
                    true
                }
                Ok(ReleaseCheckOutcome::UpToDate) => {
                    if page_still_checking {
                        state.update.phase = crate::screens::update::UpdatePopupPhase::Done(
                            t.update_check_uptodate.to_string(),
                        );
                    }
                    true
                }
                Ok(ReleaseCheckOutcome::NoReleases) => {
                    if page_still_checking {
                        state.update.phase = crate::screens::update::UpdatePopupPhase::Done(
                            t.update_check_no_releases.to_string(),
                        );
                    }
                    true
                }
                Ok(ReleaseCheckOutcome::NotConfigured) => {
                    if page_still_checking {
                        state.update.phase = crate::screens::update::UpdatePopupPhase::Done(
                            t.update_check_not_configured.to_string(),
                        );
                    }
                    true
                }
                Err(error) => {
                    if page_still_checking {
                        state.update.phase = crate::screens::update::UpdatePopupPhase::Failed(
                            format!("{} {}", t.update_check_failed, error),
                        );
                    }
                    true
                }
            }
        }
        CoreMsg::RemotePlanDiscovered(plan) => {
            // Pin the remote plan for the STILL-PARKED release only — a
            // newer check may have re-parked the subject while the blocking
            // walk was on, and a stale pin must never land.
            if state
                .update
                .release
                .as_ref()
                .is_some_and(|release| release.version == plan.new_version)
            {
                state.update.remote_plan = Some(plan);
                true
            } else {
                false
            }
        }
        // The startup local-offer discovery answered — a found plan parks
        // itself and the update page opens in its Offer phase (the GUI's
        // own mount-time popup).
        CoreMsg::UpdatePlanDiscovered(Some(plan)) => {
            state.update.local_plan = Some(plan);
            state.update.notes_offset = 0;
            state.update.phase = crate::screens::update::UpdatePopupPhase::Offer;
            true
        }
        CoreMsg::UpdatePlanDiscovered(None) => true,
        // Accept the LOCAL plan — the update page's Busy phase while the
        // shared updater runs the copy over the old install.
        CoreMsg::RunUpdateLocalInstall(plan) => {
            state.update.phase = crate::screens::update::UpdatePopupPhase::Busy;
            let tx = state.tx.clone();
            let old_version = plan.old_version.clone();
            let new_version = plan.new_version.clone();
            tokio::spawn(async move {
                let outcome = tokio::task::spawn_blocking(move || updater::perform_update(&plan))
                    .await
                    .unwrap_or_else(|error| Err(format!("the update task failed: {error}")));
                let note = match outcome {
                    Ok(report) => {
                        let t = sakura_starter_core::i18n::EN;
                        Ok(t.update_done_note(
                            &old_version,
                            &new_version,
                            &report.new_path.display().to_string(),
                            report.shortcut_refreshed,
                            report.path_command_refreshed,
                            report.source_trashed,
                        ))
                    }
                    Err(error) => Err(error),
                };
                let _ = tx.send(CoreMsg::UpdateLocalInstallDone(note));
            });
            true
        }
        CoreMsg::UpdateLocalInstallDone(result) => {
            let t = sakura_starter_core::i18n::texts(state.language());
            match result {
                Ok(note) => {
                    state.update.phase = crate::screens::update::UpdatePopupPhase::Done(note);
                    // The landed update speaks — completion sound plus the
                    // optional notify-send bridge, one coherent moment.
                    sound::announce_done(
                        SoundEvent::UpdateInstalled,
                        t.sound_notify_summary,
                        t.sound_notify_update,
                        &state.settings,
                    );
                }
                Err(error) => {
                    state.update.phase = crate::screens::update::UpdatePopupPhase::Failed(
                        format!("{} {}", t.update_failed, error),
                    );
                }
            }
            true
        }
        // Accept the waiting release — download the AppImage asset with
        // live byte progress (the update page's Downloading phase), then
        // install it over the running copy (the Installing phase) through
        // the same shared updater the GUI's update dialog drives. The
        // disposable temp download is removed either way, like the GUI's
        // own run.
        CoreMsg::RunUpdateInstall(release) => {
            if state.update.phase.busy() {
                return false;
            }
            state.update.phase = crate::screens::update::UpdatePopupPhase::Downloading {
                received: 0,
                total: release.asset_size,
            };
            // The PINNED plan rides along — computed once when the release
            // was parked (the GUI's `UpdateSubject::Remote` rule), never
            // re-walked here on the executor when the pin already holds it.
            let pinned_plan = state.update.remote_plan.clone();
            let tx = state.tx.clone();
            tokio::spawn(async move {
                let tx_progress = tx.clone();
                let release_ref = release.as_ref().clone();
                let downloaded =
                    sakura_starter_core::services::release_check::download_release_asset(
                        &release_ref,
                        |received, total| {
                            let _ = tx_progress.send(CoreMsg::UpdateProgress(received, total));
                        },
                    )
                    .await;
                match downloaded {
                    Ok(path) => {
                        let new_version = release.version.clone();
                        // The old side of the story comes from the PLAN (the
                        // installed copy being replaced — the GUI's own
                        // `plan.old_version`), never from the running
                        // build's CURRENT_VERSION.
                        let plan = pinned_plan
                            .unwrap_or_else(|| updater::remote_update_plan(&new_version));
                        let old_version = plan.old_version.clone();
                        let _ = tx.send(CoreMsg::UpdateInstalling);
                        let report = tokio::task::spawn_blocking(move || {
                            let outcome = updater::perform_update_from(&path, &plan);
                            // The temp download is disposable either way —
                            // its bytes already live at the destination (or
                            // the failure note tells the story).
                            let _ = std::fs::remove_file(&path);
                            outcome
                        })
                        .await
                        .unwrap_or_else(|error| Err(format!("{error}")));
                        let note = match report {
                            Ok(report) => Ok(sakura_starter_core::i18n::EN.update_done_note(
                                &old_version,
                                &new_version,
                                &report.new_path.display().to_string(),
                                report.shortcut_refreshed,
                                report.path_command_refreshed,
                                report.source_trashed,
                            )),
                            Err(error) => Err(error),
                        };
                        let _ = tx.send(CoreMsg::UpdateInstallDone(note));
                    }
                    Err(error) => {
                        let _ = tx.send(CoreMsg::UpdateInstallDone(Err(error)));
                    }
                }
            });
            true
        }
        CoreMsg::UpdateProgress(received, total) => {
            if matches!(
                state.update.phase,
                crate::screens::update::UpdatePopupPhase::Downloading { .. }
            ) {
                state.update.phase =
                    crate::screens::update::UpdatePopupPhase::Downloading { received, total };
            }
            true
        }
        CoreMsg::UpdateInstalling => {
            state.update.phase = crate::screens::update::UpdatePopupPhase::Installing;
            true
        }
        CoreMsg::UpdateInstallDone(result) => {
            let t = sakura_starter_core::i18n::texts(state.language());
            state.update.phase = match result {
                Ok(note) => {
                    // The remote flow's landed update speaks too — the
                    // same completion moment as the local walk.
                    sound::announce_done(
                        SoundEvent::UpdateInstalled,
                        t.sound_notify_summary,
                        t.sound_notify_update,
                        &state.settings,
                    );
                    crate::screens::update::UpdatePopupPhase::Done(note)
                }
                Err(error) => crate::screens::update::UpdatePopupPhase::Failed(format!(
                    "{} {}",
                    t.update_check_failed, error
                )),
            };
            true
        }
    }
}

/// Park a found remote release: store the release, resolve (off the loop)
/// the plan that says where it lands, and refresh the About face.
fn park_remote_release(state: &mut AppState, release: RemoteRelease) {
    // The plan for the parked release: computed on the blocking pool and
    // pinned through CoreMsg::RemotePlanDiscovered.
    let tx = state.tx.clone();
    let version = release.version.clone();
    tokio::task::spawn_blocking(move || {
        let plan = updater::remote_update_plan(&version);
        let _ = tx.send(CoreMsg::RemotePlanDiscovered(plan));
    });
    state.update.release = Some(release);
    state.update.remote_plan = None;
}

/// The key dispatch: the shared registry's chords first (the same action
/// ids and physical bindings the GUI dispatches); renderer-local keys fall
/// through to the active screen. `q`/`Q` is the terminal-only quick-quit
/// alias for the shared `QuitApplication` action and is never consumed
/// while an editable field owns focus. `Ctrl+C` is Copy — never SIGINT or
/// quit — while the TUI is active.
fn handle_key(state: &mut AppState, key: TuiKey) -> bool {
    // Which editable surface currently owns text focus? The ONE shared
    // predicate (AppState::text_input_active) — the reader loop's repeat
    // gate asks the same question, and the Install page's folder prompt
    // joined the set.
    let text_input = state.text_input_active();

    // v0.2.0: the sound island's click family — Enter is the TUI's
    // "press" key (the GUI's pointerdown shim fires the same event for
    // every button), so every Enter that reaches a handler speaks
    // through the system theme, exactly like the GUI's clicks.
    if !text_input && matches!(key, TuiKey::Enter) {
        sound::play(SoundEvent::Click, &state.settings);
    }

    // The shared registry owns the cross-frontend chords first.
    if let Some(action) = key.shared_action() {
        if !text_input || action_allowed_while_editing(action) {
            return dispatch_shared_action(state, action);
        }
        // Reserved for the focused control (e.g. Ctrl+C inside a text field
        // keeps normal copy-selection semantics): fall through to the editor.
    }

    // F1 resolves through the shared registry above
    // (`TuiKey::shared_action`), exactly like the GUI's listener, so the
    // frontend switch can never fork between frontends. The Shortcuts
    // reference stays reachable through the About action row.

    // The TUI quick-quit alias: same QuitApplication action as Ctrl+Q,
    // suppressed while text input or IME composition owns focus.
    if !text_input && matches!(key, TuiKey::Char('q') | TuiKey::Char('Q')) {
        state.quit = true;
        return true;
    }

    // The update-center PAGE is MODAL — while a phase is open, every plain
    // key routes to it (Enter = ✓, Esc = ✗, the arrows walk the patch
    // list); the shared registry chords (quit, find, theme…) stay live
    // exactly like the GUI's dialog.
    if state.update.phase.open() {
        return screens::update::handle_key(state, &key) != crate::screens::Outcome::Ignore;
    }

    let outcome = match state.screen {
        Screen::Home => screens::showcase::handle_key(state, &key),
        Screen::Settings => screens::settings::handle_key(state, &key),
        Screen::About | Screen::Shortcuts => screens::about::handle_key(state, &key),
        // Find is a text surface: its own handler owns every plain key; its
        // Back outcome pops one navigation level like every other screen.
        Screen::Find => screens::find::handle_key(state, &key),
        // The three product-lifecycle pages own their keys.
        Screen::Setup => screens::setup::handle_key(state, &key),
        Screen::Install => screens::install::handle_key(state, &key),
        Screen::Uninstall => screens::uninstall::handle_key(state, &key),
    };
    match outcome {
        Outcome::Ignore => false,
        Outcome::Redraw => true,
        // Esc/Back returns exactly one navigation level — never an
        // unconditional jump to the home screen (Blueprint §9.4).
        Outcome::Back => {
            state.pop_navigation();
            true
        }
        Outcome::Go(screen) => {
            state.navigate(screen);
            true
        }
        Outcome::Quit => {
            state.quit = true;
            true
        }
    }
}

/// Which shared actions may fire while an editable control owns focus: the
/// character-free global chords the Blueprint names (Ctrl+F, Ctrl+Q, Ctrl+0,
/// F1) plus the equally character-free theme/appearance arrows. Copy
/// (Ctrl+C) keeps the focused control's own selection semantics, and Paste
/// (Ctrl+V) is explicitly routed into the focused field.
fn action_allowed_while_editing(action: ShortcutAction) -> bool {
    matches!(
        action,
        ShortcutAction::OpenSearch
            | ShortcutAction::QuitApplication
            | ShortcutAction::OpenAbout
            | ShortcutAction::SwitchInterface
            | ShortcutAction::PreviousTheme
            | ShortcutAction::NextTheme
            | ShortcutAction::ToggleAppearance
            | ShortcutAction::Paste
    )
}

/// Dispatch one shared registry action in the TUI. The action ids and key
/// bindings are the same ones the GUI dispatches; only the native event
/// decoding differs (Blueprint §22.7).
fn dispatch_shared_action(state: &mut AppState, action: ShortcutAction) -> bool {
    match action {
        ShortcutAction::QuitApplication => {
            state.quit = true;
            true
        }
        ShortcutAction::OpenAbout => {
            state.about.selected = 0;
            state.navigate(Screen::About);
            true
        }
        // The F1 frontend switch — the exact same `SwitchFrontend` message
        // the About `Switch to GUI` action and the Settings
        // default-interface row send, so all three entry points share the
        // ONE restart-based switch (gate, flip default, spawn launcher,
        // quit; the app reopens in the new default on its home screen).
        ShortcutAction::SwitchInterface => {
            state.send(CoreMsg::SwitchFrontend);
            true
        }
        ShortcutAction::OpenSettings => {
            state.navigate(Screen::Settings);
            true
        }
        ShortcutAction::OpenSearch => {
            state.navigate(Screen::Find);
            state.find.selected = 0;
            true
        }
        ShortcutAction::NavigatePage { page } => {
            state.navigate_registry_page(page);
            true
        }
        ShortcutAction::PreviousTheme => {
            step_theme(state, -1);
            true
        }
        ShortcutAction::NextTheme => {
            step_theme(state, 1);
            true
        }
        ShortcutAction::ToggleAppearance => {
            toggle_appearance(state);
            true
        }
        // The TUI is ENGLISH-ONLY — the shared Ctrl+L chord stays registered
        // (the GUI dispatches it) but the terminal consumes it inertly: no
        // language flip, no fall-through to a text field.
        ShortcutAction::ToggleLanguage => true,
        // Copy the selected row/value through the Linux clipboard adapter;
        // a missing capability is reported precisely, never repurposed.
        ShortcutAction::CopyRowAddress => {
            copy_selection_to_clipboard(state);
            true
        }
        // Paste into the focused editable control; without one it is a
        // deliberate no-op that changes nothing.
        ShortcutAction::Paste => {
            paste_into_focused_field(state);
            true
        }
        // Renderer-local control navigation stays with the active screen.
        ShortcutAction::Escape
        | ShortcutAction::ListUp
        | ShortcutAction::ListDown
        | ShortcutAction::OpenSelected
        | ShortcutAction::OpenRowMenu => false,
    }
}

/// Copy the current screen's selected value (the Find result's detail) to
/// the system clipboard.
fn copy_selection_to_clipboard(state: &mut AppState) {
    let value = match state.screen {
        Screen::Find => {
            let needle = state.find.query.to_lowercase();
            state
                .search_entries()
                .into_iter()
                .filter(|entry| {
                    sakura_starter_core::search::kind_enabled(&state.find.kind_filter, entry.kind)
                        && sakura_starter_core::search::entry_matches(entry, &needle)
                })
                .nth(state.find.selected)
                .map(|entry| entry.detail.clone())
        }
        _ => None,
    };
    let Some(value) = value else {
        // No selection: the deliberate no-op (Blueprint §9.4) — the footer
        // stays with the shortcuts.
        return;
    };
    if value.is_empty() {
        return;
    }
    let tx = state.tx.clone();
    let language = state.language();
    tokio::spawn(async move {
        let t = sakura_starter_core::i18n::texts(language);
        let note = match sakura_starter_core::platform::copy_text_to_clipboard(&value).await {
            Ok(()) => t.copy.to_string(),
            Err(error) => t.tui_note_clipboard.replace("{}", &error.to_string()),
        };
        let _ = tx.send(CoreMsg::Note(note));
    });
}

/// The Install page's folder prompt is the paste target outside Settings.
const INSTALL_PROMPT_ROW: usize = usize::MAX;

/// Paste clipboard text into the focused editable field (a settings edit or
/// the Install page's folder prompt); the Find view keeps its own typed
/// query and bracketed paste.
fn paste_into_focused_field(state: &mut AppState) {
    let target = if let Some((row, prompt, current)) = state.settings_nav.edit.clone() {
        Some((row, prompt, current))
    } else {
        state
            .install
            .prompt
            .clone()
            .map(|prompt| (INSTALL_PROMPT_ROW, String::new(), prompt))
    };
    let Some((row, _prompt, _current)) = target else {
        // No editable target: the deliberate no-op (Blueprint §9.4).
        return;
    };
    let tx = state.tx.clone();
    tokio::spawn(async move {
        match sakura_starter_core::platform::read_text_from_clipboard().await {
            Ok(text) if !text.is_empty() => {
                let _ = tx.send(CoreMsg::PasteIntoField { row, text });
            }
            Ok(_) => {}
            Err(error) => {
                let _ = tx.send(CoreMsg::Note(format!("clipboard unavailable: {error}")));
            }
        }
    });
}

/// The stable page ids shared with the GUI destinations record (§21.10
/// context preservation).
fn page_id_for_screen(screen: Screen) -> &'static str {
    match screen {
        Screen::Home => "home",
        Screen::Settings => "settings",
        Screen::Shortcuts => "shortcuts",
        Screen::About => "about",
        Screen::Find => "find",
        // The product-lifecycle pages keep their own stable ids.
        Screen::Setup => "setup",
        Screen::Install => "install",
        Screen::Uninstall => "uninstall",
    }
}

fn screen_for_page_id(page_id: &str) -> Option<Screen> {
    Some(match page_id {
        "home" => Screen::Home,
        "settings" => Screen::Settings,
        "shortcuts" => Screen::Shortcuts,
        "about" => Screen::About,
        "find" => Screen::Find,
        "setup" => Screen::Setup,
        "install" => Screen::Install,
        "uninstall" => Screen::Uninstall,
        _ => return None,
    })
}

fn step_theme(state: &mut AppState, delta: i32) {
    let themes = sakura_starter_core::theme::catalog::themes();
    let current = themes
        .iter()
        .position(|theme| theme.slug == state.settings.theme)
        .unwrap_or(0);
    let next = (current as i32 + delta).rem_euclid(themes.len() as i32) as usize;
    state.settings.theme = themes[next].slug.to_string();
    state.refresh_theme();
    state.save_settings();
    // No theme-name echo on the footer — the colours change on screen the
    // moment the ring steps, and the Settings row shows the name. The
    // footer belongs to the shortcuts.
}

fn toggle_appearance(state: &mut AppState) {
    state.settings.appearance = if state.settings.appearance == "light" {
        "dark".into()
    } else {
        "light".into()
    };
    state.refresh_theme();
    state.save_settings();
}
