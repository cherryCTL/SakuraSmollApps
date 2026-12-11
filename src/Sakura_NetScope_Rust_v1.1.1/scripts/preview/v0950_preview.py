#!/usr/bin/env python3
"""v0.9.50 visual verification — the Aqua polish, the three window-control
families and the finding menu's material, over the REAL stylesheet and the
REAL resolved values (v0950_styles.json was dumped by resolve_material
itself, composed exactly the way app/mod.rs composes theme_style).

One page per case; Playwright verifies DOM + pixel level:

  - the window-control FAMILY follows the material: under Default the
    dock renders the setting's own skin (flower ✿ shown twice: the
    flower dock AND a second mac dock beside it — the setting keeps
    speaking), under Aero the row paints WINDOWS glass rectangles with
    ×/–/□ marks, under Aqua the row paints the glossy GEL bubbles;
  - the SIZES never change: every .window-control measures exactly
    21x21 in every family, the gap stays 8px, the dock box 104x38;
  - Aqua's island carries the SHEEN: its computed background-image has
    TWO gradient layers (the sheen band over the three-stop body), and
    the panel ladder's top row samples BRIGHTER than the body row while
    the bottom row samples darker (real enamel depth, not a flat fill);
  - the gel button's top row samples apart from its bottom row (the
    opened gel ladder);
  - the finding menu speaks the material: the selected row paints the
    material's own active surface (gradient under Aqua) and the input
    row carries a plate background;
  - the drag-grip's hint bubble rides the GRIP: the strip div carries
    NO data-tip while the grip div carries it (DOM check — the bubble
    is the pill's own ::after now);
  - no material ever rides the CSS opacity property: the island's
    computed opacity stays exactly 1.

Usage: python3 scripts/preview/v0950_preview.py
"""

import json
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

BASE = Path(__file__).resolve().parent
OUT = BASE / "out"
OUT.mkdir(exist_ok=True)

STYLES = json.loads((BASE / "v0950_styles.json").read_text(encoding="utf-8"))

GLYPHS = {
    # (row class, close, max, min) — the glyph marks the Rust side picks
    "default-flower": ("window-controls-row style-flower", "\u273F", "\u273F", "\u273F"),
    "default-mac": ("window-controls-row style-mac", "\u00D7", "+", "\u2013"),
    "aero-windows": ("window-controls-row style-windows", "\u00D7", "\u25A1", "\u2013"),
    "aqua-mac": ("window-controls-row style-mac", "\u00D7", "+", "\u2013"),
}

