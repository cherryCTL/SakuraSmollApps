//! The page registry — one canonical, renderer-neutral list of the shared
//! application shell's destinations.
//!
//! Extracted so the shared shortcut/action registry (Blueprint §21.4) can
//! reference page destinations without depending on a frontend crate.
//! `label()` localises through the shared catalogue; `glyph()` is the small
//! identity glyph each frontend may render where meaningful.
//!
//! A product built on the Starter EXTENDS this registry with its own pages
//! (the product's home replaces `Home`, its features join the sidebar list)
//! — the shared destinations below stay exactly as they are.

use crate::i18n::Texts;

/// v0.9.61 (family rule): the tab-away parking grace. When the user
/// switches to another page, the page they LEFT keeps its automatic
/// background work running for this long — a quick tab flip must never
/// visibly stop anything — and once the window elapses the page is
/// "parked": its automatic cadences sleep until the user comes back.
///
/// The rule only ever parks AUTOMATIC cadences. Anything the user
/// explicitly started is a user-owned background job and deliberately out
/// of scope.
pub const PAGE_PARK_GRACE_SECS: u64 = 30;

/// Is `last_seen` (the last instant the page was the ACTIVE page) still
/// inside the parking grace at `now`? `None` means the page has never been
/// opened — never alive, so nothing auto-runs for it until it is.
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
    /// The shared shell's landing page — the slot a product's own home
    /// page fills. The Starter ships the element SHOWCASE here (one live
    /// sample of every shared visual element, the reference for how each
    /// one is built); a product built on the Starter reads the showcase,
    /// then REPLACES it with its own home page.
    Home,
    Settings,
    Shortcuts,
    About,
    /// The cleanup page reached from the About action row. Deliberately
    /// absent from the sidebar, the Ctrl+digit row and the Search index —
    /// the only entry point is the explicit Uninstall button.
    Uninstall,
}

impl AppPage {
    /// Localised page label (navigation and Ctrl+N jump targets).
    pub fn label(self, t: &Texts) -> &'static str {
        match self {
            Self::Home => t.nav_showcase,
            Self::Settings => t.nav_settings,
            Self::Shortcuts => t.nav_shortcuts,
            Self::About => t.nav_about,
            Self::Uninstall => t.nav_uninstall,
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            Self::Home => "◫",
            Self::Settings => "⚙",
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
    fn page_alive_inside_the_grace_and_parked_after_it() {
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
