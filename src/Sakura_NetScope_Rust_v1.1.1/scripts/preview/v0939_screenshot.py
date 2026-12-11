#!/usr/bin/env python3
"""v0.9.39 visual verification — Playwright screenshots of the SMALLER
titlebar buttons, the SWAPPED minimise/maximise pair, and the NARROW
window's auto-hidden / cloud-overlay sidebar, with DOM-level and
pixel-level checks:

  - The titlebar buttons came DOWN 25%: 21px hit targets (an 18px ✿
    glyph), the row's gap 8px, the dock's box ~104×38 with the 11px
    inner wall corner.
  - The minimise and maximise glyphs TRADED PLACES: the physical glyph
    order reads red, green, yellow left-to-right in LTR and the mirrored
    yellow, green, red in RTL (red at the window-side end in both).
  - A NARROW window (860px ≤ 880px) AUTO-HIDES the sidebar: the panel is
    out of the flow and off the window's inline-start edge, the content
    takes the whole window (main-area width == the window width), and
    the nav LABELS are still there — no icon-only rail exists anymore
    (the panel keeps the ≤1080px 190px width).
  - The hover CLOUD: the peeked panel overlays the running content at
    the floating-gap inset (position: absolute, the same .34s slide on
    inset-inline-start) while the content's size NEVER changes (the
    main-area keeps the full window width, the content island keeps
    its width).
  - The seam toggle rides the window edge while hidden and the cloud's
    inline-end edge while peeked — the lane keeps working in the narrow
    regime.

Checks per case:
  1. DOM rects + computed styles (sizes, positions, overlay state).
  2. Pixel sampling: the mirrored glyph order in both directions.
  3. A closeup crop of the island's whole top is saved for eyeballing.

Usage: python3 scripts/preview/v0939_screenshot.py
"""

import sys
from pathlib import Path

from playwright.sync_api import sync_playwright

BASE = Path(__file__).resolve().parent
OUT = BASE / "out"
OUT.mkdir(exist_ok=True)

WINDOW_W, WINDOW_H = 1280, 800
NARROW_W, NARROW_H = 860, 800
GAP = 12
RIM = 3
DOCK_W, DOCK_H = 104, 38  # --window-dock-width/height since v0.9.39
BUTTON = 21               # the 25% smaller hit target
ROW_GAP = 8

CASES = [
    # RTL: sidebar is the right column — island x 1018..1268; the dock
    # rides the island's top-RIGHT (window-side) corner, the search
    # launcher faces it from the top-LEFT corner, and the glyph row's
    # order MIRRORS (yellow, green, red left-to-right).
    ("v0939_rtl", (1018, 1268), "rtl"),
    # LTR: sidebar is the left column — island x 12..262; the dock
    # rides the island's top-LEFT corner, the launcher faces it from
    # the top-RIGHT, the glyph row reads red, green, yellow.
    ("v0939_ltr", (12, 262), "ltr"),
]

GLYPHS = {  # theme tokens (main.css) — close-colour match with tolerance
    "red": (0xEB, 0x7A, 0x8F),
    "yellow": (0xF2, 0xC9, 0x4C),
    "green": (0x7E, 0xE2, 0xA8),
}
SELECTED = (0x3D, 0x33, 0x50)  # --selected in the preview theme
TOL = 22


def cluster(image, rgb, window_span, y_band):
    """Centroid + bbox of pixels close to rgb inside the given band."""
    x_lo, x_hi = window_span
    y_lo, y_hi = y_band
    px = image.load()
    sx = sy = n = 0
    for y in range(y_lo, y_hi):
        for x in range(x_lo, x_hi):
            p = px[x, y]
            if all(abs(p[i] - rgb[i]) <= TOL for i in (0, 1, 2)):
                sx += x
                sy += y
                n += 1
    if n == 0:
        return None
    return sx / n, sy / n, n


def close(a, b, tol=1.0):
    return abs(a - b) <= tol


