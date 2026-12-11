use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use chrono::Local;
use dioxus::prelude::*;

use crate::{
    i18n::{Language, texts},
    model::{Provider, ScanSnapshot, Settings, TargetGroup, provider::default_providers},
    pages::page_alive_within,
    persistence::AppPaths,
    services::{
        self,
        cleaner::{CleanupItem, discover_cleanup_items, remove_cleanup_items_with_backup},
        collect_environment,
        configs::{self, ExtractedConfig},
        diagnostics::collect_diagnostics,
        environment::EnvironmentSnapshot,
        procmeta::{ProcessIdentity, process_identity},
        run_speed_test,
        scanner::scan_providers,
        sound::{self, SoundEvent},
        speedtest::{SpeedProgress, SpeedTestResult},
        ssh::{
            self, SshConnectRequest, SshHistoryEntry, SshRemoteInstall, SshServerStatus,
            SshSession, collect_ssh_overview, collect_ssh_sessions, public_keys_with_fingerprints,
        },
        system_mirrors::{self, SystemMirrorScan},
        traffic::collect_traffic,
        release_check::{ReleaseCheckOutcome, RemoteRelease},
        usage::{
            UsageLedger, sample_process_usage, usage_increments, usage_ledger_file, usage_session_accumulate,
        },
    },
    shortcuts::{ShortcutRequest, request_allowed_for_page},
    theme::{
        Appearance, catalog::themes,
        material::{MaterialStyle, MATERIAL_TRANSPARENCY_PERCENT, resolve_material},
        resolve_appearance_mode, resolve_theme,
    },
    ui::{
        components::{
            ActionButton, InstallDialog, Island, SakuraSelect, UpdateDialog, UpdateDialogPhase,
            UpdateSubject,
        },
        pages::*,
        petals::{PetalControl, PetalMotionMode, PetalPalette, PetalSurface, WaterfallKind},
        search::{FindingMenu, SearchKind, SearchTarget, build_search_entries},
        shell::{AppPage, ContentMidgroundLayer, Sidebar, WindowControlsIsland, WindowResizeHandles},
    },
};

/// v0.9.7 (Blueprint 4.2.0 §21.10): the optional initial page/Find context.
/// Interface switches are restarts now — a fresh start opens the home
/// dashboard — so these signals normally stay empty; they remain the
/// documented publication point for any future explicit deep-link entry.
/// Durable state (theme, appearance, language, settings) is reloaded through
/// the shared persistence
/// path by then.
pub static INITIAL_PAGE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
pub static INITIAL_FIND_QUERY: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Map a canonical page id onto its destination.
pub fn page_from_id(page_id: &str) -> Option<AppPage> {
    Some(match page_id {
        "dashboard" => AppPage::Dashboard,
        "configs" => AppPage::Configs,
        "mirrors" => AppPage::Mirrors,
        "speedtest" => AppPage::SpeedTest,
        "traffic" => AppPage::TrafficWatch,
        "ssh" => AppPage::SshControl,
        "diagnostics" => AppPage::Diagnostics,
        "settings" => AppPage::Settings,
        "glossary" => AppPage::Glossary,
        "shortcuts" => AppPage::Shortcuts,
        "about" => AppPage::About,
        "uninstall" => AppPage::Uninstall,
        _ => return None,
    })
}

/// The canonical page id of a destination (the same stable ids the TUI and
/// the launcher use).
#[allow(dead_code)]
pub fn page_id_of(page: AppPage) -> &'static str {
    match page {
        AppPage::Dashboard => "dashboard",
        AppPage::Configs => "configs",
        AppPage::Mirrors => "mirrors",
        AppPage::SpeedTest => "speedtest",
        AppPage::TrafficWatch => "traffic",
        AppPage::SshControl => "ssh",
        AppPage::Diagnostics => "diagnostics",
        AppPage::Settings => "settings",
        AppPage::Glossary => "glossary",
        AppPage::Shortcuts => "shortcuts",
        AppPage::About => "about",
        AppPage::Uninstall => "uninstall",
    }
}

/// v0.9.28: one event for every target-catalog mutation the pages can ask
/// for — the dashboard prefix selectors and the four manage islands speak
/// this (v0.9.30: the separate Settings country-preset picker is gone;
/// picking a preset is a SelectPrefix like any other). The app shell
/// applies the mutation, persists the catalog, rebuilds the provider list
/// and kicks a fresh scan, so a prefix switch repaints the islands
/// immediately.
#[derive(Clone, Debug)]
pub enum CatalogEvent {
    SelectPrefix { group: TargetGroup, prefix: String },
    AddPrefix { group: TargetGroup, name: String },
    RenamePrefix { group: TargetGroup, prefix: String, name: String },
    RemovePrefix { group: TargetGroup, prefix: String },
    AddItem { group: TargetGroup, prefix: String, name: String, host: String },
    UpdateItem { group: TargetGroup, prefix: String, item: String, name: String, host: String },
    RemoveItem { group: TargetGroup, prefix: String, item: String },
}

