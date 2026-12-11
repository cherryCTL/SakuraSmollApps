#!/usr/bin/env python3
"""v0.9.66 visual preview — embeds the WHOLE main.css, not extracted rules.

WHOLE-SHEET RULE (the v0.9.64 lesson): the v0.9.64 ocean preview extracted
only the seaweed's own `@keyframes petal-sway` block, so its screenshot
looked perfect while the REAL sheet's old blossom `petal-sway` (later in
the file, winner of the cascade) was shadowing the strand's
bottom-anchored fold — the blade rendered below the seabed and the app
never showed a single seaweed. This builder embeds the entire stylesheet
so a name collision like that can never hide from the preview again.

Scenes:
1. the ocean with the live v0966 spans (real `petal_css` bake, mid-flight
   ages) — the seaweed strands now VISIBLE above the seabed;
2. the v0.9.64/65 BUG reproduced live: the same strand forced back onto
   the shadowed `petal-sway` name falls below the seabed and vanishes —
   the before/after the field report asked about;
3. the Traffic Watch prefixes island heading, RTL Persian AND LTR
   English — the Make prefix button at the FAR END of the row, across
   from the title (the island-heading-actions wrapper).

Playwright MEASURES every claim (blade rects vs the stage, button vs
title vs row end) and the screenshot is the human/VLM check.
"""
import json
import re
from pathlib import Path

ROOT = Path("/home/z/my-project/work")
CSS = (ROOT / "assets/main.css").read_text(encoding="utf-8")
SPANS = json.loads((ROOT / "scripts/preview/v0966_spans.json").read_text())
OUT_HTML = ROOT / "scripts/preview/v0966_preview.html"
OUT_SHOT = Path("/home/z/my-project/download/sakura_v0966_seaweed_and_prefix_button.png")

# The live ocean scene: every span becomes the app's exact DOM — the
# outer .sidebar-petal (petal-fall waypoints, opacity arc) with the inner
# family body span (bubble / fish / seaweed).
SEA = "\n".join(
    '<span class="sidebar-petal" style="{css}"><span class="sidebar-petal-{body}"></span></span>'.format(
        css=span["css"].replace('"', "&quot;"), body=span["body"]
    )
    for span in SPANS
)

# The BUG scene: the tallest seaweed span re-rendered inside a stage that
# forces the OLD (shadowed) animation name back onto the strand. The slim
# stages are 150px tall, so every waypoint's y is re-scaled from the 420px
# bake into the slim coordinate (the root keeps sitting on the rim).
SEAWEED_SPANS = [s for s in SPANS if s["body"] == "seaweed"]
TALLEST = max(SEAWEED_SPANS, key=lambda s: float(s["css"].split("--size:")[1].split("px")[0]))["css"]


def rescale_y(css: str, from_h: float, to_h: float) -> str:
    factor = to_h / from_h

    def repl(m: re.Match) -> str:
        return f"--p{m.group(1)}y:{float(m.group(2)) * factor:.1f}px"

    return re.sub(r"--p(\d+)y:([0-9.]+)px", repl, css)


BUG_CSS = rescale_y(TALLEST, 420.0, 150.0)

CHIPS = """
<div class="prefix-chips">
  <span class="prefix-chip-group"><button class="prefix-chip" type="button">
    <span class="prefix-chip-icon">✿</span><span class="prefix-chip-name">loopback</span></button>
    <button class="prefix-chip-edit" type="button" title="ویرایش">✎</button></span>
  <span class="prefix-chip-group"><button class="prefix-chip" type="button">
    <span class="prefix-chip-icon">⚓</span><span class="prefix-chip-name">browser</span></button>
    <button class="prefix-chip-edit" type="button" title="ویرایش">✎</button></span>
</div>"""

# The prefixes island heading — the app's real markup (Island →
# island-heading → island-title + island-heading-actions → ActionButton).
HEADING = """
<section class="island" style="width: 560px">
  <div class="island-heading">
    <span class="island-title">{title}</span>
    <div class="island-heading-actions">
      <button class="action-button primary" type="button">{button}</button>
    </div>
  </div>
  <div class="island-content">{chips}</div>
</section>"""

# The v0.9.64/65 arrangement for comparison: the BARE button (no
# island-heading-actions wrapper) hugging the title.
HEADING_OLD = """
<section class="island" style="width: 560px">
  <div class="island-heading">
    <span class="island-title">{title}</span>
    <button class="action-button primary" type="button">{button}</button>
  </div>
  <div class="island-content">{chips}</div>
</section>"""

