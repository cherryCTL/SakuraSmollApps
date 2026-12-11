#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.35) into the release zip.

Follows the layout of the previous source distributions (see the
Sakura_NetScope_Rust_v0.9.34 upload): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0935.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.35.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.35.zip")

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

    # self-check: the packaged tree must carry the v0.9.35 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.35"'),
            ("CHANGELOG.md", "سایدبار به‌مثابه جزیرهٔ شناور ساکورال".encode()),
            ("CHANGELOG.md", "داکِ کنترل پنجره در گوشهٔ چپِ بالای جزیره".encode()),
            ("crates/netscope-gui/src/ui/shell.rs", b"WindowControlsIsland"),
            ("crates/netscope-gui/src/ui/shell.rs", b"SakuraBlossom"),
            ("crates/netscope-gui/src/app/mod.rs", b"SIDEBAR_PEEK_GRACE_MS"),
            ("assets/main.css", b"--sidebar-float-gap: 12px;"),
            ("assets/main.css", b"corner-shape: squircle;"),
            ("assets/main.css", b".window-controls-island { position: absolute; top: 0; left: 0;"),
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0935_floating_sidebar_island_corner_dock"),
            ("scripts/preview/build_v0935_previews.py", b"v0935"),
            ("scripts/preview/v0935_screenshot.py", b"v0935"),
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
