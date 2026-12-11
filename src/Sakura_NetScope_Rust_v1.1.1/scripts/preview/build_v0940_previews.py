#!/usr/bin/env python3
"""Build the v0.9.40 GUI shell previews: the three-layer Sidebar with the
falling-blossom midground (RTL + LTR + RTL light + Reduced + Off + a
frozen clip-probe scene).

Reproduces the REAL current DOM of the Dioxus GUI shell (shell.rs +
app/mod.rs) against the real assets/main.css, so a browser screenshot
verifies the v0.9.40 composition exactly as the app renders it:

  - the sidebar island is THREE layers — .sidebar-background-layer (z 0,
    the island surface), .sidebar-midground-layer (z 1, the ONLY clipping
    surface, inset to the rim's inner face) and .sidebar-foreground-layer
    (z 2, the dock/search/chrome/nav/footer) — with NO visible divider;
  - the blossoms animate INSIDE the midground behind every control, and
    every animated number comes from the REAL Rust model: the frames are
    the exact output of ui/petals.rs (dumped by
    `dump_petal_frames_for_preview_tooling`, PetalRng::with_seed(7/11)),
    so the browser is never the source of truth — the keyframes carry
    Rust-computed positions, rotations, scales and opacities and the CSS
    only interpolates between consecutive Rust samples;
  - v0940_reduced.html rides the calmer Reduced profile's own dump
    (fewer, slower blossoms) and v0940_off.html carries an EMPTY
    midground (the emitter parked);
  - v0940_clip.html freezes three blossoms mid-entry (including one
    ABOVE the island's top edge at visible opacity — the midground's
    overflow:hidden + rounded clip must keep it completely invisible)
    plus a mid-flight and a near-destination one, for deterministic
    pixel-level clipping checks.

Run:
  python3 scripts/preview/build_v0940_previews.py
  python3 scripts/preview/v0940_screenshot.py

The dump (v0940_petals.json) ships with the tree; regenerate it with the
REAL model anytime (deterministic — seeded):
  NETSCOPE_PETAL_DUMP=scripts/preview/v0940_petals.json \
    cargo test -p sakura-netscope-gui dump_petal_frames --release
"""

import json
from pathlib import Path

BASE = Path(__file__).resolve().parent
DUMP = BASE / "v0940_petals.json"

GLYPH = "✿"  # U+273F, PETAL_GLYPH in petals.rs
WIDE_W, WIDE_H = 1280, 800

THEME_VARS = (
    "--canvas:#1B1926;--island:#242131;--elevated:#2D2A3A;--input:#171520;"
    "--hover:#332E42;--selected:#3D3350;--text:#EBE6F1;--text-dim:#B7B3C2;"
    "--primary:#B48CE8;--secondary:#D5ADE0;--label:#9D97C5;--ok:#7EE2A8;"
    "--warn:#F2C94C;--error:#EB7A8F;--muted:#8D87A5;--trunk:#8A7DBB;"
    "--border:#B48CE8;--border-dim:#9B8FBE;--window-chrome-bg:#25242B;"
    "--window-chrome-text:#E8E5EE;--window-chrome-border:#87858F;--ui-scale:1;"
    "--font-scale:1;--line-height-scale:1;--color-scheme:dark;"
    "--button-text:#141218;--overlay-scrim:rgba(10,9,14,.76);"
    "--card-shadow:rgba(5,4,9,.55);"
)

THEME_VARS_LIGHT = (
    "--canvas:#F3F3F3;--island:#F3F3F3;--elevated:#F9F8FA;--input:#EBEBEB;"
    "--hover:#E0E0E0;--selected:#D2D2D2;--text:#252932;--text-dim:#445256;"
    "--primary:#6D4BA3;--secondary:#8B6BBF;--label:#938FC0;--ok:#2E7D4F;"
    "--warn:#9A6F0A;--error:#A93A4E;--muted:#6A6E7A;--trunk:#5D5490;"
    "--border:#6D4BA3;--border-dim:#8B8399;--window-chrome-bg:#EDECEF;"
    "--window-chrome-text:#34323A;--window-chrome-border:#6E6D73;"
    "--ui-scale:1;--font-scale:1;--line-height-scale:1;"
    "--color-scheme:light;--button-text:#FFFFFF;"
    "--overlay-scrim:rgba(244,243,248,.76);"
    "--card-shadow:rgba(56,52,68,.38);"
)


