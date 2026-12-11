#!/usr/bin/env python3
"""v0.9.107 visual verification — the SOLID-ENAMEL AQUA: the same frozen
snowstorm shell as v0.9.106, re-resolved with the v0.9.107 material engine
(the real resolver's own output for violet-purple Dark at the fixed 50%),
side by side with the RETIRED v0.9.106 translucent Aqua so the still proves
the field report's fix: under the shipped default the waterfall never again
reads THROUGH a panel, a menu or a control — the flakes show only in the
gaps between the islands and inside the sidebar's own midground, exactly
like the Default and Aero materials' own reading.

Usage: python3 scripts/preview/build_v0107_preview.py
"""
import json
import re
from pathlib import Path

ROOT = Path("/home/z/my-project/work")
CSS = (ROOT / "assets/main.css").read_text(encoding="utf-8")
SPANS = json.loads((ROOT / "scripts/preview/v0106_spans.json").read_text())
OUT_HTML = ROOT / "scripts/preview/v0107_preview.html"

# ── the REAL resolver output (violet-purple · Dark · Aqua · 50%) ─────────
# Dumped straight from theme::material::resolve_material at v0.9.107: every
# SURFACE stop carries alpha 1.000 (the v0.9.107 contract), the retired gel
# ladders keep their 0.850, the sheen/gloss/rim stay gloss-strength.
AQUA_VARS_V107 = (
    "--aqua-primary-a:rgba(162, 143, 201, 0.850);--aqua-primary-b:rgba(157, 135, 201, 0.850);"
    "--aqua-primary-c:rgba(154, 131, 201, 0.850);--aqua-primary-d:rgba(131, 111, 171, 0.850);"
    "--aqua-primary-e:rgba(111, 95, 145, 0.850);--aqua-button-a:rgba(100, 89, 119, 0.850);"
    "--aqua-button-b:rgba(86, 74, 107, 0.850);--aqua-button-c:rgba(78, 64, 100, 0.850);"
    "--aqua-button-d:rgba(67, 56, 86, 0.850);--aqua-button-e:rgba(58, 48, 74, 0.850);"
    "--aqua-panel-a:rgba(57, 51, 70, 1.000);--aqua-panel-b:rgba(43, 36, 57, 1.000);"
    "--aqua-panel-c:rgba(41, 35, 55, 1.000);--aqua-heading-a:rgba(68, 60, 85, 1.000);"
    "--aqua-heading-b:rgba(55, 46, 73, 1.000);--aqua-menu-a:rgba(57, 51, 70, 1.000);"
    "--aqua-menu-b:rgba(55, 45, 72, 1.000);--aqua-input:rgba(25, 21, 34, 1.000);"
    "--aqua-input-a:rgba(34, 30, 42, 1.000);--aqua-input-b:rgba(33, 27, 44, 1.000);"
    "--aqua-hover:rgba(68, 56, 90, 1.000);--aqua-selected:rgba(81, 63, 110, 1.000);"
    "--aqua-active-a:rgba(90, 72, 117, 1.000);--aqua-active-b:rgba(75, 59, 102, 1.000);"
    "--aqua-rim:rgba(219, 192, 255, 0.610);--aqua-gloss:rgba(255, 255, 255, 0.300);"
    "--aqua-gloss-strong:rgba(255, 255, 255, 0.420);--aqua-sheen-a:rgba(255, 255, 255, 0.110);"
    "--aqua-sheen-b:rgba(255, 255, 255, 0.000);--aqua-shadow:rgba(5, 4, 9, 0.420);"
    "--island:rgba(43, 36, 57, 1.000);--elevated:rgba(55, 46, 73, 1.000);"
    "--input:rgba(25, 21, 34, 1.000);--hover:rgba(68, 56, 90, 1.000);"
    "--selected:rgba(81, 63, 110, 1.000);"
)

# The RETIRED v0.9.106 resolution — the same colours with the surface
# family's old 0.850 thinning (the see-through the report measured).
def _retire(css_vars: str) -> str:
    retired = css_vars
    for name in (
        "--aqua-panel-a", "--aqua-panel-b", "--aqua-panel-c",
        "--aqua-heading-a", "--aqua-heading-b", "--aqua-menu-a",
        "--aqua-menu-b", "--aqua-input", "--aqua-input-a", "--aqua-input-b",
        "--aqua-hover", "--aqua-selected", "--aqua-active-a",
        "--aqua-active-b", "--island", "--elevated", "--input", "--hover",
        "--selected",
    ):
        retired = re.sub(
            rf"({name}:rgba\([^)]*?), 1\.000\)", r"\1, 0.850)", retired
        )
    return retired


AQUA_VARS_V106 = _retire(AQUA_VARS_V107)

FLOAT_GAP = 12
ISLAND_WIDTH = 250
VIEW_W, VIEW_H = 1280, 800


def stream_span_html(span: dict) -> str:
    if span["body"] == "rain":
        body = (
            '<span class="sidebar-petal-rain"></span>'
            '<span class="petal-splash"></span>'
        )
    else:
        body = (
            '<span class="sidebar-petal-snow"></span>'
            '<span class="petal-settle"></span>'
        )
    return '<span class="{cls}" style="{css}">{body}</span>'.format(
        cls=span["cls"], css=span["css"], body=body
    )


def snowbank_html(bank) -> str:
    if not bank:
        return ""
    return '<span class="sidebar-petal" style="{css}"></span>'.format(css=bank["css"])


def flock(spans, bank=None) -> str:
    items = "".join(stream_span_html(span) for span in spans)
    bank_html = snowbank_html(bank) if bank else ""
    return (
        f'<div class="snowbank-anchor">{bank_html}</div>'
        f'<div class="petal-flock flying frozen">{items}</div>'
    )


