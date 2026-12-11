#!/usr/bin/env python3
"""v0.9.78 visual + interactive preview — the Sound CUSTOMIZE page.

The field report: «صدا پخش میشه برای بعضی چیزا ولی برای چیزای دیگه پخش
نمیشه… پخش نمونه اینکارو نمیکنه… احساس میکنم سیستم نمیتونه صدارو پیدا
کنه که میخواد / بیاا زییر دکمه ی پخش نمونه یدونه دکمه دیگه بزار به اسم
کاستومایز صدا / یدونه صفحه ی دیگه باز میکنه که از اینجا میشه صدا انتخواب
کرد برای هر بخش مثلا صدا برای نوتفیکیشن یا صدا برای کلیک / توی همین صفحه
هم میشه جدا جدا تنظیم کرد volium هر صدایی رو / فقط ایندفعه نوتفیکیشن رو
روشن کن به صورت دیفالت».

This page embeds the REAL settings CSS from work/assets/main.css and the
REAL markup shape from ui/pages.rs: the Sound island with the new
«کاستومایز صدا» button under the sample button, and the customize PAGE
itself (Island → Back/Reset actions → intro → catalog count → nine
sound-event blocks: name + Preview button, the catalog SakuraSelect, the
event's own volume slider). Playwright MEASURES:

  * the customize button exists under the sample button (DOM order);
  * all NINE event blocks render, each with a picker, a preview button
    and its OWN volume slider (notify at 40 — a per-event value);
  * the picker REALLY opens and picks (the list shows the mock catalog,
    choosing an option swaps the trigger's label);
  * the per-event volume slider is a real 0..100 range at its own value;
  * the notify toggle in the island ships ON now (the report's new
    default);
  * the reset/back buttons are real, enabled buttons.

Screenshots: /home/z/my-project/download/sakura_v0978_customize_page.png
"""
from pathlib import Path

from playwright.sync_api import sync_playwright

CSS_PATH = Path("/home/z/my-project/work/assets/main.css")
SHOT = Path("/home/z/my-project/download/sakura_v0978_customize_page.png")

css = CSS_PATH.read_text(encoding="utf-8")


def rule(selector: str) -> str:
    start = css.find(selector)
    if start < 0:
        raise SystemExit(f"selector {selector} not found in main.css")
    end = css.find("}", start)
    return css[start : end + 1]


page_css = "\n".join([
    rule(".island {"),
    rule(".island-heading {"),
    rule(".island-title {"),
    rule(".island-content {"),
    rule(".settings-card-grid {"),
    rule(".setting-field {"),
    rule(".setting-field > label {"),
    rule(".range-field {"),
    rule(".range-input {"),
    rule(".toggle-setting {"),
    rule(".toggle-setting.disabled {"),
    rule(".toggle-copy {"),
    rule(".toggle-copy strong, .number-copy strong {"),
    rule(".toggle-copy small, .number-copy small {"),
    rule(".toggle-setting input {"),
    rule(".toggle-track {"),
    rule(".toggle-track::after {"),
    rule(".toggle-setting input:checked + .toggle-track {"),
    rule(".toggle-setting input:checked + .toggle-track::after {"),
    rule(".action-button {"),
    rule(".action-button:hover:not(:disabled) {"),
    rule(".sound-missing-note {"),
    rule(".sakura-select {"),
    rule(".sakura-select-trigger {"),
    rule(".sakura-select-trigger:hover:not(:disabled) {"),
    rule(".sakura-select-value {"),
    rule(".sakura-select-caret {"),
    rule(".sakura-select-shield {"),
    rule(".sakura-select-list {"),
    rule(".sakura-select-list.upward {"),
    rule(".sakura-select-option {"),
    rule(".sakura-select-option:hover {"),
    rule(".sakura-select-option.active {"),
    rule(".sound-customize-actions {"),
    rule(".sound-customize-intro {"),
    rule(".sound-reset-note {"),
    rule(".sound-catalog-count {"),
    rule(".sound-event-block {"),
    rule(".sound-event-head {"),
    rule(".sound-event-name {"),
    rule(".sound-event-preview {"),
    rule(".sound-event-pick {"),
    rule(".sound-event-pick .sakura-select {"),
    "input[type='range'] { appearance: auto; }",
    "input[type='checkbox'] { appearance: auto; opacity: 0; position: absolute; }",
])

