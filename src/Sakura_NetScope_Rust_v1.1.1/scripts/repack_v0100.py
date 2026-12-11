#!/usr/bin/env python3
"""Package the Sakura Net Scope source tree (v0.9.100) into the release zip.

Follows the layout of every previous source distribution: the project
root — Cargo workspace, all four crates, assets, docs, references, CI
workflows and the preview tooling — WITHOUT .git/, target/ build output
or the preview out/ dir.

v0.9.100: same exclusions as the v0.9.99 zip — the retired Persian
shaping leftovers (persian_font.rs, persian_shaper.rs, rtl.rs —
uncompiled dead files since the v0.9.83 English-only rework) stay out
of the distribution. The retired persian_font_flow.rs test (it
referenced the modules v0.9.83 removed and could not compile) is gone
from the tree outright.

Usage:  python3 scripts/repack_v0100.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.99.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.100.zip")

SKIP_DIRS = {".git", "target", "out", "SakuraDevInv", "sakura-inv"}   # never package these
# The ONE-tree rule parks every older delivery snapshot as work/v09XX
# siblings — they are archives, never package members. The v0957
# field-report captures at the root are archives too.
SKIP_FILES = {"environment_v0957.txt", "model_traffic_v0957.txt", "traffic_v0957.txt"}
# The retired Persian pipeline's dead files (not declared in lib.rs since
# v0.9.83) never ship.
SKIP_PERSIAN = {
    "crates/netscope-tui/src/persian_font.rs",
    "crates/netscope-tui/src/persian_shaper.rs",
    "crates/netscope-tui/src/rtl.rs",
}


def main() -> None:
    OUT.parent.mkdir(parents=True, exist_ok=True)
    files = []
    for path in sorted(ROOT.rglob("*")):
        if path.is_dir():
            continue
        rel = path.relative_to(ROOT)
        if any(part in SKIP_DIRS for part in rel.parts):
            continue
        if any(part.startswith("v09") and part[3:].isdigit() for part in rel.parts[:-1] if part != "scripts"):
            continue
        if rel.name in SKIP_FILES:
            continue
        if str(rel) in SKIP_PERSIAN:
            continue
        files.append((path, rel))

    with zipfile.ZipFile(OUT, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for path, rel in files:
            z.write(path, str(rel))

    size = OUT.stat().st_size
    print(f"packaged {len(files)} files -> {OUT} ({size} bytes)")


if __name__ == "__main__":
    main()
