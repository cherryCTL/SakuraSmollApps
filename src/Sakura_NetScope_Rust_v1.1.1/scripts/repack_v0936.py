#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.36) into the release zip.

Follows the layout of the previous source distributions (see the
Sakura_NetScope_Rust_v0.9.35 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0936.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.36.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.36.zip")

SKIP_DIRS = {".git", "target", "out"}              # never package these
SKIP_FILES = set()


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

    # self-check: the packaged tree must carry the v0.9.36 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.36"'),
            ("CHANGELOG.md", "داکِ تم‌دار و آینه‌شونده".encode()),
            ("CHANGELOG.md", "ذره‌بینِ جستجو کنار داک".encode()),
            ("crates/netscope-gui/src/ui/shell.rs", b"WindowControlsIsland"),
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SearchLens()"),
            ("crates/netscope-gui/src/ui/shell.rs", b"on_open_search: EventHandler<()>"),
            ("crates/netscope-gui/src/app/mod.rs", b"let on_open_search: EventHandler<()>"),
            ("crates/netscope-core/src/i18n.rs", "باز کردن جستجو".encode()),
            ("assets/main.css", b"--sidebar-rim: 3px;"),
            ("assets/main.css", b"--sidebar-island-radius: 13px;"),
            ("assets/main.css", b"corner-shape: squircle; background: var(--selected);"),
            ("assets/main.css", b"[dir=\"rtl\"] .window-controls-island { border-radius: 0 var(--sidebar-island-radius) 0 13px; }"),
            ("assets/main.css", b".sidebar > .window-dock-search { position: absolute; top: 4px;"),
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0936_themed_mirrored_dock_rim_and_search_launcher"),
            ("scripts/preview/build_v0936_previews.py", b"v0936"),
            ("scripts/preview/v0936_screenshot.py", b"v0936"),
        ):
            if marker not in names:
                raise SystemExit(f"FAIL: {marker} missing from the zip")
            data = z.read(marker)
            if needle not in data:
                raise SystemExit(f"FAIL: {marker} does not contain the marker")
            print(f"  ok: {marker}")
    print("repack verified.")


if __name__ == "__main__":
    main()
