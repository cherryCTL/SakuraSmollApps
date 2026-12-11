# Sakura NetScope — GUI Appearance Record

Reference record of how the family's reference implementation (the
Sakura NetScope reference product line, v1.0.0 — now extracted into the
**Sakura Starter**, the official base project that ships this GUI) built
its **graphical frontend's appearance**: the
theme system, the theme names and their exact colours, the materials, the
window chrome, and how every section of the interface is constructed.
Blueprint 4.3.0 retired the family's visual sections (§§3–9, 12, 17 — they
remain retired through the current revision) —
visual design is product-owned now — so this file is where the reference
implementation's desktop look is recorded. A new product owns its own look;
copy the *machinery* described here, not necessarily the palette. The
engineering rules that still bind the GUI live in Blueprint §§10–16 (the
Dioxus Desktop profile).

A product built on the Starter inherits this GUI whole — it is working
shared infrastructure, not a look to re-derive.

Stack: Rust + **Dioxus Desktop 0.7.10** (tao window + the system WebView:
WebKitGTK on Linux, WebView2 on Windows) + one declarative stylesheet. No
external asset files exist at runtime — the CSS, the fonts and the icons are
compiled into the binary. Sources of truth:
`crates/starter-core/src/theme/{catalog,resolver,material}.rs` (the shared
palette and material engine), `crates/starter-gui/src/*` (shell, pages,
petals) and `assets/main.css`. If this file and the code ever disagree, the
code wins. The theme catalogue, the eight semantic roles and the resolver
formulas are centrally documented in **`theming_system.md`** (the Agent
Pack's one theme authority); this record does not repeat them — it records
what the GRAPHICAL side does with them.

---

## 1. Where the colours come from — the shared Core theme system

The GUI has **no theme engine of its own**. One catalogue + one resolver +
one material resolver live in the shared Core; the GUI only publishes their
output as CSS custom properties. A second implementation that happens to use
the same values is still a fork.

**The theme machinery is centrally specified in `theming_system.md`** — the
24-theme catalogue with its exact values, the eight semantic roles, the
60/40 accent mix, the palette-tinted surface table, the ≥ 4.5:1 six-surface
contrast resolution, the derived border/button tokens and the neutral
theme-independent window-chrome pair. Facts a GUI port must additionally
know:

- The catalogue is data-driven: the theme selector iterates `themes()` and
  never hard-codes the count. There is **no theme-card gallery, no swatch
  grid, no per-theme preview** — one `SakuraSelect` dropdown in the Theme &
  surfaces island.
- `crystal-rose` is the slug, `Wedding Rose` the display name;
  `solar-fury` was renamed from `anta-baka` in v0.9.44 (name only, colours
  byte-identical, stored selections migrated — schema 7).
- NetScope's product default is `violet-purple` (schema 6, v0.9.42; also
  the resolver's unknown-slug fallback in this product). The *family*
  fallback for an app with no declared default is `hanakage`.
- The theme slug and the appearance mode are persisted separately
  (`dark` / `light` / `system`); `system` follows the desktop preference,
  re-read ≈ every 10 s while selected, immediately on switch, falling back
  to Dark when detection fails.

---

## 2. Tokens into the WebView — the root shell contract

`App` resolves the theme and material every render and writes **one inline
style of 29 CSS custom properties** onto the root div:

```
--canvas --island --elevated --input --hover --selected --text --text-dim
--primary --secondary --label --ok --warn --error --muted --trunk --border
--border-dim --window-chrome-bg --window-chrome-text --window-chrome-border
--ui-scale --font-family --font-scale --line-height-scale --color-scheme
--button-text --overlay-scrim --card-shadow
```

with appearance-dependent scrim/shadow (Dark: `rgba(10,9,14,.76)` /
`rgba(5,4,9,.55)`; Light: `rgba(244,243,248,.76)` / `rgba(56,52,68,.38)`),
`--font-scale = font_size/13`, `--line-height-scale = line_height/1.45`, and
the material's variable block appended **after** so Aero/Aqua override the
five surface tokens and add their own vocabulary while winning the cascade.

The root element carries the whole shell state:

```rust
div { class: "app-shell {motion} {density} {controls}", style: "{tokens}",
      dir: "{ltr|rtl}", data-material: "{default|aero|aqua}",
      data-appearance: "{dark|light}" }
```

- `motion-normal | reduced-motion | motion-off` (plus OS
  `prefers-reduced-motion`), `density-normal | compact | comfortable`.
- `.app-shell { zoom: var(--ui-scale) }` — the UI scale setting, clamped
  **0.80–1.40**, 5 % steps.
- Every component consumes the variables; **no page CSS copies token
  values**, and no `--c-*` / `--surface-*` / `--theme-*` alias system exists.

**Live propagation:** settings are a Dioxus signal; every save (Settings
page, Ctrl+T theme stepper, Ctrl+↑/↓ appearance, Ctrl+L language) re-renders
`App`, which rewrites the root style — the whole UI repaints with **no
reload and no Apply button**. `document::Title` follows the language live.

**Window creation:** 1240×820 logical (min 700×460), resizable, menu-less.
On Linux/Windows the window is **borderless** (v0.9.34 — the chrome is
always the built-in Sakura one); it starts hidden and a `RevealWindow`
component shows it **60 ms after mount**, so the GTK window never flashes
white before the first themed frame (v0.9.9). The window background is the
theme's `--canvas` (fallback `(27,25,38)`); the icon is one embedded
`assets/icon.png`, set once, never swapped for light/dark (v0.9.12).

---

## 3. The material system — Default / Aero / Aqua (v0.9.49)

Three materials, one resolver (`theme/material.rs`), one switch: the root's
`data-material` attribute. Every material colour is **derived from the
resolved tokens** — Wedding Rose produces rose-violet glass, Jade Dynasty
green glass — with **no per-theme branch anywhere**. Transparency is fixed
at **50 %** everywhere since v0.9.54 (the slider retired).

- **`default`** — the historical Sakura surface resolution, fully opaque;
  no material layer, no extra variables.
- **`aero`** — translucent **theme-tinted glass** (after Windows 7 Aero
  Glass). The resolver publishes `--aero-island/-elevated/-input/-hover/
  -selected/-menu/-button/-primary/-secondary/-rim/-rim-strong/-top-rim/
  -side/-sheen` and overrides the five base surface tokens. Alpha schedule:
  islands 0.90→0.42 across the transparency span, elevated +0.04, inputs
  0.84→0.44 (inset glass), hover +0.06, selected +0.08, floating menus
  0.93→0.58 (a dropdown needs more body than the panels it floats over). The rim,
  top luminous edge and side reflections are theme-tinted — never flat
  white in Dark; primary actions stay nearly solid (0.93) with a glass
  sheen. In CSS the glass adds `backdrop-filter: blur(12px)` on the sidebar
  and 14 px on floating chrome (blur is a separate material property from
  transparency).
- **`aqua`** — glossy **polished enamel** (after classic Mac OS X Aqua).
  Vocabulary: a five-stop gradient ladder for primary actions
  (`--aqua-primary-a…e`: upper highlight / upper / mid / lower / bottom
  shading), a plain-button enamel (`--aqua-button-a…e`), a three-stop panel
  ladder (`--aqua-panel-a/b/c` — lighter→body→darker), heading and menu
  pairs, recessed inputs, hover/selected/active surfaces, a reflective
  `--aqua-rim`, specular `--aqua-gloss`/`-strong`, the wide liquid
  `--aqua-sheen-a/b` band, and `--aqua-shadow` ink. Dark keeps deep,
  saturated enamel bodies (never pale buttons, never milky glass); Light
  rides brighter enamels off the palette's own light surfaces. Every stop
  carries its own alpha inside the rgba() colour — the "gel ladder" that
  thins the whole material together (0.98 → 0.72 floor), so under Aqua the
  waterfall **reads through the panels exactly like the Aero glass**
  (v0.9.108 reverted the v0.9.107 opaque-Aqua experiment by field report).
  No blur under Aqua.

Two cross-cutting rules the tests enforce: **controls never repaint with
the material** (v0.9.80 — the window controls keep their own paint in every
material), and **particles stay under the panels** (the v0.9.107 layering
fix, §8).

---

## 4. Window chrome — the Flower controls

The custom titlebar is the **`WindowControlsIsland`**: a corner dock
"carved into" the floating sidebar island's top corner — a 104×38 px plate
with a **3 px rim** painted `color-mix(--secondary 70%)` on the inline-end
and bottom walls, radius matching the sidebar's squircle corner (it mirrors
to the top-right in Persian, tucked back inside the rim since v0.9.37). The
dock surface is `var(--selected)` — the same surface as the active nav
item. The dock itself is a drag handle; a 28 px magnifier
(`.window-dock-search`) in the island's opposite corner opens the Ctrl+F
finding menu.