def glyph_span() -> str:
    return f'<span class="window-control-glyph">{GLYPH}</span>'


def search_launcher(tooltip: str) -> str:
    return f'''        <button class="window-dock-search" type="button" data-tip="{tooltip}" aria-label="{tooltip}">
          <svg class="search-lens" viewBox="0 0 24 24" width="16" height="16" aria-hidden="true">
            <circle class="lens-ring" cx="10.5" cy="10.5" r="6"/>
            <line class="lens-handle" x1="15.3" y1="15.3" x2="20.6" y2="20.6"/>
          </svg>
        </button>'''


def foreground_controls(tooltips: dict[str, str]) -> str:
    """The window controls dock + the search launcher — v0.9.40: both are
    children of the FOREGROUND layer (the v0.9.39 order close → MAXIMISE →
    MINIMISE is untouched)."""
    return f'''        <div class="window-controls-island" role="group" aria-label="Window controls">
          <div class="window-controls-row">
            <button class="window-control close" type="button" data-tip="{tooltips['close']}" aria-label="Close window">
              {glyph_span()}
            </button>
            <button class="window-control maximise" type="button" data-tip="{tooltips['maximise']}" aria-label="Maximize window">
              {glyph_span()}
            </button>
            <button class="window-control minimise" type="button" data-tip="{tooltips['minimise']}" aria-label="Minimise window">
              {glyph_span()}
            </button>
          </div>
        </div>
{search_launcher(tooltips['search'])}'''


def petal_animation_css(blossoms: list, palette_name: str) -> str:
    """Per-blossom @keyframes + animation rules — every keyframe step is
    one REAL sampled frame from the Rust model (ui/petals.rs); the CSS
    only interpolates presentationally between consecutive Rust samples,
    exactly the split the app rides (Rust owns the motion)."""
    fills = DUMP_DATA["palettes"][palette_name]["fill"]
    glows = DUMP_DATA["palettes"][palette_name]["glow"]
    rules = []
    for order, blossom in enumerate(blossoms):
        fill = fills[blossom["colour"] % 5]
        glow = glows[blossom["colour"] % 5]
        keyframes = "\n".join(
            f"  {sample['t'] * 100:.4f}% {{ left:{sample['x']:.1f}px; top:{sample['y']:.1f}px; "
            f"transform:translate(-50%,-50%) rotate({sample['r']:.1f}deg) scale({sample['s']:.3f}); "
            f"opacity:{sample['o']:.2f}; }}"
            for sample in blossom["samples"]
        )
        # The staggered negative delays put every blossom mid-flight the
        # moment the scene paints (a live stream, never a synchronized
        # group restarting together).
        delay = -(order * 2.6 + 0.4)
        rules.append(
            f'@keyframes petal-{blossom["id"]} {{\n{keyframes}\n}}\n'
            f'.sidebar-petal[data-petal="{blossom["id"]}"] {{\n'
            f"  animation: petal-{blossom['id']} {blossom['duration']:.2f}s linear {delay:.2f}s infinite;\n"
            f"  font-size: {blossom['size']:.1f}px; color: {fill}; text-shadow: {glow};\n"
            f"}}"
        )
    return "\n".join(rules)


def petal_spans(blossoms: list, palette_name: str) -> str:
    fills = DUMP_DATA["palettes"][palette_name]["fill"]
    return "\n".join(
        f'      <span class="sidebar-petal" data-petal="{blossom["id"]}" '
        f'data-easing="{blossom["easing"]}">{GLYPH}</span>'
        for blossom in blossoms
    )


def frozen_petal_span(blossom: dict, sample: dict, palette_name: str) -> str:
    """One FROZEN blossom at an exact Rust frame — the same inline
    presentation string petal_style builds, for deterministic checks."""
    fills = DUMP_DATA["palettes"][palette_name]["fill"]
    glows = DUMP_DATA["palettes"][palette_name]["glow"]
    fill = fills[blossom["colour"] % 5]
    glow = glows[blossom["colour"] % 5]
    style = (
        f"left:{sample['x']:.1f}px;top:{sample['y']:.1f}px;"
        f"transform:translate(-50%,-50%) rotate({sample['r']:.1f}deg) scale({sample['s']:.3f});"
        f"opacity:{sample['o']:.2f};font-size:{blossom['size']:.1f}px;"
        f"color:{fill};text-shadow:{glow};"
    )
    return (
        f'      <span class="sidebar-petal" data-petal="{blossom["id"]}" '
        f'data-frozen="t={sample["t"]:.3f}" style="{style}">{GLYPH}</span>'
    )


