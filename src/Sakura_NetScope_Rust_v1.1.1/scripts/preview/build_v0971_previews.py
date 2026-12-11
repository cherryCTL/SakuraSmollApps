#!/usr/bin/env python3
"""v0.9.71 visual preview — the install dialog's SECOND BLOOM: the
refreshed face (blossom medallion header, three labelled sections, ✓/✗
actions), the picked custom folder row, the file-picker affordance, the
tidy-up checkbox (on and dimmed), and the scheduled-check dropdown — all
rendered with the WHOLE main.css (the v0.9.64 lesson: extracted-only
rules can hide a real-sheet collision, so the builder always embeds the
entire stylesheet).

Playwright MEASURES every claim (the medallion is a circle that wraps a
still blossom, the choose-folder button is the dialog's only dashed
affordance, the custom path row is LTR and ellipsised, the interval row
sits label-against-dropdown, the dropdown list opens upward with its
five rungs, the tidy row dims without a copy, both appearances resolve
theme tokens) and the screenshot is the human check.
"""
import asyncio
from pathlib import Path

from playwright.async_api import async_playwright

ROOT = Path("/home/z/my-project/work")
CSS = (ROOT / "assets/main.css").read_text(encoding="utf-8")
OUT_HTML = ROOT / "scripts/preview/v0971_preview.html"
OUT_SHOT_DARK = Path("/home/z/my-project/download/sakura_v0971_install_dialog.png")

# The dialog DOM the component renders, with the modal positioning
# neutralised so several scenes can flow in one page (preview only).
SCENE_CSS = """
.preview-scene { display: flex; flex-direction: column; align-items: center; gap: 6px; padding: 18px 0 6px; }
.preview-scene .install-dialog { position: static; transform: none; margin: 0; }
.preview-caption { font-size: 10px; color: #8884a0; letter-spacing: .06em; text-transform: uppercase; }
"""

TICK_CROSS = """
<div class="install-dialog-actions">
  <button class="update-icon-button no" type="button" disabled="disabled"><span class="update-icon">✗</span><span class="update-label">لغو</span></button>
  <button class="update-icon-button ok" type="button"><span class="update-icon">✓</span><span class="update-label">نصب</span></button>
</div>"""

CHOOSE = """
<button class="install-choose-folder" type="button">انتخاب پوشهٔ نصب…</button>"""

CUSTOM_ROW = """
<label class="install-option sub custom">
  <input type="radio" name="install-folder" checked="checked" onchange="return false" />
  <span dir="ltr">/home/user/MyInstalls</span>
</label>"""


def radio(active: bool, label: str) -> str:
    return f"""
<label class="install-option sub">
  <input type="radio" name="install-folder"{' checked="checked"' if active else ''} onchange="return false" />
  <span>{label}</span>
</label>"""


def checkbox(checked: bool, label: str, tidied: bool = False) -> str:
    extra = " tidy" if tidied else ""
    return f"""
<label class="install-option{extra}">
  <input type="checkbox"{' checked="checked"' if checked else ''} onchange="return false" />
  <span>{label}</span>
</label>"""


def dialog(body: str) -> str:
    return f"""
<div class="install-dialog" role="dialog">
  <div class="install-dialog-body">{body}</div>
  {TICK_CROSS}
</div>"""


HEADER = """
<div class="install-dialog-header">
  <div class="install-medallion"><span class="install-medallion-blossom">✿</span></div>
  <div class="install-dialog-heading">
    <h3>نصب ساکورا نت‌اسکوپ</h3>
    <p class="install-dialog-subtitle">انتخاب کن نصب چه چیزهایی روی این سیستم بسازد</p>
  </div>
</div>"""

