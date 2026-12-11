# Sakura TUI Appearance Record

Reference record of the family's terminal look: how the **Sakura Starter**
(the family's official base project, extracted from the reference product
line Sakura NetScope) builds its **terminal frontend's appearance** — the
theme system, the Hamburger Navigation frame, the islands, the glyphs and
every screen's construction. The concrete look recorded here is the
reference implementation the Starter ships; a new product built on the
Starter inherits it as its working baseline and owns its own changes from
there. The engineering rules that still bind the TUI live in Blueprint §22
(Ratatui/Crossterm profile).

Sources of truth: `crates/starter-core/src/theme/{catalog,resolver}.rs`
(the shared palette engine) and `crates/starter-tui/src/*` (the terminal
adapter and every screen). If this file and the code ever disagree, the
code wins. The catalogue, the eight semantic roles and the resolver
formulas are centrally documented in **`theming_system.md`** (the Agent
Pack's one theme authority); this record does not repeat them — it records
what the TERMINAL side does with them.

---

## 1. Where the colours come from — the shared Core theme system

The TUI has **no theme engine of its own**. One catalogue + one resolver
live in the Core; the terminal adapter only quantizes their output onto
the terminal's colour capability (Blueprint §22.4). A second
implementation that happens to use the same values is still a fork.

**The theme machinery is centrally specified in `theming_system.md`** —
the 24-theme catalogue with its exact values (18 xterm-256 palettes + 6
hex records), the eight semantic roles, the 60/40 accent mix, the
palette-tinted surface table, the ≥ 4.5:1 six-surface contrast resolution
and the derived border/button/chrome tokens. This section records only the
facts a TERMINAL port must know:

- The catalogue is data-driven: never hard-code the theme count (24) into
  selectors, loops or tests.
- `crystal-rose` is the slug, `Wedding Rose` the display name (kept for
  stored-settings compatibility); `solar-fury` was renamed from
  `anta-baka` in the reference's v0.9.44 — the NAME only, every colour
  byte-identical, with a settings migration for stored selections. A slug
  rename always ships with a migration.
- The Starter's factory default is `violet-purple` (also the resolver's
  unknown-slug fallback). The *family* fallback for an app with no declared
  default of its own is `hanakage`.
- The theme slug and the appearance mode are persisted separately
  (`dark` / `light` / `system`); `system` follows the desktop preference,
  re-read ≈ every 10 s, and the terminal resolves `system` against the
  **Dark** fallback.
- Dark and Light are two appearances of ONE theme — the resolver hands
  both over fully resolved; contrast is the resolver's job, never the
  screen's.

The TUI keeps the six-surface contract intact in the Core (the GUI consumes
the layered surfaces) but **flattens it in the terminal** — see §2.

---

## 2. The terminal adapter — `TuiTheme` (theme.rs)

One adapter maps `ThemeTokens` onto the terminal. Field names mirror the
original reference's variable names so every ported frame builder keeps its
exact semantic colouring:

| TuiTheme field | Core role | Paints |
|---|---|---|
| `pink` | primary | island borders, titles, chords, brands |
| `rose` | secondary | focused selection, active values, family names |
| `cyan` | label | field labels, RTT, column heads |
| `green` | ok | healthy states, up links, success |
| `yellow` | warn | paused, degraded, attention |
| `red` | error | failures, down links, validation |
| `gray` | muted | separators, hints, unknown |
| `brown` | trunk | decorative tree art only |
| `text` / `text_dim` | resolved | normal / dim body text |

**Colour capability** (`ColorCap`): TrueColor / C256 / C16 / Mono. Detection:
`NO_COLOR` or `TERM=dumb`/empty → Mono; `COLORTERM` containing `truecolor`
or `24bit` → TrueColor; TERM containing `256color` → C256; else conservative
C16. `--no-color` forces Mono. Quantization: TrueColor passes exact RGB;
C256 uses the standard cube conversion (exact cube members round-trip
exactly, e.g. `(95,135,175) → 67`); C16 picks the nearest base colour;
Mono drops every role to `Color::Reset` (never a wrong colour).