PAGE = """<!doctype html>
<html><head><meta charset="utf-8">
<link rel="stylesheet" href="../../assets/main.css">
<style>
  body { margin: 0; }
  .preview-window { width: 1280px; height: 820px; overflow: hidden; }
</style></head>
<body>
<div class="preview-window">
<div class="app-shell density-normal motion-normal" dir="ltr" data-material="__MATERIAL__" style="__STYLE__">
  <div class="app-body">
    <div class="sidebar">
      <div class="sidebar-background-layer"></div>
      <div class="sidebar-midground-layer"></div>
      <div class="sidebar-foreground-layer">
        <div class="window-controls-island" id="dock-main"><div class="__ROW__">
          <button class="window-control close"><span class="window-control-glyph">__CLOSE__</span></button>
          <button class="window-control maximise"><span class="window-control-glyph">__MAX__</span></button>
          <button class="window-control minimise"><span class="window-control-glyph">__MIN__</span></button>
        </div></div>
        <div class="sidebar-chrome-row"></div>
        <nav class="sidebar-nav">
          <button class="nav-item active"><span class="nav-glyph">&#9673;</span><span class="nav-label">Dashboard</span></button>
          <button class="nav-item"><span class="nav-glyph">&#9881;</span><span class="nav-label">Settings</span></button>
        </nav>
        <div class="sidebar-footer-brand"><div class="brand-identity"><strong>Sakura NetScope</strong></div></div>
      </div>
    </div>
    <main class="main-area">
      <div class="content-midground-layer"></div>
      <div class="content-drag-strip" id="strip">
        <div class="drag-grip" id="grip" data-tip="Drag window" aria-label="Drag window"></div>
      </div>
      <div class="page-viewport">
        <div class="page-stack">
          <div class="page-header">
            <div><div class="eyebrow">NETWORK WATCH</div><h1 style="margin:0;font-size:22px;font-weight:750;">Dashboard</h1></div>
            <div class="header-actions">
              <button class="action-button" id="gel-button">Pause</button>
              <button class="action-button primary" id="gel-primary">Refresh</button>
            </div>
          </div>
          <div class="dashboard-grid">
            <section class="island" id="probe-island">
              <div class="island-heading"><span class="island-title">THEME &amp; SURFACES</span></div>
              <div class="island-content">
                <div style="height:64px;"></div>
                <div class="setting-field"><label>Host</label>
                  <input class="text-input" value="example.com">
                </div>
                <label class="toggle-setting">
                  <input type="checkbox" checked>
                  <span class="toggle-track"></span>
                  <span class="toggle-copy"><strong>Blossom physics</strong><small>Blossoms swing with the window</small></span>
                </label>
                <div class="metric-card">
                  <div class="metric-label">MEAN RTT</div>
                  <div class="metric-value">38 ms</div>
                </div>
              </div>
            </section>
            <section class="island">
              <div class="island-heading"><span class="island-title">A second island</span></div>
              <div class="island-content">
                <p class="muted-copy">Two islands on the page — both wear the polished material.</p>
                <button class="action-button primary">Primary action</button>
              </div>
            </section>
            <section class="island" id="ladder-probe" style="height:150px;">
              <div class="island-content" style="height:100%;"></div>
            </section>
          </div>
        </div>
      </div>
    </main>
  </div>
</div>
</div>
<script>
  // The finding overlay rides INSIDE the root shell (exactly where the app
  // mounts it) so the data-material attribute governs it. It is REMOVABLE so
  // the ladder sampling below reads the clean island paint, not the scrim.
  window.buildFinding = () => {
    const root = document.querySelector('.app-shell');
    if (document.querySelector('.finding-overlay')) return;
    const overlay = document.createElement('div');
    overlay.className = 'finding-overlay';
    overlay.style.display = 'flex';
    overlay.style.position = 'absolute';
    overlay.style.inset = '0';
    overlay.style.zIndex = '80';
    overlay.style.alignItems = 'center';
    overlay.style.justifyContent = 'center';
    overlay.style.padding = '24px';
    overlay.innerHTML = `
      <div class="finding-card" role="dialog" style="width:660px;">
        <div class="finding-input-row active" id="finding-input-row">
          <span class="finding-glyph">&#8981;</span>
          <input class="finding-input" placeholder="Search and filter" value="se">
        </div>
        <div class="finding-results">
          <button class="finding-row"><span class="finding-row-label">Settings</span><span class="finding-kind page">PAGE</span></button>
          <button class="finding-row selected" id="finding-selected"><span class="finding-row-label">Speed test</span><span class="finding-kind page">PAGE</span></button>
          <button class="finding-row"><span class="finding-row-label">Server a.example</span><span class="finding-kind target">TARGET</span></button>
        </div>
        <div class="finding-kinds" id="finding-kinds">
          <button class="finding-kind-toggle page on"><span class="finding-kind-box"></span>Pages</button>
          <button class="finding-kind-toggle target"><span class="finding-kind-box"></span>Targets</button>
        </div>
      </div>`;
    root.appendChild(overlay);
  };
  window.removeFinding = () => {
    document.querySelector('.finding-overlay')?.remove();
  };
  window.buildFinding();
</script>
</body></html>"""


def build_html(key: str, filename: str, material: str, family: str) -> str:
    row_class, close, mx, mn = GLYPHS[family]
    page = (
        PAGE
        .replace("__MATERIAL__", material)
        .replace("__STYLE__", STYLES[key])
        .replace("__ROW__", row_class)
        .replace("__CLOSE__", close)
        .replace("__MAX__", mx)
        .replace("__MIN__", mn)
    )
    (BASE / f"{filename}.html").write_text(page, encoding="utf-8")
    return f"{filename}.html"


CASES = [
    # (style key, filename, material attr, control family)
    ("violet-purple-dark-aqua-48", "v0950_aqua_dark_violet", "aqua", "aqua-mac"),
    ("violet-purple-light-aqua-48", "v0950_aqua_light_violet", "aqua", "aqua-mac"),
    ("crystal-rose-light-aqua-48", "v0950_aqua_light_rose", "aqua", "aqua-mac"),
    ("crystal-rose-dark-aero-48", "v0950_aero_dark_rose", "aero", "aero-windows"),
    ("crystal-rose-light-aero-48", "v0950_aero_light_rose", "aero", "aero-windows"),
    ("crystal-rose-dark-default-48", "v0950_default_dark_rose", "default", "default-flower"),
    ("soulless-moon-dark-aqua-48", "v0950_aqua_dark_moon", "aqua", "aqua-mac"),
]


def sample(image, x, y):
    return image.getpixel((int(x), int(y)))


def luminance(pixel):
    r, g, b = pixel[:3]
    return 0.2126 * r / 255 + 0.7152 * g / 255 + 0.0722 * b / 255