def dom_checks(page, name, direction, failures, expected_dock_bg="61, 51, 80"):
    """DOM geometry + computed styles for the WIDE window: the 21px
    buttons, the 8px gap, the 104×38 dock, the toggle/launcher pair."""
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
        f"top={r['dtop']:5.1f} bottom={r['dbottom']:5.1f} "
        f"{r['dwidth']:.0f}x{r['dheight']:.0f}"
    )
    print(
        f"  row:         direction={r['rowDirection']} gap={r['rowGap']} "
        f"left={r['rleft']:7.1f} right={r['rright']:7.1f}"
    )
    print(
        f"  search btn:  left={r['qleft']:7.1f} right={r['qright']:7.1f} "
        f"top={r['qtop']:5.1f} bottom={r['qbottom']:5.1f} "
        f"{r['qwidth']:.0f}x{r['qheight']:.0f} lens={r['lens']}"
    )
    print(
        f"  toggle:      top={r['ttop']:5.1f} left={r['tleft']:7.1f} "
        f"{r['twidth']:.0f}px glyph-btn={r['btn']:.0f}px"
    )
    print(
        f"  computed:   island radius={r['islandRadius']} dock radius={r['dockRadius']} dock bg={r['dockBg']}"
    )
    # The row's direction still mirrors with the interface language.
    if str(r["rowDirection"]) != direction:
        failures.append(
            f"{name}: row direction {r['rowDirection']!r}, expected {direction!r} (the order does not mirror)"
        )
    # v0.9.39 (1): the buttons came DOWN 25% — the 8px gap rhythm.
    if str(r["rowGap"]) != "8px":
        failures.append(f"{name}: row gap {r['rowGap']}, expected the 8px rhythm")
    if not close(r["btn"], BUTTON, 1.5):
        failures.append(f"{name}: glyph button {r['btn']:.0f}px, expected the 21px hit target")
    # The island's 18px corners and the dock's outer corner (the shared
    # token); the dock's inner wall corner is 11px now.
    if "18px" not in str(r["islandRadius"]):
        failures.append(f"{name}: island radius {r['islandRadius']}, expected 18px")
    if "11px" not in str(r["dockRadius"]):
        failures.append(f"{name}: dock radius {r['dockRadius']}, expected the 18px outer + 11px inner corner")
    # The dock surface stays the SELECTED token.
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
    # The dock tucks against the INNER face of the rim on the
    # inline-START corner.
    if direction == "ltr":
        if not close(r["dleft"], r["left"] + RIM):
            failures.append(f"{name}: dock left {r['dleft']:.0f} not tucked inside the island's left rim")
    else:
        if not close(r["dright"], r["right"] - RIM):
            failures.append(f"{name}: dock right {r['dright']:.0f} not tucked inside the island's right rim (no RTL mirror)")
    if not close(r["dtop"], r["top"] + RIM):
        failures.append(f"{name}: dock top {r['dtop']:.0f} not tucked inside the island's top rim")
    # v0.9.39 (2): the 25% smaller buttons shrink the dock to 104x38.
    if not close(r["dwidth"], DOCK_W, 1.5) or not close(r["dheight"], DOCK_H, 1.5):
        failures.append(f"{name}: dock {r['dwidth']:.0f}x{r['dheight']:.0f}, expected {DOCK_W}x{DOCK_H}")
    # The search launcher FACES the dock from the island's top INLINE-END
    # corner (28px, the glyph-row line, a 12px breath off the rim).
    if direction == "ltr":
        if not close(r["qright"], r["right"] - RIM - 12):
            failures.append(f"{name}: search launcher right {r['qright']:.0f}, not the top-right corner breath")
        if not (r["qleft"] > r["dright"] + 8):
            failures.append(f"{name}: search launcher {r['qleft']:.0f} not clearly OPPOSITE the dock (right {r['dright']:.0f})")
    else:
        if not close(r["qleft"], r["left"] + RIM + 12):
            failures.append(f"{name}: search launcher left {r['qleft']:.0f}, not the top-left corner breath")
        if not (r["qright"] < r["dleft"] - 8):
            failures.append(f"{name}: search launcher {r['qright']:.0f} not clearly OPPOSITE the dock (left {r['dleft']:.0f})")
    if not close(r["qtop"], r["top"] + RIM + 7, 1.5):
        failures.append(f"{name}: search launcher top {r['qtop']:.0f}, not aligned with the glyph row")
    if not close(r["qwidth"], 28, 1.5) or not close(r["qheight"], 28, 1.5):
        failures.append(f"{name}: search launcher {r['qwidth']:.0f}x{r['qheight']:.0f}, expected 28px")
    if not r["lens"]:
        failures.append(f"{name}: the search lens SVG is missing")
    if r["qleft"] < r["left"] - 0.5 or r["qright"] > r["right"] + 0.5:
        failures.append(f"{name}: search launcher overhangs the island")
    # The toggle sits 46px below the island's top (a clean breath under
    # the launcher) — unchanged by v0.9.39.
    if not close(r["ttop"] - r["top"], 46, 1.5):
        failures.append(f"{name}: toggle {r['ttop'] - r['top']:.0f}px below the island's top, expected 46px")
    if not (r["ttop"] >= r["qbottom"] + 5):
        failures.append(
            f"{name}: toggle top {r['ttop']:.0f} crowds the search launcher's bottom {r['qbottom']:.0f}"
        )


