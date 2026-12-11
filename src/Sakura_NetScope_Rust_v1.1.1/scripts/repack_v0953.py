#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.53) into the release zip.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.52 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0953.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.53.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.53.zip")

SKIP_DIRS = {".git", "target", "out"}              # never package these
SKIP_FILES = set()

# (marker, needle) pairs: MUST be present / MUST be absent.
PRESENT = [
    ("Cargo.toml", b'version = "0.9.53"'),
    ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.53"'),
    ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.53"'),
    ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.53"'),
    ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.53"'),
    # the changelog entry (Persian) + the field report.
    ("CHANGELOG.md", "## 0.9.53".encode()),
    ("CHANGELOG.md", "v0953_bundled_tls_css_flight_bigger_gel_circles_and_the_classic_square".encode()),
    ("CHANGELOG.md", "پروازِ CSS".encode()),
    # ── Item 1: the Mint X11 libraries ride inside the AppImage ──
    ("build.sh", b"libssl.so.4"),
    ("build.sh", b"libcrypto.so.4"),
    ("build.sh", b'BUNDLE_LIB_PATTERNS=("libxdo.so.*" "libssl.so.*" "libcrypto.so.*" "libz.so.*")'),
    ("build.sh", b'bundle_needed_libs "$BUNDLED"'),
    # ── Item 2: the CSS-driven flight, the physics retirement ──
    ("crates/netscope-gui/src/ui/petals.rs", b"pub const PETAL_WAYPOINTS: usize = 11;"),
    ("crates/netscope-gui/src/ui/petals.rs", b"pub fn petal_css(motion: &PetalMotion, age: Duration, palette: &PetalPalette) -> String {"),
    ("crates/netscope-gui/src/ui/petals.rs", b"pub fn span_list(&self) -> &[PetalSpan] {"),
    ("crates/netscope-gui/src/ui/petals.rs", b"pub fn rebake_spans(&mut self, palette: &PetalPalette) {"),
    ("crates/netscope-gui/src/ui/petals.rs", b"css: petal_css(&motion, Duration::ZERO, palette),"),
    ("crates/netscope-gui/src/ui/shell.rs", b"let resume_emit = !rendered_any && !state.petals.is_empty();"),
    ("crates/netscope-gui/src/ui/shell.rs", b"desktop.window.request_redraw();"),
    ("assets/main.css", b"animation: petal-fall var(--d) linear both;"),
    ("assets/main.css", b"@keyframes petal-fall {"),
    ("assets/main.css", b"@keyframes petal-spin {"),
    ("assets/main.css", b"animation: petal-pump 16ms steps(2, jump-none) infinite;"),
    ("assets/main.css", b".petals-paused { --petal-play-state: paused; }"),
    # the dead key self-heals out of a stored v0.9.52 file.
    ("crates/netscope-core/src/model/settings.rs", b'self.extra.remove("petal_physics");'),
    # ── Item 3-5: the control-dock fixes ──
    ("assets/main.css", b'[data-material="aqua"] .window-controls-row.style-normal .window-control {\n  width: 24px;\n  height: 24px;\n}'),
    ("assets/main.css", b".glyph-mark-square::after {"),
    ("assets/main.css", b'[data-material="aqua"] .window-controls-row.style-classic .window-control.close { color: var(--error); }'),
    ("crates/netscope-gui/src/ui/shell.rs", b'let maximise_mark_is_square = effective_style == "classic";'),
    # ── the contract tests that lock it all ──
    ("crates/netscope-core/tests/gui_contracts.rs", b"fn v0953_bundled_tls_css_flight_bigger_gel_circles_and_the_classic_square() {"),
    ("crates/netscope-core/tests/gui_contracts.rs", b"fn v0952_bounded_dev_inventory() {"),
]
ABSENT = [
    # the physics switch is gone from the settings model, the UI,
    # the translations and the settings search.
    ("crates/netscope-core/src/model/settings.rs", b"pub petal_physics: bool"),
    ("crates/netscope-gui/src/ui/pages.rs", b'petal-physics'),
    ("crates/netscope-core/src/i18n.rs", b"petal_physics_label"),
    ("crates/netscope-core/src/search.rs", b'petal-physics'),
    ("crates/netscope-gui/src/ui/petals.rs", b"PetalSwing"),
    ("crates/netscope-gui/src/ui/shell.rs", b"outer_position"),
    ("crates/netscope-gui/src/ui/shell.rs", b"dom_tick"),
    ("crates/netscope-gui/src/ui/shell.rs", b"WINDOW_CONTROL_CLASSIC_MAXIMISE"),
]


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

    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in PRESENT:
            if marker not in names:
                raise SystemExit(f"self-check FAILED: {marker} missing from the zip")
            if needle not in z.read(marker):
                raise SystemExit(f"self-check FAILED: {needle!r} not found in {marker}")
        for marker, needle in ABSENT:
            if marker in names and needle in z.read(marker):
                raise SystemExit(
                    f"self-check FAILED: {needle!r} unexpectedly still present in {marker}"
                )
    print("self-check OK: v0.9.53 markers present "
          "(bundled TLS libs, CSS flight + render pump, physics retired, "
          "control-dock fixes, contract test) and the retired code absent")


if __name__ == "__main__":
    main()
