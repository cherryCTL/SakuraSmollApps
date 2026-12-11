#!/usr/bin/env python3
"""Build the v0.9.39 GUI shell previews (RTL + LTR + RTL light + two
narrow-window scenes).

Reproduces the REAL current DOM of the Dioxus GUI shell (shell.rs +
app/mod.rs) against the real assets/main.css, so a browser screenshot
verifies the v0.9.39 refinements exactly as the app renders them:

  - the titlebar buttons came DOWN 25%: 21px hit targets with an 18px
    ✿ glyph and an 8px gap (the dock's box follows at ~104 × 38);
  - the minimise and maximise glyphs TRADED PLACES: the fixed DOM
    order close → maximise → minimise reads red, green, yellow
    left-to-right in English and the mirrored yellow, green, red in
    Persian (red at the window-side end in both);
  - a NARROW window (≤880px — where the retired icon-only rail used
    to engage) now AUTO-HIDES the sidebar instead of shrinking it:
    `v0939_narrow_hidden.html` shows the hidden state (the content
    takes the whole window, the seam toggle rides the window edge) and
    `v0939_narrow_peek.html` shows the hover cloud — the panel returned
    as an OVERLAY above the running content, the same .34s slide, with
    the content's size unchanged. No icon-only rail exists anymore: the
    panel keeps the ≤1080px width (190px, labels and all).

Run:  python3 scripts/preview/build_v0939_previews.py
"""

from pathlib import Path

BASE = Path(__file__).resolve().parent

GLYPH = "✿"  # U+273F, WINDOW_CONTROL_GLYPH in shell.rs

# v0.9.39: the buttons ride 21px hit targets with an 18px glyph.
WIDE_W, WIDE_H = 1280, 800
NARROW_W, NARROW_H = 860, 800


def glyph_span() -> str:
    return f'<span class="window-control-glyph">{GLYPH}</span>'


def search_launcher(tooltip: str) -> str:
    return f'''      <button class="window-dock-search" type="button" data-tip="{tooltip}" aria-label="{tooltip}">
        <svg class="search-lens" viewBox="0 0 24 24" width="16" height="16" aria-hidden="true">
          <circle class="lens-ring" cx="10.5" cy="10.5" r="6"/>
          <line class="lens-handle" x1="15.3" y1="15.3" x2="20.6" y2="20.6"/>
        </svg>
      </button>'''


def controls(tooltips: dict[str, str]) -> str:
    """The window controls dock + the search launcher beside it — both the
    Sidebar's borderless children. v0.9.39: the DOM order below is
    close → MAXIMISE → MINIMISE (the minimise and maximise glyphs traded
    places); the row carries NO direction:ltr pin, so the physical order
    mirrors with the html dir."""
    return f'''      <div class="window-controls-island" role="group" aria-label="Window controls">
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


def build(
    lang: str,
    theme_vars: str = THEME_VARS,
    *,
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
        # The toggle's tooltip follows the CURRENT shown state: hiding the
        # shown panel at wide, showing the hidden one at narrow.
        collapse_tip = "Show the sidebar" if collapse_pressed else "Hide the sidebar"
        island_title = "Dashboard · Network status"
        island_count = "3 items"
        rows = [
            ("Connection", "Active"),
            ("Default interface", "wlp3s0"),
            ("Mirror latency", "42 ms"),
        ]
    direction = "rtl" if lang == "fa" else "ltr"

    def nav_group(items, label):
        buttons = "\n".join(
            f'''          <button class="{'nav-item active' if active else 'nav-item'}"{' aria-current="page"' if active else ''}>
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
</style>
<link rel="stylesheet" href="../../assets/main.css">
</head>
<body>
<div class="app-shell motion-normal density-normal custom-window-controls-enabled" dir="{direction}" style="{theme_vars}--font-family:'Vazirmatn Test','Noto Naskh Arabic',sans-serif;line-height:calc(1.55 * 1);">
  <div class="{body_class}">
    <aside class="sidebar">
{controls(tooltips)}
      <div class="sidebar-chrome-row"></div>
{nav_group(nav_monitor, "Application pages")}
{nav_group(nav_info, "Settings and information")}
      <div class="sidebar-footer-brand">
        <div class="brand-identity"><strong>{brand}</strong></div>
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
    scenes = (
        # The wide window: the v0.9.39 titlebar (21px ✿ buttons, the
        # swapped red/green/yellow order) in both directions + the light
        # appearance.
        ("fa", "v0939_rtl.html", THEME_VARS, WIDE_W, WIDE_H, "app-body", "«", False),
        ("en", "v0939_ltr.html", THEME_VARS, WIDE_W, WIDE_H, "app-body", "«", False),
        ("fa", "v0939_rtl_light.html", THEME_VARS_LIGHT, WIDE_W, WIDE_H, "app-body", "«", False),
        # The narrow window (860px ≤ 880px): the sidebar is AUTO-HIDDEN —
        # out of the flow, off the window's inline-start edge, the content
        # taking the whole window, the seam toggle riding the window edge.
        ("en", "v0939_narrow_hidden.html", THEME_VARS, NARROW_W, NARROW_H,
         "app-body sidebar-narrow sidebar-collapsed", "»", True),
        # The same narrow window with the hover CLOUD peeked open: the
        # panel overlays the running content (position: absolute,
        # inset-inline-start: the floating gap) — the content's size never
        # changes while the window is narrow.
        ("en", "v0939_narrow_peek.html", THEME_VARS, NARROW_W, NARROW_H,
         "app-body sidebar-narrow sidebar-collapsed sidebar-peek", "»", True),
    )
    for lang, name, vars_, w, h, body_class, glyph, pressed in scenes:
        html = build(
            lang,
            vars_,
            width=w,
            height=h,
            body_class=body_class,
            collapse_glyph=glyph,
            collapse_pressed=pressed,
        )
        path = BASE / name
        path.write_text(html, encoding="utf-8")
        print("wrote", path)


if __name__ == "__main__":
    main()