**One painted background.** Both appearances paint the theme's own
background: a single colour — the resolver's **canvas** — fills every
surface (island, elevated, input, hover, selected, canvas alike), so no
region reads as a lighter or darker box. Only the **text roles** and the
**island walls** (border glyphs) carry their own colours. The light/dark
toggle (Ctrl+↑/↓) flips the palette, never the painting on and off. A
per-appearance "terminal background" setting (`custom` = paint / `default`
= let the terminal's own configured background show through) still exists
in Settings; both appearances ship `custom`.

**Selection treatment** (`selection_style`), exactly like the reference:
Dark uses reverse video — `REVERSED | BOLD`, foreground `rose` when focused
/ `gray` when not; Light paints the selected surface with a bold accent
foreground — `pink` when focused / `rose` when not — over `selected_bg`.
Helpers: `fg()`, `bold()`, `dim()`.

---

## 3. The rendering model — lines, walls and glyphs

Rendering is **line-based**: every screen builds `Vec<Ln>` (styled span
rows, `line.rs`); `app::paint()` draws them through Ratatui and then runs
post-pass fills (`paint_canvas_background` / `paint_default_foreground`) so
Light mode leaves no unpainted `Color::Reset` cell anywhere.

**Island walls** — the frame builders in `line.rs`:

```
box_top:    ╭─ title ──────╮      title integrated in the edge, clamped to w−5,
box_mid:    ├─ section ── r ┤     title strip painted the SAME surface as the body
box_row:    │ content      │       content fitted to w−4, painted with island bg
box_bottom: ╰──────────────╯
```

**The glyph set** (`glyphs.rs`, `Glyphs::unicode()`): corners `╭ ╮ ╰ ╯`,
edges `─ │`, tees `├ ┤`, `bar_full = ━` (heavy) and `bar_empty = ─`,
status `✓ ✗ ! ?`, dot `·`, scroll arrows `▲ ▼`, mark `▶` (and `▶▶`),
blossom `✿`. ASCII fallback (`--ascii` or the stored `ascii` mode):
`+ - | # . ^ v > * >>` — mono+ASCII builds contain only ASCII symbols with
Reset colours (test-pinned).

**Bars and cells:** `make_bar` renders `[━━──]` — fill in the semantic
state colour, brackets + empty in gray; rounded cell math
`n = (pct×w + 50)/100`; negative pct renders an empty gray bar with `
N/A`. `pct_text` is a fixed 4-cell ` 42%` / ` N/A`. `kv()` rows are
`icon label value`. `make_sep` draws `── SITES · ACTIVE ──`.

**Status colour mapping** (`clr_for`): CONNECTED / UP / EXCELLENT / GOOD /
ok → green; DEGRADED / DECENT / USABLE / LOCAL ONLY / warn → yellow;
DISCONNECTED / DOWN / POOR / AWFUL / bad / FAILING → red; anything else →
gray. DOWN forces the percentage to 0 — an outage never shows a green bar.
Status is never communicated by colour alone — always a word or symbol
beside it.

---

## 4. Hamburger Navigation System

The TUI's navigation is a persistent two-island frame the owner names the
**Hamburger Navigation** system: the always-visible menu of destinations
(the "hamburger") pinned to the TOP of every frame, and the active page's
own shortcut guide pinned to the BOTTOM. It solves the terminal's two
navigation problems at once: with no menus, no mouse and no title bar, the
user must always see WHERE they can go (the destination menu) and WHAT the
current page does (its key list) — on every screen, at every terminal
size.

**The tabs island (the top of every frame).** A 3-row island
(`NAV_ISLAND_ROWS = 3` in `screens/mod.rs`), titled `tabs` (bold pink),
with ONE centered content row:

```
╭─ tabs ───────────────────────────────────────────────────────────╮
│      CTRL + 1 {home} ~ 2 settings ~ 3 about ~ f find             │
╰──────────────────────────────────────────────────────────────────╯
```

- The row is GENERATED from the shared Core page registry
  (`shortcuts::sidebar_pages()` — the exact order and digits the GUI
  sidebar uses): every sidebar destination renders as
  `N name`, and the global find chord (`Ctrl+F`) closes the row as
  `f find`.
- One leading `CTRL +` announces the chord family ONCE — every key after
  it (the digits, the trailing `f`) is a Ctrl combo. The separator is
  `~`, so the row reads as one family.
- **The ACTIVE page wears braces** — `{home}` — in the bold accent; the
  other names carry the theme's label colour; the chords (the `CTRL +`
  family, the digits, the `f`) keep the bold accent.
