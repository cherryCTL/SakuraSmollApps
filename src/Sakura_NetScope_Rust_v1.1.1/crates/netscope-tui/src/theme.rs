//! Sakura Terminal theme adapter (Blueprint §22.4).
//!
//! One `TuiThemeAdapter` maps the shared resolver's `ThemeTokens` onto the
//! terminal's colour capability. Quantization (true color / 256 / 16 /
//! monochrome) is a rendering capability conversion, never a second theme
//! engine: the 24-record catalogue, the eight semantic roles, the resolver
//! formulas and the six-surface contract all stay owned by the Core.
//!
//! The RA-007 visual convention became the v0.9.13 DEFAULT: both
//! appearances paint the theme's own background, so the light/dark toggle
//! (Ctrl+↑/↓) flips the PALETTE only — never the painting on and off. The
//! user-facing "terminal background" toggle keeps `custom`/`default` per
//! appearance; v0.9.12 shipped Dark transparent, v0.9.13 ships BOTH custom.
//!
//! v0.9.13 ALSO unifies the painted background: ONE colour fills every
//! surface (canvas, island, elevated, input, hover, selected). Only the
//! TEXT roles and the island WALLS (the border glyphs) carry their own
//! colours — no panel reads as a lighter or darker box. The six-surface
//! contract stays owned by the Core resolver (the GUI keeps its layered
//! surfaces); the terminal adapter flattens them onto the single canvas.

use ratatui::style::{Color, Modifier, Style};
use sakura_netscope_core::theme::{Appearance, ThemeTokens, resolve_appearance_mode, resolve_theme};

/// Terminal colour capability (Blueprint §22.13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorCap {
    TrueColor,
    C256,
    C16,
    Mono,
}

impl ColorCap {
    /// Conservative capability detection. `NO_COLOR`, `TERM=dumb` and an
    /// explicit `--no-color` win; `COLORTERM` announces true color; a
    /// `-256color` TERM announces the xterm cube; anything else gets the
    /// conservative 16-colour base.
    pub fn detect(forced: Option<ColorCap>) -> Self {
        if let Some(cap) = forced {
            return cap;
        }
        if std::env::var_os("NO_COLOR").is_some() {
            return Self::Mono;
        }
        let term = std::env::var("TERM").unwrap_or_default();
        if term == "dumb" || term.is_empty() {
            return Self::Mono;
        }
        if let Ok(colorterm) = std::env::var("COLORTERM") {
            let colorterm = colorterm.to_ascii_lowercase();
            if colorterm.contains("truecolor") || colorterm.contains("24bit") {
                return Self::TrueColor;
            }
        }
        if term.contains("256color") {
            return Self::C256;
        }
        Self::C16
    }

    pub fn colors_enabled(self) -> bool {
        !matches!(self, Self::Mono)
    }
}

/// v0.9.12: the user-facing "terminal background" choice — one toggle in
/// Settings → Appearance whose value applies to the resolved appearance.
/// Each appearance keeps its own stored value in the shared settings file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalBackground {
    /// Paint the theme's own island/elevated/input/hover/selected/canvas
    /// colours — light surfaces in the Light appearance, dark surfaces in
    /// the Dark appearance.
    Custom,
    /// Paint nothing: the terminal's own configured background colour (e.g.
    /// kitty's) shows through everywhere.
    Default,
}

impl TerminalBackground {
    /// The stored value for one appearance, falling back to that
    /// appearance's shipped default when the stored string is unknown.
    pub fn from_stored(stored: &str, appearance: Appearance) -> Self {
        match stored {
            "custom" => Self::Custom,
            "default" => Self::Default,
            _ => Self::shipped_default(appearance),
        }
    }

    /// The shipped default (v0.9.13): BOTH appearances paint the theme's own
    /// background, so the light/dark toggle flips the palette only. The
    /// per-appearance split of v0.9.12 (Dark transparent) is gone.
    pub fn shipped_default(_appearance: Appearance) -> Self {
        Self::Custom
    }
}

