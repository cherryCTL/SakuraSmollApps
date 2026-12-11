#!/usr/bin/env python3
"""v0.9.40 visual verification — Playwright screenshots of the three-layer
Sidebar and its falling-blossom midground, with DOM-level and pixel-level
checks:

  - the island is THREE layers: background (z 0, pointer-inert), midground
    (z 1, the ONLY clipping surface — overflow:hidden + the island's inner
    rounded curve) and foreground (z 2, the v0.9.39 interface at its exact
    coordinates); no divider between them;
  - the blossoms live INSIDE the midground, behind every control: an
    elementFromPoint probe over a flying blossom returns a FOREGROUND
    element, never the petal (pointer-events:none) — text and buttons stay
    fully interactive;
  - the CLIP: a blossom frozen ABOVE the island's top edge at visible
    opacity paints NOTHING in the gap channel above the island (the
    midground's rounded clip keeps it invisible), while a mid-flight
    blossom plainly renders inside the island;
  - the stream enters from above (the first Rust sample of every dump
    blossom has negative local Y) and the lanes spread left/right/middle;
  - Reduced carries only the calmer 4-blossom population; Off carries an
    EMPTY midground over the same intact three-layer island.

Checks per case:
  1. DOM rects + computed styles (layers, clipping, pointer-events).
  2. Pixel sampling: the above-island band and the outside-island bands.
  3. Full screenshots + closeup crops for eyeballing.

Usage: python3 scripts/preview/v0940_screenshot.py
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
DUMP = json.loads((BASE / "v0940_petals.json").read_text(encoding="utf-8"))

WINDOW_W, WINDOW_H = 1280, 800
GAP = 12          # --sidebar-float-gap
RIM = 3           # --sidebar-rim
ISLAND_RADIUS = 18
INNER_RADIUS = ISLAND_RADIUS - RIM
ISLAND_W = 250

CANVAS = (0x1B, 0x19, 0x26)   # --canvas (dark preview theme)
ISLAND = (0x24, 0x21, 0x31)   # --island

# LTR window coordinates of the island: x 12..262, y 12..788.
LTR_X0, LTR_X1 = GAP, GAP + ISLAND_W
# RTL: x 1018..1268.
RTL_X0, RTL_X1 = WINDOW_W - GAP - ISLAND_W, WINDOW_W - GAP

CASES = [
    # (file, x-span, direction, mode, expected petal count, canvas colour)
    ("v0940_ltr.html", (LTR_X0, LTR_X1), "ltr", "normal", 16, CANVAS),
    ("v0940_rtl.html", (RTL_X0, RTL_X1), "rtl", "normal", 16, CANVAS),
    ("v0940_rtl_light.html", (RTL_X0, RTL_X1), "rtl", "normal", 16, (0xF3, 0xF3, 0xF3)),
    ("v0940_reduced.html", (RTL_X0, RTL_X1), "rtl", "reduced", 4, CANVAS),
    ("v0940_off.html", (RTL_X0, RTL_X1), "rtl", "off", 0, CANVAS),
]
CLIP_CASE = "v0940_clip.html"

CHECKS = 0


def ok(label: str) -> None:
    global CHECKS
    CHECKS += 1
    print(f"  ok: {label}")


def fail(label: str) -> None:
    raise SystemExit(f"FAIL: {label}")


def check_layers(page, mode: str, expected_petals: int) -> None:
    """The three-layer composition, its z-order, the midground's clip and
    the pointer inertness — the structural contract of v0.9.40."""
    layers = page.eval_on_selector_all(
        ".sidebar > div",
        """els => els.map(el => ({
            cls: el.className,
            z: getComputedStyle(el).zIndex,
            pointer: getComputedStyle(el).pointerEvents,
            overflow: getComputedStyle(el).overflow,
            radius: getComputedStyle(el).borderRadius,
        }))""",
    )
    if len(layers) != 3:
        fail(f"expected exactly three layers, got {len(layers)}")
    background, midground, foreground = layers
    if background["cls"] != "sidebar-background-layer" or background["z"] != "0":
        fail(f"layer 1 wrong: {background}")
    if midground["cls"] != "sidebar-midground-layer" or midground["z"] != "1":
        fail(f"layer 2 wrong: {midground}")
    if foreground["cls"] != "sidebar-foreground-layer" or foreground["z"] != "2":
        fail(f"layer 3 wrong: {foreground}")
    ok("three layers mounted in order (background → midground → foreground)")
    if background["pointer"] != "none" or midground["pointer"] != "none":
        fail("the background/midground must be pointer-inert")
    if midground["overflow"] != "hidden":
        fail(f"the midground must clip: overflow={midground['overflow']}")
    if midground["radius"] != f"{INNER_RADIUS}px":
        fail(f"the midground must ride the island's inner curve: {midground['radius']}")
    ok("midground is the ONLY clip (overflow:hidden + 15px inner curve, pointer-inert)")

    petals = page.eval_on_selector_all(
        ".sidebar-petal",
        """els => els.map(el => ({
            parent: el.parentElement.className,
            pointer: getComputedStyle(el).pointerEvents,
        }))""",
    )
    if len(petals) != expected_petals:
        fail(f"{mode}: expected {expected_petals} blossoms, found {len(petals)}")
    ok(f"{mode}: {expected_petals} blossom span(s) in the midground")
    if petals and any(p["parent"] != "sidebar-midground-layer" for p in petals):
        fail("a blossom lives outside the midground layer")
    if petals and any(p["pointer"] != "none" for p in petals):
        fail("a blossom can capture pointer input")
    ok("every blossom rides the midground and is pointer-inert")

    # The foreground keeps the whole interface at its v0.9.39 place.
    for selector in (
        ".sidebar-foreground-layer > .window-controls-island",
        ".sidebar-foreground-layer > .window-dock-search",
        ".sidebar-foreground-layer > .sidebar-chrome-row",
        ".sidebar-foreground-layer > .sidebar-nav .nav-item",
        ".sidebar-foreground-layer > .sidebar-footer-brand",
    ):
        if not page.query_selector(selector):
            fail(f"the foreground lost an element: {selector}")
    ok("the foreground carries the dock, search launcher, chrome row, nav and footer")


def check_live_stream(page, x_span) -> None:
    """The animated stream: blossoms fly INSIDE the island behind the
    interface; a pointer probe over a flying blossom hits the foreground."""
    x0, _ = x_span
    inside = page.evaluate(
        """() => {
        const layer = document.querySelector('.sidebar-midground-layer');
        const rect = layer.getBoundingClientRect();
        let flying = 0, entering = 0, probe = null;
        for (const petal of document.querySelectorAll('.sidebar-petal')) {
            const r = petal.getBoundingClientRect();
            if (r.top >= rect.top && r.bottom <= rect.bottom &&
                r.left >= rect.left && r.right <= rect.right && r.width > 0) {
                flying += 1;
                if (!probe) probe = { x: r.left + r.width / 2, y: r.top + r.height / 2 };
            } else if (r.top < rect.top) {
                entering += 1;
            }
        }
        return { flying, entering, probe };
    }""",
    )
    if inside["flying"] < 3:
        fail(f"too few blossoms flying inside the island: {inside}")
    ok(f"{inside['flying']} blossoms mid-flight inside the island "
        f"({inside['entering']} still entering from above)")
    if inside["probe"]:
        hit = page.evaluate(
            """([x, y]) => {
            const el = document.elementFromPoint(x, y);
            if (!el) return null;
            return { cls: el.className,
                     inForeground: !!el.closest('.sidebar-foreground-layer') };
        }""",
            [inside["probe"]["x"], inside["probe"]["y"]],
        )
        if hit is None or "sidebar-petal" in (hit["cls"] or ""):
            fail(f"a pointer over a blossom hits the petal itself: {hit}")
        if not hit["inForeground"]:
            fail(f"a pointer over a blossom misses the foreground: {hit}")
        ok(f"a pointer probe over a flying blossom lands on the foreground ({hit['cls']})")


def shot_image(page, path: Path) -> Image.Image:
    """Screenshot to `path` AND return it as a PIL image for sampling."""
    data = page.screenshot(path=str(path))
    return Image.open(io.BytesIO(data))


def differential_ink(shot: Image.Image, reference: Image.Image,
                   x_lo: int, x_hi: int, y_lo: int, y_hi: int,
                   threshold: int = 40) -> int:
    """Pixels in the band where the scene differs from its petal-free
    reference — the blossom ink that escaped the clip."""
    px, ref = shot.load(), reference.load()
    count = 0
    for y in range(y_lo, y_hi):
        for x in range(x_lo, x_hi):
            r, g, b = px[x, y][:3]
            r0, g0, b0 = ref[x, y][:3]
            if (abs(r - r0) + abs(g - g0) + abs(b - b0)) > threshold:
                count += 1
    return count


def band_has_no_blossom_ink(image: Image.Image, x_lo: int, x_hi: int, y_lo: int, y_hi: int,
                            reference, tolerance: int = 60) -> bool:
    """True when NO pixel in the band deviates from the reference colour
    beyond the tolerance — i.e. no blossom ink leaked there."""
    px = image.load()
    for y in range(y_lo, y_hi):
        for x in range(x_lo, x_hi):
            r, g, b = px[x, y][:3]
            if (abs(r - reference[0]) + abs(g - reference[1]) + abs(b - reference[2])) > tolerance:
                return False
    return True


def count_ink(image: Image.Image, x_lo: int, x_hi: int, y_lo: int, y_hi: int,
              reference, tolerance: int = 25) -> int:
    px = image.load()
    count = 0
    for y in range(y_lo, y_hi):
        for x in range(x_lo, x_hi):
            r, g, b = px[x, y][:3]
            if (abs(r - reference[0]) + abs(g - reference[1]) + abs(b - reference[2])) > tolerance:
                count += 1
    return count


def main() -> None:
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        page = browser.new_page(viewport={"width": WINDOW_W, "height": WINDOW_H})

        for filename, x_span, direction, mode, expected, canvas in CASES:
            print(f"── {filename} ({mode}) ─────────────────────────────")
            page.goto((BASE / filename).as_uri())
            page.wait_for_timeout(2600)  # mid-flight stream
            check_layers(page, mode, expected)
            if expected:
                check_live_stream(page, x_span)
                screenshot = shot_image(page, OUT / filename.replace(".html", ".png"))
                # Outside-island bands: no blossom ink may leak past the
                # island's flanks (the midground clip). The check is
                # DIFFERENTIAL — the same scene re-shot with the blossoms
                # hidden is the reference, so the island's own outer
                # shadow (prominent on the light theme) never confuses it.
                page.add_style_tag(content=".sidebar-petal{visibility:hidden!important}")
                reference = Image.open(io.BytesIO(page.screenshot()))
                leak = differential_ink(screenshot, reference,
                                        x_span[0] - 11, x_span[0] - 1, 120, 700)
                leak += differential_ink(screenshot, reference,
                                          x_span[1] + 2, x_span[1] + 12, 120, 700)
                if leak > 4:
                    fail(f"blossom ink leaked outside the island ({leak} pixels)")
                ok("no blossom ink outside the island's flanks (midground clip holds)")
            else:
                shot_image(page, OUT / filename.replace(".html", ".png"))

        # ── the frozen clip probe ─────────────────────────────────────
        print(f"── {CLIP_CASE} (frozen) ────────────────────────────────")
        page.goto((BASE / CLIP_CASE).as_uri())
        page.wait_for_timeout(300)
        check_layers(page, "clip", 4)
        shot = shot_image(page, OUT / "v0940_clip.png")

        # The clip-probe blossom: petal 9 frozen at t≈6% — ABOVE the
        # island's top edge at opacity 0.30. The gap channel above the
        # island must stay pure canvas.
        petal9 = page.eval_on_selector(
            '.sidebar-petal[data-petal="9"]',
            """el => { const r = el.getBoundingClientRect();
                const island = document.querySelector('.sidebar-midground-layer').getBoundingClientRect();
                return { top: r.top, islandTop: island.top, opacity: getComputedStyle(el).opacity }; }""",
        )
        if petal9["top"] >= petal9["islandTop"]:
            fail("the clip-probe blossom is not above the island's top edge")
        if float(petal9["opacity"]) < 0.15:
            fail("the clip-probe blossom carries no visible opacity")
        ok(f"clip-probe blossom sits {petal9['islandTop'] - petal9['top']:.1f}px above the island "
           f"at opacity {float(petal9['opacity']):.2f}")
        x0, x1 = LTR_X0, LTR_X1
        if not band_has_no_blossom_ink(shot, x0, x1, 0, GAP - 2, CANVAS):
            fail("blossom ink visible ABOVE the island — the midground clip failed")
        ok("the band above the island is pure canvas (the above-edge blossom is clipped invisible)")

        # The mid-flight blossom (petal 2, t=50%) plainly renders inside.
        petal2 = page.eval_on_selector(
            '.sidebar-petal[data-petal="2"]',
            """el => { const r = el.getBoundingClientRect();
                const island = document.querySelector('.sidebar-midground-layer').getBoundingClientRect();
                return { x: r.left + r.width / 2, y: r.top + r.height / 2,
                         inside: r.top >= island.top && r.bottom <= island.bottom }; }""",
        )
        if not petal2["inside"]:
            fail("the mid-flight blossom escaped the island")
        ink = count_ink(shot, int(petal2["x"]) - 14, int(petal2["x"]) + 14,
                         int(petal2["y"]) - 14, int(petal2["y"]) + 14, ISLAND)
        if ink < 12:
            fail(f"the mid-flight blossom does not render ({ink} ink pixels)")
        ok(f"the mid-flight blossom renders inside the island ({ink} ink pixels)")

        # The stream enters from above: every dump blossom's first Rust
        # sample carries a negative local Y; the lanes spread.
        starts_above = all(b["samples"][0]["y"] < 0 for b in DUMP["normal"])
        if not starts_above:
            fail("a dump blossom starts inside the island")
        lanes = {"left": 0, "mid": 0, "right": 0}
        for b in DUMP["normal"]:
            lanes["left" if b["end"][0] < 85 else "right" if b["end"][0] > 165 else "mid"] += 1
        ok(f"all {len(DUMP['normal'])} blossoms spawn above the top edge; "
           f"landing lanes L/M/R = {lanes['left']}/{lanes['mid']}/{lanes['right']}")

        # Closeups for eyeballing (the island's top with the dock and the
        # entering blossoms; the landing area near the bottom).
        page.goto((BASE / "v0940_ltr.html").as_uri())
        page.wait_for_timeout(2600)
        page.screenshot(path=str(OUT / "v0940_ltr_closeup.png"),
                        clip={"x": 0, "y": 0, "width": 320, "height": 420})
        page.screenshot(path=str(OUT / "v0940_ltr_land.png"),
                        clip={"x": 0, "y": WINDOW_H - 330, "width": 320, "height": 330})
        ok("closeup crops saved")

        browser.close()
    print(f"\n{CHECKS} visual checks passed; screenshots in {OUT}")


if __name__ == "__main__":
    main()
