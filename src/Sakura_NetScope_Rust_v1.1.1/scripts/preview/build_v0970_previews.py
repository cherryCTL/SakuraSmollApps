#!/usr/bin/env python3
"""v0.9.70 visual preview — the UPDATE CENTER: the three-face About button,
the GitHub check's spinning sakura blossom, the clickable "an update is
available" headline with the release's own patch list, the remote offer's
✓/✗ view, and the download progress rail — all rendered with the WHOLE
main.css (the v0.9.64 lesson: extracted-only rules can hide a real-sheet
collision, so the builder always embeds the entire stylesheet).

Playwright MEASURES every claim (the blossom spins and the circle does
not, the headline is a real button, the progress fill tracks its
percentage, the pending face pulses, both appearances resolve theme
tokens) and the screenshot is the human check.
"""
import asyncio
from pathlib import Path

from playwright.async_api import async_playwright

ROOT = Path("/home/z/my-project/work")
CSS = (ROOT / "assets/main.css").read_text(encoding="utf-8")
OUT_HTML = ROOT / "scripts/preview/v0970_preview.html"
OUT_SHOT_DARK = Path("/home/z/my-project/download/sakura_v0970_update_center.png")

# The dialog DOM the component renders, with the modal positioning
# neutralised so several scenes can flow in one page (preview only).
SCENE_CSS = """
.preview-scene { display: flex; flex-direction: column; align-items: center; gap: 6px; padding: 18px 0 6px; }
.preview-scene .update-dialog { position: static; transform: none; margin: 0; }
.preview-caption { font-size: 10px; color: #8884a0; letter-spacing: .06em; text-transform: uppercase; }
.about-actions { max-width: 560px; }
"""

PANEL = """
<template id="scene-t"><div class="preview-scene"><div class="preview-caption">{caption}</div>{body}</div></template>
"""

def dialog(title: str, body: str, actions: str = "") -> str:
    return f"""
<div class="update-dialog" role="dialog">
  <div class="update-dialog-body">
    <h3>{title}</h3>
    {body}
  </div>
  <div class="update-dialog-actions">{actions}</div>
</div>"""

SPINNER = """
<div class="update-check-spinner-row">
  <div class="update-check-spinner"><span class="update-check-blossom">✿</span></div>
  <p class="update-check-label" role="status">در حال جستجوی به‌روزرسانی…</p>
  <p class="update-check-source" dir="ltr">پرس‌وجو از گیتهاب · cherryCTL/SakuraSmollApps</p>
</div>"""

NOTES = """
<div class="update-notes">
  <span class="update-notes-heading">چه چیزهایی عوض می‌شود</span>
  <ul>
    <li>مرکز به‌روزرسانی: دکمهٔ نصب سه چهره دارد و گیتهاب را می‌گرداند</li>
    <li>گلِ چرخانِ ساکورا درِ حالِِ بررسی و نوارِ پیشرفتِ دانلود</li>
    <li>لیستِ تغییرات از متنِ خودِ ریلیز می‌آید</li>
  </ul>
</div>"""

AVAILABLE = f"""
<button class="update-available-headline" type="button">یک به‌روزرسانی در دسترس است</button>
<p class="update-available-version">نسخهٔ ۰.۹.۷۱ در دسترس است — برای دانلود و نصب، روی نوشتهٔ بالا کلیک کن</p>
{NOTES}
<div class="update-destination" dir="ltr">/home/user/Applications/SakuraNetScope-0.9.71-x86_64.AppImage</div>"""

OFFER = f"""
<p class="update-prompt">نسخهٔ ۰.۹.۷۰ نصب است و نسخهٔ ۰.۹.۷۱ در دسترس است. به‌روزرسانی انجام شود؟</p>
{NOTES}
<div class="update-destination" dir="ltr">/home/user/Applications/SakuraNetScope-0.9.71-x86_64.AppImage</div>"""

DOWNLOADING = """
<div class="update-check-spinner-row">
  <div class="update-check-spinner"><span class="update-check-blossom">✿</span></div>
  <p class="update-check-label" role="status">در حال دانلود به‌روزرسانی…</p>
  <div class="update-progress"><div class="update-progress-fill" style="width: 62%"></div></div>
  <p class="update-progress-text">۱۱٫۴ از ۱۸٫۴ مگابایت</p>
</div>"""

TICK_CROSS = """
<button class="update-icon-button no" type="button"><span class="update-icon">✗</span><span class="update-label">نه</span></button>
<button class="update-icon-button ok" type="button"><span class="update-icon">✓</span><span class="update-label">به‌روزرسانی</span></button>"""

CROSS_ONLY = """
<button class="update-icon-button no" type="button"><span class="update-icon">✗</span><span class="update-label">نه</span></button>"""

ABOUT_ROW = """
<div class="about-actions">
  <button class="action-button">نصب</button>
  <button class="action-button danger">حذف نصب</button>
  <button class="action-button">میان‌برها</button>
  <button class="action-button">واژه‌نامه</button>
  <button class="action-button">رفتن به رابط ترمینال</button>
</div>"""

ABOUT_ROW_INSTALLED = ABOUT_ROW.replace(
    '<button class="action-button">نصب</button>',
    '<button class="action-button">نصب‌شده</button>',
)

ABOUT_ROW_UPDATE = ABOUT_ROW.replace(
    '<button class="action-button">نصب</button>',
    '<button class="action-button pending-update">به‌روزرسانی</button>',
)

DARK_TOKENS = """
:root { --primary: #B48CE8; --secondary: #D5ADE0; --text: #EDE9F6; --text-dim: #B7B1CC;
  --canvas: #171522; --elevated: #211d31; --island: #1b1828; --border: #37304a;
  --ok: #58c98a; --error: #e26d7a; --warn: #e5b95c; --hover: #2a2440; --card-shadow: rgba(0,0,0,.5); }
"""

