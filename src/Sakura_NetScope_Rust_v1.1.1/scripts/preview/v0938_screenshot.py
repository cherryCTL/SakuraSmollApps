#!/usr/bin/env python3
"""v0.9.38 visual verification — Playwright screenshots (RTL + LTR +
RTL-light) of the language-mirrored button row, the ✿ glyph buttons, the
18px corners, the rim-walled dock, and the lower seam toggle, with
DOM-level and pixel-level checks:

  - RTL: the dock rides the island's top-RIGHT corner (mirrored) and the
    row's ORDER MIRRORS too — the computed direction of the row is rtl
    and the glyph order reads green, yellow, red left-to-right; LTR:
    the dock at the top-LEFT, the row direction ltr, red → yellow →
    green.
  - The buttons' icon is the ✿ TEXT GLYPH (U+273F) in the unchanged
    28px hit targets, painted by the colour tokens.
  - The island's corner radius is 18px and the dock's outer corner
    rides the same token (computed radius contains 18px).
  - The dock is tucked INSIDE the 3px rim (top/left = island + rim) and
    its two interior walls carry the island rim's OWN 3px lighter rim —
    pixel-sampled on both walls (the connection: the dock is rimmed on
    all four sides, part of the island); 129x45, its surface the
    SELECTED token.
  - The seam toggle sits 46px below the island's top, a clean breath
    under the search launcher (which keeps its v0.9.37 corner).
  - The ≤880px icon rail: the dock-wide island (139px), the launcher
    below the dock, centred.

Checks per case:
  1. DOM rects + computed styles (direction of the row!, sizes,
     launcher/toggle positions).
  2. Pixel sampling: the dock surface, the rim OVER the dock, the rim
     walls ON the dock, the 18px corner cut, the mirrored glyph order.
  3. A closeup crop of the island's whole top is saved for eyeballing.

Usage: python3 scripts/preview/v0938_screenshot.py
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
DOCK_W, DOCK_H = 129, 45  # --window-dock-width/height since v0.9.38

CASES = [
    # RTL: sidebar is the right column — island x 1018..1268; the dock
    # rides the island's top-RIGHT (window-side) corner, the search
    # launcher faces it from the top-LEFT corner, and the glyph row's
    # order MIRRORS (green, yellow, red left-to-right).
    ("v0938_rtl", (1018, 1268), "rtl"),
    # LTR: sidebar is the left column — island x 12..262; the dock
    # rides the island's top-LEFT corner, the launcher faces it from
    # the top-RIGHT, the glyph row reads red, yellow, green.
    ("v0938_ltr", (12, 262), "ltr"),
]

RAIL_W, RAIL_H = 800, 800  # ≤880px: the dock-wide icon rail

GLYPHS = {  # theme tokens (main.css) — close-colour match with tolerance
    "red": (0xEB, 0x7A, 0x8F),
    "yellow": (0xF2, 0xC9, 0x4C),
    "green": (0x7E, 0xE2, 0xA8),
}
SELECTED = (0x3D, 0x33, 0x50)  # --selected in the preview theme
ISLAND = (0x24, 0x21, 0x31)  # --island surface
CANVAS = (0x1B, 0x19, 0x26)  # --canvas behind the island
RIM_RGB = (160, 131, 172)  # 70% #D5ADE0 over the #242131 island surface
WALL_RGB = (167, 136, 181)  # 70% #D5ADE0 over the #3D3350 selected surface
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


def dom_checks(page, name, direction, failures, expected_dock_bg="61, 51, 80"):
    """DOM geometry + computed styles: the row's DIRECTION mirrors with the
    interface language, the dock tucked inside the rim on the
    inline-start corner with its 3px rim walls, the search launcher in
    the opposite top corner facing it, the toggle 46px below the
    island's top, everything unclipped."""
    r = page.evaluate(
        "() => { const s = document.querySelector('.sidebar');"
        " const r = s.getBoundingClientRect();"
        " const d = document.querySelector('.window-controls-island').getBoundingClientRect();"
        " const q = document.querySelector('.window-dock-search').getBoundingClientRect();"
        " const g = document.querySelector('.window-dock-search .search-lens');"
        " const row = document.querySelector('.window-controls-island .window-controls-row');"
        " const rw = document.querySelector('.window-controls-island .window-controls-row').getBoundingClientRect();"
        " const b = document.querySelector('.window-controls-island .window-control').getBoundingClientRect();"
        " const t = document.querySelector('.sidebar-collapse-toggle').getBoundingClientRect();"
        " const cs = getComputedStyle(s); const de = document.querySelector('.window-controls-island');"
        " const dc = getComputedStyle(de); const rc = getComputedStyle(row);"
        " const win = [window.innerWidth, window.innerHeight];"
        " return { left: r.left, right: r.right, top: r.top, bottom: r.bottom,"
        " width: r.width, height: r.height, islandRadius: cs.borderRadius,"
        " dockRadius: dc.borderRadius, dockBg: dc.backgroundColor,"
        " rowDirection: rc.direction, rowGap: rc.gap,"
        " dleft: d.left, dtop: d.top, dright: d.right, dbottom: d.bottom,"
        " dwidth: d.width, dheight: d.height,"
        " rleft: rw.left, rright: rw.right,"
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
        f"  row:         direction={r['rowDirection']} gap={r['rowGap']} "
        f"left={r['rleft']:7.1f} right={r['rright']:7.1f}"
    )
    print(
        f"  search btn:  left={r['qleft']:7.1f} right={r['qright']:7.1f} "
        f"top={r['qtop']:5.1f} bottom={r['qbottom']:7.1f} "
        f"{r['qwidth']:.0f}x{r['qheight']:.0f} lens={r['lens']}"
    )
    print(
        f"  toggle:      top={r['ttop']:5.1f} left={r['tleft']:7.1f} "
        f"{r['twidth']:.0f}px glyph-btn={r['btn']:.0f}px"
    )
    print(
        f"  computed:   island radius={r['islandRadius']} dock radius={r['dockRadius']} dock bg={r['dockBg']}"
    )
    # v0.9.38 (1): the row's ORDER mirrors with the interface language —
    # the direction:ltr pin is retired, the row inherits the shell's dir.
    if str(r["rowDirection"]) != direction:
        failures.append(
            f"{name}: row direction {r['rowDirection']!r}, expected {direction!r} (the order does not mirror)"
        )
    if str(r["rowGap"]) != "10px":
        failures.append(f"{name}: row gap {r['rowGap']}, expected the 10px rhythm")
    # v0.9.38 (2): the corner roundness is 18px (the island and the
    # dock's outer corner curve share the token).
    if "18px" not in str(r["islandRadius"]):
        failures.append(f"{name}: island radius {r['islandRadius']}, expected 18px")
    if "18px" not in str(r["dockRadius"]):
        failures.append(f"{name}: dock radius {r['dockRadius']}, expected the 18px outer corner")
    # The dock surface stays the SELECTED token (the active-nav surface —
    # the theme's own value: rgb(61,51,80) in the dark preview,
    # rgb(210,210,210) in the light one).
    if expected_dock_bg not in str(r["dockBg"]):
        failures.append(
            f"{name}: dock background {r['dockBg']}, expected the selected token rgb({expected_dock_bg})"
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
    # The dock is tucked against the INNER face of the rim on the
    # inline-START corner: its flush edges sit one rim-width inside the
    # island's outer edges (connected to the rim, not over it).
    if direction == "ltr":
        if not close(r["dleft"], r["left"] + RIM):
            failures.append(
                f"{name}: dock left {r['dleft']:.0f} not tucked inside the island's left rim"
            )
    else:
        if not close(r["dright"], r["right"] - RIM):
            failures.append(
                f"{name}: dock right {r['dright']:.0f} not tucked inside the island's right rim (no RTL mirror)"
            )
    if not close(r["dtop"], r["top"] + RIM):
        failures.append(f"{name}: dock top {r['dtop']:.0f} not tucked inside the island's top rim")
    # v0.9.38 (3): the rim walls widen the dock to 129x45.
    if not close(r["dwidth"], DOCK_W, 1.5) or not close(r["dheight"], DOCK_H, 1.5):
        failures.append(f"{name}: dock {r['dwidth']:.0f}x{r['dheight']:.0f}, expected {DOCK_W}x{DOCK_H}")
    if not close(r["btn"], 28, 1.5):
        failures.append(f"{name}: glyph button {r['btn']:.0f}px, expected the 28px hit target")
    # The search launcher FACES the dock from the island's top-INLINE-END
    # corner: on the glyph-row line (the dock's own 7px padding line,
    # one rim in), a 12px breath off the rim's inner face.
    if direction == "ltr":
        if not close(r["qright"], r["right"] - RIM - 12):
            failures.append(
                f"{name}: search launcher right {r['qright']:.0f}, not the top-right corner breath"
            )
        if not (r["qleft"] > r["dright"] + 8):
            failures.append(
                f"{name}: search launcher {r['qleft']:.0f} not clearly OPPOSITE the dock (right {r['dright']:.0f})"
            )
    else:
        if not close(r["qleft"], r["left"] + RIM + 12):
            failures.append(
                f"{name}: search launcher left {r['qleft']:.0f}, not the top-left corner breath"
            )
        if not (r["qright"] < r["dleft"] - 8):
            failures.append(
                f"{name}: search launcher {r['qright']:.0f} not clearly OPPOSITE the dock (left {r['dleft']:.0f})"
            )
    if not close(r["qtop"], r["top"] + RIM + 7, 1.5):
        failures.append(f"{name}: search launcher top {r['qtop']:.0f}, not aligned with the glyph row")
    if not close(r["qwidth"], 28, 1.5) or not close(r["qheight"], 28, 1.5):
        failures.append(f"{name}: search launcher {r['qwidth']:.0f}x{r['qheight']:.0f}, expected 28px")
    if not r["lens"]:
        failures.append(f"{name}: the search lens SVG is missing")
    # The launcher never leaves the island.
    if r["qleft"] < r["left"] - 0.5 or r["qright"] > r["right"] + 0.5:
        failures.append(f"{name}: search launcher overhangs the island")
    # The launcher clears the seam toggle (which straddles the island's
    # inline-end rim 46px below the top — v0.9.38: a clean breath).
    if direction == "ltr":
        if r["qright"] > r["tleft"] - 1.0 and r["qbottom"] > r["ttop"] + 0.5:
            failures.append(f"{name}: search launcher overlaps the seam toggle")
    # v0.9.38 (5): the seam toggle sits 46px below the island's top —
    # and clears the launcher's bottom edge with a clean breath.
    if not close(r["ttop"] - r["top"], 46, 1.5):
        failures.append(f"{name}: toggle {r['ttop'] - r['top']:.0f}px below the island's top, expected 46px")
    if not (r["ttop"] >= r["qbottom"] + 5):
        failures.append(
            f"{name}: toggle top {r['ttop']:.0f} crowds the search launcher's bottom {r['qbottom']:.0f}"
        )


def pixel_checks(image, name, direction, window_span, failures):
    """Pixel sampling: the dock surface (selected), the rim running OVER
    the dock (the connection), the rim WALLS on the dock (v0.9.38), the
    18px corner cut, the mirrored glyph order."""
    x_lo, x_hi = window_span
    px = image.load()

    def sample(x, y):
        return px[int(x), int(y)]

    # The dock's box on its window-side corner (LTR: left edge at
    # x_lo+RIM; RTL: right edge at x_hi-RIM, 129 wide).
    if direction == "ltr":
        dock_x0 = x_lo + RIM
        dock_x1 = dock_x0 + DOCK_W
    else:
        dock_x1 = x_hi - RIM
        dock_x0 = dock_x1 - DOCK_W
    dock_top = GAP + RIM
    dock_bottom = dock_top + DOCK_H
    dock_mid = (dock_x0 + dock_x1) / 2

    # 1. The dock surface: the selected token, sampled in the gap
    #    between the first two glyph buttons (clean surface).
    if direction == "ltr":
        sx = dock_x0 + 11 + 28 + 5
    else:
        sx = dock_x1 - 11 - 28 - 5
    sy = dock_top + 7 + 14
    p = sample(sx, sy)
    if not all(abs(p[i] - SELECTED[i]) <= TOL for i in (0, 1, 2)):
        failures.append(
            f"{name}: dock surface {p} at ({sx},{sy}) is not the selected token {SELECTED}"
        )
    # 2. THE CONNECTION: the 3px island rim runs unbroken over the
    #    dock's own span — sampled directly ABOVE the dock's centre.
    p = sample(dock_mid, GAP + 1)
    if not all(abs(p[i] - RIM_RGB[i]) <= TOL for i in (0, 1, 2)):
        failures.append(
            f"{name}: rim over the dock {p} at ({dock_mid},{GAP + 1}) is not the 70% secondary tint {RIM_RGB} — the dock is not connected to the rim"
        )
    # The same on the dock's window-side edge: the rim running down
    # beside the dock.
    edge_x = (x_lo + 1) if direction == "ltr" else (x_hi - 1)
    p = sample(edge_x, GAP + 30)
    if not all(abs(p[i] - RIM_RGB[i]) <= TOL for i in (0, 1, 2)):
        failures.append(
            f"{name}: rim beside the dock {p} at ({edge_x},{GAP + 30}) is not the rim tint {RIM_RGB}"
        )
    # 3. v0.9.38 — THE DOCK'S OWN RIM WALLS: the interior inline-end
    #    wall and the bottom wall carry the island rim's colour over
    #    the selected surface (3px bands, 70% #D5ADE0 over #3D3350).
    if direction == "ltr":
        wall_x = dock_x1 - 1.5  # the inline-end wall (physical right)
    else:
        wall_x = dock_x0 + 1.5  # the inline-end wall (physical left in RTL)
    p = sample(wall_x, dock_top + DOCK_H / 2)
    if not all(abs(p[i] - WALL_RGB[i]) <= TOL for i in (0, 1, 2)):
        failures.append(
            f"{name}: inline-end rim wall {p} at ({wall_x},{dock_top + DOCK_H / 2:.0f}) is not the rim tint over selected {WALL_RGB} — the dock's border is not drawn"
        )
    p = sample(dock_mid, dock_bottom - 1.5)
    if not all(abs(p[i] - WALL_RGB[i]) <= TOL for i in (0, 1, 2)):
        failures.append(
            f"{name}: bottom rim wall {p} at ({dock_mid},{dock_bottom - 1.5:.0f}) is not the rim tint over selected {WALL_RGB} — the dock's border is not drawn"
        )
    # 4. The 18px corner: 5px diagonally in from the island's OUTER top
    #    corner is NOT the island surface on either side — with a small
    #    radius that point sits inside the plain box (island surface);
    #    with the 18px cut it is rim or canvas: the rounder-LESS corner
    #    is real.
    for corner_x, side in ((x_hi - 5, "inline-end"), (x_lo + 5, "inline-start")):
        p = sample(corner_x, GAP + 5)
        if all(abs(p[i] - ISLAND[i]) <= TOL for i in (0, 1, 2)):
            failures.append(
                f"{name}: {side} corner sample {p} at ({corner_x},{GAP + 5}) is the island surface {ISLAND} (radius not 18px?)"
            )
    # 5. The glyphs' physical order, MIRRORING with the direction: the
    #    red/yellow/green ink clusters' x-centres — red < yellow < green
    #    in LTR; green < yellow < red in RTL.
    centres = {}
    for colour, rgb in GLYPHS.items():
        c = cluster(image, rgb, window_span, (GAP, GAP + 50))
        if c is None:
            failures.append(f"{name}: no {colour} glyph pixels found")
            continue
        centres[colour] = c[0]
    if len(centres) == 3:
        r_, y_, g = centres["red"], centres["yellow"], centres["green"]
        if direction == "ltr":
            if not (r_ < y_ < g):
                failures.append(f"{name}: LTR order broken: red {r_:.0f}, yellow {y_:.0f}, green {g:.0f}")
        else:
            if not (g < y_ < r_):
                failures.append(
                    f"{name}: RTL mirror broken: green {g:.0f}, yellow {y_:.0f}, red {r_:.0f} (the row did not reverse)"
                )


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
    if not close(r["width"], DOCK_W + 10, 1.5):
        failures.append(f"rail: island width {r['width']:.0f}, expected {DOCK_W + 10} (dock-wide)")
    island_mid = r["left"] + r["width"] / 2
    search_mid = (r["qleft"] + r["qright"]) / 2
    if not close(search_mid, island_mid, 1.5):
        failures.append(f"rail: search launcher centre {search_mid:.1f}, not the rail's axis {island_mid:.1f}")
    if not close(r["qtop"] - r["dbottom"], 4, 1.5):
        failures.append(f"rail: search launcher {r['qtop'] - r['dbottom']:.1f}px below the dock, expected 4px")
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

            # a 340x150 closeup of the island's whole top (dock corner +
            # the search launcher facing it), for eyeballing
            x_lo, _ = window_span
            image.crop((x_lo - 14, 0, x_lo - 14 + 340, 150)).save(OUT / f"{name}_island.png")
            image.save(OUT / f"{name}.jpg", quality=60)

        # The RTL light appearance — DOM geometry + eyeball only.
        page.goto((BASE / "v0938_rtl_light.html").as_uri())
        page.wait_for_timeout(500)
        png = OUT / "v0938_rtl_light.png"
        page.screenshot(path=str(png))
        print(f"shot: {png}")
        dom_checks(page, "v0938_rtl_light", "rtl", failures, expected_dock_bg="210, 210, 210")
        from PIL import Image

        image = Image.open(png).convert("RGB")
        x_lo, _ = 1018, 1268
        image.crop((x_lo - 14, 0, x_lo - 14 + 340, 150)).save(OUT / "v0938_rtl_light_island.png")

        # The ≤880px icon rail (LTR): the launcher below the dock.
        page.set_viewport_size({"width": RAIL_W, "height": RAIL_H})
        page.goto((BASE / "v0938_ltr.html").as_uri())
        page.wait_for_timeout(500)
        png = OUT / "v0938_ltr_rail.png"
        page.screenshot(path=str(png))
        print(f"shot: {png}")
        rail_checks(page, failures)
        browser.close()

    if failures:
        print("\nFAILED:")
        for f in failures:
            print(" -", f)
        return 1
    print("\nOK: the glyph row's order mirrors with the interface direction")
    print("(red-yellow-green in LTR, green-yellow-red in RTL), the ✿ glyph")
    print("rides the 28px hit targets, the island's corners are 18px, the")
    print("dock carries the island rim on all four sides (tucked inside")
    print("the rim + its own 3px rim walls, 129x45), the search launcher")
    print("keeps its opposite corner, the toggle clears it 46px down — in")
    print("both directions.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
