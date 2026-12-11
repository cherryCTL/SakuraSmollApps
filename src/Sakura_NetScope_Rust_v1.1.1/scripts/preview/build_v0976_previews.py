#!/usr/bin/env python3
"""v0.9.76 visual + geometric preview — the update popup at EVERY size.

The field report: «اگه چنج‌لاگ طولانی باشه عمودی کلی جا می‌گیره و پنجره توی
فضای کوچیک پر می‌شه؛ بدتر از اون دیگه دکمه‌های آپدیت یا آپدیت نکردن رو
نمی‌بینی و نمی‌زنی / درستش کن تا توی هر اندازه‌ای بشه استفاده کرد /
چنج‌لاگ رو فقط ۵ خط نشون بده وقتی پنجره کوچیکه / از فضای افقی بیشتر
استفاده کن».

This page embeds the REAL popup CSS from work/assets/main.css and the REAL
markup shape from components.rs (body + pinned foot row), renders the Offer
phase with a 24-line changelog at FIVE window sizes, and MEASURES the
geometry with Playwright:

  * the ✓/✗ buttons' bounding boxes must sit INSIDE the viewport (the
    original bug: they fell below the fold and were unclickable);
  * the notes list must clamp to ~5 rows (104px) on a small window and
    grow with the room (340px cap);
  * the dialog must be 640px wide on a wide window;
  * the destination chip and the buttons must share ONE bottom row.

Screenshots: /home/z/my-project/download/sakura_v0976_update_popup.png
"""
import json
from pathlib import Path

from playwright.sync_api import sync_playwright

CSS_PATH = Path("/home/z/my-project/work/assets/main.css")
OUT_DIR = Path("/home/z/my-project/work/scripts/preview")
SHOT = Path("/home/z/my-project/download/sakura_v0976_update_popup.png")

css = CSS_PATH.read_text(encoding="utf-8")


def rule(selector: str) -> str:
    start = css.find(selector)
    if start < 0:
        raise SystemExit(f"selector {selector} not found in main.css")
    end = css.find("}", start)
    return css[start : end + 1]


def keyframes(name: str) -> str:
    start = css.find(f"@keyframes {name} {{")
    if start < 0:
        raise SystemExit(f"keyframes {name} missing")
    depth = 0
    i = start
    while True:
        if css[i] == "{":
            depth += 1
        elif css[i] == "}":
            depth -= 1
            if depth == 0:
                return css[start : i + 1]
        i += 1


popup_css = "\n".join([
    rule(".update-dialog {"),
    rule(".update-dialog-compact {"),
    rule(".update-dialog-body {"),
    rule(".update-dialog-body h3 {"),
    rule(".update-prompt {"),
    rule(".update-notes {"),
    rule(".update-notes-heading {"),
    rule(".update-notes ul {"),
    rule(".update-notes li {"),
    rule(".update-destination {"),
    rule(".update-busy {"),
    rule(".update-note {"),
    rule(".update-note.ok {"),
    rule(".update-note.error {"),
    rule(".update-dialog-foot {"),
    rule(".update-dialog-actions {"),
    rule(".update-icon-button {"),
    rule(".update-icon-button .update-icon {"),
    rule(".update-icon-button.ok .update-icon {"),
    rule(".update-icon-button.no .update-icon {"),
    rule(".update-icon-button.ok:hover:not(:disabled) {"),
    rule(".update-icon-button.no:hover:not(:disabled) {"),
    rule(".update-icon-button:disabled {"),
    rule(".update-check-spinner-row {"),
    rule(".update-check-spinner {"),
    rule(".update-check-blossom {"),
    rule(".update-check-label {"),
    keyframes("finding-in"),
    keyframes("spin"),
    keyframes("live-pulse"),
])

