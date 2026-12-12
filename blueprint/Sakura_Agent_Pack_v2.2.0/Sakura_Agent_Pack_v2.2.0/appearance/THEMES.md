# Sakura Theme System — Family Theme Authority

**Agent Pack 2.0.0.** This file owns the family's canonical theme catalogue, semantic colour roles, resolver behaviour, Dark/Light/System mode, and renderer-neutral token contract. Theme logic must not be reimplemented independently in individual frontends.

The catalogue and formulas below are family data. Preserve them unless an explicit family-standard revision or a demonstrated defect requires a change. Each frontend maps the shared resolved tokens to its own rendering technology; it does not own another theme catalogue or resolver.

---

## 1. One engine, replaceable frontend projections

The shared Rust Core owns exactly one theme catalogue and resolver. Every frontend adapter consumes the same resolved tokens and maps them to its renderer or colour capabilities; it must not fork the catalogue, formulas, or theme-specific branches. Keep the catalogue data-driven: selectors, loops, and tests iterate `themes()` rather than hard-coding the current count. Optional material layers are derived from the same resolved tokens, never from a parallel catalogue.

## 2. The eight semantic roles

Every theme carries eight semantic roles, always in this order:

`primary secondary label ok warn error muted trunk`

| Role | Meaning |
|---|---|
| `primary` | primary accent — borders, island titles, key emphasis |
| `secondary` | secondary accent — active values, selected markers |
| `label` | neutral field labels and informational emphasis |
| `ok` | healthy, enabled, successful, completed |
| `warn` | warnings, attention, non-fatal limits |
| `error` | failures, destructive, validation |
| `muted` | secondary text, disabled, unknown |
| `trunk` | decorative Sakura artwork only; never essential text |

Status is NEVER communicated by colour alone — always paired with a word,
symbol or marker. This rule applies to every frontend.

## 3. The catalogue — 24 themes, exact values

The first 18 themes store **xterm-256 palette indices**; the last 6 store
exact **`#RRGGBB` hex** values. Both forms are converted to RGB by the
resolver using the standard xterm-256 table (16 base colours, a 6×6×6 cube
at levels `[0, 95, 135, 175, 215, 255]`, grayscale `8 + 10 × (index − 232)`).