**Three control families** (setting `window_control_style`), each 21×21 px
hit targets (25 % reduced in v0.9.39) with an 8 px gap, DOM order
close → maximise → minimise so the row reads **red, green, yellow** left to
right (mirrored in Persian, red window-side in both directions):

- **`normal`** (the Sakura default) — a single glyph **U+273F `✿`** per
  button, painted by `currentColor` from `close: var(--error)`,
  `maximise: var(--ok)`, `minimise: var(--warn)`; hover
  `brightness(1.25) saturate(1.12) scale(1.1)`. Under
  `[data-appearance="light"]` the ink lifts to a fixed vivid palette via
  `color-mix(var(--error) 45%, #ff5f57)` etc. (v0.9.56).
- **`traffic`** — macOS circles (`border-radius: 50%`) in the hardcoded
  `#ff5f57` / `#28c840` / `#febc2e` with dark ×/−/+ marks at 11 px,
  hidden until hover.
- **`classic`** — Windows-style plates (5 px radius, island gradient),
  ×/– at 15 px, and the maximise mark a **pure-CSS square**
  (`.glyph-mark-square::after`, 0.78 em, 1.5 px border — font-independent,
  v0.9.53).

**Drag regions:** the 46 px `.sidebar-chrome-row` grab strip; the 28 px
`.content-drag-strip` with `.drag-grip` — a 120×7 px pill (150 px on hover)
that is itself the grab target (v0.9.48). `WindowResizeHandles` renders 8
transparent edges (N/S/E/W 5 px, corners 9×9 px, `z-index: 1000`)
delegating to `drag_resize_window`, so the borderless window still resizes
like a native one.

