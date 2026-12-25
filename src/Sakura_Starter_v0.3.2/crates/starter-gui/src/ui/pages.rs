//! The GUI pages of the shared application shell.
//!
//! Every page here is finished family infrastructure: the Settings page
//! (Appearance category + the Sound island and its customize page), the
//! About page (identity + the product-lifecycle action row), the Shortcuts
//! reference (generated from the shared registry), the Uninstall page and
//! the SHOWCASE — the first tab's live reference of every shared visual
//! element. A product built on the Starter READS the Showcase (it exists
//! so the builder sees how each element is constructed), then DELETES it,
//! puts its own home page in the first tab and adds ITS pages as siblings
//! — the shared pages below stay exactly as they are.

use dioxus::prelude::*;

use crate::i18n::Texts;
use crate::model::Settings;
use crate::shortcuts::app_shortcuts;
use crate::theme::catalog::themes;
use crate::ui::components::{ActionButton, Dialog, InstallDialog, Island, SakuraSelect, StepperSetting};
use crate::ui::shell::AppPage;

// ── Showcase — the first tab's live element reference ────────────────────
//
// THIS PAGE IS FOR THE BUILDER (human or AI). It carries ONE live sample
// of every shared visual element, in its own island, so a product built on
// the Starter sees exactly how each element is constructed before it
// replaces this page with the product's own home:
//
//   Island        — the titled card surface every page is made of
//                   (`Island`; its heading IS the "title bar" sample);
//   Button        — `ActionButton` / the `action-button` class;
//   Toggle        — `ToggleSetting` (the checkbox + track pattern);
//   Slider        — the `setting-field range-field` + `range-input` hand
//                   pattern (label · live value · the input itself);
//   Input box     — the `setting-field` + text `input` pattern (with
//                   `stop_propagation` so shortcuts stay live);
//   Dropdown      — `SakuraSelect` (the family select, options + value);
//   Stepper       — `StepperSetting` (the ‹ value › ring control);
//   Dialog        — `Dialog` (the modal surface + its Close button).
//
// Every sample is LIVE — press the button, flip the toggle, drag the
// slider, type in the box, open the dropdown, walk the stepper, open and
// close the dialog. The state is local (use_signal) and nothing here
// persists.
//
// A product built on the Starter DELETES this page (and the TUI's
// `screens/showcase.rs` twin), renames the first tab to its own home and
// builds its pages from these elements. That rule is family law — see the
// Blueprint's Showcase protocol and `agent/AGENTS.md`.

