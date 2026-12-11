use crate::{
    i18n::Texts,
    model::ProbeStatus,
    platform::desktop_entry::{InstallFolder, InstallOptions},
    services::{release_check::RemoteRelease, updater::UpdatePlan},
};
use dioxus::prelude::*;
use std::path::PathBuf;
#[component]
pub fn Island(
    title: String,
    children: Element,
    class: Option<String>,
    heading_leading: Option<Element>,
    heading_extra: Option<Element>,
    /// v0.9.61: a control that rides BESIDE the island title — the field
    /// report's stable-UI rule ("every action button faces its island's
    /// text, never crowds the far-end dropdown"). The dashboard's four
    /// network islands park their scanning/paused pill here while the
    /// prefix dropdown keeps the far `heading_extra` end.
    heading_after_title: Option<Element>,
) -> Element {
    let class_name = class.unwrap_or_default();
    rsx! {
        section { class: "island {class_name}",
            div { class: "island-heading",
                if let Some(leading) = &heading_leading { {leading.clone()} }
                // v0.9.3: an empty title means the leading element IS the
                // heading (the Configs live indicator) — no phantom gap.
                if !title.is_empty() { span { class: "island-title", "{title}" } }
                if let Some(after_title) = &heading_after_title { {after_title.clone()} }
                if let Some(extra) = &heading_extra { {extra.clone()} }
            }
            div { class: "island-content", {children} }
        }
    }
}

#[component]
pub fn StatusBadge(status: ProbeStatus, t: Texts) -> Element {
    rsx! { span { class: "status-badge {status.css()}", "{t.status_label(status)}" } }
}

#[component]
pub fn MetricCard(label: String, value: String, footnote: String, tone: Option<String>) -> Element {
    let tone = tone.unwrap_or_else(|| "primary".into());
    rsx! {
        div { class: "metric-card {tone}",
            div { class: "metric-label", "{label}" }
            div { class: "metric-value", "{value}" }
            div { class: "metric-footnote", "{footnote}" }
        }
    }
}

#[component]
pub fn SectionLabel(title: String, status: Option<String>) -> Element {
    rsx! {
        div { class: "section-label",
            span { "{title}" }
            if let Some(value) = status { span { class: "section-state", "{value}" } }
        }
    }
}

#[component]
pub fn EmptyState(title: String, detail: String) -> Element {
    rsx! { div { class: "empty-state", span { class: "empty-flower", "✿" }, strong { "{title}" }, p { "{detail}" } } }
}

#[component]
pub fn ActionButton(
    label: String,
    onclick: EventHandler<MouseEvent>,
    disabled: Option<bool>,
    primary: Option<bool>,
) -> Element {
    let class = if primary.unwrap_or(false) {
        "action-button primary"
    } else {
        "action-button"
    };
    rsx! { button { class: "{class}", disabled: disabled.unwrap_or(false), onclick: move |event| onclick.call(event), "{label}" } }
}

/// Linear response-quality bar: one straight line whose fill shrinks as latency
/// grows and whose colour follows the probe status. Replaces the old dot trail.
#[component]
pub fn QualityBar(
    status: ProbeStatus,
    latency_ms: Option<u64>,
    degraded_threshold: u64,
    mean_rtt: Option<u64>,
) -> Element {
    let fill = match (status, latency_ms.or(mean_rtt)) {
        (ProbeStatus::Up, Some(ms)) | (ProbeStatus::Degraded, Some(ms)) => {
            quality_percent(ms, degraded_threshold)
        }
        (ProbeStatus::Up, None) | (ProbeStatus::Degraded, None) => 35,
        (ProbeStatus::Down, _) => 5,
        (ProbeStatus::Unknown, _) => 0,
    };
    let fill = fill.clamp(0, 100);
    rsx! {
        div { class: "quality-track", role: "meter", aria_label: "Response quality",
            div { class: "quality-fill {status.css()}", style: "width: {fill}%;" }
        }
    }
}

