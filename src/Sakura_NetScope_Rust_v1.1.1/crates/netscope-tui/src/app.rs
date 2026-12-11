//! The TUI controller: application state, the bounded event loop, the
//! background scheduler and the screen router (Blueprint §22.2).
//!
//! Rendering is deterministic from state and never performs blocking work;
//! all Core operations run in spawned tasks that report back through one
//! bounded message channel. The terminal lifecycle is owned by the RAII
//! `TerminalGuard`.

use crate::glyphs::Glyphs;
use crate::screens::{self, Outcome, Screen};
use crate::term::{RepeatGate, TerminalGuard, TuiKey};
use crate::theme::{ColorCap, TuiTheme};
use futures_util::StreamExt;
use ratatui::{Terminal, backend::CrosstermBackend, layout::Rect};
use sakura_netscope_core::cli::Frontend;
use sakura_netscope_core::model::{
    ProbeResult, Provider, ScanSnapshot, Settings, TargetCatalog, TargetGroup, TrafficSnapshot,
};
use sakura_netscope_core::services::environment::EnvironmentSnapshot;
use sakura_netscope_core::services::handoff;
use sakura_netscope_core::services::procmeta::{self, ProcessCategory};
use sakura_netscope_core::services::release_check::{
    ReleaseCheckOutcome, RemoteRelease, check_latest_release,
};
use sakura_netscope_core::services::sound::{self, SoundEvent};
use sakura_netscope_core::services::speedtest::{SpeedProgress, SpeedTestResult};
use sakura_netscope_core::services::ssh::SshServerStatus;
use sakura_netscope_core::services::system_mirrors::{MirrorProbeUpdate, SystemMirrorScan};
use sakura_netscope_core::services::updater;
use sakura_netscope_core::services::usage::{
    UsageLedger, sample_process_usage, usage_increments, usage_ledger_file,
    usage_session_accumulate,
};
use sakura_netscope_core::services::{collect_environment, collect_traffic};
use sakura_netscope_core::shortcuts::ShortcutAction;
use std::io::{self, Stdout};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

/// Messages from background Core tasks to the event loop.
#[derive(Clone, Debug)]
#[allow(clippy::large_enum_variant)]
pub enum CoreMsg {
    RunConfigsScan,
    ConfigsScanDone(sakura_netscope_core::services::configs::ScanResult),
    /// v0.9.85: one live progress snapshot from the running local scan —
    /// the TUI face of the GUI progress island (current directory, walk
    /// counts, the live passphrase trial).
    ConfigsProgress(sakura_netscope_core::services::configs::ScanProgress),
    /// v0.9.85: copy EVERY link — the note lands only when the clipboard
    /// work actually finishes (the report: «موقع copy all زده شد و کپی
    /// کرد بهتره نوتفیکیشن بده»).
    RunConfigsCopyAll,
    ConfigsCopyDone(Result<usize, String>),
    /// v0.9.85: trash one converted file by row index — the GUI's
    /// per-row Delete button; the row flips to its Deleted chip.
    RunConfigsTrashFile(usize),
    ConfigsTrashDone {
        index: usize,
        outcome: Result<(), String>,
    },
    /// v0.9.85: the persisted NPV passphrase list, loaded off the event
    /// loop at boot — the scan's unlock source.
    ConfigsPasswordsLoaded(Vec<sakura_netscope_core::services::npvs_unlock::NpvPassphrase>),
    /// v0.9.85: the configs page's fetch — the same routine as
    /// [`CoreMsg::RefreshVpnSources`] but carrying the page's own cancel
    /// flag (the GUI's Cancel button covers the fetch too).
    RefreshVpnSourcesWithCancel,
    /// v0.9.89: the fetch's live progress — processed of total enabled
    /// sources, with the running failure count — the progress island's
    /// bar numbers (the GUI's own fetch rail).
    ConfigsFetchProgress {
        done: usize,
        total: usize,
        failed: usize,
    },
    /// v0.9.7: fetch a remote subscription source and merge its links — the
    /// terminal face of the GUI Configs page's Remote action.
    RunConfigsFetchRemote(String),
    ConfigsFetchDone(Result<sakura_netscope_core::services::configs::RemoteFetchResult, String>),
    CopyText(String),
    ScanStart,
    ScanDone(Vec<ProbeResult>),
    EnvDone(EnvironmentSnapshot),
    TrafficDone(TrafficSnapshot),
    SpeedProgress(SpeedProgress),
    SpeedDone(Result<SpeedTestResult, String>),
    MirrorUpdate(MirrorProbeUpdate),
    MirrorDone(SystemMirrorScan),
    SshRefreshed {
        overview: SshServerStatus,
        sessions: Vec<String>,
        keys: usize,
        authorized: usize,
    },
    SshNote(String),
    SshHistoryChanged,
    /// v0.9.88→v0.9.93: the uninstall run carries the SELECTED item ids and
    /// the BACKUP switch — the GUI page's own per-item checkboxes and the
    /// v0.9.80 "backup this version" option: the app's own files CUT to
    /// the Desktop instead of being deleted.
    RunUninstall(Vec<String>, bool),
    UninstallDone(Vec<String>, Vec<std::path::PathBuf>),
    /// v0.9.93: the dedicated Install page's run — the exact options the
    /// GUI install dialog collects, through the SAME shared backend
    /// (`perform_install`).
    RunInstall(sakura_netscope_core::platform::desktop_entry::InstallOptions),
    /// v0.9.93: the install run's outcome — the localized note lands on
    /// the Install page.
    InstallDone(sakura_netscope_core::platform::desktop_entry::InstallOutcome),
    /// v0.9.93: the SSH Advanced menu's plain audit — the effective
    /// `sshd -T` settings (the GUI SSH page's Run security audit).
    SshRunAudit,
    /// v0.9.93: the audit's answer — the rows land in the SSH state.
    SshAuditDone(sakura_netscope_core::services::ssh::SshAudit),
    /// v0.9.93: the SSH Advanced menu's privileged audit — `sudo sshd -T`
    /// in a terminal window (the GUI's Run privileged audit).
    SshRunPrivilegedAudit,
    RefreshTraffic,
    RunSpeedTest(String),
    CancelSpeedTest,
    /// v0.9.6: reload the endpoint health rows for the Speed Test screen —
    /// the terminal face of the GUI page's Refresh control.
    RefreshSpeedEndpoints,
    RunMirrorScan,
    SshConnect(String),
    SshConnectHistory(usize),
    SshConnectDestination(String, String, String),
    SshDeleteHistory(usize),
    SshToggleServer,
    SshToggleBoot,
    SshKeyManager,
    SshSecurityWizard,
    /// v0.9.10: refresh one remote subscription source (by id) from the
    /// Settings VPN section — or every enabled source when `None`. The
    /// spawned task fetches, folds the outcome into the persisted
    /// preferences and reports back through `VpnSourcesRefreshed`.
    RefreshVpnSources {
        only: Option<String>,
    },
    /// v0.9.10: the refreshed Configs preferences, a human note and the
    /// fetched links for the Settings VPN section (the terminal face of the
    /// GUI's source refresh controls; the links merge into the Configs
    /// browser exactly like the GUI's refresh).
    VpnSourcesRefreshed {
        preferences: sakura_netscope_core::services::configs::ConfigPreferences,
        note: String,
        links: Vec<String>,
    },
    /// v0.9.7: the restart-based frontend switch. F1, the About `Switch to
    /// GUI` action and the Settings default-interface row all send this one
    /// message; the handler flips the saved default, spawns the launcher
    /// detached and quits — the app closes once and reopens in the new
    /// default on its home screen (Blueprint 4.2.0 §21.10).
    SwitchFrontend,
    /// v0.7.0 (§9.4): clipboard text routed into the focused editable
    /// field by the shared Ctrl+V paste action.
    PasteIntoField {
        row: usize,
        text: String,
    },
    /// v0.9.6: endpoint health rows for the Speed Test screen's browser —
    /// produced after a run (the run's health file is re-read) and by the
    /// screen's Refresh control, exactly like the GUI page's refresh.
    SpeedEndpointsRefreshed(Vec<sakura_netscope_core::services::speedtest::EndpointHealthRow>),
    /// v0.9.17: toggle the Traffic Watch usage measurement session — the
    /// `m` key on the traffic screen, the TUI face of the GUI's Measure
    /// button. Starting spawns the per-second sampler; stopping commits
    /// the completed session into the persisted ledger.
    ToggleUsageMeasure,
    /// v0.9.17: one per-second raw usage delta (per-process bytes since
    /// the session's baseline).
    UsageSampled(std::collections::HashMap<String, u64>),
    /// v0.9.17: the usage ledger after a load or a commit — the last
    /// completed session and the lifetime totals.
    UsageLedgerUpdated(UsageLedger),
    /// v0.9.17: process categories resolved for the traffic table rows
    /// (new names only; the core caches per name).
    ProcMetaResolved(std::collections::HashMap<String, ProcessCategory>),
    /// v0.9.83: refresh the system sound-theme catalog OFF the event loop —
    /// the Sound customize sub-page's open action sends this; the scan walks
    /// every `sounds/` root on the spawn-blocking pool and the refreshed
    /// snapshot arrives as [`CoreMsg::SoundCatalogRefreshed`].
    RunSoundCatalogRefresh,
    /// v0.9.83: the catalog snapshot after a refresh (the entry count).
    SoundCatalogRefreshed(usize),
    /// v0.9.83: run the GitHub release check OFF the event loop — the
    /// About `u` key and the scheduled startup check both send this; the
    /// answer lands as [`CoreMsg::UpdateCheckDone`] (the terminal face of
    /// the GUI About page's update center). v0.9.86: the MANUAL check
    /// opens the update popup in its Checking phase (the GUI's Installed
    /// face opens the same dialog); the scheduled check stays silent and
    /// only a FOUND release claims the popup.
    RunUpdateCheck {
        /// True for the silent scheduled check (no "looking" phase; only a
        /// found release announces itself, exactly like the GUI).
        silent: bool,
    },
    /// v0.9.83: the check's answer — a found release parks itself on the
    /// update center and the popup shows its Available view.
    UpdateCheckDone {
        silent: bool,
        outcome: Result<ReleaseCheckOutcome, String>,
    },
    /// v0.9.83: accept the waiting release — download the AppImage asset
    /// (progress through [`CoreMsg::UpdateProgress`]) and install it over
    /// the running copy through the shared updater.
    RunUpdateInstall(Box<RemoteRelease>),
    /// v0.9.83: download progress (bytes received, total when known).
    UpdateProgress(u64, Option<u64>),
    /// v0.9.86: the downloaded asset is moving into place — the popup's
    /// Installing phase (the GUI flips the dialog inside the same task).
    UpdateInstalling,
    /// v0.9.83: the download+install finished — the note explains the
    /// outcome and the Update-installed sound speaks.
    UpdateInstallDone(Result<String, String>),
    /// v0.9.97: the remote plan for a parked release was computed off the
    /// event loop — the render path reads the PIN (the GUI's own
    /// `UpdateSubject::Remote(release, plan)`; the TUI used to re-walk
    /// the install destinations on EVERY repaint).
    RemotePlanDiscovered(updater::UpdatePlan),
    /// v0.9.86: the STARTUP local-offer discovery — is an OLDER copy
    /// installed than this running build? (the GUI's mount hook; a found
    /// plan opens the popup in its Offer phase with the bundled
    /// changelog's patch list).
    UpdatePlanDiscovered(Option<updater::UpdatePlan>),
    /// v0.9.86: accept the local plan — the popup's Busy phase while the
    /// shared updater runs the copy over the old install.
    RunUpdateLocalInstall(updater::UpdatePlan),
    /// v0.9.86: the local update run's outcome (the done note explains
    /// every integration the run refreshed, like the GUI's).
    UpdateLocalInstallDone(Result<String, String>),
}

/// v0.9.84: one catalog mutation asked for by the TUI screens — the exact
/// set the GUI's `CatalogEvent` carries (the terminal face of the same
/// pipeline: mutate, persist, rebuild the provider list, rescan).
#[derive(Clone, Debug)]
pub enum CatalogEvent {
    SelectPrefix {
        group: TargetGroup,
        prefix: String,
    },
    AddPrefix {
        group: TargetGroup,
        name: String,
    },
    RenamePrefix {
        group: TargetGroup,
        prefix: String,
        name: String,
    },
    RemovePrefix {
        group: TargetGroup,
        prefix: String,
    },
    AddItem {
        group: TargetGroup,
        prefix: String,
        name: String,
        host: String,
    },
    UpdateItem {
        group: TargetGroup,
        prefix: String,
        item: String,
        name: String,
        host: String,
    },
    RemoveItem {
        group: TargetGroup,
        prefix: String,
        item: String,
    },
}

/// Scheduler timing state (rescan requests come from the settings
/// screen).
#[derive(Clone, Debug)]
pub struct Schedule {
    /// v0.9.85: pub for the integration batteries — the parking gates
    /// are asserted against the cadence clocks directly.
    pub next_scan_at: Instant,
    pub next_env_at: Instant,
    pub next_traffic_at: Instant,
    pub scan_running: bool,
    pub rescan_needed: bool,
    /// v0.9.85: the tab-away parking clock — the last instant each page
    /// id was the ACTIVE page (the TUI port of the GUI's v0.9.61
    /// `page_seen` map). A page stays "alive" for
    /// [`PAGE_PARK_GRACE_SECS`] after it was last active; its automatic
    /// cadences park once the grace elapses and resume the moment the
    /// user returns.
    pub page_seen: std::collections::HashMap<&'static str, Instant>,
}

impl Schedule {
    /// v0.9.85: mark one page id as active at `now` (the tick's own
    /// bookkeeping — the GUI's `page_seen.insert(active, now)`).
    pub fn mark_page(&mut self, page: &'static str, now: Instant) {
        self.page_seen.insert(page, now);
    }

    /// v0.9.85: is one page still inside the parking grace at `now`?
    /// Uses the shared core helper so the TUI and the GUI can never
    /// disagree about the 30-second window.
    pub fn page_alive(&self, page: &str, now: Instant) -> bool {
        sakura_netscope_core::pages::page_alive_within(self.page_seen.get(page).copied(), now)
    }
}