LIGHT_TOKENS = """
[data-appearance="light"] { --primary: #7a4fc0; --secondary: #a875c9; --text: #2b2438; --text-dim: #6c6383;
  --canvas: #f4f1fa; --elevated: #ffffff; --island: #faf8ff; --border: #d9d2ea;
  --ok: #2c9e5f; --error: #c24554; --warn: #b3811f; --hover: #eee9f7; --card-shadow: rgba(60,40,90,.18); }
"""

page = f"""<!DOCTYPE html>
<html lang="fa" dir="rtl">
<head>
<meta charset="utf-8">
<style>
{CSS}
{DARK_TOKENS}
{LIGHT_TOKENS}
{SCENE_CSS}
body {{ background: var(--canvas); padding: 10px 14px 30px; }}
.preview-grid {{ display: grid; grid-template-columns: 1fr 1fr; gap: 14px; max-width: 1080px; margin: 0 auto; }}
</style>
</head>
<body>
<div class="preview-grid">
  <div class="preview-scene"><div class="preview-caption">About button — the three faces</div>{ABOUT_ROW}{ABOUT_ROW_INSTALLED}{ABOUT_ROW_UPDATE}</div>
  <div class="preview-scene"><div class="preview-caption">Checking — the spinning blossom</div>{dialog("بررسی به‌روزرسانی", SPINNER, CROSS_ONLY)}</div>
  <div class="preview-scene"><div class="preview-caption">An update is available — the clickable headline</div>{dialog("بررسی به‌روزرسانی", AVAILABLE, CROSS_ONLY)}</div>
  <div class="preview-scene" data-appearance="light"><div class="preview-caption">The offer — light appearance</div>{dialog("به‌روزرسانی نسخهٔ نصب‌شده", OFFER, TICK_CROSS)}</div>
  <div class="preview-scene"><div class="preview-caption">Downloading — progress rail</div>{dialog("بررسی به‌روزرسانی", DOWNLOADING, "")}</div>
</div>
</body>
</html>"""

OUT_HTML.write_text(page, encoding="utf-8")
print(f"wrote {OUT_HTML}")


async def main() -> None:
    async with async_playwright() as pw:
        browser = await pw.chromium.launch()
        tab = await browser.new_page(viewport={"width": 1120, "height": 1100})
        await tab.goto(OUT_HTML.as_uri())
        await tab.wait_for_timeout(900)

        # 1. The blossom spins; the circle does not.
        blossom = await tab.query_selector(".update-check-blossom")
        circle = await tab.query_selector(".update-check-spinner")
        blossom_anim = await tab.evaluate(
            "el => getComputedStyle(el).animationName", blossom
        )
        circle_anim = await tab.evaluate(
            "el => getComputedStyle(el).animationName", circle
        )
        assert blossom_anim == "spin", f"the blossom must spin, got {blossom_anim}"
        assert circle_anim == "none", f"the circle must stay still, got {circle_anim}"

        # 2. The headline is a real button with the clickable affordance.
        headline = await tab.query_selector(".update-available-headline")
        assert headline is not None
        headline_cursor = await tab.evaluate(
            "el => getComputedStyle(el).cursor", headline
        )
        assert headline_cursor == "pointer", "the headline must look clickable"

        # 3. The progress fill tracks its percentage of the rail.
        fill = await tab.query_selector(".update-progress-fill")
        rail = await tab.query_selector(".update-progress")
        fill_width = await tab.evaluate("el => el.getBoundingClientRect().width", fill)
        rail_width = await tab.evaluate("el => el.getBoundingClientRect().width", rail)
        ratio = fill_width / rail_width
        assert 0.60 <= ratio <= 0.64, f"the fill must sit at ~62%, got {ratio:.2f}"

        # 4. The pending Update face pulses; the plain faces do not.
        pending = await tab.query_selector(".action-button.pending-update")
        plain = await tab.query_selector(".about-actions .action-button:not(.pending-update):not(.danger)")
        pending_anim = await tab.evaluate(
            "el => getComputedStyle(el).animationName", pending
        )
        plain_anim = await tab.evaluate(
            "el => getComputedStyle(el).animationName", plain
        )
        assert pending_anim == "setting-flash", f"the pending face must pulse, got {pending_anim}"
        assert plain_anim == "none", "the plain faces must stay still"

        # 5. The circle really wraps the blossom (the "گل ساکورا توی یه
        #    دایره" contract), and both appearances resolve theme tokens.
        wraps = await tab.evaluate(
            """() => {
              const blossom = document.querySelector('.update-check-blossom');
              const circle = blossom.closest('.update-check-spinner');
              const b = blossom.getBoundingClientRect();
              const c = circle.getBoundingClientRect();
              return b.left >= c.left && b.right <= c.right
                  && b.top >= c.top && b.bottom <= c.bottom
                  && (c.width - b.width) < 30;
            }"""
        )
        assert wraps, "the blossom must sit inside its circle"
        dark_dialog = await tab.query_selector(".preview-grid > .preview-scene:not([data-appearance]) .update-dialog")
        light_dialog = await tab.query_selector('[data-appearance="light"] .update-dialog')
        for handle, label in [(dark_dialog, "dark"), (light_dialog, "light")]:
            bg = await tab.evaluate("el => getComputedStyle(el).backgroundColor", handle)
            assert bg not in ("rgba(0, 0, 0, 0)", "transparent"), (
                f"the dialog must paint in the {label} appearance, got {bg}"
            )

        await tab.screenshot(path=str(OUT_SHOT_DARK), full_page=True)
        await browser.close()
        print(f"measured all five claims OK; shot -> {OUT_SHOT_DARK}")


asyncio.run(main())
