#!/usr/bin/env python3
"""Build the v0.9.38 GUI shell previews (RTL + LTR + RTL light).

Reproduces the REAL current DOM of the Dioxus GUI shell (shell.rs +
app/mod.rs) against the real assets/main.css, so a browser screenshot
verifies the v0.9.38 refinements exactly as the app renders them (the
DOM is the v0.9.37 one with the buttons' icon swapped — the refinements
are the icon, one CSS class and pure CSS):

  - the buttons' order REVERSES with the interface language: the row
    carries NO direction:ltr pin anymore, so the fixed DOM order
    close → minimise → maximise reads red, yellow, green left-to-right
    in English and the mirrored green, yellow, red in Persian (red at
    the window-side end in both);
  - the buttons' icon is the ✿ text glyph (U+273F — the icon the
    titlebar buttons carried before the v0.9.34 blossom SVG), centred
    in the unchanged 28px hit targets and painted by currentColor;
  - the island's corners come down to 18px ("still very round, round it
    LESS") — the dock's outer corner curve rides the same token;
  - the dock's two interior walls carry the island rim's OWN 3px
    lighter-secondary rim (the retired 1px window-chrome divider read
    as "no border drawn"), so the dock reads rimmed on all four sides —
    part of the island; its box grows to ~129 × 45;
  - the dock still MIRRORS with the interface language (top-LEFT corner
    in English, top-RIGHT in Persian) and its surface stays the SELECTED
    token (the active-nav surface);
  - the search launcher keeps FACING the dock from the island's
    top-INLINE-END corner, and the seam toggle drops to 46px below the
    island's top — a clean breath under the launcher (in the ≤880px
    rail the launcher drops below the dock, centred).

Run:  python3 scripts/preview/build_v0938_previews.py
"""

from pathlib import Path

BASE = Path(__file__).resolve().parent

GLYPH = "✿"  # U+273F, WINDOW_CONTROL_GLYPH in shell.rs


# v0.9.38: the florette glyph span — the icon the buttons carried before
# the v0.9.34 blossom SVG (the SVG is retired; the span rides
# .window-control-glyph in main.css, centred on currentColor).
def glyph_span() -> str:
    return f'<span class="window-control-glyph">{GLYPH}</span>'


# v0.9.36: the dock-side search launcher — the magnifier beside the dock
# (a real SVG child, its strokes painted from CSS on currentColor).
def search_launcher(tooltip: str) -> str:
    return f'''      <button class="window-dock-search" type="button" data-tip="{tooltip}" aria-label="{tooltip}">
        <svg class="search-lens" viewBox="0 0 24 24" width="16" height="16" aria-hidden="true">
          <circle class="lens-ring" cx="10.5" cy="10.5" r="6"/>
          <line class="lens-handle" x1="15.3" y1="15.3" x2="20.6" y2="20.6"/>
        </svg>
      </button>'''


def controls(tooltips: dict[str, str]) -> str:
    """The window controls dock + the search launcher beside it — both the
    Sidebar's borderless children (v0.9.36). The row carries NO
    direction:ltr pin (v0.9.38) — the DOM order below is fixed and the
    physical order mirrors with the html dir."""
    return f'''      <div class="window-controls-island" role="group" aria-label="Window controls">
        <div class="window-controls-row">
          <button class="window-control close" type="button" data-tip="{tooltips['close']}" aria-label="Close window">
            {glyph_span()}
          </button>
          <button class="window-control minimise" type="button" data-tip="{tooltips['minimise']}" aria-label="Minimise window">
            {glyph_span()}
          </button>
          <button class="window-control maximise" type="button" data-tip="{tooltips['maximise']}" aria-label="Maximize window">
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

# The violet-purple theme resolved in the LIGHT appearance (the same
# token set the v0.9.35 light preview carries).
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


def build(lang: str, theme_vars: str = THEME_VARS) -> str:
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
        collapse_glyph = "»"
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
        collapse_tip = "Hide the sidebar"
        collapse_glyph = "«"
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
html, body {{ margin: 0; padding: 0; width: 1280px; height: 800px; overflow: hidden; }}
</style>
<link rel="stylesheet" href="../../assets/main.css">
</head>
<body>
<div class="app-shell motion-normal density-normal custom-window-controls-enabled" dir="{direction}" style="{theme_vars}--font-family:'Vazirmatn Test','Noto Naskh Arabic',sans-serif;line-height:calc(1.55 * 1);">
  <div class="app-body">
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
      <button class="sidebar-collapse-toggle" type="button" data-tip="{collapse_tip}" aria-label="{collapse_tip}" aria-pressed="false">{collapse_glyph}</button>
    </div>
  </div>
</div>
</body>
</html>
'''


def main() -> None:
    for lang, name, vars_ in (
        ("fa", "v0938_rtl.html", THEME_VARS),
        ("en", "v0938_ltr.html", THEME_VARS),
        ("fa", "v0938_rtl_light.html", THEME_VARS_LIGHT),
    ):
        path = BASE / name
        path.write_text(build(lang, vars_), encoding="utf-8")
        print("wrote", path)


if __name__ == "__main__":
    main()
