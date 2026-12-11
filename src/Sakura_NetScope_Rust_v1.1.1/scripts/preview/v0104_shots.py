#!/usr/bin/env python3
"""v0.9.104 visual verification — Playwright screenshots of the
theme-driven weather ink: the light theme's snow, blizzard + bank,
storm + bolt, and the dark blizzard side-by-side.

Usage: python3 scripts/preview/v0104_shots.py
"""
from pathlib import Path

from playwright.sync_api import sync_playwright

HERE = Path(__file__).parent
OUT = HERE / "v0104_shots"
OUT.mkdir(exist_ok=True)
FINAL = Path("/home/z/my-project/download/sakura_v0104_theme_weather_ink.png")


def main() -> None:
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        page = browser.new_page(viewport={"width": 1280, "height": 900}, device_scale_factor=1)
        page.goto((HERE / "v0104_preview.html").as_uri())

        # Full page — every stage.
        page.screenshot(path=str(OUT / "v0104_full.png"), full_page=True)

        # The individual stages.
        stages = page.locator(".stage")
        for index in range(stages.count()):
            stages.nth(index).screenshot(path=str(OUT / f"v0104_stage_{index + 1}.png"))

        browser.close()

    # The delivery shot: a clean 2x2 grid of the four stages (the
    # full-page screenshot lets the wide headings wrap the stages, and
    # a wrapped flex row read as "cut off" to the first field check).
    from PIL import Image, ImageDraw

    labels = [
        "LIGHT - calm snow",
        "LIGHT - blizzard + bank",
        "LIGHT - storm + bolt",
        "DARK - blizzard (comparison)",
    ]
    imgs = [Image.open(OUT / f"v0104_stage_{i}.png").convert("RGB") for i in range(1, 5)]
    w, h = imgs[0].size
    pad, label_h = 30, 44
    grid = Image.new("RGB", (w * 2 + pad * 3, (h + label_h) * 2 + pad * 3), (233, 231, 238))
    draw = ImageDraw.Draw(grid)
    for i, (im, label) in enumerate(zip(imgs, labels)):
        x = pad + (i % 2) * (w + pad)
        y = pad + (i // 2) * (h + label_h + pad)
        draw.text((x, y + 6), label, fill=(216, 207, 232) if i == 3 else (55, 53, 75))
        grid.paste(im, (x, y + label_h))
    grid.save(FINAL)
    print(f"saved {len(list(OUT.glob('*.png')))} shots; delivery: {FINAL}")


if __name__ == "__main__":
    main()
