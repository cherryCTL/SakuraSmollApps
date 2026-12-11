#!/usr/bin/env python3
"""v0.9.36 visual verification — Playwright screenshots (RTL + LTR +
RTL-light) of the themed, mirrored window-controls dock, the rimmed
island, the dock-side search launcher and the lowered seam toggle,
with DOM-level and pixel-level checks:

  - RTL: the dock rides the island's top-RIGHT corner (mirrored), the
    search launcher sits LEFT of the dock's inline-end wall, the toggle
    32px below the island's top; LTR: the dock at the island's
    top-LEFT corner, the launcher RIGHT of the dock.
  - The dock is flush with the island's OUTER corner (the rim offset),
    127x43, its surface the SELECTED token, its blossoms 28px in the
    physical red→yellow→green order.
  - The island's corner radius is 13px and its rim is 3px of the
    lighter secondary accent.
  - The ≤880px icon rail: the launcher drops below the dock, centred.

Checks per case:
  1. DOM rects (flush placement, sizes, launcher/toggle positions).
  2. Pixel sampling: the dock surface, the rim, the small corner.
  3. A closeup crop of the dock corner is saved for eyeballing.

Usage: python3 scripts/preview/v0936_screenshot.py
"""

import sys
from pathlib import Path

from playwright.sync_api import sync_playwright

BASE = Path(__file__).resolve().parent
OUT = BASE / "out"
OUT.mkdir(exist_ok=True)

WINDOW_W, WINDOW_H = 1280, 800
GAP = 12
RIM = 3

CASES = [
    # RTL: sidebar is the right column — island x 1018..1268; the dock
    # rides the island's top-RIGHT (window-side) corner.
    ("v0936_rtl", (1018, 1268), "rtl"),
    # LTR: sidebar is the left column — island x 12..262; the dock
    # rides the island's top-LEFT corner.
    ("v0936_ltr", (12, 262), "ltr"),
]

RAIL_W, RAIL_H = 800, 800  # ≤880px: the dock-wide icon rail

BLOSSOMS = {  # theme tokens (main.css) — close-colour match with tolerance
    "red": (0xEB, 0x7A, 0x8F),
    "yellow": (0xF2, 0xC9, 0x4C),
    "green": (0x7E, 0xE2, 0xA8),
}
SELECTED = (0x3D, 0x33, 0x50)  # --selected in the preview theme
ISLAND = (0x24, 0x21, 0x31)  # --island surface
CANVAS = (0x1B, 0x19, 0x26)  # --canvas behind the island
RIM_RGB = (160, 131, 172)  # 70% #D5ADE0 over the #242131 island surface
TOL = 22


def cluster(image, rgb, window_span, y_band):
    """Centroid + bbox of pixels close to rgb inside the given band."""
    x_lo, x_hi = window_span
    y_lo, y_hi = y_band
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


def close(a, b, tol=1.0):
    return abs(a - b) <= tol


