#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.51) into the release zip.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.50 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0950.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.51.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.51.zip")

SKIP_DIRS = {".git", "target", "out"}              # never package these
SKIP_FILES = set()                                  # the deterministic petal dump ships

# v0.9.43 artwork: FNV-1a 64 over the whole assets/icon.png — unchanged
# this release (locked by the same hash the Rust contract asserts).
NEW_ICON_FNV1A64 = 0xE59B7BBB68C8806F


def fnv1a64(data: bytes) -> int:
    h = 0xCBF29CE484222325
    for b in data:
        h ^= b
        h = (h * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


def main() -> None:
    OUT.parent.mkdir(parents=True, exist_ok=True)
    files = []
    for path in sorted(ROOT.rglob("*")):
        if path.is_dir():
            continue
        rel = path.relative_to(ROOT)
        if any(part in SKIP_DIRS for part in rel.parts):
            continue
        if rel.name in SKIP_FILES:
            continue
        files.append((path, rel))

    with zipfile.ZipFile(OUT, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for path, rel in files:
            z.write(path, str(rel))

    size = OUT.stat().st_size
    print(f"wrote {OUT} ({size / 1_048_576:.1f} MiB, {len(files)} files)")

    # self-check: the packaged tree must carry the v0.9.51 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.51"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.51"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.51"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.51"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.51"'),
            # v0.9.51: the changelog entry (Persian).
            ("CHANGELOG.md", "## 0.9.50".encode()),
            ("CHANGELOG.md", "aqua_gains_a_sheen_and_a_three_stop_panel_ladder".encode()),
            ("CHANGELOG.md", "سه خانوادهٔ ویندو کنترل".encode()),
            # ── Item 1: the grip's hint bubble rides the grip itself ──
            ("crates/netscope-gui/src/app/mod.rs",
             'div {\n                                class: "drag-grip",\n                                "data-tip": "{t.window_drag_hint}",'.encode()),
            ("crates/netscope-gui/src/app/mod.rs",
             'div {\n                        class: "drag-grip",\n                        "data-tip": "{t.window_drag_hint}",'.encode()),
            # ── Item 2: the window controls speak the material, per family ──
            ("crates/netscope-gui/src/ui/shell.rs", b"const WINDOW_CONTROL_TRAFFIC_CLOSE:"),
            ("crates/netscope-gui/src/ui/shell.rs", b"const WINDOW_CONTROL_CLASSIC_CLOSE:"),
            ("crates/netscope-gui/src/ui/shell.rs", b"const WINDOW_CONTROL_CLASSIC_MAXIMISE:"),
            ("crates/netscope-gui/src/ui/shell.rs", b'let effective_style = match control_style.as_str() {'),
            ("crates/netscope-gui/src/ui/shell.rs", b'let row_class = format!("window-controls-row style-{effective_style}");'),
            ("crates/netscope-gui/src/ui/shell.rs", b"pub fn WindowControlsIsland(t: Texts, control_style: String, material_style: String) -> Element {"),
            ("crates/netscope-gui/src/ui/shell.rs", b"material_style: material_style,"),
            ("crates/netscope-gui/src/app/mod.rs", b"material_style: current_settings.material_style.clone(),"),
            # the persisted setting survives untouched.
            ("crates/netscope-core/src/model/settings.rs", b"pub window_control_style: String,"),
            ("crates/netscope-gui/src/ui/pages.rs", b'"data-setting-id": "window-control-style"'),
            # the three families' CSS.
            ("assets/main.css",
             b'.window-controls-row.style-classic .window-control.close .window-control-glyph,\n.window-controls-row.style-classic .window-control.minimise .window-control-glyph { font-size: calc(15px * var(--font-scale, 1)); }'),
            ("assets/main.css",
             b'.window-controls-row.style-traffic .window-control { border-radius: 50%; }'),
            ("assets/main.css",
             b'[data-material="aero"] .window-controls-row.style-classic .window-control {'),
            ("assets/main.css",
             b'[data-material="aero"] .window-controls-row.style-normal .window-control {'),
            ("assets/main.css",
             b'[data-material="aero"] .window-controls-row.style-traffic .window-control.close { background: color-mix(in srgb, #ff5f57 86%, var(--aero-elevated)); }'),
            ("assets/main.css",
             b'[data-material="aqua"] .window-controls-row.style-classic .window-control {'),
            ("assets/main.css",
             b'[data-material="aqua"] .window-controls-row.style-normal .window-control {'),
            ("assets/main.css",
             b'[data-material="aqua"] .window-controls-row.style-traffic .window-control.close {\n  background: radial-gradient(circle at 50% 30%, rgba(255, 255, 255, .38), rgba(255, 255, 255, 0) 42%), linear-gradient(180deg, #ff8179, #ff5f57 44%, #e23c35 46%, #cf2f29);'),
            ("assets/main.css",
             b'[data-material="aqua"] .window-controls-row.style-traffic .window-control:hover {\n  filter: brightness(1.12) saturate(1.15);\n  transform: none;\n}'),
            # ── the setup waterfall + Style dropdown + install/uninstall material ──
            ("assets/main.css",
             b'.setup-blossom-stage { position: relative; display: flex; flex-direction: column; flex: 1; }'),
            ("crates/netscope-gui/src/app/mod.rs",
             b'div { class: "setup-blossom-stage",'),
            ("crates/netscope-gui/src/app/mod.rs",
             b'next.material_style = value;'),
            ("crates/netscope-gui/src/app/mod.rs",
             b'let setup_petal_control = PetalControl {'),
            ("assets/main.css",
             b'[data-material="aero"] .install-dialog {'),
            ("assets/main.css",
             b'[data-material="aqua"] .install-dialog {'),
            ("assets/main.css",
             b'[data-material="aero"] .uninstall-check {'),
            ("assets/main.css",
             b'[data-material="aqua"] .uninstall-check {'),
            # ── the RAM fixes ──
            ("crates/netscope-gui/src/ui/shell.rs",
             b'dom_tick = !dom_tick;'),
            ("assets/main.css",
             b'.sidebar-background-layer { position: absolute; inset: 0; z-index: 0; pointer-events: none; will-change: transform;'),
            ("crates/netscope-core/tests/gui_contracts.rs",
             b'v0951_ram_controls_families_setup_and_install_material'),
            # ── Item 3: Aqua's polish — the sheen vocabulary ──
            ("crates/netscope-core/src/theme/material.rs", b"--aqua-panel-c:{panel_c};"),
            ("crates/netscope-core/src/theme/material.rs", b"--aqua-sheen-a:{aqua_sheen_a};--aqua-sheen-b:{aqua_sheen_b};"),
            ("crates/netscope-core/src/theme/material.rs", b"enamel_colour(lighten(base, 0.19), under),"),
            ("crates/netscope-core/src/theme/material.rs", b"fn aqua_gains_a_sheen_and_a_three_stop_panel_ladder()"),
            ("assets/main.css",
             b'[data-material="aqua"] .island {\n  background: linear-gradient(180deg, var(--aqua-sheen-a), var(--aqua-sheen-b) 44%), linear-gradient(180deg, var(--aqua-panel-a), var(--aqua-panel-b) 62%, var(--aqua-panel-c));'),
            ("assets/main.css",
             b'[data-material="aqua"] .action-button {\n  background: linear-gradient(180deg, var(--aqua-sheen-a), var(--aqua-sheen-b) 40%), linear-gradient(180deg, var(--aqua-button-a),'),
            # ── Item 4: the finding menu speaks the material ──
            ("assets/main.css",
             b'[data-material="aero"] .finding-input-row {\n  background: var(--aero-elevated);'),
            ("assets/main.css",
             b'[data-material="aero"] .finding-row.selected {\n  color: var(--button-text);\n  background: var(--aero-primary);'),
            ("assets/main.css",
             b'[data-material="aqua"] .finding-input-row {\n  background: linear-gradient(180deg, var(--aqua-sheen-a), var(--aqua-sheen-b) 42%), linear-gradient(180deg, var(--aqua-heading-a), var(--aqua-heading-b));'),
            ("assets/main.css",
             b'[data-material="aqua"] .finding-row.selected {\n  color: var(--button-text);\n  background: linear-gradient(180deg, var(--aqua-sheen-a), var(--aqua-sheen-b) 36%), linear-gradient(180deg, var(--aqua-active-a), var(--aqua-active-b));'),
            # The v0.9.51 contract that locks all the fixes.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0950_gel_controls_material_search_and_grip_hint_scoping"),
            # v0.9.49 legacy — the material system itself stays locked.
            ("crates/netscope-core/src/theme/material.rs", b"pub enum MaterialStyle {"),
            ("crates/netscope-core/src/model/settings.rs", b"material_style: \"default\".into(),"),
            ("crates/netscope-gui/src/ui/pages.rs", b'"data-setting-id": "material-style"'),
            ("crates/netscope-gui/src/app/mod.rs", b'"data-material": "{material_slug}",'),
            # v0.9.48 legacy — the grip line + the softened shadow stay locked.
            ("assets/main.css", b".content-drag-strip .drag-grip {"),
            ("assets/main.css", b".content-drag-strip .drag-grip:hover {"),
            # v0.9.45 legacy — the mac skin stays locked.
            ("assets/main.css",
             b".window-controls-row.style-traffic .window-control { border-radius: 50%; }"),
            # v0.9.44 legacy — Solar Fury stays locked.
            ("crates/netscope-core/src/theme/catalog.rs", b'slug: "solar-fury",'),
            # v0.9.42 legacy — the violet default stays locked.
            ("crates/netscope-core/src/model/settings.rs", b'theme: "violet-purple".into(),'),
        ):
            if marker not in names:
                raise SystemExit(f"FAIL: {marker} missing from the zip")
            data = z.read(marker)
            if needle not in data:
                raise SystemExit(f"FAIL: {marker} does not contain the marker")
            print(f"  ok: {marker}")

    # guards: the retired rules must NOT ship.
    with zipfile.ZipFile(OUT) as z:
        css = z.read("assets/main.css")
        app = z.read("crates/netscope-gui/src/app/mod.rs")
        shell = z.read("crates/netscope-gui/src/ui/shell.rs")
        # The strip-level hint (the v0.9.51 bug) is gone for good: the
        # strip div never carries the data-tip pair.
        if b'class: "content-drag-strip",\n                            "data-tip"' in app:
            raise SystemExit("FAIL: the main shell's strip still carries data-tip")
        if b'class: "content-drag-strip",\n                    "data-tip"' in app:
            raise SystemExit("FAIL: the setup shell's strip still carries data-tip")
        # The old control_style-only row class is gone (the material speaks).
        if b'window-controls-row style-{control_style}' in shell:
            raise SystemExit("FAIL: the pre-material row class still ships")
        # The flat two-stop aqua panel is gone for good.
        if b'[data-material="aqua"] .island {\n  background: linear-gradient(180deg, var(--aqua-panel-a), var(--aqua-panel-b));' in css:
            raise SystemExit("FAIL: the retired flat Aqua panel still ships")
        # The flat-aqua button hover (brightness only) is gone.
        if b'[data-material="aqua"] .action-button:hover:not(:disabled) {\n  border-color: var(--primary);\n  filter: brightness(1.06);\n}' in css:
            raise SystemExit("FAIL: the retired lazy aqua hover still ships")
        print("  ok: the artwork and every retired rule/name stay verified")
        icon = z.read("assets/icon.png")
        if fnv1a64(icon) != NEW_ICON_FNV1A64:
            raise SystemExit("FAIL: assets/icon.png is not the v0.9.43 artwork")
        print("  ok: the icon artwork is the locked v0.9.43 piece")
    print("repack verified.")


if __name__ == "__main__":
    main()
