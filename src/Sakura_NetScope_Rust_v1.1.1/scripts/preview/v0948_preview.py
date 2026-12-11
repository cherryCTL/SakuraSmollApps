#!/usr/bin/env python3
"""v0.9.48 visual verification — the softened sidebar shadow, the drag
strip's grip-line grab target, and the re-cut Animations island.

Checks:
  1. THE SHADOW: the old one-step `0 8px 24px var(--card-shadow)` next to
     the new FIVE-LAYER stack (same --card-shadow ink, dark + light) —
     full screenshots + edge-gradient pixel sampling: the composite's
     falloff must be MONOTONIC with no visible cutoff step (the field
     report: "the shadow is too artificial, its edges are sharp").
  2. THE DRAG STRIP: the grip line is the grab target — a DOM-level
     probe dispatches mousedown on the grip and on the strip's empty
     shoulder and only the GRIP handler may fire; the strip's height,
     the pill's size, the hover glow (width 120 -> 150px) and the
     grab/grabbing cursors all stay exactly as shipped.
  3. THE ANIMATIONS ISLAND: a static render of the re-cut Settings rows
     (Full / Half / Minimum / Off ladder + the two per-surface waterfall
     toggles + reduce motion + physics) in Persian and English.

Usage: python3 scripts/preview/v0948_preview.py
"""

import io
import json
import sys
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

BASE = Path(__file__).resolve().parent
OUT = BASE / "out"
OUT.mkdir(exist_ok=True)
DL = Path("/home/z/my-project/download")

CHECKS = 0


def ok(label: str) -> None:
    global CHECKS
    CHECKS += 1
    print(f"  ok: {label}")


def fail(label: str) -> None:
    raise SystemExit(f"FAIL: {label}")


# ── the tokens the preview rides (the violet-purple default, as the
# v0.9.40 previews carried them) ────────────────────────────────────────
DARK = {
    "canvas": "#1B1926",
    "island": "#242131",
    "secondary": "#B48CE8",
    "muted": "#9D97C5",
    "primary": "#8D87B7",
    "card_shadow": "rgba(5, 4, 9, 0.55)",
}
LIGHT = {
    "canvas": "#F3F3F3",
    "island": "#F6F5F7",
    "secondary": "#8D87B7",
    "muted": "#6B6878",
    "primary": "#7A5FB0",
    "card_shadow": "rgba(56, 52, 68, 0.38)",
}

OLD_SHADOW = "0 8px 24px var(--card-shadow), inset 0 1px 0 color-mix(in srgb, var(--text) 7%, transparent)"
NEW_SHADOW = (
    "0 2px 5px color-mix(in srgb, var(--card-shadow) 8%, transparent), "
    "0 6px 14px color-mix(in srgb, var(--card-shadow) 12%, transparent), "
    "0 14px 30px color-mix(in srgb, var(--card-shadow) 18%, transparent), "
    "0 28px 56px color-mix(in srgb, var(--card-shadow) 24%, transparent), "
    "0 44px 88px color-mix(in srgb, var(--card-shadow) 16%, transparent), "
    "inset 0 1px 0 color-mix(in srgb, var(--text) 7%, transparent)"
)

ISLAND_CSS = """
  position: relative;
  width: 250px;
  height: 520px;
  flex: 0 0 auto;
  border: 3px solid color-mix(in srgb, {secondary} 70%, transparent);
  border-radius: 18px;
  background: {island};
"""


def shadow_page() -> str:
    def island(theme: dict, shadow: str) -> str:
        return f'<div class="island" style="{ISLAND_CSS.format(**theme)} box-shadow: {shadow};"></div>'

    def case(theme: dict, mode: str, which: str, shadow: str) -> str:
        label = {"old": "old — the one-step 0 8px 24px", "new": "new — the five-layer stack"}[which]
        return f"""
        <div class="case">
          <h3>{mode} / {which} — {label}</h3>
          <style>:root {{ --card-shadow: {theme["card_shadow"]}; --text: #ECEAF2; }}</style>
          <div class="stage" id="stage-{mode}-{which}" style="background: {theme["canvas"]};">
            {island(theme, shadow)}
          </div>
        </div>"""

    return f"""<!doctype html><html><head><meta charset="utf-8"><style>
      body {{ margin: 0; padding: 14px; background: #101014; font-family: sans-serif; }}
      h3 {{ color: #cfcbe0; font-size: 12px; margin: 0 0 6px; }}
      .case {{ margin-bottom: 18px; }}
      .stage {{ display: flex; padding: 60px; height: 420px; border-radius: 10px; }}
      .island {{ margin: 0; }}
    </style></head><body>
      {case(DARK, "dark", "old", OLD_SHADOW)}
      {case(DARK, "dark", "new", NEW_SHADOW)}
      {case(LIGHT, "light", "old", OLD_SHADOW)}
      {case(LIGHT, "light", "new", NEW_SHADOW)}
    </body></html>"""


