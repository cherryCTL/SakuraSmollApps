#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.40) into the release zip.

Follows the layout of the previous source distributions (see the
Sakura_NetScope_Rust_v0.9.39 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0940.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.40.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.40.zip")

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

    # self-check: the packaged tree must carry the v0.9.40 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.40"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.40"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.40"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.40"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.40"'),
            ("CHANGELOG.md", "سایدبارِ سه‌لایه".encode()),
            ("CHANGELOG.md", "ریزشِ طبیعیِ شکوفه‌های ساکورا".encode()),
            # v0.9.40: the three-layer Sidebar composition.
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SidebarBackgroundLayer() -> Element {"),
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SidebarMidgroundLayer(control: PetalControl) -> Element {"),
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SidebarPetalEmitter(control: PetalControl) -> Element {"),
            ("crates/netscope-gui/src/ui/shell.rs", b"fn SidebarForegroundLayer("),
            ("crates/netscope-gui/src/ui/shell.rs", b"SidebarBackgroundLayer {}\n            // Layer 2"),
            ("crates/netscope-gui/src/ui/shell.rs", b"let control_mailbox = use_signal(|| Arc::new(Mutex::new(PetalControl::default())));"),
            ("crates/netscope-gui/src/ui/shell.rs", b'let frames = use_signal(Vec::<PetalFrame>::new);'),
            ("crates/netscope-gui/src/ui/shell.rs", b'let rendered = state.advance(dt, &mut rng);'),
            # v0.9.40: the Rust-owned blossom model.
            ("crates/netscope-gui/src/ui/petals.rs", b'pub const PETAL_GLYPH: &str = "\\u{273F}";'),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub struct PetalRng {"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub struct PetalGeometry {"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub struct PetalMotion {"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub struct PetalEmitterState {"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub fn advance(&mut self, dt: Duration, rng: &mut PetalRng) -> Vec<PetalFrame> {"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub struct PetalControl {"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub fn from_tokens(primary: &str, secondary: &str, label: &str) -> Self {"),
            ("crates/netscope-gui/src/ui/petals.rs", b"fn dump_petal_frames_for_preview_tooling() {"),
            # v0.9.40: the midground clip + the layers' paint, on the shell tokens.
            ("assets/main.css", b".sidebar-background-layer { position: absolute; inset: 0; z-index: 0; pointer-events: none;"),
            ("assets/main.css", b".sidebar-midground-layer { position: absolute; inset: var(--sidebar-rim); z-index: 1; overflow: hidden;"),
            ("assets/main.css", b".sidebar-foreground-layer { position: absolute; inset: var(--sidebar-rim); z-index: 2;"),
            ("assets/main.css", b".sidebar-petal { position: absolute; pointer-events: none;"),
            # v0.9.40: the app-shell wiring + the OS reduced-motion adapter.
            ("crates/netscope-gui/src/app/mod.rs", b"let petal_mode = PetalMotionMode::resolve("),
            ("crates/netscope-gui/src/app/mod.rs", b"petals: petal_control,"),
            ("crates/netscope-core/src/platform/mod.rs", b"pub fn system_prefers_reduced_motion() -> bool {"),
            # v0.9.40: the contract + the preview tooling.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0940_three_layer_sidebar_falling_blossoms"),
            ("scripts/preview/build_v0940_previews.py", b"v0940"),
            ("scripts/preview/v0940_screenshot.py", b"v0940"),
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
