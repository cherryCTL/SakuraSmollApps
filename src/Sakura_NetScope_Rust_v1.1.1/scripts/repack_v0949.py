#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.49) into the release zip.

v0.9.49 is the material release plus one grip bug fix: the drag handle's
animation now plays ONLY while the pointer is on the grip line itself (a
field report: it used to animate anywhere along the top strip), and the
MATERIAL STYLE system ships — one shared Rust resolver turning the active
Sakura tokens into Aero glass / Aqua enamel, one canonical `data-material`
attribute and one material CSS variable block on the root shell, a three-
option Material Style setting (Default / Aero / Aqua) and a shared
Transparency slider (0-100%, 1% steps, shipped 48%) with a material-
specific implementation per material.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.48 zip): the project root — Cargo workspace, all
four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0949.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.49.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.49.zip")

SKIP_DIRS = {".git", "target", "out"}              # never package these
# v0949_styles.json — the REAL resolved material var blocks dumped by the
# temporary core test — SHIPS so the preview reproduces exactly; the
# superseded first dump (v0949_materials.json) does not.
SKIP_FILES = {"v0949_materials.json"}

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

    # self-check: the packaged tree must carry the v0.9.49 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.49"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.49"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.49"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.49"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.49"'),
            # v0.9.49: the changelog entry (Persian) + the v0.9.48 release stays.
            ("CHANGELOG.md", "## 0.9.49".encode()),
            ("CHANGELOG.md", "## 0.9.48".encode()),
            ("CHANGELOG.md", "انیمیشنِ هندل روی خودِ خط".encode()),
            ("CHANGELOG.md", "متریال‌های Aero و Aqua".encode()),
            ("CHANGELOG.md", "سبک متریال".encode()),
            ("CHANGELOG.md", "اسلایدرِ شفافیت".encode()),
            # ── v0.9.49: THE GRIP BUG FIX ──────────────────────────────
            # The pill's :hover glow/widening and :active colour ride the
            # pill's OWN states; the strip-level selectors are retired.
            ("assets/main.css", b".content-drag-strip .drag-grip:hover {"),
            ("assets/main.css",
             b".content-drag-strip .drag-grip:active { cursor: grabbing; background: var(--primary); }"),
            # ── v0.9.49: THE MATERIAL RESOLVER ─────────────────────────
            ("crates/netscope-core/src/theme/material.rs", b"pub enum MaterialStyle {"),
            ("crates/netscope-core/src/theme/material.rs",
             b"pub fn resolve_material(\n    tokens: &ThemeTokens,\n    appearance: Appearance,\n    style: MaterialStyle,\n    transparency: u8,\n) -> MaterialTokens"),
            ("crates/netscope-core/src/theme/material.rs",
             b"MaterialStyle::Default => String::new(),"),
            ("crates/netscope-core/src/theme/material.rs",
             b"fn aero_vars(tokens: &ThemeTokens, appearance: Appearance, t: f32) -> String {"),
            ("crates/netscope-core/src/theme/material.rs",
             b"fn aqua_vars(tokens: &ThemeTokens, appearance: Appearance, t: f32) -> String {"),
            ("crates/netscope-core/src/theme/material.rs",
             b"fn every_theme_resolves_every_material_in_both_appearances()"),
            ("crates/netscope-core/src/theme/material.rs",
             b"fn aero_surfaces_are_translucent_and_transparency_walks_the_alpha()"),
            ("crates/netscope-core/src/theme/material.rs",
             b"fn aero_glass_follows_the_palette_and_dark_stays_dark()"),
            ("crates/netscope-core/src/theme/material.rs",
             b"fn aqua_is_glossy_enamel_not_frosted_glass()"),
            ("crates/netscope-core/src/theme/material.rs",
             b"fn aqua_dark_bodies_stay_dark_and_light_bodies_stay_light()"),
            ("crates/netscope-core/src/theme/material.rs",
             b"fn aqua_transparency_blends_enamel_toward_the_surface()"),
            ("crates/netscope-core/src/theme/mod.rs",
             b"pub use material::{MaterialStyle, MaterialTokens, resolve_material};"),
            # ── v0.9.49: THE SETTINGS MODEL ────────────────────────────
            ("crates/netscope-core/src/model/settings.rs", b"pub material_style: String,"),
            ("crates/netscope-core/src/model/settings.rs", b"pub transparency: u8,"),
            ("crates/netscope-core/src/model/settings.rs", b'material_style: "default".into(),'),
            ("crates/netscope-core/src/model/settings.rs", b"transparency: 48,"),
            ("crates/netscope-core/src/model/settings.rs", b'"default" | "aero" | "aqua"'),
            ("crates/netscope-core/src/model/settings.rs",
             b"self.transparency = self.transparency.min(100);"),
            ("crates/netscope-core/src/model/settings.rs",
             b"fn v0949_material_style_and_transparency_round_trip()"),
            # ── v0.9.49: THE SHELL WIRING (both shells) ─────────────────
            ("crates/netscope-gui/src/app/mod.rs",
             b'let material = resolve_material('),
            ("crates/netscope-gui/src/app/mod.rs",
             b'"data-material": "{material_slug}",'),
            ("crates/netscope-gui/src/app/mod.rs",
             b'let theme_style = format!("{theme_style}{}", material.css_vars);'),
            ("crates/netscope-gui/src/app/mod.rs",
             b'MaterialStyle::from_str(&current_settings.material_style)'),
            # ── v0.9.49: THE SETTINGS ROWS ──────────────────────────────
            ("crates/netscope-gui/src/ui/pages.rs", b'"data-setting-id": "material-style"'),
            ("crates/netscope-gui/src/ui/pages.rs", b'"data-setting-id": "transparency"'),
            ("crates/netscope-gui/src/ui/pages.rs",
             b'aria_label: "Material style".to_string(), value: settings.material_style.clone(), options: material_options'),
            ("crates/netscope-gui/src/ui/pages.rs", b'min: "0", max: "100", step: "1",'),
            ("crates/netscope-gui/src/ui/pages.rs", b"disabled: material_is_default,"),
            ("crates/netscope-gui/src/ui/pages.rs",
             b'span { class: "range-disabled-note", "{t.transparency_disabled_note}" }'),
            ("crates/netscope-gui/src/ui/pages.rs", b"next.material_style = value;"),
            ("crates/netscope-gui/src/ui/pages.rs", b"next.transparency=value.min(100);"),
            ("crates/netscope-gui/src/ui/pages.rs",
             b"let material_is_default = material == MaterialStyle::Default;"),
            # ── v0.9.49: THE LABELS (EN + FA) ──────────────────────────
            ("crates/netscope-core/src/i18n.rs", b'material_style_label: "Material style",'),
            ("crates/netscope-core/src/i18n.rs", b'opt_material_default: "Default",'),
            ("crates/netscope-core/src/i18n.rs", b'opt_material_aero: "Aero",'),
            ("crates/netscope-core/src/i18n.rs", b'opt_material_aqua: "Aqua",'),
            ("crates/netscope-core/src/i18n.rs", b'transparency_label: "Transparency",'),
            ("crates/netscope-core/src/i18n.rs", "material_style_label: \"سبک متریال\",".encode()),
            ("crates/netscope-core/src/i18n.rs", "opt_material_default: \"پیش‌فرض\",".encode()),
            ("crates/netscope-core/src/i18n.rs", "opt_material_aero: \"آئرو\",".encode()),
            ("crates/netscope-core/src/i18n.rs", "opt_material_aqua: \"آکوا\",".encode()),
            ("crates/netscope-core/src/i18n.rs", "transparency_label: \"شفافیت\",".encode()),
            # ── v0.9.49: THE SEARCH ROWS ────────────────────────────────
            ("crates/netscope-core/src/search.rs",
             b'(t.material_style_label, "appearance", "material-style"),'),
            ("crates/netscope-core/src/search.rs",
             b'(t.transparency_label, "appearance", "transparency"),'),
            # ── v0.9.49: THE CSS MATERIALS ─────────────────────────────
            ("assets/main.css",
             b'[data-material="aero"] .sidebar-background-layer {\n  background: var(--aero-island);\n  backdrop-filter: blur(18px) saturate(1.35);'),
            ("assets/main.css", b'[data-material="aero"] .island {\n  background: var(--aero-island);'),
            ("assets/main.css",
             b'[data-material="aero"] .action-button {\n  background: var(--aero-button);'),
            ("assets/main.css",
             b'[data-material="aero"] .sakura-select-list {\n  background: var(--aero-menu);\n  border-color: var(--aero-rim-strong);\n  backdrop-filter: blur(24px) saturate(1.4);'),
            ("assets/main.css",
             b'[data-material="aqua"] .action-button {\n  background: linear-gradient(180deg, var(--aqua-button-a), var(--aqua-button-b) 45%, var(--aqua-button-c) 46%, var(--aqua-button-d) 88%, var(--aqua-button-e));'),
            ("assets/main.css",
             b'[data-material="aqua"] .action-button.primary {\n  background: linear-gradient(180deg, var(--aqua-primary-a), var(--aqua-primary-b) 45%, var(--aqua-primary-c) 46%, var(--aqua-primary-d) 88%, var(--aqua-primary-e));'),
            ("assets/main.css",
             b'[data-material="aqua"] .island {\n  background: linear-gradient(180deg, var(--aqua-panel-a), var(--aqua-panel-b));'),
            ("assets/main.css", b".range-input:disabled { opacity: .42; cursor: not-allowed; }"),
            ("assets/main.css", b".range-disabled-note { margin: 2px 0 0;"),
            # ── v0.9.49: THE CONTRACT ───────────────────────────────────
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"fn v0949_grip_animation_on_the_line_and_the_material_style_system()"),
            # ── the v0.9.47 hotfix + the v0.9.48 polish stay locked ────
            ("crates/netscope-gui/src/ui/shell.rs",
             b"let outer_x = desktop.window.outer_position().ok().map(|p| p.x);"),
            ("crates/netscope-gui/src/ui/shell.rs",
             b"let window_dx_local = match (last_outer_x, outer_x, control.physics) {"),
            ("crates/netscope-gui/src/ui/shell.rs", b"last_outer_x = outer_x;"),
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"assert!(!shell_source.contains(\"outer_position().unwrap()\"));"),
            ("assets/main.css",
             b"box-shadow: 0 2px 5px color-mix(in srgb, var(--card-shadow) 8%, transparent), 0 6px 14px color-mix(in srgb, var(--card-shadow) 12%, transparent),"),
            ("crates/netscope-gui/src/app/mod.rs",
             b'div {\n                                class: "drag-grip",\n                                onmousedown: move |_| {\n                                    let _ = content_drag_desktop.window.drag_window();\n                                },'),
            ("crates/netscope-gui/src/app/mod.rs",
             b"let level_all_off = current_settings.animation_level == \"off\";"),
            ("crates/netscope-core/src/model/settings.rs", b"pub sidebar_waterfall: bool,"),
            ("crates/netscope-core/src/model/settings.rs", b"pub content_waterfall: bool,"),
            ("crates/netscope-core/src/model/settings.rs", b"pub petal_physics: bool,"),
            ("crates/netscope-core/src/model/settings.rs", b'animation_level: "full".into(),'),
            ("crates/netscope-core/src/model/settings.rs", b'"full" | "half" | "minimum" | "off"'),
            ("crates/netscope-gui/src/ui/petals.rs", b"const IMPULSE_GAIN: f32 = 1.4;"),
            ("crates/netscope-gui/src/ui/petals.rs", b"const SPRING: f32 = 18.0;"),
            ("crates/netscope-gui/src/ui/petals.rs", b"const DAMPING: f32 = 3.8;"),
            ("crates/netscope-gui/src/ui/petals.rs", b"const RESTITUTION: f32 = 0.5;"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub enum PetalSurface {"),
            ("crates/netscope-gui/src/ui/shell.rs",
             b"pub fn ContentMidgroundLayer(control: PetalControl) -> Element {"),
            ("build.sh", b'BUNDLE_LIB_PATTERNS=("libxdo.so.*")'),
            # v0.9.44 legacy — Solar Fury + the violet default stay locked.
            ("crates/netscope-core/src/theme/catalog.rs", b'slug: "solar-fury",'),
            ("crates/netscope-core/src/model/settings.rs", b'theme: "violet-purple".into(),'),
            ("crates/netscope-core/src/model/settings.rs", b"schema_version: 8,"),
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
        pages = z.read("crates/netscope-gui/src/ui/pages.rs")
        search = z.read("crates/netscope-core/src/search.rs")
        tui_theme = z.read("crates/netscope-tui/src/theme.rs")
        # THE v0.9.49 GRIP GUARD: the strip-level animation selectors are
        # gone for good — the pill only dances when the pointer is on it.
        if b".content-drag-strip:hover .drag-grip" in css:
            raise SystemExit("FAIL: the strip-level grip hover selector still ships")
        if b".content-drag-strip:active .drag-grip" in css:
            raise SystemExit("FAIL: the strip-level grip active selector still ships")
        # THE v0.9.49 MATERIAL GUARDS — on WHOLE RULE BLOCKS (the selector
        # line(s) → body → closing brace, comma-continuation selectors and
        # one-line rules included):
        #   · Default is the ABSENCE of the material layer;
        #   · transparency never rides the CSS opacity property;
        #   · Aqua never frosts with backdrop-filter;
        #   · the Aero islands never carry backdrop-filter (the dropdown
        #     shield must survive);
        #   · no material rule ever touches a geometry property.
        if b'[data-material="default"]' in css:
            raise SystemExit("FAIL: Default grew its own CSS branch")
        material_css = css.split(b"THE MATERIAL STYLE SYSTEM", 1)[1]
        blocks = []
        current = None
        for raw in material_css.splitlines():
            line = raw.strip()
            if line.startswith(b"[data-material="):
                is_aqua = line.startswith(b'[data-material="aqua"]')
                is_aero_island = line.startswith(b'[data-material="aero"] .island')
                if current is not None:
                    current[0] = is_aqua
                    current[1] = is_aero_island
                    current[2].append(line)
                    if b"{" in line and b"}" in line:
                        blocks.append((current[0], current[1], b"\n".join(current[2])))
                        current = None
                    continue
                if b"{" in line and b"}" in line:
                    blocks.append((is_aqua, is_aero_island, line))
                else:
                    current = [is_aqua, is_aero_island, [line]]
                continue
            if current is not None:
                current[2].append(line)
                if line == b"}":
                    blocks.append((current[0], current[1], b"\n".join(current[2])))
                    current = None
        if len(blocks) < 40:
            raise SystemExit(f"FAIL: the material section lost its rules ({len(blocks)})")
        for is_aqua, is_aero_island, body in blocks:
            if b"opacity:" in body:
                raise SystemExit(f"FAIL: a material rule rode the CSS opacity property:\n{body!r}")
            if is_aqua and b"backdrop-filter" in body:
                raise SystemExit("FAIL: an Aqua rule frosted with backdrop-filter:\n" + body.decode())
            if is_aero_island and b"backdrop-filter" in body:
                raise SystemExit("FAIL: the Aero island carries backdrop-filter (the shield):\n" + body.decode())
            for forbidden in (b"width:", b"height:", b"padding", b"border-radius",
                             b"margin", b"font-size", b"min-height", b"gap:",
                             b"flex", b"display:"):
                if forbidden in body:
                    raise SystemExit(
                        "FAIL: a material rule changed geometry:\n" + body.decode()
                    )
        # No page-level material branches and no TUI material resolution.
        if b"resolve_material" in pages:
            raise SystemExit("FAIL: pages.rs resolves materials itself")
        if b"data-material" in pages:
            raise SystemExit("FAIL: pages.rs branches on data-material")
        if b"resolve_material" in tui_theme or b"MaterialStyle" in tui_theme:
            raise SystemExit("FAIL: the TUI resolves materials")
        if b'material_editor' in app or b"MaterialEditor" in app:
            raise SystemExit("FAIL: a material editor page shipped")
        # THE v0.9.48/47 GUARDS (carried forward).
        if b"box-shadow: 0 8px 24px var(--card-shadow), inset 0 1px 0" in css:
            raise SystemExit("FAIL: the old one-step sidebar shadow still ships")
        if b"outer_position().x;" in shell:
            raise SystemExit("FAIL: the E0609 field-read still ships in shell.rs")
        if b"outer_position().unwrap()" in shell:
            raise SystemExit("FAIL: an unwrap on outer_position still ships in shell.rs")
        if b'next.blossom_rain=value;' in pages:
            raise SystemExit("FAIL: the retired master rain toggle still ships in pages.rs")
        if b'(t.blossom_rain_label, "appearance", "blossom-rain"),' in search:
            raise SystemExit("FAIL: the retired master rain search row still ships")
        if b'.motion-reduced *' in css:
            raise SystemExit("FAIL: the retired reduced-rung CSS rule still ships")
        print("  ok: the artwork and every retired rule/name stay verified")
        icon = z.read("assets/icon.png")
        if fnv1a64(icon) != NEW_ICON_FNV1A64:
            raise SystemExit("FAIL: assets/icon.png is not the v0.9.43 artwork")
        print("  ok: the icon artwork is the locked v0.9.43 piece")
    print("repack verified.")


if __name__ == "__main__":
    main()
