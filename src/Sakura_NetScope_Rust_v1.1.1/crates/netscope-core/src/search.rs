//! The shared Find index — one search engine for both frontends
//! (Blueprint §21.4 / §22.8).
//!
//! `build_search_entries()` indexes navigation pages, page sections, every
//! settings field, monitored targets/mirrors, Traffic-watch processes and
//! glossary terms. Matching (`entry_matches`) is a plain case-insensitive
//! substring test on label/detail/context — bounded, cheap and identical for
//! GUI and TUI. The GUI renders it as the Ctrl+F overlay; the TUI renders it
//! as its terminal Find view. Neither frontend owns its own matching rule.

use crate::i18n::Texts;
use crate::model::{Provider, ProviderGroup, Settings, TrafficSnapshot};
use crate::pages::AppPage;

/// Maximum entries rendered in the results list; the index itself stays small
/// (pages + sections + settings + providers + processes + glossary terms),
/// so this only guards the pathological case.
pub const MAX_RESULTS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchKind {
    Page,
    Target,
    Mirror,
    Process,
    Term,
}

impl SearchKind {
    pub fn label(self, t: &Texts) -> &'static str {
        match self {
            Self::Page => t.search_kind_page,
            Self::Target => t.search_kind_target,
            Self::Mirror => t.search_kind_mirror,
            Self::Process => t.search_kind_process,
            Self::Term => t.search_kind_term,
        }
    }
    /// Stable semantic class name (matches the GUI CSS tokens and the TUI
    /// role mapping; both frontends colour kinds identically).
    pub fn css(self) -> &'static str {
        match self {
            Self::Page => "page",
            Self::Target => "target",
            Self::Mirror => "mirror",
            Self::Process => "process",
            Self::Term => "term",
        }
    }
    /// All kinds, in the fixed order the filter row renders them.
    pub const ALL: [Self; 5] = [
        Self::Page,
        Self::Target,
        Self::Mirror,
        Self::Process,
        Self::Term,
    ];
}

/// What happens when the entry is activated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchTarget {
    /// Jump straight to a page.
    Page(AppPage),
    /// Open the Settings view on one category and scroll to the exact
    /// control row (its setting anchor).
    Setting { category: String, anchor: String },
    /// Navigate to the row's page, then select and scroll to the row.
    Provider { page: AppPage, id: String },
    /// Navigate to Traffic watch and select the first matching process row.
    Process(String),
    /// Navigate to the Glossary/Learn view.
    Term,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchEntry {
    pub kind: SearchKind,
    pub label: String,
    pub detail: String,
    /// Where the entry lives, shown after the kind word
    /// ("page ~ settings · appearance", "page ~ traffic watch").
    pub context: Option<String>,
    pub target: SearchTarget,
}

/// Build the searchable index from the live application state. Hostnames are
/// only indexed outside privacy mode so hidden addresses cannot be probed
/// through the search overlay; process names are hidden by privacy mode too.
pub fn build_search_entries(
    providers: &[Provider],
    traffic: &TrafficSnapshot,
    settings: &Settings,
    t: &Texts,
) -> Vec<SearchEntry> {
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
    // answer "theme" with the theme setting and "inventory" with the Traffic
    // watch list.
    entries.extend(section_entries(t));
    entries.extend(setting_entries(t));
    for provider in providers.iter().filter(|p| p.enabled(settings)) {
        let is_mirror = provider.group == ProviderGroup::Mirrors;
        entries.push(SearchEntry {
            kind: if is_mirror {
                SearchKind::Mirror
            } else {
                SearchKind::Target
            },
            label: provider.name.clone(),
            detail: if settings.privacy_mode {
                String::new()
            } else {
                provider.host.clone()
            },
            context: None,
            target: SearchTarget::Provider {
                page: if is_mirror {
                    AppPage::Mirrors
                } else {
                    AppPage::Dashboard
                },
                id: provider.id.clone(),
            },
        });
    }
    if !settings.privacy_mode {
        let mut seen: Vec<&str> = Vec::new();
        for connection in &traffic.connections {
            if seen.contains(&connection.process.as_str()) {
                continue;
            }
            seen.push(&connection.process);
            entries.push(SearchEntry {
                kind: SearchKind::Process,
                label: connection.process.clone(),
                detail: String::new(),
                context: None,
                target: SearchTarget::Process(connection.process.clone()),
            });
        }
    }
    for (term, _) in t.glossary {
        entries.push(SearchEntry {
            kind: SearchKind::Term,
            label: (*term).to_string(),
            detail: String::new(),
            context: Some(t.nav_glossary.to_string()),
            target: SearchTarget::Term,
        });
    }
    entries
}

