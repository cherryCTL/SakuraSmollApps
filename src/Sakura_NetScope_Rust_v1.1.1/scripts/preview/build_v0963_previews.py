#!/usr/bin/env python3
"""v0.9.63 visual preview — renders the self-update popup in its phases
(Offer / Busy / Done) and materials (Default dark RTL, Aero LTR, Aqua RTL),
using the REAL rules from work/assets/main.css.

The dialog is re-anchored from `position: fixed` to inline blocks so one
scene page can show every instance at once — a visual check of the CSS
families (the ✓/✗ icon chips, the destination line, the busy pulse), not
of the Rust model (the unit tests pin that).
"""
import os

CSS_PATH = "/home/z/my-project/work/assets/main.css"
OUT_HTML = "/home/z/my-project/work/scripts/preview/v0963_preview.html"
OUT_SHOT = "/home/z/my-project/download/sakura_v0963_update_popup.png"

css = open(CSS_PATH, encoding="utf-8").read()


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


needed = [
    rule(".update-dialog"),
    rule(".update-dialog-body"),
    rule(".update-dialog-body h3"),
    rule(".update-prompt"),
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
    rule(".update-icon-button:active:not(:disabled)"),
    rule(".update-icon-button:disabled"),
    rule('[data-material="aero"] .update-dialog'),
    rule('[data-material="aero"] .update-destination'),
    rule('[data-material="aero"] .update-icon-button'),
    rule('[data-material="aero"] .update-icon-button.ok .update-icon'),
    rule('[data-material="aero"] .update-icon-button.no .update-icon'),
    rule('[data-material="aqua"] .update-dialog'),
    rule('[data-material="aqua"] .update-destination'),
    rule('[data-material="aqua"] .update-icon-button'),
    rule('[data-material="aqua"] .update-icon-button.ok .update-icon'),
    rule('[data-material="aqua"] .update-icon-button.no .update-icon'),
    keyframes("finding-in"),
    keyframes("live-pulse"),
]
extracted_css = "\n".join(needed)

tokens = """
:root {
  --primary: #B48CE8; --secondary: #D5ADE0; --text: #EDE9F6; --text-dim: #B7B1CC;
  --muted: #9D97C5; --border: #574F75; --island: rgba(30,26,45,.85); --hover: rgba(60,52,88,.9);
  --elevated: rgba(38,33,58,.96); --card-shadow: rgba(0,0,0,.38);
  --button-text: #ffffff; --error: #E96C6C; --ok: #6CCB8D; --warn: #E9C46C;
  --aero-menu: rgba(44,38,66,.72); --aero-rim-strong: rgba(212,190,235,.5);
  --aero-top-rim: rgba(255,255,255,.16); --aero-input: rgba(52,45,78,.55);
  --aero-primary: rgba(180,140,232,.85);
  --aqua-sheen-a: rgba(255,255,255,.22); --aqua-sheen-b: rgba(255,255,255,.04);
  --aqua-menu-a: rgba(58,50,86,.92); --aqua-menu-b: rgba(36,31,56,.96);
  --aqua-rim: rgba(158,130,196,.5); --aqua-shadow: rgba(0,0,0,.42);
  --aqua-gloss: rgba(255,255,255,.14); --aqua-gloss-strong: rgba(255,255,255,.3);
  --aqua-input-a: rgba(46,40,70,.9); --aqua-input-b: rgba(30,26,48,.95);
  --aqua-primary-a: rgba(180,140,232,.95); --aqua-primary-c: rgba(120,88,190,.9);
}
* { box-sizing: border-box; }
body { margin: 0; padding: 26px; background: #14111F; color: var(--text);
  font-family: 'Sakura Custom Font', 'Vazirmatn', sans-serif; }
@font-face { font-family: 'Sakura Custom Font'; src: url('../../assets/custom_fonts/Vazirmatn-Regular.ttf'); }
.scene { max-width: 620px; margin: 0 auto; display: flex; flex-direction: column; gap: 26px; }
.cap { color: var(--text-dim); font-size: 10.5px; margin: 0 0 8px; }
"""

PROMPT_FA = "نسخهٔ ۰٫۹٫۶۲ روی این سیستم نصب است؛ اجرای فعلی نسخهٔ ۰٫۹٫۶۳ است. نسخهٔ نصب‌شده به‌روزرسانی شود؟"
DEST = "/home/sakura/Applications/SakuraNetScope-0.9.63-x86_64.AppImage"
DONE_FA = ("نسخهٔ ۰٫۹٫۶۳ به‌جای نسخهٔ ۰٫۹٫۶۲ در " + DEST +
           " نصب شد؛ راه‌انداز .desktop از نو ساخته شد و نسخهٔ قدیمی به سطل زباله رفت.")