- **The abbreviation ladder:** at small widths every page name ABBREVIATES
  first (`settings` → `set`, `about` → `abt`), so destinations stay
  readable; only then do trailing entries drop whole behind an
  ASCII-safe ellipsis (`...`). BOTH width levels are measured and the one
  that keeps MORE destinations wins (full words win the tie) — the row
  never half-cuts an entry.
- **Selection and movement:** the destinations are not focus-walked — they
  are CHORDS. `Ctrl+1…Ctrl+N` (the shared registry's physical digit
  bindings) navigate in both frontends; the braces move with the active
  page. The row budget is FIXED at 3 rows at every width and glyph mode —
  the ladder swaps words inside the same row, so the frame geometry never
  moves.

**The foot island (the bottom of every frame).** The active page's own
contextual shortcuts as their own 3-row island (`FOOT_ISLAND_ROWS = 3`),
titled `tab shortcuts`, the pairs CENTERED inside:

```
╭─ tab shortcuts ──────────────────────────────────────────────────╮
│     Tab section ~ ↑/↓ select ~ ←/→ change ~ Enter edit ~ Esc back │
╰──────────────────────────────────────────────────────────────────╯
```

- Each page supplies its own foot string (a localized `tui_foot_*`
  catalogue field); `foot_island()` parses it into `chord action` pairs —
  the chords bold pink, the action words cyan, the `~` separators gray.
- ONE content row at every width: pairs that cannot fit give way behind
  the ellipsis exactly like the tabs map's ladder, never a second line —
  the island's size never moves, only its contents adapt.
- The foot island is the FULL-WIDTH twin of the tabs island — the two
  bookends of every frame.

**The relationship between the two.** The tabs island answers "where can
I go" (global, identical on every screen); the foot island answers "what
does THIS page do" (per-screen, changes with the destination). Together
they are the sandwich: every frame opens with the tabs island and closes
with the page's own foot island, and nothing ever renders under the foot
(the SANDWICH budget). The transient error toast replaces the frame's last
line for three seconds — the tabs map above stays visible under every
error.

**Resize behaviour.** Terminal size is re-read every tick; a resize marks
the frame dirty and the whole sandwich re-lays out: the tabs row re-runs
its abbreviation ladder, the foot island re-runs its pair ladder, the
screen content re-fits between the two fixed 3-row budgets, and the
layout math (`screen_geometry`, `draw_screen`) reserves the exact
`NAV_ISLAND_ROWS + FOOT_ISLAND_ROWS` budget at every size. Minimum
terminal 40×10 (below it: a single red `Terminal too small` line); compact
mode below 14 rows; islands touch edge-to-edge.

**Where it lives in the source.** The whole system is
`crates/starter-tui/src/screens/mod.rs`:
`nav_shortcut_rows()` (the styled tabs island), `nav_map_line()` (the
plain-text twin the tests share), `nav_candidate()` / `nav_best_candidate()`
(the width ladder), `foot_island()` / `foot_items()` (the per-screen
island), `NAV_ISLAND_ROWS` / `FOOT_ISLAND_ROWS`, and
`draw_screen()` / `draw_screen_with_islands()` (the sandwich painter). The
destination list comes from `crates/starter-core/src/shortcuts.rs`
(`sidebar_pages()`); the words from the shared catalogue's `tui_nav_*`
fields. A product adds pages by extending the Core registry — the map,
the digits and both GUI/TUI navigations regenerate from that one list.

**Rules for reuse (a product built on the Starter):**

1. Never hand-write the tabs row or the digits — they are generated from
   the Core registry; add your pages there.
2. Every new screen supplies its own foot string through the shared
   catalogue (`tui_foot_*`), and its pairs ride the same ladder.
3. Keep the sandwich: content never renders under the foot island; the
   row budgets stay fixed at 3 + 3.
4. The tests pin it: `tests/tui_render.rs` asserts the sandwich at five
   sizes, the exact map row, the abbreviation ladder and the brace
   movement — extend those tests with your pages, never delete them.

---

## 5. Screen-by-screen appearance