/// The full TUI application state: Core snapshots + transient view state.
pub struct AppState {
    pub settings: Settings,
    /// v0.9.84: the providers.conf base list — the mirror rows' source and
    /// the catalog seed; the four panels' items come from the catalog.
    pub base_providers: Vec<Provider>,
    /// v0.9.84: the shared target-prefix catalog — the GUI's own
    /// `target_prefixes.json`, now the TUI dashboard's source too.
    pub target_catalog: TargetCatalog,
    pub providers: Vec<Provider>,
    pub snapshot: ScanSnapshot,
    pub environment: EnvironmentSnapshot,
    pub traffic: TrafficSnapshot,
    /// v0.9.17: Traffic Watch usage measurement state — the live session
    /// deltas, the last completed session and the lifetime totals (the
    /// same ledger the GUI persists).
    pub usage: UsageView,
    /// v0.9.17: process categories for the traffic table rows.
    pub proc_categories: std::collections::HashMap<String, ProcessCategory>,
    pub screen: Screen,
    /// v0.9.86: the shared UPDATE CENTER — the popup's phase plus the
    /// subjects that wait (a declined local plan, a deferred release);
    /// the About button's Update face lights while any subject waits.
    pub update: screens::update::UpdateCenter,
    /// v0.7.0 (Blueprint 4.1.0 §9.4): the navigation return stack. `Esc`
    /// pops exactly one level — never an unconditional jump to Dashboard.
    pub nav_stack: Vec<Screen>,
    pub privacy: bool,
    pub paused: bool,
    pub focus: usize,
    /// v0.9.84: one selection per preset panel (an index into the
    /// dashboard's `PANEL_ORDER`).
    pub sel: [usize; 4],
    pub scroll: [usize; 4],
    pub cols: usize,
    pub rows: usize,
    pub theme: TuiTheme,
    pub glyphs: Glyphs,
    pub color_cap: ColorCap,
    pub schedule: Schedule,
    pub diag: screens::diag::DiagState,
    pub settings_nav: screens::settings::SettingsState,
    pub glossary: screens::glossary::GlossaryState,
    pub find: screens::find::FindState,
    pub traffic_state: screens::traffic::TrafficState,
    pub speed_state: screens::speedtest::SpeedState,
    pub ssh_state: screens::ssh::SshState,
    pub mirror_state: screens::mirrors::MirrorState,
    pub about: screens::about::AboutState,
    pub configs: screens::configs::ConfigsState,
    /// v0.9.93: the in-app Setup page's own state (the GUI first-run
    /// setup's terminal twin).
    pub setup: screens::setup::SetupState,
    /// v0.9.93: the dedicated Install page's own state (the GUI install
    /// dialog's terminal twin).
    pub install: screens::install::InstallState,
    /// v0.9.93: the dedicated Uninstall page's own state (the GUI
    /// uninstall page's terminal twin).
    pub uninstall: screens::uninstall::UninstallState,
    status: Option<(String, Instant)>,
    tx: UnboundedSender<CoreMsg>,
    speed_cancel: Option<Arc<AtomicBool>>,
    /// v0.9.17: the run flag of the live usage-measurement sampler (None
    /// when no session is active).
    usage_run: Option<Arc<AtomicBool>>,
    /// Set when the loop should exit cleanly.
    pub quit: bool,
    /// Traffic collection runs only while the Traffic Watch screen is open.
    pub traffic_active: bool,
}

/// v0.9.17: Traffic Watch usage state — the live per-second session
/// deltas, the last completed session and the lifetime totals. The TUI
/// face of the GUI's usage signals; both persist through the shared
/// `UsageLedger`.
#[derive(Clone, Debug, Default)]
pub struct UsageView {
    pub session: std::collections::HashMap<String, u64>,
    pub last: std::collections::HashMap<String, u64>,
    pub lifetime: std::collections::HashMap<String, u64>,
}

impl AppState {
    /// A deterministic state for `TestBackend` renderer tests: the same
    /// construction path as `run_async`, with no Core tasks attached and a
    /// receiver for anything the render path emits.
    #[doc(hidden)]
    pub fn for_renderer_tests(
        settings: Settings,
        providers: Vec<Provider>,
        color_cap: ColorCap,
        ascii: bool,
    ) -> (Self, UnboundedReceiver<CoreMsg>) {
        // v0.9.12: the theme follows the stored per-appearance terminal
        // background choice (Light ships painted, Dark ships transparent).
        let theme = TuiTheme::resolve_from_settings(&settings, color_cap);
        let glyph_mode = if ascii {
            "ascii".to_string()
        } else {
            settings.tui_glyph_mode.clone()
        };
        let glyphs = Glyphs::resolve(&glyph_mode);
        let (tx, rx) = unbounded_channel();
        // v0.9.84: the renderer-test state rides the same catalog pipeline
        // the app boot uses — the passed providers seed the catalog, exactly
        // like a first run over providers.conf.
        let base_providers = providers.clone();
        let target_catalog = sakura_netscope_core::model::targets::default_catalog(&base_providers);
        let providers = target_catalog.providers(&base_providers);
        (
            Self {
                settings,
                base_providers,
                target_catalog,
                providers,
                snapshot: ScanSnapshot::default(),
                environment: EnvironmentSnapshot::default(),
                traffic: TrafficSnapshot::default(),
                usage: UsageView::default(),
                proc_categories: std::collections::HashMap::new(),
                screen: Screen::Dashboard,
                update: Default::default(),
                nav_stack: Vec::new(),
                privacy: false,
                paused: false,
                focus: 0,
                sel: [0, 0, 0, 0],
                scroll: [0, 0, 0, 0],
                cols: 80,
                rows: 24,
                theme,
                glyphs,
                color_cap,
                schedule: Schedule {
                    next_scan_at: Instant::now(),
                    next_env_at: Instant::now(),
                    next_traffic_at: Instant::now(),
                    scan_running: false,
                    rescan_needed: false,
                    page_seen: Default::default(),
                },
                diag: Default::default(),
                settings_nav: Default::default(),
                glossary: Default::default(),
                find: Default::default(),
                traffic_state: Default::default(),
                speed_state: Default::default(),
                ssh_state: Default::default(),
                mirror_state: Default::default(),
                about: Default::default(),
                configs: Default::default(),
                setup: Default::default(),
                install: Default::default(),
                uninstall: Default::default(),
                status: None,
                tx: tx.clone(),
                speed_cancel: None,
                usage_run: None,
                quit: false,
                traffic_active: false,
            },
            rx,
        )
    }

    /// v0.9.84: the deterministic interaction hook for renderer tests —
    /// the same dispatch the event loop runs (returns whether the frame
    /// needs a repaint). Never called by the real frontend.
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

    /// v0.7.0 (Blueprint 4.1.0 §9.4/§22.7): push the current screen onto the
    /// navigation return stack and switch. The same destination twice in a
    /// row replaces instead of stacking a duplicate.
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

    /// Pop exactly one navigation level; an empty stack lands on the
    /// Dashboard (the root destination), never a hidden jump.
    pub fn pop_navigation(&mut self) {
        self.screen = self.nav_stack.pop().unwrap_or(Screen::Dashboard);
        self.entered_screen();
    }

    /// v0.9.95: the clean entry into the app from the NOT-INSTALLED setup
    /// gate — the Live action empties the navigation stack and opens the
    /// home screen, so Esc from the Dashboard can never fall back onto the
    /// gate page it came from.
    pub fn enter_app(&mut self) {
        self.nav_stack.clear();
        self.screen = Screen::Dashboard;
        self.entered_screen();
    }

    /// v0.9.96: does an editable surface own text focus right now? The
    /// reader loop, the shared-chord gate and the quick-quit alias all ask
    /// this ONE question — a text surface owns its plain keys: double
    /// letters are typing, not auto-repeat (the RepeatGate's editing twin),
    /// `q` is a character, never quit, and the reserved chords fall through
    /// to the field. v0.9.96 adds the Install page's folder prompt to the
    /// set (typing a path with a `q` in it used to QUIT THE APP).
    pub fn text_input_active(&self) -> bool {
        self.settings_nav.edit.is_some()
            || self.screen == Screen::Find
            || self.ssh_state.prompt.is_some()
            || self.install.prompt.is_some()
    }

    /// Per-screen side effects after a transition (refresh triggers and
    /// collector gates).
    fn entered_screen(&mut self) {
        if self.screen == Screen::Ssh {
            screens::ssh::refresh_history(self);
            send_ssh_refresh(self);
        }
        // v0.9.6: entering the Speed Test screen loads the endpoint health
        // rows — the same on-enter refresh the GUI's navigation performs,
        // so the terminal browser opens populated, not empty.
        if self.screen == Screen::SpeedTest {
            self.send(CoreMsg::RefreshSpeedEndpoints);
        }
        // v0.9.10: entering About collects the diagnostics tool manifest
        // once (cached in the screen state; `r` rechecks) — the terminal
        // face of the GUI About page's Diagnostics island.
        if self.screen == Screen::About {
            screens::about::refresh_diagnostics(self);
        }
        // v0.9.10: entering Settings loads the shared Configs preferences
        // (the VPN category's scan folders and remote sources) through the
        // same persistence the GUI's Settings page reads.
        if self.screen == Screen::Settings {
            screens::settings::load_prefs(self);
        }
        // v0.9.11: the mirrors page ALWAYS names the distro — a disk-read
        // discovery scan (every mirror WAIT, no network) loads the OS
        // identity the moment the screen appears, before any test round.
        if self.screen == Screen::Mirrors && self.mirror_state.scan.is_none() {
            self.mirror_state.scan =
                Some(sakura_netscope_core::services::system_mirrors::discovery_only_scan());
        }
        // v0.9.93: the Setup page collects its requirement manifest fresh on
        // every visit — the same typed collect the GUI's RequirementsScreen
        // runs.
        if self.screen == Screen::Setup {
            screens::setup::refresh_requirements(self);
        }
        // v0.9.93: the Uninstall page re-discovers its cleanup items on
        // every visit — the same walk the GUI page runs.
        if self.screen == Screen::Uninstall {
            screens::uninstall::refresh_items(self);
        }
        self.traffic_active = self.screen == Screen::TrafficWatch;
    }

    /// Navigate to a canonical page id from the shared registry
    /// context (`dashboard`, `settings`, `about`, …).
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
    pub fn navigate_registry_page(&mut self, page: sakura_netscope_core::AppPage) {
        match page {
            sakura_netscope_core::AppPage::Dashboard => self.navigate(Screen::Dashboard),
            sakura_netscope_core::AppPage::Configs => self.navigate(Screen::Configs),
            sakura_netscope_core::AppPage::Mirrors => self.navigate(Screen::Mirrors),
            sakura_netscope_core::AppPage::SpeedTest => self.navigate(Screen::SpeedTest),
            sakura_netscope_core::AppPage::TrafficWatch => self.navigate(Screen::TrafficWatch),
            sakura_netscope_core::AppPage::SshControl => self.navigate(Screen::Ssh),
            sakura_netscope_core::AppPage::Diagnostics => self.navigate(Screen::Diagnostics),
            sakura_netscope_core::AppPage::Settings => self.navigate(Screen::Settings),
            sakura_netscope_core::AppPage::Glossary => self.navigate(Screen::Glossary),
            sakura_netscope_core::AppPage::Shortcuts => {
                self.about.selected = 1;
                self.navigate(Screen::Shortcuts);
            }
            sakura_netscope_core::AppPage::About => {
                self.about.selected = 0;
                self.navigate(Screen::About);
            }
            // v0.9.93: Uninstall is its own dedicated screen now — the
            // registry's destination opens the page itself, exactly like
            // the GUI's own Uninstall page.
            sakura_netscope_core::AppPage::Uninstall => self.navigate(Screen::Uninstall),
        }
    }

    /// v0.9.83: the TUI speaks ENGLISH ONLY — the stored `language`
    /// preference belongs to the GUI's bilingual interface and is honoured
    /// there; the terminal ignores it (the Persian shaping pipeline was
    /// retired with this version).
    pub fn language(&self) -> sakura_netscope_core::i18n::Language {
        sakura_netscope_core::i18n::Language::En
    }

    pub fn send(&self, message: CoreMsg) {
        let _ = self.tx.send(message);
    }

    pub fn status_message(&mut self, message: impl Into<String>) {
        self.status = Some((message.into(), Instant::now() + Duration::from_secs(3)));
    }

    /// Save through the shared settings service (the same path the GUI uses).
    pub fn save_settings(&self) {
        let paths = sakura_netscope_core::persistence::AppPaths::discover();
        let mut settings = self.settings.clone();
        settings.validate();
        if let Err(error) = paths.save_settings(&settings) {
            let _ = self.tx.send(CoreMsg::SshNote(
                sakura_netscope_core::i18n::texts(self.language())
                    .tui_note_save_failed
                    .replace("{}", &error.to_string()),
            ));
        }
    }

    /// v0.9.84: the ONE catalog mutation path — the TUI twin of the GUI
    /// shell's `on_catalog`: apply the mutation to the in-memory catalog,
    /// persist it through the shared writer (`target_prefixes.json`, the
    /// same file the GUI reads), rebuild the provider list, clamp the
    /// per-panel selections into range and ask the scheduler for a fresh
    /// scan so a prefix switch repaints the panels immediately.
    pub fn apply_catalog_event(&mut self, event: CatalogEvent) {
        match event {
            CatalogEvent::SelectPrefix { group, prefix } => {
                self.target_catalog.set_selected(group, &prefix);
            }
            CatalogEvent::AddPrefix { group, name } => {
                if let Some(id) = self.target_catalog.add_prefix(group, &name) {
                    self.target_catalog.set_selected(group, &id);
                }
            }
            CatalogEvent::RenamePrefix {
                group,
                prefix,
                name,
            } => {
                let _ = self.target_catalog.rename_prefix(group, &prefix, &name);
            }
            CatalogEvent::RemovePrefix { group, prefix } => {
                let _ = self.target_catalog.remove_prefix(group, &prefix);
            }
            CatalogEvent::AddItem {
                group,
                prefix,
                name,
                host,
            } => {
                let _ = self.target_catalog.add_item(group, &prefix, &name, &host);
            }
            CatalogEvent::UpdateItem {
                group,
                prefix,
                item,
                name,
                host,
            } => {
                let _ = self
                    .target_catalog
                    .update_item(group, &prefix, &item, &name, &host);
            }
            CatalogEvent::RemoveItem {
                group,
                prefix,
                item,
            } => {
                let _ = self.target_catalog.remove_item(group, &prefix, &item);
            }
        }
        let paths = sakura_netscope_core::persistence::AppPaths::discover();
        if let Err(error) = paths.save_target_catalog(&self.target_catalog) {
            let _ = self.send(CoreMsg::SshNote(
                sakura_netscope_core::i18n::texts(self.language())
                    .tui_note_save_failed
                    .replace("{}", &error.to_string()),
            ));
        }
        self.rebuild_providers();
        self.schedule.rescan_needed = true;
    }

