#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.44) into the release zip.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.43 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0944.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.44.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.44.zip")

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

    # self-check: the packaged tree must carry the v0.9.44 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.44"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.44"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.44"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.44"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.44"'),
            # v0.9.44: the changelog entry (Persian).
            ("CHANGELOG.md", "## 0.9.44".encode()),
            ("CHANGELOG.md", "Solar Fury".encode()),
            ("CHANGELOG.md", "خشم خورشید".encode()),
            # Item 1 — the theme rename, colours untouched.
            ("crates/netscope-core/src/theme/catalog.rs", b'slug: "solar-fury",'),
            ("crates/netscope-core/src/theme/catalog.rs", b'name: "Solar Fury",'),
            ("crates/netscope-core/src/i18n.rs", '"Solar Fury" => "خشم خورشید",'.encode()),
            ("crates/netscope-core/src/model/settings.rs", b"if self.schema_version < 7 {"),
            ("crates/netscope-core/src/model/settings.rs", b'self.theme = "solar-fury".into();'),
            ("crates/netscope-core/src/model/settings.rs", b"schema_version: 7,"),
            ("crates/netscope-core/src/model/settings.rs",
             b"fn schema_seven_renames_anta_baka_onto_solar_fury()"),
            ("SAKURA_FAMILY_BLUEPRINT_4.2.0.md", b"| `solar-fury` | Solar Fury |"),
            # Item 2 — the manual collapse IS the cloud regime.
            ("assets/main.css",
             b".app-body.sidebar-collapsed > .sidebar { position: absolute; top: var(--sidebar-float-gap); bottom: var(--sidebar-float-gap); inset-inline-start: 0; margin: 0; margin-inline-start: calc(-1 * (var(--sidebar-width) + 2 * var(--sidebar-float-gap))); z-index: 58; transition: margin-inline-start .34s cubic-bezier(.25,.9,.3,1); }"),
            ("assets/main.css",
             b".app-body.sidebar-collapsed.sidebar-peek > .sidebar { margin-inline-start: var(--sidebar-float-gap); }"),
            # Item 3 — the highlighted active toggle.
            ("assets/main.css",
             b".app-body.sidebar-collapsed .sidebar-hover-zone > .sidebar-collapse-toggle:not(:disabled) { background: var(--selected); color: var(--secondary); border-color: color-mix(in srgb, var(--primary) 22%, transparent); }"),
            # Item 4 — the horizontal window floor.
            ("assets/main.css", b".app-shell { min-width: 700px; }"),
            ("crates/netscope-gui/src/main.rs",
             b"with_min_inner_size(dioxus::desktop::tao::dpi::LogicalSize::new(700.0, 460.0))"),
            # Item 5 — the pairing follows the SCREEN, 60%.
            ("crates/netscope-gui/src/app/mod.rs",
             b'window.innerWidth >= 0.6 * screen.width ? "paired" : "single"'),
            ("crates/netscope-gui/src/app/mod.rs",
             b'let shell_body_class = format!("{app_body_class}{dashboard_regime_class}");'),
            ("assets/main.css",
             b".app-body.dashboard-single .dashboard-main-column { grid-template-columns: 1fr; }"),
            # Item 6 — the island heading controls swapped (scan first).
            ("crates/netscope-gui/src/ui/pages.rs",
             b"ScanToggle { running: settings.scan_global_providers, frozen: snapshot.paused, t, on_toggle: on_toggle_global_providers, on_resume: Some(on_resume_global_providers) }\n                                PrefixIslandSelect { group: TargetGroup::GlobalNetwork"),
            # The v0.9.44 contract that locks all six fixes.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0944_solar_fury_manual_cloud_highlighted_toggle_floor_pairing_and_scan_swap"),
            # v0.9.43 legacy — the new artwork + zero-warning build stay locked.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0943_new_artwork_and_a_zero_warning_build"),
            ("crates/netscope-gui/src/ui/petals.rs", b"NEVER disturbs the flying population"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub const ISLAND_WIDTH: f32 = 250.0;"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"#[cfg(test)]\n    pub fn fill_string(&self) -> [&str; 5]"),
            # v0.9.42 legacy — the disabled toggle + violet default + 900px.
            ("crates/netscope-gui/src/app/mod.rs", b"disabled: window_narrow_now,"),
            ("crates/netscope-gui/src/app/mod.rs",
             b'window.innerWidth <= 900 ? "narrow" : "wide"'),
            ("crates/netscope-core/src/model/settings.rs", b'theme: "violet-purple".into(),'),
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0942_disabled_toggle_landmark_violet_default_and_900px_boundary"),
            # v0.9.40 legacy — the three-layer composition the fixes ride on.
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SidebarBackgroundLayer() -> Element {"),
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SidebarMidgroundLayer(control: PetalControl) -> Element {"),
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SidebarPetalEmitter(control: PetalControl) -> Element {"),
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SidebarForegroundLayer("),
            ("assets/main.css", b".sidebar-midground-layer { position: absolute; inset: var(--sidebar-rim); z-index: 1; overflow: hidden;"),
            ("assets/main.css", b"--sidebar-width: 250px;"),
        ):
            if marker not in names:
                raise SystemExit(f"FAIL: {marker} missing from the zip")
            data = z.read(marker)
            if needle not in data:
                raise SystemExit(f"FAIL: {marker} does not contain the marker")
            print(f"  ok: {marker}")

    # guards: the retired names/rules must NOT ship.
    with zipfile.ZipFile(OUT) as z:
        catalog = z.read("crates/netscope-core/src/theme/catalog.rs")
        i18n = z.read("crates/netscope-core/src/i18n.rs")
        settings = z.read("crates/netscope-core/src/model/settings.rs")
        css = z.read("assets/main.css")
        if b'slug: "anta-baka"' in catalog or b'name: "Anta Baka"' in catalog:
            raise SystemExit("FAIL: the anta-baka slug/name still ships in catalog.rs")
        if '"Anta Baka" => "آنتا باکا",'.encode() in i18n:
            raise SystemExit("FAIL: the old Persian theme name still ships in i18n.rs")
        if b'self.theme = "anta-baka".into();' in settings:
            raise SystemExit("FAIL: a write of the retired slug ships in settings.rs")
        # The retired fixed stacking rule is gone; the toolbar media rule stays.
        if b"@media (max-width: 880px) {\n  .dashboard-main-column" in css:
            raise SystemExit("FAIL: the fixed 880px stacking rule still ships in main.css")
        if b"margin-inline-start: calc(-1 * (var(--sidebar-width) + var(--sidebar-float-gap))); }" in css:
            raise SystemExit("FAIL: the old in-flow collapse rule still ships in main.css")
        # The packaged icon is still exactly the v0.9.43 artwork.
        icon = z.read("assets/icon.png")
        if fnv1a64(icon) != NEW_ICON_FNV1A64:
            raise SystemExit("FAIL: assets/icon.png is not the v0.9.43 artwork")
        print("  ok: the artwork and every retired rule/name stay verified")
    print("repack verified.")


if __name__ == "__main__":
    main()