---

## 5. The shell — a floating sidebar island over a living canvas

`.app-shell` (flex column, `min-width: 700px` — the v0.9.44 horizontal
floor) → `.app-body` (flex row) → `aside.sidebar` + `main.main-area`.

**The sidebar is a free-floating island** (v0.9.35): 250 px wide
(`--sidebar-width`), floating in a 12 px channel (`--sidebar-float-gap`) on
all sides, **18 px squircle** corners (`--sidebar-island-radius`), a 3 px
rim (`--sidebar-rim`) in `color-mix(--secondary 70%)`. Since v0.9.40 it is
**three layers**: a background layer (surface + rim + a **five-layer shadow
stack** spreading to 88 px + inset top highlight, pointer-transparent), a
midground layer (the clipped petal surface — §8), and a foreground layer
(`padding: 18px 13px 15px`) holding all interactive content.

**Navigation** — monitor group: Dashboard, Configs, (Linux) Mirrors,
SpeedTest, TrafficWatch, SshControl; info group: Settings, About. Nav items
are 38 px min-height, 10 px radius; hover `scale(1.03)` with a glyph-wobble
keyframe; the active item wears `--secondary` text on the `--selected`
surface with a primary-tinted border and a glow shadow. The glyph is 18 px
`--primary`. The footer is the centered product name only.

