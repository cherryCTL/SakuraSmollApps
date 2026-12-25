//! Bundled custom UI fonts — shared availability flag.
//!
//! The workspace build scripts detect `assets/custom_fonts/*.ttf|otf|woff|woff2`
//! and set the `embedded_custom_fonts` cfg. The actual `@font-face` CSS
//! embedding is owned by the GUI crate (it is WebView stylesheet output);
//! this module exposes only the alias family name and the availability
//! boolean that the shared settings schema and font stacks consume.

/// The CSS alias every bundled font is registered under.
pub const CUSTOM_FONT_FAMILY: &str = "Sakura Custom Font";

/// True when at least one custom font is bundled with this workspace build.
pub fn fonts_embedded() -> bool {
    cfg!(embedded_custom_fonts)
}
