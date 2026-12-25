//! The GUI application shell — the shared Sakura application frame.
//!
//! This component tree owns the shared shell and nothing else: the themed
//! root, the floating Sidebar island with its window controls and search
//! launcher, the content viewport with its blossom midground, the Find
//! overlay, the shortcut listener, the update center's popup and the
//! product-lifecycle pages (Settings, About, Shortcuts, Uninstall). A
//! product built on the Starter adds ITS pages to the page map below and
//! its state to this shell — the shared pieces stay exactly as they are.

pub mod requirements;

use std::time::Duration;

use dioxus::prelude::*;

use crate::{
    i18n::{Language, texts},
    model::Settings,
    persistence::AppPaths,
    services,
    services::{
        cleaner::{CleanupItem, discover_cleanup_items, remove_cleanup_items_with_backup},
        release_check::{ReleaseCheckOutcome, RemoteRelease},
    },
    shortcuts::{ShortcutRequest, request_allowed_for_page},
    theme::{
        Appearance, catalog::themes,
        material::{MaterialStyle, MATERIAL_TRANSPARENCY_PERCENT, resolve_material},
        resolve_appearance_mode, resolve_theme,
    },
    ui::{
        components::{UpdateDialog, UpdateDialogPhase, UpdateSubject},
        pages::*,
        petals::{PetalControl, PetalMotionMode, PetalPalette, PetalSurface, WaterfallKind},
        search::{FindingMenu, SearchKind, SearchTarget, build_search_entries},
        shell::{AppPage, ContentMidgroundLayer, Sidebar, WindowResizeHandles},
    },
};