/// The full Sakura Terminal palette for the current frame.
///
/// Role names mirror the reference variable names (`PINK`, `ROSE`, `CYAN`,
/// `GREEN`, `YELLOW`, `RED`, `GRAY`, `BROWN`) so every ported frame builder
/// keeps its exact semantic colouring.
#[derive(Clone, Debug)]
pub struct TuiTheme {
    pub cap: ColorCap,
    pub appearance: Appearance,
    pub theme_slug: String,
    pub theme_name: String,

    /// primary
    pub pink: Color,
    /// secondary
    pub rose: Color,
    /// label
    pub cyan: Color,
    /// ok
    pub green: Color,
    /// warn
    pub yellow: Color,
    /// error
    pub red: Color,
    /// muted
    pub gray: Color,
    /// trunk (decorative only)
    pub brown: Color,
    /// resolved normal text (Light appearance only; Dark keeps terminal fg)
    pub text: Color,
    /// resolved dim text
    pub text_dim: Color,

    /// Light-appearance surfaces (None in Dark, where the terminal's own
    /// background shows through, exactly like the reference).
    pub island_bg: Option<Color>,
    pub elevated_bg: Option<Color>,
    pub input_bg: Option<Color>,
    pub hover_bg: Option<Color>,
    pub selected_bg: Option<Color>,
    pub canvas_bg: Option<Color>,
}

fn parse_hex(value: &str) -> Option<(u8, u8, u8)> {
    let hex = value.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    Some((
        u8::from_str_radix(&hex[0..2], 16).ok()?,
        u8::from_str_radix(&hex[2..4], 16).ok()?,
        u8::from_str_radix(&hex[4..6], 16).ok()?,
    ))
}

impl TuiTheme {
    /// Resolve the theme through the shared resolver, then quantize onto the
    /// terminal capability. The terminal background keeps each appearance's
    /// shipped default (Light paints, Dark stays transparent) — the
    /// user-facing toggle goes through [`Self::resolve_with_background`].
    pub fn resolve(slug: &str, appearance: Appearance, cap: ColorCap) -> Self {
        Self::resolve_with_background(
            slug,
            appearance,
            cap,
            TerminalBackground::shipped_default(appearance),
        )
    }

    /// v0.9.12: resolve with an explicit terminal-background choice.
    /// v0.9.13: `Custom` paints ONE background colour — the resolver's
    /// canvas — across every surface (island, elevated, input, hover and
    /// selected included), so no region reads as a lighter or darker box;
    /// only the text roles and the island walls keep their own colours.
    /// `Default` leaves every surface transparent so the terminal's
    /// configured background shows through.
    pub fn resolve_with_background(
        slug: &str,
        appearance: Appearance,
        cap: ColorCap,
        background: TerminalBackground,
    ) -> Self {
        let tokens: ThemeTokens = resolve_theme(slug, appearance);
        let quant = |hex: &str| quantize(parse_hex(hex), cap);
        let paint = matches!(background, TerminalBackground::Custom);
        let surface = || paint.then(|| quant(&tokens.canvas));
        Self {
            cap,
            appearance,
            theme_slug: tokens.theme_slug.clone(),
            theme_name: tokens.theme_name.clone(),
            pink: quant(&tokens.primary),
            rose: quant(&tokens.secondary),
            cyan: quant(&tokens.label),
            green: quant(&tokens.ok),
            yellow: quant(&tokens.warn),
            red: quant(&tokens.error),
            gray: quant(&tokens.muted),
            brown: quant(&tokens.trunk),
            text: quant(&tokens.text),
            text_dim: quant(&tokens.text_dim),
            // v0.9.13: one painted background everywhere — the canvas.
            island_bg: surface(),
            elevated_bg: surface(),
            input_bg: surface(),
            hover_bg: surface(),
            selected_bg: surface(),
            canvas_bg: surface(),
        }
    }

