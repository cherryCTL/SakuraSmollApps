#!/usr/bin/env python3
"""v0.9.98 visual preview — the CATS family.

WHOLE-SHEET RULE (the v0.9.64 lesson): embeds the entire main.css so any
cascade collision can never hide from the preview.

Scenes:
1. the sidebar island stage (250x776) with the live island bake — nine
   cats mid-flight, paused;
2. the content panel stage (1006x800) with its own stream — eight cats;
3. a size ladder of the silhouette alone (13px..23px, the spawn window)
   to inspect the body/head/tail shape up close, dark AND light fill.
"""
import json
from pathlib import Path

ROOT = Path("/home/z/my-project/work")
CSS = (ROOT / "assets/main.css").read_text(encoding="utf-8")
SPANS = json.loads((ROOT / "scripts/preview/v0998_cats_spans.json").read_text())
OUT_HTML = ROOT / "scripts/preview/v0998_cats_preview.html"
OUT_SHOT = Path("/home/z/my-project/download/sakura_v0998_cats_family.png")


def flock(spans: list) -> str:
    return "\n".join(
        '<span class="sidebar-petal" style="{css}"><span class="sidebar-petal-cat"></span></span>'.format(
            css=span["css"].replace('"', "&quot;")
        )
        for span in spans
    )


ISLAND = flock(SPANS["island"])
CONTENT = flock(SPANS["content"])

# The size ladder: static bodies at the spawn window's own sizes, both
# appearances of the tint (the theme's fill and a lighter one).
LADDER = "\n".join(
    f'<div class="ladder-cell"><div class="ladder-stage" style="--size:{size}px;'
    f'--fill:{fill}"><span class="sidebar-petal-cat"></span></div>'
    f'<span class="ladder-cap">{size}px</span></div>'
    for size in (15.5, 18, 21, 24)
    for fill in ("#B48CE8", "#D5ADE0")
)

page = f"""<!DOCTYPE html>
<html lang="en" dir="ltr">
<head><meta charset="utf-8"><title>v0.9.98 — the cats family</title>
<style>
/* ═══ THE REAL SHEET, WHOLE — every collision and override live ═══ */
{CSS}
/* ═══ Scene scaffolding — AFTER the sheet so it only ever ADDS ═══ */
:root {{
  --primary: #B48CE8; --secondary: #D5ADE0; --text: #EDE9F6; --text-dim: #B7B1CC;
  --muted: #9D97C5; --border: #574F75; --island: rgba(30,26,45,.85);
  --canvas: #14111F;
}}
html, body, #main {{ overflow: visible; height: auto; width: auto; }}
body {{ margin: 0; padding: 26px; background: #14111F; color: var(--text);
  font-family: 'Vazirmatn', sans-serif; }}
.scene {{ display: flex; flex-direction: column; gap: 26px; align-items: flex-start; }}
.cap {{ color: var(--text-dim); font-size: 10.5px; margin: 0 0 8px; line-height: 1.8; }}
.sea {{ position: relative; height: 776px; width: 250px;
  border: 1px solid var(--border); border-radius: 18px;
  background: linear-gradient(180deg, rgba(24,20,40,.9), rgba(15,13,26,.95));
  overflow: hidden; --petal-play-state: paused; }}
.sea.wide {{ height: 800px; width: 1006px; }}
.row {{ display: flex; gap: 26px; align-items: flex-start; flex-wrap: wrap; }}
.ladder {{ display: flex; gap: 14px; flex-wrap: wrap; }}
.ladder-cell {{ display: flex; flex-direction: column; align-items: center; gap: 6px; }}
.ladder-stage {{ position: relative; width: 84px; height: 84px; display: flex;
  align-items: center; justify-content: center;
  background: rgba(24,20,40,.9); border: 1px solid var(--border); border-radius: 10px;
  --petal-play-state: paused; }}
/* The sheet pins the body to absolute top-left (the flight anchor's own
   rule) — inside a plain tile that parks it in the corner and the head
   pokes above the rim. The ladder wants the whole silhouette centred:
   relative + auto offsets, nothing else changes. */
.ladder-stage .sidebar-petal-cat {{ position: relative; left: auto; top: auto; }}
.ladder-cap {{ color: var(--text-dim); font-size: 10px; }}
</style></head>
<body>
<div class="scene">

  <div>
    <p class="cap">1 — the sidebar island (250x776), the live bake: nine lazy cats mid-flight, paused — sparse company, upright wobbles, the tail flick</p>
    <div class="sea"><div class="petal-flock flying" style="--petal-play-state: paused;">{ISLAND}</div></div>
  </div>

  <div>
    <p class="cap">2 — the content panel (1006x800), its own stream: eight cats across the wide surface</p>
    <div class="sea wide"><div class="petal-flock flying" style="--petal-play-state: paused;">{CONTENT}</div></div>
  </div>

  <div>
    <p class="cap">3 — the silhouette up close: the spawn window's own sizes (15.5px..24px), both theme tints — body blob, eared head, curled tail</p>
    <div class="ladder">{LADDER}</div>
  </div>

</div>
</body></html>"""

OUT_HTML.write_text(page, encoding="utf-8")
print(f"wrote {OUT_HTML} ({len(page)} bytes)")