PROMPT_EN = "Version 0.9.62 is installed on this computer; this run is version 0.9.63. Update the installed copy?"


def dialog(body: str, actions: str, extra: str = "") -> str:
    return f"""<div class="update-dialog" role="dialog" {extra}>
  <div class="update-dialog-body"><h3>به‌روزرسانی نسخهٔ نصب‌شده</h3>{body}</div>
  <div class="update-dialog-actions">{actions}</div>
</div>"""


def decline(confirm_disabled: bool = False, close: bool = False) -> str:
    label = "بستن" if close else "نه"
    aria = label
    dis = ' disabled' if confirm_disabled else ''
    return f"""<button class="update-icon-button no" type="button" aria-label="{aria}"{dis}>
      <span class="update-icon">✗</span><span class="update-label">{label}</span></button>"""


def accept(disabled: bool = False) -> str:
    dis = ' disabled' if disabled else ''
    return f"""<button class="update-icon-button ok" type="button" aria-label="به‌روزرسانی"{dis}>
      <span class="update-icon">✓</span><span class="update-label">به‌روزرسانی</span></button>"""


def en_buttons() -> str:
    return """<button class="update-icon-button no" type="button" aria-label="No">
      <span class="update-icon">✗</span><span class="update-label">No</span></button>
<button class="update-icon-button ok" type="button" aria-label="Update">
  <span class="update-icon">✓</span><span class="update-label">Update</span></button>"""


offer_fa = dialog(
    f'<p class="update-prompt">{PROMPT_FA}</p><div class="update-destination" dir="ltr">{DEST}</div>',
    decline() + accept(),
)
busy_fa = dialog(
    f'<p class="update-prompt">{PROMPT_FA}</p><div class="update-destination" dir="ltr">{DEST}</div>'
    '<p class="update-busy" role="status">در حال به‌روزرسانی…</p>',
    decline(True) + accept(True),
)
done_fa = dialog(
    f'<p class="update-note ok" role="status">{DONE_FA}</p>',
    decline(close=True),
)

page = f"""<!DOCTYPE html>
<html lang="fa" dir="rtl">
<head><meta charset="utf-8"><title>v0.9.63 preview</title>
<style>{tokens}{extracted_css}
/* Re-anchor the fixed-position dialog into the inline scene grid — placed
   AFTER the extracted rules so the real geometry cannot fight back. */
.update-dialog {{ position: relative !important; top: 0 !important; left: auto !important; transform: none !important; margin: 0 auto; }}
</style></head>
<body>
<div class="scene">

  <div>
    <p class="cap">۱ — پرسش (متریالِ Default، تاریک، RTL): دو دکمه‌ی آیکونی، ✗ نه و ✓ به‌روزرسانی</p>
    {offer_fa}
  </div>

  <div>
    <p class="cap">۲ — در حال اجرا: دکمه‌ها خاموش، خطِ مقصد و نبضِ زنده</p>
    {busy_fa}
  </div>

  <div>
    <p class="cap">۳ — انجام‌شده: یادداشتِ سبز + ✗ بستن</p>
    {done_fa}
  </div>

  <div data-material="aero" dir="ltr" style="text-align:left">
    <p class="cap">4 — Aero material, LTR (question in English)</p>
    <div class="update-dialog" role="dialog">
      <div class="update-dialog-body">
        <h3 style="text-align:left">Update the installed version</h3>
        <p class="update-prompt" style="text-align:left">{PROMPT_EN}</p>
        <div class="update-destination">{DEST}</div>
      </div>
      <div class="update-dialog-actions" style="justify-content:flex-end">{en_buttons()}</div>
    </div>
  </div>

  <div data-material="aqua">
    <p class="cap">۵ — متریالِ Aqua (پرسش، فارسی)</p>
    <div class="update-dialog" role="dialog">
      <div class="update-dialog-body"><h3>به‌روزرسانی نسخهٔ نصب‌شده</h3>
      <p class="update-prompt">{PROMPT_FA}</p>
      <div class="update-destination" dir="ltr">{DEST}</div></div>
      <div class="update-dialog-actions">{decline()}{accept()}</div>
    </div>
  </div>

</div>
</body></html>"""

os.makedirs(os.path.dirname(OUT_HTML), exist_ok=True)
open(OUT_HTML, "w", encoding="utf-8").write(page)
print(f"wrote {OUT_HTML} ({len(page)} bytes)")

from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch()
    browser_page = browser.new_page(viewport={"width": 720, "height": 1200}, device_scale_factor=2)
    browser_page.goto(f"file://{OUT_HTML}")
    browser_page.wait_for_timeout(500)
    full = browser_page.screenshot(full_page=True)
    open(OUT_SHOT, "wb").write(full)
    browser.close()
print(f"wrote {OUT_SHOT}")
