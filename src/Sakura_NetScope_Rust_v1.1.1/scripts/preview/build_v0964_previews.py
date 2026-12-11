#!/usr/bin/env python3
"""v0.9.64 visual preview — two scenes:

1. the LIVING OCEAN (content surface): the real baked spans from
   `render_v0964_preview_spans` (the ignored Rust test that runs the REAL
   spawn + petal_css model), wrapped in the REAL petal CSS from
   work/assets/main.css — the seaweed rooted at the seabed, the crosser
   mid-dive, the explorer mid-turn, the bubbles rising;
2. the UPDATE POPUP with its new "What's new" mini change summary
   (Default dark RTL + Aero LTR), the busy phase, and the done note that
   now reports EVERY refreshed integration (the field report's ask).

The animations run live (the scene screenshots freeze them at their baked
mid-flight ages through a paused play-state, exactly the v0962 preview's
approach).
"""
import json
import os

CSS_PATH = "/home/z/my-project/work/assets/main.css"
SPANS_PATH = "/home/z/my-project/work/scripts/preview/v0964_spans.json"
OUT_HTML = "/home/z/my-project/work/scripts/preview/v0964_preview.html"
OUT_SHOT = "/home/z/my-project/download/sakura_v0964_living_ocean.png"
OUT_SHOT_POPUP = "/home/z/my-project/download/sakura_v0964_update_popup.png"

css = open(CSS_PATH, encoding="utf-8").read()
spans = json.load(open(SPANS_PATH, encoding="utf-8"))


def rule(selector: str, after: int = 0) -> str:
    start = css.find(selector, after)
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


ocean_css = "\n".join([
    rule(".petal-flock"),
    rule(".petals-paused"),
    rule(".petal-flock.flying::after"),
    keyframes("petal-pump"),
    rule(".sidebar-petal"),
    keyframes("petal-fall"),
    keyframes("petal-spin"),
    rule(".sidebar-petal-bubble"),
    rule(".sidebar-petal-fish"),
    rule(".sidebar-petal-fish::before"),
    rule(".sidebar-petal-fish::after"),
    rule(".sidebar-petal-seaweed"),
    rule(".sidebar-petal-seaweed::before,\n.sidebar-petal-seaweed::after"),
    # The individual frond rules: search AFTER the combined rule so the
    # combined `::after {` tail cannot shadow the standalone `::after {`.
    rule(".sidebar-petal-seaweed::before {"),
    rule(".sidebar-petal-seaweed::after {", css.find(".sidebar-petal-seaweed::before {")),
    keyframes("petal-sway"),
])

popup_css = "\n".join([
    rule(".update-dialog"),
    rule(".update-dialog-body"),
    rule(".update-dialog-body h3"),
    rule(".update-prompt"),
    rule(".update-notes"),
    rule(".update-notes-heading"),
    rule(".update-notes ul"),
    rule(".update-notes li"),
    rule(".update-destination"),
    rule(".update-busy"),
    rule(".update-note"),
    rule(".update-note.ok"),
    rule(".update-note.error"),
    rule(".update-dialog-actions"),
    rule(".update-icon-button"),
    rule(".update-icon-button .update-icon"),
    rule(".update-icon-button.ok .update-icon"),
    rule(".update-icon-button.no .update-icon"),
    rule(".update-icon-button.ok:hover:not(:disabled)"),
    rule(".update-icon-button.no:hover:not(:disabled)"),
    rule(".update-icon-button:disabled"),
    rule('[data-material="aero"] .update-dialog'),
    rule('[data-material="aero"] .update-destination'),
    rule('[data-material="aero"] .update-icon-button'),
    rule('[data-material="aero"] .update-icon-button.ok .update-icon'),
    rule('[data-material="aero"] .update-icon-button.no .update-icon'),
    keyframes("finding-in"),
    keyframes("live-pulse"),
])