    /// v0.9.84: rebuild the provider list from the catalog + base list and
    /// clamp every panel's selection/scroll into the new lists' range (a
    /// prefix switch can shrink a panel's rows to zero).
    fn rebuild_providers(&mut self) {
        self.providers = self.target_catalog.providers(&self.base_providers);
        let counts: [usize; 4] = crate::dashboard::PANEL_ORDER.map(|group| {
            self.providers
                .iter()
                .filter(|provider| {
                    provider.region == group.region() && provider.group == group.provider_group()
                })
                .count()
        });
        for index in 0..4 {
            self.sel[index] = self.sel[index].min(counts[index].saturating_sub(1));
            self.scroll[index] = self.scroll[index].min(counts[index]);
        }
    }

    /// Re-resolve the theme from the stored slug, appearance and per-
    /// appearance terminal background choice (v0.9.12).
    pub fn refresh_theme(&mut self) {
        self.theme = TuiTheme::resolve_from_settings(&self.settings, self.color_cap);
    }

    /// The shared search index for the Find view.
    pub fn search_entries(&self) -> Vec<sakura_netscope_core::search::SearchEntry> {
        let t = sakura_netscope_core::i18n::texts(self.language());
        sakura_netscope_core::search::build_search_entries(
            &self.providers,
            &self.traffic,
            &self.settings,
            t,
        )
    }

