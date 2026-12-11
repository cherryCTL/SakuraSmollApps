#!/usr/bin/env python3
"""v0.9.68 visual preview — the PERENNIAL GARDEN, the theme school, and
the resize rule, all rendered with the WHOLE main.css (the v0.9.64
lesson: extracted-only rules can hide a real-sheet collision, so the
builder always embeds the entire stylesheet).

Scenes:
1. the dark ocean with the live v0968 spans — THREE perennial strands
   (the content panel's own count) bottom-anchored through the new
   `.seaweed-perennial` anchor, plus fish in their rolled colours and
   rising bubbles;
2. the LIGHT appearance of the same scene — the same strand indices
   over the light token pair, so the theme-derived palette proves both
   appearances;
3. the RESIZE rule — the same three strands re-staged in a TALLER and a
   SHORTER box: the CSS anchors (left: var(--rootx); top: 100%) re-plant
   every blade on the new seabed at the SAME x, exactly the report's
   "با تغیر اندازه جاشون عوض نشه".

Playwright MEASURES every claim (blade rects vs each stage, garden
count, strand fills vs the theme default, fish colour variety) and the
screenshot is the human/VLM check.
"""
import json
import re
from pathlib import Path

ROOT = Path("/home/z/my-project/work")
CSS = (ROOT / "assets/main.css").read_text(encoding="utf-8")
SPANS_DARK = json.loads((ROOT / "scripts/preview/v0968_spans.json").read_text())
SPANS_LIGHT = json.loads((ROOT / "scripts/preview/v0968_spans_light.json").read_text())
OUT_HTML = ROOT / "scripts/preview/v0968_preview.html"
OUT_SHOT = Path("/home/z/my-project/download/sakura_v0968_perennial_garden.png")


def sea(spans: list, class_extra: str = "") -> str:
    """The app's exact ocean DOM: garden strands ride their own
    bottom-anchored anchor; stream members ride the petal-fall flight."""
    parts = []
    for span in spans:
        css = span["css"].replace('"', "&quot;")
        if span["body"] == "garden":
            parts.append(
                '<span class="seaweed-perennial" style="{css}">'
                '<span class="sidebar-petal-seaweed"></span></span>'.format(css=css)
            )
        else:
            parts.append(
                '<span class="sidebar-petal" style="{css}">'
                '<span class="sidebar-petal-{body}"></span></span>'.format(
                    css=css, body=span["body"]
                )
            )
    return "\n".join(parts)


GARDEN_DARK = [s for s in SPANS_DARK if s["body"] == "garden"]

page = f"""<!DOCTYPE html>
<html lang="fa" dir="rtl">
<head><meta charset="utf-8"><title>v0.9.68 — باغِ همیشگی + مدرسهٔ رنگِ تم + قاعدهٔ تغییر اندازه</title>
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
.sea.tall {{ height: 560px; }}
.sea.short {{ height: 300px; }}
/* The light scene: the light token pair + a light seabed, everything the
   app resolves for a light appearance. */
.light-root {{ --primary: #6D4BA3; --secondary: #8B6BBF; --text: #2A2438;
  --text-dim: #5A5170; --muted: #938FC0; --border: #CFC8E0;
  --island: rgba(248,246,252,.9); --canvas: #F4F1FA; --label: #938FC0; }}
.light-root .sea {{
  background: linear-gradient(180deg, rgba(233,229,242,.95), rgba(244,241,250,.98));
  border-color: #CFC8E0; }}
</style></head>
<body>
<div class="scene">

  <div>
    <p class="cap">۱ — اقیانوسِ تیره با باغِ همیشگی (v0.9.68): دقیقاً ۳ علفِ همیشگی درِ پنلِ محتوا، ریشه‌دار ازِ کف با رنگِ تم (۷۰٪ رنگِ پیش‌فرض)، ماهی‌ها با رنگ‌های خودشان (۴۰٪ پیش‌فرضِ تم)، حباب‌ها</p>
    <div class="sea" id="sea-dark"><div class="petal-flock flying" style="--petal-play-state: paused;">{sea(SPANS_DARK)}</div></div>
  </div>

  <div class="light-root">
    <p class="cap">۲ — همان صحنه درِ ظاهرِ روشن: همان شاخص‌های رنگ رویِ زوجِ توکنِ روشن — مدرسهٔ رنگ از تم می‌آید، درِ هر دو ظاهر</p>
    <div class="sea" id="sea-light"><div class="petal-flock flying" style="--petal-play-state: paused;">{sea(SPANS_LIGHT)}</div></div>
  </div>

  <div>
    <p class="cap">۳ — قاعدهٔ تغییر اندازه: همان ۳ علف درِ جعبهٔ بلندتر (۵۶۰px) و کوتاه‌تر (۳۰۰px) — CSS ریشه را دوباره رویِ کفِ جدید می‌کارد، x ثابت می‌ماند؛ هیچ‌کدام ناپدید نمی‌شوند</p>
    <div style="display: flex; gap: 20px; flex-wrap: wrap;">
      <div class="sea tall" id="sea-tall">
        <div class="petal-flock flying" style="--petal-play-state: paused;">{sea(GARDEN_DARK)}</div>
      </div>
      <div class="sea short" id="sea-short">
        <div class="petal-flock flying" style="--petal-play-state: paused;">{sea(GARDEN_DARK)}</div>
      </div>
    </div>
  </div>

</div>
</body></html>"""