/// Full bar below half the degraded threshold, then a linear fade to zero at 4x.
fn quality_percent(ms: u64, degraded_threshold: u64) -> u32 {
    let full = (degraded_threshold / 2).max(1);
    if ms <= full {
        100
    } else {
        let span = (degraded_threshold.saturating_mul(4) - full).max(1);
        let over = (ms - full).min(span);
        (100u64.saturating_sub(over.saturating_mul(100) / span)) as u32
    }
}

/// Sakura-themed dropdown. Native `<select>` popups ignore the application
/// theme on WebKitGTK, so settings menus use this custom listbox instead.
///
/// v0.9.23: the list ALWAYS opens downward from the trigger. The old
/// click-position guess (flip upward near the lower viewport edge) opened
/// in different directions depending on where the trigger was clicked —
/// now one predictable direction, everywhere.
///
/// v0.9.27: `upward` opts a specific instance into opening UPWARD instead —
/// the setup page's dropdowns moved to the bottom of their island, where
/// the options are far easier to see rising above the trigger than
/// dropping below it toward the island's edge.
#[component]
pub fn SakuraSelect(
    aria_label: String,
    value: String,
    options: Vec<(String, String)>,
    disabled: Option<bool>,
    upward: Option<bool>,
    onchange: EventHandler<String>,
) -> Element {
    let mut open = use_signal(|| false);
    let disabled = disabled.unwrap_or(false);
    let upward = upward.unwrap_or(false);
    let open_now = *open.read();
    let current_label = options
        .iter()
        .find(|(option_value, _)| *option_value == value)
        .map(|(_, label)| label.clone())
        .unwrap_or_else(|| value.clone());
    rsx! {
        div {
            class: if open_now { "sakura-select open" } else { "sakura-select" },
            onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
            button {
                class: "sakura-select-trigger",
                r#type: "button",
                disabled,
                aria_label: "{aria_label}",
                aria_haspopup: "listbox",
                aria_expanded: if open_now { "true" } else { "false" },
                onclick: move |_| {
                    if disabled {
                        return;
                    }
                    open.set(!open_now);
                },
                span { class: "sakura-select-value", "{current_label}" }
                span { class: "sakura-select-caret", "▾" }
            }
            if open_now && !disabled {
                div { class: "sakura-select-shield", onclick: move |_| open.set(false) }
                div {
                    class: if upward { "sakura-select-list upward" } else { "sakura-select-list" },
                    role: "listbox",
                    aria_label: "{aria_label}",
                    for (option_value, option_label) in options {
                        button {
                            key: "{option_value}",
                            class: if option_value == value { "sakura-select-option active" } else { "sakura-select-option" },
                            r#type: "button",
                            role: "option",
                            aria_selected: if option_value == value { "true" } else { "false" },
                            onclick: move |_| {
                                onchange.call(option_value.clone());
                                open.set(false);
                            },
                            "{option_label}"
                        }
                    }
                }
            }
        }
    }
}

/// Canonical compact previous/value/next control used by Appearance settings.
#[component]
pub fn StepperSetting(
    label: String,
    value: String,
    on_previous: EventHandler<()>,
    on_next: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "setting-field stepper-setting-row",
            label { "{label}" }
            div { class: "stepper-control", role: "group", aria_label: "{label} selector",
                button {
                    class: "stepper-arrow",
                    r#type: "button",
                    aria_label: "Previous {label}",
                    title: "Previous {label}",
                    onclick: move |_| on_previous.call(()),
                    "‹"
                }
                span { class: "stepper-value", "< {value} >" }
                button {
                    class: "stepper-arrow",
                    r#type: "button",
                    aria_label: "Next {label}",
                    title: "Next {label}",
                    onclick: move |_| on_next.call(()),
                    "›"
                }
            }
        }
    }
}