    /// The dashboard's provider-window scroll offsets are recomputed inside
    /// `build_panel`; `scroll` only carries the last computed offset.
    /// v0.9.8: the transient status line is ERROR-ONLY (a blocked or failed
    /// interface switch explaining itself). The informational echoes it
    /// used to carry — the theme name, the language code, the refresh
    /// interval, privacy notices — are gone: the footer's rows belong to
    /// the shortcuts, and those changes are visible on screen the moment
    /// they happen. v0.9.10: when an error does land, it replaces the
    /// screen's CONTEXTUAL footer row — the line directly above the global
    /// CTRL map — for three seconds, so the map itself stays visible under
    /// every error; the contextual row returns on its own.
    pub fn render_screen(&self) -> Vec<crate::line::Ln> {
        // v0.9.87: the update-center PAGE — an open phase OWNS the whole
        // screen (its own dedicated, centered page, exactly like every
        // other screen) instead of overlaying the live dashboard; the
        // error toast never paints over the update's own explanations.
        if self.update.phase.open() {
            return screens::update::render_page(self, self.cols, self.rows);
        }
        let mut frame = match self.screen {
            Screen::Dashboard => {
                let dashboard = crate::dashboard::Dashboard {
                    settings: &self.settings,
                    providers: &self.providers,
                    catalog: &self.target_catalog,
                    snapshot: &self.snapshot,
                    environment: &self.environment,
                    theme: &self.theme,
                    glyphs: &self.glyphs,
                    texts: sakura_netscope_core::i18n::texts(self.language()),
                    privacy: self.privacy,
                    paused: self.paused,
                    focus: self.focus,
                    sel: self.sel,
                    scroll: self.scroll,
                    cols: self.cols,
                    rows: self.rows,
                    interval: self.settings.interval_secs,
                };
                dashboard.compose()
            }
            Screen::Details => screens::details::render(self, self.cols, self.rows),
            Screen::Configs => screens::configs::render(self, self.cols, self.rows),
            Screen::Diagnostics => screens::diag::render(self, self.cols, self.rows),
            Screen::Settings => screens::settings::render(self, self.cols, self.rows),
            Screen::Glossary => screens::glossary::render(self, self.cols, self.rows),
            Screen::About | Screen::Shortcuts => screens::about::render(self, self.cols, self.rows),
            Screen::Find => screens::find::render(self, self.cols, self.rows),
            Screen::TrafficWatch => screens::traffic::render(self, self.cols, self.rows),
            Screen::SpeedTest => screens::speedtest::render(self, self.cols, self.rows),
            Screen::Ssh => screens::ssh::render(self, self.cols, self.rows),
            Screen::Mirrors => screens::mirrors::render(self, self.cols, self.rows),
            // v0.9.93: the three product-lifecycle pages — the GUI's setup,
            // install and uninstall faces as their own screens.
            Screen::Setup => screens::setup::render(self, self.cols, self.rows),
            Screen::Install => screens::install::render(self, self.cols, self.rows),
            Screen::Uninstall => screens::uninstall::render(self, self.cols, self.rows),
        };
        if let Some((message, _)) = &self.status {
            let status_line = crate::line::Ln::styled(
                message.clone(),
                ratatui::style::Style::new().fg(self.theme.red),
            );
            // v0.9.87: the error replaces the CONTEXTUAL row — the
            // frame's LAST line (the map sits at the TOP now) — so the
            // CTRL map itself stays visible under every error; the
            // contextual row returns on its own.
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
    /// `--privacy` starts in privacy mode.
    pub privacy: bool,
    /// v0.7.0 (Blueprint 4.1.0 §21.9): open the first-run Requirements
    /// bootstrap screen instead of the dashboard.
    pub requirements: bool,
    /// v0.9.68: the sonames the GUI binary could not resolve (the
    /// launcher's `--lib-errors` handoff) — opens the Library errors
    /// recovery screen instead of the dashboard.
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
        // v0.9.68: the LIBRARY ERRORS recovery screen — the launcher's
        // library fallback landing page. "Open setup in TUI" chains into
        // the same Requirements bootstrap above (the report's "نصب در
        // حالت tui": complete the setup, then run either interface);
        // "Use TUI from now on" already persisted the default interface
        // and simply continues into the terminal interface below.
        if let Some(missing) = options.lib_errors.clone() {
            match crate::liberrors::run_library_errors(
                &missing,
                options.color_override,
                options.ascii,
            )? {
                crate::liberrors::LibErrorsOutcome::RunTui => {}
                crate::liberrors::LibErrorsOutcome::Setup => {
                    match crate::bootstrap::run_requirements(options.color_override, options.ascii)?
                    {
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
    let paths = sakura_netscope_core::persistence::AppPaths::discover();
    let mut settings = paths
        .load_settings()
        .unwrap_or_else(|_| Settings::default_for_system());
    settings.validate();
    // v0.9.84: the TUI joins the GUI's target catalog — the providers.conf
    // base list seeds it (and keeps the mirror rows alive); the four
    // dashboard panels' items come from the SAVED prefixes, the same
    // `target_prefixes.json` the GUI reads and writes. The old bare
    // `providers` list is gone with the region panels.
    let base_providers = paths.load_providers()?;
    let target_catalog = paths.load_target_catalog(&base_providers);
    let providers = target_catalog.providers(&base_providers);

    let color_cap = ColorCap::detect(options.color_override);
    // v0.9.12: the theme follows the stored per-appearance terminal
    // background choice (Light ships painted, Dark ships transparent).
    let theme = TuiTheme::resolve_from_settings(&settings, color_cap);
    let glyph_mode = if options.ascii {
        "ascii".to_string()
    } else {
        settings.tui_glyph_mode.clone()
    };
    let glyphs = Glyphs::resolve(&glyph_mode);
    let privacy = options.privacy || settings.privacy_mode;

    let (tx, mut rx) = unbounded_channel::<CoreMsg>();

    let mut state = AppState {
        schedule: Schedule {
            next_scan_at: Instant::now(),
            next_env_at: Instant::now(),
            next_traffic_at: Instant::now(),
            scan_running: false,
            rescan_needed: false,
            page_seen: Default::default(),
        },
        settings,
        base_providers,
        target_catalog,
        providers,
        snapshot: ScanSnapshot::default(),
        environment: EnvironmentSnapshot::default(),
        traffic: TrafficSnapshot::default(),
        usage: UsageView::default(),
        proc_categories: std::collections::HashMap::new(),
        screen: Screen::Dashboard,
        update: Default::default(),
        nav_stack: Vec::new(),
        privacy,
        paused: false,
        focus: 0,
        sel: [0, 0, 0, 0],
        scroll: [0, 0, 0, 0],
        cols: 80,
        rows: 24,
        theme,
        glyphs,
        color_cap,
        diag: Default::default(),
        settings_nav: Default::default(),
        glossary: Default::default(),
        find: Default::default(),
        traffic_state: Default::default(),
        speed_state: Default::default(),
        ssh_state: Default::default(),
        mirror_state: Default::default(),
        about: Default::default(),
        configs: Default::default(),
        setup: Default::default(),
        install: Default::default(),
        uninstall: Default::default(),
        status: None,
        tx: tx.clone(),
        speed_cancel: None,
        usage_run: None,
        quit: false,
        traffic_active: false,
    };

    // Initial refreshes: SSH history is synchronous disk state; the rest run
    // as background tasks so the first frame never blocks. v0.9.11: the
    // mirrors discovery scan (a disk read, no network) preloads the OS
    // identity so the System Mirrors page names the distro immediately.
    screens::ssh::refresh_history(&mut state);
    send_ssh_refresh(&state);
    send_environment(&state);
    send_scan(&state);
    state.mirror_state.scan =
        Some(sakura_netscope_core::services::system_mirrors::discovery_only_scan());
    // v0.9.91: the saved traffic prefixes (the GUI's own preset island
    // list, `traffic_prefixes.json`) — a tiny disk read, loaded once at
    // boot so the traffic page's preset island knows its chips.
    state.traffic_state.prefixes = {
        let paths = sakura_netscope_core::persistence::AppPaths::discover();
        paths.load_traffic_prefixes().unwrap_or_default()
    };
    // v0.9.17: the persisted Traffic Watch usage ledger (lifetime totals +
    // the last completed session) arrives through the same channel so the
    // details island knows history from the first open.
    {
        let tx = state.tx.clone();
        tokio::task::spawn_blocking(move || {
            let ledger = UsageLedger::load(&usage_ledger_file());
            let _ = tx.send(CoreMsg::UsageLedgerUpdated(ledger));
        });
    }
    // v0.9.85: the persisted NPV passphrase list — the configs scan's
    // unlock source, loaded off the loop like the ledger above.
    {
        let tx = state.tx.clone();
        tokio::task::spawn_blocking(move || {
            let paths = sakura_netscope_core::persistence::AppPaths::discover();
            let passwords = paths.load_npv_passphrases().unwrap_or_default();
            let _ = tx.send(CoreMsg::ConfigsPasswordsLoaded(passwords));
        });
    }

    // v0.9.83: the SCHEDULED update check — the terminal face of the GUI
    // About page's "Keep updated" choice. When the user picked an interval
    // and enough days passed since the last stored check, ask GitHub
    // quietly; only a FOUND release announces itself (sound + the update
    // popup's Available view + the transient status line) — every other
    // answer stays silent. An answered check writes its stamp.
    if state.settings.update_check_interval_days > 0 {
        let now = chrono::Utc::now().timestamp();
        let last_checked = state.settings.update_last_checked_unix;
        let due = now.saturating_sub(last_checked.max(0))
            >= (state.settings.update_check_interval_days as i64) * 86_400;
        if due {
            state.send(CoreMsg::RunUpdateCheck { silent: true });
        }
    }
    // v0.9.86: the STARTUP LOCAL OFFER — is an OLDER copy installed than
    // this running build? The GUI asks the same question at mount; a
    // found plan opens the update popup in its Offer phase with the
    // bundled changelog's patch list (every version between the old
    // install and this build).
    {
        let tx = state.tx.clone();
        tokio::task::spawn_blocking(move || {
            let plan = updater::find_update_plan();
            let _ = tx.send(CoreMsg::UpdatePlanDiscovered(plan));
        });
    }

    // v0.9.7: interface switches are restarts — there is no pending handoff
    // record to consume. A fresh start always opens the home screen; theme,
    // appearance and language arrive through the shared settings file.
    // v0.9.95: EXCEPT through the NOT-INSTALLED setup gate — the program
    // has no install on this machine (no desktop entry, no PATH command,
    // no home-folder AppImage — the updater's own discovery) and the user
    // never answered the gate's Live action (the report: «ستاپ باید وقتی
    // اجرا بشه که برنامه نصب نیست روی سیستم کاربر نه اینکه یه گذینه
    // باشه»), so the terminal opens on the Setup page offering the install
    // flow or live use instead of the Dashboard.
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
                                // v0.9.96: a text surface owns its plain
                                // keys — double letters are typing, never
                                // auto-repeat, so the gate's editing twin
                                // answers while an editable field has focus
                                // (the action gate keeps its own rhythm
                                // everywhere else).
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
                // v0.9.89: the progress island's animation — the spinner
                // advances one frame every tick while the configs page
                // runs a scan or a fetch (the GUI's spinning blossom).
                if state.configs.busy || state.configs.fetching {
                    state.configs.spinner = state.configs.spinner.wrapping_add(1);
                    dirty = true;
                }
                // v0.9.85: the tab-away parking clock — mark the ACTIVE
                // page as just-seen every tick (the TUI port of the GUI's
                // v0.9.61 `page_seen` map; every OTHER page's grace keeps
                // running down from its own last-seen instant).
                state
                    .schedule
                    .mark_page(state.page_id(), Instant::now());
                if state.schedule_due() {
                    spawn_due_jobs(&state);
                }
                // v0.9.85: the Traffic Watch cadence runs while its page
                // is ALIVE (on screen, or left within the 30-second grace)
                // — and the global pause from the dashboard parks it with
                // everything else.
                if state.schedule.page_alive("traffic", Instant::now())
                    && !state.traffic_state.paused
                    && !state.paused
                {
                    if Instant::now() >= state.schedule.next_traffic_at {
                        state.schedule.next_traffic_at = Instant::now() + Duration::from_secs(1);
                        send_traffic(&state);
                    }
                }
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
            // v0.9.7: Light appearance additionally repaints every cell that
            // still carries the terminal's DEFAULT foreground with the
            // resolved text colour — a dark-session terminal default fg is
            // invisible against the painted light canvas.
            if let Some(canvas_bg) = theme.canvas_bg {
                crate::line::paint_canvas_background(frame.buffer_mut(), area, canvas_bg);
                crate::line::paint_default_foreground(frame.buffer_mut(), area, theme.text);
            }
        })
        .map(|_| ())
}

impl AppState {
    /// v0.9.85: pub for the integration batteries — the global pause
    /// must park every cadence (asserted directly).
    pub fn schedule_due(&self) -> bool {
        let now = Instant::now();
        // v0.9.85: the global pause (the dashboard's Space / the shared
        // TogglePause chord) parks EVERY automatic cadence — scans, the
        // environment lookups and the pending rescan alike — until it is
        // lifted. The page-parking viewers gate `spawn_due_jobs` below.
        (!self.paused && !self.schedule.scan_running && now >= self.schedule.next_scan_at)
            || (!self.paused
                && self.schedule.rescan_needed
                && !self.schedule.scan_running)
            || (!self.paused && now >= self.schedule.next_env_at)
    }
}

/// v0.9.85: pub for the integration batteries — the parking window is
/// asserted through what the due jobs actually send.
pub fn spawn_due_jobs(state: &AppState) {
    let now = Instant::now();
    // v0.9.85: the tab-away parking — an automatic cadence only runs
    // while one of its viewer pages is ALIVE (active now, or left within
    // the shared 30-second grace): the scans feed the Dashboard islands
    // AND the Mirrors page rows, the environment lookups feed the
    // Dashboard island and the Traffic Watch tunnel detection. The
    // global pause parks everything regardless.
    let scans_have_a_viewer =
        state.schedule.page_alive("dashboard", now) || state.schedule.page_alive("mirrors", now);
    let environment_has_a_viewer =
        state.schedule.page_alive("dashboard", now) || state.schedule.page_alive("traffic", now);
    let scan_due = scans_have_a_viewer
        && !state.paused
        && !state.schedule.scan_running
        && ((now >= state.schedule.next_scan_at) || state.schedule.rescan_needed);
    if scan_due {
        send_scan(state);
    }
    if environment_has_a_viewer && !state.paused && now >= state.schedule.next_env_at {
        send_environment(state);
    }
}

/// v0.9.85: lifting the global pause releases every parked cadence at
/// once — the scan scheduler, the environment cadence and the Traffic
/// Watch refresh each fire on their very next tick (the v0.9.83 pause
/// only released the scan clock, so the IP rows and the traffic rows
/// stayed frozen after an unpause).
fn resume_all_cadences(schedule: &mut Schedule) {
    schedule.next_scan_at = Instant::now();
    schedule.next_env_at = Instant::now();
    schedule.next_traffic_at = Instant::now();
}

fn send_scan(state: &AppState) {
    // The scheduler flag lives in the loop; the receiver folds results.
    let _ = state.tx.send(CoreMsg::ScanStart);
}

fn send_environment(state: &AppState) {
    let settings = state.settings.clone();
    let tx = state.tx.clone();
    tokio::spawn(async move {
        let environment = collect_environment(&settings).await;
        let _ = tx.send(CoreMsg::EnvDone(environment));
    });
}

fn send_traffic(state: &AppState) {
    let settings = state.settings.clone();
    let tunnel_active = !state.environment.vpn_interface.is_empty();
    // v0.9.17: only names the state has never categorized hit the disk
    // (the core caches per name anyway — this skips even the call).
    let known: std::collections::HashSet<String> = state.proc_categories.keys().cloned().collect();
    let tx = state.tx.clone();
    tokio::spawn(async move {
        let traffic = collect_traffic(&settings, tunnel_active).await;
        let mut seen = std::collections::HashSet::new();
        let wanted: Vec<(String, String)> = traffic
            .connections
            .iter()
            .filter(|connection| seen.insert(connection.process.clone()))
            .map(|connection| (connection.process.clone(), connection.pid.clone()))
            .filter(|(name, _)| !known.contains(name))
            .collect();
        if !wanted.is_empty() {
            let resolved = tokio::task::spawn_blocking(move || {
                let mut categories = std::collections::HashMap::new();
                for (name, pid) in wanted {
                    if !categories.contains_key(&name) {
                        let category = procmeta::process_meta(&name, &pid).category;
                        categories.insert(name, category);
                    }
                }
                categories
            })
            .await
            .unwrap_or_default();
            let _ = tx.send(CoreMsg::ProcMetaResolved(resolved));
        }
        let _ = tx.send(CoreMsg::TrafficDone(traffic));
    });
}

/// v0.9.17: toggle the Traffic Watch usage measurement session. Starting
/// samples the baseline and spawns the per-second sampler; stopping flags
/// the sampler down and commits the completed session into the persisted
/// ledger (last session + lifetime totals) — the same semantics as the
/// GUI's Measure button.
fn toggle_usage_measure(state: &mut AppState) {
    if let Some(run) = state.usage_run.take() {
        // Stopping: the sampler exits on its next tick.
        run.store(false, Ordering::SeqCst);
        state.traffic_state.measuring = false;
        let session = std::mem::take(&mut state.usage.session);
        if session.is_empty() {
            return;
        }
        for (process, bytes) in &session {
            *state.usage.lifetime.entry(process.clone()).or_insert(0) += bytes;
        }
        state.usage.last = session.clone();
        let ledger = UsageLedger {
            lifetime: state.usage.lifetime.clone(),
            last_session: session,
        };
        let path = usage_ledger_file();
        tokio::task::spawn_blocking(move || {
            let _ = ledger.save(&path);
        });
        return;
    }
    // Starting: one long-lived task samples every second and reports
    // the per-process INCREMENTS against its own previous sample (v0.9.56:
    // the retired baseline-delta starved socket-replacing processes at
    // zero forever; the incremental walk recovers the moment the fresh
    // socket grows); the message handler accumulates them into the
    // session map.
    let run = Arc::new(AtomicBool::new(true));
    state.usage_run = Some(run.clone());
    state.traffic_state.measuring = true;
    let tx = state.tx.clone();
    tokio::spawn(async move {
        let mut previous = sample_process_usage().await;
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            if !run.load(Ordering::SeqCst) {
                break;
            }
            let current = sample_process_usage().await;
            let increments = usage_increments(&current, &previous);
            previous = current;
            let _ = tx.send(CoreMsg::UsageSampled(increments));
        }
    });
}

fn send_ssh_refresh(state: &AppState) {
    let settings = state.settings.clone();
    let tx = state.tx.clone();
    tokio::spawn(async move {
        let overview = sakura_netscope_core::services::ssh::collect_ssh_overview().await;
        let sessions =
            sakura_netscope_core::services::ssh::collect_ssh_sessions(&overview, &settings)
                .await
                .iter()
                .map(|session| {
                    format!(
                        "{}  {} [{}]  {}:{}  {}",
                        session.direction,
                        session.process,
                        session.pid,
                        session.peer_ip,
                        session.peer_port,
                        session.route
                    )
                })
                .collect::<Vec<_>>();
        let keys = sakura_netscope_core::services::ssh::public_keys_with_fingerprints()
            .await
            .len();
        let authorized = sakura_netscope_core::services::ssh::list_authorized_keys().len();
        let _ = tx.send(CoreMsg::SshRefreshed {
            overview,
            sessions,
            keys,
            authorized,
        });
    });
}

/// Fold one scan's results into the rolling snapshot (the same semantics as
/// the GUI scheduler: latest result, status history, successful RTTs).
fn apply_scan_results(snapshot: &mut ScanSnapshot, results: Vec<ProbeResult>, window: usize) {
    for result in results {
        let id = result.provider_id.clone();
        snapshot.results.insert(id.clone(), result.clone());
        let history = snapshot.history.entry(id.clone()).or_default();
        history.push_back(result.status);
        while history.len() > window {
            history.pop_front();
        }
        if let Some(latency) = result.latency_ms {
            let rtts = snapshot.rtt_history.entry(id).or_default();
            rtts.push_back(latency);
            while rtts.len() > window {
                rtts.pop_front();
            }
        }
    }
    snapshot.completed_at = Some(chrono::Local::now());
    snapshot.is_running = false;
}

/// v0.9.85: the cancel watcher — resolves once the flag flips (the GUI's
/// own 250 ms beat; the fetch future is dropped the moment cancel wins
/// the select).
async fn wait_for_cancel(flag: std::sync::Arc<std::sync::atomic::AtomicBool>) {
    loop {
        if flag.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

/// v0.9.97: park a found remote release and pin its update plan OFF the
/// event loop — the GUI computes the destination plan once when it pins
/// its `UpdateSubject::Remote(release, plan)`; the TUI's render path used
/// to re-walk the install destinations (`remote_update_plan`) on EVERY
/// repaint. The blocking walk lands through `RemotePlanDiscovered`, which
/// only pins it while this same release still waits.
fn park_remote_release(state: &mut AppState, release: RemoteRelease) {
    let version = release.version.clone();
    state.update.remote_plan = None;
    state.update.release = Some(release);
    state.update.notes_offset = 0;
    let tx = state.tx.clone();
    tokio::spawn(async move {
        let plan = tokio::task::spawn_blocking(move || updater::remote_update_plan(&version))
            .await
            .ok();
        if let Some(plan) = plan {
            let _ = tx.send(CoreMsg::RemotePlanDiscovered(plan));
        }
    });
}

fn handle_message(state: &mut AppState, message: CoreMsg) -> bool {
    match message {
        CoreMsg::ScanStart => {
            if state.schedule.scan_running || state.paused {
                return false;
            }
            state.schedule.scan_running = true;
            state.schedule.rescan_needed = false;
            let settings = state.settings.clone();
            let providers = state.providers.clone();
            let tx = state.tx.clone();
            tokio::spawn(async move {
                let results =
                    sakura_netscope_core::services::scanner::scan_providers(&providers, &settings)
                        .await;
                let _ = tx.send(CoreMsg::ScanDone(results));
            });
            false
        }
        CoreMsg::ScanDone(results) => {
            apply_scan_results(&mut state.snapshot, results, state.settings.history_window);
            state.schedule.scan_running = false;
            state.schedule.next_scan_at =
                Instant::now() + Duration::from_secs(state.settings.interval_secs.max(1));
            true
        }
        CoreMsg::ConfigsScanDone(result) => {
            state.configs.busy = false;
            state.configs.fetching = false;
            // v0.9.90: the finished run parks the island's title at
            // `Progress ✿ Finished` until the next one arms it.
            state.configs.done = true;
            // v0.9.85: the outcome note — the GUI's own status words
            // (cancelled / none found / partial / success), with the
            // cancel flag clearing now the run is over.
            let cancelled = state
                .configs
                .cancel_flag
                .as_ref()
                .is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Relaxed));
            state.configs.cancel_flag = None;
            let t = sakura_netscope_core::i18n::texts(state.language());
            state.configs.progress =
                sakura_netscope_core::services::configs::ScanProgress::default();
            state.configs.local = result
                .configs
                .iter()
                .filter(|item| {
                    item.origin == sakura_netscope_core::services::configs::ConfigOrigin::Local
                })
                .count();
            state.configs.remote = result
                .configs
                .iter()
                .filter(|item| {
                    item.origin == sakura_netscope_core::services::configs::ConfigOrigin::Remote
                })
                .count();
            let mut links: Vec<String> = result.configs.into_iter().map(|item| item.link).collect();
            links.dedup();
            state.configs.links = links;
            state.configs.files = result
                .files
                .into_iter()
                .map(|file| crate::screens::configs::ConfigFileRow {
                    status: format!("{:?}", file.status).to_lowercase(),
                    path: file.path.display().to_string(),
                    message: file.message,
                    trashed: file.trashed,
                    // v0.9.86: the GUI rows' own NPV extras — the
                    // passphrase label that unlocked the container and
                    // the load-time author information.
                    unlocked_with: file.unlocked_with,
                    author: file.author_info,
                })
                .collect();
            state.configs.file_sel = state
                .configs
                .file_sel
                .min(state.configs.files.len().saturating_sub(1));
            state.configs.files_discovered = result.stats.files_discovered;
            state.configs.files_converted = result.stats.files_converted;
            state.configs.files_failed = result.stats.files_failed;
            state.configs.files_locked = result.stats.locked_files;
            state.configs.files_unsupported = result.stats.unsupported_files;
            state.configs.directories = result.stats.directories_visited;
            state.configs.selected = state
                .configs
                .selected
                .min(state.configs.links.len().saturating_sub(1));
            state.configs.note = if cancelled {
                t.configs_cancelled.to_string()
            } else if result.stats.files_discovered == 0
                && result.stats.extracted_configs == 0
            {
                t.configs_none_found.to_string()
            } else if result.stats.files_failed > 0 || result.stats.inaccessible_directories > 0 {
                t.configs_partial.to_string()
            } else {
                t.configs_success.to_string()
            };
            true
        }
        // v0.9.85: one live progress snapshot from the running scan.
        CoreMsg::ConfigsProgress(progress) => {
            if state.configs.busy {
                state.configs.progress = progress;
            }
            true
        }
        // v0.9.89: the fetch's live progress — the progress island's bar.
        CoreMsg::ConfigsFetchProgress { done, total, failed } => {
            if state.configs.fetching {
                state.configs.fetch_done = done;
                state.configs.fetch_total = total;
                state.configs.fetch_failed = failed;
            }
            true
        }
        // v0.9.85: copy every link — the note lands when the clipboard
        // work actually finishes (the old optimistic note retired).
        CoreMsg::RunConfigsCopyAll => {
            if state.configs.links.is_empty() {
                return false;
            }
            let count = state.configs.links.len();
            let all = state.configs.links.join("\n");
            let tx = state.tx.clone();
            tokio::spawn(async move {
                let outcome =
                    match sakura_netscope_core::platform::copy_text_to_clipboard(&all).await {
                        Ok(()) => Ok(count),
                        Err(error) => Err(error.to_string()),
                    };
                let _ = tx.send(CoreMsg::ConfigsCopyDone(outcome));
            });
            true
        }
        CoreMsg::ConfigsCopyDone(Ok(count)) => {
            state.configs.note = format!("copied {count} link(s)");
            // v0.9.86: the finished copy speaks — the completion sound or
            // the notify-send bridge, exactly like the config fetch (the
            // report's own ask: a notification when copy-all finishes).
            let t = sakura_netscope_core::i18n::texts(state.language());
            sound::announce_done(
                SoundEvent::CopyDone,
                t.sound_notify_summary,
                t.sound_notify_copy,
                &state.settings,
            );
            true
        }
        CoreMsg::ConfigsCopyDone(Err(error)) => {
            state.configs.note = format!("clipboard unavailable: {error}");
            true
        }
        // v0.9.85: trash one converted file — the GUI's per-row Delete
        // button, off the event loop (the move is a filesystem walk).
        CoreMsg::RunConfigsTrashFile(index) => {
            let Some(file) = state.configs.files.get(index).cloned() else {
                return false;
            };
            let tx = state.tx.clone();
            tokio::task::spawn_blocking(move || {
                let outcome =
                    sakura_netscope_core::services::configs::move_to_trash(std::path::Path::new(
                        &file.path,
                    ))
                    .map_err(|error| format!("{error:#}"));
                let _ = tx.send(CoreMsg::ConfigsTrashDone { index, outcome });
            });
            true
        }
        CoreMsg::ConfigsTrashDone { index, outcome } => {
            let t = sakura_netscope_core::i18n::texts(state.language());
            if let Some(file) = state.configs.files.get_mut(index) {
                match outcome {
                    Ok(()) => file.trashed = true,
                    Err(error) => {
                        file.message =
                            format!("{}: {error}", t.configs_delete_failed);
                    }
                }
            }
            true
        }
        // v0.9.85: the passphrase list landed (boot-time load).
        CoreMsg::ConfigsPasswordsLoaded(passwords) => {
            state.configs.passwords = passwords;
            true
        }
        CoreMsg::RunConfigsFetchRemote(source) => {
            state.configs.fetching = true;
            let tx = state.tx.clone();
            let name = "remote".to_string();
            tokio::spawn(async move {
                let result =
                    sakura_netscope_core::services::configs::fetch_remote(&source, &name).await;
                let _ = tx.send(CoreMsg::ConfigsFetchDone(Ok(result)));
            });
            true
        }
        CoreMsg::ConfigsFetchDone(Ok(result)) => {
            state.configs.fetching = false;
            // v0.9.90: the finished fetch parks the island's title at
            // `Progress ✿ Finished`.
            state.configs.done = true;
            let fetched: Vec<String> = result
                .configs
                .iter()
                .map(|item| item.link.clone())
                .collect();
            state.configs.remote += fetched.len();
            for link in fetched {
                if !state.configs.links.contains(&link) {
                    state.configs.links.push(link);
                }
            }
            let t = sakura_netscope_core::i18n::texts(state.language());
            // v0.9.83: the finished fetch speaks like the GUI — the toast
            // (when the notify bridge is on) or the completion sound.
            sound::announce_done(
                SoundEvent::ConfigFetchDone,
                t.sound_notify_summary,
                t.sound_notify_configs,
                &state.settings,
            );
            state.configs.note = if result.error.is_some() {
                t.tui_remote_note
                    .replacen("{}", &result.error.clone().unwrap_or_default(), 1)
                    .replacen("{}", &result.content_kind, 1)
            } else {
                format!(
                    "remote {} ({}): {} link(s)",
                    result.source,
                    result.content_kind,
                    state.configs.links.len()
                )
            };
            true
        }
        CoreMsg::ConfigsFetchDone(Err(note)) => {
            state.configs.fetching = false;
            state.configs.done = true;
            state.configs.note = note;
            true
        }
        CoreMsg::EnvDone(environment) => {
            state.environment = environment;
            state.schedule.next_env_at = Instant::now()
                + Duration::from_secs(state.settings.ip_refresh_interval_secs.max(10));
            true
        }
        CoreMsg::TrafficDone(traffic) => {
            state.traffic = traffic;
            true
        }
        CoreMsg::SpeedProgress(progress) => {
            state.speed_state.progress.push(progress);
            true
        }
        CoreMsg::SpeedEndpointsRefreshed(rows) => {
            state.speed_state.endpoints = rows;
            true
        }
        CoreMsg::SpeedDone(result) => {
            state.speed_state.running = false;
            match result {
                Ok(result) => {
                    state.speed_state.result = Some(result);
                    state.speed_state.error = None;
                    // v0.9.83: a finished (not cancelled) run announces
                    // itself exactly like the GUI's speed-test page.
                    let t = sakura_netscope_core::i18n::texts(state.language());
                    sound::announce_done(
                        SoundEvent::SpeedTestDone,
                        t.sound_notify_summary,
                        t.sound_notify_speed,
                        &state.settings,
                    );
                }
                Err(error) => {
                    if error.contains("Cancel") {
                        state.speed_state.error = None;
                    } else {
                        state.speed_state.error = Some(error);
                    }
                }
            }
            true
        }
        CoreMsg::MirrorUpdate(update) => {
            if let Some(scan) = &mut state.mirror_state.scan {
                if let Some(entry) = scan.entries.get_mut(update.index) {
                    entry.state = update.state;
                    entry.code = update.code;
                    entry.ms = update.ms.to_string();
                }
            }
            true
        }
        CoreMsg::MirrorDone(scan) => {
            state.mirror_state.scan = Some(scan);
            state.mirror_state.scanning = false;
            state.mirror_state.abort = None;
            // v0.9.83: the finished mirror round announces itself like the
            // GUI's mirror speed test.
            let t = sakura_netscope_core::i18n::texts(state.language());
            sound::announce_done(
                SoundEvent::MirrorTestDone,
                t.sound_notify_summary,
                t.sound_notify_mirrors,
                &state.settings,
            );
            true
        }
        CoreMsg::VpnSourcesRefreshed {
            preferences,
            note,
            links,
        } => {
            // v0.9.10: fold the refreshed preferences into the Settings VPN
            // section; the fetched links merge into the Configs browser
            // (the same dedup-extend the Configs fetch performs).
            // v0.9.11: the Configs page's "fetch remote" rides this same
            // routine, so its fetching flag clears here too.
            state.configs.fetching = false;
            // v0.9.90: the finished fetch (the Configs page's own button
            // or the Settings page's refresh) parks the island's title.
            state.configs.done = true;
            // v0.9.89: the fetch bar's counters reset with the run.
            state.configs.fetch_done = 0;
            state.configs.fetch_total = 0;
            state.configs.fetch_failed = 0;
            // v0.9.85: a cancelled fetch says so — the flag clears with
            // the run it stopped.
            let cancelled = state
                .configs
                .cancel_flag
                .as_ref()
                .is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Relaxed));
            state.configs.cancel_flag = None;
            state.settings_nav.prefs = preferences;
            state.settings_nav.prefs_loaded = true;
            state.settings_nav.note = note.clone();
            let mut added = 0usize;
            for link in links {
                if !state.configs.links.contains(&link) {
                    state.configs.links.push(link);
                    state.configs.remote += 1;
                    added += 1;
                }
            }
            let t = sakura_netscope_core::i18n::texts(state.language());
            state.configs.note = if cancelled {
                t.configs_cancelled.to_string()
            } else if added > 0 {
                format!("remote fetch: +{added} link(s)")
            } else if state.screen == Screen::Configs {
                note
            } else {
                state.configs.note.clone()
            };
            true
        }
        CoreMsg::SshRefreshed {
            overview,
            sessions,
            keys,
            authorized,
        } => {
            state.ssh_state.overview = Some(overview);
            state.ssh_state.sessions = sessions;
            state.ssh_state.keys = keys;
            state.ssh_state.authorized = authorized;
            true
        }
        CoreMsg::SshNote(note) => {
            state.ssh_state.note = note;
            true
        }
        CoreMsg::SshHistoryChanged => {
            screens::ssh::reload_history(state);
            true
        }
        CoreMsg::RunUninstall(ids, backup) => {
            // v0.9.97: the handler's own in-flight guard (the GUI's
            // shell-level signal rule) — a run already in flight (or an
            // empty selection) never starts a SECOND removal, even if
            // the page was re-entered and its `busy` face re-armed.
            if state.uninstall.in_flight || ids.is_empty() {
                return false;
            }
            state.uninstall.in_flight = true;
            state.uninstall.busy = true;
            let tx = state.tx.clone();
            tokio::spawn(async move {
                // v0.9.93: the run honours the page's own per-item selection
                // — only the ids the checkboxes picked, through the same
                // backup-aware shared backend the GUI page rides.
                // v0.9.97: the discovery walk rides `spawn_blocking` like
                // every GUI disk walk (never on the async executor).
                let items = tokio::task::spawn_blocking(
                    sakura_netscope_core::services::cleaner::discover_cleanup_items,
                )
                .await
                .unwrap_or_default();
                let chosen: Vec<String> = items
                    .iter()
                    .filter(|item| item.exists && ids.contains(&item.id))
                    .map(|item| item.id.clone())
                    .collect();
                let (removed, backed_up) =
                    sakura_netscope_core::services::cleaner::remove_cleanup_items_with_backup(
                        &chosen, backup,
                    )
                    .await;
                let _ = tx.send(CoreMsg::UninstallDone(removed, backed_up));
            });
            false
        }
        CoreMsg::UninstallDone(removed, backed_up) => {
            // v0.9.93: both notes land on the UNINSTALL page itself — the
            // same pair the GUI surfaces beside its Clean button.
            let t = sakura_netscope_core::i18n::texts(state.language());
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
            state.about.installed =
                sakura_netscope_core::services::updater::is_installed();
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
            // v0.9.97: the same in-flight guard as the removal — one
            // install at a time (the GUI locks its dialog buttons while
            // the run is on).
            if state.install.in_flight {
                return false;
            }
            state.install.in_flight = true;
            state.install.busy = true;
            let tx = state.tx.clone();
            tokio::task::spawn_blocking(move || {
                let outcome =
                    sakura_netscope_core::platform::desktop_entry::perform_install(options);
                let _ = tx.send(CoreMsg::InstallDone(outcome));
            });
            false
        }
        CoreMsg::InstallDone(outcome) => {
            // v0.9.93: the localized note — the exact wording the GUI's
            // install dialog feeds back after a run.
            let t = sakura_netscope_core::i18n::texts(state.language());
            state.install.busy = false;
            state.install.in_flight = false;
            // v0.9.97: the install footprint just changed — the About
            // face's cache refreshes the same moment the GUI's signal
            // does (mod.rs re-runs its discovery right after the run).
            state.about.installed =
                sakura_netscope_core::services::updater::is_installed();
            state.install.note = match outcome {
                sakura_netscope_core::platform::desktop_entry::InstallOutcome::Done {
                    path,
                    trashed_original,
                } => t.install_done_note(&path, trashed_original.is_some()),
                sakura_netscope_core::platform::desktop_entry::InstallOutcome::NothingSelected => {
                    t.install_nothing_selected.to_string()
                }
                sakura_netscope_core::platform::desktop_entry::InstallOutcome::NeedsAppImage => {
                    t.install_needs_appimage.to_string()
                }
            };
            true
        }
        CoreMsg::RunConfigsScan
        | CoreMsg::RefreshVpnSourcesWithCancel
        | CoreMsg::CopyText(_)
        | CoreMsg::RefreshTraffic
        | CoreMsg::RunSoundCatalogRefresh
        | CoreMsg::RunSpeedTest(_)
        | CoreMsg::CancelSpeedTest
        | CoreMsg::RefreshSpeedEndpoints
        | CoreMsg::RunMirrorScan
        | CoreMsg::RefreshVpnSources { .. }
        | CoreMsg::SshConnect(_)
        | CoreMsg::SshConnectHistory(_)
        | CoreMsg::SshConnectDestination(_, _, _)
        | CoreMsg::SshDeleteHistory(_)
        | CoreMsg::SshToggleServer
        | CoreMsg::SshToggleBoot
        | CoreMsg::SshKeyManager
        | CoreMsg::SshSecurityWizard
        | CoreMsg::SshRunAudit
        | CoreMsg::SshAuditDone(_)
        | CoreMsg::SshRunPrivilegedAudit
        | CoreMsg::ToggleUsageMeasure => handle_command_message(state, message),
        // v0.9.17→v0.9.56: one tick's per-process INCREMENTS accumulate
        // into the session map (increments are already monotonic, so the
        // session only ever grows; closed sockets keep their bytes).
        CoreMsg::UsageSampled(increments) => {
            state.usage.session = usage_session_accumulate(&state.usage.session, increments);
            true
        }
        CoreMsg::UsageLedgerUpdated(ledger) => {
            state.usage.last = ledger.last_session;
            state.usage.lifetime = ledger.lifetime;
            true
        }
        CoreMsg::ProcMetaResolved(categories) => {
            for (name, category) in categories {
                state.proc_categories.entry(name).or_insert(category);
            }
            true
        }
        CoreMsg::SwitchFrontend => {
            // v0.9.7: the ONE restart-based switch. F1, the About `Switch to
            // GUI` action and the Settings default-interface row all land
            // here: flip the saved default, spawn the launcher detached,
            // quit. A blocked or failed switch explains itself and the TUI
            // stays exactly as it was (Blueprint 4.2.0 §21.10).
            start_interface_switch(state);
            true
        }
        CoreMsg::PasteIntoField { row, text } => {
            if row == SSH_PROMPT_ROW {
                let merged = format!(
                    "{}{text}",
                    state.ssh_state.prompt.clone().unwrap_or_default()
                );
                state.ssh_state.prompt = Some(merged);
            } else if let Some((edit_row, prompt, current)) = state.settings_nav.edit.clone() {
                if edit_row == row {
                    let merged = format!("{current}{text}");
                    state.settings_nav.edit = Some((row, prompt, merged));
                }
            }
            true
        }
        CoreMsg::SoundCatalogRefreshed(_count) => {
            // The refreshed snapshot is already in the core's cache; the
            // customize sub-page reads it on every render.
            true
        }
        // v0.9.83→v0.9.86: the GitHub release check runs OFF the event
        // loop. The MANUAL check opens the popup's Checking phase (the
        // GUI's Installed face); the scheduled check stays silent.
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
            let t = sakura_netscope_core::i18n::texts(state.language());
            // v0.9.97: only the SCHEDULED check writes its stamp (the
            // GUI's own rule — its manual About check never stamps, so a
            // manual answer never postpones the next scheduled one). A
            // network failure still leaves it alone, so the next launch
            // retries instead of silently skipping a day.
            if silent && outcome.is_ok() {
                state.settings.update_last_checked_unix = chrono::Utc::now().timestamp();
                state.save_settings();
            }
            // The manual check's answer lands in the POPUP — a dismissed
            // spinner drops it ENTIRELY (the GUI's own rule: the result
            // applies only while the dialog still shows its Checking
            // phase — no parked release, no sound, no Update face).
            let popup_still_checking = !silent
                && state.update.phase
                    == crate::screens::update::UpdatePopupPhase::Checking;
            match outcome {
                Ok(ReleaseCheckOutcome::Available(release)) => {
                    // v0.9.97: the sound rides the SCHEDULED check only
                    // (exactly the GUI's two arms — the manual About
                    // check answers in silence).
                    if silent {
                        park_remote_release(state, release);
                        // Found news speaks — the theme's own
                        // software-update-available event, gated by the
                        // completion switch.
                        sound::play(SoundEvent::UpdateAvailable, &state.settings);
                        // The scheduled check found news: the popup claims
                        // the stage only when nothing else has it (the
                        // GUI's own rule) and the transient status line
                        // carries it to whatever screen is open.
                        state.status_message(t.update_available_headline);
                        if !state.update.phase.open() {
                            state.update.phase =
                                crate::screens::update::UpdatePopupPhase::Available;
                        }
                    } else if popup_still_checking {
                        park_remote_release(state, release);
                        state.update.phase =
                            crate::screens::update::UpdatePopupPhase::Available;
                    }
                    true
                }
                Ok(ReleaseCheckOutcome::UpToDate) => {
                    if popup_still_checking {
                        state.update.phase = crate::screens::update::UpdatePopupPhase::Done(
                            t.update_check_uptodate.to_string(),
                        );
                    }
                    true
                }
                Ok(ReleaseCheckOutcome::NoReleases) => {
                    if popup_still_checking {
                        state.update.phase = crate::screens::update::UpdatePopupPhase::Done(
                            t.update_check_no_releases.to_string(),
                        );
                    }
                    true
                }
                Err(error) => {
                    if popup_still_checking {
                        state.update.phase = crate::screens::update::UpdatePopupPhase::Failed(
                            format!("{} {}", t.update_check_failed, error),
                        );
                    }
                    true
                }
            }
        }
        CoreMsg::RemotePlanDiscovered(plan) => {
            // v0.9.97: pin the remote plan for the STILL-PARKED release
            // only — a newer check may have re-parked the subject while
            // the blocking walk was on, and a stale pin must never land.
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
        // v0.9.86: the startup local-offer discovery answered — a found
        // plan parks itself and the popup opens in its Offer phase (the
        // GUI's own mount-time popup).
        CoreMsg::UpdatePlanDiscovered(Some(plan)) => {
            state.update.local_plan = Some(plan);
            state.update.notes_offset = 0;
            state.update.phase = crate::screens::update::UpdatePopupPhase::Offer;
            true
        }
        CoreMsg::UpdatePlanDiscovered(None) => true,
        // v0.9.86: accept the LOCAL plan — the popup's Busy phase while
        // the shared updater runs the copy over the old install.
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
                        let t = sakura_netscope_core::i18n::EN;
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
            let t = sakura_netscope_core::i18n::texts(state.language());
            match result {
                Ok(note) => {
                    state.update.phase = crate::screens::update::UpdatePopupPhase::Done(note);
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
        // v0.9.83→v0.9.86: accept the waiting release — download the
        // AppImage asset with live byte progress (the popup's Downloading
        // phase), then install it over the running copy (the Installing
        // phase) through the same shared updater the GUI's update dialog
        // drives. The disposable temp download is removed either way, like
        // the GUI's own run.
        CoreMsg::RunUpdateInstall(release) => {
            if state.update.phase.busy() {
                return false;
            }
            state.update.phase = crate::screens::update::UpdatePopupPhase::Downloading {
                received: 0,
                total: release.asset_size,
            };
            // v0.9.97: the PINNED plan rides along — computed once when
            // the release was parked (the GUI's `UpdateSubject::Remote`
            // rule), never re-walked here on the executor when the pin
            // already holds it.
            let pinned_plan = state.update.remote_plan.clone();
            let tx = state.tx.clone();
            tokio::spawn(async move {
                let tx_progress = tx.clone();
                let release_ref = release.as_ref().clone();
                let downloaded =
                    sakura_netscope_core::services::release_check::download_release_asset(
                        &release_ref,
                        |received, total| {
                            let _ = tx_progress.send(CoreMsg::UpdateProgress(received, total));
                        },
                    )
                    .await;
                match downloaded {
                    Ok(path) => {
                        let new_version = release.version.clone();
                        // v0.9.97: the old side of the story comes from the
                        // PLAN (the installed copy being replaced — the
                        // GUI's own `plan.old_version`), never from the
                        // running build's CURRENT_VERSION.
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
                            Ok(report) => Ok(sakura_netscope_core::i18n::EN.update_done_note(
                                &old_version,
                                &new_version,
                                &report.new_path.display().to_string(),
                                report.shortcut_refreshed,
                                report.path_command_refreshed,
                                // v0.9.97: the report's own flag (the GUI
                                // passes the field through as well) — the
                                // remote flow's source is the disposable
                                // temp download, so the backend keeps it
                                // false, and the note never lies if that
                                // ever changes.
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
            let t = sakura_netscope_core::i18n::texts(state.language());
            match result {
                Ok(note) => {
                    state.update.release = None;
                    // v0.9.97: the remote subject is gone — its pinned
                    // plan goes with it.
                    state.update.remote_plan = None;
                    state.update.notes_offset = 0;
                    state.update.phase = crate::screens::update::UpdatePopupPhase::Done(note);
                    // The update finished installing — the same moment the
                    // GUI announces.
                    sound::announce_done(
                        SoundEvent::UpdateInstalled,
                        t.sound_notify_summary,
                        t.sound_notify_update,
                        &state.settings,
                    );
                }
                Err(error) => {
                    state.update.phase = crate::screens::update::UpdatePopupPhase::Failed(
                        format!("{} {}", t.update_check_failed, error),
                    );
                }
            }
            true
        }
    }
}

/// v0.9.7 (Blueprint 4.2.0 §21.10): the restart-based interface switch.
/// Runs the shared Core routine — gate, flip and persist the new default,
/// spawn the launcher detached — and quits the TUI so the app closes once
/// and reopens in the new default on its home screen. A blocked or failed
/// switch shows its note everywhere (About note + transient status line)
/// and keeps the TUI running with the previous default untouched.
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
                sakura_netscope_core::persistence::AppPaths::discover().load_settings()
            {
                state.settings.default_interface = saved.default_interface;
            }
            state.about.note = note.clone();
            state.status_message(note);
        }
    }
}

/// Commands emitted by screens: dispatched to spawned Core tasks.
fn handle_command_message(state: &mut AppState, message: CoreMsg) -> bool {
    match message {
        CoreMsg::RunConfigsScan => {
            state.configs.busy = true;
            // v0.9.90: the run arms the progress island's title again
            // (`Progress ◓ Scanning…` — `Finished` retires with the run).
            state.configs.done = false;
            state.configs.progress =
                sakura_netscope_core::services::configs::ScanProgress::default();
            // v0.9.85: the GUI's own scan semantics — the saved
            // remove-after-converting preference, the user's passphrase
            // list tried on every locked container, the cancel flag and
            // the live progress handle, polled on the same 160 ms beat
            // the GUI's task uses.
            let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            state.configs.cancel_flag = Some(cancel.clone());
            let remove_after = if state.settings_nav.prefs_loaded {
                state.settings_nav.prefs.remove_after_converting
            } else {
                let paths = sakura_netscope_core::persistence::AppPaths::discover();
                sakura_netscope_core::services::configs::load_preferences(
                    &paths.configs_preferences_file(),
                )
                .map(|prefs| prefs.remove_after_converting)
                .unwrap_or(true)
            };
            let passphrases = state.configs.passwords.clone();
            let tx = state.tx.clone();
            tokio::spawn(async move {
                let paths = sakura_netscope_core::persistence::AppPaths::discover();
                let prefs = sakura_netscope_core::services::configs::load_preferences(
                    &paths.configs_preferences_file(),
                )
                .unwrap_or_default();
                let roots = if prefs.scan_directories.is_empty() {
                    std::env::var_os("HOME")
                        .map(std::path::PathBuf::from)
                        .into_iter()
                        .collect()
                } else {
                    prefs.scan_directories
                };
                let handle = sakura_netscope_core::services::configs::new_progress_handle();
                let poll_handle = handle.clone();
                let mut scan = tokio::task::spawn_blocking(move || {
                    // The options borrow their cancel flag, progress
                    // handle and passphrase slice from this closure's own
                    // moved values (the GUI's own shape).
                    let options = sakura_netscope_core::services::configs::ScanOptions {
                        cancel: Some(&cancel),
                        progress: Some(&handle),
                        remove_after_converting: remove_after,
                        passphrases: &passphrases,
                        ..Default::default()
                    };
                    sakura_netscope_core::services::configs::scan_local_with_options(
                        &roots, &options,
                    )
                });
                // Poll the shared handle while the blocking walk runs —
                // the GUI's own select loop, on its own beat.
                let result = loop {
                    tokio::select! {
                        outcome = &mut scan => {
                            break outcome.ok();
                        }
                        _ = tokio::time::sleep(Duration::from_millis(160)) => {
                            if let Ok(snapshot) = poll_handle.lock() {
                                let _ = tx.send(CoreMsg::ConfigsProgress(snapshot.clone()));
                            }
                        }
                    }
                };
                match result {
                    Some(result) => {
                        let _ = tx.send(CoreMsg::ConfigsScanDone(result));
                    }
                    None => {
                        // The blocking task panicked — report the error
                        // note and clear the busy flag.
                        let _ = tx.send(CoreMsg::ConfigsScanDone(Default::default()));
                    }
                }
            });
            true
        }
        // v0.9.85: the configs page's fetch — the Settings VPN routine
        // carrying the page's own cancel flag (Cancel covers the fetch
        // too, exactly like the GUI).
        CoreMsg::RefreshVpnSourcesWithCancel => {
            let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            state.configs.cancel_flag = Some(cancel.clone());
            let paths = sakura_netscope_core::persistence::AppPaths::discover();
            let mut preferences = state.settings_nav.prefs.clone();
            let tx = state.tx.clone();
            tokio::spawn(async move {
                let targets: Vec<sakura_netscope_core::services::configs::RemoteSource> =
                    preferences
                        .remote_sources
                        .iter()
                        .filter(|source| source.enabled)
                        .cloned()
                        .collect();
                // v0.9.89: the fetch's live progress — the bar starts at
                // zero-of-total the moment the run begins.
                let fetch_total = targets.len();
                let _ = tx.send(CoreMsg::ConfigsFetchProgress {
                    done: 0,
                    total: fetch_total,
                    failed: 0,
                });
                let mut refreshed = 0usize;
                let mut failed = 0usize;
                let mut links: Vec<String> = Vec::new();
                let mut cancelled = false;
                for source in &targets {
                    // The cancel flag is watched WHILE the request is in
                    // flight (the GUI's 250 ms watcher beat — a hanging
                    // endpoint stays cancellable).
                    let fetch =
                        sakura_netscope_core::services::configs::fetch_remote(
                            &source.url,
                            &source.name,
                        );
                    let watcher = wait_for_cancel(cancel.clone());
                    let result = tokio::select! {
                        outcome = fetch => outcome,
                        _ = watcher => {
                            cancelled = true;
                            break;
                        }
                    };
                    if result.configs.is_empty() {
                        failed += 1;
                    } else {
                        refreshed += 1;
                    }
                    links.extend(result.configs.iter().map(|item| item.link.clone()));
                    preferences.apply_fetch_result(&source.id, &result);
                    let _ = sakura_netscope_core::services::configs::save_preferences(
                        &paths.configs_preferences_file(),
                        &preferences,
                    );
                    // v0.9.89: one step of the fetch's live progress bar.
                    let _ = tx.send(CoreMsg::ConfigsFetchProgress {
                        done: refreshed + failed,
                        total: fetch_total,
                        failed,
                    });
                }
                let note = if cancelled {
                    "cancelled.".to_string()
                } else if targets.is_empty() {
                    "no enabled sources to refresh.".to_string()
                } else if failed == 0 {
                    format!("refreshed {refreshed} source(s).")
                } else if refreshed > 0 {
                    format!("refreshed {refreshed}, {failed} returned nothing.")
                } else {
                    format!("{failed} source(s) returned nothing.")
                };
                let _ = tx.send(CoreMsg::VpnSourcesRefreshed {
                    preferences,
                    note,
                    links,
                });
            });
            true
        }
        CoreMsg::CopyText(value) => {
            tokio::spawn(async move {
                let _ = sakura_netscope_core::platform::copy_text_to_clipboard(&value).await;
            });
            true
        }
        CoreMsg::RefreshTraffic => {
            send_traffic(state);
            true
        }
        // v0.9.83: the sound-theme catalog scan — the customize sub-page's
        // open action asks for a fresh snapshot off the event loop.
        CoreMsg::RunSoundCatalogRefresh => {
            let tx = state.tx.clone();
            tokio::task::spawn_blocking(move || {
                let count = sound::refresh_sound_catalog();
                let _ = tx.send(CoreMsg::SoundCatalogRefreshed(count));
            });
            true
        }
        // v0.9.17: the `m` key — start/stop the usage measurement session.
        CoreMsg::ToggleUsageMeasure => {
            toggle_usage_measure(state);
            true
        }
        CoreMsg::RunSpeedTest(scope) => {
            let settings = state.settings.clone();
            let paths = sakura_netscope_core::persistence::AppPaths::discover();
            let speed_paths = paths.speedtest_paths();
            let tx = state.tx.clone();
            let cancel = Arc::new(AtomicBool::new(false));
            state.speed_cancel = Some(cancel.clone());
            // v0.9.6: the endpoint mode is the same WORKING/ALL filter the
            // GUI's speed-test page drives — one shared knob, not a
            // hardcoded terminal-only value.
            let working_only = state.speed_state.endpoint_mode == "working";
            tokio::spawn(async move {
                let (progress_tx, mut progress_rx) =
                    tokio::sync::mpsc::unbounded_channel::<SpeedProgress>();
                let progress_tx_sender = tx.clone();
                tokio::spawn(async move {
                    while let Some(progress) = progress_rx.recv().await {
                        let _ = progress_tx_sender.send(CoreMsg::SpeedProgress(progress));
                    }
                });
                let result = sakura_netscope_core::services::speedtest::run_speed_test(
                    &settings,
                    &scope,
                    working_only,
                    &speed_paths,
                    Some(progress_tx),
                    Some(&cancel),
                )
                .await;
                let _ = tx.send(CoreMsg::SpeedDone(
                    result.map_err(|error| format!("{error:#}")),
                ));
                // v0.9.6: refresh the endpoint health rows from the run's
                // health file — the same post-run refresh the GUI performs,
                // so the TUI browser shows current data after every test.
                let health = sakura_netscope_core::services::speedtest::SpeedTestHealth::load(
                    &speed_paths.health_file,
                );
                let lists =
                    sakura_netscope_core::services::speedtest::EndpointLists::load(&speed_paths);
                let rows = health.summary(&lists);
                let _ = tx.send(CoreMsg::SpeedEndpointsRefreshed(rows));
            });
            state.speed_state.running = true;
            true
        }
        CoreMsg::CancelSpeedTest => {
            if let Some(cancel) = state.speed_cancel.take() {
                cancel.store(true, Ordering::SeqCst);
            }
            true
        }
        CoreMsg::RefreshSpeedEndpoints => {
            let paths = sakura_netscope_core::persistence::AppPaths::discover();
            let speed_paths = paths.speedtest_paths();
            let tx = state.tx.clone();
            tokio::task::spawn_blocking(move || {
                let health = sakura_netscope_core::services::speedtest::SpeedTestHealth::load(
                    &speed_paths.health_file,
                );
                let lists =
                    sakura_netscope_core::services::speedtest::EndpointLists::load(&speed_paths);
                let rows = health.summary(&lists);
                let _ = tx.send(CoreMsg::SpeedEndpointsRefreshed(rows));
            });
            true
        }
        CoreMsg::RunMirrorScan => {
            let settings = state.settings.clone();
            let tx = state.tx.clone();
            let handle = tokio::spawn(async move {
                let (update_tx, mut update_rx) =
                    tokio::sync::mpsc::unbounded_channel::<MirrorProbeUpdate>();
                let update_sender = tx.clone();
                tokio::spawn(async move {
                    while let Some(update) = update_rx.recv().await {
                        let _ = update_sender.send(CoreMsg::MirrorUpdate(update));
                    }
                });
                let scan = sakura_netscope_core::services::system_mirrors::scan_system_mirrors(
                    &settings,
                    Some(update_tx),
                )
                .await;
                let _ = tx.send(CoreMsg::MirrorDone(scan));
            });
            // v0.9.11: Space can stop the round — keep the task's abort
            // handle so the mirrors screen can cancel it mid-flight.
            state.mirror_state.abort = Some(handle.abort_handle());
            true
        }
        CoreMsg::RefreshVpnSources { only } => {
            // v0.9.10: the Settings VPN source refresh — the same routine
            // the GUI's refresh control runs: fetch each target source,
            // fold the outcome into the persisted preferences, and report
            // back with the fetched links for the Configs browser.
            state.settings_nav.note = "refreshing sources…".into();
            let paths = sakura_netscope_core::persistence::AppPaths::discover();
            let mut preferences = state.settings_nav.prefs.clone();
            let tx = state.tx.clone();
            tokio::spawn(async move {
                let targets: Vec<sakura_netscope_core::services::configs::RemoteSource> =
                    preferences
                        .remote_sources
                        .iter()
                        .filter(|source| {
                            source.enabled && only.as_deref().is_none_or(|id| id == source.id)
                        })
                        .cloned()
                        .collect();
                let mut refreshed = 0usize;
                let mut failed = 0usize;
                let mut links: Vec<String> = Vec::new();
                for source in &targets {
                    let result = sakura_netscope_core::services::configs::fetch_remote(
                        &source.url,
                        &source.name,
                    )
                    .await;
                    if result.configs.is_empty() {
                        failed += 1;
                    } else {
                        refreshed += 1;
                    }
                    links.extend(result.configs.iter().map(|item| item.link.clone()));
                    preferences.apply_fetch_result(&source.id, &result);
                    let _ = sakura_netscope_core::services::configs::save_preferences(
                        &paths.configs_preferences_file(),
                        &preferences,
                    );
                }
                let note = if targets.is_empty() {
                    "no enabled sources to refresh.".to_string()
                } else if failed == 0 {
                    format!("refreshed {refreshed} source(s).")
                } else if refreshed > 0 {
                    format!("refreshed {refreshed}, {failed} returned nothing.")
                } else {
                    format!("{failed} source(s) returned nothing.")
                };
                let _ = tx.send(CoreMsg::VpnSourcesRefreshed {
                    preferences,
                    note,
                    links,
                });
            });
            true
        }
        CoreMsg::SshConnect(prompt) => {
            // Quick connect: "user@host" or "host".
            let (user, host) = match prompt.split_once('@') {
                Some((user, host)) => (user.trim().to_string(), host.trim().to_string()),
                None => (String::new(), prompt.trim().to_string()),
            };
            if host.is_empty() {
                state.ssh_state.note = "Enter a host to connect.".into();
                return true;
            }
            let tx = state.tx.clone();
            let paths = sakura_netscope_core::persistence::AppPaths::discover();
            let history_path = paths.ssh_history_file();
            let language = state.language();
            tokio::task::spawn_blocking(move || {
                let result = sakura_netscope_core::services::ssh::connect_in_terminal(
                    &host,
                    &user,
                    None,
                    "",
                    &history_path,
                );
                let t = sakura_netscope_core::i18n::texts(language);
                let note = match result {
                    Ok(()) => t.tui_note_ssh_opened.to_string(),
                    Err(error) => t.tui_note_ssh_failed.replace("{}", &format!("{error:#}")),
                };
                let _ = tx.send(CoreMsg::SshNote(note));
                let _ = tx.send(CoreMsg::SshHistoryChanged);
            });
            true
        }
        CoreMsg::SshConnectHistory(index) => {
            let entry = state.ssh_state.history.get(index).cloned();
            if let Some(entry) = entry {
                let port = entry.port_argument();
                let port = if port.as_deref().unwrap_or("").is_empty() {
                    None
                } else {
                    port
                };
                let tx = state.tx.clone();
                let paths = sakura_netscope_core::persistence::AppPaths::discover();
                let history_path = paths.ssh_history_file();
                let host = entry.host.clone();
                let user = entry.user.clone();
                let label = entry.label.clone();
                let language = state.language();
                tokio::task::spawn_blocking(move || {
                    let result = sakura_netscope_core::services::ssh::connect_in_terminal(
                        &host,
                        &user,
                        port.as_deref(),
                        &label,
                        &history_path,
                    );
                    let t = sakura_netscope_core::i18n::texts(language);
                    let note = match result {
                        Ok(()) => t.tui_note_ssh_opened.to_string(),
                        Err(error) => t.tui_note_ssh_failed.replace("{}", &format!("{error:#}")),
                    };
                    let _ = tx.send(CoreMsg::SshNote(note));
                    let _ = tx.send(CoreMsg::SshHistoryChanged);
                });
            }
            true
        }
        CoreMsg::SshConnectDestination(host, user, port) => {
            let tx = state.tx.clone();
            let paths = sakura_netscope_core::persistence::AppPaths::discover();
            let history_path = paths.ssh_history_file();
            let port_option = if port.is_empty() { None } else { Some(port) };
            let language = state.language();
            tokio::task::spawn_blocking(move || {
                let result = sakura_netscope_core::services::ssh::connect_in_terminal(
                    &host,
                    &user,
                    port_option.as_deref(),
                    "",
                    &history_path,
                );
                let t = sakura_netscope_core::i18n::texts(language);
                let note = match result {
                    Ok(()) => t.tui_note_ssh_opened.to_string(),
                    Err(error) => t.tui_note_ssh_failed.replace("{}", &format!("{error:#}")),
                };
                let _ = tx.send(CoreMsg::SshNote(note));
                let _ = tx.send(CoreMsg::SshHistoryChanged);
            });
            true
        }
        CoreMsg::SshDeleteHistory(index) => {
            let paths = sakura_netscope_core::persistence::AppPaths::discover();
            let history_path = paths.ssh_history_file();
            let tx = state.tx.clone();
            tokio::task::spawn_blocking(move || {
                let _ =
                    sakura_netscope_core::services::ssh::ssh_history_delete(&history_path, index);
                let _ = tx.send(CoreMsg::SshHistoryChanged);
            });
            true
        }
        CoreMsg::SshToggleServer => {
            let Some(overview) = state.ssh_state.overview.clone() else {
                state.ssh_state.note = "SSH service state not loaded yet.".into();
                return true;
            };
            let action = if overview.state.eq_ignore_ascii_case("ACTIVE") {
                "stop"
            } else {
                "start"
            };
            spawn_ssh_server_action(state, action);
            true
        }
        CoreMsg::SshToggleBoot => {
            let Some(overview) = state.ssh_state.overview.clone() else {
                state.ssh_state.note = "SSH service state not loaded yet.".into();
                return true;
            };
            let action = if overview.boot_state.eq_ignore_ascii_case("ENABLED") {
                "disable"
            } else {
                "enable"
            };
            spawn_ssh_server_action(state, action);
            true
        }
        CoreMsg::SshKeyManager => {
            // Compact presentation: list public keys + authorized devices.
            let tx = state.tx.clone();
            let paths = sakura_netscope_core::persistence::AppPaths::discover();
            let vault = paths.ssh_key_vault_dir();
            let authorized = state.ssh_state.authorized;
            tokio::spawn(async move {
                let keys =
                    sakura_netscope_core::services::ssh::public_keys_with_fingerprints().await;
                let note = if keys.is_empty() {
                    format!(
                        "No public keys found. Authorized devices: {authorized}. Vault: {}",
                        vault.display()
                    )
                } else {
                    let names: Vec<String> =
                        keys.iter().map(|key| key.name.clone()).take(4).collect();
                    format!(
                        "{} public key(s): {}… · {} authorized device(s)",
                        keys.len(),
                        names.join(", "),
                        authorized
                    )
                };
                let _ = tx.send(CoreMsg::SshNote(note));
            });
            true
        }
        CoreMsg::SshSecurityWizard => {
            let tx = state.tx.clone();
            let paths = sakura_netscope_core::persistence::AppPaths::discover();
            let result_path = paths.terminal_tasks_dir().join("sshd-baseline-result");
            let tasks_dir = paths.terminal_tasks_dir();
            let language = state.language();
            tokio::task::spawn_blocking(move || {
                let result =
                    sakura_netscope_core::services::ssh::apply_security_baseline_in_terminal(
                        &result_path,
                        &tasks_dir,
                    );
                let t = sakura_netscope_core::i18n::texts(language);
                let note = match result {
                    Ok(()) => t.tui_note_baseline_opened.to_string(),
                    Err(error) => t
                        .tui_note_baseline_failed
                        .replace("{}", &format!("{error:#}")),
                };
                let _ = tx.send(CoreMsg::SshNote(note));
            });
            true
        }
        // v0.9.93: the SSH Advanced menu's plain audit — the effective
        // `sshd -T` settings (the GUI SSH page's Run security audit). The
        // rows land in the SSH state and render under the menu.
        CoreMsg::SshRunAudit => {
            let tx = state.tx.clone();
            let paths = sakura_netscope_core::persistence::AppPaths::discover();
            let marker = paths.terminal_tasks_dir().join("sshd-baseline-result");
            state.ssh_state.note =
                sakura_netscope_core::i18n::texts(state.language())
                    .tui_ssh_audit_running
                    .to_string();
            tokio::spawn(async move {
                let audit = sakura_netscope_core::services::ssh::run_security_audit(&marker).await;
                let _ = tx.send(CoreMsg::SshAuditDone(audit));
            });
            true
        }
        CoreMsg::SshAuditDone(audit) => {
            state.ssh_state.audit = Some(audit);
            state.ssh_state.note.clear();
            true
        }
        // v0.9.93: the privileged audit — `sudo sshd -T` in a terminal
        // window, then the marker re-reads into the same rows (the GUI's
        // own two-step).
        CoreMsg::SshRunPrivilegedAudit => {
            let tx = state.tx.clone();
            let paths = sakura_netscope_core::persistence::AppPaths::discover();
            let result_path = paths.terminal_tasks_dir().join("sshd-privileged-result");
            let tasks_dir = paths.terminal_tasks_dir();
            let language = state.language();
            tokio::task::spawn_blocking(move || {
                match sakura_netscope_core::services::ssh::privileged_audit_in_terminal(
                    &result_path,
                    &tasks_dir,
                ) {
                    Ok(()) => {
                        let _ = tx.send(CoreMsg::SshNote(
                            sakura_netscope_core::i18n::texts(language)
                                .tui_note_privileged_audit_opened
                                .to_string(),
                        ));
                    }
                    Err(error) => {
                        let _ = tx.send(CoreMsg::SshNote(
                            sakura_netscope_core::i18n::texts(language)
                                .tui_note_baseline_failed
                                .replace("{}", &format!("{error:#}")),
                        ));
                    }
                }
            });
            true
        }
        _ => false,
    }
}

fn spawn_ssh_server_action(state: &AppState, action: &str) {
    let overview = state.ssh_state.overview.clone().unwrap_or_default();
    let tx = state.tx.clone();
    let paths = sakura_netscope_core::persistence::AppPaths::discover();
    let result_path = paths.terminal_tasks_dir().join("ssh-action-result");
    let tasks_dir = paths.terminal_tasks_dir();
    let action_owned = action.to_string();
    let language = state.language();
    tokio::task::spawn_blocking(move || {
        let result = sakura_netscope_core::services::ssh::server_action_in_terminal(
            &action_owned,
            &overview,
            &result_path,
            &tasks_dir,
        );
        let t = sakura_netscope_core::i18n::texts(language);
        let note = match result {
            Ok(message) => message,
            Err(error) => t
                .tui_note_ssh_action_failed
                .replace("{}", &format!("{error:#}")),
        };
        let _ = tx.send(CoreMsg::SshNote(note));
    });
    // Refresh the service state afterwards.
    send_ssh_refresh(state);
}

/// Handle one key: returns `true` when the frame must be redrawn. Sets
/// `state.quit` for the clean shutdown path.
///
/// v0.7.0 (Blueprint 4.1.0 §9.4/§22.7): every shared cross-frontend chord is
/// resolved through the ONE registry (`TuiKey::shared_action` → the same
/// action ids and physical bindings the GUI dispatches); renderer-local keys
/// fall through to the active screen. `q`/`Q` is the terminal-only
/// quick-quit alias for the shared `QuitApplication` action and is never
/// consumed while an editable field owns focus. `Ctrl+C` is Copy — never
/// SIGINT or quit — while the TUI is active.
fn handle_key(state: &mut AppState, key: TuiKey) -> bool {
    // Which editable surface currently owns text focus? v0.9.96: the ONE
    // shared predicate (AppState::text_input_active) — the reader loop's
    // repeat gate asks the same question, and the Install page's folder
    // prompt joined the set.
    let text_input = state.text_input_active();

    // The shared registry owns the cross-frontend chords first.
    if let Some(action) = key.shared_action() {
        if !text_input || action_allowed_while_editing(action) {
            return dispatch_shared_action(state, action);
        }
        // Reserved for the focused control (e.g. Ctrl+C inside a text field
        // keeps normal copy-selection semantics): fall through to the editor.
    }

    // v0.8.0: F1 no longer has a renderer-local branch — it resolves through
    // the shared registry above (`TuiKey::shared_action`), exactly like the
    // GUI's listener, so the frontend switch can never fork between
    // frontends. The Shortcuts reference stays reachable through the About
    // action row.

    // The TUI quick-quit alias: same QuitApplication action as Ctrl+Q,
    // suppressed while text input or IME composition owns focus.
    if !text_input && matches!(key, TuiKey::Char('q') | TuiKey::Char('Q')) {
        state.quit = true;
        return true;
    }

    // v0.9.86: the update-center POPUP is MODAL — while a phase is open,
    // every plain key routes to it (Enter = ✓, Esc = ✗, the arrows walk
    // the patch list); the shared registry chords (quit, find, theme…)
    // stay live exactly like the GUI's dialog.
    if state.update.phase.open() {
        return screens::update::handle_key(state, &key) != crate::screens::Outcome::Ignore;
    }

    let outcome = match state.screen {
        Screen::Dashboard => handle_dashboard_key(state, key),
        Screen::Configs => screens::configs::handle_key(state, &key),
        Screen::Details => screens::details::handle_key(state, &key),
        Screen::Diagnostics => screens::diag::handle_key(state, &key),
        Screen::Settings => screens::settings::handle_key(state, &key),
        Screen::Glossary => screens::glossary::handle_key(state, &key),
        Screen::About | Screen::Shortcuts => screens::about::handle_key(state, &key),
        // Find is a text surface: its own handler owns every plain key; its
        // Back outcome pops one navigation level like every other screen.
        Screen::Find => screens::find::handle_key(state, &key),
        Screen::TrafficWatch => screens::traffic::handle_key(state, &key),
        Screen::SpeedTest => screens::speedtest::handle_key(state, &key),
        Screen::Ssh => screens::ssh::handle_key(state, &key),
        Screen::Mirrors => screens::mirrors::handle_key(state, &key),
        // v0.9.93: the three product-lifecycle pages own their keys.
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
/// (Ctrl+V) is explicitly routed into the focused field. v0.9.83: the
/// language toggle left the list — the TUI is English-only and the chord is
/// consumed inertly (it never falls through to a text field).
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
/// decoding differs (Blueprint 4.1.0 §22.7).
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
        // v0.9.7: the F1 frontend switch — the exact same `SwitchFrontend`
        // message the About `Switch to GUI` action and the Settings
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
        // v0.9.83: the TUI is ENGLISH-ONLY — the shared Ctrl+L chord stays
        // registered (the GUI dispatches it) but the terminal consumes it
        // inertly: no language flip, no fall-through to a text field.
        ShortcutAction::ToggleLanguage => true,
        ShortcutAction::TogglePrivacy => {
            // The masked addresses make the change self-evident; no note.
            state.privacy = !state.privacy;
            true
        }
        ShortcutAction::TogglePause => {
            // v0.9.85: the pause parks EVERYTHING — lifting it releases
            // every parked cadence at once (scan, environment, traffic).
            state.paused = !state.paused;
            if !state.paused {
                resume_all_cadences(&mut state.schedule);
            }
            true
        }
        ShortcutAction::RefreshData => {
            state.schedule.next_scan_at = Instant::now();
            true
        }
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

/// Copy the current screen's selected value (provider address, Find result,
/// SSH destination) to the system clipboard.
fn copy_selection_to_clipboard(state: &mut AppState) {
    let value = match state.screen {
        Screen::Dashboard | Screen::Details => {
            // v0.9.84: the selected row of the FOCUSED preset panel.
            let focus = state.focus.min(crate::dashboard::PANEL_ORDER.len() - 1);
            let group = crate::dashboard::PANEL_ORDER[focus];
            state
                .providers
                .iter()
                .filter(|provider| {
                    provider.region == group.region() && provider.group == group.provider_group()
                })
                .nth(state.sel[focus])
                .map(|provider| provider.host.clone())
        }
        Screen::Find => {
            let needle = state.find.query.to_lowercase();
            state
                .search_entries()
                .into_iter()
                .filter(|entry| {
                    sakura_netscope_core::search::kind_enabled(&state.find.kind_filter, entry.kind)
                        && sakura_netscope_core::search::entry_matches(entry, &needle)
                })
                .nth(state.find.selected)
                .map(|entry| entry.detail.clone())
        }
        Screen::Configs => state.configs.links.get(state.configs.selected).cloned(),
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
        let t = sakura_netscope_core::i18n::texts(language);
        let note = match sakura_netscope_core::platform::copy_text_to_clipboard(&value).await {
            Ok(()) => t.copy.to_string(),
            Err(error) => t.tui_note_clipboard.replace("{}", &error.to_string()),
        };
        let _ = tx.send(CoreMsg::SshNote(note));
    });
}

/// Paste clipboard text into the focused editable field (settings edit or
/// SSH prompt); the Find view keeps its own typed query and bracketed paste.
/// `SSH_PROMPT_ROW` marks the SSH quick-connect prompt as the target.
const SSH_PROMPT_ROW: usize = usize::MAX;

fn paste_into_focused_field(state: &mut AppState) {
    let target = if let Some((row, prompt, current)) = state.settings_nav.edit.clone() {
        Some((row, prompt, current))
    } else {
        state
            .ssh_state
            .prompt
            .clone()
            .map(|prompt| (SSH_PROMPT_ROW, String::new(), prompt))
    };
    let Some((row, _prompt, _current)) = target else {
        // No editable target: the deliberate no-op (Blueprint §9.4).
        return;
    };
    let tx = state.tx.clone();
    tokio::spawn(async move {
        match sakura_netscope_core::platform::read_text_from_clipboard().await {
            Ok(text) if !text.is_empty() => {
                let _ = tx.send(CoreMsg::PasteIntoField { row, text });
            }
            Ok(_) => {}
            Err(error) => {
                let _ = tx.send(CoreMsg::SshNote(format!("clipboard unavailable: {error}")));
            }
        }
    });
}

/// The stable page ids shared with the GUI destinations
/// record (§21.10 context preservation).
fn page_id_for_screen(screen: Screen) -> &'static str {
    match screen {
        Screen::Dashboard => "dashboard",
        Screen::Configs => "configs",
        Screen::Details => "details",
        Screen::Diagnostics => "diagnostics",
        Screen::Settings => "settings",
        Screen::Glossary => "glossary",
        Screen::Shortcuts => "shortcuts",
        Screen::About => "about",
        Screen::Find => "find",
        Screen::TrafficWatch => "traffic",
        Screen::SpeedTest => "speedtest",
        Screen::Ssh => "ssh",
        Screen::Mirrors => "mirrors",
        // v0.9.93: the product-lifecycle pages keep their own stable ids.
        Screen::Setup => "setup",
        Screen::Install => "install",
        Screen::Uninstall => "uninstall",
    }
}

fn screen_for_page_id(page_id: &str) -> Option<Screen> {
    Some(match page_id {
        "dashboard" => Screen::Dashboard,
        "configs" => Screen::Configs,
        "details" => Screen::Details,
        "diagnostics" => Screen::Diagnostics,
        "settings" => Screen::Settings,
        "glossary" => Screen::Glossary,
        "shortcuts" => Screen::Shortcuts,
        "about" => Screen::About,
        "find" => Screen::Find,
        "traffic" => Screen::TrafficWatch,
        "speedtest" => Screen::SpeedTest,
        "ssh" => Screen::Ssh,
        "mirrors" => Screen::Mirrors,
        "setup" => Screen::Setup,
        "install" => Screen::Install,
        "uninstall" => Screen::Uninstall,
        _ => return None,
    })
}

fn handle_dashboard_key(state: &mut AppState, key: TuiKey) -> Outcome {
    use crate::dashboard::DashboardAction;
    let Some(action) = crate::dashboard::dashboard_key_action(&key) else {
        return Outcome::Ignore;
    };
    match action {
        DashboardAction::Quit => {
            state.quit = true;
            Outcome::Redraw
        }
        DashboardAction::Focus => {
            // v0.9.84: the focus ring walks the FOUR preset panels in
            // island order (networks, then sites).
            state.focus = (state.focus + 1) % crate::dashboard::PANEL_ORDER.len();
            Outcome::Redraw
        }
        DashboardAction::SelectUp | DashboardAction::SelectDown => {
            move_selection(
                state,
                if action == DashboardAction::SelectUp {
                    -1
                } else {
                    1
                },
            );
            Outcome::Redraw
        }
        DashboardAction::Details => {
            state.screen = Screen::Details;
            Outcome::Redraw
        }
        DashboardAction::Pause => {
            // v0.9.85: the pause parks EVERYTHING — lifting it releases
            // every parked cadence at once (scan, environment, traffic).
            state.paused = !state.paused;
            if !state.paused {
                resume_all_cadences(&mut state.schedule);
            }
            Outcome::Redraw
        }
        DashboardAction::IntervalUp | DashboardAction::IntervalDown => {
            let delta = if action == DashboardAction::IntervalUp {
                1i64
            } else {
                -1
            };
            let next = (state.settings.interval_secs as i64 + delta).clamp(2, 60);
            state.settings.interval_secs = next as u64;
            state.save_settings();
            Outcome::Redraw
        }
        // v0.9.6: SpeedTest, Ssh, TrafficWatch, Mirrors, Diagnostics and
        // Settings no longer ride bare-letter dashboard aliases — the shared
        // registry chords (Ctrl+1…Ctrl+9 / Ctrl+Shift+D/G/S / Ctrl+,) own
        // every page destination, exactly like the GUI.
        DashboardAction::Privacy => {
            // The masked addresses make the change self-evident; no note.
            state.privacy = !state.privacy;
            Outcome::Redraw
        }
        // v0.9.84: the preset ring — `[` / `]` walk the focused panel's
        // prefixes; the switch persists through the shared catalog writer
        // (the GUI's own dropdown path) and asks for a fresh scan.
        DashboardAction::PrevPrefix | DashboardAction::NextPrefix => {
            let direction = if action == DashboardAction::PrevPrefix {
                -1isize
            } else {
                1isize
            };
            let focus = state.focus.min(crate::dashboard::PANEL_ORDER.len() - 1);
            let group = crate::dashboard::PANEL_ORDER[focus];
            let prefixes = state.target_catalog.prefixes(group).to_vec();
            if prefixes.len() > 1 {
                let current = state.target_catalog.selected_id(group).unwrap_or_default();
                let index = prefixes
                    .iter()
                    .position(|prefix| prefix.id == current)
                    .unwrap_or(0) as isize;
                let next = (index + direction).rem_euclid(prefixes.len() as isize) as usize;
                let prefix = prefixes[next].id.clone();
                state.apply_catalog_event(CatalogEvent::SelectPrefix { group, prefix });
            }
            Outcome::Redraw
        }
    }
}

/// v0.9.84: one selector traverses the four preset panels in island order —
/// the reference's `move_sel` grown from two regions to four groups. Moving
/// past the last row of a panel lands on the next panel's first row; the
/// wrap goes 0 → 1 → 2 → 3 → 0.
fn move_selection(state: &mut AppState, delta: i32) {
    use sakura_netscope_core::model::ProviderGroup;
    let counts: [usize; 4] = crate::dashboard::PANEL_ORDER.map(|group| {
        state
            .providers
            .iter()
            .filter(|provider| {
                provider.region == group.region()
                    && provider.group == group.provider_group()
                    && provider.group != ProviderGroup::Mirrors
            })
            .count()
    });
    let focus = state.focus.min(counts.len() - 1);
    let mut sel = state.sel[focus] as i32;
    sel += delta;
    if sel < 0 {
        // Up off the top: wrap to the PREVIOUS panel's last row.
        let previous = (focus + counts.len() - 1) % counts.len();
        state.focus = previous;
        state.sel[previous] = counts[previous].saturating_sub(1);
        state.scroll[previous] = counts[previous];
        return;
    }
    if sel as usize >= counts[focus] {
        // Down off the bottom: the NEXT panel's first row.
        let next = (focus + 1) % counts.len();
        state.focus = next;
        state.sel[next] = 0;
        state.scroll[next] = 0;
        return;
    }
    state.sel[focus] = sel as usize;
}

fn step_theme(state: &mut AppState, delta: i32) {
    let themes = sakura_netscope_core::theme::catalog::themes();
    let current = themes
        .iter()
        .position(|theme| theme.slug == state.settings.theme)
        .unwrap_or(0);
    let next = (current as i32 + delta).rem_euclid(themes.len() as i32) as usize;
    state.settings.theme = themes[next].slug.to_string();
    state.refresh_theme();
    state.save_settings();
    // v0.9.8: no theme-name echo on the footer — the colours change on
    // screen the moment the ring steps, and the Settings row shows the
    // name. The footer belongs to the shortcuts.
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
