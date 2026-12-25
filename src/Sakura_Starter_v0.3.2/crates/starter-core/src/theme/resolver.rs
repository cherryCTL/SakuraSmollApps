use super::catalog::{ColorValue, Theme, by_slug};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    Dark,
    Light,
}

impl Appearance {
    pub fn from_str(value: &str) -> Self {
        if value.eq_ignore_ascii_case("light") {
            Self::Light
        } else {
            Self::Dark
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

/// v0.4.3: resolve the stored appearance mode ("dark" / "light" / "system")
/// into the concrete appearance used for theming. "system" follows the
/// desktop's light/dark preference; when the desktop cannot be read the
/// dark default applies (the application's historical default).
pub fn resolve_appearance_mode(stored: &str, system_preference: Appearance) -> Appearance {
    match stored {
        "light" => Appearance::Light,
        "system" => system_preference,
        _ => Appearance::Dark,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThemeTokens {
    pub theme_slug: String,
    pub theme_name: String,
    pub appearance: Appearance,
    pub primary: String,
    pub secondary: String,
    pub label: String,
    pub ok: String,
    pub warn: String,
    pub error: String,
    pub muted: String,
    pub trunk: String,
    pub text: String,
    pub text_dim: String,
    pub canvas: String,
    pub island: String,
    pub elevated: String,
    pub input: String,
    pub hover: String,
    pub selected: String,
    pub button_text: String,
    pub border: String,
    pub border_dim: String,
    // Window chrome is deliberately neutral and independent of palette accent changes.
    pub window_chrome_background: String,
    pub window_chrome_text: String,
    pub window_chrome_border: String,
}

pub fn resolve_theme(slug: &str, appearance: Appearance) -> ThemeTokens {
    let theme =
        by_slug(slug).unwrap_or_else(|| by_slug("violet-purple").expect("canonical default theme"));
    resolve(theme, appearance)
}

fn resolve(theme: &Theme, appearance: Appearance) -> ThemeTokens {
    let source_roles = [
        to_rgb(theme.roles.primary),
        to_rgb(theme.roles.secondary),
        to_rgb(theme.roles.label),
        to_rgb(theme.roles.ok),
        to_rgb(theme.roles.warn),
        to_rgb(theme.roles.error),
        to_rgb(theme.roles.muted),
        to_rgb(theme.roles.trunk),
    ];
    let accent = mix(source_roles[0], source_roles[1], 40);

    let (
        canvas_rgb,
        island_rgb,
        elevated_rgb,
        input_rgb,
        hover_rgb,
        selected_rgb,
        chrome_bg,
        chrome_fg,
        text_seed,
        dim_seed,
    ) = match appearance {
        Appearance::Dark => {
            // Both appearances receive palette-tinted surfaces; Dark is not text-only recolouring.
            let canvas = mix((26, 24, 32), accent, 8);
            let island = mix((30, 28, 37), accent, 9);
            let elevated = mix((39, 36, 48), accent, 12);
            let input = mix((19, 18, 25), accent, 5);
            let hover = mix((49, 45, 61), accent, 15);
            let selected = mix((58, 49, 74), accent, 20);
            (
                canvas,
                island,
                elevated,
                input,
                hover,
                selected,
                (37, 36, 43),
                (232, 229, 238),
                (235, 231, 241),
                (185, 179, 196),
            )
        }
        Appearance::Light => {
            let canvas = mix((243, 243, 243), accent, 10);
            let island = canvas;
            let elevated = mix((249, 248, 250), accent, 8);
            let input = mix((235, 235, 235), accent, 3);
            let hover = mix((224, 224, 224), accent, 14);
            let selected = mix((210, 210, 210), accent, 20);
            (
                canvas,
                island,
                elevated,
                input,
                hover,
                selected,
                (237, 236, 239),
                (52, 50, 58),
                (37, 41, 50),
                (68, 72, 82),
            )
        }
    };

    let surfaces = [
        canvas_rgb,
        island_rgb,
        elevated_rgb,
        input_rgb,
        hover_rgb,
        selected_rgb,
    ];
    // Resolve all eight roles against every surface. The trunk role is decorative,
    // but retaining the same safe resolver keeps its meaning legible in UI artwork.
    let roles = source_roles.map(|role| ensure_contrast_multi(role, &surfaces, 4.5));
    let text = ensure_contrast_multi(text_seed, &surfaces, 4.5);
    let text_dim = ensure_contrast_multi(dim_seed, &surfaces, 4.5);

    ThemeTokens {
        theme_slug: theme.slug.into(),
        theme_name: theme.name.into(),
        appearance,
        primary: hex(roles[0]),
        secondary: hex(roles[1]),
        label: hex(roles[2]),
        ok: hex(roles[3]),
        warn: hex(roles[4]),
        error: hex(roles[5]),
        muted: hex(roles[6]),
        trunk: hex(roles[7]),
        text: hex(text),
        text_dim: hex(text_dim),
        canvas: hex(canvas_rgb),
        island: hex(island_rgb),
        elevated: hex(elevated_rgb),
        input: hex(input_rgb),
        hover: hex(hover_rgb),
        selected: hex(selected_rgb),
        button_text: hex(contrasting_text(roles[0])),
        border: hex(roles[0]),
        border_dim: hex(blend_with_gray(roles[0], 0.35)),
        window_chrome_background: hex(chrome_bg),
        window_chrome_text: hex(chrome_fg),
        window_chrome_border: hex(blend_with_gray(chrome_fg, 0.78)),
    }
}

fn to_rgb(value: ColorValue) -> (u8, u8, u8) {
    match value {
        ColorValue::Hex(value) => parse_hex(value),
        ColorValue::Xterm(value) => xterm_rgb(value),
    }
}
fn parse_hex(value: &str) -> (u8, u8, u8) {
    let value = value.trim_start_matches('#');
    if value.len() != 6 {
        return (120, 120, 120);
    }
    let r = u8::from_str_radix(&value[0..2], 16).unwrap_or(120);
    let g = u8::from_str_radix(&value[2..4], 16).unwrap_or(120);
    let b = u8::from_str_radix(&value[4..6], 16).unwrap_or(120);
    (r, g, b)
}
fn xterm_rgb(index: u8) -> (u8, u8, u8) {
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
    if index < 16 {
        return BASE[index as usize];
    }
    if index >= 232 {
        let v = 8 + (index - 232) * 10;
        return (v, v, v);
    }
    let value = index - 16;
    let cube = [0, 95, 135, 175, 215, 255];
    (
        cube[(value / 36) as usize],
        cube[((value % 36) / 6) as usize],
        cube[(value % 6) as usize],
    )
}
fn mix(a: (u8, u8, u8), b: (u8, u8, u8), weight_b: u8) -> (u8, u8, u8) {
    let w = weight_b as u16;
    let inv = 100 - w;
    (
        ((a.0 as u16 * inv + b.0 as u16 * w + 50) / 100) as u8,
        ((a.1 as u16 * inv + b.1 as u16 * w + 50) / 100) as u8,
        ((a.2 as u16 * inv + b.2 as u16 * w + 50) / 100) as u8,
    )
}
fn hex(rgb: (u8, u8, u8)) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb.0, rgb.1, rgb.2)
}
fn blend_with_gray(rgb: (u8, u8, u8), weight: f32) -> (u8, u8, u8) {
    let gray = (115, 115, 125);
    (
        (rgb.0 as f32 * (1.0 - weight) + gray.0 as f32 * weight).round() as u8,
        (rgb.1 as f32 * (1.0 - weight) + gray.1 as f32 * weight).round() as u8,
        (rgb.2 as f32 * (1.0 - weight) + gray.2 as f32 * weight).round() as u8,
    )
}
fn luminance(rgb: (u8, u8, u8)) -> f64 {
    fn channel(value: u8) -> f64 {
        let c = value as f64 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(rgb.0) + 0.7152 * channel(rgb.1) + 0.0722 * channel(rgb.2)
}
fn contrasting_text(background: (u8, u8, u8)) -> (u8, u8, u8) {
    let dark = (20, 20, 24);
    let light = (255, 255, 255);
    if contrast(dark, background) >= contrast(light, background) {
        dark
    } else {
        light
    }
}
fn contrast(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
    let la = luminance(a);
    let lb = luminance(b);
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}
fn passes_all(candidate: (u8, u8, u8), backgrounds: &[(u8, u8, u8)], min: f64) -> bool {
    backgrounds
        .iter()
        .all(|background| contrast(candidate, *background) >= min)
}
fn ensure_contrast_multi(
    color: (u8, u8, u8),
    backgrounds: &[(u8, u8, u8)],
    min: f64,
) -> (u8, u8, u8) {
    if passes_all(color, backgrounds, min) {
        return color;
    }
    let mut best: Option<((u8, u8, u8), f64)> = None;
    for target in [(0, 0, 0), (255, 255, 255)] {
        for step in 1..=200 {
            let amount = step as f64 / 200.0;
            let candidate = (
                (color.0 as f64 * (1.0 - amount) + target.0 as f64 * amount).round() as u8,
                (color.1 as f64 * (1.0 - amount) + target.1 as f64 * amount).round() as u8,
                (color.2 as f64 * (1.0 - amount) + target.2 as f64 * amount).round() as u8,
            );
            if passes_all(candidate, backgrounds, min) {
                if best.is_none_or(|(_, old_amount)| amount < old_amount) {
                    best = Some((candidate, amount));
                }
                break;
            }
        }
    }
    best.map(|(candidate, _)| candidate)
        .unwrap_or((245, 242, 249))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_themes_resolve_both_appearances() {
        for theme in super::super::catalog::themes() {
            let dark = resolve_theme(theme.slug, Appearance::Dark);
            let light = resolve_theme(theme.slug, Appearance::Light);
            assert!(!dark.primary.is_empty());
            assert!(!light.canvas.is_empty());
            assert_ne!(
                dark.canvas, "#1B1926",
                "dark canvas must be palette tinted: {}",
                theme.slug
            );
            assert_ne!(
                dark.island, "#242131",
                "dark island must be palette tinted: {}",
                theme.slug
            );
        }
    }
    #[test]
    fn resolved_roles_have_accessible_contrast_on_each_surface() {
        for theme in super::super::catalog::themes() {
            for appearance in [Appearance::Dark, Appearance::Light] {
                let tokens = resolve_theme(theme.slug, appearance);
                let backgrounds = [
                    tokens.canvas.clone(),
                    tokens.island.clone(),
                    tokens.elevated.clone(),
                    tokens.input.clone(),
                    tokens.hover.clone(),
                    tokens.selected.clone(),
                ];
                for role in [
                    &tokens.primary,
                    &tokens.secondary,
                    &tokens.label,
                    &tokens.ok,
                    &tokens.warn,
                    &tokens.error,
                    &tokens.muted,
                    &tokens.trunk,
                ] {
                    let foreground = parse_hex(role);
                    for background in &backgrounds {
                        assert!(
                            contrast(foreground, parse_hex(background)) >= 4.49,
                            "{} {} on {}",
                            theme.slug,
                            role,
                            background
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn primary_button_text_meets_contrast_in_every_theme() {
        for theme in super::super::catalog::themes() {
            for appearance in [Appearance::Dark, Appearance::Light] {
                let tokens = resolve_theme(theme.slug, appearance);
                assert!(
                    contrast(parse_hex(&tokens.button_text), parse_hex(&tokens.primary)) >= 4.5,
                    "{} {:?}: button text does not contrast with primary",
                    theme.slug,
                    appearance
                );
            }
        }
    }

    #[test]
    fn window_chrome_is_neutral_and_theme_independent() {
        let violet = resolve_theme("violet-purple", Appearance::Dark);
        let green = resolve_theme("emerald-green", Appearance::Dark);
        assert_eq!(
            violet.window_chrome_background,
            green.window_chrome_background
        );
        assert_eq!(violet.window_chrome_text, green.window_chrome_text);
        assert_ne!(violet.window_chrome_background, violet.canvas);
    }

    #[test]
    fn appearance_mode_resolves_explicit_and_system_values() {
        // v0.4.3: "system" follows the desktop preference; unknown values
        // stay on the historical dark default.
        assert_eq!(
            resolve_appearance_mode("system", Appearance::Light),
            Appearance::Light
        );
        assert_eq!(
            resolve_appearance_mode("system", Appearance::Dark),
            Appearance::Dark
        );
        assert_eq!(
            resolve_appearance_mode("light", Appearance::Dark),
            Appearance::Light
        );
        assert_eq!(
            resolve_appearance_mode("dark", Appearance::Light),
            Appearance::Dark
        );
        assert_eq!(
            resolve_appearance_mode("sepia", Appearance::Light),
            Appearance::Dark
        );
    }
}