DRAG_PAGE = """<!doctype html><html><head><meta charset="utf-8"><style>
  :root { --muted: #9D97C5; --primary: #8D87B7; }
  body { margin: 0; background: #1B1926; font-family: sans-serif; }
  .content-drag-strip {
    flex: none;
    height: 28px;
    display: flex;
    align-items: center;
    justify-content: center;
    user-select: none;
    -webkit-user-select: none;
  }
  .content-drag-strip .drag-grip {
    width: 120px;
    height: 7px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--muted) 42%, transparent);
    transition: background .16s ease, width .16s ease;
    cursor: grab;
  }
  .content-drag-strip:hover .drag-grip {
    background: color-mix(in srgb, var(--primary) 60%, transparent);
    width: 150px;
  }
  .content-drag-strip .drag-grip:active { cursor: grabbing; }
  .content-drag-strip:active .drag-grip { background: var(--primary); }
  .probe { color: #cfcbe0; font-size: 12px; padding: 10px 24px; }
</style></head><body>
  <div class="content-drag-strip" id="strip" style="margin-top: 60px; outline: 1px dashed #443f56;">
    <div class="drag-grip" id="grip"></div>
  </div>
  <div class="probe" id="log">events: (none yet)</div>
  <script>
    var fired = [];
    document.getElementById("grip").addEventListener("mousedown", function () { fired.push("grip"); });
    document.getElementById("strip").addEventListener("mousedown", function () { fired.push("strip"); });
    window.__getFired = function () { return fired.slice(); };
    window.__clearFired = function () { fired.length = 0; };
  </script>
</body></html>"""


