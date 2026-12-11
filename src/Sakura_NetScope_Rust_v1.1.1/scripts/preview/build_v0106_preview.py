#!/usr/bin/env python3
"""v0.9.106 visual preview — the SIDE PANEL'S OWN SNOWBANK edition (the
report: «این اپدیت رو کلا فراموش کن برگرد به اپدیت قبلی بعد اونو ادیت
بزن و این هارو بهش اضافه کن … برف کف فقط توی side panel بشینه اون برف
هایی که جمع میشن منظورمه … سرعت بارون و قطره هارو هم ۳۵ درصد بیشتر کن
توی هر دو حالت»).

WHOLE-SHEET RULE (the v0.9.64 lesson): embeds the entire main.css so any
cascade collision can never hide from the preview.

Scenes (both frozen at their baked live ages, both the FULL APP SHELL
mock — the floating sidebar island with its BACKGROUND → ANIMATION →
ITEMS layers and the content panel beside it):
1. the SNOWSTORM — the collected drift gathers ONLY inside the sidebar
   island's rim (the content panel's flakes land on its bare ground
   band; NO bank ever gathers there), and the nav items sit ON the
   waterfall exactly as the v0.9.104 stacking shipped them;
2. the RAINSTORM — the faster, fuller stream on both surfaces.
"""
import json
from pathlib import Path

ROOT = Path("/home/z/my-project/work")
CSS = (ROOT / "assets/main.css").read_text(encoding="utf-8")
SPANS = json.loads((ROOT / "scripts/preview/v0106_spans.json").read_text())
OUT_HTML = ROOT / "scripts/preview/v0106_preview.html"

FLOAT_GAP = 12
ISLAND_WIDTH = 250
VIEW_W, VIEW_H = 1280, 800


def stream_span_html(span: dict) -> str:
    """One weather member — the shared flight anchor with its body (and
    its impact child: the splash for the rain, the settle for the snow)."""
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
    # The bank settles in over ~9 s; the still freezes it at its
    # settled pose (a negative delay parks the paused animation at the
    # end of its grow).
    return '<span class="{cls}" style="{css}animation-delay:-60s;"></span>'.format(
        cls=bank["cls"], css=bank["css"]
    )


def flock(spans, bank=None) -> str:
    body = "\n".join(stream_span_html(span) for span in spans)
    if bank:
        body += "\n" + snowbank_html(bank)
    return body


# The mock shell's foreground items — a few nav buttons on the sidebar
# island and a couple of rows on the content panel, painted by the
# foreground layer (z 2) OVER the midground flock (z 1) so the still
# proves the restored BACKGROUND → ANIMATION → ITEMS stacking.
SIDEBAR_ITEMS = """
<div style="display:flex;flex-direction:column;gap:9px;padding:16px 10px;">
  <div style="height:34px;border-radius:10px;background:color-mix(in srgb, var(--fill) 34%, transparent);border:1px solid color-mix(in srgb, var(--secondary) 40%, transparent);display:flex;align-items:center;padding:0 12px;color:var(--text);font-size:12.5px;font-weight:600;">◆ Dashboard</div>
  <div style="height:34px;border-radius:10px;background:color-mix(in srgb, var(--text) 7%, transparent);display:flex;align-items:center;padding:0 12px;color:var(--text);font-size:12.5px;">Interfaces</div>
  <div style="height:34px;border-radius:10px;background:color-mix(in srgb, var(--text) 7%, transparent);display:flex;align-items:center;padding:0 12px;color:var(--text);font-size:12.5px;">Traffic watch</div>
  <div style="height:34px;border-radius:10px;background:color-mix(in srgb, var(--text) 7%, transparent);display:flex;align-items:center;padding:0 12px;color:var(--text);font-size:12.5px;">SSH keys</div>
  <div style="height:34px;border-radius:10px;background:color-mix(in srgb, var(--text) 7%, transparent);display:flex;align-items:center;padding:0 12px;color:var(--text);font-size:12.5px;">Settings</div>
</div>
"""
CONTENT_ITEMS = """
<div style="display:flex;flex-direction:column;gap:12px;padding:18px;">
  <div style="height:52px;border-radius:12px;background:color-mix(in srgb, var(--fill) 22%, transparent);border:1px solid color-mix(in srgb, var(--secondary) 30%, transparent);"></div>
  <div style="display:flex;gap:12px;">
    <div style="flex:1;height:88px;border-radius:12px;background:color-mix(in srgb, var(--text) 8%, transparent);border:1px solid color-mix(in srgb, var(--secondary) 18%, transparent);"></div>
    <div style="flex:1;height:88px;border-radius:12px;background:color-mix(in srgb, var(--text) 8%, transparent);border:1px solid color-mix(in srgb, var(--secondary) 18%, transparent);"></div>
    <div style="flex:1;height:88px;border-radius:12px;background:color-mix(in srgb, var(--text) 8%, transparent);border:1px solid color-mix(in srgb, var(--secondary) 18%, transparent);"></div>
  </div>
  <div style="height:150px;border-radius:12px;background:color-mix(in srgb, var(--text) 6%, transparent);border:1px solid color-mix(in srgb, var(--secondary) 18%, transparent);"></div>
</div>
"""