Eight screens (`Screen` enum) plus the update center's own page:
Showcase, Settings, Shortcuts (the About page's sub-tab), About, Find,
Setup, Install, Uninstall, Update. Shared chrome: the tabs island opens,
the foot island closes; small content is centered in a `draw_screen` frame
(width `(maxline+4).clamp(40,110)`), long content goes full-width with
body clipping.

- **Showcase** (Starter 0.2.0, the first tab — Blueprint §23.9) — the
  live element reference (the slot a product's own home page replaces):
  a NESTED island sample (`box_top`/`box_row`/`box_bottom` at the
  frame's inner width, titled "Island & title bar", carrying the intro
  line as its body) followed by six interactive sample rows — Button
  (Enter → the pressed note), Toggle (on/off), Slider (a `make_bar`
  bar + percent, ←/→ steps 10), Input box (the bottom-line editor
  pattern), Dropdown (the `< option >` ring), Progress (the read-only
  `make_bar` bar) — with selected labels bold pink and values coloured
  by kind, exactly like the Settings rows. A product READS this screen
  and DELETES it (§23.9).
- **Settings** — ONE category tab, PERSONALIZATION (the tab machinery
  stays: Tab/Shift+Tab walk `CATEGORY_ORDER`, a product adds its own
  categories); active tab `▶ [ Personalization ]` (mark rose, label bold
  pink), inactive cyan. One value per line: `▶ label(26) < value >` with
  selected labels bold pink and values coloured by kind; a bottom-line
  editor (`prompt value_`) with red validation notes; the full-height
  `pin_bottom` frame. Rows: theme, appearance, material, control style,
  terminal background, ASCII mode, animation ladder, waterfall family,
  reduce motion, the two waterfall toggles, language, density, font size,
  line height, UI scale — and, from Starter 0.2.0, the Sound family:
  the master volume dial (`< 60% >`, Enter types an exact value), the
  three switches (click sounds, completion sounds, notifications) and
  one row per sound event (`< 60% · bell >`; ←/→ steps the event's own
  volume, Enter opens the custom-file path editor).
- **Find (Ctrl+F)** — query island with a **rose border** (the one
  deliberately non-pink frame): field `✿ query▏` (cursor `▏`, `_` in
  ASCII), gray placeholder; the kind toggles (the machinery renders every
  `SearchKind::ALL` chip — the Starter ships `[PAGE]`, a product adds
  kinds) — ON brackets in the kind's colour, OFF in gray parentheses;
  results island `Results ~ N`: `▶ label(24) detail kind ~ context` rows,
  selection in `selection_style(true)`, gray `? no results`.
- **About** — brand line `✿ Sakura Starter` bold pink; cyan fact labels
  (Version, Platform, Frontends, Toolkit, Language, Distribution); the
  action row — the Install button's three faces (Install / Installed /
  Update), Uninstall, Switch to GUI (full build only) — with focus walking
  and Enter activation; `u` runs the release check. The **Shortcuts
  sub-tab** renders the shared registry's bindings (generated, both
  labels and descriptions localized) — Esc returns to the main tab.
- **Setup** (the not-installed boot gate) — requirement columns MUST /
  BETTER / OPTIONAL (heads bold cyan; green Installed / red Missing /
  gray NotApplicable); a choices row `▶ Theme < Sakura >  ▶ Default
  interface < TUI >`; centered `▶ [ Install ]  [ Live ]` (Live armed on
  entry; the gate is unskippable until answered).
- **Install** — checkbox family: section heads bold cyan (WHERE THE APP
  LANDS / DESKTOP INTEGRATION / KEEP UPDATED), `▶ [x]` rows with pink
  boxes (gray when off), folder `< ~/Applications >` and interval
  `< every 3 days >` rings, the folder prompt (a paste target), centered
  `[ Cancel ] [ Confirm ]` — Cancel armed by default (destructive
  primaries are never auto-armed).
- **Uninstall** — REMOVABLE ITEMS `▶ [x] label  size  path` rows (size
  cyan, path gray), a `[ ] Backup` switch, Cancel/Confirm, gray farewell
  line.
- **Update center** (its own page, modal while a phase is open) —
  centered card ≤92 columns: Checking `✿ Looking for updates` bold cyan;
  Available `[ headline ]` bold pink + green version; Offer with a
  bold-pink notes heading and wrapped gray `· note` lines (window of 8);
  Downloading a green `make_bar` + percent; Installing `✿ …` bold cyan;
  Done/Failed green/red. A pinned gray destination row and phase actions
  `[ Enter ✓ Confirm ]  [ Esc ✗ Decline ]`. An unconfigured release
  source answers with the honest "not configured" note.

