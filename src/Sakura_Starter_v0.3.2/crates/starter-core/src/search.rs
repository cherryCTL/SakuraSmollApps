//! The shared Find index — one search engine for both frontends
//! (Blueprint §21.4 / §22.8).
//!
//! `build_search_entries()` indexes navigation pages, page sections and
//! every settings field. Matching (`entry_matches`) is a plain
//! case-insensitive substring test on label/detail/context — bounded, cheap
//! and identical for GUI and TUI. The GUI renders it as the Ctrl+F overlay;
//! the TUI renders it as its terminal Find view. Neither frontend owns its
//! own matching rule.
//!
//! A product built on the Starter EXTENDS the index with its own entry
//! kinds (its library rows, its documents, …) by adding a `SearchKind`
//! variant and feeding entries in — the shared machinery below never
//! changes shape.

use crate::i18n::Texts;
use crate::model::Settings;
use crate::pages::AppPage;

/// Maximum entries rendered in the results list; the index itself stays
/// small (pages + sections + settings), so this only guards the
/// pathological case.
pub const MAX_RESULTS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchKind {
    Page,
}

impl SearchKind {
    pub fn label(self, t: &Texts) -> &'static str {
        match self {
            Self::Page => t.search_kind_page,
        }
    }
    /// Stable semantic class name (matches the GUI CSS tokens and the TUI
    /// role mapping; both frontends colour kinds identically).
    pub fn css(self) -> &'static str {
        match self {
            Self::Page => "page",
        }
    }
    /// All kinds, in the fixed order the filter row renders them.
    pub const ALL: [Self; 1] = [Self::Page];
}

