#!/usr/bin/env python3
"""v0.9.35 visual verification — Playwright screenshots (RTL + LTR) of the
floating sidebar island and its window-controls corner dock, with
DOM-level and pixel-level checks:

  - RTL: the sidebar is one floating island (12px channel to all four
    window edges); the window-controls dock sits at the island's
    top-LEFT corner, flush with the island's top/left edges, blossoms
    red→yellow→green left-to-right, 28px, on the recessed window-chrome
    surface with the right/bottom dividers.
  - LTR: the dock sits at the island's top-LEFT corner too (the
    window-side corner there), same physical order.

Checks per direction:
  1. DOM rects: the island inset 12px everywhere; the dock flush with the
     island's physical top-left; every blossom button 28px.
  2. Pixel centroids of the three blossom colours sit inside the dock
     band at the top of the sidebar island, in the right order.
  3. A 340×150 closeup crop of the dock corner is saved for eyeballing.

Usage: python3 scripts/preview/v0935_screenshot.py
"""

import sys
from pathlib import Path

from playwright.sync_api import sync_playwright

BASE = Path(__file__).resolve().parent
OUT = BASE / "out"
OUT.mkdir(exist_ok=True)

WINDOW_W, WINDOW_H = 1280, 800
GAP = 12

CASES = [
    # RTL: sidebar is the right column — island x 1018..1268; the dock
    # rides the island's physical top-LEFT corner (x ≈ 1019..1146).
    ("v0935_rtl", (1018, 1268)),
    # LTR: sidebar is the left column — island x 12..262; the dock rides
    # the island's top-LEFT corner (x ≈ 13..140).
    ("v0935_ltr", (12, 262)),
]

BLOSSOMS = {  # theme tokens (main.css) — close-colour match with tolerance
    "red": (0xEB, 0x7A, 0x8F),
    "yellow": (0xF2, 0xC9, 0x4C),
    "green": (0x7E, 0xE2, 0xA8),
}
TOL = 22


def cluster(image, rgb, window_span):
    """Centroid + bbox of pixels close to rgb inside the sidebar island's
    top band (the dock's y range)."""
    x_lo, x_hi = window_span
    y_lo, y_hi = 12, 60  # the dock band at the island's top
    px = image.load()
    sx = sy = n = 0
    x0 = y0 = x1 = y1 = -1
    for y in range(y_lo, y_hi):
        for x in range(x_lo, x_hi):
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


def dom_checks(page, window_span, failures):
    """The island floats 12px in; the dock is flush with its top-left; the
    blossoms are 28px."""
    rect = page.evaluate(
        "() => { const s = document.querySelector('.sidebar');"
        " const r = s.getBoundingClientRect();"
        " const d = document.querySelector('.window-controls-island').getBoundingClientRect();"
        " const b = document.querySelector('.window-controls-island .window-control').getBoundingClientRect();"
        " const win = [window.innerWidth, window.innerHeight];"
        " return { left: r.left, right: r.right, top: r.top, bottom: r.bottom,"
        " width: r.width, height: r.height,"
        " dleft: d.left, dtop: d.top, dright: d.right, dbottom: d.bottom,"
        " btn: b.width, win }; }"
    )
    name = page.url.rsplit("/", 1)[-1]
    print(
        f"  island rect: left={rect['left']:7.1f} right={rect['right']:7.1f} "
        f"top={rect['top']:5.1f} bottom={rect['bottom']:7.1f} "
        f"{rect['width']:.0f}x{rect['height']:.0f}"
    )
    print(
        f"  dock rect:   left={rect['dleft']:7.1f} right={rect['dright']:7.1f} "
        f"top={rect['dtop']:5.1f} bottom={rect['dbottom']:7.1f} button={rect['btn']:.0f}px"
    )
    # window-side edge: LEFT edge when the island sits at the window's left
    # (LTR), RIGHT edge when it sits at the window's right (RTL)
    if rect["left"] < 200 and abs(rect["left"] - GAP) > 0.5:
        failures.append(f"{name}: island left edge {rect['left']:.0f}, not the 12px inset")
    if rect["right"] > WINDOW_W - 200 and abs((WINDOW_W - rect["right"]) - GAP) > 0.5:
        failures.append(f"{name}: island right edge {rect['right']:.0f}, not the 12px inset")
    if abs(rect["top"] - GAP) > 0.5:
        failures.append(f"{name}: island top {rect['top']:.0f}, not the 12px inset")
    if abs((WINDOW_H - rect["bottom"]) - GAP) > 0.5:
        failures.append(f"{name}: island bottom {rect['bottom']:.0f}, not the 12px inset")
    # the dock is flush with the island's physical top-left (inner edge)
    if abs(rect["dleft"] - (rect["left"] + 1)) > 0.5:
        failures.append(f"{name}: dock left {rect['dleft']:.0f} not flush with the island's left edge")
    if abs(rect["dtop"] - (rect["top"] + 1)) > 0.5:
        failures.append(f"{name}: dock top {rect['dtop']:.0f} not flush with the island's top edge")
    if abs(rect["btn"] - 28) > 1.5:
        failures.append(f"{name}: blossom button {rect['btn']:.0f}px, expected 28px")


def main() -> int:
    failures = []
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page(viewport={"width": WINDOW_W, "height": WINDOW_H})
        for name, window_span in CASES:
            page.goto((BASE / f"{name}.html").as_uri())
            page.wait_for_timeout(500)
            png = OUT / f"{name}.png"
            page.screenshot(path=str(png))
            print(f"shot: {png}")

            dom_checks(page, window_span, failures)

            from PIL import Image

            image = Image.open(png).convert("RGB")
            centres = {}
            for colour, rgb in BLOSSOMS.items():
                c = cluster(image, rgb, window_span)
                if c is None:
                    failures.append(f"{name}: no {colour} blossom pixels found")
                    continue
                cx, cy, n, bbox = c
                centres[colour] = cx
                print(
                    f"  {name} {colour:>6}: centroid=({cx:7.1f},{cy:5.1f}) "
                    f"px={n:5d} bbox={bbox}"
                )
            if len(centres) == 3:
                r, y_, g = centres["red"], centres["yellow"], centres["green"]
                if not (r < y_ < g):
                    failures.append(
                        f"{name}: physical order broken: red {r:.0f}, "
                        f"yellow {y_:.0f}, green {g:.0f}"
                    )
                span_lo, span_hi = window_span
                for colour, cx in centres.items():
                    if not (span_lo < cx < span_hi):
                        failures.append(
                            f"{name}: {colour} blossom x={cx:.0f} outside the island {window_span}"
                        )
            # a 340x150 closeup of the dock corner, for eyeballing
            x_lo, _ = window_span
            image.crop((x_lo - 14, 0, x_lo - 14 + 340, 150)).save(
                OUT / f"{name}_island.png"
            )
            image.save(OUT / f"{name}.jpg", quality=60)
        browser.close()

    if failures:
        print("\nFAILED:")
        for f in failures:
            print(" -", f)
        return 1
    print("\nOK: the floating island carries the corner dock at its physical")
    print("top-left, flush and unclipped, 28px blossoms in the right order,")
    print("in both interface directions.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