tokens = """
:root {
  --primary: #B48CE8; --secondary: #D5ADE0; --text: #EDE9F6; --text-dim: #B7B1CC;
  --muted: #9D97C5; --border: #574F75; --island: rgba(30,26,45,.85); --hover: rgba(60,52,88,.9);
  --elevated: rgba(38,33,58,.96); --card-shadow: rgba(0,0,0,.38);
  --button-text: #ffffff; --error: #E96C6C; --ok: #6CCB8D; --warn: #E9C46C;
  --aero-menu: rgba(44,38,66,.72); --aero-rim-strong: rgba(212,190,235,.5);
  --aero-top-rim: rgba(255,255,255,.16); --aero-input: rgba(52,45,78,.55);
  --aero-primary: rgba(180,140,232,.85);
}
* { box-sizing: border-box; }
body { margin: 0; padding: 26px; background: #14111F; color: var(--text);
  font-family: 'Sakura Custom Font', 'Vazirmatn', sans-serif; }
@font-face { font-family: 'Sakura Custom Font'; src: url('../../assets/custom_fonts/Vazirmatn-Regular.ttf'); }
.scene { max-width: 1080px; margin: 0 auto; display: flex; flex-direction: column; gap: 26px; }
.cap { color: var(--text-dim); font-size: 10.5px; margin: 0 0 8px; line-height: 1.7; }
.sea { position: relative; height: 420px; border: 1px solid var(--border);
  border-radius: 18px; background: linear-gradient(180deg, rgba(24,20,40,.9), rgba(15,13,26,.95));
  overflow: hidden; }
.sea .petal-flock { position: absolute; inset: 0; }
"""

BODY_CLASS = {
    "bubble": "sidebar-petal-bubble",
    "fish": "sidebar-petal-fish",
    "seaweed": "sidebar-petal-seaweed",
}


def ocean_members() -> str:
    # Freeze the live flights at their baked mid-flight ages: the preview
    # pins --petal-play-state so the screenshot lands exactly where each
    # member was baked (the v0962 preview's own approach).
    out = []
    for index, span in enumerate(spans):
        out.append(
            f'<span class="sidebar-petal" style="{span["css"]}">'
            f'<span class="{BODY_CLASS[span["body"]]}"></span></span>'
        )
    return "".join(out)


ocean_page = f"""<!DOCTYPE html>
<html lang="fa" dir="rtl">
<head><meta charset="utf-8"><title>v0.9.64 — the living ocean</title>
<style>{tokens}{ocean_css}
.sea {{ --petal-play-state: paused; }}
</style></head>
<body>
<div class="scene">
  <div>
    <p class="cap">۱ — اقیانوسِ زنده (سطحِ محتوا): ماهیِ عبوری با شیرجه، ماهیِ کاوشگر وسطِ چرخشِ ۱۸۰ درجه، علفِ دریایی ریشه‌دار درِ کف (۳۵px و ۶۳px — «کوچیک و بزرگ»)، حباب‌ها در حالِ بالا رفتن</p>
    <div class="sea"><div class="petal-flock flying" style="--petal-play-state: paused;">{ocean_members()}</div></div>
  </div>
</div>
</body></html>"""

# ── The popup page ────────────────────────────────────────────────────────

PROMPT_FA = ("نسخهٔ ۰٫۹٫۶۳ روی این سیستم نصب است؛ اجرای فعلی نسخهٔ ۰٫۹٫۶۴ است. "
             "نسخهٔ نصب‌شده به‌روزرسانی شود؟")
DEST = "/home/sakura/Applications/SakuraNetScope-0.9.64-x86_64.AppImage"
NOTES_FA = [
    "ماهی‌های اقیانوس زنده‌تر شدند — شیرجه، چرخش و تغییر سرعت",
    "علف دریایی موج‌خور به کف دریا اضافه شد",
    "به‌روزرسانی شورتکات دسکتاپ و فرمان ترمینال را هم از نو می‌نویسد",
    "پرفورمنس بهتر شده",
    "رفع اشکال",
]
DONE_FA = ("نسخهٔ ۰٫۹٫۶۴ به‌جای نسخهٔ ۰٫۹٫۶۳ در " + DEST +
           " نصب شد؛ راه‌انداز .desktop از نو ساخته شد، شورتکات دسکتاپ از نو نوشته شد، "
           "فرمان sakura-netscope به فایل جدید اشاره می‌کند؛ نسخهٔ قدیمی به سطل زباله رفت.")
NOTES_EN = [
    "Livelier ocean fish — dives, turns and speed changes",
    "Seaweed swaying on the seabed",
    "The update now also refreshes the desktop shortcut and the terminal command",
    "Performance improved",
    "Bug fixes",
]


def notes_block(notes: list[str]) -> str:
    items = "".join(f"<li>{note}</li>" for note in notes)
    heading_fa = "تازه‌های این نسخه"
    return (f'<div class="update-notes"><span class="update-notes-heading">{heading_fa}</span>'
            f"<ul>{items}</ul></div>")


def dialog(body: str, actions: str, extra: str = "") -> str:
    return f"""<div class="update-dialog" role="dialog" {extra}>
  <div class="update-dialog-body"><h3>به‌روزرسانی نسخهٔ نصب‌شده</h3>{body}</div>
  <div class="update-dialog-actions">{actions}</div>
</div>"""


