#!/usr/bin/env python3
"""v0.9.81 GEOMETRY verification — programmatic (no eyeballs needed):

  1. the manage prefix trio (select + rename + delete) sits on ONE line;
  2. the add row sits ABOVE the item list, the sort row BELOW it;
  3. the dimmed (last-prefix) delete button is disabled;
  4. the VPN island titles start at the heading's START edge with the
     action cluster at the far end (logical, RTL-aware);
  5. the default proxy chip paints the highlight class;
  6. the search launcher's open tooltip is anchored inline-end — never
     centred under the button toward the seam toggle.

Usage: python3 scripts/preview/v0981_measure.py
"""
from pathlib import Path
from playwright.sync_api import sync_playwright

HERE = Path(__file__).parent
URI = (HERE / "v0981_monitoring_vpn_preview.html").as_uri()

FAILURES: list[str] = []


def check(label: str, ok: bool, detail: str = "") -> None:
    print(f"  {'PASS' if ok else 'FAIL'} — {label}{(' (' + detail + ')') if detail and not ok else ''}")
    if not ok:
        FAILURES.append(label)


def box(page, selector: str):
    handle = page.locator(selector).first
    return handle.bounding_box()


def logical(page, selector: str):
    """Bounding box with logical edges: start = the RIGHT edge when the
    ELEMENT's own direction is RTL, the LEFT edge otherwise."""
    handle = page.locator(selector).first
    raw = handle.bounding_box()
    if raw is None:
        return None
    rtl = handle.evaluate("el => getComputedStyle(el).direction === 'rtl'")
    if rtl:
        return {**raw, "start": raw["x"] + raw["width"], "end": raw["x"]}
    return {**raw, "start": raw["x"], "end": raw["x"] + raw["width"]}


def overlap(a, b) -> bool:
    if a is None or b is None:
        return False
    ax, ay = a["x"], a["y"]
    bx, by = b["x"], b["y"]
    return not (
        ax + a["width"] <= bx
        or bx + b["width"] <= ax
        or ay + a["height"] <= by
        or by + b["height"] <= ay
    )


def main() -> None:
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        page = browser.new_page(viewport={"width": 1040, "height": 900})
        page.goto(URI)

        print("— manage islands —")
        select = box(page, ".manage-grid .island >> nth=0 >> .manage-prefix-controls .prefix-select")
        rename = box(page, ".manage-grid .island >> nth=0 >> .manage-prefix-controls .vpn-action:not(.danger)")
        delete = box(page, ".manage-grid .island >> nth=0 >> .manage-prefix-controls .vpn-action.danger")
        add = box(page, ".manage-grid .island >> nth=0 >> .manage-add-row")
        items = box(page, ".manage-grid .island >> nth=0 >> .manage-item-list")
        sort = box(page, ".manage-grid .island >> nth=0 >> .manage-sort-row")
        title = page.locator(".manage-grid .island >> nth=0 >> .island-title").inner_text()
        check("title carries the count", "۱۹" in title, title)
        same_line = (
            select
            and rename
            and delete
            and rename["y"] < select["y"] + select["height"]
            and select["y"] < rename["y"] + rename["height"]
            and delete["y"] < select["y"] + select["height"]
            and select["y"] < delete["y"] + delete["height"]
        )
        check("prefix trio on ONE line", bool(same_line),
              f"y: {select and select['y']}, {rename and rename['y']}, {delete and delete['y']}")
        check("add row ABOVE the item list",
              bool(add and items and add["y"] + add["height"] <= items["y"] + 2))
        check("sort row BELOW the item list",
              bool(items and sort and sort["y"] >= items["y"] + items["height"] - 2))
        disabled_delete = page.locator(
            ".manage-grid .island >> nth=1 >> .manage-prefix-controls .vpn-action.danger"
        )
        check("single-prefix delete is disabled", disabled_delete.is_disabled())
        trio_spread = (
            abs(rename["y"] - delete["y"])
            if rename and delete
            else 999
        )
        check("rename and delete share their line", trio_spread < 1, str(trio_spread))

        print("— VPN islands —")
        for index, name in enumerate(["proxy", "npv", "remote"]):
            island = logical(page, f".vpn-settings .island >> nth={index}")
            title_box = logical(page, f".vpn-settings .island >> nth={index} >> .island-title")
            actions = logical(page, f".vpn-settings .island >> nth={index} >> .island-heading-actions")
            ok_start = title_box and island and abs(title_box["start"] - (island["start"] - 16)) < 14
            ok_opposite = title_box and actions and actions["end"] < title_box["start"]
            check(f"{name}: title at the start edge", bool(ok_start),
                  f"title start {title_box and title_box['start']}, island start {island and island['start']}")
            check(f"{name}: actions opposite the title", bool(ok_opposite))
        pill_on = page.locator(".vpn-state-pill.on")
        check("two highlighted state pills", pill_on.count() == 2, str(pill_on.count()))
        default_chip = page.locator(".vpn-settings .island >> nth=0 >> .proxy-chip.default")
        check("exactly one default chip in the live island", default_chip.count() == 1,
              str(default_chip.count()))
        menu = box(page, ".proxy-chip-menu")
        chip = box(page, ".proxy-chip >> nth=1")
        check("chip menu opens under its chip",
              bool(menu and chip and menu["y"] >= chip["y"] + chip["height"] - 2))

        print("— dialog —")
        dialog = box(page, ".modal-card")
        icon_row = box(page, ".prefix-icon-row")
        picked = box(page, ".prefix-icon-pick.picked")
        check("add-prefix dialog sized", bool(dialog and 320 < dialog["width"] < 640))
        check("icon picker present with a picked glyph", bool(icon_row and picked))

        print("— sound customize —")
        names = page.locator(".sound-event-name").all_inner_texts()
        check("event renamed", names == ["نوتفیکیشن", "پایان فچ"], str(names))

        print("— search tooltip vs seam toggle (RTL) —")
        # The preview HTML paints the chip menu OPEN (with its fixed shield);
        # the real app only mounts it while open — drop it for this check.
        page.evaluate(
            "() => document.querySelectorAll('.proxy-chip-menu-shield, .proxy-chip-menu').forEach(el => el.remove())"
        )
        launcher = page.locator(".window-dock-search")
        toggle = page.locator(".sidebar-collapse-toggle")
        launcher.hover()
        page.wait_for_timeout(700)
        tip_state = page.evaluate(
            """() => {
                const el = document.querySelector('.window-dock-search');
                const after = getComputedStyle(el, '::after');
                return { tip: after.content, anchor: after.insetInlineEnd,
                         left: after.left, right: after.right, transform: after.transform };
            }"""
        )
        toggle_box = toggle.bounding_box()
        launcher_box = launcher.bounding_box()
        # The tooltip's inline-END edge is flush with the button's edge (0)
        # and un-centred (no translateX), so the bubble grows AWAY from the
        # seam the toggle straddles.
        check(
            "tooltip anchored inline-end, not centred",
            tip_state["anchor"] == "0px"
            and "translateX" not in tip_state["transform"]
            and tip_state["tip"].strip('"') == "باز کردن یافتن",
            str(tip_state),
        )
        check("no box overlap between launcher and toggle",
              not overlap(launcher_box, toggle_box))

        browser.close()

    print()
    if FAILURES:
        print(f"{len(FAILURES)} FAILURES: {FAILURES}")
        raise SystemExit(1)
    print("ALL GEOMETRY CHECKS PASS")


if __name__ == "__main__":
    main()