/// v0.9.72: resolves once the shared cancel flag flips to true — the
/// fetch loop races it against the in-flight request so Cancel takes
/// effect within a quarter second instead of after the current endpoint
/// (and the dropped request future stops the transfer).
async fn wait_for_cancel(flag: &AtomicBool) {
    loop {
        if flag.load(Ordering::Relaxed) {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
}

#[component]
pub fn App() -> Element {
    let paths = use_signal(AppPaths::discover);
    let desktop = dioxus::desktop::use_window();
    // v0.9.9: the window is created HIDDEN (main.rs `with_visible(false)`)
    // and revealed once the first themed frame is painted — the GTK window
    // used to flash white for ~250 ms before the WebView rendered the
    // canvas. `RevealWindow` (mounted in the rsx below) owns the reveal for
    // both startup roots.
    let mut settings = use_signal(|| {
        let paths = paths.read().clone();
        let _ = paths.write_provider_template();
        let _ = paths.write_speedtest_template();
        // First run honours the system locale (a Persian system starts in
        // Persian, with the bundled Persian font stack).
        let mut loaded = paths
            .load_settings()
            .unwrap_or_else(|_| Settings::default_for_system());
        loaded.validate();
        loaded
    });
    let mut config_preferences = use_signal(|| {
        let paths = AppPaths::discover();
        configs::initialize_preferences(
            &paths.configs_preferences_file(),
            &dirs::home_dir().unwrap_or_default(),
        )
        .unwrap_or_default()
    });
    let mut config_links = use_signal(Vec::<ExtractedConfig>::new);
    let mut configs_busy = use_signal(|| false);
    let mut configs_fetching = use_signal(|| false);
    let mut configs_status = use_signal(String::new);
    // v0.9.0 (master prompt Part 4/5): the Configs operation model — live
    // scan progress, last file results, last scan stats, per-run source
    // counts and the cooperative cancellation flag.
    let configs_progress = use_signal(configs::ScanProgress::default);
    let mut configs_files = use_signal(Vec::<configs::FileConversionResult>::new);
    let mut configs_scan_stats = use_signal(|| None::<configs::ScanStats>);
    let mut configs_sources_processed = use_signal(|| 0usize);
    let mut configs_sources_failed = use_signal(|| 0usize);
    // v0.9.72: how many endpoints the current fetch run covers — the
    // progress island's denominator.
    let mut configs_sources_total = use_signal(|| 0usize);
    // v0.9.72: the user's NPV passphrase list (persisted owner-only).
    let mut npv_passphrases = use_signal(|| {
        let paths = AppPaths::discover();
        paths.load_npv_passphrases().unwrap_or_default()
    });
    let configs_cancel_flag = use_signal(|| Arc::new(AtomicBool::new(false)));
    // v0.9.28: the target-prefix catalog is the GUI's source for the four
    // monitoring groups. `base_providers` keeps the providers.conf pipeline
    // alive for the MIRROR rows (and seeds the catalog on first run, so a
    // user's existing providers.conf edits for the four groups survive
    // into their prefixes).
    let base_providers = paths
        .read()
        .load_providers()
        .unwrap_or_else(|_| default_providers());
    let mut target_catalog = use_signal(|| paths.read().load_target_catalog(&base_providers));
    let mut providers = use_signal(|| target_catalog.read().providers(&base_providers));
    let mut snapshot = use_signal(ScanSnapshot::default);
    // v0.9.32: per-group sort selections for the Settings → Monitoring
    // manage islands (group key → sort id). It rides the app shell, not the
    // island component, so the choices survive page switches; "default"
    // (missing key) keeps the catalog's manual order.
    let manage_sorts =
        use_signal(std::collections::HashMap::<String, String>::new);
    let environment = use_signal(EnvironmentSnapshot::default);
    let environment_busy = use_signal(|| false);
    let traffic = use_signal(crate::model::TrafficSnapshot::default);
    let traffic_busy = use_signal(|| false);
    let mut speed_result = use_signal(|| None::<SpeedTestResult>);
    let mut speed_busy = use_signal(|| false);
    let mut speed_progress = use_signal(SpeedProgress::default);
    let mut speed_endpoint_mode = use_signal(|| "working".to_string());
    let speed_endpoints = use_signal(Vec::new);
    let system_mirror_scan = use_signal(SystemMirrorScan::default);
    let mut system_mirror_busy = use_signal(|| false);
    let ssh_overview = use_signal(SshServerStatus::default);
    let ssh_sessions = use_signal(Vec::<SshSession>::new);
    let ssh_history = use_signal(Vec::<SshHistoryEntry>::new);
    let ssh_keys = use_signal(Vec::new);
    let ssh_authorized = use_signal(Vec::new);
    let ssh_audit = use_signal(|| None::<ssh::SshAudit>);
    let mut diagnostics = use_signal(collect_diagnostics);
    let mut active_page = use_signal(|| {
        INITIAL_PAGE
            .get()
            .and_then(|page_id| page_from_id(page_id))
            .unwrap_or(AppPage::Dashboard)
    });
    // Inline error surfaces replace the old global banner: settings save
    // failures show inside Settings, speed-test failures inside Speed test.
    let mut settings_error = use_signal(String::new);
    let mut speed_error = use_signal(String::new);
    let mut ssh_connect_error = use_signal(String::new);
    let ssh_server_action_error = use_signal(String::new);
    // Traffic Watch auto-sampling pause (per-page toggle).
    let mut traffic_paused = use_signal(|| false);
    // v0.9.17: Traffic Watch usage measurement — the per-second session
    // sampler, its toggle, and the persisted ledger (lifetime totals plus
    // the last completed session) loaded from disk at startup.
    let mut usage_measuring = use_signal(|| false);
    let usage_session = use_signal(std::collections::HashMap::<String, u64>::new);
    let usage_last = use_signal(std::collections::HashMap::<String, u64>::new);
    let usage_lifetime = use_signal(std::collections::HashMap::<String, u64>::new);
    let usage_busy = use_signal(|| false);
    // v0.9.17: per-process identity (category + icon data URI) resolved
    // for the Traffic Watch rows; the core caches per name, so refreshes
    // only pay for names they have never seen.
    let proc_identity = use_signal(std::collections::HashMap::<String, ProcessIdentity>::new);
    // Page-scoped keyboard requests pushed by the global shortcut listener and
    // drained by whichever page is currently mounted.
    let shortcut_bus = use_context_provider(|| Signal::new(Vec::<ShortcutRequest>::new()));
    // Global Search-and-filter overlay (Ctrl+F, finding menu). A restored
    // Find query from a frontend handoff reopens with its text intact.
    let search_open = use_signal(|| INITIAL_FIND_QUERY.get().is_some());
    let search_query = use_signal(|| INITIAL_FIND_QUERY.get().cloned().unwrap_or_default());
    // v0.4.3: which search result kinds are switched on (empty = all). Lives
    // here so the choice survives closing and reopening the overlay.
    let search_kind_filter = use_signal(Vec::<SearchKind>::new);
    // v0.5.2: settings deep-link pushed by the Search overlay — the category
    // tab to open plus the `data-setting-id` row to scroll to.
    let settings_focus = use_signal(|| None::<(String, String)>);
    // v0.4.3: the desktop's light/dark preference, polled while the appearance
    // mode is "system" — the theme re-resolves from this signal live.
    let system_appearance = use_signal(crate::platform::system_preferred_appearance);
    // v0.9.40: the desktop's reduced-motion preference, read once at
    // startup — the falling-blossom midground downgrades its Normal
    // profile to the calmer Reduced one when the OS asks for less
    // motion (the app's own Appearance settings still speak louder: the
    // explicit reduced-motion override stops the emitter outright).
    let system_reduced_motion = use_signal(crate::platform::system_prefers_reduced_motion);
    // v0.4.3: Uninstall / cleanup state — discovered targets, busy flag and
    // the "N items removed" note shown after a run.
    let cleanup_items = use_signal(Vec::<CleanupItem>::new);
    let mut cleanup_busy = use_signal(|| false);
    let cleanup_removed = use_signal(String::new);
    // v0.9.80: the backup run's own result note ("N files moved to
    // Desktop") — a sibling of the removal note, cleared with it.
    let cleanup_backup_note = use_signal(String::new);
    // v0.5.3: Install flow state — the dialog lives on the About page; this
    // note feeds the "Installed to …" line and re-discovers cleanup targets
    // afterwards so the Uninstall page reflects what was just created.
    let install_note = use_signal(String::new);
    let mut install_busy = use_signal(|| false);
    // v0.9.63: self-update state — the plan discovered at startup (set only
    // when an OLDER installed copy exists) and the popup's phase. The check
    // rides a one-shot hook at mount: cheap (two folder scans plus two small
    // file reads), side-effect free, and silent when nothing is older.
    let mut update_plan = use_signal(|| None::<services::updater::UpdatePlan>);
    let mut update_dialog = use_signal(UpdateDialogPhase::default);
    // v0.9.70: the update center's own state — the three-face About button's
    // inputs (is ANYTHING installed? does a REMOTE release wait, found by an
    // earlier check and declined?) and the subject the center's subject-
    // bearing phases render. v0.9.71: the GitHub check now ALSO runs at
    // startup — but ONLY on the install dialog's own schedule (the
    // "Keep updated" dropdown: 1/3/5/7 days or never; v1.1.1 ships it at
    // DAILY, so the what's-new popup can actually appear); with the
    // interval off the manual Installed-button click stays the only
    // thing that asks, exactly as the v0.9.70 report flowed.
    let installed_present = use_signal(|| false);
    let mut remote_release = use_signal(|| None::<RemoteRelease>);
    let mut update_subject = use_signal(|| None::<UpdateSubject>);
    use_hook(move || {
        let mut installed_present = installed_present;
        let mut update_plan = update_plan;
        let mut update_dialog = update_dialog;
        let mut update_subject = update_subject;
        // v0.9.71: the scheduled check's own handles — the settings signal
        // (the interval + the last-checked stamp) and the signal setter for
        // the stamp a completed check writes back.
        let mut settings_signal = settings;
        let mut remote_release = remote_release;
        spawn(async move {
            // v0.9.70: does ANY install of this product exist? The About
            // button's resting face depends on it (Install vs Installed).
            let installed = tokio::task::spawn_blocking(services::updater::is_installed)
                .await
                .unwrap_or(false);
            installed_present.set(installed);
            // v0.9.63: is an OLDER copy installed than this running build?
            // The startup popup still offers exactly that plan.
            let discovered = tokio::task::spawn_blocking(services::updater::find_update_plan)
                .await
                .ok()
                .flatten();
            if let Some(plan) = discovered {
                update_plan.set(Some(plan.clone()));
                update_subject.set(Some(UpdateSubject::Local(plan)));
                update_dialog.set(UpdateDialogPhase::Offer);
            }
            // ── v0.9.71: the SCHEDULED check ────────────────────────────
            // The report's own schedule («بعد این میاد بر اساس گذینه ی
            // انتخوابی خودکار برای اپدیت میگرده مثلا بعد ۳ روز میبینه
            // اپدیت هست یا نه»): when the user picked an interval in the
            // install dialog and enough days passed since the last stored
            // check, ask GitHub quietly. A found release becomes the same
            // clickable "an update is available" popup the manual check
            // opens; every other answer stays SILENT (the popup is for
            // news, not for "you are up to date").
            let interval_days = settings_signal.read().update_check_interval_days;
            if interval_days > 0 {
                let now = chrono::Utc::now().timestamp();
                let last_checked = settings_signal.read().update_last_checked_unix;
                let due = now.saturating_sub(last_checked.max(0))
                    >= (interval_days as i64) * 86_400;
                if due {
                    let outcome = services::release_check::check_latest_release().await;
                    if let Ok(answer) = outcome {
                        // An ANSWERED check writes its stamp — a network
                        // failure leaves it alone, so the next launch
                        // retries instead of silently skipping a day.
                        let mut next = settings_signal.read().clone();
                        next.update_last_checked_unix = now;
                        let to_save = next.clone();
                        let _ = tokio::task::spawn_blocking(move || {
                            crate::persistence::AppPaths::discover().save_settings(&to_save)
                        })
                        .await;
                        settings_signal.set(next);
                        if let ReleaseCheckOutcome::Available(release) = answer {
                            let version = release.version.clone();
                            let plan = tokio::task::spawn_blocking(move || {
                                services::updater::remote_update_plan(&version)
                            })
                            .await
                            .unwrap_or_else(|_| {
                                services::updater::remote_update_plan(&release.version)
                            });
                            remote_release.set(Some(release.clone()));
                            // v0.9.77: found news speaks — the theme's own
                            // software-update-available event, gated by the
                            // completion switch (rare by design: only a
                            // scheduled check that actually found a newer
                            // release sounds here).
                            sound::play(
                                SoundEvent::UpdateAvailable,
                                &settings_signal.read(),
                            );
                            update_subject.set(Some(UpdateSubject::Remote(release, plan)));
                            // The popup claims the stage only when nothing
                            // else already has it (the local startup offer
                            // above) — otherwise the release simply waits,
                            // and the About button wears its Update face.
                            if *update_dialog.read() == UpdateDialogPhase::Hidden {
                                update_dialog.set(UpdateDialogPhase::Available);
                            }
                        }
                    }
                }
            }
        });
    });
    // Cooperative cancel flag for a running speed test (Esc on the Speed test page).
    let speed_cancel = Arc::new(AtomicBool::new(false));
    // The run handler owns its own handle; the shortcut listener keeps another.
    let speed_cancel_token = speed_cancel.clone();

    // v0.9.45: the per-group UNFREEZE overrides for the global monitor
    // pause (a field report: "pressing Ctrl+Space or the pause button flips
    // all four islands to paused; but if you flip one paused island back
    // to scanning and then take the dashboard out of pause, it bugs out
    // and NO island follows the pause button any more"). The four slots
    // mirror the four scan-group flags — [global providers, inside
    // providers, global sites, inside sites]. While the monitor is
    // paused, a slot set true lets THAT ONE island scan again; the SAVED
    // group flags are never touched (the v0.9.32 resume used to lift the
    // global pause by zeroing the other three groups' saved flags —
    // stranding them "paused" for good), so the next pause/unpause cycle
    // restores every island's own choice and all four follow the
    // button again. Every global toggle (the button or Ctrl+Space,
    // pausing or resuming) clears the slots.
    let unfrozen_groups = use_signal(|| [false, false, false, false]);
    // The scheduler's own copy — read inside the loop like the snapshot
    // and settings it already follows.
    let unfrozen_groups_for_scheduler = unfrozen_groups;

    // v0.9.61: the tab-away parking clock. Every tick the scheduler marks the
    // ACTIVE page as just-seen; a page stays "alive" for
    // PAGE_PARK_GRACE_SECS (30 s) after the LAST tick it was active in — the
    // user's report: "only the tab I'm on should work; when the tab is left,
    // start a 30-second timer and then switch that previous tab off". A quick
    // flip back inside the window simply re-marks it and its cadence never
    // visibly stops. The user-owned background jobs the report carved out —
    // a started SSH server action, a running speed test, a usage-measurement
    // session — are never touched by this clock (they run in spawned tasks,
    // not on this cadence).
    let page_seen = use_signal(std::collections::HashMap::<AppPage, Instant>::new);
    let mut page_seen_for_scheduler = page_seen;

    // The scheduler owns timing; probes and environment collection stay outside render callbacks.
    // Only one scan can run at once, and the scan worker uses a bounded semaphore.
    use_future(move || async move {
        let mut first_scan = true;
        let mut first_environment = true;
        let mut first_traffic = true;
        let mut last_scan = Instant::now();
        let mut last_environment = Instant::now();
        let mut last_traffic = Instant::now();
        loop {
            // v0.9.61: mark the ACTIVE page as seen this tick — the parking
            // clock for every OTHER page keeps running down from its own
            // last-seen instant.
            let active_now = *active_page.read();
            page_seen_for_scheduler
                .write()
                .insert(active_now, Instant::now());
            // A page's automatic work runs while the page itself is alive:
            // active now, or left within the 30-second grace. The scans feed
            // the Dashboard islands AND the Mirrors page rows; the
            // environment lookups feed the Dashboard island and the Traffic
            // Watch tunnel detection.
            let now = Instant::now();
            let alive = |page: AppPage| {
                page_alive_within(page_seen_for_scheduler.read().get(&page).copied(), now)
            };
            let scans_have_a_viewer = alive(AppPage::Dashboard) || alive(AppPage::Mirrors);
            let environment_has_a_viewer =
                alive(AppPage::Dashboard) || alive(AppPage::TrafficWatch);
            let current = snapshot.read().clone();
            let interval = settings.read().interval_secs.clamp(2, 60);
            let ip_interval = settings.read().ip_refresh_interval_secs.clamp(10, 600);
            let scan_due = first_scan || last_scan.elapsed() >= Duration::from_secs(interval);
            // v0.9.45: the scheduler honours the per-group unfreeze — while
            // the monitor is paused, an unfrozen island keeps its cadence
            // (scanning ONLY its own providers through the effective flags
            // below); with every slot clear the pause gates the cadence
            // exactly as before.
            let unfrozen_now = *unfrozen_groups_for_scheduler.read();
            let scan_flags = effective_scan_flags(
                &settings.read().clone(),
                current.paused,
                &unfrozen_now,
            );
            let scan_allowed = scan_flags.iter().any(|&on| on);
            if scan_due && scan_allowed && !current.is_running && scans_have_a_viewer {
                first_scan = false;
                last_scan = Instant::now();
                start_scan(settings, providers, snapshot, false, false, scan_flags);
            }
            if (first_environment || last_environment.elapsed() >= Duration::from_secs(ip_interval))
                && environment_has_a_viewer
            {
                first_environment = false;
                last_environment = Instant::now();
                if !*environment_busy.read() {
                    let mut env_signal = environment;
                    let mut busy = environment_busy;
                    let config = settings.read().clone();
                    busy.set(true);
                    spawn(async move {
                        env_signal.set(collect_environment(&config).await);
                        busy.set(false);
                    });
                }
            }
            // Traffic Watch fills itself: once when the page is first opened,
            // then every 15 seconds while it stays open — unless the user
            // paused the auto-refresh from the page header. v0.9.17: while a
            // usage measurement runs, the connection inventory refreshes
            // every 5 seconds so newly talking processes appear quickly.
            let traffic_page_active = alive(AppPage::TrafficWatch);
            let traffic_cadence = if *usage_measuring.read() { 5 } else { 15 };
            let traffic_due =
                first_traffic || last_traffic.elapsed() >= Duration::from_secs(traffic_cadence);
            if traffic_page_active
                && traffic_due
                && !*traffic_busy.read()
                && !*traffic_paused.read()
            {
                first_traffic = false;
                last_traffic = Instant::now();
                refresh_traffic_with_identity(
                    settings,
                    environment,
                    traffic,
                    traffic_busy,
                    proc_identity,
                );
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    });

    // v0.9.17: load the persisted Traffic Watch usage ledger (lifetime
    // totals + the last completed session) so the details dialog knows
    // history from the very first render.
    {
        let mut last_signal = usage_last;
        let mut lifetime_signal = usage_lifetime;
        use_future(move || async move {
            let ledger = tokio::task::spawn_blocking(|| UsageLedger::load(&usage_ledger_file()))
                .await
                .unwrap_or_default();
            lifetime_signal.set(ledger.lifetime);
            last_signal.set(ledger.last_session);
        });
    }

    // One initial metadata read; further SSH refreshes are explicitly user-triggered.
    use_future(move || async move {
        refresh_ssh(
            paths,
            settings,
            ssh_overview,
            ssh_sessions,
            ssh_history,
            ssh_keys,
            ssh_authorized,
        );
    });

    // v0.4.3: pre-populate the Current-mirrors island without any probing —
    // the distro identity (exact name + arch) and every configured update
    // mirror arrive as WAIT rows the moment the app starts, so the heading
    // names the distro from the first paint and the Test button has something
    // to upgrade. Pure file reads, parked on the blocking pool.
    {
        let mut target = system_mirror_scan;
        use_future(move || async move {
            if target.read().scanned_at.is_some() {
                return;
            }
            let scan = tokio::task::spawn_blocking(system_mirrors::discovery_only_scan)
                .await
                .unwrap_or_default();
            // A user-triggered probe may have won the race; never clobber it.
            if target.read().scanned_at.is_none() {
                target.set(scan);
            }
        });
    }

    // v0.4.3: while the appearance mode is "system", re-read the desktop's
    // light/dark preference every ~10 s so a theme flip in GNOME/KDE flips the
    // app with it. Explicit dark/light modes skip the polling entirely.
    {
        let mut appearance_signal = system_appearance;
        use_future(move || async move {
            loop {
                let mode = settings.read().appearance.clone();
                if mode == "system" {
                    let detected =
                        tokio::task::spawn_blocking(crate::platform::system_preferred_appearance)
                            .await
                            .unwrap_or(Appearance::Dark);
                    if *appearance_signal.read() != detected {
                        appearance_signal.set(detected);
                    }
                }
                tokio::time::sleep(Duration::from_secs(10)).await;
            }
        });
    }

    // v0.9.12: the window icon is ONE fixed image (assets/icon.png, set once
    // in main()) — it no longer follows the resolved light/dark mode, so the
    // live appearance-swapping effect is gone together with the retired
    // light/dark pair.

    // v0.4.3: discover the uninstaller cleanup targets once at startup; the
    // Uninstall page re-triggers this after every cleaning run.
    {
        let mut items = cleanup_items;
        use_future(move || async move {
            let discovered = tokio::task::spawn_blocking(discover_cleanup_items)
                .await
                .unwrap_or_default();
            items.set(discovered);
        });
    }

    let current_theme = settings.read().theme.clone();
    // v0.4.3: "system" resolves against the (polled) desktop preference, so
    // the whole theme re-renders live when the desktop flips light/dark.
    let current_appearance =
        resolve_appearance_mode(&settings.read().appearance, *system_appearance.read());
    let token = resolve_theme(&current_theme, current_appearance);

    let current_settings = settings.read().clone();
    // v0.9.49: the MATERIAL layer — resolved from the SAME theme tokens,
    // the appearance and the selected material style, by the ONE shared
    // core resolver (never per page, never per component). v0.9.54: the
    // v0.9.49 Transparency slider retired with its setting (a field
    // report: "remove the transparency slider from the settings and
    // just apply 50% on both Aqua and Aero"), so both Aero and Aqua
    // resolve at the engine's FIXED 50%
    // (MATERIAL_TRANSPARENCY_PERCENT) — half glass, half enamel, one
    // shipped answer. The block appends the material's CSS custom
    // properties to the root style AFTER the theme's own
    // declarations — Aero's translucent and Aqua's enamel overrides of
    // --island/--elevated/--input/--hover/--selected therefore win the
    // cascade while every other token stays the theme's — and the root
    // div below carries the canonical `data-material` attribute every
    // material rule in main.css keys off. Default resolves to an empty
    // block: the historical Sakura surfaces ARE the material.
    let material = resolve_material(
        &token,
        current_appearance,
        MaterialStyle::from_str(&current_settings.material_style),
        MATERIAL_TRANSPARENCY_PERCENT,
    );
    let material_slug = material.style.as_str();
    let lang = Language::from_code(&current_settings.language);
    let t = *texts(lang);
    let direction = lang.dir();
    let font_family = lang.font_stack(&current_settings.font_family);
    let font_scale = current_settings.font_size as f32 / 13.0;
    let line_height_scale = current_settings.line_height / 1.45;
    // v0.5.2: theme-aware overlay scrim and card shadow. The old scrim mixed
    // the palette's decorative trunk colour over the page, which read as a
    // white haze in dark themes; now the scrim follows the appearance — dark
    // over dark, light over light — and sits at a higher opacity with a
    // stronger blur so the page behind the card fades away instead of
    // showing through.
    let (overlay_scrim, card_shadow) = match current_appearance {
        Appearance::Dark => ("rgba(10, 9, 14, 0.76)", "rgba(5, 4, 9, 0.55)"),
        Appearance::Light => ("rgba(244, 243, 248, 0.76)", "rgba(56, 52, 68, 0.38)"),
    };
    let theme_style = format!(
        "--canvas:{};--island:{};--elevated:{};--input:{};--hover:{};--selected:{};--text:{};--text-dim:{};--primary:{};--secondary:{};--label:{};--ok:{};--warn:{};--error:{};--muted:{};--trunk:{};--border:{};--border-dim:{};--window-chrome-bg:{};--window-chrome-text:{};--window-chrome-border:{};--ui-scale:{};--font-family:{};--font-scale:{};--line-height-scale:{};--color-scheme:{};--button-text:{};--overlay-scrim:{};--card-shadow:{};",
        token.canvas,
        token.island,
        token.elevated,
        token.input,
        token.hover,
        token.selected,
        token.text,
        token.text_dim,
        token.primary,
        token.secondary,
        token.label,
        token.ok,
        token.warn,
        token.error,
        token.muted,
        token.trunk,
        token.border,
        token.border_dim,
        token.window_chrome_background,
        token.window_chrome_text,
        token.window_chrome_border,
        current_settings.ui_scale,
        font_family,
        font_scale,
        line_height_scale,
        current_appearance.as_str(),
        token.button_text,
        overlay_scrim,
        card_shadow,
    );
    let theme_style = format!("{theme_style}{}", material.css_vars);

    // v0.9.34: the Sakura chrome is ALWAYS the built-in one — the
    // native-title preference and its Settings rows are retired. On the
    // platforms that can host the borderless chrome (Linux, Windows) the
    // window is borderless with the built-in sakura controls for good;
    // everywhere else the native frame is the only mode (see
    // Settings::validate, which forces the same policy onto every loaded
    // or saved config).
    let borderless_window = crate::platform::custom_window_controls_supported();
    let save_failed_label = texts(Language::from_code(&settings.read().language)).save_failed;
    let current_save_label = save_failed_label;
    let environment_for_save = environment;
    let environment_busy_for_save = environment_busy;
    let system_appearance_for_save = system_appearance;
    let on_save = move |mut next: Settings| {
        // v0.4.3: remember the proxy-related fields from the pre-save state —
        // a change in either re-collects the Network environment immediately,
        // so the dashboard rows reflect the new proxy without waiting for the
        // next ip_refresh_interval tick (the "environment can't read it" lag).
        let previous_proxy = settings.read().proxy_url.clone();
        let previous_proxy_flag = settings.read().use_proxy_for_tests;
        let previous_appearance = settings.read().appearance.clone();
        next.validate();
        // v0.9.81: the default proxy prefix OWNS `proxy_url` in the GUI —
        // every save mirrors the highlighted chip's endpoint into the one
        // field the dashboard's NetScope-proxy rows, the monitoring tests
        // and the speed-test proxy all read (no prefix = nothing to mirror).
        next.apply_default_proxy_prefix();
        // v0.9.29: the in-memory settings apply FIRST and UNCONDITIONALLY.
        // The dashboard's scan-group pause pills must flip to "paused" the
        // instant they are clicked — the old Ok-only path left every island
        // stuck on "scanning" whenever the disk write failed, with the error
        // note buried on the Settings page. The write below is best-effort;
        // a failure now only raises the note (and the next successful save
        // persists the change).
        // v0.9.34: no set_decorations anymore — the chrome is always the
        // built-in borderless one on supported platforms (the decorations
        // are decided once at startup in main.rs), so a save has no window
        // mode left to flip.
        settings.set(next.clone());
        let proxy_changed = previous_proxy != next.proxy_url
            || previous_proxy_flag != next.use_proxy_for_tests;
        let switched_to_system =
            previous_appearance != "system" && next.appearance == "system";
        if proxy_changed && !*environment_busy_for_save.read() {
            let mut env_signal = environment_for_save;
            let mut busy = environment_busy_for_save;
            let config = next.clone();
            busy.set(true);
            spawn(async move {
                env_signal.set(collect_environment(&config).await);
                busy.set(false);
            });
        }
        if switched_to_system {
            // Re-read the desktop preference right away instead of
            // waiting for the next 10 s poll tick.
            let mut appearance_signal = system_appearance_for_save;
            spawn(async move {
                let detected = tokio::task::spawn_blocking(
                    crate::platform::system_preferred_appearance,
                )
                .await
                .unwrap_or(Appearance::Dark);
                appearance_signal.set(detected);
            });
        }
        match paths.read().save_settings(&next) {
            Ok(()) => settings_error.set(String::new()),
            Err(error) => settings_error.set(format!("{}: {error}", current_save_label)),
        }
    };

    // v0.9.28: the ONE catalog mutation path — every prefix/item action from
    // the dashboard and Settings lands here. Mutations apply on a clone,
    // persist immediately (atomic JSON write), rebuild the provider list
    // and start a fresh scan so the islands repaint with the new set
    // without waiting for the scheduler tick.
    let on_catalog = move |event: CatalogEvent| {
        let mut catalog = target_catalog.read().clone();
        match event {
            CatalogEvent::SelectPrefix { group, prefix } => {
                catalog.set_selected(group, &prefix);
            }
            CatalogEvent::AddPrefix { group, name } => {
                // The fresh prefix becomes the active one right away — the
                // manage island and the island above switch to it, ready
                // for its first items.
                if let Some(id) = catalog.add_prefix(group, &name) {
                    catalog.set_selected(group, &id);
                }
            }
            CatalogEvent::RenamePrefix { group, prefix, name } => {
                let _ = catalog.rename_prefix(group, &prefix, &name);
            }
            CatalogEvent::RemovePrefix { group, prefix } => {
                let _ = catalog.remove_prefix(group, &prefix);
            }
            CatalogEvent::AddItem {
                group,
                prefix,
                name,
                host,
            } => {
                let _ = catalog.add_item(group, &prefix, &name, &host);
            }
            CatalogEvent::UpdateItem {
                group,
                prefix,
                item,
                name,
                host,
            } => {
                let _ = catalog.update_item(group, &prefix, &item, &name, &host);
            }
            CatalogEvent::RemoveItem { group, prefix, item } => {
                let _ = catalog.remove_item(group, &prefix, &item);
            }
        }
        let _ = paths.read().save_target_catalog(&catalog);
        providers.set(catalog.providers(&base_providers));
        target_catalog.set(catalog);
        // A prefix switch swaps the whole target set — probe the new rows
        // right away instead of waiting for the next interval. v0.9.45:
        // while the monitor is paused, the scan carries the EFFECTIVE
        // flags (an unfrozen island's prefix switch rescans that island;
        // with every slot clear start_scan's own pause gate holds exactly
        // as before).
        let scan_flags = effective_scan_flags(
            &settings.read().clone(),
            snapshot.read().paused,
            &unfrozen_groups.read(),
        );
        start_scan(settings, providers, snapshot, false, false, scan_flags);
    };

    // v0.4.3→v0.9.80: run the uninstaller over the selected cleanup items
    // (with the backup switch — the app's own files CUT to the Desktop
    // instead of deleted), then re-discover the list and surface the
    // "N items removed" / "N files moved to Desktop" notes.
    let on_clean_uninstall = move |(ids, backup): (Vec<String>, bool)| {
        if *cleanup_busy.read() || ids.is_empty() {
            return;
        }
        cleanup_busy.set(true);
        let mut items = cleanup_items;
        let mut busy = cleanup_busy;
        let mut removed = cleanup_removed;
        let mut backup_note = cleanup_backup_note;
        let texts_now = *texts(Language::from_code(&settings.read().language));
        spawn(async move {
            let (removed_ids, backed_up) =
                remove_cleanup_items_with_backup(&ids, backup).await;
            let count = removed_ids.len();
            removed.set(if count > 0 {
                texts_now.uninstalled_count(count)
            } else {
                String::new()
            });
            backup_note.set(if backed_up.is_empty() {
                String::new()
            } else {
                texts_now.uninstall_backup_note(backed_up.len())
            });
            let discovered = tokio::task::spawn_blocking(discover_cleanup_items)
                .await
                .unwrap_or_default();
            items.set(discovered);
            busy.set(false);
        });
    };

    // v0.5.3: Install flow. The About page collects the user's checkbox
    // choices (v0.9.71: through the shared InstallDialog — including the
    // picked CUSTOM folder and the tidy-up); this handler runs them
    // best-effort (copy AppImage → the chosen folder, .desktop entry,
    // desktop shortcut, PATH command, and the RUNNING original to the
    // trash after a fresh copy) and re-discovers the cleanup list so the
    // Uninstall page can reverse exactly what was created.
    let on_install_app = move |options: crate::platform::desktop_entry::InstallOptions| {
        if *install_busy.read() {
            return;
        }
        install_busy.set(true);
        let mut note = install_note;
        let mut busy = install_busy;
        let mut items = cleanup_items;
        let mut installed_flag = installed_present;
        let texts_now = *texts(Language::from_code(&settings.read().language));
        spawn(async move {
            let outcome = tokio::task::spawn_blocking(move || {
                crate::platform::desktop_entry::perform_install(options)
            })
            .await
            .unwrap_or_default();
            // v0.9.71: a Done run CREATED something on disk — the About
            // button flips to its Installed face even when everything
            // landed in a CUSTOM folder the disk re-read cannot see; the
            // re-read stays for the NothingSelected / NeedsAppImage runs.
            let created_something = matches!(
                &outcome,
                crate::platform::desktop_entry::InstallOutcome::Done { .. }
            );
            note.set(match outcome {
                crate::platform::desktop_entry::InstallOutcome::Done {
                    path,
                    trashed_original,
                } => texts_now.install_done_note(&path, trashed_original.is_some()),
                crate::platform::desktop_entry::InstallOutcome::NothingSelected => {
                    texts_now.install_nothing_selected.to_string()
                }
                crate::platform::desktop_entry::InstallOutcome::NeedsAppImage => {
                    texts_now.install_needs_appimage.to_string()
                }
            });
            let discovered = tokio::task::spawn_blocking(discover_cleanup_items)
                .await
                .unwrap_or_default();
            items.set(discovered);
            // v0.9.70: a successful install flips the About button to its
            // Installed face ("وقتی نصب کرد میشه installed") — the state is
            // re-read from the disk, so a failed run never fakes it.
            let installed_now = if created_something {
                true
            } else {
                tokio::task::spawn_blocking(services::updater::is_installed)
                    .await
                    .unwrap_or(true)
            };
            installed_flag.set(installed_now);
            busy.set(false);
        });
    };

    // v0.9.71: the install dialog's scheduled-check dropdown — the choice
    // persists IMMEDIATELY (the report's flow: «بعد این میاد بر اساس گذینه
    // ی انتخوابی خودکار برای اپدیت میگرده»), so the very next launch reads
    // the new schedule. Mirrors on_save's core without its proxy/environment
    // side effects, which a schedule choice can never trigger.
    let on_set_update_interval = {
        let mut settings = settings;
        let paths = paths;
        move |days: u64| {
            let mut next = settings.read().clone();
            if next.update_check_interval_days == days {
                return;
            }
            next.update_check_interval_days = days;
            next.validate();
            settings.set(next.clone());
            let _ = paths.read().save_settings(&next);
        }
    };

    // v0.9.63→v0.9.70: the update center's one ACCEPT, routed by the subject
    // that waits. A LOCAL plan runs the v0.9.63 flow (Busy → perform →
    // done/failed). A REMOTE release runs the v0.9.70 flow: the asset
    // downloads (byte progress into the phase), then the downloaded file
    // installs through `perform_update_from` — the SAME destination/trash/
    // entry/shortcut/wrapper contract as the local update, with the
    // downloaded AppImage as the source.
    let on_update_accept = move |_| {
        let phase_now = update_dialog.read().clone();
        if phase_now.busy() {
            return;
        }
        let local_plan = update_plan.read().clone();
        let release_now = remote_release.read().clone();
        let texts_now = *texts(Language::from_code(&settings.read().language));
        let mut dialog = update_dialog;

        if let Some(plan) = local_plan {
            // ── the local offer ✓ (v0.9.63, unchanged) ─────────────────
            dialog.set(UpdateDialogPhase::Busy);
            let old_version = plan.old_version.clone();
            let new_version = plan.new_version.clone();
            // v0.9.77: the landed update speaks — completion sound +
            // optional notify-send (its own event id: complete-copy).
            let sound_settings = settings.read().clone();
            spawn(async move {
                let outcome = tokio::task::spawn_blocking(move || {
                    services::updater::perform_update(&plan)
                })
                .await
                .unwrap_or_else(|error| Err(format!("the update task failed: {error}")));
                // v0.9.64: the done note REPORTS every integration the run
                // refreshed — the entry, the desktop shortcut, the PATH
                // command — so the popup says in words exactly what the flow
                // really touched.
                if outcome.is_ok() {
                    sound::announce_done(
                        SoundEvent::UpdateInstalled,
                        texts_now.sound_notify_summary,
                        texts_now.sound_notify_update,
                        &sound_settings,
                    );
                }
                dialog.set(match outcome {
                    Ok(report) => UpdateDialogPhase::Done(texts_now.update_done_note(
                        &old_version,
                        &new_version,
                        &report.new_path.display().to_string(),
                        report.shortcut_refreshed,
                        report.path_command_refreshed,
                        report.source_trashed,
                    )),
                    Err(message) => UpdateDialogPhase::Failed(format!(
                        "{} {}",
                        texts_now.update_failed, message
                    )),
                });
            });
        } else if let Some(release) = release_now {
            // ── the remote headline click / remote offer ✓ (v0.9.70) ────
            let plan = services::updater::remote_update_plan(&release.version);
            dialog.set(UpdateDialogPhase::Downloading {
                received: 0,
                total: release.asset_size,
            });
            let old_version = plan.old_version.clone();
            let new_version = plan.new_version.clone();
            // v0.9.77: same finisher as the local arm — the installed
            // update speaks.
            let sound_settings = settings.read().clone();
            spawn(async move {
                let mut progress_dialog = dialog;
                let downloaded = services::release_check::download_release_asset(
                    &release,
                    move |received, total| {
                        progress_dialog.set(UpdateDialogPhase::Downloading { received, total });
                    },
                )
                .await;
                match downloaded {
                    Ok(path) => {
                        dialog.set(UpdateDialogPhase::Installing);
                        let install_plan = plan;
                        let outcome = tokio::task::spawn_blocking(move || {
                            let outcome =
                                services::updater::perform_update_from(&path, &install_plan);
                            // The temp download is disposable either way —
                            // its bytes already live at the destination (or
                            // the failure note tells the story).
                            let _ = std::fs::remove_file(&path);
                            outcome
                        })
                        .await
                        .unwrap_or_else(|error| Err(format!("the update task failed: {error}")));
                        if outcome.is_ok() {
                            sound::announce_done(
                                SoundEvent::UpdateInstalled,
                                texts_now.sound_notify_summary,
                                texts_now.sound_notify_update,
                                &sound_settings,
                            );
                        }
                        dialog.set(match outcome {
                            Ok(report) => UpdateDialogPhase::Done(texts_now.update_done_note(
                                &old_version,
                                &new_version,
                                &report.new_path.display().to_string(),
                                report.shortcut_refreshed,
                                report.path_command_refreshed,
                                // v0.9.74: the remote flow's source is the
                                // disposable temp download — the running
                                // copy was already handled as an older copy
                                // by the walk, so this stays false here.
                                report.source_trashed,
                            )),
                            Err(message) => UpdateDialogPhase::Failed(format!(
                                "{} {}",
                                texts_now.update_check_failed, message
                            )),
                        });
                    }
                    Err(message) => {
                        dialog.set(UpdateDialogPhase::Failed(format!(
                            "{} {}",
                            texts_now.update_check_failed, message
                        )));
                    }
                }
            });
        }
    };
    let on_update_dismiss = move |_| {
        // v0.9.63: ✗ hides the offer for THIS session — the next launch
        // checks again. v0.9.70: the DECLINED subject stays, so the About
        // button keeps its Update face as the way back in; closing AFTER a
        // finished run clears the spent subject so the button returns to
        // its resting face.
        if matches!(*update_dialog.read(), UpdateDialogPhase::Done(_)) {
            update_plan.set(None);
            remote_release.set(None);
            update_subject.set(None);
        }
        update_dialog.set(UpdateDialogPhase::Hidden);
    };

    // v0.9.70: the About button's Installed face — the GitHub check. The
    // dialog spins its blossom while the request flies; the answer becomes
    // the clickable "an update is available" view, the honest no-release
    // note, the up-to-date note, or the failure note. A check cancelled by
    // dismissing the spinner never pops anything open afterwards.
    let on_about_check = move |_| {
        if *update_dialog.read() != UpdateDialogPhase::Hidden {
            return;
        }
        update_dialog.set(UpdateDialogPhase::Checking);
        let mut dialog = update_dialog;
        let mut release_signal = remote_release;
        let mut subject_signal = update_subject;
        let texts_now = *texts(Language::from_code(&settings.read().language));
        spawn(async move {
            let outcome = services::release_check::check_latest_release().await;
            // A dismissed spinner cancels the application of the result.
            if *dialog.read() != UpdateDialogPhase::Checking {
                return;
            }
            match outcome {
                Ok(ReleaseCheckOutcome::Available(release)) => {
                    let version = release.version.clone();
                    let plan = tokio::task::spawn_blocking(move || {
                        services::updater::remote_update_plan(&version)
                    })
                    .await
                    .unwrap_or_else(|_| {
                        // The disk scan itself failed — fall back to the
                        // fresh-install plan shape (is_installed was true,
                        // so SOME install exists; the fallback lands the
                        // update in ~/Applications honestly).
                        services::updater::remote_update_plan(&release.version)
                    });
                    release_signal.set(Some(release.clone()));
                    subject_signal.set(Some(UpdateSubject::Remote(release, plan)));
                    dialog.set(UpdateDialogPhase::Available);
                }
                Ok(ReleaseCheckOutcome::UpToDate) => {
                    dialog.set(UpdateDialogPhase::Done(
                        texts_now.update_check_uptodate.to_string(),
                    ));
                }
                Ok(ReleaseCheckOutcome::NoReleases) => {
                    dialog.set(UpdateDialogPhase::Done(
                        texts_now.update_check_no_releases.to_string(),
                    ));
                }
                Err(message) => {
                    dialog.set(UpdateDialogPhase::Failed(format!(
                        "{} {}",
                        texts_now.update_check_failed, message
                    )));
                }
            }
        });
    };

    // v0.9.70: the About button's Update face — the way back in. Whichever
    // update waits (the startup plan the user declined, or the release a
    // check found and the user deferred) re-opens the SAME offer: the
    // question, the what-changes summary and the patch list, then ✓/✗.
    let on_open_update = move |_| {
        if *update_dialog.read() != UpdateDialogPhase::Hidden {
            return;
        }
        if let Some(plan) = update_plan.read().clone() {
            update_subject.set(Some(UpdateSubject::Local(plan)));
            update_dialog.set(UpdateDialogPhase::Offer);
        } else if let Some(release) = remote_release.read().clone() {
            let version = release.version.clone();
            let plan = services::updater::remote_update_plan(&version);
            update_subject.set(Some(UpdateSubject::Remote(release, plan)));
            update_dialog.set(UpdateDialogPhase::Offer);
        }
    };

    // About → Switch to TUI and F1 use the same persistent restart handoff.
    // The destination always opens the ordinary home dashboard.
    let switch_note = use_signal(String::new);
    let mut switch_busy = use_signal(|| false);
    let gui_should_close = use_signal(|| false);
    let on_switch_interface = move |_| {
        if *switch_busy.read() {
            return;
        }
        switch_busy.set(true);
        let mut note = switch_note;
        let mut busy = switch_busy;
        let mut close_when_ready = gui_should_close;
        let settings_snapshot = settings.read().clone();
        spawn(async move {
            let outcome = tokio::task::spawn_blocking(move || {
                switch_to_tui(&settings_snapshot, true)
            })
            .await
            .unwrap_or_else(|error| Err(format!("the interface switch failed: {error}")));
            match outcome {
                Ok(()) => close_when_ready.set(true),
                Err(message) => note.set(message),
            }
            busy.set(false);
        });
    };
    // F1 resolves to the exact same restart switch and persistence policy as About.
    let mut switch_busy_for_listener = switch_busy;
    let switch_note_for_listener = switch_note;
    let close_for_listener = gui_should_close;
    let settings_for_listener = settings;
    let on_switch_interface_for_listener = move |_| {
        if *switch_busy_for_listener.read() {
            return;
        }
        switch_busy_for_listener.set(true);
        let mut note = switch_note_for_listener;
        let mut busy = switch_busy_for_listener;
        let mut close_when_ready = close_for_listener;
        let settings_snapshot = settings_for_listener.read().clone();
        spawn(async move {
            let outcome = tokio::task::spawn_blocking(move || {
                switch_to_tui(&settings_snapshot, true)
            })
            .await
            .unwrap_or_else(|error| Err(format!("the interface switch failed: {error}")));
            match outcome {
                Ok(()) => close_when_ready.set(true),
                Err(message) => note.set(message),
            }
            busy.set(false);
        });
    };
    // The blocking handoff task cannot touch the window directly; this effect
    // closes it on the UI thread once the destination acknowledged.
    let desktop_for_close = desktop.clone();
    use_effect(move || {
        if *gui_should_close.read() {
            desktop_for_close.close();
        }
    });

    // A manual refresh also works while the monitor is paused; the scheduler
    // alone respects the pause flag. v0.9.45: the manual refresh keeps its
    // explicit full sweep — the PLAIN saved flags, pause notwithstanding
    // (the paused monitor's Refresh button has always meant "probe
    // everything once"), so it ignores the per-group unfreeze overrides.
    let on_refresh = move |_| {
        let flags = plain_scan_flags(&settings.read().clone());
        start_scan(settings, providers, snapshot, false, true, flags)
    };
    // v0.9.45: every global pause cycle — the button or Ctrl+Space,
    // pausing OR resuming — starts from a CLEAN freeze: the per-group
    // unfreeze overrides clear, each island falls back to its own saved
    // flag, and all four follow the global button again (the retired
    // v0.9.32 resume zeroed the other three groups' saved flags, which
    // stranded them "paused" for good — a field report: "after
    // un-pausing, no island follows the pause button any more").
    let mut unfrozen_groups_for_pause = unfrozen_groups;
    let on_pause = move |_| {
        snapshot.with_mut(|state| state.paused = !state.paused);
        unfrozen_groups_for_pause.set([false, false, false, false]);
    };
    let on_toggle_traffic_pause = move |_| traffic_paused.with_mut(|paused| *paused = !*paused);
    let speed_cancel_button = speed_cancel.clone();
    let on_cancel_speedtest = move |_| {
        if *speed_busy.read() {
            speed_cancel_button.store(true, Ordering::Relaxed);
        }
    };
    let on_refresh_traffic = move |_| {
        refresh_traffic_with_identity(settings, environment, traffic, traffic_busy, proc_identity);
    };
    // v0.9.17: the usage-measurement toggle beside auto-refresh. Starting
    // spawns the per-second sampler; stopping lets it finish, then the
    // completed session commits into the persisted ledger. A quick
    // off→on flip inside the commit window is ignored (the busy flag) —
    // the next click after the commit starts a fresh session.
    let on_toggle_usage = move |_| {
        if *usage_measuring.read() {
            // The sampler loop notices, stops, and commits the session.
            usage_measuring.set(false);
            return;
        }
        if *usage_busy.read() {
            return;
        }
        usage_measuring.set(true);
        let measuring = usage_measuring;
        let mut session = usage_session;
        let mut busy = usage_busy;
        let mut last = usage_last;
        let mut lifetime = usage_lifetime;
        spawn(async move {
            busy.set(true);
            // v0.9.56: the session accumulates stepwise increments — the
            // sampler keeps its own PREVIOUS sample (the session-start
            // sample is the first previous) and every tick contributes only
            // what grew since that previous. The retired baseline-delta
            // starved a process forever after it replaced its sockets (its
            // live-socket total fell below the fixed baseline and saturated
            // to zero); the incremental walk sees the fresh socket's growth
            // the moment it starts.
            // v0.9.60: the samples are PER SOCKET (process · local · peer)
            // and the increments aggregate per process NAME — a churning
            // engine (one socket closing while another climbs) used to
            // starve under the per-NAME totals too, and a process that
            // missed one sample tick re-counted its whole history. The
            // session map the table's MAIN rows read stays per process:
            // every socket (every dropdown sub-row) of that process sums
            // into the one chip value.
            let mut previous = sample_process_usage().await;
            loop {
                tokio::time::sleep(Duration::from_secs(1)).await;
                if !*measuring.read() {
                    break;
                }
                let current = sample_process_usage().await;
                let increments = usage_increments(&current, &previous);
                let accumulated = usage_session_accumulate(&session.read(), increments);
                session.set(accumulated);
                previous = current;
            }
            // Commit the completed session: it becomes the "last checked"
            // value and adds into the lifetime totals, then persists.
            let committed = session.read().clone();
            if !committed.is_empty() {
                let mut new_lifetime = lifetime.read().clone();
                for (process, bytes) in &committed {
                    *new_lifetime.entry(process.clone()).or_insert(0) += bytes;
                }
                let ledger = UsageLedger {
                    lifetime: new_lifetime.clone(),
                    last_session: committed.clone(),
                };
                let path = usage_ledger_file();
                let _ = tokio::task::spawn_blocking(move || ledger.save(&path)).await;
                last.set(committed);
                lifetime.set(new_lifetime);
            }
            session.set(std::collections::HashMap::new());
            busy.set(false);
        });
    };
    let on_run_speedtest = move |scope: String| {
        if *speed_busy.read() {
            return;
        }
        // A fresh run always clears any stale cancel request.
        speed_cancel_token.store(false, Ordering::Relaxed);
        speed_busy.set(true);
        speed_result.set(None);
        speed_progress.set(SpeedProgress::default());
        speed_error.set(String::new());
        let config = settings.read().clone();
        let mode = speed_endpoint_mode.read().clone();
        let speed_paths = paths.read().speedtest_paths();
        let speed_fail_label = texts(Language::from_code(&settings.read().language)).speed_failed;
        // v0.9.77: the finished test speaks — completion sound + optional
        // notify-send, in the interface's own language.
        let sound_texts = *texts(Language::from_code(&settings.read().language));
        let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel::<SpeedProgress>();
        let cancel = speed_cancel_token.clone();
        let mut busy = speed_busy;
        let mut result = speed_result;
        let mut progress = speed_progress;
        let mut endpoints = speed_endpoints;
        let mut error_signal = speed_error;
        spawn(async move {
            while let Some(update) = receiver.recv().await {
                progress.set(update);
            }
        });
        spawn(async move {
            // v0.9.77: a user cancellation is not a completion — the
            // finisher below stays silent for it.
            let mut was_cancelled = false;
            match run_speed_test(
                &config,
                &scope,
                mode == "working",
                &speed_paths,
                Some(sender),
                Some(cancel.as_ref()),
            )
            .await
            {
                Ok(value) => {
                    result.set(Some(value));
                    error_signal.set(String::new());
                }
                Err(error) => {
                    // A user cancellation is not a failure; the page simply
                    // returns to its idle state without an error banner.
                    let message = error.to_string();
                    if message != services::speedtest::SPEED_TEST_CANCELLED {
                        error_signal.set(format!("{}: {message}", speed_fail_label));
                    } else {
                        was_cancelled = true;
                    }
                }
            }
            let health = services::speedtest::SpeedTestHealth::load(&speed_paths.health_file);
            let lists = services::speedtest::EndpointLists::load(&speed_paths);
            endpoints.set(health.summary(&lists));
            if !was_cancelled {
                sound::announce_done(
                    SoundEvent::SpeedTestDone,
                    sound_texts.sound_notify_summary,
                    sound_texts.sound_notify_speed,
                    &config,
                );
            }
            busy.set(false);
        });
    };
    let on_speed_mode_change = move |mode: String| {
        speed_endpoint_mode.set(if mode == "ALL" {
            "all".to_string()
        } else {
            "working".to_string()
        });
    };
    let on_refresh_speed_endpoints = move |_| {
        let speed_paths = paths.read().speedtest_paths();
        let mut endpoints = speed_endpoints;
        spawn(async move {
            let health = services::speedtest::SpeedTestHealth::load(&speed_paths.health_file);
            let lists = services::speedtest::EndpointLists::load(&speed_paths);
            endpoints.set(health.summary(&lists));
        });
    };
    let on_test_system_mirrors = move |_| {
        if *system_mirror_busy.read() {
            return;
        }
        system_mirror_busy.set(true);
        let config = settings.read().clone();
        // v0.9.77: the mirror test's own finisher speaks its own sound.
        let sound_texts = *texts(Language::from_code(&settings.read().language));
        let mut target = system_mirror_scan;
        let mut busy = system_mirror_busy;
        let (sender, mut receiver) =
            tokio::sync::mpsc::unbounded_channel::<system_mirrors::MirrorProbeUpdate>();
        spawn(async move {
            // Partial results stream into the scan signal as each endpoint finishes.
            while let Some(update) = receiver.recv().await {
                target.with_mut(|scan| {
                    if let Some(entry) = scan.entries.get_mut(update.index) {
                        entry.state = update.state.clone();
                        entry.code = update.code.clone();
                        entry.ms = update.ms.to_string();
                    }
                });
            }
        });
        spawn(async move {
            target.set(system_mirrors::scan_system_mirrors(&config, Some(sender)).await);
            // v0.9.77: the finished mirror test speaks — completion
            // sound + optional notify-send (the report's own example:
            // «تست سرعت میرور ها تموم شد باید بگه صدا بده»).
            sound::announce_done(
                SoundEvent::MirrorTestDone,
                sound_texts.sound_notify_summary,
                sound_texts.sound_notify_mirrors,
                &config,
            );
            busy.set(false);
        });
    };
    let on_refresh_ssh = move |_| {
        refresh_ssh(
            paths,
            settings,
            ssh_overview,
            ssh_sessions,
            ssh_history,
            ssh_keys,
            ssh_authorized,
        );
    };
    let on_ssh_connect = move |request: SshConnectRequest| {
        ssh_connect_error.set(String::new());
        let history_path = paths.read().ssh_history_file();
        let launch_history_path = history_path.clone();
        let mut result_error = ssh_connect_error;
        let mut history = ssh_history;
        spawn(async move {
            let result = tokio::task::spawn_blocking(move || {
                ssh::connect_in_terminal(
                    &request.host,
                    &request.user,
                    request.port.as_deref(),
                    &request.label,
                    &launch_history_path,
                )
            })
            .await;
            match result {
                Ok(Ok(())) => result_error.set(String::new()),
                Ok(Err(error)) => result_error.set(error.to_string()),
                Err(error) => result_error.set(format!("SSH terminal task failed: {error}")),
            }
            // A completed terminal session writes its success marker. The next
            // explicit SSH refresh folds it into history after the session ends.
            history.set(ssh::load_ssh_history(&history_path));
        });
    };
    let on_ssh_server_action = move |action: String| {
        let status = ssh_overview.read().clone();
        let result_path = paths.read().config_dir.join("ssh-service-result.txt");
        let tasks_dir = paths.read().terminal_tasks_dir();
        let refresh = on_refresh_ssh;
        let mut action_error = ssh_server_action_error;
        spawn(async move {
            let unit = status.unit.clone();
            let action_for_wait = action.clone();
            let launch_result_path = result_path.clone();
            let launch = tokio::task::spawn_blocking(move || {
                ssh::server_action_in_terminal(&action, &status, &launch_result_path, &tasks_dir)
            })
            .await;
            match launch {
                Ok(Ok(_)) => {
                    action_error.set(String::new());
                    // The terminal is a separate Rust child. Wait for its result
                    // marker rather than refreshing a fixed four seconds after
                    // launch while sudo may still be waiting for a password.
                    let mut completed = None;
                    for _ in 0..120 {
                        if let Ok(contents) = tokio::fs::read_to_string(&result_path).await {
                            let fields: Vec<&str> = contents.trim().split('|').collect();
                            if fields.len() == 3
                                && fields[0] == action_for_wait.as_str()
                                && fields[1] == unit.as_str()
                            {
                                completed = fields[2].parse::<i32>().ok();
                                break;
                            }
                        }
                        tokio::time::sleep(Duration::from_millis(250)).await;
                    }
                    match completed {
                        Some(0) => action_error.set(String::new()),
                        Some(code) => action_error.set(format!("SSH service action failed with exit code {code}. See the terminal output.")),
                        None => action_error.set("No completion result received from the SSH service terminal. Refresh the status after checking that terminal window.".to_string()),
                    }
                    refresh(());
                }
                Ok(Err(error)) => action_error.set(error.to_string()),
                Err(error) => {
                    action_error.set(format!("SSH service terminal task failed: {error}"))
                }
            }
        });
    };
    let on_ssh_history_delete = move |index: usize| {
        let history_path = paths.read().ssh_history_file();
        let mut history = ssh_history;
        spawn(async move {
            if let Ok(entries) = ssh::ssh_history_delete(&history_path, index) {
                history.set(entries);
            }
        });
    };
    let on_ssh_history_rename = move |(index, label): (usize, String)| {
        let history_path = paths.read().ssh_history_file();
        let mut history = ssh_history;
        spawn(async move {
            if let Ok(entries) = ssh::ssh_history_rename(&history_path, index, &label) {
                history.set(entries);
            }
        });
    };
    let on_generate_key = move |_| {
        let backup = settings.read().ssh_key_backup;
        let vault_dir = paths.read().ssh_key_vault_dir();
        let tasks_dir = paths.read().terminal_tasks_dir();
        let refresh = on_refresh_ssh;
        spawn(async move {
            if ssh::generate_key_in_terminal(backup, &vault_dir, &tasks_dir).is_ok() {
                tokio::time::sleep(Duration::from_secs(6)).await;
                refresh(());
            }
        });
    };
    let on_copy_text = move |text: String| {
        spawn(async move {
            let _ = ssh::copy_text_to_clipboard(&text).await;
        });
    };
    let on_install_key_remote = move |request: SshRemoteInstall| {
        let tasks_dir = paths.read().terminal_tasks_dir();
        let _ = ssh::install_public_key_remote_in_terminal(
            &request.key,
            &request.host,
            &request.user,
            request.port,
            &tasks_dir,
        );
    };
    let on_add_authorized = move |(line, label): (String, String)| {
        let backup_dir = paths.read().config_dir.clone();
        let refresh = on_refresh_ssh;
        spawn(async move {
            if ssh::add_authorized_device(&line, &label, &backup_dir)
                .await
                .is_ok()
            {
                refresh(());
            }
        });
    };
    let on_revoke_authorized = move |line: usize| {
        let backup_dir = paths.read().config_dir.clone();
        let refresh = on_refresh_ssh;
        spawn(async move {
            if ssh::revoke_authorized_key(line, &backup_dir).await.is_ok() {
                refresh(());
            }
        });
    };
    let on_ssh_audit = move |_| {
        let marker = paths.read().config_dir.join("sshd-baseline-result.txt");
        let mut audit = ssh_audit;
        spawn(async move {
            audit.set(Some(ssh::run_security_audit(&marker).await));
        });
    };
    let on_privileged_audit = move |_| {
        let result_path = paths.read().config_dir.join("sshd-effective-config.txt");
        let marker = paths.read().config_dir.join("sshd-baseline-result.txt");
        let tasks_dir = paths.read().terminal_tasks_dir();
        let mut audit = ssh_audit;
        spawn(async move {
            if ssh::privileged_audit_in_terminal(&result_path, &tasks_dir).is_ok() {
                // Give the sudo task time to finish before reading its output.
                tokio::time::sleep(Duration::from_secs(12)).await;
                if let Ok(config) = tokio::fs::read_to_string(&result_path).await {
                    if !config.trim().is_empty() {
                        let mut next = ssh::run_security_audit(&marker).await;
                        next.rows = ssh::audit_rows_from_config(&config);
                        next.host_keys = String::new();
                        next.config_readable = true;
                        audit.set(Some(next));
                    }
                }
            }
        });
    };
    let on_baseline = move |_| {
        let result_path = paths.read().config_dir.join("sshd-baseline-result.txt");
        let tasks_dir = paths.read().terminal_tasks_dir();
        spawn(async move {
            let _ = ssh::apply_security_baseline_in_terminal(&result_path, &tasks_dir);
        });
    };
    let on_refresh_diagnostics = move |_| diagnostics.set(collect_diagnostics());
    // Register the shortcuts at the WebView window level rather than relying on
    // focus of a root div. The JS listener reads the canonical Rust registry,
    // keeps standard text-editing chords and IME input reserved for the focused
    // control, and forwards every registered combination to the Rust dispatch
    // below. Plain-key bindings (arrows, Enter, Esc, F5) never fire while a text
    // field is focused, so typing stays untouched; the Search overlay's own
    // field handles its arrow/Enter/Esc keys directly.
    let mut active_page_for_shortcut = active_page;
    let mut settings_for_shortcut = settings;
    let mut snapshot_for_shortcut = snapshot;
    // v0.9.45: the listener's own copy of the per-group unfreeze
    // overrides — Ctrl+Space is a GLOBAL pause cycle exactly like the
    // button, so it clears the slots the same way (see on_pause).
    let mut unfrozen_groups_for_shortcut = unfrozen_groups;
    // v0.7.0: the shared Ctrl+Q quit action closes this window — the same
    // safe shutdown path as the window's close control. The listener flips a
    // signal; the effect that owns the window handle performs the close (the
    // Rc-based handle cannot cross the listener's FnMut boundary).
    let mut quit_requested_for_listener = gui_should_close;
    let providers_for_shortcut = providers;
    let paths_for_shortcut = paths;
    let traffic_for_shortcut = traffic;
    let traffic_busy_for_shortcut = traffic_busy;
    let environment_for_shortcut = environment;
    let proc_identity_for_shortcut = proc_identity;
    let mut diagnostics_for_shortcut = diagnostics;
    let speed_endpoints_for_shortcut = speed_endpoints;
    let speed_busy_for_shortcut = speed_busy;
    let ssh_overview_for_shortcut = ssh_overview;
    let ssh_sessions_for_shortcut = ssh_sessions;
    let ssh_history_for_shortcut = ssh_history;
    let ssh_keys_for_shortcut = ssh_keys;
    let ssh_authorized_for_shortcut = ssh_authorized;
    let shortcut_bus_for_listener = shortcut_bus;
    let speed_cancel_for_listener = speed_cancel.clone();
    let mut search_open_for_listener = search_open;
    let mut search_query_for_listener = search_query;
    let system_appearance_for_listener = system_appearance;
    // The switch closure is FnMut (Signal::set takes &mut self), so the
    // listener's copy needs a mutable binding to call.
    let mut on_switch_interface_in_listener = on_switch_interface_for_listener;
    use_future(move || {
        let speed_cancel_token = speed_cancel_for_listener.clone();
        async move {
            let mut eval = document::eval(
                r#"
            const registry = JSON.parse(await dioxus.recv());
            const editableSelector = 'input, textarea, select, [contenteditable="true"], [role="textbox"]';
            const explicitlyDisabledSelector = '[data-shortcuts="off"]';
            const nativeControlSelector = 'button, a, input, textarea, select, [contenteditable="true"]';
            const reservedEditingKeys = new Set(["a", "c", "v", "x", "z", "y"]);
            const platform = navigator.userAgentData?.platform || navigator.platform || "";
            const isMac = /Mac|iPhone|iPad/i.test(platform);
            const scrollSelectedIntoView = () => {
                const row = document.querySelector('[data-selected-row]');
                if (row) { row.scrollIntoView({ block: "nearest" }); }
            };

            // v0.9.77: the sound island's CLICK shim — one pointerdown
            // listener feeding sound ids back into Rust through the same
            // channel the keyboard registry rides. Only INTERACTIVE targets
            // sound (buttons, links, listbox triggers/options, setting
            // toggles); disabled controls, sliders and text fields stay
            // silent, and a toggle reports the state it is ABOUT to flip
            // to so on/off carry their own theme ids (button-toggle-on/off).
            window.addEventListener("pointerdown", (event) => {
                if (event.button !== 0) return;
                const target = event.target;
                if (!(target instanceof Element)) return;
                const interactive = target.closest('button, a, [role="button"], label.toggle-setting, .sakura-select-trigger, .sakura-select-option');
                if (!interactive) return;
                if (interactive.closest('[data-shortcuts="off"]')) return;
                if (interactive.matches('button:disabled, input:disabled, [aria-disabled="true"]')) return;
                const toggle = interactive.closest('label.toggle-setting');
                if (toggle) {
                    const input = toggle.querySelector('input[type="checkbox"]');
                    dioxus.send(input && input.checked ? "sound-toggle-off" : "sound-toggle-on");
                    return;
                }
                if (interactive.matches('input, textarea, select, [contenteditable="true"]')) return;
                dioxus.send("sound-click");
            }, true);

            window.addEventListener("keydown", (event) => {
                if (event.isComposing || event.key === "Process" || event.keyCode === 229) return;
                const target = event.target;
                if (target instanceof Element && target.closest(explicitlyDisabledSelector)) return;

                const isEditable = target instanceof Element && target.closest(editableSelector) !== null;
                const normalKey = String(event.key || "").toLowerCase();
                // Preserve conventional editing operations even though the
                // Sakura modifier shortcuts are allowed inside text fields.
                if (isEditable && (event.ctrlKey || event.metaKey) && reservedEditingKeys.has(normalKey)) return;
                if (isEditable && event.key === "Insert" && event.shiftKey) return;

                const primary = isMac
                    ? event.metaKey && !event.ctrlKey
                    : event.ctrlKey && !event.metaKey;
                if (primary && (event.altKey || event.getModifierState?.("AltGraph"))) return;

                const active = document.activeElement;
                const nativeControlFocused = !isEditable && active instanceof Element
                    && active.closest(nativeControlSelector) !== null;
                const rowSelected = document.querySelector('[data-selected-row]') !== null;

                for (const binding of registry) {
                    const codeMatches = event.code === binding.code
                        || (binding.code === "Comma" && event.key === ",")
                        || (binding.code === "Period" && event.key === ".")
                        || (binding.code === "BracketLeft" && event.key === "[")
                        || (binding.code === "BracketRight" && event.key === "]");
                    if (!codeMatches || event.shiftKey !== !!binding.shift) continue;

                    if (binding.mod === "primary") {
                        if (!primary) continue;
                    } else if (event.ctrlKey || event.metaKey || event.altKey) {
                        // Plain-key shortcuts must stay plain (no modifiers held).
                        continue;
                    }

                    // Holding an arrow repeats the row navigation; every other
                    // binding ignores auto-repeat so toggles do not spam.
                    if (event.repeat && binding.id !== "list-up" && binding.id !== "list-down") return;

                    if (isEditable) {
                        if (!binding.textInputAllowed) return;
                        // Plain keys never fire from fields; Escape first drops the focus.
                        // v0.8.0: character-free function keys (F1 switches the
                        // frontend) are the exception, like Escape — they never
                        // insert a character or disturb text entry.
                        if (binding.mod === "none" && binding.id !== "escape" && !/^F\d+$/.test(binding.code)) return;
                    }
                    // Enter stays native on real buttons/links so their click still runs.
                    if (binding.id === "open-selected" && nativeControlFocused) return;
                    // Row-scoped shortcuts need a selected row; otherwise the
                    // browser keeps its default behaviour (e.g. normal copy).
                    if ((binding.id === "copy-row-address"
                            || binding.id === "open-row-menu"
                            || binding.id === "open-row-menu-key")
                        && !rowSelected) return;

                    if (binding.id === "escape" && isEditable && target instanceof HTMLElement) {
                        target.blur();
                    }

                    event.preventDefault();
                    event.stopPropagation();
                    event.stopImmediatePropagation();
                    dioxus.send(binding.id);
                    if (binding.id === "list-up" || binding.id === "list-down") {
                        setTimeout(scrollSelectedIntoView, 70);
                        setTimeout(scrollSelectedIntoView, 180);
                    }
                    return;
                }
            }, true);
        "#,
            );
            let _ = eval.send(crate::shortcuts::browser_bindings_json());
            while let Ok(action) = eval.recv::<String>().await {
                // v0.9.77: the click shim's three ids answer FIRST — a
                // click never waits behind the page-scoped registry.
                match action.as_str() {
                    "sound-click" => {
                        sound::play(SoundEvent::Click, &settings_for_shortcut.read());
                        continue;
                    }
                    "sound-toggle-on" => {
                        sound::play(SoundEvent::ToggleOn, &settings_for_shortcut.read());
                        continue;
                    }
                    "sound-toggle-off" => {
                        sound::play(SoundEvent::ToggleOff, &settings_for_shortcut.read());
                        continue;
                    }
                    _ => {}
                }
                let page = *active_page_for_shortcut.read();
                match action.as_str() {
                    "open-search" => {
                        // Ctrl+F toggles the Search-and-filter overlay.
                        let opening = !*search_open_for_listener.read();
                        if opening {
                            search_query_for_listener.set(String::new());
                        }
                        search_open_for_listener.set(opening);
                    }
                    "open-settings" => active_page_for_shortcut.set(AppPage::Settings),
                    // v0.7.0 (Blueprint 4.1.0 §9.4): the cross-frontend
                    // navigation/quit chords — the same physical bindings and
                    // action ids the TUI dispatches.
                    "open-about" => active_page_for_shortcut.set(AppPage::About),
                    // v0.8.0: F1 — the shared frontend-switch chord. The same
                    // restart switch the About `Switch to TUI` action runs;
                    // `switch_busy` guards against a double launch.
                    "switch-interface" => {
                        on_switch_interface_in_listener(());
                    }
                    "quit-application" => {
                        // The shared safe shutdown: identical to closing the
                        // window. Background scans are transient and need no
                        // cancellation flow before exit; the effect that owns
                        // the window handle performs the close.
                        quit_requested_for_listener.set(true);
                    }
                    // Ctrl+V keeps its normal clipboard meaning: the WebView
                    // delivers native paste to the focused editable control, and
                    // with no editable target this is a deliberate no-op.
                    "paste" => {}
                    "pause-toggle" => {
                        // v0.9.45: the shared global-pause semantics — a
                        // clean freeze every cycle, the unfreeze slots
                        // cleared with the flip (the button's handler
                        // does exactly the same).
                        snapshot_for_shortcut.with_mut(|state| state.paused = !state.paused);
                        unfrozen_groups_for_shortcut.set([false, false, false, false]);
                    }
                    "refresh-data" => match page {
                        AppPage::Configs => {}
                        AppPage::Dashboard => {
                            let flags = plain_scan_flags(&settings_for_shortcut.read().clone());
                            start_scan(
                                settings_for_shortcut,
                                providers_for_shortcut,
                                snapshot_for_shortcut,
                                false,
                                true,
                                flags,
                            );
                        }
                        AppPage::Mirrors => {
                            let flags = plain_scan_flags(&settings_for_shortcut.read().clone());
                            start_scan(
                                settings_for_shortcut,
                                providers_for_shortcut,
                                snapshot_for_shortcut,
                                true,
                                true,
                                flags,
                            );
                        }
                        AppPage::TrafficWatch => {
                            refresh_traffic_with_identity(
                                settings_for_shortcut,
                                environment_for_shortcut,
                                traffic_for_shortcut,
                                traffic_busy_for_shortcut,
                                proc_identity_for_shortcut,
                            );
                        }
                        AppPage::SpeedTest => {
                            let speed_paths = paths_for_shortcut.read().speedtest_paths();
                            let mut endpoints = speed_endpoints_for_shortcut;
                            spawn(async move {
                                let health = services::speedtest::SpeedTestHealth::load(
                                    &speed_paths.health_file,
                                );
                                let lists = services::speedtest::EndpointLists::load(&speed_paths);
                                endpoints.set(health.summary(&lists));
                            });
                        }
                        AppPage::SshControl => refresh_ssh(
                            paths_for_shortcut,
                            settings_for_shortcut,
                            ssh_overview_for_shortcut,
                            ssh_sessions_for_shortcut,
                            ssh_history_for_shortcut,
                            ssh_keys_for_shortcut,
                            ssh_authorized_for_shortcut,
                        ),
                        AppPage::Diagnostics => {
                            diagnostics_for_shortcut.set(collect_diagnostics());
                        }
                        _ => {}
                    },
                    "escape" => {
                        // The Search overlay is the topmost layer: Esc closes it
                        // before anything else reacts.
                        if *search_open_for_listener.read() {
                            search_open_for_listener.set(false);
                            continue;
                        }
                        // Cancel a running speed test while its own page is open.
                        if page == AppPage::SpeedTest && *speed_busy_for_shortcut.read() {
                            speed_cancel_token.store(true, Ordering::Relaxed);
                        }
                        push_page_request(
                            page,
                            &ShortcutRequest::Escape,
                            shortcut_bus_for_listener,
                        );
                    }
                    "list-up" => {
                        push_page_request(page, &ShortcutRequest::ListUp, shortcut_bus_for_listener)
                    }
                    "list-down" => push_page_request(
                        page,
                        &ShortcutRequest::ListDown,
                        shortcut_bus_for_listener,
                    ),
                    "open-selected" => push_page_request(
                        page,
                        &ShortcutRequest::OpenSelected,
                        shortcut_bus_for_listener,
                    ),
                    "copy-row-address" => push_page_request(
                        page,
                        &ShortcutRequest::CopyRowAddress,
                        shortcut_bus_for_listener,
                    ),
                    "open-row-menu" | "open-row-menu-key" => push_page_request(
                        page,
                        &ShortcutRequest::OpenRowMenu,
                        shortcut_bus_for_listener,
                    ),
                    "theme-previous"
                    | "theme-next"
                    | "appearance-toggle"
                    | "appearance-toggle-alt"
                    | "language-toggle"
                    | "privacy-toggle" => {
                        let mut next = settings_for_shortcut.read().clone();
                        match action.as_str() {
                            "theme-previous" => next.theme = step_theme_slug(&next.theme, -1),
                            "theme-next" => next.theme = step_theme_slug(&next.theme, 1),
                            // v0.5.3: light/dark on Ctrl+↑ / Ctrl+↓. From "system"
                            // mode the toggle pins the OPPOSITE of the currently
                            // resolved mode, so it both switches the theme and
                            // leaves an explicit choice.
                            "appearance-toggle" | "appearance-toggle-alt" => {
                                let resolved = resolve_appearance_mode(
                                    &next.appearance,
                                    *system_appearance_for_listener.read(),
                                );
                                next.appearance = if resolved == Appearance::Dark {
                                    "light"
                                } else {
                                    "dark"
                                }
                                .into();
                            }
                            // v0.5.3: Ctrl+L flips the interface language.
                            "language-toggle" => {
                                next.language = if next.language == "fa" {
                                    "en".into()
                                } else {
                                    "fa".into()
                                };
                            }
                            "privacy-toggle" => {
                                next.privacy_mode = !next.privacy_mode;
                            }
                            _ => unreachable!(),
                        }
                        next.validate();
                        if paths_for_shortcut.read().save_settings(&next).is_ok() {
                            settings_for_shortcut.set(next);
                        }
                    }
                    "open-diagnostics" => active_page_for_shortcut.set(AppPage::Diagnostics),
                    "open-glossary" => active_page_for_shortcut.set(AppPage::Glossary),
                    "open-shortcuts-page" => active_page_for_shortcut.set(AppPage::Shortcuts),
                    _ => {
                        // v0.4.2: Ctrl+1…Ctrl+N follow the sidebar top-to-bottom,
                        // so the digit resolves through the same platform-aware
                        // page list the Sidebar renders.
                        if let Some(digit) = action.strip_prefix("navigate-page-") {
                            let index = digit.parse::<usize>().ok().filter(|index| *index >= 1);
                            if let Some(index) = index {
                                let pages = crate::shortcuts::sidebar_pages();
                                if let Some(page) = pages.get(index - 1) {
                                    active_page_for_shortcut.set(*page);
                                }
                            }
                        }
                    }
                }
            }
        }
    });
    let on_navigate = move |page: AppPage| active_page.set(page);

    let on_configs_scan = {
        let t = t;
        move |_| {
            if *configs_busy.read() {
                return;
            }
            configs_busy.set(true);
            configs_fetching.set(false);
            configs_status.set(t.configs_scanning.to_string());
            let prefs = config_preferences.read().clone();
            let roots = prefs.scan_directories.clone();
            let remove_after = prefs.remove_after_converting;
            // v0.9.72: the user's own passphrase list rides the scan —
            // every locked NPVS container gets it tried verbatim.
            let passphrases: Vec<services::npvs_unlock::NpvPassphrase> =
                npv_passphrases.read().clone();
            let mut links = config_links;
            let mut busy = configs_busy;
            let mut status = configs_status;
            let mut progress_signal = configs_progress;
            let mut files_signal = configs_files;
            let mut stats_signal = configs_scan_stats;
            let mut cancel_signal = configs_cancel_flag;
            let progress_handle = configs::new_progress_handle();
            let cancel_flag = Arc::new(AtomicBool::new(false));
            cancel_signal.set(cancel_flag.clone());
            spawn(async move {
                // Run the blocking scan and poll the shared progress handle
                // concurrently so the GUI stays live (single dioxus task —
                // signals never cross a Send boundary).
                let scan_handle = progress_handle.clone();
                let scan_cancel = cancel_flag.clone();
                let scan_passphrases = passphrases.clone();
                let mut scan = tokio::task::spawn_blocking(move || {
                    configs::scan_local_with_options(
                        &roots,
                        &configs::ScanOptions {
                            cancel: Some(&scan_cancel),
                            progress: Some(&scan_handle),
                            remove_after_converting: remove_after,
                            passphrases: &scan_passphrases,
                            ..Default::default()
                        },
                    )
                });
                let result = loop {
                    tokio::select! {
                        outcome = &mut scan => {
                            break outcome.ok();
                        }
                        _ = tokio::time::sleep(std::time::Duration::from_millis(160)) => {
                            if let Ok(snapshot) = progress_handle.lock() {
                                progress_signal.set(snapshot.clone());
                            }
                        }
                    }
                };
                if let Some(result) = result {
                    progress_signal.set(configs::ScanProgress::default());
                    files_signal.set(result.files.clone());
                    stats_signal.set(Some(result.stats.clone()));
                    links.set(result.configs);
                    if result.stats.files_discovered == 0 && result.stats.extracted_configs == 0 {
                        status.set(t.configs_none_found.to_string());
                    } else if result.stats.files_failed > 0
                        || result.stats.inaccessible_directories > 0
                    {
                        status.set(t.configs_partial.to_string());
                    } else {
                        status.set(t.configs_success.to_string());
                    }
                } else {
                    status.set(t.configs_error.to_string());
                }
                busy.set(false);
            });
        }
    };

    // Fetching one source or all enabled sources: every outcome updates the
    // persisted source status (master prompt Part 10).
    let configs_fetch_sources = {
        let t = t;
        move |source_ids: Option<Vec<String>>| {
            if *configs_busy.read() {
                return;
            }
            configs_busy.set(true);
            configs_fetching.set(true);
            configs_status.set(t.configs_fetching.to_string());
            let sources: Vec<configs::RemoteSource> = config_preferences
                .read()
                .remote_sources
                .clone()
                .into_iter()
                .filter(|s| match &source_ids {
                    Some(ids) => ids.contains(&s.id),
                    None => s.enabled,
                })
                .collect();
            let mut links = config_links;
            let mut busy = configs_busy;
            let mut status = configs_status;
            let mut processed = configs_sources_processed;
            let mut failed = configs_sources_failed;
            let mut total = configs_sources_total;
            let mut preferences = config_preferences;
            let cancel_signal = configs_cancel_flag;
            let cancel_flag = cancel_signal.read().clone();
            cancel_flag.store(false, Ordering::Relaxed);
            let paths = paths.read().clone();
            // v0.9.77: the fetch's own finisher — completion sound +
            // optional notify-send (the report's own example: «توی کانفیگ
            // وقتی فچ کرد تموم شد باید صدا پخش کنه»).
            let fetch_settings = settings.read().clone();
            // v0.9.72: the run's own denominators start from zero — the
            // progress island shows this run, not history.
            processed.set(0);
            failed.set(0);
            total.set(sources.len());
            spawn(async move {
                let mut all: Vec<ExtractedConfig> = Vec::new();
                let mut ok_count = 0usize;
                let mut fail_count = 0usize;
                let mut source_count = 0usize;
                let mut cancelled = false;
                for source in &sources {
                    // v0.9.72: the cancel flag is watched WHILE the request
                    // is in flight (a 250 ms poll beats the old
                    // between-sources check, which left a hanging endpoint
                    // unstoppable for up to its full timeout). The fetch
                    // future is dropped the moment cancel wins the select.
                    let fetch = configs::fetch_remote(&source.url, &source.name);
                    let watcher = wait_for_cancel(&cancel_flag);
                    let result = tokio::select! {
                        outcome = fetch => outcome,
                        _ = watcher => {
                            cancelled = true;
                            break;
                        }
                    };
                    source_count += 1;
                    if result.configs.is_empty() {
                        fail_count += 1;
                    } else {
                        ok_count += 1;
                    }
                    processed.set(source_count);
                    failed.set(fail_count);
                    let mut prefs = preferences.read().clone();
                    prefs.apply_fetch_result(&source.id, &result);
                    let _ = configs::save_preferences(&paths.configs_preferences_file(), &prefs);
                    preferences.set(prefs);
                    all.extend(result.configs);
                }
                links.set(all);
                if cancelled {
                    status.set(t.configs_cancelled.to_string());
                } else if sources.is_empty() {
                    status.set(t.configs_none_found.to_string());
                } else if fail_count == 0 {
                    status.set(t.configs_success.to_string());
                } else if ok_count > 0 {
                    status.set(t.configs_partial.to_string());
                } else {
                    status.set(t.configs_error.to_string());
                }
                // v0.9.77: a cancelled run is not a completion — the
                // finisher stays silent for it.
                if !cancelled {
                    sound::announce_done(
                        SoundEvent::ConfigFetchDone,
                        t.sound_notify_summary,
                        t.sound_notify_configs,
                        &fetch_settings,
                    );
                }
                busy.set(false);
            });
        }
    };


    let on_vpn_refresh_source = {
        let mut fetch = configs_fetch_sources.clone();
        move |id: String| fetch(Some(vec![id]))
    };
    let on_configs_cancel = {
        let t = t;
        move |_| {
            // v0.9.72: the flag flips instantly; the running task's
            // select! drops the in-flight request within ~250 ms.
            configs_cancel_flag
                .read()
                .clone()
                .store(true, Ordering::Relaxed);
            configs_status.set(t.configs_cancelled.to_string());
        }
    };
    // v0.9.72: every passphrase-list mutation (add / remove) lands here —
    // the list is the scan's unlock source and is persisted owner-only.
    let on_configs_passwords_change = {
        let paths = paths.read().clone();
        move |next: Vec<services::npvs_unlock::NpvPassphrase>| {
            let _ = paths.save_npv_passphrases(&next);
            npv_passphrases.set(next);
        }
    };
    let on_configs_copy = move |_| {
        let text = config_links
            .read()
            .iter()
            .map(|x| x.link.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        spawn(async move {
            let _ = crate::services::ssh::copy_text_to_clipboard(&text).await;
        });
    };
    // v0.9.3: Clear empties the output island and the file results in one
    // go — links, rows, the Info statistics and the source counters all
    // return to their untouched state.
    let on_configs_clear = {
        let t = t;
        move |_| {
            config_links.set(Vec::new());
            configs_files.set(Vec::new());
            configs_scan_stats.set(None);
            configs_sources_processed.set(0);
            configs_sources_failed.set(0);
            configs_sources_total.set(0);
            configs_status.set(t.configs_ready.to_string());
        }
    };
    // v0.9.3: the per-row Delete button in the file results. The original
    // NPV/NPVT file moves to the app trash — the same destination the
    // "remove after converting" switch uses — and the row flips to
    // "Deleted"; a failure lands verbatim in the row's message column.
    let on_configs_delete_file = {
        let t = t;
        move |path: PathBuf| {
            let mut files_signal = configs_files;
            spawn(async move {
                let target = path.clone();
                let outcome =
                    tokio::task::spawn_blocking(move || configs::move_to_trash(&target)).await;
                let mut rows = files_signal.read().clone();
                for row in rows.iter_mut() {
                    if row.path == path {
                        match &outcome {
                            Ok(Ok(())) => row.trashed = true,
                            Ok(Err(error)) => {
                                row.message = format!("{}: {error}", t.configs_delete_failed);
                            }
                            Err(join_error) => {
                                row.message = format!("{}: {join_error}", t.configs_delete_failed);
                            }
                        }
                    }
                }
                files_signal.set(rows);
            });
        }
    };
    // v0.9.2: the Configs island toolbar carries the manual actions again —
    // NPV re-scans the local sources, Remote fetches every enabled remote
    // source (the same pipeline Settings → VPN rows use).
    let on_configs_fetch_remote = {
        let mut fetch = configs_fetch_sources.clone();
        move |_| fetch(None)
    };
    // v0.9.11: the local scan runs ONLY from the NPV / "scan local" button.
    // The v0.9.1 auto-scan-on-first-visit effect is gone — entering the
    // Configs page no longer starts a filesystem scan by itself.

    // ── Settings → VPN management actions (master prompt Parts 7–8) ──────
    let on_vpn_add_folder = move |_| {
        spawn(async move {
            // Native folder picker (rfd via the xdg portal — the same
            // dependency tree dioxus-desktop already ships).
            if let Some(folder) = rfd::AsyncFileDialog::new()
                .pick_folder()
                .await
                .map(|handle| PathBuf::from(handle.path()))
            {
                let mut next = config_preferences.read().clone();
                if next.add_scan_directory(&folder) {
                    let paths = paths.read().clone();
                    let _ = configs::save_preferences(&paths.configs_preferences_file(), &next);
                    config_preferences.set(next);
                }
            }
        });
    };
    let on_vpn_remove_folder = move |folder: PathBuf| {
        let mut next = config_preferences.read().clone();
        next.remove_scan_directory(&folder);
        let paths = paths.read().clone();
        let _ = configs::save_preferences(&paths.configs_preferences_file(), &next);
        config_preferences.set(next);
    };
    let on_vpn_restore_folders = move |_| {
        let mut next = config_preferences.read().clone();
        next.restore_default_directories(&dirs::home_dir().unwrap_or_default());
        let paths = paths.read().clone();
        let _ = configs::save_preferences(&paths.configs_preferences_file(), &next);
        config_preferences.set(next);
    };
    let on_vpn_add_source = move |(name, url): (String, String)| {
        let mut next = config_preferences.read().clone();
        if next.add_remote_source(&name, &url) {
            let paths = paths.read().clone();
            let _ = configs::save_preferences(&paths.configs_preferences_file(), &next);
            config_preferences.set(next);
        }
    };
    let on_vpn_edit_source = move |(id, name, url): (String, String, String)| {
        let mut next = config_preferences.read().clone();
        if next.update_remote_source(&id, &name, &url) {
            let paths = paths.read().clone();
            let _ = configs::save_preferences(&paths.configs_preferences_file(), &next);
            config_preferences.set(next);
        }
    };
    let on_vpn_remove_source = move |id: String| {
        let mut next = config_preferences.read().clone();
        next.remove_remote_source(&id);
        let paths = paths.read().clone();
        let _ = configs::save_preferences(&paths.configs_preferences_file(), &next);
        config_preferences.set(next);
    };
    let on_vpn_toggle_source = move |(id, enabled): (String, bool)| {
        let mut next = config_preferences.read().clone();
        next.set_remote_source_enabled(&id, enabled);
        let paths = paths.read().clone();
        let _ = configs::save_preferences(&paths.configs_preferences_file(), &next);
        config_preferences.set(next);
    };
    let on_vpn_refresh_all_sources = {
        let mut fetch = configs_fetch_sources.clone();
        move |_| fetch(None)
    };
    // v0.9.1: the "remove originals after converting" switch in NPV sources.
    let on_vpn_toggle_remove_after = move |enabled: bool| {
        let mut next = config_preferences.read().clone();
        next.remove_after_converting = enabled;
        let paths = paths.read().clone();
        let _ = configs::save_preferences(&paths.configs_preferences_file(), &next);
        config_preferences.set(next);
    };

    let current_config_preferences = config_preferences.read().clone();
    let current_config_links = config_links.read().clone();
    let current_configs_busy = *configs_busy.read();
    let current_configs_fetching = *configs_fetching.read();
    let current_configs_progress = configs_progress.read().clone();
    let current_configs_files = configs_files.read().clone();
    let current_configs_stats = configs_scan_stats.read().clone();
    let current_sources_processed = *configs_sources_processed.read();
    let current_sources_failed = *configs_sources_failed.read();
    let current_sources_total = *configs_sources_total.read();
    let current_npv_passphrases = npv_passphrases.read().clone();
    let current_providers = providers.read().clone();
    let current_catalog = target_catalog.read().clone();
    let current_snapshot = snapshot.read().clone();
    // v0.9.32: the live per-target metrics the manage islands sort by —
    // one compact record per provider id, rebuilt from the latest scan
    // snapshot each render (the map is tiny; the sort dropdowns read it).
    let current_item_metrics = crate::ui::pages::manage_item_metrics(&current_snapshot);
    let current_environment = environment.read().clone();
    let current_traffic = traffic.read().clone();
    let is_traffic_busy = *traffic_busy.read();
    // v0.9.17: usage measurement state + process identities for the page.
    let is_usage_measuring = *usage_measuring.read();
    let current_usage_session = usage_session.read().clone();
    let current_usage_last = usage_last.read().clone();
    let current_usage_lifetime = usage_lifetime.read().clone();
    let current_proc_identity = proc_identity.read().clone();
    let current_hosts = ssh_overview.read().clone();
    let current_ssh_sessions = ssh_sessions.read().clone();
    let current_ssh_history = ssh_history.read().clone();
    let current_ssh_keys = ssh_keys.read().clone();
    let current_ssh_authorized = ssh_authorized.read().clone();
    let current_ssh_audit = ssh_audit.read().clone();
    let current_ssh_connect_error = ssh_connect_error.read().clone();
    let current_ssh_server_action_error = ssh_server_action_error.read().clone();
    let current_diagnostics = diagnostics.read().clone();
    let current_speed_result = speed_result.read().clone();
    let is_speed_busy = *speed_busy.read();
    let current_speed_progress = speed_progress.read().clone();
    let current_speed_mode = speed_endpoint_mode.read().clone();
    let current_speed_endpoints = speed_endpoints.read().clone();
    let current_system_scan = system_mirror_scan.read().clone();
    let is_system_busy = *system_mirror_busy.read();
    // v0.4.3: uninstaller state for the cleanup page.
    let current_cleanup_items = cleanup_items.read().clone();
    let current_cleanup_removed = cleanup_removed.read().clone();
    let current_cleanup_backup_note = cleanup_backup_note.read().clone();
    let is_cleanup_busy = *cleanup_busy.read();
    // v0.5.3: install flow state for the About page.
    let current_install_note = install_note.read().clone();
    let is_install_busy = *install_busy.read();
    // v0.9.71: the install dialog's scheduled-check interval — the live
    // settings signal owns the truth, the dropdown re-renders through it.
    let current_update_interval_days = settings.read().update_check_interval_days;
    // v0.9.63: self-update state for the startup popup. v0.9.70: the
    // update center's own reads — the subject, the deferred release and
    // the About button's three-face derivation (an update waits → Update;
    // an install exists → Installed; otherwise → Install).
    let current_update_plan = update_plan.read().clone();
    let current_update_phase = update_dialog.read().clone();
    let current_update_subject = update_subject.read().clone();
    let current_installed = *installed_present.read();
    let current_remote_release = remote_release.read().is_some();
    let about_action = if current_update_plan.is_some() || current_remote_release {
        AboutAction::Update
    } else if current_installed {
        AboutAction::Installed
    } else {
        AboutAction::Install
    };
    // v0.7.0: the frontend-handoff state for the About `Switch to TUI`
    // action (§21.10).
    let current_switch_note = switch_note.read().clone();
    // v0.9.9: dismissing the global switch-failure toast (click anywhere on
    // it) clears the note; the About page keeps its own inline rendering.
    let mut switch_note_dismiss = switch_note;
    let is_switch_busy = *switch_busy.read();
    let selected_page = *active_page.read();
    let current_settings_error = settings_error.read().clone();
    let current_speed_error = speed_error.read().clone();
    // v0.4.2: the searchable index is a memo, not a per-render rebuild — the
    // App shell re-renders on every monitor tick, and rebuilding the whole
    // index (pages + providers + processes + glossary terms) each tick was
    // pure waste. The memo recomputes only when the underlying signals
    // change: provider list, traffic snapshot, or language/privacy settings.
    let search_entries = use_memo(move || {
        let providers_now = providers.read().clone();
        let traffic_now = traffic.read().clone();
        let settings_now = settings.read().clone();
        let texts_now = *texts(Language::from_code(&settings_now.language));
        build_search_entries(&providers_now, &traffic_now, &settings_now, &texts_now)
    });
    // Selecting a result navigates (and for rows, selects + scrolls) — the
    // SelectRow request rides the same shortcut bus the keyboard uses.
    let mut shortcut_bus_for_search = shortcut_bus;
    let mut settings_focus_for_search = settings_focus;
    let on_search_activate = move |target: SearchTarget| {
        match target {
            SearchTarget::Page(page) => active_page.set(page),
            // v0.5.2: a settings hit opens the Settings page focused on its
            // category, then scrolls to (and pulses) the exact control row.
            SearchTarget::Setting { category, anchor } => {
                active_page.set(AppPage::Settings);
                settings_focus_for_search.set(Some((category, anchor)));
            }
            SearchTarget::Provider { page, id } => {
                active_page.set(page);
                shortcut_bus_for_search
                    .write()
                    .push(ShortcutRequest::SelectRow(id));
            }
            SearchTarget::Process(name) => {
                active_page.set(AppPage::TrafficWatch);
                shortcut_bus_for_search
                    .write()
                    .push(ShortcutRequest::SelectRow(name));
            }
            SearchTarget::Term => active_page.set(AppPage::Glossary),
        }
    };

    // v0.9.48: the motion classes — the reduce-motion toggle governs
    // the UI MICRO-animations alone now (dropdowns, the sidebar slide,
    // button motion), and the level's OFF rung is the only other arm
    // that silences them ("off turns ALL the animations off"). The
    // retired "reduced" rung no longer carries its own class — the
    // ladder's waterfalls speak through their own per-surface toggles.
    let motion_class = if current_settings.reduced_motion {
        "reduced-motion"
    } else if current_settings.animation_level == "off" {
        "motion-off"
    } else {
        "motion-normal"
    };
    // v0.9.31: the sidebar collapse. `sidebar_collapsed` is the user's toggle
    // (the seam button); the two hover signals drive the PEEK reveal — while
    // the panel is collapsed, moving the pointer over the seam strip (or the
    // toggle button riding inside it) or over the panel itself slides it back
    // in, and it slides away again once the pointer leaves both regions.
    // Event order matters and works in our favour: when the pointer moves
    // from the seam strip into the panel, mouseenter on the panel fires
    // BEFORE mouseleave on the strip, so the "is anything hovered" check
    // never drops between the two.
    //
    // v0.9.34 follow-up: the peek no longer snaps shut the instant the
    // pointer leaves — once the pointer is off BOTH hover regions a grace
    // timer of SIDEBAR_PEEK_GRACE_MS keeps the panel open, and re-entering
    // either region within the window cancels the pending hide. The
    // 18px seam lane is slim, and the hide toggle straddles the seam
    // itself, so a stray flick of the pointer off the lane must never
    // race the user to the toggle; the panel only folds once the pointer
    // has stayed away for the whole grace.
    const SIDEBAR_PEEK_GRACE_MS: u64 = 750;
    let mut sidebar_collapsed = use_signal(|| false);
    let mut sidebar_hover = use_signal(|| false);
    let mut seam_hover = use_signal(|| false);
    // `peek_grace` is true while a pending hide is counting down;
    // `peek_grace_generation` invalidates stale timers (bumped whenever
    // the pointer re-enters a region or the toggle expands the panel, so
    // an old sleeping task can never fold a freshly re-hovered peek).
    let mut peek_grace = use_signal(|| false);
    let mut peek_grace_generation = use_signal(|| 0u64);
    // v0.9.45: `peek_armed` gates the hover reveal after a HIDE (a field
    // report: "when the page is big and I manually hide the sidebar with
    // the hide-sidebar button it disappears, but because the mouse is
    // STILL on the button it comes right back out of hiding — the first
    // press must fully hide it, and only a hover AFTER it has hidden may
    // reveal it again"). The click leaves the pointer straddling the seam
    // exactly where the panel used to be; while the slide-out runs, the
    // WebView's re-hit-tests can re-fire mouseenter on the departing
    // panel (and a mouseleave riding the moving geometry can open the
    // hide grace), so any of those events could pull the cloud straight
    // back into the user's face. A hide — the seam toggle's collapse at
    // wide windows, or the narrow regime's auto-hide — DISARMS the
    // reveal: until the panel has fully finished hiding (the re-arm
    // timer outruns the .34s slide) no hover and no grace event can
    // reopen it. The re-arm then restores the documented hover peek —
    // bring the pointer back to the window edge and the cloud returns.
    const SIDEBAR_PEEK_REARM_MS: u64 = 480;
    let mut peek_armed = use_signal(|| true);
    // v0.9.39→v0.9.42: the NARROW window. A WebView resize watcher reports
    // whether the window is at most 900px wide, and below it the sidebar
    // AUTO-ENTERS the hide-sidebar state: the panel slides out exactly
    // like the seam toggle's collapse and the content takes the whole
    // window. `sidebar_pinned_narrow` is the narrow regime's own reveal:
    // the seam toggle PINNING the cloud open (still floating above the
    // content — the content's size never changes while the window is
    // narrow). Entering the regime clears the pin; leaving it restores
    // the user's own wide-window toggle state untouched.
    // v0.9.41 moved the boundary UP from 880px to 1080px — the width
    // where the retired 190px narrower-sidebar step used to engage —
    // retiring the narrower state outright (the panel keeps its FULL
    // 250px width at every window size; the sidebar only ever resizes
    // vertically).
    // v0.9.42 moves the boundary back DOWN to 900px (a field report:
    // at 1080px the panel hid even at HALF a typical 1920px display —
    // "a bit too early"; the sidebar should stay visible for a
    // smaller window still, so the auto-hide engages only below
    // 900px — comfortably under half-screen at 1920px, while the
    // two-state policy itself is untouched).
    // v0.9.43: the signal itself never needs `mut` — only the watcher's
    // own copy sets it (the render side merely reads), so the needless
    // `mut` (an `unused_mut` warning) is gone.
    let window_narrow = use_signal(|| false);
    let mut sidebar_pinned_narrow = use_signal(|| false);
    let mut window_narrow_for_watcher = window_narrow;
    let mut sidebar_pinned_for_watcher = sidebar_pinned_narrow;
    // v0.9.45: the watcher's own copy of the peek arming — entering the
    // narrow regime is a HIDE (the auto one), so it disarms the reveal
    // for the slide's duration exactly like the seam toggle's manual
    // hide below.
    let mut peek_armed_for_watcher = peek_armed;
    use_future(move || {
        async move {
            let mut eval = document::eval(
                r#"
                const report = () => dioxus.send(window.innerWidth <= 900 ? "narrow" : "wide");
                window.addEventListener("resize", report);
                report();
                "#,
            );
            // No signals are READ inside this future, so it runs once
            // for the shell's lifetime; the local `was_narrow` (not a
            // signal) tracks the regime's edges.
            let mut was_narrow: Option<bool> = None;
            while let Ok(report) = eval.recv::<String>().await {
                let narrow = report == "narrow";
                if was_narrow != Some(narrow) {
                    if narrow {
                        // Entering the narrow regime hides the panel
                        // outright — the auto hide-sidebar state. v0.9.45:
                        // the auto-hide also DISARMS the hover reveal —
                        // the lane slides from the seam toward the window
                        // edge under a possibly stationary pointer and the
                        // departing panel re-hit-tests that pointer
                        // mid-slide; the re-arm timer (past the .34s curve)
                        // restores the peek for a fresh hover afterwards.
                        sidebar_pinned_for_watcher.set(false);
                        peek_armed_for_watcher.set(false);
                        let mut rearm = peek_armed_for_watcher;
                        spawn(async move {
                            tokio::time::sleep(Duration::from_millis(SIDEBAR_PEEK_REARM_MS)).await;
                            rearm.set(true);
                        });
                    }
                    window_narrow_for_watcher.set(narrow);
                    was_narrow = Some(narrow);
                }
            }
        }
    });
    // v0.9.44: the dashboard island PAIRING watcher. A second WebView
    // resize watcher reports whether the window's inner width reaches
    // 60% of the DISPLAY's width (screen.width — the same units
    // innerWidth carries, so the ratio is unit-consistent on every
    // scale factor and monitor): at or above it the four network
    // islands pair two-by-two; below it they stack single-column. (The
    // retired rule — the fixed ≤880px media query, roughly half of a
    // 1920px display — could not follow the screen the way the field
    // report asked: "show them paired when the window is bigger than
    // 60% of the screen, single below".) `dashboard-single` rides the
    // app-body class list as its OWN segment, so the sidebar regime
    // literals stay verbatim; the default is PAIRED (the fresh 1240px
    // window opens past 60% of a typical display) and the watcher's
    // immediate first report lands before the hidden startup window
    // is ever revealed. Like the narrow watcher, no signals are READ
    // inside this future, so it runs once for the shell's lifetime.
    let dashboard_paired = use_signal(|| true);
    let mut dashboard_paired_for_watcher = dashboard_paired;
    use_future(move || {
        async move {
            let mut eval = document::eval(
                r#"
                const report = () => dioxus.send(window.innerWidth >= 0.6 * screen.width ? "paired" : "single");
                window.addEventListener("resize", report);
                report();
                "#,
            );
            while let Ok(report) = eval.recv::<String>().await {
                dashboard_paired_for_watcher.set(report == "paired");
            }
        }
    });
    // v0.9.45: the ISLAND wheel forwarding (a field report: "inside
    // islands like international network, scrolling anywhere in the
    // island scrolls it — instead the island should scroll only by
    // DRAGGING its own scrollbar, and normal wheel scrolling should be
    // for the content page only"). The island scrollboxes (.region-
    // scroll — the four network islands — and .manage-item-list — the
    // Settings manage islands, the same five-row treatment) already
    // paint their own track + thumb (v0.9.29), and the thumb has always
    // been draggable; what changes is the WHEEL routing. A delegated
    // document-level listener intercepts every wheel whose target lies
    // inside one of those scrollboxes, cancels the WebView's native
    // in-island scroll, and carries the delta straight to the page
    // viewport (.page-viewport — the content page's own scroller): the
    // mouse wheel moves the page everywhere — over the page gaps AND
    // over the islands — while each island scrolls ONLY through its
    // scrollbar thumb. Every other scrollable (the dropdown lists, the
    // dialogs, the settings category strip) is untouched: their wheels
    // keep their native behaviour. The listener rides `document` with
    // capture OFF and { passive: false } so preventDefault works; it
    // is installed once for the shell's lifetime (the delegation
    // survives every re-render).
    // v0.9.46: the forwarding is FRAME-BATCHED (a field report: "the
    // scroll over the scrollable islands is a bit janky while the rest
    // is smooth"). The v0.9.45 listener called page.scrollBy once per
    // wheel event — a high-resolution wheel (or a momentum phase) fires
    // several events per frame, so the page walked in several small
    // main-thread layout/paint steps instead of one composited step,
    // reading as jank exactly over the islands. The deltas now
    // ACCUMULATE and a single requestAnimationFrame flush carries the
    // whole frame's movement as ONE scrollBy — the forwarded scroll
    // runs at the compositor's own cadence, matching the native feel
    // over the page itself. The interception, the targets and the
    // passive:false guard are unchanged.
    use_future(move || {
        let mut eval = document::eval(
            r#"
            (() => {
                if (window.__sakuraIslandWheel) { return; }
                window.__sakuraIslandWheel = true;
                let pendingY = 0, pendingX = 0, queued = false;
                const flush = () => {
                    queued = false;
                    if (!pendingY && !pendingX) { return; }
                    const page = document.querySelector(".page-viewport");
                    if (!page) { pendingY = 0; pendingX = 0; return; }
                    page.scrollBy(pendingX, pendingY);
                    pendingY = 0; pendingX = 0;
                };
                document.addEventListener("wheel", (event) => {
                    let node = event.target;
                    if (node && node.nodeType === 3) { node = node.parentElement; }
                    const island = (node && node.closest)
                        ? node.closest(".region-scroll, .manage-item-list")
                        : null;
                    if (!island) { return; }
                    event.preventDefault();
                    const unit = event.deltaMode === 1 ? 16 : (event.deltaMode === 2 ? 100 : 1);
                    pendingY += event.deltaY * unit;
                    pendingX += event.deltaX * unit;
                    if (!queued) { queued = true; requestAnimationFrame(flush); }
                }, { passive: false });
            })();
            "#,
        );
        async move {
            // No messages ever come back — the future stays parked just
            // to keep the eval channel (and with it the installed
            // listener) alive for the shell's lifetime, exactly the way
            // the resize watchers park on their recv loops.
            while eval.recv::<String>().await.is_ok() {}
        }
    });
    let sidebar_collapsed_now = *sidebar_collapsed.read();
    // The effective hidden state: the user's toggle at WIDE windows,
    // the auto-hide (or an un-pinned cloud) at NARROW ones — the pinned
    // cloud is the only visible narrow state, so the peek reveal never
    // applies while it is pinned.
    let window_narrow_now = *window_narrow.read();
    let sidebar_pinned_narrow_now = window_narrow_now && *sidebar_pinned_narrow.read();
    let sidebar_hidden_basis = if window_narrow_now {
        !sidebar_pinned_narrow_now
    } else {
        sidebar_collapsed_now
    };
    let peeking = sidebar_hidden_basis
        && *peek_armed.read()
        && (*sidebar_hover.read() || *seam_hover.read() || *peek_grace.read());
    let app_body_class = if window_narrow_now {
        // v0.9.39: while narrow the panel is ALWAYS the floating cloud
        // (see .sidebar-narrow in main.css) — hidden off the window's
        // inline-start edge, peeked open by the hover, or pinned open by
        // the seam toggle; the content NEVER resizes in this regime.
        if sidebar_pinned_narrow_now {
            "app-body sidebar-narrow sidebar-pinned".to_string()
        } else if peeking {
            "app-body sidebar-narrow sidebar-collapsed sidebar-peek".to_string()
        } else {
            "app-body sidebar-narrow sidebar-collapsed".to_string()
        }
    } else {
        match (sidebar_collapsed_now, peeking) {
            (false, _) => "app-body".to_string(),
            (true, false) => "app-body sidebar-collapsed".to_string(),
            (true, true) => "app-body sidebar-collapsed sidebar-peek".to_string(),
        }
    };
    // v0.9.44: the dashboard pairing regime rides the SAME body element
    // as its own class segment — the sidebar literals above stay
    // verbatim: nothing while paired, " dashboard-single" below 60% of
    // the display (the stacking override in main.css).
    let dashboard_regime_class = if *dashboard_paired.read() {
        ""
    } else {
        " dashboard-single"
    };
    let shell_body_class = format!("{app_body_class}{dashboard_regime_class}");
    let on_toggle_sidebar: EventHandler<()> = Callback::new(move |()| {
        // v0.9.39: in a NARROW window the toggle pins/unpins the floating
        // cloud — the panel stays an overlay either way, the content
        // never resizes — and the wide-window preference follows the pin
        // so the panel returns the way the user left it when the window
        // grows back. At wide windows the toggle is the plain collapse
        // it always was.
        let hidden_after = if *window_narrow.read() {
            let pin = !*sidebar_pinned_narrow.read();
            sidebar_pinned_narrow.set(pin);
            sidebar_collapsed.set(!pin);
            !pin
        } else {
            sidebar_collapsed.with_mut(|collapsed| *collapsed = !*collapsed);
            *sidebar_collapsed.read()
        };
        // Expanding through the button ends any peek outright — hover
        // flags and any pending grace timer included.
        seam_hover.set(false);
        sidebar_hover.set(false);
        peek_grace.set(false);
        peek_grace_generation.with_mut(|count| *count = (*count).wrapping_add(1));
        // v0.9.45: a HIDE disarms the hover reveal — the pointer is
        // still straddling the seam where the button sits, so any
        // re-hit-test mouseenter (or the departing geometry's leave/grace
        // events) must not pull the cloud straight back open; the re-arm
        // timer outruns the .34s slide, so the peek only answers a hover
        // AFTER the panel has fully hidden. An expand re-arms at once —
        // the panel is back in the flow and nothing can peek anyway.
        if hidden_after {
            peek_armed.set(false);
            let mut rearm = peek_armed;
            spawn(async move {
                tokio::time::sleep(Duration::from_millis(SIDEBAR_PEEK_REARM_MS)).await;
                rearm.set(true);
            });
        } else {
            peek_armed.set(true);
        }
    });
    // Starting the hide grace: called when the pointer reports leaving ONE
    // of the two hover regions. The timer only starts once BOTH are clear
    // (the documented event order guarantees the final leave arrives with
    // the other region already false) and only while the panel is actually
    // collapsed; otherwise the peek simply follows the hover as before.
    let mut begin_peek_hide_grace = move || {
        // v0.9.39: "hidden" is the CURRENT regime's state — the narrow
        // auto-hide (an un-pinned cloud) counts exactly like the
        // wide-window collapse, so the narrow peek folds after the same
        // grace instead of snapping shut.
        let hidden_basis = if *window_narrow.read() {
            !*sidebar_pinned_narrow.read()
        } else {
            *sidebar_collapsed.read()
        };
        if !hidden_basis
            || *sidebar_hover.read()
            || *seam_hover.read()
            // v0.9.45: the grace extends an OPEN peek's hide deadline —
            // it never OPENS one. While the reveal is disarmed (the
            // post-hide window, see peek_armed) no peek is open, so a
            // spurious leave from the sliding geometry must not start a
            // countdown that would re-open the panel the moment the
            // re-arm lands.
            || !*peek_armed.read()
        {
            return;
        }
        peek_grace.set(true);
        let generation = peek_grace_generation.with_mut(|count| {
            *count = (*count).wrapping_add(1);
            *count
        });
        spawn(async move {
            tokio::time::sleep(Duration::from_millis(SIDEBAR_PEEK_GRACE_MS)).await;
            // The pointer came back (or the toggle expanded the panel)
            // within the grace window: a newer generation invalidates
            // this timer and the peek stays open.
            if *peek_grace_generation.read() == generation
                && !*sidebar_hover.read()
                && !*seam_hover.read()
            {
                peek_grace.set(false);
            }
        });
    };
    // Re-entering either region: the hover itself holds the peek again and
    // every pending hide timer is invalidated.
    let on_sidebar_mouse_enter: EventHandler<()> = Callback::new(move |()| {
        sidebar_hover.set(true);
        peek_grace.set(false);
        peek_grace_generation.with_mut(|count| *count = (*count).wrapping_add(1));
    });
    let on_sidebar_mouse_leave: EventHandler<()> = Callback::new(move |()| {
        sidebar_hover.set(false);
        begin_peek_hide_grace();
    });
    let on_seam_mouse_enter: EventHandler<()> = Callback::new(move |()| {
        seam_hover.set(true);
        peek_grace.set(false);
        peek_grace_generation.with_mut(|count| *count = (*count).wrapping_add(1));
    });
    let on_seam_mouse_leave: EventHandler<()> = Callback::new(move |()| {
        seam_hover.set(false);
        begin_peek_hide_grace();
    });
    // v0.9.36→v0.9.37: the dock-side search launcher — the magnifier
    // in the island's top inline-end corner (FACING the window-controls
    // dock across the chrome row) opens the global finding menu with a
    // clean query, exactly the behaviour the Ctrl+F chord's
    // "open-search" action carries (the listener's own handler stays
    // untouched).
    let mut search_open_for_launcher = search_open;
    let mut search_query_for_launcher = search_query;
    let on_open_search: EventHandler<()> = Callback::new(move |()| {
        search_query_for_launcher.set(String::new());
        search_open_for_launcher.set(true);
    });
    // The chevron points WHERE the panel goes: collapsing pushes it toward
    // the window edge (« in LTR, » in RTL), expanding pulls it back out.
    // v0.9.39: the glyph follows the CURRENT regime's shown state — the
    // pinned cloud while narrow, the user's own toggle at wide.
    let rtl_interface = direction == "rtl";
    let sidebar_shown_now = if window_narrow_now {
        sidebar_pinned_narrow_now
    } else {
        !sidebar_collapsed_now
    };
    let (sidebar_toggle_glyph, sidebar_toggle_title) = if sidebar_shown_now {
        (
            if rtl_interface { "»" } else { "«" },
            t.sidebar_collapse.to_string(),
        )
    } else {
        (
            if rtl_interface { "«" } else { "»" },
            t.sidebar_expand.to_string(),
        )
    };
    // v0.9.40: the falling-blossom control for the sidebar's midground
    // layer (see ui/petals.rs). v0.9.48 re-cuts the waterfall ladder
    // (a field report): the two PER-SURFACE toggles are the state — the
    // sidebar island's and the content panel's own switches, synced by
    // the level select's presets — while the OFF rung stays a HARD
    // master gate over both. Reduce-motion no longer touches the
    // blossoms (it governs the UI micro-animations alone); the OS
    // reduced-motion preference still downgrades the cadence to the
    // calmer profile. The `shown` flag is the island's on-screen state:
    // the narrow auto-hide and the wide collapse (both with their
    // peek/pin reveals) freeze the emitter while the island is off
    // screen; the ui_scale feeds the geometry mapping; the palette
    // derives the five blossom ink variations from the resolved theme
    // tokens.
    let level_all_off = current_settings.animation_level == "off";
    let base_petal_mode = PetalMotionMode::resolve(
        &current_settings.animation_level,
        *system_reduced_motion.read(),
    );
    let petal_shown = if window_narrow_now {
        sidebar_pinned_narrow_now || peeking
    } else {
        !sidebar_collapsed_now || peeking
    };
    let petal_control = PetalControl {
        // The sidebar island's own waterfall gate — the OFF rung's hard
        // master gate over this surface's own toggle.
        mode: if level_all_off || !current_settings.sidebar_waterfall {
            PetalMotionMode::Off
        } else {
            base_petal_mode
        },
        // v0.9.54: the waterfall's animation family — ONE choice for both
        // surfaces (the persisted waterfall_animation picker).
        kind: WaterfallKind::from_str(&current_settings.waterfall_animation),
        shown: petal_shown,
        ui_scale: current_settings.ui_scale,
        palette: PetalPalette::from_tokens(&token.primary, &token.secondary, &token.label, &token.text),
        surface: PetalSurface::Sidebar,
        // The sidebar's own geometry mapping never reads this field.
        sidebar_in_flow: true,
    };
    // v0.9.46: the CONTENT panel's own blossom control — the CONTENT
    // surface geometry: the content is on screen whenever the window is
    // (no hide state of its own), and the `sidebar_in_flow` input tells
    // the geometry mapping how much of the viewport the sidebar's flow
    // footprint (the island plus its two float gaps) currently takes —
    // every hidden sidebar state (the manual cloud, the narrow auto-
    // hide) leaves the content the whole viewport width. v0.9.48: its OWN
    // waterfall toggle speaks here (the per-surface switch), the same
    // OFF-rung master gate overhead.
    let sidebar_in_flow = !window_narrow_now && !sidebar_collapsed_now;
    let content_petal_control = PetalControl {
        mode: if level_all_off || !current_settings.content_waterfall {
            PetalMotionMode::Off
        } else {
            base_petal_mode
        },
        // v0.9.54: the same ONE family choice — the surfaces are one
        // waterfall system.
        kind: WaterfallKind::from_str(&current_settings.waterfall_animation),
        shown: true,
        ui_scale: current_settings.ui_scale,
        palette: PetalPalette::from_tokens(&token.primary, &token.secondary, &token.label, &token.text),
        surface: PetalSurface::Content,
        sidebar_in_flow,
    };
    let density_class = match current_settings.ui_density.as_str() {
        "compact" => "density-compact",
        "comfortable" => "density-comfortable",
        _ => "density-normal",
    };
    let window_controls_class = if borderless_window {
        "custom-window-controls-enabled"
    } else {
        ""
    };
    let shell_class = format!("app-shell {motion_class} {density_class} {window_controls_class}");
    let current_user = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "user".into());
    // v0.9.22: the small content drag strip — a borderless window gets a
    // slim grab area ABOVE every page, so the window can be moved with the
    // mouse even when the sidebar brand row is collapsed or far away.
    let content_drag_desktop = dioxus::desktop::use_window();
    // v0.9.56: the root carries the resolved APPEARANCE as its own canonical
    // `data-appearance` attribute (mirroring `data-material`) so appearance-
    // branchable paint — like the normal control family's light-mode ink —
    // keys off one root switch instead of sniffing theme tokens.
    let appearance_slug = current_appearance.as_str();

    rsx! {
        // The stylesheet is compiled into the binary (include_str!) and injected
        // as an inline <style> in the document head. A plain `cargo
        // build --release` therefore produces a fully themed, self-contained
        // executable — no external asset files, no working-directory dependency.
        //
        // v0.4.1: this must stay inside the prop-less `BundledStylesheet`
        // component below. Rendering the head Style element inline in `App`
        // rebuilt it on every signal update (traffic, clock, …), and the
        // document layer cannot hot-swap Style props — it logged
        // "Changing the props of `Style {}` is not supported" on every tick.
        // A component with no props is memoised and never re-renders, so the
        // head element is created exactly once.
        BundledStylesheet {}
        // v0.9.9: reveal the hidden startup window once the first themed
        // frame is painted (see the component's doc comment below).
        RevealWindow {}
        // Native window/taskbar title follows the UI language, including
        // live changes made in Settings.
        document::Title { "{t.window_title}" }
        // v0.9.49: `data-material` is the ONE canonical material switch —
        // every Aero/Aqua rule in main.css keys off this root attribute
        // (and the material CSS variables above); no page or component
        // ever branches on the material itself.
        div { class: "{shell_class}", style: "{theme_style}", "dir": "{direction}", "data-material": "{material_slug}", "data-appearance": "{appearance_slug}",
            div { class: "{shell_body_class}",
                Sidebar {
                    active: selected_page,
                    on_navigate,
                    // v0.9.35: the window controls are back INSIDE the
                    // panel — the Sidebar mounts the WindowControlsIsland
                    // corner dock at the floating island's top corner on
                    // its inline-start edge, tucked against the INNER face
                    // of the island's rim (see shell.rs; v0.9.36: the dock
                    // MIRRORS with the interface language; v0.9.37: back
                    // inside the rim with its outer corner curve riding the
                    // island's radius token; v0.9.38: the radius comes down
                    // to 18px, the dock's interior walls carry the rim's
                    // own 3px lighter rim, the ✿ text glyph replaces the
                    // blossom SVG, and the row's button order mirrors with
                    // the interface direction), so the
                    // glyph buttons ride the island and the collapse/peek carry
                    // them with it; the dock-side search launcher faces the
                    // dock from the island's top inline-end corner and
                    // opens the finding menu through on_open_search; the
                    // collapse toggle keeps riding the seam lane below (a
                    // clean breath under the launcher, v0.9.38), and
                    // the panel's top row stays the pure drag strip past
                    // the dock's inline-end wall.
                    // v0.9.45: the persisted window-control skin rides the
                    // dock too — "flower" (the sakura ✿, the unchanged
                    // look) or "mac" (the traffic-light repaint; see the
                    // WindowControlsIsland and the Settings → Appearance
                    // row). The look swaps, the geometry never does.
                    // v0.9.50: the resolved MATERIAL rode with it too —
                    // v0.9.80 retired that prop with the material repaint
                    // ladder (controls never repaint; the dock's plate
                    // keys off the root's data-material alone).
                    control_style: current_settings.window_control_style.clone(),
                    borderless: borderless_window,
                    t,
                    // v0.9.40: the falling-blossom control for the
                    // midground layer (the resolved motion mode, the
                    // island's on-screen state, the UI scale and the
                    // theme-derived palette — see ui/petals.rs).
                    petals: petal_control,
                    on_mouse_enter: Some(on_sidebar_mouse_enter),
                    on_mouse_leave: Some(on_sidebar_mouse_leave),
                    on_open_search,
                }
                main { class: "main-area",
                    // v0.9.46: the content panel's own falling-blossom
                    // midground — the SAME three-layer reading the sidebar
                    // island rides (see shell.rs), with the page stack as
                    // the foreground: a pointer-inert clipping layer
                    // painting strictly BEHIND the content (z 1 under the
                    // page viewport's z 2, see .content-midground-layer and
                    // the .page-viewport stacking rules in main.css), so
                    // the blossoms show through the gaps between the
                    // page's islands and never obscure or intercept a row,
                    // control or scroll. The same settings speak — the
                    // animation ladder and the per-surface waterfall
                    // toggles — and the content geometry maps the box
                    // beside the (possibly hidden) sidebar.
                    ContentMidgroundLayer { control: content_petal_control.clone() }
                    // v0.9.22: a small always-available drag handle above the
                    // content page (borderless windows only — a native title
                    // bar already drags the window). v0.9.32: the hint rides
                    // the in-page tooltip (data-tip), not the native title.
                    // v0.9.34: the grip LINE is a real child element again —
                    // the v0.9.32 data-tip::after rule hijacked the strip's
                    // ::after (the pill), which deleted the visible line and
                    // broke its hover; a dedicated .drag-grip child restores
                    // both.
                    if borderless_window {
                        div {
                            class: "content-drag-strip",
                            // v0.9.48: the grip LINE is the grab target (a
                            // field report: "make the window grabbable ON
                            // that white line and draggable — nothing else
                            // changes: not the handle's size, not its
                            // hover animation, not the theme"). The strip
                            // keeps its height and its quiet look, the
                            // pill keeps its size and its hover glow, and
                            // only the line itself starts the window
                            // drag — the strip's empty shoulders no longer
                            // do.
                            // v0.9.50: the hint bubble rides the grip
                            // ITSELF now (a field report: "the text box
                            // that comes up on hovering the drag handle is
                            // buggy — it should only be shown when you
                            // were ON the handle and hovered, not
                            // somewhere else") — the data-tip/aria pair
                            // moved OFF the 28px strip onto the 120×7
                            // line, so the empty shoulders never float
                            // the bubble any more; the bubble's own look,
                            // placement and delay are untouched.
                            div {
                                class: "drag-grip",
                                "data-tip": "{t.window_drag_hint}",
                                aria_label: "{t.window_drag_hint}",
                                onmousedown: move |_| {
                                    let _ = content_drag_desktop.window.drag_window();
                                },
                            }
                        }
                    }
                    div { class: "page-viewport",
                        {match selected_page {
                            AppPage::Dashboard => rsx! { DashboardPage { providers: current_providers, snapshot: current_snapshot, environment: current_environment, settings: current_settings.clone(), catalog: current_catalog.clone(), t, on_refresh, on_pause, on_save, on_catalog, unfrozen_groups } },
                            AppPage::Configs => rsx! { ConfigsPage { links: current_config_links.clone(), files: current_configs_files.clone(), scan_stats: current_configs_stats.clone(), progress: current_configs_progress.clone(), busy: current_configs_busy, fetching: current_configs_fetching, sources_processed: current_sources_processed, sources_failed: current_sources_failed, sources_total: current_sources_total, passwords: current_npv_passphrases, t, on_cancel: on_configs_cancel, on_scan_local: on_configs_scan, on_fetch_remote: on_configs_fetch_remote, on_copy_all: on_configs_copy, on_passwords_change: on_configs_passwords_change, on_clear: on_configs_clear, on_delete_file: on_configs_delete_file } },
                            AppPage::Mirrors => rsx! { MirrorsPage { providers: current_providers, snapshot: current_snapshot, settings: current_settings.clone(), system_scan: current_system_scan, system_busy: is_system_busy, t, on_test_system: on_test_system_mirrors, on_save } },
                            AppPage::SpeedTest => rsx! { SpeedTestPage { result: current_speed_result, busy: is_speed_busy, privacy: current_settings.privacy_mode, error: current_speed_error, progress: current_speed_progress, endpoint_mode: current_speed_mode, endpoints: current_speed_endpoints, t, on_run: on_run_speedtest, on_cancel: on_cancel_speedtest, on_mode_change: on_speed_mode_change, on_refresh_endpoints: on_refresh_speed_endpoints } },
                            AppPage::TrafficWatch => rsx! { TrafficWatchPage { snapshot: current_traffic, privacy: current_settings.privacy_mode, busy: is_traffic_busy, paused: *traffic_paused.read(), measuring: is_usage_measuring, usage_session: current_usage_session, usage_last: current_usage_last, usage_lifetime: current_usage_lifetime, identities: current_proc_identity, t, on_refresh: on_refresh_traffic, on_toggle_pause: on_toggle_traffic_pause, on_toggle_usage } },
                            AppPage::SshControl => rsx! { SshControlPage { overview: current_hosts, sessions: current_ssh_sessions, history: current_ssh_history, keys: current_ssh_keys, authorized: current_ssh_authorized, audit: current_ssh_audit, connect_error: current_ssh_connect_error, server_action_error: current_ssh_server_action_error, privacy: current_settings.privacy_mode, current_user, settings: current_settings.clone(), t, on_save, on_refresh: on_refresh_ssh, on_server_action: on_ssh_server_action, on_connect: on_ssh_connect, on_history_delete: on_ssh_history_delete, on_history_rename: on_ssh_history_rename, on_generate_key, on_copy_text: on_copy_text, on_install_key_remote: on_install_key_remote, on_add_authorized: on_add_authorized, on_revoke_authorized: on_revoke_authorized, on_audit: on_ssh_audit, on_privileged_audit, on_baseline } },
                            AppPage::Diagnostics => rsx! { DiagnosticsPage { tools: current_diagnostics, t, on_refresh: on_refresh_diagnostics } },
                            AppPage::Settings => rsx! { SettingsPage { settings: current_settings.clone(), save_error: current_settings_error, t, on_save, catalog: current_catalog.clone(), on_catalog, metrics: current_item_metrics.clone(), manage_sorts, config_preferences: current_config_preferences.clone(), configs_busy: current_configs_busy, on_vpn_add_folder, on_vpn_remove_folder, on_vpn_restore_folders, on_vpn_add_source, on_vpn_edit_source, on_vpn_remove_source, on_vpn_toggle_source, on_vpn_refresh_source, on_vpn_refresh_all_sources, on_vpn_toggle_remove_after, focus: settings_focus } },
                            AppPage::Glossary => rsx! { GlossaryPage { t } },
                            AppPage::Shortcuts => rsx! { ShortcutsPage { t } },
                            AppPage::About => rsx! { AboutPage { tools: current_diagnostics, t, on_refresh: on_refresh_diagnostics, on_navigate, install_note: current_install_note, install_busy: is_install_busy, on_install: on_install_app, switch_note: current_switch_note.clone(), switch_busy: is_switch_busy, on_switch_interface, about_action, on_check_update: on_about_check, on_open_update: on_open_update, update_interval_days: current_update_interval_days, on_set_update_interval } },
                            AppPage::Uninstall => rsx! { UninstallPage { items: current_cleanup_items, removed_note: current_cleanup_removed, backup_note: current_cleanup_backup_note, busy: is_cleanup_busy, t, on_clean: on_clean_uninstall } },
                        }}
                    }
                }
                // v0.9.31: the seam strip — the hover lane that peeks a
                // collapsed panel open until the pointer leaves the seam
                // area. v0.9.35: with the floating island the lane tracks
                // the panel's content-side boundary (the --sidebar-float-gap
                // keeps the 18px strip glued to the island's edge through
                // every width state and the collapse/peek slide).
                // v0.9.36: the lane is full-height in BOTH directions —
                // the window-controls dock mirrors with the interface
                // language now (top-right in RTL), so it sits on the
                // lane's OPPOSITE side there and the invisible strip can
                // never swallow the blossoms' clicks in either direction.
                // v0.9.34: the collapse toggle rides the lane's TOP,
                // straddling the divider line itself ("on the sidebar
                // line") — always visible in both states: expanded it sits
                // on the seam, collapsed the lane (and the toggle with it)
                // hugs the window edge, so the collapse is never a dead
                // end and no extra floating button is needed. Hovering the
                // toggle is hovering the lane (it is a child), so the
                // v0.9.31 peek behaviour is preserved exactly.
                //
                // v0.9.41→v0.9.42: while the window is NARROW the toggle
                // button is ALWAYS RENDERED but DISABLED — the panel
                // auto-hid with the regime, so the toggle must never
                // cycle the pin/unpin rhythm there (the v0.9.41 leftover
                // button at small windows bred layout bugs — it straddled
                // the seam half-behind the floating cloud); but hiding it
                // outright left nothing on screen marking WHERE to hover
                // for the reveal (a field report: with the button gone,
                // the edge to bring the pointer to was invisible too).
                // So the button stays as the landmark: rendered at the
                // seam in every regime, dimmed and click-inert while
                // narrow, live again once the window grows back past
                // 900px, where the plain wide-window collapse rhythm
                // (button always visible in both states) resumes
                // untouched. The LANE itself keeps exactly its handlers:
                // the full-height hover strip still peeks the auto-hidden
                // cloud open while the pointer is near the window's
                // inline-start edge, so hovering the (disabled) landmark
                // is hovering the lane — the sidebar never becomes
                // unreachable at small sizes.
                div {
                    class: "sidebar-hover-zone",
                    onmouseenter: move |_: MouseEvent| on_seam_mouse_enter.call(()),
                    onmouseleave: move |_: MouseEvent| on_seam_mouse_leave.call(()),
                    button {
                        class: "sidebar-collapse-toggle",
                        r#type: "button",
                        disabled: window_narrow_now,
                        "data-tip": "{sidebar_toggle_title}",
                        aria_label: "{sidebar_toggle_title}",
                        aria_pressed: if sidebar_shown_now { "false" } else { "true" },
                        onclick: move |_| on_toggle_sidebar.call(()),
                        "{sidebar_toggle_glyph}"
                    }
                }
            }
            if *search_open.read() {
                FindingMenu {
                    entries: search_entries.read().clone(),
                    open: search_open,
                    query: search_query,
                    kind_filter: search_kind_filter,
                    t,
                    on_activate: on_search_activate,
                }
            }
            // v0.9.9: a failed interface switch (F1 / About `Switch to TUI`)
            // explains itself on EVERY page. The note used to render only
            // inside the About page, so a failure triggered from the
            // dashboard or any other page was invisible — F1 appeared to do
            // nothing. The About page keeps its own inline note; this toast
            // covers every other page and clears on click.
            if !current_switch_note.is_empty() && selected_page != AppPage::About {
                div {
                    class: "switch-failure-toast",
                    role: "status",
                    onclick: move |_| switch_note_dismiss.set(String::new()),
                    "{current_switch_note}"
                }
            }
            // v0.9.63→v0.9.70: the update center's one popup rides above
            // every page — the startup check's local offer, the Installed
            // button's GitHub check (spinning blossom → found update →
            // download → install), and the Update button's re-opened offer
            // all live here. The dialog renders nothing while the phase is
            // Hidden.
            if current_update_phase != UpdateDialogPhase::Hidden {
                UpdateDialog {
                    subject: current_update_subject,
                    phase: current_update_phase,
                    t,
                    on_accept: on_update_accept,
                    on_dismiss: on_update_dismiss,
                }
            }
            // Borderless windows (Sakura chrome) get the transparent resize
            // edges; a native title bar brings its own OS resizing.
            if borderless_window { WindowResizeHandles {} }
        }
    }
}

/// v0.9.9: reveal the hidden startup window. `main` creates the window with
/// `with_visible(false)`, so the GTK window cannot flash its default white
/// surface before the WebView has rendered the themed canvas. Both startup
/// roots — the product shell (`App`) and the bootstrap Requirements screen
/// (`RequirementsRoot`) — mount this component, so the window appears
/// whichever screen starts. The short yield after mount lets the initial
/// edits reach the WebView and paint one full themed frame before the window
/// becomes visible.
#[component]
fn RevealWindow() -> Element {
    let desktop = dioxus::desktop::use_window();
    use_hook(move || {
        let desktop = desktop.clone();
        spawn(async move {
            tokio::time::sleep(Duration::from_millis(60)).await;
            desktop.window.set_visible(true);
        });
    });
    rsx! {}
}

/// v0.4.0: fonts bundled from assets/custom_fonts/ are prepended as
/// @font-face rules so Persian renders with the shipped font everywhere —
/// independent of what the operating system has installed.
///
/// v0.4.1: isolated in a prop-less component so Dioxus memoises it. The App
/// shell re-renders on every monitor tick; re-rendering the head Style
/// element inline in App made the document layer attempt (unsupported)
/// Style prop updates, which logged a warning per tick. With no props this
/// component — and the Style element inside it — renders exactly once.
#[component]
fn BundledStylesheet() -> Element {
    let stylesheet = format!(
        "{}\n{}",
        crate::gui_assets::font_face_css(),
        include_str!("../../../../assets/main.css")
    );
    rsx! { document::Style { {stylesheet} } }
}

/// Forward one page-scoped keyboard request onto the shared bus, but only
/// when the active page actually implements it.
fn push_page_request(
    page: AppPage,
    request: &ShortcutRequest,
    mut bus: Signal<Vec<ShortcutRequest>>,
) {
    if request_allowed_for_page(page, request) {
        bus.write().push(request.clone());
    }
}

fn step_theme_slug(current: &str, delta: isize) -> String {
    let catalogue = themes();
    if catalogue.is_empty() {
        return current.to_string();
    }
    let index = catalogue
        .iter()
        .position(|theme| theme.slug == current)
        .unwrap_or(0) as isize;
    let length = catalogue.len() as isize;
    catalogue[(index + delta).rem_euclid(length) as usize]
        .slug
        .to_string()
}

/// v0.9.45: the four scan-group flags as a fixed order — [global
/// providers, inside providers, global sites, inside sites] — the order
/// the per-group unfreeze overrides and the dashboard's four islands
/// share. Index i of the unfreeze slots addresses the same group.
type ScanGroupFlags = [bool; 4];

/// v0.9.45: the scan groups that actually run — the SAVED flags while
/// the monitor runs, and while it is PAUSED only the groups whose
/// unfreeze slots are set (a paused monitor with an unfrozen island
/// scans that island and nothing else). The saved settings themselves
/// are never rewritten by the pause machinery.
fn effective_scan_flags(
    settings: &Settings,
    paused: bool,
    unfrozen: &ScanGroupFlags,
) -> ScanGroupFlags {
    [
        settings.scan_global_providers && (!paused || unfrozen[0]),
        settings.scan_inside_providers && (!paused || unfrozen[1]),
        settings.scan_global_sites && (!paused || unfrozen[2]),
        settings.scan_inside_sites && (!paused || unfrozen[3]),
    ]
}

/// v0.9.45: the plain SAVED flags — the manual refresh's explicit full
/// sweep ("probe everything the user has switched on, pause
/// notwithstanding"), the exact set the pre-v0.9.45 scans always rode.
fn plain_scan_flags(settings: &Settings) -> ScanGroupFlags {
    [
        settings.scan_global_providers,
        settings.scan_inside_providers,
        settings.scan_global_sites,
        settings.scan_inside_sites,
    ]
}

fn start_scan(
    settings: Signal<Settings>,
    providers: Signal<Vec<Provider>>,
    mut snapshot: Signal<ScanSnapshot>,
    mirrors_only: bool,
    manual: bool,
    scan_flags: ScanGroupFlags,
) {
    // The scheduler never scans while paused; a manual refresh still may.
    // v0.9.45: the pause gate honours the per-group unfreeze — while the
    // monitor is paused, a scan carrying at least one unfrozen group
    // still runs (that group's providers and nothing else ride it).
    if snapshot.read().is_running
        || (snapshot.read().paused && !manual && !scan_flags.iter().any(|&on| on))
    {
        return;
    }
    let mut config = settings.read().clone();
    if mirrors_only {
        config.scan_global_providers = false;
        config.scan_global_sites = false;
        config.scan_inside_providers = false;
        config.scan_inside_sites = false;
    }
    // v0.9.45: the probe set rides the EFFECTIVE group flags — while the
    // monitor is paused with unfreeze slots set, only those islands'
    // providers are probed; the target list itself (row retention below)
    // still carries EVERY catalog provider so the frozen islands keep
    // their last rows exactly as the v0.9.29 pause semantics promise.
    let mut scan_config = config.clone();
    scan_config.scan_global_providers = scan_flags[0];
    scan_config.scan_inside_providers = scan_flags[1];
    scan_config.scan_global_sites = scan_flags[2];
    scan_config.scan_inside_sites = scan_flags[3];
    let targets = providers
        .read()
        .iter()
        .filter(|provider| !mirrors_only || provider.group == crate::model::ProviderGroup::Mirrors)
        .cloned()
        .collect::<Vec<_>>();
    let history_limit = config.history_window.clamp(3, 200);
    snapshot.with_mut(|state| {
        if !mirrors_only {
            // v0.9.29: rows survive a PAUSE — only targets that no longer
            // exist (a prefix switch) lose their samples. A paused group's
            // island keeps its rows frozen at the last values, dimmed,
            // with the heading pill reading "paused".
            state.retain_existing(&targets);
        }
        state.is_running = true;
        state.started_at = Some(Local::now());
        state.last_error = None;
    });
    spawn(async move {
        let results = scan_providers(&targets, &scan_config).await;
        snapshot.with_mut(|state| {
            for result in results {
                // Rolling RTT samples feed the provider details statistics.
                if let Some(latency) = result.latency_ms {
                    let trail = state
                        .rtt_history
                        .entry(result.provider_id.clone())
                        .or_default();
                    trail.push_back(latency);
                    while trail.len() > history_limit {
                        trail.pop_front();
                    }
                }
                let trail = state.history.entry(result.provider_id.clone()).or_default();
                trail.push_back(result.status);
                while trail.len() > history_limit {
                    trail.pop_front();
                }
                state.results.insert(result.provider_id.clone(), result);
            }
            state.completed_at = Some(Local::now());
            state.is_running = false;
        });
    });
}

/// v0.9.17: the ONE Traffic Watch collection path — the scheduler, the
/// manual Refresh control and the shared Ctrl+R shortcut all land here.
/// Collects the connection inventory, then resolves the process identity
/// (category + icon data URI) for every process name the map has not
/// seen. The core caches per name, so steady-state refreshes resolve
/// nothing; only first appearances touch the desktop-entry index.
fn refresh_traffic_with_identity(
    settings: Signal<Settings>,
    environment: Signal<EnvironmentSnapshot>,
    traffic: Signal<crate::model::TrafficSnapshot>,
    mut traffic_busy: Signal<bool>,
    proc_identity: Signal<std::collections::HashMap<String, ProcessIdentity>>,
) {
    if *traffic_busy.read() {
        return;
    }
    traffic_busy.set(true);
    let config = settings.read().clone();
    let tunnel_active = !environment.read().vpn_interface.is_empty();
    let mut target = traffic;
    let mut busy = traffic_busy;
    let mut identity_signal = proc_identity;
    spawn(async move {
        let snapshot = collect_traffic(&config, tunnel_active).await;
        // v0.9.26: the identity set covers the row owners AND the local
        // apps they connect to (`peer_app` — the provider on a proxied
        // row, a local service otherwise): the arrow target needs the
        // target app's icon, and a provider whose every socket was
        // dropped as a duplicate leg has no row of its own to ride on.
        // v0.9.27: the RIDER apps (`proxy_clients` — the traffic an
        // engine's upstream socket carries) join the set: the sub-rows
        // inside an engine's dropdown lead with the rider's icon
        // instead of the generic globe.
        let mut seen = std::collections::HashSet::new();
        let mut wanted: Vec<(String, String)> = Vec::new();
        for connection in &snapshot.connections {
            if seen.insert(connection.process.clone()) {
                wanted.push((connection.process.clone(), connection.pid.clone()));
            }
            if let Some(peer) = &connection.peer_app {
                if seen.insert(peer.process.clone()) {
                    wanted.push((peer.process.clone(), peer.pid.clone()));
                }
            }
            for client in &connection.proxy_clients {
                if seen.insert(client.clone()) {
                    // A rider is named without a PID — the identity
                    // pipeline resolves by process name alone.
                    wanted.push((client.clone(), String::new()));
                }
            }
        }
        let wanted: Vec<(String, String)> = wanted
            .into_iter()
            .filter(|(name, _)| !identity_signal.read().contains_key(name))
            .collect();
        if !wanted.is_empty() {
            let resolved = tokio::task::spawn_blocking(move || {
                wanted
                    .into_iter()
                    .map(|(name, pid)| (name.clone(), process_identity(&name, &pid)))
                    .collect::<std::collections::HashMap<_, _>>()
            })
            .await
            .unwrap_or_default();
            identity_signal.write().extend(resolved);
        }
        target.set(snapshot);
        busy.set(false);
    });
}

#[allow(clippy::too_many_arguments)]
fn refresh_ssh(
    paths: Signal<AppPaths>,
    settings: Signal<Settings>,
    mut overview: Signal<SshServerStatus>,
    mut sessions: Signal<Vec<SshSession>>,
    mut history: Signal<Vec<SshHistoryEntry>>,
    mut keys: Signal<Vec<crate::services::ssh::SshKeyInfo>>,
    mut authorized: Signal<Vec<crate::services::ssh::AuthorizedKeyEntry>>,
) {
    let history_path = paths.read().ssh_history_file();
    let config = settings.read().clone();
    spawn(async move {
        let status = collect_ssh_overview().await;
        let session_list = collect_ssh_sessions(&status, &config).await;
        let key_list = public_keys_with_fingerprints().await;
        let authorized_list = ssh::list_authorized_keys();
        let history_list = ssh::load_ssh_history(&history_path);
        overview.set(status);
        sessions.set(session_list);
        keys.set(key_list);
        authorized.set(authorized_list);
        history.set(history_list);
    });
}

/// GUI side of the interface switch. About's `Switch to TUI` action and the
/// F1 chord run the ONE shared Core routine (v0.9.7, Blueprint 4.2.0
/// §21.10): flip the saved default to the terminal interface, spawn the
/// product launcher detached (it opens the terminal interface fresh on its
/// home screen), and close this window. A failed switch explains itself and
/// the GUI stays open with the previous default restored. (v0.9.12: these
/// two are the ONLY switch paths — the Settings choice and the installer's
/// Default Interface island are gone.)
fn switch_to_tui(_settings: &Settings, _persist_default: bool) -> Result<(), String> {
    use sakura_netscope_core::cli::Frontend;
    sakura_netscope_core::services::handoff::restart_in_frontend(Frontend::Tui)
}

/// v0.7.0 (Blueprint 4.1.0 §21.9): the GUI bootstrap root. The Requirements
/// screen mounts instead of the product shell; completing it transitions
/// into the ordinary application inside the same window. Both expose the
/// same requirement rows, classes, statuses and recovery operations as the
/// TUI bootstrap — only the presentation differs.
#[component]
pub fn RequirementsRoot() -> Element {
    let mut started = use_signal(|| false);
    // v0.9.9: the bootstrap root reveals the hidden window too — without
    // this, a launcher `--requirements` start would stay invisible until the
    // user completed the wizard and `App` mounted.
    rsx! {
        RevealWindow {}
        if *started.read() {
            App {}
        } else {
            RequirementsScreen { on_start: move |_| started.set(true) }
        }
    }
}

#[component]
fn RequirementsScreen(on_start: EventHandler<()>) -> Element {
    let requirements = use_signal(services::requirements::collect_requirements);
    // v0.9.22: the first-run screen's preferences are LIVE — the settings
    // live in a signal, so the new Language / Theme dropdowns re-theme and
    // re-translate this very island the moment they change (no restart, no
    // page reload). Every derived value below reads the signal each render.
    let mut live_settings = use_signal(|| {
        AppPaths::discover()
            .load_settings()
            .unwrap_or_else(|_| Settings::default_for_system())
    });
    // v0.9.19: the Default interface dropdown replaces the old Run GUI /
    // Run TUI button pair — the choice persists immediately (the launcher
    // reads it on every launch) and the single Start button runs it.
    let mut interface = use_signal(|| "gui".to_string());
    let note = use_signal(String::new);
    // v0.9.19: the install dialog — the exact About-page install flow
    // (same component, same perform_install code), reachable from setup.
    // v0.9.71: the dialog is the SHARED InstallDialog component now; the
    // checkbox state lives inside it, and the "Keep updated" dropdown
    // persists through the setup shell's own save path.
    let mut install_open = use_signal(|| false);
    let install_note = use_signal(String::new);
    let install_busy = use_signal(|| false);

    // A themed shell: the same stylesheet and CSS variable vocabulary the
    // product uses, resolved from the stored (or family-default) theme.
    let settings = live_settings.read().clone();
    let appearance = resolve_appearance_mode(
        &settings.appearance,
        crate::platform::system_preferred_appearance(),
    );
    let token = resolve_theme(&settings.theme, appearance);
    // v0.9.49: the first-run shell resolves the SAME material layer from
    // the stored settings — the setup screen wears the user's material
    // exactly like the main shell (the root div below carries the same
    // canonical data-material attribute). v0.9.54: Aero and Aqua resolve
    // at the FIXED 50% here too — the slider retired with its setting.
    let material = resolve_material(
        &token,
        appearance,
        MaterialStyle::from_str(&settings.material_style),
        MATERIAL_TRANSPARENCY_PERCENT,
    );
    let material_slug = material.style.as_str();
    let lang = Language::from_code(&settings.language);
    let direction = lang.dir();
    let t = texts(lang);
    let theme_style = format!(
        "--canvas:{};--island:{};--elevated:{};--input:{};--hover:{};--selected:{};--text:{};--text-dim:{};--primary:{};--secondary:{};--label:{};--ok:{};--warn:{};--error:{};--muted:{};--trunk:{};--border:{};--border-dim:{};--window-chrome-bg:{};--window-chrome-text:{};--window-chrome-border:{};--ui-scale:{};--font-family:{};--font-scale:{};--line-height-scale:{};--color-scheme:{};--button-text:{};--overlay-scrim:{};--card-shadow:{};",
        token.canvas,
        token.island,
        token.elevated,
        token.input,
        token.hover,
        token.selected,
        token.text,
        token.text_dim,
        token.primary,
        token.secondary,
        token.label,
        token.ok,
        token.warn,
        token.error,
        token.muted,
        token.trunk,
        token.border,
        token.border_dim,
        token.window_chrome_background,
        token.window_chrome_text,
        token.window_chrome_border,
        settings.ui_scale,
        lang.font_stack(&settings.font_family),
        settings.font_size as f32 / 13.0,
        settings.line_height / 1.45,
        appearance.as_str(),
        token.button_text,
        if matches!(appearance, Appearance::Dark) {
            "rgba(10, 9, 14, 0.76)"
        } else {
            "rgba(244, 243, 248, 0.76)"
        },
        if matches!(appearance, Appearance::Dark) {
            "rgba(5, 4, 9, 0.55)"
        } else {
            "rgba(56, 52, 68, 0.38)"
        },
    );
    let theme_style = format!("{theme_style}{}", material.css_vars);

    let rows = requirements.read().clone();
    // v0.9.19: the classes are COLUMNS now — the network-environment look:
    // one column per class, head first, name + installed status per row.
    let groups: Vec<(
        services::requirements::RequirementClass,
        Vec<&services::requirements::Requirement>,
    )> = services::requirements::RequirementClass::DISPLAY_ORDER
        .into_iter()
        .map(|class| {
            (
                class,
                rows.iter()
                    .filter(|row| row.class == class)
                    .collect::<Vec<_>>(),
            )
        })
        .filter(|(_, group)| !group.is_empty())
        .collect();
    let gui_blocked =
        services::requirements::frontend_gate(sakura_netscope_core::cli::Frontend::Gui, &rows);
    let tui_blocked =
        services::requirements::frontend_gate(sakura_netscope_core::cli::Frontend::Tui, &rows);
    let selected_now = interface.read().clone();
    let blocked_now: Vec<&'static str> = if selected_now == "tui" {
        tui_blocked.clone()
    } else {
        gui_blocked.clone()
    };
    let blocked_names = rows
        .iter()
        .filter(|row| blocked_now.contains(&row.id))
        .map(|row| row.name)
        .collect::<Vec<_>>()
        .join(", ");
    let interface_label_now = if selected_now == "tui" {
        t.setup_interface_tui
    } else {
        t.setup_interface_gui
    };
    let unavailable_note = if blocked_now.is_empty() {
        String::new()
    } else {
        format!("{interface_label_now}: {blocked_names}")
    };
    let run_settings = settings.clone();
    let mut run_note = note.clone();
    // v0.9.22: the two live preference dropdowns — Language and Theme. The
    // choices save to disk AND update the live_settings signal, so this
    // island re-renders in the new language/theme instantly.
    let theme_options: Vec<(String, String)> = themes()
        .iter()
        .map(|theme| (theme.slug.to_string(), t.theme_name(theme.name).to_string()))
        .collect();
    let language_options: Vec<(String, String)> = vec![
        ("en".to_string(), Language::En.native_name().to_string()),
        ("fa".to_string(), Language::Fa.native_name().to_string()),
    ];
    let mut apply_preference = move |mut next: Settings| {
        next.validate();
        if AppPaths::discover().save_settings(&next).is_ok() {
            live_settings.set(next);
        }
    };
    let language_settings = settings.clone();
    let theme_settings = settings.clone();
    // One snapshot per action handler (the Copy-capture pattern the rest of
    // the settings pages already uses).
    let start_gate = blocked_now.clone();
    let start_gate_for_disabled = blocked_now.clone();
    let start_interface = selected_now.clone();
    let start_settings = run_settings.clone();
    let t_for_start = t;
    // The install handler — the exact code path the About page runs
    // (v0.9.71: including the CUSTOM folder and the tidy-up, which live in
    // the shared InstallDialog both flows render now).
    let install_note_signal = install_note;
    let mut install_busy_signal = install_busy;
    let on_install_setup = move |options: crate::platform::desktop_entry::InstallOptions| {
        if *install_busy_signal.read() {
            return;
        }
        install_busy_signal.set(true);
        let mut note = install_note_signal;
        let mut busy = install_busy_signal;
        let texts_now = t_for_start;
        spawn(async move {
            let outcome = tokio::task::spawn_blocking(move || {
                crate::platform::desktop_entry::perform_install(options)
            })
            .await
            .unwrap_or_default();
            note.set(match outcome {
                crate::platform::desktop_entry::InstallOutcome::Done {
                    path,
                    trashed_original,
                } => texts_now.install_done_note(&path, trashed_original.is_some()),
                crate::platform::desktop_entry::InstallOutcome::NothingSelected => {
                    texts_now.install_nothing_selected.to_string()
                }
                crate::platform::desktop_entry::InstallOutcome::NeedsAppImage => {
                    texts_now.install_needs_appimage.to_string()
                }
            });
            busy.set(false);
        });
    };

    // v0.9.71: the setup shell's own scheduled-check dropdown save — the
    // first-run install dialog carries the same "Keep updated" choice,
    // persisted through the setup shell's live settings signal so the
    // first launch already knows the schedule.
    let on_set_update_interval_setup = {
        let mut live_settings = live_settings;
        move |days: u64| {
            let mut next = live_settings.read().clone();
            if next.update_check_interval_days == days {
                return;
            }
            next.update_check_interval_days = days;
            next.validate();
            live_settings.set(next.clone());
            let _ = crate::persistence::AppPaths::discover().save_settings(&next);
        }
    };

    // v0.9.51: the SETUP screen's own waterfall (a field report: "add
    // the waterfall animation to setup"). The same falling-blossom
    // midground the product shell rides, mounted behind the requirements
    // island across the whole setup viewport — the setup has no sidebar,
    // so the CONTENT surface geometry with sidebar_in_flow=false maps
    // the full window, and the SAME settings speak (the animation
    // level's presets and OFF rung as the hard master gate, the
    // content-surface waterfall toggle). The palette
    // derives from the same resolved tokens the setup island paints
    // with, so the blossoms follow the Theme dropdown's live choice.
    let setup_level_all_off = settings.animation_level == "off";
    let setup_petal_mode = if setup_level_all_off || !settings.content_waterfall {
        PetalMotionMode::Off
    } else {
        PetalMotionMode::resolve(
            &settings.animation_level,
            crate::platform::system_prefers_reduced_motion(),
        )
    };
    let setup_petal_control = PetalControl {
        mode: setup_petal_mode,
        // v0.9.54: the setup waterfall flies the SAME animation family
        // the Settings picker chose (one choice, one waterfall system).
        kind: WaterfallKind::from_str(&settings.waterfall_animation),
        shown: true,
        ui_scale: settings.ui_scale,
        palette: PetalPalette::from_tokens(&token.primary, &token.secondary, &token.label, &token.text),
        surface: PetalSurface::Content,
        // The setup screen owns the whole viewport — no sidebar anywhere.
        sidebar_in_flow: false,
    };
    // v0.9.51: the Style dropdown's own material options (a field
    // report: "next to the dropdowns add a style dropdown too, so it
    // can be picked from setup") — the same three-material list the
    // Settings → Theme & surfaces picker rides, applied through the
    // same live_preference writer so the choice re-themes THIS screen
    // instantly (the root div's data-material + the material variables
    // re-resolve with it) and persists for the next launch.
    let material_options: Vec<(String, String)> = vec![
        ("default".to_string(), t.opt_material_default.to_string()),
        ("aero".to_string(), t.opt_material_aero.to_string()),
        ("aqua".to_string(), t.opt_material_aqua.to_string()),
    ];
    let material_settings = settings.clone();
    // The interface dropdown's own closure captures the settings snapshot
    // by move further below — snapshot the style VALUE for this select's
    // live value prop before that.
    let setup_material_now = settings.material_style.clone();
    // v0.9.22: the slim drag strip at the top of the setup screen — a
    // borderless window needs a grab area over its content too, not only
    // the sidebar brand row. Only shown when the Sakura chrome owns the
    // window (a native title bar brings its own OS drag area).
    let setup_borderless =
        !settings.use_native_title_bars && crate::platform::custom_window_controls_supported();
    let drag_desktop = dioxus::desktop::use_window();
    // v0.9.56: the setup shell's own appearance + control choices for the
    // window-control dock below — the same persisted family the product
    // shell's corner dock paints with. v0.9.80: the material prop left
    // with the repaint ladder (controls never repaint).
    let setup_appearance_slug = appearance.as_str();
    let setup_control_style = settings.window_control_style.clone();

    rsx! {
        BundledStylesheet {}
        document::Title { "Sakura NetScope — Setup" }
        div { class: "app-shell density-normal motion-normal", style: "{theme_style}", "dir": "{direction}", "data-material": "{material_slug}", "data-appearance": "{setup_appearance_slug}",
            // v0.9.22: a small always-available drag handle above the
            // content — the window can be moved from here with the mouse.
            // v0.9.34: the grip line is a real .drag-grip child (the
            // data-tip::after rule retired the strip's old ::after pill).
            // v0.9.48: the grip LINE is the grab target here too, exactly
            // as the main shell's strip (the field report) — the strip's
            // shoulders no longer drag the window.
            // v0.9.50: the hint bubble rides the grip ITSELF here too —
            // the data-tip/aria pair moved off the strip onto the line,
            // so only hovering the pill floats the bubble.
            if setup_borderless {
                div {
                    class: "content-drag-strip",
                    div {
                        class: "drag-grip",
                        "data-tip": "{t.window_drag_hint}",
                        aria_label: "{t.window_drag_hint}",
                        onmousedown: move |_| {
                            let _ = drag_desktop.window.drag_window();
                        },
                    }
                }
            }
            // v0.9.20: setup-viewport — the first-run screen scrolls and
            // CENTERS its island instead of pinning it to the top-left
            // corner (see .requirements-screen in main.css).
            div { class: "app-body setup-viewport",
                div { class: "page-stack requirements-screen",
                    // v0.9.19: ONE island — everything the first-run screen
                    // has to say lives in "setup", grouped like the network
                    // environment island: one column per requirement class,
                    // each row just the name and its installed state.
                    Island { title: t.setup_island.to_string(),
                        // v0.9.56: the SETUP screen's window controls — the
                        // SAME corner dock the product shell rides (a field
                        // report: "you can't maximise, minimise or close the
                        // window on setup"). The dock anchors against THIS
                        // island (see the .requirements-screen rules in
                        // main.css: the island is its positioned anchor and
                        // the heading clears the dock's box), carries the
                        // persisted control family, and — like
                        // the sidebar's dock — doubles as a drag handle.
                        if setup_borderless {
                            WindowControlsIsland { t: *t, control_style: setup_control_style.clone() }
                        }
                        // v0.9.51: the setup island's own falling-blossom
                        // stage — the SIDEBAR's exact three-layer reading
                        // (see shell.rs): the pointer-inert, clipping
                        // midground rides INSIDE the island's content as
                        // its first child (z 1 over the island's opaque
                        // surface) with every content block above it
                        // (z 2, positioned) — the blossoms visibly fall
                        // ACROSS the setup island's face, through the
                        // gaps between the requirement rows and around
                        // the footer, and never obscure or intercept a
                        // row, control or dropdown. The geometry maps the
                        // whole window; the stage's own clip keeps every
                        // blossom strictly inside the island's bounds.
                        div { class: "setup-blossom-stage",
                            ContentMidgroundLayer { control: setup_petal_control.clone() }
                            div { class: "env-columns setup-columns",
                            for (class, group) in groups {
                                div { class: "env-column",
                                    span { class: "env-column-head", "{class_label(class, t)}" }
                                    div { class: "table-list setup-requirements",
                                        for requirement in group {
                                            div { class: "table-row",
                                                div { class: "table-main", strong { "{requirement.name}" } }
                                                div { class: "table-side",
                                                    span { class: if requirement.status == services::requirements::RequirementStatus::Installed { "diagnostic-state ok" } else { "diagnostic-state warn" },
                                                        "{status_label(&requirement.status, t)}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        // v0.9.27: the controls live at the BOTTOM of
                        // the island — the three dropdowns on the LEFT,
                        // Install / Start on the RIGHT — and stay there at
                        // EVERY window size: the island content is a flex
                        // column and this footer rides at its end with
                        // margin-top:auto, so a tall window can no longer
                        // strand the controls mid-screen under the
                        // requirement columns. The dropdowns open UPWARD
                        // (see SakuraSelect::upward): sitting at the
                        // island's bottom edge, their options rise into
                        // view instead of dropping below the triggers.
                        // Language and Theme still apply to THIS island
                        // instantly (the live_settings signal re-themes /
                        // re-translates the screen); Default interface
                        // persists for the next launch.
                        div { class: "setup-footer",
                            div { class: "setup-footer-choices",
                                div { class: "setup-interface-choice",
                                    span { class: "setup-interface-label", "{t.language_label}" }
                                    SakuraSelect {
                                        aria_label: t.language_label.to_string(),
                                        value: settings.language.clone(),
                                        options: language_options,
                                        disabled: None,
                                        upward: true,
                                        onchange: move |value: String| {
                                            let mut next = language_settings.clone();
                                            next.language = value;
                                            apply_preference(next);
                                        },
                                    }
                                }
                                div { class: "setup-interface-choice",
                                    span { class: "setup-interface-label", "{t.theme_label}" }
                                    SakuraSelect {
                                        aria_label: t.theme_label.to_string(),
                                        value: settings.theme.clone(),
                                        options: theme_options,
                                        disabled: None,
                                        upward: true,
                                        onchange: move |value: String| {
                                            let mut next = theme_settings.clone();
                                            next.theme = value;
                                            apply_preference(next);
                                        },
                                    }
                                }
                                // v0.9.96: the Default interface choice rides
                                // the FULL build only. A single-frontend
                                // AppImage (`build.sh --gui` / `--tui`) carries
                                // no sibling binary, so offering "TUI" inside a
                                // GUI-only build would be a choice that can
                                // never start — the report: «وقتی برنامه رو
                                // gui یا tui خالی کامپایل میکنی هنوز گذینه ی
                                // chose tui یا chose gui هست … بهتره هم توی
                                // ستاپ gui هم tui کاری کنه که تشیص بده که
                                // کامپایل کامله یا فقط یه بخش». The build's
                                // own frontend is the answer before the
                                // question is ever asked, and validate()
                                // repairs any stale saved value.
                                if sakura_netscope_core::cli::BUILD_VARIANT
                                    == sakura_netscope_core::cli::BuildVariant::Both {
                                    div { class: "setup-interface-choice",
                                        span { class: "setup-interface-label", "{t.default_interface_label}" }
                                        SakuraSelect {
                                            aria_label: t.default_interface_label.to_string(),
                                            value: selected_now.clone(),
                                            options: vec![
                                                ("gui".to_string(), t.setup_interface_gui.to_string()),
                                                ("tui".to_string(), t.setup_interface_tui.to_string()),
                                            ],
                                            disabled: None,
                                            upward: true,
                                            onchange: move |value: String| {
                                                interface.set(value.clone());
                                                // The choice persists immediately —
                                                // the launcher reads it on the next
                                                // launch, whatever happens next.
                                                let mut next = settings.clone();
                                                next.default_interface = value;
                                                next.validate();
                                                let _ = AppPaths::discover().save_settings(&next);
                                            },
                                        }
                                    }
                                }
                                // v0.9.51: the STYLE dropdown (a field report:
                                // "next to the dropdowns add a style dropdown
                                // too, so it can be picked from setup") — the
                                // material style joins Language / Theme /
                                // Default interface at the setup footer. The
                                // same live_preference writer applies and
                                // persists it: THIS screen re-themes in place
                                // (the root div's data-material and the
                                // material CSS variables re-resolve with the
                                // choice) and the next launch reads it too.
                                // v0.9.54: Aero and Aqua fly the FIXED 50%
                                // transparency — the slider retired with its
                                // setting. v0.9.55→v0.9.80: the choice writes
                                // the material ALONE (the v0.9.55 preset
                                // that restyled the waterfall and
                                // window-control riders retired with the
                                // report: «دیگه تنظیمات دیگه رو عوض نکنه») —
                                // the write routes through the ONE defensive
                                // writer, Settings::apply_material_preset.
                                div { class: "setup-interface-choice",
                                    span { class: "setup-interface-label", "{t.material_style_label}" }
                                    SakuraSelect {
                                        aria_label: t.material_style_label.to_string(),
                                        value: setup_material_now.clone(),
                                        options: material_options,
                                        disabled: None,
                                        upward: true,
                                        onchange: move |value: String| {
                                            let mut next = material_settings.clone();
                                            next.apply_material_preset(&value);
                                            apply_preference(next);
                                        },
                                    }
                                }
                            }
                            // v0.9.27: the two actions close the footer from
                            // the RIGHT (margin-inline-start:auto keeps them
                            // at the far end at every width, and when the
                            // footer wraps on a narrow window they drop to
                            // their own line still right-aligned). Start
                            // wears the same colour as Install (both plain
                            // action buttons; no primary accent).
                            div { class: "setup-button-pair",
                                ActionButton {
                                    label: t.open_install.to_string(),
                                    onclick: move |_| install_open.set(true),
                                    disabled: *install_busy.read(),
                                    primary: false,
                                }
                                ActionButton {
                                    label: t.setup_start.to_string(),
                                    onclick: move |_| {
                                        if !start_gate.is_empty() {
                                            return;
                                        }
                                        // Start runs the CHOSEN interface: the
                                        // choice becomes the saved default, the
                                        // setup record is written, and the GUI
                                        // either stays in this window or hands
                                        // off to a terminal running the TUI.
                                        let mut next = start_settings.clone();
                                        next.default_interface = start_interface.clone();
                                        finish_bootstrap(&next);
                                        if start_interface == "tui" {
                                            match sakura_netscope_core::services::handoff::find_frontend_binary(
                                                sakura_netscope_core::cli::Frontend::Tui,
                                            ) {
                                                Ok(binary) => {
                                                    if let Err(error) = crate::platform::launch_program_in_terminal(
                                                        "Sakura NetScope — Terminal",
                                                        &binary,
                                                        &[],
                                                    ) {
                                                        run_note.set(format!("opening a terminal failed: {error}"));
                                                        return;
                                                    }
                                                    std::process::exit(0);
                                                }
                                                Err(error) => {
                                                    run_note.set(format!("{error:#}"));
                                                }
                                            }
                                        } else {
                                            on_start.call(());
                                        }
                                    },
                                    disabled: Some(!start_gate_for_disabled.is_empty()),
                                    primary: false,
                                }
                            }
                        }
                        if !unavailable_note.is_empty() { p { class: "install-note", "{unavailable_note}" } }
                        if !install_note.read().is_empty() { p { class: "install-note", "{install_note.read()}" } }
                        if !note.read().is_empty() { p { class: "install-note", "{note.read()}" } }
                        }
                    }
                }
            }
            // v0.9.20: the About install dialog, reachable from setup —
            // now INSIDE the app-shell. Its CSS variables (--elevated,
            // --border, --primary, --text, --card-shadow) resolve from the
            // shell's inline style; as an outside sibling every var() fell
            // back to nothing and the dialog came out fully transparent
            // with no background. The scrim gives the modal a real backdrop
            // instead of About's bare click-shield.
            // v0.9.71: the SHARED InstallDialog component — the exact same
            // refreshed face the About page opens (sections, the file
            // picker, the tidy-up, the scheduled-check dropdown).
            if *install_open.read() {
                div { class: "install-scrim", onclick: move |_| install_open.set(false) }
                InstallDialog {
                    t: *t,
                    busy: *install_busy.read(),
                    note: install_note.read().clone(),
                    update_interval_days: live_settings.read().update_check_interval_days,
                    on_set_update_interval: on_set_update_interval_setup,
                    on_install: on_install_setup,
                    on_close: move |_| install_open.set(false),
                }
            }
        }
    }
}

/// v0.9.19: the localized requirement-class column head.
fn class_label(
    class: services::requirements::RequirementClass,
    t: &crate::i18n::Texts,
) -> &'static str {
    use services::requirements::RequirementClass;
    match class {
        RequirementClass::Must => t.req_class_must,
        RequirementClass::Better => t.req_class_better,
        RequirementClass::Optional => t.req_class_optional,
    }
}

/// v0.9.19: the localized requirement-status word.
fn status_label(
    status: &services::requirements::RequirementStatus,
    t: &crate::i18n::Texts,
) -> &'static str {
    use services::requirements::RequirementStatus;
    match status {
        RequirementStatus::Installed => t.available,
        RequirementStatus::Missing => t.missing,
        RequirementStatus::Incompatible => t.vpn_status_unsupported,
        RequirementStatus::NotApplicable => t.value_na,
        RequirementStatus::Unknown => t.tui_unknown,
    }
}

/// Complete the first-run setup and record it so later launches skip the
/// screen. v0.9.19: Start writes the chosen Default interface too — the
/// dropdown on the setup island owns the first choice; About and F1 own it
/// afterwards.
fn finish_bootstrap(current: &Settings) {
    let mut next = current.clone();
    next.validate();
    let _ = AppPaths::discover().save_settings(&next);
    let _ = services::requirements::complete_setup(&services::requirements::collect_requirements());
}
