//! The finding menu — the global search-and-filter overlay (Ctrl+F).
//!
//! Opened with Ctrl+F from anywhere, including while a text field is focused.
//! Typing filters one combined index: navigation pages, monitored targets,
//! mirrors, Traffic-watch processes and glossary terms. Enter jumps to the
//! chosen page and selects the row; Esc closes the overlay.
//!
//! v0.4.3: the bottom row is a set of toggle boxes — one per result kind
//! (page / target / mirror / process / term). Switching a kind off hides its
//! results entirely, e.g. pages can be silenced so only targets match. The
//! selection lives in the App shell so it survives closing and reopening the
//! overlay.
//!
//! v0.5.1: rows are ONE line — the name anchors the left edge of the row
//! while the kind word and the technical detail (e.g. 8.8.8.8) sit on the
//! right edge, the address directly in front of the kind; every kind keeps
//! its own colour, the same colour its filter box carries in the bottom
//! row (page primary, target secondary, mirror error-red, process ok,
//! term warn). The resting placeholder is a single word ("find") that
//! becomes the active "finding…" while the empty field is focused; the
//! magnifier glyph lights up while a query is typed; nothing is drawn
//! under the query row.
//!
//! v0.5.2: the index reaches the whole app, not just pages and rows —
//! every settings field (theme, language, controls, intervals, scan
//! groups, proxy…) and every notable page section title is searchable.
//! Page-kind entries carry a context ("page ~ settings · appearance") so
//! the kind chip says where the hit lives instead of a bare "page";
//! activating a settings hit jumps straight to its category and scrolls
//! the exact control row into view.

// The search index, matching rule and data types are owned by the shared
// core (`sakura-netscope_core::search`) so GUI and TUI use one engine
// (Blueprint §21.4/§22.8). This module keeps only the GUI overlay component
// and re-exports the shared types at their historical paths.
pub use crate::search::{
    MAX_RESULTS, SearchEntry, SearchKind, SearchTarget, build_search_entries, entry_matches,
    kind_enabled,
};

use crate::i18n::Texts;
use dioxus::prelude::*;

/// Scroll the highlighted result (or the page row selected through the
/// overlay) into view after the next paint. v0.5.4: the same script also
/// lands a short glow on the row (`.row-glow`, removed after the animation
/// window) — the user asked for the chosen item to glow, both while moving
/// through the overlay results and after the jump selects a page row.
fn scroll_selected_into_view(selector: &str) {
    let script = format!(
        "const row = document.querySelector('{selector}'); if (row) {{ row.scrollIntoView({{ block: \"center\" }}); row.classList.add('row-glow'); setTimeout(() => row.classList.remove('row-glow'), 1600); }}"
    );
    let _ = document::eval(&script);
}

