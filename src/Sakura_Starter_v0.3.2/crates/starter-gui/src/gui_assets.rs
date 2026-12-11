//! GUI-owned assets: the in-app brand icon, the bundled-font stylesheet and
//! the toolkit window icon. These consume the GUI build script's `OUT_DIR`
//! output; the OS icon bytes themselves come from the shared core.

/// The ONE in-app brand artwork embedded at build time from
/// `assets/icon.png` (About page brand block) — the same single image as the
/// window/taskbar/AppImage icon; it never flips with the light/dark mode. An
/// empty string means no valid asset was supplied; the caller then keeps a
/// text-only identity instead of making a runtime file/network lookup.
pub fn brand_icon_data_uri() -> &'static str {
    #[cfg(embedded_brand_icon)]
    {
        include_str!(concat!(env!("OUT_DIR"), "/brand-icon-data-uri.txt"))
    }
    #[cfg(not(embedded_brand_icon))]
    {
        ""
    }
}

/// Bundled `@font-face` rules, ready to be injected into the document head.
pub fn custom_fonts_css() -> &'static str {
    #[cfg(embedded_custom_fonts)]
    {
        include_str!(concat!(env!("OUT_DIR"), "/custom-fonts.css"))
    }
    #[cfg(not(embedded_custom_fonts))]
    {
        ""
    }
}

/// Best available application icon as a Dioxus/Tao window icon, or `None` to
/// keep the system default. ONE icon — `assets/icon.png` through the shared
/// `platform::app_icon_bytes()` chain (embedded bytes or a portable
/// `assets/icon.*` next to the executable). It is set once at startup and
/// never swaps with the appearance.
pub fn load_app_icon() -> Option<dioxus::desktop::tao::window::Icon> {
    let bytes = sakura_starter_core::platform::app_icon_bytes()?;
    dioxus::desktop::icon_from_memory(&bytes).ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn custom_fonts_css_is_present_iff_fonts_were_bundled() {
        assert_eq!(
            super::custom_fonts_css().is_empty(),
            !cfg!(embedded_custom_fonts)
        );
    }

    #[test]
    fn bundled_css_only_uses_the_alias_family() {
        // Every rule must target the single alias family the font stacks
        // reference; a stray family name would silently never load.
        for rule in super::custom_fonts_css().lines() {
            if rule.is_empty() {
                continue;
            }
            assert!(
                rule.contains("font-family:'Sakura Custom Font'"),
                "unexpected family in bundled font rule: {rule}"
            );
        }
    }
}
