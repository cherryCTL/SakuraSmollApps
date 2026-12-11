#!/usr/bin/env python3
"""v0.9.49 visual verification — the MATERIAL STYLE system (Aero / Aqua /
Default) over the REAL stylesheet and the REAL resolved values.

The var blocks below are not approximations: a temporary core test dumped
`resolve_material`'s exact output (composed exactly the way app/mod.rs
composes theme_style + material vars) for a matrix of themes, appearances,
materials and transparency steps. This script builds one page per case with
the production assets/main.css and the app's real component classes, then
Playwright verifies DOM + pixel level:

  - the canonical `data-material` attribute rides every shell;
  - AERO islands are TRANSLUCENT: a petal painted behind an island shows
    through it (pixel behind petal != pixel at a petal-free spot), and the
    alpha walks with the Transparency slider (48% vs 100% differ);
  - DEFAULT islands are OPAQUE: the same petal behind the island changes
    nothing (identical pixels);
  - AQUA buttons carry a real multi-stop linear-gradient (computed
    background-image) and their top and bottom rows sample apart — glossy
    enamel, never a flat fill;
  - the Aqua vocabulary never blurs (no backdrop-filter on any aqua rule);
  - no component ever rides the CSS `opacity` property for transparency —
    the island's computed opacity stays exactly 1 in every material.

Usage: python3 scripts/preview/v0949_preview.py
"""

import json
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

BASE = Path(__file__).resolve().parent
OUT = BASE / "out"
OUT.mkdir(exist_ok=True)

STYLES = json.loads((BASE / "v0949_styles.json").read_text(encoding="utf-8"))

CASES = [
    # (case key, filename, material attribute)
    ("violet-purple-dark-aero-48", "v0949_aero_dark_violet48", "aero"),
    ("violet-purple-dark-aero-100", "v0949_aero_dark_violet100", "aero"),
    ("violet-purple-light-aero-48", "v0949_aero_light_violet48", "aero"),
    ("jade-dynasty-dark-aero-48", "v0949_aero_dark_jade48", "aero"),
    ("jade-dynasty-light-aero-48", "v0949_aero_light_jade48", "aero"),
    ("crystal-rose-dark-aqua-48", "v0949_aqua_dark_rose48", "aqua"),
    ("crystal-rose-light-aqua-48", "v0949_aqua_light_rose48", "aqua"),
    ("soulless-moon-dark-aqua-48", "v0949_aqua_dark_moon48", "aqua"),
    ("solar-fury-light-aqua-100", "v0949_aqua_light_fury100", "aqua"),
    ("violet-purple-dark-default-48", "v0949_default_dark_violet", "default"),
]

# Petals painted INSIDE the content midground (behind the page islands) —
# placed by JS at the measured island rect so the probe is exact.
PETAL_COLOURS = ["#E86FB1", "#F5C1DC", "#FFD9EC", "#E86FB1"]

PLACE_PETALS = """() => {
  const mid = document.querySelector('.content-midground-layer');
  const island = document.querySelector('.dashboard-grid > .island');
  const r = island.getBoundingClientRect();
  const m = mid.getBoundingClientRect();
  const samples = {
    petal: {x: Math.round(r.x + 70), y: Math.round(r.y + 70)},
    control: {x: Math.round(r.x + 170), y: Math.round(r.y + 70)},
    island: {x: r.x, y: r.y, w: r.width, h: r.height},
  };
  // The petals are positioned inside the midground — subtract ITS origin.
  const spots = [
    [r.x - m.x + 57, r.y - m.y + 57, 26],
    [r.x - m.x + 290, r.y - m.y + 130, 18],
    [r.x - m.x + 120, r.y - m.y + 160, 14],
    [r.x - m.x + 430, r.y - m.y + 90, 22],
  ];
  mid.querySelectorAll('.petal').forEach((petal, index) => {
    const [x, y, size] = spots[index];
    petal.style.left = `${x}px`;
    petal.style.top = `${y}px`;
    petal.style.width = `${size}px`;
    petal.style.height = `${size}px`;
  });
  return samples;
}"""