def shell(sidebar_flock: str, content_flock: str) -> str:
    """The app-shell mock: the dark window, the floating sidebar island
    (background → midground → foreground) and the content panel beside it
    (the same three layers), laid out with the emitter's own geometry
    numbers (250px island, 12px float gaps, the content box = the rest)."""
    content_left = FLOAT_GAP + ISLAND_WIDTH + FLOAT_GAP
    content_width = VIEW_W - content_left - FLOAT_GAP
    return """
<div class="window frozen" style="position:relative;width:{vw}px;height:{vh}px;overflow:hidden;border-radius:12px;">
  <!-- the CONTENT panel's own three layers (pinned right of the island) -->
  <div style="position:absolute;left:{cl}px;top:0;width:{cw}px;height:{vh}px;">
    <div style="position:absolute;inset:0;background:linear-gradient(180deg,#231d31 0%,#1d1829 100%);"></div>
    <div class="petal-flock" style="position:absolute;inset:0;">
{content_flock}
    </div>
    <div style="position:absolute;inset:0;z-index:2;">{content_items}</div>
  </div>
  <!-- the floating SIDEBAR island: background → midground → items -->
  <div style="position:absolute;left:{gap}px;top:{gap}px;width:{iw}px;height:{ih}px;">
    <div class="sidebar-background-layer"></div>
    <div class="sidebar-midground-layer"><div class="petal-flock">
{sidebar_flock}
    </div></div>
    <div class="sidebar-foreground-layer">{sidebar_items}</div>
  </div>
</div>""".format(
        vw=VIEW_W,
        vh=VIEW_H,
        cl=content_left,
        cw=content_width,
        gap=FLOAT_GAP,
        iw=ISLAND_WIDTH,
        ih=VIEW_H - 2 * FLOAT_GAP,
        sidebar_flock=sidebar_flock,
        content_flock=content_flock,
        sidebar_items=SIDEBAR_ITEMS,
        content_items=CONTENT_ITEMS,
    )


SNOW_SHELL = shell(
    flock(SPANS["sidebar_snow"], SPANS["sidebar_snowbank"]),
    flock(SPANS["content_snow"], SPANS["content_snowbank"]),
)
RAIN_SHELL = shell(
    flock(SPANS["sidebar_rain"]),
    flock(SPANS["content_rain"]),
)

HTML = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>v0.9.106 preview — the side panel's own snowbank</title>
<style>
{css}
/* ── the preview's own scaffolding ─────────────────────────────────── */
body {{ margin: 0; padding: 26px; background: #14101d; display: flex; flex-direction: column; gap: 30px; font-family: system-ui, sans-serif; }}
.scene {{ display: flex; flex-direction: column; gap: 10px; }}
.scene h2 {{ margin: 0; color: #d8cfe8; font-size: 13px; font-weight: 700; letter-spacing: .04em; }}
/* The dark window's own tokens (the violet-purple family the dark
   stages always ride) so the sheet's island/card reads work. */
.window {{ --text: #EBE7F1; --secondary: #D5ADE0; --fill: #B48CE8; --island: #2a2338;
  --card-shadow: #000000; background: linear-gradient(180deg, #1e1930 0%, #171226 100%); }}
.frozen * {{ animation-play-state: paused !important; }}
</style>
</head>
<body>
  <div class="scene"><h2>SNOWSTORM — the drift gathers ONLY on the sidebar island (the content panel lands bare); the items sit ON the waterfall</h2>
{snow_shell}
  </div>
  <div class="scene"><h2>RAINSTORM — the faster, fuller stream on both surfaces</h2>
{rain_shell}
  </div>
</body>
</html>
"""

OUT_HTML.write_text(
    HTML.format(css=CSS, snow_shell=SNOW_SHELL, rain_shell=RAIN_SHELL),
    encoding="utf-8",
)
print(f"wrote {OUT_HTML}")