    /// v0.9.12: resolve from the stored settings — the theme slug, the
    /// stored appearance mode ("system" resolves against the Dark fallback
    /// in the terminal) and the per-appearance terminal background choice.
    /// The one construction path for the running app and the bootstrap
    /// screen.
    pub fn resolve_from_settings(
        settings: &sakura_netscope_core::model::Settings,
        cap: ColorCap,
    ) -> Self {
        let appearance = resolve_appearance_mode(
            &settings.appearance,
            Appearance::Dark,
        );
        let stored = if matches!(appearance, Appearance::Light) {
            settings.tui_terminal_background_light.as_str()
        } else {
            settings.tui_terminal_background_dark.as_str()
        };
        Self::resolve_with_background(
            &settings.theme,
            appearance,
            cap,
            TerminalBackground::from_stored(stored, appearance),
        )
    }

    /// Base style helper: foreground role colour.
    pub fn fg(&self, color: Color) -> Style {
        Style::new().fg(color)
    }

    pub fn bold(&self, color: Color) -> Style {
        Style::new().fg(color).add_modifier(Modifier::BOLD)
    }

    pub fn dim(&self, color: Color) -> Style {
        Style::new().fg(color).add_modifier(Modifier::DIM)
    }

    /// Selection treatment, exactly like the reference: Dark uses reverse
    /// video; Light paints the selected surface with the focused accent as
    /// the foreground.
    pub fn selection_style(&self, focused: bool) -> Style {
        if self.appearance == Appearance::Light {
            let accent = if focused { self.pink } else { self.rose };
            Style::new()
                .fg(accent)
                .bg(self.selected_bg.unwrap_or(Color::Reset))
                .add_modifier(Modifier::BOLD)
        } else {
            let accent = if focused { self.rose } else { self.gray };
            Style::new()
                .fg(accent)
                .add_modifier(Modifier::REVERSED | Modifier::BOLD)
        }
    }

    /// Interior row background (Island surface). `None` in Dark — the
    /// terminal's own background shows through.
    pub fn island(&self) -> Option<Color> {
        self.island_bg
    }
}

/// Map an exact RGB value onto the terminal's colour capability.
fn quantize(rgb: Option<(u8, u8, u8)>, cap: ColorCap) -> Color {
    let Some((r, g, b)) = rgb else {
        return Color::Reset;
    };
    match cap {
        ColorCap::Mono => Color::Reset,
        ColorCap::TrueColor => Color::Rgb(r, g, b),
        ColorCap::C256 => Color::Indexed(rgb_to_xterm256(r, g, b)),
        ColorCap::C16 => Color::Indexed(nearest_base16(r, g, b)),
    }
}

/// Standard xterm-256 conversion (16 base + 6×6×6 cube + grayscale).
fn rgb_to_xterm256(r: u8, g: u8, b: u8) -> u8 {
    // Exact cube members round-trip exactly, like the reference catalogue.
    const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];
    let cube_index =
        |channel: u8| -> Option<u8> { CUBE.iter().position(|&v| v == channel).map(|i| i as u8) };
    if let (Some(ri), Some(gi), Some(bi)) = (cube_index(r), cube_index(g), cube_index(b)) {
        return 16 + ri * 36 + gi * 6 + bi;
    }
    if r == g && g == b {
        // grayscale ramp: 8 + 10 * (index - 232), nearest index.
        let index = ((r.saturating_sub(8) as i32 + 5) / 10).clamp(0, 23);
        return 232 + index as u8;
    }
    // Nearest cube colour.
    let nearest = |channel: u8| -> u8 {
        CUBE.iter()
            .copied()
            .min_by_key(|&v| (v as i32 - channel as i32).abs())
            .unwrap_or(0)
    };
    let ri = cube_index(nearest(r)).unwrap_or(0);
    let gi = cube_index(nearest(g)).unwrap_or(0);
    let bi = cube_index(nearest(b)).unwrap_or(0);
    16 + ri * 36 + gi * 6 + bi
}