/// The optional initial page/Find context. Interface switches are restarts —
/// a fresh start opens the home page — so these signals normally stay empty;
/// they remain the documented publication point for any future explicit
/// deep-link entry. Durable state (theme, appearance, language, settings) is
/// reloaded through the shared persistence path by then.
pub static INITIAL_PAGE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
pub static INITIAL_FIND_QUERY: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Map a canonical page id onto its destination.
pub fn page_from_id(page_id: &str) -> Option<AppPage> {
    Some(match page_id {
        "home" => AppPage::Home,
        "settings" => AppPage::Settings,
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
        AppPage::Home => "home",
        AppPage::Settings => "settings",
        AppPage::Shortcuts => "shortcuts",
        AppPage::About => "about",
        AppPage::Uninstall => "uninstall",
    }
}

#[component]
pub fn App() -> Element {
    let paths = use_signal(AppPaths::discover);
    let desktop = dioxus::desktop::use_window();
    // The window is created HIDDEN (main.rs `with_visible(false)`) and
    // revealed once the first themed frame is painted — the GTK window used
    // to flash white for ~250 ms before the WebView rendered the canvas.
    // `RevealWindow` (mounted in the rsx below) owns the reveal for both
    // startup roots.
    let mut settings = use_signal(|| {
        let paths = paths.read().clone();
        // First run honours the system locale (a Persian system starts in
        // Persian, with the bundled Persian font stack).
        let mut loaded = paths
            .load_settings()
            .unwrap_or_else(|_| Settings::default_for_system());
        loaded.validate();
        loaded
    });
    let mut active_page = use_signal(|| {
        INITIAL_PAGE
            .get()
            .and_then(|page_id| page_from_id(page_id))
            .unwrap_or(AppPage::Home)
    });
    // Inline error surfaces: settings save failures show inside Settings.
    let mut settings_error = use_signal(String::new);
    // Page-scoped keyboard requests pushed by the global shortcut listener and
    // drained by whichever page is currently mounted.
    let shortcut_bus =
        use_context_provider(|| Signal::new(Vec::<ShortcutRequest>::new()));
    // Global Search-and-filter overlay (Ctrl+F, finding menu). A restored
    // Find query from a frontend handoff reopens with its text intact.
    let search_open = use_signal(|| INITIAL_FIND_QUERY.get().is_some());
    let search_query = use_signal(|| INITIAL_FIND_QUERY.get().cloned().unwrap_or_default());
    // Which search result kinds are switched on (empty = all). Lives here so
    // the choice survives closing and reopening the overlay.
    let search_kind_filter = use_signal(Vec::<SearchKind>::new);
    // Settings deep-link pushed by the Search overlay — the category tab to
    // open plus the `data-setting-id` row to scroll to.
    let settings_focus = use_signal(|| None::<(String, String)>);
    // The desktop's light/dark preference, polled while the appearance mode
    // is "system" — the theme re-resolves from this signal live.
    let system_appearance = use_signal(crate::platform::system_preferred_appearance);
    // The desktop's reduced-motion preference, read once at startup — the
    // falling-blossom midground downgrades its Normal profile to the calmer
    // Reduced one when the OS asks for less motion (the app's own Appearance
    // settings still speak louder: the explicit reduced-motion override stops
    // the emitter outright).
    let system_reduced_motion = use_signal(crate::platform::system_prefers_reduced_motion);
    // Uninstall / cleanup state — discovered targets, busy flag and the
    // "N items removed" note shown after a run.
    let cleanup_items = use_signal(Vec::<CleanupItem>::new);
    let mut cleanup_busy = use_signal(|| false);
    let cleanup_removed = use_signal(String::new);
    // The backup run's own result note ("N files moved to Desktop") — a
    // sibling of the removal note, cleared with it.
    let cleanup_backup_note = use_signal(String::new);
    // Install flow state — the dialog lives on the About page; this note
    // feeds the "Installed to …" line and re-discovers cleanup targets
    // afterwards so the Uninstall page reflects what was just created.
    let install_note = use_signal(String::new);
    let mut install_busy = use_signal(|| false);
    // Self-update state — the plan discovered at startup (set only when an
    // OLDER installed copy exists) and the popup's phase. The check rides a
    // one-shot hook at mount: cheap (two folder scans plus two small file
    // reads), side-effect free, and silent when nothing is older.
    let mut update_plan = use_signal(|| None::<services::updater::UpdatePlan>);
    let mut update_dialog = use_signal(UpdateDialogPhase::default);
    // The update center's own state — the three-face About button's inputs
    // (is ANYTHING installed? does a REMOTE release wait, found by an
    // earlier check and declined?) and the subject the center's
    // subject-bearing phases render. The GitHub check also runs at startup —
    // but ONLY on the install dialog's own schedule (the "Keep updated"
    // dropdown: 1/3/5/7 days or never; v0.3.2 ships it at DAILY, so the
    // what's-new popup can actually appear); with the interval off
    // the manual Installed-button click stays the only thing that asks.
    let installed_present = use_signal(|| false);
    let mut remote_release = use_signal(|| None::<RemoteRelease>);
    let mut update_subject = use_signal(|| None::<UpdateSubject>);
    use_hook(move || {
        let mut installed_present = installed_present;
        let mut update_plan = update_plan;
        let mut update_dialog = update_dialog;
        let mut update_subject = update_subject;
        // The scheduled check's own handles — the settings signal (the
        // interval + the last-checked stamp) and the signal setter for the
        // stamp a completed check writes back.
        let mut settings_signal = settings;
        let mut remote_release = remote_release;
        spawn(async move {
            // v0.2.0: the launcher SELF-HEAL first — if a desktop entry (or
            // its desktop-shortcut copy) exists but its Exec target no
            // longer does (the AppImage was moved or trashed after the
            // install), rewrite it through the install flow's own writer.
            // Best-effort and silent: only an AppImage run may heal, and a
            // healthy entry never changes.
            let _ = tokio::task::spawn_blocking(
                crate::platform::desktop_entry::heal_stale_entry,
            )
            .await;
            // Does ANY install of this product exist? The About button's
            // resting face depends on it (Install vs Installed).
            let installed = tokio::task::spawn_blocking(services::updater::is_installed)
                .await
                .unwrap_or(false);
            installed_present.set(installed);
            // Is an OLDER copy installed than this running build? The
            // startup popup still offers exactly that plan.
            let discovered = tokio::task::spawn_blocking(services::updater::find_update_plan)
                .await
                .ok()
                .flatten();
            if let Some(plan) = discovered {
                update_plan.set(Some(plan.clone()));
                update_subject.set(Some(UpdateSubject::Local(plan)));
                update_dialog.set(UpdateDialogPhase::Offer);
            }
            // ── the SCHEDULED check ────────────────────────────────────
            // When the user picked an interval in the install dialog and
            // enough days passed since the last stored check, ask the
            // release source quietly. A found release becomes the same
            // clickable "an update is available" popup the manual check
            // opens; every other answer stays SILENT (the popup is for
            // news, not for "you are up to date"). A product without a
            // configured source (`RELEASES_LIST_URL = None`) answers
            // NotConfigured without any network traffic at all.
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
                            update_subject.set(Some(UpdateSubject::Remote(release, plan)));
                            // The popup claims the stage only when nothing
                            // else already has it (the local startup offer
                            // above) — otherwise the release simply waits,
                            // and the About button wears its Update face.
                            if *update_dialog.read() == UpdateDialogPhase::Hidden {
                                update_dialog.set(UpdateDialogPhase::Available);
                            }
                            // The found release speaks — the same completion
                            // event the TUI's check plays.
                            let settings_now = settings_signal.read().clone();
                            services::sound::play(
                                services::sound::SoundEvent::UpdateAvailable,
                                &settings_now,
                            );
                        }
                    }
                }
            }
        });
    });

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
    // "system" resolves against the (polled) desktop preference, so the whole
    // theme re-renders live when the desktop flips light/dark.
    let current_appearance =
        resolve_appearance_mode(&settings.read().appearance, *system_appearance.read());
    let token = resolve_theme(&current_theme, current_appearance);

    let current_settings = settings.read().clone();
    // The MATERIAL layer — resolved from the SAME theme tokens, the
    // appearance and the selected material style, by the ONE shared core
    // resolver (never per page, never per component). Both Aero and Aqua
    // resolve at the engine's FIXED 50% (MATERIAL_TRANSPARENCY_PERCENT) —
    // half glass, half enamel, one shipped answer. The block appends the
    // material's CSS custom properties to the root style AFTER the theme's
    // own declarations — Aero's translucent and Aqua's enamel overrides of
    // --island/--elevated/--input/--hover/--selected therefore win the
    // cascade while every other token stays the theme's — and the root div
    // below carries the canonical `data-material` attribute every material
    // rule in main.css keys off. Default resolves to an empty block: the
    // historical Sakura surfaces ARE the material.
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
    // Theme-aware overlay scrim and card shadow — the scrim follows the
    // appearance (dark over dark, light over light) and sits at a higher
    // opacity with a stronger blur so the page behind the card fades away
    // instead of showing through.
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

    // The Sakura chrome is ALWAYS the built-in one — the native-title
    // preference and its Settings rows are retired. On the platforms that
    // can host the borderless chrome (Linux, Windows) the window is
    // borderless with the built-in sakura controls for good; everywhere else
    // the native frame is the only mode (see Settings::validate, which
    // forces the same policy onto every loaded or saved config).
    let borderless_window = crate::platform::custom_window_controls_supported();
    let save_failed_label = texts(Language::from_code(&settings.read().language)).save_failed;
    let current_save_label = save_failed_label;
    let system_appearance_for_save = system_appearance;
    let on_save = move |mut next: Settings| {
        let previous_appearance = settings.read().appearance.clone();
        next.validate();
        // The in-memory settings apply FIRST and UNCONDITIONALLY — the
        // flipped control must repaint the instant it is clicked. The write
        // below is best-effort; a failure now only raises the note (and the
        // next successful save persists the change).
        settings.set(next.clone());
        let switched_to_system =
            previous_appearance != "system" && next.appearance == "system";
        if switched_to_system {
            // Re-read the desktop preference right away instead of waiting
            // for the next 10 s poll tick.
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

    // Run the uninstaller over the selected cleanup items (with the backup
    // switch — the app's own files CUT to the Desktop instead of deleted),
    // then re-discover the list and surface the "N items removed" /
    // "N files moved to Desktop" notes.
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

    // Install flow. The About page collects the user's checkbox choices
    // (through the shared InstallDialog — including the picked CUSTOM folder
    // and the tidy-up); this handler runs them best-effort (copy AppImage →
    // the chosen folder, .desktop entry, desktop shortcut, PATH command, and
    // the RUNNING original to the trash after a fresh copy) and re-discovers
    // the cleanup list so the Uninstall page can reverse exactly what was
    // created.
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
            // A Done run CREATED something on disk — the About button flips
            // to its Installed face even when everything landed in a CUSTOM
            // folder the disk re-read cannot see; the re-read stays for the
            // NothingSelected / NeedsAppImage runs.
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
            // A successful install flips the About button to its Installed
            // face — the state is re-read from the disk, so a failed run
            // never fakes it.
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

    // The install dialog's scheduled-check dropdown — the choice persists
    // IMMEDIATELY, so the very next launch reads the new schedule. Mirrors
    // on_save's core without its side effects, which a schedule choice can
    // never trigger.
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

    // The update center's one ACCEPT, routed by the subject that waits. A
    // LOCAL plan runs the local flow (Busy → perform → done/failed). A
    // REMOTE release runs the remote flow: the asset downloads (byte
    // progress into the phase), then the downloaded file installs through
    // `perform_update_from` — the SAME destination/trash/entry/shortcut/
    // wrapper contract as the local update, with the downloaded AppImage as
    // the source.
    let on_update_accept = move |_| {
        let phase_now = update_dialog.read().clone();
        if phase_now.busy() {
            return;
        }
        let local_plan = update_plan.read().clone();
        let release_now = remote_release.read().clone();
        let texts_now = *texts(Language::from_code(&settings.read().language));
        // The completion announcements ride this snapshot (the async walks
        // outlive the borrow).
        let settings_for_updates = settings.read().clone();
        let mut dialog = update_dialog;

        if let Some(plan) = local_plan {
            // ── the local offer ✓ ───────────────────────────────────────
            dialog.set(UpdateDialogPhase::Busy);
            let old_version = plan.old_version.clone();
            let new_version = plan.new_version.clone();
            let settings_for_local = settings_for_updates.clone();
            spawn(async move {
                let outcome = tokio::task::spawn_blocking(move || {
                    services::updater::perform_update(&plan)
                })
                .await
                .unwrap_or_else(|error| Err(format!("the update task failed: {error}")));
                // The done note REPORTS every integration the run refreshed
                // — the entry, the desktop shortcut, the PATH command — so
                // the popup says in words exactly what the flow really
                // touched.
                dialog.set(match outcome {
                    Ok(report) => {
                        // The landed update speaks — completion sound plus
                        // the optional notify-send bridge, one coherent
                        // moment.
                        services::sound::announce_done(
                            services::sound::SoundEvent::UpdateInstalled,
                            texts_now.sound_notify_summary,
                            texts_now.sound_notify_update,
                            &settings_for_local,
                        );
                        UpdateDialogPhase::Done(texts_now.update_done_note(
                            &old_version,
                            &new_version,
                            &report.new_path.display().to_string(),
                            report.shortcut_refreshed,
                            report.path_command_refreshed,
                            report.source_trashed,
                        ))
                    }
                    Err(message) => UpdateDialogPhase::Failed(format!(
                        "{} {}",
                        texts_now.update_failed, message
                    )),
                });
            });
        } else if let Some(release) = release_now {
            // ── the remote headline click / remote offer ✓ ─────────────
            let plan = services::updater::remote_update_plan(&release.version);
            dialog.set(UpdateDialogPhase::Downloading {
                received: 0,
                total: release.asset_size,
            });
            let old_version = plan.old_version.clone();
            let new_version = plan.new_version.clone();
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
                        dialog.set(match outcome {
                            Ok(report) => {
                                // The landed update speaks — completion sound
                                // plus the optional notify-send bridge, one
                                // coherent moment.
                                services::sound::announce_done(
                                    services::sound::SoundEvent::UpdateInstalled,
                                    texts_now.sound_notify_summary,
                                    texts_now.sound_notify_update,
                                    &settings_for_updates,
                                );
                                UpdateDialogPhase::Done(texts_now.update_done_note(
                                    &old_version,
                                    &new_version,
                                    &report.new_path.display().to_string(),
                                    report.shortcut_refreshed,
                                    report.path_command_refreshed,
                                    report.source_trashed,
                                ))
                            }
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
        // ✗ hides the offer for THIS session — the next launch checks
        // again. The DECLINED subject stays, so the About button keeps its
        // Update face as the way back in; closing AFTER a finished run
        // clears the spent subject so the button returns to its resting
        // face.
        if matches!(*update_dialog.read(), UpdateDialogPhase::Done(_)) {
            update_plan.set(None);
            remote_release.set(None);
            update_subject.set(None);
        }
        update_dialog.set(UpdateDialogPhase::Hidden);
    };

    // The About button's Installed face — the release-source check. The
    // dialog spins its blossom while the request flies; the answer becomes
    // the clickable "an update is available" view, the honest no-source /
    // no-release note, the up-to-date note, or the failure note. A check
    // cancelled by dismissing the spinner never pops anything open
    // afterwards.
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
                Ok(ReleaseCheckOutcome::NotConfigured) => {
                    dialog.set(UpdateDialogPhase::Done(
                        texts_now.update_check_not_configured.to_string(),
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

    // The About button's Update face — the way back in. Whichever update
    // waits (the startup plan the user declined, or the release a check
    // found and the user deferred) re-opens the SAME offer: the question,
    // the what-changes summary and the patch list, then ✓/✗.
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
    // The destination always opens the ordinary home screen.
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

    // Register the shortcuts at the WebView window level rather than relying
    // on focus of a root div. The JS listener reads the canonical Rust
    // registry, keeps standard text-editing chords and IME input reserved
    // for the focused control, and forwards every registered combination to
    // the Rust dispatch below. Plain-key bindings (arrows, Enter, Esc) never
    // fire while a text field is focused, so typing stays untouched; the
    // Search overlay's own field handles its arrow/Enter/Esc keys directly.
    let mut active_page_for_shortcut = active_page;
    let mut settings_for_shortcut = settings;
    // The shared Ctrl+Q quit action closes this window — the same safe
    // shutdown path as the window's close control. The listener flips a
    // signal; the effect that owns the window handle performs the close (the
    // Rc-based handle cannot cross the listener's FnMut boundary).
    let mut quit_requested_for_listener = gui_should_close;
    let paths_for_shortcut = paths;
    let shortcut_bus_for_listener = shortcut_bus;
    let mut search_open_for_listener = search_open;
    let mut search_query_for_listener = search_query;
    let system_appearance_for_listener = system_appearance;
    // The switch closure is FnMut (Signal::set takes &mut self), so the
    // listener's copy needs a mutable binding to call.
    let mut on_switch_interface_in_listener = on_switch_interface_for_listener;
    use_future(move || {
        let speed_cancel_token = ();
        let _ = speed_cancel_token;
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

            // The sound island's CLICK shim — one pointerdown listener
            // feeding sound ids back into Rust through the same channel
            // the keyboard registry rides. Only INTERACTIVE targets sound
            // (buttons, links, listbox triggers/options, setting toggles);
            // disabled controls, sliders and text fields stay silent, and
            // a toggle reports the state it is ABOUT to flip to so on/off
            // carry their own theme ids (button-toggle-on/off).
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
                        // Character-free function keys (F1 switches the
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
                let page = *active_page_for_shortcut.read();
                match action.as_str() {
                    // The sound island's click shim — the pointerdown
                    // listener's ids speak through the shared engine, gated
                    // by the island's own switches.
                    "sound-click" => {
                        let settings_now = settings_for_shortcut.read().clone();
                        services::sound::play(
                            services::sound::SoundEvent::Click,
                            &settings_now,
                        );
                    }
                    "sound-toggle-on" | "sound-toggle-off" => {
                        let settings_now = settings_for_shortcut.read().clone();
                        services::sound::play(
                            if action == "sound-toggle-on" {
                                services::sound::SoundEvent::ToggleOn
                            } else {
                                services::sound::SoundEvent::ToggleOff
                            },
                            &settings_now,
                        );
                    }
                    "open-search" => {
                        // Ctrl+F toggles the Search-and-filter overlay.
                        let opening = !*search_open_for_listener.read();
                        if opening {
                            search_query_for_listener.set(String::new());
                        }
                        search_open_for_listener.set(opening);
                    }
                    "open-settings" => active_page_for_shortcut.set(AppPage::Settings),
                    // The cross-frontend navigation/quit chords — the same
                    // physical bindings and action ids the TUI dispatches.
                    "open-about" => active_page_for_shortcut.set(AppPage::About),
                    // F1 — the shared frontend-switch chord. The same restart
                    // switch the About `Switch to TUI` action runs;
                    // `switch_busy` guards against a double launch.
                    "switch-interface" => {
                        on_switch_interface_in_listener(());
                    }
                    "quit-application" => {
                        // The shared safe shutdown: identical to closing the
                        // window. The effect that owns the window handle
                        // performs the close.
                        quit_requested_for_listener.set(true);
                    }
                    // Ctrl+V keeps its normal clipboard meaning: the WebView
                    // delivers native paste to the focused editable control,
                    // and with no editable target this is a deliberate no-op.
                    "paste" => {}
                    "escape" => {
                        // The Search overlay is the topmost layer: Esc closes
                        // it before anything else reacts.
                        if *search_open_for_listener.read() {
                            search_open_for_listener.set(false);
                            continue;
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
                    | "language-toggle" => {
                        let mut next = settings_for_shortcut.read().clone();
                        match action.as_str() {
                            "theme-previous" => next.theme = step_theme_slug(&next.theme, -1),
                            "theme-next" => next.theme = step_theme_slug(&next.theme, 1),
                            // Light/dark on Ctrl+↑ / Ctrl+↓. From "system"
                            // mode the toggle pins the OPPOSITE of the
                            // currently resolved mode, so it both switches the
                            // theme and leaves an explicit choice.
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
                            // Ctrl+L flips the interface language.
                            "language-toggle" => {
                                next.language = if next.language == "fa" {
                                    "en".into()
                                } else {
                                    "fa".into()
                                };
                            }
                            _ => unreachable!(),
                        }
                        next.validate();
                        if paths_for_shortcut.read().save_settings(&next).is_ok() {
                            settings_for_shortcut.set(next);
                        }
                    }
                    "open-shortcuts-page" => active_page_for_shortcut.set(AppPage::Shortcuts),
                    _ => {
                        // Ctrl+1…Ctrl+N follow the sidebar top-to-bottom, so
                        // the digit resolves through the same page list the
                        // Sidebar renders.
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
    let mut on_navigate = move |page: AppPage| active_page.set(page);

    // The Find overlay's shared index — built from the live settings so a
    // language switch re-labels the entries at once.
    let search_entries = use_memo(move || {
        let t_now = *texts(Language::from_code(&settings.read().language));
        build_search_entries(&settings.read(), &t_now)
    });
    let mut settings_focus_for_search = settings_focus;
    let mut search_open_for_activate = search_open;
    let on_search_activate = move |target: SearchTarget| match target {
        SearchTarget::Page(page) => {
            search_open_for_activate.set(false);
            on_navigate(page);
        }
        SearchTarget::Setting { category, anchor } => {
            search_open_for_activate.set(false);
            settings_focus_for_search.set(Some((category, anchor)));
            on_navigate(AppPage::Settings);
        }
    };

    // ── the Sidebar's collapse/peek machinery ─────────────────────────────
    // v0.9.31→v0.9.45 (family shell): the floating sidebar island carries a
    // wide-window collapse, a narrow-window auto-hide and a hover peek with
    // a hide grace — all shared shell behaviour, carried over from the
    // reference implementation unchanged.
    let sidebar_collapsed = use_signal(|| false);
        let sidebar_pinned_narrow = use_signal(|| false);
    let mut sidebar_pinned_for_watcher = sidebar_pinned_narrow;
    let window_narrow = use_signal(|| false);
    let mut window_narrow_for_watcher = window_narrow;
    let sidebar_hover = use_signal(|| false);
    let seam_hover = use_signal(|| false);
    let peek_grace = use_signal(|| false);
    let peek_grace_generation = use_signal(|| 0u32);
    // The hide grace: this long after the pointer leaves both hover
    // regions, an open peek folds.
    const SIDEBAR_PEEK_GRACE_MS: u64 = 600;
    // The narrow-regime watcher: window.innerWidth <= 900 hides the panel
    // (the auto-hide state).
    use_future(move || {
        async move {
            let mut eval = document::eval(
                r#"
                const report = () => dioxus.send(window.innerWidth <= 900 ? "narrow" : "wide");
                window.addEventListener("resize", report);
                report();
                "#,
            );
            // No signals are READ inside this future, so it runs once for
            // the shell's lifetime; the local `was_narrow` (not a signal)
            // tracks the regime's edges.
            let mut was_narrow: Option<bool> = None;
            while let Ok(report) = eval.recv::<String>().await {
                let narrow = report == "narrow";
                if was_narrow != Some(narrow) {
                    if narrow {
                        // Entering the narrow regime hides the panel outright
                        // — the auto hide-sidebar state. The auto-hide also
                        // DISARMS the hover reveal — the lane slides from the
                        // seam toward the window edge under a possibly
                        // stationary pointer and the departing panel
                        // re-hit-tests that pointer mid-slide; the re-arm
                        // timer (past the .34s curve) restores the peek for
                        // a fresh hover afterwards.
                        sidebar_pinned_for_watcher.set(false);
                        window_narrow_for_watcher.set(true);
                        was_narrow = Some(true);
                    } else {
                        window_narrow_for_watcher.set(false);
                        was_narrow = Some(false);
                    }
                }
            }
        }
    });
    let sidebar_collapsed_now = *sidebar_collapsed.read();
    // The effective hidden state: the user's toggle at WIDE windows, the
    // auto-hide (or an un-pinned cloud) at NARROW ones — the pinned cloud is
    // the only visible narrow state, so the peek reveal never applies while
    // it is pinned.
    let window_narrow_now = *window_narrow.read();
    let sidebar_pinned_narrow_now = window_narrow_now && *sidebar_pinned_narrow.read();
    let sidebar_hidden_basis = if window_narrow_now {
        !sidebar_pinned_narrow_now
    } else {
        sidebar_collapsed_now
    };
    let peeking = sidebar_hidden_basis
        && (*sidebar_hover.read() || *seam_hover.read() || *peek_grace.read());
    let app_body_class = if window_narrow_now {
        // While narrow the panel is ALWAYS the floating cloud (see
        // .sidebar-narrow in main.css) — hidden off the window's inline-start
        // edge, peeked open by the hover, or pinned open by the seam toggle;
        // the content NEVER resizes in this regime.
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
    let shell_body_class = app_body_class;
    let mut sidebar_collapsed_for_toggle = sidebar_collapsed;
    let mut sidebar_pinned_for_toggle = sidebar_pinned_narrow;
    let mut seam_hover_for_toggle = seam_hover;
    let mut sidebar_hover_for_toggle = sidebar_hover;
    let mut peek_grace_for_toggle = peek_grace;
    let mut peek_generation_for_toggle = peek_grace_generation;
    let on_toggle_sidebar: EventHandler<()> = Callback::new(move |()| {
        // In a NARROW window the toggle pins/unpins the floating cloud — the
        // panel stays an overlay either way, the content never resizes — and
        // the wide-window preference follows the pin so the panel returns the
        // way the user left it when the window grows back. At wide windows
        // the toggle is the plain collapse it always was.
        if *window_narrow.read() {
            let pin = !*sidebar_pinned_narrow.read();
            sidebar_pinned_for_toggle.set(pin);
            sidebar_collapsed_for_toggle.set(!pin);
        } else {
            sidebar_collapsed_for_toggle.with_mut(|collapsed| *collapsed = !*collapsed);
        }
        // Expanding through the button ends any peek outright — hover flags
        // and any pending grace timer included.
        seam_hover_for_toggle.set(false);
        sidebar_hover_for_toggle.set(false);
        peek_grace_for_toggle.set(false);
        peek_generation_for_toggle.with_mut(|count| *count = (*count).wrapping_add(1));
    });
    // Starting the hide grace: called when the pointer reports leaving ONE of
    // the two hover regions. The timer only starts once BOTH are clear (the
    // documented event order guarantees the final leave arrives with the
    // other region already false) and only while the panel is actually
    // collapsed; otherwise the peek simply follows the hover as before.
    let mut peek_grace_for_leave = peek_grace;
    let mut peek_generation_for_leave = peek_grace_generation;
    let mut begin_peek_hide_grace = move || {
        // "hidden" is the CURRENT regime's state — the narrow auto-hide (an
        // un-pinned cloud) counts exactly like the wide-window collapse, so
        // the narrow peek folds after the same grace instead of snapping
        // shut.
        let hidden_basis = if *window_narrow.read() {
            !*sidebar_pinned_narrow.read()
        } else {
            *sidebar_collapsed.read()
        };
        if !hidden_basis
            || *sidebar_hover.read()
            || *seam_hover.read()
            // The grace extends an OPEN peek's hide deadline — it never OPENS
            // one.
        {
            return;
        }
        peek_grace_for_leave.set(true);
        let generation = peek_generation_for_leave.with_mut(|count| {
            *count = (*count).wrapping_add(1);
            *count
        });
        let mut grace_signal = peek_grace_for_leave;
        let generation_signal = peek_generation_for_leave;
        spawn(async move {
            tokio::time::sleep(Duration::from_millis(SIDEBAR_PEEK_GRACE_MS)).await;
            // The pointer came back (or the toggle expanded the panel) within
            // the grace window: a newer generation invalidates this timer and
            // the peek stays open.
            if *generation_signal.read() == generation
                && !*sidebar_hover.read()
                && !*seam_hover.read()
            {
                grace_signal.set(false);
            }
        });
    };
    // Re-entering either region: the hover itself holds the peek again and
    // every pending hide timer is invalidated.
    let mut sidebar_hover_for_enter = sidebar_hover;
    let mut peek_grace_for_enter = peek_grace;
    let mut peek_generation_for_enter = peek_grace_generation;
    let on_sidebar_mouse_enter: EventHandler<()> = Callback::new(move |()| {
        sidebar_hover_for_enter.set(true);
        peek_grace_for_enter.set(false);
        peek_generation_for_enter.with_mut(|count| *count = (*count).wrapping_add(1));
    });
    let mut sidebar_hover_for_leave = sidebar_hover;
    let on_sidebar_mouse_leave: EventHandler<()> = Callback::new(move |()| {
        sidebar_hover_for_leave.set(false);
        begin_peek_hide_grace();
    });
    let mut seam_hover_for_enter = seam_hover;
    let mut peek_grace_for_seam = peek_grace;
    let mut peek_generation_for_seam = peek_grace_generation;
    let on_seam_mouse_enter: EventHandler<()> = Callback::new(move |()| {
        seam_hover_for_enter.set(true);
        peek_grace_for_seam.set(false);
        peek_generation_for_seam.with_mut(|count| *count = (*count).wrapping_add(1));
    });
    let mut seam_hover_for_leave = seam_hover;
    let on_seam_mouse_leave: EventHandler<()> = Callback::new(move |()| {
        seam_hover_for_leave.set(false);
        begin_peek_hide_grace();
    });
    // The dock-side search launcher — the magnifier in the island's top
    // inline-end corner (FACING the window-controls dock across the chrome
    // row) opens the global finding menu with a clean query, exactly the
    // behaviour the Ctrl+F chord's "open-search" action carries.
    let mut search_open_for_launcher = search_open;
    let mut search_query_for_launcher = search_query;
    let on_open_search: EventHandler<()> = Callback::new(move |()| {
        search_query_for_launcher.set(String::new());
        search_open_for_launcher.set(true);
    });
    // The chevron points WHERE the panel goes: collapsing pushes it toward
    // the window edge (« in LTR, » in RTL), expanding pulls it back out. The
    // glyph follows the CURRENT regime's shown state — the pinned cloud while
    // narrow, the user's own toggle at wide.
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
    // The falling-blossom control for the sidebar's midground layer (see
    // ui/petals.rs). The two PER-SURFACE toggles are the state — the sidebar
    // island's and the content panel's own switches, synced by the level
    // select's presets — while the OFF rung stays a HARD master gate over
    // both. Reduce-motion no longer touches the blossoms (it governs the UI
    // micro-animations alone); the OS reduced-motion preference still
    // downgrades the cadence to the calmer profile. The `shown` flag is the
    // island's on-screen state: the narrow auto-hide and the wide collapse
    // (both with their peek/pin reveals) freeze the emitter while the island
    // is off screen; the ui_scale feeds the geometry mapping; the palette
    // derives the five blossom ink variations from the resolved theme tokens.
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
        // The sidebar island's own waterfall gate — the OFF rung's hard master
        // gate over this surface's own toggle.
        mode: if level_all_off || !current_settings.sidebar_waterfall {
            PetalMotionMode::Off
        } else {
            base_petal_mode
        },
        // The waterfall's animation family — ONE choice for both surfaces
        // (the persisted waterfall_animation picker).
        kind: WaterfallKind::from_str(&current_settings.waterfall_animation),
        shown: petal_shown,
        ui_scale: current_settings.ui_scale,
        palette: PetalPalette::from_tokens(&token.primary, &token.secondary, &token.label, &token.text),
        surface: PetalSurface::Sidebar,
        // The sidebar's own geometry mapping never reads this field.
        sidebar_in_flow: true,
    };
    // The CONTENT panel's own blossom control — the CONTENT surface
    // geometry: the content is on screen whenever the window is (no hide
    // state of its own), and the `sidebar_in_flow` input tells the geometry
    // mapping how much of the viewport the sidebar's flow footprint (the
    // island plus its two float gaps) currently takes — every hidden sidebar
    // state (the manual cloud, the narrow auto-hide) leaves the content the
    // whole viewport width. Its OWN waterfall toggle speaks here (the
    // per-surface switch), the same OFF-rung master gate overhead.
    let sidebar_in_flow = !window_narrow_now && !sidebar_collapsed_now;
    let content_petal_control = PetalControl {
        mode: if level_all_off || !current_settings.content_waterfall {
            PetalMotionMode::Off
        } else {
            base_petal_mode
        },
        // The same ONE family choice — the surfaces are one waterfall system.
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
    // The motion class carries the reduced-motion override (the UI
    // micro-animations turn instant while the waterfalls speak through their
    // own controls).
    let motion_class = if current_settings.reduced_motion {
        "motion-reduced"
    } else {
        "motion-normal"
    };
    let shell_class = format!("app-shell {motion_class} {density_class} {window_controls_class}");
    // The small content drag strip — a borderless window gets a slim grab
    // area ABOVE every page, so the window can be moved with the mouse even
    // when the sidebar brand row is collapsed or far away.
    let content_drag_desktop = dioxus::desktop::use_window();
    // The root carries the resolved APPEARANCE as its own canonical
    // `data-appearance` attribute (mirroring `data-material`) so
    // appearance-branchable paint — like the normal control family's
    // light-mode ink — keys off one root switch instead of sniffing theme
    // tokens.
    let appearance_slug = current_appearance.as_str();

    let selected_page = *active_page.read();
    let current_settings_snapshot = settings.read().clone();
    let current_settings_error = settings_error.read().clone();
    let current_cleanup_items = cleanup_items.read().clone();
    let current_cleanup_removed = cleanup_removed.read().clone();
    let current_cleanup_backup = cleanup_backup_note.read().clone();
    let is_cleanup_busy = *cleanup_busy.read();
    let current_install_note = install_note.read().clone();
    let is_install_busy = *install_busy.read();
    let current_switch_note = switch_note.read().clone();
    let is_switch_busy = *switch_busy.read();
    let current_update_interval_days = settings.read().update_check_interval_days;
    let current_update_phase = update_dialog.read().clone();
    let current_update_subject = update_subject.read().clone();
    // v0.9.70: which of its three faces the FIRST About button wears —
    // nothing installed → the classic Install dialog; an install exists →
    // the release check (the update center's spinning blossom); an update
    // waits (a declined startup popup or a deferred release) → the offer's
    // way back in.
    let about_action = if update_subject.read().is_some() {
        AboutAction::Update
    } else if *installed_present.read() {
        AboutAction::Installed
    } else {
        AboutAction::Install
    };
    // The Find overlay's dismiss path clears the query so the next open
    // starts clean.
    let mut switch_note_dismiss = switch_note;
    let _ = &mut switch_note_dismiss;

    rsx! {
        // The stylesheet is compiled into the binary (include_str!) and
        // injected as an inline <style> in the document head. A plain
        // `cargo build --release` therefore produces a fully themed,
        // self-contained executable — no external asset files, no
        // working-directory dependency.
        //
        // This must stay inside the prop-less `BundledStylesheet` component
        // below. Rendering the head Style element inline in `App` rebuilt it
        // on every signal update, and the document layer cannot hot-swap
        // Style props — it logged "Changing the props of `Style {}` is not
        // supported" on every tick. A component with no props is memoised
        // and never re-renders, so the head element is created exactly once.
        BundledStylesheet {}
        // Reveal the hidden startup window once the first themed frame is
        // painted (see the component's doc comment below).
        RevealWindow {}
        // Native window/taskbar title follows the UI language, including
        // live changes made in Settings.
        document::Title { "{t.window_title}" }
        // `data-material` is the ONE canonical material switch — every
        // Aero/Aqua rule in main.css keys off this root attribute (and the
        // material CSS variables above); no page or component ever branches
        // on the material itself.
        div { class: "{shell_class}", style: "{theme_style}", "dir": "{direction}", "data-material": "{material_slug}", "data-appearance": "{appearance_slug}",
            div { class: "{shell_body_class}",
                Sidebar {
                    active: selected_page,
                    on_navigate,
                    // The window controls ride INSIDE the panel — the
                    // Sidebar mounts the WindowControlsIsland corner dock at
                    // the floating island's top corner on its inline-start
                    // edge (the dock MIRRORS with the interface language;
                    // the glyph row's button order mirrors with the language
                    // too), and the chrome row below it stays the borderless
                    // window's drag handle. The dock-side search launcher
                    // faces the dock from the island's top inline-end corner
                    // and opens the finding menu through on_open_search; the
                    // collapse toggle keeps riding the seam lane below, and
                    // the panel's top row stays the pure drag strip past the
                    // dock's inline-end wall. The persisted window-control
                    // skin rides the dock too — the look swaps, the geometry
                    // never does.
                    control_style: current_settings_snapshot.window_control_style.clone(),
                    borderless: borderless_window,
                    t,
                    // The falling-blossom control for the midground layer
                    // (the resolved motion mode, the island's on-screen
                    // state, the UI scale and the theme-derived palette —
                    // see ui/petals.rs).
                    petals: petal_control,
                    on_mouse_enter: Some(on_sidebar_mouse_enter),
                    on_mouse_leave: Some(on_sidebar_mouse_leave),
                    on_open_search,
                }
                main { class: "main-area",
                    // The content panel's own falling-blossom midground —
                    // the SAME three-layer reading the sidebar island rides
                    // (see shell.rs), with the page stack as the foreground:
                    // a pointer-inert clipping layer painting strictly BEHIND
                    // the content (z 1 under the page viewport's z 2, see
                    // .content-midground-layer and the .page-viewport
                    // stacking rules in main.css), so the blossoms show
                    // through the gaps between the page's islands and never
                    // obscure or intercept a row, control or scroll. The same
                    // settings speak — the animation ladder and the
                    // per-surface waterfall toggles — and the content
                    // geometry maps the box beside the (possibly hidden)
                    // sidebar.
                    ContentMidgroundLayer { control: content_petal_control.clone() }
                    // A small always-available drag handle above the content
                    // page (borderless windows only — a native title bar
                    // already drags the window). The grip LINE is a real
                    // child element and the grab target — the strip's empty
                    // shoulders do not drag.
                    if borderless_window {
                        div {
                            class: "content-drag-strip",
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
                            AppPage::Home => rsx! { ShowcasePage { t } },
                            AppPage::Settings => rsx! { SettingsPage { settings: current_settings_snapshot.clone(), save_error: current_settings_error, t, on_save, focus: settings_focus } },
                            AppPage::Shortcuts => rsx! { ShortcutsPage { t } },
                            AppPage::About => rsx! { AboutPage { t, on_navigate, install_note: current_install_note, install_busy: is_install_busy, on_install: on_install_app, switch_note: current_switch_note.clone(), switch_busy: is_switch_busy, on_switch_interface, about_action, on_check_update: on_about_check, on_open_update: on_open_update, update_interval_days: current_update_interval_days, on_set_update_interval } },
                            AppPage::Uninstall => rsx! { UninstallPage { items: current_cleanup_items, removed_note: current_cleanup_removed, backup_note: current_cleanup_backup, busy: is_cleanup_busy, t, on_clean: on_clean_uninstall } },
                        }}
                    }
                }
                // The seam strip — the hover lane that peeks a collapsed
                // panel open until the pointer leaves the seam area. The
                // lane is full-height in BOTH directions — the
                // window-controls dock mirrors with the interface language
                // now (top-right in RTL), so it sits on the lane's OPPOSITE
                // side there and the invisible strip can never swallow the
                // blossoms' clicks in either direction. The collapse toggle
                // rides the lane's TOP, straddling the divider line itself —
                // always visible in both states: expanded it sits on the
                // seam, collapsed the lane (and the toggle with it) hugs the
                // window edge, so the collapse is never a dead end and no
                // extra floating button is needed. Hovering the toggle is
                // hovering the lane (it is a child), so the peek behaviour is
                // preserved exactly. While the window is NARROW the toggle
                // button is ALWAYS RENDERED but DISABLED — the panel auto-hid
                // with the regime, so the toggle must never cycle the
                // pin/unpin rhythm there; but hiding it outright left nothing
                // on screen marking WHERE to hover for the reveal. So the
                // button stays as the landmark: rendered at the seam in every
                // regime, dimmed and click-inert while narrow, live again
                // once the window grows back past 900px, where the plain
                // wide-window collapse rhythm (button always visible in both
                // states) resumes untouched.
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
            // A failed interface switch (F1 / About `Switch to TUI`) explains
            // itself on EVERY page. The note used to render only inside the
            // About page, so a failure triggered from any other page was
            // invisible — F1 appeared to do nothing. The About page keeps its
            // own inline note; this toast covers every other page and clears
            // on click.
            if !current_switch_note.is_empty() && selected_page != AppPage::About {
                div {
                    class: "switch-failure-toast",
                    role: "status",
                    onclick: move |_| switch_note_dismiss.set(String::new()),
                    "{current_switch_note}"
                }
            }
            // The update center's one popup rides above every page — the
            // startup check's local offer, the Installed button's release
            // check (spinning blossom → found update → download → install),
            // and the Update button's re-opened offer all live here. The
            // dialog renders nothing while the phase is Hidden.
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

/// Reveal the hidden startup window. `main` creates the window with
/// `with_visible(false)`, so the GTK window cannot flash its default white
/// surface before the WebView has rendered the themed canvas. Both startup
/// roots — the product shell (`App`) and the bootstrap Requirements screen
/// (`RequirementsRoot`) — mount this component, so the window appears
/// whichever screen starts. The short yield after mount lets the initial
/// edits reach the WebView and paint one full themed frame before the window
/// becomes visible.
#[component]
pub(crate) fn RevealWindow() -> Element {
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

/// The compiled-in stylesheet: the CSS, the custom fonts and the brand icon
/// are all embedded at build time (see build.rs and gui_assets.rs), so the
/// release binary carries its whole visual identity with no external asset
/// files. This component is prop-less so it never re-renders.
#[component]
pub(crate) fn BundledStylesheet() -> Element {
    // The custom fonts load before main.css so the @font-face rules win.
    let custom_fonts = crate::gui_assets::custom_fonts_css();
    let mut stylesheet = String::new();
    if !custom_fonts.is_empty() {
        stylesheet.push_str(custom_fonts);
    }
    stylesheet.push_str(include_str!("../../../../assets/main.css"));
    rsx! { document::Style { {stylesheet} } }
}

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

/// GUI side of the interface switch. About's `Switch to TUI` action and the
/// F1 chord run the ONE shared Core routine (Blueprint §21.10): flip the
/// saved default to the terminal interface, spawn the product launcher
/// detached (it opens the terminal interface fresh on its home screen), and
/// close this window. A failed switch explains itself and the GUI stays open
/// with the previous default restored.
fn switch_to_tui(_settings: &Settings, _persist_default: bool) -> Result<(), String> {
    use sakura_starter_core::cli::Frontend;
    sakura_starter_core::services::handoff::restart_in_frontend(Frontend::Tui)
}
