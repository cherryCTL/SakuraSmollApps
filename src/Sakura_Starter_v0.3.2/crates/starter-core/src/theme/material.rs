//! v0.9.49: the MATERIAL STYLE system — one shared resolver that turns the
//! active Sakura `ThemeTokens` into the derived surface colours of the two
//! new materials, Aero (translucent theme-tinted glass, after Windows 7
//! Aero Glass) and Aqua (glossy polished enamel, after classic Mac OS X
//! Aqua), plus the untouched Default baseline.
//!
//! Design rules (the v0.9.49 field brief):
//!   · ONE owner. No page or component computes material colours — the
//!     resolver receives the current theme tokens, the appearance, the
//!     selected `MaterialStyle` and the transparency percentage, and
//!     returns the resolved `MaterialTokens`; the root shell publishes
//!     them as CSS custom properties plus one canonical `data-material`
//!     attribute, and every material rule in main.css keys off that.
//!   · Theme-aware, never theme-named. Every colour below is DERIVED from
//!     the resolved tokens (primary / secondary / label / the surface
//!     family), so Wedding Rose produces rose-violet glass and Jade
//!     Dynasty green glass with no per-theme branch anywhere. The 24
//!     catalogue records and their eight roles are untouched.
//!   · Two genuinely different appearances. Dark and Light resolve the
//!     whole material independently — dark Aero is a dark translucent
//!     palette-tinted glass (never milky white), dark Aqua keeps deep,
//!     saturated enamel bodies (never pale buttons), and neither is a
//!     white gradient stamped over the other's resolution.
//!   · Transparency is a MATERIAL property with one shared meaning
//!     (0% = most opaque, 100% = most background visible) but two
//!     material-specific implementations: Aero maps it onto the alpha of
//!     the actual translucent surface layers (clamped to a safe floor so
//!     100% never turns the surface invisible), Aqua maps it onto how
//!     much the enamel blends with the underlying resolved Sakura
//!     surface (the gloss, the bevels and the gradient stops stay).
//!     v0.9.108: the v0.9.107 opaque-Aqua experiment is REVERTED (a
//!     field report: «استایل aqua الان انیمیشن‌ها رو رد نمی‌کنه مثل
//!     aero یعنی opeq شده قرار بود اینوطوری نشه») — under Aqua the
//!     whole surface family rides the SAME gel ladder again (0.98 → 0.72
//!     floor), so the waterfall reads through the panels and the
//!     controls exactly like it always did from v0.9.49 to v0.9.106 and
//!     exactly like the Aero glass does; the v0.9.107 LAYERING fix (the
//!     particles stay UNDER the panels, never painted over them) is
//!     untouched. It
//!     never rides the CSS `opacity` property — foreground text, icons,
//!     borders and interactive ink are never faded.
//!   · Cheap. One pass of integer/float colour math per resolve, called
//!     once per root render — the same cadence the theme resolver has
//!     always had. No background work, no caching layer to invalidate.

use super::resolver::{Appearance, ThemeTokens};

/// The three selectable materials — the persisted setting's typed form.
/// `Default` is the historical Sakura surface resolution (fully opaque,
/// no material layer at all); `Aero` and `Aqua` are the v0.9.49 members.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MaterialStyle {
    #[default]
    Default,
    Aero,
    Aqua,
}

impl MaterialStyle {
    /// Parse the persisted value; anything unknown (including a retired
    /// future slug) folds back onto the Default baseline.
    pub fn from_str(value: &str) -> Self {
        match value {
            "aero" => Self::Aero,
            "aqua" => Self::Aqua,
            _ => Self::Default,
        }
    }
    /// The canonical slug — the persisted setting value AND the root
    /// shell's `data-material` attribute value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Aero => "aero",
            Self::Aqua => "aqua",
        }
    }
}

/// The resolved material layer — every colour is a ready-to-use CSS colour
/// string. `Default` resolves to an empty variable block (the base Sakura
/// tokens ARE the material); Aero and Aqua resolve their own vocabulary plus
/// translucent/enamel overrides of the five base surface tokens
/// (`--island`, `--elevated`, `--input`, `--hover`, `--selected`) so the
/// long tail of existing components follows the material automatically.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MaterialTokens {
    pub style: MaterialStyle,
    /// The full CSS custom-property block appended to the root shell's
    /// inline style (each entry `--name:value;`). Empty for Default.
    pub css_vars: String,
}

/// Resolve the material layer for the current theme, appearance, material
/// and transparency (0–100). See the module docs for the derivation rules.
pub fn resolve_material(
    tokens: &ThemeTokens,
    appearance: Appearance,
    style: MaterialStyle,
    transparency: u8,
) -> MaterialTokens {
    let t = (transparency as f32 / 100.0).clamp(0.0, 1.0);
    let css_vars = match style {
        MaterialStyle::Default => String::new(),
        MaterialStyle::Aero => aero_vars(tokens, appearance, t),
        MaterialStyle::Aqua => aqua_vars(tokens, appearance, t),
    };
    MaterialTokens { style, css_vars }
}

