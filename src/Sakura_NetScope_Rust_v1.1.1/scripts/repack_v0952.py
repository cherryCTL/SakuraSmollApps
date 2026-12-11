#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.52) into the release zip.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.51 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0952.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.52.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.52.zip")

SKIP_DIRS = {".git", "target", "out"}              # never package these
SKIP_FILES = set()                                  # the deterministic petal dump ships

# v0.9.43 artwork: FNV-1a 64 over the whole assets/icon.png — unchanged
# this release (locked by the same hash the Rust contract asserts).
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

    # self-check: the packaged tree must carry the v0.9.52 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.52"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.52"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.52"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.52"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.52"'),
            # v0.9.52: the changelog entry (Persian) + the field report.
            ("CHANGELOG.md", "## 0.9.51".encode()),
            ("CHANGELOG.md", "v0952_bounded_dev_inventory".encode()),
            ("CHANGELOG.md", "درگاهِ نسل".encode()),
            # ── Item 1: the generation gate ──
            ("build.sh", b'GEN_KEY="${VERSION}|${RUSTC_ID}|${LOCK_SHA}"'),
            ("build.sh", b'GEN_FILE="$CARGO_TARGET_DIR/.sakura-generation"'),
            ("build.sh", b'LOCK_SNAP="$CARGO_TARGET_DIR/.sakura-lock-snapshot"'),
            ("build.sh", b'cargo clean --workspace -q 2>/dev/null || true'),
            ("build.sh", b'cargo clean -p "$P" -q 2>/dev/null \\'),
            ("build.sh", b"lock_pkg_lines"),
            ("build.sh", b"--prune-inventory"),
            # ── Item 2: the trap-cleaned fixed staging dir ──
            ("build.sh", b'STAGE="$DEV_INV/appimage-staging"'),
            ("build.sh", b"trap 'rm -rf \"$STAGE\"' EXIT"),
            ("build.sh", b'df -Pm "$DEV_INV"'),
            ("build.sh", b"SAKURA_DEV_INV_MAX_GB:-12"),
            # the libxdo probe honours prefix-style environments.
            ("build.sh", b"xdo_lib_dirs=(/usr/lib /lib)"),
            # ── the contract test that locks it all ──
            ("crates/netscope-core/tests/gui_contracts.rs", b"fn v0952_bounded_dev_inventory() {"),
        ):
            if marker not in names:
                raise SystemExit(f"self-check FAILED: {marker} missing from the zip")
            content = z.read(marker)
            if needle not in content:
                raise SystemExit(f"self-check FAILED: {needle!r} not found in {marker}")
    print("self-check OK: v0.9.52 markers present (generation gate, staging trap, budget report, contract test)")


if __name__ == "__main__":
    main()
