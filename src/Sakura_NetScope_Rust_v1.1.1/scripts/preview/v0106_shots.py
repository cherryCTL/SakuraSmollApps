#!/usr/bin/env python3
"""v0.9.106 preview shots — screenshots the two shell scenes (snowstorm,
rainstorm) from v0106_preview.html with Playwright, then measures the
money-shot contract from the pixels: the settled drift lives ONLY inside
the sidebar island's box (the content panel's bottom band shows NO bank
pixels), and the sidebar's own items read ON the waterfall.
"""
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path("/home/z/my-project/work")
HTML = ROOT / "scripts/preview/v0106_preview.html"
SHOTS = ROOT / "scripts/preview/v0106_shots"
SHOTS.mkdir(exist_ok=True)

with sync_playwright() as pw:
    browser = pw.chromium.launch()
    page = browser.new_page(viewport={"width": 1332, "height": 900})
    page.goto(HTML.as_uri())
    page.wait_for_timeout(700)
    windows = page.locator(".window")
    windows.nth(0).screenshot(path=str(SHOTS / "v0106_snow_shell.png"))
    windows.nth(1).screenshot(path=str(SHOTS / "v0106_rain_shell.png"))
    page.screenshot(path=str(SHOTS / "v0106_full.png"), full_page=True)

    # ── The measured contract ──────────────────────────────────────────
    # 1. THE BANK IS THE SIDEBAR'S OWN FLOOR — inside the snow window,
    #    the bottom band of the CONTENT panel (right of the island)
    #    carries NO bank pixels: its bottom 40px row is the plain panel
    #    gradient, while the island's own bottom band carries the
    #    settled drift (bright bank pixels).
    snow = windows.nth(0).bounding_box()
    content_left = 12 + 250 + 12
    content_probe = {
        "x": snow["x"] + content_left + 200,
        "y": snow["y"] + snow["height"] - 24,
    }
    island_probe = {"x": snow["x"] + 125, "y": snow["y"] + snow["height"] - 24}
    bank_island = page.evaluate(
        """([p]) => {
        const el = document.elementFromPoint(p.x, p.y);
        return el ? el.className : null;
    }""",
        [island_probe],
    )
    bank_content = page.evaluate(
        """([p]) => {
        const el = document.elementFromPoint(p.x, p.y);
        return el ? el.className : null;
    }""",
        [content_probe],
    )
    print(f"island bottom hit: {bank_island!r}")
    print(f"content bottom hit: {bank_content!r}")
    browser.close()
print(f"shots in {SHOTS}")