/// v0.9.54: the FIXED material transparency both shells resolve Aero and
/// Aqua at — the v0.9.49 Transparency slider retired with its setting (a
/// field report: "remove the transparency slider from the settings and
/// just apply 50% on both Aqua and Aero — I think it turns out better"),
/// so the glass and the enamel fly the one shipped half-and-half
/// percentage everywhere. The resolver keeps its parameter so the
/// engine's own unit tests can still walk the whole alpha span (see the
/// in-file battery below).
pub const MATERIAL_TRANSPARENCY_PERCENT: u8 = 50;

// ── shared colour math ────────────────────────────────────────────────────

type Rgb = (u8, u8, u8);

fn parse(token: &str) -> Rgb {
    let value = token.trim_start_matches('#');
    if value.len() != 6 {
        return (120, 120, 120);
    }
    (
        u8::from_str_radix(&value[0..2], 16).unwrap_or(120),
        u8::from_str_radix(&value[2..4], 16).unwrap_or(120),
        u8::from_str_radix(&value[4..6], 16).unwrap_or(120),
    )
}

fn mix(a: Rgb, b: Rgb, weight_b: f32) -> Rgb {
    (
        (a.0 as f32 * (1.0 - weight_b) + b.0 as f32 * weight_b).round().clamp(0.0, 255.0) as u8,
        (a.1 as f32 * (1.0 - weight_b) + b.1 as f32 * weight_b).round().clamp(0.0, 255.0) as u8,
        (a.2 as f32 * (1.0 - weight_b) + b.2 as f32 * weight_b).round().clamp(0.0, 255.0) as u8,
    )
}

/// Lighten toward white (weight 0..1).
fn lighten(a: Rgb, weight: f32) -> Rgb {
    mix(a, (255, 255, 255), weight)
}
/// Darken toward black.
fn darken(a: Rgb, weight: f32) -> Rgb {
    mix(a, (0, 0, 0), weight)
}

fn rgba(rgb: Rgb, alpha: f32) -> String {
    let a = alpha.clamp(0.0, 1.0);
    format!("rgba({}, {}, {}, {:.3})", rgb.0, rgb.1, rgb.2, a)
}

/// Linear-lightness saturation push toward the most-saturated channel
/// extreme — the Rust twin of the CSS `saturate()` filter the glass uses,
/// so the tint's increased saturation is baked even without a filter.
fn saturate_tint(a: Rgb, amount: f32) -> Rgb {
    let mean = (a.0 as f32 + a.1 as f32 + a.2 as f32) / 3.0;
    let push = |channel: u8| {
        let value = channel as f32 + (channel as f32 - mean) * amount;
        value.clamp(0.0, 255.0).round() as u8
    };
    (push(a.0), push(a.1), push(a.2))
}

/// Alpha span for one surface family: `t` (transparency 0→1) walks from the
/// most-opaque alpha down to a clamped floor — 0% is the glassiest OPAQUE
/// glass, 100% the most see-through glass that is still visibly there.
fn alpha_span(opaque: f32, floor: f32, t: f32) -> f32 {
    opaque + (floor - opaque) * t
}

// ── Aero ──────────────────────────────────────────────────────────────────