| # | Slug | Display name | primary | secondary | label | ok | warn | error | muted | trunk |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | `hanakage` | Hanakage | 218 | 211 | 117 | 114 | 222 | 203 | 245 | 137 |
| 2 | `joyful-sea` | Joyful Sea | 45 | 39 | 159 | 121 | 221 | 203 | 245 | 94 |
| 3 | `emerald-green` | Emerald Green | 78 | 36 | 152 | 156 | 222 | 203 | 245 | 94 |
| 4 | `sunset-yellow` | Sunset Yellow | 221 | 208 | 223 | 114 | 209 | 203 | 245 | 130 |
| 5 | `clean-white` | Clean White | 255 | 250 | 153 | 114 | 222 | 203 | 244 | 245 |
| 6 | `aqualume` | Aqualume | 123 | 75 | 195 | 121 | 229 | 210 | 109 | 67 |
| 7 | `violet-purple` | Violet Purple | 141 | 135 | 183 | 114 | 222 | 203 | 245 | 96 |
| 8 | `coffee-brown` | Coffee Brown | 130 | 137 | 223 | 114 | 222 | 203 | 245 | 94 |
| 9 | `kohaku` | Kōhaku | 160 | 203 | 231 | 114 | 222 | 124 | 245 | 240 |
| 10 | `matcha-garden` | Matcha Garden | 107 | 149 | 230 | 151 | 222 | 203 | 245 | 94 |
| 11 | `midnight-tide` | Midnight Tide | 25 | 39 | 153 | 121 | 221 | 203 | 245 | 60 |
| 12 | `momiji-ember` | Momiji Ember | 160 | 166 | 222 | 114 | 220 | 124 | 245 | 130 |
| 13 | `neon-shibuya` | Neon Shibuya | 45 | 201 | 117 | 121 | 220 | 203 | 245 | 99 |
| 14 | `wisteria-dream` | Wisteria Dream | 183 | 141 | 189 | 151 | 222 | 203 | 245 | 97 |
| 15 | `indigo-washi` | Indigo Washi | 25 | 61 | 189 | 114 | 222 | 203 | 245 | 137 |
| 16 | `jade-dynasty` | Jade Dynasty | 36 | 78 | 152 | 156 | 220 | 203 | 245 | 130 |
| 17 | `frostbite` | Frostbite | 117 | 153 | 195 | 159 | 229 | 203 | 245 | 109 |
| 18 | `cyberneon` | Cyberneon | 46 | 118 | 190 | 154 | 226 | 203 | 245 | 94 |
| 19 | `solar-fury` | Solar Fury | `#D52B35` | `#F07832` | `#FFD166` | `#87D787` | `#FFD166` | `#D52B35` | `#A69AA1` | `#2D2029` |
| 20 | `soulless-moon` | Soulless Moon | `#607FC4` | `#A7C7ED` | `#A7C7ED` | `#87D787` | `#FFD787` | `#C74954` | `#6D7890` | `#242B3B` |
| 21 | `calm-whisper` | Calm Whisper | `#45BFC1` | `#3B78B5` | `#D8C66D` | `#87D787` | `#D8C66D` | `#FF5F5F` | `#7C8796` | `#273A55` |
| 22 | `retro-bit` | Retro Bit | `#F34AA6` | `#27D9E8` | `#8C5BFA` | `#87D787` | `#FFD166` | `#FF5F5F` | `#8175B8` | `#252047` |
| 23 | `crystal-rose` | Wedding Rose | `#7548A8` | `#558FBC` | `#43469A` | `#2F7D57` | `#9A7925` | `#B13B50` | `#777A86` | `#43469A` |
| 24 | `galactic-silence` | Galactic Silence | `#5999F4` | `#984B61` | `#9DBAFF` | `#87D787` | `#FFD787` | `#FF5F5F` | `#6554B5` | `#151A43` |

Naming and compatibility rules:

- **`crystal-rose` is the stored slug and `Wedding Rose` is its display name.** Keep both values distinct.
- A theme-slug rename must include a settings migration so existing users do not lose their selection.
- `hanakage` is the family fallback when a product has not declared another default.
- Adding or retiring a theme is a catalogue-data change in the theme owner, with corresponding tests; it must not require renderer-specific theme logic or a hard-coded theme-count constant.

## 4. The resolver — one formula set

`resolve_theme(slug, appearance)` produces the token set both renderers
consume. Dark and Light are two appearances of ONE theme — the appearance
mode never selects a different catalogue record.

1. **Accent:** `accent = mix(primary, secondary, 40)` — 60 % primary +
   40 % secondary (integer math, rounded).
2. **Palette-tinted surfaces:** both appearances tint their surfaces with
   that accent. Dark is never a text-only recolouring — its surfaces carry
   the palette too:

   | Surface | Dark base | Dark accent | Light base | Light accent |
   |---|---|---:|---|---:|
   | canvas | `(26, 24, 32)` | 8 % | `(243, 243, 243)` | 10 % |
   | island | `(30, 28, 37)` | 9 % | same as canvas | same |
   | elevated | `(39, 36, 48)` | 12 % | `(249, 248, 250)` | 8 % |
   | input | `(19, 18, 25)` | 5 % | `(235, 235, 235)` | 3 % |
   | hover | `(49, 45, 61)` | 15 % | `(224, 224, 224)` | 14 % |
   | selected | `(58, 49, 74)` | 20 % | `(210, 210, 210)` | 20 % |

3. **Contrast resolution:** every one of the eight roles, plus body text
   and dim text, is resolved for readability against ALL SIX surfaces at
   ≥ 4.5:1 (`ensure_contrast_multi`: keep the colour when it already
   passes; otherwise take the smallest luminance move toward black or
   white, in 200 steps, that passes on every surface; documented final
   fallback `(245, 242, 249)`).