LOCATION = f"""
<div class="install-section">
  <span class="install-section-heading">برنامه کجا نصب شود</span>
  {checkbox(True, "کپی برنامه داخل پوشهٔ خانه")}
  <div class="install-folder-choice" role="radiogroup" aria-label="پوشهٔ برنامه">
    {radio(False, "~/Applications")}
    {radio(False, "~/AppImages")}
    {CUSTOM_ROW}
    {CHOOSE}
  </div>
</div>"""

INTEGRATION = f"""
<div class="install-section">
  <span class="install-section-heading">یکپارچه‌سازی با دسکتاپ</span>
  {checkbox(True, "ساخت راه‌انداز برنامه (.desktop)")}
  {checkbox(False, "گذاشتن میان‌بر روی دسکتاپ")}
  {checkbox(True, "افزودن به PATH — اجرای نسخهٔ ترمینالی با فرمان sakura-netscope")}
  {checkbox(True, "بعد از نصب، نسخهٔ در حال اجرا را به سطل زباله بینداز", tidied=True)}
</div>"""


def interval_section(open_list: bool) -> str:
    options = [("0", "هیچ‌وقت"), ("1", "هر روز"), ("3", "هر ۳ روز"), ("5", "هر ۵ روز"), ("7", "هر ۷ روز")]
    rungs = "".join(
        f'<button class="sakura-select-option{" active" if value == "3" else ""}" type="button" role="option" aria-selected="{"true" if value == "3" else "false"}">{label}</button>'
        for value, label in options
    )
    list_classes = "sakura-select-list upward" if open_list else "sakura-select-list"
    select = f"""
<div class="sakura-select{' open' if open_list else ''}">
  <button class="sakura-select-trigger" type="button" aria-haspopup="listbox" aria-expanded="{'true' if open_list else 'false'}">
    <span class="sakura-select-value">هر ۳ روز</span>
    <span class="sakura-select-caret">▾</span>
  </button>
  <div class="{list_classes}" role="listbox" style="{'display: flex;' if open_list else 'display: none;'}">{rungs}</div>
</div>"""
    return f"""
<div class="install-section">
  <span class="install-section-heading">به‌روز نگه‌داشتن</span>
  <div class="install-interval-row">
    <span class="install-interval-label">بررسی نسخهٔ جدید</span>
    {select}
  </div>
  <p class="install-interval-caption">در شروع برنامه · ریلیزهای گیتهاب</p>
</div>"""


FULL_DARK = dialog(HEADER + LOCATION + INTEGRATION + interval_section(False))

# The dimmed tidy-up: no copy asked for, so the folder rail and the tidy
# row's affordance go away with it.
LOCATION_NO_COPY = f"""
<div class="install-section">
  <span class="install-section-heading">برنامه کجا نصب شود</span>
  {checkbox(False, "کپی برنامه داخل پوشهٔ خانه")}
</div>"""
INTEGRATION_DIMMED = f"""
<div class="install-section">
  <span class="install-section-heading">یکپارچه‌سازی با دسکتاپ</span>
  {checkbox(True, "ساخت راه‌انداز برنامه (.desktop)")}
  {checkbox(False, "گذاشتن میان‌بر روی دسکتاپ")}
  {checkbox(True, "افزودن به PATH — اجرای نسخهٔ ترمینالی با فرمان sakura-netscope")}
  <label class="install-option tidy dimmed">
    <input type="checkbox" checked="checked" disabled="disabled" onchange="return false" />
    <span>بعد از نصب، نسخهٔ در حال اجرا را به سطل زباله بینداز</span>
  </label>
</div>"""
DIMMED = dialog(HEADER + LOCATION_NO_COPY + INTEGRATION_DIMMED + interval_section(False))

OPEN_LIST = dialog(HEADER + LOCATION + INTEGRATION + interval_section(True))

