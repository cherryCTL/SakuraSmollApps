#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.43) into the release zip.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.42 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0943.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.43.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.43.zip")

SKIP_DIRS = {".git", "target", "out"}              # never package these
SKIP_FILES = set()                                  # the deterministic petal dump ships

# v0.9.43 artwork: FNV-1a 64 over the whole new assets/icon.png — the same
# hash the Rust contract (v0943_new_artwork_and_a_zero_warning_build) locks,
# so the packaged icon is exactly the artwork the contract asserts.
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

    # self-check: the packaged tree must carry the v0.9.43 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.43"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.43"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.43"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.43"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.43"'),
            # v0.9.43: the artwork-and-zero-warning changelog entry (Persian).
            ("CHANGELOG.md", "## 0.9.43".encode()),
            ("CHANGELOG.md", "آیکون جدید".encode()),
            ("CHANGELOG.md", "صفرِ هشدار".encode()),
            # Item 1 — the ONE icon everywhere is the new artwork.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0943_new_artwork_and_a_zero_warning_build"),
            # Item 2 — the narrow signal needs no `mut` (the warning fix).
            ("crates/netscope-gui/src/app/mod.rs",
             b"let window_narrow = use_signal(|| false);"),
            ("crates/netscope-gui/src/app/mod.rs",
             b"let mut window_narrow_for_watcher = window_narrow;"),
            # Item 3 — the petals module carries no dead code.
            ("crates/netscope-gui/src/ui/petals.rs", b"NEVER disturbs the flying population"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"fn resizes_keep_the_flying_population_and_only_new_spawns_ride_the_fresh_geometry()"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub const ISLAND_WIDTH: f32 = 250.0;"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"#[cfg(test)]\n    pub fn fill_string(&self) -> [&str; 5]"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"#[cfg(test)]\n    pub fn glow_string(&self) -> [&str; 5]"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub fn glow(&self, index: u8) -> &str {"),
            ("crates/netscope-gui/src/ui/petals.rs", b"palette.glow(frame.colour),"),
            # Item 4 — no dead dev-dependency sections anywhere.
            ("crates/netscope-gui/Cargo.toml",
             b"# v0.9.43: the two dev-dependencies were never used"),
            ("crates/netscope-tui/Cargo.toml",
             b"# v0.9.43: tempfile was never used by any target"),
            ("crates/netscope-launcher/Cargo.toml",
             b"# v0.9.43: tempfile was never used by any target"),
            ("Cargo.toml", b"# v0.9.43: the `png` workspace dependency was retired"),
            # v0.9.42 legacy — the three field fixes stay locked.
            ("crates/netscope-gui/src/app/mod.rs", b"disabled: window_narrow_now,"),
            ("crates/netscope-gui/src/app/mod.rs",
             b'window.innerWidth <= 900 ? "narrow" : "wide"'),
            ("crates/netscope-core/src/model/settings.rs", b'theme: "violet-purple".into(),'),
            ("crates/netscope-core/src/model/settings.rs", b"schema_version: 6,"),
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0942_disabled_toggle_landmark_violet_default_and_900px_boundary"),
            ("crates/netscope-core/src/model/settings.rs",
             b"fn schema_six_migrates_the_default_theme_onto_violet_purple()"),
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

    # guards: the retired artwork/code must NOT ship.
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        app = z.read("crates/netscope-gui/src/app/mod.rs")
        petals = z.read("crates/netscope-gui/src/ui/petals.rs")
        if b"let mut window_narrow = use_signal(|| false);" in app:
            raise SystemExit("FAIL: the needless `mut` still ships in app/mod.rs")
        if b"pub glow: f32," in petals or b"glow: rng.between" in petals:
            raise SystemExit("FAIL: the dead per-blossom glow still ships in petals.rs")
        if b"pub fn clear(&mut self)" in petals:
            raise SystemExit("FAIL: the dead PetalEmitterState::clear still ships in petals.rs")
        for manifest in (
            "crates/netscope-gui/Cargo.toml",
            "crates/netscope-tui/Cargo.toml",
            "crates/netscope-launcher/Cargo.toml",
        ):
            if b"[dev-dependencies]" in z.read(manifest):
                raise SystemExit(f"FAIL: a dead dev-dependency section ships in {manifest}")
        if b'png = "0.17"' in z.read("Cargo.toml"):
            raise SystemExit("FAIL: the unused png workspace dependency still ships")
        # The packaged icon IS the new artwork — whole-file FNV-1a 64 (the
        # same hash the Rust contract asserts), and no stray second artwork.
        icon = z.read("assets/icon.png")
        if fnv1a64(icon) != NEW_ICON_FNV1A64:
            raise SystemExit("FAIL: assets/icon.png is not the v0.9.43 artwork")
        if icon[:8] != b"\x89PNG\r\n\x1a\n":
            raise SystemExit("FAIL: assets/icon.png is not a valid PNG")
        for stray in ("assets/icon.ico", "assets/icons/light.png", "assets/icons/dark.png"):
            if stray in names:
                raise SystemExit(f"FAIL: a stray artwork file ships: {stray}")
        print("  ok: the new artwork is the one and only icon in the zip")
    print("repack verified.")


if __name__ == "__main__":
    main()