**Collapse / narrow regimes:** an 18 px full-height `.sidebar-hover-zone` +
a 22 px `.sidebar-collapse-toggle` straddling the seam; body classes
`sidebar-collapsed` / `-peek` / `-narrow` / `-pinned` lift the panel out of
flow and slide it (`margin-inline-start` 12 ↔ −274 px,
`.34s cubic-bezier(.25,.9,.3,1)`), with a 750 ms peek grace and 480 ms
re-arm. Below **900 px** a JS `resize` watcher auto-hides the panel as a
floating cloud; the disabled toggle stays as a landmark.

**Content area** — `.content-midground-layer` (z 0, the stacking-context
containment that keeps particles under the page panels — v0.9.107) → the
drag strip → `.page-viewport` (`padding: 25px 30px 22px; overflow: auto`)
mounting one page component → `.page-stack` centers content at
`max-width: 1500px`. **There is no top toolbar, ever** — the vestigial
`.top-toolbar` CSS rules are dead. Global overlays mount at root: the
Ctrl+F FindingMenu, the switch-failure toast, the UpdateDialog, the resize
handles.

---

## 6. The island design language (`main.css`, 3209 lines)

- **`.island`** — `border: 1px solid color-mix(--border 25%)`,
  `border-radius: var(--radius)` = **14 px**, `background: var(--island)`,
  `overflow: visible` (dropdowns must escape the rounded frame — the exact
  rule is pinned by contract test). `.island-heading` 42 px tall on
  `--elevated` with 13 px top corners; `.island-title` in `--primary`,
  10 px/800. `.island-content` padding `14px 16px 15px` (compact
  10/12/11, comfortable 18/20/19). The **heading-action** pattern (v0.9.61)
  puts action buttons opposite the island title on the heading line.
- **`.metric-card`** — 10 px radius, `color-mix(--elevated 44%)` fill,
  hover lift `translateY(-2px)`; tone classes colour the 18–23 px value.
- **SakuraSelect** — the custom listbox used for **every** dropdown,
  because native `<select>` popups ignore the active theme on WebKitGTK.
  35 px trigger on `--input`, rotating `▾` caret; the list drops below
  (`+5px`) or above (`.upward`, v0.9.27), `max-height: 244px`, `--island`
  fill, 9 px radius, spring entrance `.17s cubic-bezier(.2,.9,.3,1.25)`;
  a full-viewport shield (z 70) closes it; options are 30 px with the
  active option in `--primary`/`--button-text`.
- **Settings rows** — `.setting-field` label + control; `.toggle-setting`
  a 34×19 px track with a 13 px knob (translateX 15 px when checked,
  `--primary` fill); every numeric setting is a `.range-input` slider with
  `accent-color: var(--primary)`; `StepperSetting` is the ‹ value › control.
- **Buttons** — `.action-button` 29 px min-height (v0.9.62), 9 px radius,
  10 px/700 label; `.primary` = `--primary` on `--button-text` with a
  `brightness(1.12)` hover; `.danger`; disabled at `opacity: .4`.
- **Context menu** — `position: fixed`, z 61, min-width 210 px, 10 px
  radius, `--elevated`, `0 12px 32px` shadow.
- **Modals** — `.modal-overlay` (z 60, `--overlay-scrim`,
  `backdrop-filter: blur(9px)`) + `.modal-card` (560 px, 14 px radius). The
  **Install dialog** (480 px, 16 px radius, 44 px blossom medallion, three
  labelled sections, sakura ✿ checkboxes); the **UpdateDialog** (640 px
  wide / 440 px compact, pinned foot row, the
  `update-check-blossom` — a 19 px ✿ spinning 1.3 s inside a 46 px tinted
  circle — and a 250 px `update-progress` rail).
- **Toasts & tooltips** — the switch-failure toast sits fixed at the
  bottom (z 90, error colours, click-dismiss); `[data-tip]::after` draws
  in-document tooltip bubbles (z 96, 0.4 s delay) because native `title`
  tooltips surfaced **behind** the borderless window (v0.9.32).