def dom_checks(page, name, direction, failures):
    """DOM geometry: the dock flush with the island's outer corner on
    the inline-start side, the launcher beside the dock, the toggle 32px
    below the island's top, everything unclipped."""
    r = page.evaluate(
        "() => { const s = document.querySelector('.sidebar');"
        " const r = s.getBoundingClientRect();"
        " const d = document.querySelector('.window-controls-island').getBoundingClientRect();"
        " const q = document.querySelector('.window-dock-search').getBoundingClientRect();"
        " const g = document.querySelector('.window-dock-search .search-lens');"
        " const b = document.querySelector('.window-controls-island .window-control').getBoundingClientRect();"
        " const t = document.querySelector('.sidebar-collapse-toggle').getBoundingClientRect();"
        " const win = [window.innerWidth, window.innerHeight];"
        " return { left: r.left, right: r.right, top: r.top, bottom: r.bottom,"
        " width: r.width, height: r.height,"
        " dleft: d.left, dtop: d.top, dright: d.right, dbottom: d.bottom,"
        " dwidth: d.width, dheight: d.height,"
        " qleft: q.left, qtop: q.top, qright: q.right, qbottom: q.bottom,"
        " qwidth: q.width, qheight: q.height, lens: !!g,"
        " btn: b.width, ttop: t.top, tleft: t.left, twidth: t.width, win }; }"
    )
    print(
        f"  island rect: left={r['left']:7.1f} right={r['right']:7.1f} "
        f"top={r['top']:5.1f} bottom={r['bottom']:7.1f} {r['width']:.0f}x{r['height']:.0f}"
    )
    print(
        f"  dock rect:   left={r['dleft']:7.1f} right={r['dright']:7.1f} "
        f"top={r['dtop']:5.1f} bottom={r['dbottom']:7.1f} "
        f"{r['dwidth']:.0f}x{r['dheight']:.0f}"
    )
    print(
        f"  search btn:  left={r['qleft']:7.1f} right={r['qright']:7.1f} "
        f"top={r['qtop']:5.1f} bottom={r['qbottom']:7.1f} "
        f"{r['qwidth']:.0f}x{r['qheight']:.0f} lens={r['lens']}"
    )
    print(
        f"  toggle:      top={r['ttop']:5.1f} left={r['tleft']:7.1f} "
        f"{r['twidth']:.0f}px blossom={r['btn']:.0f}px"
    )
    # The 12px floating channel on all four window edges.
    if r["left"] < 200 and not close(r["left"], GAP):
        failures.append(f"{name}: island left edge {r['left']:.0f}, not the 12px inset")
    if r["right"] > WINDOW_W - 200 and not close((WINDOW_W - r["right"]), GAP):
        failures.append(f"{name}: island right edge {r['right']:.0f}, not the 12px inset")
    if not close(r["top"], GAP):
        failures.append(f"{name}: island top {r['top']:.0f}, not the 12px inset")
    if not close((WINDOW_H - r["bottom"]), GAP):
        failures.append(f"{name}: island bottom {r['bottom']:.0f}, not the 12px inset")
    # The dock is flush with the island's OUTER top corner on the
    # inline-START side (the rim offset) and 127x43.
    if direction == "ltr":
        if not close(r["dleft"], r["left"]):
            failures.append(f"{name}: dock left {r['dleft']:.0f} not flush with the island's outer left edge")
    else:
        if not close(r["dright"], r["right"]):
            failures.append(f"{name}: dock right {r['dright']:.0f} not flush with the island's outer right edge (no RTL mirror)")
    if not close(r["dtop"], r["top"]):
        failures.append(f"{name}: dock top {r['dtop']:.0f} not flush with the island's outer top edge")
    if not close(r["dwidth"], 127, 1.5) or not close(r["dheight"], 43, 1.5):
        failures.append(f"{name}: dock {r['dwidth']:.0f}x{r['dheight']:.0f}, expected 127x43")
    if not close(r["btn"], 28, 1.5):
        failures.append(f"{name}: blossom button {r['btn']:.0f}px, expected 28px")
    # The search launcher: BESIDE the dock (outside it), one 8px breath
    # off its inline-end wall, aligned with the blossoms' row, 28px.
    if direction == "ltr":
        gap_dock_search = r["qleft"] - r["dright"]
    else:
        gap_dock_search = r["dleft"] - r["qright"]
    if not close(gap_dock_search, 8, 1.5):
        failures.append(f"{name}: search launcher {gap_dock_search:.1f}px off the dock's wall, expected 8px")
    if not close(r["qtop"], r["dtop"] + 7, 1.5):
        failures.append(f"{name}: search launcher top {r['qtop']:.0f}, not aligned with the blossom row")
    if not close(r["qwidth"], 28, 1.5) or not close(r["qheight"], 28, 1.5):
        failures.append(f"{name}: search launcher {r['qwidth']:.0f}x{r['qheight']:.0f}, expected 28px")
    if not r["lens"]:
        failures.append(f"{name}: the search lens SVG is missing")
    # The launcher never leaves the island.
    if r["qleft"] < r["left"] - 0.5 or r["qright"] > r["right"] + 0.5:
        failures.append(f"{name}: search launcher overhangs the island")
    # The seam toggle sits 32px below the island's top.
    if not close(r["ttop"] - r["top"], 32, 1.5):
        failures.append(f"{name}: toggle {r['ttop'] - r['top']:.0f}px below the island's top, expected 32px")


def pixel_checks(image, name, direction, window_span, failures):
    """Pixel sampling: the dock surface (selected), the 3px rim, the
    13px corner, the blossom order."""
    x_lo, x_hi = window_span
    px = image.load()

    def sample(x, y):
        return px[int(x), int(y)]

    # 1. The dock surface: the selected token, sampled in the gap
    #    between the first two blossoms (clean surface, no petal).
    dock_x0 = x_lo if direction == "ltr" else x_hi - 127
    sx, sy = dock_x0 + 11 + 28 + 5, GAP + 7 + 14
    p = sample(sx, sy)
    if not all(abs(p[i] - SELECTED[i]) <= TOL for i in (0, 1, 2)):
        failures.append(
            f"{name}: dock surface {p} at ({sx},{sy}) is not the selected token {SELECTED}"
        )
    # 2. The 3px rim along the island's top edge — a plain stretch AWAY
    #    from the dock (the dock covers the rim along its own span).
    rx = x_lo + 200 if direction == "ltr" else x_lo + 60
    p = sample(rx, GAP + 1)
    if not all(abs(p[i] - RIM_RGB[i]) <= TOL for i in (0, 1, 2)):
        failures.append(f"{name}: top rim {p} at ({rx},{GAP + 1}) is not the 70% secondary tint {RIM_RGB}")
    # 3. The 13px corner: (6,6) from the island's OUTER top corner on
    #    the side WITHOUT the dock is inside the island surface (with
    #    the retired 26px radius it would still be canvas out there).
    corner_x = (x_hi - 6) if direction == "ltr" else (x_lo + 6)
    p = sample(corner_x, GAP + 6)
    if not all(abs(p[i] - ISLAND[i]) <= TOL for i in (0, 1, 2)):
        failures.append(
            f"{name}: corner sample {p} at ({corner_x},{GAP + 6}) is not the island surface {ISLAND} (radius not 13px?)"
        )
    # 4. The blossoms' physical order red→yellow→green, left to right.
    centres = {}
    for colour, rgb in BLOSSOMS.items():
        c = cluster(image, rgb, window_span, (GAP, GAP + 50))
        if c is None:
            failures.append(f"{name}: no {colour} blossom pixels found")
            continue
        centres[colour] = c[0]
    if len(centres) == 3:
        r_, y_, g = centres["red"], centres["yellow"], centres["green"]
        if not (r_ < y_ < g):
            failures.append(f"{name}: physical order broken: red {r_:.0f}, yellow {y_:.0f}, green {g_:.0f}")