tokens = """
:root {
  --primary: #B48CE8; --secondary: #D5ADE0; --text: #EDE9F6; --text-dim: #B7B1CC;
  --muted: #9D97C5; --border: #574F75; --island: rgba(30,26,45,.85); --hover: rgba(60,52,88,.9);
  --elevated: rgba(38,33,58,.96); --card-shadow: rgba(0,0,0,.38);
  --button-text: #ffffff; --error: #E96C6C; --ok: #6CCB8D; --warn: #E9C46C;
}
* { box-sizing: border-box; }
html, body { margin: 0; height: 100%; background: #14111F; }
body { color: var(--text); font-family: 'Sakura Custom Font', 'Vazirmatn', sans-serif;
  --font-scale: 1; }
@font-face { font-family: 'Sakura Custom Font';
  src: url('../../assets/custom_fonts/Vazirmatn-Regular.ttf'); }
#stage { position: fixed; inset: 0; overflow: hidden; }
"""

# A LONG changelog — 24 lines, several wrapping to two visual rows at
# the card's width: exactly the v0.9.74 live-cut worst case.
NOTES_FA = [
    "۰٫۹٫۷۶ — پاپ‌آپِ به‌روزرسانی در هر اندازه",
    "کارت پاپ‌آپ سقف ارتفاع گرفت؛ دیگر از پنجره بیرون نمی‌زند",
    "لیست چنج‌لاگ فقط ناحیه اسکرول است — پنج خط در پنجره کوچک",
    "دکمه‌های ✓ و ✗ پایین کارت پین شدند",
    "مسیر مقصد کنار دکمه‌ها در یک ردیف نشسته است",
    "۰٫۹٫۷۵ — انبار runtime در build.sh",
    "runtime تایپ-۲ هم مثل appimagetool کش می‌شود",
    "بازیابی آفلاین از AppImage های موجود روی ماشین",
    "باگ SIGPIPE در خواندن نسخه glibc رفع شد",
    "۰٫۹٫۷۴ — چنج‌لاگ واقعی در پاپ‌آپ",
    "لیست تغییرات از CHANGELOG.md داخل باینری بریده می‌شود",
    "کپی در حال اجرا بعد از آپدیت به سطل زباله می‌رود",
    "انبار ابزار به پیش‌پرواز منتقل شد",
    "اسکرول جزیره میرورهای فعلی",
    "۰٫۹٫۷۳ — انبار ابزار (TOOL SHED)",
    "appimagetool یک بار دانلود و برای همیشه کش می‌شود",
    "پاسخ‌های ربوده‌شده ISP با راستی‌آزمایی ELF رد می‌شوند",
    "۰٫۹٫۷۲ — مسیر رمز NPVS قفل‌شده",
    "۰٫۹٫۷۱ — بازطراحی صفحه نصب",
    "انتخاب پوشه نصب با فایل‌پیکر سیستم",
    "چک‌باکس مرتب‌سازی: نسخه در حال اجرا به سطل زباله",
    "زمان‌بندی بررسی آپدیت ۱/۳/۵/۷ روز",
    "۰٫۹٫۷۰ — مرکز به‌روزرسانی و بررسی GitHub",
    "دکمه نصب سه چهره گرفت: نصب، نصب‌شده، به‌روزرسانی",
]
DEST = "/home/sakura/Applications/SakuraNetScope-0.9.76-x86_64.AppImage"
PROMPT_FA = ("نسخهٔ ۰٫۹٫۶۳ روی این سیستم نصب است؛ اجرای فعلی نسخهٔ ۰٫۹٫۷۶ است. "
             "نسخهٔ نصب‌شده به‌روزرسانی شود؟")

items = "".join(f"<li>{note}</li>" for note in NOTES_FA)

page_html = f"""<!DOCTYPE html>
<html lang="fa" dir="rtl">
<head><meta charset="utf-8"><title>v0.9.76 — the popup at every size</title>
<style>{tokens}{popup_css}</style></head>
<body>
<div id="stage">
  <div class="context-shield" style="position:fixed;inset:0;"></div>
  <div class="update-dialog" role="dialog" id="dialog">
    <div class="update-dialog-body">
      <h3>به‌روزرسانی نسخهٔ نصب‌شده</h3>
      <p class="update-prompt">{PROMPT_FA}</p>
      <div class="update-notes">
        <span class="update-notes-heading">تازه‌های این نسخه</span>
        <ul id="notes">{items}</ul>
      </div>
    </div>
    <div class="update-dialog-foot">
      <div class="update-destination" dir="ltr" title="{DEST}">{DEST}</div>
      <div class="update-dialog-actions">
        <button class="update-icon-button no" type="button" id="btn-no">
          <span class="update-icon">✗</span><span class="update-label">نه</span>
        </button>
        <button class="update-icon-button ok" type="button" id="btn-ok">
          <span class="update-icon">✓</span><span class="update-label">به‌روزرسانی</span>
        </button>
      </div>
    </div>
  </div>
</div>
</body></html>"""

