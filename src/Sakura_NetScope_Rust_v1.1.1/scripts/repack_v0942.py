#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.42) into the release zip.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.41 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0942.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.42.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.42.zip")

SKIP_DIRS = {".git", "target", "out"}              # never package these
SKIP_FILES = set()                                  # the deterministic petal dump ships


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

    # self-check: the packaged tree must carry the v0.9.42 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.42"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.42"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.42"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.42"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.42"'),
            # v0.9.42: the field-fix changelog entry (Persian).
            ("CHANGELOG.md", "## 0.9.42".encode()),
            ("CHANGELOG.md", "Violet Purple".encode()),
            ("CHANGELOG.md", "۹۰۰px".encode()),
            # Item 1 — the toggle stays rendered but disabled while narrow.
            ("crates/netscope-gui/src/app/mod.rs", b"disabled: window_narrow_now,"),
            ("assets/main.css",
             b".sidebar-hover-zone > .sidebar-collapse-toggle:disabled { opacity: .45; cursor: not-allowed; filter: saturate(.6); }"),
            ("assets/main.css",
             b".sidebar-hover-zone > .sidebar-collapse-toggle:hover:not(:disabled) { color: var(--secondary);"),
            # Item 2 — the factory default theme is Violet Purple.
            ("crates/netscope-core/src/model/settings.rs", b'theme: "violet-purple".into(),'),
            ("crates/netscope-core/src/model/settings.rs", b"if self.schema_version < 6 {"),
            ("crates/netscope-core/src/model/settings.rs", b'if self.theme == "crystal-rose" {'),
            ("crates/netscope-core/src/model/settings.rs", b"schema_version: 6,"),
            ("crates/netscope-core/src/theme/catalog.rs", b'slug: "violet-purple",'),
            ("crates/netscope-core/src/theme/catalog.rs", b'name: "Violet Purple",'),
            # Wedding Rose itself stays in the catalogue.
            ("crates/netscope-core/src/theme/catalog.rs", b'name: "Wedding Rose",'),
            # Item 3 — the auto-hide boundary is 900px.
            ("crates/netscope-gui/src/app/mod.rs",
             b'window.innerWidth <= 900 ? "narrow" : "wide"'),
            # The v0.9.42 contract that locks all three fixes.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0942_disabled_toggle_landmark_violet_default_and_900px_boundary"),
            ("crates/netscope-core/src/model/settings.rs",
             b"fn schema_six_migrates_the_default_theme_onto_violet_purple()"),
            # v0.9.41 legacy — the petals survive resizes; one island width.
            ("crates/netscope-gui/src/ui/petals.rs", b"NEVER disturbs the flying population"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"fn resizes_keep_the_flying_population_and_only_new_spawns_ride_the_fresh_geometry()"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub const ISLAND_WIDTH: f32 = 250.0;"),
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

    # guards: the retired policies must NOT ship.
    with zipfile.ZipFile(OUT) as z:
        app = z.read("crates/netscope-gui/src/app/mod.rs")
        css = z.read("assets/main.css")
        settings = z.read("crates/netscope-core/src/model/settings.rs")
        if b"if !window_narrow_now {" in app:
            raise SystemExit("FAIL: the v0.9.41 unmount guard still ships in app/mod.rs")
        if b'window.innerWidth <= 1080' in app or b'window.innerWidth <= 880' in app:
            raise SystemExit("FAIL: the narrow watcher still ships an old boundary")
        if b'theme: "crystal-rose".into(),' in settings:
            raise SystemExit("FAIL: crystal-rose still ships as the factory default")
        for retired in (b"--sidebar-width: 190px", b"--sidebar-width:190px"):
            if retired in css:
                raise SystemExit("FAIL: the narrow 190px step still ships in main.css")
    print("repack verified.")


if __name__ == "__main__":
    main()