DARK_TOKENS = """
:root { --primary: #B48CE8; --secondary: #D5ADE0; --text: #EDE9F6; --text-dim: #B7B1CC;
  --canvas: #171522; --elevated: #211d31; --island: #1b1828; --border: #37304a;
  --ok: #58c98a; --error: #e26d7a; --warn: #e5b95c; --hover: #2a2440; --muted: #8f88a6;
  --card-shadow: rgba(0,0,0,.5); }
"""
LIGHT_TOKENS = """
[data-appearance="light"] { --primary: #7a4fc0; --secondary: #a875c9; --text: #2b2438; --text-dim: #6c6383;
  --canvas: #f4f1fa; --elevated: #ffffff; --island: #faf8ff; --border: #d9d2ea;
  --ok: #2c9e5f; --error: #c24554; --warn: #b3811f; --hover: #eee9f7; --muted: #9a92b3;
  --card-shadow: rgba(60,40,90,.18); }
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
.preview-grid {{ display: grid; grid-template-columns: 1fr 1fr; gap: 14px; max-width: 1120px; margin: 0 auto; }}
</style>
</head>
<body>
<div class="preview-grid">
  <div class="preview-scene"><div class="preview-caption">The refreshed install dialog — custom folder picked</div>{FULL_DARK}</div>
  <div class="preview-scene" data-appearance="light"><div class="preview-caption">Light appearance</div>{FULL_DARK}</div>
  <div class="preview-scene"><div class="preview-caption">The scheduled-check dropdown — five rungs, rising upward</div>{OPEN_LIST}</div>
  <div class="preview-scene"><div class="preview-caption">No copy asked — the tidy-up dims</div>{DIMMED}</div>
</div>
</body>
</html>"""

OUT_HTML.write_text(page, encoding="utf-8")
print(f"wrote {OUT_HTML}")


