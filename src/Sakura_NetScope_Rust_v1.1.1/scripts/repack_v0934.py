#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.34) into the release zip.

Follows the layout of the previous source distributions (see the
Sakura_NetScope_Rust_v0.9.34 upload): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0934.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.34.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.34.zip")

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

    # self-check: the packaged tree must carry the v0.9.34 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.34"'),
            ("CHANGELOG.md", "گل‌های ساکورا به خانه برگشتند".encode()),
            ("CHANGELOG.md", "مهلت ۷۵۰ms برای peek".encode()),
            ("crates/netscope-gui/src/ui/shell.rs", b"WindowControlsIsland"),
            ("crates/netscope-gui/src/ui/shell.rs", b"SakuraBlossom"),
            ("crates/netscope-gui/src/app/mod.rs", b"SIDEBAR_PEEK_GRACE_MS"),
            ("assets/main.css", b".window-controls-island"),
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0934_sakura_island_corner_peek_grace_builtin_chrome"),
            ("scripts/preview/v0934_screenshot.py", b"v0934"),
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
