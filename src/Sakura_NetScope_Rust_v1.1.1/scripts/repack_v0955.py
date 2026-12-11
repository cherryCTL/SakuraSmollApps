#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.55) into the release zip.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.54 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0955.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.55.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.55.zip")

SKIP_DIRS = {".git", "target", "out"}              # never package these
SKIP_FILES = set()                                  # nothing this release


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

    # self-check: the packaged tree must carry the v0.9.55 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.55"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.55"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.55"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.55"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.55"'),
            # v0.9.55: the changelog entry (Persian).
            ("CHANGELOG.md", "## 0.9.55".encode()),
            ("CHANGELOG.md", "apply_material_preset".encode()),
            ("CHANGELOG.md", "Font & language".encode()),
            # Item 1 — the ~10% density bump for the Bubble/Blink families.
            ("crates/netscope-gui/src/ui/petals.rs",
             b"pub fn population_factor(self) -> f32 {"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"Self::Bubble | Self::Blink => 1.10,"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"let kind_factor = self.kind.population_factor();"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"fn the_bubble_and_blink_families_fly_about_ten_percent_denser()"),
            # Items 2-4 — the island rhythm, the moved rows, the island swap.
            ("crates/netscope-gui/src/ui/pages.rs",
             b"next.apply_material_preset(&value);"),
            ("crates/netscope-gui/src/ui/pages.rs",
             b"// v0.9.55: the FONT & LANGUAGE island"),
            # Item 5 — the material preset writer + both pickers.
            ("crates/netscope-core/src/model/settings.rs",
             b"pub fn apply_material_preset(&mut self, material: &str) {"),
            ("crates/netscope-core/src/model/settings.rs",
             b'"aero" => ("bubble", "classic"),'),
            ("crates/netscope-core/src/model/settings.rs",
             b'"aqua" => ("blink", "traffic"),'),
            ("crates/netscope-core/src/model/settings.rs",
             b"fn v0955_material_preset_restyles_the_waterfall_and_the_controls()"),
            ("crates/netscope-gui/src/app/mod.rs",
             b"next.apply_material_preset(&value);"),
            # Item 6 — the coloured classic marks, every material.
            ("assets/main.css",
             b".window-controls-row.style-classic .window-control.close { color: var(--error); }"),
            ("assets/main.css",
             b".window-controls-row.style-classic .window-control.maximise { color: var(--ok); }"),
            ("assets/main.css",
             b".window-controls-row.style-classic .window-control.minimise { color: var(--warn); }"),
            # The island title matches the Persian meaning.
            ("crates/netscope-core/src/i18n.rs",
             b'typography: "Font & language",'),
            ("crates/netscope-core/src/i18n.rs",
             'typography: "فونت و زبان",'.encode()),
            # The contract battery pins the release.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"fn v0955_denser_families_island_rhythm_material_preset_and_the_coloured_classic_marks()"),
        ):
            assert marker in names, f"{marker} missing from the zip"
            payload = z.read(marker)
            assert needle in payload, f"{needle!r} missing from {marker}"
    print("self-check: all v0.9.55 markers ride the zip")


if __name__ == "__main__":
    main()
