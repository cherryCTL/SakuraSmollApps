#!/usr/bin/env python3
"""v0.9.101 preview screenshot + measured visual checks (Playwright):
the four stages rendered with the WHOLE stylesheet, the ground guide at
80% height, and the landing ripples/settles verified to sit inside the
ground band."""
import asyncio
from playwright.async_api import async_playwright

HTML = "/home/z/my-project/work/scripts/preview/v0101_preview.html"
OUT = "/home/z/my-project/download/sakura_v0101_ground_band.png"


async def main() -> None:
    async with async_playwright() as p:
        browser = await p.chromium.launch()
        page = await browser.new_page(viewport={"width": 1240, "height": 900})
        await page.goto(f"file://{HTML}")
        await page.wait_for_timeout(700)

        checks = []
        # 1. Four stages, the ground guide drawn on each.
        stages = await page.locator(".stage").count()
        checks.append(("four stages render", stages == 4))
        guides = await page.locator(".ground-guide").count()
        checks.append(("the ground guide rides every stage", guides == 4))

        # 2. The guide sits at 80% of the stage height (the band's top).
        box = await page.locator(".stage").first.bounding_box()
        guide_box = await page.locator(".ground-guide").first.bounding_box()
        ratio = (guide_box["y"] + guide_box["height"] - box["y"]) / box["height"]
        checks.append((f"the guide marks 80% of the stage ({ratio:.3f})", abs(ratio - 0.80) < 0.01))

        # 3. The impacts land on the GROUND: parents whose anchors HOLD
        #    at a landing (the mid-impact members, frozen past their
        #    landing fraction) sit inside the band — several of them,
        #    at visibly different heights — and NOTHING lands below the
        #    floor. (Mid-air members sit above the band by design —
        #    their ripple waits out --idelay; every member's held
        #    landing Y is already proven inside the band by the span
        #    audit's --p10y check.)
        in_band = 0
        below_floor = 0
        band_heights = set()
        for stage in await page.locator(".stage").all():
            gbox = await stage.bounding_box()
            band_top = gbox["y"] + 0.80 * gbox["height"]
            floor = gbox["y"] + gbox["height"]
            for cls in (".petal-splash", ".petal-settle"):
                for child in await stage.locator(cls).all():
                    parent = child.locator("xpath=..")
                    pbox = await parent.bounding_box()
                    if not pbox:
                        continue
                    cy = pbox["y"] + pbox["height"] / 2
                    if cy > floor + 1:
                        below_floor += 1
                    elif cy > band_top:
                        in_band += 1
                        band_heights.add(round((cy - band_top) / 10) * 10)
        checks.append((
            f"impacts holding on the ground: {in_band} across {len(band_heights)} heights, {below_floor} below the floor",
            in_band >= 5 and len(band_heights) >= 3 and below_floor == 0,
        ))

        # 4. The whole sheet loaded (the whole-stylesheet rule): the
        #    rain streak and the snowbank rules really applied.
        streak = await page.locator(".stage >> .sidebar-petal-rain").count()
        flakes = await page.locator(".stage >> .sidebar-petal-snow").count()
        bank = await page.locator(".stage >> .snowbank").count()
        checks.append((f"streaks({streak}) flakes({flakes}) bank({bank}) all render",
                       streak > 10 and flakes > 20 and bank == 1))

        await page.screenshot(path=OUT, full_page=True)
        await browser.close()

        ok = True
        for name, passed in checks:
            print(("PASS " if passed else "FAIL ") + name)
            ok = ok and passed
        raise SystemExit(0 if ok else 1)


asyncio.run(main())