NAV = """
<div class="sidebar-foreground-layer">
  <div class="sidebar-nav">
    <button class="nav-item active"><span class="nav-glyph">◆</span><span>Dashboard</span></button>
    <button class="nav-item"><span class="nav-glyph">◉</span><span>Interfaces</span></button>
    <button class="nav-item"><span class="nav-glyph">≋</span><span>Traffic watch</span></button>
    <button class="nav-item"><span class="nav-glyph">⚿</span><span>SSH keys</span></button>
    <button class="nav-item"><span class="nav-glyph">✿</span><span>Settings</span></button>
  </div>
</div>
"""


def shell(sidebar_flock: str, content_flock: str, material_vars: str, material: str) -> str:
    return f"""
<div class="window frozen" data-material="{material}" style="{material_vars}">
  <div class="app-body" style="--sidebar-width:{ISLAND_WIDTH}px;--sidebar-float-gap:{FLOAT_GAP}px;--sidebar-rim:3px;--sidebar-island-radius:22px;width:{VIEW_W}px;height:{VIEW_H}px;--text:#EBE7F1;--text-dim:#B9B2C9;--secondary:#D5ADE0;--primary:#B48CE8;--fill:#B48CE8;--card-shadow:#000000;--border:#4a3f63;--trunk:#241b33;--radius:16px;--font-scale:1;">
    <aside class="sidebar">
      <div class="sidebar-background-layer" aria_hidden="true"></div>
      <div class="sidebar-midground-layer" aria_hidden="true">{sidebar_flock}</div>
      {NAV}
    </aside>
    <main class="main-area">
      <div class="content-midground-layer" aria_hidden="true">{content_flock}</div>
      <div class="page-viewport">
        <div class="settings-card-grid personalization-grid">
          <div class="island"><div class="island-heading">Theme &amp; surfaces</div>
            <div class="setting-field"><label>Theme</label><div class="sakura-select-trigger">Violet Purple</div></div>
            <div class="setting-field"><label>Material style</label><div class="sakura-select-trigger">Aqua</div></div>
          </div>
          <div class="island"><div class="island-heading">Animations</div>
            <div class="setting-field"><label>Waterfall</label><div class="sakura-select-trigger">Snow</div></div>
            <div class="setting-field"><label>Level</label><div class="sakura-select-trigger">Full</div></div>
          </div>
          <div class="island"><div class="island-heading">Font &amp; language</div>
            <div class="setting-field"><label>Language</label><div class="sakura-select-trigger">English</div></div>
          </div>
          <div class="island"><div class="island-heading">Sound</div>
            <div class="setting-field"><label>Click</label><div class="sakura-select-trigger">On</div></div>
          </div>
        </div>
        <div class="metric-card-row" style="display:grid;grid-template-columns:1fr 1fr 1fr;gap:14px;margin-top:14px;">
          <div class="metric-card"><div class="island-heading">Public IP</div><div style="padding:12px 14px;font-size:22px;font-weight:700;">93.117.62.4</div></div>
          <div class="metric-card"><div class="island-heading">DNS</div><div style="padding:12px 14px;font-size:22px;font-weight:700;">1.1.1.1</div></div>
          <div class="metric-card"><div class="island-heading">Uptime</div><div style="padding:12px 14px;font-size:22px;font-weight:700;">14h 02m</div></div>
        </div>
      </div>
    </main>
  </div>
</div>
"""


snow_sidebar = SPANS["sidebar_snow"]
snow_content = SPANS["content_snow"]
if isinstance(snow_sidebar, dict):
    snow_sidebar = snow_sidebar.get("spans", [])
if isinstance(snow_content, dict):
    snow_content = snow_content.get("spans", [])
bank = SPANS.get("sidebar_snowbank")
SNOW_SHELL = shell(
    flock(snow_sidebar, bank),
    flock(snow_content),
    AQUA_VARS_V107,
    "aqua",
)
SNOW_SHELL_OLD = shell(
    flock(snow_sidebar, bank),
    flock(snow_content),
    AQUA_VARS_V106,
    "aqua",
)

HTML = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>v0.9.107 — the solid-enamel Aqua</title>
<style>
{css}
/* ── the preview's own scaffolding ─────────────────────────────────── */
body {{ margin: 0; padding: 26px; background: #14101d; display: flex; flex-direction: column; gap: 30px; font-family: system-ui, sans-serif; }}
.scene {{ display: flex; flex-direction: column; gap: 10px; }}
.scene h2 {{ margin: 0; color: #d8cfe8; font-size: 13px; font-weight: 700; letter-spacing: .04em; }}
.window {{ background: linear-gradient(180deg, #1e1930 0%, #171226 100%); border-radius: 14px; overflow: hidden; }}
.frozen * {{ animation-play-state: paused !important; }}
</style>
</head>
<body>
  <div class="scene"><h2>v0.9.107 AQUA — the solid enamel: the flakes never read THROUGH a panel, a menu or a control state (the resolver's own output, every surface alpha 1.000)</h2>
{snow_shell}
  </div>
  <div class="scene"><h2>v0.9.106 AQUA (RETIRED) — the same sky through the old 0.850 thinning: the cards showed the stream inside them</h2>
{snow_shell_old}
  </div>
</body>
</html>
"""

OUT_HTML.write_text(
    HTML.format(css=CSS, snow_shell=SNOW_SHELL, snow_shell_old=SNOW_SHELL_OLD),
    encoding="utf-8",
)
print(f"wrote {OUT_HTML}")
