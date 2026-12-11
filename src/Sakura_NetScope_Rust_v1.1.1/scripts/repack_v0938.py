#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.38) into the release zip.

Follows the layout of the previous source distributions (see the
Sakura_NetScope_Rust_v0.9.37 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0938.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.38.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.38.zip")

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

    # self-check: the packaged tree must carry the v0.9.38 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.38"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.38"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.38"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.38"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.38"'),
            ("CHANGELOG.md", "ترتیبِ آینه‌شونده با زبان".encode()),
            ("CHANGELOG.md", "گلِ ✿ شد".encode()),
            ("CHANGELOG.md", "رینِ داک کشیده شد".encode()),
            ("crates/netscope-gui/src/ui/shell.rs", b"WindowControlsIsland"),
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SearchLens()"),
            ("crates/netscope-gui/src/ui/shell.rs", b"on_open_search: EventHandler<()>"),
            ("crates/netscope-gui/src/ui/shell.rs", b'const WINDOW_CONTROL_GLYPH: &str = "\\u{273F}";'),
            ("crates/netscope-gui/src/ui/shell.rs", b'span { class: "window-control-glyph", "{WINDOW_CONTROL_GLYPH}" }'),
            ("crates/netscope-gui/src/app/mod.rs", b"let on_open_search: EventHandler<()>"),
            ("crates/netscope-core/src/i18n.rs", "باز کردن جستجو".encode()),
            ("assets/main.css", b"--sidebar-island-radius: 18px;"),
            ("assets/main.css", b"--sidebar-rim: 3px;"),
            ("assets/main.css", b"--window-dock-width: 129px;"),
            ("assets/main.css", b"--window-dock-height: 45px;"),
            ("assets/main.css", b"corner-shape: squircle; background: var(--selected);"),
            ("assets/main.css", b"[dir=\"rtl\"] .window-controls-island { border-radius: 0 var(--sidebar-island-radius) 0 13px; }"),
            ("assets/main.css", b".window-controls-island { position: absolute; top: 0; inset-inline-start: 0;"),
            ("assets/main.css", b"border-inline-end: var(--sidebar-rim) solid color-mix(in srgb, var(--secondary) 70%, transparent); border-bottom: var(--sidebar-rim) solid color-mix(in srgb, var(--secondary) 70%, transparent);"),
            ("assets/main.css", b".window-controls-island .window-controls-row { display: flex; align-items: center; gap: 10px; }"),
            ("assets/main.css", b".window-control .window-control-glyph { display: grid; place-items: center; width: 100%; height: 100%; font-size: calc(24px * var(--font-scale, 1)); line-height: 1; }"),
            ("assets/main.css", b".sidebar-hover-zone > .sidebar-collapse-toggle { position: absolute; top: calc(46px + var(--sidebar-float-gap));"),
            ("assets/main.css", b".sidebar > .window-dock-search { position: absolute; top: 7px; inset-inline-end: 12px; z-index: 57;"),
            ("assets/main.css", b".sidebar > .window-dock-search { top: calc(var(--window-dock-height) + 4px); inset-inline-start: calc(50% - 14px); inset-inline-end: auto; }"),
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0938_rtl_row_mirror_glyffed_controls_rimmed_dock_lower_toggle"),
            ("scripts/preview/build_v0938_previews.py", b"v0938"),
            ("scripts/preview/v0938_screenshot.py", b"v0938"),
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
