#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.47) into the release zip.

v0.9.47 is the hotfix release for the v0.9.46 compile break: the physics
feed read a field off tao's `outer_position()` Result directly
(E0609 — no field `x` on `Result<PhysicalPosition<i32>,
NotSupportedError>`), which no toolchain can compile. The feed now polls
the position as an Option — a backend that cannot know it (a Wayland
window) yields a neutral 0.0 impulse instead of an unwrap panic.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.46 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0947.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.47.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.47.zip")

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

    # self-check: the packaged tree must carry the v0.9.47 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.47"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.47"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.47"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.47"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.47"'),
            # v0.9.47: the hotfix changelog entry (Persian).
            ("CHANGELOG.md", "## 0.9.47".encode()),
            ("CHANGELOG.md", "E0609".encode()),
            ("CHANGELOG.md", "Wayland".encode()),
            # THE FIX — the physics feed polls the outer position as an
            # Option (Result.ok()), never a field read off the Result and
            # never an unwrap; the three-way match gates on physics.
            ("crates/netscope-gui/src/ui/shell.rs",
             b"let outer_x = desktop.window.outer_position().ok().map(|p| p.x);"),
            ("crates/netscope-gui/src/ui/shell.rs",
             b"let window_dx_local = match (last_outer_x, outer_x, control.physics) {"),
            ("crates/netscope-gui/src/ui/shell.rs", b"last_outer_x = outer_x;"),
            ("crates/netscope-gui/src/ui/shell.rs",
             b"(dx_phys / factor as f32 / scale).clamp(-120.0, 120.0)"),
            # The contract pins the fix and locks out the unwrap.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"assert!(shell_source.contains(\"let outer_x = desktop.window.outer_position().ok().map(|p| p.x);\"));"),
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"assert!(!shell_source.contains(\"outer_position().unwrap()\"));"),
            # The v0.9.46 contract that locks all seven shipped items.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0946_bundled_xdo_centered_finding_animations_island_content_waterfall_and_physics"),
            ("crates/netscope-core/src/model/settings.rs",
             b"fn v0946_blossom_switches_default_on_and_survive_round_trips"),
            # Item 1 — libxdo rides inside the AppImage.
            ("build.sh", b'BUNDLE_LIB_PATTERNS=("libxdo.so.*")'),
            ("build.sh", b'mkdir -p "$APPDIR/usr/lib"'),
            ("build.sh",
             b'export LD_LIBRARY_PATH="$HERE/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"'),
            # Item 2 — the finding menu centres vertically.
            ("assets/main.css",
             b".finding-overlay { position: fixed; inset: 0; z-index: 80; display: flex; align-items: center; justify-content: center; padding: 24px;"),
            # Item 3 — the frame-batched island wheel forwarding.
            ("crates/netscope-gui/src/app/mod.rs", b"requestAnimationFrame(flush)"),
            ("crates/netscope-gui/src/app/mod.rs", b"page.scrollBy(pendingX, pendingY);"),
            # Item 4 — the Animations island is back with the two new switches.
            ("crates/netscope-core/src/model/settings.rs", b"pub blossom_rain: bool,"),
            ("crates/netscope-core/src/model/settings.rs", b"pub petal_physics: bool,"),
            ("crates/netscope-core/src/model/settings.rs", b"blossom_rain: true,"),
            ("crates/netscope-core/src/model/settings.rs", b"petal_physics: true,"),
            ("crates/netscope-gui/src/ui/pages.rs", b'Island { title: t.animation_label.to_string(),'),
            ("crates/netscope-gui/src/ui/pages.rs", b'"data-setting-id": "animation-level"'),
            ("crates/netscope-gui/src/ui/pages.rs", b'next.animation_level=value;'),
            ("crates/netscope-gui/src/ui/pages.rs", b'id: Some("blossom-rain".to_string())'),
            ("crates/netscope-gui/src/ui/pages.rs", b'next.blossom_rain=value;'),
            ("crates/netscope-gui/src/ui/pages.rs", b'id: Some("petal-physics".to_string())'),
            ("crates/netscope-gui/src/ui/pages.rs", b'next.petal_physics=value;'),
            ("crates/netscope-core/src/i18n.rs", b'animation_level_label: "Animation level",'),
            ("crates/netscope-core/src/i18n.rs", b'blossom_rain_label: "Blossom rain",'),
            ("crates/netscope-core/src/i18n.rs", b'petal_physics_label: "Blossom physics",'),
            ("crates/netscope-core/src/i18n.rs",
             'animation_level_label: "شدت انیمیشن",'.encode()),
            ("crates/netscope-core/src/i18n.rs", 'blossom_rain_label: "باران گل",'.encode()),
            ("crates/netscope-core/src/i18n.rs", 'petal_physics_label: "فیزیک گل‌ها",'.encode()),
            ("crates/netscope-core/src/search.rs",
             b'(t.animation_level_label, "appearance", "animation-level"),'),
            ("crates/netscope-core/src/search.rs",
             b'(t.blossom_rain_label, "appearance", "blossom-rain"),'),
            ("crates/netscope-core/src/search.rs",
             b'(t.petal_physics_label, "appearance", "petal-physics"),'),
            # Item 5 — the blossom physics.
            ("crates/netscope-gui/src/ui/petals.rs", b"pub struct PetalSwing {"),
            ("crates/netscope-gui/src/ui/petals.rs", b"const IMPULSE_GAIN: f32 = 1.4;"),
            ("crates/netscope-gui/src/ui/petals.rs", b"const SPRING: f32 = 18.0;"),
            ("crates/netscope-gui/src/ui/petals.rs", b"const DAMPING: f32 = 3.8;"),
            ("crates/netscope-gui/src/ui/petals.rs", b"const RESTITUTION: f32 = 0.5;"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"fn step(&mut self, dt_secs: f32, window_dx: f32, mass: f32) {"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"fn resolve_x(&mut self, trajectory_x: f32, width: f32) -> f32 {"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"let mass = (instance.motion.glyph_size / 22.0).clamp(0.75, 1.35);"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub fn set_physics(&mut self, physics: bool) {"),
            ("crates/netscope-gui/src/ui/shell.rs", b"state.set_physics(control.physics);"),
            ("crates/netscope-gui/src/app/mod.rs", b"physics: current_settings.petal_physics,"),
            # Item 6 — the content panel's own three-layer waterfall.
            ("crates/netscope-gui/src/ui/petals.rs", b"pub enum PetalSurface {"),
            ("crates/netscope-gui/src/ui/petals.rs", b"pub fn for_content("),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"let sidebar_footprint = if sidebar_in_flow {"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"let density = (width / PetalGeometry::ISLAND_WIDTH)"),
            ("crates/netscope-gui/src/ui/shell.rs",
             b"pub fn ContentMidgroundLayer(control: PetalControl) -> Element {"),
            ("crates/netscope-gui/src/ui/shell.rs",
             b"PetalSurface::Content => PetalGeometry::for_content("),
            ("crates/netscope-gui/src/app/mod.rs",
             b"ContentMidgroundLayer { control: content_petal_control.clone() }"),
            ("crates/netscope-gui/src/app/mod.rs", b"surface: PetalSurface::Content,"),
            ("assets/main.css",
             b".content-midground-layer { position: absolute; inset: 0; overflow: hidden; pointer-events: none; }"),
            ("assets/main.css", b".main-area { position: relative; }"),
            ("assets/main.css",
             b".page-viewport { flex: 1; min-height: 0; overflow: auto; padding: 25px 30px 22px; position: relative; }"),
            # Item 7 — the faster entry + the off-screen render cleanup.
            ("crates/netscope-gui/src/ui/petals.rs",
             b"let spawn_above_min = (5.0 * height_reference).clamp(3.0, 10.0);"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"let spawn_above_max = (46.0 * height_reference).clamp(14.0, 70.0);"),
            ("crates/netscope-gui/src/ui/petals.rs", b"next_spawn_in: Duration::from_millis(320),"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"let v1 = rng.between(0.24, 0.46) + rng.between(-0.025, 0.045);"),
            ("crates/netscope-gui/src/ui/petals.rs",
             b"fade_in_end: rng.between(0.035, 0.085),"),
            ("crates/netscope-gui/src/ui/shell.rs",
             b"let mut hidden_since: Option<Instant> = None;"),
            ("crates/netscope-gui/src/ui/shell.rs",
             b"now.duration_since(hidden_since.unwrap()) > Duration::from_millis(600)"),
            # v0.9.45 legacy — the re-arm, the cloud stacking and the mac skin stay locked.
            ("crates/netscope-gui/src/app/mod.rs", b"const SIDEBAR_PEEK_REARM_MS: u64 = 480;"),
            ("assets/main.css", b"cursor: pointer; z-index: 59;"),
            ("assets/main.css",
             b".window-controls-row.style-mac .window-control { border-radius: 50%; }"),
            ("assets/main.css", b".region-scroll::-webkit-scrollbar-thumb {"),
            ("crates/netscope-gui/src/app/mod.rs",
             b"let unfrozen_groups = use_signal(|| [false, false, false, false]);"),
            # v0.9.44 legacy — Solar Fury + the manual cloud stay locked.
            ("crates/netscope-core/src/theme/catalog.rs", b'slug: "solar-fury",'),
            ("assets/main.css", b".app-shell { min-width: 700px; }"),
            # v0.9.43 legacy — the artwork + zero-warning build stay locked.
            ("crates/netscope-gui/src/ui/petals.rs", b"pub const ISLAND_WIDTH: f32 = 250.0;"),
            # v0.9.42 legacy — the disabled toggle + violet default + 900px.
            ("crates/netscope-gui/src/app/mod.rs", b"disabled: window_narrow_now,"),
            ("crates/netscope-gui/src/app/mod.rs",
             b'window.innerWidth <= 900 ? "narrow" : "wide"'),
            ("crates/netscope-core/src/model/settings.rs", b'theme: "violet-purple".into(),'),
        ):
            if marker not in names:
                raise SystemExit(f"FAIL: {marker} missing from the zip")
            data = z.read(marker)
            if needle not in data:
                raise SystemExit(f"FAIL: {marker} does not contain the marker")
            print(f"  ok: {marker}")

    # guards: the retired rules must NOT ship.
    with zipfile.ZipFile(OUT) as z:
        css = z.read("assets/main.css")
        app = z.read("crates/netscope-gui/src/app/mod.rs")
        petals = z.read("crates/netscope-gui/src/ui/petals.rs")
        shell = z.read("crates/netscope-gui/src/ui/shell.rs")
        # The retired top-biased finding overlay is gone for good.
        if b"align-items: flex-start; justify-content: center; padding: 14vh" in css:
            raise SystemExit("FAIL: the retired top-biased finding overlay still ships")
        # The v0.9.45 per-event scrollBy (the jank) is gone for good.
        if b"page.scrollBy(0, event.deltaY * unit);" in app:
            raise SystemExit("FAIL: the unbatched island wheel forwarding still ships")
        # The v0.9.40 slow entry is gone for good.
        if b"fade_in_end: rng.between(0.075, 0.16)," in petals:
            raise SystemExit("FAIL: the retired slow fade-in window still ships")
        if b"next_spawn_in: Duration::from_millis(500)," in petals:
            raise SystemExit("FAIL: the retired 500ms first-spawn ramp still ships")
        # The emitter's old sidebar-only name is gone for good.
        if b"SidebarPetalEmitter" in shell:
            raise SystemExit("FAIL: the retired emitter name still ships in shell.rs")
        # The content midground never traps the page's fixed overlays:
        # no z-index on the viewport/drag strip stacking rules.
        if b"padding: 25px 30px 22px; position: relative; z-index" in css:
            raise SystemExit("FAIL: the page-viewport stacking rule gained a z-index")
        if b".content-drag-strip { position: relative; z-index" in css:
            raise SystemExit("FAIL: the drag-strip stacking rule gained a z-index")
        # THE v0.9.47 GUARD: the E0609 line is gone for good — neither the
        # raw field read off the Result nor any unwrap on outer_position
        # may ever ship again.
        if b"outer_position().x;" in shell:
            raise SystemExit("FAIL: the E0609 field-read still ships in shell.rs")
        if b"outer_position().unwrap()" in shell:
            raise SystemExit("FAIL: an unwrap on outer_position still ships in shell.rs")
        print("  ok: the artwork and every retired rule/name stay verified")
        icon = z.read("assets/icon.png")
        if fnv1a64(icon) != NEW_ICON_FNV1A64:
            raise SystemExit("FAIL: assets/icon.png is not the v0.9.43 artwork")
        print("  ok: the icon artwork is the locked v0.9.43 piece")
    print("repack verified.")


if __name__ == "__main__":
    main()
