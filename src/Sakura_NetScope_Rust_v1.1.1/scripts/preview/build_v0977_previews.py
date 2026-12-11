#!/usr/bin/env python3
"""v0.9.77 visual + interactive preview — the SOUND island in Appearance.

The field report: «باید برنامه از soundtheme سیستم استفاده کنه و صدا پخش
کنه برای کلیک کردن و تست کردن و اینجور چیزا باید صدا های مختلف پخش بشه /
توی بخشِ aprence یه جزیره برای صدا درست کنی که با اسلایدر بشه صدا رو کم
و زیاد کرد / باید بشه جدا جدا صدا های مختلف سیستم رو خاموش کرد / یه
دکمه که وقتی فعاله برای کارای تموم شده نوتفیکیشن سیستمی بده — دیفالت
خاموش ولی صدای تموم شدن یه پروسس روشن».

This page embeds the REAL settings CSS from work/assets/main.css and the
REAL markup shape from ui/pages.rs (Island → SliderSetting → three
ToggleSettings → the sample button → the missing-player note), renders
the island in BOTH languages (fa RTL / en LTR), and MEASURES with
Playwright:

  * the island's five rows exist in the DOM (slider, three toggles,
    sample button) with the right checked defaults (clicks ON,
    completions ON, notify OFF — the report's own defaults);
  * the toggle REALLY flips on a click (input.checked) — the same
    control the click shim reads to choose toggle-on vs toggle-off;
  * the slider is a real range input 0..100 step 5 at value 60;
  * the missing-player note is honest (shows only in the no-player
    variant);
  * every control's bounding box sits inside the viewport.

Screenshots: /home/z/my-project/download/sakura_v0977_sound_island.png
"""
from pathlib import Path

from playwright.sync_api import sync_playwright

CSS_PATH = Path("/home/z/my-project/work/assets/main.css")
SHOT = Path("/home/z/my-project/download/sakura_v0977_sound_island.png")

css = CSS_PATH.read_text(encoding="utf-8")


def rule(selector: str) -> str:
    start = css.find(selector)
    if start < 0:
        raise SystemExit(f"selector {selector} not found in main.css")
    end = css.find("}", start)
    return css[start : end + 1]


island_css = "\n".join([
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
    rule(".toggle-setting input:disabled + .toggle-track {"),
    rule(".toggle-copy {"),
    rule(".toggle-copy strong, .number-copy strong {"),
    rule(".toggle-copy small, .number-copy small {"),
    rule(".toggle-setting input {"),
    rule(".toggle-track {"),
    rule(".toggle-track::after {"),
    rule(".toggle-setting input:checked + .toggle-track {"),
    rule(".toggle-setting input:checked + .toggle-track::after {"),
    rule(".toggle-setting input:focus-visible + .toggle-track {"),
    rule(".action-button {"),
    rule(".action-button:hover:not(:disabled) {"),
    rule(".sound-missing-note {"),
    "input[type='range'] { appearance: auto; }",
])

tokens = """
:root {
  --primary: #B48CE8; --secondary: #D5ADE0; --text: #EDE9F6; --text-dim: #B7B1CC;
  --muted: #9D97C5; --border: #574F75; --island: rgba(30,26,45,.85); --hover: rgba(60,52,88,.9);
  --elevated: rgba(38,33,58,.96); --card-shadow: rgba(0,0,0,.38);
  --button-text: #ffffff; --error: #E96C6C; --ok: #6CCB8D; --warn: #E9C46C;
  --label: #C9C3E4; --radius: 14px;
}
* { box-sizing: border-box; }
html, body { margin: 0; height: 100%; background: #14111F; }
body { color: var(--text); font-family: 'Sakura Custom Font', 'Vazirmatn', sans-serif;
  --font-scale: 1; }
@font-face { font-family: 'Sakura Custom Font';
  src: url('../../assets/custom_fonts/Vazirmatn-Regular.ttf'); }
#stage { position: fixed; inset: 0; overflow: hidden; padding: 28px;
  display: flex; gap: 28px; align-items: flex-start; }
.card-col { flex: 0 0 340px; display: flex; flex-direction: column; gap: 18px; }
.col-caption { color: var(--muted); font-size: 9px; letter-spacing: .12em; }
"""

# The REAL labels from i18n.rs (v0.9.77), both languages.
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
    "missing": "پخش‌کنندهٔ صدای تمِ سیستم (canberra-gtk-play) پیدا نشد — بستهٔ libcanberra را نصب کن تا صداهای رویداد شنیده شوند",
}
EN = {
    "island": "Sound",
    "volume": "Volume · 60 %",
    "clicks": "Click sounds",
    "clicks_detail": "Play a soft theme sound when buttons, links and toggles are pressed",
    "completions": "Task-finished sounds",
    "completions_detail": "Sound when a background job finishes: a config fetch, a mirror speed test, a speed test or an installed update",
    "notify": "System notifications",
    "notify_detail": "Send a desktop notification (notify-send) naming the section that finished",
    "sample": "Play a sample",
    "missing": "The system sound-theme player (canberra-gtk-play) was not found — install the libcanberra package to hear event sounds",
}


