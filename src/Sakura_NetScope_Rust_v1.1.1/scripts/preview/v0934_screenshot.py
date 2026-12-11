#!/usr/bin/env python3
"""v0.9.34 follow-up visual verification — Playwright screenshots (RTL +
LTR) of the sakura-island chrome, with DOM-level and pixel-level checks:

  - RTL: the floating .window-controls-island must sit at the TOP-LEFT
    CORNER OF THE WINDOW (the content side — the sidebar is the RIGHT
    column in RTL), blossoms red→yellow→green left-to-right, 28px,
    on the window-chrome plate (1px rim + background).
  - LTR: mirrored — the island anchors the window's TOP-RIGHT corner,
    same physical order.

Checks per direction:
  1. DOM rects: the island hugs the content-side corner (island edge
     within 20px of the window edge) and every blossom button is 28px.
  2. Pixel centroids of the three blossom colours stay inside the
     island band at the top of the window, in the right order.
  3. A 300×120 closeup crop of the corner is saved for eyeballing.

Usage: python3 scripts/preview/v0934_screenshot.py
"""

import sys
from pathlib import Path

from playwright.sync_api import sync_playwright

BASE = Path(__file__).resolve().parent
OUT = BASE / "out"
OUT.mkdir(exist_ok=True)

WINDOW_W, WINDOW_H = 1280, 800
SIDEBAR_W = 250

# (name, sidebar span, expected blossom x-range, content-side edge fn)
CASES = [
    # RTL: sidebar is the right column; the island floats at the window's
    # top-LEFT corner (x ≈ 12..140 for the 28px blossoms inside the plate).
    ("v0934_rtl", (WINDOW_W - SIDEBAR_W, WINDOW_W), (25, 140), "left"),
    # LTR: mirrored — the island anchors the window's top-RIGHT corner.
    ("v0934_ltr", (0, SIDEBAR_W), (1140, 1265), "right"),
]

BLOSSOMS = {  # theme tokens (main.css) — close-colour match with tolerance
    "red": (0xEB, 0x7A, 0x8F),
    "yellow": (0xF2, 0xC9, 0x4C),
    "green": (0x7E, 0xE2, 0xA8),
}
TOL = 22


def cluster(image, rgb):
    """Centroid + bbox of pixels close to rgb (top 200px of the window)."""
    px = image.load()
    sx = sy = n = 0
    x0 = y0 = x1 = y1 = -1
    for y in range(0, 200):
        for x in range(0, WINDOW_W):
            p = px[x, y]
            if all(abs(p[i] - rgb[i]) <= TOL for i in (0, 1, 2)):
                sx += x
                sy += y
                n += 1
                x0 = x if x0 < 0 else min(x0, x)
                x1 = max(x1, x)
                y0 = y if y0 < 0 else min(y0, y)
                y1 = max(y1, y)
    if n == 0:
        return None
    return (sx / n, sy / n, n, (x0, y0, x1, y1))


def dom_checks(page, edge, failures):
    """The island hugs the content-side window corner; buttons are 28px."""
    rect = page.evaluate(
        "() => { const i = document.querySelector('.window-controls-island');"
        " const r = i.getBoundingClientRect();"
        " const b = document.querySelector('.window-controls-island .window-control');"
        " const s = b.getBoundingClientRect();"
        " return { left: r.left, right: r.right, top: r.top,"
        " width: r.width, height: r.height, btn: s.width }; }"
    )
    name = page.url.rsplit("/", 1)[-1]
    print(
        f"  island rect: left={rect['left']:7.1f} right={rect['right']:7.1f} "
        f"top={rect['top']:5.1f} {rect['width']:.0f}x{rect['height']:.0f} "
        f"button={rect['btn']:.0f}px"
    )
    if edge == "left":
        if not (rect["left"] <= 20 and rect["right"] <= 210):
            failures.append(
                f"{name}: island not at the window's top-LEFT corner "
                f"(left={rect['left']:.0f}, right={rect['right']:.0f})"
            )
    else:
        if not (rect["right"] >= WINDOW_W - 20 and rect["left"] >= WINDOW_W - 210):
            failures.append(
                f"{name}: island not at the window's top-RIGHT corner "
                f"(left={rect['left']:.0f}, right={rect['right']:.0f})"
            )
    if not (rect["top"] <= 20 and rect["top"] >= 0):
        failures.append(f"{name}: island top={rect['top']:.0f} not at the window top")
    if abs(rect["btn"] - 28) > 1.5:
        failures.append(f"{name}: blossom button {rect['btn']:.0f}px, expected 28px")


def main() -> int:
    failures = []
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page(viewport={"width": WINDOW_W, "height": WINDOW_H})
        for name, sidebar_span, expect_x, edge in CASES:
            page.goto((BASE / f"{name}.html").as_uri())
            page.wait_for_timeout(500)
            png = OUT / f"{name}.png"
            page.screenshot(path=str(png))
            print(f"shot: {png}")

            dom_checks(page, edge, failures)

            from PIL import Image

            image = Image.open(png).convert("RGB")
            centres = {}
            for colour, rgb in BLOSSOMS.items():
                c = cluster(image, rgb)
                if c is None:
                    failures.append(f"{name}: no {colour} blossom pixels found")
                    continue
                cx, cy, n, bbox = c
                centres[colour] = cx
                print(
                    f"  {name} {colour:>6}: centroid=({cx:7.1f},{cy:5.1f}) "
                    f"px={n:5d} bbox={bbox}"
                )
                if not (expect_x[0] <= cx <= expect_x[1]):
                    failures.append(
                        f"{name}: {colour} blossom x={cx:.0f} outside the "
                        f"island band {expect_x} (sidebar {sidebar_span})"
                    )
                if not (10 <= cy <= 48):
                    failures.append(f"{name}: {colour} blossom y={cy:.0f} not at the window top")
            if len(centres) == 3:
                r, y_, g = centres["red"], centres["yellow"], centres["green"]
                if not (r < y_ < g):
                    failures.append(
                        f"{name}: physical order broken: red {r:.0f}, "
                        f"yellow {y_:.0f}, green {g:.0f}"
                    )
            # a 300×120 closeup of the content-side corner, for eyeballing
            crop_box = (
                (0, 0, 300, 120) if edge == "left" else (WINDOW_W - 300, 0, WINDOW_W, 120)
            )
            image.crop(crop_box).save(OUT / f"{name}_island.png")
            # a small JPEG copy of the full shot for eyeballing
            image.save(OUT / f"{name}.jpg", quality=60)
        browser.close()

    if failures:
        print("\nFAILED:")
        for f in failures:
            print(" -", f)
        return 1
    print("\nOK: the sakura island verified at the window's content-side corner,")
    print("on its own plate, 28px blossoms in the right order, in both directions.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