/// Modal dialog used for provider details, setup choices and confirmations.
/// Focus-free dismiss is available through the Close button and the overlay.
#[component]
pub fn Dialog(title: String, on_close: EventHandler<()>, children: Element) -> Element {
    rsx! {
        div { class: "modal-overlay", onclick: move |_| on_close.call(()),
            div { class: "modal-card", role: "dialog", aria_label: "{title}",
                onclick: move |event| event.stop_propagation(),
                div { class: "modal-heading",
                    span { class: "modal-title", "{title}" }
                    button { class: "modal-close", r#type: "button", aria_label: "Close dialog", onclick: move |_| on_close.call(()), "×" }
                }
                div { class: "modal-content", {children} }
            }
        }
    }
}

/// v0.9.63→v0.9.70: the update center's phase, driven by the app shell.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum UpdateDialogPhase {
    /// Nothing to show.
    #[default]
    Hidden,
    /// v0.9.70: the GitHub check is in flight — the spinning blossom
    /// asking "looking for an update".
    Checking,
    /// v0.9.70: the check FOUND a newer release — the clickable "an
    /// update is available" headline view (entered from the About
    /// button's Installed face).
    Available,
    /// An update is on offer: ✓ take it / ✗ decline (the startup popup
    /// for a local plan, or the Update button for either subject).
    Offer,
    /// The local update is running (buttons disabled).
    Busy,
    /// v0.9.70: the remote update is downloading (byte progress).
    Downloading { received: u64, total: Option<u64> },
    /// v0.9.70: the downloaded update is being installed.
    Installing,
    /// The update ran: the localized summary note.
    Done(String),
    /// The update failed: the explanation.
    Failed(String),
}

impl UpdateDialogPhase {
    /// Every phase that must not be dismissed mid-flight.
    pub fn busy(&self) -> bool {
        matches!(
            self,
            Self::Busy | Self::Downloading { .. } | Self::Installing
        )
    }
}

/// v0.9.70: what the center is about — the LOCAL plan (this running build
/// updates an older installed copy; the source is the running AppImage)
/// or a REMOTE GitHub release (the source is the downloaded asset; the
/// companion plan says where it lands and what it replaces). The check's
/// transient phases (Checking, the done/failed notes) carry NO subject —
/// hence `Option` at the call site.
#[derive(Clone, Debug, PartialEq)]
pub enum UpdateSubject {
    Local(UpdatePlan),
    Remote(RemoteRelease, UpdatePlan),
}