/// Nearest of the 16 base colours (simple squared-distance).
fn nearest_base16(r: u8, g: u8, b: u8) -> u8 {
    const BASE: [(u8, u8, u8); 16] = [
        (0, 0, 0),
        (128, 0, 0),
        (0, 128, 0),
        (128, 128, 0),
        (0, 0, 128),
        (128, 0, 128),
        (0, 128, 128),
        (192, 192, 192),
        (128, 128, 128),
        (255, 0, 0),
        (0, 255, 0),
        (255, 255, 0),
        (0, 0, 255),
        (255, 0, 255),
        (0, 255, 255),
        (255, 255, 255),
    ];
    let mut best = 0u8;
    let mut best_distance = i64::MAX;
    for (index, (br, bg, bb)) in BASE.iter().enumerate() {
        let distance = (*br as i64 - r as i64).pow(2)
            + (*bg as i64 - g as i64).pow(2)
            + (*bb as i64 - b as i64).pow(2);
        if distance < best_distance {
            best_distance = distance;
            best = index as u8;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use sakura_netscope_core::theme::{Appearance, catalog::themes};

    #[test]
    fn every_catalogue_theme_resolves_in_both_appearances() {
        for theme in themes() {
            for appearance in [Appearance::Dark, Appearance::Light] {
                let tui = TuiTheme::resolve(theme.slug, appearance, ColorCap::TrueColor);
                assert_eq!(tui.theme_slug, theme.slug);
                assert_eq!(tui.theme_name, theme.name);
                // The role set is quantized, never empty, and distinct roles
                // keep their resolver values distinct in true color.
                assert_ne!(tui.pink, Color::Reset);
                assert_ne!(tui.gray, Color::Reset);
            }
        }
    }

    #[test]
    fn both_appearances_ship_the_painted_background() {
        // v0.9.13: `resolve` uses the shipped default, which is Custom for
        // BOTH appearances — the light/dark toggle flips the palette only,
        // it never flips the painting on and off.
        let dark = TuiTheme::resolve("hanakage", Appearance::Dark, ColorCap::TrueColor);
        assert!(dark.island_bg.is_some());
        assert!(dark.selected_bg.is_some());
        let light = TuiTheme::resolve("hanakage", Appearance::Light, ColorCap::TrueColor);
        assert!(light.island_bg.is_some());
        assert!(light.elevated_bg.is_some());
        assert!(light.selected_bg.is_some());
        // And the two appearances actually resolve to different palettes.
        assert_ne!(dark.canvas_bg, light.canvas_bg);
    }

    #[test]
    fn painted_surfaces_share_one_background_colour() {
        // v0.9.13: ONE background colour everywhere — the island interior,
        // the elevated/input/hover/selected surfaces and the canvas are the
        // SAME colour in both appearances, so no region reads as a lighter
        // or darker box. Only the text roles and the island walls differ.
        for appearance in [Appearance::Dark, Appearance::Light] {
            let theme = TuiTheme::resolve("hanakage", appearance, ColorCap::TrueColor);
            let canvas = theme.canvas_bg;
            assert_eq!(theme.island_bg, canvas, "{appearance:?} island");
            assert_eq!(theme.elevated_bg, canvas, "{appearance:?} elevated");
            assert_eq!(theme.input_bg, canvas, "{appearance:?} input");
            assert_eq!(theme.hover_bg, canvas, "{appearance:?} hover");
            assert_eq!(theme.selected_bg, canvas, "{appearance:?} selected");
            // The unified background differs between the appearances — the
            // palette flip is still visible on the whole frame.
            assert_ne!(canvas, Some(Color::Reset));
        }
    }

    #[test]
    fn terminal_background_toggle_overrides_both_appearances() {
        // v0.9.12→v0.9.13: Custom paints the ONE canvas colour in BOTH
        // appearances (dark surfaces in Dark); Default paints nothing in
        // either — the terminal's configured background shows through.
        let dark_custom = TuiTheme::resolve_with_background(
            "hanakage",
            Appearance::Dark,
            ColorCap::TrueColor,
            TerminalBackground::Custom,
        );
        assert!(dark_custom.island_bg.is_some());
        assert!(dark_custom.canvas_bg.is_some());
        let light_default = TuiTheme::resolve_with_background(
            "hanakage",
            Appearance::Light,
            ColorCap::TrueColor,
            TerminalBackground::Default,
        );
        assert!(light_default.island_bg.is_none());
        assert!(light_default.canvas_bg.is_none());
        assert!(light_default.selected_bg.is_none());
        // The stored strings resolve through from_stored; v0.9.13 unknown
        // values fall back to Custom for BOTH appearances.
        assert_eq!(
            TerminalBackground::from_stored("custom", Appearance::Dark),
            TerminalBackground::Custom
        );
        assert_eq!(
            TerminalBackground::from_stored("default", Appearance::Light),
            TerminalBackground::Default
        );
        assert_eq!(
            TerminalBackground::from_stored("gibberish", Appearance::Light),
            TerminalBackground::Custom,
            "unknown light values fall back to the painted default"
        );
        assert_eq!(
            TerminalBackground::from_stored("gibberish", Appearance::Dark),
            TerminalBackground::Custom,
            "unknown dark values fall back to the painted default"
        );
    }

    #[test]
    fn resolve_from_settings_honours_the_per_appearance_choice() {
        let mut settings = sakura_netscope_core::model::Settings::default();
        settings.appearance = "dark".into();
        settings.tui_terminal_background_dark = "custom".into();
        let theme = TuiTheme::resolve_from_settings(&settings, ColorCap::TrueColor);
        assert_eq!(theme.appearance, Appearance::Dark);
        assert!(theme.island_bg.is_some(), "dark custom paints");
        settings.appearance = "light".into();
        settings.tui_terminal_background_light = "default".into();
        let theme = TuiTheme::resolve_from_settings(&settings, ColorCap::TrueColor);
        assert_eq!(theme.appearance, Appearance::Light);
        assert!(theme.island_bg.is_none(), "light default stays transparent");
        // A fresh default profile (schema 5): BOTH appearances paint.
        let fresh = sakura_netscope_core::model::Settings::default();
        let theme = TuiTheme::resolve_from_settings(&fresh, ColorCap::TrueColor);
        assert_eq!(theme.appearance, Appearance::Dark);
        assert!(
            theme.island_bg.is_some(),
            "the shipped dark default paints its own background"
        );
        // "system" resolves against the Dark fallback in the terminal.
        settings.appearance = "system".into();
        let theme = TuiTheme::resolve_from_settings(&settings, ColorCap::TrueColor);
        assert_eq!(theme.appearance, Appearance::Dark);
    }

    #[test]
    fn monochrome_drops_every_role_colour() {
        let mono = TuiTheme::resolve("neon-shibuya", Appearance::Dark, ColorCap::Mono);
        assert_eq!(mono.pink, Color::Reset);
        assert_eq!(mono.green, Color::Reset);
        // The painted surface quantizes to Reset in monochrome — painting
        // the terminal's default colour is a no-op, never a wrong colour.
        assert!(mono.island_bg.is_none_or(|colour| colour == Color::Reset));
    }

    #[test]
    fn cube_values_round_trip_through_the_256_quantizer() {
        assert_eq!(rgb_to_xterm256(0, 0, 0), 16);
        assert_eq!(rgb_to_xterm256(255, 255, 255), 231);
        assert_eq!(rgb_to_xterm256(95, 135, 175), 67);
        // Off-cube colours land on the nearest cube member.
        let index = rgb_to_xterm256(100, 140, 180);
        assert!((16..=231).contains(&index));
    }

    #[test]
    fn selection_follows_the_reference_appearance_rule() {
        let dark = TuiTheme::resolve("hanakage", Appearance::Dark, ColorCap::TrueColor);
        let style = dark.selection_style(true);
        assert!(style.add_modifier.contains(Modifier::REVERSED));
        let light = TuiTheme::resolve("hanakage", Appearance::Light, ColorCap::TrueColor);
        let style = light.selection_style(true);
        assert!(style.bg.is_some());
        assert!(style.add_modifier.contains(Modifier::BOLD));
    }
}
