#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.41) into the release zip.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.40 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0941.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.41.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.41.zip")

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

    # self-check: the packaged tree must carry the v0.9.41 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.41"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.41"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.41"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.41"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.41"'),
            # v0.9.41: the field-fix changelog entry (Persian).
            ("CHANGELOG.md", "## 0.9.41".encode()),
            ("CHANGELOG.md", "جان سالم به‌در می‌برد".encode()),
            ("CHANGELOG.md", "حالتِ باریک‌تر حذف".encode()),
            # Item 1 — a resize never resets the animation: the geometry
            # setter stores fresh measurements and never clears the fleet.
            ("crates/netscope-gui/src/ui/petals.rs",
             b"NEVER disturbs the flying population"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"pub fn set_geometry(&mut self, geometry: PetalGeometry) {"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"fn resizes_keep_the_flying_population_and_only_new_spawns_ride_the_fresh_geometry()"),
            # Item 2 — the toggle button hides with the auto-hidden sidebar.
            ("crates/netscope-gui/src/app/mod.rs", b"if !window_narrow_now {"),
            ("crates/netscope-gui/src/app/mod.rs", b'class: "sidebar-collapse-toggle"'),
            # Item 3 — the narrow state is gone: one width token, direct
            # auto-hide at 1080px, the island width constant.
            ("assets/main.css", b"--sidebar-width: 250px;"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub const ISLAND_WIDTH: f32 = 250.0;"),
            # The v0.9.41 contract that locks all three fixes.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0941_petals_survive_resizes_toggle_hides_with_narrow_island"),
            # v0.9.40 legacy — the three-layer composition the fixes ride on.
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SidebarBackgroundLayer() -> Element {"),
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SidebarMidgroundLayer(control: PetalControl) -> Element {"),
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SidebarPetalEmitter(control: PetalControl) -> Element {"),
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SidebarForegroundLayer("),
            ("assets/main.css", b".sidebar-midground-layer { position: absolute; inset: var(--sidebar-rim); z-index: 1; overflow: hidden;"),
            ("assets/main.css", b".sidebar-petal { position: absolute; pointer-events: none;"),
        ):
            if marker not in names:
                raise SystemExit(f"FAIL: {marker} missing from the zip")
            data = z.read(marker)
            if needle not in data:
                raise SystemExit(f"FAIL: {marker} does not contain the marker")
            print(f"  ok: {marker}")

    # guard: the retired 190px width STEP must not ship as a real token
    # (comments explaining the retirement are fine — a binding is not).
    with zipfile.ZipFile(OUT) as z:
        css = z.read("assets/main.css")
        for retired in (b"--sidebar-width: 190px", b"--sidebar-width:190px"):
            if retired in css:
                raise SystemExit("FAIL: the narrow 190px step still ships in main.css")
    print("repack verified.")


if __name__ == "__main__":
    main()