- **Island scrollboxes** (v0.9.29) — `.region-scroll` etc. size to exactly
  five rows and park a **painted** WebKit scrollbar (8 px thumb,
  `color-mix(--primary 55%)`) on the visual left via a `direction: rtl`
  trick that is purely visual.
- **Naming** — flat kebab-case class names, no BEM; `sakura-*` only for
  the select; materials key off `[data-material="…"]`, appearance off
  `[data-appearance="…"]`, direction off `[dir="rtl"]`.

---

## 7. Pages (all mounted in the page viewport)

| Page | Visual structure |
|---|---|
| **Dashboard** | actions row (Refresh/Pause, connection chip, breathing live-dot) → **Network environment** island (`.env-columns`, 4 cols → 2 ≤1150 px → 1 ≤640 px) → **four region islands** (international / inside network & sites), each with a region symbol, prefix SakuraSelect, ScanToggle pill, a 5-row `.region-scroll` of provider rows (name + latency, `QualityBar`, `StatusBadge`), right-click host menu and a details Dialog; islands pair 2×2 or stack (§9) |
| **Configs** | one configs-island (live state in the heading; Copy-all/NPV/Remote/Cancel/Info/Clear toolbar; LTR textarea output) + a progress island (rail + counts) + file-result grid; Info 3×3 stats, author and NPV passphrase-manager dialogs |
| **Mirrors** (Linux) | the Global/Local duo (≤960 px stacks) + the Current-mirrors island (uniform scrollbox, `.mirror-rank` chips, provider-family chips, visible URLs since v0.9.91) |
| **SpeedTest** | region island with two large scope buttons (◎ global / ◈ inside), live indicator + Stop, `EnvRow` result block (download/upload/latency/jitter/data) — a label/value list, no gauge; Endpoint-health island with `FilterChips` (WORKING/ALL) + `EndpointCard` rows |
| **TrafficWatch** | toolbar (search left ~30 %, route chips right, LTR) → connection-inventory island (`.traffic-group` headers with chevrons + indented `.traffic-subrow`s, process icons, `.usage-chip`, coloured `.route-label`, details dialog) → prefix fast-search island (`.prefix-chip`s, 8-glyph picker dialog) → VPN/proxy provider island |
| **SshControl** | SSH-server island (Start/Stop in the heading, `.server-state-dot`) → Connect island (`.quick-address` chips, host form, `.qr-block`) → Sessions island (INCOMING/OUTGOING `.session-direction` badges, history rows) → Advanced dialog (keys, effective settings) |
| **Diagnostics** | requirements island + `.diag-tools` two-column grid of `.check-row`s with 4-line `data-tip` hover cards |
| **Settings** | `.settings-categories` pill rail (Personalization / Monitoring / VPN). Personalization = the `.personalization-grid` of four equal-height islands (v0.9.80): **Theme & surfaces** (theme, mode, material style, window control style), **Animations** (level, waterfall family, per-surface toggles, reduce-motion), **Font & language** (language, family, size, line height, UI scale, density), **Sound** (volume, toggles, Customize → sub-page with `.sound-event-grid` two-per-row blocks) |
| **Glossary / Shortcuts** | 2-column term grid; registered-shortcuts island with monospace key entries |
| **About** | five action buttons — the first has three faces (Install / Installed → GitHub check / Update pulsing `.pending-update`, v0.9.70) — Info island (64 px `.about-brand` icon + name, version rows, build EnvRows) + `.about-diagnostics` island |
| **Uninstall** | blossom medallion, uppercase labelled sections, ✿-checkbox rows, backup option, hairline actions footer, italic farewell line |
| **Update popup** | the UpdateDialog (§6) riding above every page |

---

## 8. The waterfall — petals, weather and the living background

The signature feature: ambient particles on **two surfaces** — the sidebar
island's midground and the content area's midground layer — always **under**
the page panels (the v0.9.107 `z-index: 0` containment; petals z 1,
snowbank z 0, lightning z 2).

