//! The GUI bootstrap Requirements screen (Blueprint §21.9) — the first-run
//! face both the launcher's automatic gate and the explicit
//! `--requirements` flag open. Extracted from the shell so the product
//! shell stays presentation-only.
//!
//! Everything here is shared family infrastructure, carried over from the
//! reference implementation: the requirement columns, the live Language /
//! Theme / Material preferences, the Default-interface choice, the shared
//! InstallDialog and the Start action.

use dioxus::prelude::*;

use crate::i18n::{Language, texts};
use crate::model::Settings;
use crate::persistence::AppPaths;
use crate::services;
use crate::theme::{
    Appearance, catalog::themes, material::{MaterialStyle, MATERIAL_TRANSPARENCY_PERCENT, resolve_material},
    resolve_appearance_mode, resolve_theme,
};
use crate::ui::components::{ActionButton, InstallDialog, Island, SakuraSelect};
use crate::ui::petals::{PetalControl, PetalMotionMode, PetalPalette, PetalSurface, WaterfallKind};
use crate::ui::shell::{ContentMidgroundLayer, WindowControlsIsland};
use super::{App, BundledStylesheet, RevealWindow};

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
        services::requirements::frontend_gate(sakura_starter_core::cli::Frontend::Gui, &rows);
    let tui_blocked =
        services::requirements::frontend_gate(sakura_starter_core::cli::Frontend::Tui, &rows);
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
        document::Title { "Sakura Starter — Setup" }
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
                                if sakura_starter_core::cli::BUILD_VARIANT
                                    == sakura_starter_core::cli::BuildVariant::Both {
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
                                            match sakura_starter_core::services::handoff::find_frontend_binary(
                                                sakura_starter_core::cli::Frontend::Tui,
                                            ) {
                                                Ok(binary) => {
                                                    if let Err(error) = crate::platform::launch_program_in_terminal(
                                                        "Sakura Starter — Terminal",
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
