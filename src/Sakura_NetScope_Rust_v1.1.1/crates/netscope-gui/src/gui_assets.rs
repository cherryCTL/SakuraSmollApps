//! GUI-owned assets: the in-app brand icon, the bundled-font stylesheet and
//! the toolkit window icon. These consume the GUI build script's `OUT_DIR`
//! output; the OS icon bytes themselves come from the shared core.

/// v0.9.12: the ONE in-app brand artwork embedded at build time from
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

/// v0.9.19: the default process icon — the neutral window glyph Traffic
/// Watch rows show for processes without a desktop icon of their own.
/// Empty string when the asset was not bundled; callers then keep the
/// category glyph.
pub fn default_process_icon_data_uri() -> &'static str {
    #[cfg(embedded_default_process_icon)]
    {
        include_str!(concat!(env!("OUT_DIR"), "/default-process-icon-data-uri.txt"))
    }
    #[cfg(not(embedded_default_process_icon))]
    {
        ""
    }
}

/// v0.9.26: the remote-endpoint glyph — the little wireframe globe that
/// rides after the arrow on Traffic Watch rows whose target is a
/// REMOTE address (a local target shows the target app's own icon
/// instead). Inline SVG, so it is always available — no OUT_DIR asset,
/// no runtime file lookup.
pub fn network_target_icon_data_uri() -> &'static str {
    "data:image/svg+xml;utf8,\
     <svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none'>\
     <circle cx='12' cy='12' r='8.5' stroke='%23999' stroke-width='1.6'/>\
     <path d='M3.5 12h17' stroke='%23999' stroke-width='1.3'/>\
     <path d='M12 3.5c2.8 2.4 2.8 14.2 0 17M12 3.5c-2.8 2.4-2.8 14.2 0 17' stroke='%23999' stroke-width='1.3'/>\
     </svg>"
}

/// Bundled `@font-face` rules, ready to be injected into the document head.
pub fn font_face_css() -> &'static str {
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
/// keep the system default. v0.9.12: ONE icon — `assets/icon.png` through
/// the shared `platform::app_icon_bytes()` chain (embedded bytes or a
/// portable `assets/icon.*` next to the executable). It is set once at
/// startup and never swaps with the appearance.
pub fn load_app_icon() -> Option<dioxus::desktop::tao::window::Icon> {
    let bytes = sakura_netscope_core::platform::app_icon_bytes()?;
    dioxus::desktop::icon_from_memory(&bytes).ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn font_face_css_is_present_iff_fonts_were_bundled() {
        assert_eq!(
            super::font_face_css().is_empty(),
            !cfg!(embedded_custom_fonts)
        );
    }

    #[test]
    fn bundled_css_only_uses_the_alias_family() {
        // Every rule must target the single alias family the font stacks
        // reference; a stray family name would silently never load.
        for rule in super::font_face_css().lines() {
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