**Architecture.** `ui/petals.rs` (7359 lines) is pure std Rust — RNG,
trajectories, scheduling. `PetalEmitter` (shell.rs) owns **one bounded
`use_future` loop per surface** (never per petal): idle wake ≈ 120 ms,
≈ 16 ms while flying; geometry comes from the tao window's real
`inner_size`/`scale_factor`, not the DOM; prop changes flow through a
non-reactive `Arc<Mutex<PetalControl>>` mailbox so they never restart the
loop. Since v0.9.53 the flight is **CSS-driven**: each member's whole
trajectory is generated once at spawn and **baked into 11 waypoints**
(every 10 %) as CSS custom properties (`--p0x…--p10y`, `--o0…--o10`,
`--r0…--r10`, `--s0…--s10`, `--d`, `--age`, `--size`, `--fill`, `--glow`);
the shared `petal-fall` + `petal-spin` keyframes interpolate them on the
compositor — zero per-frame writes. A 1 px `.petal-flock.flying::after`
"render pump" animation (16 ms) keeps WebKit's render clock awake.

**Palette.** `PetalPalette::from_tokens(primary, secondary, label, text)` —
**10 theme-derived entries** (primary, secondary, blends, ±28°/±55°/±36°
hue shifts), each with a glow shadow. Never a per-theme hardcode: change the
theme, the petals recolour with it.

**Families** (setting `waterfall_animation`):

- **Flower** (default) — ✿ glyphs falling 8.5–15 s: spawn above the top
  edge, one of three landing lanes (44 %/44 %/12 %), a cubic Bézier with
  two clamped random control points and one of 7 easings (Linear, EaseIn,
  EaseOut, EaseInOut, SoftSine, ModulatedDrift, Pulse), two overlapping
  sway waves + weaker vertical oscillation, initial rotation ±90°, total
  spin ±95–285°, flutter 9–28°, a size envelope 0.86→1.0→0.90, an opacity
  arc (fade-in over the first 3.5–8.5 %, a 5 % mid dip, fade-out from
  88 %), glyph size 15.5–29.5 px, peak opacity 0.52–0.88.
- **Ocean** — rising bubbles (factor 1.45) with **20 % fish** (crossers
  and explorers with real 180° turns, Pulse easing) and the **perennial
  seaweed garden**: exactly 2 strands on the sidebar / 8 in the content
  area, planted once, never expiring, bottom-anchored with an infinite
  alternate sway (`petal-sway-perennial`), theme-tinted gradients.
- **Blink** — stars whose opacity arc *is* the blink; ~24 % meteors
  (1–3 s).
- **Rain** — 2 px streaks falling in a fast slice of the flight window
  with the shared wind lean, landing at the **80 % waypoint** on the
  **ground band** (the bottom fifth of the surface — resize-proof,
  v0.9.101), vanishing near-instantly and playing a `.petal-splash`
  ripple; storm-only **lightning**: a full-surface double-stroke flash
  with a jagged bolt at `--lx`.
- **Snow** — soft flakes landing at the 90 % waypoint, a quick 12 % melt
  and `.petal-settle` bloom, plus the **snowbank** — settled drift that
  grows ~9 s to a 48 px cap (0.06–0.22 px per landing, own melt
  countdown), **sidebar-only** since v0.9.106. Since v0.9.104 snow paints
  through a Rust-derived **weather ink** — the theme's `--text` blended
  with 18 % of the secondary hue (bank ink +40 % toward white) — so snow
  is visible on light themes too.

**The weather sky** (v0.9.100) — one process-wide `WeatherState` shared by
both surfaces: moods **calm / balanced / stormy** re-rolled every 7–13 min,
a signed wind lean, a shared lightning cooldown. The sky is why the
waterfall feels alive rather than looped.

