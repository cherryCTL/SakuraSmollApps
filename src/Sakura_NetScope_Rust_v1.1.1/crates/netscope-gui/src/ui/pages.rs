use super::{
    components::{
        ActionButton, Dialog, EmptyState, FilterChips, InstallDialog, Island, KeyValueRow,
        QualityBar, SakuraSelect, SectionLabel, StatusBadge,
    },
    shell::AppPage,
};
use crate::{
    app::CatalogEvent,
    i18n::{Language, Texts},
    model::{
        ProbeResult, ProbeStatus, Provider, ProviderGroup, Region, ScanSnapshot, Settings,
        StateHealth, TargetCatalog, TargetGroup, TargetItem, TargetPrefix, TrafficSnapshot,
        name_fa, provider::valid_host, state_health,
    },
    persistence::AppPaths,
    services::{
        cleaner::CleanupItem,
        configs::{ConfigPreferences, ExtractedConfig},
        npvs_unlock::NpvPassphrase,
        diagnostics::{ToolStatus, alternative_installed},
        environment::EnvironmentSnapshot,
        procmeta::ProcessIdentity,
        speedtest::{EndpointHealthRow, SpeedProgress, SpeedTestResult},
        ssh::{
            AuthorizedKeyEntry, SshAudit, SshConnectRequest, SshHistoryEntry, SshKeyInfo,
            SshRemoteInstall, SshServerStatus, SshSession,
        },
        system_mirrors::SystemMirrorScan,
    },
    shortcuts::{ShortcutRequest, app_shortcuts},
    theme::catalog::themes,
};
use chrono::Local;
use dioxus::prelude::*;
use std::{collections::HashMap, path::PathBuf};

/// One row of the local file-results list (last scan).
fn conversion_status_label(
    status: &crate::services::configs::ConversionStatus,
    t: &Texts,
) -> &'static str {
    use crate::services::configs::ConversionStatus as S;
    match status {
        S::Converted => t.configs_status_converted,
        S::PartiallyConverted => t.configs_status_partially,
        S::Empty => t.configs_status_empty,
        S::Invalid => t.configs_status_invalid,
        S::Unsupported => t.configs_status_unsupported,
        S::Locked => t.configs_status_locked,
        S::ReadError => t.configs_status_read_error,
        S::ParseError => t.configs_status_parse_error,
        S::ConversionError => t.configs_status_conversion_error,
        S::TrashError => t.configs_status_trash_error,
    }
}

fn conversion_status_tone(status: &crate::services::configs::ConversionStatus) -> &'static str {
    use crate::services::configs::ConversionStatus as S;
    match status {
        S::Converted => "ok",
        S::PartiallyConverted => "warn",
        S::Empty | S::Unsupported => "muted",
        S::Locked => "warn",
        _ => "error",
    }
}

