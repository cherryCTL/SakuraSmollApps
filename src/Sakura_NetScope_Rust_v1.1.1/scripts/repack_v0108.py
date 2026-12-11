#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.108) into the release zip.

Follows the layout of every previous source distribution: the project
root — Cargo workspace, all four crates, assets, docs, references, CI
workflows, the vendored webview2-com-sys patch + the MSVC-compat shim
and the preview tooling — WITHOUT .git/, target/ build output, dist/
artifacts, the SakuraDevInv inventory or the preview out/ dir.

Usage:  python3 scripts/repack_v0108.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.108.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.108.zip")

SKIP_DIRS = {".git", "target", "out", "SakuraDevInv", "dist"}
# The preview screenshot OUTPUTS stay out too — the tooling ships
# (scripts + preview html + spans json), the rendered PNGs do not
# (same content rule every previous delivery rode).
SKIP_FILE_SUFFIXES = ("_shots.png",)
# The ONE-tree rule parks every older delivery snapshot as work/v09XX /
# work/v01XX siblings — they are archives, never package members. The
# v0957 field-report captures at the root are archives too.
SKIP_FILES = {"environment_v0957.txt", "model_traffic_v0957.txt", "traffic_v0957.txt"}


def shots_dir(part: str) -> bool:
    """A preview screenshots output directory — never a package member."""
    return part.endswith("_shots")


def snapshot_dir(part: str) -> bool:
    """A parked delivery snapshot directory — v09XX or v01XX."""
    return (part.startswith("v09") or part.startswith("v01")) and part[1:3].isdigit()


def main() -> None:
    OUT.parent.mkdir(parents=True, exist_ok=True)
    files = []
    for path in sorted(ROOT.rglob("*")):
        if path.is_dir():
            continue
        rel = path.relative_to(ROOT)
        if any(part in SKIP_DIRS for part in rel.parts):
            continue
        if any(shots_dir(part) for part in rel.parts):
            continue
        if any(snapshot_dir(part) for part in rel.parts[:-1] if part != "scripts"):
            continue
        if rel.name in SKIP_FILES or rel.name.endswith(SKIP_FILE_SUFFIXES):
            continue
        files.append((path, rel))

    with zipfile.ZipFile(OUT, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for path, rel in files:
            z.write(path, str(rel))

    size = OUT.stat().st_size
    print(f"packaged {len(files)} files -> {OUT} ({size} bytes)")


if __name__ == "__main__":
    main()
