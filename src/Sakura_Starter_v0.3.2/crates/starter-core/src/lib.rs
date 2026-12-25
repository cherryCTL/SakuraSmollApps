//! Sakura Starter — the shared application core.
//!
//! This crate owns every renderer-neutral capability of the Sakura family's
//! shared application shell (Blueprint §21): the settings model and
//! persistence, the canonical 24-theme catalogue and resolver, the
//! bilingual localization catalogue, the shared action/shortcut registry,
//! the Find search index, the update/install/uninstall infrastructure, the
//! requirement manifest and the Linux platform adapters.
//!
//! It MUST NOT depend on Dioxus, Ratatui, Crossterm, DOM/WebView APIs or
//! terminal escape sequences. The GUI frontend (`sakura-starter-gui`), the
//! TUI frontend (`sakura-starter-tui`) and the launcher
//! (`sakura-starter-launcher`) all consume these typed contracts; they never
//! reimplement family rules.
//!
//! A product built on the Starter adds ITS domain modules here, beside the
//! shared ones — the shared capabilities below are finished infrastructure
//! and are never rebuilt (see `agent/AGENTS.md` §1).

pub mod cli;
pub mod i18n;
pub mod model;
pub mod pages;
pub mod persistence;
pub mod platform;
pub mod search;
pub mod services;
pub mod shortcuts;
pub mod theme;

pub use pages::AppPage;

/// The one canonical product name — the desktop entry's `Name=` line, the
/// TUI About frame title and the brand line beside it. Every place that
/// needs the program's own name reads it from here instead of hardcoding
/// it (the localized display name in `i18n::Texts::brand_name` is a
/// separate, language-aware value).
///
/// A product built on the Starter renames THIS constant (and the workspace
/// crate/binary names) to its own identity — the single identity seam the
/// README documents.
pub const APP_NAME: &str = "Sakura Starter";

// ── the AppID — the family's install-identity law (Blueprint §23) ────────
//
// Every Sakura product is named `Sakura <Product>` (Sakura Starter, Sakura
// NetScope, …). The AppID is the SECOND word of that name, lowercased
// ("starter", "netscope", …), and every system-facing identity slot of the
// product DERIVES from it — so any number of Sakura apps can be installed
// side by side on one machine without one ever colliding with another's
// launcher, icon, window identity, binary, PATH command or config folder:
//
//   APP_ID        "starter"                       (this constant)
//   APP_SLUG      "sakura-starter"                desktop entry name,
//                 StartupWMClass / app_id / prgname, binary name, the
//                 `~/.local/bin` command, the AppImage's internal .desktop
//                 and icon names (build.sh writes the same slug)
//   APP_DIR_KEY   "sakura_starter"                the `~/.config/SakuraSuit/…`
//                 config/data/cache folder names (the slug with '-'→'_')
//
// The derivation is PINNED by the contract battery (`family_contracts`):
// renaming the product means changing APP_ID/APP_NAME here and the three
// derived constants with it (the test fails until every slot agrees), plus
// the workspace crate/binary names — the README's on-boarding section
// walks the whole list.
pub const APP_ID: &str = "starter";
/// `sakura-<APP_ID>` — the one slug every system identity slot carries
/// (see the block above).
pub const APP_SLUG: &str = "sakura-starter";
/// The slug with '-'→'_' — the per-product folder key under the family's
/// shared `SakuraSuit` config/data/cache roots.
pub const APP_DIR_KEY: &str = "sakura_starter";

#[cfg(test)]
mod tests {
    use super::*;

    /// The AppID derivation law: the three identity constants are exactly
    /// the product-name split, `sakura-<id>` and `<slug>` with '-'→'_'. A
    /// product that renames itself without keeping the chain coherent
    /// fails here — no Sakura app may ever ship an identity slot that
    /// another family member could own.
    #[test]
    fn the_appid_derivation_stays_coherent() {
        // The name is `Sakura <Product>` and the AppID is the product part.
        let words: Vec<&str> = APP_NAME.split_whitespace().collect();
        assert_eq!(words.len(), 2, "the product name is 'Sakura <Product>'");
        assert_eq!(
            words[1].to_ascii_lowercase(),
            APP_ID,
            "APP_ID is the second word of the product name"
        );
        // The slug is `sakura-<APP_ID>`.
        assert_eq!(APP_SLUG, format!("sakura-{APP_ID}"));
        // The directory key is the slug with '-'→'_'.
        assert_eq!(APP_DIR_KEY, APP_SLUG.replace('-', "_"));
    }
}

