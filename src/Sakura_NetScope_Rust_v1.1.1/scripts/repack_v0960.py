#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.60) into the release zip.

Follows the layout of every previous source distribution: the project
root — Cargo workspace, all four crates, assets, docs, references, CI
workflows and the preview tooling — WITHOUT .git/, target/ build output
or the preview out/ dir.

Usage:  python3 scripts/repack_v0960.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.60.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/v0960 root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.60.zip")

SKIP_DIRS = {".git", "target", "out", "SakuraDevInv"}   # never package these
SKIP_FILES = set()                                      # nothing this release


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
    print(f"packaged {len(files)} files -> {OUT} ({size} bytes)")


if __name__ == "__main__":
    main()