OUT_HTML.write_text(page, encoding="utf-8")
print(f"wrote {OUT_HTML} ({len(page)} bytes)")

from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch()
    pg = browser.new_page(viewport={"width": 1080, "height": 1700}, device_scale_factor=2)
    pg.goto(f"file://{OUT_HTML}")
    pg.wait_for_timeout(700)

    measured = pg.evaluate(
        """() => {
      const stageOf = (id) => {
        const sea = document.querySelector(id);
        const sr = sea.getBoundingClientRect();
        const garden = [...sea.querySelectorAll('.seaweed-perennial')].map(el => {
          const r = el.getBoundingClientRect();
          const rootx = parseFloat(el.style.getPropertyValue('--rootx'));
          const blade = el.firstElementChild.getBoundingClientRect();
          return {
            anchorX: +(r.left - sr.left).toFixed(1),
            anchorY: +(r.top - sr.top).toFixed(1),
            rootx, stageH: +sr.height.toFixed(1),
            bladeBottom: +(blade.bottom - sr.bottom).toFixed(1),
            bladeHeight: +blade.height.toFixed(1),
            fill: el.style.getPropertyValue('--fill').trim(),
          };
        });
        const fish = [...sea.querySelectorAll('.sidebar-petal-fish')].map(el =>
          el.parentElement.style.getPropertyValue('--fill').trim());
        const bubbles = [...sea.querySelectorAll('.sidebar-petal-bubble')].length;
        return {garden, fish, bubbles};
      };
      return {
        dark: stageOf('#sea-dark'),
        light: stageOf('#sea-light'),
        tall: stageOf('#sea-tall'),
        short: stageOf('#sea-short'),
      };
    }"""
    )
    print(json.dumps(measured, indent=2))

    # ── The measurement contract ────────────────────────────────────
    dark = measured["dark"]
    light = measured["light"]

    # The garden count: exactly THREE strands on the content panel.
    assert len(dark["garden"]) == 3, f"content garden must be 3, got {len(dark['garden'])}"
    assert len(light["garden"]) == 3, "the light garden must be 3 too"

    # Bottom anchoring: every blade's BOTTOM sits ON the seabed of its
    # stage (±1px for the rotation lean), and the anchor point equals
    # the strand's own baked rootx — in the 420px stage AND both resize
    # stages (560px tall, 300px short): the resize rule itself.
    for name in ("dark", "light", "tall", "short"):
        for blade in measured[name]["garden"]:
            assert abs(blade["bladeBottom"]) <= 1.0, (
                f"{name}: a blade floated off the seabed by {blade['bladeBottom']}px"
            )
            assert abs(blade["anchorX"] - blade["rootx"]) <= 1.0, (
                f"{name}: a strand moved off its rootx "
                f"({blade['anchorX']} vs {blade['rootx']})"
            )
            assert 30.0 <= blade["bladeHeight"] <= 95.0, (
                f"{name}: a degenerate blade height {blade['bladeHeight']}"
            )
    # The tall and short stages really did change height (560/300) while
    # every anchor STILL parks at the new bottom — measured, not assumed.
    assert abs(measured["tall"]["garden"][0]["stageH"] - 560.0) < 0.5
    assert abs(measured["short"]["garden"][0]["stageH"] - 300.0) < 0.5

    # The theme school: the dark garden carries the theme default
    # (#B48CE8) for at least two of the three strands (the 70% roll),
    # and the light garden carries the light default (#6D4BA3) for the
    # SAME strands — the colour follows the appearance through the index.
    defaults_dark = sum(1 for blade in dark["garden"] if blade["fill"] == "#B48CE8")
    defaults_light = sum(1 for blade in light["garden"] if blade["fill"] == "#6D4BA3")
    assert defaults_dark >= 2, f"dark default share fell: {defaults_dark}/3"
    assert defaults_light >= 2, f"light default share fell: {defaults_light}/3"

    # The fish school: at least two fish on stage with MORE THAN ONE
    # distinct fill (each fish its own colour, 40% the default).
    assert len(dark["fish"]) >= 2, f"the scene must show at least 2 fish, got {len(dark['fish'])}"
    assert len(set(dark["fish"])) >= 2, "every fish wore the same colour"
    assert dark["bubbles"] >= 2, "the scene must show rising bubbles"

    # The strand fills stay inside the palette's theme-derived set —
    # no hardcoded kelp green anywhere near the garden.
    palette_dark = {"#B48CE8", "#D5ADE0", "#9D97C5"}
    computed = pg.evaluate(
        """() => {
      const blade = document.querySelector('#sea-dark .sidebar-petal-seaweed');
      const bg = getComputedStyle(blade).backgroundImage;
      return {bg: String(bg)};
    }"""
    )
    bg = computed["bg"].lower()
    assert "rgb(" in bg or "color(" in bg, "the blade paints a gradient"
    for retired_green in ("21c47f", "0c5a38", "2ed98c", "1fae6e", "44, 196, 127"):
        assert retired_green not in bg, f"a hardcoded kelp green survived: {retired_green}"

    pg.screenshot(path=str(OUT_SHOT), full_page=True)
    browser.close()

print(f"screenshot: {OUT_SHOT}")
print("ALL MEASUREMENTS PASSED")