/// What happens when the entry is activated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchTarget {
    /// Jump straight to a page.
    Page(AppPage),
    /// Open the Settings view on one category and scroll to the exact
    /// control row (its setting anchor).
    Setting { category: String, anchor: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchEntry {
    pub kind: SearchKind,
    pub label: String,
    pub detail: String,
    /// Where the entry lives, shown after the kind word
    /// ("page ~ settings · appearance").
    pub context: Option<String>,
    pub target: SearchTarget,
}

/// Build the searchable index from the live application state.
pub fn build_search_entries(settings: &Settings, t: &Texts) -> Vec<SearchEntry> {
    let mut entries: Vec<SearchEntry> = crate::shortcuts::navigation_pages()
        .into_iter()
        .map(|page| SearchEntry {
            kind: SearchKind::Page,
            label: page.label(t).to_string(),
            detail: String::new(),
            context: Some(page.label(t).to_string()),
            target: SearchTarget::Page(page),
        })
        .collect();
    // Page sections and settings fields join the index — the find box can
    // answer "theme" with the theme setting row.
    entries.extend(section_entries(t));
    entries.extend(setting_entries(settings, t));
    entries
}

/// The notable section titles of each page, indexed as page-kind hits whose
/// context names their page — "text from the whole app" without indexing
/// every literal string on screen.
fn section_entries(t: &Texts) -> Vec<SearchEntry> {
    let sections: &[(&'static str, AppPage)] = &[
        (t.registered_shortcuts, AppPage::Shortcuts),
        (t.info, AppPage::About),
        (t.theme_surfaces, AppPage::Settings),
        (t.animation_label, AppPage::Settings),
        (t.typography, AppPage::Settings),
        (t.sound_island, AppPage::Settings),
    ];
    sections
        .into_iter()
        .map(|(label, page)| SearchEntry {
            kind: SearchKind::Page,
            label: (*label).to_string(),
            detail: String::new(),
            context: Some(page.label(t).to_string()),
            target: SearchTarget::Page(*page),
        })
        .collect()
}

/// Every settings field, indexed under its category with the anchor the
/// Settings view scrolls to. Searching "theme" lands on the theme setting.
fn setting_entries(_settings: &Settings, t: &Texts) -> Vec<SearchEntry> {
    let appearance = format!("{} · {}", t.nav_settings, t.category_appearance);
    let fields: &[(&'static str, &str, &str)] = &[
        // Appearance — Theme & surfaces
        (t.theme_label, "appearance", "theme"),
        (t.mode_label, "appearance", "mode"),
        (t.material_style_label, "appearance", "material-style"),
        (t.control_style_label, "appearance", "window-control-style"),
        // Appearance — Animations
        (t.animation_level_label, "appearance", "animation-level"),
        (t.waterfall_animation_label, "appearance", "waterfall-animation"),
        (t.reduced_motion, "appearance", "reduced-motion"),
        (t.sidebar_waterfall_label, "appearance", "sidebar-waterfall"),
        (t.content_waterfall_label, "appearance", "content-waterfall"),
        // Appearance — Font & language
        (t.language_label, "appearance", "language"),
        (t.density_label, "appearance", "density"),
        (t.font_size_label, "appearance", "font-size"),
        (t.line_height_label, "appearance", "line-height"),
        // Appearance — Sound
        (t.sound_volume_label, "appearance", "sound-volume"),
        (t.sound_click_label, "appearance", "sound-clicks"),
        (t.sound_completion_label, "appearance", "sound-completions"),
        (t.sound_notify_label, "appearance", "sound-notify"),
        (t.sound_customize_button, "appearance", "sound-customize"),
    ];
    fields
        .into_iter()
        .map(|(label, category, anchor)| SearchEntry {
            kind: SearchKind::Page,
            label: (*label).to_string(),
            detail: String::new(),
            context: Some(appearance.clone()),
            target: SearchTarget::Setting {
                category: (*category).to_string(),
                anchor: (*anchor).to_string(),
            },
        })
        .collect()
}

/// The shared matching rule: a hit when the needle appears in the label,
/// the technical detail or the context — case-insensitively, because BOTH
/// sides are lowercased HERE (the rule owns its own case folding; the
/// frontends hand the raw filter text over). An empty needle matches
/// everything, bounded by the frontend's result cap.
pub fn entry_matches(entry: &SearchEntry, needle: &str) -> bool {
    let needle = needle.to_lowercase();
    needle.is_empty()
        || entry.label.to_lowercase().contains(&needle)
        || entry.detail.to_lowercase().contains(&needle)
        || entry
            .context
            .as_deref()
            .is_some_and(|context| context.to_lowercase().contains(&needle))
}

/// Whether one result kind is currently visible. An unknown/empty filter list
/// means "everything on" — a view must never render zero results just
/// because the filter state was never initialised.
pub fn kind_enabled(filter: &[SearchKind], kind: SearchKind) -> bool {
    filter.is_empty() || filter.contains(&kind)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Language, texts};

    #[test]
    fn index_covers_pages_and_settings() {
        let settings = Settings::default();
        let t = texts(Language::En);
        let entries = build_search_entries(&settings, t);
        assert!(
            entries
                .iter()
                .any(|entry| matches!(entry.target, SearchTarget::Page(_)))
        );
        assert!(entries.iter().any(|entry| entry.kind == SearchKind::Page
            && matches!(entry.target, SearchTarget::Setting { .. })));
    }

    #[test]
    fn matching_is_case_insensitive_across_label_and_detail() {
        let entry = SearchEntry {
            kind: SearchKind::Page,
            label: "Theme".into(),
            detail: "violet-purple".into(),
            context: None,
            target: SearchTarget::Setting {
                category: "appearance".into(),
                anchor: "theme".into(),
            },
        };
        assert!(entry_matches(&entry, "theme"));
        assert!(entry_matches(&entry, "violet"));
        assert!(entry_matches(&entry, ""));
        assert!(!entry_matches(&entry, "proxy"));
    }

    #[test]
    fn empty_filter_means_all_kinds_on() {
        assert!(kind_enabled(&[], SearchKind::Page));
    }
}