/// v0.9.63→v0.9.70: the update center's one popup. The local flow is the
/// v0.9.63 contract: at startup an older installed copy is discovered,
/// this dialog asks ONE question with the two icon buttons the field
/// report asked for (✓ update / ✗ decline) plus the mini change summary
/// (v0.9.64) and the destination line, then plays the run's progress and
/// the done or failure note.
///
/// v0.9.70 grows the same dialog into the remote half: the About
/// button's Installed face opens it in [`UpdateDialogPhase::Checking`] —
/// the spinning sakura blossom "looking for an update" — and GitHub's
/// answer becomes either the honest no-update note or the clickable "an
/// update is available" headline whose click downloads and installs the
/// release (download progress in bytes, then the install phase). The
/// Update button re-opens the same dialog in [`UpdateDialogPhase::Offer`]
/// for whichever subject waits — a declined local plan or a deferred
/// release — with the question, the WHAT-CHANGES summary and the patch
/// list under it, exactly as the report describes.
///
/// v0.9.76: the popup now fits ANY window (the report: «اگه چنج‌لاگ
/// طولانی باشه عمودی کلی جا می‌گیره و این باعث می‌شه پنجره توی فضای
/// کوچیک پر بشه از این پاپ‌آپ؛ بدتر از این که دیگه دکمه‌های آپدیت یا
/// آپدیت نکردن رو نمی‌بینی و نمی‌زنی»): the dialog is a flex column
/// capped at the viewport height, the changelog list is its ONE scroll
/// region (a plain auto scrollbar — NOT the dashboard islands' forced
/// rtl-track system — five lines on a small window, growing with the
/// room), the destination line and the ✓/✗ buttons share one pinned
/// bottom row OUTSIDE the scrolling body so they can never be pushed
/// off-screen, and the card is WIDE (640px) so the notes wrap less —
/// the spinner and outcome phases keep the narrow card.
#[component]
pub fn UpdateDialog(
    subject: Option<UpdateSubject>,
    phase: UpdateDialogPhase,
    t: Texts,
    on_accept: EventHandler<()>,
    on_dismiss: EventHandler<()>,
) -> Element {
    if phase == UpdateDialogPhase::Hidden {
        return rsx! {};
    }
    let busy = phase.busy();
    // The title follows the phase: the check's own name while it runs,
    // the update's name everywhere else.
    let title = if phase == UpdateDialogPhase::Checking {
        t.update_check_title
    } else {
        t.update_title
    };
    // v0.9.76: every arm now also hands back the DESTINATION line — it
    // leaves the scrolling body and joins the buttons in the pinned
    // bottom row (`.update-dialog-foot`), so a long changelog can never
    // bury the path or the ✓/✗ buttons below the fold.
    let (body, destination) = match &phase {
        UpdateDialogPhase::Hidden => unreachable!("the phase was checked above"),
        // v0.9.70: the spinning sakura blossom inside its circle — the
        // report's own loading ask ("انیمیشن loading… گل ساکورا که میچرخه
        // توی یه دایره و میگه looking for an update").
        UpdateDialogPhase::Checking => (
            rsx! {
                div { class: "update-check-spinner-row",
                    div { class: "update-check-spinner",
                        span { class: "update-check-blossom", "✿" }
                    }
                    p { class: "update-check-label", role: "status", "{t.update_check_looking}" }
                    p { class: "update-check-source", dir: "ltr", "{t.update_check_source}" }
                }
            },
            None,
        ),
        // v0.9.70: the found update — the clickable headline IS the accept
        // ("اگه اونجا روی نوشته که نوشت کلیک شد اپدیت رو دانلود میکنه و
        // نصب میکنه"), with the version line, the release's patch list
        // and the destination under it.
        UpdateDialogPhase::Available => {
            let Some(UpdateSubject::Remote(release, plan)) = &subject else {
                return rsx! {};
            };
            let destination = plan.destination().display().to_string();
            let version_line = t.update_available_version(&release.version);
            // v0.9.77: a bilingual release body (fa:/en: bullet markers)
            // answers each interface in its own language; an unmarked
            // body passes through untouched, exactly as before.
            let notes = crate::services::release_notes::lines_for_language(
                &release.notes,
                t.lang,
            );
            (
                rsx! {
                    button {
                        class: "update-available-headline",
                        r#type: "button",
                        aria_label: "{t.update_confirm}",
                        onclick: move |_| on_accept.call(()),
                        "{t.update_available_headline}"
                    }
                    p { class: "update-available-version", "{version_line}" }
                    div { class: "update-notes",
                        span { class: "update-notes-heading", "{t.update_remote_notes_heading}" }
                        ul {
                            // v0.9.76: INDEX keys — the changelog can carry
                            // the same bullet text in two version sections,
                            // and duplicate list keys broke the popup.
                            for (index, note) in notes.iter().enumerate() {
                                li { key: "{index}", "{note}" }
                            }
                        }
                    }
                },
                Some(destination),
            )
        }
        // v0.9.63: the one question with the two icon buttons. v0.9.70: the
        // question, the what-changes summary and the patch list now come
        // from the subject — the running build's own notes (local) or the
        // GitHub release's own body (remote). v0.9.74: the LOCAL list is
        // cut live from the changelog bundled into the binary — every
        // version between the installed one and this build, so the popup's
        // "what's new" updates itself with the app instead of showing the
        // same three-release-old static summary.
        UpdateDialogPhase::Offer | UpdateDialogPhase::Busy => {
            let Some(current) = &subject else {
                return rsx! {};
            };
            let (question, heading, notes, destination) = match current {
                UpdateSubject::Local(plan) => (
                    t.update_prompt(&plan.old_version, &plan.new_version),
                    t.update_notes_heading,
                    t.update_notes_between(&plan.old_version, &plan.new_version),
                    plan.destination().display().to_string(),
                ),
                UpdateSubject::Remote(release, plan) => (
                    t.update_remote_offer(&plan.old_version, &release.version),
                    t.update_remote_notes_heading,
                    // v0.9.77: same language cut as the Available arm.
                    crate::services::release_notes::lines_for_language(
                        &release.notes,
                        t.lang,
                    ),
                    plan.destination().display().to_string(),
                ),
            };
            (
                rsx! {
                    p { class: "update-prompt", "{question}" }
                    div { class: "update-notes",
                        span { class: "update-notes-heading", "{heading}" }
                        ul {
                            // v0.9.76: INDEX keys (see the Available arm).
                            for (index, note) in notes.iter().enumerate() {
                                li { key: "{index}", "{note}" }
                            }
                        }
                    }
                    if busy {
                        p { class: "update-busy", role: "status", "{t.update_busy}" }
                    }
                },
                Some(destination),
            )
        }
        // v0.9.70: the remote update's own flight — download progress in
        // bytes over a slim rail, then the install phase. Both spin the
        // same blossom.
        UpdateDialogPhase::Downloading { received, total } => {
            let progress_text = t.update_progress_note(*received, *total);
            let percent = total
                .map(|total| (100.0 * *received as f64 / total.max(1) as f64).clamp(0.0, 100.0));
            (
                rsx! {
                    div { class: "update-check-spinner-row",
                        div { class: "update-check-spinner",
                            span { class: "update-check-blossom", "✿" }
                        }
                        p { class: "update-check-label", role: "status", "{t.update_download_busy}" }
                        if let Some(percent) = percent {
                            div { class: "update-progress",
                                div { class: "update-progress-fill", style: "width: {percent:.0}%" }
                            }
                        }
                        p { class: "update-progress-text", "{progress_text}" }
                    }
                },
                None,
            )
        }
        UpdateDialogPhase::Installing => (
            rsx! {
                div { class: "update-check-spinner-row",
                    div { class: "update-check-spinner",
                        span { class: "update-check-blossom", "✿" }
                    }
                    p { class: "update-check-label", role: "status", "{t.update_install_busy}" }
                }
            },
            None,
        ),
        UpdateDialogPhase::Done(note) => (
            rsx! {
                p { class: "update-note ok", role: "status", "{note}" }
            },
            None,
        ),
        UpdateDialogPhase::Failed(note) => (
            rsx! {
                p { class: "update-note error", role: "alert", "{note}" }
            },
            None,
        ),
    };
    // v0.9.76: the spinner and outcome phases keep the NARROW card —
    // only the content phases (the offer with its changelog, the found
    // update) take the wide 640px geometry.
    let compact = matches!(
        &phase,
        UpdateDialogPhase::Checking
            | UpdateDialogPhase::Downloading { .. }
            | UpdateDialogPhase::Installing
            | UpdateDialogPhase::Done(_)
            | UpdateDialogPhase::Failed(_)
    );
    rsx! {
        div { class: "context-menu-shield", onclick: move |_| { if !busy { on_dismiss.call(()) } } }
        div {
            class: if compact { "update-dialog update-dialog-compact" } else { "update-dialog" },
            role: "dialog",
            aria_modal: "true",
            aria_label: "{title}",
            onclick: move |event: MouseEvent| event.stop_propagation(),
            div { class: "update-dialog-body",
                h3 { "{title}" }
                {body}
            }
            // v0.9.76: the PINNED bottom row — the destination line (its
            // full path rides the native title tooltip) beside the ✓/✗
            // buttons, outside the scrolling body so they stay reachable
            // in every window size.
            div { class: "update-dialog-foot",
                if let Some(destination) = &destination {
                    div { class: "update-destination", dir: "ltr", title: "{destination}", "{destination}" }
                }
                div { class: "update-dialog-actions",
                    match &phase {
                    UpdateDialogPhase::Done(_) | UpdateDialogPhase::Failed(_) => rsx! {
                        button { class: "update-icon-button no", r#type: "button", aria_label: "{t.update_close}", onclick: move |_| on_dismiss.call(()),
                            span { class: "update-icon", "✗" }
                            span { class: "update-label", "{t.update_close}" }
                        }
                    },
                    // The check and the found-update headline dismiss back
                    // out (the release stays deferred — the About button
                    // keeps its Update face).
                    UpdateDialogPhase::Checking | UpdateDialogPhase::Available => rsx! {
                        button { class: "update-icon-button no", r#type: "button", aria_label: "{t.update_decline}", onclick: move |_| on_dismiss.call(()),
                            span { class: "update-icon", "✗" }
                            span { class: "update-label", "{t.update_decline}" }
                        }
                    },
                    UpdateDialogPhase::Offer | UpdateDialogPhase::Busy => rsx! {
                        button { class: "update-icon-button no", r#type: "button", disabled: busy, aria_label: "{t.update_decline}", onclick: move |_| { if !busy { on_dismiss.call(()) } },
                            span { class: "update-icon", "✗" }
                            span { class: "update-label", "{t.update_decline}" }
                        }
                        button { class: "update-icon-button ok", r#type: "button", disabled: busy, aria_label: "{t.update_confirm}", onclick: move |_| { if !busy { on_accept.call(()) } },
                            span { class: "update-icon", "✓" }
                            span { class: "update-label", "{t.update_confirm}" }
                        }
                    },
                    // Downloading/Installing: no way out mid-flight.
                    _ => rsx! {},
                }
                }
            }
        }
    }
}