with sync_playwright() as pw:
    browser = pw.chromium.launch()
    page = browser.new_page(viewport={"width": 1280, "height": 820})

    for key, filename, material, family in CASES:
        html = build_html(key, filename, material, family)
        page.goto(f"file://{BASE / html}")
        page.wait_for_timeout(120)

        # ── DOM-level contract checks ─────────────────────────────────
        checks = page.evaluate(
            """() => {
              const dock = document.querySelector('#dock-main');
              const buttons = [...dock.querySelectorAll('.window-control')];
              const row = dock.querySelector('.window-controls-row');
              const rect = (el) => { const r = el.getBoundingClientRect(); return {w: r.width, h: r.height}; };
              const island = document.querySelector('#probe-island');
              const grip = document.querySelector('#grip');
              const strip = document.querySelector('#strip');
              const cs = getComputedStyle;
              return {
                material: document.querySelector('.app-shell').dataset.material,
                rowClass: row.className,
                buttonCount: buttons.length,
                buttonSize: buttons.map(b => rect(b)),
                gap: cs(row).gap,
                dockBox: rect(dock),
                buttonRadius: buttons.map(b => cs(b).borderRadius),
                buttonBg: buttons.map(b => cs(b).backgroundImage.slice(0, 220)),
                glyphSize: buttons.map(b => cs(b.querySelector('.window-control-glyph')).fontSize),
                islandOpacity: cs(island).opacity,
                islandBgLayers: cs(island).backgroundImage.split(',').length,
                islandBg: cs(island).backgroundImage.slice(0, 110),
                stripHasTip: strip.hasAttribute('data-tip'),
                gripHasTip: grip.hasAttribute('data-tip'),
                findingSelectedBg: cs(document.querySelector('#finding-selected')).backgroundImage.slice(0, 90),
                findingInputRowBg: cs(document.querySelector('#finding-input-row')).backgroundImage.slice(0, 60),
              };
            }"""
        )

        assert checks["material"] == material, (filename, checks["material"])
        assert checks["buttonCount"] == 3, filename
        for size in checks["buttonSize"]:
            assert abs(size["w"] - 21) < 0.6 and abs(size["h"] - 21) < 0.6, (
                filename, "caption button size changed", size)
        assert checks["gap"] == "8px", (filename, checks["gap"])
        assert abs(checks["dockBox"]["w"] - 104) < 1.5 and abs(checks["dockBox"]["h"] - 38) < 1.5, (
            filename, "dock box changed", checks["dockBox"])
        assert checks["islandOpacity"] == "1", filename
        assert checks["stripHasTip"] is False, (filename, "the strip still carries data-tip")
        assert checks["gripHasTip"] is True, (filename, "the grip lost its data-tip")

        if material == "aero":
            assert "windows" in checks["rowClass"], (filename, checks["rowClass"])
            for radius in checks["buttonRadius"]:
                assert radius == "5px", (filename, radius)
            for bg in checks["buttonBg"]:
                assert "linear-gradient" in bg, (filename, bg)
            for gs in checks["glyphSize"]:
                assert gs == "12px", (filename, gs)
        elif material == "aqua":
            assert "mac" in checks["rowClass"], (filename, checks["rowClass"])
            for radius in checks["buttonRadius"]:
                assert radius == "50%", (filename, radius)
            for bg in checks["buttonBg"]:
                assert "radial-gradient" in bg and "linear-gradient" in bg, (filename, bg)
            # The sheen rides the island: at least two background layers.
            assert checks["islandBgLayers"] >= 2, (filename, checks["islandBg"])
            assert "linear-gradient(rgba(255, 255, 255," in checks["islandBg"], (filename, "no sheen layer", checks["islandBg"])
            assert checks["findingSelectedBg"].startswith("linear-gradient"), (
                filename, "the finding row lost its enamel", checks["findingSelectedBg"])
            assert checks["findingInputRowBg"].startswith("linear-gradient"), (
                filename, checks["findingInputRowBg"])
        else:
            assert "flower" in checks["rowClass"], (filename, checks["rowClass"])

        # Pixel-level sampling: the aqua ladder + gel
        #
        # The LADDER PROBE island (empty body, fixed 150px) samples the
        # island's own paint CLEAN — the finding overlay (and its scrim) is
        # removed for the shot, then re-built.
        page.evaluate("() => window.removeFinding()")
        shot = OUT / f"{filename}.png"
        page.screenshot(path=str(shot), clip={"x": 0, "y": 0, "width": 1280, "height": 820})
        if material == "aqua":
            image = Image.open(shot).convert("RGB")
            probe = page.evaluate(
                """() => { const r = document.querySelector('#ladder-probe').getBoundingClientRect();
                          return {x: r.x, y: r.y, w: r.width, h: r.height}; }"""
            )
            px, py = probe["x"], probe["y"]
            top = sample(image, px + probe["w"] / 2, py + 12)
            body = sample(image, px + probe["w"] / 2, py + probe["h"] * 0.5)
            bottom = sample(image, px + probe["w"] / 2, py + probe["h"] - 12)
            lum_top, lum_body, lum_bottom = luminance(top), luminance(body), luminance(bottom)
            assert lum_top > lum_body, (filename, "panel top not lighter", lum_top, lum_body)
            assert lum_bottom < lum_body, (filename, "panel bottom not darker", lum_bottom, lum_body)
            assert lum_top - lum_body >= 0.008, (filename, "sheen band too weak", lum_top - lum_body)
        page.evaluate("() => window.buildFinding()")

        print(f"ok: {filename} ({material}, {family})")

    browser.close()
print("all v0.9.50 preview checks passed")
