#!/usr/bin/env python3
"""v0.9.99 visual preview — the CAT COLONY, the living weather, the pat.

WHOLE-SHEET RULE (the v0.9.64 lesson): embeds the entire main.css so any
cascade collision can never hide from the preview.

Scenes:
1. the sidebar island stage (250x776) with the live colony bake;
2. the content panel stage (1006x800) with its own colony;
3. the rain stage — the night storm's droplets, leaned by the live wind;
4. the snow stage — the denser, softer flurry;
5. a behaviour gallery — one tile per behaviour, up close;
6. the PAT demo — the hover effects forced on so a static shot can show
   the squint, the fast tail and the heart.
"""
import json
from pathlib import Path

ROOT = Path("/home/z/my-project/work")
CSS = (ROOT / "assets/main.css").read_text(encoding="utf-8")
SPANS = json.loads((ROOT / "scripts/preview/v0999_spans.json").read_text())
OUT_HTML = ROOT / "scripts/preview/v0999_preview.html"


def cat_span_html(span: dict, extra_style: str = "") -> str:
    """One colony cat — the actor anchor with its four-piece DOM."""
    return (
        '<span class="{cls}" style="{css}{extra}">'
        '<span class="cat-pat"></span>'
        '<span class="cat-body"></span>'
        '<span class="cat-zzz">z</span>'
        '<span class="cat-heart">\u2665</span>'
        "</span>"
    ).format(cls=span["cls"], css=span["css"], extra=extra_style)


def stream_span_html(span: dict) -> str:
    """One rain/snow member — the shared flight anchor with its body."""
    body = "sidebar-petal-rain" if span["body"] == "rain" else "sidebar-petal-snow"
    return '<span class="{cls}" style="{css}"><span class="{body}"></span></span>'.format(
        cls=span["cls"], css=span["css"], body=body
    )


def flock(spans: list, cat: bool = True) -> str:
    fn = cat_span_html if cat else stream_span_html
    return "\n".join(fn(span) for span in spans)


ISLAND = flock(SPANS["island"])
CONTENT = flock(SPANS["content"])
RAIN = flock(SPANS["rain"], cat=False)
SNOW = flock(SPANS["snow"], cat=False)
WIND = SPANS.get("wind", 0.0)

# The behaviour gallery — every behaviour the seeded run drew, parked in
# a tile at a fixed pose (the css override freezes the move).
GALLERY = "\n".join(
    '<div class="gcell"><div class="gstage"><div class="gpose">'
    '{cat}</div></div><span class="gcap">{name}</span></div>'.format(
        cat=cat_span_html(span, extra_style=";--cx:2px;--cy:2px;--mv:0s;--rot:0deg;--face:1"),
        name=span["cls"].replace("cat-actor cat-beh-", ""),
    )
    for span in SPANS["gallery"]
)

# The PAT demo — one cat with the hover effects forced on through the
# preview-only .pat-demo rules below (a static shot cannot hover).
PAT_CAT = next(
    (s for s in SPANS["gallery"] if "cat-beh-sit" in s["cls"]),
    SPANS["gallery"][0],
)
PAT = (
    '<div class="pat-demo gstage"><div class="gpose">'
    '{cat}</div></div>'.format(
        cat=cat_span_html(PAT_CAT, extra_style=";--cx:2px;--cy:2px;--mv:0s;--rot:0deg;--face:1")
    )
)

