#!/usr/bin/env python3
"""v0.9.101 visual preview — the ground band + the 20% faster impact.

WHOLE-SHEET RULE (the v0.9.64 lesson): embeds the entire main.css so any
cascade collision can never hide from the preview.

Scenes (the same four stages as v0.9.100, re-dumped through the new
ground-band spawns):
1. the CALM rain stage — the drizzle whose ripples now land across the
   whole bottom fifth;
2. the STORM stage — the leaned downpour with its bolt;
3. the CALM snow stage — the settle blooms spread across the floor;
4. the BLIZZARD stage — the sleet and the settled snowbank.

Every stage freezes its members at their baked LIVE ages (the spans JSON
already carries the tightened impact windows) and carries the GROUND
GUIDE — a dashed hairline at 80% of the stage height marking the top of
the ground band (the bottom fifth where every landing now happens).
"""
import json
from pathlib import Path

ROOT = Path("/home/z/my-project/work")
CSS = (ROOT / "assets/main.css").read_text(encoding="utf-8")
SPANS = json.loads((ROOT / "scripts/preview/v0101_spans.json").read_text())
OUT_HTML = ROOT / "scripts/preview/v0101_preview.html"


def stream_span_html(span: dict) -> str:
    """One weather member — the shared flight anchor with its body (and
    its impact child: the splash for the rain, the settle for the snow)."""
    if span["body"] == "bolt":
        return '<span class="{cls}" style="{css}"><span class="sidebar-petal-bolt"></span></span>'.format(
            cls=span["cls"], css=span["css"]
        )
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


def snowbank_html(bank: dict | None) -> str:
    if not bank:
        return ""
    # The bank settles in over ~9 s; the still freezes it at its
    # settled pose (a negative delay parks the paused animation at the
    # end of its grow).
    return '<span class="{cls}" style="{css}animation-delay:-60s;"></span>'.format(
        cls=bank["cls"], css=bank["css"]
    )


def flock(spans: list) -> str:
    return "\n".join(stream_span_html(span) for span in spans)


CALM_RAIN = flock(SPANS["calm_rain"])
STORM = flock(SPANS["storm"]) + "\n" + flock(SPANS["bolts"])
CALM_SNOW = flock(SPANS["calm_snow"])
BLIZZARD = flock(SPANS["blizzard"]) + "\n" + snowbank_html(SPANS["snowbank"])

HTML = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>v0.9.101 preview — the ground band</title>
<style>
{css}
/* ── the preview's own scaffolding ─────────────────────────────────── */
/* The theme tokens the app injects at runtime (the resolved theme's
   inline vars) — the snowbank's color-mix reads --secondary, so the
   still needs the tokens defined or the bank paints nothing (the
   v0100 preview's bank was invisible for exactly this reason). */
:root {{ --primary: #B48CE8; --secondary: #D5ADE0; --text: #EDE9F6; --text-dim: #B7B1CC;
  --muted: #9D97C5; --border: #574F75; --island: rgba(30,26,45,.85); --canvas: #14111F; }}
body {{ margin: 0; padding: 28px; background: #17141f; display: flex; flex-wrap: nowrap; gap: 34px; font-family: system-ui, sans-serif; }}
.scene {{ display: flex; flex-direction: column; gap: 10px; width: 250px; flex: 0 0 250px; }}
.scene h2 {{ margin: 0; color: #d8cfe8; font-size: 11px; font-weight: 700; letter-spacing: .03em; line-height: 1.45; min-height: 32px; }}
/* The sidebar island's own midground box: 250 wide, the island's inner
   clip, floating on the page like the real panel. */
.stage {{ position: relative; width: 250px; height: 776px; overflow: hidden;
  border-radius: 15px; background: linear-gradient(180deg, #2a2338 0%, #221c30 100%);
  border: 3px solid #584a70; }}
.stage .petal-flock {{ position: absolute; inset: 0; }}
.frozen * {{ animation-play-state: paused !important; }}
/* The GROUND GUIDE — the top of the ground band, 80% down the stage
   (the bottom fifth below it is where every v0.9.101 landing happens). */
.ground-guide {{ position: absolute; left: 0; right: 0; top: 80%; height: 0;
  border-top: 1.5px dashed rgba(126, 231, 135, 0.55); z-index: 5; }}
.ground-guide::after {{ content: "ground — the bottom fifth"; position: absolute; right: 6px;
  top: 3px; font-size: 8.5px; letter-spacing: .06em; color: rgba(126, 231, 135, 0.8); }}
</style>
</head>
<body>
  <div class="scene"><h2>CALM RAIN — the drizzle lands across the ground</h2>
    <div class="stage frozen"><div class="petal-flock">
{calm_rain}
    </div><div class="ground-guide"></div></div></div>
  <div class="scene"><h2>STORM — the leaned downpour + the bolt</h2>
    <div class="stage frozen"><div class="petal-flock">
{storm}
    </div><div class="ground-guide"></div></div></div>
  <div class="scene"><h2>CALM SNOW — the settles spread across the floor</h2>
    <div class="stage frozen"><div class="petal-flock">
{calm_snow}
    </div><div class="ground-guide"></div></div></div>
  <div class="scene"><h2>BLIZZARD — sleet, the settled snowbank, the ground</h2>
    <div class="stage frozen"><div class="petal-flock">
{blizzard}
    </div><div class="ground-guide"></div></div></div>
</body>
</html>
""".format(
    css=CSS,
    calm_rain=CALM_RAIN,
    storm=STORM,
    calm_snow=CALM_SNOW,
    blizzard=BLIZZARD,
)

OUT_HTML.write_text(HTML, encoding="utf-8")
print(f"wrote {OUT_HTML} ({OUT_HTML.stat().st_size} bytes)")