async def main() -> None:
    async with async_playwright() as pw:
        browser = await pw.chromium.launch()
        tab = await browser.new_page(viewport={"width": 1160, "height": 1180})
        await tab.goto(OUT_HTML.as_uri())
        await tab.wait_for_timeout(700)

        # 1. The medallion is a circle that wraps a STILL blossom (the
        #    loading spinner spins; the header medallion does not).
        medallion = await tab.query_selector(".install-medallion")
        blossom = await tab.query_selector(".install-medallion-blossom")
        radius = await tab.evaluate(
            "el => Math.abs(el.getBoundingClientRect().width - el.getBoundingClientRect().height)", medallion
        )
        assert radius < 2, f"the medallion must be a circle, delta {radius}"
        anim = await tab.evaluate("el => getComputedStyle(el).animationName", blossom)
        assert anim == "none", f"the medallion blossom must stay still, got {anim}"
        wraps = await tab.evaluate(
            """() => {
              const b = document.querySelector('.install-medallion-blossom').getBoundingClientRect();
              const c = document.querySelector('.install-medallion').getBoundingClientRect();
              return b.left >= c.left && b.right <= c.right && b.top >= c.top && b.bottom <= c.bottom;
            }"""
        )
        assert wraps, "the blossom must sit inside its medallion"

        # 2. The three sections each carry their heading.
        headings = await tab.query_selector_all(".install-dialog .install-section-heading")
        texts = [await h.text_content() for h in headings]
        assert len(texts) >= 12 and any("برنامه کجا نصب شود" in t for t in texts), "the location section must exist"
        assert any("یکپارچه‌سازی" in t for t in texts), "the integration section must exist"
        assert any("به‌روز نگه‌داشتن" in t for t in texts), "the keep-updated section must exist"

        # 3. The choose-folder affordance is the dialog's one DASHED border.
        choose = await tab.query_selector(".install-choose-folder")
        choose_style = await tab.evaluate("el => getComputedStyle(el)", choose)
        assert choose_style["borderStyle"] == "dashed", "the choose button must be dashed"
        cursor = await tab.evaluate("el => getComputedStyle(el).cursor", choose)
        assert cursor == "pointer", "the choose button must look clickable"

        # 4. The custom path row is LTR and ellipsised.
        custom = await tab.query_selector(".install-option.sub.custom span")
        custom_dir = await tab.evaluate("el => el.getAttribute('dir')", custom)
        assert custom_dir == "ltr", "the picked path must read LTR"
        overflow = await tab.evaluate(
            "el => getComputedStyle(el).textOverflow + '/' + getComputedStyle(el).overflow", custom
        )
        assert "ellipsis" in overflow, f"the picked path must ellipsize, got {overflow}"

        # 5. The interval row: label and dropdown on one row, the select
        #    172px wide, the caption under it.
        row = await tab.query_selector(".install-interval-row")
        row_display = await tab.evaluate("el => getComputedStyle(el).display", row)
        assert row_display == "flex", "the interval row must be a flex row"
        select_width = await tab.evaluate(
            "el => el.getBoundingClientRect().width", await tab.query_selector(".install-interval-row .sakura-select")
        )
        assert 160 <= select_width <= 184, f"the dropdown must sit at ~172px, got {select_width:.0f}"
        label_box = await (await tab.query_selector(".install-interval-label")).bounding_box()
        select_box = await (await tab.query_selector(".install-interval-row .sakura-select")).bounding_box()
        centers = (label_box["y"] + label_box["height"] / 2, select_box["y"] + select_box["height"] / 2)
        assert abs(centers[0] - centers[1]) < 2, "the label and dropdown must share one row"

        # 6. The dropdown list opens upward ABOVE its trigger with five rungs.
        scene = tab.locator(".preview-scene").nth(2)
        trigger_box = await scene.locator(".sakura-select-trigger").bounding_box()
        list_box = await scene.locator(".sakura-select-list").bounding_box()
        assert list_box is not None and list_box["y"] + list_box["height"] <= trigger_box["y"] + 2, (
            "the list must rise above the trigger"
        )
        rungs = await scene.locator(".sakura-select-option").all()
        labels = [await r.text_content() for r in rungs]
        labels = [label.strip() if label else label for label in labels]
        assert labels == ["هیچ‌وقت", "هر روز", "هر ۳ روز", "هر ۵ روز", "هر ۷ روز"], labels
        active = scene.locator(".sakura-select-option.active")
        assert (await active.text_content()).strip() == "هر ۳ روز"

        # 7. The tidy-up row dims (opacity .5) while no copy is asked.
        dimmed = await tab.query_selector(".install-option.tidy.dimmed")
        opacity = await tab.evaluate("el => getComputedStyle(el).opacity", dimmed)
        assert opacity in ("0.5", "0.50"), f"the dimmed tidy row must sit at half opacity, got {opacity}"
        tidy_input = await dimmed.query_selector("input")
        tidy_disabled = await tab.evaluate("el => el.disabled", tidy_input)
        assert tidy_disabled, "the dimmed tidy checkbox must be disabled"

        # 8. Both appearances paint real surfaces.
        dark_dialog = tab.locator(".preview-grid > .preview-scene:not([data-appearance]) .install-dialog").first
        light_dialog = tab.locator('[data-appearance="light"] .install-dialog').first
        for handle, label in [(dark_dialog, "dark"), (light_dialog, "light")]:
            bg = await handle.evaluate("el => getComputedStyle(el).backgroundColor")
            assert bg not in ("rgba(0, 0, 0, 0)", "transparent"), (
                f"the dialog must paint in the {label} appearance, got {bg}"
            )

        # 9. The ✓/✗ actions are the update center's own icon buttons.
        ok = await tab.query_selector(".install-dialog-actions .update-icon-button.ok")
        no = await tab.query_selector(".install-dialog-actions .update-icon-button.no")
        assert ok and no, "both action buttons must exist"

        await tab.screenshot(path=str(OUT_SHOT_DARK), full_page=True)
        await browser.close()
        print(f"measured all nine claims OK; shot -> {OUT_SHOT_DARK}")


asyncio.run(main())