4. **Derived tokens:**
   - `border` = the contrast-resolved `primary`;
   - `border_dim` = `primary` blended 35 % toward `(115, 115, 125)`;
   - `button_text` = whichever of `(20, 20, 24)` vs white contrasts better
     on `primary`;
   - **window chrome is neutral and theme-independent** — Dark
     `(37, 36, 43)` background / `(232, 229, 238)` text; Light
     `(237, 236, 239)` / `(52, 50, 58)`. Changing the theme slug NEVER
     recolours the window chrome; only the appearance mode may.
5. **Fallback behaviour:** an unknown or corrupt stored slug resolves to
   the product-declared default theme; use `hanakage` when no product default
   is declared.

These formulas are the family baseline. Preserve their contrast and theme-independence guarantees. Change them only to address a demonstrated defect or an explicit family-standard revision, and update the owning tests with the change.

## 5. Dark / Light / System

- The theme slug and the appearance mode are stored SEPARATELY in settings
  (`theme` + `appearance`).
- The stored appearance values are `dark`, `light` and `system`.
  `system` follows the operating system's light/dark preference (re-read
  periodically while selected, immediately on switch); when the desktop
  preference cannot be read, Dark applies (the historical default).
- Changing the theme or the appearance must NOT reset any other setting.
- Both frontends read the SAME persisted slug and mode and receive changes
  from the same shared source; a change made in one frontend is what the
  other frontend reads next (`ARCHITECTURE.md` — one settings owner).
- The TUI resolves `system` against its documented fallback when no reliable
  desktop appearance source exists (for example, an SSH session); it must
  NOT guess from the terminal background.

## 6. How a GUI adapter consumes the resolver — conceptual contract

The GUI maps the resolved token set into its own rendering technology.
Conceptual surfaces every GUI should be able to represent from the tokens:

- **Canvas** — the application's base background.
- **Island surface** — the primary panel/grouping surface.
- **Elevated surface** — menus, headings, floating chrome.
- **Input surface** — fields and recessed controls.
- **Hover / Selected** — interactive state surfaces.
- **Text / dim text** — body and secondary foregrounds.
- **Border / border_dim** — outlines and separators.
- **Button** — primary fill with its contrast-guaranteed `button_text`.
- **Window chrome** — the neutral, theme-independent titlebar pair.

Pages and components consume the shared semantic tokens; no page or
component defines its own theme values, and no parallel token namespace
may grow beside the canonical one. Any additional visual treatment must be
derived from the resolved tokens and remain inside the selected GUI adapter.

## 7. How a TUI adapter consumes the resolver — conceptual contract

The TUI has no theme engine of its own. One terminal adapter maps the
resolved tokens onto the detected terminal colour capability:

- **TrueColor** — exact RGB passes through.
- **256-color** — standard cube conversion (exact cube members
  round-trip exactly).
- **16-color** — nearest base colour.
- **Monochrome** (`NO_COLOR`, `TERM=dumb`, `--no-color`) — every role
  drops to the terminal default; never a wrong colour.

Quantization is a rendering-capability conversion, not a second theme
engine; the semantic MEANING of each role stays identical to the GUI's.
Where a renderer-specific readability adjustment is genuinely needed,
apply it as a generic capability adaptation AFTER shared resolution —
never as a theme-name-specific formula.

## 8. What this file deliberately does NOT standardize

The concrete visual dimensions (island sizes, shapes, radii, spacing,
padding and margin values; sidebar/window/button dimensions and
window-control placement; typography sizes and font stacks; page layouts
and column ratios; navigation design details, animations and
per-component styling) are NOT family law in this file, and no value for
them may be invented or imposed here.

A product's concrete layout, animation, and component styling are owned by that product's frontend implementation and the user's request. This document owns only the family theme catalogue and theme-resolution rules.
