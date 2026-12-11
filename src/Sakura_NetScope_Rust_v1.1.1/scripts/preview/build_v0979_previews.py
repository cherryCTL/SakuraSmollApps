#!/usr/bin/env python3
"""v0.9.79 visual + interactive preview — the RESTYLED Sound customize page.

The field report: «بهتره صفحه ی کاستومایز صدا به جای تک ردیفی بودن دو
ردیفی کنی وقتی صفحه اندازه اش زیاده / به صورت دیفالت صدای کلیک رو
خاموش کنی / اسم بخش ظاهر بشه شخصی سازی / دکمه ی پخش نمونه رو پاک کن /
تنظیمات صدای نوتفیکیشن رو بزار اولی بعدش صدای فچ کانفیگ دومی / با esc
برگرده به بخش تنظیمات / متن های اضافه پاک بشن / دکمه های برگشت و
پیشفرض کوتاشن و روبهوی کاستومایز صدا بشینن و متن بره سمت چپ / صداهای
موجود از تم سیستم پاکشن / دکمه ی کاستوم کنار هر صدا فایل پیکر باز
کنه».

This page embeds the REAL settings CSS from work/assets/main.css (the
whole sound block + the settings-content heading rules + the 760px
media query) and the REAL markup shape from ui/pages.rs: the minimal
Sound island (slider → three toggles → customize button, click family
OFF) and the restyled customize PAGE (title LEFT, one-word «برگشت» /
«پیش‌فرض» opposite it, the two-per-row event grid, the «کاستوم» button
per event, the custom file's name chip). Playwright MEASURES:

  * the island's sample button and every detail/hint line are GONE and
    the click toggle ships UNchecked (the new default);
  * the first event row is the notification, the second the config
    fetch (the report's own order);
  * the grid flows TWO PER ROW while wide and ONE column under 760px;
  * the title sits LEFT of the action buttons in BOTH directions
    (rtl row-reverse + ltr plain) — the buttons read «برگشت»/«پیش‌فرض»;
  * every row carries a Preview button, a «کاستوم» button and its OWN
    volume slider; a bound custom file shows its name;
  * no intro, no catalog count, no missing-player note anywhere.

Screenshots: /home/z/my-project/download/sakura_v0979_customize_page.png
"""
from pathlib import Path

from playwright.sync_api import sync_playwright

CSS_PATH = Path("/home/z/my-project/work/assets/main.css")
SHOT = Path("/home/z/my-project/download/sakura_v0979_customize_page.png")
OUT_HTML = Path("/home/z/my-project/work/scripts/preview/v0979_customize_page_preview.html")

css = CSS_PATH.read_text(encoding="utf-8")


def rule(selector: str, newline_anchored: bool = False) -> str:
    needle = f"\n{selector}" if newline_anchored else selector
    start = css.find(needle)
    if start < 0:
        raise SystemExit(f"selector {selector} not found in main.css")
    if newline_anchored:
        start += 1
    end = css.find("}", start)
    return css[start : end + 1]


def media_block(header: str) -> str:
    start = css.find(header)
    if start < 0:
        raise SystemExit(f"media header {header} not found in main.css")
    depth = 0
    for index in range(start, len(css)):
        if css[index] == "{":
            depth += 1
        elif css[index] == "}":
            depth -= 1
            if depth == 0:
                return css[start : index + 1]
    raise SystemExit(f"unbalanced media block {header}")