/// The first tab: one live sample of every shared visual element.
#[component]
pub fn ShowcasePage(t: Texts) -> Element {
    // The samples' live state — local, transient, never persisted.
    let mut button_pressed = use_signal(|| false);
    let mut toggle_on = use_signal(|| true);
    let mut slider_value = use_signal(|| 60);
    let mut input_text = use_signal(String::new);
    let mut select_value = use_signal(|| "first".to_string());
    let mut stepper_value = use_signal(|| 2);
    let mut dialog_open = use_signal(|| false);

    let select_options: Vec<(String, String)> = vec![
        ("first".to_string(), t.show_opt_one.to_string()),
        ("second".to_string(), t.show_opt_two.to_string()),
        ("third".to_string(), t.show_opt_three.to_string()),
    ];
    let slider_label = format!(
        "{} · {}",
        t.show_slider,
        t.percent(*slider_value.read() as f64)
    );

    rsx! {
        div { class: "page-stack showcase-page",
            p { class: "muted-copy showcase-intro", "{t.show_intro}" }
            div { class: "settings-card-grid personalization-grid",
                // ── The ISLAND itself: the titled card surface. ──
                Island { title: t.show_island.to_string(),
                    // The key–value row — the island's most common content.
                    crate::ui::components::KeyValueRow {
                        label: t.show_island.to_string(),
                        value: t.show_intro.to_string(),
                    }
                }
                // ── The BUTTON. ──
                Island { title: t.show_button.to_string(),
                    div { class: "setting-field",
                        ActionButton {
                            label: t.show_button.to_string(),
                            onclick: move |_| button_pressed.set(true),
                        }
                        if *button_pressed.read() {
                            p { class: "muted-copy", "{t.show_pressed}" }
                        }
                    }
                }
                // ── The TOGGLE. ──
                Island { title: t.show_toggle.to_string(),
                    ToggleSetting {
                        id: Some("showcase-toggle".to_string()),
                        title: t.show_toggle,
                        detail: "",
                        checked: *toggle_on.read(),
                        onchange: move |value| toggle_on.set(value),
                    }
                }
                // ── The SLIDER. ──
                Island { title: t.show_slider.to_string(),
                    div { class: "setting-field range-field", "data-setting-id": "showcase-slider",
                        label { "{slider_label}" }
                        input {
                            onkeydown: move |event| event.stop_propagation(),
                            class: "range-input", r#type: "range",
                            min: "0", max: "100", step: "5",
                            value: "{slider_value}",
                            oninput: move |event| {
                                if let Ok(value) = event.value().parse::<i64>() {
                                    slider_value.set(value);
                                }
                            }
                        }
                    }
                }
                // ── The INPUT BOX. ──
                Island { title: t.show_input.to_string(),
                    div { class: "setting-field", "data-setting-id": "showcase-input",
                        input {
                            class: "text-input",
                            r#type: "text",
                            placeholder: "{t.show_input_placeholder}",
                            value: "{input_text}",
                            onkeydown: move |event| event.stop_propagation(),
                            oninput: move |event| input_text.set(event.value()),
                        }
                    }
                }
                // ── The DROPDOWN. ──
                Island { title: t.show_select.to_string(),
                    div { class: "setting-field",
                        SakuraSelect {
                            aria_label: t.show_select.to_string(),
                            value: select_value.read().clone(),
                            options: select_options,
                            disabled: false,
                            onchange: move |value| select_value.set(value),
                        }
                    }
                }
                // ── The STEPPER. ──
                Island { title: t.show_stepper.to_string(),
                    StepperSetting {
                        label: t.show_stepper.to_string(),
                        value: format!("{}", stepper_value.read()),
                        on_previous: move |_| stepper_value.with_mut(|value| *value = (*value - 1).max(0)),
                        on_next: move |_| stepper_value.with_mut(|value| *value = (*value + 1).min(9)),
                    }
                }
                // ── The DIALOG. ──
                Island { title: t.show_dialog.to_string(),
                    div { class: "setting-field",
                        ActionButton {
                            label: t.show_dialog.to_string(),
                            onclick: move |_| dialog_open.set(true),
                        }
                    }
                }
            }
        }
        if *dialog_open.read() {
            Dialog {
                title: t.show_dialog.to_string(),
                on_close: move |_| dialog_open.set(false),
                p { class: "muted-copy", "{t.show_intro}" }
                div { class: "about-actions",
                    ActionButton {
                        label: t.close.to_string(),
                        onclick: move |_| dialog_open.set(false),
                    }
                }
            }
        }
    }
}

// ── Settings — the shared shell's settings page (Appearance) ─────────────

