#!/usr/bin/env python3
"""v0.9.99 visual verification — Playwright screenshots of the cat
colony (island + content), the rain, the snow, the behaviour gallery
and the pat demo.

Usage: python3 scripts/preview/v0999_shots.py
"""
from pathlib import Path

from playwright.sync_api import sync_playwright

HERE = Path(__file__).parent
OUT = HERE / "v0999_shots"
OUT.mkdir(exist_ok=True)
FINAL = Path("/home/z/my-project/download/sakura_v0999_colony_weather.png")


def main() -> None:
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        page = browser.new_page(viewport={"width": 1120, "height": 900}, device_scale_factor=1)
        page.goto((HERE / "v0999_preview.html").as_uri())

        # Full page — every stage.
        page.screenshot(path=str(OUT / "v0999_full.png"), full_page=True)

        # The individual stages.
        seas = page.locator(".sea")
        for index in range(seas.count()):
            seas.nth(index).screenshot(path=str(OUT / f"v0999_stage_{index + 1}.png"))

        # The behaviour gallery + the pat demo.
        page.locator(".row").nth(2).screenshot(path=str(OUT / "v0999_gallery.png"))
        page.locator(".pat-demo").screenshot(path=str(OUT / "v0999_pat.png"))

        browser.close()

    # The delivery shot: the full page.
    FINAL.write_bytes((OUT / "v0999_full.png").read_bytes())
    print(f"saved {len(list(OUT.glob('*.png')))} shots; delivery: {FINAL}")


if __name__ == "__main__":
    main()