---

## 6. Sakura art (`art.rs`)

- **`TREE_BIG`** — 10 rows × 26 columns, with `S A K U R A` / `Starter`
  brand rows; the decorative blossom a product keeps beside its own home
  content.
- **`TREE_SMALL`** — 6 rows × 11 columns (`Sakura`).
- **`colorize_art`** maps characters to trunk/roles: `@ . ,` → pink,
  `o ~` → rose, `| / \ _` → brown (the trunk role — decorative only),
  brand rows pink/rose.

---

## 7. The Persian/RTL heritage (designed v0.9.16–21, RETIRED v0.9.83)

Recorded because it is the family's only terminal-RTL attempt and the
reference for any future product that needs it. **The shipped TUI is
English-only since v0.9.83**; `persian_shaper.rs`, `rtl.rs` and
`persian_font.rs` remain in-tree as historical source (not compiled).

- **Two terminal families.** Run-shaping terminals (kitty — the blessed
  terminal — foot, ghostty) shape Arabic runs with HarfBuzz and reverse
  them themselves, so text must arrive in **logical order**. Every other
  terminal (xterm, alacritty, VTE) draws one codepoint per cell and needs
  fully **pre-shaped, pre-reversed** text. `RtlEmission::TerminalShaped`
  vs `AppShaped` was auto-detected (`KITTY_WINDOW_ID`, TERM matching)
  with a `SAKURA_TUI_RTL` override.
- **The shaper** emitted Unicode Arabic **presentation forms**
  (U+FB50–U+FDFF, U+FE70–U+FEFF): joining classes and form tables
  generated from HarfBuzz 11.3.0's tables, filtered to forms present in
  both bundled Vazirmatn weights; lam-alef ligatures to U+FEF5..U+FEFC;
  **ZWNJ consumed** (closing form before, opening form after — no space,
  no mark); harakat passed through; width-neutral output.
- **Bidi placement** happened at the last moment inside rendering:
  per-span servo `unicode-bidi` with a forced RTL paragraph, visual-order
  emission, BiDi rule-L4 mirroring of `( ) [ ] { } < > « » ‹ › ← →`, then
  whole-line mirroring (`mirror_line`/`mirror_frame`) with corner-glyph
  flips (`╭↔╮ ╰↔╯ ├↔┤`) when the terminal direction was RTL; progress
  bars were LTR-locked. English output never entered the module.
- **The bundled font pack**: embedded Vazirmatn Regular + Bold, installed
  to `~/.local/share/fonts` (byte-diff only), `fc-cache -f`, a kitty
  `symbol_map` conf that routes Arabic ranges away from Arabic-Naskh
  fallbacks, appended to `kitty.conf` via a single idempotent include.
  `assets/terminal/kitty-persian.conf` and `fontconfig-persian.conf`
  still ship for manual use.

**Policy note (Blueprint §22.12, introduced in 4.4.0).** This history is why the family
rule reads as it does: a Sakura TUI ships **English by default**, and an
additional terminal language is an explicit owner-approved project with
real terminal testing. The Sakura Starter — the owner-approved exception —
keeps exactly the arrangement this record describes: the bilingual
(English + Persian) catalogue, the bilingual GUI with live switching, the
English-rendering TUI, and the retired pipeline retained in-tree as
historical source. None of it may be removed, simplified or re-enabled
without the owner.

---

## 8. Terminal handling & lifecycle

`TerminalGuard` (RAII, `term.rs`): `enable_raw_mode`, alternate screen,
`PushKeyboardEnhancementFlags(DISAMBIGUATE_ESCAPE_CODES | REPORT_EVENT_TYPES
| REPORT_ALTERNATE_KEYS | REPORT_ALL_KEYS_AS_ESCAPE_CODES)`, bracketed
paste, cursor hide — and restores every one of them on Drop, including the
panic path. Terminal size is re-read every tick; resizes mark the frame
dirty. `RepeatGate` caps held-key repeats (85 ms navigation, 140 ms
Ctrl+arrows, 350 ms reset window) so scrolling looks deliberate, not
stuttered; its editing twin keeps double letters typing while a text
surface owns focus. A transient error toast replaces the frame's **last
line** for 3 s in red — the tabs map above it stays visible. There is no
splash art; the first-run Setup screen speaks the same island language
(`▶ name scope status purpose` requirement rows, a yellow copyable install
command for missing MUST items, the Install/Live pair).