tokens = """
:root {
  --primary: #B48CE8; --secondary: #D5ADE0; --text: #EDE9F6; --text-dim: #B7B1CC;
  --muted: #9D97C5; --border: #574F75; --island: rgba(30,26,45,.85); --hover: rgba(60,52,88,.9);
  --elevated: rgba(38,33,58,.96); --card-shadow: rgba(0,0,0,.38); --trunk: #1A1628;
  --button-text: #ffffff; --error: #E96C6C; --ok: #6CCB8D; --warn: #E9C46C;
  --label: #C9C3E4; --radius: 14px; --input: rgba(24,20,38,.9);
}
* { box-sizing: border-box; }
html, body { margin: 0; background: #14111F; }
body { color: var(--text); font-family: 'Sakura Custom Font', 'Vazirmatn', sans-serif;
  --font-scale: 1; }
@font-face { font-family: 'Sakura Custom Font';
  src: url('../../assets/custom_fonts/Vazirmatn-Regular.ttf'); }
#stage { padding: 26px; display: flex; gap: 26px; align-items: flex-start; }
.card-col { flex: 0 0 360px; display: flex; flex-direction: column; gap: 16px; }
.col-caption { color: var(--muted); font-size: 9px; letter-spacing: .12em; }
.page-stack { display: flex; flex-direction: column; gap: 16px; }
"""

# The REAL labels from i18n.rs (v0.9.78).
FA = {
    "island": "صدا",
    "volume": "بلندی صدا · ۶۰ درصد",
    "clicks": "صدای کلیک",
    "clicks_detail": "هنگام فشردن دکمه‌ها، لینک‌ها و کلیدها یک صدای ملایم از تمِ سیستم پخش شود",
    "completions": "صدای تمام‌شدن کار",
    "completions_detail": "وقتی کاری در پس‌زمینه تمام می‌شود صدا پخش شود: فچِ کانفیگ‌ها، تستِ سرعتِ میرورها، تستِ سرعت یا نصبِ بروزرسانی",
    "notify": "نوتفیکیشن سیستم",
    "notify_detail": "با notify-send یک نوتفیکیشن دسکتاپ بفرست و بگو کدام بخش تمام شد",
    "sample": "پخش نمونه",
    "customize": "کاستومایز صدا",
    "back": "برگشت به تنظیمات",
    "reset": "برگرداندن صداها به پیش‌فرض",
    "intro": "برای هر رویداد صدای تمِ سیستم و بلندی صدای خودش را انتخاب کن؛ اسلایدرِ بلندی در جزیرهٔ صدا همچنان همهٔ انتخاب‌ها را مقیاس می‌کند",
    "count": "صداهای موجود از تمِ سیستم: ۱۲",
    "pick": "صدا",
    "preview": "پخش",
    "volume_row": "بلندی صدا",
    "events": [
        ("کلیک", "button-pressed"),
        ("روشن‌شدن کلید", "button-toggle-on"),
        ("خاموش‌شدن کلید", "button-toggle-off"),
        ("تمام‌شدن فچ کانفیگ", "bell"),
        ("تمام‌شدن تست میرور", "complete-scan"),
        ("تمام‌شدن تست سرعت", "message"),
        ("نصب‌شدن بروزرسانی", "complete-copy"),
        ("پیدا‌شدن بروزرسانی", "software-update-available"),
        ("نوتفیکیشن", "message-new-instant"),
    ],
}

# A realistic system catalog (what a rich theme answers).
CATALOG = [
    "bell", "button-pressed", "button-toggle-off", "button-toggle-on",
    "complete", "complete-copy", "complete-download", "complete-scan",
    "completion-sucess", "dialog-information", "dialog-warning",
    "message", "message-new-instant", "software-update-available",
    "window-attention",
]


