#!/usr/bin/env python3
"""v0.9.100 visual preview — the three-mood living sky + the impact.

WHOLE-SHEET RULE (the v0.9.64 lesson): embeds the entire main.css so any
cascade collision can never hide from the preview.

Scenes:
1. the CALM rain stage — the light drizzle over the sidebar island;
2. the STORM stage — the heavy leaned downpour with its lightning bolt;
3. the CALM snow stage — the sparse soft flurry;
4. the BLIZZARD stage — faster bigger flakes, the mixed sleet and the
   settled snowbank at the bottom.

Every stage freezes its members at their baked LIVE ages (the spans JSON
already carries the impact windows) so a static shot can show mid-air
streaks, mid-air flakes AND the landing ripples/settles at once.
"""
import json
from pathlib import Path

ROOT = Path("/home/z/my-project/work")
CSS = (ROOT / "assets/main.css").read_text(encoding="utf-8")
SPANS = json.loads((ROOT / "scripts/preview/v0100_spans.json").read_text())
OUT_HTML = ROOT / "scripts/preview/v0100_preview.html"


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
<title>v0.9.100 preview — the living sky</title>
<style>
{css}
/* ── the preview's own scaffolding ─────────────────────────────────── */
body {{ margin: 0; padding: 28px; background: #17141f; display: flex; flex-wrap: wrap; gap: 34px; font-family: system-ui, sans-serif; }}
.scene {{ display: flex; flex-direction: column; gap: 10px; }}
.scene h2 {{ margin: 0; color: #d8cfe8; font-size: 13px; font-weight: 700; letter-spacing: .04em; }}
/* The sidebar island's own midground box: 250 wide, the island's inner
   clip, floating on the page like the real panel. */
.stage {{ position: relative; width: 250px; height: 776px; overflow: hidden;
  border-radius: 15px; background: linear-gradient(180deg, #2a2338 0%, #221c30 100%);
  border: 3px solid #584a70; }}
.stage .petal-flock {{ position: absolute; inset: 0; }}
.frozen * {{ animation-play-state: paused !important; }}
</style>
</head>
<body>
  <div class="scene"><h2>CALM RAIN — the light drizzle (7 aloft)</h2>
    <div class="stage frozen"><div class="petal-flock">
{calm_rain}
    </div></div></div>
  <div class="scene"><h2>STORM — the heavy leaned downpour + the bolt</h2>
    <div class="stage frozen"><div class="petal-flock">
{storm}
    </div></div></div>
  <div class="scene"><h2>CALM SNOW — the sparse soft flurry</h2>
    <div class="stage frozen"><div class="petal-flock">
{calm_snow}
    </div></div></div>
  <div class="scene"><h2>BLIZZARD — faster bigger flakes, sleet, the settled snowbank</h2>
    <div class="stage frozen"><div class="petal-flock">
{blizzard}
    </div></div></div>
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