**Levels & safeguards.** `PetalMotionMode` Off / Reduced / Normal resolved
from the animation-level ladder (full/half/minimum/off) + OS
reduced-motion. Normal peaks at 18 members per surface (spawn 620–1420 ms,
17 % quiet pauses); Reduced at 6 (2600–4100 ms, sway ×0.58). Rain/Snow
carry density factors (16.0 / 4.8 × a 1.8225 volume lift, v0.9.102/106).
Pause rules freeze ages **and** CSS (`--petal-play-state`); hidden surfaces
clear their spans after a 600 ms grace; span-list writes coalesce on a
100 ms window. The whole subsystem is contract-tested (petal keyframes and
families are pinned in `gui_contracts.rs`).

---

## 9. Responsive & density

Window floor **700×460**. The sidebar boundary is **≤900 px** (JS watcher).
Media queries, in order of the collapse they cause: ≤1150 px
env-columns→2; ≤1080 px tighter page padding and dashboard grid; ≤960 px
mirrors duo→1 col; ≤900 px manage/setup grids→1 col; ≤880 px
dashboard-grid→1 col; ≤820 px configs file rows, about brand, VPN lists→1
col; ≤760 px settings/about/sound grids→1 col; ≤720 px diag tools→1 col,
SSH forms column; ≤640 px env-columns→1; ≤520 px stepper rows stack.
Dashboard island pairing is **not** a media query: islands pair while
`innerWidth ≥ 0.6 × screen.width` (v0.9.44). Density classes retune
paddings and nav heights (compact 33 px / normal 38 px / comfortable 43 px);
`--ui-scale` zooms the whole shell 0.80–1.40.

---

## 10. RTL & typography

The root div carries `dir="ltr|rtl"` from the UI language (English +
Persian, both first-class). Layout mirrors through **logical CSS
properties** (`inset-inline-start`, `margin-inline-start`,
`padding-inline-end`…) throughout; a handful of physical overrides flip
under `[dir="rtl"]` (the window-controls dock, finding rows, the sound-page
head bar). Arabic-script rules: `[dir="rtl"] * { letter-spacing: 0
!important }` (letter-spacing breaks Persian joining), line-height 1.55
(vs 1.45), `unicode-bidi: plaintext` on hosts/IPs/URLs, sliders stay LTR.
Language switches live (Ctrl+L) — the whole shell re-renders with the new
`dir`, the document title included.

**Fonts:** `Vazirmatn-Regular.ttf` + `Vazirmatn-Bold.ttf` (OFL-licensed,
`assets/custom_fonts/`) are base64-embedded by `build.rs` into
`custom-fonts.css` as `@font-face { font-family: 'Sakura Custom Font'; …
src: url(data:font/ttf;base64,…) }`, injected **before** main.css. Persian
prefers `'Sakura Custom Font', Vazirmatn, 'Noto Naskh Arabic', IRANSans,
<base>`; English uses the base stack (`system-ui` default, or
Arial/Georgia/ui-monospace, or the custom prefix). Body size is
`13 px × --font-scale` (setting clamped 11–20); **every** size in the
stylesheet is `calc(Npx * var(--font-scale, 1))`; line-height
`1.45 × --line-height-scale` (clamped 1.20–1.80).

---

## 11. What the tests pin (appearance contracts)

the Core's contract batteries (`starter-core/tests/multi_frontend_contracts.rs`)
read the GUI sources and
asserts the appearance system as source locks — the enforcement arm of this
file:

- `--color-scheme` and the whole colour story are owned by the central
  theme snapshot — no page resolves its own `Appearance`.
- Themed dropdowns use `SakuraSelect` (native selects are banned on
  WebKitGTK); the theme selector iterates the catalogue.
- The exact `.island` rule (border, 14 px radius, `--island` fill,
  `overflow: visible`) is pinned verbatim.
- Petal keyframes (`petal-sway`, the family bodies) and the material
  sections exist in main.css; the island/scrollbox structures per page are
  source-locked.
- Shortcuts: privacy on Ctrl+P, light/dark on Ctrl+↑/↓, the theme stepper
  on Ctrl+T.