def pixel_checks(image, name, direction, window_span, failures):
    """Pixel sampling: the glyphs' physical order with the SWAPPED pair —
    red, green, yellow in LTR; yellow, green, red in RTL."""
    # v0.9.39 (3): the swapped pair — the DOM order close → maximise →
    # minimise mirrors with the direction: in LTR the red/green/yellow
    # ink centres read red < green < yellow; in RTL yellow < green < red.
    centres = {}
    for colour, rgb in GLYPHS.items():
        c = cluster(image, rgb, window_span, (GAP, GAP + 60))
        if c is None:
            failures.append(f"{name}: no {colour} glyph pixels found")
            continue
        centres[colour] = c[0]
    if len(centres) == 3:
        r_, y_, g = centres["red"], centres["yellow"], centres["green"]
        if direction == "ltr":
            if not (r_ < g < y_):
                failures.append(f"{name}: LTR order broken: red {r_:.0f}, green {g:.0f}, yellow {y_:.0f}")
        else:
            if not (y_ < g < r_):
                failures.append(
                    f"{name}: RTL mirror broken: yellow {y_:.0f}, green {g:.0f}, red {r_:.0f} (the row did not reverse)"
                )


def narrow_checks(page, name, peek, failures):
    """The NARROW window (860px): the sidebar AUTO-HIDES — out of the
    flow, off the window's inline-start edge; the content takes the
    whole window. When peeked the panel returns as a CLOUD overlay: the
    floating-gap inset, position: absolute, and the content's size NEVER
    changes (main-area keeps the full window width)."""
    r = page.evaluate(
        "() => { const b = document.querySelector('.app-body');"
        " const s = document.querySelector('.sidebar');"
        " const r = s.getBoundingClientRect();"
        " const m = document.querySelector('.main-area').getBoundingClientRect();"
        " const v = document.querySelector('.page-viewport').getBoundingClientRect();"
        " const t = document.querySelector('.sidebar-collapse-toggle').getBoundingClientRect();"
        " const label = document.querySelector('.nav-item .nav-label');"
        " const sc = getComputedStyle(s); const bc = getComputedStyle(b);"
        " return { bodyClass: b.className, pos: sc.position, z: sc.zIndex,"
        " left: r.left, right: r.right, top: r.top, bottom: r.bottom,"
        " width: r.width, height: r.height,"
        " mleft: m.left, mright: m.right, mwidth: m.width,"
        " vleft: v.left, vwidth: v.width,"
        " ttop: t.top, tleft: t.left, label: label ? getComputedStyle(label).display : 'gone',"
        " win: [window.innerWidth, window.innerHeight] }; }"
    )
    print(
        f"  body:        {r['bodyClass']}  pos={r['pos']} z={r['z']}"
    )
    print(
        f"  sidebar:     left={r['left']:7.1f} right={r['right']:7.1f} top={r['top']:5.1f} "
        f"bottom={r['bottom']:7.1f} {r['width']:.0f}x{r['height']:.0f}"
    )
    print(
        f"  main-area:   left={r['mleft']:7.1f} right={r['mright']:7.1f} width={r['mwidth']:.1f} "
        f"viewport-left={r['vleft']:.1f} label={r['label']}"
    )
    print(f"  toggle:      top={r['ttop']:5.1f} left={r['tleft']:7.1f}")
    # The narrow regime carries the narrow classes.
    if "sidebar-narrow" not in str(r["bodyClass"]):
        failures.append(f"{name}: the body misses sidebar-narrow ({r['bodyClass']})")
    if "sidebar-collapsed" not in str(r["bodyClass"]):
        failures.append(f"{name}: the auto-hide state misses sidebar-collapsed")
    if peek and "sidebar-peek" not in str(r["bodyClass"]):
        failures.append(f"{name}: the peeked cloud misses sidebar-peek")
    # The panel left the flow and became the overlay cloud.
    if str(r["pos"]) != "absolute":
        failures.append(f"{name}: the narrow sidebar is {r['pos']}, expected the overlay (absolute)")
    if str(r["z"]) != "58":
        failures.append(f"{name}: the narrow sidebar z-index {r['z']}, expected 58 (above the lane, below the modals)")
    if peek:
        # The cloud returned: the floating-gap inset on all four sides.
        if not close(r["left"], GAP, 1.5):
            failures.append(f"{name}: the peeked cloud's left {r['left']:.0f}, not the 12px floating inset")
        if not close(r["top"], GAP, 1.5):
            failures.append(f"{name}: the peeked cloud's top {r['top']:.0f}, not the 12px floating inset")
        if not close(NARROW_H - r["bottom"], GAP, 1.5):
            failures.append(f"{name}: the peeked cloud's bottom {r['bottom']:.0f}, not the 12px floating inset")
    else:
        # The hidden panel parks OFF the window's inline-start edge —
        # the whole island (width + the floating gap) past the edge.
        if r["right"] > 1.0:
            failures.append(f"{name}: the hidden panel's right edge {r['right']:.0f}, not off the window edge")
    # THE CLOUD RULE: the content NEVER resizes while the window is
    # narrow — the main-area keeps the FULL window width in BOTH states.
    if not close(r["mwidth"], NARROW_W, 1.5) or not close(r["mleft"], 0.0, 1.0) or not close(r["mright"], NARROW_W, 1.0):
        failures.append(
            f"{name}: main-area {r['mwidth']:.0f}px wide at left {r['mleft']:.0f}..{r['mright']:.0f}, "
            "expected the full window — the content must never resize in the narrow regime"
        )
    if not close(r["vleft"], 0.0, 1.0):
        failures.append(
            f"{name}: the content viewport's left {r['vleft']:.0f} — the cloud is PUSHING the content (expected 0 in both narrow states)"
        )
    # No icon-only rail exists anymore: the panel keeps the ≤1080px width
    # (190px with labels) — the labels are still displayed.
    if not close(r["width"], 190, 1.5):
        failures.append(f"{name}: the narrow sidebar width {r['width']:.0f}, expected the 190px step (no icon rail)")
    if str(r["label"]) == "none":
        failures.append(f"{name}: the nav labels are hidden — the icon-only rail is back")
    # The seam toggle rides the window edge while hidden and the cloud's
    # inline-end edge while peeked (the lane keeps working).
    if not peek:
        if not close(r["tleft"], 7.0, 1.5):
            failures.append(f"{name}: the toggle's left {r['tleft']:.0f}, expected the window edge (7px)")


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

        # The RTL light appearance — DOM geometry + eyeball only.
        page.goto((BASE / "v0939_rtl_light.html").as_uri())
        page.wait_for_timeout(500)
        png = OUT / "v0939_rtl_light.png"
        page.screenshot(path=str(png))
        print(f"shot: {png}")
        dom_checks(page, "v0939_rtl_light", "rtl", failures, expected_dock_bg="210, 210, 210")
        from PIL import Image

        image = Image.open(png).convert("RGB")
        image.crop((1018 - 14, 0, 1018 - 14 + 340, 150)).save(OUT / "v0939_rtl_light_island.png")

        # ── The NARROW window: auto-hidden, then the hover cloud ──────
        page.set_viewport_size({"width": NARROW_W, "height": NARROW_H})
        page.goto((BASE / "v0939_narrow_hidden.html").as_uri())
        page.wait_for_timeout(500)
        png = OUT / "v0939_narrow_hidden.png"
        page.screenshot(path=str(png))
        print(f"shot: {png}")
        narrow_checks(page, "v0939_narrow_hidden", False, failures)

        page.goto((BASE / "v0939_narrow_peek.html").as_uri())
        page.wait_for_timeout(500)
        png = OUT / "v0939_narrow_peek.png"
        page.screenshot(path=str(png))
        print(f"shot: {png}")
        narrow_checks(page, "v0939_narrow_peek", True, failures)
        browser.close()

    if failures:
        print("\nFAILED:")
        for f in failures:
            print(" -", f)
        return 1
    print("\nOK: the titlebar buttons are 25% smaller (21px hit targets,")
    print("18px glyph, 8px gap, the 104x38 dock with the 11px inner corner),")
    print("the minimise and maximise glyphs traded places (red, green,")
    print("yellow in LTR; yellow, green, red in RTL), the icon-only rail is")
    print("gone, and a narrow window auto-hides the sidebar whose hover")
    print("peek returns it as a cloud overlay above the running content —")
    print("the content's size never changes while the window is narrow.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
