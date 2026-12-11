#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.39) into the release zip.

Follows the layout of the previous source distributions (see the
Sakura_NetScope_Rust_v0.9.38 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0939.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.39.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.39.zip")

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

    # self-check: the packaged tree must carry the v0.9.39 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.39"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.39"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.39"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.39"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.39"'),
            ("CHANGELOG.md", "دکمه‌های کوچک‌تر؛ جابه‌جاییِ کمینه/بیشینه".encode()),
            ("CHANGELOG.md", "ابرِ شناورِ پنجرهٔ کوچک".encode()),
            ("CHANGELOG.md", "حذفِ ریلِ آیکونی".encode()),
            ("crates/netscope-gui/src/ui/shell.rs", b"WindowControlsIsland"),
            ("crates/netscope-gui/src/ui/shell.rs", b'const WINDOW_CONTROL_GLYPH: &str = "\\u{273F}";'),
            ("crates/netscope-gui/src/ui/shell.rs", b'span { class: "window-control-glyph", "{WINDOW_CONTROL_GLYPH}" }'),
            # v0.9.39 (2): the swapped pair — the DOM order close →
            # maximise → minimise.
            ("crates/netscope-gui/src/ui/shell.rs", b'class: "window-control close"'),
            ("crates/netscope-gui/src/app/mod.rs", b"let mut window_narrow = use_signal(|| false);"),
            ("crates/netscope-gui/src/app/mod.rs", b"let mut sidebar_pinned_narrow = use_signal(|| false);"),
            ("crates/netscope-gui/src/app/mod.rs", b'"app-body sidebar-narrow sidebar-pinned".to_string()'),
            ("crates/netscope-gui/src/app/mod.rs", b'"app-body sidebar-narrow sidebar-collapsed sidebar-peek".to_string()'),
            ("crates/netscope-gui/src/app/mod.rs", b'"app-body sidebar-narrow sidebar-collapsed".to_string()'),
            ("crates/netscope-gui/src/app/mod.rs", b'window.addEventListener("resize", report);'),
            ("crates/netscope-gui/src/app/mod.rs", b'const report = () => dioxus.send(window.innerWidth <= 880 ? "narrow" : "wide");'),
            ("assets/main.css", b"--window-dock-width: 104px;"),
            ("assets/main.css", b"--window-dock-height: 38px;"),
            ("assets/main.css", b".window-control { width: 21px; height: 21px;"),
            ("assets/main.css", b"font-size: calc(18px * var(--font-scale, 1)); line-height: 1; }"),
            ("assets/main.css", b".window-controls-island .window-controls-row { display: flex; align-items: center; gap: 8px; }"),
            ("assets/main.css", b"border-radius: var(--sidebar-island-radius) 0 11px 0;"),
            ("assets/main.css", b'[dir="rtl"] .window-controls-island { border-radius: 0 var(--sidebar-island-radius) 0 11px; }'),
            # v0.9.39 (3-5): the retired rail + the narrow cloud.
            ("assets/main.css", b".app-body.sidebar-narrow > .sidebar { position: absolute; top: var(--sidebar-float-gap); bottom: var(--sidebar-float-gap); inset-inline-start: calc(-1 * (var(--sidebar-width) + var(--sidebar-float-gap))); margin: 0; z-index: 58;"),
            ("assets/main.css", b".app-body.sidebar-narrow.sidebar-peek > .sidebar,\n.app-body.sidebar-narrow.sidebar-pinned > .sidebar { inset-inline-start: var(--sidebar-float-gap); margin: 0; }"),
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0939_smaller_buttons_swapped_pair_narrow_cloud_sidebar"),
            ("scripts/preview/build_v0939_previews.py", b"v0939"),
            ("scripts/preview/v0939_screenshot.py", b"v0939"),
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