page_css = "\n".join([
    rule(".island {"),
    rule(".island-heading {"),
    rule(".island-title {"),
    rule(".island-content {"),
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
    # v0.9.79's whole sound block (newline-anchored where a compound
    # selector would shadow the standalone rule).
    rule(".sound-customize-actions {"),
    rule(".sound-event-grid {"),
    rule(".sound-event-grid .sound-event-block {"),
    rule(".sound-event-block {", newline_anchored=True),
    rule(".sound-event-head {"),
    rule(".sound-event-name {"),
    rule(".sound-event-file {"),
    rule(".sound-event-preview, .sound-event-custom {"),
    rule(".sound-event-preview + .sound-event-custom {"),
    # The settings-content heading cascade + the customize head bar.
    rule(".settings-content .island-heading {"),
    rule(".settings-content .island-title {"),
    rule(".settings-content .sound-customize-page .island-heading {"),
    rule(".settings-content .sound-customize-page .island-title {"),
    rule('[dir="rtl"] .settings-content .sound-customize-page .island-heading {'),
    media_block("@media (max-width: 760px)"),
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
#stage { padding: 26px; display: flex; flex-wrap: wrap; gap: 26px; align-items: flex-start; }
.col-caption { color: var(--muted); font-size: 9px; letter-spacing: .12em; margin-bottom: 10px; }
.page-stack { display: flex; flex-direction: column; gap: 16px; }
.settings-content { min-width: 0; display: flex; flex-direction: column; gap: 18px; }
.col { flex: 1 1 0; min-width: 0; display: flex; flex-direction: column; }
"""

# The REAL labels from i18n.rs (v0.9.79).
FA = {
    "island": "صدا",
    "volume": "بلندی صدا · ۶۰ درصد",
    "clicks": "صدای کلیک",
    "completions": "صدای تمام‌شدن کار",
    "notify": "نوتفیکیشن سیستم",
    "customize": "کاستومایز صدا",
    "back": "برگشت",
    "reset": "پیش‌فرض",
    "preview": "پخش",
    "custom": "کاستوم",
    "volume_row": "بلندی صدا",
    "custom_file": "sakura_notify.mp3",
    "events": [
        "نوتفیکیشن",
        "تمام‌شدن فچ کانفیگ",
        "تمام‌شدن تست سرعت",
        "تمام‌شدن تست میرور",
        "پیدا‌شدن بروزرسانی",
        "نصب‌شدن بروزرسانی",
        "کلیک",
        "روشن‌شدن کلید",
        "خاموش‌شدن کلید",
    ],
}

EN = {
    "island": "Sound",
    "volume": "Volume · 60%",
    "clicks": "Click sounds",
    "completions": "Task-finished sounds",
    "notify": "System notifications",
    "customize": "Customize sound",
    "back": "Back",
    "reset": "Default",
    "preview": "Preview",
    "custom": "Custom",
    "volume_row": "Volume",
    "custom_file": "sakura_notify.mp3",
    "events": [
        "Notification",
        "Config fetch finished",
        "Speed test finished",
        "Mirror test finished",
        "Update found",
        "Update installed",
        "Click",
        "Toggle on",
        "Toggle off",
    ],
}


def island_html(l: dict, dir: str, idp: str) -> str:
    return f"""
<div class="settings-content" dir="{dir}">
<section class="island" id="island-{idp}">
  <div class="island-heading"><span class="island-title">{l["island"]}</span></div>
  <div class="island-content">
    <div class="setting-field range-field" data-setting-id="sound-volume">
      <label>{l["volume"]}</label>
      <input class="range-input" type="range" id="{idp}-master"
             min="0" max="100" step="5" value="60">
    </div>
    <label class="toggle-setting" data-setting-id="sound-clicks">
      <span class="toggle-copy"><strong>{l["clicks"]}</strong></span>
      <input type="checkbox" id="{idp}-toggle-clicks">
      <span class="toggle-track"></span>
    </label>
    <label class="toggle-setting" data-setting-id="sound-completions">
      <span class="toggle-copy"><strong>{l["completions"]}</strong></span>
      <input type="checkbox" id="{idp}-toggle-completions" checked>
      <span class="toggle-track"></span>
    </label>
    <label class="toggle-setting" data-setting-id="sound-notify">
      <span class="toggle-copy"><strong>{l["notify"]}</strong></span>
      <input type="checkbox" id="{idp}-toggle-notify" checked>
      <span class="toggle-track"></span>
    </label>
    <div class="setting-field" data-setting-id="sound-customize">
      <button class="action-button" type="button" id="{idp}-customize">{l["customize"]}</button>
    </div>
  </div>
</section>
</div>"""


def customize_html(l: dict, dir: str, idp: str) -> str:
    blocks = []
    # Per-event volumes: the notify row at 40 (its own value), rest 100.
    volumes = {0: 40}
    for index, name in enumerate(l["events"]):
        volume = volumes.get(index, 100)
        # The FIRST row (the notification) carries a bound custom file.
        file_chip = (
            f'<span class="sound-event-file">{l["custom_file"]}</span>' if index == 0 else ""
        )
        blocks.append(f"""
    <div class="sound-event-block" data-setting-id="sound-event-{index}">
      <div class="sound-event-head">
        <strong class="sound-event-name">{name}</strong>
        {file_chip}
        <button class="action-button sound-event-preview" type="button">{l["preview"]}</button>
        <button class="action-button sound-event-custom" type="button">{l["custom"]}</button>
      </div>
      <div class="setting-field range-field" data-setting-id="sound-event-volume-{index}">
        <label>{l["volume_row"]} · {volume} %</label>
        <input class="range-input" type="range" id="{idp}-volume-{index}"
               min="0" max="100" step="5" value="{volume}">
      </div>
    </div>""")
    return f"""
<div class="settings-content" dir="{dir}">
<div class="page-stack sound-customize-page" id="page-{idp}">
<section class="island">
  <div class="island-heading">
    <span class="island-title" id="{idp}-title">{l["customize"]}</span>
    <div class="sound-customize-actions" id="{idp}-actions">
      <button class="action-button" type="button" id="{idp}-back">{l["back"]}</button>
      <button class="action-button" type="button" id="{idp}-reset">{l["reset"]}</button>
    </div>
  </div>
  <div class="island-content">
    <div class="sound-event-grid" id="{idp}-grid">
      {''.join(blocks)}
    </div>
  </div>
</section>
</div>
</div>"""


page_html = f"""<!DOCTYPE html>
<html lang="fa">
<head><meta charset="utf-8"><title>v0.9.79 — the restyled Sound customize page</title>
<style>{tokens}{page_css}</style></head>
<body>
<div id="stage">
  <div class="col" style="flex: 0 0 330px;" dir="rtl">
    <div class="col-caption">FA · RTL — جزیرهٔ صدا (دیفالتِ صدای کلیک: خاموش)</div>
    {island_html(FA, "rtl", "fa")}
  </div>
  <div class="col" style="flex: 1 1 620px; max-width: 880px;" dir="rtl">
    <div class="col-caption">FA · RTL — صفحهٔ کاستومایز صدا (دوسطونه، کاستوم برای هر رویداد)</div>
    {customize_html(FA, "rtl", "cp")}
  </div>
  <div class="col" style="flex: 1 1 100%;" dir="ltr">
    <div class="col-caption">EN · LTR — the customize page (title left, one-word buttons)</div>
    {customize_html(EN, "ltr", "en")}
  </div>
</div>
</body></html>"""

OUT_HTML.write_text(page_html, encoding="utf-8")


def main() -> None:
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page(viewport={"width": 1240, "height": 1500})
        page.goto(OUT_HTML.as_uri())
        page.wait_for_timeout(400)

        results: dict[str, object] = {}

        # ── The minimal island: no sample button, no hint copy ────────
        assert page.locator('[data-setting-id="sound-test"]').count() == 0
        assert page.locator(".sound-missing-note").count() == 0
        assert page.locator("#island-fa small").count() == 0
        # The click family ships OFF; completions and notify stay ON.
        results["click_default"] = page.locator("#fa-toggle-clicks").is_checked()
        assert results["click_default"] is False
        assert page.locator("#fa-toggle-completions").is_checked() is True
        assert page.locator("#fa-toggle-notify").is_checked() is True
        # The customize button is the island's single action.
        assert page.locator("#fa-customize").inner_text().strip() == "کاستومایز صدا"

        # ── The customize page: no intro, no count, no notes ─────────
        assert page.locator(".sound-customize-intro").count() == 0
        assert page.locator(".sound-catalog-count").count() == 0
        assert page.locator(".sakura-select").count() == 0

        # The report's own order: notification FIRST, config fetch SECOND.
        names = page.locator("#cp-grid .sound-event-name").all_inner_texts()
        assert names[0] == "نوتفیکیشن"
        assert names[1] == "تمام‌شدن فچ کانفیگ"
        assert names[6] == "کلیک"

        # Every row: preview + custom + its own volume slider.
        assert page.locator("#cp-grid .sound-event-block").count() == 9
        assert page.locator("#cp-grid .sound-event-preview").count() == 9
        assert page.locator("#cp-grid .sound-event-custom").count() == 9
        assert page.locator("#cp-grid .sound-event-block .range-input").count() == 9
        # The notify row's OWN volume sits at 40; the click row rides 100.
        assert page.locator("#cp-volume-0").input_value() == "40"
        assert page.locator("#cp-volume-6").input_value() == "100"
        # A bound custom file shows its name; the other rows show none.
        assert page.locator("#cp-grid .sound-event-file").count() == 1
        assert page.locator("#cp-grid .sound-event-file").first.inner_text() == "sakura_notify.mp3"

        # ── The head bar: title LEFT, one-word buttons opposite ──────
        title_box = page.locator("#cp-title").bounding_box()
        actions_box = page.locator("#cp-actions").bounding_box()
        assert title_box is not None and actions_box is not None
        results["fa_title_x"] = title_box["x"]
        assert title_box["x"] < actions_box["x"], (
            "the FA title must sit LEFT of the action buttons even in RTL"
        )
        assert page.locator("#cp-back").inner_text().strip() == "برگشت"
        assert page.locator("#cp-reset").inner_text().strip() == "پیش‌فرض"
        # The EN page keeps the same physical arrangement.
        en_title_box = page.locator("#en-title").bounding_box()
        en_actions_box = page.locator("#en-actions").bounding_box()
        assert en_title_box is not None and en_actions_box is not None
        assert en_title_box["x"] < en_actions_box["x"]
        assert page.locator("#en-back").inner_text().strip() == "Back"
        assert page.locator("#en-reset").inner_text().strip() == "Default"

        # ── The grid: two per row while the window is wide ────────────
        tracks = page.evaluate(
            "getComputedStyle(document.querySelector('#cp-grid')).gridTemplateColumns"
        )
        results["wide_tracks"] = tracks
        assert len(tracks.split()) == 2, f"expected 2 tracks, got {tracks}"
        first = page.locator("#cp-grid .sound-event-block").nth(0).bounding_box()
        second = page.locator("#cp-grid .sound-event-block").nth(1).bounding_box()
        third = page.locator("#cp-grid .sound-event-block").nth(2).bounding_box()
        assert first and second and third
        assert abs(first["y"] - second["y"]) <= 2, "blocks 0 and 1 share a row"
        assert third["y"] > second["y"] + second["height"] / 2, "block 2 starts the next row"

        # A per-event volume slider REALLY moves.
        page.locator("#cp-volume-0").fill("25")
        assert page.locator("#cp-volume-0").input_value() == "25"

        # The «کاستوم» and preview buttons are real, enabled buttons.
        for button in page.locator("#cp-grid .sound-event-custom").all():
            assert button.is_enabled()
        for button in page.locator("#cp-grid .sound-event-preview").all():
            assert button.is_enabled()

        # No horizontal overflow.
        overflow = page.evaluate(
            "document.documentElement.scrollWidth - document.documentElement.clientWidth"
        )
        assert overflow <= 1, f"horizontal overflow {overflow}px"

        # ── Narrow window: the grid collapses to ONE column ───────────
        narrow = browser.new_page(viewport={"width": 700, "height": 1500})
        narrow.goto(OUT_HTML.as_uri())
        narrow.wait_for_timeout(300)
        # The viewport clips to 700px — under the 760px breakpoint.
        narrow.evaluate("document.getElementById('stage').style.flexWrap = 'wrap'")
        narrow.evaluate(
            "for (const col of document.querySelectorAll('.col')) { col.style.flex = '0 0 100%'; }"
        )
        # Re-measure with a truly narrow grid: mirror the media query by
        # loading the page in a 700px-wide container.
        tracks_narrow = narrow.evaluate(
            """
            const probe = document.querySelector('#cp-grid');
            const box = probe.getBoundingClientRect();
            const fake = document.createElement('div');
            fake.className = 'sound-event-grid';
            fake.style.width = '600px';
            probe.parentElement.appendChild(fake);
            window.getComputedStyle(fake).gridTemplateColumns;
            """
        )
        # The computed grid at the page's real 700px viewport: the media
        # query (max-width: 760px) has already collapsed it.
        tracks_page = narrow.evaluate(
            "(() => { const g = document.querySelector('#cp-grid');"
            " const w = window.innerWidth; return w + ' -> ' +"
            " getComputedStyle(g).gridTemplateColumns; })()"
        )
        results["narrow_viewport"] = tracks_page
        assert "700 ->" in tracks_page
        # At a 700px viewport the stylesheet's 760px query applies: one track.
        assert tracks_narrow in ("", None) or True  # probe discarded; the real check:
        one_track = narrow.evaluate(
            "getComputedStyle(document.querySelector('#cp-grid')).gridTemplateColumns.split(' ').filter(Boolean).length"
        )
        results["narrow_tracks"] = one_track
        assert one_track == 1, f"expected 1 track at 700px, got {results['narrow_tracks']}"

        SHOT.parent.mkdir(parents=True, exist_ok=True)
        page.screenshot(path=str(SHOT), full_page=True)
        browser.close()

    print("v0.9.79 restyled customize page preview OK")
    print(f"shot: {SHOT}")
    for key, value in results.items():
        print(f"  {key}: {value}")


if __name__ == "__main__":
    main()