def decline(confirm_disabled: bool = False, close: bool = False) -> str:
    label = "بستن" if close else "نه"
    dis = ' disabled' if confirm_disabled else ''
    return f"""<button class="update-icon-button no" type="button" aria-label="{label}"{dis}>
      <span class="update-icon">✗</span><span class="update-label">{label}</span></button>"""


def accept(disabled: bool = False) -> str:
    dis = ' disabled' if disabled else ''
    return f"""<button class="update-icon-button ok" type="button" aria-label="به‌روزرسانی"{dis}>
      <span class="update-icon">✓</span><span class="update-label">به‌روزرسانی</span></button>"""


offer_fa = dialog(
    f'<p class="update-prompt">{PROMPT_FA}</p>{notes_block(NOTES_FA)}'
    f'<div class="update-destination" dir="ltr">{DEST}</div>',
    decline() + accept(),
)
busy_fa = dialog(
    f'<p class="update-prompt">{PROMPT_FA}</p>{notes_block(NOTES_FA)}'
    f'<div class="update-destination" dir="ltr">{DEST}</div>'
    '<p class="update-busy" role="status">در حال به‌روزرسانی…</p>',
    decline(True) + accept(True),
)
done_fa = dialog(
    f'<p class="update-note ok" role="status">{DONE_FA}</p>',
    decline(close=True),
)

en_buttons = """<button class="update-icon-button no" type="button" aria-label="No">
      <span class="update-icon">✗</span><span class="update-label">No</span></button>
<button class="update-icon-button ok" type="button" aria-label="Update">
  <span class="update-icon">✓</span><span class="update-label">Update</span></button>"""

aero_offer = f"""<div data-material="aero" dir="ltr" style="text-align:left">
  <div class="update-dialog" role="dialog">
    <div class="update-dialog-body">
      <h3 style="text-align:left">Update the installed version</h3>
      <p class="update-prompt" style="text-align:left">Version 0.9.63 is installed on this computer; this run is version 0.9.64. Update the installed copy?</p>
      <div class="update-notes"><span class="update-notes-heading" style="text-align:left">What's new</span>
      <ul>{''.join(f'<li>{note}</li>' for note in NOTES_EN)}</ul></div>
      <div class="update-destination">{DEST}</div>
    </div>
    <div class="update-dialog-actions" style="justify-content:flex-end">{en_buttons}</div>
  </div>
</div>"""

popup_page = f"""<!DOCTYPE html>
<html lang="fa" dir="rtl">
<head><meta charset="utf-8"><title>v0.9.64 — the update popup</title>
<style>{tokens}{popup_css}
.update-dialog {{ position: relative !important; top: 0 !important; left: auto !important; transform: none !important; margin: 0 auto; }}
</style></head>
<body>
<div class="scene">
  <div>
    <p class="cap">۱ — پرسش + کارتِ «تازه‌های این نسخه» (Default، تاریک، RTL)</p>
    {offer_fa}
  </div>
  <div>
    <p class="cap">۲ — در حالِ اجرا: دکمه‌ها خاموش، کارت و خطِ مقصد</p>
    {busy_fa}
  </div>
  <div>
    <p class="cap">۳ — انجام‌شده: یادداشتِ سبز حالا هر یکپارچه‌سازیِ تازه‌شده را با نام می‌گوید</p>
    {done_fa}
  </div>
  <div>
    <p class="cap">4 — Aero material, LTR (the notes card in English)</p>
    {aero_offer}
  </div>
</div>
</body></html>"""

os.makedirs(os.path.dirname(OUT_HTML), exist_ok=True)
open(OUT_HTML, "w", encoding="utf-8").write(ocean_page)
open(OUT_HTML.replace("v0964_preview.html", "v0964_popup_preview.html"), "w", encoding="utf-8").write(popup_page)
print(f"wrote {OUT_HTML} + the popup twin")

from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch()
    page = browser.new_page(viewport={"width": 1020, "height": 560}, device_scale_factor=2)
    page.goto(f"file://{OUT_HTML}")
    page.wait_for_timeout(600)
    page.screenshot(path=OUT_SHOT)
    page.goto(f"file://{OUT_HTML.replace('v0964_preview.html', 'v0964_popup_preview.html')}")
    page.wait_for_timeout(500)
    full = page.screenshot(full_page=True)
    open(OUT_SHOT_POPUP, "wb").write(full)
    browser.close()
print(f"wrote {OUT_SHOT}")
print(f"wrote {OUT_SHOT_POPUP}")