/// The Aero variable block. Alpha schedule (dark / light share the spans,
/// the tints differ): islands 0.90→0.42, elevated +0.04, inputs 0.84→0.44
/// (an inset glass), hovers/selected +0.06, floating menus 0.93→0.58 — the
/// dropdown needs more body than the panels it floats over. The rim, top
/// luminous edge and side reflections are theme-tinted, never white flat
/// in Dark; the frosted sidebar keeps its fixed blur in CSS (blur is a
/// separate material property from transparency).
fn aero_vars(tokens: &ThemeTokens, appearance: Appearance, t: f32) -> String {
    let primary = parse(&tokens.primary);
    let secondary = parse(&tokens.secondary);
    let island = parse(&tokens.island);
    let elevated = parse(&tokens.elevated);
    let input = parse(&tokens.input);
    let hover = parse(&tokens.hover);
    let selected = parse(&tokens.selected);

    let (tint, glass_input, rim_tint) = match appearance {
        Appearance::Dark => (
            // Dark glass: the panel body stays DARK — the island colour
            // pushed a little further into the palette accent, slightly
            // saturated, so the theme colour reads through the glass.
            saturate_tint(mix(island, mix(primary, secondary, 0.5), 0.14), 0.18),
            // The inset field glass is DEEPER than the panel body.
            mix(input, (10, 9, 14), 0.30),
            lighten(mix(primary, secondary, 0.5), 0.22),
        ),
        Appearance::Light => (
            // Light glass keeps its light body — a gentler accent kiss
            // (a heavy mix darkened amber palettes like Kohaku past the
            // light-waterline), the saturation still baked in.
            saturate_tint(mix(island, mix(primary, secondary, 0.5), 0.10), 0.12),
            mix(input, (255, 255, 255), 0.22),
            mix(primary, secondary, 0.5),
        ),
    };

    let a_island = alpha_span(0.90, 0.42, t);
    let a_elevated = (a_island + 0.04).min(0.96);
    let a_input = alpha_span(0.84, 0.44, t);
    let a_hover = (a_island + 0.06).min(0.97);
    let a_menu = alpha_span(0.93, 0.58, t);

    let aero_island = rgba(tint, a_island);
    let aero_elevated = rgba(mix(tint, elevated, 0.35), a_elevated);
    let aero_input = rgba(glass_input, a_input);
    let aero_hover = rgba(hover, a_hover);
    let aero_selected = rgba(selected, (a_island + 0.08).min(0.97));
    let aero_menu = rgba(mix(tint, elevated, 0.25), a_menu);
    // The rim carries the palette; the top edge is a thin luminous rim in
    // the theme's own light (white-ish in Light, palette-lit in Dark).
    let aero_rim = rgba(rim_tint, (0.62 - 0.10 * t).max(0.40));
    let aero_rim_strong = rgba(rim_tint, (0.78 - 0.10 * t).max(0.55));
    let aero_top_rim = match appearance {
        Appearance::Dark => rgba(lighten(rim_tint, 0.45), 0.42),
        Appearance::Light => rgba((255, 255, 255), 0.62),
    };
    let aero_side = rgba(rim_tint, 0.24);
    let aero_sheen = match appearance {
        Appearance::Dark => rgba(lighten(rim_tint, 0.35), 0.20),
        Appearance::Light => rgba((255, 255, 255), 0.34),
    };
    // Primary actions keep the theme Primary (nearly solid) with a glass
    // sheen — the one deliberately bright, saturated surface in the kit.
    let aero_primary = rgba(primary, 0.93);
    let aero_secondary = rgba(secondary, 0.85);
    // Buttons: a touch more accent than the panels, so controls read
    // raised without matching the panels' exact body.
    let aero_button = rgba(mix(tint, mix(primary, secondary, 0.5), 0.10), a_island);

    format!(
        "--aero-island:{aero_island};--aero-elevated:{aero_elevated};--aero-input:{aero_input};--aero-hover:{aero_hover};--aero-selected:{aero_selected};--aero-menu:{aero_menu};--aero-button:{aero_button};--aero-primary:{aero_primary};--aero-secondary:{aero_secondary};--aero-rim:{aero_rim};--aero-rim-strong:{aero_rim_strong};--aero-top-rim:{aero_top_rim};--aero-side:{aero_side};--aero-sheen:{aero_sheen};\
--island:{aero_island};--elevated:{aero_elevated};--input:{aero_input};--hover:{aero_hover};--selected:{aero_selected};"
    )
}

// ── Aqua ──────────────────────────────────────────────────────────────────