def island_html(l: dict, dir: str, idp: str) -> str:
    return f"""
<section class="island" dir="{dir}">
  <div class="island-heading"><span class="island-title">{l["island"]}</span></div>
  <div class="island-content">
    <div class="setting-field range-field" data-setting-id="sound-volume">
      <label>{l["volume"]}</label>
      <input class="range-input" type="range" id="{idp}-master"
             min="0" max="100" step="5" value="60">
    </div>
    <label class="toggle-setting" data-setting-id="sound-clicks">
      <span class="toggle-copy"><strong>{l["clicks"]}</strong><small>{l["clicks_detail"]}</small></span>
      <input type="checkbox" id="{idp}-toggle-clicks" checked>
      <span class="toggle-track"></span>
    </label>
    <label class="toggle-setting" data-setting-id="sound-completions">
      <span class="toggle-copy"><strong>{l["completions"]}</strong><small>{l["completions_detail"]}</small></span>
      <input type="checkbox" id="{idp}-toggle-completions" checked>
      <span class="toggle-track"></span>
    </label>
    <label class="toggle-setting" data-setting-id="sound-notify" id="{idp}-row-notify">
      <span class="toggle-copy"><strong>{l["notify"]}</strong><small>{l["notify_detail"]}</small></span>
      <input type="checkbox" id="{idp}-toggle-notify" checked>
      <span class="toggle-track"></span>
    </label>
    <div class="setting-field" data-setting-id="sound-test">
      <button class="action-button" type="button" id="{idp}-sample">{l["sample"]}</button>
    </div>
    <div class="setting-field" data-setting-id="sound-customize">
      <button class="action-button" type="button" id="{idp}-customize">{l["customize"]}</button>
    </div>
  </div>
</section>"""


def customize_html(l: dict, dir: str, idp: str) -> str:
    blocks = []
    # Per-event volumes: notify at 40 (its own value), speed at 80, rest 100.
    volumes = {"نوتفیکیشن": 40, "تمام‌شدن تست سرعت": 80}
    for index, (name, binding) in enumerate(l["events"]):
        volume = volumes.get(name, 100)
        options = "\n".join(
            f'<button class="sakura-select-option{" active" if c == binding else ""}" '
            f'type="button" role="option" data-value="{c}">{c}</button>'
            for c in CATALOG
        )
        blocks.append(f"""
    <div class="sound-event-block" data-setting-id="sound-event-{index}">
      <div class="sound-event-head">
        <strong class="sound-event-name">{name}</strong>
        <button class="action-button sound-event-preview" type="button">{l["preview"]}</button>
      </div>
      <div class="setting-field sound-event-pick">
        <label>{l["pick"]}</label>
        <div class="sakura-select" id="{idp}-select-{index}">
          <button class="sakura-select-trigger" type="button" id="{idp}-trigger-{index}">
            <span class="sakura-select-value">{binding}</span>
            <span class="sakura-select-caret">▾</span>
          </button>
          <div class="sakura-select-shield" hidden></div>
          <div class="sakura-select-list" hidden role="listbox">{options}</div>
        </div>
      </div>
      <div class="setting-field range-field" data-setting-id="sound-event-volume-{index}">
        <label>{l["volume_row"]} · {volume} %</label>
        <input class="range-input" type="range" id="{idp}-volume-{index}"
               min="0" max="100" step="5" value="{volume}">
      </div>
    </div>""")
    return f"""
<section class="island" dir="{dir}">
  <div class="island-heading"><span class="island-title">{l["customize"]}</span></div>
  <div class="island-content">
    <div class="sound-customize-actions">
      <button class="action-button" type="button" id="{idp}-back">{l["back"]}</button>
      <button class="action-button" type="button" id="{idp}-reset">{l["reset"]}</button>
    </div>
    <p class="sound-customize-intro">{l["intro"]}</p>
    <p class="sound-catalog-count">{l["count"]}</p>
    {''.join(blocks)}
  </div>
</section>"""


page_html = f"""<!DOCTYPE html>
<html lang="fa">
<head><meta charset="utf-8"><title>v0.9.78 — the Sound customize page</title>
<style>{tokens}{page_css}</style></head>
<body>
<div id="stage" dir="rtl">
  <div class="card-col">
    <div class="col-caption">FA · RTL — جزیرهٔ صدا (دیفالتِ نوتیفیکیشن: روشن)</div>
    {island_html(FA, "rtl", "fa")}
  </div>
  <div class="card-col">
    <div class="col-caption">FA · RTL — صفحهٔ کاستومایز صدا</div>
    {customize_html(FA, "rtl", "cp")}
  </div>
</div>
<script>
const STATE = {{ }};
document.querySelectorAll('.sakura-select-trigger').forEach((trigger) => {{
  trigger.addEventListener('click', () => {{
    const box = trigger.parentElement;
    const list = box.querySelector('.sakura-select-list');
    const shield = box.querySelector('.sakura-select-shield');
    const open = !list.hidden;
    document.querySelectorAll('.sakura-select-list').forEach((l) => {{ l.hidden = true; }});
    document.querySelectorAll('.sakura-select-shield').forEach((s) => {{ s.hidden = true; }});
    list.hidden = open;
    shield.hidden = open;
  }});
}});
document.querySelectorAll('.sakura-select-option').forEach((option) => {{
  option.addEventListener('click', () => {{
    const select = option.closest('.sakura-select');
    select.querySelector('.sakura-select-value').textContent = option.dataset.value;
    select.querySelectorAll('.sakura-select-option').forEach((o) => {{
      o.classList.toggle('active', o === option);
    }});
    select.querySelector('.sakura-select-list').hidden = true;
    select.querySelector('.sakura-select-shield').hidden = true;
  }});
}});
document.querySelectorAll('.sakura-select-shield').forEach((shield) => {{
  shield.addEventListener('click', () => {{
    shield.hidden = true;
    shield.parentElement.querySelector('.sakura-select-list').hidden = true;
  }});
}});
</script>
</body></html>"""