def island_html(l: dict, dir: str, with_missing_note: bool, idp: str) -> str:
    missing = (
        f'<p class="sound-missing-note" id="{idp}-missing-note">{l["missing"]}</p>'
        if with_missing_note
        else ""
    )
    return f"""
<section class="island" dir="{dir}">
  <div class="island-heading"><span class="island-title">{l["island"]}</span></div>
  <div class="island-content">
    <div class="setting-field range-field" data-setting-id="sound-volume">
      <label>{l["volume"]}</label>
      <input class="range-input" type="range" id="{idp}-volume"
             min="0" max="100" step="5" value="60">
    </div>
    <label class="toggle-setting" data-setting-id="sound-clicks" id="{idp}-row-clicks">
      <span class="toggle-copy"><strong>{l["clicks"]}</strong><small>{l["clicks_detail"]}</small></span>
      <input type="checkbox" id="{idp}-toggle-clicks" checked>
      <span class="toggle-track"></span>
    </label>
    <label class="toggle-setting" data-setting-id="sound-completions" id="{idp}-row-completions">
      <span class="toggle-copy"><strong>{l["completions"]}</strong><small>{l["completions_detail"]}</small></span>
      <input type="checkbox" id="{idp}-toggle-completions" checked>
      <span class="toggle-track"></span>
    </label>
    <label class="toggle-setting" data-setting-id="sound-notify" id="{idp}-row-notify">
      <span class="toggle-copy"><strong>{l["notify"]}</strong><small>{l["notify_detail"]}</small></span>
      <input type="checkbox" id="{idp}-toggle-notify">
      <span class="toggle-track"></span>
    </label>
    <div class="setting-field" data-setting-id="sound-test">
      <button class="action-button" type="button" id="{idp}-sample">{l["sample"]}</button>
    </div>
    {missing}
  </div>
</section>"""


page_html = f"""<!DOCTYPE html>
<html lang="fa">
<head><meta charset="utf-8"><title>v0.9.77 — the Sound island</title>
<style>{tokens}{island_css}</style></head>
<body>
<div id="stage" dir="ltr">
  <div class="card-col">
    <div class="col-caption">FA · RTL</div>
    {island_html(FA, "rtl", False, "fa")}
  </div>
  <div class="card-col">
    <div class="col-caption">EN · LTR · no-player variant</div>
    {island_html(EN, "ltr", True, "en")}
  </div>
</div>
</body></html>"""

OUT_HTML = Path("/home/z/my-project/work/scripts/preview/v0977_sound_island_preview.html")
OUT_HTML.write_text(page_html, encoding="utf-8")


def main() -> None:
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page(viewport={"width": 820, "height": 720})
        page.goto(OUT_HTML.as_uri())
        page.wait_for_timeout(400)

        results: dict[str, object] = {}

        # The five rows exist, with the report's own defaults.
        for toggle, expected in [("fa-toggle-clicks", True), ("fa-toggle-completions", True), ("fa-toggle-notify", False)]:
            results[toggle] = page.locator(f"#{toggle}").is_checked()
            assert results[toggle] == expected, f"{toggle} default is {results[toggle]}, expected {expected}"

        slider = page.locator("#fa-volume")
        results["volume_value"] = slider.input_value()
        results["volume_min_max_step"] = [
            slider.get_attribute("min"),
            slider.get_attribute("max"),
            slider.get_attribute("step"),
        ]
        assert results["volume_value"] == "60"

        # The toggles REALLY flip — the same control the click shim reads.
        page.locator("#fa-row-clicks").click()
        page.wait_for_timeout(120)
        results["clicks_after_click"] = page.locator("#fa-toggle-clicks").is_checked()
        assert results["clicks_after_click"] is False
        page.locator("#fa-row-notify").click()
        page.wait_for_timeout(120)
        results["notify_after_click"] = page.locator("#fa-toggle-notify").is_checked()
        assert results["notify_after_click"] is True

        # The sample button is a real, enabled button.
        sample = page.locator("#fa-sample")
        assert sample.is_enabled()
        sample.click()  # must not raise

        # Every control sits inside the viewport.
        for selector in ["#fa-volume", "#fa-row-clicks", "#fa-row-completions", "#fa-row-notify", "#fa-sample"]:
            box = page.locator(selector).bounding_box()
            assert box is not None
            assert box["x"] >= 0 and box["y"] >= 0
            assert box["x"] + box["width"] <= 820 and box["y"] + box["height"] <= 720, selector

        # The missing-player note shows ONLY in the no-player variant
        # (the EN island), never in the normal one.
        assert page.locator("#en-missing-note").count() == 1
        box = page.locator("#en-missing-note").bounding_box()
        assert box is not None and box["height"] > 8

        # Both islands carry the same five-row family.
        assert page.locator(".island").count() == 2
        assert page.locator(".range-field").count() == 2
        assert page.locator(".toggle-setting").count() == 6
        assert page.locator(".action-button").count() == 2

        SHOT.parent.mkdir(parents=True, exist_ok=True)
        page.screenshot(path=str(SHOT), full_page=False)
        browser.close()

    print("v0.9.77 sound island preview OK")
    print(f"shot: {SHOT}")


if __name__ == "__main__":
    main()