/// v0.9.71: the install flow's ONE dialog, refreshed — the field report's
/// own ask («ظاهرش خرابه و قدیمی ظاهرش رو به روز کن بر اساس دیزاینی که
/// داریم خودمون الان برای اپ»). The design speaks the update center's
/// language now: a blossom medallion header, three labelled sections
/// (WHERE THE APP LANDS / DESKTOP INTEGRATION / KEEP UPDATED), the
/// ✓/✗ icon buttons the update dialog wears, and the sakura checkboxes.
///
/// The report's three new controls live here:
/// * **Choose installation folder…** — the system file picker (rfd via
///   the xdg portal, the same dependency tree the VPN folder picker
///   rides); a picked folder becomes a third, checked radio row showing
///   its own path, and the two standard folders stay one click away.
/// * **The tidy-up checkbox** (ON by default) — after the copy landed,
///   the RUNNING original (e.g. the Downloads copy) moves to the
///   freedesktop trash. Disabled while no copy is asked for.
/// * **The scheduled-check dropdown** — 1 / 3 / 5 / 7 days or never
///   (the shipped default); the choice persists immediately through
///   `on_set_update_interval`, and a launch whose stored stamp is older
///   than the interval runs the GitHub check quietly.
///
/// Both call sites — the About page and the first-run Setup — render
/// this same component over their own backdrop, so the two flows can
/// never drift apart again.
#[component]
pub fn InstallDialog(
    t: Texts,
    /// v0.5.3: true while the install runs (the ✓ button waits).
    busy: bool,
    /// v0.5.3: the "Installed to …" note fed back after a run.
    note: String,
    /// v0.9.71: the scheduled-check interval choice (0 = never).
    update_interval_days: u64,
    /// v0.9.71: persists the interval choice.
    on_set_update_interval: EventHandler<u64>,
    /// v0.5.3: runs the install with the dialog's collected choices.
    on_install: EventHandler<InstallOptions>,
    on_close: EventHandler<()>,
) -> Element {
    // Which checkbox is ticked: copy AppImage (and where), .desktop entry,
    // desktop shortcut, PATH command. Defaults follow the most common setup.
    let mut install_copy = use_signal(|| true);
    let mut install_folder = use_signal(|| InstallFolder::Applications);
    let mut install_entry = use_signal(|| true);
    let mut install_desktop = use_signal(|| false);
    // v0.9.22: the `sakura-netscope` terminal command in ~/.local/bin.
    let mut install_path = use_signal(|| true);
    // v0.9.71: the tidy-up — the RUNNING copy goes to the trash after the
    // copy lands (ON by default, the report's own wording).
    let mut trash_source = use_signal(|| true);
    let copy_now = *install_copy.read();
    let folder_now = install_folder.read().clone();
    let entry_now = *install_entry.read();
    let desktop_now = *install_desktop.read();
    let path_now = *install_path.read();
    let trash_now = *trash_source.read();
    // v0.9.71: the scheduled-check rungs (the value strings stay plain
    // ASCII digits — stable keys for the SakuraSelect).
    let interval_options: Vec<(String, String)> = [0u64, 1, 3, 5, 7]
        .into_iter()
        .map(|days| (days.to_string(), t.update_interval_option(days)))
        .collect();
    // v0.9.71: the system folder picker — the report's own "choose
    // installation folder" option. A cancelled pick changes nothing.
    let on_choose_folder = move |_| {
        let mut install_folder = install_folder;
        spawn(async move {
            if let Some(folder) = rfd::AsyncFileDialog::new()
                .pick_folder()
                .await
                .map(|handle| PathBuf::from(handle.path()))
            {
                install_folder.set(InstallFolder::Custom(folder));
            }
        });
    };
    let confirm_options = move || {
        // Read every choice AT CALL TIME (the click), not the render-time
        // snapshot — the freshest truth the signals hold.
        let copy_now = *install_copy.read();
        crate::platform::desktop_entry::InstallOptions {
            copy_destination: if copy_now {
                Some(install_folder.read().clone())
            } else {
                None
            },
            desktop_entry: *install_entry.read(),
            desktop_shortcut: *install_desktop.read(),
            add_to_path: *install_path.read(),
            trash_source: *trash_source.read(),
        }
    };
    rsx! {
        div { class: "install-dialog", role: "dialog", aria_modal: "true", aria_label: "{t.install_title}",
            onclick: move |event: MouseEvent| event.stop_propagation(),
            div { class: "install-dialog-body",
                // The header: the blossom medallion beside the title and
                // its one-line subtitle — the update center's own shape.
                div { class: "install-dialog-header",
                    div { class: "install-medallion",
                        span { class: "install-medallion-blossom", "✿" }
                    }
                    div { class: "install-dialog-heading",
                        h3 { "{t.install_title}" }
                        p { class: "install-dialog-subtitle", "{t.install_subtitle}" }
                    }
                }
                // ── Where the app lands ────────────────────────────────
                div { class: "install-section",
                    span { class: "install-section-heading", "{t.install_section_location}" }
                    label { class: "install-option",
                        input { r#type: "checkbox", checked: copy_now, onchange: move |event| install_copy.set(event.checked()) }
                        span { "{t.install_option_home}" }
                    }
                    if copy_now {
                        div { class: "install-folder-choice", role: "radiogroup", aria_label: "{t.install_location_label}",
                            label { class: "install-option sub",
                                input {
                                    r#type: "radio",
                                    name: "install-folder",
                                    checked: matches!(folder_now, InstallFolder::Applications),
                                    onchange: move |_| install_folder.set(InstallFolder::Applications),
                                }
                                span { "{t.install_apps_folder}" }
                            }
                            label { class: "install-option sub",
                                input {
                                    r#type: "radio",
                                    name: "install-folder",
                                    checked: matches!(folder_now, InstallFolder::AppImages),
                                    onchange: move |_| install_folder.set(InstallFolder::AppImages),
                                }
                                span { "{t.install_appimages_folder}" }
                            }
                            // v0.9.71: the picked folder — a third, checked
                            // radio row that shows its own path.
                            if let InstallFolder::Custom(path) = &folder_now {
                                label { class: "install-option sub custom",
                                    input { r#type: "radio", name: "install-folder", checked: true, onchange: move |_| {} }
                                    span { dir: "ltr", "{path.display()}" }
                                }
                            }
                            // v0.9.71: the file-picker option itself.
                            button { class: "install-choose-folder", r#type: "button", onclick: on_choose_folder,
                                "{t.install_choose_folder}"
                            }
                        }
                    }
                }
                // ── Desktop integration ────────────────────────────────
                div { class: "install-section",
                    span { class: "install-section-heading", "{t.install_section_integration}" }
                    label { class: "install-option",
                        input { r#type: "checkbox", checked: entry_now, onchange: move |event| install_entry.set(event.checked()) }
                        span { "{t.install_option_entry}" }
                    }
                    label { class: "install-option",
                        input { r#type: "checkbox", checked: desktop_now, onchange: move |event| install_desktop.set(event.checked()) }
                        span { "{t.install_option_desktop}" }
                    }
                    // v0.9.22: the `sakura-netscope` terminal command.
                    label { class: "install-option",
                        input { r#type: "checkbox", checked: path_now, onchange: move |event| install_path.set(event.checked()) }
                        span { "{t.install_option_path}" }
                    }
                    // v0.9.71: the tidy-up — rides with the copy.
                    label { class: if copy_now { "install-option tidy" } else { "install-option tidy dimmed" },
                        input { r#type: "checkbox", checked: trash_now, disabled: !copy_now, onchange: move |event| trash_source.set(event.checked()) }
                        span { "{t.install_option_trash_source}" }
                    }
                }
                // ── Keep updated ───────────────────────────────────────
                div { class: "install-section",
                    span { class: "install-section-heading", "{t.install_section_updates}" }
                    div { class: "install-interval-row",
                        span { class: "install-interval-label", "{t.update_interval_label}" }
                        SakuraSelect {
                            aria_label: t.update_interval_label.to_string(),
                            value: update_interval_days.to_string(),
                            options: interval_options,
                            disabled: false,
                            upward: true,
                            onchange: move |value: String| {
                                if let Ok(days) = value.parse::<u64>() {
                                    on_set_update_interval.call(days);
                                }
                            },
                        }
                    }
                    p { class: "install-interval-caption", "{t.update_interval_caption}" }
                }
                if !note.is_empty() { p { class: "install-note", "{note}" } }
            }
            div { class: "install-dialog-actions",
                button {
                    class: "update-icon-button no",
                    r#type: "button",
                    disabled: busy,
                    aria_label: "{t.install_cancel}",
                    onclick: move |_| on_close.call(()),
                    span { class: "update-icon", "✗" }
                    span { class: "update-label", "{t.install_cancel}" }
                }
                button {
                    class: "update-icon-button ok",
                    r#type: "button",
                    disabled: busy,
                    aria_label: "{t.install_confirm}",
                    onclick: move |_| {
                        on_install.call(confirm_options());
                        on_close.call(());
                    },
                    span { class: "update-icon", "✓" }
                    span { class: "update-label", "{t.install_confirm}" }
                }
            }
        }
    }
}

/// Segmented filter selector (Traffic Watch route filters, endpoint modes).
/// Each chip is a (display label, selection value) pair so the visible text
/// can be localised while the stored value stays stable.
#[component]
pub fn FilterChips(
    aria_label: String,
    options: Vec<(String, String)>,
    active: String,
    on_select: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "filter-chips", role: "group", aria_label: "{aria_label}",
            for (option, select_value) in options {
                button {
                    key: "{select_value}",
                    class: if select_value == active { "filter-chip active" } else { "filter-chip" },
                    r#type: "button",
                    aria_pressed: if select_value == active { "true" } else { "false" },
                    onclick: move |_| on_select.call(select_value.clone()),
                    "{option}"
                }
            }
        }
    }
}

/// Label/value pair row shared by detail panels.
#[component]
pub fn KeyValueRow(label: String, value: String) -> Element {
    rsx! {
        div { class: "env-row", span { "{label}" } strong { "{value}" } }
    }
}