---

## 9. What the tests pin (appearance contracts)

`tests/tui_render.rs` (Ratatui `TestBackend`, deterministic) is the
enforcement arm of this whole file — the behaviours a port must reproduce:

- Every screen (and every update phase) renders at 80×24 without panic,
  and at five sizes stays **sandwiched** between the tabs and foot
  islands, with nothing under the foot and no row wider than the
  terminal; a resize never corrupts the frame.
- The tabs island's rendered row equals `nav_map_line()` at every width;
  the row names the registry destinations with the active page braced;
  the abbreviation ladder fires before entries drop; the braces follow
  the Ctrl+digit chords.
- Light mode paints the island surface on real text spans and the canvas
  on the corner cells; **no `Color::Reset` foreground cell survives**;
  both appearances paint one background; the `default` toggle turns
  painting off everywhere; mono + ASCII builds contain only ASCII symbols
  with Reset colours.
- Per-screen pins: Home's brand row and destination list, Settings' tab +
  rows + editor, the Shortcuts reference, About's action row and faces,
  Find's query island and kind chips, Setup's gate pair, Install's
  checkbox family, Uninstall's items + backup switch, the update page's
  every phase and its accept/decline keys.

`examples/render_snapshot.rs` renders 17 views (every screen, sub-page and
update phase) as plain-text snapshots at a given size for visual review
(`cargo run -p sakura-starter-tui --example render_snapshot -- 118 40`).
`tests/interaction_flow.rs` pins the keyboard flows (install/uninstall
confirms, home walk, the shared chords, theme stepping, paste, the setup
gate).

---

## 10. Reusing this system in a new product

1. The catalogue and the resolver live in the **Core** (specified
   centrally in `theming_system.md`); the terminal crate only quantizes.
   Never fork the palette math into the frontend.
2. Keep the eight roles and their meaning; derive everything else. No
   per-theme branches, no hard-coded palette values in screens, no
   theme-count constants.
3. One painted background per frame; colour lives in text roles and walls.
4. Contrast is the resolver's job (4.5:1 against every surface), never the
   screen's.
5. The sandwich frame (tabs island → content → foot island) is the layout
   contract; content never renders under the foot.
6. The tabs row, the digits and both frontends' navigation are GENERATED
   from the one Core page registry — add pages there, never beside it.
7. Unicode glyph set with an ASCII fallback that must stay pure in mono.
8. Status colour always rides a word or symbol (`clr_for` + icons).
9. Deterministic decorative art only, bounded in size.
10. An RTL terminal pipeline is a large, terminal-specific investment —
    read §7 before promising one; the shipped answer here was English-only.
11. Pin every one of these rules in render tests like `tui_render.rs`; a
    screenshot with one theme is not a contract.

---

## 11. Appearance milestones (curated)

| Version | Change |
|---|---|
| v0.9.6–v0.9.8 | title clamping; Hints island retired → persistent CTRL footer; Light repaints default-fg cells; title strip joins the island surface |
| v0.9.13 | ONE painted background for both appearances; "auto" glyph mode retired (Unicode default); localized frame words |
| v0.9.16–v0.9.21 | the Persian shaping/RTL/kitty-font era (later retired) |
| v0.9.83 | Persian intake retired (English-only); panels STRETCH; Settings tabs mirror the GUI |
| v0.9.87–92 | nav map moves to the TOP of every frame; update center becomes its own page; per-screen foot becomes its own island; the SANDWICH budget; islands touch edge-to-edge |
| v0.9.93–95 | Setup/Install/Uninstall become full pages; Settings' tabs; Setup becomes the not-installed boot gate |
| v1.0.0 | stable template milestone of the reference product |
| Sakura Starter 0.1.0 | the shared subset extracted as the family's official base project — the record this file now describes |
| Sakura Starter 0.2.0 | the Home landing slot becomes the element SHOWCASE (§23.9); the Settings page gains the Sound rows (master volume dial, the three switches, one row per event with the custom-path editor); Enter plays the click event and boolean flips play the toggle family |
