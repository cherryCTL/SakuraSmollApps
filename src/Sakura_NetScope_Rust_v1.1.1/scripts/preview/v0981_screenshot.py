#!/usr/bin/env python3
"""v0.9.81 visual verification — Playwright screenshots of the monitoring
manage islands, the VPN section rework (chips / pills / headings), the
add-prefix dialog, the sound-customize rename and the search tooltip fix.

Usage: python3 scripts/preview/v0981_screenshot.py
"""
from pathlib import Path
from playwright.sync_api import sync_playwright

HERE = Path(__file__).parent
OUT = HERE / "v0981_shots"
OUT.mkdir(exist_ok=True)


def main() -> None:
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        page = browser.new_page(viewport={"width": 1040, "height": 900}, device_scale_factor=1)
        page.goto((HERE / "v0981_monitoring_vpn_preview.html").as_uri())

        # Full page — every stage.
        page.screenshot(path=str(OUT / "v0981_full.png"), full_page=True)

        # Per-stage crops.
        stages = page.locator("#stage > .fakeviewport")
        count = stages.count()
        for index in range(count):
            stages.nth(index).screenshot(path=str(OUT / f"v0981_stage_{index + 1}.png"))

        # Closeup: the manage island's toolbar line + add row.
        page.locator(".manage-grid").first.screenshot(path=str(OUT / "v0981_manage_grid.png"))

        # Closeup: the VPN proxy island with the highlighted default chip.
        page.locator(".proxy-island").first.screenshot(path=str(OUT / "v0981_proxy_island.png"))

        # Closeup: the open right-click chip menu.
        page.locator(".proxy-chip-menu").first.screenshot(path=str(OUT / "v0981_chip_menu.png"))

        # Closeup: the search launcher's open tooltip + the seam toggle.
        page.locator(".sidebar").screenshot(path=str(OUT / "v0981_search_tooltip.png"))

        browser.close()
        print(f"saved {len(list(OUT.glob('*.png')))} shots to {OUT}")


if __name__ == "__main__":
    main()