def frozen_midground(palette_name: str) -> str:
    """The clip-probe scene: blossoms 9 (t≈6%: ABOVE the island's top edge
    at visible opacity — must stay invisible), 4 (t≈17%: high above), 2
    (t=50%: mid-flight, plainly visible), 7 (t≈94%: fading near its own
    destination)."""
    by_id = {b["id"]: b for b in DUMP_DATA["normal"]}
    picks = [(9, 4), (4, 11), (2, 32), (7, 60)]
    spans = [
        frozen_petal_span(by_id[blossom_id], by_id[blossom_id]["samples"][index], palette_name)
        for blossom_id, index in picks
    ]
    return "\n".join(spans)


def build(
    lang: str,
    theme_vars: str,
    *,
    mode: str = "normal",
    palette_name: str = "dark",
    width: int = WIDE_W,
    height: int = WIDE_H,
    body_class: str = "app-body",
    collapse_glyph: str = "«",
    collapse_pressed: bool = False,
) -> str:
    if lang == "fa":
        tooltips = {
            "close": "بستن",
            "minimise": "کمینه‌کردن",
            "maximise": "بیشینه‌کردن",
            "search": "باز کردن جستجو",
        }
        nav_monitor = [
            ("◫", "داشبورد", True),
            ("↗", "پیکربندی‌ها", False),
            ("⌁", "میرورهای لینوکس", False),
            ("↯", "تست سرعت", False),
            ("⇄", "ترافیک", False),
            ("⌘", "کنترل SSH", False),
        ]
        nav_info = [("⚙", "تنظیمات", False), ("ⓘ", "درباره", False)]
        brand = "رصدگر شبکهٔ ساکورا"
        drag_tip = "برای جابه‌جایی پنجره بکشید"
        collapse_tip = "جمع کردن نوار کناری"
        island_title = "داشبورد · وضعیت شبکه"
        island_count = "۳ آیتم"
        rows = [
            ("وضعیت اتصال", "فعال"),
            ("رابط پیش‌فرض", "wlp3s0"),
            ("تأخیر به میرور", "۴۲ ms"),
        ]
    else:
        tooltips = {
            "close": "Close",
            "minimise": "Minimise",
            "maximise": "Maximise",
            "search": "Open search",
        }
        nav_monitor = [
            ("◫", "Dashboard", True),
            ("↗", "Configs", False),
            ("⌁", "Linux mirrors", False),
            ("↯", "Speed test", False),
            ("⇄", "Traffic watch", False),
            ("⌘", "SSH control", False),
        ]
        nav_info = [("⚙", "Settings", False), ("ⓘ", "About", False)]
        brand = "Sakura NetScope"
        drag_tip = "Drag to move the window"
        collapse_tip = "Show the sidebar" if collapse_pressed else "Hide the sidebar"
        island_title = "Dashboard · Network status"
        island_count = "3 items"
        rows = [
            ("Connection", "Active"),
            ("Default interface", "wlp3s0"),
            ("Mirror latency", "42 ms"),
        ]
    direction = "rtl" if lang == "fa" else "ltr"

    # The midground's blossom population rides the mode: Normal carries
    # the 16-blossom flight, Reduced the calmer 4, Off none, the clip
    # probe a frozen set.
    if mode == "normal":
        blossoms = DUMP_DATA["normal"]
    elif mode == "reduced":
        blossoms = DUMP_DATA["reduced"]
    elif mode == "clip":
        blossoms = []
    else:  # off
        blossoms = []
    animation_css = petal_animation_css(blossoms, palette_name) if blossoms else ""
    if mode == "clip":
        midground_inner = frozen_midground(palette_name)
    else:
        midground_inner = petal_spans(blossoms, palette_name) if blossoms else ""

    def nav_group(items, label):
        buttons = "\n".join(
            f'''        <button class="{'nav-item active' if active else 'nav-item'}"{' aria-current="page"' if active else ''}>
          <span class="nav-glyph">{glyph}</span>
          <span class="nav-label">{text}</span>
        </button>'''
            for glyph, text, active in items
        )
        return f'''      <nav class="sidebar-nav" aria-label="{label}">
{buttons}
      </nav>'''

    rows_html = "\n".join(
        f'''          <div style="display:flex;justify-content:space-between;padding:7px 0;border-bottom:1px solid color-mix(in srgb, var(--border) 12%, transparent);">
            <span style="color:var(--text-dim);">{k}</span>
            <span style="color:var(--text);font-weight:600;">{v}</span>
          </div>'''
        for k, v in rows
    )

    return f'''<!DOCTYPE html>
<html lang="{lang}">
<head><meta charset="utf-8">
<style>
@font-face {{ font-family: 'Vazirmatn Test'; src: url('../../assets/custom_fonts/Vazirmatn-Regular.ttf'); font-weight: 400; }}
@font-face {{ font-family: 'Vazirmatn Test'; src: url('../../assets/custom_fonts/Vazirmatn-Bold.ttf'); font-weight: 700; }}
html, body {{ margin: 0; padding: 0; width: {width}px; height: {height}px; overflow: hidden; }}
{animation_css}
</style>
<link rel="stylesheet" href="../../assets/main.css">
</head>
<body>
<div class="app-shell motion-normal density-normal custom-window-controls-enabled" dir="{direction}" style="{theme_vars}--font-family:'Vazirmatn Test','Noto Naskh Arabic',sans-serif;line-height:calc(1.55 * 1);">
  <div class="{body_class}">
    <aside class="sidebar">
      <!-- v0.9.40 Layer 1 — the island's background surface (decorative). -->
      <div class="sidebar-background-layer" aria-hidden="true"></div>
      <!-- v0.9.40 Layer 2 — the falling blossoms, clipped to the island's
           rounded inner boundary; every animated value comes from the
           Rust model's own sampled frames. -->
      <div class="sidebar-midground-layer" aria-hidden="true">
{midground_inner}
      </div>
      <!-- v0.9.40 Layer 3 — the actual interface, always above the
           blossoms (the v0.9.39 dock/search/chrome/nav/footer, with their
           exact coordinates). -->
      <div class="sidebar-foreground-layer">
{foreground_controls(tooltips)}
        <div class="sidebar-chrome-row"></div>
{nav_group(nav_monitor, "Application pages")}
{nav_group(nav_info, "Settings and information")}
        <div class="sidebar-footer-brand">
          <div class="brand-identity"><strong>{brand}</strong></div>
        </div>
      </div>
    </aside>
    <main class="main-area">
      <div class="content-drag-strip" data-tip="{drag_tip}" aria-label="{drag_tip}">
        <div class="drag-grip"></div>
      </div>
      <div class="page-viewport">
        <section class="island" style="max-width:560px;">
          <div class="island-heading">
            <span class="region-symbol">◫</span>
            <span class="island-title">{island_title}</span>
            <span class="region-count">{island_count}</span>
          </div>
          <div class="island-content">
{rows_html}
          </div>
        </section>
      </div>
    </main>
    <div class="sidebar-hover-zone">
      <button class="sidebar-collapse-toggle" type="button" data-tip="{collapse_tip}" aria-label="{collapse_tip}" aria-pressed="{'true' if collapse_pressed else 'false'}">{collapse_glyph}</button>
    </div>
  </div>
</div>
</body>
</html>
'''


def main() -> None:
    global DUMP_DATA
    DUMP_DATA = json.loads(DUMP.read_text(encoding="utf-8"))
    scenes = (
        # The three-layer island with the falling blossoms, in both
        # directions and both appearances.
        ("fa", "v0940_rtl.html", THEME_VARS, "normal", "dark"),
        ("en", "v0940_ltr.html", THEME_VARS, "normal", "dark"),
        ("fa", "v0940_rtl_light.html", THEME_VARS_LIGHT, "normal", "light"),
        # The calmer Reduced profile (its own dump: 4 slower blossoms).
        ("fa", "v0940_reduced.html", THEME_VARS, "reduced", "dark"),
        # The Off mode: the emitter is parked — an EMPTY midground over the
        # same three-layer island.
        ("fa", "v0940_off.html", THEME_VARS, "off", "dark"),
        # The frozen clip-probe scene (deterministic pixel checks).
        ("en", "v0940_clip.html", THEME_VARS, "clip", "dark"),
    )
    for lang, name, vars_, mode, palette in scenes:
        html = build(lang, vars_, mode=mode, palette_name=palette)
        path = BASE / name
        path.write_text(html, encoding="utf-8")
        print("wrote", path)


if __name__ == "__main__":
    main()