/// The Settings page. The Starter ships exactly ONE category — Appearance
/// (the theme and surface family, the animation family, the reading /
/// layout dials and the Sound island) — and the category rail stays so a
/// product adds ITS categories beside it without touching the page's
/// structure.
#[component]
pub fn SettingsPage(
    settings: Settings,
    save_error: String,
    t: Texts,
    on_save: EventHandler<Settings>,
    /// Deep-link pushed by the Search overlay — (category tab,
    /// `data-setting-id` row) to open and scroll to.
    focus: Signal<Option<(String, String)>>,
) -> Element {
    let mut category = use_signal(|| "appearance".to_string());
    let selected_category = category.read().clone();
    // The Sound customize page's open state — a content-level sub-page of
    // Settings. Navigating away from Settings unmounts this component, so
    // the state resets cleanly; the Back button (or any category tab)
    // also closes it.
    let mut customize_sound_open = use_signal(|| false);
    let customize_open_now = *customize_sound_open.read();
    // Esc returns from the Sound customize sub-page to the settings tabs —
    // the page-scoped request bus the WebView's keyboard listener feeds;
    // with the sub-page closed the request is a clean no-op.
    let mut shortcut_bus = use_context::<Signal<Vec<crate::shortcuts::ShortcutRequest>>>();
    use_effect(move || {
        let requests = shortcut_bus.read().clone();
        if requests.is_empty() {
            return;
        }
        shortcut_bus.write().clear();
        for request in requests {
            if request == crate::shortcuts::ShortcutRequest::Escape
                && *customize_sound_open.read()
            {
                customize_sound_open.set(false);
            }
        }
    });
    // The category list: the shared Appearance category, plus the slots a
    // product fills with its own categories.
    let categories = [("appearance", t.category_appearance)];
    // A search hit on a settings field lands here — switch the category
    // tab (closing the customize sub-page with it), then scroll the exact
    // row into view (after the tab's content has painted) and pulse it
    // once.
    use_effect(move || {
        let pending = focus.read().clone();
        if let Some((target_category, anchor)) = pending {
            category.set(target_category);
            customize_sound_open.set(false);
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
                    for (id, label) in categories {
                        button {
                            class: if selected_category == id && !customize_open_now { "settings-category active" } else if customize_open_now { "settings-category" } else { "settings-category" },
                            aria_current: if selected_category == id && !customize_open_now { "page" } else { "false" },
                            onclick: move |_| { category.set(id.to_string()); customize_sound_open.set(false); },
                            span { class: "settings-category-copy", strong { "{label}" } }
                        }
                    }
                }
                div { class: "settings-content",
                    // The Sound customize page replaces the tab content
                    // while open (the category rail stays put — picking any
                    // tab is also the way back).
                    if customize_open_now {
                        SoundCustomizePage {
                            settings: settings.clone(),
                            t,
                            on_save,
                            on_close: move |_| customize_sound_open.set(false),
                        }
                    } else {
                        {match selected_category.as_str() {
                            _ => rsx! { AppearanceSettings { settings: settings.clone(), t, on_save, on_customize_sound: move |_| customize_sound_open.set(true) } },
                        }}
                    }
                }
            }
        }
    }
}