#[component]
pub fn ConfigsPage(
    links: Vec<ExtractedConfig>,
    files: Vec<crate::services::configs::FileConversionResult>,
    scan_stats: Option<crate::services::configs::ScanStats>,
    progress: crate::services::configs::ScanProgress,
    busy: bool,
    fetching: bool,
    sources_processed: usize,
    sources_failed: usize,
    /// v0.9.72: how many endpoints this fetch run covers (the enabled
    /// source count from settings) — the progress island's denominator.
    sources_total: usize,
    /// v0.9.72: the user's NPV passphrase list (label/icon/secret), tried
    /// on locked containers during the local scan.
    passwords: Vec<NpvPassphrase>,
    t: Texts,
    on_cancel: EventHandler<()>,
    on_scan_local: EventHandler<()>,
    on_fetch_remote: EventHandler<()>,
    on_copy_all: EventHandler<()>,
    /// v0.9.72: every mutation of the passphrase list lands here and is
    /// persisted by the shell.
    on_passwords_change: EventHandler<Vec<NpvPassphrase>>,
    /// v0.9.3: empties the output island and the file results in one go.
    on_clear: EventHandler<()>,
    /// v0.9.3: the per-row Delete button — moves one original file to the
    /// app trash and flips its row to "Deleted".
    on_delete_file: EventHandler<std::path::PathBuf>,
) -> Element {
    // v0.9.1: the statistics moved out of the page body into an on-demand
    // Info dialog in the island toolbar (master-prompt Part 13 data,
    // nothing hardcoded — no scan yet means zeros).
    let mut info_open = use_signal(|| false);
    // v0.9.72: the NPV passphrase manager and the locked-file author
    // information ride their own dialogs.
    let mut passwords_open = use_signal(|| false);
    let mut author_open = use_signal(|| None::<crate::services::npvs_unlock::NpvsAuthorInfo>);
    let has_links = !links.is_empty();
    let has_files = !files.is_empty();
    // Clear needs something to clear and a quiet moment — while a scan or a
    // fetch is running the task would refill the island right after.
    let can_clear = !busy && (has_links || has_files);
    let output_text = links
        .iter()
        .map(|item| item.link.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let local_count = links
        .iter()
        .filter(|item| item.origin == crate::services::configs::ConfigOrigin::Local)
        .count();
    let remote_count = links.len().saturating_sub(local_count);
    let stats = scan_stats.clone().unwrap_or_default();
    // The fetch progress numbers, computed once for the progress island.
    let fetch_total = sources_total.max(sources_processed);
    let fetch_percent = if fetch_total > 0 {
        (100.0 * sources_processed as f64 / fetch_total as f64).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let fetch_summary = t.configs_fetch_progress(
        sources_processed,
        fetch_total,
        sources_processed.saturating_sub(sources_failed),
        sources_failed,
    );
    let passphrase_line = if progress.passphrase_total > 0 {
        Some(t.configs_passphrase_progress(
            progress.passphrase_attempts,
            progress.passphrase_total,
            &progress.passphrase_file,
        ))
    } else {
        None
    };
    // The author dialog's owned snapshot (and its derived rows — the rsx
    // itself stays pure elements).
    let author_now = (*author_open.read()).clone();
    let author_methods = author_now
        .as_ref()
        .map(|info| info.unlock_methods.join(", "))
        .unwrap_or_default();
    let author_rows = author_now
        .as_ref()
        .map(|info| info.fields.clone())
        .unwrap_or_default();
    let author_has_rows = !author_rows.is_empty();
    // The passphrase editor's draft state.
    let mut draft_label = use_signal(String::new);
    let mut draft_secret = use_signal(String::new);
    let mut draft_icon = use_signal(|| crate::model::PREFIX_ICONS[0].to_string());
    let draft_error = use_signal(String::new);
    let passwords_open_now = *passwords_open.read();
    let draft_label_now = draft_label.read().clone();
    let draft_secret_now = draft_secret.read().clone();
    let draft_error_now = draft_error.read().clone();
    let draft_icon_row: Vec<(String, bool)> = crate::model::PREFIX_ICONS
        .iter()
        .map(|glyph| {
            let picked = draft_icon.read().eq(glyph);
            (glyph.to_string(), picked)
        })
        .collect();
    let passwords_limit_note = t.configs_passwords_limit;
    let can_add = passwords.len() < crate::services::npvs_unlock::PASSPHRASE_LIST_MAX;
    // Add: validate the draft, name it, commit the whole list.
    let add_draft = {
        let t = t;
        let change = on_passwords_change;
        let list = passwords.clone();
        let mut draft_label = draft_label;
        let mut draft_secret = draft_secret;
        let mut draft_icon = draft_icon;
        let mut draft_error = draft_error;
        move |_: MouseEvent| {
            let secret = draft_secret.read().clone();
            if !NpvPassphrase::valid_secret(&secret) {
                draft_error.set(t.configs_passwords_invalid.to_string());
                return;
            }
            if list.len() >= crate::services::npvs_unlock::PASSPHRASE_LIST_MAX {
                draft_error.set(t.configs_passwords_limit.to_string());
                return;
            }
            let label = {
                let trimmed = draft_label.read().trim().to_string();
                if trimmed.is_empty() {
                    format!("{} {}", t.configs_passwords, list.len() + 1)
                } else {
                    trimmed
                }
            };
            let mut next = list.clone();
            next.push(NpvPassphrase {
                label,
                icon: draft_icon.read().clone(),
                secret,
            });
            change.call(next);
            draft_label.set(String::new());
            draft_secret.set(String::new());
            draft_icon.set(crate::model::PREFIX_ICONS[0].to_string());
            draft_error.set(String::new());
        }
    };

    rsx! {
        div { class: "page-stack configs-page",
            Island {
                // v0.9.3→v0.9.72: the live indicator keeps its steady
                // "Ready" face — the busy story moved to the progress
                // island below ("به جای اینکه متن ready رو عوض کنه").
                // Every action sits opposite it: NPV, Passwords, Copy all,
                // Remote, Cancel (only while busy), Info and Clear.
                title: String::new(),
                class: Some("configs-island".to_string()),
                heading_leading: rsx! {
                    span { class: "configs-state", "{t.configs_ready}" }
                },
                heading_extra: rsx! {
                    div { class: "island-heading-actions configs-toolbar",
                        ActionButton { label: t.configs_scan_local.to_string(), onclick: move |_| on_scan_local.call(()), disabled: busy, primary: false }
                        // v0.9.72: the NPV passphrase manager — the list
                        // the scan tries on locked containers.
                        ActionButton { label: t.configs_passwords.to_string(), onclick: move |_| passwords_open.set(true), disabled: false, primary: false }
                        ActionButton { label: t.configs_copy_all.to_string(), onclick: move |_| on_copy_all.call(()), disabled: !has_links, primary: false }
                        ActionButton { label: t.configs_fetch_remote.to_string(), onclick: move |_| on_fetch_remote.call(()), disabled: busy, primary: false }
                        if busy {
                            ActionButton { label: t.configs_cancel.to_string(), onclick: move |_| on_cancel.call(()), disabled: false, primary: false }
                        }
                        ActionButton { label: t.configs_info.to_string(), onclick: move |_| info_open.set(true), disabled: false, primary: false }
                        ActionButton { label: t.configs_clear.to_string(), onclick: move |_| on_clear.call(()), disabled: !can_clear, primary: false }
                    }
                },
                if has_links {
                    // v0.9.3: no inner heading and no island title — the live
                    // indicator leads the heading, so the textarea starts
                    // immediately.
                    div { class: "configs-output-block",
                        textarea {
                            class: "configs-output",
                            id: "configs-output",
                            readonly: true,
                            spellcheck: "false",
                            dir: "ltr",
                            value: "{output_text}",
                            rows: 16,
                        }
                    }
                } else if !busy {
                    EmptyState { title: t.configs_no_links.to_string(), detail: t.configs_empty_hint.to_string() }
                }
            }
            // v0.9.72: the busy island — between the output island and the
            // file results, visible ONLY while work runs. The spinning
            // blossom is the update center's own animation, and the numbers
            // under it answer "how far along, how well".
            if busy {
                Island {
                    title: String::new(),
                    class: Some("configs-progress-island".to_string()),
                    div { class: "update-check-spinner-row configs-progress-live",
                        div { class: "update-check-spinner",
                            span { class: "update-check-blossom", "✿" }
                        }
                        p { class: "update-check-label", role: "status",
                            if fetching { "{t.configs_fetching}" } else { "{t.configs_scanning}" }
                        }
                    }
                    if fetching {
                        div { class: "configs-progress-rail", role: "meter",
                            div { class: "configs-progress-fill", style: "width: {fetch_percent:.0}%" }
                        }
                        p { class: "configs-progress-summary", "{fetch_summary} · {t.percent(fetch_percent)}" }
                    } else {
                        div { class: "configs-progress",
                            if !progress.current_directory.is_empty() {
                                div { class: "configs-progress-dir",
                                    span { class: "configs-progress-label", "{t.configs_current_dir}: " }
                                    span { class: "configs-progress-path", dir: "ltr", "{progress.current_directory}" }
                                }
                            }
                            div { class: "configs-progress-counts",
                                span { "{t.configs_directories}: {progress.directories_visited}" }
                                span { "{t.configs_stats_files}: {progress.files_discovered}" }
                                span { "{t.configs_stats_converted}: {progress.files_converted}" }
                                span { "{t.configs_stats_failed}: {progress.files_failed}" }
                                span { "{t.configs_status_locked}: {progress.locked_files}" }
                                span { "{t.configs_status_unsupported}: {progress.unsupported_files}" }
                                span { "{t.configs_count}: {progress.extracted_configs}" }
                            }
                            if let Some(line) = passphrase_line {
                                p { class: "configs-progress-summary", dir: "auto", "{line}" }
                            }
                        }
                    }
                }
            }
            // v0.9.72: the file results live in their own island — the
            // progress island sits between it and the output above.
            if !files.is_empty() {
                Island {
                    title: String::new(),
                    class: Some("configs-files-island".to_string()),
                    div { class: "configs-files",
                        SectionLabel { title: t.configs_file_results.to_string(), status: None }
                        div { class: "configs-file-list",
                            for file in files.clone() {
                                {
                                    let file = file.clone();
                                    let shows_trash = matches!(
                                        file.status,
                                        crate::services::configs::ConversionStatus::Converted
                                            | crate::services::configs::ConversionStatus::PartiallyConverted
                                    );
                                    let delete_target = file.path.clone();
                                    let author_info = file.author_info.clone();
                                    let unlocked_with = file.unlocked_with.clone();
                                    rsx! {
                                        div { class: "configs-file-row",
                                            div { class: "configs-file-status",
                                                span { class: "status-pill {conversion_status_tone(&file.status)}", "{conversion_status_label(&file.status, &t)}" }
                                                if let Some(label) = unlocked_with {
                                                    span { class: "configs-file-unlock", title: "{label}", "«{label}»" }
                                                }
                                                if let Some(info) = author_info {
                                                    // v0.9.72: the load-time
                                                    // message of the locked
                                                    // container, readable
                                                    // without any key.
                                                    button {
                                                        class: "configs-author-button",
                                                        r#type: "button",
                                                        onclick: move |_| author_open.set(Some(info.clone())),
                                                        "{t.configs_author_button}"
                                                    }
                                                }
                                                if shows_trash {
                                                    span { class: if file.trashed { "configs-file-trash gone" } else { "configs-file-trash kept" },
                                                        if file.trashed { "{t.configs_file_deleted}" } else { "{t.configs_file_kept}" }
                                                    }
                                                    // v0.9.3: a kept original can be removed right
                                                    // from its row — the button disappears once the
                                                    // file is gone.
                                                    if !file.trashed {
                                                        button {
                                                            class: "configs-file-delete",
                                                            title: "{file.path.display()}",
                                                            onclick: move |_| on_delete_file.call(delete_target.clone()),
                                                            "{t.configs_delete}"
                                                        }
                                                    }
                                                }
                                            }
                                            span { class: "configs-file-path", dir: "ltr", title: "{file.path.display()}", "{file.path.display()}" }
                                            span { class: "configs-file-message", dir: "auto", "{file.message}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if *info_open.read() {
            Dialog { title: t.configs_stats_title.to_string(), on_close: move |_| info_open.set(false),
                div { class: "configs-stats-grid",
                    div { class: "configs-stat", span { class: "configs-stat-value", "{links.len()}" } span { class: "configs-stat-label", "{t.configs_stats_total}" } }
                    div { class: "configs-stat", span { class: "configs-stat-value", "{local_count}" } span { class: "configs-stat-label", "{t.configs_stats_local}" } }
                    div { class: "configs-stat", span { class: "configs-stat-value", "{remote_count}" } span { class: "configs-stat-label", "{t.configs_stats_remote}" } }
                    div { class: "configs-stat", span { class: "configs-stat-value", "{stats.files_discovered}" } span { class: "configs-stat-label", "{t.configs_stats_files}" } }
                    div { class: "configs-stat", span { class: "configs-stat-value", "{stats.files_converted}" } span { class: "configs-stat-label", "{t.configs_stats_converted}" } }
                    div { class: "configs-stat", span { class: "configs-stat-value", "{stats.files_failed}" } span { class: "configs-stat-label", "{t.configs_stats_failed}" } }
                    div { class: "configs-stat", span { class: "configs-stat-value", "{stats.directories_visited}" } span { class: "configs-stat-label", "{t.configs_directories}" } }
                    div { class: "configs-stat", span { class: "configs-stat-value", "{sources_processed}" } span { class: "configs-stat-label", "{t.configs_stats_sources}" } }
                    div { class: "configs-stat", span { class: "configs-stat-value", "{sources_failed}" } span { class: "configs-stat-label", "{t.configs_stats_sources_failed}" } }
                }
            }
        }
        // v0.9.72: the locked container's own message — the NPV tool's
        // load-time note plus the readable structure.
        if let Some(info) = author_now {
            Dialog {
                title: t.configs_author_title.to_string(),
                on_close: move |_| author_open.set(None),
                p { class: "configs-author-hint", "{t.configs_author_hint}" }
                div { class: "configs-author-rows",
                    div { class: "configs-author-row",
                        span { class: "configs-author-key", "{t.configs_author_generation}" }
                        span { class: "configs-author-value", "{info.generation} · NPVS v{info.version}" }
                    }
                    div { class: "configs-author-row",
                        span { class: "configs-author-key", "{t.configs_author_methods}" }
                        span { class: "configs-author-value", dir: "ltr", "{author_methods}" }
                    }
                    for (key, value) in author_rows {
                        div { class: "configs-author-row", key: "{key}",
                            span { class: "configs-author-key", "{key}" }
                            span { class: "configs-author-value", dir: "auto", "{value}" }
                        }
                    }
                    if !author_has_rows {
                        p { class: "configs-author-empty", "{t.configs_author_empty}" }
                    }
                }
            }
        }
        if passwords_open_now {
            Dialog {
                title: t.configs_passwords_title.to_string(),
                on_close: move |_| passwords_open.set(false),
                p { class: "configs-passwords-hint", "{t.configs_passwords_hint}" }
                p { class: "configs-passwords-limit", "{passwords_limit_note}" }
                div { class: "npv-passwords-list",
                    if passwords.is_empty() {
                        p { class: "npv-passwords-empty", "{t.configs_passwords_empty}" }
                    }
                    for (index, entry) in passwords.iter().enumerate() {
                        {
                            let entry = entry.clone();
                            let list_snapshot = passwords.clone();
                            let change = on_passwords_change;
                            rsx! {
                                div { class: "npv-password-row", key: "{index}-{entry.label}",
                                    span { class: "npv-password-icon", "{entry.icon}" }
                                    div { class: "npv-password-fields",
                                        span { class: "npv-password-name", "{entry.label}" }
                                        span { class: "npv-password-secret", aria_label: "{t.configs_passwords_secret}", "••••••••" }
                                    }
                                    button {
                                        class: "npv-password-remove",
                                        r#type: "button",
                                        aria_label: "{t.configs_passwords_remove}",
                                        onclick: move |_| {
                                            let mut next = list_snapshot.clone();
                                            if index < next.len() {
                                                next.remove(index);
                                            }
                                            change.call(next);
                                        },
                                        "×"
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "npv-password-add",
                    div { class: "npv-password-add-row",
                        div { class: "prefix-editor-field",
                            span { class: "prefix-editor-label", "{t.configs_passwords_name}" }
                            input {
                                class: "prefix-editor-input",
                                r#type: "text",
                                value: "{draft_label_now}",
                                aria_label: "{t.configs_passwords_name}",
                                onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
                                oninput: move |event| draft_label.set(event.value()),
                            }
                        }
                        div { class: "prefix-editor-field",
                            span { class: "prefix-editor-label", "{t.configs_passwords_secret}" }
                            input {
                                class: "prefix-editor-input",
                                r#type: "password",
                                value: "{draft_secret_now}",
                                aria_label: "{t.configs_passwords_secret}",
                                autocomplete: "off",
                                onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
                                oninput: move |event| draft_secret.set(event.value()),
                            }
                        }
                    }
                    div { class: "npv-password-add-row",
                        div { class: "prefix-editor-field",
                            span { class: "prefix-editor-label", "{t.configs_passwords_icon}" }
                            div { class: "prefix-icon-row",
                                for (glyph_value, picked) in draft_icon_row {
                                    button {
                                        class: if picked { "prefix-icon-pick picked" } else { "prefix-icon-pick" },
                                        r#type: "button",
                                        aria_label: glyph_value.clone(),
                                        aria_pressed: if picked { "true" } else { "false" },
                                        title: glyph_value.clone(),
                                        onclick: move |_| draft_icon.set(glyph_value.clone()),
                                        "{glyph_value}"
                                    }
                                }
                            }
                        }
                        ActionButton { label: t.configs_passwords_add.to_string(), onclick: add_draft, disabled: Some(!can_add), primary: Some(true) }
                    }
                }
                if !draft_error_now.is_empty() {
                    p { class: "npv-password-error", role: "alert", "{draft_error_now}" }
                }
                p { class: "npv-password-footnote", "{t.configs_passwords_stored_locally}" }
            }
        }
    }
}

/// Context-menu state for one monitored target row. Right-click supplies real
/// cursor coordinates; the keyboard path (Shift+F10 / Menu key) centres the
/// menu instead of needing a mouse position.
#[derive(Clone, Debug)]
struct RowMenu {
    provider: Provider,
    x: Option<i32>,
    y: Option<i32>,
}

#[component]
pub fn DashboardPage(
    providers: Vec<Provider>,
    snapshot: ScanSnapshot,
    environment: EnvironmentSnapshot,
    settings: Settings,
    /// v0.9.28: the target-prefix catalog driving the four islands.
    catalog: TargetCatalog,
    t: Texts,
    on_refresh: EventHandler<()>,
    on_pause: EventHandler<()>,
    /// v0.5.2: the scan-group pause pills in the section headers save the
    /// toggled flag straight back through the app's settings pipeline.
    on_save: EventHandler<Settings>,
    /// v0.9.28: prefix/item mutations from the island selectors and the
    /// manage islands below.
    on_catalog: EventHandler<CatalogEvent>,
    /// v0.9.45: the per-group UNFREEZE slots riding the app shell — the
    /// four booleans mirror the four scan groups ([global providers,
    /// inside providers, global sites, inside sites]). While the global
    /// monitor pause holds, a set slot keeps that ONE island's pill
    /// unfrozen (and the shell's scheduler keeps that island scanning);
    /// every global pause cycle clears them. See the resume handlers
    /// below for the full story.
    unfrozen_groups: Signal<[bool; 4]>,
) -> Element {
    let privacy = settings.privacy_mode;
    // Rows shown by the two region islands and walked by the keyboard: every
    // target of the four groups. v0.9.29: a PAUSED group keeps its rows —
    // frozen at the last values and dimmed — instead of collapsing into an
    // empty state, so the island visibly "is paused" rather than vanishing.
    // The connection chip judges only the groups that actually scan.
    let visible_providers: Vec<Provider> = providers
        .iter()
        .filter(|provider| provider.group != ProviderGroup::Mirrors)
        .cloned()
        .collect();
    let enabled_providers: Vec<Provider> = visible_providers
        .iter()
        .filter(|provider| provider.enabled(&settings))
        .cloned()
        .collect();
    let state = snapshot.overall_state(&enabled_providers);
    // Only a paused monitor shows the last-update stamp, inside its indicator.
    let paused_note = snapshot
        .completed_at
        .map(|value| {
            let elapsed = (Local::now() - value).num_seconds().max(0);
            t.paused_note(&t.ago(elapsed), &value.format("%H:%M:%S").to_string())
        })
        .unwrap_or_else(|| t.not_updated_yet.to_string());
    let pause_label = (if snapshot.paused { t.resume } else { t.pause }).to_string();
    // v0.9.45: the per-group unfreeze slots — while the global pause
    // holds, a set slot keeps THAT island's pill unfrozen (and the
    // shell's scheduler keeps that island's cadence alive).
    let unfrozen = *unfrozen_groups.read();
    let degraded_threshold = settings.degraded_rtt_ms;
    let environment_sampled_at = environment
        .sampled_at
        .as_ref()
        .map(|sampled| sampled.format("%H:%M:%S").to_string());
    let sampled_at_display = environment_sampled_at
        .as_deref()
        .map(|value| t.digits(value));
    let vpn_display = if environment.vpn_interface.is_empty() {
        String::new()
    } else if environment.vpn_state.is_empty() {
        environment.vpn_interface.clone()
    } else {
        format!("{} · {}", environment.vpn_interface, environment.vpn_state)
    };
    let gateway_rtt_display = environment
        .gateway_rtt_ms
        .map(|ms| t.ms(ms))
        .unwrap_or_default();
    let mut selected_provider = use_signal(|| None::<Provider>);
    // Right-click host menu; keyboard opens the same menu without coordinates.
    let mut context_menu = use_signal(|| None::<RowMenu>);
    // Keyboard row selection (provider id) driven by the shortcut bus.
    let mut keyboard_row = use_signal(|| None::<String>);
    // Compact connection status shown between the pause button and the
    // scanning indicator: just the overall state, nothing else.
    let (connection_label, connection_tone) = match state.label() {
        "CONNECTED" => (t.connected, "ok"),
        "LOCAL ONLY" => (t.local_only, "warn"),
        "DISCONNECTED" => (t.offline, "error"),
        _ => (t.unknown_state, "muted"),
    };
    // The keyboard walks the flattened list of visible rows in render order:
    // international providers, Iranian providers, international sites,
    // Iranian sites (v0.5.2: sites live in their own islands below).
    let keyboard_rows: Vec<Provider> = [
        (Region::Global, ProviderGroup::Providers),
        (Region::Inside, ProviderGroup::Providers),
        (Region::Global, ProviderGroup::Sites),
        (Region::Inside, ProviderGroup::Sites),
    ]
    .into_iter()
    .flat_map(|(region, group)| {
        visible_providers
            .iter()
            .filter(|provider| provider.region == region && provider.group == group)
            .cloned()
            .collect::<Vec<_>>()
    })
    .collect();
    // Subscribe the render to the keyboard selection so the row highlight,
    // the Ctrl+C copy target and the context-menu target all stay in sync.
    let keyboard_selected = keyboard_row.read().clone();
    // Clicking a row also becomes the keyboard selection, so Enter / Ctrl+C /
    // Shift+F10 keep acting on whatever the user last touched.
    let select_provider = move |provider: Provider| {
        keyboard_row.set(Some(provider.id.clone()));
        selected_provider.set(Some(provider));
    };
    let open_context_menu = move |payload: (Provider, i32, i32)| {
        context_menu.set(Some(RowMenu {
            provider: payload.0,
            x: Some(payload.1),
            y: Some(payload.2),
        }));
    };
    // v0.5.2: scan-group pause pills — each one flips its flag through the
    // settings pipeline, exactly like the Scanning settings page would.
    // The handlers are typed EventHandler so the same toggle can feed both
    // the island-heading pill and the section-header pill (Copy).
    let global_providers_settings = settings.clone();
    let on_toggle_global_providers: EventHandler<()> = Callback::new(move |_| {
        let mut next = global_providers_settings.clone();
        next.scan_global_providers = !next.scan_global_providers;
        on_save.call(next);
    });
    let inside_providers_settings = settings.clone();
    let on_toggle_inside_providers: EventHandler<()> = Callback::new(move |_| {
        let mut next = inside_providers_settings.clone();
        next.scan_inside_providers = !next.scan_inside_providers;
        on_save.call(next);
    });
    let global_sites_settings = settings.clone();
    let on_toggle_global_sites: EventHandler<()> = Callback::new(move |_| {
        let mut next = global_sites_settings.clone();
        next.scan_global_sites = !next.scan_global_sites;
        on_save.call(next);
    });
    let inside_sites_settings = settings.clone();
    let on_toggle_inside_sites: EventHandler<()> = Callback::new(move |_| {
        let mut next = inside_sites_settings.clone();
        next.scan_inside_sites = !next.scan_inside_sites;
        on_save.call(next);
    });
    // v0.9.32→v0.9.45: the per-group RESUME while the global pause
    // (Ctrl+Space / the dashboard pause button) holds. The v0.9.32
    // design lifted the global pause by ZEROING the other three groups'
    // SAVED flags — which stranded those islands "paused" for good:
    // after the next pause/unpause cycle nothing visibly changed for
    // them and no island followed the global button any more (a field
    // report: "if you change one paused island to scanning and then
    // take it out of pause, it bugs out — no island follows the pause
    // button any more"). The saved flags are now NEVER touched by a
    // frozen-pill click: the clicked island's OWN flag turns on (its
    // genuinely paused-by-settings case included), its UNFREEZE slot
    // flips true in the shell's override signal, and the global pause
    // itself STAYS — so the clicked island scans again while the other
    // three stay frozen exactly as they look. The next global toggle
    // (the button or Ctrl+Space, pausing or resuming) clears every slot
    // and each island falls back to its own saved flag — all four
    // follow the master again.
    let global_providers_resume_settings = settings.clone();
    let on_resume_global_providers: EventHandler<()> = Callback::new(move |_| {
        let mut next = global_providers_resume_settings.clone();
        next.scan_global_providers = true;
        on_save.call(next);
        unfrozen_groups.with_mut(|slots| slots[0] = true);
    });
    let inside_providers_resume_settings = settings.clone();
    let on_resume_inside_providers: EventHandler<()> = Callback::new(move |_| {
        let mut next = inside_providers_resume_settings.clone();
        next.scan_inside_providers = true;
        on_save.call(next);
        unfrozen_groups.with_mut(|slots| slots[1] = true);
    });
    let global_sites_resume_settings = settings.clone();
    let on_resume_global_sites: EventHandler<()> = Callback::new(move |_| {
        let mut next = global_sites_resume_settings.clone();
        next.scan_global_sites = true;
        on_save.call(next);
        unfrozen_groups.with_mut(|slots| slots[2] = true);
    });
    let inside_sites_resume_settings = settings.clone();
    let on_resume_inside_sites: EventHandler<()> = Callback::new(move |_| {
        let mut next = inside_sites_resume_settings.clone();
        next.scan_inside_sites = true;
        on_save.call(next);
        unfrozen_groups.with_mut(|slots| slots[3] = true);
    });
    // The shell applies `zoom: var(--ui-scale)`, so fixed-position client
    // coordinates are divided back into the zoomed coordinate space.
    let ui_scale = settings.ui_scale.max(0.01);
    // Drain page-scoped keyboard requests (arrows, Enter, Ctrl+C, menu, Esc).
    let mut shortcut_bus = use_context::<Signal<Vec<ShortcutRequest>>>();
    use_effect(move || {
        let requests = shortcut_bus.read().clone();
        if requests.is_empty() {
            return;
        }
        shortcut_bus.write().clear();
        for request in requests {
            if request == ShortcutRequest::Escape {
                if context_menu.read().is_some() {
                    context_menu.set(None);
                } else if selected_provider.read().is_some() {
                    selected_provider.set(None);
                }
                continue;
            }
            handle_provider_keyboard_requests(
                request,
                &keyboard_rows,
                keyboard_row,
                selected_provider,
                context_menu,
            );
        }
    });
    rsx! {
        div { class: "page-stack",
            div { class: "dashboard-actions",
                // Only a paused monitor needs a manual refresh; while scanning is
                // live the button would be hidden anyway, so it is not rendered.
                if snapshot.paused {
                    ActionButton { label: t.refresh.to_string(), onclick: move |_| on_refresh.call(()), disabled: snapshot.is_running, primary: true }
                }
                ActionButton { label: pause_label, onclick: move |_| on_pause.call(()), disabled: false, primary: false }
                span { class: "connection-chip {connection_tone}", "{connection_label}" }
                // v0.9.31: a paused monitor says so IMMEDIATELY. The old
                // order checked `is_running` first, so pausing while a scan
                // was mid-flight kept the chip pulsing "scanning" until the
                // probes finished — the pause button and Ctrl+Space looked
                // broken. Paused now wins over running.
                span { class: if snapshot.is_running && !snapshot.paused { "live-indicator active" } else { "live-indicator" }, span { class: "live-dot" } if snapshot.paused { "{paused_note}" } else if snapshot.is_running { "{t.scanning}" } else { "{t.idle}" } }
            }
            Island { title: t.network_environment.to_string(), class: Some("environment-island environment-top".to_string()),
                heading_extra: rsx! {
                    if let Some(sampled) = sampled_at_display {
                        span { class: "region-count", "{t.sampled_at} {sampled}" }
                    }
                },
                // v0.3.6: one four-column list — network / addresses /
                // performance / proxy — with label → value rows under each
                // header, replacing the three banded tile islands.
                div { class: "env-columns",
                    div { class: "env-column",
                        span { class: "env-column-head", "{t.col_network}" }
                        EnvValueRow { label: t.tile_connection, value: environment.network_type.clone(), privacy: false, t }
                        EnvValueRow { label: t.tile_interface, value: environment.interface.clone(), privacy, t }
                        EnvValueRow { label: t.tile_wifi, value: environment.ssid.clone(), privacy, t }
                        EnvValueRow { label: t.tile_vpn, value: vpn_display, privacy, t }
                    }
                    div { class: "env-column",
                        span { class: "env-column-head", "{t.col_addresses}" }
                        EnvValueRow { label: t.tile_local_ip, value: environment.local_ip.clone(), privacy, t }
                        EnvValueRow { label: t.tile_gateway, value: environment.gateway.clone(), privacy, t }
                        // v0.9.88: the public/direct rows show only the
                        // CITY (the long address text retired with the
                        // separate location rows — one row per egress).
                        EnvValueRow { label: t.tile_public_ip, value: location_or_ip(&environment.public_ip, &environment.public_location), privacy, t }
                        EnvValueRow { label: t.tile_direct_ip, value: location_or_ip(&environment.direct_ip, &environment.direct_location), privacy, t }
                        EnvValueRow { label: t.tile_dns, value: environment.dns.clone(), privacy, t }
                    }
                    div { class: "env-column",
                        span { class: "env-column-head", "{t.col_performance}" }
                        EnvValueRow { label: t.tile_download_rate, value: format_rate(&t, environment.download_mbps), privacy: false, t }
                        EnvValueRow { label: t.tile_upload_rate, value: format_rate(&t, environment.upload_mbps), privacy: false, t }
                        EnvValueRow { label: t.tile_gateway_rtt, value: gateway_rtt_display, privacy: false, t }
                    }
                    div { class: "env-column",
                        span { class: "env-column-head", "{t.col_proxy}" }
                        // v0.9.82: «اسم پراکسی» — the chosen (default)
                        // prefix's own name, the column's first row.
                        EnvValueRow { label: t.tile_proxy_name, value: environment.proxy_name.clone(), privacy, t }
                        EnvValueRow { label: t.tile_system_proxy, value: environment.proxy.clone(), privacy, t }
                        EnvValueRow { label: t.tile_netscope_proxy, value: environment.netscope_proxy.clone(), privacy, t }
                        EnvValueRow { label: t.tile_proxy_status, value: environment.netscope_proxy_state.clone(), privacy: false, t }
                        // v0.9.88: the proxy egress row follows the public
                        // and direct ones — the city alone, the address as
                        // the fallback.
                        EnvValueRow { label: t.tile_proxy_ip, value: location_or_ip(&environment.proxy_ip, &environment.proxy_location), privacy, t }
                    }
                }
            }
            div { class: "dashboard-grid",
                div { class: "dashboard-main-column",
                    // v0.5.3: all four groups are plain islands — the island
                    // heading carries the pause/resume pill, the responding
                    // count and the per-section label row are gone. Providers
                    // behave exactly like sites: no inner "PROVIDERS" label,
                    // no "(running)/(paused)" parentheses, no "responding
                    // 12/20" counter, no search-hint chip.
                    Island {
                        title: t.international_network.to_string(),
                        class: Some("region-island".to_string()),
                        heading_leading: rsx! { span { class: "region-symbol global-symbol", "◎" } },
                        // v0.9.61: the scanning/paused pill rides BESIDE the
                        // island TITLE (a field report: "put it next to the
                        // network text, not beside the dropdown") — the
                        // prefix dropdown alone owns the far end of the row.
                        // All four network islands share the same order.
                        heading_after_title: rsx! {
                            ScanToggle { running: settings.scan_global_providers, frozen: snapshot.paused && !unfrozen[0], t, on_toggle: on_toggle_global_providers, on_resume: Some(on_resume_global_providers) }
                        },
                        heading_extra: rsx! {
                            div { class: "island-heading-actions",
                                PrefixIslandSelect { group: TargetGroup::GlobalNetwork, catalog: catalog.clone(), t, on_catalog: on_catalog.clone() }
                            }
                        },
                        // v0.9.28: one uniform scroll box per island — every
                        // region island is as tall as a four-row one and
                        // longer prefixes scroll inside instead of growing
                        // the dashboard.
                        div { class: "region-scroll",
                            ProviderSection { providers: visible_providers.clone(), results: snapshot.results.clone(), history: snapshot.history.clone(), rtt_history: snapshot.rtt_history.clone(), region: Region::Global, group: ProviderGroup::Providers, privacy, enabled: settings.scan_global_providers, degraded_threshold, selected_row: keyboard_selected.clone(), t, on_select: select_provider, on_context_menu: open_context_menu, on_toggle_scan: on_toggle_global_providers }
                        }
                    }
                    Island {
                        title: t.local_network.to_string(),
                        class: Some("region-island".to_string()),
                        heading_leading: rsx! { span { class: "region-symbol inside-symbol", "◈" } },
                        heading_after_title: rsx! {
                            ScanToggle { running: settings.scan_inside_providers, frozen: snapshot.paused && !unfrozen[1], t, on_toggle: on_toggle_inside_providers, on_resume: Some(on_resume_inside_providers) }
                        },
                        heading_extra: rsx! {
                            div { class: "island-heading-actions",
                                PrefixIslandSelect { group: TargetGroup::LocalNetwork, catalog: catalog.clone(), t, on_catalog: on_catalog.clone() }
                            }
                        },
                        div { class: "region-scroll",
                            ProviderSection { providers: visible_providers.clone(), results: snapshot.results.clone(), history: snapshot.history.clone(), rtt_history: snapshot.rtt_history.clone(), region: Region::Inside, group: ProviderGroup::Providers, privacy, enabled: settings.scan_inside_providers, degraded_threshold, selected_row: keyboard_selected.clone(), t, on_select: select_provider, on_context_menu: open_context_menu, on_toggle_scan: on_toggle_inside_providers }
                        }
                    }
                    Island {
                        title: t.international_sites.to_string(),
                        class: Some("region-island".to_string()),
                        heading_leading: rsx! { span { class: "region-symbol global-symbol", "◎" } },
                        heading_after_title: rsx! {
                            ScanToggle { running: settings.scan_global_sites, frozen: snapshot.paused && !unfrozen[2], t, on_toggle: on_toggle_global_sites, on_resume: Some(on_resume_global_sites) }
                        },
                        heading_extra: rsx! {
                            div { class: "island-heading-actions",
                                PrefixIslandSelect { group: TargetGroup::GlobalSites, catalog: catalog.clone(), t, on_catalog: on_catalog.clone() }
                            }
                        },
                        div { class: "region-scroll",
                            ProviderSection { providers: visible_providers.clone(), results: snapshot.results.clone(), history: snapshot.history.clone(), rtt_history: snapshot.rtt_history.clone(), region: Region::Global, group: ProviderGroup::Sites, privacy, enabled: settings.scan_global_sites, degraded_threshold, selected_row: keyboard_selected.clone(), t, on_select: select_provider, on_context_menu: open_context_menu, on_toggle_scan: on_toggle_global_sites }
                        }
                    }
                    Island {
                        // v0.9.28: renamed from "Iranian sites" — the island
                        // is country-agnostic now (presets + own prefixes).
                        title: t.local_sites.to_string(),
                        class: Some("region-island".to_string()),
                        heading_leading: rsx! { span { class: "region-symbol inside-symbol", "◈" } },
                        heading_after_title: rsx! {
                            ScanToggle { running: settings.scan_inside_sites, frozen: snapshot.paused && !unfrozen[3], t, on_toggle: on_toggle_inside_sites, on_resume: Some(on_resume_inside_sites) }
                        },
                        heading_extra: rsx! {
                            div { class: "island-heading-actions",
                                PrefixIslandSelect { group: TargetGroup::LocalSites, catalog: catalog.clone(), t, on_catalog: on_catalog.clone() }
                            }
                        },
                        div { class: "region-scroll",
                            ProviderSection { providers: visible_providers.clone(), results: snapshot.results.clone(), history: snapshot.history.clone(), rtt_history: snapshot.rtt_history.clone(), region: Region::Inside, group: ProviderGroup::Sites, privacy, enabled: settings.scan_inside_sites, degraded_threshold, selected_row: keyboard_selected.clone(), t, on_select: select_provider, on_context_menu: open_context_menu, on_toggle_scan: on_toggle_inside_sites }
                        }
                    }
                }
                div { class: "dashboard-side-column",
                    if let Some(ref error) = snapshot.last_error { div { class: "inline-warning", if privacy { "{t.error_hidden_privacy}" } else { "{error}" } } }
                }
            }
            if let Some(provider) = selected_provider.read().clone() {
                ProviderDetailsDialog {
                    provider: provider.clone(),
                    result: snapshot.results.get(&provider.id).cloned(),
                    history: snapshot.history.get(&provider.id).cloned().unwrap_or_default().into_iter().collect(),
                    rtt_stats: snapshot.rtt_stats(&provider.id),
                    window: settings.history_window,
                    privacy,
                    t,
                    on_close: move |_| selected_provider.set(None),
                }
            }
            if let Some(menu) = context_menu.read().clone() {
                div { class: "context-menu-shield", onclick: move |_| context_menu.set(None) }
                {match (menu.x, menu.y) {
                    (Some(x), Some(y)) => rsx! {
                        div { class: "context-menu", role: "menu", aria_label: "Target information", style: "left: min({x as f32 / ui_scale}px, calc(100vw - 330px)); top: min({y as f32 / ui_scale}px, calc(100vh - 190px));",
                            TargetMenuBody { provider: menu.provider.clone(), privacy, t, footer: true }
                        }
                    },
                    _ => rsx! {
                        div { class: "context-menu keyboard", role: "menu", aria_label: "Target information",
                            TargetMenuBody { provider: menu.provider.clone(), privacy, t, footer: true }
                        }
                    },
                }}
            }
        }
    }
}

/// One clickable pause/resume pill ("scanning" / "paused") in island and
/// section headings — one click pauses or resumes that scan group, the colour
/// (ok green / warn amber) carrying the state.
/// v0.9.31: `frozen` is the GLOBAL monitor pause (the dashboard pause button
/// / Ctrl+Space). A frozen monitor freezes every pill — the label reads
/// "paused" the moment the global pause lands, even if a scan is mid-flight.
/// v0.9.32→v0.9.45: clicking a frozen pill resumes ONLY that group — the
/// pill's `on_resume` turns the clicked group's own flag on and sets its
/// UNFREEZE slot in the shell's override signal while the global pause STAYS
/// (the other three islands stay frozen exactly as they look). The v0.9.32
/// design used to zero the other three groups' saved flags to fake the
/// look — stranding them "paused" for good after the next global cycle;
/// the saved flags are never touched any more. Resuming the whole monitor
/// stays on the dashboard's pause button / Ctrl+Space.
#[component]
fn ScanToggle(
    running: bool,
    frozen: bool,
    t: Texts,
    on_toggle: EventHandler<()>,
    on_resume: Option<EventHandler<()>>,
) -> Element {
    // v0.5.3: bare word, no parentheses — "scanning" / "paused".
    let effective_running = running && !frozen;
    let (state_label, state_css, action_label) = if effective_running {
        (t.value_running, "running", t.pause)
    } else {
        (t.value_paused, "paused", t.resume)
    };
    rsx! {
        button {
            class: "scan-toggle {state_css}",
            r#type: "button",
            role: "switch",
            aria_checked: if effective_running { "true" } else { "false" },
            aria_label: "{action_label}",
            title: "{action_label}",
            onclick: move |_| {
                if frozen {
                    if let Some(resume) = &on_resume {
                        resume.call(());
                        return;
                    }
                }
                on_toggle.call(());
            },
            "{state_label}"
        }
    }
}

/// v0.9.28: localised island title for one dashboard group.
fn group_title(group: TargetGroup, t: &Texts) -> &'static str {
    match group {
        TargetGroup::GlobalNetwork => t.international_network,
        TargetGroup::LocalNetwork => t.local_network,
        TargetGroup::GlobalSites => t.international_sites,
        TargetGroup::LocalSites => t.local_sites,
    }
}

/// v0.9.30: the Persian interface writes the shipped item NAMES in Persian
/// — "Rubika" shows as «روبیکا», the "Arch" mirror as «آرچ» — while hosts
/// and addresses stay exactly as stored: the address is what the probes
/// target and what the user edits. Custom, user-named items keep their
/// stored name in both languages (the map simply has no entry for them).
fn display_item_name<'a>(name: &'a str, t: &Texts) -> std::borrow::Cow<'a, str> {
    if t.lang == Language::Fa {
        if let Some(fa) = name_fa(name) {
            return std::borrow::Cow::Borrowed(fa);
        }
    }
    std::borrow::Cow::Borrowed(name)
}

/// A prefix's display name: country presets localise through their country
/// id; user prefixes (and renamed presets) show their stored name — in
/// Persian for the shipped ones ("International" → «بین‌المللی").
fn prefix_display_name(prefix: &TargetPrefix, t: &Texts) -> String {
    match prefix.country.as_deref().and_then(|country| t.country_name(country)) {
        Some(name) => name.to_string(),
        None => display_item_name(&prefix.name, t).into_owned(),
    }
}

/// v0.9.28: the prefix picker inside a dashboard island heading — a compact
/// SakuraSelect listing the group's prefixes. Picking one swaps the rows the
/// island shows (and what gets scanned); more than ~8 prefixes scroll inside
/// the dropdown instead of growing the dashboard.
#[component]
fn PrefixIslandSelect(
    group: TargetGroup,
    catalog: TargetCatalog,
    t: Texts,
    on_catalog: EventHandler<CatalogEvent>,
) -> Element {
    let options: Vec<(String, String)> = catalog
        .prefixes(group)
        .iter()
        .map(|prefix| (prefix.id.clone(), prefix_display_name(prefix, &t)))
        .collect();
    let selected = catalog.selected_id(group).unwrap_or_default();
    let has_options = !options.is_empty();
    rsx! {
        div { class: "prefix-select",
            SakuraSelect {
                aria_label: t.prefix_label.to_string(),
                value: selected,
                options,
                disabled: !has_options,
                onchange: move |prefix| on_catalog.call(CatalogEvent::SelectPrefix { group, prefix }),
            }
        }
    }
}

/// v0.9.32: the live scan metrics one catalog item is sorted by — a compact
/// per-target record distilled from the latest scan snapshot. `None` fields
/// mean "not measured (yet)" and such items always sink to the end of a
/// sorted list, whatever the direction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ManageItemMetrics {
    /// Mean of the rolling RTT samples (the "overall fastest" signal).
    pub mean_rtt_ms: Option<u64>,
    /// The latest probe's RTT (the "ping").
    pub latest_rtt_ms: Option<u64>,
    /// Responding ratio over the history window, 0.0..=1.0 (Up + Degraded
    /// count as responding, matching the details dialog's reachability row).
    pub reach_ratio: Option<f64>,
    /// The latest probe's fastest SUCCESSFUL check latency (the service
    /// "response" — HTTP/DNS where present, ICMP otherwise).
    pub response_ms: Option<u64>,
}

/// v0.9.32: one `ManageItemMetrics` per provider id, straight from the scan
/// snapshot. The manage islands key back into this map with the provider id
/// the catalog mints for an item (`{prefix id}-{item id}`).
pub fn manage_item_metrics(snapshot: &ScanSnapshot) -> HashMap<String, ManageItemMetrics> {
    let mut out = HashMap::with_capacity(snapshot.results.len());
    for (id, result) in &snapshot.results {
        let mean_rtt_ms = snapshot.rtt_stats(id).map(|(mean, _, _, _)| mean);
        let reach_ratio = snapshot.history.get(id).map(|samples| {
            if samples.is_empty() {
                return None;
            }
            let responding = samples
                .iter()
                .filter(|status| matches!(status, ProbeStatus::Up | ProbeStatus::Degraded))
                .count();
            Some(responding as f64 / samples.len() as f64)
        })
        .flatten();
        let response_ms = result
            .checks
            .iter()
            .filter(|check| check.success)
            .filter_map(|check| check.latency_ms)
            .min();
        out.insert(
            id.clone(),
            ManageItemMetrics {
                mean_rtt_ms,
                latest_rtt_ms: result.latency_ms,
                reach_ratio,
                response_ms,
            },
        );
    }
    out
}

/// v0.9.32: stable in-place sort of one prefix's items by the selected mode.
/// "default" (and any unknown id) keeps the catalog's manual order; the
/// comparator always sinks unmeasured items to the end so the live metrics
/// only ever reorder rows that actually have numbers.
fn sort_manage_items(
    items: &mut [TargetItem],
    sort: &str,
    metrics: &HashMap<String, ManageItemMetrics>,
    prefix_id: &str,
) {
    let metric_of = |item: &TargetItem| -> ManageItemMetrics {
        metrics
            .get(&format!("{prefix_id}-{}", item.id))
            .copied()
            .unwrap_or_default()
    };
    // `worst` flips the ordering of MEASURED items only; unmeasured rows
    // still sink to the end in both directions.
    let mut order_by = |extract: fn(ManageItemMetrics) -> Option<u64>, worst: bool| {
        items.sort_by(|a, b| {
            let (left, right) = (extract(metric_of(a)), extract(metric_of(b)));
            match (left, right) {
                (Some(x), Some(y)) => {
                    if worst {
                        y.cmp(&x)
                    } else {
                        x.cmp(&y)
                    }
                }
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            }
        });
    };
    // Reachability is a ratio; permille keeps the shared u64 comparator.
    let reach_permille = |m: ManageItemMetrics| m.reach_ratio.map(|ratio| (ratio * 1000.0) as u64);
    match sort {
        "fastest" => order_by(|m| m.mean_rtt_ms, false),
        "slowest" => order_by(|m| m.mean_rtt_ms, true),
        "best-ping" => order_by(|m| m.latest_rtt_ms, false),
        "worst-ping" => order_by(|m| m.latest_rtt_ms, true),
        // Best reachability = HIGHEST ratio first; worst = lowest first.
        "best-reachability" => order_by(reach_permille, true),
        "worst-reachability" => order_by(reach_permille, false),
        "best-response" => order_by(|m| m.response_ms, false),
        "worst-response" => order_by(|m| m.response_ms, true),
        _ => {}
    }
}

/// v0.9.28: one of the four "manage targets" islands — the Remote-Sources
/// style editor for a dashboard group: pick the prefix (the same selection
/// the island above shows), then add, edit and delete its items, and
/// create, rename or delete whole prefixes. Every mutation persists and
/// kicks a fresh scan through the app shell.
///
/// v0.9.32: the island closes with two bottom rows — the sort dropdown
/// ("دسته‌بندی بر اساس", between the item list and the add actions) and the
/// add-item/add-prefix buttons, so every list operation lives next to the
/// list. The sort orders the selected prefix's items by the LIVE scan
/// metrics (`metrics`, keyed by provider id) and holds its selection in the
/// app-shell `manage_sorts` map so it survives page switches.
#[component]
fn ManageTargetsIsland(
    group: TargetGroup,
    catalog: TargetCatalog,
    /// v0.9.32: live per-target metrics (provider id → record) feeding the
    /// sort dropdown.
    metrics: HashMap<String, ManageItemMetrics>,
    /// v0.9.32: per-group sort selections owned by the app shell.
    manage_sorts: Signal<HashMap<String, String>>,
    t: Texts,
    on_catalog: EventHandler<CatalogEvent>,
) -> Element {
    let prefixes = catalog.prefixes(group).to_vec();
    let selected_id = catalog.selected_id(group);
    let selected_prefix = catalog.selected_prefix(group).cloned();
    // v0.9.81: the island title carries the item count itself — the field
    // report retired the separate "N items" footnote line under the
    // toolbar («اون متن 19 items رو پاک کن به جاش عددی که میده رو کنار متن
    // manage items بزار اینطوری: local network · manage items ~ 19").
    // The count is the SELECTED prefix's own item count, and no prefix at
    // all means no suffix (nothing to count).
    let item_count = selected_prefix
        .as_ref()
        .map(|prefix| prefix.items.len())
        .unwrap_or(0);
    let title = match selected_prefix.is_some() {
        true => format!(
            "{} · {} ~ {}",
            group_title(group, &t),
            t.manage_items,
            t.digits(&item_count.to_string())
        ),
        false => format!("{} · {}", group_title(group, &t), t.manage_items),
    };
    // Item add/edit dialog state.
    let mut item_dialog_open = use_signal(|| false);
    let mut item_editing = use_signal(|| None::<TargetItem>);
    let mut item_name = use_signal(String::new);
    let mut item_host = use_signal(String::new);
    let mut item_error = use_signal(String::new);
    // Prefix add/rename dialog state (rename targets the selected prefix).
    let mut prefix_dialog_open = use_signal(|| false);
    let mut prefix_renaming = use_signal(|| false);
    let mut prefix_name = use_signal(String::new);
    let mut prefix_error = use_signal(String::new);

    let prefix_options: Vec<(String, String)> = prefixes
        .iter()
        .map(|prefix| (prefix.id.clone(), prefix_display_name(prefix, &t)))
        .collect();

    // v0.9.32: the sort dropdown's options — the manual default order plus
    // best/worst pairs for the four live metrics.
    let sort_options: Vec<(String, String)> = vec![
        ("default".to_string(), t.sort_default.to_string()),
        ("fastest".to_string(), t.sort_fastest.to_string()),
        ("slowest".to_string(), t.sort_slowest.to_string()),
        ("best-ping".to_string(), t.sort_best_ping.to_string()),
        ("worst-ping".to_string(), t.sort_worst_ping.to_string()),
        (
            "best-reachability".to_string(),
            t.sort_best_reachability.to_string(),
        ),
        (
            "worst-reachability".to_string(),
            t.sort_worst_reachability.to_string(),
        ),
        (
            "best-response".to_string(),
            t.sort_best_response.to_string(),
        ),
        (
            "worst-response".to_string(),
            t.sort_worst_response.to_string(),
        ),
    ];
    // v0.9.81: the SHIPPED default is "fastest" (the report: «چک کن ببین
    // دیفالتش چیه اگه دیفالتش اینه که بهترین هارو بیاره بالا نشون بده
    // عالیه» — best-first it is): the dropdown SHOWS the live selection,
    // so a fresh island opens on "Fastest" and the rows answer the live
    // scan metrics at once. Picking "default" (manual order) is stored
    // EXPLICITLY — a missing key is the fastest default now, so the old
    // remove-the-key trick would misread a manual pick.
    let sort_now = manage_sorts
        .read()
        .get(group.key())
        .cloned()
        .unwrap_or_else(|| "fastest".to_string());
    let sort_for_island = sort_now.clone();
    let mut manage_sorts_for_pick = manage_sorts;
    let on_sort_pick = move |sort: String| {
        manage_sorts_for_pick.with_mut(|map| {
            map.insert(group.key().to_string(), sort);
        });
    };

    // The selected prefix id, cloned for the many small closures below —
    // one dedicated clone per closure, because a `move` closure owns what
    // it captures and the row loop mints one clone per row.
    let rename_target = selected_id.clone();
    let delete_target = selected_id.clone();
    let add_item_check = selected_id.clone();
    let dialog_save_prefix = selected_id.clone();
    let rename_seeds_name = selected_prefix.clone();
    let catalog_for_save_item = catalog.clone();
    let catalog_for_save_prefix = catalog.clone();

    rsx! {
        Island { title,
            div { class: "setting-field",
                // v0.9.81: the ONE-LINE prefix toolbar — select + rename +
                // delete share a single no-wrap row (the report: «بیا اون
                // دکمه های rename delete prefix رو با دراپ دون توی یه خط
                // بزار که توی هر حالتی کنار هم باشن»), so the trio stays
                // side by side at EVERY width. The delete button dims while
                // the dropdown holds a single prefix — the one living
                // prefix cannot be deleted out from under the island
                // («وقتی کلا یدونه ایتم هست توی دراپ دون … نباید بشه
                // حذفش کرد»).
                div { class: "vpn-toolbar manage-toolbar",
                    div { class: "manage-prefix-controls",
                        div { class: "prefix-select grow",
                            SakuraSelect {
                                aria_label: t.prefix_label.to_string(),
                                value: selected_id.clone().unwrap_or_default(),
                                options: prefix_options,
                                disabled: prefixes.is_empty(),
                                onchange: move |prefix| on_catalog.call(CatalogEvent::SelectPrefix { group, prefix }),
                            }
                        }
                        if rename_target.is_some() {
                            button {
                                class: "vpn-action",
                                r#type: "button",
                                onclick: move |_| {
                                    prefix_error.set(String::new());
                                    prefix_name.set(rename_seeds_name.as_ref().map(|p| p.name.clone()).unwrap_or_default());
                                    prefix_renaming.set(true);
                                    prefix_dialog_open.set(true);
                                },
                                "{t.rename_label}"
                            }
                            button {
                                class: "vpn-action danger",
                                r#type: "button",
                                disabled: prefixes.len() <= 1,
                                title: if prefixes.len() <= 1 { t.delete_prefix_last_hint } else { "" },
                                onclick: move |_| {
                                    if let Some(prefix) = delete_target.clone() {
                                        on_catalog.call(CatalogEvent::RemovePrefix { group, prefix });
                                    }
                                },
                                "{t.delete_prefix}"
                            }
                        }
                    }
                }
                // v0.9.81: the ADD row moved UP to the old footnote's seat —
                // the retired "N items" line under the toolbar (the count
                // rides the island title now) — so the empty breath became
                // the two actions the report wanted at hand («بیارشون جایی
                // که قبلا متن number items بود … اینطور از فضای خالی استفاده
                // کردی»), and the list's bottom row belongs to the sort row
                // alone.
                div { class: "manage-add-row",
                    ActionButton {
                        label: t.add_item.to_string(),
                        onclick: move |_| {
                            if add_item_check.is_none() {
                                // No prefix to edit yet — open the prefix
                                // dialog instead of silently doing nothing.
                                prefix_error.set(String::new());
                                prefix_name.set(String::new());
                                prefix_renaming.set(false);
                                prefix_dialog_open.set(true);
                                return;
                            }
                            item_error.set(String::new());
                            item_name.set(String::new());
                            item_host.set(String::new());
                            item_editing.set(None);
                            item_dialog_open.set(true);
                        },
                        disabled: false,
                        primary: true
                    }
                    ActionButton {
                        label: t.add_prefix.to_string(),
                        onclick: move |_| {
                            prefix_error.set(String::new());
                            prefix_name.set(String::new());
                            prefix_renaming.set(false);
                            prefix_dialog_open.set(true);
                        },
                        disabled: false,
                        primary: false
                    }
                }
                if prefixes.is_empty() {
                    p { class: "panel-footnote", "{t.no_prefixes}" }
                } else if let Some(prefix) = selected_prefix {
                    if prefix.items.is_empty() {
                        p { class: "panel-footnote", "{t.no_items}" }
                    } else {
                        // v0.9.32: the rows render in the selected sort order
                        // (a stable in-place sort keeps the manual order for
                        // unmeasured items and for "default"). The sort runs
                        // in a plain Rust block that hands the re-ordered
                        // rows to a nested rsx! — rsx! branches are
                        // expressions, so statements need their own block.
                        {
                            let mut sorted_items = prefix.items.clone();
                            sort_manage_items(&mut sorted_items, &sort_for_island, &metrics, &prefix.id);
                            rsx! {
                                div { class: "manage-item-list",
                                    for item in sorted_items {
                                        {
                                            let item_for_edit = item.clone();
                                            let item_for_remove = item.clone();
                                            let row_remove_prefix = selected_id.clone();
                                            let item_name_shown = display_item_name(&item.name, &t);
                                            rsx! {
                                                div { class: "manage-item-row", "data-setting-id": "manage-item",
                                                    div { class: "manage-item-main",
                                                        span { class: "manage-item-name", title: "{item.note}", "{item_name_shown}" }
                                                        span { class: "manage-item-host", dir: "ltr", title: "{item.host}", "{item.host}" }
                                                    }
                                                    div { class: "manage-item-actions",
                                                        button {
                                                            class: "vpn-action",
                                                            r#type: "button",
                                                            onclick: move |_| {
                                                                item_error.set(String::new());
                                                                item_name.set(item_for_edit.name.clone());
                                                                item_host.set(item_for_edit.host.clone());
                                                                item_editing.set(Some(item_for_edit.clone()));
                                                                item_dialog_open.set(true);
                                                            },
                                                            "{t.edit_item}"
                                                        }
                                                        button {
                                                            class: "vpn-action danger",
                                                            r#type: "button",
                                                            onclick: move |_| {
                                                                if let Some(prefix) = row_remove_prefix.clone() {
                                                                    on_catalog.call(CatalogEvent::RemoveItem { group, prefix, item: item_for_remove.id.clone() });
                                                                }
                                                            },
                                                            "{t.vpn_delete}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                // v0.9.32→v0.9.81: the sort row closes the island's body —
                // the report kept its seat («جاش خوبه») while the add
                // actions moved up to the toolbar's side. The dropdown
                // opens upward over the list it re-orders.
                div { class: "manage-sort-row",
                    label { "{t.sort_label}" }
                    div { class: "manage-sort-select",
                        SakuraSelect {
                            aria_label: t.sort_label.to_string(),
                            value: sort_now,
                            options: sort_options,
                            disabled: false,
                            upward: true,
                            onchange: on_sort_pick,
                        }
                    }
                }
            }
        }
        if *item_dialog_open.read() {
            Dialog {
                title: if item_editing.read().is_some() { t.edit_item.to_string() } else { t.add_item.to_string() },
                on_close: move |_| item_dialog_open.set(false),
                div { class: "vpn-dialog",
                    label { "{t.item_name_label}" }
                    input { class: "vpn-input", value: "{item_name}", oninput: move |event| item_name.set(event.value()) }
                    label { "{t.item_host_label}" }
                    input { class: "vpn-input", dir: "ltr", value: "{item_host}", oninput: move |event| item_host.set(event.value()) }
                    if !item_error.read().is_empty() {
                        div { class: "inline-warning", "{item_error}" }
                    }
                    div { class: "vpn-dialog-actions",
                        ActionButton { label: t.cancel.to_string(), onclick: move |_| item_dialog_open.set(false), disabled: false, primary: false }
                        ActionButton {
                            label: t.save.to_string(),
                            onclick: move |_| {
                                let name = item_name.read().trim().to_string();
                                let host = item_host.read().trim().to_string();
                                if name.is_empty() {
                                    item_error.set(t.name_required.to_string());
                                    return;
                                }
                                if !valid_host(&host) {
                                    item_error.set(t.invalid_host.to_string());
                                    return;
                                }
                                if let Some(prefix) = dialog_save_prefix.clone() {
                                    // Duplicate address guard (an edit keeps
                                    // its own row out of the comparison).
                                    let editing_id = item_editing.read().as_ref().map(|item| item.id.clone());
                                    let duplicate = catalog_for_save_item
                                        .prefixes(group)
                                        .iter()
                                        .find(|candidate| candidate.id == prefix)
                                        .map(|candidate| {
                                            candidate.items.iter().any(|item| {
                                                Some(&item.id) != editing_id.as_ref()
                                                    && item.host.eq_ignore_ascii_case(&host)
                                            })
                                        })
                                        .unwrap_or(false);
                                    if duplicate {
                                        item_error.set(t.duplicate_item.to_string());
                                        return;
                                    }
                                    match editing_id {
                                        Some(item) => on_catalog.call(CatalogEvent::UpdateItem { group, prefix, item, name, host }),
                                        None => on_catalog.call(CatalogEvent::AddItem { group, prefix, name, host }),
                                    }
                                    item_dialog_open.set(false);
                                }
                            },
                            disabled: false,
                            primary: true
                        }
                    }
                }
            }
        }
        if *prefix_dialog_open.read() {
            Dialog {
                title: if *prefix_renaming.read() { t.rename_label.to_string() } else { t.add_prefix.to_string() },
                on_close: move |_| prefix_dialog_open.set(false),
                div { class: "vpn-dialog",
                    label { "{t.item_name_label}" }
                    input { class: "vpn-input", value: "{prefix_name}", oninput: move |event| prefix_name.set(event.value()) }
                    if !prefix_error.read().is_empty() {
                        div { class: "inline-warning", "{prefix_error}" }
                    }
                    div { class: "vpn-dialog-actions",
                        ActionButton { label: t.cancel.to_string(), onclick: move |_| prefix_dialog_open.set(false), disabled: false, primary: false }
                        ActionButton {
                            label: t.save.to_string(),
                            onclick: move |_| {
                                let name = prefix_name.read().trim().to_string();
                                if name.is_empty() {
                                    prefix_error.set(t.name_required.to_string());
                                    return;
                                }
                                let taken = catalog_for_save_prefix
                                    .prefixes(group)
                                    .iter()
                                    .any(|candidate| candidate.name.eq_ignore_ascii_case(&name));
                                if taken {
                                    prefix_error.set(t.prefix_exists.to_string());
                                    return;
                                }
                                if *prefix_renaming.read() {
                                    if let Some(prefix) = rename_target.clone() {
                                        on_catalog.call(CatalogEvent::RenamePrefix { group, prefix, name });
                                    }
                                } else {
                                    on_catalog.call(CatalogEvent::AddPrefix { group, name });
                                }
                                prefix_dialog_open.set(false);
                            },
                            disabled: false,
                            primary: true
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ProviderSection(
    providers: Vec<Provider>,
    results: HashMap<String, ProbeResult>,
    history: HashMap<String, std::collections::VecDeque<ProbeStatus>>,
    rtt_history: HashMap<String, std::collections::VecDeque<u64>>,
    region: Region,
    group: ProviderGroup,
    privacy: bool,
    enabled: bool,
    degraded_threshold: u64,
    selected_row: Option<String>,
    t: Texts,
    on_select: EventHandler<Provider>,
    on_context_menu: EventHandler<(Provider, i32, i32)>,
    /// v0.5.2→v0.5.3: pauses/resumes this scan group. The island-heading
    /// pill owns the visible toggle now; the handler stays for callers that
    /// still toggle programmatically.
    on_toggle_scan: EventHandler<()>,
) -> Element {
    let _ = &on_toggle_scan;
    let items: Vec<Provider> = providers
        .into_iter()
        .filter(|p| p.region == region && p.group == group)
        .collect();
    rsx! {
        // v0.9.29: a paused group renders its rows FROZEN (last values,
        // dimmed, click-muted) — not the old "scanning disabled" empty
        // state. Pausing is reversible: the pill flips back and the next
        // scan tick refreshes the rows in place.
        div { class: if enabled { "provider-section" } else { "provider-section paused" },
            // v0.5.3: no inner section-label row — the island heading names
            // the group and carries the pause pill.
            if items.is_empty() {
                EmptyState { title: t.no_targets.to_string(), detail: t.no_targets_detail.to_string() }
            }
            else {
                div { class: "provider-grid-list",
                    for provider in items {
                        ProviderRow {
                            provider: provider.clone(),
                            result: results.get(&provider.id).cloned(),
                            history: history.get(&provider.id).cloned().unwrap_or_default().into_iter().collect(),
                            rtt_history: rtt_history.get(&provider.id).cloned().unwrap_or_default().into_iter().collect(),
                            privacy,
                            degraded_threshold,
                            selected: selected_row.as_deref() == Some(provider.id.as_str()),
                            t,
                            on_select: move |provider: Provider| on_select.call(provider),
                            on_context_menu: move |payload: (Provider, i32, i32)| on_context_menu.call(payload),
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ProviderRow(
    provider: Provider,
    result: Option<ProbeResult>,
    history: Vec<ProbeStatus>,
    rtt_history: Vec<u64>,
    privacy: bool,
    degraded_threshold: u64,
    selected: Option<bool>,
    t: Texts,
    on_select: EventHandler<Provider>,
    on_context_menu: EventHandler<(Provider, i32, i32)>,
) -> Element {
    // History feeds the details dialog, not this compact row layout.
    let _ = (&history, &rtt_history, privacy);
    // v0.9.30: shipped names render in Persian under the Persian interface
    // (dashboard islands AND the Linux-mirrors rows) — hosts stay Latin.
    let display_name = display_item_name(&provider.name, &t);
    let selected = selected.unwrap_or(false);
    let (status, latency_text, latency_ms) = match result {
        Some(r) => (
            r.status,
            r.latency_ms
                .map(|v| t.ms(v))
                .unwrap_or_else(|| "—".to_string()),
            r.latency_ms,
        ),
        None => (ProbeStatus::Unknown, "—".to_string(), None),
    };
    let select_provider = provider.clone();
    let menu_provider = provider.clone();
    rsx! {
        div {
            class: if selected { "provider-row clickable keyboard-selected" } else { "provider-row clickable" },
            "data-selected-row": selected.then_some("true"),
            role: "button",
            tabindex: "0",
            aria_label: "Details for {display_name}",
            onclick: move |_| on_select.call(select_provider.clone()),
            oncontextmenu: move |event: MouseEvent| {
                event.prevent_default();
                let point = event.client_coordinates();
                on_context_menu.call((menu_provider.clone(), point.x as i32, point.y as i32));
            },
            div { class: "provider-line",
                strong { class: "provider-name", "{display_name}" }
                span { class: "provider-latency", "{latency_text}" }
            }
            div { class: "provider-quality",
                QualityBar { status, latency_ms, degraded_threshold, mean_rtt: None }
                StatusBadge { status, t }
            }
        }
    }
}

/// Provider details dialog: state, reachability, RTT statistics and per-check
/// outcomes for one monitored target (the reference “details screen”).
#[component]
fn ProviderDetailsDialog(
    provider: Provider,
    result: Option<ProbeResult>,
    history: Vec<ProbeStatus>,
    rtt_stats: Option<(u64, u64, u64, usize)>,
    window: usize,
    privacy: bool,
    t: Texts,
    on_close: EventHandler<()>,
) -> Element {
    let group_label = if provider.group == ProviderGroup::Sites {
        t.d_group_site
    } else {
        t.d_group_provider
    };
    let checks_label = provider
        .checks
        .iter()
        .map(|check| check.label())
        .collect::<Vec<_>>()
        .join(", ");
    let sampled = history.len();
    let responding = history
        .iter()
        .filter(|status| matches!(status, ProbeStatus::Up | ProbeStatus::Degraded))
        .count();
    let loss = if sampled > 0 {
        t.percent((sampled - responding) as f64 * 100.0 / sampled as f64)
    } else {
        t.value_na.to_string()
    };
    let _ = &t;
    let (state, latest_rtt) = match &result {
        Some(r) => (r.status, r.latency_ms),
        None => (ProbeStatus::Unknown, None),
    };
    let (mean, min, max) = match rtt_stats {
        Some((mean, min, max, _)) => (t.ms(mean), t.ms(min), t.ms(max)),
        None => (
            t.value_na.to_string(),
            t.value_na.to_string(),
            t.value_na.to_string(),
        ),
    };
    let host = if privacy {
        "••••••••"
    } else {
        provider.host.as_str()
    };
    let history_note = t.history_note(&mean, &loss, sampled);
    // v0.9.30: the dialog title carries the localized name too.
    let display_name = display_item_name(&provider.name, &t);
    rsx! {
        Dialog { title: format!("{} — {} {}", display_name, provider.region.localized(&t), group_label), on_close,
            div { class: "detail-stack",
                KeyValueRow { label: t.d_host.to_string(), value: host.to_string() }
                KeyValueRow { label: t.d_checks.to_string(), value: checks_label }
                if !provider.note.is_empty() { KeyValueRow { label: t.d_note.to_string(), value: provider.note.clone() } }
                div { class: "detail-state-row", strong { "{t.d_state}" } StatusBadge { status: state, t } }
                KeyValueRow { label: t.d_reachability.to_string(), value: t.cycles(responding, sampled, window) }
                KeyValueRow { label: t.d_latest_rtt.to_string(), value: latest_rtt.map(|v| t.ms(v)).unwrap_or_else(|| t.value_na.to_string()) }
                KeyValueRow { label: t.d_rtt_stats.to_string(), value: format!("{mean} / {min} / {max}") }
                KeyValueRow { label: t.d_loss.to_string(), value: loss.clone() }
                SectionLabel { title: t.d_check_outcomes.to_string(), status: None }
                if let Some(result) = &result {
                    div { class: "check-list",
                        for check in &result.checks {
                            div { class: "check-row",
                                span { class: if check.success { "check-state ok" } else { "check-state warn" }, if check.success { "✓" } else { "×" } }
                                strong { "{check.kind}" }
                                if let Some(code) = check.http_status { span { class: "check-meta", "HTTP {code}" } }
                                if let Some(ms) = check.latency_ms { span { class: "check-meta", "{t.ms(ms)}" } }
                                if let Some(error) = &check.error { span { class: "check-meta error", "{error}" } }
                            }
                        }
                    }
                } else {
                    EmptyState { title: t.d_no_samples.trim_end_matches('.').to_string(), detail: t.d_no_samples.to_string() }
                }
                SectionLabel { title: t.d_history.to_string(), status: Some(t.samples(sampled)) }
                if history.is_empty() {
                    p { class: "muted-copy", "{t.d_no_samples}" }
                } else {
                    QualityBar { status: state, latency_ms: latest_rtt, degraded_threshold: 250, mean_rtt: rtt_stats.map(|(mean, _, _, _)| mean) }
                    p { class: "muted-copy", "{history_note}" }
                }
            }
        }
    }
}

fn format_rate(t: &Texts, value: Option<f64>) -> String {
    value
        .map(|mbps| t.mbps(mbps))
        .unwrap_or_else(|| t.value_not_sampled.to_string())
}

/// v0.3.6: one label → value row inside the four Network-environment
/// columns. Known service values are localised through map_value; privacy
/// mode hides the value while keeping the label visible.
#[component]
fn EnvValueRow(label: &'static str, value: String, privacy: bool, t: Texts) -> Element {
    let display = if privacy && !value.is_empty() {
        t.value_hidden_privacy.to_string()
    } else if value.is_empty() {
        t.value_not_detected.to_string()
    } else {
        t.map_value(&value).to_string()
    };
    rsx! { div { class: "env-pair", span { class: "env-pair-label", "{label}" } strong { class: "env-pair-value", "{display}" } } }
}

/// v0.9.88: the egress rows show ONLY the city the address sits in —
/// «فقط بیا اون بخش tehran iran یا شهری که هست رو نشون بده» — a long
/// IPv6 made the row unreadably long. The address stays the FALLBACK
/// while the location lookup knows nothing, so the row never goes blank
/// (empty falls back to EnvValueRow's own "not detected").
fn location_or_ip(ip: &str, location: &str) -> String {
    let location_known = !location.is_empty()
        && location != "-"
        && !location.eq_ignore_ascii_case("unknown location");
    if location_known {
        location.to_string()
    } else if !ip.is_empty() && ip != "-" && ip != "--" {
        ip.to_string()
    } else {
        String::new()
    }
}

/// Body shared by the right-click and keyboard-opened target context menus.
#[component]
fn TargetMenuBody(provider: Provider, privacy: bool, t: Texts, footer: Option<bool>) -> Element {
    let footer = footer.unwrap_or(false);
    // v0.9.30: localized item name (the host line below stays as stored).
    let display_name = display_item_name(&provider.name, &t);
    rsx! {
        strong { class: "context-menu-title", "{display_name}" }
        if privacy {
            span { class: "context-menu-line", "{t.host_hidden_privacy}" }
        } else {
            span { class: "context-menu-line host", "{provider.host}" }
            if !provider.note.is_empty() { span { class: "context-menu-line", "{provider.note}" } }
        }
        if footer {
            span { class: "context-menu-line", "{t.right_click_hint}" }
        }
    }
}

#[component]
fn EnvRow(label: &'static str, value: String, privacy: bool, t: Texts) -> Element {
    let display = if privacy && !value.is_empty() {
        t.value_hidden_privacy.to_string()
    } else if value.is_empty() {
        t.value_not_detected.to_string()
    } else {
        t.map_value(&value)
    };
    rsx! { div { class: "env-row", span { "{label}" } strong { "{display}" } } }
}

/// Shared keyboard-row handling for the Dashboard and Mirrors pages: arrow
/// navigation, Enter details, Ctrl+C copy, the keyboard context menu and the
/// Search overlay's SelectRow (select + scroll). Escape is page-specific and
/// stays in the caller.
fn handle_provider_keyboard_requests(
    request: ShortcutRequest,
    rows: &[Provider],
    mut keyboard_row: Signal<Option<String>>,
    mut selected_provider: Signal<Option<Provider>>,
    mut context_menu: Signal<Option<RowMenu>>,
) {
    match request {
        ShortcutRequest::SelectRow(id) => {
            if rows.iter().any(|provider| provider.id == id) {
                keyboard_row.set(Some(id));
                crate::ui::search::scroll_page_row_into_view();
            }
        }
        ShortcutRequest::ListUp | ShortcutRequest::ListDown => {
            if rows.is_empty() {
                return;
            }
            let current = keyboard_row.read().clone();
            let position = current
                .as_deref()
                .and_then(|id| rows.iter().position(|p| p.id == id));
            let next = match (position, request) {
                (Some(index), ShortcutRequest::ListUp) => index.saturating_sub(1),
                (Some(index), ShortcutRequest::ListDown) => (index + 1).min(rows.len() - 1),
                _ => 0,
            };
            keyboard_row.set(Some(rows[next].id.clone()));
        }
        ShortcutRequest::OpenSelected => {
            let current = keyboard_row.read().clone();
            if let Some(provider) = current
                .as_deref()
                .and_then(|id| rows.iter().find(|p| p.id == id))
            {
                selected_provider.set(Some(provider.clone()));
            }
        }
        ShortcutRequest::CopyRowAddress => {
            let current = keyboard_row.read().clone();
            if let Some(provider) = current
                .as_deref()
                .and_then(|id| rows.iter().find(|p| p.id == id))
            {
                let host = provider.host.clone();
                spawn(async move {
                    let _ = crate::services::ssh::copy_text_to_clipboard(&host).await;
                });
            }
        }
        ShortcutRequest::OpenRowMenu => {
            let current = keyboard_row.read().clone();
            if let Some(provider) = current
                .as_deref()
                .and_then(|id| rows.iter().find(|p| p.id == id))
            {
                context_menu.set(Some(RowMenu {
                    provider: provider.clone(),
                    x: None,
                    y: None,
                }));
            }
        }
        ShortcutRequest::Escape => {}
    }
}

#[component]
pub fn MirrorsPage(
    providers: Vec<Provider>,
    snapshot: ScanSnapshot,
    settings: Settings,
    system_scan: SystemMirrorScan,
    system_busy: bool,
    t: Texts,
    on_test_system: EventHandler<()>,
    /// v0.5.2: the scan-group pause pills in the island headings save the
    /// toggled flag straight back through the app's settings pipeline.
    on_save: EventHandler<Settings>,
) -> Element {
    let privacy = settings.privacy_mode;
    let degraded_threshold = settings.degraded_rtt_ms;
    // Mirror entries shown by the two islands and walked by the keyboard;
    // text filtering moved to the global Search overlay (Ctrl+F).
    let visible_mirrors: Vec<Provider> = providers
        .iter()
        .filter(|p| p.group == ProviderGroup::Mirrors && p.enabled(&settings))
        .cloned()
        .collect();
    // Rows keep a stable discovery order while a test is running; the ranked
    // view (reachable first, fastest first) is only applied to finished scans
    // so the list never jumps around under the streaming updates.
    let rankable = !system_busy && system_scan.scanned_at.is_some();
    let mut reachable: Vec<&crate::services::system_mirrors::SystemMirrorEntry> = system_scan
        .entries
        .iter()
        .filter(|entry| entry.state == "UP")
        .collect();
    reachable.sort_by_key(|entry| entry.ms.parse::<u64>().unwrap_or(u64::MAX));
    let others: Vec<&crate::services::system_mirrors::SystemMirrorEntry> = system_scan
        .entries
        .iter()
        .filter(|entry| entry.state != "UP")
        .collect();
    let mut rank = 0usize;
    // v0.5.2: the FASTEST marker is retired — the rank chip and the quality
    // bar's colour system already carry the story.
    let ranked_rows: Vec<(
        Option<usize>,
        &crate::services::system_mirrors::SystemMirrorEntry,
    )> = if rankable {
        reachable
            .iter()
            .map(|entry| {
                rank += 1;
                (Some(rank), *entry)
            })
            .chain(others.into_iter().map(|entry| (None, entry)))
            .collect()
    } else {
        system_scan
            .entries
            .iter()
            .map(|entry| (None, entry))
            .collect()
    };
    let scanned = system_scan
        .scanned_at
        .map(|at| at.format("%H:%M:%S").to_string());
    let mut selected_provider = use_signal(|| None::<Provider>);
    let mut context_menu = use_signal(|| None::<RowMenu>);
    let mut keyboard_row = use_signal(|| None::<String>);
    // Right-click menu for one Current-mirror card (full URL, no cursor needed
    // for the keyboard-opened variant).
    let mut system_url_menu = use_signal(|| None::<(String, Option<i32>, Option<i32>)>);
    let open_system_menu = move |payload: (String, i32, i32)| {
        system_url_menu.set(Some((payload.0, Some(payload.1), Some(payload.2))));
    };
    // Keyboard rows follow the island render order: Global mirrors, then Local.
    let keyboard_rows: Vec<Provider> = [Region::Global, Region::Inside]
        .into_iter()
        .flat_map(|region| {
            visible_mirrors
                .iter()
                .filter(|p| p.region == region)
                .cloned()
                .collect::<Vec<_>>()
        })
        .collect();
    let keyboard_selected = keyboard_row.read().clone();
    let select_provider = move |provider: Provider| {
        keyboard_row.set(Some(provider.id.clone()));
        selected_provider.set(Some(provider));
    };
    let open_context_menu = move |payload: (Provider, i32, i32)| {
        context_menu.set(Some(RowMenu {
            provider: payload.0,
            x: Some(payload.1),
            y: Some(payload.2),
        }));
    };
    // Compensate the shell zoom so the fixed-position menu lands on the cursor.
    let ui_scale = settings.ui_scale.max(0.01);
    // v0.5.2: per-island scan pause pills — same flags the Scanning settings
    // page owns, toggled straight from the mirror islands.
    let global_mirror_settings = settings.clone();
    let on_toggle_global_mirrors: EventHandler<()> = Callback::new(move |_| {
        let mut next = global_mirror_settings.clone();
        next.scan_global_mirrors = !next.scan_global_mirrors;
        on_save.call(next);
    });
    let inside_mirror_settings = settings.clone();
    let on_toggle_inside_mirrors: EventHandler<()> = Callback::new(move |_| {
        let mut next = inside_mirror_settings.clone();
        next.scan_inside_mirrors = !next.scan_inside_mirrors;
        on_save.call(next);
    });
    // Drain page-scoped keyboard requests (arrows, Enter, Ctrl+C, menu, Esc).
    let mut shortcut_bus = use_context::<Signal<Vec<ShortcutRequest>>>();
    use_effect(move || {
        let requests = shortcut_bus.read().clone();
        if requests.is_empty() {
            return;
        }
        shortcut_bus.write().clear();
        for request in requests {
            if request == ShortcutRequest::Escape {
                if context_menu.read().is_some() {
                    context_menu.set(None);
                } else if system_url_menu.read().is_some() {
                    system_url_menu.set(None);
                } else if selected_provider.read().is_some() {
                    selected_provider.set(None);
                }
                continue;
            }
            handle_provider_keyboard_requests(
                request,
                &keyboard_rows,
                keyboard_row,
                selected_provider,
                context_menu,
            );
        }
    });
    rsx! {
        div { class: "page-stack",
            div { class: "mirrors-duo",
                Island { title: t.global_mirrors.to_string(),
                    heading_extra: rsx! {
                        div { class: "island-heading-actions",
                            ScanToggle { running: settings.scan_global_mirrors, frozen: false, t, on_toggle: on_toggle_global_mirrors, on_resume: None }
                        }
                    },
                    if settings.scan_global_mirrors { MirrorList { providers: visible_mirrors.clone(), snapshot: snapshot.clone(), region: Region::Global, privacy, degraded_threshold, selected_row: keyboard_selected.clone(), t, on_select: select_provider, on_context_menu: open_context_menu } }
                    else { EmptyState { title: t.scanning_disabled.to_string(), detail: t.enable_global_mirrors.to_string() } }
                }
                Island { title: t.local_mirrors.to_string(),
                    heading_extra: rsx! {
                        div { class: "island-heading-actions",
                            ScanToggle { running: settings.scan_inside_mirrors, frozen: false, t, on_toggle: on_toggle_inside_mirrors, on_resume: None }
                        }
                    },
                    if settings.scan_inside_mirrors { MirrorList { providers: visible_mirrors.clone(), snapshot: snapshot.clone(), region: Region::Inside, privacy, degraded_threshold, selected_row: keyboard_selected.clone(), t, on_select: select_provider, on_context_menu: open_context_menu } }
                    else { EmptyState { title: t.scanning_disabled.to_string(), detail: t.enable_local_mirrors.to_string() } }
                }
            }
            // Current mirrors: same two-row card system as the dashboard; the
            // distro identity sits beside the island title instead of a header
            // block, and each card's URL is a right-click away.
            // v0.5.2: the Test button lives in the island heading, right in
            // front of the Current-mirrors title, instead of a toolbar above
            // the list; the FASTEST chip is gone — rank number plus the
            // quality-bar colours already tell the story.
            Island { title: t.current_mirrors.to_string(), class: Some("system-sources-island".to_string()),
                heading_extra: rsx! {
                    ActionButton { label: if system_busy { "…".to_string() } else { t.test.to_string() }, onclick: move |_| on_test_system.call(()), disabled: system_busy, primary: true }
                    span { class: "region-count", "{system_scan.identity.name} ~ {system_scan.identity.arch}" }
                },
                if system_scan.entries.is_empty() {
                    if system_scan.scanned_at.is_some() {
                        EmptyState { title: t.mirrors_none_found.to_string(), detail: t.map_mirror_note(&system_scan.note) }
                    } else {
                        EmptyState { title: t.not_scanned.to_string(), detail: t.not_scanned_detail.to_string() }
                    }
                } else {
                    // v0.9.74: the list joins the dashboard's uniform scroll
                    // boxes — five rows visible, the rest scrolls inside
                    // (the field report: "اسکرول نداره و همچیو با هم
                    // نشون میده"). Same geometry and the same reserved
                    // scrollbar strip as the internal-network islands.
                    div { class: "current-mirrors-scroll",
                        div { class: "provider-grid-list",
                            for (rank, entry) in ranked_rows {
                                CurrentMirrorCard { entry: entry.clone(), rank, degraded_threshold, t, on_context_menu: open_system_menu }
                            }
                        }
                    }
                    if !system_scan.note.is_empty() { div { class: "panel-footnote", "{t.map_mirror_note(&system_scan.note)}" } }
                    if let Some(scanned) = scanned { div { class: "panel-footnote", "{t.last_tested_note(&scanned)}" } } }
            }
            if let Some(provider) = selected_provider.read().clone() {
                ProviderDetailsDialog {
                    provider: provider.clone(),
                    result: snapshot.results.get(&provider.id).cloned(),
                    history: snapshot.history.get(&provider.id).cloned().unwrap_or_default().into_iter().collect(),
                    rtt_stats: snapshot.rtt_stats(&provider.id),
                    window: settings.history_window,
                    privacy: settings.privacy_mode,
                    t,
                    on_close: move |_| selected_provider.set(None),
                }
            }
            if let Some(menu) = context_menu.read().clone() {
                div { class: "context-menu-shield", onclick: move |_| context_menu.set(None) }
                {match (menu.x, menu.y) {
                    (Some(x), Some(y)) => rsx! {
                        div { class: "context-menu", role: "menu", aria_label: "Mirror information", style: "left: min({x as f32 / ui_scale}px, calc(100vw - 330px)); top: min({y as f32 / ui_scale}px, calc(100vh - 190px));",
                            TargetMenuBody { provider: menu.provider.clone(), privacy: settings.privacy_mode, t, footer: false }
                        }
                    },
                    _ => rsx! {
                        div { class: "context-menu keyboard", role: "menu", aria_label: "Mirror information",
                            TargetMenuBody { provider: menu.provider.clone(), privacy: settings.privacy_mode, t, footer: false }
                        }
                    },
                }}
            }
            if let Some((url, x, y)) = system_url_menu.read().clone() {
                div { class: "context-menu-shield", onclick: move |_| system_url_menu.set(None) }
                {match (x, y) {
                    (Some(x), Some(y)) => rsx! {
                        div { class: "context-menu", role: "menu", aria_label: "Mirror URL", style: "left: min({x as f32 / ui_scale}px, calc(100vw - 330px)); top: min({y as f32 / ui_scale}px, calc(100vh - 190px));",
                            UrlMenuBody { url, t }
                        }
                    },
                    _ => rsx! {
                        div { class: "context-menu keyboard", role: "menu", aria_label: "Mirror URL",
                            UrlMenuBody { url, t }
                        }
                    },
                }}
            }
        }
    }
}

// v0.3.5: retired along with the old current-mirror table rows.
#[allow(dead_code)]
fn state_class(state: &str) -> &'static str {
    if state == "UP" {
        "ok"
    } else if state == "TESTING" || state == "WAIT" {
        "warn"
    } else if state == "DOWN" {
        "error"
    } else {
        "muted"
    }
}

/// Map a Current-mirror probe state onto the dashboard card status system.
fn mirror_status(state: &str) -> ProbeStatus {
    if state == "UP" {
        ProbeStatus::Up
    } else if state == "DOWN" {
        ProbeStatus::Down
    } else if state.starts_with("HTTP") {
        ProbeStatus::Degraded
    } else {
        ProbeStatus::Unknown
    }
}

/// Hostname of a repository URL, shown as the card name.
fn url_host(url: &str) -> String {
    url::Url::parse(url)
        .ok()
        .and_then(|parsed| {
            parsed
                .host_str()
                .map(|host| host.trim_start_matches("www.").to_string())
        })
        .unwrap_or_else(|| url.to_string())
}

/// One Current-mirror entry rendered with the exact dashboard card system:
/// name + ping on the first row, full-width quality bar with the status badge
/// on the second. The full URL lives behind a right-click.
/// v0.5.2: no FASTEST chip — the rank number plus the quality-bar colours
/// carry the story.
#[component]
fn CurrentMirrorCard(
    entry: crate::services::system_mirrors::SystemMirrorEntry,
    rank: Option<usize>,
    degraded_threshold: u64,
    t: Texts,
    on_context_menu: EventHandler<(String, i32, i32)>,
) -> Element {
    let status = mirror_status(&entry.state);
    let latency_ms = entry.ms.parse::<u64>().ok();
    let latency_text = if entry.ms == "--" {
        "—".to_string()
    } else {
        t.digits(format!("{} {}", entry.ms, t.unit_ms))
    };
    let rank_label = rank.map(|rank| format!("#{}", t.num(rank)));
    let name = url_host(&entry.url);
    let menu_url = entry.url.clone();
    // v0.9.91: the source FAMILY (pacman / APT / flatpak / repo / nix) rides
    // the card as its own chip beside the host, and the full repository URL
    // is VISIBLE on the card (it used to hide behind the right-click menu —
    // the report: the flatpak links must be readable in the GUI too).
    let family = entry
        .source
        .split(':')
        .next()
        .unwrap_or(entry.source.as_str())
        .to_string();
    let visible_url = crate::services::system_mirrors::display_url(&entry.url);
    rsx! {
        div {
            class: "provider-row clickable",
            role: "button",
            tabindex: "0",
            aria_label: "Mirror {name}",
            oncontextmenu: move |event: MouseEvent| {
                event.prevent_default();
                let point = event.client_coordinates();
                on_context_menu.call((menu_url.clone(), point.x as i32, point.y as i32));
            },
            div { class: "provider-line",
                if let Some(rank_label) = &rank_label { span { class: "mirror-rank", "{rank_label}" } }
                span { class: "provider-family", "{family}" }
                strong { class: "provider-name", "{name}" }
                span { class: "provider-latency", "{latency_text}" }
            }
            div { class: "provider-url", "{visible_url}" }
            div { class: "provider-quality",
                QualityBar { status, latency_ms, degraded_threshold, mean_rtt: None }
                StatusBadge { status, t }
            }
        }
    }
}

/// Context-menu body for a Current-mirror card: the full repository URL.
#[component]
fn UrlMenuBody(url: String, t: Texts) -> Element {
    rsx! {
        span { class: "context-menu-line host", "{url}" }
        span { class: "context-menu-line", "{t.right_click_hint}" }
    }
}

/// Global/Local mirror entries share the exact two-row card layout used by
/// the dashboard (name + ping, then full-width quality bar with status).
#[component]
fn MirrorList(
    providers: Vec<Provider>,
    snapshot: ScanSnapshot,
    region: Region,
    privacy: bool,
    degraded_threshold: u64,
    selected_row: Option<String>,
    t: Texts,
    on_select: EventHandler<Provider>,
    on_context_menu: EventHandler<(Provider, i32, i32)>,
) -> Element {
    let _ = (privacy, t);
    let items = providers
        .into_iter()
        .filter(|p| p.group == ProviderGroup::Mirrors && p.region == region)
        .collect::<Vec<_>>();
    rsx! { div { class: "provider-grid-list",
        for provider in items {
            ProviderRow {
                provider: provider.clone(),
                result: snapshot.results.get(&provider.id).cloned(),
                history: snapshot.history.get(&provider.id).cloned().unwrap_or_default().into_iter().collect(),
                rtt_history: snapshot.rtt_history.get(&provider.id).cloned().unwrap_or_default().into_iter().collect(),
                privacy,
                degraded_threshold,
                selected: selected_row.as_deref() == Some(provider.id.as_str()),
                t,
                on_select: move |provider: Provider| on_select.call(provider),
                on_context_menu: move |payload: (Provider, i32, i32)| on_context_menu.call(payload),
            }
        }
    } }
}

#[component]
pub fn SpeedTestPage(
    result: Option<SpeedTestResult>,
    busy: bool,
    privacy: bool,
    error: String,
    progress: SpeedProgress,
    endpoint_mode: String,
    endpoints: Vec<EndpointHealthRow>,
    t: Texts,
    on_run: EventHandler<String>,
    on_cancel: EventHandler<()>,
    on_mode_change: EventHandler<String>,
    on_refresh_endpoints: EventHandler<()>,
) -> Element {
    let completed_at = result
        .as_ref()
        .map(|value| value.completed_at.format("%H:%M:%S").to_string());
    let mut endpoint_menu = use_signal(|| None::<(String, i32, i32)>);
    let open_endpoint_menu = move |payload: (String, i32, i32)| endpoint_menu.set(Some(payload));
    rsx! {
        div { class: "page-stack",
            if !error.is_empty() { div { class: "inline-warning", "{error}" } }
            Island { title: t.choose_region.to_string(),
                div { class: "speedtest-actions",
                    button { class: "speed-scope global", disabled: busy, onclick: move |_| on_run.call("global".to_string()), span { "◎" } strong { "{t.scope_global}" } small { "{t.global_endpoints}" } }
                    button { class: "speed-scope inside", disabled: busy, onclick: move |_| on_run.call("inside".to_string()), span { "◈" } strong { "{t.scope_local}" } small { "{t.local_endpoints}" } }
                }
                if busy {
                    div { class: "speedtest-actions running",
                        span { class: "live-indicator active", span { class: "live-dot" } if progress.live_mbps > 0.0 { "{t.test_running} · {t.mbps_live(progress.live_mbps)}" } else { "{t.test_running}" } }
                        ActionButton { label: t.stop.to_string(), onclick: move |_| on_cancel.call(()), disabled: false, primary: false }
                    }
                }
                // The result lives inside the region island instead of four
                // separate metric cards + a report island.
                if let Some(result) = result {
                    div { class: "speed-result-block",
                        SectionLabel { title: t.result.to_string(), status: Some(if result.scope == "global" { t.scope_global.to_string() } else { t.scope_local.to_string() }) }
                        div { class: "environment-list",
                            EnvRow { label: t.download, value: result.download_mbps.map(|v| t.mbps(v)).unwrap_or_else(|| t.failed.to_string()), privacy: false, t }
                            EnvRow { label: t.upload, value: result.upload_mbps.map(|v| t.mbps(v)).unwrap_or_else(|| t.failed.to_string()), privacy: false, t }
                            EnvRow { label: t.latency, value: result.latency_ms.map(|v| t.ms(v)).unwrap_or_else(|| "—".to_string()), privacy: false, t }
                            EnvRow { label: t.jitter, value: result.jitter_ms.map(|j| t.ms(j)).unwrap_or_else(|| "—".to_string()), privacy: false, t }
                            EnvRow { label: t.data_used, value: format!("{} · {} / {}", t.mb(result.bytes_used as f64 / 1_000_000.0), t.num(result.ok_endpoints), t.num(result.tested_endpoints)), privacy: false, t }
                        }
                        if let Some(completed_at) = completed_at { div { class: "panel-footnote", "{t.completed_at(&completed_at)}" } }
                    }
                }
            }
            Island { title: t.endpoint_health.to_string(), class: Some("endpoint-health-island".to_string()),
                // v0.9.61: the Refresh-health button and the WORKING / ALL
                // chips ride the island HEADING, opposite the "Endpoint
                // health" title (a field report: "put the refresh-health
                // button beside the endpoint-health text, and the two
                // working/all buttons on top too") — the old in-content
                // toolbar row is retired, matching every other island's
                // heading pattern.
                heading_extra: rsx! {
                    div { class: "island-heading-actions endpoint-health-actions",
                        FilterChips {
                            aria_label: "Endpoint list mode".to_string(),
                            options: vec![
                                (t.mode_working.to_string(), "WORKING".to_string()),
                                (t.mode_all.to_string(), "ALL".to_string()),
                            ],
                            active: endpoint_mode.clone(),
                            on_select: move |value: String| on_mode_change.call(value),
                        }
                        ActionButton { label: t.refresh_health.to_string(), onclick: move |_| on_refresh_endpoints.call(()), disabled: false, primary: false }
                    }
                },
                if endpoints.is_empty() {
                    EmptyState { title: t.no_health.to_string(), detail: t.no_health_detail.to_string() }
                } else {
                    // Same two-row card system as the dashboard: scope + HTTP on
                    // the first row, quality bar + status on the second; the host
                    // is a right-click away.
                    div { class: "provider-grid-list",
                        for endpoint in &endpoints {
                            EndpointCard { endpoint: endpoint.clone(), privacy, t, on_context_menu: open_endpoint_menu }
                        }
                    }
                }
            }
            if let Some((host, menu_x, menu_y)) = endpoint_menu.read().clone() {
                div { class: "context-menu-shield", onclick: move |_| endpoint_menu.set(None) }
                div { class: "context-menu", role: "menu", aria_label: "Endpoint information", style: "left: min({menu_x}px, calc(100vw - 330px)); top: min({menu_y}px, calc(100vh - 190px));",
                    span { class: "context-menu-line host", "{host}" }
                    span { class: "context-menu-line", "{t.right_click_hint}" }
                }
            }
        }
    }
}

/// One endpoint-health row on the dashboard card system (name + HTTP on the
/// first row, quality bar + status badge on the second, host behind a
/// right-click).
#[component]
fn EndpointCard(
    endpoint: EndpointHealthRow,
    privacy: bool,
    t: Texts,
    on_context_menu: EventHandler<(String, i32, i32)>,
) -> Element {
    let status = match endpoint.status {
        "OK" => ProbeStatus::Up,
        "RETRY" | "COOLING DOWN" => ProbeStatus::Degraded,
        _ => ProbeStatus::Unknown,
    };
    let direction = if endpoint.direction == "DOWNLOAD" {
        t.download
    } else {
        t.upload
    };
    let scope = if endpoint.scope == "GLOBAL" {
        t.scope_global
    } else {
        t.scope_local
    };
    let name = format!("{scope} · {direction}");
    let http_text = if endpoint.http == "000" {
        "—".to_string()
    } else {
        format!("HTTP {}", endpoint.http)
    };
    let menu_host = if privacy {
        t.endpoint_hidden.to_string()
    } else {
        endpoint.host.clone()
    };
    rsx! {
        div {
            class: "provider-row clickable",
            role: "button",
            tabindex: "0",
            aria_label: "Endpoint {name}",
            oncontextmenu: move |event: MouseEvent| {
                event.prevent_default();
                let point = event.client_coordinates();
                on_context_menu.call((menu_host.clone(), point.x as i32, point.y as i32));
            },
            div { class: "provider-line",
                strong { class: "provider-name", "{name}" }
                span { class: "provider-latency", "{http_text}" }
            }
            div { class: "provider-quality",
                QualityBar { status, latency_ms: None, degraded_threshold: 250, mean_rtt: None }
                StatusBadge { status, t }
            }
        }
    }
}

// Retained for compatibility; endpoint cards use the ProbeStatus system now.
#[allow(dead_code)]
fn endpoint_status_class(status: &str) -> &'static str {
    match status {
        "OK" => "ok",
        "UNSUPPORTED" => "muted",
        "COOLING DOWN" => "warn",
        "RETRY" => "secondary",
        _ => "muted",
    }
}

/// v0.9.27: the arrow-target icon shared by the Traffic Watch rows, their
/// sub-rows and the prefix results menu. A LOCAL target always shows the
/// target app's own icon; a REMOTE target shows the FIRST RIDER app's
/// icon when the socket carries one (the connection under an engine's
/// dropdown that rides brave's traffic shows brave's icon — the field
/// report's ask) and only falls back to the wireframe globe when nothing
/// about the far end is attributable to an app.
/// v0.9.29: the host part of a socket address — "142.250.180.14:443"
/// becomes "142.250.180.14", so saving an IP from the details dialog
/// matches EVERY port of that host (the prefix search is a starts_with
/// match). Bracketed IPv6 ("[::1]:443" → "::1") and bare IPv6 pass
/// through unchanged.
fn host_of_address(address: &str) -> &str {
    let trimmed = address.trim();
    if let Some(rest) = trimmed.strip_prefix('[') {
        if let Some(end) = rest.find(']') {
            return &rest[..end];
        }
    }
    if trimmed.matches(':').count() > 1 {
        // bare IPv6 (more than one colon) carries no port suffix
        return trimmed;
    }
    match trimmed.rsplit_once(':') {
        Some((host, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => {
            host
        }
        _ => trimmed,
    }
}

#[component]
fn TargetAppIcon(
    peer: Option<String>,
    riders: Vec<String>,
    identities: HashMap<String, ProcessIdentity>,
    fallback_icon: String,
    globe_icon: String,
) -> Element {
    let title = if riders.is_empty() {
        peer.clone().unwrap_or_default()
    } else {
        riders.join(", ")
    };
    let named = peer.clone().or_else(|| riders.first().cloned());
    rsx! {
        if let Some(name) = named {
            if let Some(icon) = identities.get(&name).and_then(|identity| identity.icon.clone()) {
                img { class: "process-icon peer-icon", src: "{icon}", alt: "{name}", title: "{title}" }
            } else if !fallback_icon.is_empty() {
                img { class: "process-icon peer-icon", src: "{fallback_icon}", alt: "{name}", title: "{title}" }
            } else {
                span { class: "peer-glyph", title: "{title}", "◉" }
            }
        } else {
            img { class: "process-icon peer-icon", src: "{globe_icon}", alt: "" }
        }
    }
}

#[component]
pub fn TrafficWatchPage(
    snapshot: TrafficSnapshot,
    privacy: bool,
    busy: bool,
    paused: bool,
    /// v0.9.17: a usage measurement session is running — the table gains
    /// the live usage column and sorts by it (most first).
    measuring: bool,
    /// Live per-process session usage in bytes (since the session started).
    usage_session: HashMap<String, u64>,
    /// The last completed measurement session, per process (bytes).
    usage_last: HashMap<String, u64>,
    /// Lifetime per-process totals across every completed session (bytes).
    usage_lifetime: HashMap<String, u64>,
    /// Per-process identity (category + icon data URI), resolved by the
    /// app shell after every traffic collection.
    identities: HashMap<String, ProcessIdentity>,
    t: Texts,
    on_refresh: EventHandler<()>,
    on_toggle_pause: EventHandler<()>,
    on_toggle_usage: EventHandler<()>,
) -> Element {
    let mut filter = use_signal(|| "ALL".to_string());
    let mut selected = use_signal(|| 0usize);
    // v0.9.17: the bare search bar between the route chips and the table.
    let mut query = use_signal(String::new);
    // v0.9.4: clicking a row opens the full connection record in a dialog —
    // the "Selected connection" island under the table is gone.
    let mut detail = use_signal(|| None::<usize>);
    // v0.9.25: the process groups whose connections are expanded in the
    // table (the dropdown next to a process name with several
    // connections).
    let mut expanded = use_signal(|| std::collections::HashSet::<String>::new());
    // v0.9.26: the group dropdown opened BY ITSELF on load and refused to
    // close — the auto-reveal rule ("a group holding the keyboard
    // selection shows its rows") fired for the DEFAULT row-0 selection,
    // and once a group held the selection no chevron click could beat
    // that clause. The reveal now follows the selection ONLY after an
    // explicit keyboard move or a search jump; any click (chevron, row)
    // or filter/search change drops the follow, so the toggle is always
    // the last word.
    let mut follow_selection = use_signal(|| false);
    // v0.9.27: the prefix fast search — saved address / process prefixes
    // (persisted beside the settings) plus the results menu one of them
    // opens. The disk is the source of truth: the list loads on mount and
    // every add/remove writes through immediately.
    let mut prefixes = use_signal(|| {
        AppPaths::discover()
            .load_traffic_prefixes()
            .unwrap_or_default()
    });
    // v0.9.56: the RESULTS menu holds the whole structured prefix (the
    // pressed chip's record) so the matcher runs its fields — kind gate,
    // address, port — instead of one flat string.
    let mut prefix_results = use_signal(|| None::<crate::model::TrafficPrefix>);
    // v0.9.56: the Make/Edit-prefix editor dialog (a field report:
    // "instead of one box you type an IP into, a full section that asks
    // for the pieces"). One per-field signal set keeps the dialog a
    // controlled form; `prefix_editor_index` says WHICH saved prefix an
    // open editor edits (None = creating a brand-new one).
    let mut prefix_editor_open = use_signal(|| false);
    let mut prefix_editor_index = use_signal(|| None::<usize>);
    let mut prefix_editor_name = use_signal(String::new);
    let mut prefix_editor_address = use_signal(String::new);
    let mut prefix_editor_port = use_signal(String::new);
    let mut prefix_editor_kind = use_signal(|| "all".to_string());
    let mut prefix_editor_icon = use_signal(|| crate::model::PREFIX_ICONS[0].to_string());
    let sampled_at = snapshot
        .sampled_at
        .as_ref()
        .map(|sampled| sampled.format("%H:%M:%S").to_string());
    // Persian digits for the heading stamp; the raw string stays ASCII-safe
    // for any other consumer.
    let sampled_at_display = sampled_at.as_deref().map(|value| t.digits(value));
    let active_filter = filter.read().clone();
    let counts = snapshot.counts;
    // The visible rows follow the route chips and the search bar; selection
    // indexes this view. The search matches the process name, the
    // destination address or the route text, case-insensitively.
    let needle = query.read().to_lowercase();
    let mut visible: Vec<usize> = snapshot
        .connections
        .iter()
        .enumerate()
        .filter(|(_, connection)| {
            matches!(
                (active_filter.as_str(), connection.route_class),
                ("ALL", _)
                    | ("PROXY", crate::model::RouteClass::Proxy)
                    | ("PROXY", crate::model::RouteClass::ProxyUpstream)
                    | ("TUN", crate::model::RouteClass::Tun)
                    | ("BYPASS", crate::model::RouteClass::Bypass)
                    | ("DIRECT", crate::model::RouteClass::Direct)
            )
        })
        .filter(|(_, connection)| {
            needle.is_empty()
                || connection.process.to_lowercase().contains(&needle)
                || connection.remote.to_lowercase().contains(&needle)
                || connection.route.to_lowercase().contains(&needle)
                // v0.9.23: a proxy client's name also finds the engine's
                // upstream rows that carry its traffic.
                || connection
                    .proxy_clients
                    .iter()
                    .any(|client| client.to_lowercase().contains(&needle))
                // v0.9.24: the onward path also matches — searching a
                // relay, engine or exit name finds the rows riding it.
                || connection
                    .via_hops
                    .iter()
                    .any(|hop| hop.to_lowercase().contains(&needle))
                // v0.9.26: the local target app also matches — searching
                // the provider's name finds its consumers.
                || connection
                    .peer_app
                    .as_ref()
                    .is_some_and(|peer| peer.process.to_lowercase().contains(&needle))
        })
        .map(|(index, _)| index)
        .collect();
    // v0.9.29: alphabetical, ALWAYS — the table used to follow the socket
    // discovery order, which reshuffles on every auto-refresh, so the
    // processes jumped up and down randomly between samples. Groups
    // (process names) sort A→Z; each group's sub-rows sort by destination,
    // then local address, so the whole table is stable sample to sample.
    // A running usage measurement no longer re-sorts — its chips ride
    // beside the names either way.
    visible.sort_by(|&a, &b| {
        let (left, right) = (&snapshot.connections[a], &snapshot.connections[b]);
        left.process
            .to_lowercase()
            .cmp(&right.process.to_lowercase())
            .then_with(|| left.remote.to_lowercase().cmp(&right.remote.to_lowercase()))
            .then_with(|| left.local.to_lowercase().cmp(&right.local.to_lowercase()))
    });
    // Clamp without writing during render; filter changes reset selection to 0.
    let selected_row = (*selected.read()).min(visible.len().saturating_sub(1));
    let selected_index = visible.get(selected_row).copied();
    // v0.9.25: ONE row per process — the connections of the same app are
    // grouped under a single header (icon + name + "{n} connections" +
    // the dominant route chip + a dropdown chevron), so a busy engine
    // with six sockets no longer floods the table with six identical
    // rows. A single-connection group shows its status and its proxy /
    // destination address as a subline instead. Groups follow the
    // alphabetically sorted visible list; a group shows its
    // sub-rows while expanded OR while it holds the keyboard selection,
    // so arrow navigation always reveals the selected connection.
    //
    // The header action is precomputed (toggle vs. open-details) because
    // dioxus event handlers must be 'static — the loop below moves an
    // OWNED group into each iteration, and the onclick closure captures
    // only the action (an owned enum) and Copy signals.
    enum HeaderAction {
        Toggle { process: String },
        Open { flat_row: usize, connection: usize },
    }
    struct GroupRowView {
        connection_index: usize,
        flat_row: usize,
        dest: String,
        /// v0.9.29: the row OWNER's icon (this connection's own process,
        /// or the bundled default) — every row INSIDE a dropdown used to
        /// show only the arrow and the target icon, so the field report
        /// read it as "dropdown items have no icon". The owner icon
        /// leads the row now, exactly like the header above it.
        owner_icon: String,
        /// v0.9.26: the LOCAL app this connection goes to (the provider on
        /// a proxied row, the service on a plain local row) — the icon
        /// after the arrow. `None` = a remote endpoint (the globe glyph).
        peer_process: Option<String>,
        /// v0.9.27: the apps whose traffic this socket CARRIES (an
        /// engine's upstream leg lists its riders) — the row leads with
        /// the first rider's icon instead of the generic globe, so the
        /// connection under ThroneCore's dropdown that rides brave's
        /// traffic shows brave's icon.
        riders: Vec<String>,
        /// v0.9.27: the connection's three-colour health (green = up,
        /// yellow = weak or unknown, red = cut) — the route label paints
        /// itself with it; the state WORD is gone from the rows.
        health: StateHealth,
        /// v0.9.27: the route column says just the class word —
        /// "direct", not "direct (wlan0)". Which network the connection
        /// actually rides lives in the click-to-open details menu
        /// (Interface row) as before.
        route_text: String,
        is_selected: bool,
    }
    struct GroupView {
        process: String,
        count: usize,
        show_rows: bool,
        chip_text: String,
        /// v0.9.27: the group chip's colour is its WORST socket's
        /// health — one dead socket paints the whole group red.
        chip_health: &'static str,
        subline: String,
        /// v0.9.26: the arrow target on a single-connection group (the
        /// header itself draws `consumer icon → target icon`).
        peer_process: Option<String>,
        /// v0.9.27: the riders on a single-connection group — the
        /// header's post-arrow icon prefers the first rider over the
        /// globe too.
        riders: Vec<String>,
        action: HeaderAction,
        rows: Vec<GroupRowView>,
    }
    let expanded_now = expanded.read().clone();
    let follow_now = *follow_selection.read();
    // v0.9.19: the bundled fallback icon, hoisted out of the loop — one
    // lookup, used by every row without a desktop icon of its own.
    // v0.9.29: hoisted ABOVE the group builder too — the sub-rows carry
    // their owner's icon now and need it while the views are built.
    let default_process_icon = crate::gui_assets::default_process_icon_data_uri();
    // v0.9.26: the wireframe globe for REMOTE arrow targets (local
    // targets show the target app's own icon).
    let network_icon = crate::gui_assets::network_target_icon_data_uri();
    let mut group_views: Vec<GroupView> = Vec::new();
    for (flat_row, &connection_index) in visible.iter().enumerate() {
        let connection = &snapshot.connections[connection_index];
        let is_selected = Some(connection_index) == selected_index;
        let group = match group_views
            .iter_mut()
            .find(|group| group.process == connection.process)
        {
            Some(group) => group,
            None => {
                group_views.push(GroupView {
                    process: connection.process.clone(),
                    count: 0,
                    show_rows: false,
                    chip_text: String::new(),
                    chip_health: StateHealth::Connected.css(),
                    subline: String::new(),
                    peer_process: None,
                    riders: Vec::new(),
                    action: HeaderAction::Open {
                        flat_row,
                        connection: connection_index,
                    },
                    rows: Vec::new(),
                });
                group_views.last_mut().expect("group just pushed")
            }
        };
        group.count += 1;
        group.rows.push(GroupRowView {
            connection_index,
            flat_row,
            dest: if privacy {
                "•••".to_string()
            } else {
                connection.remote.clone()
            },
            // v0.9.29: the owner's icon — the app THIS connection belongs
            // to (the group's own app), falling back to the bundled
            // default so every dropdown row leads with a real icon.
            owner_icon: identities
                .get(&connection.process)
                .and_then(|identity| identity.icon.clone())
                .unwrap_or_else(|| default_process_icon.to_string()),
            peer_process: if privacy {
                None
            } else {
                connection
                    .peer_app
                    .as_ref()
                    .map(|peer| peer.process.clone())
            },
            riders: if privacy {
                Vec::new()
            } else {
                connection.proxy_clients.clone()
            },
            health: state_health(&connection.state),
            route_text: if privacy {
                "•••".to_string()
            } else {
                t.route_label(connection.route_class.label()).to_string()
            },
            is_selected,
        });
    }
    for group in &mut group_views {
        // The dominant route class wears the header chip (v0.9.27: as the
        // BARE class word — the interface detail lives in the details
        // menu), and the chip's COLOUR is the group's worst-socket
        // health: green = everything up, yellow = weak or unknown,
        // red = anything cut.
        let mut class_counts: Vec<(&'static str, usize, usize)> = Vec::new();
        for (index, row) in group.rows.iter().enumerate() {
            match class_counts.iter_mut().find(|(css, _, _)| {
                *css == snapshot.connections[row.connection_index].route_class.css()
            }) {
                Some(entry) => entry.1 += 1,
                None => class_counts.push((
                    snapshot.connections[row.connection_index].route_class.css(),
                    1,
                    index,
                )),
            }
        }
        class_counts.sort_by(|a, b| b.1.cmp(&a.1));
        if let Some((_, _, index)) = class_counts.first() {
            group.chip_text = group.rows[*index].route_text.clone();
        }
        group.chip_health = StateHealth::worst_of(group.rows.iter().map(|row| row.health)).css();
        // The subline: a single connection shows its proxy (PROXY rows)
        // or destination address — NO state word any more (the state
        // colour lives on the route label); a group shows its connection
        // count. The header action: a group toggles its connection list,
        // a single connection opens its details.
        if group.rows.len() == 1 {
            let row = &group.rows[0];
            let connection = &snapshot.connections[row.connection_index];
            group.peer_process = row.peer_process.clone();
            group.riders = row.riders.clone();
            group.subline = if connection.route_class == crate::model::RouteClass::Proxy {
                format!("{}: {}", t.route_proxy, row.dest)
            } else {
                row.dest.clone()
            };
        } else {
            group.subline = format!("{} {}", t.num(group.rows.len()), t.connections);
            group.action = HeaderAction::Toggle {
                process: group.process.clone(),
            };
        }
        let holds_selected = group.rows.iter().any(|row| row.is_selected);
        group.show_rows = group.rows.len() > 1
            && (expanded_now.contains(&group.process) || (follow_now && holds_selected));
    }
    // v0.9.29: ONE write-through path for the saved prefix list — the
    // quick-search bar, the chip × buttons AND the details dialog's
    // save-IP / save-app buttons all land here. The signal updates
    // first, then the disk write is VERIFIED by reading the file back
    // (one retry on a transient failure); if the list still won't stick,
    // the island raises the persistence note instead of failing silently
    // — the v0.9.28 `let _ =` write could lose prefixes with no visible
    // sign, which the field report read as "prefixes don't save".
    let mut prefix_persist_error = use_signal(String::new);
    let mut commit_prefixes = move |next: Vec<crate::model::TrafficPrefix>| {
        prefix_persist_error.set(String::new());
        let paths = AppPaths::discover();
        let mut persisted = false;
        for _ in 0..2 {
            if paths.save_traffic_prefixes(&next).is_ok()
                && paths
                    .load_traffic_prefixes()
                    .is_ok_and(|read_back| read_back == next)
            {
                persisted = true;
                break;
            }
        }
        if !persisted {
            prefix_persist_error.set(t.prefix_persist_error.to_string());
        }
        prefixes.set(next);
    };
    // v0.9.56: the editor's Save — the per-field signals become one
    // normalised record, then either REPLACE the prefix being edited or
    // append a fresh one (an identical duplicate is not re-added), and
    // the results menu opens for the saved prefix right away — the
    // legacy "type it once, press it any time" behaviour, kept.
    let mut save_prefix_editor = move || {
        let mut record = crate::model::TrafficPrefix {
            name: prefix_editor_name.read().clone(),
            address: prefix_editor_address.read().clone(),
            port: prefix_editor_port.read().clone(),
            kind: prefix_editor_kind.read().clone(),
            icon: prefix_editor_icon.read().clone(),
        };
        record.normalise();
        let mut next = prefixes.read().clone();
        match prefix_editor_index.read().as_ref().copied().filter(|index| *index < next.len()) {
            Some(index) => next[index] = record.clone(),
            None => {
                if !next.contains(&record) {
                    next.push(record.clone());
                }
            }
        }
        commit_prefixes(next);
        prefix_editor_open.set(false);
        prefix_editor_index.set(None);
        prefix_results.set(Some(record));
    };
    // v0.9.56: the editor's Delete (edit mode only) — the report: "the
    // delete button for that prefix lives in this new dialog". Removes
    // the edited prefix, closes the editor, and closes the results menu
    // if it happened to show this very prefix.
    let mut delete_prefix_at = move |index: usize| {
        let removed = prefixes.read().get(index).cloned();
        let mut next = prefixes.read().clone();
        if index < next.len() {
            next.remove(index);
        }
        commit_prefixes(next);
        prefix_editor_open.set(false);
        prefix_editor_index.set(None);
        let showing_removed = prefix_results.read().clone() == removed;
        if showing_removed {
            prefix_results.set(None);
        }
    };
    // v0.9.29: save a value straight from the connection details dialog —
    // the pressed row's IP (host part) or app name. The value becomes a
    // structured prefix through the same LEGACY migration the v0.9.27
    // plain-string list takes (a `host:port` splits, a bare name keeps
    // its address/process-name match), so both buttons behave exactly
    // as before. Feeds the same verified write-through and shows the
    // "saved" note inside the dialog.
    let mut prefix_saved_note = use_signal(|| None::<String>);
    let mut save_prefix_value = move |value: String| {
        let value = value.trim().to_string();
        if value.is_empty() {
            return;
        }
        let record = crate::model::TrafficPrefix::from_legacy(&value);
        let mut next = prefixes.read().clone();
        if !next.contains(&record) {
            next.push(record);
            commit_prefixes(next);
        }
        prefix_saved_note.set(Some(value));
    };
    // v0.9.27→v0.9.56: the pressed prefix's matches, grouped per process
    // — the results menu body. A row matches when the STRUCTURED prefix
    // matches it (see TrafficPrefix::matches_connection): the kind gates
    // the proxy family (`all` searches every process), the address
    // matches the destination OR local endpoint, any onward hop or the
    // process name, and the port equals either side's port —
    // `127.0.0.1:20` finds every socket into the 2080/2081 proxy ports,
    // `br` finds brave, port-only `3090` finds both the consumers into
    // it AND the listening engine.
    struct PrefixRowView {
        dest: String,
        health_css: &'static str,
        route_text: String,
        peer_process: Option<String>,
        riders: Vec<String>,
    }
    struct PrefixGroupView {
        process: String,
        count_note: String,
        rows: Vec<PrefixRowView>,
    }
    let active_prefix = prefix_results.read().clone();
    let mut prefix_groups: Vec<PrefixGroupView> = Vec::new();
    if let Some(prefix) = &active_prefix {
        for connection in &snapshot.connections {
            if !prefix.matches_connection(connection) {
                continue;
            }
            let row = PrefixRowView {
                dest: if privacy {
                    "•••".to_string()
                } else {
                    connection.remote.clone()
                },
                health_css: state_health(&connection.state).css(),
                route_text: if privacy {
                    "•••".to_string()
                } else {
                    t.route_label(connection.route_class.label()).to_string()
                },
                peer_process: if privacy {
                    None
                } else {
                    connection
                        .peer_app
                        .as_ref()
                        .map(|peer| peer.process.clone())
                },
                riders: if privacy {
                    Vec::new()
                } else {
                    connection.proxy_clients.clone()
                },
            };
            match prefix_groups
                .iter_mut()
                .find(|group| group.process == connection.process)
            {
                Some(group) => group.rows.push(row),
                None => prefix_groups.push(PrefixGroupView {
                    process: connection.process.clone(),
                    count_note: String::new(),
                    rows: vec![row],
                }),
            }
        }
        for group in &mut prefix_groups {
            group.count_note = format!("{} {}", t.num(group.rows.len()), t.connections);
        }
    }
    let prefix_match_count: usize = prefix_groups.iter().map(|group| group.rows.len()).sum();
    let prefix_count_note = format!("{} {}", t.num(prefix_match_count), t.prefix_matching);
    let prefix_results_word = t.prefix_results_title;
    // v0.9.56: the chips carry the structured records — the display
    // (icon + name + record for the search handler) plus the record's
    // INDEX for the edit handler (String and TrafficPrefix are not
    // Copy, and two event closures may not capture the same value).
    let prefix_chips: Vec<(usize, crate::model::TrafficPrefix, usize)> = prefixes
        .read()
        .iter()
        .enumerate()
        .map(|(index, prefix)| (index, prefix.clone(), index))
        .collect();
    // v0.9.56: the editor dialog's derived render values — rsx! element
    // children take expressions, not statements, so every per-render
    // value the dialog paints is computed here (each signal change
    // re-renders the component, so the dialog always shows the live
    // field values).
    let prefix_editor_open_now = *prefix_editor_open.read();
    let prefix_editor_index_now = *prefix_editor_index.read();
    let prefix_editor_is_editing = prefix_editor_index_now.is_some();
    let prefix_editor_title = if prefix_editor_is_editing {
        t.edit_prefix
    } else {
        t.make_prefix
    };
    let prefix_kind_options = vec![
        ("all".to_string(), t.prefix_kind_all.to_string()),
        ("socks".to_string(), t.prefix_kind_socks.to_string()),
        ("http".to_string(), t.prefix_kind_http.to_string()),
        ("https".to_string(), t.prefix_kind_https.to_string()),
    ];
    let prefix_icon_row: Vec<(String, bool)> = crate::model::PREFIX_ICONS
        .iter()
        .map(|glyph| {
            let picked = prefix_editor_icon.read().eq(glyph);
            (glyph.to_string(), picked)
        })
        .collect();
    let prefix_editor_kind_now = prefix_editor_kind.read().clone();

    // v0.9.29: owned copies of the OPEN details row's app name and IP host
    // — the dialog's save-to-prefix buttons capture them into their
    // handlers (a borrow of `connection` would not outlive the render).
    let detail_context = (*detail.read())
        .and_then(|index| snapshot.connections.get(index))
        .map(|connection| {
            (
                connection.process.clone(),
                host_of_address(&connection.remote).to_string(),
            )
        });
    // Handler-owned copies (a closure may not borrow what a later line of
    // the dialog still reads — the note comparison below).
    let detail_save_host = detail_context
        .as_ref()
        .map(|(_, host)| host.clone())
        .unwrap_or_default();
    let detail_save_app = detail_context
        .as_ref()
        .map(|(app, _)| app.clone())
        .unwrap_or_default();
    // Keyboard requests: arrows move the selection, Ctrl+C copies the
    // destination address of the selected row, SelectRow (from the Search
    // overlay) jumps to the first row of a process. Clones feed the effect so
    // the render keeps its own copies.
    let keyboard_visible = visible.clone();
    let keyboard_snapshot = snapshot.clone();
    let mut shortcut_bus = use_context::<Signal<Vec<ShortcutRequest>>>();
    use_effect(move || {
        let requests = shortcut_bus.read().clone();
        if requests.is_empty() {
            return;
        }
        shortcut_bus.write().clear();
        for request in requests {
            match request {
                ShortcutRequest::ListUp | ShortcutRequest::ListDown => {
                    if keyboard_visible.is_empty() {
                        continue;
                    }
                    let current = (*selected.read()).min(keyboard_visible.len() - 1);
                    let next = match request {
                        ShortcutRequest::ListUp => current.saturating_sub(1),
                        _ => (current + 1).min(keyboard_visible.len() - 1),
                    };
                    selected.set(next);
                    // v0.9.26: only an explicit keyboard move makes the
                    // selection reveal its group — never the default
                    // row-0 selection on load.
                    follow_selection.set(true);
                }
                ShortcutRequest::CopyRowAddress => {
                    if let Some(&index) = keyboard_visible.get(*selected.read()) {
                        let address = keyboard_snapshot.connections[index].remote.clone();
                        spawn(async move {
                            let _ = crate::services::ssh::copy_text_to_clipboard(&address).await;
                        });
                    }
                }
                // v0.9.4: Escape closes the connection details dialog.
                ShortcutRequest::Escape => {
                    detail.set(None);
                }
                // v0.9.4: Enter opens the details dialog for the selected row.
                ShortcutRequest::OpenSelected => {
                    if let Some(&index) = keyboard_visible.get(*selected.read()) {
                        detail.set(Some(index));
                    }
                }
                // The context menu has no page-specific meaning here.
                ShortcutRequest::OpenRowMenu => {}
                // Search overlay: jump to the first visible row of this process.
                ShortcutRequest::SelectRow(name) => {
                    if let Some(row) = keyboard_visible
                        .iter()
                        .position(|&index| keyboard_snapshot.connections[index].process == name)
                    {
                        selected.set(row);
                        follow_selection.set(true);
                        crate::ui::search::scroll_page_row_into_view();
                    }
                }
            }
        }
    });
    rsx! {
        div { class: "page-stack",
            Island { title: t.connection_inventory.to_string(),
                heading_extra: rsx! {
                    // v0.5.2: the last-update stamp moved from the footnote
                    // up into the heading — "Connection inventory ~ updated
                    // 12:34:56" — and the auto-refresh button carries its
                    // state through colour (ok green = on, muted = off).
                    // v0.9.22: the usage-measurement toggle sits BESIDE the
                    // auto-refresh button in the heading (the user's asked-for
                    // pairing); the toolbar keeps search + route chips only.
                    if let Some(sampled) = sampled_at_display { span { class: "island-updated", "~ {t.updated_at(&sampled)}" } }
                    div { class: "island-heading-actions",
                        // v0.9.56: the manual Refresh rides to the
                        // auto-refresh toggle's LEFT (before it in the row)
                        // while sampling is off — a field report: it used to
                        // wedge itself BETWEEN the toggle and the measure
                        // button, which read as noise; parked beside the
                        // toggle it replaces, it reads as one clause.
                        if paused {
                            ActionButton { label: t.refresh.to_string(), onclick: move |_| on_refresh.call(()), disabled: busy, primary: true }
                        }
                        button {
                            class: if paused { "action-button auto-refresh-toggle off" } else { "action-button auto-refresh-toggle on" },
                            r#type: "button",
                            aria_pressed: if paused { "false" } else { "true" },
                            "data-tip": if paused { t.auto_sampling_paused } else { t.auto_sampling_on },
                            onclick: move |_| on_toggle_pause.call(()),
                            // v0.9.56: the label is CONSTANT now — the
                            // on/off state speaks through the button's own
                            // colour (lit = on, muted = off) and the hover
                            // tooltip, not through swapped text (a field
                            // report: "instead of auto-refresh off/on, change
                            // the button's colour itself").
                            "{t.auto_refresh_toggle}"
                        }
                        button {
                            class: if measuring { "action-button measure-toggle on" } else { "action-button measure-toggle" },
                            r#type: "button",
                            aria_pressed: if measuring { "true" } else { "false" },
                            onclick: move |_| on_toggle_usage.call(()),
                            if measuring { "{t.measure_stop}" } else { "{t.measure_start}" }
                        }
                    }
                },
                // v0.9.19: ONE toolbar row — the search bar on the LEFT
                // (about a third of the width) and the route chips with their
                // counts filling the rest. The counts live INSIDE the chips
                // now, so the old standalone count line is gone.
                div { class: "traffic-toolbar",
                    input {
                        class: "traffic-search",
                        r#type: "text",
                        placeholder: "{t.traffic_find_placeholder}",
                        value: "{query}",
                        onkeydown: move |event| event.stop_propagation(),
                        oninput: move |event| {
                            query.set(event.value());
                            selected.set(0);
                            follow_selection.set(false);
                        }
                    }
                    FilterChips {
                        aria_label: "Route filter".to_string(),
                        options: vec![
                            (format!("{} {}", t.route_all, t.num(counts.total)), "ALL".to_string()),
                            (format!("{} {}", t.route_proxy, t.num(counts.proxy)), "PROXY".to_string()),
                            (format!("{} {}", t.route_tun, t.num(counts.tun)), "TUN".to_string()),
                            (format!("{} {}", t.route_bypass, t.num(counts.bypass)), "BYPASS".to_string()),
                            (format!("{} {}", t.route_direct, t.num(counts.direct)), "DIRECT".to_string()),
                        ],
                        active: active_filter.clone(),
                        on_select: move |value: String| {
                            filter.set(value);
                            selected.set(0);
                            follow_selection.set(false);
                        },
                    }
                }
                // v0.9.60: the PROVIDER panel moved OUT of the connection
                // inventory (a field report: the summary above the table
                // crowded the inventory) — since v0.9.61 it lives in its OWN
                // island directly below the prefixes island; see there.
                if let Some(error) = snapshot.error.clone() { EmptyState { title: t.traffic_unavailable.to_string(), detail: error } }
                else if snapshot.connections.is_empty() { EmptyState { title: t.no_connections.to_string(), detail: t.no_connections_detail.to_string() } }
                else if visible.is_empty() { EmptyState { title: t.no_match_connections.to_string(), detail: t.no_match_connections_detail.to_string() } }
                else {
                    div { class: "traffic-table-wrap",
                        // v0.9.4: the main table shows name (left) + route
                        // (right) only — every other field, including the PID,
                        // lives in the click-to-open details dialog.
                        // v0.9.25: ONE row per process — a multi-connection
                        // process collapses into a group header ("Throne Qt ·
                        // 6 connections") with a dropdown chevron; its
                        // individual connections expand underneath. A
                        // single-connection process keeps the direct row,
                        // with its status and proxy / destination address
                        // as a subline under the name.
                        // v0.9.29: the PROCESS / ROUTE column caption row is
                        // GONE — the field report found the two floating
                        // labels noise; the rows name themselves (app icon +
                        // name on the left, the route word on the right).
                        for group in group_views {
                            div {
                                class: if group.show_rows { "traffic-table traffic-group open" } else { "traffic-table traffic-group" },
                                role: "button",
                                tabindex: "0",
                                aria_label: "{group.process}, {group.subline}",
                                aria_expanded: if group.show_rows { "true" } else { "false" },
                                onclick: move |_| {
                                    // v0.9.25: a multi-connection group
                                    // toggles its connection list; a single
                                    // connection opens its details directly.
                                    // v0.9.26: the click also drops the
                                    // keyboard-follow — the toggle must be
                                    // the last word, or the group sprang
                                    // back open while it held the selection.
                                    match group.action {
                                        HeaderAction::Toggle { ref process } => {
                                            follow_selection.set(false);
                                            let process = process.clone();
                                            let mut open = expanded.write();
                                            if !open.insert(process.clone()) {
                                                open.remove(&process);
                                            }
                                        }
                                        HeaderAction::Open { flat_row, connection } => {
                                            selected.set(flat_row);
                                            detail.set(Some(connection));
                                        }
                                    }
                                },
                                span { class: "traffic-process",
                                    if privacy { strong { "•••" } }
                                    else {
                                        span { class: "process-identity",
                                            // v0.9.19: a process without its
                                            // own desktop icon gets the
                                            // bundled DEFAULT icon — a real
                                            // icon for every row, never the
                                            // old text dot.
                                            if let Some(icon) = identities.get(&group.process).and_then(|identity| identity.icon.clone()) {
                                                img { class: "process-icon", src: "{icon}", alt: "" }
                                            } else if !default_process_icon.is_empty() {
                                                img { class: "process-icon", src: "{default_process_icon}", alt: "" }
                                            } else if let Some(identity) = identities.get(&group.process) {
                                                span { class: "process-glyph {identity.category.css()}", "{identity.category.glyph()}" }
                                            }
                                            strong { "{group.process}" }
                                            if let Some(identity) = identities.get(&group.process) {
                                                span { class: "process-badge {identity.category.css()}", "{t.category_label(identity.category)}" }
                                            }
                                            // v0.9.26: the arrow target —
                                            // `app a icon → app b icon`.
                                            // A single-connection row
                                            // names what it is connected
                                            // TO right beside the
                                            // consumer: the provider
                                            // app's icon on a proxied/
                                            // local row, the globe on a
                                            // remote destination.
                                            // v0.9.27: a socket that
                                            // CARRIES rider apps shows
                                            // the first rider's icon
                                            // instead of the globe.
                                            // v0.9.60: the arrow rides
                                            // ONLY the single-connection
                                            // rows — a multi-connection
                                            // header (a dropdown group)
                                            // has no ONE target, so the
                                            // mark read as meaningless
                                            // there (a field report:
                                            // "remove it from the main
                                            // process that has a
                                            // dropdown — NOT from the
                                            // processes inside the
                                            // dropdown", whose rows keep
                                            // their own arrow + target).
                                            if group.rows.len() == 1 {
                                                span { class: "peer-arrow", "→" }
                                                TargetAppIcon {
                                                    peer: group.peer_process.clone(),
                                                    riders: group.riders.clone(),
                                                    identities: identities.clone(),
                                                    fallback_icon: default_process_icon.to_string(),
                                                    globe_icon: network_icon.to_string(),
                                                }
                                            }
                                        }
                                    }
                                    // v0.9.25: the subline — "Proxy:
                                    // 127.0.0.1:2080" for a single
                                    // connection, "{n} connections" for a
                                    // group. v0.9.27: no state WORD — the
                                    // state colour lives on the route
                                    // label now.
                                    span { class: "traffic-subline", "{group.subline}" }
                                },
                                span { class: "traffic-row-side",
                                    // v0.9.60: the usage chip rides ONLY the
                                    // MAIN process row (never a dropdown
                                    // sub-row), and the value it shows is the
                                    // process's WHOLE session usage — the
                                    // per-SOCKET accounting underneath sums
                                    // every connection/PID the process holds
                                    // (all of the dropdown's sub-rows) into
                                    // this one number.
                                    if measuring && !privacy {
                                        span { class: "usage-chip", "{t.data_bytes(usage_session.get(&group.process).copied().unwrap_or(0))}" }
                                    }
                                    // v0.9.27: the route chip — the bare
                                    // class word painted with the group's
                                    // worst-socket health (green = up,
                                    // yellow = weak or unknown,
                                    // red = cut).
                                    span { class: "route-label {group.chip_health}", "{group.chip_text}" }
                                    if group.count > 1 {
                                        // The dropdown arrow next to a process
                                        // name with several connections.
                                        span { class: "group-chevron", "▸" }
                                    }
                                }
                            }
                            if group.show_rows {
                                // The rows are MOVED into the loop: each sub-row
                                // handler captures only the two Copy indices
                                // of its OWNED row (a borrowed row would
                                // drag group.rows into the 'static handler).
                                for row in group.rows {
                                    div {
                                        class: if row.is_selected { "traffic-table traffic-subrow selected" } else { "traffic-table traffic-subrow" },
                                        "data-selected-row": row.is_selected.then_some("true"),
                                        role: "button",
                                        tabindex: "0",
                                        aria_label: "Connection details for {group.process}",
                                        onclick: move |_| {
                                            selected.set(row.flat_row);
                                            follow_selection.set(false);
                                            detail.set(Some(row.connection_index));
                                        },
                                        span { class: "traffic-subrow-main",
                                            // v0.9.29: the OWNER app's icon
                                            // leads every dropdown row —
                                            // items inside the dropdown
                                            // used to render only the
                                            // arrow and the target icon,
                                            // which read as "no icon".
                                            if !row.owner_icon.is_empty() {
                                                img { class: "process-icon", src: "{row.owner_icon}", alt: "" }
                                            }
                                            // v0.9.26: every expanded
                                            // connection carries the arrow
                                            // and its target's icon — the
                                            // sub-rows used to be bare
                                            // text with no icon at all.
                                            // v0.9.27: a socket that
                                            // CARRIES rider apps leads
                                            // with the first rider's icon
                                            // (the app this connection
                                            // relates to) instead of the
                                            // generic globe.
                                            span { class: "peer-arrow", "→" }
                                            TargetAppIcon {
                                                peer: row.peer_process.clone(),
                                                riders: row.riders.clone(),
                                                identities: identities.clone(),
                                                fallback_icon: default_process_icon.to_string(),
                                                globe_icon: network_icon.to_string(),
                                            }
                                            span { class: "traffic-dest", "{row.dest}" }
                                        },
                                        span { class: "traffic-row-side",
                                            // v0.9.27: no state WORD — the
                                            // route label itself carries
                                            // the connection health:
                                            // green = up, yellow = weak
                                            // or unknown, red = cut.
                                            span { class: "route-label {row.health.css()}", "{row.route_text}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            // v0.9.4: the full connection record opens in a dialog on row
            // click (or Enter) — process, PID, protocol · state, local,
            // destination, route and interface with the route explanation.
            // v0.9.17: the usage rows — the lifetime total and the last
            // completed measurement session.
            // v0.9.25: the provider side of a proxied connection — Status,
            // Connection type (SOCKS5 / HTTP / …), Proxy address,
            // Connected through (the app serving the proxy) and the
            // source kind (app / manual or system proxy / unknown). The
            // CONSUMER keeps the row; the provider is named separately.
            if let Some(index) = *detail.read() {
                if let Some(connection) = snapshot.connections.get(index) {
                    Dialog {
                        title: if privacy { t.connection_details.to_string() } else { format!("{} — {}", connection.process, t.connection_details) },
                        on_close: move |_| detail.set(None),
                        div {
                            div { class: "environment-list traffic-detail-list",
                                KeyValueRow { label: t.process.to_string(), value: if privacy { t.value_hidden_privacy.to_string() } else { connection.process.clone() } }
                                KeyValueRow { label: t.pid.to_string(), value: if privacy { t.value_hidden_privacy.to_string() } else { t.digits(connection.pid.clone()) } }
                                KeyValueRow { label: t.protocol_state.to_string(), value: format!("{} · {}", connection.protocol, connection.state) }
                                // v0.9.25: the socket state as a word —
                                // ESTAB reads "Connected".
                                KeyValueRow { label: t.connection_status.to_string(), value: t.connection_state(&connection.state) }
                                KeyValueRow { label: t.local.to_string(), value: if privacy { t.value_hidden_privacy.to_string() } else { connection.local.clone() } }
                                // v0.9.25: on a PROXY row the destination IS
                                // the proxy endpoint — label it as such; on
                                // any other row it stays the destination.
                                if connection.route_class == crate::model::RouteClass::Proxy {
                                    KeyValueRow { label: t.proxy_address.to_string(), value: if privacy { t.value_hidden_privacy.to_string() } else { connection.remote.clone() } }
                                } else {
                                    KeyValueRow { label: t.destination.to_string(), value: if privacy { t.value_hidden_privacy.to_string() } else { connection.remote.clone() } }
                                }
                                KeyValueRow { label: t.route.to_string(), value: if privacy { t.value_hidden_privacy.to_string() } else { t.route_detail(&connection.route) } }
                                // v0.9.25: the proxy-attribution block — the
                                // protocol the proxy speaks, the app this
                                // connection is connected through, and the
                                // source kind. Unknown stays Unknown —
                                // never a wrong name (TUN/VPN cases).
                                if connection.route_class == crate::model::RouteClass::Proxy {
                                    KeyValueRow { label: t.connection_type.to_string(), value: connection.proxy_kind.clone().unwrap_or_else(|| t.value_unknown.to_string()) }
                                    KeyValueRow { label: t.connected_through.to_string(), value: if privacy { t.value_hidden_privacy.to_string() } else { connection.proxy_owner.clone().unwrap_or_else(|| t.value_unknown.to_string()) } }
                                    KeyValueRow { label: t.proxy_source.to_string(), value: match connection.proxy_source {
                                        crate::model::ProxySourceKind::App => t.proxy_from_app.to_string(),
                                        crate::model::ProxySourceKind::Manual => t.proxy_from_manual.to_string(),
                                        crate::model::ProxySourceKind::Unknown => t.value_unknown.to_string(),
                                    } }
                                }
                                // v0.9.23: on an UPSTREAM row, the apps whose
                                // traffic the engine carries.
                                if !connection.proxy_clients.is_empty() {
                                    if !privacy {
                                        KeyValueRow { label: t.proxy_users.to_string(), value: connection.proxy_clients.join(", ") }
                                    }
                                }
                                // v0.9.24: the FULL onward path — every relay,
                                // chain hop and tunnel exit this app's
                                // traffic takes ("by what route does this
                                // app reach the other side?").
                                if !connection.via_hops.is_empty() {
                                    if !privacy {
                                        KeyValueRow { label: t.path.to_string(), value: connection.via_hops.join(" → ") }
                                    }
                                }
                                // v0.9.57: a fake-IP destination — the tunnel's
                                // DNS handed the app this synthetic address
                                // (198.18.x.x); the row names the mechanism
                                // instead of pretending the app chose it.
                                if connection.fake_ip {
                                    p { class: "muted-copy", "{t.fake_ip_destination}" }
                                }
                                KeyValueRow { label: t.interface.to_string(), value: if connection.interface.is_empty() { t.interface_unknown.to_string() } else if privacy { t.value_hidden_privacy.to_string() } else { connection.interface.clone() } }
                                KeyValueRow { label: t.usage_total.to_string(), value: if privacy { t.value_hidden_privacy.to_string() } else { usage_lifetime.get(&connection.process).map(|bytes| t.data_bytes(*bytes)).unwrap_or_else(|| t.usage_none.to_string()) } }
                                KeyValueRow { label: t.usage_last_checked.to_string(), value: if privacy { t.value_hidden_privacy.to_string() } else { usage_last.get(&connection.process).map(|bytes| t.data_bytes(*bytes)).unwrap_or_else(|| t.usage_none.to_string()) } }
                            }
                            p { class: "muted-copy", "{t.route_explanation(connection.route_class)}" }
                            // v0.9.29: save this row's IP / app straight
                            // into the prefix fast-search list — the field
                            // report's "save ip to prefix" / "save app to
                            // prefix". The IP button saves the HOST part
                            // (no port), so the saved prefix matches every
                            // port of that host; the app button saves the
                            // process name. Both write through the same
                            // verified persistence path as the island's
                            // own Save button.
                            if let Some((detail_process, detail_host)) = detail_context.clone() {
                                div { class: "traffic-detail-actions",
                                    if privacy {
                                        ActionButton { label: t.save_ip_prefix.to_string(), onclick: move |_| save_prefix_value(detail_save_host.clone()), disabled: true, primary: false }
                                    } else {
                                        ActionButton { label: t.save_ip_prefix.to_string(), onclick: move |_| save_prefix_value(detail_save_host.clone()), disabled: false, primary: false }
                                    }
                                    ActionButton { label: t.save_app_prefix.to_string(), onclick: move |_| save_prefix_value(detail_save_app.clone()), disabled: false, primary: false }
                                }
                                // The "saved" note — shown only while it
                                // names THIS connection's IP or app, so it
                                // can never leak into another row's dialog.
                                if let Some(note) = prefix_saved_note.read().clone() {
                                    if note == detail_process || note == detail_host {
                                        p { class: "panel-footnote", "{t.prefix_saved_note(&note)}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            // v0.9.27: the PREFIX fast-search island — a prefix is saved
            // once (an address prefix like 127.0.0.1:20, an address, or a
            // process name) and pressed any time after that: pressing it
            // opens the results menu listing every process matching it.
            // The saved list persists beside the settings
            // (traffic_prefixes.json) and reloads on every launch.
            Island { title: t.prefix_island.to_string(),
                // v0.9.56: the Make-prefix button rides the island's
                // heading (a field report: "opposite the Prefixes title
                // put a button named Make prefix; pressing it opens a
                // window with name / address / port / type / icon"). The
                // old inline input box and its Save button are retired
                // with it.
                // v0.9.66: the button finally rides the heading's FAR
                // END, properly ACROSS from the title (a field report:
                // "put the Make prefix button across from the 'prefixes'
                // text — right now it sits on its right side"). Through
                // v0.9.65 the bare button hugged the title in the flex
                // row — the v0.9.56 comment claimed "across from the
                // title" but no rule ever pushed it there; the
                // .island-heading-actions wrapper's margin-inline-start:
                // auto parks it at the opposite end of the row now,
                // mirrored in RTL exactly like every other island's
                // heading actions.
                heading_extra: rsx! {
                    div { class: "island-heading-actions",
                        ActionButton { label: t.make_prefix.to_string(), onclick: move |_| {
                            prefix_editor_name.set(String::new());
                            prefix_editor_address.set(String::new());
                            prefix_editor_port.set(String::new());
                            prefix_editor_kind.set("all".to_string());
                            prefix_editor_icon.set(crate::model::PREFIX_ICONS[0].to_string());
                            prefix_editor_index.set(None);
                            prefix_editor_open.set(true);
                        }, disabled: Some(false), primary: Some(true) }
                    }
                },
                // v0.9.29: a disk write that failed (even after the retry
                // inside commit_prefixes) raises its note HERE — a silent
                // loss read as "prefixes don't save".
                if !prefix_persist_error.read().is_empty() {
                    div { class: "inline-warning", "{prefix_persist_error}" }
                }
                // v0.9.56: the chips carry each prefix's ICON beside its
                // name (the report: "the icon rides beside the prefix's
                // name so it is easier to tell what it is") — the old
                // "Saved prefixes" label and the trailing input box are
                // retired (the report: "delete this box and the saved
                // prefixes text too").
                if prefix_chips.is_empty() {
                    span { class: "prefix-empty-note", "{t.prefix_empty}" }
                } else {
                    div { class: "prefix-chips",
                        for (index, chip, edit_index) in prefix_chips {
                            span { class: "prefix-chip-group", key: "{index}:{chip.name:?}",
                                button {
                                    class: "prefix-chip",
                                    r#type: "button",
                                    title: "{chip.summary()}",
                                    onclick: move |_| prefix_results.set(Some(chip.clone())),
                                    span { class: "prefix-chip-icon", "{chip.icon}" }
                                    span { class: "prefix-chip-name", "{chip.name}" }
                                }
                                // v0.9.56: the pencil — the edit affordance
                                // that replaced the trailing × (the report:
                                // "instead of the × button put a pencil;
                                // pressing it edits the prefix, and the
                                // delete button lives in the dialog").
                                button {
                                    class: "prefix-chip-edit",
                                    r#type: "button",
                                    aria_label: t.edit_prefix,
                                    title: t.edit_prefix,
                                    onclick: move |_| {
                                        if let Some(record) = prefixes.read().get(edit_index) {
                                            prefix_editor_name.set(record.name.clone());
                                            prefix_editor_address.set(record.address.clone());
                                            prefix_editor_port.set(record.port.clone());
                                            prefix_editor_kind.set(record.kind.clone());
                                            prefix_editor_icon.set(record.icon.clone());
                                            prefix_editor_index.set(Some(edit_index));
                                            prefix_editor_open.set(true);
                                        }
                                    },
                                    "✎"
                                }
                            }
                        }
                    }
                }
            }
            // v0.9.61: the VPN / proxy PROVIDER island — its OWN island, the
            // next one BELOW the prefixes island (a field report: "put it in
            // its own island under the prefixes island — not INSIDE it"; the
            // v0.9.60 nesting that put this panel inside the prefixes
            // island is retired). Each provider (any VPN / proxy app,
            // whatever its name — a TUN engine, a local proxy listener, or
            // one app doing both) gets one line with what it is, the inbound
            // its clients reach it on, the apps riding it and where its own
            // upstream exits. Hidden entirely while privacy masks names, and
            // capped at three lines (the busiest provider leads).
            if !privacy && !snapshot.providers.is_empty() {
                Island { title: t.traffic_providers_title.to_string(),
                    class: Some("traffic-provider-island".to_string()),
                    div { class: "traffic-provider-list",
                        for provider in snapshot.providers.iter().take(3) {
                            div { class: "traffic-provider",
                                span { class: "traffic-provider-head", "{t.traffic_provider_head(provider)}" }
                                span { class: "traffic-provider-detail", "{t.traffic_provider_detail(provider)}" }
                            }
                        }
                    }
                }
            }
            // v0.9.56: the Make/Edit-prefix DIALOG — the full form the
            // field report asked for: name / address / port / type /
            // icon, asked for one piece at a time. Creating opens empty;
            // the pencil on a chip opens it prefilled, plus the Delete
            // button (edit mode only).
            if prefix_editor_open_now {
                Dialog {
                    title: prefix_editor_title.to_string(),
                    on_close: move |_| {
                        prefix_editor_open.set(false);
                        prefix_editor_index.set(None);
                    },
                    div { class: "prefix-editor",
                        div { class: "prefix-editor-field",
                            span { class: "prefix-editor-label", "{t.prefix_field_name}" }
                            input {
                                class: "prefix-editor-input",
                                r#type: "text",
                                value: "{prefix_editor_name}",
                                aria_label: t.prefix_field_name,
                                onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
                                oninput: move |event| prefix_editor_name.set(event.value()),
                            }
                        }
                        div { class: "prefix-editor-field",
                            span { class: "prefix-editor-label", "{t.prefix_field_address}" }
                            input {
                                class: "prefix-editor-input",
                                r#type: "text",
                                value: "{prefix_editor_address}",
                                aria_label: t.prefix_field_address,
                                onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
                                oninput: move |event| prefix_editor_address.set(event.value()),
                            }
                        }
                        div { class: "prefix-editor-field",
                            span { class: "prefix-editor-label", "{t.prefix_field_port}" }
                            input {
                                class: "prefix-editor-input",
                                r#type: "text",
                                value: "{prefix_editor_port}",
                                aria_label: t.prefix_field_port,
                                onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
                                oninput: move |event| prefix_editor_port.set(event.value()),
                            }
                        }
                        div { class: "prefix-editor-field",
                            span { class: "prefix-editor-label", "{t.prefix_field_type}" }
                            SakuraSelect {
                                aria_label: t.prefix_field_type.to_string(),
                                value: prefix_editor_kind_now.clone(),
                                options: prefix_kind_options,
                                disabled: None,
                                upward: true,
                                onchange: move |value: String| prefix_editor_kind.set(value),
                            }
                        }
                        div { class: "prefix-editor-field",
                            span { class: "prefix-editor-label", "{t.prefix_field_icon}" }
                            div { class: "prefix-icon-row",
                                for (glyph_value, picked) in prefix_icon_row {
                                    button {
                                        class: if picked { "prefix-icon-pick picked" } else { "prefix-icon-pick" },
                                        r#type: "button",
                                        aria_label: glyph_value.clone(),
                                        aria_pressed: if picked { "true" } else { "false" },
                                        title: glyph_value.clone(),
                                        onclick: move |_| prefix_editor_icon.set(glyph_value.clone()),
                                        "{glyph_value}"
                                    }
                                }
                            }
                        }
                        div { class: "prefix-editor-actions",
                            if let Some(index) = prefix_editor_index_now {
                                ActionButton { label: t.delete_prefix.to_string(), onclick: move |_| delete_prefix_at(index), disabled: Some(false), primary: Some(false) }
                            }
                            ActionButton { label: t.prefix_save.to_string(), onclick: move |_| save_prefix_editor(), disabled: Some(false), primary: Some(true) }
                        }
                    }
                }
            }
            // v0.9.27: the prefix RESULTS menu — every process in the
            // current sample matching the pressed prefix, grouped per
            // process, with the same row look (icon → target icon, bare
            // route word in the connection's health colour) as the
            // inventory above. It re-resolves on every auto-refresh while
            // open, so the list stays live.
            if let Some(prefix) = active_prefix.clone() {
                Dialog {
                    // v0.9.56: the title carries the prefix's icon, name
                    // and — when it adds information — its field summary.
                    title: if prefix.summary().is_empty() {
                        format!("{} {} — {}", prefix.icon, prefix.name, prefix_results_word)
                    } else {
                        format!(
                            "{} {} · {} — {}",
                            prefix.icon,
                            prefix.name,
                            prefix.summary(),
                            prefix_results_word
                        )
                    },
                    on_close: move |_| prefix_results.set(None),
                    div {
                        if prefix_groups.is_empty() {
                            EmptyState { title: t.prefix_no_matches.to_string(), detail: prefix.name.clone() }
                        } else {
                            p { class: "muted-copy prefix-count", "{prefix_count_note}" }
                            div { class: "prefix-results",
                                for group in prefix_groups {
                                    div { class: "traffic-table prefix-group-head",
                                        span { class: "traffic-process",
                                            if let Some(icon) = identities.get(&group.process).and_then(|identity| identity.icon.clone()) {
                                                img { class: "process-icon", src: "{icon}", alt: "" }
                                            } else if !default_process_icon.is_empty() {
                                                img { class: "process-icon", src: "{default_process_icon}", alt: "" }
                                            }
                                            strong { "{group.process}" }
                                            span { class: "traffic-subline", "{group.count_note}" }
                                        }
                                    }
                                    for row in group.rows {
                                        div { class: "traffic-table traffic-subrow",
                                            span { class: "traffic-subrow-main",
                                                span { class: "peer-arrow", "→" }
                                                TargetAppIcon {
                                                    peer: row.peer_process.clone(),
                                                    riders: row.riders.clone(),
                                                    identities: identities.clone(),
                                                    fallback_icon: default_process_icon.to_string(),
                                                    globe_icon: network_icon.to_string(),
                                                }
                                                span { class: "traffic-dest", "{row.dest}" }
                                            }
                                            span { class: "traffic-row-side",
                                                span { class: "route-label {row.health_css}", "{row.route_text}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn SshControlPage(
    overview: SshServerStatus,
    sessions: Vec<SshSession>,
    history: Vec<SshHistoryEntry>,
    keys: Vec<SshKeyInfo>,
    authorized: Vec<AuthorizedKeyEntry>,
    audit: Option<SshAudit>,
    connect_error: String,
    server_action_error: String,
    privacy: bool,
    current_user: String,
    settings: Settings,
    t: Texts,
    on_save: EventHandler<Settings>,
    on_refresh: EventHandler<()>,
    on_server_action: EventHandler<String>,
    on_connect: EventHandler<SshConnectRequest>,
    on_history_delete: EventHandler<usize>,
    on_history_rename: EventHandler<(usize, String)>,
    on_generate_key: EventHandler<()>,
    on_copy_text: EventHandler<String>,
    on_install_key_remote: EventHandler<SshRemoteInstall>,
    on_add_authorized: EventHandler<(String, String)>,
    on_revoke_authorized: EventHandler<usize>,
    on_audit: EventHandler<()>,
    on_privileged_audit: EventHandler<()>,
    on_baseline: EventHandler<()>,
) -> Element {
    let mut connect_host = use_signal(String::new);
    let mut connect_user = use_signal(String::new);
    let mut connect_port = use_signal(String::new);
    let mut remote_host = use_signal(String::new);
    let mut remote_user = use_signal(String::new);
    let mut remote_port = use_signal(|| "22".to_string());
    let mut authorized_paste = use_signal(String::new);
    let mut authorized_label = use_signal(String::new);
    let mut rename_value = use_signal(String::new);
    let mut rename_index = use_signal(|| None::<usize>);
    let mut quick_address = use_signal(|| None::<String>);
    let mut qr_text = use_signal(String::new);
    let mut pending_server_action = use_signal(|| None::<String>);
    let mut pending_revoke = use_signal(|| None::<usize>);
    let mut pending_generate = use_signal(|| false);
    let mut pending_baseline = use_signal(|| false);
    // v0.3.5: the keys / authorized-devices / security sections moved into
    // one Advanced settings dialog, decluttering the main page.
    let mut advanced_open = use_signal(|| false);
    let mut shortcut_bus = use_context::<Signal<Vec<ShortcutRequest>>>();
    // Esc closes whichever confirmation dialog is currently open.
    use_effect(move || {
        let requests = shortcut_bus.read().clone();
        if requests.is_empty() {
            return;
        }
        shortcut_bus.write().clear();
        for request in requests {
            if request != ShortcutRequest::Escape {
                continue;
            }
            if *advanced_open.read() {
                advanced_open.set(false);
            } else if pending_server_action.read().is_some() {
                pending_server_action.set(None);
            } else if rename_index.read().is_some() {
                rename_index.set(None);
            } else if pending_revoke.read().is_some() {
                pending_revoke.set(None);
            } else if *pending_generate.read() {
                pending_generate.set(false);
            } else if *pending_baseline.read() {
                pending_baseline.set(false);
            }
        }
    });
    let server_action_label = if overview.state == "ACTIVE" || overview.state == "STARTING" {
        t.ssh_action_stop_server.to_string()
    } else {
        t.ssh_action_start_server.to_string()
    };
    let boot_action_label = match overview.boot_state.as_str() {
        "ENABLED" => t.ssh_action_disable_boot.to_string(),
        "MASKED" => t.ssh_action_unmask_boot.to_string(),
        _ => t.ssh_action_enable_boot.to_string(),
    };
    let quick_selected = quick_address.read().clone();
    let (quick_command, quick_uri) = match quick_selected.as_deref() {
        Some(address) => {
            let (command, uri) =
                crate::services::ssh::quick_connect_details(address, overview.port, &current_user);
            (Some(command), Some(uri))
        }
        None => (None, None),
    };
    let incoming = sessions
        .iter()
        .filter(|session| session.direction == "INCOMING")
        .count();
    let outgoing = sessions.len() - incoming;
    // Session rows carry their localised PID fragment (Persian digits).
    let session_rows: Vec<(&SshSession, String)> = sessions
        .iter()
        .map(|session| {
            let pid_text = t.digits(format!("PID {}", session.pid));
            (session, pid_text)
        })
        .collect();
    // Capture the privileged actions as owned strings so no closure borrows `overview`.
    let server_action = overview.server_action().to_string();
    let boot_action = overview.boot_action().to_string();
    // Loop rows carry their closure payloads as prebuilt owned tuples because
    // rsx bodies intentionally contain no `let` statements.
    let address_rows: Vec<(String, String)> = overview
        .local_addresses
        .clone()
        .into_iter()
        .map(|address| (address.clone(), address))
        .collect();
    let key_rows: Vec<(SshKeyInfo, PathBuf, String)> = keys
        .clone()
        .into_iter()
        .map(|key| {
            let copy_path = key.path.clone();
            let fingerprint_label = if privacy {
                t.fingerprint_hidden.to_string()
            } else {
                key.fingerprint
                    .clone()
                    .unwrap_or_else(|| t.fingerprint_unavailable.to_string())
            };
            (key, copy_path, fingerprint_label)
        })
        .collect();
    // Authorized rows carry prebuilt localised labels (Persian digits).
    let authorized_rows: Vec<(AuthorizedKeyEntry, String, String)> = authorized
        .into_iter()
        .map(|entry| {
            let privacy_label = t.line(entry.line);
            let detail = format!("{} · {}", t.line(entry.line), entry.fingerprint);
            (entry, privacy_label, detail)
        })
        .collect();
    let history_rows: Vec<(usize, SshHistoryEntry, SshConnectRequest, String)> = history
        .into_iter()
        .enumerate()
        .map(|(index, entry)| {
            let connect_request = SshConnectRequest {
                host: entry.host.clone(),
                user: entry.user.clone(),
                port: entry.port_argument(),
                label: entry.label.clone(),
            };
            let rename_label = entry.label.clone();
            (index, entry, connect_request, rename_label)
        })
        .collect();
    let has_keys = !keys.is_empty();
    // The install button uses the first listed key; prebuild it before the
    // key rows are moved into the rendering loop.
    let install_key: Option<PathBuf> = keys.first().map(|key| key.path.clone());
    let has_history = !history_rows.is_empty();
    let has_authorized = !authorized_rows.is_empty();
    let has_addresses = !overview.local_addresses.is_empty();
    let scan_status = t.ssh_scan_status(&overview.scan_status);
    // Confirmation copy is derived from the same action ids the buttons send.
    let confirm_description = |action: &str| t.ssh_confirm_description(action).to_string();
    rsx! {
        div { class: "page-stack",
            // v0.9.61: the "SECURE SHELL" eyebrow is retired (a field
            // report: "delete the secure-shell text above the refresh") —
            // the page's islands name themselves. v0.9.62: the header row
            // retired with its last duties — the Refresh action moved
            // BESIDE the Start/Stop-server button and the
            // Advanced-settings action beside the Connect-in-new-terminal
            // button (a field report: "put the refresh button next to
            // start-ssh-server, not between two buttons — beside the start
            // button; put the advanced-setting button to the right of the
            // connect-in-new-terminal button"), so no orphaned header band
            // remains.

            // ── Server ────────────────────────────────────────────────────────
            // v0.9.61: the Start/Stop-server and the boot-enable buttons ride
            // the island HEADING, opposite the "SSH server" title (a field
            // report: "put the start-ssh-server and enable-start-at-boot
            // buttons opposite the ssh-server text") — the old in-content
            // action row is retired. v0.9.62: the Refresh action joins
            // them BESIDE the server action itself — the [refresh,
            // start, boot] order keeps it adjacent to the start button
            // without ever sitting between the two server actions (the
            // field report's "not in the middle of two buttons").
            Island { title: t.ssh_server.to_string(), class: Some("ssh-server-island".to_string()),
                heading_extra: rsx! {
                    div { class: "island-heading-actions ssh-server-actions",
                        ActionButton { label: t.refresh.to_string(), onclick: move |_| on_refresh.call(()), disabled: false, primary: false }
                        ActionButton { label: server_action_label, onclick: move |_| pending_server_action.set(Some(server_action.clone())), disabled: overview.manager.is_empty(), primary: true }
                        ActionButton { label: boot_action_label, onclick: move |_| pending_server_action.set(Some(boot_action.clone())), disabled: overview.manager.is_empty(), primary: false }
                    }
                },
                div { class: "server-grid",
                    div { class: "server-state-row", span { class: "server-state-dot {server_state_class(&overview.state)}" } strong { "{t.ssh_state(&overview.state)}" } }
                    KeyValueRow { label: t.service.to_string(), value: if overview.manager.is_empty() { t.ssh_service_not_detected.to_string() } else { format!("{} ({})", overview.unit, overview.manager) } }
                    KeyValueRow { label: t.boot.to_string(), value: t.ssh_boot_state(&overview.boot_state).to_string() }
                    KeyValueRow { label: t.port.to_string(), value: t.num(overview.port) }
                    KeyValueRow { label: t.listeners.to_string(), value: if privacy { t.value_hidden_privacy.to_string() } else { overview.listeners.clone() } }
                }
                if !server_action_error.is_empty() {
                    p { class: "inline-warning ssh-connect-error", "{server_action_error}" }
                }
                if overview.manager.is_empty() {
                    p { class: "muted-copy", "{t.no_manager_note}" }
                }
            }

            // ── Connect (Quick connect + manual connect in one island) ───────
            // v0.9.61: the Connect-in-new-terminal button rides the island
            // HEADING, opposite the "Connect" title (a field report: "put
            // the connect-in-new-terminal button opposite the connect
            // text") — the old in-content action row under the form is
            // retired. v0.9.62: the Advanced-settings action rides the
            // same heading at the connect button's own RIGHT — the DOM
            // order [advanced, connect] keeps it adjacent on connect's
            // right in the RTL row (a field report: "put the
            // advanced-setting button to the right of the
            // connect-in-new-terminal button").
            Island { title: t.connect_island.to_string(),
                heading_extra: rsx! {
                    div { class: "island-heading-actions",
                        ActionButton { label: t.advanced_settings.to_string(), onclick: move |_| advanced_open.set(true), disabled: false, primary: false }
                        ActionButton {
                            label: t.connect_terminal.to_string(),
                            onclick: move |_| {
                                let host = connect_host.read().trim().to_string();
                                let user = connect_user.read().trim().to_string();
                                let port = connect_port.read().trim().to_string();
                                if host.is_empty() { return; }
                                on_connect.call(SshConnectRequest {
                                    host,
                                    user,
                                    port: if port.is_empty() { None } else { Some(port) },
                                    label: String::new(),
                                });
                            },
                            disabled: connect_host.read().trim().is_empty() || !overview.client_available,
                            primary: true,
                        }
                    }
                },
                SectionLabel { title: t.quick_connect.to_string(), status: None }
                if privacy {
                    p { class: "muted-copy", "{t.lan_addresses_hidden}" }
                } else if !has_addresses {
                    EmptyState { title: t.no_lan_address.to_string(), detail: String::new() }
                } else {
                    div { class: "quick-address-list",
                        for (address, address_for_click) in address_rows {
                            button {
                                class: if quick_selected.as_deref() == Some(address.as_str()) { "quick-address active" } else { "quick-address" },
                                onclick: move |_| {
                                    quick_address.set(Some(address_for_click.clone()));
                                    qr_text.set(String::new());
                                },
                                "{address}"
                            }
                        }
                    }
                }
                if let Some(command) = quick_command.clone() {
                    div { class: "quick-connect-result",
                        code { "{command}" }
                        ActionButton { label: t.copy_command.to_string(), onclick: move |_| on_copy_text.call(quick_command.clone().unwrap_or_default()), disabled: false, primary: false }
                        ActionButton {
                            label: if qr_text.read().is_empty() { t.show_qr.to_string() } else { t.hide_qr.to_string() },
                            onclick: move |_| {
                                if !qr_text.read().is_empty() {
                                    qr_text.set(String::new());
                                    return;
                                }
                                let uri = quick_uri.clone().unwrap_or_default();
                                let mut qr_signal = qr_text;
                                spawn(async move {
                                    match crate::services::ssh::qr_text(&uri) {
                                        Ok(rendered) => qr_signal.set(rendered),
                                        Err(_) => qr_signal.set(t.qr_error.to_string()),
                                    }
                                });
                            },
                            disabled: !overview.qrencode_available,
                            primary: false,
                        }
                    }
                    if !qr_text.read().is_empty() {
                        pre { class: "qr-block", "{qr_text}" }
                    }
                }

                SectionLabel { title: t.host_field.to_string(), status: None }
                div { class: "connect-form",
                    input { onkeydown: move |event| event.stop_propagation(), class: "text-input", r#type: "text", placeholder: t.host_field, value: "{connect_host}", oninput: move |event| connect_host.set(event.value()) }
                    input { onkeydown: move |event| event.stop_propagation(), class: "text-input", r#type: "text", placeholder: t.username_field, value: "{connect_user}", oninput: move |event| connect_user.set(event.value()) }
                    input { onkeydown: move |event| event.stop_propagation(), class: "text-input", r#type: "text", placeholder: t.port_field, value: "{connect_port}", oninput: move |event| connect_port.set(event.value()) }
                }
                if !connect_error.is_empty() {
                    p { class: "inline-warning ssh-connect-error", "{connect_error}" }
                }
            }

            // ── Sessions & devices (one island) ──────────────────────────────
            Island { title: t.sessions_devices.to_string(), class: Some("ssh-sessions-island".to_string()),
                div { class: "diagnostic-summary", strong { "{t.sessions_summary(incoming, outgoing)}" } span { "{scan_status}" } }
                if sessions.is_empty() && !has_history {
                    EmptyState { title: t.no_sessions.to_string(), detail: String::new() }
                } else {
                    if !sessions.is_empty() {
                        div { class: "table-list",
                            for (session, pid_text) in session_rows {
                                div { class: "table-row",
                                    div { class: "table-main",
                                        span { class: "session-direction {session.direction}", if session.direction == "INCOMING" { "{t.incoming}" } else { "{t.outgoing}" } }
                                        strong { if privacy { "•••" } else { "{session.process}" } }
                                        small { if privacy { "•••" } else { "{session.peer_ip}:{session.peer_port} · {pid_text}" } }
                                    }
                                    div { class: "table-side", small { class: "route-label", if privacy { "•••" } else { "{t.route_detail(&session.route)}" } } }
                                }
                            }
                        }
                    }
                    if has_history {
                        div { class: "table-list",
                            for (index, entry, connect_request, rename_label) in history_rows {
                                div { class: "table-row history-row",
                                    div { class: "table-main",
                                        strong { if privacy { "••••••••" } else { "{entry.display_name()}" } }
                                        small { if privacy { "•••" } else { "{entry.destination()} · {t.port} {t.digits(&entry.port)} · {t.digits(&entry.last_used)}" } }
                                    }
                                    div { class: "table-side history-actions",
                                        button { class: "small-link", onclick: move |_| on_connect.call(connect_request.clone()), "{t.connect}" }
                                        button { class: "small-link", onclick: move |_| {
                                            rename_index.set(Some(index));
                                            rename_value.set(rename_label.clone());
                                        }, "{t.rename}" }
                                        button { class: "small-link danger", onclick: move |_| on_history_delete.call(index), "{t.delete}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // ── Advanced settings (keys, incoming access, security) ─────────────
        if *advanced_open.read() {
            Dialog { title: t.advanced_settings.to_string(), on_close: move |_| advanced_open.set(false),
                div { class: "detail-stack advanced-stack",
                    SectionLabel { title: t.keys_access.to_string(), status: None }
                    div { class: "ssh-actions-row",
                        ActionButton { label: t.generate_key.to_string(), onclick: move |_| pending_generate.set(true), disabled: !overview.keygen_available, primary: true }
                    }
                    {
                        let gpg_available = crate::platform::command_exists("gpg");
                        let backup_settings = settings.clone();
                        let backup_detail = if gpg_available { t.key_backup_on } else { t.key_backup_off };
                        rsx! {
                            ToggleSetting {
                                title: t.key_backups,
                                detail: backup_detail,
                                checked: settings.ssh_key_backup,
                                disabled: Some(!gpg_available),
                                onchange: move |value| { let mut next = backup_settings.clone(); next.ssh_key_backup = value; on_save.call(next); }
                            }
                        }
                    }
                    if !has_keys {
                        EmptyState { title: t.no_keys.to_string(), detail: String::new() }
                    } else {
                        div { class: "table-list",
                            for (key, copy_path, fingerprint_label) in key_rows {
                                div { class: "table-row",
                                    div { class: "table-main",
                                        strong { if privacy { "••••••••" } else { "{key.name}" } }
                                        small { if privacy { "•••" } else { "{fingerprint_label}" } }
                                    }
                                    div { class: "table-side",
                                        button { class: "small-link", onclick: move |_| on_copy_text.call(crate::services::ssh::read_public_key_text(&copy_path)), "{t.copy}" }
                                    }
                                }
                            }
                        }
                    }
                    SectionLabel { title: t.install_section.to_string(), status: None }
                    div { class: "connect-form",
                        input { onkeydown: move |event| event.stop_propagation(), class: "text-input", r#type: "text", placeholder: t.remote_host_field, value: "{remote_host}", oninput: move |event| remote_host.set(event.value()) }
                        input { onkeydown: move |event| event.stop_propagation(), class: "text-input", r#type: "text", placeholder: t.remote_user_field, value: "{remote_user}", oninput: move |event| remote_user.set(event.value()) }
                        input { onkeydown: move |event| event.stop_propagation(), class: "text-input", r#type: "text", placeholder: t.remote_port_field, value: "{remote_port}", oninput: move |event| remote_port.set(event.value()) }
                    }
                    div { class: "ssh-actions-row",
                        ActionButton {
                            label: t.install_key.to_string(),
                            onclick: move |_| {
                                let Some(key) = install_key.clone() else { return };
                                let host = remote_host.read().trim().to_string();
                                let user = remote_user.read().trim().to_string();
                                let port: u16 = remote_port.read().trim().parse().unwrap_or(22);
                                if host.is_empty() || user.is_empty() { return; }
                                on_install_key_remote.call(SshRemoteInstall { key, host, user, port });
                            },
                            disabled: !has_keys || !overview.copy_id_available || remote_host.read().trim().is_empty() || remote_user.read().trim().is_empty(),
                            primary: false,
                        }
                    }
                    SectionLabel { title: t.incoming_access.to_string(), status: None }
                    if !has_authorized {
                        EmptyState { title: t.no_authorized.to_string(), detail: String::new() }
                    } else {
                        div { class: "table-list",
                            for (entry, privacy_label, detail) in authorized_rows {
                                div { class: "table-row",
                                    div { class: "table-main",
                                        strong { if privacy { "•••" } else { "{entry.label}" } }
                                        small { if privacy { "{privacy_label}" } else { "{detail}" } }
                                    }
                                    div { class: "table-side",
                                        button { class: "small-link danger", onclick: move |_| pending_revoke.set(Some(entry.line)), "{t.revoke_button}" }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "authorized-form",
                        input { onkeydown: move |event| event.stop_propagation(), class: "text-input wide", r#type: if privacy { "password" } else { "text" }, placeholder: t.paste_public_key, value: "{authorized_paste}", oninput: move |event| authorized_paste.set(event.value()) }
                        input { onkeydown: move |event| event.stop_propagation(), class: "text-input", r#type: "text", placeholder: t.device_name, value: "{authorized_label}", oninput: move |event| authorized_label.set(event.value()) }
                    }
                    div { class: "ssh-actions-row",
                        ActionButton {
                            label: t.allow_device.to_string(),
                            onclick: move |_| {
                                let pasted = authorized_paste.read().trim().to_string();
                                let label = authorized_label.read().trim().to_string();
                                if pasted.is_empty() { return; }
                                on_add_authorized.call((pasted, label));
                                authorized_paste.set(String::new());
                                authorized_label.set(String::new());
                            },
                            disabled: authorized_paste.read().trim().is_empty() || !overview.keygen_available,
                            primary: false,
                        }
                    }
                    SectionLabel { title: t.setup_security.to_string(), status: None }
                    div { class: "ssh-actions-row",
                        ActionButton { label: t.run_audit.to_string(), onclick: move |_| on_audit.call(()), disabled: !overview.server_available, primary: true }
                        ActionButton { label: t.run_privileged.to_string(), onclick: move |_| on_privileged_audit.call(()), disabled: !overview.server_available, primary: false }
                        ActionButton { label: t.safe_baseline.to_string(), onclick: move |_| pending_baseline.set(true), disabled: !overview.server_available, primary: false }
                    }
                    if let Some(audit) = &audit {
                        SectionLabel { title: t.effective_settings.to_string(), status: None }
                        if !audit.config_readable {
                            div { class: "inline-warning", "{t.config_unreadable}" }
                        } else {
                            div { class: "table-list audit-list",
                                for row in &audit.rows {
                                    div { class: "table-row",
                                        div { class: "table-main",
                                            strong { "{row.name}" }
                                            small { if row.note.is_empty() { "{row.value}" } else { "{row.value} — {row.note}" } }
                                        }
                                        if !row.verdict.is_empty() {
                                            div { class: "table-side", span { class: "diagnostic-state {row.verdict}", if row.verdict == "ok" { "{t.verdict_ok}" } else { "{t.verdict_review}" } } }
                                        }
                                    }
                                }
                            }
                        }
                        KeyValueRow { label: t.listen_sockets.to_string(), value: if privacy { t.value_hidden_privacy.to_string() } else { audit.listeners.clone() } }
                        KeyValueRow { label: t.host_keys.to_string(), value: if privacy { t.value_hidden_privacy.to_string() } else { audit.host_keys.clone() } }
                        KeyValueRow { label: t.firewall.to_string(), value: audit.firewall.clone() }
                        if !audit.baseline_result.is_empty() {
                            KeyValueRow { label: t.last_baseline.to_string(), value: audit.baseline_result.clone() }
                        }
                    }
                }
            }
        }

        // ── Confirmation dialogs ────────────────────────────────────────────
        if let Some(action) = pending_server_action.read().clone() {
            Dialog { title: t.confirm_service_change.to_string(), on_close: move |_| pending_server_action.set(None),
                p { class: "result-message", "{confirm_description(&action)}" }
                p { class: "muted-copy", "{t.sudo_note}" }
                div { class: "ssh-actions-row",
                    ActionButton { label: t.confirm.to_string(), onclick: move |_| {
                        on_server_action.call(action.clone());
                        pending_server_action.set(None);
                    }, disabled: false, primary: true }
                    ActionButton { label: t.cancel.to_string(), onclick: move |_| pending_server_action.set(None), disabled: false, primary: false }
                }
            }
        }
        if pending_generate.read().to_owned() {
            Dialog { title: t.generate_dialog_title.to_string(), on_close: move |_| pending_generate.set(false),
                p { class: "result-message", "{t.generate_dialog_body}" }
                div { class: "ssh-actions-row",
                    ActionButton { label: t.generate_button.to_string(), onclick: move |_| {
                        on_generate_key.call(());
                        pending_generate.set(false);
                    }, disabled: false, primary: true }
                    ActionButton { label: t.cancel.to_string(), onclick: move |_| pending_generate.set(false), disabled: false, primary: false }
                }
            }
        }
        if let Some(line) = pending_revoke.read().to_owned() {
            {let revoke_message = t.digits(t.revoke_body.replace("{line}", &line.to_string()));
            rsx! {
                Dialog { title: t.revoke_title.to_string(), on_close: move |_| pending_revoke.set(None),
                    p { class: "result-message", "{revoke_message}" }
                    div { class: "ssh-actions-row",
                        ActionButton { label: t.revoke_button.to_string(), onclick: move |_| {
                            on_revoke_authorized.call(line);
                            pending_revoke.set(None);
                        }, disabled: false, primary: true }
                        ActionButton { label: t.cancel.to_string(), onclick: move |_| pending_revoke.set(None), disabled: false, primary: false }
                    }
                }
            }}
        }
        if pending_baseline.read().to_owned() {
            Dialog { title: t.baseline_title.to_string(), on_close: move |_| pending_baseline.set(false),
                p { class: "result-message", "{t.baseline_body}" }
                p { class: "muted-copy", "{t.sudo_note}" }
                div { class: "ssh-actions-row",
                    ActionButton { label: t.baseline_button.to_string(), onclick: move |_| {
                        on_baseline.call(());
                        pending_baseline.set(false);
                    }, disabled: false, primary: true }
                    ActionButton { label: t.cancel.to_string(), onclick: move |_| pending_baseline.set(false), disabled: false, primary: false }
                }
            }
        }
        if let Some(index) = rename_index.read().to_owned() {
            Dialog { title: t.rename_title.to_string(), on_close: move |_| rename_index.set(None),
                input { onkeydown: move |event| event.stop_propagation(), class: "text-input wide", r#type: "text", placeholder: t.rename_placeholder, value: "{rename_value}", oninput: move |event| rename_value.set(event.value()) }
                div { class: "ssh-actions-row",
                    ActionButton { label: t.save_name.to_string(), onclick: move |_| {
                        on_history_rename.call((index, rename_value.read().clone()));
                        rename_index.set(None);
                    }, disabled: false, primary: true }
                    ActionButton { label: t.cancel.to_string(), onclick: move |_| rename_index.set(None), disabled: false, primary: false }
                }
            }
        }
    }
}

fn server_state_class(state: &str) -> &'static str {
    match state {
        "ACTIVE" => "ok",
        "STARTING" => "info",
        "INACTIVE" | "STOPPING" | "FAILED" => "warn",
        _ => "muted",
    }
}

#[component]
pub fn DiagnosticsPage(tools: Vec<ToolStatus>, t: Texts, on_refresh: EventHandler<()>) -> Element {
    // v0.9.4: a missing tool whose alternative is installed (xclip ← wl-copy,
    // xsel ← xclip, …) counts as covered — it shows green, never a warning.
    let covered = tools
        .iter()
        .filter(|tool| !tool.installed && alternative_installed(&tools, tool))
        .count();
    let installed = tools.iter().filter(|tool| tool.installed).count();
    // v0.9.61: each row's hover card — tool / use / importance / which app
    // part needs it — prebuilt before the rsx (bodies carry no lets).
    let tool_rows: Vec<(ToolStatus, String)> = tools
        .clone()
        .into_iter()
        .map(|tool| {
            let hover = t.tool_hover(&tool);
            (tool, hover)
        })
        .collect();
    rsx! {
        div { class: "page-stack",
            div { class: "page-header", div { div { class: "eyebrow", "{t.nav_diagnostics}" } }
                ActionButton { label: t.recheck_tools.to_string(), onclick: move |_| on_refresh.call(()), disabled: false, primary: true }
            }
            Island { title: t.requirements.to_string(),
                div { class: "diagnostic-summary", strong { "{t.tools_summary(installed + covered, tools.len())}" } span { "{t.tools_available}" } }
                div { class: "table-list diag-tools",
                    // The loop borrows `tools` again inside (alternativeInstalled),
                    // so it iterates a clone and leaves the outer vec alive.
                    for (tool, hover) in tool_rows {
                        // v0.9.61: hovering a tool row opens its hover card
                        // (a field report: "say which app part needs it and a
                        // little description of what it does"): «ابزار ping /
                        // کاربرد: … / اهمیت: زیاد / داشبورد با آن بالا بودن
                        // هر سایت و سرور را می‌سنجد.» The multi-line bubble is
                        // the standard data-tip system with a pre-line override.
                        div {
                            class: "table-row",
                            "data-tip": "{hover}",
                            div { class: "table-main", strong { "{tool.name}" } small { "{t.tool_purpose(tool.name)}" } },
                            div { class: "table-side", span {
                                class: if tool.installed || alternative_installed(&tools, &tool) { "diagnostic-state ok" } else { "diagnostic-state warn" },
                                if tool.installed { "{t.available}" }
                                else if alternative_installed(&tools, &tool) { "{t.alternative_installed}" }
                                else { "{t.missing}" }
                            }, small { "{tool.package}" } }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn SettingsPage(
    settings: Settings,
    save_error: String,
    t: Texts,
    on_save: EventHandler<Settings>,
    /// v0.9.28: the target-prefix catalog (the Monitoring tab's country
    /// preset picker reads it).
    catalog: TargetCatalog,
    on_catalog: EventHandler<CatalogEvent>,
    /// v0.9.32: live per-target metrics for the Monitoring tab's manage
    /// islands (the sort dropdowns order items by these).
    metrics: HashMap<String, ManageItemMetrics>,
    /// v0.9.32: per-group sort selections for the manage islands, owned by
    /// the app shell so they survive page switches.
    manage_sorts: Signal<HashMap<String, String>>,
    /// v0.9.0: Configs preferences for the VPN category (local directories
    /// and remote subscription sources).
    config_preferences: ConfigPreferences,
    configs_busy: bool,
    on_vpn_add_folder: EventHandler<()>,
    on_vpn_remove_folder: EventHandler<PathBuf>,
    on_vpn_restore_folders: EventHandler<()>,
    on_vpn_add_source: EventHandler<(String, String)>,
    on_vpn_edit_source: EventHandler<(String, String, String)>,
    on_vpn_remove_source: EventHandler<String>,
    on_vpn_toggle_source: EventHandler<(String, bool)>,
    on_vpn_refresh_source: EventHandler<String>,
    on_vpn_refresh_all_sources: EventHandler<()>,
    /// v0.9.1: the "remove originals after converting" switch in
    /// NPV sources.
    on_vpn_toggle_remove_after: EventHandler<bool>,
    /// v0.5.2: deep-link pushed by the Search overlay — (category tab,
    /// `data-setting-id` row) to open and scroll to.
    focus: Signal<Option<(String, String)>>,
) -> Element {
    let mut category = use_signal(|| "appearance".to_string());
    let selected_category = category.read().clone();
    // v0.9.78: the Sound customize page's open state — a content-level
    // sub-page of Settings (the report: «یدونه صفحه ی دیگه باز میکنه»).
    // Navigating away from Settings unmounts this component, so the
    // state resets cleanly; the Back button (or any category tab) also
    // closes it.
    let mut customize_sound_open = use_signal(|| false);
    let customize_open_now = *customize_sound_open.read();
    // v0.9.79: Esc returns from the Sound customize sub-page to the
    // settings tabs («بهتره این صفحه‌ی شخصی‌سازی صدا با دکمه‌ی esc برگرده
    // به بخش تنظیمات») — the page-scoped request bus the WebView's
    // keyboard listener feeds; with the sub-page closed the request is
    // a clean no-op.
    let mut shortcut_bus = use_context::<Signal<Vec<ShortcutRequest>>>();
    use_effect(move || {
        let requests = shortcut_bus.read().clone();
        if requests.is_empty() {
            return;
        }
        shortcut_bus.write().clear();
        for request in requests {
            if request == ShortcutRequest::Escape && *customize_sound_open.read() {
                customize_sound_open.set(false);
            }
        }
    });
    // v0.9.1: the category order is Personalization → Monitoring → VPN
    // (v0.9.79 renamed the first tab from Appearance). The
    // former General (Default Interface — useless inside the GUI, the About
    // action and F1 already switch frontends) and Proxy categories are
    // gone; the NetScope proxy island moved to the very top of VPN.
    let categories = [
        ("appearance", t.category_appearance, ""),
        ("monitoring", t.category_monitoring, ""),
        ("vpn", t.category_vpn, ""),
    ];
    // v0.5.2: a search hit on a settings field lands here — switch the
    // category tab, then scroll the exact row into view (after the tab's
    // content has painted) and pulse it once.
    use_effect(move || {
        let pending = focus.read().clone();
        if let Some((target_category, anchor)) = pending {
            category.set(target_category);
            focus.set(None);
            let script = format!(
                "const row = document.querySelector('[data-setting-id=\"{anchor}\"]'); if (row) {{ row.scrollIntoView({{ block: \"center\" }}); row.classList.add('setting-flash'); setTimeout(() => row.classList.remove('setting-flash'), 1800); }}"
            );
            spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(90)).await;
                let _ = document::eval(&script);
            });
        }
    });
    rsx! {
        div { class: "page-stack",
            if !save_error.is_empty() { div { class: "inline-warning", "{save_error}" } }
            div { class: "settings-layout",
                nav { class: "settings-categories", aria_label: "Settings categories",
                    for (id, label, _detail) in categories {
                        button {
                            class: if selected_category == id { "settings-category active" } else { "settings-category" },
                            aria_current: if selected_category == id { "page" } else { "false" },
                            onclick: move |_| { category.set(id.to_string()); },
                            span { class: "settings-category-copy", strong { "{label}" } }
                        }
                    }
                }
                div { class: "settings-content",
                    if customize_open_now {
                        // v0.9.78: the Sound customize page replaces the tab
                        // content while open (the category rail stays put —
                        // picking any tab is also the way back).
                        SoundCustomizePage {
                            settings: settings.clone(),
                            t,
                            on_save,
                            on_close: move |_| {
                                customize_sound_open.set(false);
                                category.set("appearance".to_string());
                            },
                        }
                    } else {
                        {match selected_category.as_str() {
                            "appearance" => rsx! { AppearanceSettings { settings: settings.clone(), t, on_save, on_customize_sound: move |_| customize_sound_open.set(true) } },
                            "monitoring" => rsx! { MonitoringSettings { settings: settings.clone(), catalog, on_catalog, metrics, manage_sorts, t, on_save } },
                            "vpn" => rsx! {
                                VpnSettings {
                                    settings: settings.clone(),
                                    preferences: config_preferences.clone(),
                                    busy: configs_busy,
                                    t,
                                    on_save,
                                    on_add_folder: on_vpn_add_folder,
                                    on_remove_folder: on_vpn_remove_folder,
                                    on_restore_folders: on_vpn_restore_folders,
                                    on_add_source: on_vpn_add_source,
                                    on_edit_source: on_vpn_edit_source,
                                    on_remove_source: on_vpn_remove_source,
                                    on_toggle_source: on_vpn_toggle_source,
                                    on_refresh_source: on_vpn_refresh_source,
                                    on_refresh_all_sources: on_vpn_refresh_all_sources,
                                    on_toggle_remove_after: on_vpn_toggle_remove_after,
                                }
                            },
                            _ => rsx! { AppearanceSettings { settings: settings.clone(), t, on_save, on_customize_sound: move |_| customize_sound_open.set(true) } },
                        }}
                    }
                }
            }
        }
    }
}

fn last_checked_text(
    value: Option<chrono::DateTime<chrono::Local>>,
    never: &'static str,
) -> String {
    value
        .map(|v| v.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| never.to_string())
}

/// v0.9.1 (master prompt Parts 7–8): Settings → VPN — NetScope proxy on
/// top, then the NPV sources manager (native folder picker, remove, restore
/// defaults, remove-after-converting switch) and the remote subscription
/// sources (add/info/remove, enable/disable, refresh one/all, live status
/// with the real error text in the status pill).
#[component]
fn VpnSettings(
    settings: Settings,
    preferences: ConfigPreferences,
    busy: bool,
    t: Texts,
    on_save: EventHandler<Settings>,
    on_add_folder: EventHandler<()>,
    on_remove_folder: EventHandler<PathBuf>,
    on_restore_folders: EventHandler<()>,
    on_add_source: EventHandler<(String, String)>,
    on_edit_source: EventHandler<(String, String, String)>,
    on_remove_source: EventHandler<String>,
    on_toggle_source: EventHandler<(String, bool)>,
    on_refresh_source: EventHandler<String>,
    on_refresh_all_sources: EventHandler<()>,
    on_toggle_remove_after: EventHandler<bool>,
) -> Element {
    let mut add_dialog_open = use_signal(|| false);
    let mut new_source_name = use_signal(String::new);
    let mut new_source_url = use_signal(String::new);
    let mut add_dialog_error = use_signal(String::new);
    // The Info dialog carries the full live source snapshot (editable fields
    // plus the read-only details rows).
    let mut info_dialog = use_signal(|| None::<crate::services::configs::RemoteSource>);
    let mut edit_name = use_signal(String::new);
    let mut edit_url = use_signal(String::new);
    let mut edit_error = use_signal(String::new);

    // The status pill shows the REAL error text (e.g. "HTTP 404") instead of
    // a generic "Error" word; "ok" stays "OK".
    fn source_status_text(status: &str, error: &str, t: &Texts) -> String {
        match status {
            "ok" => t.vpn_status_ok.to_string(),
            "error" if !error.trim().is_empty() => error.trim().to_string(),
            "error" => t.vpn_status_error.to_string(),
            "empty" => t.vpn_status_empty.to_string(),
            "partial" => t.vpn_status_partial.to_string(),
            "disabled" => t.vpn_status_disabled.to_string(),
            "unsupported" => t.vpn_status_unsupported.to_string(),
            _ => t.vpn_status_not_checked.to_string(),
        }
    }
    fn source_status_tone(status: &str) -> &'static str {
        match status {
            "ok" => "ok",
            "partial" | "empty" => "warn",
            "error" => "error",
            "disabled" | "unsupported" => "muted",
            _ => "muted",
        }
    }

    // v0.9.81: the state pills' one-word suffix — the same "remove originals
    // ~ on" convention on every pill button.
    let remove_state_word = if preferences.remove_after_converting {
        t.state_on
    } else {
        t.state_off
    };

    rsx! {
        div { class: "settings-card-grid vpn-settings",
            // v0.9.1: the NetScope proxy island moved from the removed Proxy
            // category to the very top of VPN.
            ProxyIsland { settings: settings.clone(), t, on_save }
            // v0.9.81: the VPN islands wear the dashboard heading rhythm —
            // the title at the START, the actions clustered OPPOSITE it
            // (the report: «اسم جزیره هارو بزار سمت چپ … دکمه هارو بزار توی
            // کادر توی جزیره ی خودشون رو به روی اسم جزیره مثل بقیه ی جاها»)
            // — and the "delete after convert" toggle became a state pill
            // in that same cluster. v0.9.82: the pill wears the
            // ACTION-BUTTON paint — the primary fill while on (the "Add
            // source" twin), the plain look while off (the "Refresh all
            // enabled" twin), the state word after the tilde.
            Island {
                title: t.vpn_local_directories.to_string(),
                heading_extra: rsx! {
                    div { class: "island-heading-actions",
                        ActionButton { label: t.vpn_add_folder.to_string(), onclick: move |_| on_add_folder.call(()), disabled: busy, primary: true }
                        ActionButton { label: t.vpn_restore_defaults.to_string(), onclick: move |_| on_restore_folders.call(()), disabled: busy, primary: false }
                        button {
                            class: if preferences.remove_after_converting { "action-button primary vpn-state-pill on" } else { "action-button vpn-state-pill" },
                            r#type: "button",
                            "data-setting-id": "vpn-remove-after",
                            aria_pressed: if preferences.remove_after_converting { "true" } else { "false" },
                            disabled: busy,
                            onclick: move |_| on_toggle_remove_after.call(!preferences.remove_after_converting),
                            "{t.vpn_remove_after} ~ {remove_state_word}"
                        }
                    }
                },
                div { class: "setting-field",
                    if preferences.scan_directories.is_empty() {
                        p { class: "panel-footnote", "{t.vpn_no_directories}" }
                    } else {
                        div { class: "vpn-directory-list",
                            for dir in preferences.scan_directories.clone() {
                                {
                                    let dir = dir.clone();
                                    let available = dir.is_dir();
                                    rsx! {
                                        div { class: "vpn-directory-row", "data-setting-id": "vpn-directory",
                                            span { class: "vpn-directory-path", dir: "ltr", title: "{dir.display()}", "{dir.display()}" }
                                            span {
                                                class: if available { "status-pill ok" } else { "status-pill muted" },
                                                if available { "\u{2713}" } else { "{t.vpn_missing_dir}" }
                                            }
                                            button {
                                                class: "vpn-action danger",
                                                r#type: "button",
                                                aria_label: t.vpn_delete,
                                                title: t.vpn_delete,
                                                disabled: busy,
                                                onclick: move |_| on_remove_folder.call(dir.clone()),
                                                "{t.vpn_delete}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Island {
                title: t.vpn_remote_sources.to_string(),
                heading_extra: rsx! {
                    div { class: "island-heading-actions",
                        ActionButton { label: t.vpn_add_source.to_string(), onclick: move |_| {
                            add_dialog_error.set(String::new());
                            add_dialog_open.set(true);
                        }, disabled: busy, primary: true }
                        ActionButton { label: t.vpn_refresh_all_sources.to_string(), onclick: move |_| on_refresh_all_sources.call(()), disabled: busy, primary: false }
                    }
                },
                div { class: "setting-field",
                    if preferences.remote_sources.is_empty() {
                        p { class: "panel-footnote", "{t.vpn_no_sources}" }
                    } else {
                        div { class: "vpn-source-list",
                            for source in preferences.remote_sources.clone() {
                                {
                                    let source = source.clone();
                                    let toggle_id = source.id.clone();
                                    let refresh_id = source.id.clone();
                                    let info_source = source.clone();
                                    let remove_id = source.id.clone();
                                    let enabled = source.enabled;
                                    rsx! {
                                        div { class: "vpn-source-row", "data-setting-id": "vpn-source",
                                            div { class: "vpn-source-main",
                                                div { class: "vpn-source-head",
                                                    span { class: "vpn-source-name", "{source.name}" }
                                                    span { class: "status-pill wide {source_status_tone(&source.last_status)}", title: "{source.error}",
                                                        "{source_status_text(&source.last_status, &source.error, &t)}"
                                                    }
                                                    if !source.enabled { span { class: "status-pill muted", "{t.vpn_status_disabled}" } }
                                                }
                                                a { class: "vpn-source-url", href: "{source.url}", target: "_blank", rel: "noreferrer", dir: "ltr", "{source.url}" }
                                            }
                                            // v0.9.1: the action buttons sit BELOW the
                                            // status/url block, laid out horizontally.
                                            div { class: "vpn-source-actions",
                                                button {
                                                    class: "vpn-action",
                                                    r#type: "button",
                                                    disabled: busy,
                                                    onclick: move |_| on_toggle_source.call((toggle_id.clone(), !enabled)),
                                                    if enabled { "{t.vpn_disable}" } else { "{t.vpn_enable}" }
                                                }
                                                if source.enabled {
                                                    button {
                                                        class: "vpn-action",
                                                        r#type: "button",
                                                        disabled: busy,
                                                        onclick: move |_| on_refresh_source.call(refresh_id.clone()),
                                                        "{t.vpn_refresh_source}"
                                                    }
                                                }
                                                button {
                                                    class: "vpn-action",
                                                    r#type: "button",
                                                    disabled: busy,
                                                    onclick: move |_| {
                                                        edit_error.set(String::new());
                                                        edit_name.set(info_source.name.clone());
                                                        edit_url.set(info_source.url.clone());
                                                        info_dialog.set(Some(info_source.clone()));
                                                    },
                                                    "{t.vpn_source_info}"
                                                }
                                                button {
                                                    class: "vpn-action danger",
                                                    r#type: "button",
                                                    aria_label: t.vpn_delete,
                                                    title: t.vpn_delete,
                                                    disabled: busy,
                                                    onclick: move |_| on_remove_source.call(remove_id.clone()),
                                                    "{t.vpn_delete}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if *add_dialog_open.read() {
            Dialog { title: t.vpn_source_dialog_add_title.to_string(), on_close: move |_| add_dialog_open.set(false),
                div { class: "vpn-dialog",
                    label { "{t.vpn_source_name}" }
                    input { class: "vpn-input", value: "{new_source_name}", oninput: move |event| new_source_name.set(event.value()) }
                    label { "{t.vpn_source_url}" }
                    input { class: "vpn-input", dir: "ltr", r#type: "url", value: "{new_source_url}", oninput: move |event| new_source_url.set(event.value()) }
                    if !add_dialog_error.read().is_empty() {
                        div { class: "inline-warning", "{add_dialog_error}" }
                    }
                    div { class: "vpn-dialog-actions",
                        ActionButton { label: t.cancel.to_string(), onclick: move |_| add_dialog_open.set(false), disabled: false, primary: false }
                        ActionButton { label: t.vpn_add_source.to_string(), onclick: move |_| {
                            let url = new_source_url.read().trim().to_string();
                            if !(url.starts_with("http://") || url.starts_with("https://")) {
                                add_dialog_error.set(t.vpn_invalid_url.to_string());
                            } else {
                                on_add_source.call((new_source_name.read().trim().to_string(), url));
                                new_source_name.set(String::new());
                                new_source_url.set(String::new());
                                add_dialog_open.set(false);
                            }
                        }, disabled: false, primary: true }
                    }
                }
            }
        }
        if let Some(source) = info_dialog.read().clone() {
            Dialog { title: t.vpn_source_info.to_string(), on_close: move |_| info_dialog.set(None),
                div { class: "vpn-dialog",
                    SectionLabel { title: t.vpn_source_details.to_string(), status: None }
                    div { class: "vpn-info-grid",
                        KeyValueRow { label: t.vpn_source_status.to_string(), value: source_status_text(&source.last_status, &source.error, &t) }
                        KeyValueRow { label: t.vpn_last_checked.to_string(), value: last_checked_text(source.last_checked, t.vpn_never) }
                        KeyValueRow { label: t.vpn_valid.to_string(), value: t.digits(&source.valid_count.to_string()) }
                        KeyValueRow { label: t.vpn_invalid.to_string(), value: t.digits(&source.invalid_count.to_string()) }
                        KeyValueRow { label: t.vpn_source_enabled_field.to_string(), value: if source.enabled { t.vpn_status_ok.to_string() } else { t.vpn_status_disabled.to_string() } }
                        KeyValueRow { label: t.vpn_source_error_label.to_string(), value: if source.error.is_empty() { "—".to_string() } else { source.error.clone() } }
                    }
                    label { "{t.vpn_source_name}" }
                    input { class: "vpn-input", value: "{edit_name}", oninput: move |event| edit_name.set(event.value()) }
                    label { "{t.vpn_source_url}" }
                    input { class: "vpn-input", dir: "ltr", r#type: "url", value: "{edit_url}", oninput: move |event| edit_url.set(event.value()) }
                    if !edit_error.read().is_empty() {
                        div { class: "inline-warning", "{edit_error}" }
                    }
                    div { class: "vpn-dialog-actions",
                        ActionButton { label: t.cancel.to_string(), onclick: move |_| info_dialog.set(None), disabled: false, primary: false }
                        ActionButton { label: t.save.to_string(), onclick: move |_| {
                            let url = edit_url.read().trim().to_string();
                            if !(url.starts_with("http://") || url.starts_with("https://")) {
                                edit_error.set(t.vpn_invalid_url.to_string());
                            } else {
                                on_edit_source.call((source.id.clone(), edit_name.read().trim().to_string(), url));
                                info_dialog.set(None);
                            }
                        }, disabled: false, primary: true }
                    }
                }
            }
        }
    }
}

/// v0.9.81: the proxy prefixes' three mutations — free helpers, not
/// closures, so every chip's handler mints its own clone and the
/// move-semantics of the rsx! loop stay clean. All three share the one
/// contract: shape the list, mirror the DEFAULT prefix into `proxy_url`,
/// hand the state back for the shell's save path.
fn proxy_prefix_upsert(settings: &Settings, prefix: crate::model::ProxyPrefix) -> Settings {
    let mut next = settings.clone();
    match next
        .proxy_prefixes
        .iter()
        .position(|candidate| candidate.id == prefix.id)
    {
        Some(index) => next.proxy_prefixes[index] = prefix,
        None => next.proxy_prefixes.push(prefix),
    }
    // A first-ever prefix is BORN default (the list's own rule).
    if !next.proxy_prefixes.iter().any(|candidate| candidate.is_default) {
        if let Some(first) = next.proxy_prefixes.first_mut() {
            first.is_default = true;
        }
    }
    next.apply_default_proxy_prefix();
    next
}

/// Make default — `None` when the clicked prefix already wears the
/// highlight (nothing to change, nothing to save).
fn proxy_prefix_make_default(settings: &Settings, prefix_id: &str) -> Option<Settings> {
    let already = settings
        .proxy_prefixes
        .iter()
        .find(|candidate| candidate.is_default)
        .map(|candidate| candidate.id.as_str())
        .unwrap_or_default();
    if already == prefix_id {
        return None;
    }
    let mut next = settings.clone();
    for prefix in &mut next.proxy_prefixes {
        prefix.is_default = prefix.id == prefix_id;
    }
    next.apply_default_proxy_prefix();
    Some(next)
}

/// Delete — a deleted default promotes the first survivor (the list's
/// own rule), and the LAST deletion empties the proxy with it.
fn proxy_prefix_delete(settings: &Settings, prefix_id: &str) -> Settings {
    let mut next = settings.clone();
    next.proxy_prefixes
        .retain(|candidate| candidate.id != prefix_id);
    if next.proxy_prefixes.iter().all(|candidate| !candidate.is_default) {
        if let Some(first) = next.proxy_prefixes.first_mut() {
            first.is_default = true;
        }
    }
    if next.proxy_prefixes.is_empty() {
        next.proxy_url = String::new();
    }
    next.apply_default_proxy_prefix();
    next
}

/// v0.9.82: the edit dialog's shared draft validator — one place composes
/// the dialog's fields into a `ProxyPrefix` (name / icon / host / port /
/// type; an edited row keeps its id and default flag, a new row mints its
/// id). `Err` carries the message the dialog shows under the fields —
/// the same texts the v0.9.81 compose grid used.
fn proxy_prefix_draft_from(
    settings: &Settings,
    t: &Texts,
    editing: &Option<String>,
    name: String,
    icon: String,
    host: String,
    port: String,
    proxy_type: String,
) -> Result<crate::model::ProxyPrefix, &'static str> {
    let name = name.trim().to_string();
    let host = host.trim().to_string();
    let port = port.trim().to_string();
    if name.is_empty() {
        return Err(t.name_required);
    }
    if !valid_host(&host) {
        return Err(t.invalid_host);
    }
    if !port.is_empty() && !port.chars().all(|c| c.is_ascii_digit()) {
        return Err(t.proxy_invalid_port);
    }
    // Duplicate-name guard (an edit keeps its own row out).
    let taken = settings.proxy_prefixes.iter().any(|candidate| {
        Some(candidate.id.as_str()) != editing.as_deref()
            && candidate.name.eq_ignore_ascii_case(&name)
    });
    if taken {
        return Err(t.proxy_prefix_exists);
    }
    let id = editing.clone().unwrap_or_else(|| {
        format!(
            "px{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|stamp| stamp.as_millis())
                .unwrap_or_default()
        )
    });
    let was_default = settings
        .proxy_prefixes
        .iter()
        .find(|candidate| candidate.id == id)
        .map(|candidate| candidate.is_default)
        .unwrap_or(false);
    Ok(crate::model::ProxyPrefix {
        id,
        name,
        icon,
        host,
        port,
        proxy_type,
        is_default: was_default,
    })
}

/// v0.9.82: the dialog's make-default — the draft SAVES and the row takes
/// the default flag in one atomic write, composed over the two existing
/// mutations (upsert, then the exclusive flip; `None` — already the
/// default — keeps the upsert's own result).
fn proxy_prefix_save_default(settings: &Settings, prefix: crate::model::ProxyPrefix) -> Settings {
    let prefix_id = prefix.id.clone();
    let upserted = proxy_prefix_upsert(settings, prefix);
    proxy_prefix_make_default(&upserted, &prefix_id).unwrap_or(upserted)
}

/// v0.9.1→v0.9.82: the NetScope proxy island — the SAVED-PREFIX system.
/// The old hostname/port/type compose grid is retired; one "Add prefix"
/// button opens a dialog that composes the proxy (hostname + port + type)
/// and saves it under a custom NAME and ICON. The saved chips sit BELOW
/// the speed-test dropdown; a CLICK opens the prefix's own edit dialog
/// (make default / delete ride its action row) and the DEFAULT chip
/// wears the highlight — its endpoint is mirrored into `proxy_url`,
/// which the dashboard's NetScope-proxy rows, the monitoring-test client
/// and the speed-test proxy all read.
#[component]
fn ProxyIsland(settings: Settings, t: Texts, on_save: EventHandler<Settings>) -> Element {
    // The prefix dialog's draft state (editing_id None = adding a prefix).
    let mut dialog_open = use_signal(|| false);
    let mut editing_id = use_signal(|| None::<String>);
    let mut draft_name = use_signal(String::new);
    let mut draft_icon = use_signal(|| crate::model::PREFIX_ICONS[0].to_string());
    let mut draft_host = use_signal(String::new);
    let mut draft_port = use_signal(String::new);
    let mut draft_type = use_signal(|| "http".to_string());
    let mut draft_error = use_signal(String::new);
    let dialog_open_now = *dialog_open.read();
    let editing_now = editing_id.read().clone();
    // v0.9.82: the row the dialog edits (None while adding) — the
    // make-default / delete pair's own target and its default state.
    let editing_prefix = settings
        .proxy_prefixes
        .iter()
        .find(|prefix| editing_now.as_deref() == Some(prefix.id.as_str()))
        .cloned();

    let speed_proxy_settings = settings.clone();
    let speed_proxy_options: Vec<(String, String)> = vec![
        ("off".to_string(), t.opt_speed_proxy_off.to_string()),
        ("failed".to_string(), t.opt_speed_proxy_failed.to_string()),
        (
            "everything".to_string(),
            t.opt_speed_proxy_everything.to_string(),
        ),
    ];
    // The icon picker rides the app's shared PREFIX_ICONS set (the same
    // glyph row the NPV passphrase editor uses).
    let draft_icon_row: Vec<(String, bool)> = crate::model::PREFIX_ICONS
        .iter()
        .map(|glyph| {
            let picked = draft_icon.read().eq(glyph);
            (glyph.to_string(), picked)
        })
        .collect();

    // Opening the add dialog: a clean draft, no editing target.
    let open_add = move |_: MouseEvent| {
        draft_error.set(String::new());
        draft_name.set(String::new());
        draft_icon.set(crate::model::PREFIX_ICONS[0].to_string());
        draft_host.set(String::new());
        draft_port.set(String::new());
        draft_type.set("http".to_string());
        editing_id.set(None);
        dialog_open.set(true);
    };
    // Opening the edit dialog: the draft seeds from the saved prefix.
    let mut open_edit = move |prefix: crate::model::ProxyPrefix| {
        draft_error.set(String::new());
        draft_name.set(prefix.name.clone());
        draft_icon.set(prefix.icon.clone());
        draft_host.set(prefix.host.clone());
        draft_port.set(prefix.port.clone());
        draft_type.set(prefix.proxy_type.clone());
        editing_id.set(Some(prefix.id));
        dialog_open.set(true);
    };

    // The dialog's Save: validate the draft through the shared helper,
    // then add or update the row (which composes `proxy_url`).
    let save_draft = {
        let t = t;
        let on_save = on_save;
        let settings = settings.clone();
        let mut dialog_open = dialog_open;
        let mut editing_id = editing_id;
        let mut draft_name = draft_name;
        let mut draft_host = draft_host;
        let mut draft_port = draft_port;
        let draft_icon = draft_icon;
        let draft_type = draft_type;
        let mut draft_error = draft_error;
        move |_: MouseEvent| {
            let editing = editing_id.read().clone();
            let name = draft_name.read().clone();
            let icon = draft_icon.read().clone();
            let host = draft_host.read().clone();
            let port = draft_port.read().clone();
            let proxy_type = draft_type.read().clone();
            match proxy_prefix_draft_from(
                &settings, &t, &editing, name, icon, host, port, proxy_type,
            ) {
                Ok(prefix) => {
                    on_save.call(proxy_prefix_upsert(&settings, prefix));
                    draft_name.set(String::new());
                    draft_host.set(String::new());
                    draft_port.set(String::new());
                    draft_error.set(String::new());
                    editing_id.set(None);
                    dialog_open.set(false);
                }
                Err(message) => draft_error.set(message.to_string()),
            }
        }
    };

    // v0.9.82: the edit dialog's «پیش‌فرض کردن» — the draft SAVES and the
    // row takes the default flag in one write (the old right-click menu's
    // make-default, now inside the dialog the chip's click opened).
    let make_default_draft = {
        let t = t;
        let on_save = on_save;
        let settings = settings.clone();
        let mut dialog_open = dialog_open;
        let mut editing_id = editing_id;
        let mut draft_name = draft_name;
        let mut draft_host = draft_host;
        let mut draft_port = draft_port;
        let draft_icon = draft_icon;
        let draft_type = draft_type;
        let mut draft_error = draft_error;
        move |_: MouseEvent| {
            let editing = editing_id.read().clone();
            let name = draft_name.read().clone();
            let icon = draft_icon.read().clone();
            let host = draft_host.read().clone();
            let port = draft_port.read().clone();
            let proxy_type = draft_type.read().clone();
            match proxy_prefix_draft_from(
                &settings, &t, &editing, name, icon, host, port, proxy_type,
            ) {
                Ok(prefix) => {
                    on_save.call(proxy_prefix_save_default(&settings, prefix));
                    draft_name.set(String::new());
                    draft_host.set(String::new());
                    draft_port.set(String::new());
                    draft_error.set(String::new());
                    editing_id.set(None);
                    dialog_open.set(false);
                }
                Err(message) => draft_error.set(message.to_string()),
            }
        }
    };

    // v0.9.82: the edit dialog's «حذف» — the SAVED row goes (the draft is
    // the discard), the dialog closes with it.
    let delete_draft = {
        let on_save = on_save;
        let settings = settings.clone();
        let mut dialog_open = dialog_open;
        let mut editing_id = editing_id;
        let mut draft_name = draft_name;
        let mut draft_host = draft_host;
        let mut draft_port = draft_port;
        let mut draft_error = draft_error;
        move |_: MouseEvent| {
            if let Some(id) = editing_id.read().clone() {
                on_save.call(proxy_prefix_delete(&settings, &id));
            }
            draft_name.set(String::new());
            draft_host.set(String::new());
            draft_port.set(String::new());
            draft_error.set(String::new());
            editing_id.set(None);
            dialog_open.set(false);
        }
    };

    // The header's state pill — "use proxy for monitoring tests" rides the
    // same toggle value, repainted as a one-word on/off suffix.
    let use_proxy_pill = settings.clone();
    let speed_proxy_select_settings = speed_proxy_settings.clone();
    let proxy_state_word = if settings.use_proxy_for_tests {
        t.state_on
    } else {
        t.state_off
    };
    let dialog_title = if editing_now.is_some() {
        t.proxy_edit_prefix.to_string()
    } else {
        t.add_prefix.to_string()
    };

    rsx! {
        Island {
            title: t.proxy_island.to_string(),
            class: Some("proxy-island".to_string()),
            heading_extra: rsx! {
                div { class: "island-heading-actions",
                    // v0.9.82: the pill wears the action-button paint —
                    // the primary fill while on (the "Add source" twin),
                    // the plain look while off (the "Refresh all enabled"
                    // twin), the state word after the tilde.
                    button {
                        class: if settings.use_proxy_for_tests { "action-button primary vpn-state-pill on" } else { "action-button vpn-state-pill" },
                        r#type: "button",
                        "data-setting-id": "use-proxy",
                        aria_pressed: if settings.use_proxy_for_tests { "true" } else { "false" },
                        onclick: move |_| {
                            let mut next = use_proxy_pill.clone();
                            next.use_proxy_for_tests = !next.use_proxy_for_tests;
                            on_save.call(next);
                        },
                        "{t.use_proxy_tests} ~ {proxy_state_word}"
                    }
                    ActionButton { label: t.add_prefix.to_string(), onclick: open_add, disabled: false, primary: true }
                }
            },
            // v0.9.82: the speed-test proxy mode select owns the island's
            // field seat; the saved-prefix chips sit BELOW the dropdown (a
            // field report: «پریفیکس هارو هم بذار زیر دراپ دون قشنگ تره»).
            div { class: "setting-field", "data-setting-id": "speedtest-proxy", label { "{t.speedtest_proxy_label}" }
                SakuraSelect { aria_label: "Speed test proxy mode".to_string(), value: settings.speedtest_proxy_mode.clone(), options: speed_proxy_options, disabled: false, onchange: move |value| {
                    let mut next = speed_proxy_select_settings.clone();
                    next.speedtest_proxy_mode = value;
                    on_save.call(next);
                } }
            }
            // v0.9.82: the chips — one per saved prefix, the default one
            // highlighted; a CLICK opens the prefix's own edit dialog (the
            // v0.9.81 right-click menu retired).
            if settings.proxy_prefixes.is_empty() {
                p { class: "panel-footnote", "{t.proxy_no_prefixes}" }
            } else {
                div { class: "proxy-prefix-chips",
                    for prefix in settings.proxy_prefixes.clone() {
                        {
                            let chip_prefix = prefix.clone();
                            let edit_target = prefix.clone();
                            rsx! {
                                div {
                                    class: if prefix.is_default { "proxy-chip default" } else { "proxy-chip" },
                                    "data-setting-id": "proxy-chip",
                                    role: "button",
                                    onclick: move |_| open_edit(edit_target.clone()),
                                    span { class: "proxy-chip-icon", "{chip_prefix.icon}" }
                                    span { class: "proxy-chip-name", "{chip_prefix.name}" }
                                }
                            }
                        }
                    }
                }
            }
        }
        // v0.9.81: the add/edit dialog — name, icon, then the compose trio
        // the old grid owned (hostname, port, type).
        if dialog_open_now {
            Dialog { title: dialog_title, on_close: move |_| dialog_open.set(false),
                div { class: "vpn-dialog",
                    label { "{t.proxy_prefix_name_label}" }
                    input { class: "vpn-input", value: "{draft_name}", oninput: move |event| draft_name.set(event.value()) }
                    label { "{t.proxy_icon_label}" }
                    div { class: "prefix-icon-row",
                        for (glyph_value, picked) in draft_icon_row {
                            button {
                                class: if picked { "prefix-icon-pick picked" } else { "prefix-icon-pick" },
                                r#type: "button",
                                aria_label: glyph_value.clone(),
                                aria_pressed: if picked { "true" } else { "false" },
                                title: glyph_value.clone(),
                                onclick: move |_| draft_icon.set(glyph_value.clone()),
                                "{glyph_value}"
                            }
                        }
                    }
                    label { "{t.proxy_host_label}" }
                    input { class: "vpn-input", dir: "ltr", r#type: "text", placeholder: "127.0.0.1", value: "{draft_host}", oninput: move |event| draft_host.set(event.value()) }
                    label { "{t.proxy_port_label}" }
                    input { class: "vpn-input", dir: "ltr", r#type: "text", inputmode: "numeric", placeholder: "2080", value: "{draft_port}", oninput: move |event| draft_port.set(event.value()) }
                    label { "{t.proxy_type_label}" }
                    SakuraSelect {
                        aria_label: t.proxy_type_label.to_string(),
                        value: draft_type.read().clone(),
                        options: vec![
                            ("http".to_string(), "HTTP".to_string()),
                            ("https".to_string(), "HTTPS".to_string()),
                            ("socks5".to_string(), "SOCKS5".to_string()),
                            ("socks4".to_string(), "SOCKS4".to_string()),
                        ],
                        disabled: false,
                        onchange: move |value| draft_type.set(value),
                    }
                    if !draft_error.read().is_empty() {
                        div { class: "inline-warning", "{draft_error}" }
                    }
                    div { class: "vpn-dialog-actions",
                        // v0.9.82: editing an existing row rides the pair the
                        // right-click menu owned on the action row's FAR END
                        // (the report: «اونجا دکمه ی make defult و delte
                        // باشه»); cancel/save keep the end seat.
                        if let Some(editing_row) = editing_prefix.clone() {
                            div { class: "vpn-dialog-editing-actions",
                                if !editing_row.is_default {
                                    ActionButton { label: t.proxy_make_default.to_string(), onclick: make_default_draft, disabled: false, primary: false }
                                }
                                button {
                                    class: "action-button danger",
                                    r#type: "button",
                                    onclick: delete_draft,
                                    "{t.vpn_delete}"
                                }
                            }
                        }
                        ActionButton { label: t.cancel.to_string(), onclick: move |_| dialog_open.set(false), disabled: false, primary: false }
                        ActionButton { label: t.save.to_string(), onclick: save_draft, disabled: false, primary: true }
                    }
                }
            }
        }
    }
}

#[component]
fn AppearanceSettings(
    settings: Settings,
    t: Texts,
    on_save: EventHandler<Settings>,
    /// v0.9.78: opens the Sound customize page — the report's own flow
    /// («زییر دکمه ی پخش نمونه یدونه دکمه دیگه بزار به اسم کاستومایز صدا
    /// یدونه صفحه ی دیگه باز میکنه»).
    on_customize_sound: EventHandler<()>,
) -> Element {
    let theme_list = themes();
    let theme_options: Vec<(String, String)> = theme_list
        .iter()
        .map(|theme| (theme.slug.to_string(), t.theme_name(theme.name).to_string()))
        .collect();
    // v0.4.3: three appearance modes — dark, light, and system, which follows
    // the desktop's own colour scheme (re-checked while the app runs).
    let appearance_options: Vec<(String, String)> = vec![
        ("dark".to_string(), t.opt_dark.to_string()),
        ("light".to_string(), t.opt_light.to_string()),
        ("system".to_string(), t.opt_system.to_string()),
    ];
    let language_options: Vec<(String, String)> = vec![
        (
            "en".to_string(),
            crate::i18n::Language::En.native_name().to_string(),
        ),
        (
            "fa".to_string(),
            crate::i18n::Language::Fa.native_name().to_string(),
        ),
    ];
    let density_options: Vec<(String, String)> = vec![
        ("compact".to_string(), t.opt_compact.to_string()),
        ("normal".to_string(), t.opt_normal.to_string()),
        ("comfortable".to_string(), t.opt_comfortable.to_string()),
    ];
    // v0.9.45→v0.9.51: the window-control family picker (a field
    // report: "in control style three modes — normal / classic /
    // traffic light — the material restyles each"). Three families ride
    // the one persisted field: "normal" — the sakura ✿, the unchanged
    // default look —, "classic" — the Windows-style caption family —
    // and "traffic" — the macOS traffic-light family. The buttons'
    // GEOMETRY never changes with the family (the field report's
    // explicit guards): identical 21px hit targets, 8px gaps and dock
    // box in all three (see the .style-* blocks in main.css); the
    // MATERIAL repaints whichever family is active.
    let control_style_options: Vec<(String, String)> = vec![
        ("normal".to_string(), t.opt_control_normal.to_string()),
        ("classic".to_string(), t.opt_control_classic.to_string()),
        ("traffic".to_string(), t.opt_control_traffic.to_string()),
    ];
    // v0.9.49: the MATERIAL STYLE picker — the third member of the Theme &
    // surfaces island's select family, right after the appearance mode: the
    // physical character of the surfaces (Default — the historical opaque
    // Sakura surfaces / Aero — translucent theme-tinted glass / Aqua — glossy
    // polished enamel). Exactly three options, the existing SakuraSelect
    // conventions, and the SAME save path as every other setting — picking
    // one applies and persists immediately, theme and appearance untouched.
    let material_options: Vec<(String, String)> = vec![
        ("default".to_string(), t.opt_material_default.to_string()),
        ("aero".to_string(), t.opt_material_aero.to_string()),
        ("aqua".to_string(), t.opt_material_aqua.to_string()),
    ];
    // v0.9.4: the font-family selector is gone — the font size slider below
    // is the only typography size control; the saved font_family value keeps
    // applying (the bundled Vazirmatn stays the default when present).
    // v0.9.34: the Window & title bar and Animations islands are GONE — the
    // window chrome is always the built-in borderless Sakura design (no
    // native-title or built-in toggles, no animation level / reduced-motion
    // rows), and the window-control icon-set / order selectors stayed gone
    // with it — but v0.9.45 brings the SKIN picker back as a lone row in
    // Theme & surfaces above (flower/mac): the sakura niche's three
    // blossoms (red, yellow, green — always that order) remain the one
    // window-control geometry; only the paint swaps. v0.9.46: the Animations
    // island returns as its own island below Typography (a field report:
    // "bring the animations section back,
    // with options to reduce the animations or turn them off") — the
    // level select and the reduced-motion toggle ride their own
    // persisted fields again, joined by the two new blossom switches.
    // v0.9.48: the ladder is RE-CUT (a field report) — full / half /
    // minimum / off — and the v0.9.46 master rain gate became the TWO
    // per-surface waterfall switches (the sidebar's and the content
    // panel's, separately togglable). Every rung is a PRESET WRITER:
    // picking one also writes the per-surface toggles so the select and
    // the toggles never tell two different stories.
    let animation_options: Vec<(String, String)> = vec![
        ("full".to_string(), t.opt_anim_full.to_string()),
        ("half".to_string(), t.opt_anim_half.to_string()),
        ("minimum".to_string(), t.opt_anim_minimum.to_string()),
        ("off".to_string(), t.opt_anim_off.to_string()),
    ];
    let ui_scale_label = format!(
        "{} · {}",
        t.ui_scale_label,
        t.percent((settings.ui_scale * 100.0) as f64)
    );
    let line_height_label = format!(
        "{} · {}",
        t.line_height_label,
        t.digits(format!("{:.2}", settings.line_height))
    );
    // v0.9.4: the font size rides a slider; the live value rides the label.
    let font_size_label = format!(
        "{} · {} {}",
        t.font_size_label,
        t.num(settings.font_size),
        t.unit_px
    );

    let theme_settings = settings.clone();
    let appearance_settings = settings.clone();
    let control_style_settings = settings.clone();
    // v0.9.49: the material picker's own save clone.
    let material_settings = settings.clone();

    // v0.9.46: the Animations island's own save clones.
    // v0.9.48: the two per-surface waterfall rows replace the retired
    // master rain gate.
    let animation_level_settings = settings.clone();
    let reduced_motion_settings = settings.clone();
    let sidebar_waterfall_settings = settings.clone();
    let content_waterfall_settings = settings.clone();
    // v0.9.54: the waterfall ANIMATION family picker's own options and
    // save clone (the physics settings clone retired with the v0.9.53
    // switch — a field report: "remove the physics from it, both in the
    // settings and in the code").
    let waterfall_animation_options: Vec<(String, String)> = vec![
        ("flower".to_string(), t.opt_waterfall_flower.to_string()),
        ("bubble".to_string(), t.opt_waterfall_bubble.to_string()),
        ("blink".to_string(), t.opt_waterfall_blink.to_string()),
        // v0.9.97: the two weathers (the field report) — the Rain and
        // the Snow; v0.9.100: both fly the shared three-mood sky, and
        // the retired v0.9.98 Cats family left the picker (a stored
        // "cats" choice folds back onto the blossoms through
        // `WaterfallKind::from_str`).
        ("rain".to_string(), t.opt_waterfall_rain.to_string()),
        ("snow".to_string(), t.opt_waterfall_snow.to_string()),
    ];
    let waterfall_animation_settings = settings.clone();

    let scale_settings = settings.clone();
    let density_settings = settings.clone();
    let font_size_settings = settings.clone();
    let line_height_settings = settings.clone();

    let language_settings = settings.clone();

    // v0.9.77: the Sound island's own handler clones. v0.9.79: the
    // sample button and the missing-player note are gone (the report:
    // «چیزایی که حالت توضیح دارن رو بهتره نزاری») — the customize page's
    // per-event previews cover tuning by ear, and a silent desktop is
    // simply silent.
    let sound_volume_settings = settings.clone();
    let sound_click_settings = settings.clone();
    let sound_completion_settings = settings.clone();
    let sound_notify_settings = settings.clone();

    rsx! {
        // v0.5.3: no "visual preferences apply across every page" banner —
        // the settings speak for themselves.
        // v0.9.55: the island ORDER is re-cut (a field report: "swap the
        // animation island's place with the font & language one"):
        // Theme & surfaces → Animations → Font & language. And inside
        // EVERY island the control order is now one rhythm the field
        // report re-confirmed — DROPDOWNS first, then SLIDERS, then
        // BUTTONS/TOGGLES (the old buttons-first rhythm is retired).
        // v0.9.80: the grid carries `personalization-grid` — the four
        // islands stretch to PERFECTLY equal cards (the tallest island's
        // height; see the CSS rule).
        div { class: "settings-card-grid personalization-grid",
            Island { title: t.theme_surfaces.to_string(),
                div { class: "setting-field", "data-setting-id": "theme", label { "{t.theme_label}" }
                    SakuraSelect { aria_label: "Theme".to_string(), value: settings.theme.clone(), options: theme_options, disabled: false, onchange: move |value| { let mut next = theme_settings.clone(); next.theme = value; on_save.call(next); } }
                }
                div { class: "setting-field", "data-setting-id": "mode", label { "{t.mode_label}" }
                    SakuraSelect { aria_label: "Appearance mode".to_string(), value: settings.appearance.clone(), options: appearance_options, disabled: false, onchange: move |value| { let mut next = appearance_settings.clone(); next.appearance = value; on_save.call(next); } }
                }
                // v0.9.49: the Material Style select — the material says
                // what the surfaces are made of (Default: the historical
                // opaque Sakura surfaces / Aero: translucent theme-tinted
                // glass / Aqua: glossy polished enamel). v0.9.54: the
                // shared Transparency slider retired with its setting —
                // Aero and Aqua fly the FIXED 50% now (the engine's own
                // MATERIAL_TRANSPARENCY_PERCENT), so the picker stands
                // alone. v0.9.55: picking a material was a PRESET WRITER
                // restyling the waterfall and window-control families too
                // — v0.9.80 RETIRED that coupling (a field report: «الان
                // تغیر متریال باعث تغیر چندتا تنظیمات دیگه میشه … دیگه
                // تنظیمات دیگه رو عوض نکنه»): the choice writes the
                // material ALONE, the other dials keep the user's own.
                div { class: "setting-field", "data-setting-id": "material-style", label { "{t.material_style_label}" }
                    SakuraSelect { aria_label: "Material style".to_string(), value: settings.material_style.clone(), options: material_options, disabled: false, onchange: move |value: String| { let mut next = material_settings.clone(); next.apply_material_preset(&value); on_save.call(next); } }
                }
                // v0.9.55: the UI DENSITY row and the UI-SCALE slider
                // moved to the Font & language island below (a field
                // report: "take the UI density and the interface scale
                // into the font & language island") — this island is
                // the pure material surface family now: four dropdowns,
                // nothing else.
                // v0.9.45: the titlebar-button skin picker (flower/mac) —
                // the look swaps live, the buttons' geometry never does.
                div { class: "setting-field", "data-setting-id": "window-control-style", label { "{t.control_style_label}" }
                    SakuraSelect { aria_label: "Window control style".to_string(), value: settings.window_control_style.clone(), options: control_style_options, disabled: false, onchange: move |value| { let mut next=control_style_settings.clone(); next.window_control_style=value; on_save.call(next); } }
                }
            }
            // v0.9.46: the ANIMATIONS island — BACK as its own island (a
            // field report: "bring the animations section back to
            // Settings, with options like reducing the animations or
            // turning them off"). v0.9.48 re-cuts it (a field report:
            // the ladder is full / half / minimum / off, the waterfall is
            // per-surface, and reduce-motion governs the UI
            // micro-animations alone). v0.9.55: the island moved ABOVE
            // the Font & language island (a field report: "swap the
            // animation island's place with the font & language one")
            // and its control order joins the one island-wide rhythm —
            // DROPDOWNS first (the ladder select, then the waterfall
            // family picker), then the toggle rows.
            Island { title: t.animation_label.to_string(),
                div { class: "setting-field", "data-setting-id": "animation-level", label { "{t.animation_level_label}" }
                    // v0.9.48: every rung is a preset writer — the select
                    // carries the level AND syncs the per-surface toggles:
                    // full → both waterfalls on, half → only the sidebar's,
                    // minimum / off → both off.
                    SakuraSelect { aria_label: "Animation level".to_string(), value: settings.animation_level.clone(), options: animation_options, disabled: false, onchange: move |value: String| {
                        let mut next = animation_level_settings.clone();
                        next.animation_level = value.clone();
                        match value.as_str() {
                            "full" => {
                                next.sidebar_waterfall = true;
                                next.content_waterfall = true;
                            }
                            "half" => {
                                next.sidebar_waterfall = true;
                                next.content_waterfall = false;
                            }
                            _ => {
                                next.sidebar_waterfall = false;
                                next.content_waterfall = false;
                            }
                        }
                        on_save.call(next);
                    } }
                }
                // v0.9.54: the WATERFALL ANIMATION picker — which family
                // BOTH waterfall surfaces fly (a field report: "put a
                // dropdown for the waterfall animations to choose between
                // different animations — one flower, the current one; one
                // bubble, bubbles rising from the bottom of the screen to
                // the top; and one blink, things like stars and meteors
                // lighting up and going out at random places across the
                // screen, randomly"). Flower is the historical
                // falling-blossom waterfall; picking another family
                // re-cuts the live waterfalls at once. v0.9.55: the picker
                // stands BESIDE the ladder select at the head of the
                // island — dropdowns before toggles, the field report's
                // island-wide order.
                div { class: "setting-field", "data-setting-id": "waterfall-animation", label { "{t.waterfall_animation_label}" }
                    SakuraSelect { aria_label: "Background animation".to_string(), value: settings.waterfall_animation.clone(), options: waterfall_animation_options, disabled: false, onchange: move |value| { let mut next = waterfall_animation_settings.clone(); next.waterfall_animation = value; on_save.call(next); } }
                }
                ToggleSetting { id: Some("reduced-motion".to_string()), title: t.reduced_motion, detail: t.reduced_motion_detail, checked: settings.reduced_motion, onchange: move |value| { let mut next=reduced_motion_settings.clone(); next.reduced_motion=value; on_save.call(next); } }
                ToggleSetting { id: Some("sidebar-waterfall".to_string()), title: t.sidebar_waterfall_label, detail: t.sidebar_waterfall_detail, checked: settings.sidebar_waterfall, onchange: move |value| {
                    let mut next = sidebar_waterfall_settings.clone();
                    next.sidebar_waterfall = value;
                    // v0.9.48: the OFF rung is a hard master gate, so a
                    // waterfall turned back on while everything is off
                    // lifts the ladder to MINIMUM first — the gate opens,
                    // the UI animations return, and the toggle always
                    // does exactly what it says.
                    if value && next.animation_level == "off" {
                        next.animation_level = "minimum".into();
                    }
                    on_save.call(next);
                } }
                ToggleSetting { id: Some("content-waterfall".to_string()), title: t.content_waterfall_label, detail: t.content_waterfall_detail, checked: settings.content_waterfall, onchange: move |value| {
                    let mut next = content_waterfall_settings.clone();
                    next.content_waterfall = value;
                    if value && next.animation_level == "off" {
                        next.animation_level = "minimum".into();
                    }
                    on_save.call(next);
                } }
            }
            // v0.9.34: the Window & title bar island (native vs built-in
            // toggles) and the old Animations placement are retired — the
            // chrome is always the built-in borderless Sakura design.
            // v0.9.55: the FONT & LANGUAGE island (its Persian title
            // always said "فونت و زبان"; the English title now matches,
            // "Font & language") sits AFTER the Animations island (a
            // field report swap) and owns the reading-and-layout dials
            // the field report moved here: the language selector, the
            // UI DENSITY dropdown and the UI-SCALE slider arrived from
            // Theme & surfaces, joining the font-size and line-height
            // sliders — the one island-wide rhythm: dropdowns first,
            // then sliders.
            Island { title: t.typography.to_string(),
                // v0.3.5: the UI language lives right under the font settings;
                // Persian flips the whole interface to RTL.
                div { class: "setting-field", "data-setting-id": "language", label { "{t.language_label}" }
                    SakuraSelect { aria_label: "Language".to_string(), value: settings.language.clone(), options: language_options, disabled: false, onchange: move |value| { let mut next = language_settings.clone(); next.language = value; on_save.call(next); } }
                }
                // v0.9.55: the UI DENSITY dropdown moved here from Theme &
                // surfaces (a field report) — reading density belongs
                // with the reading dials.
                div { class: "setting-field", "data-setting-id": "density", label { "{t.density_label}" }
                    SakuraSelect { aria_label: "UI density".to_string(), value: settings.ui_density.clone(), options: density_options, disabled: false, onchange: move |value| { let mut next=density_settings.clone(); next.ui_density=value; on_save.call(next); } }
                }
                // v0.9.4: the font-family selector is gone; the font size is a
                // slider whose live value rides its label.
                div { class: "setting-field range-field", "data-setting-id": "font-size",
                    label { "{font_size_label}" }
                    input { onkeydown: move |event| event.stop_propagation(),
                        class: "range-input", r#type: "range", min: "11", max: "20", step: "1",
                        value: "{settings.font_size}",
                        oninput: move |event| { if let Ok(value)=event.value().parse::<u8>() { let mut next=font_size_settings.clone(); next.font_size=value; on_save.call(next); } }
                    }
                }
                div { class: "setting-field range-field", "data-setting-id": "line-height",
                    label { "{line_height_label}" }
                    input { onkeydown: move |event| event.stop_propagation(),
                        class: "range-input", r#type: "range", min: "1.20", max: "1.80", step: "0.05",
                        value: "{settings.line_height:.2}",
                        oninput: move |event| { if let Ok(value)=event.value().parse::<f32>() { let mut next=line_height_settings.clone(); next.line_height=value; on_save.call(next); } }
                    }
                }
                // v0.9.55: the UI-SCALE slider moved here from Theme &
                // surfaces (a field report: "take the UI density and the
                // interface scale into the font & language island") — it
                // closes the island as the last slider, per the
                // dropdowns-then-sliders rhythm.
                div { class: "setting-field range-field",
                    label { "{ui_scale_label}" }
                    input { onkeydown: move |event| event.stop_propagation(),
                        class: "range-input", r#type: "range", min: "80", max: "140", step: "5",
                        value: "{(settings.ui_scale * 100.0).round() as u16}",
                        oninput: move |event| { if let Ok(value)=event.value().parse::<f32>() { let mut next=scale_settings.clone(); next.ui_scale=value/100.0; on_save.call(next); } }
                    }
                }
            }
            // v0.9.77: the SOUND island — the app's event sounds speak
            // through the system's own freedesktop sound theme
            // (canberra-gtk-play), never through bundled audio. One
            // master volume slider, the report's own three rows (the
            // click family's switch, the task-finished family's switch,
            // the notify-send bridge) and the customize button. v0.9.79:
            // the sample button under them is GONE and the toggles are
            // clean one-liners — no detail copy anywhere. The island
            // rhythm is slider → toggles → button.
            Island { title: t.sound_island.to_string(),
                SliderSetting { id: Some("sound-volume".to_string()),
                    title: t.sound_volume_label, unit: t.sound_volume_unit, t,
                    value: settings.sound_volume_percent, min: 0, max: 100, step: 5,
                    onchange: move |value| {
                        let mut next = sound_volume_settings.clone();
                        next.sound_volume_percent = value;
                        on_save.call(next);
                    }
                }
                ToggleSetting { id: Some("sound-clicks".to_string()),
                    title: t.sound_click_label, detail: "",
                    checked: settings.sound_click_enabled,
                    onchange: move |value| {
                        let mut next = sound_click_settings.clone();
                        next.sound_click_enabled = value;
                        on_save.call(next);
                    }
                }
                ToggleSetting { id: Some("sound-completions".to_string()),
                    title: t.sound_completion_label, detail: "",
                    checked: settings.sound_completion_enabled,
                    onchange: move |value| {
                        let mut next = sound_completion_settings.clone();
                        next.sound_completion_enabled = value;
                        on_save.call(next);
                    }
                }
                ToggleSetting { id: Some("sound-notify".to_string()),
                    title: t.sound_notify_label, detail: "",
                    checked: settings.sound_notify_enabled,
                    onchange: move |value| {
                        let mut next = sound_notify_settings.clone();
                        next.sound_notify_enabled = value;
                        on_save.call(next);
                    }
                }
                // v0.9.78: the CUSTOMIZE button — the Sound island's last
                // row. v0.9.79: the sample button that rode above it is
                // gone; this is now the island's single action. It opens
                // the per-event sound + volume page.
                div { class: "setting-field", "data-setting-id": "sound-customize",
                    button { class: "action-button", r#type: "button",
                        onclick: move |_| on_customize_sound.call(()),
                        "{t.sound_customize_button}"
                    }
                }
            }
        }
    }
}

/// v0.9.78: the SOUND CUSTOMIZE page — one page, opened by the Sound
/// island's «کاستومایز صدا» button, where every event carries its own
/// volume («از اینجا میشه صدا انتخواب کرد برای هر بخش مثلا صدا برای
/// نوتفیکیشن یا صدا برای کلیک … توی همین صفحه هم میشه جدا جدا تنظیم
/// کرد volium هر صدایی رو»).
///
/// v0.9.79 (the report's restyle): the catalog dropdown left the page
/// («اون صداهای موجود از تم سیستم هم پاکش کن») for a one-word
/// «کاستوم» per event, the head bar carried the one-word «برگشت» /
/// «پیش‌فرض» buttons OPPOSITE the left-pinned title, Esc returned to
/// the settings tabs, and the rows flowed TWO PER ROW while wide.
///
/// v0.9.80: the catalog dropdown is BACK (the report: «از حذف اون
/// دراپ دون که باهاش میشد صدا انتخواب کرد از soundtheme ناراحت شدن
/// اونم برشگردون به اضافه ی چیزایی که الان داریم») — ALONGSIDE the
/// «کاستوم» picker, not instead of it: every row carries its theme
/// dropdown AND its custom-file button. A picked theme name lands in
/// the same `sound_event_sounds` map a custom path rides, so picking a
/// theme sound after a custom file simply rebinds the event to the
/// theme (the absolute path is overwritten; the custom chip leaves
/// with it). No intro, no counts, no hints.
#[component]
pub fn SoundCustomizePage(
    settings: Settings,
    t: Texts,
    on_save: EventHandler<Settings>,
    on_close: EventHandler<()>,
) -> Element {
    // Re-scan the system themes when the page mounts so the engine's
    // fallback chain stays fresh for a theme installed after startup.
    use_hook(|| crate::services::sound::refresh_sound_catalog());
    // v0.9.80: the catalog options every row's theme dropdown shares.
    let entries = crate::services::sound::catalog_snapshot();
    let options: Vec<(String, String)> = entries
        .iter()
        .map(|entry| (entry.name.clone(), entry.name.clone()))
        .collect();
    let reset_settings = settings.clone();
    let on_reset = move || {
        // «پیش‌فرض»: both per-event maps clear — every custom file and
        // every per-event volume goes back to the shipped defaults.
        let mut next = reset_settings.clone();
        next.sound_event_sounds.clear();
        next.sound_event_volumes.clear();
        on_save.call(next);
    };
    rsx! {
        div { class: "page-stack sound-customize-page",
            Island { title: t.sound_customize_button.to_string(),
                heading_extra: rsx! {
                    div { class: "sound-customize-actions",
                        button { class: "action-button", r#type: "button",
                            onclick: move |_| on_close.call(()),
                            "{t.sound_customize_back}"
                        }
                        button { class: "action-button", r#type: "button",
                            onclick: move |_| on_reset(),
                            "{t.sound_customize_reset}"
                        }
                    }
                },
                div { class: "sound-event-grid",
                    for event in crate::services::sound::ALL_EVENTS {
                        SoundEventRow {
                            event,
                            settings: settings.clone(),
                            options: options.clone(),
                            t,
                            on_save,
                        }
                    }
                }
            }
        }
    }
}

/// v0.9.79 → v0.9.80: one customize row — the event's name, the
/// optional custom-file chip, the preview button, the theme-catalog
/// dropdown (v0.9.80: BACK beside the custom button), the «کاستوم»
/// file picker, and the event's own volume slider on top of the master.
#[component]
fn SoundEventRow(
    event: crate::services::sound::SoundEvent,
    settings: Settings,
    options: Vec<(String, String)>,
    t: Texts,
    on_save: EventHandler<Settings>,
) -> Element {
    let key = event.event_key();
    let custom_name = crate::services::sound::custom_file_binding(event, &settings)
        .and_then(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.to_string())
        });
    // v0.9.80: the dropdown's live value — the THEME binding the event
    // resolves to (a custom file shadows playback, so the dropdown shows
    // what the theme chain would play without it; picking a name
    // overwrites the stored value and rebinds the event to the theme).
    let current = crate::services::sound::effective_binding_name(event, &settings);
    let volume = settings
        .sound_event_volumes
        .get(key)
        .copied()
        .unwrap_or(100);
    let preview_settings = settings.clone();
    let preview_event = event;
    let change_settings = settings.clone();
    let change_key = key.to_string();
    let volume_settings = settings.clone();
    let volume_key = key.to_string();
    let pick_settings = settings.clone();
    let pick_key = key.to_string();
    rsx! {
        div { class: "sound-event-block", "data-setting-id": "sound-event-{key}",
            div { class: "sound-event-head",
                strong { class: "sound-event-name", "{event.localized_name(&t)}" }
                if let Some(name) = custom_name {
                    span { class: "sound-event-file", "{name}" }
                }
                button { class: "action-button sound-event-preview", r#type: "button",
                    onclick: move |_| {
                        // An explicit ask always sounds: the category
                        // switches stay out, the event's own volume stays in.
                        crate::services::sound::force_play(preview_event, &preview_settings);
                    },
                    "{t.sound_customize_preview}"
                }
                button { class: "action-button sound-event-custom", r#type: "button",
                    onclick: move |_| {
                        // «کاستوم»: the native file picker — one audio file
                        // binds to THIS event from now on; it plays verbatim
                        // (canberra's -f path), before any theme lookup.
                        // The clones keep the FnMut handler re-clickable.
                        let pick_settings = pick_settings.clone();
                        let pick_key = pick_key.clone();
                        spawn(async move {
                            if let Some(file) = rfd::AsyncFileDialog::new()
                                .add_filter(
                                    "Audio",
                                    &["mp3", "wav", "ogg", "oga", "flac", "opus", "m4a", "aac"],
                                )
                                .pick_file()
                                .await
                                .map(|handle| PathBuf::from(handle.path()))
                            {
                                let mut next = pick_settings.clone();
                                next.sound_event_sounds.insert(
                                    pick_key.clone(),
                                    file.to_string_lossy().to_string(),
                                );
                                on_save.call(next);
                            }
                        });
                    },
                    "{t.sound_customize_custom}"
                }
            }
            div { class: "setting-field sound-event-pick", label { "{t.sound_customize_pick}" }
                SakuraSelect {
                    aria_label: format!("{} — {}", t.sound_customize_pick, event.localized_name(&t)),
                    value: current,
                    options,
                    disabled: false,
                    onchange: move |value| {
                        // v0.9.80: the chosen theme name is stored verbatim
                        // — rebinding the event (a custom file's absolute
                        // path is overwritten; an unavailable choice still
                        // resolves through the engine's fallback chain).
                        let mut next = change_settings.clone();
                        next.sound_event_sounds.insert(change_key.clone(), value);
                        on_save.call(next);
                    }
                }
            }
            SliderSetting {
                id: Some(format!("sound-event-volume-{key}")),
                title: t.sound_volume_label,
                unit: t.sound_volume_unit,
                t,
                value: volume,
                min: 0,
                max: 100,
                step: 5,
                onchange: move |value| {
                    let mut next = volume_settings.clone();
                    if value == 100 {
                        // 100 is the default: dropping the row keeps the
                        // settings file clean and the master slider alone.
                        next.sound_event_volumes.remove(&volume_key);
                    } else {
                        next.sound_event_volumes.insert(volume_key.clone(), value);
                    }
                    on_save.call(next);
                }
            }
        }
    }
}

#[component]
fn MonitoringSettings(
    settings: Settings,
    /// v0.9.28: the target catalog — the country preset picker writes
    /// straight through the catalog pipeline.
    catalog: TargetCatalog,
    on_catalog: EventHandler<CatalogEvent>,
    /// v0.9.32: live per-target metrics feeding the manage islands' sort
    /// dropdowns.
    metrics: HashMap<String, ManageItemMetrics>,
    /// v0.9.32: per-group sort selections (app-shell owned, survives page
    /// switches).
    manage_sorts: Signal<HashMap<String, String>>,
    t: Texts,
    on_save: EventHandler<Settings>,
) -> Element {
    let interval_settings = settings.clone();
    let timeout_settings = settings.clone();
    let degraded_settings = settings.clone();
    let history_settings = settings.clone();
    let ip_interval_settings = settings.clone();
    let parallel_settings = settings.clone();
    // v0.9.4: the IP-family selector and the DNS test host field are gone —
    // they served no monitoring purpose in the GUI. Every remaining numeric
    // monitoring setting rides a slider (label carries the live value).
    rsx! {
        // v0.9.30: the two settings islands (intervals + history) lead the
        // category — the field report moved them above the manage grid — and
        // the four manage islands follow. The old "Local presets" island is
        // gone: picking a country preset IS a prefix selection in the manage
        // islands' own dropdowns, so the separate picker was redundant, and
        // the "Manage monitoring targets" caption above the grid went with
        // it (the four island titles already say what they manage).
        div { class: "settings-card-grid",
            Island { title: t.monitoring_intervals.to_string(),
                SliderSetting { id: Some("interval".to_string()), title: t.interval_label, unit: t.unit_s, t, value: settings.interval_secs, min: 2, max: 60, step: 1, onchange: move |value| { let mut next=interval_settings.clone(); next.interval_secs=value; on_save.call(next); } }
                SliderSetting { id: Some("timeout".to_string()), title: t.timeout_label, unit: t.unit_s, t, value: settings.probe_timeout_secs, min: 1, max: 15, step: 1, onchange: move |value| { let mut next=timeout_settings.clone(); next.probe_timeout_secs=value; on_save.call(next); } }
                SliderSetting { id: Some("degraded".to_string()), title: t.degraded_label, unit: t.unit_ms, t, value: settings.degraded_rtt_ms, min: 10, max: 5000, step: 10, onchange: move |value| { let mut next=degraded_settings.clone(); next.degraded_rtt_ms=value; on_save.call(next); } }
            }
            Island { title: t.d_history.to_string(),
                SliderSetting { id: Some("history".to_string()), title: t.history_label, unit: "", t, value: settings.history_window as u64, min: 3, max: 200, step: 1, onchange: move |value| { let mut next=history_settings.clone(); next.history_window=value as usize; on_save.call(next); } }
                SliderSetting { id: Some("parallel".to_string()), title: t.parallel_label, unit: "", t, value: settings.max_parallel_probes as u64, min: 1, max: 12, step: 1, onchange: move |value| { let mut next=parallel_settings.clone(); next.max_parallel_probes=value as usize; on_save.call(next); } }
                SliderSetting { id: Some("ip-refresh".to_string()), title: t.ip_refresh_label, unit: t.unit_s, t, value: settings.ip_refresh_interval_secs, min: 10, max: 600, step: 5, onchange: move |value| { let mut next=ip_interval_settings.clone(); next.ip_refresh_interval_secs=value; on_save.call(next); } }
            }
        }
        // v0.9.29: the four "manage monitoring targets" islands live HERE —
        // Settings → Monitoring — where they belonged from the start (the
        // v0.9.28 field report had them on the dashboard). One island per
        // dashboard group: pick the prefix (the same selection the dashboard
        // islands show), then add, edit and delete its items, and create,
        // rename or delete whole prefixes.
        div { class: "manage-grid",
            ManageTargetsIsland { group: TargetGroup::GlobalNetwork, catalog: catalog.clone(), metrics: metrics.clone(), manage_sorts, t, on_catalog: on_catalog.clone() }
            ManageTargetsIsland { group: TargetGroup::LocalNetwork, catalog: catalog.clone(), metrics: metrics.clone(), manage_sorts, t, on_catalog: on_catalog.clone() }
            ManageTargetsIsland { group: TargetGroup::GlobalSites, catalog: catalog.clone(), metrics: metrics.clone(), manage_sorts, t, on_catalog: on_catalog.clone() }
            ManageTargetsIsland { group: TargetGroup::LocalSites, catalog, metrics, manage_sorts, t, on_catalog }
        }
    }
}

/// v0.9.70: the About page's FIRST button's three faces — the field
/// report's own contract ("دکمه ی install میتونه بین سه حالت update و
/// install و installed عوض میشه").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AboutAction {
    /// Nothing is installed — the classic install dialog opens.
    Install,
    /// An install exists — the click checks GitHub for an update (the
    /// spinning-blossom dialog; a found update downloads and installs in
    /// one click).
    Installed,
    /// An update waits (the startup popup was declined, or a found release
    /// was deferred) — the click re-opens the offer with the question,
    /// the what-changes summary and the patch list.
    Update,
}

#[component]
pub fn AboutPage(
    tools: Vec<ToolStatus>,
    t: Texts,
    on_refresh: EventHandler<()>,
    on_navigate: EventHandler<AppPage>,
    /// v0.5.3: "Installed to …" note fed back after an install run.
    install_note: String,
    /// v0.5.3: true while the install is running.
    install_busy: bool,
    /// v0.5.3: runs the user's install checkbox choices.
    on_install: EventHandler<crate::platform::desktop_entry::InstallOptions>,
    /// v0.7.0 (Blueprint 4.1.0 §21.10): note fed back from the frontend
    /// switch (failure explanation or progress).
    switch_note: String,
    /// v0.7.0: true while the interface switch is being prepared.
    switch_busy: bool,
    /// the fifth About action — the shared persistent restart switch to the
    /// terminal interface of this same installed product.
    on_switch_interface: EventHandler<()>,
    /// v0.9.70: which of its three faces the FIRST About button wears.
    about_action: AboutAction,
    /// v0.9.70: the Installed face's click — starts the GitHub update
    /// check (the update center's spinning-blossom dialog).
    on_check_update: EventHandler<()>,
    /// v0.9.70: the Update face's click — re-opens the waiting update's
    /// offer (the declined startup plan or the deferred release).
    on_open_update: EventHandler<()>,
    /// v0.9.71: the install dialog's scheduled-check interval (0 = never).
    update_interval_days: u64,
    /// v0.9.71: persists the scheduled-check interval choice.
    on_set_update_interval: EventHandler<u64>,
) -> Element {
    let version = t.digits(env!("CARGO_PKG_VERSION"));
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    // v0.9.12: the in-app brand artwork is the ONE app icon
    // (assets/icon.png) — it no longer follows the resolved light/dark mode;
    // an unbundled icon keeps the text-only identity.
    let brand_icon = crate::gui_assets::brand_icon_data_uri();
    // v0.5.3: the install dialog opens from the Install button and lives
    // until confirmed or cancelled. v0.9.71: the dialog itself is the
    // shared InstallDialog component — the checkbox state lives inside it.
    let mut install_open = use_signal(|| false);
    rsx! {
        div { class: "page-stack about-page",
            // v0.7.0 (Blueprint 4.1.0 §22.17): the five shared utility
            // actions in the exact mandated order
            // Install → Uninstall → Shortcuts → Learn → Switch to TUI.
            // The fifth About action invokes the shared frontend restart switch
            // (§21.10) in the same persistent mode as F1.
            // does update the saved Default Interface setting.
            div { class: "about-actions",
                // v0.9.63→v0.9.70: the first About action's THREE faces —
                // nothing installed → the classic Install dialog; an
                // install exists → the GitHub check (the update center's
                // spinning blossom); an update waits (a declined startup
                // popup or a deferred release) → the offer's way back in.
                match about_action {
                    AboutAction::Install => rsx! {
                        button { class: "action-button", onclick: move |_| install_open.set(true), "{t.open_install}" }
                    },
                    AboutAction::Installed => rsx! {
                        button { class: "action-button", onclick: move |_| on_check_update.call(()), "{t.about_button_installed}" }
                    },
                    AboutAction::Update => rsx! {
                        button { class: "action-button pending-update", onclick: move |_| on_open_update.call(()), "{t.about_button_update}" }
                    },
                }
                button { class: "action-button danger", onclick: move |_| on_navigate.call(AppPage::Uninstall), "{t.open_uninstall}" }
                button { class: "action-button", onclick: move |_| on_navigate.call(AppPage::Shortcuts), "{t.open_shortcuts}" }
                button { class: "action-button", onclick: move |_| on_navigate.call(AppPage::Glossary), "{t.open_glossary}" }
                // v0.9.78: the switch action is a FULL-BUILD affordance — a
                // single-frontend AppImage ships neither the button nor the
                // F1 chord (see services::sound's sibling comment in
                // core/shortcuts.rs). The slot collapses to nothing there.
                {about_switch_button(switch_busy, on_switch_interface, t)}
            }
            if !install_note.is_empty() && !*install_open.read() { p { class: "install-note", "{install_note}" } }
            if !switch_note.is_empty() { p { class: "install-note", "{switch_note}" } }
            Island { title: t.info.to_string(),
                // v0.9.3: the brand block leads the Info island — the app's
                // own artwork on the left, the product name large beside it —
                // above the application version rows. v0.9.12: the artwork is
                // the ONE app icon (assets/icon.png), in every appearance.
                div { class: "about-brand",
                    if !brand_icon.is_empty() {
                        img {
                            class: "about-brand-icon",
                            src: "{brand_icon}",
                            alt: "",
                            aria_hidden: "true",
                        }
                    }
                    strong { class: "about-brand-name", "{t.brand_name}" }
                }
                div { class: "about-version", span { "{t.app_version}" } strong { "{version}" } }
                div { class: "environment-list about-build-info",
                    EnvRow { label: t.operating_system, value: os.to_string(), privacy: false, t }
                    EnvRow { label: t.architecture, value: arch.to_string(), privacy: false, t }
                    EnvRow { label: t.gui_toolkit, value: "Dioxus Desktop 0.7.10".to_string(), privacy: false, t }
                    EnvRow { label: t.display_backend, value: crate::platform::display_session_hint().to_string(), privacy: false, t }
                    EnvRow { label: t.distribution, value: t.distribution_portable.to_string(), privacy: false, t }
                }
            }
            DiagnosticsIsland { tools, t, on_refresh }
        }
        if *install_open.read() {
            div { class: "context-menu-shield", onclick: move |_| install_open.set(false) }
            // v0.9.71: the refreshed install dialog — one shared component
            // (the About page and the Setup page wear the same face).
            InstallDialog {
                t,
                busy: install_busy,
                note: install_note,
                update_interval_days,
                on_set_update_interval,
                on_install,
                on_close: move |_| install_open.set(false),
            }
        }
    }
}

/// v0.9.78: the About row's fifth action — the persistent restart switch to
/// the TUI. Rendered ONLY by the full build (`sakura_variant_both`): a
/// GUI-only or TUI-only AppImage carries no sibling frontend, so the button
/// and its F1 chord are compiled out entirely («این دوتا دکمه و شورتکات رو
/// فقط برای full build میزاریم»).
#[cfg(sakura_variant_both)]
fn about_switch_button(
    switch_busy: bool,
    on_switch_interface: EventHandler<()>,
    t: Texts,
) -> Element {
    rsx! {
        button {
            class: "action-button",
            disabled: switch_busy,
            onclick: move |_| on_switch_interface.call(()),
            "{t.switch_to_tui}"
        }
    }
}

/// v0.9.78: the single-frontend build's empty slot — the switch button and
/// the F1 chord do not exist there, so the About row simply renders four
/// actions.
#[cfg(not(sakura_variant_both))]
fn about_switch_button(
    _switch_busy: bool,
    _on_switch_interface: EventHandler<()>,
    _t: Texts,
) -> Element {
    VNode::empty()
}

#[component]
fn DiagnosticsIsland(tools: Vec<ToolStatus>, t: Texts, on_refresh: EventHandler<()>) -> Element {
    // v0.9.4: missing-but-covered tools (an installed alternative exists)
    // count toward the summary and show green instead of a warning.
    let covered = tools
        .iter()
        .filter(|tool| !tool.installed && alternative_installed(&tools, tool))
        .count();
    let installed = tools.iter().filter(|tool| tool.installed).count();
    rsx! {
        Island { title: t.diagnostics.to_string(), class: Some("about-diagnostics".to_string()),
            div { class: "about-island-actions", ActionButton { label: t.recheck_tools.to_string(), onclick: move |_| on_refresh.call(()), disabled: false, primary: false } }
            div { class: "diagnostic-summary", strong { "{t.tools_summary(installed + covered, tools.len())}" } span { "{t.tools_available}" } }
            div { class: "table-list diag-tools", for tool in tools.clone() {
                div { class: "table-row", div { class: "table-main", strong { "{tool.name}" } small { "{t.tool_purpose(tool.name)}" } },
                    div { class: "table-side", span {
                        class: if tool.installed || alternative_installed(&tools, &tool) { "diagnostic-state ok" } else { "diagnostic-state warn" },
                        if tool.installed { "{t.available}" }
                        else if alternative_installed(&tools, &tool) { "{t.alternative_installed}" }
                        else { "{t.missing}" }
                    } }
                }
            } }
        }
    }
}

#[component]
fn ToggleSetting(
    /// v0.5.2: search deep-link anchor (`data-setting-id`).
    id: Option<String>,
    title: &'static str,
    detail: &'static str,
    checked: bool,
    onchange: EventHandler<bool>,
    disabled: Option<bool>,
    /// v0.5.3: hover tooltip replacing the inline description. When set, the
    /// `detail` text moves out of the row into the native title attribute —
    /// settings rows stay clean one-liners.
    tooltip: Option<&'static str>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let hover = tooltip.unwrap_or("");
    rsx! {
        label { class: if disabled { "toggle-setting disabled" } else { "toggle-setting" }, "data-setting-id": id, title: "{hover}",
            span { class: "toggle-copy", strong { "{title}" } if tooltip.is_none() { small { "{detail}" } } },
            input { onkeydown: move |event| event.stop_propagation(), r#type: "checkbox", checked, disabled, onchange: move |event| onchange.call(event.checked()) },
            span { class: "toggle-track" }
        }
    }
}

/// v0.9.4: numeric setting as a slider. The label carries the localised live
/// value ("Interval · ۱۵ ثانیه"); the min/max/step bounds come from the call
/// site. Replaces the old type-a-number box — every numeric setting in the
/// app is now a slider, matching the Appearance font-size slider.
#[component]
fn SliderSetting(
    /// v0.5.2: search deep-link anchor (`data-setting-id`).
    id: Option<String>,
    title: &'static str,
    unit: &'static str,
    t: Texts,
    value: u64,
    min: u64,
    max: u64,
    /// v0.9.4: slider granularity; pick what feels natural per setting.
    step: u64,
    onchange: EventHandler<u64>,
) -> Element {
    let shown = t.num(value);
    let label = if unit.is_empty() {
        format!("{title} · {shown}")
    } else {
        format!("{title} · {shown} {unit}")
    };
    rsx! {
        div { class: "setting-field range-field", "data-setting-id": id,
            label { "{label}" }
            input {
                onkeydown: move |event| event.stop_propagation(),
                class: "range-input",
                r#type: "range",
                min: "{min}",
                max: "{max}",
                step: "{step}",
                value: "{value}",
                oninput: move |event| {
                    if let Some(parsed) = parse_localised_number(&event.value()) {
                        onchange.call(parsed.clamp(min, max));
                    }
                }
            }
        }
    }
}

/// Parse a numeric field that may contain Persian or ASCII digits.
fn parse_localised_number(raw: &str) -> Option<u64> {
    let ascii: String = raw
        .chars()
        .map(|ch| match ch {
            '۰' => '0',
            '۱' => '1',
            '۲' => '2',
            '۳' => '3',
            '۴' => '4',
            '۵' => '5',
            '۶' => '6',
            '۷' => '7',
            '۸' => '8',
            '۹' => '9',
            other => other,
        })
        .collect();
    ascii.trim().parse::<u64>().ok()
}

/// v0.4.3→v0.9.80: the Uninstall / cleanup page. v0.9.80 re-cuts the
/// face to the install/update pages' own design language (the report:
/// «ظاهر این صفحه رو هم به روز کن مثل همون کاری که با صفحه ی نصب و
/// اپدیت کردی»): the blossom medallion leads the island heading, the
/// body speaks in labelled sections (REMOVABLE ITEMS / BACKUP) with the
/// rounded hover rows, and the actions ride the hairline footer. The
/// v0.9.80 backup option — «backup this version», OFF by default — CUTS
/// the app's own files to the Desktop instead of deleting them
/// («اپی که نصب شده رو کات میکنه میزاره توی /Desktop … یه جورایی برای
/// تست»). Still no introductory copy, no warnings — the page is its
/// controls plus the farewell line.
#[component]
pub fn UninstallPage(
    items: Vec<CleanupItem>,
    removed_note: String,
    /// v0.9.80: the backup run's own result note («N فایل به دسکتاپ
    /// منتقل شد»), shown beside the removal note.
    backup_note: String,
    busy: bool,
    t: Texts,
    on_clean: EventHandler<(Vec<String>, bool)>,
) -> Element {
    // Selection lives in a local signal keyed by item id; it survives
    // re-renders while the cleanup list refreshes after each run.
    let mut selected = use_signal(Vec::<String>::new);
    // v0.9.80: the backup switch — OFF by default («به صورت دیفالت هم
    // تیکشو خاموش کن»).
    let mut backup = use_signal(|| false);
    let selected_now = selected.read().clone();
    let backup_now = *backup.read();
    let any_selected = items
        .iter()
        .any(|item| item.exists && selected_now.contains(&item.id));
    rsx! {
        div { class: "page-stack uninstall-page",
            Island { title: t.nav_uninstall.to_string(),
                heading_leading: rsx! {
                    div { class: "install-medallion uninstall-medallion",
                        span { class: "install-medallion-blossom", "✿" }
                    }
                },
                div { class: "uninstall-section",
                    span { class: "uninstall-section-heading", "{t.uninstall_section_items}" }
                    div { class: "uninstall-list", role: "group", aria_label: "Cleanup targets",
                        for item in items.clone() {
                            {
                                let item = item.clone();
                                let checked = item.exists && selected_now.contains(&item.id);
                                let size_label = if item.exists {
                                    t.byte_size(item.size_bytes)
                                } else {
                                    t.uninstall_missing.to_string()
                                };
                                let path_label = item
                                    .paths
                                    .iter()
                                    .map(|path| path.display().to_string())
                                    .collect::<Vec<_>>()
                                    .join("  ·  ");
                                rsx! {
                                    label {
                                        key: "{item.id}",
                                        class: if item.exists { "uninstall-row" } else { "uninstall-row missing" },
                                        input {
                                            r#type: "checkbox",
                                            checked,
                                            disabled: !item.exists,
                                            onchange: move |event| {
                                                let id = item.id.clone();
                                                selected.write().retain(|value| value != &id);
                                                if event.checked() {
                                                    selected.write().push(id);
                                                }
                                            },
                                        }
                                        span { class: "uninstall-check" }
                                        span { class: "uninstall-copy",
                                            strong { "{t.cleanup_item_label(&item.id)}" }
                                            small { "{path_label}" }
                                        }
                                        span { class: "uninstall-size", "{size_label}" }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "uninstall-section",
                    span { class: "uninstall-section-heading", "{t.uninstall_section_backup}" }
                    label { class: "uninstall-option", "data-setting-id": "uninstall-backup",
                        input {
                            r#type: "checkbox",
                            checked: backup_now,
                            onchange: move |event| backup.set(event.checked()),
                        }
                        span { "{t.uninstall_backup_label}" }
                    }
                }
                div { class: "uninstall-actions",
                    if !removed_note.is_empty() { span { class: "uninstall-done", "{removed_note}" } }
                    if !backup_note.is_empty() { span { class: "uninstall-done backup", "{backup_note}" } }
                    ActionButton { label: t.uninstall_clean.to_string(), onclick: move |_| {
                        let chosen: Vec<String> = selected.read()
                            .iter()
                            .filter(|id| items.iter().any(|item| item.exists && &item.id == *id))
                            .cloned()
                            .collect();
                        on_clean.call((chosen, *backup.read()));
                    }, disabled: Some(!any_selected || busy), primary: true }
                }
            }
            p { class: "uninstall-farewell", "{t.uninstall_farewell}" }
        }
    }
}

#[component]
pub fn GlossaryPage(t: Texts) -> Element {
    rsx! {
        div { class: "page-stack",
            div { class: "page-header", div { div { class: "eyebrow", "{t.nav_glossary}" } p { "{t.glossary_intro}" } } }
            Island { title: t.glossary_title.to_string(),
                div { class: "glossary-grid", for (term, explanation) in t.glossary {
                    div { class: "glossary-entry", strong { "{term}" } p { "{explanation}" } }
                } }
            }
        }
    }
}

/// Keyboard shortcut reference (mirrors the live registry in src/shortcuts.rs).
/// v0.5.3: no page-header / intro line — the island is the whole page, and
/// every binding renders its language-aware, physical-layout label.
#[component]
pub fn ShortcutsPage(t: Texts) -> Element {
    let lang = t.lang;
    rsx! {
        div { class: "page-stack shortcuts-page",
            Island { title: t.registered_shortcuts.to_string(),
                div { class: "glossary-grid shortcuts-grid",
                    for binding in app_shortcuts() {
                        div { class: "glossary-entry shortcut-entry",
                            strong { "{binding.display_label(lang)}" }
                            p { "{binding.action.describe(&t)}" }
                        }
                    }
                }
                p { class: "muted-copy", "{t.shortcuts_macos_note}" }
            }
        }
    }
}

#[cfg(test)]
mod v0929_tests {
    use super::host_of_address;

    /// v0.9.29: the details dialog's Save-IP button stores the HOST part,
    /// so the saved prefix (a starts_with match) covers every port of that
    /// host. IPv6 shapes pass through untouched.
    #[test]
    fn host_of_address_strips_the_port_only() {
        assert_eq!(host_of_address("142.250.180.14:443"), "142.250.180.14");
        assert_eq!(host_of_address("127.0.0.1:2080"), "127.0.0.1");
        assert_eq!(host_of_address("example.com"), "example.com");
        assert_eq!(host_of_address("example.com:8081"), "example.com");
        // Bare IPv6 (several colons, no brackets) carries no port.
        assert_eq!(host_of_address("::1"), "::1");
        assert_eq!(host_of_address("fe80::1a2b:3c4d"), "fe80::1a2b:3c4d");
        // Bracketed IPv6 keeps its port outside the brackets.
        assert_eq!(host_of_address("[2001:db8::1]:443"), "2001:db8::1");
        // A stray trailing colon is not a port.
        assert_eq!(host_of_address("10.0.0.1:"), "10.0.0.1:");
        // Whitespace is tolerated.
        assert_eq!(host_of_address("  8.8.8.8:53 "), "8.8.8.8");
    }
}

/// v0.9.81: the manage islands' sort verification — the field report
/// suspected the dropdown did nothing («حس میکنم درست نشون نمیده»). The
/// comparator itself is exercised head-on: every mode reorders a prefix's
/// items by the live metrics, unmeasured rows sink in BOTH directions, and
/// the shipped default ("fastest") answers best-first.
#[cfg(test)]
mod v0981_sort_tests {
    use super::{sort_manage_items, ManageItemMetrics, TargetItem};
    use std::collections::HashMap;

    fn item(id: &str) -> TargetItem {
        TargetItem {
            id: id.to_string(),
            name: id.to_string(),
            host: format!("{id}.example.com"),
            note: String::new(),
            checks: Vec::new(),
        }
    }

    fn metrics(pairs: &[(&str, ManageItemMetrics)]) -> HashMap<String, ManageItemMetrics> {
        pairs
            .iter()
            .map(|(id, metric)| (format!("iran-{id}"), *metric))
            .collect()
    }

    fn ids(items: &[TargetItem]) -> Vec<&str> {
        items.iter().map(|item| item.id.as_str()).collect()
    }

    #[test]
    fn fastest_puts_the_best_first_and_sinks_unmeasured() {
        let mut items = vec![item("slow"), item("unmeasured"), item("quick"), item("mid")];
        let map = metrics(&[
            (
                "slow",
                ManageItemMetrics {
                    mean_rtt_ms: Some(300),
                    ..Default::default()
                },
            ),
            (
                "quick",
                ManageItemMetrics {
                    mean_rtt_ms: Some(12),
                    ..Default::default()
                },
            ),
            (
                "mid",
                ManageItemMetrics {
                    mean_rtt_ms: Some(120),
                    ..Default::default()
                },
            ),
        ]);
        sort_manage_items(&mut items, "fastest", &map, "iran");
        assert_eq!(ids(&items), vec!["quick", "mid", "slow", "unmeasured"]);
    }

    #[test]
    fn slowest_flips_measured_rows_but_keeps_unmeasured_last() {
        let mut items = vec![item("slow"), item("unmeasured"), item("quick"), item("mid")];
        let map = metrics(&[
            (
                "slow",
                ManageItemMetrics {
                    mean_rtt_ms: Some(300),
                    ..Default::default()
                },
            ),
            (
                "quick",
                ManageItemMetrics {
                    mean_rtt_ms: Some(12),
                    ..Default::default()
                },
            ),
            (
                "mid",
                ManageItemMetrics {
                    mean_rtt_ms: Some(120),
                    ..Default::default()
                },
            ),
        ]);
        sort_manage_items(&mut items, "slowest", &map, "iran");
        assert_eq!(ids(&items), vec!["slow", "mid", "quick", "unmeasured"]);
    }

    #[test]
    fn best_ping_and_best_response_order_by_their_own_metric() {
        let mut items = vec![item("a"), item("b")];
        let map = metrics(&[
            (
                "a",
                ManageItemMetrics {
                    latest_rtt_ms: Some(90),
                    response_ms: Some(40),
                    ..Default::default()
                },
            ),
            (
                "b",
                ManageItemMetrics {
                    latest_rtt_ms: Some(10),
                    response_ms: Some(400),
                    ..Default::default()
                },
            ),
        ]);
        sort_manage_items(&mut items, "best-ping", &map, "iran");
        assert_eq!(ids(&items), vec!["b", "a"]);
        let mut items = vec![item("a"), item("b")];
        sort_manage_items(&mut items, "best-response", &map, "iran");
        assert_eq!(ids(&items), vec!["a", "b"]);
    }

    #[test]
    fn manual_order_is_untouched_by_unknown_modes() {
        let mut items = vec![item("second"), item("first"), item("third")];
        let map = HashMap::new();
        sort_manage_items(&mut items, "default", &map, "iran");
        assert_eq!(ids(&items), vec!["second", "first", "third"]);
        sort_manage_items(&mut items, "not-a-mode", &map, "iran");
        assert_eq!(ids(&items), vec!["second", "first", "third"]);
    }

    #[test]
    fn best_reachability_ranks_the_highest_ratio_first() {
        let mut items = vec![item("flaky"), item("solid"), item("half")];
        let map = metrics(&[
            (
                "flaky",
                ManageItemMetrics {
                    reach_ratio: Some(0.1),
                    ..Default::default()
                },
            ),
            (
                "solid",
                ManageItemMetrics {
                    reach_ratio: Some(1.0),
                    ..Default::default()
                },
            ),
            (
                "half",
                ManageItemMetrics {
                    reach_ratio: Some(0.5),
                    ..Default::default()
                },
            ),
        ]);
        sort_manage_items(&mut items, "best-reachability", &map, "iran");
        assert_eq!(ids(&items), vec!["solid", "half", "flaky"]);
    }
}
