#!/usr/bin/env python3
"""Build the v0.9.35 GUI shell previews (RTL + LTR).

Reproduces the REAL current DOM of the Dioxus GUI shell (shell.rs +
app/mod.rs) against the real assets/main.css, so a browser screenshot
verifies the floating-island shell exactly as the app renders it:

  - .sidebar as ONE floating island — the 12px channel on all four
    window edges, four squircle corners, its own island surface, subtle
    rim + outer shadow + inset top highlight
  - .window-controls-island as the corner dock INSIDE the sidebar —
    flush with the island's PHYSICAL top-left edges (no top/left
    borders, the island's rim and corner merging there), straight right
    + bottom walls with the 1px window-chrome dividers, ONE rounded
    bottom-right corner, the recessed window-chrome surface
  - the three sakura blossoms exactly as approved (28px, physical red /
    yellow / green order, direction:ltr row)
  - the chrome row grab strip past the dock, the seam collapse toggle
    (below the dock in RTL), the content drag strip.

Run:  python3 scripts/preview/build_v0935_previews.py
"""

from pathlib import Path

BASE = Path(__file__).resolve().parent

PETAL = "M 12 12.6 C 10.2 11.2 9.2 9 9.8 5.6 L 12 6.8 L 14.2 5.6 C 14.8 9 13.8 11.2 12 12.6 Z"


def blossom() -> str:
    petals = "\n".join(
        f'          <path class="petal" d="{PETAL}" transform="rotate({a} 12 12)"/>'
        for a in (0, 72, 144, 216, 288)
    )
    return f'''<svg class="sakura-blossom" viewBox="0 0 24 24" width="28" height="28" aria-hidden="true">
{petals}
          <circle class="flower-core" cx="12" cy="12" r="2.1"/>
        </svg>'''


def controls(tooltips: dict[str, str]) -> str:
    """The window controls dock — the Sidebar's first child (v0.9.35)."""
    return f'''      <div class="window-controls-island" role="group" aria-label="Window controls">
        <div class="window-controls-row">
          <button class="window-control close" type="button" data-tip="{tooltips['close']}" aria-label="Close window">
{blossom()}
          </button>
          <button class="window-control minimise" type="button" data-tip="{tooltips['minimise']}" aria-label="Minimise window">
{blossom()}
          </button>
          <button class="window-control maximise" type="button" data-tip="{tooltips['maximise']}" aria-label="Maximize window">
{blossom()}
          </button>
        </div>
      </div>'''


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


def build(lang: str) -> str:
    if lang == "fa":
        tooltips = {
            "close": "بستن",
            "minimise": "کمینه‌کردن",
            "maximise": "بیشینه‌کردن",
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
<div class="app-shell motion-normal density-normal custom-window-controls-enabled" dir="{direction}" style="{THEME_VARS}--font-family:'Vazirmatn Test','Noto Naskh Arabic',sans-serif;line-height:calc(1.55 * 1);">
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
    for lang, name in (("fa", "v0935_rtl.html"), ("en", "v0935_ltr.html")):
        path = BASE / name
        path.write_text(build(lang), encoding="utf-8")
        print("wrote", path)


if __name__ == "__main__":
    main()