/// The overlay itself: a centered card with one query field on top and the
/// filtered result list below. Arrow keys and Enter are handled inside the
/// field's own keydown handler, so they never collide with the global
/// shortcut listener (which leaves plain keys to focused fields anyway).
#[component]
pub fn FindingMenu(
    entries: Vec<SearchEntry>,
    open: Signal<bool>,
    query: Signal<String>,
    /// v0.4.3: which result kinds are switched on. Owned by the App shell so
    /// the choice persists between overlay opens.
    kind_filter: Signal<Vec<SearchKind>>,
    t: Texts,
    on_activate: EventHandler<SearchTarget>,
) -> Element {
    let mut selected = use_signal(|| 0usize);
    // v0.5.0: the empty field shows the active "finding…" placeholder only
    // while it holds the focus; the resting placeholder is the short "find".
    let mut field_focused = use_signal(|| false);
    let searching = !query.read().is_empty();
    let placeholder = if *field_focused.read() && !searching {
        t.search_placeholder_active
    } else {
        t.search_placeholder
    };
    // Focus the query field every time the overlay opens.
    use_effect(move || {
        if *open.read() {
            let _ = document::eval(
                r#"const field = document.querySelector('[data-finding-input]'); if (field) { field.focus(); }"#,
            );
        }
    });
    let needle = query.read().to_lowercase();
    // Kinds that actually have entries — the toggle row only offers those,
    // so e.g. a Windows machine without mirror entries sees no dead chip.
    let present_kinds: Vec<SearchKind> = SearchKind::ALL
        .into_iter()
        .filter(|kind| entries.iter().any(|entry| entry.kind == *kind))
        .collect();
    let active_filter = kind_filter.read().clone();
    let rows: Vec<SearchEntry> = entries
        .iter()
        .filter(|entry| entry_matches(entry, &needle))
        .filter(|entry| kind_enabled(&active_filter, entry.kind))
        .take(MAX_RESULTS)
        .cloned()
        .collect();
    // Clamp without writing during render; query changes reset the selection.
    let selected_row = (*selected.read()).min(rows.len().saturating_sub(1));
    let mut activate = move |target: SearchTarget| {
        open.set(false);
        query.set(String::new());
        selected.set(0);
        on_activate.call(target);
    };
    let key_rows = rows.clone();
    rsx! {
        div { class: "finding-overlay", onclick: move |_| open.set(false),
            div {
                class: "finding-card",
                role: "dialog",
                aria_label: "{t.search_and_filter}",
                onclick: move |event: MouseEvent| event.stop_propagation(),
                div { class: if searching { "finding-input-row active" } else { "finding-input-row" },
                    span { class: "finding-glyph", "⌕" }
                    input {
                        class: "finding-input",
                        "data-finding-input": "true",
                        r#type: "text",
                        placeholder: "{placeholder}",
                        value: "{query}",
                        onfocus: move |_| field_focused.set(true),
                        onblur: move |_| field_focused.set(false),
                        oninput: move |event: FormEvent| {
                            query.set(event.value());
                            selected.set(0);
                        },
                        onkeydown: move |event: KeyboardEvent| {
                            let rows = key_rows.clone();
                            match event.key() {
                                Key::ArrowUp => {
                                    event.prevent_default();
                                    if !rows.is_empty() {
                                        selected.set(selected_row.saturating_sub(1));
                                        scroll_selected_into_view("[data-finding-row]");
                                    }
                                }
                                Key::ArrowDown => {
                                    event.prevent_default();
                                    if !rows.is_empty() {
                                        selected.set((selected_row + 1).min(rows.len() - 1));
                                        scroll_selected_into_view("[data-finding-row]");
                                    }
                                }
                                Key::Enter => {
                                    event.prevent_default();
                                    if let Some(entry) = rows.get(selected_row) {
                                        activate(entry.target.clone());
                                    }
                                }
                                Key::Escape => {
                                    event.prevent_default();
                                    open.set(false);
                                }
                                _ => {}
                            }
                        },
                    }
                }
                if rows.is_empty() {
                    div { class: "finding-empty",
                        span { class: "empty-flower", aria_hidden: "true", "✿" }
                        strong { "{t.search_no_results}" }
                        p { "{t.search_no_results_detail}" }
                    }
                } else {
                    div { class: "finding-results", role: "listbox", aria_label: "{t.search_and_filter}",
                        for (row_index, entry) in rows.iter().enumerate() {
                            {
                                let is_selected = row_index == selected_row;
                                let kind_css = entry.kind.css();
                                let target = entry.target.clone();
                                let label = entry.label.clone();
                                let detail = entry.detail.clone();
                                let empty_detail = entry.detail.is_empty();
                                // v0.5.2: the kind chip says where the hit
                                // lives — "page ~ settings · appearance" —
                                // instead of a bare kind word.
                                let kind_text = match entry.context.as_deref() {
                                    Some(context) => {
                                        format!("{} ~ {}", entry.kind.label(&t), context)
                                    }
                                    None => entry.kind.label(&t).to_string(),
                                };
                                rsx! {
                                    button {
                                        key: "{row_index}-{label}",
                                        class: if is_selected { "finding-row selected" } else { "finding-row" },
                                        role: "option",
                                        aria_selected: if is_selected { "true" } else { "false" },
                                        "data-finding-row": is_selected.then_some("true"),
                                        onclick: move |_| activate(target.clone()),
                                        // v0.5.1: one line — name on the left,
                                        // address directly in front of the kind
                                        // word on the right, kind colour matches
                                        // its filter box below.
                                        span { class: "finding-row-label", "{label}" }
                                        if !empty_detail { span { class: "finding-row-detail", "{detail}" } }
                                        span { class: "finding-kind {kind_css}", "{kind_text}" }
                                    }
                                }
                            }
                        }
                    }
                }
                // v0.4.3: the bottom row replaces the old "↑↓ move · Enter open
                // · Esc close" hint with toggle boxes for the result kinds.
                // Switching a kind off hides its results immediately — the
                // page can be silenced so only targets show, and so on.
                div { class: "finding-kinds", role: "group", aria_label: "Result kind filters",
                    for kind in present_kinds {
                        {
                            let kind_label = kind.label(&t);
                            let kind_css = kind.css();
                            let is_on = kind_enabled(&active_filter, kind);
                            let mut kind_filter = kind_filter;
                            rsx! {
                                button {
                                    key: "{kind_css}",
                                    class: if is_on { "finding-kind-toggle on {kind_css}" } else { "finding-kind-toggle {kind_css}" },
                                    r#type: "button",
                                    role: "switch",
                                    aria_checked: if is_on { "true" } else { "false" },
                                    aria_label: "{kind_label}",
                                    onclick: move |_| {
                                        let mut filter = kind_filter.read().clone();
                                        if filter.is_empty() {
                                            // First touch starts from "all on".
                                            filter = SearchKind::ALL.to_vec();
                                        }
                                        if let Some(position) = filter.iter().position(|value| *value == kind) {
                                            filter.remove(position);
                                        } else {
                                            filter.push(kind);
                                        }
                                        kind_filter.set(filter);
                                        selected.set(0);
                                    },
                                    span { class: "finding-kind-box", aria_hidden: "true" }
                                    "{kind_label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Selecting a page row through the overlay selects and scrolls to the row;
/// pages call this after applying a `SelectRow` request.
pub fn scroll_page_row_into_view() {
    scroll_selected_into_view("[data-selected-row]");
}
