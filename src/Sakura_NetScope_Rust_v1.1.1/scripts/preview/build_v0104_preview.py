#!/usr/bin/env python3
"""v0.9.104 visual preview — the THEME-INK edition (the report: «برف
هنوز توی تم سفید خرابه … رنگ قطره ها و اینجور چیزا رو از تم بگیره»).

WHOLE-SHEET RULE (the v0.9.64 lesson): embeds the entire main.css so any
cascade collision can never hide from the preview.

Scenes (all frozen at their baked live ages):
1. the LIGHT calm snow — the soft flurry over the white canvas, through
   the light theme's own weather ink;
2. the LIGHT blizzard — the sleet, the bigger flakes and the settled
   bank, all plainly readable on the white canvas;
3. the LIGHT storm — the leaned downpour and the INKED BOLT (the retired
   white bolt was invisible on a light theme);
4. the DARK blizzard — the side-by-side: the dark theme's snow stays
   white through its own ink.
"""
import json
from pathlib import Path

ROOT = Path("/home/z/my-project/work")
CSS = (ROOT / "assets/main.css").read_text(encoding="utf-8")
SPANS = json.loads((ROOT / "scripts/preview/v0104_spans.json").read_text())
OUT_HTML = ROOT / "scripts/preview/v0104_preview.html"


def stream_span_html(span: dict) -> str:
    """One weather member — the shared flight anchor with its body (and
    its impact child: the splash for the rain, the settle for the snow)."""
    if span["body"] == "bolt":
        # The flash's whole anchor rides an opacity keyframe that starts
        # at 0 — a still frozen at age zero shows NOTHING. The preview
        # parks the flash ~60 ms in: the double-strike's first peak,
        # with the bolt plainly lit.
        return (
            '<span class="{cls}" style="{css}--age:-0.06s;">'
            '<span class="sidebar-petal-bolt"></span></span>'
        ).format(cls=span["cls"], css=span["css"])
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


def flock(spans) -> str:
    return "\n".join(stream_span_html(span) for span in spans)


LIGHT_CALM_SNOW = flock(SPANS["light_calm_snow"])
LIGHT_BLIZZARD = flock(SPANS["light_blizzard"]) + "\n" + snowbank_html(SPANS["light_snowbank"])
LIGHT_STORM = flock(SPANS["light_storm"]) + "\n" + flock(SPANS["light_bolts"])
DARK_BLIZZARD = flock(SPANS["dark_blizzard"]) + "\n" + snowbank_html(SPANS["dark_snowbank"])

HTML = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>v0.9.104 preview — the theme-driven weather ink</title>
<style>
{css}
/* ── the preview's own scaffolding ─────────────────────────────────── */
body {{ margin: 0; padding: 28px; background: #e9e7ee; display: flex; flex-wrap: wrap; gap: 34px; font-family: system-ui, sans-serif; }}
.scene {{ display: flex; flex-direction: column; gap: 10px; }}
.scene h2 {{ margin: 0; color: #37354b; font-size: 13px; font-weight: 700; letter-spacing: .04em; }}
/* The sidebar island's own midground box: 250 wide, the island's inner
   clip, floating on the page like the real panel. The LIGHT stages
   carry the light theme's own tokens (the resolver's light canvas
   #F3F3F3 family and its secondary), so the inked surfaces read
   exactly as they do inside the light app. */
.stage {{ position: relative; width: 250px; height: 776px; overflow: hidden;
  border-radius: 15px; background: linear-gradient(180deg, #f6f5f8 0%, #efeef2 100%);
  border: 3px solid #c9c4d6;
  --text: #252932; --secondary: #8B6BBF; --fill: #6D4BA3; }}
.stage .petal-flock {{ position: absolute; inset: 0; }}
.frozen * {{ animation-play-state: paused !important; }}
/* The DARK comparison stage — the v0100 scaffolding verbatim. */
.dark-scene h2 {{ color: #d8cfe8; }}
.stage.dark {{ background: linear-gradient(180deg, #2a2338 0%, #221c30 100%);
  border: 3px solid #584a70;
  --text: #EBE7F1; --secondary: #D5ADE0; --fill: #B48CE8; }}
</style>
</head>
<body>
  <div class="scene"><h2>LIGHT THEME — calm snow (the ink reads on white)</h2>
    <div class="stage frozen"><div class="petal-flock">
{light_calm_snow}
    </div></div></div>
  <div class="scene"><h2>LIGHT THEME — blizzard + the settled bank</h2>
    <div class="stage frozen"><div class="petal-flock">
{light_blizzard}
    </div></div></div>
  <div class="scene"><h2>LIGHT THEME — storm rain + the inked bolt</h2>
    <div class="stage frozen"><div class="petal-flock">
{light_storm}
    </div></div></div>
  <div class="scene dark-scene"><h2>DARK THEME — blizzard (the snow stays white)</h2>
    <div class="stage dark frozen"><div class="petal-flock">
{dark_blizzard}
    </div></div></div>
</body>
</html>
"""

OUT_HTML.write_text(
    HTML.format(
        css=CSS,
        light_calm_snow=LIGHT_CALM_SNOW,
        light_blizzard=LIGHT_BLIZZARD,
        light_storm=LIGHT_STORM,
        dark_blizzard=DARK_BLIZZARD,
    ),
    encoding="utf-8",
)
print(f"wrote {OUT_HTML}")