page = f"""<!DOCTYPE html>
<html lang="en" dir="ltr">
<head><meta charset="utf-8"><title>v0.9.99 — the cat colony & the living weather</title>
<style>
/* ═══ THE REAL SHEET, WHOLE — every collision and override live ═══ */
{CSS}
/* ═══ Scene scaffolding — AFTER the sheet so it only ever ADDS ═══ */
:root {{
  --primary: #B48CE8; --secondary: #D5ADE0; --text: #EDE9F6; --text-dim: #B7B1CC;
  --muted: #9D97C5; --border: #574F75; --island: rgba(30,26,45,.85);
  --canvas: #14111F;
}}
html, body {{ overflow: visible; height: auto; width: auto; }}
body {{ margin: 0; padding: 26px; background: #14111F; color: var(--text);
  font-family: 'Vazirmatn', sans-serif; }}
.scene {{ display: flex; flex-direction: column; gap: 26px; align-items: flex-start; }}
.cap {{ color: var(--text-dim); font-size: 10.5px; margin: 0 0 8px; line-height: 1.8; }}
.sea {{ position: relative; height: 776px; width: 250px;
  border: 1px solid var(--border); border-radius: 18px;
  background: linear-gradient(180deg, rgba(24,20,40,.9), rgba(15,13,26,.95));
  overflow: hidden; --petal-play-state: paused; }}
.sea.wide {{ height: 800px; width: 1006px; border-radius: 4px; }}
.row {{ display: flex; gap: 26px; align-items: flex-start; flex-wrap: wrap; }}
.gcell {{ display: flex; flex-direction: column; align-items: center; gap: 6px; }}
.gstage {{ position: relative; width: 150px; height: 110px;
  background: rgba(24,20,40,.9); border: 1px solid var(--border); border-radius: 10px; }}
.gpose {{ position: absolute; left: 38px; bottom: 14px; width: 0; height: 0; }}
.gcap {{ color: var(--text-dim); font-size: 10px; }}
/* The PAT demo — the .cat-pat:hover chain's effects forced on for the
   static shot (the identical declarations, a preview-only selector). */
.pat-demo .cat-pat ~ .cat-body::before {{
  background-image:
      linear-gradient(to bottom, transparent 42%, rgba(255,255,255,.85) 42%, rgba(255,255,255,.85) 58%, transparent 58%),
      linear-gradient(to bottom, transparent 42%, rgba(255,255,255,.85) 42%, rgba(255,255,255,.85) 58%, transparent 58%),
      linear-gradient(to bottom,
          color-mix(in srgb, var(--fill) 88%, #2a2333 12%),
          color-mix(in srgb, var(--fill) 72%, #201a29 28%));
  background-size: 28% 15%, 28% 15%, 100% 100%;
  background-position: 10% 60%, 62% 60%, 0 0;
  background-repeat: no-repeat;
  transform: rotate(var(--head, 0deg)) translateY(4%) scaleY(.9);
}}
.pat-demo .cat-pat ~ .cat-body::after {{ animation-duration: .45s; }}
.pat-demo .cat-pat ~ .cat-body {{ animation: cat-purr .4s ease-in-out infinite;
  animation-play-state: var(--petal-play-state, running); }}
.pat-demo .cat-pat ~ .cat-heart {{ animation: cat-heart 1.15s ease-out infinite;
  animation-play-state: var(--petal-play-state, running); }}
</style></head>
<body>
<div class="scene">

  <div>
    <p class="cap">1 — the sidebar island (250x776), the live colony bake: adopted cats mid-life — walking, sitting, sleeping, climbing, star-drifting; every colour and size drawn once and kept</p>
    <div class="sea"><div class="petal-flock flying" style="--petal-play-state: paused;">{ISLAND}</div></div>
  </div>

  <div>
    <p class="cap">2 — the content panel (1006x800), its own colony (the wider surface carries more cats)</p>
    <div class="sea wide"><div class="petal-flock flying" style="--petal-play-state: paused;">{CONTENT}</div></div>
  </div>

  <div class="row">
    <div>
      <p class="cap">3 — the rain, night storm: the live wind's lean ({WIND:+.1f}px), the thinner v0.9.99 stream</p>
      <div class="sea"><div class="petal-flock flying" style="--petal-play-state: paused;">{RAIN}</div></div>
    </div>
    <div>
      <p class="cap">4 — the snow: denser (1.95x), smaller and paler flakes, every fall and spin its own</p>
      <div class="sea"><div class="petal-flock flying" style="--petal-play-state: paused;">{SNOW}</div></div>
    </div>
  </div>

  <div>
    <p class="cap">5 — the behaviour gallery: one cat per behaviour the seeded run drew — the walkers on all fours, the floaters spread like a star</p>
    <div class="row" style="gap:14px">{GALLERY}</div>
  </div>

  <div>
    <p class="cap">6 — the PAT: the pointer over a head — eyes squint shut, the tail swishes, the purr and the floating heart</p>
    <div class="row" style="gap:14px">{PAT}</div>
  </div>

</div>
</body></html>"""

OUT_HTML.write_text(page, encoding="utf-8")
print(f"wrote {OUT_HTML} ({len(page)} bytes)")