OUT_DIR.mkdir(parents=True, exist_ok=True)
html_path = OUT_DIR / "v0976_popup_preview.html"
html_path.write_text(page_html, encoding="utf-8")

SIZES = [
    ("wide", 1280, 800),
    ("laptop", 900, 600),
    ("small", 640, 420),
    ("tiny", 480, 330),
    ("phoneish", 400, 300),
]

MEASURE = """
() => {
  const dialog = document.getElementById('dialog').getBoundingClientRect();
  const ok = document.getElementById('btn-ok').getBoundingClientRect();
  const no = document.getElementById('btn-no').getBoundingClientRect();
  const notes = document.getElementById('notes');
  const notes_rect = notes.getBoundingClientRect();
  const dest = document.querySelector('.update-destination').getBoundingClientRect();
  const actions = document.querySelector('.update-dialog-actions').getBoundingClientRect();
  return {
    vw: window.innerWidth, vh: window.innerHeight,
    dialog_w: Math.round(dialog.width), dialog_h: Math.round(dialog.height),
    dialog_top: Math.round(dialog.top), dialog_bottom: Math.round(dialog.bottom),
    ok_in_view: ok.top >= 0 && ok.bottom <= window.innerHeight &&
                ok.left >= 0 && ok.right <= window.innerWidth,
    no_in_view: no.top >= 0 && no.bottom <= window.innerHeight &&
                no.left >= 0 && no.right <= window.innerWidth,
    notes_h: Math.round(notes_rect.height),
    notes_scrollable: notes.scrollHeight > notes.clientHeight,
    notes_scroll_ratio: Math.round(notes.scrollHeight / Math.max(1, notes.clientHeight) * 100) / 100,
    dest_and_actions_same_row: Math.abs(dest.top - actions.top) < 6 &&
                               Math.abs(dest.bottom - actions.bottom) < 6,
  };
}
"""

results = {}
with sync_playwright() as pw:
    browser = pw.chromium.launch()
    for name, width, height in SIZES:
        page = browser.new_page(viewport={"width": width, "height": height})
        page.goto(html_path.as_uri())
        page.wait_for_timeout(120)
        results[name] = page.evaluate(MEASURE)
        page.screenshot(path=str(OUT_DIR / f"v0976_popup_{name}.png"))
        page.close()
    browser.close()

print(json.dumps(results, ensure_ascii=False, indent=1))

# ── The verdicts (printed loudly; the session reads them) ─────────────
failures = []
for name, m in results.items():
    if not m["ok_in_view"] or not m["no_in_view"]:
        failures.append(f"{name}: a ✓/✗ button left the viewport")
    if m["dialog_bottom"] > m["vh"]:
        failures.append(f"{name}: dialog bottom {m['dialog_bottom']} > viewport {m['vh']}")
    if not m["dest_and_actions_same_row"]:
        failures.append(f"{name}: destination and buttons not on one row")
    if m["dialog_w"] > m["vw"]:
        failures.append(f"{name}: dialog wider than viewport")

small = results["small"]
if not small["notes_scrollable"]:
    failures.append("small: the notes list does not scroll (clamp failed)")
tiny = results["tiny"]
if not tiny["notes_scrollable"]:
    failures.append("tiny: the notes list does not scroll (clamp failed)")
wide = results["wide"]
if abs(wide["dialog_w"] - 640) > 2:
    failures.append(f"wide: dialog width {wide['dialog_w']} != 640")
if wide["notes_h"] < 300:
    failures.append(f"wide: notes too short at a tall window ({wide['notes_h']}px)")

print("FAILURES:", failures if failures else "none — every size keeps the buttons reachable")
(OUT_DIR / "v0976_popup_measurements.json").write_text(
    json.dumps(results, ensure_ascii=False, indent=1), encoding="utf-8")
