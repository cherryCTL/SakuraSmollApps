#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.54) into the release zip.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.53 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0954.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.54.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.54.zip")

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

    # self-check: the packaged tree must carry the v0.9.54 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.54"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.54"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.54"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.54"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.54"'),
            # v0.9.54: the changelog entry (Persian).
            ("CHANGELOG.md", "## 0.9.54".encode()),
            ("CHANGELOG.md", "WaterfallKind".encode()),
            ("CHANGELOG.md", "MATERIAL_TRANSPARENCY_PERCENT".encode()),
            # Item 1 — the waterfall animation family picker.
            ("crates/netscope-core/src/model/settings.rs",
             b"pub waterfall_animation: String,"),
            ("crates/netscope-core/src/model/settings.rs",
             b'self.extra.remove("transparency");'),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub enum WaterfallKind {"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub fn spawn_bubble("),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub fn spawn_blink("),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub fn set_kind(&mut self, kind: WaterfallKind) {"),
            ("crates/netscope-gui/src/ui/shell.rs",
             b"fn PetalBody(kind: WaterfallKind, meteor: bool) -> Element {"),
            ("crates/netscope-gui/src/ui/pages.rs",
             b'"data-setting-id": "waterfall-animation"'),
            # Item 2 — the fixed 50% material transparency.
            ("crates/netscope-core/src/theme/material.rs",
             b"pub const MATERIAL_TRANSPARENCY_PERCENT: u8 = 50;"),
            ("crates/netscope-gui/src/app/mod.rs",
             b"kind: WaterfallKind::from_str(&current_settings.waterfall_animation),"),
            # The CSS bodies for the two new families.
            ("assets/main.css", b".sidebar-petal-bubble {"),
            ("assets/main.css", b".sidebar-petal-star {"),
            ("assets/main.css", b".sidebar-petal-meteor {"),
            # The i18n labels (EN + FA).
            ("crates/netscope-core/src/i18n.rs",
             b'waterfall_animation_label: "Waterfall animation",'),
            ("crates/netscope-core/src/i18n.rs",
             'waterfall_animation_label: "انیمیشنِ آبشار",'.encode()),
            # The searchable picker row.
            ("crates/netscope-core/src/search.rs",
             b'(t.waterfall_animation_label, "appearance", "waterfall-animation")'),
            # The contract battery pins the release.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"fn v0954_waterfall_animation_families_and_the_fixed_half_material_transparency()"),
        ):
            assert marker in names, f"{marker} missing from the zip"
            payload = z.read(marker)
            assert needle in payload, f"{needle!r} missing from {marker}"
    print("self-check: all v0.9.54 markers ride the zip")


if __name__ == "__main__":
    main()