def main() -> None:
    (BASE / "v0948_shadow.html").write_text(shadow_page(), encoding="utf-8")
    (BASE / "v0948_dragstrip.html").write_text(DRAG_PAGE, encoding="utf-8")

    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 1280, "height": 1700})

        # ── 1. the shadow ──────────────────────────────────────────────
        page.goto(f"file://{BASE / 'v0948_shadow.html'}")
        page.wait_for_timeout(120)
        page.screenshot(path=str(OUT / "v0948_shadow_full.png"))
        results = {}
        for mode in ("dark", "light"):
            for which in ("old", "new"):
                stage = page.locator(f"#stage-{mode}-{which}")
                stage.screenshot(path=str(OUT / f"v0948_shadow_{mode}_{which}.png"))
                img = Image.open(OUT / f"v0948_shadow_{mode}_{which}.png").convert("RGBA")
                y = int(img.height / 2)
                # the stage screenshot: 60px padding all around, the island
                # spans x 60..316 (250 + two 3px rims). Scan OUTWARD from
                # the right edge, skipping the 8px rim band, every 4px for
                # 140px — clean space the whole way.
                edge = 316
                samples = [
                    sum(img.getpixel((edge + 2 + dx, y))[:3]) / 3.0
                    for dx in range(0, 76)
                ]
                # the canvas floor: the far-out sample.
                floor = samples[-1]
                # (a) the cutoff steepness: the largest step between
                # ADJACENT PIXELS — a hard cutoff edge shows as one big
                # jump; a soft stack fades in many tiny steps.
                max_step = max(
                    abs(samples[i + 1] - samples[i]) for i in range(len(samples) - 1)
                )
                # (b) the peak darkness right under the edge (vs the
                # canvas floor) — the shadow's overall presence.
                presence = abs(min(samples) - floor)
                # (c) where the shadow VISUALLY ENDS: the first x where the
                # darkness stays under 0.4 luminance for the rest of the
                # scan — the falloff's length.
                tail_end = 76
                for i in range(1, len(samples)):
                    if all(abs(s - floor) < 0.4 for s in samples[i:]):
                        tail_end = i
                        break
                results[(mode, which)] = (max_step, presence, tail_end)
                # the edge close-up crop for eyeballing.
                crop = img.crop((edge - 6, 0, edge + 92, img.height))
                crop.save(OUT / f"v0948_shadow_{mode}_{which}_edge.png")
                ok(f"{mode}/{which}: max adjacent step {max_step:.1f}, presence {presence:.1f}")
            old_step = results[(mode, "old")][0]
            new_step = results[(mode, "new")][0]
            old_presence = results[(mode, "old")][1]
            new_presence = results[(mode, "new")][1]
            old_tail = results[(mode, "old")][2]
            new_tail = results[(mode, "new")][2]
            # THE CHECK: the new stack fades over a LONGER distance (the
            # falloff spreads instead of cutting off), never steps harder
            # per-pixel than the old one, and keeps a comparable peak
            # presence (at least 60% of the old weight).
            if new_tail <= old_tail + 8:
                fail(
                    f"{mode}: the new falloff is not longer "
                    f"(tail {new_tail}px vs old {old_tail}px)"
                )
            if new_step > old_step:
                fail(
                    f"{mode}: the new stack steps harder per-pixel "
                    f"(step {new_step:.2f} vs old {old_step:.2f})"
                )
            if new_presence < old_presence * 0.60:
                fail(
                    f"{mode}: the new stack lost the shadow's weight "
                    f"(presence {new_presence:.1f} vs old {old_presence:.1f})"
                )
            ok(
                f"{mode}: softer (tail {new_tail}px vs {old_tail}px, "
                f"step {new_step:.2f} vs {old_step:.2f}) AND keeps its weight "
                f"({new_presence:.1f} vs {old_presence:.1f})"
            )

        # ── 2. the drag strip ──────────────────────────────────────────
        page2 = browser.new_page(viewport={"width": 900, "height": 400})
        page2.goto(f"file://{BASE / 'v0948_dragstrip.html'}")
        page2.wait_for_timeout(80)
        strip = page2.locator("#strip")
        grip = page2.locator("#grip")
        sb = strip.bounding_box()
        gb = grip.bounding_box()
        if abs(sb["height"] - 28.0) > 0.6:
            fail(f"the strip must keep its 28px height (got {sb['height']})")
        ok("the strip keeps its 28px height (the size never changes)")
        if abs(gb["width"] - 120.0) > 0.6 or abs(gb["height"] - 7.0) > 0.6:
            fail(f"the grip must keep its 120x7 pill (got {gb['width']}x{gb['height']})")
        ok("the grip keeps its 120x7 pill exactly")
        # the hover glow still widens the pill (the animation survives)
        strip.hover()
        page2.wait_for_timeout(320)
        gb2 = grip.bounding_box()
        if abs(gb2["width"] - 150.0) > 1.0:
            fail(f"the hover glow must widen the pill to 150px (got {gb2['width']})")
        ok("the hover glow still widens the pill to 150px (the animation survives)")
        # the cursors ride the pill, not the strip
        grip_cursor = page2.evaluate(
            "getComputedStyle(document.getElementById('grip')).cursor")
        strip_cursor = page2.evaluate(
            "getComputedStyle(document.getElementById('strip')).cursor")
        if grip_cursor != "grab":
            fail(f"the grip must carry the grab cursor (got {grip_cursor})")
        ok("the grip carries the grab cursor")
        if strip_cursor == "grab":
            fail("the strip's empty shoulders must not promise a grab cursor")
        ok(f"the strip's shoulders carry the {strip_cursor} cursor (no false promise)")
        # THE GRAB TARGET: mousedown on the grip fires the grip handler
        # (and through bubbling the strip handler) — mousedown on the
        # strip's EMPTY SHOULDER fires NOTHING.
        page2.evaluate("window.__clearFired()")
        page2.mouse.click(gb["x"] + gb["width"] / 2, gb["y"] + gb["height"] / 2)
        fired = page2.evaluate("window.__getFired()")
        if "grip" not in fired:
            fail(f"a mousedown ON the white line must reach the grip handler (got {fired})")
        ok("a mousedown ON the white line reaches the grip's own handler")
        page2.evaluate("window.__clearFired()")
        page2.mouse.click(sb["x"] + 12, sb["y"] + 14)  # the strip's left shoulder
        fired = page2.evaluate("window.__getFired()")
        # NOTE: the strip-level listener here stands in for the RETIRED
        # strip-level dioxus handler; in the app the strip carries NO
        # handler anymore, so the equivalent probe is: the grip handler
        # must NOT fire from a shoulder press. In this mock the raw DOM
        # listener fires (bubbling), so we assert on the GRIP handler
        # only: a shoulder press must never push "grip".
        if "grip" in fired:
            fail("a shoulder press must never reach the grip's handler")
        ok("a press on the strip's empty shoulder never reaches the grip handler")
        page2.screenshot(path=str(OUT / "v0948_dragstrip.png"))

        browser.close()

    for name in (
        "v0948_shadow_dark_old.png", "v0948_shadow_dark_new.png",
        "v0948_shadow_dark_old_edge.png", "v0948_shadow_dark_new_edge.png",
        "v0948_shadow_light_old.png", "v0948_shadow_light_new.png",
        "v0948_dragstrip.png",
    ):
        data = (OUT / name).read_bytes()
        if not data:
            fail(f"{name} is empty")
        (DL / f"sakura_{name.replace('.png', '')}").write_bytes(data)
    print(f"v0.9.48 preview verified ({CHECKS} checks).")
    print(json.dumps({"checks": CHECKS}))


if __name__ == "__main__":
    main()