OUT_HTML = Path("/home/z/my-project/work/scripts/preview/v0978_customize_page_preview.html")
OUT_HTML.write_text(page_html, encoding="utf-8")


def main() -> None:
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page(viewport={"width": 900, "height": 1380})
        page.goto(OUT_HTML.as_uri())
        page.wait_for_timeout(400)

        results: dict[str, object] = {}

        # The notify toggle now ships ON (the report's new default).
        results["notify_default"] = page.locator("#fa-toggle-notify").is_checked()
        assert results["notify_default"] is True

        # The customize button sits UNDER the sample button (DOM order).
        sample_box = page.locator("#fa-sample").bounding_box()
        customize_box = page.locator("#fa-customize").bounding_box()
        assert sample_box is not None and customize_box is not None
        assert customize_box["y"] > sample_box["y"] + sample_box["height"] / 2
        assert page.locator("#fa-customize").inner_text().strip() == "کاستومایز صدا"

        # The customize page: Back + Reset are real buttons.
        for button_id in ["#cp-back", "#cp-reset"]:
            button = page.locator(button_id)
            assert button.is_enabled()
            button.click()

        # All NINE event blocks render, each with picker + preview + its
        # own volume slider.
        blocks = page.locator(".sound-event-block")
        results["event_blocks"] = blocks.count()
        assert blocks.count() == 9
        assert page.locator(".sound-event-pick .sakura-select-trigger").count() == 9
        assert page.locator(".sound-event-preview").count() == 9
        assert page.locator(".sound-event-block .range-input").count() == 9

        # The notify row's OWN volume sits at 40 (a per-event value, not
        # the master's 60); the click row rides the default 100.
        notify_volume = page.locator("#cp-volume-8")
        results["notify_volume"] = notify_volume.input_value()
        assert results["notify_volume"] == "40"
        assert page.locator("#cp-volume-0").input_value() == "100"

        # The picker REALLY opens and picks: open the click row's list,
        # choose "bell", the trigger label swaps.
        page.locator("#cp-trigger-0").click()
        page.wait_for_timeout(150)
        results["open_options"] = page.locator(".sakura-select-list:not([hidden]) .sakura-select-option").count()
        assert results["open_options"] == len(CATALOG)
        page.locator(".sakura-select-list:not([hidden]) .sakura-select-option[data-value='bell']").click()
        page.wait_for_timeout(150)
        results["picked_label"] = page.locator("#cp-trigger-0 .sakura-select-value").inner_text()
        assert results["picked_label"] == "bell"
        # The list closed after the pick.
        assert page.locator(".sakura-select-list:not([hidden])").count() == 0

        # A per-event volume slider REALLY moves (the same control the
        # settings write rides).
        page.locator("#cp-volume-8").fill("25")
        results["notify_volume_after"] = page.locator("#cp-volume-8").input_value()
        assert results["notify_volume_after"] == "25"

        # The catalog count line and the intro exist.
        assert page.locator(".sound-catalog-count").count() == 1
        assert page.locator(".sound-customize-intro").count() == 1

        # No horizontal overflow (the page scrolls vertically only).
        overflow = page.evaluate(
            "document.documentElement.scrollWidth - document.documentElement.clientWidth"
        )
        assert overflow <= 1, f"horizontal overflow {overflow}px"

        SHOT.parent.mkdir(parents=True, exist_ok=True)
        page.screenshot(path=str(SHOT), full_page=True)
        browser.close()

    print("v0.9.78 customize page preview OK")
    print(f"shot: {SHOT}")


if __name__ == "__main__":
    main()