def rail_checks(page, failures):
    """The ≤880px icon rail: the dock fills the top, the launcher drops
    below it, centred on the rail's axis."""
    r = page.evaluate(
        "() => { const s = document.querySelector('.sidebar');"
        " const r = s.getBoundingClientRect();"
        " const d = document.querySelector('.window-controls-island').getBoundingClientRect();"
        " const q = document.querySelector('.window-dock-search').getBoundingClientRect();"
        " const b = document.querySelector('.sidebar-nav .nav-item').getBoundingClientRect();"
        " return { left: r.left, right: r.right, top: r.top, width: r.width,"
        " dtop: d.top, dbottom: d.bottom, dwidth: d.width,"
        " qleft: q.left, qright: q.right, qtop: q.top, qbottom: q.bottom,"
        " nav_top: b.top, nav_bottom: b.bottom }; }"
    )
    print(
        f"  rail island: left={r['left']:.1f} width={r['width']:.0f} "
        f"dock={r['dwidth']:.0f}x(dbottom={r['dbottom']:.1f}) "
        f"search top={r['qtop']:.1f} nav_top={r['nav_top']:.1f}"
    )
    if not close(r["width"], 137, 1.5):
        failures.append(f"rail: island width {r['width']:.0f}, expected 137 (dock-wide)")
    island_mid = r["left"] + r["width"] / 2
    search_mid = (r["qleft"] + r["qright"]) / 2
    if not close(search_mid, island_mid, 1.5):
        failures.append(f"rail: search launcher centre {search_mid:.1f}, not the rail's axis {island_mid:.1f}")
    if not close(r["qtop"] - r["dbottom"], 6, 1.5):
        failures.append(f"rail: search launcher {r['qtop'] - r['dbottom']:.1f}px below the dock, expected 6px")
    if r["qbottom"] > r["nav_top"] + 0.5:
        failures.append("rail: the search launcher overlaps the first nav item")


def main() -> int:
    failures = []
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page(viewport={"width": WINDOW_W, "height": WINDOW_H})
        for name, window_span, direction in CASES:
            page.goto((BASE / f"{name}.html").as_uri())
            page.wait_for_timeout(500)
            png = OUT / f"{name}.png"
            page.screenshot(path=str(png))
            print(f"shot: {png}")

            dom_checks(page, name, direction, failures)

            from PIL import Image

            image = Image.open(png).convert("RGB")
            pixel_checks(image, name, direction, window_span, failures)

            # a 340x150 closeup of the dock corner, for eyeballing
            x_lo, _ = window_span
            image.crop((x_lo - 14, 0, x_lo - 14 + 340, 150)).save(OUT / f"{name}_island.png")
            image.save(OUT / f"{name}.jpg", quality=60)

        # The RTL light appearance — DOM geometry + eyeball only.
        page.goto((BASE / "v0936_rtl_light.html").as_uri())
        page.wait_for_timeout(500)
        png = OUT / "v0936_rtl_light.png"
        page.screenshot(path=str(png))
        print(f"shot: {png}")
        dom_checks(page, "v0936_rtl_light", "rtl", failures)
        from PIL import Image

        image = Image.open(png).convert("RGB")
        x_lo, _ = 1018, 1268
        image.crop((x_lo - 14, 0, x_lo - 14 + 340, 150)).save(OUT / "v0936_rtl_light_island.png")

        # The ≤880px icon rail (LTR): the launcher below the dock.
        page.set_viewport_size({"width": RAIL_W, "height": RAIL_H})
        page.goto((BASE / "v0936_ltr.html").as_uri())
        page.wait_for_timeout(500)
        png = OUT / "v0936_ltr_rail.png"
        page.screenshot(path=str(png))
        print(f"shot: {png}")
        rail_checks(page, failures)
        browser.close()

    if failures:
        print("\nFAILED:")
        for f in failures:
            print(" -", f)
        return 1
    print("\nOK: the dock carries the selected surface, mirrors to the")
    print("island's top-right corner in RTL (flush with the outer rim),")
    print("the island wears the 13px corners and the prominent 3px rim,")
    print("the search launcher rides beside the dock (below it in the")
    print("rail), the toggle sits 32px down — in both directions.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