/// The notable section titles of each page, indexed as page-kind hits whose
/// context names their page — "text from the whole app" without indexing
/// every literal string on screen.
fn section_entries(t: &Texts) -> Vec<SearchEntry> {
    let sections: &[(&'static str, AppPage)] = &[
        (t.network_environment, AppPage::Dashboard),
        // v0.9.3: the Configs island lost its "Output" title to the live
        // indicator — the visible section to index is the file results list.
        (t.configs_file_results, AppPage::Configs),
        (t.connection_inventory, AppPage::TrafficWatch),
        (t.selected_connection, AppPage::TrafficWatch),
        (t.choose_region, AppPage::SpeedTest),
        (t.endpoint_health, AppPage::SpeedTest),
        (t.global_mirrors, AppPage::Mirrors),
        (t.local_mirrors, AppPage::Mirrors),
        (t.current_mirrors, AppPage::Mirrors),
        (t.ssh_server, AppPage::SshControl),
        (t.connect_island, AppPage::SshControl),
        (t.sessions_devices, AppPage::SshControl),
        (t.requirements, AppPage::Diagnostics),
        (t.glossary_title, AppPage::Glossary),
        (t.registered_shortcuts, AppPage::Shortcuts),
        (t.info, AppPage::About),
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
/// Settings view scrolls to. Searching "theme" lands on the theme setting;
/// "proxy" on the proxy compose row.
fn setting_entries(t: &Texts) -> Vec<SearchEntry> {
    let appearance = format!("{} · {}", t.nav_settings, t.category_appearance);
    let monitoring = format!("{} · {}", t.nav_settings, t.category_monitoring);
    let vpn = format!("{} · {}", t.nav_settings, t.category_vpn);
    let fields: &[(&'static str, &str, &str)] = &[
        // Appearance
        (t.theme_label, "appearance", "theme"),
        (t.mode_label, "appearance", "mode"),
        (t.density_label, "appearance", "density"),
        (t.language_label, "appearance", "language"),
        // v0.9.4: the font-family selector left the Settings page, so it is
        // no longer a searchable setting either.
        (t.font_size_label, "appearance", "font-size"),
        (t.line_height_label, "appearance", "line-height"),
        // v0.9.49: the Material Style select — a searchable row of the
        // Theme & surfaces island. (v0.9.54: the Transparency slider
        // retired with its setting — Aero and Aqua fly the FIXED 50% now,
        // so no row and no search entry survives it.)
        (t.material_style_label, "appearance", "material-style"),
        // v0.9.54: the waterfall ANIMATION family picker — a searchable
        // row of the Animations island.
        (t.waterfall_animation_label, "appearance", "waterfall-animation"),
        // v0.9.34: the Window & title bar island left the Settings page
        // with the always-built-in chrome (and the control style / order /
        // icon-set selectors left with the fixed sakura niche design), so
        // none of them were searchable settings — v0.9.45 brought the
        // control-STYLE picker back and v0.9.46 brought the whole
        // ANIMATIONS island back (the level, the reduced-motion override
        // and the blossom switches). v0.9.48 re-cut the ladder (full /
        // half / minimum / off) and SPLIT the retired master rain gate
        // into the two per-surface waterfall rows — all five of the
        // island's rows stay searchable settings.
        (t.control_style_label, "appearance", "window-control-style"),
        (t.animation_level_label, "appearance", "animation-level"),
        (t.reduced_motion, "appearance", "reduced-motion"),
        (t.sidebar_waterfall_label, "appearance", "sidebar-waterfall"),
        (t.content_waterfall_label, "appearance", "content-waterfall"),
        // v0.9.77: the SOUND island's rows — the volume slider, the click
        // switch, the task-finished switch and the notify-send bridge all
        // stay searchable settings. v0.9.78: the customize button (the
        // per-event sound + volume page) too. v0.9.79: the sample button
        // is gone (the customize page's own previews cover tuning by ear).
        (t.sound_island, "appearance", "sound-volume"),
        (t.sound_click_label, "appearance", "sound-clicks"),
        (t.sound_completion_label, "appearance", "sound-completions"),
        (t.sound_notify_label, "appearance", "sound-notify"),
        (t.sound_customize_button, "appearance", "sound-customize"),
        // Monitoring
        (t.interval_label, "monitoring", "interval"),
        (t.timeout_label, "monitoring", "timeout"),
        (t.degraded_label, "monitoring", "degraded"),
        (t.history_label, "monitoring", "history"),
        (t.parallel_label, "monitoring", "parallel"),
        (t.ip_refresh_label, "monitoring", "ip-refresh"),
        (t.ip_family_label, "monitoring", "ip-family"),
        (t.dns_host_label, "monitoring", "dns-host"),
        // VPN (the NetScope proxy island lives at the top of this category)
        (t.proxy_host_label, "vpn", "proxy-host"),
        (t.proxy_port_label, "vpn", "proxy-port"),
        (t.proxy_type_label, "vpn", "proxy-type"),
        (t.use_proxy_tests, "vpn", "use-proxy"),
        (t.speedtest_proxy_label, "vpn", "speedtest-proxy"),
    ];
    fields
        .into_iter()
        .map(|(label, category, anchor)| {
            let context = match *category {
                "monitoring" => monitoring.clone(),
                "vpn" => vpn.clone(),
                _ => appearance.clone(),
            };
            SearchEntry {
                kind: SearchKind::Page,
                label: (*label).to_string(),
                detail: String::new(),
                context: Some(context),
                target: SearchTarget::Setting {
                    category: (*category).to_string(),
                    anchor: (*anchor).to_string(),
                },
            }
        })
        .collect()
}

/// The shared matching rule: a hit when the (lowercased) needle appears in
/// the label, the technical detail or the context. An empty needle matches
/// everything, bounded by the frontend's result cap.
pub fn entry_matches(entry: &SearchEntry, needle: &str) -> bool {
    needle.is_empty()
        || entry.label.to_lowercase().contains(needle)
        || entry.detail.to_lowercase().contains(needle)
        || entry
            .context
            .as_deref()
            .is_some_and(|context| context.to_lowercase().contains(needle))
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
    fn index_covers_pages_targets_and_terms() {
        let settings = Settings::default();
        let traffic = TrafficSnapshot::default();
        let t = texts(Language::En);
        let providers: [Provider; 0] = [];
        let entries = build_search_entries(&providers, &traffic, &settings, t);
        assert!(
            entries
                .iter()
                .any(|entry| matches!(entry.target, SearchTarget::Page(_)))
        );
        assert!(entries.iter().any(|entry| entry.kind == SearchKind::Term));
        assert!(entries.iter().any(|entry| entry.kind == SearchKind::Page
            && matches!(entry.target, SearchTarget::Setting { .. })));
    }

    #[test]
    fn matching_is_case_insensitive_across_label_and_detail() {
        let entry = SearchEntry {
            kind: SearchKind::Target,
            label: "Google DNS".into(),
            detail: "8.8.8.8".into(),
            context: None,
            target: SearchTarget::Provider {
                page: AppPage::Dashboard,
                id: "x".into(),
            },
        };
        assert!(entry_matches(&entry, "google"));
        assert!(entry_matches(&entry, "8.8"));
        assert!(entry_matches(&entry, ""));
        assert!(!entry_matches(&entry, "cloudflare"));
    }

    #[test]
    fn empty_filter_means_all_kinds_on() {
        assert!(kind_enabled(&[], SearchKind::Mirror));
        assert!(!kind_enabled(&[SearchKind::Page], SearchKind::Mirror));
    }
}