/// The Appearance category — every shared appearance and theme control,
/// carried over from the reference implementation: the Theme & surfaces
/// island, the Animations island, the Font & language island and the
/// Sound island. The island order and the per-island rhythm (dropdowns
/// first, then sliders, then buttons/toggles) are the family pattern; a
/// product's own categories follow the same rhythm.
#[component]
fn AppearanceSettings(
    settings: Settings,
    t: Texts,
    on_save: EventHandler<Settings>,
    /// Opens the Sound customize sub-page (the Sound island's last row).
    on_customize_sound: EventHandler<()>,
) -> Element {
    let theme_list = themes();
    let theme_options: Vec<(String, String)> = theme_list
        .iter()
        .map(|theme| (theme.slug.to_string(), t.theme_name(theme.name).to_string()))
        .collect();
    // Three appearance modes — dark, light, and system, which follows the
    // desktop's own colour scheme (re-checked while the app runs).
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
    // The window-control family picker — three families ride the one
    // persisted field: "normal" — the sakura ✿, the unchanged default look
    // —, "classic" — the Windows-style caption family — and "traffic" — the
    // macOS traffic-light family. The buttons' GEOMETRY never changes with
    // the family: identical 21px hit targets, 8px gaps and dock box in all
    // three; the MATERIAL repaints whichever family is active.
    let control_style_options: Vec<(String, String)> = vec![
        ("normal".to_string(), t.opt_control_normal.to_string()),
        ("classic".to_string(), t.opt_control_classic.to_string()),
        ("traffic".to_string(), t.opt_control_traffic.to_string()),
    ];
    // The MATERIAL STYLE picker — the physical character of the surfaces
    // (Default — the historical opaque Sakura surfaces / Aero — translucent
    // theme-tinted glass / Aqua — glossy polished enamel). Exactly three
    // options, the existing SakuraSelect conventions, and the SAME save
    // path as every other setting — picking one applies and persists
    // immediately, theme and appearance untouched.
    let material_options: Vec<(String, String)> = vec![
        ("default".to_string(), t.opt_material_default.to_string()),
        ("aero".to_string(), t.opt_material_aero.to_string()),
        ("aqua".to_string(), t.opt_material_aqua.to_string()),
    ];
    // The animation ladder — full / half / minimum / off — and every rung
    // is a PRESET WRITER: picking one also writes the per-surface toggles
    // so the select and the toggles never tell two different stories.
    let animation_options: Vec<(String, String)> = vec![
        ("full".to_string(), t.opt_anim_full.to_string()),
        ("half".to_string(), t.opt_anim_half.to_string()),
        ("minimum".to_string(), t.opt_anim_minimum.to_string()),
        ("off".to_string(), t.opt_anim_off.to_string()),
    ];
    // The waterfall ANIMATION family picker — which family BOTH waterfall
    // surfaces fly (flower / bubble / blink / rain / snow). ONE choice
    // speaks for BOTH surfaces: they are one waterfall system.
    let waterfall_animation_options: Vec<(String, String)> = vec![
        ("flower".to_string(), t.opt_waterfall_flower.to_string()),
        ("bubble".to_string(), t.opt_waterfall_bubble.to_string()),
        ("blink".to_string(), t.opt_waterfall_blink.to_string()),
        ("rain".to_string(), t.opt_waterfall_rain.to_string()),
        ("snow".to_string(), t.opt_waterfall_snow.to_string()),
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
    // The font size rides a slider; the live value rides the label.
    let font_size_label = format!(
        "{} · {} {}",
        t.font_size_label,
        t.num(settings.font_size),
        t.unit_px
    );

    let theme_settings = settings.clone();
    let appearance_settings = settings.clone();
    let control_style_settings = settings.clone();
    // The material picker's own save clone.
    let material_settings = settings.clone();
    // The Animations island's own save clones.
    let animation_level_settings = settings.clone();
    let reduced_motion_settings = settings.clone();
    let sidebar_waterfall_settings = settings.clone();
    let content_waterfall_settings = settings.clone();
    let waterfall_animation_settings = settings.clone();
    let scale_settings = settings.clone();
    let density_settings = settings.clone();
    let font_size_settings = settings.clone();
    let line_height_settings = settings.clone();
    let language_settings = settings.clone();
    // The Sound island's own save clones.
    let sound_volume_settings = settings.clone();
    let sound_click_settings = settings.clone();
    let sound_completion_settings = settings.clone();
    let sound_notify_settings = settings.clone();
    // The Sound island's slider label — the live value rides the label.
    let sound_volume_label = format!(
        "{} · {}",
        t.sound_volume_label,
        t.percent(settings.sound_volume_percent as f64)
    );

    rsx! {
        // The island ORDER — Theme & surfaces → Animations → Font & language
        // — and inside EVERY island the control order is one rhythm:
        // DROPDOWNS first, then SLIDERS, then BUTTONS/TOGGLES. The grid
        // carries `personalization-grid` — the islands stretch to PERFECTLY
        // equal cards (the tallest island's height; see the CSS rule).
        div { class: "settings-card-grid personalization-grid",
            Island { title: t.theme_surfaces.to_string(),
                div { class: "setting-field", "data-setting-id": "theme", label { "{t.theme_label}" }
                    SakuraSelect { aria_label: "Theme".to_string(), value: settings.theme.clone(), options: theme_options, disabled: false, onchange: move |value| { let mut next = theme_settings.clone(); next.theme = value; on_save.call(next); } }
                }
                div { class: "setting-field", "data-setting-id": "mode", label { "{t.mode_label}" }
                    SakuraSelect { aria_label: "Appearance mode".to_string(), value: settings.appearance.clone(), options: appearance_options, disabled: false, onchange: move |value| { let mut next = appearance_settings.clone(); next.appearance = value; on_save.call(next); } }
                }
                // The Material Style select — the material says what the
                // surfaces are made of. Picking a material writes the
                // material ALONE; the waterfall family and the
                // window-control family keep whatever the user set.
                div { class: "setting-field", "data-setting-id": "material-style", label { "{t.material_style_label}" }
                    SakuraSelect { aria_label: "Material style".to_string(), value: settings.material_style.clone(), options: material_options, disabled: false, onchange: move |value: String| { let mut next = material_settings.clone(); next.apply_material_preset(&value); on_save.call(next); } }
                }
                // The titlebar-button skin picker — the look swaps live, the
                // buttons' geometry never does.
                div { class: "setting-field", "data-setting-id": "window-control-style", label { "{t.control_style_label}" }
                    SakuraSelect { aria_label: "Window control style".to_string(), value: settings.window_control_style.clone(), options: control_style_options, disabled: false, onchange: move |value| { let mut next=control_style_settings.clone(); next.window_control_style=value; on_save.call(next); } }
                }
            }
            // The ANIMATIONS island — the ladder select, the waterfall
            // family picker, then the toggle rows: reduce-motion governs
            // the UI micro-animations alone, and the two per-surface
            // waterfall switches (the sidebar's and the content panel's)
            // are the per-surface state the ladder's presets sync.
            Island { title: t.animation_label.to_string(),
                div { class: "setting-field", "data-setting-id": "animation-level", label { "{t.animation_level_label}" }
                    // Every rung is a preset writer — the select carries the
                    // level AND syncs the per-surface toggles: full → both
                    // waterfalls on, half → only the sidebar's, minimum /
                    // off → both off.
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
                // The WATERFALL ANIMATION picker — which family BOTH
                // waterfall surfaces fly. Picking another family re-cuts the
                // live waterfalls at once.
                div { class: "setting-field", "data-setting-id": "waterfall-animation", label { "{t.waterfall_animation_label}" }
                    SakuraSelect { aria_label: "Background animation".to_string(), value: settings.waterfall_animation.clone(), options: waterfall_animation_options, disabled: false, onchange: move |value| { let mut next = waterfall_animation_settings.clone(); next.waterfall_animation = value; on_save.call(next); } }
                }
                ToggleSetting { id: Some("reduced-motion".to_string()), title: t.reduced_motion, detail: t.reduced_motion_detail, checked: settings.reduced_motion, onchange: move |value| { let mut next=reduced_motion_settings.clone(); next.reduced_motion=value; on_save.call(next); } }
                ToggleSetting { id: Some("sidebar-waterfall".to_string()), title: t.sidebar_waterfall_label, detail: t.sidebar_waterfall_detail, checked: settings.sidebar_waterfall, onchange: move |value| {
                    let mut next = sidebar_waterfall_settings.clone();
                    next.sidebar_waterfall = value;
                    // The OFF rung is a hard master gate, so a waterfall
                    // turned back on while everything is off lifts the
                    // ladder to MINIMUM first — the gate opens, the UI
                    // animations return, and the toggle always does exactly
                    // what it says.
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
            // The FONT & LANGUAGE island — the reading-and-layout dials:
            // the language selector, the UI DENSITY dropdown and the
            // UI-SCALE slider, joining the font-size and line-height
            // sliders — the one island-wide rhythm: dropdowns first, then
            // sliders. Persian flips the whole interface to RTL.
            Island { title: t.typography.to_string(),
                div { class: "setting-field", "data-setting-id": "language", label { "{t.language_label}" }
                    SakuraSelect { aria_label: "Language".to_string(), value: settings.language.clone(), options: language_options, disabled: false, onchange: move |value| { let mut next = language_settings.clone(); next.language = value; on_save.call(next); } }
                }
                div { class: "setting-field", "data-setting-id": "density", label { "{t.density_label}" }
                    SakuraSelect { aria_label: "UI density".to_string(), value: settings.ui_density.clone(), options: density_options, disabled: false, onchange: move |value| { let mut next=density_settings.clone(); next.ui_density=value; on_save.call(next); } }
                }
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
                // The UI-SCALE slider closes the island as the last slider,
                // per the dropdowns-then-sliders rhythm.
                div { class: "setting-field range-field",
                    label { "{ui_scale_label}" }
                    input { onkeydown: move |event| event.stop_propagation(),
                        class: "range-input", r#type: "range", min: "80", max: "140", step: "5",
                        value: "{(settings.ui_scale * 100.0).round() as u16}",
                        oninput: move |event| { if let Ok(value)=event.value().parse::<f32>() { let mut next=scale_settings.clone(); next.ui_scale=value/100.0; on_save.call(next); } }
                    }
                }
            }
            // The SOUND island — the app's event sounds speak through the
            // system's own freedesktop sound theme (canberra-gtk-play),
            // never through bundled audio. One master volume slider, the
            // three family rows (the click family's switch, the
            // task-finished family's switch, the notify-send bridge) and
            // the customize button. The island rhythm is slider → toggles
            // → button.
            Island { title: t.sound_island.to_string(),
                div { class: "setting-field range-field", "data-setting-id": "sound-volume",
                    label { "{sound_volume_label}" }
                    input { onkeydown: move |event| event.stop_propagation(),
                        class: "range-input", r#type: "range", min: "0", max: "100", step: "5",
                        value: "{settings.sound_volume_percent}",
                        oninput: move |event| { if let Ok(value)=event.value().parse::<u64>() { let mut next=sound_volume_settings.clone(); next.sound_volume_percent=value; on_save.call(next); } }
                    }
                }
                ToggleSetting { id: Some("sound-clicks".to_string()), title: t.sound_click_label, detail: "", checked: settings.sound_click_enabled, onchange: move |value| { let mut next=sound_click_settings.clone(); next.sound_click_enabled=value; on_save.call(next); } }
                ToggleSetting { id: Some("sound-completions".to_string()), title: t.sound_completion_label, detail: "", checked: settings.sound_completion_enabled, onchange: move |value| { let mut next=sound_completion_settings.clone(); next.sound_completion_enabled=value; on_save.call(next); } }
                ToggleSetting { id: Some("sound-notify".to_string()), title: t.sound_notify_label, detail: "", checked: settings.sound_notify_enabled, onchange: move |value| { let mut next=sound_notify_settings.clone(); next.sound_notify_enabled=value; on_save.call(next); } }
                // The CUSTOMIZE button — the Sound island's last row and
                // single action. It opens the per-event sound + volume
                // page.
                div { class: "setting-field", "data-setting-id": "sound-customize",
                    ActionButton { label: t.sound_customize_button.to_string(), onclick: move |_| on_customize_sound.call(()) }
                }
            }
        }
    }
}

// ── About — identity + the product-lifecycle action row ──────────────────

/// Which of its three faces the FIRST About button wears: nothing installed
/// → the classic Install dialog; an install exists → the release check (the
/// update center's spinning blossom); an update waits (a declined startup
/// popup or a deferred release) → the offer's way back in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AboutAction {
    Install,
    Installed,
    Update,
}

/// The About page — the shared utility actions in the exact mandated order
/// (Install → Uninstall → Shortcuts → Switch to TUI) above the product
/// identity island (the brand block, the version row and the build facts).
/// The lifecycle actions are all real: the first button runs the shared
/// Install flow (or the release check / the waiting update), Uninstall opens
/// the cleanup page, Shortcuts opens the registry reference, and the switch
/// action performs the shared frontend restart (a full-build affordance).
#[component]
pub fn AboutPage(
    t: Texts,
    on_navigate: EventHandler<AppPage>,
    /// "Installed to …" note fed back after an install run.
    install_note: String,
    /// True while the install is running.
    install_busy: bool,
    /// Runs the user's install checkbox choices.
    on_install: EventHandler<crate::platform::desktop_entry::InstallOptions>,
    /// Note fed back from the frontend switch (failure explanation or
    /// progress).
    switch_note: String,
    /// True while the interface switch is being prepared.
    switch_busy: bool,
    /// The fourth About action — the shared persistent restart switch to the
    /// terminal interface of this same installed product.
    on_switch_interface: EventHandler<()>,
    /// Which of its three faces the FIRST About button wears.
    about_action: AboutAction,
    /// The Installed face's click — starts the release-source check (the
    /// update center's spinning-blossom dialog).
    on_check_update: EventHandler<()>,
    /// The Update face's click — re-opens the waiting update's offer (the
    /// declined startup plan or the deferred release).
    on_open_update: EventHandler<()>,
    /// The install dialog's scheduled-check interval (0 = never).
    update_interval_days: u64,
    /// Persists the scheduled-check interval choice.
    on_set_update_interval: EventHandler<u64>,
) -> Element {
    let version = t.digits(env!("CARGO_PKG_VERSION"));
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    // The in-app brand artwork is the ONE app icon (assets/icon.png) — in
    // every appearance; an unbundled icon keeps the text-only identity.
    let brand_icon = crate::gui_assets::brand_icon_data_uri();
    // The install dialog opens from the Install button and lives until
    // confirmed or cancelled. The dialog itself is the shared InstallDialog
    // component — the checkbox state lives inside it.
    let mut install_open = use_signal(|| false);
    rsx! {
        div { class: "page-stack about-page",
            // The shared utility actions in the exact mandated order —
            // Install → Uninstall → Shortcuts → Switch to TUI. The fourth
            // action invokes the shared frontend restart switch in the same
            // persistent mode as F1 and updates the saved Default Interface
            // setting.
            div { class: "about-actions",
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
                // The switch action is a FULL-BUILD affordance — a
                // single-frontend AppImage ships neither the button nor the
                // F1 chord. The slot collapses to nothing there.
                {about_switch_button(switch_busy, on_switch_interface, t)}
            }
            if !install_note.is_empty() && !*install_open.read() { p { class: "install-note", "{install_note}" } }
            if !switch_note.is_empty() { p { class: "install-note", "{switch_note}" } }
            Island { title: t.info.to_string(),
                // The brand block leads the Info island — the app's own
                // artwork on the left, the product name large beside it —
                // above the application version rows. The artwork is the
                // ONE app icon (assets/icon.png), in every appearance.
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
                    EnvRow { label: t.operating_system, value: os.to_string(), t }
                    EnvRow { label: t.architecture, value: arch.to_string(), t }
                    EnvRow { label: t.gui_toolkit, value: "Dioxus Desktop 0.7.10 / Ratatui 0.30.2".to_string(), t }
                    EnvRow { label: t.display_backend, value: crate::platform::display_session_hint().to_string(), t }
                    EnvRow { label: t.distribution, value: t.distribution_portable.to_string(), t }
                }
            }
        }
        if *install_open.read() {
            div { class: "context-menu-shield", onclick: move |_| install_open.set(false) }
            // The refreshed install dialog — one shared component (the
            // About page and the first-run Setup screen wear the same face).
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

/// The About row's fourth action — the persistent restart switch to the TUI.
/// Rendered ONLY by the full build (`sakura_variant_both`): a GUI-only or
/// TUI-only AppImage carries no sibling frontend, so the button and its F1
/// chord are compiled out entirely.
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

/// The single-frontend build's empty slot — the switch button and the F1
/// chord do not exist there, so the About row simply renders three actions.
#[cfg(not(sakura_variant_both))]
fn about_switch_button(
    _switch_busy: bool,
    _on_switch_interface: EventHandler<()>,
    _t: Texts,
) -> Element {
    VNode::empty()
}

// ── Shortcuts — the registry reference page ──────────────────────────────

/// Keyboard shortcut reference (mirrors the live registry in the Core).
/// No page-header / intro line — the island is the whole page, and every
/// binding renders its language-aware, physical-layout label.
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

// ── Uninstall — the cleanup page ─────────────────────────────────────────

/// The Uninstall / cleanup page: the removable-items section (per-item
/// checkboxes with sizes and paths), the backup switch — OFF by default —
/// which CUTS the app's own files to the Desktop instead of deleting them,
/// and the hairline action footer. Still no introductory copy, no warnings
/// — the page is its controls plus the farewell line.
#[component]
pub fn UninstallPage(
    items: Vec<crate::services::cleaner::CleanupItem>,
    removed_note: String,
    /// The backup run's own result note, shown beside the removal note.
    backup_note: String,
    busy: bool,
    t: Texts,
    on_clean: EventHandler<(Vec<String>, bool)>,
) -> Element {
    // Selection lives in a local signal keyed by item id; it survives
    // re-renders while the cleanup list refreshes after each run.
    let mut selected = use_signal(Vec::<String>::new);
    // The backup switch — OFF by default.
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

// ── Shared row atoms ─────────────────────────────────────────────────────

/// One label/value fact row (the About and Home identity islands).
#[component]
fn EnvRow(label: &'static str, value: String, t: Texts) -> Element {
    let _ = t;
    rsx! {
        div { class: "env-row", span { "{label}" } strong { dir: "auto", "{value}" } }
    }
}

/// A settings toggle row — a clean one-liner with the switch on the end.
/// `id` is the search deep-link anchor (`data-setting-id`).
#[component]
fn ToggleSetting(
    /// Search deep-link anchor (`data-setting-id`).
    id: Option<String>,
    title: &'static str,
    detail: &'static str,
    checked: bool,
    onchange: EventHandler<bool>,
    disabled: Option<bool>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    rsx! {
        label { class: if disabled { "toggle-setting disabled" } else { "toggle-setting" }, "data-setting-id": id,
            span { class: "toggle-copy", strong { "{title}" } if !detail.is_empty() { small { "{detail}" } } },
            input { onkeydown: move |event| event.stop_propagation(), r#type: "checkbox", checked, disabled, onchange: move |event| onchange.call(event.checked()) },
            span { class: "toggle-track" }
        }
    }
}

// ── The Sound customize page — one row per event ─────────────────────────

/// The SOUND CUSTOMIZE page — one page, opened by the Sound island's
/// «کاستومایز صدا» button, where every event carries its own volume on top
/// of the master slider, its preview button, the system theme-catalog
/// dropdown AND the «کاستوم» file picker (a picked theme name lands in the
/// same `sound_event_sounds` map a custom path rides, so picking a theme
/// sound after a custom file simply rebinds the event to the theme). No
/// intro, no counts, no hints — the reference implementation's own restyle.
#[component]
fn SoundCustomizePage(
    settings: Settings,
    t: Texts,
    on_save: EventHandler<Settings>,
    on_close: EventHandler<()>,
) -> Element {
    // Re-scan the system themes when the page mounts so the engine's
    // fallback chain stays fresh for a theme installed after startup.
    use_hook(|| sakura_starter_core::services::sound::refresh_sound_catalog());
    // The catalog options every row's theme dropdown shares.
    let entries = sakura_starter_core::services::sound::catalog_snapshot();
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
                        ActionButton { label: t.sound_customize_back.to_string(), onclick: move |_| on_close.call(()) }
                        ActionButton { label: t.sound_customize_reset.to_string(), onclick: move |_| on_reset() }
                    }
                },
                div { class: "sound-event-grid",
                    for event in sakura_starter_core::services::sound::ALL_EVENTS {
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

/// One customize row — the event's name, the optional custom-file chip, the
/// preview button, the theme-catalog dropdown, the «کاستوم» file picker,
/// and the event's own volume slider on top of the master.
#[component]
fn SoundEventRow(
    event: sakura_starter_core::services::sound::SoundEvent,
    settings: Settings,
    options: Vec<(String, String)>,
    t: Texts,
    on_save: EventHandler<Settings>,
) -> Element {
    let key = event.event_key();
    let custom_name = sakura_starter_core::services::sound::custom_file_binding(event, &settings)
        .and_then(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.to_string())
        });
    // The dropdown's live value — the THEME binding the event resolves to
    // (a custom file shadows playback, so the dropdown shows what the
    // theme chain would play without it; picking a name overwrites the
    // stored value and rebinds the event to the theme).
    let current = sakura_starter_core::services::sound::effective_binding_name(event, &settings);
    let volume = settings
        .sound_event_volumes
        .get(key)
        .copied()
        .unwrap_or(100);
    let volume_label = format!("{} · {}", t.sound_volume_label, t.percent(volume as f64));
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
                        sakura_starter_core::services::sound::force_play(
                            preview_event,
                            &preview_settings,
                        );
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
                            {
                                let mut next = pick_settings.clone();
                                next.sound_event_sounds.insert(
                                    pick_key.clone(),
                                    file.path().display().to_string(),
                                );
                                on_save.call(next);
                            }
                        });
                    },
                    "{t.sound_customize_custom}"
                }
            }
            div { class: "setting-field sound-event-pick",
                SakuraSelect {
                    aria_label: event.localized_name(&t).to_string(),
                    value: current,
                    options: options.clone(),
                    disabled: false,
                    onchange: move |value| {
                        // The chosen theme name is stored verbatim —
                        // rebinding the event (a custom file's absolute
                        // path is overwritten; an unavailable choice still
                        // resolves through the engine's fallback chain).
                        let mut next = change_settings.clone();
                        next.sound_event_sounds.insert(change_key.clone(), value);
                        on_save.call(next);
                    },
                }
            }
            div { class: "setting-field range-field",
                label { "{volume_label}" }
                input { onkeydown: move |event| event.stop_propagation(),
                    class: "range-input", r#type: "range", min: "0", max: "100", step: "5",
                    value: "{volume}",
                    oninput: move |event| {
                        if let Ok(value) = event.value().parse::<u64>() {
                            let mut next = volume_settings.clone();
                            if value == 100 {
                                // 100 is the default: dropping the row keeps
                                // the settings file clean and the master
                                // slider alone.
                                next.sound_event_volumes.remove(&volume_key);
                            } else {
                                next.sound_event_volumes.insert(volume_key.clone(), value);
                            }
                            on_save.call(next);
                        }
                    },
                }
            }
        }
    }
}
