//! The product's page registry — one canonical, renderer-neutral list.
//!
//! Extracted from the GUI shell so the shared shortcut/action registry
//! (Blueprint §21.4) can reference page destinations without depending on a
//! frontend crate. `label()` localises through the shared catalogue; `glyph()`
//! is the small identity glyph each frontend may render where meaningful.

use crate::i18n::Texts;

/// v0.9.61: the tab-away parking grace. When the user switches to another
/// page, the page they LEFT keeps its automatic background work (the scan
/// probes, the environment lookups, the Traffic Watch refresh) running for
/// this long — a quick tab flip must never visibly stop anything — and once
/// the window elapses the page is "parked": its automatic probes sleep until
/// the user comes back (the next tick after returning marks it alive again
/// and its cadence resumes at once, exactly as a manual refresh would).
///
/// The rule only ever parks AUTOMATIC cadences. Anything the user explicitly
/// started — a speed-test run, an SSH server action, a usage-measurement
/// session — is a user-owned background job and deliberately out of scope.
pub const PAGE_PARK_GRACE_SECS: u64 = 30;

/// v0.9.61: is `last_seen` (the last instant the page was the ACTIVE page)
/// still inside the parking grace at `now`? `None` means the page has never
/// been opened — never alive, so nothing auto-runs for it until it is.
pub fn page_alive_within(last_seen: Option<std::time::Instant>, now: std::time::Instant) -> bool {
    match last_seen {
        Some(seen) => {
            now.duration_since(seen) < std::time::Duration::from_secs(PAGE_PARK_GRACE_SECS)
        }
        None => false,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AppPage {
    Dashboard,
    Configs,
    Mirrors,
    SpeedTest,
    TrafficWatch,
    SshControl,
    Diagnostics,
    Settings,
    Glossary,
    Shortcuts,
    About,
    /// v0.4.3: cleanup page reached from the About action row. Deliberately
    /// absent from the sidebar, the Ctrl+digit row and the Search index — the
    /// only entry point is the explicit Uninstall button.
    Uninstall,
}

impl AppPage {
    /// Localised page label (navigation and Ctrl+N jump targets).
    pub fn label(self, t: &Texts) -> &'static str {
        match self {
            Self::Dashboard => t.nav_dashboard,
            Self::Configs => t.nav_configs,
            Self::Mirrors => t.nav_mirrors,
            Self::SpeedTest => t.nav_speedtest,
            Self::TrafficWatch => t.nav_traffic,
            Self::SshControl => t.nav_ssh,
            Self::Diagnostics => t.nav_diagnostics,
            Self::Settings => t.nav_settings,
            Self::Glossary => t.nav_glossary,
            Self::Shortcuts => t.nav_shortcuts,
            Self::About => t.nav_about,
            Self::Uninstall => t.nav_uninstall,
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            Self::Dashboard => "◫",
            Self::Configs => "↗",
            Self::Mirrors => "⌁",
            Self::SpeedTest => "↯",
            Self::TrafficWatch => "⇄",
            Self::SshControl => "⌘",
            Self::Diagnostics => "⊙",
            Self::Settings => "⚙",
            Self::Glossary => "≡",
            Self::Shortcuts => "⌨",
            Self::About => "ⓘ",
            Self::Uninstall => "⌫",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn v0961_page_alive_inside_the_grace_and_parked_after_it() {
        let now = Instant::now();
        // Active now — alive.
        assert!(page_alive_within(Some(now), now));
        // Left 5 seconds ago — still inside the 30-second grace.
        assert!(page_alive_within(Some(now - Duration::from_secs(5)), now));
        // Left exactly the grace ago — parked (the window is half-open).
        assert!(!page_alive_within(
            Some(now - Duration::from_secs(PAGE_PARK_GRACE_SECS)),
            now
        ));
        // Left a minute ago — parked.
        assert!(!page_alive_within(Some(now - Duration::from_secs(60)), now));
        // Never opened — never alive.
        assert!(!page_alive_within(None, now));
    }
}
