#!/usr/bin/env python3
"""v0.9.82 verification — programmatic (no eyeballs needed):

  1. the ON pills paint the PRIMARY fill (the "Add source" twin) and the
     OFF pill the plain action-button surface (the "Refresh all enabled"
     twin) — computed styles, not class names;
  2. the chips sit BELOW the speed-test dropdown (RTL-aware logical
     boxes) and answer a click with the pointer cursor;
  3. the edit dialog's make-default / delete pair rides the action row's
     START end with cancel/save at the far END end;
  4. the dashboard proxy column's first row is «اسم پراکسی», above
     «پراکسی سیستم».

Usage: python3 scripts/preview/v0982_measure.py
"""
from pathlib import Path
from playwright.sync_api import sync_playwright

HERE = Path(__file__).parent
URI = (HERE / "v0982_pill_chips_preview.html").as_uri()

FAILURES: list[str] = []


def check(label: str, ok: bool, detail: str = "") -> None:
    print(f"  {'PASS' if ok else 'FAIL'} — {label}{(' (' + detail + ')') if detail and not ok else ''}")
    if not ok:
        FAILURES.append(label)


def logical(page, selector: str):
    handle = page.locator(selector).first
    raw = handle.bounding_box()
    if raw is None:
        return None
    rtl = handle.evaluate("el => getComputedStyle(el).direction === 'rtl'")
    if rtl:
        return {**raw, "start": raw["x"] + raw["width"], "end": raw["x"]}
    return {**raw, "start": raw["x"], "end": raw["x"] + raw["width"]}


def main() -> None:
    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 960, "height": 1100})
        page.emulate_media(color_scheme="dark")
        page.goto(URI)
        page.wait_for_timeout(150)

        print("v0.9.82 — the pill paint, the click-to-edit chips, the proxy name row")

        # ── 1. the pill paint ─────────────────────────────────────────
        on_pill = page.locator("#proxy-island-on [data-setting-id='use-proxy']")
        on_bg = on_pill.evaluate("el => getComputedStyle(el).backgroundColor")
        on_fg = on_pill.evaluate("el => getComputedStyle(el).color")
        check("the ON pill paints the primary fill",
              on_bg == "rgb(180, 140, 232)", on_bg)
        check("the ON pill keeps the button-text color",
              on_fg in ("rgb(255, 255, 255)", "rgba(255, 255, 255, 1)"), on_fg)

        off_pill = page.locator("#proxy-island-off .vpn-state-pill")
        off_bg = off_pill.evaluate("el => getComputedStyle(el).backgroundColor")
        # The reference is a plain SECONDARY action button — the
        # "Restore default directories" (Refresh-all-enabled) twin.
        refresh_twin = page.locator("#vpn-dirs .island-heading-actions .action-button:not(.primary)")
        ref_bg = refresh_twin.evaluate("el => getComputedStyle(el).backgroundColor")
        check("the OFF pill paints the plain action-button surface (the refresh-all twin)",
              off_bg == ref_bg, f"{off_bg} vs {ref_bg}")

        remove_pill = page.locator("#remove-after-pill")
        remove_bg = remove_pill.evaluate("el => getComputedStyle(el).backgroundColor")
        check("the remove-after pill paints the primary fill while on",
              remove_bg == "rgb(180, 140, 232)", remove_bg)
        remove_text = remove_pill.inner_text().strip()
        check("the remove-after pill wears the SHORT name",
              "حذف بعد از تبدیل" in remove_text, remove_text)
        use_text = on_pill.inner_text().strip()
        check("the use-proxy pill wears the SHORT name",
              "پریفیکس برای پایش" in use_text, use_text)

        # ── 2. the chips BELOW the dropdown ──────────────────────────
        dropdown = logical(page, "#proxy-island-on .setting-field[data-setting-id='speedtest-proxy']")
        chips = logical(page, "#proxy-island-on .proxy-prefix-chips")
        check("the chips row renders BELOW the speed-test dropdown",
              chips["y"] >= dropdown["y"] + dropdown["height"] - 1,
              f"chips y={chips['y']} vs dropdown bottom={dropdown['y'] + dropdown['height']}")

        chip_cursor = page.locator("#chip-default").evaluate("el => getComputedStyle(el).cursor")
        check("a chip answers with the pointer cursor", chip_cursor == "pointer", chip_cursor)

        chip_bg = page.locator("#chip-default").evaluate("el => getComputedStyle(el).backgroundColor")
        plain_chip_bg = page.locator("#chip-office").evaluate("el => getComputedStyle(el).backgroundColor")
        check("the default chip keeps its highlight paint", chip_bg != plain_chip_bg,
              f"{chip_bg} vs {plain_chip_bg}")

        # A CLICK on the chip must be wired (the preview's chips carry the
        # same onclick contract the rsx does — here we assert the role).
        role = page.locator("#chip-office").get_attribute("role")
        check("the chip carries the button role", role == "button", str(role))

        # ── 3. the dialog's editing pair ─────────────────────────────
        actions = logical(page, "#dialog-actions")
        pair = logical(page, "#editing-actions")
        make_default = page.locator("#make-default-btn")
        delete_btn = page.locator("#delete-btn")
        check("the make-default button rides the dialog",
              make_default.count() == 1 and "پیش‌فرض کردن" in make_default.inner_text())
        delete_class = delete_btn.get_attribute("class") or ""
        check("the delete button wears the danger class", "danger" in delete_class, delete_class)
        # RTL: the pair's START (right) edge sits at the row's START side;
        # the cancel/save cluster keeps the far END (left) side.
        check("the editing pair owns the row's START end (RTL)",
              pair["start"] >= actions["start"] - 2 and pair["start"] <= actions["start"] + 80,
              f"pair start={pair['start']} row start={actions['start']}")
        pair_end_distance = abs(pair["end"] - actions["end"])
        check("cancel/save keep the far END (the pair is pushed away from it)",
              pair_end_distance > 120, f"pair end {pair['end']} vs row end {actions['end']}")

        # ── 4. the dashboard's proxy name row ────────────────────────
        name_row = logical(page, "#proxy-name-row")
        system_row = logical(page, "#system-proxy-row")
        check("«اسم پراکسی» sits ABOVE «پراکسی سیستم»",
              name_row["y"] < system_row["y"],
              f"name y={name_row['y']} system y={system_row['y']}")
        name_text = page.locator("#proxy-name-row").inner_text().strip()
        check("the proxy name row shows the chosen prefix's name",
              "اسم پراکسی" in name_text and "اداره" in name_text, name_text)

        page.screenshot(path=str(HERE / "v0982_shots" / "v0982_pill_chips.png"), full_page=True)
        browser.close()

    print()
    if FAILURES:
        print(f"FAILED: {len(FAILURES)} — {FAILURES}")
        raise SystemExit(1)
    print("ALL CHECKS PASSED")


if __name__ == "__main__":
    main()