/// The Aqua variable block. The enamel vocabulary: five gradient stops for
/// the primary action (upper highlight / upper / mid / lower / bottom
/// shading), a secondary enamel for plain controls, a restrained panel
/// enamel pair, recessed inputs, active/selected surfaces, the thin
/// reflective rim, the specular gloss, and the shadow ink — every one
/// derived from the palette. v0.9.108: the SURFACE family (the panels,
/// the headings, the menus, the inputs, the hover/selected states) rides
/// the SAME gel ladder the primary/button stops ride (0.98 → 0.72 floor)
/// — the v0.9.107 opaque-Aqua experiment is reverted by the field
/// report: Aqua must let the waterfall read through its islands exactly
/// like the Aero glass does («انیمیشن‌ها رو رد نمی‌کنه مثل aero»), with
/// the particles themselves staying UNDER the panels (the v0.9.107
/// layering fix, kept).
fn aqua_vars(tokens: &ThemeTokens, appearance: Appearance, t: f32) -> String {
    let primary = parse(&tokens.primary);
    let secondary = parse(&tokens.secondary);
    let island = parse(&tokens.island);
    let elevated = parse(&tokens.elevated);
    let input = parse(&tokens.input);
    let hover = parse(&tokens.hover);
    let selected = parse(&tokens.selected);
    let accent = mix(primary, secondary, 0.5);

    // The enamel base for each family: Dark keeps the BODY dark and deep —
    // the accent saturates a dark carrier; Light rides a brighter, lighter
    // enamel off the palette's own light surfaces. v0.9.50: the panel
    // ladder gains a TOP highlight with real presence and a BOTTOM shade
    // stop (--aqua-panel-c) — the classic Aqua read needs the body itself
    // to step lighter→body→darker, not just a 5% whisper at the top.
    let (enamel, plain_enamel, panel_base, panel_hi, panel_lo, input_base) = match appearance {
        Appearance::Dark => (
            // Primary-action enamel: the palette Primary itself, deepened
            // at the bottom, glossy at the top — bright by design, like the
            // classic polished control, but the lower half stays rich.
            primary,
            // Plain buttons: a dark saturated enamel carrier.
            mix(island, accent, 0.30),
            // Panels keep the theme's dark island character.
            island,
            lighten(island, 0.09),
            darken(island, 0.06),
            mix(input, (10, 9, 14), 0.18),
        ),
        Appearance::Light => (
            primary,
            mix(elevated, accent, 0.22),
            island,
            lighten(elevated, 0.09),
            darken(island, 0.05),
            mix(input, (255, 255, 255), 0.18),
        ),
    };

    // Transparency: how much of the underlying resolved surface bleeds
    // into the enamel (color blend). The GEL ladder carries the gentle
    // alpha ease for EVERY Aqua stop — the material never dissolves, it
    // thins together (0.98 → 0.72 floor), and the gloss and bevels keep
    // their own strength. v0.9.108: the surface family rides the same
    // ladder again, so the waterfall behind the pages reads through the
    // panels and the controls under Aqua, exactly like the Aero glass.
    let blend = t * 0.55;
    let a_gel = 0.98 - t * 0.26; // 0.98 → 0.72 floor — every Aqua stop
    let blend_toward = |colour: Rgb, underlying: Rgb| mix(colour, underlying, blend);
    let gel_colour = |colour: Rgb, underlying: Rgb| rgba(blend_toward(colour, underlying), a_gel);

    // v0.9.50: the gel ladder opens wider (a field report: "aqua didn't
    // quite come out — polish it more") — a BRIGHTER upper highlight and a
    // DEEPER bottom shading give the candy-button its contrast, while the
    // mid/lower hard step keeps the classic glossy-gel read.
    // v0.9.107: the gel stops keep the thinning ladder (the retired
    // primary/button repaints — kept in the vocabulary for the tests and
    // any future comeback); everything the PAGES actually paint with is
    // resolved through the OPAQUE twin below.
    let stops = |base: Rgb, under: Rgb| {
        // upper highlight / upper / mid / lower / bottom shading — each a
        // ready rgba() carrying the gel's own alpha.
        (
            gel_colour(lighten(base, 0.19), under),
            gel_colour(lighten(base, 0.07), under),
            gel_colour(base, under),
            gel_colour(darken(base, 0.16), under),
            gel_colour(darken(base, 0.30), under),
        )
    };
    let (p_a, p_b, p_c, p_d, p_e) = stops(enamel, island);
    let (b_a, b_b, b_c, b_d, b_e) = stops(plain_enamel, island);
    // v0.9.108: the SURFACE family — back on the GEL ladder (the
    // v0.9.107 opaque twin is reverted). These feed .island /
    // .metric-card / the sidebar plate / the dropdown / the context menu
    // / the modal cards AND the five base token overrides
    // (--island/--elevated/--input/--hover/--selected) the long tail of
    // components paints with, so under Aqua the waterfall reads through
    // every panel and control — the look v0.9.49→v0.9.106 shipped.
    let panel_a = gel_colour(panel_hi, island);
    let panel_b = gel_colour(panel_base, island);
    // v0.9.50: the third panel stop — the enamel's own bottom shade.
    let panel_c = gel_colour(panel_lo, island);
    let heading_a = gel_colour(lighten(elevated, 0.09), elevated);
    let heading_b = gel_colour(elevated, elevated);
    let menu_a = gel_colour(lighten(island, 0.09), island);
    let menu_b = gel_colour(mix(island, accent, 0.10), island);
    let input_a = gel_colour(lighten(input_base, 0.05), input);
    let input_b = gel_colour(mix(input_base, accent, 0.06), input);
    let aqua_input = gel_colour(input_base, input);
    let aqua_hover = gel_colour(hover, hover);
    let aqua_selected = gel_colour(selected, selected);
    let aqua_active_a = gel_colour(lighten(selected, 0.07), selected);
    let aqua_active_b = gel_colour(darken(selected, 0.10), selected);

    let aqua_rim = rgba(match appearance {
        Appearance::Dark => lighten(accent, 0.30),
        Appearance::Light => mix(accent, (255, 255, 255), 0.35),
    }, (0.66 - 0.10 * t).max(0.45));
    let aqua_gloss = match appearance {
        Appearance::Dark => rgba((255, 255, 255), 0.30),
        Appearance::Light => rgba((255, 255, 255), 0.55),
    };
    let aqua_gloss_strong = match appearance {
        Appearance::Dark => rgba((255, 255, 255), 0.42),
        Appearance::Light => rgba((255, 255, 255), 0.72),
    };
    // v0.9.50: the SHEEN pair — the wide liquid highlight band the classic
    // Aqua surfaces wear across their top. The colours are WHITE-family at
    // both ends so the fade never hue-shifts mid-gradient; the strength is
    // a GLOSS property (like the rims and the bevels), so it keeps its own
    // presence while the transparency walks the enamel stops alone — and
    // Dark keeps the band REstrained (a wet dark sheen, never a milky
    // wash) while Light carries the brighter, richer gloss.
    let (aqua_sheen_a, aqua_sheen_b) = match appearance {
        Appearance::Dark => (rgba((255, 255, 255), 0.11), rgba((255, 255, 255), 0.0)),
        Appearance::Light => (rgba((255, 255, 255), 0.30), rgba((255, 255, 255), 0.0)),
    };
    let aqua_shadow = rgba(
        match appearance {
            Appearance::Dark => (5, 4, 9),
            Appearance::Light => (56, 52, 68),
        },
        0.42,
    );

    format!(
        "--aqua-primary-a:{p_a};--aqua-primary-b:{p_b};--aqua-primary-c:{p_c};--aqua-primary-d:{p_d};--aqua-primary-e:{p_e};--aqua-button-a:{b_a};--aqua-button-b:{b_b};--aqua-button-c:{b_c};--aqua-button-d:{b_d};--aqua-button-e:{b_e};--aqua-panel-a:{panel_a};--aqua-panel-b:{panel_b};--aqua-panel-c:{panel_c};--aqua-heading-a:{heading_a};--aqua-heading-b:{heading_b};--aqua-menu-a:{menu_a};--aqua-menu-b:{menu_b};--aqua-input:{aqua_input};--aqua-input-a:{input_a};--aqua-input-b:{input_b};--aqua-hover:{aqua_hover};--aqua-selected:{aqua_selected};--aqua-active-a:{aqua_active_a};--aqua-active-b:{aqua_active_b};--aqua-rim:{aqua_rim};--aqua-gloss:{aqua_gloss};--aqua-gloss-strong:{aqua_gloss_strong};--aqua-sheen-a:{aqua_sheen_a};--aqua-sheen-b:{aqua_sheen_b};--aqua-shadow:{aqua_shadow};\
--island:{panel_b};--elevated:{heading_b};--input:{aqua_input};--hover:{aqua_hover};--selected:{aqua_selected};"
    )
}