page = f"""<!DOCTYPE html>
<html lang="fa" dir="rtl">
<head><meta charset="utf-8"><title>v0.9.66 — علفِ دریایی + دکمه‌ی روبه‌رو</title>
<style>
/* ═══ THE REAL SHEET, WHOLE — every collision and override live ═══ */
{CSS}
/* ═══ Scene scaffolding — AFTER the sheet so it only ever ADDS ═══ */
:root {{
  --primary: #B48CE8; --secondary: #D5ADE0; --text: #EDE9F6; --text-dim: #B7B1CC;
  --muted: #9D97C5; --border: #574F75; --island: rgba(30,26,45,.85); --hover: rgba(60,52,88,.9);
  --elevated: rgba(38,33,58,.96); --card-shadow: rgba(0,0,0,.38); --canvas: #14111F;
  --button-text: #ffffff; --error: #E96C6C; --ok: #6CCB8D; --warn: #E9C46C;
  --selected: rgba(60,52,88,.9); --input: rgba(24,21,38,.9); --label: #9D97C5;
}}
/* The sheet pins the app frame to 100%/hidden — a full-page screenshot
   needs a scrollable body. */
html, body, #main {{ overflow: visible; height: auto; width: auto; }}
body {{ margin: 0; padding: 26px; background: #14111F; color: var(--text);
  font-family: 'Sakura Custom Font', 'Vazirmatn', sans-serif; }}
@font-face {{ font-family: 'Sakura Custom Font';
  src: url('../../assets/custom_fonts/Vazirmatn-Regular.ttf'); }}
.scene {{ max-width: 1020px; margin: 0 auto; display: flex; flex-direction: column; gap: 26px; }}
.cap {{ color: var(--text-dim); font-size: 10.5px; margin: 0 0 8px; line-height: 1.8; }}
.sea {{ position: relative; height: 420px; width: 940px; max-width: 100%;
  border: 1px solid var(--border); border-radius: 18px;
  background: linear-gradient(180deg, rgba(24,20,40,.9), rgba(15,13,26,.95));
  overflow: hidden; --petal-play-state: paused; }}
/* The v0.9.64/65 bug, reproduced: this stage forces the OLD animation
   name back onto the strand — the shadowed blossom petal-sway wins the
   cascade in the WHOLE sheet, the fold is lost, the blade falls below
   its seabed anchor. */
.sea.v0964-shadowed .sidebar-petal-seaweed {{ animation: petal-sway var(--d) linear both; }}
.sea.slim {{ height: 150px; width: 460px; }}
</style></head>
<body>
<div class="scene">

  <div>
    <p class="cap">۱ — اقیانوسِ زنده با شیطِ کاملِ واقعی (v0.9.66): علفِ دریایی حالا واقعاً ازِ کف بالا می‌آید — تیغه‌ها آویزان ازِ ریشه‌ی خودشان رویِ لبه‌ی پایین، ماهیِ عبوری، ماهیِ کاوشگر وسطِ چرخشِ ۱۸۰ درجه (حالا ۱ از هر ۱۰۰ ماهی)، حباب‌ها</p>
    <div class="sea" id="sea-fixed"><div class="petal-flock flying" style="--petal-play-state: paused;">{SEA}</div></div>
  </div>

  <div>
    <p class="cap">۲ — باگِ v0.9.64/65 بازسازی‌شده: همان تیغه با نامِ سایه‌شده‌ی petal-sway (تعریفِ قدیمیِ شکوفه در شیطِ کامل برنده‌ی cascade می‌شود) — تیغه ازِ لنگرش رو به پایین می‌افتد و زیرِ کف ناپدید می‌شود؛ چپ: باگ، راست: درمان</p>
    <div style="display: flex; gap: 20px; flex-wrap: wrap;">
      <div class="sea v0964-shadowed slim" id="sea-bug">
        <div class="petal-flock flying" style="--petal-play-state: paused;">
          <span class="sidebar-petal" style="{BUG_CSS.replace('"', '&quot;')}"><span class="sidebar-petal-seaweed"></span></span>
        </div>
      </div>
      <div class="sea slim" id="sea-cured">
        <div class="petal-flock flying" style="--petal-play-state: paused;">
          <span class="sidebar-petal" style="{BUG_CSS.replace('"', '&quot;')}"><span class="sidebar-petal-seaweed"></span></span>
        </div>
      </div>
    </div>
  </div>

  <div>
    <p class="cap">۳ — جزیره‌ی پیشوندها (RTL، فارسی): دکمه‌ی «ساخت پیشوند» حالا درِ انتهایِ مقابلِ ردیفِ عنوان نشسته — روبه‌رویِ «پیشوندها»</p>
    {HEADING.format(title="پیشوندها", button="ساخت پیشوند", chips=CHIPS)}
  </div>

  <div dir="ltr" style="text-align: left;">
    <p class="cap">4 — the same island, LTR (English): the Make prefix button across from the "Prefixes" title at the far end of the heading row</p>
    {HEADING.format(title="Prefixes", button="Make prefix", chips=CHIPS)}
  </div>

  <div>
    <p class="cap">۵ — برایِ مقایسه: چیدمانِ قدیمی (v0.9.56–0.9.65) — دکمه‌ی لخت چسبیده به متنِ عنوان (سمتِ راستِ نوشته)، نه روبه‌رویش</p>
    {HEADING_OLD.format(title="پیشوندها", button="ساخت پیشوند", chips=CHIPS)}
  </div>

</div>
</body></html>"""