- The binary is fully themed with **no external asset files** — fonts, CSS
  and icons are all embedded (v0.4.0 custom fonts).

---

## 12. Reusing this system in a new product

1. The catalogue, the resolver and the material resolver live in the
   **Core**; the GUI only publishes their output as CSS custom properties.
   Never fork the palette math into pages or components.
2. Keep the 29-property vocabulary and the `data-material` /
   `data-appearance` / `dir` root contract; components consume variables,
   pages never copy token values.
3. One resolver call per render; theme changes rewrite the root style and
   repaint live — no reload, no Apply button, no global transition
   animation.
4. Window chrome is neutral and theme-independent; the theme never
   recolours the titlebar.
5. Materials are derived from tokens, never theme-named; controls never
   repaint with the material; particles always stay under the panels.
6. Dropdowns are custom (SakuraSelect) because native popups ignore the
   theme on WebKitGTK — the same will bite any WebKit-based toolkit.
7. The borderless window needs: hidden-until-themed startup (no white
   flash), in-page tooltips (native titles surface behind the window),
   drag regions and 8 resize handles.
8. Particles: pure-Rust math + CSS-baked waypoints; one loop per surface;
   theme-derived palette; Off/Reduced/Normal levels; OS reduced-motion
   respected; z-order under the content.
9. RTL is a root `dir` switch over logical properties, plus the
   Arabic-script rules (letter-spacing 0, taller lines, plaintext bidi on
   technical strings).
10. Pin the CSS contract rules verbatim in tests, like `gui_contracts.rs`
    does — a visual system that is not source-locked will drift.

---

## 13. Appearance milestones (curated)

| Version | Change |
|---|---|
| v0.9.9 | window hidden until the first themed frame (no GTK white flash) |
| v0.9.12 | ONE app icon everywhere, never swapped for light/dark |
| v0.9.28–32 | island scrollboxes with painted scrollbars; sidebar collapse + hover peek; in-page `data-tip` tooltips |
| v0.9.34–39 | chrome always the built-in borderless Sakura one; floating sidebar island; 3 px rim; ✿ glyph controls; dock 104×38 with 21 px buttons |
| v0.9.40 | sidebar three-layer composition + the petal emitter |
| v0.9.44 | 700 px horizontal floor; dashboard pairing at 60 % of screen width |
| v0.9.47–48 | five-layer island shadow; the grip pill becomes the drag target; animation ladder re-cut |
| v0.9.49–50 | the MATERIAL system (Aero glass / Aqua enamel, `data-material`); Aqua's three-stop panel ladder + sheen |
| v0.9.53–54 | CSS-baked petal flight; Aero/Aqua fixed 50 % transparency; waterfall families |
| v0.9.56 | `data-appearance`; light-mode ✿ ink lifted to the vivid palette |
| v0.9.62 | Bubble → **Ocean** (fish, more bubbles); action buttons −15 % |
| v0.9.70–77 | the update center (spinning blossom, download rail); refreshed Install dialog; bilingual release notes |
| v0.9.78–82 | Sound customize sub-page; equal-height personalization grid; **controls never repaint with the material**; proxy-prefix chips |
| v0.9.97–106 | Rain and Snow families; the shared three-mood weather sky; ground band; snowbank (sidebar-only); Rust-baked weather ink; +35 % weather speed and volume |
| v0.9.107 | the layering fix — particles strictly under the page islands |
| v0.9.108 | Aqua back on the gel ladder (the opaque experiment reverted) |
| v1.0.0 | stable template milestone — the record this file describes |
| Sakura Starter 0.2.0 | the Home landing slot becomes the element SHOWCASE (§23.9 — one live sample per shared element in its own island: island+title bar, button, toggle, slider, input, dropdown, stepper, dialog); the Appearance tab gains the fourth SOUND island (volume slider, three toggles, the customize button) and its SoundCustomizePage (one block per event: preview, custom picker, the theme dropdown, the per-event volume slider) |