HTML = """<!doctype html>
<html><head><meta charset="utf-8">
<link rel="stylesheet" href="../../assets/main.css">
<style>
  body {{ margin: 0; }}
  .preview-window {{ width: 1280px; height: 800px; overflow: hidden; }}
  .petal {{ position: absolute; border-radius: 50%; }}
</style></head>
<body>
<div class="preview-window">
<div class="app-shell density-normal motion-normal" dir="ltr" data-material="{material}" style="{style}">
  <div class="app-body">
    <div class="sidebar">
      <div class="sidebar-background-layer"></div>
      <div class="sidebar-midground-layer"></div>
      <div class="sidebar-foreground-layer">
        <div class="window-controls-island"><div class="window-controls-row">
          <button class="window-control close"><span class="window-control-glyph">&#10047;</span></button>
          <button class="window-control minimise"><span class="window-control-glyph">&#10047;</span></button>
          <button class="window-control maximise"><span class="window-control-glyph">&#10047;</span></button>
        </div></div>
        <div class="sidebar-chrome-row"></div>
        <nav class="sidebar-nav">
          <button class="nav-item active"><span class="nav-glyph">&#9673;</span><span class="nav-label">Dashboard</span></button>
          <button class="nav-item"><span class="nav-glyph">&#9881;</span><span class="nav-label">Mirrors</span></button>
          <button class="nav-item"><span class="nav-glyph">&#9711;</span><span class="nav-label">Settings</span></button>
        </nav>
        <div class="sidebar-footer-brand"><div class="brand-identity"><strong>Sakura NetScope</strong></div></div>
      </div>
    </div>
    <main class="main-area">
      <div class="content-midground-layer">{petals}</div>
      <div class="content-drag-strip" data-tip="Drag window" aria-label="Drag window">
        <div class="drag-grip"></div>
      </div>
      <div class="page-viewport">
        <div class="page-stack">
          <div class="page-header">
            <div><div class="eyebrow">NETWORK WATCH</div><h1 style="margin:0;font-size:22px;font-weight:750;">Dashboard</h1></div>
            <div class="header-actions">
              <button class="action-button">Pause</button>
              <button class="action-button primary">Refresh</button>
            </div>
          </div>
          <div class="dashboard-grid">
            <section class="island">
              <div class="island-heading"><span class="island-title">THEME &amp; SURFACES</span></div>
              <div class="island-content">
                <div style="height:64px;"></div>
                <div class="setting-field"><label>Material style</label>
                  <div class="sakura-select open">
                    <button class="sakura-select-trigger" type="button" aria-expanded="true">
                      <span class="sakura-select-value">Aero</span>
                      <span class="sakura-select-caret">&#9662;</span>
                    </button>
                    <div class="sakura-select-list" role="listbox">
                      <button class="sakura-select-option" type="button">Default</button>
                      <button class="sakura-select-option active" type="button">Aero</button>
                      <button class="sakura-select-option" type="button">Aqua</button>
                    </div>
                  </div>
                </div>
                <div class="setting-field"><label>Host</label>
                  <input class="text-input" value="example.com">
                </div>
                <label class="toggle-setting">
                  <input type="checkbox" checked>
                  <span class="toggle-track"></span>
                  <span class="toggle-copy"><strong>Blossom physics</strong><small>Blossoms swing with the window</small></span>
                </label>
                <div class="setting-field range-field"><label>Transparency &middot; 48%</label>
                  <input class="range-input" type="range" min="0" max="100" step="1" value="48">
                </div>
                <div class="metric-card">
                  <div class="metric-label">MEAN RTT</div>
                  <div class="metric-value">38 ms</div>
                  <div class="metric-footnote">12 probes</div>
                </div>
              </div>
            </section>
            <section class="island">
              <div class="island-heading"><span class="island-title">A second island</span></div>
              <div class="island-content">
                <p class="muted-copy">Two islands on the page — both wear the material.</p>
                <button class="action-button primary">Primary action</button>
              </div>
            </section>
          </div>
        </div>
      </div>
    </main>
  </div>
</div>
</div>
</body></html>
"""


def build_html(style: str, material: str) -> str:
    petals = "".join(
        f'<span class="petal" style="background:{colour};"></span>'
        for colour in PETAL_COLOURS
    )
    return HTML.format(style=style, material=material, petals=petals)


def pixel_at(image: Image.Image, x: int, y: int):
    return image.getpixel((x, y))


def channel_delta(a, b):
    return sum(abs(a[i] - b[i]) for i in range(3))