// NOTE: every Aqua stop carries its own alpha inside the rgba() colour
// itself (the enamel's global thin-together behaviour), so no separate
// alpha variable exists — the gloss and rim keep their own fixed strengths.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{catalog::themes, resolve_theme};

    const MATERIALS: [MaterialStyle; 3] = [
        MaterialStyle::Default,
        MaterialStyle::Aero,
        MaterialStyle::Aqua,
    ];

    fn luminance(rgb: Rgb) -> f32 {
        let channel = |value: u8| {
            let c = value as f32 / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(rgb.0) + 0.7152 * channel(rgb.1) + 0.0722 * channel(rgb.2)
    }

    /// Pull the value of one `--name:value;` entry out of a css_vars block.
    fn var<'a>(vars: &'a str, name: &str) -> &'a str {
        let needle = format!("{name}:");
        vars.split(';')
            .find(|entry| entry.starts_with(&needle))
            .map(|entry| &entry[needle.len()..])
            .unwrap_or("")
    }

    fn rgba_alpha(value: &str) -> f32 {
        // "rgba(r, g, b, a)"
        value
            .rsplit(',')
            .next()
            .map(|tail| {
                tail.trim()
                    .trim_end_matches(')')
                    .parse::<f32>()
                    .unwrap_or(1.0)
            })
            .unwrap_or(1.0)
    }

    fn rgba_rgb(value: &str) -> Rgb {
        let parts: Vec<&str> = value
            .trim_start_matches("rgba(")
            .trim_end_matches(')')
            .split(',')
            .collect();
        (
            parts.first().and_then(|p| p.trim().parse().ok()).unwrap_or(0),
            parts.get(1).and_then(|p| p.trim().parse().ok()).unwrap_or(0),
            parts.get(2).and_then(|p| p.trim().parse().ok()).unwrap_or(0),
        )
    }

    #[test]
    fn slug_round_trips_and_unknown_folds_to_default() {
        for (slug, style) in [
            ("default", MaterialStyle::Default),
            ("aero", MaterialStyle::Aero),
            ("aqua", MaterialStyle::Aqua),
        ] {
            assert_eq!(MaterialStyle::from_str(slug), style);
            assert_eq!(style.as_str(), slug);
        }
        assert_eq!(MaterialStyle::from_str("frosted"), MaterialStyle::Default);
        assert_eq!(MaterialStyle::from_str(""), MaterialStyle::Default);
    }

    #[test]
    fn every_theme_resolves_every_material_in_both_appearances() {
        for theme in themes() {
            for appearance in [Appearance::Dark, Appearance::Light] {
                let tokens = resolve_theme(theme.slug, appearance);
                for material in MATERIALS {
                    let resolved = resolve_material(&tokens, appearance, material, 48);
                    assert_eq!(resolved.style, material);
                    match material {
                        MaterialStyle::Default => {
                            assert!(resolved.css_vars.is_empty());
                        }
                        MaterialStyle::Aero | MaterialStyle::Aqua => {
                            assert!(!resolved.css_vars.is_empty());
                            assert!(resolved.css_vars.contains("--island:"));
                            assert!(resolved.css_vars.contains("--hover:"));
                            assert!(resolved.css_vars.contains("--selected:"));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn aero_surfaces_are_translucent_and_transparency_walks_the_alpha() {
        for theme in themes() {
            for appearance in [Appearance::Dark, Appearance::Light] {
                let tokens = resolve_theme(theme.slug, appearance);
                let opaque = resolve_material(&tokens, appearance, MaterialStyle::Aero, 0);
                let mid = resolve_material(&tokens, appearance, MaterialStyle::Aero, 48);
                let clear = resolve_material(&tokens, appearance, MaterialStyle::Aero, 100);

                let a_opaque = rgba_alpha(var(&opaque.css_vars, "--aero-island"));
                let a_mid = rgba_alpha(var(&mid.css_vars, "--aero-island"));
                let a_clear = rgba_alpha(var(&clear.css_vars, "--aero-island"));
                assert!(a_opaque > a_mid, "{} {:?}", theme.slug, appearance);
                assert!(a_mid > a_clear, "{} {:?}", theme.slug, appearance);
                // The safe floor: 100% transparency never makes the glass
                // invisible, and the tint stays present at every step.
                assert!(a_clear >= 0.40, "{} {:?} alpha {}", theme.slug, appearance, a_clear);
                assert!(a_opaque <= 1.0);
                // The floating menu keeps more body than the island glass.
                let menu_opaque = rgba_alpha(var(&opaque.css_vars, "--aero-menu"));
                assert!(menu_opaque > a_opaque);
                // The blur stays a SEPARATE material property: it lives in
                // the CSS, never inside the transparency-mapped colours.
                assert!(!opaque.css_vars.contains("blur"));
            }
        }
    }

    #[test]
    fn aero_glass_follows_the_palette_and_dark_stays_dark() {
        let violet = resolve_theme("violet-purple", Appearance::Dark);
        let jade = resolve_theme("jade-dynasty", Appearance::Dark);
        let violet_glass = resolve_material(&violet, Appearance::Dark, MaterialStyle::Aero, 48);
        let jade_glass = resolve_material(&jade, Appearance::Dark, MaterialStyle::Aero, 48);
        // Different palettes → different glass bodies (no hardcoded tint).
        assert_ne!(
            var(&violet_glass.css_vars, "--aero-island"),
            var(&jade_glass.css_vars, "--aero-island")
        );
        // Dark glass stays a DARK body — never milky white.
        for theme in themes() {
            let tokens = resolve_theme(theme.slug, Appearance::Dark);
            let glass = resolve_material(&tokens, Appearance::Dark, MaterialStyle::Aero, 100);
            let body = rgba_rgb(var(&glass.css_vars, "--aero-island"));
            assert!(
                luminance(body) < 0.14,
                "{} dark aero glass too bright: {:?}",
                theme.slug,
                body
            );
        }
        // Light glass stays light.
        for theme in themes() {
            let tokens = resolve_theme(theme.slug, Appearance::Light);
            let glass = resolve_material(&tokens, Appearance::Light, MaterialStyle::Aero, 48);
            let body = rgba_rgb(var(&glass.css_vars, "--aero-island"));
            assert!(
                luminance(body) > 0.50,
                "{} light aero glass too dark: {:?}",
                theme.slug,
                body
            );
        }
    }

    #[test]
    fn aqua_is_glossy_enamel_not_frosted_glass() {
        for theme in themes() {
            for appearance in [Appearance::Dark, Appearance::Light] {
                let tokens = resolve_theme(theme.slug, appearance);
                let enamel = resolve_material(&tokens, appearance, MaterialStyle::Aqua, 48);
                // A real multi-stop gradient: the primary enamel's TOP and
                // BOTTOM stops sit visibly apart from each other — the
                // ladder spans lighten-to-darken, so even a near-white
                // primary (which cannot lighten further) keeps its glossy
                // band structure through the bottom shading.
                let a = rgba_rgb(var(&enamel.css_vars, "--aqua-primary-a"));
                let e = rgba_rgb(var(&enamel.css_vars, "--aqua-primary-e"));
                let span = |x: Rgb, y: Rgb| {
                    (x.0 as i32 - y.0 as i32).abs() + (x.1 as i32 - y.1 as i32).abs()
                        + (x.2 as i32 - y.2 as i32).abs()
                };
                assert!(span(a, e) >= 30, "{} {:?} flat enamel", theme.slug, appearance);
                // No frosted-glass blur anywhere in the Aqua vocabulary.
                assert!(!enamel.css_vars.contains("blur"));
                // The enamel carries its own gloss and rim colours.
                assert!(!var(&enamel.css_vars, "--aqua-gloss").is_empty());
                assert!(!var(&enamel.css_vars, "--aqua-rim").is_empty());
            }
        }
    }

    #[test]
    fn aqua_dark_bodies_stay_dark_and_light_bodies_stay_light() {
        for theme in themes() {
            let dark = resolve_material(
                &resolve_theme(theme.slug, Appearance::Dark),
                Appearance::Dark,
                MaterialStyle::Aqua,
                48,
            );
            let light = resolve_material(
                &resolve_theme(theme.slug, Appearance::Light),
                Appearance::Light,
                MaterialStyle::Aqua,
                48,
            );
            let dark_panel = rgba_rgb(var(&dark.css_vars, "--aqua-panel-b"));
            let light_panel = rgba_rgb(var(&light.css_vars, "--aqua-panel-b"));
            assert!(luminance(dark_panel) < 0.14, "{} dark aqua panel", theme.slug);
            assert!(luminance(light_panel) > 0.55, "{} light aqua panel", theme.slug);
            // The plain button body stays a dark enamel in Dark (never a
            // pale or white button) and a light enamel in Light.
            let dark_button = rgba_rgb(var(&dark.css_vars, "--aqua-button-c"));
            let light_button = rgba_rgb(var(&light.css_vars, "--aqua-button-c"));
            assert!(luminance(dark_button) < 0.22, "{} dark aqua button", theme.slug);
            assert!(luminance(light_button) > 0.50, "{} light aqua button", theme.slug);
            // Dark is not a white gradient over Light — the resolutions
            // differ in the button body itself.
            assert_ne!(dark_button, light_button);
        }
    }

    #[test]
    fn aqua_gains_a_sheen_and_a_three_stop_panel_ladder() {
        let span = |x: Rgb, y: Rgb| {
            (x.0 as i32 - y.0 as i32).abs() + (x.1 as i32 - y.1 as i32).abs()
                + (x.2 as i32 - y.2 as i32).abs()
        };
        for theme in themes() {
            for appearance in [Appearance::Dark, Appearance::Light] {
                let tokens = resolve_theme(theme.slug, appearance);
                let enamel = resolve_material(&tokens, appearance, MaterialStyle::Aqua, 48);
                // The SHEEN pair exists and is WHITE-family at BOTH ends —
                // the wide top highlight fades through white only, never a
                // hue-shifting grey — and its end stop is fully clear.
                let sheen_a = var(&enamel.css_vars, "--aqua-sheen-a");
                let sheen_b = var(&enamel.css_vars, "--aqua-sheen-b");
                assert!(!sheen_a.is_empty(), "{} {:?}", theme.slug, appearance);
                assert!(!sheen_b.is_empty(), "{} {:?}", theme.slug, appearance);
                assert_eq!(rgba_rgb(sheen_a), (255, 255, 255));
                assert_eq!(rgba_rgb(sheen_b), (255, 255, 255));
                assert_eq!(rgba_alpha(sheen_b), 0.0);
                // Dark's sheen is REstrained (a wet dark sheen, never a
                // milky wash over the deep enamel); Light's is the richer
                // gloss the classic Aqua surfaces wear.
                let dark = resolve_material(
                    &resolve_theme(theme.slug, Appearance::Dark),
                    Appearance::Dark,
                    MaterialStyle::Aqua,
                    48,
                );
                let light = resolve_material(
                    &resolve_theme(theme.slug, Appearance::Light),
                    Appearance::Light,
                    MaterialStyle::Aqua,
                    48,
                );
                let dark_sheen = rgba_alpha(var(&dark.css_vars, "--aqua-sheen-a"));
                let light_sheen = rgba_alpha(var(&light.css_vars, "--aqua-sheen-a"));
                assert!(dark_sheen <= light_sheen, "{} sheen strength", theme.slug);
                assert!(dark_sheen <= 0.16, "{} dark sheen too milky: {}", theme.slug, dark_sheen);
                assert!(light_sheen >= 0.24, "{} light sheen too flat: {}", theme.slug, light_sheen);
                // The panel ladder is three stops now: the top sits
                // lighter than the body, the bottom darker (an enamel with
                // real depth, never a flat two-stop whisper) — and at
                // least one of the two steps is visibly present even for
                // the palette's most extreme near-white/near-black islands.
                let top = rgba_rgb(var(&enamel.css_vars, "--aqua-panel-a"));
                let body = rgba_rgb(var(&enamel.css_vars, "--aqua-panel-b"));
                let bottom = rgba_rgb(var(&enamel.css_vars, "--aqua-panel-c"));
                assert!(!var(&enamel.css_vars, "--aqua-panel-c").is_empty());
                assert!(luminance(top) >= luminance(body), "{} {:?} panel top", theme.slug, appearance);
                assert!(luminance(bottom) <= luminance(body), "{} {:?} panel bottom", theme.slug, appearance);
                assert!(
                    span(top, body) + span(body, bottom) >= 8,
                    "{} {:?} flat panel ladder",
                    theme.slug,
                    appearance
                );
                // The sheen is a GLOSS property: its strength does NOT
                // walk with the transparency — the enamel stops alone thin
                // together.
                let clear = resolve_material(&tokens, appearance, MaterialStyle::Aqua, 100);
                assert_eq!(var(&clear.css_vars, "--aqua-sheen-a"), sheen_a);
            }
        }
    }

    #[test]
    fn aqua_surfaces_stay_translucent_so_the_waterfall_shows_through() {
        // v0.9.108: the field report's contract — «استایل aqua الان
        // انیمیشن‌ها رو رد نمی‌کنه مثل aero یعنی opeq شده قرار بود
        // اینوطوری نشه». Under Aqua (the shipped default) every surface
        // the pages paint with — the five base token overrides AND the
        // panel/heading/menu/input/hover/selected vocabulary — rides the
        // SAME gel ladder the primary stops ride: the exact historical
        // alpha (0.98 → 0.72 floor) at every transparency, never under
        // the floor, and thinning as the transparency rises, so the
        // waterfall behind the pages reads through the panels and the
        // controls exactly like it does under the Aero glass (the
        // v0.9.107 layering fix — the particles themselves stay UNDER
        // the panels — is pinned separately in the GUI contracts).
        for theme in themes() {
            for appearance in [Appearance::Dark, Appearance::Light] {
                let tokens = resolve_theme(theme.slug, appearance);
                let mut previous = 1.0f32;
                for transparency in [0u8, 50, 100] {
                    let enamel =
                        resolve_material(&tokens, appearance, MaterialStyle::Aqua, transparency);
                    // The resolver prints the alpha with three decimals,
                    // so the parsed value agrees with the ladder inside a
                    // half-thousandth — never an exact float equality.
                    let expected = 0.98 - (transparency as f32 / 100.0) * 0.26;
                    for name in [
                        "--island",
                        "--elevated",
                        "--input",
                        "--hover",
                        "--selected",
                        "--aqua-panel-a",
                        "--aqua-panel-b",
                        "--aqua-panel-c",
                        "--aqua-heading-a",
                        "--aqua-heading-b",
                        "--aqua-menu-a",
                        "--aqua-menu-b",
                        "--aqua-input",
                        "--aqua-input-a",
                        "--aqua-input-b",
                        "--aqua-hover",
                        "--aqua-selected",
                        "--aqua-active-a",
                        "--aqua-active-b",
                    ] {
                        let value = var(&enamel.css_vars, name);
                        assert!(!value.is_empty(), "{} {} {:?}", name, theme.slug, appearance);
                        let alpha = rgba_alpha(value);
                        assert!(
                            (alpha - expected).abs() < 0.002,
                            "{} {} {:?} t={} alpha {} is off the gel ladder ({expected})",
                            name,
                            theme.slug,
                            appearance,
                            transparency,
                            alpha
                        );
                        assert!(alpha < 1.0, "{} must stay see-through", name);
                        assert!(alpha >= 0.71, "{} alpha {} under the floor", name, alpha);
                    }
                    let now = rgba_alpha(var(&enamel.css_vars, "--aqua-panel-b"));
                    assert!(
                        now < previous || transparency == 0,
                        "transparency must thin the surfaces (t={transparency})"
                    );
                    previous = now;
                }
            }
        }
    }

    #[test]
    fn aqua_transparency_blends_enamel_toward_the_surface() {
        for theme in themes() {
            for appearance in [Appearance::Dark, Appearance::Light] {
                let tokens = resolve_theme(theme.slug, appearance);
                let opaque = resolve_material(&tokens, appearance, MaterialStyle::Aqua, 0);
                let clear = resolve_material(&tokens, appearance, MaterialStyle::Aqua, 100);
                // The gradient structure survives: the top→bottom span
                // stays visibly glossy even at 100% transparency.
                let a_opaque = rgba_rgb(var(&opaque.css_vars, "--aqua-primary-a"));
                let e_opaque = rgba_rgb(var(&opaque.css_vars, "--aqua-primary-e"));
                let a_clear = rgba_rgb(var(&clear.css_vars, "--aqua-primary-a"));
                let e_clear = rgba_rgb(var(&clear.css_vars, "--aqua-primary-e"));
                let span = |x: Rgb, y: Rgb| {
                    (x.0 as i32 - y.0 as i32).abs() + (x.1 as i32 - y.1 as i32).abs()
                        + (x.2 as i32 - y.2 as i32).abs()
                };
                assert!(span(a_opaque, e_opaque) >= 30);
                assert!(span(a_clear, e_clear) >= 30);
                // At 100% the enamel has blended TOWARD the underlying
                // island colour — the stops moved.
                assert_ne!(a_opaque, a_clear);
                assert_ne!(e_opaque, e_clear);
                // The enamel's own alpha floors: the stops thin together
                // but never dissolve.
                let alpha_clear = rgba_alpha(var(&clear.css_vars, "--aqua-primary-c"));
                assert!(alpha_clear >= 0.71, "{} alpha {}", theme.slug, alpha_clear);
                assert!(alpha_clear < 1.0);
                let alpha_opaque = rgba_alpha(var(&opaque.css_vars, "--aqua-primary-c"));
                assert!(alpha_opaque > alpha_clear, "transparency must thin the enamel");
            }
        }
    }

    #[test]
    fn materials_keep_primary_actions_and_selected_distinguishable() {
        for theme in themes() {
            for appearance in [Appearance::Dark, Appearance::Light] {
                let tokens = resolve_theme(theme.slug, appearance);
                for material in [MaterialStyle::Aero, MaterialStyle::Aqua] {
                    let resolved = resolve_material(&tokens, appearance, material, 48);
                    let hover = var(&resolved.css_vars, "--hover");
                    let selected = var(&resolved.css_vars, "--selected");
                    assert!(!hover.is_empty());
                    assert!(!selected.is_empty());
                    assert_ne!(hover, selected);
                }
            }
        }
    }

    #[test]
    fn material_changes_never_touch_the_theme_tokens_themselves() {
        let tokens = resolve_theme("violet-purple", Appearance::Dark);
        let before = tokens.clone();
        let _ = resolve_material(&tokens, Appearance::Dark, MaterialStyle::Aqua, 100);
        assert_eq!(tokens, before);
    }
}