OUT_HTML.write_text(page, encoding="utf-8")
print(f"wrote {OUT_HTML} ({len(page)} bytes)")

from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch()
    pg = browser.new_page(viewport={"width": 1080, "height": 1500}, device_scale_factor=2)
    pg.goto(f"file://{OUT_HTML}")
    pg.wait_for_timeout(600)

    measured = pg.evaluate(
        """() => {
      const stage = (sea) => {
        const sr = sea.getBoundingClientRect();
        return [...sea.querySelectorAll('.sidebar-petal-seaweed')].map(el => {
          const r = el.getBoundingClientRect();
          return {
            top: +(r.top - sr.top).toFixed(1),
            bottom: +(r.bottom - sr.bottom).toFixed(1),
            height: +r.height.toFixed(1),
          };
        });
      };
      const headings = [...document.querySelectorAll('.island-heading')].map(h => {
        const row = h.getBoundingClientRect();
        const title = h.querySelector('.island-title').getBoundingClientRect();
        const btn = h.querySelector('.action-button').getBoundingClientRect();
        return {
          // The visual gap ACROSS the row: the positive of the two
          // between-gaps (title→button one way, button→title the other).
          gapAcross: +Math.max(btn.left - title.right, title.left - btn.right).toFixed(1),
          btnFromRowStart: +(btn.left - row.left).toFixed(1),
          btnFromRowEnd: +(row.right - btn.right).toFixed(1),
          rowWidth: +row.width.toFixed(1),
        };
      });
      return {
        fixed: stage(document.querySelector('#sea-fixed')),
        bug: stage(document.querySelector('#sea-bug')),
        cured: stage(document.querySelector('#sea-cured')),
        headings,
      };
    }"""
    )
    print(json.dumps(measured, indent=2))

    # ── The measurement contract ────────────────────────────────────
    # All rect values are relative to the STAGE's top-left; the stages are
    # 420px (ocean) and 150px (before/after) tall.
    fixed, bug, cured = measured["fixed"], measured["bug"], measured["cured"]
    assert len(fixed) >= 2, "the scene must carry at least two strands"
    for blade in fixed:
        assert blade["height"] > 25, f"a strand is degenerate: {blade}"
        # The blade hangs ABOVE its seabed anchor: its bottom sits AT the
        # rim (0 ± the 1–4px root offset and the rotation lean) and its
        # top reaches up into the visible frame (a 34–88px blade ends
        # well above 385).
        assert blade["bottom"] <= 2.0, f"a strand sank below the seabed: {blade}"
        assert blade["top"] < 385.0, f"a strand never left the rim: {blade}"
    assert len(bug) == 1 and len(cured) == 1, "the before/after stages"
    # The v0.9.64/65 BUG: the shadowed keyframes lose the bottom-anchored
    # fold, so the blade's box starts AT/BELOW the rim and extends past
    # the stage's bottom edge — fully clipped, invisible (the slim stage
    # is 150px tall; bottom is reported relative to that edge).
    assert bug[0]["top"] >= 148.0, f"the v0964 bug strand is not below the rim: {bug}"
    assert bug[0]["bottom"] > 50.0, f"the bug blade is not clipped away: {bug}"
    # The CURE: the same span, its own keyframes — the blade hangs above
    # the rim like the ocean scene's strands.
    assert cured[0]["bottom"] <= 2.0, f"the cured strand sank: {cured}"
    assert cured[0]["top"] < 120.0, f"the cured strand never left the rim: {cured}"
    assert bug[0]["top"] - cured[0]["top"] > 55.0, "the before/after must differ"

    rtl, ltr, old = measured["headings"]
    # RTL: the title hugs the row's start (right); the button sits at the
    # FAR END (left) — a wide gap between them.
    assert rtl["btnFromRowStart"] < 60, f"RTL button not at the far end: {rtl}"
    assert rtl["gapAcross"] > 200, f"RTL button still hugs the title: {rtl}"
    # LTR: the button sits at the row's right end, far from the title.
    assert ltr["btnFromRowEnd"] < 60, f"LTR button not at the far end: {ltr}"
    assert ltr["gapAcross"] > 200, f"LTR button still hugs the title: {ltr}"
    # The OLD arrangement: the bare button hugged the title — the small
    # gap the field report called out ("it sits on its right side").
    assert abs(old["gapAcross"]) < 30, f"the old arrangement must hug: {old}"

    full = pg.screenshot(full_page=True)
    OUT_SHOT.write_bytes(full)
    browser.close()

print(f"wrote {OUT_SHOT} ({OUT_SHOT.stat().st_size} bytes)")
print("ALL MEASUREMENTS PASSED")