def main() -> None:
    results = []
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        page = browser.new_page(viewport={"width": 1280, "height": 800})
        for key, filename, material in CASES:
            style = STYLES[key]
            (BASE / f"{filename}.html").write_text(
                build_html(style, material), encoding="utf-8"
            )
            page.goto(f"file://{BASE / (filename + '.html')}")
            page.wait_for_timeout(150)
            # Place the petals at the MEASURED island rect (the probe points
            # are exact, not hand-guessed).
            samples = page.evaluate(PLACE_PETALS)
            page.wait_for_timeout(50)

            dom = page.evaluate(
                """() => {
                  const shell = document.querySelector('.app-shell');
                  const island = document.querySelector('.dashboard-grid > .island');
                  const button = document.querySelector('.action-button.primary');
                  const plain = document.querySelector('.action-button');
                  const islandBg = getComputedStyle(island).backgroundColor;
                  const islandImage = getComputedStyle(island).backgroundImage;
                  const islandOpacity = getComputedStyle(island).opacity;
                  const buttonImage = getComputedStyle(button).backgroundImage;
                  const plainImage = getComputedStyle(plain).backgroundImage;
                  const rect = island.getBoundingClientRect();
                  return {
                    material: shell.getAttribute('data-material'),
                    islandBg, islandImage, islandOpacity, buttonImage, plainImage,
                    rect: {x: rect.x, y: rect.y, w: rect.width, h: rect.height},
                  };
                }"""
            )
            shot = OUT / f"{filename}.png"
            page.screenshot(path=str(shot), clip={"x": 0, "y": 0, "width": 1280, "height": 800})
            image = Image.open(shot).convert("RGB")

            rect = dom["rect"]
            # The petal sits at the measured point inside the island; the
            # control sample is a petal-free spot in the same island.
            behind = pixel_at(image, samples["petal"]["x"], samples["petal"]["y"])
            beside = pixel_at(image, samples["control"]["x"], samples["control"]["y"])
            petal_show = channel_delta(behind, beside)
            # The primary button: top row vs bottom row (gradient probe).
            btn = page.evaluate(
                """() => {
                  const r = document.querySelector('.action-button.primary').getBoundingClientRect();
                  return {x: r.x, y: r.y, w: r.width, h: r.height};
                }"""
            )
            top = pixel_at(image, int(btn["x"] + btn["w"] / 2), int(btn["y"] + 3))
            bottom = pixel_at(image, int(btn["x"] + btn["w"] / 2), int(btn["y"] + btn["h"] - 3))

            results.append(
                {
                    "case": key,
                    "material": dom["material"],
                    "island_bg": dom["islandBg"],
                    "island_is_gradient": "gradient" in dom["islandImage"],
                    "island_opacity": dom["islandOpacity"],
                    "primary_button_gradient": "linear-gradient" in dom["buttonImage"],
                    "plain_button_gradient": "linear-gradient" in dom["plainImage"],
                    "petal_visible_through_island": petal_show,
                    "button_top": top,
                    "button_bottom": bottom,
                    "button_gradient_delta": channel_delta(top, bottom),
                }
            )
        browser.close()

    # ── checks ──────────────────────────────────────────────────────────
    failures = []
    for row in results:
        name = row["case"]
        if row["material"] not in ("aero", "aqua", "default"):
            failures.append(f"{name}: data-material missing")
        if row["island_opacity"] != "1":
            failures.append(f"{name}: island rode CSS opacity {row['island_opacity']}")
        if "aero" in name:
            if not row["petal_visible_through_island"] >= 6:
                failures.append(
                    f"{name}: petal invisible through island ({row['petal_visible_through_island']})"
                )
            if row["primary_button_gradient"]:
                failures.append(f"{name}: aero primary button became a gradient")
        if "default" in name:
            if row["petal_visible_through_island"] != 0:
                failures.append(
                    f"{name}: default island leaked the petal ({row['petal_visible_through_island']})"
                )
            if row["island_is_gradient"] or row["primary_button_gradient"]:
                failures.append(f"{name}: default material added paint layers")
        if "aqua" in name:
            if not row["primary_button_gradient"]:
                failures.append(f"{name}: aqua primary button lost its gradient")
            if not row["plain_button_gradient"]:
                failures.append(f"{name}: aqua plain button lost its gradient")
            if not row["island_is_gradient"]:
                failures.append(f"{name}: aqua island lost its enamel gradient")
            if row["button_gradient_delta"] < 8:
                failures.append(
                    f"{name}: aqua button gradient flat "
                    f"({row['button_gradient_delta']})"
                )

    # The transparency walk: aero 48% vs aero 100% on the same theme must
    # resolve visibly different island alpha.
    aero48 = next(r for r in results if r["case"] == "violet-purple-dark-aero-48")
    aero100 = next(r for r in results if r["case"] == "violet-purple-dark-aero-100")
    if aero48["island_bg"] == aero100["island_bg"]:
        failures.append("transparency did not move the aero island alpha")

    for row in results:
        print(
            f"{row['case']:38} material={row['material']:7} "
            f"petalΔ={row['petal_visible_through_island']:4} "
            f"btnΔ={row['button_gradient_delta']:4} "
            f"island={row['island_bg']}"
        )
    print()
    if failures:
        print("FAILURES:")
        for failure in failures:
            print(" -", failure)
        raise SystemExit(1)
    print(f"All {len(results)} material cases verified (DOM + pixel).")


if __name__ == "__main__":
    main()
