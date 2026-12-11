#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.45) into the release zip.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.44 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0945.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.45.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.45.zip")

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

    # self-check: the packaged tree must carry the v0.9.45 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.45"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.45"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.45"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.45"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.45"'),
            # v0.9.45: the changelog entry (Persian).
            ("CHANGELOG.md", "## 0.9.45".encode()),
            ("CHANGELOG.md", "peek_armed".encode()),
            ("CHANGELOG.md", "unfrozen_groups".encode()),
            # Item 1 — the manual hide fully hides before the hover re-arms.
            ("crates/netscope-gui/src/app/mod.rs", b"const SIDEBAR_PEEK_REARM_MS: u64 = 480;"),
            ("crates/netscope-gui/src/app/mod.rs", b"let mut peek_armed = use_signal(|| true);"),
            ("crates/netscope-gui/src/app/mod.rs",
             b"let peeking = sidebar_hidden_basis\n        && *peek_armed.read()"),
            ("crates/netscope-gui/src/app/mod.rs", b"peek_armed_for_watcher.set(false);"),
            # Item 2 — the toggle rides ABOVE the peeked cloud.
            ("assets/main.css", b"cursor: pointer; z-index: 59;"),
            ("assets/main.css",
             b".sidebar-hover-zone { position: absolute; top: 0; bottom: 0; inset-inline-start: calc(var(--sidebar-float-gap) + var(--sidebar-width) - 18px); width: 18px; transition: inset-inline-start .34s"),
            # Item 3 — the narrow auto-hide SLIDES on the shared anchor.
            ("assets/main.css",
             b".app-body.sidebar-narrow > .sidebar { position: absolute; top: var(--sidebar-float-gap); bottom: var(--sidebar-float-gap); inset-inline-start: 0; margin: 0; margin-inline-start: calc(-1 * (var(--sidebar-width) + 2 * var(--sidebar-float-gap))); z-index: 58; transition: margin-inline-start .34s cubic-bezier(.25,.9,.3,1); }"),
            ("assets/main.css",
             b".app-body.sidebar-narrow.sidebar-peek > .sidebar,\n.app-body.sidebar-narrow.sidebar-pinned > .sidebar { margin-inline-start: var(--sidebar-float-gap); }"),
            # Item 4 — the window-control skin setting (sakura/mac).
            ("crates/netscope-core/src/model/settings.rs",
             b'if !matches!(self.window_control_style.as_str(), "flower" | "mac") {'),
            ("crates/netscope-core/src/model/settings.rs",
             b"fn window_control_style_accepts_mac_and_normalises_every_legacy_value"),
            ("crates/netscope-gui/src/ui/shell.rs", b"WINDOW_CONTROL_MAC_CLOSE"),
            ("crates/netscope-gui/src/ui/shell.rs",
             b'let row_class = format!("window-controls-row style-{control_style}");'),
            ("crates/netscope-gui/src/ui/shell.rs",
             b"pub fn WindowControlsIsland(t: Texts, control_style: String) -> Element {"),
            ("crates/netscope-gui/src/app/mod.rs",
             b"control_style: current_settings.window_control_style.clone(),"),
            ("crates/netscope-gui/src/ui/pages.rs", b'"data-setting-id": "window-control-style"'),
            ("crates/netscope-core/src/i18n.rs", 'opt_sakura: "Sakura (✿)",'.encode()),
            ("crates/netscope-core/src/i18n.rs", b'opt_mac: "Mac",'),
            ("crates/netscope-core/src/i18n.rs", 'opt_sakura: "ساکورا (✿)",'.encode()),
            ("crates/netscope-core/src/i18n.rs", 'opt_mac: "مک",'.encode()),
            ("assets/main.css",
             b".window-controls-row.style-mac .window-control { border-radius: 50%; }"),
            ("assets/main.css",
             b".window-controls-row.style-mac .window-control.close { background: #ff5f57; color: #451210; }"),
            ("assets/main.css", b".window-control { width: 21px; height: 21px;"),
            # Item 5 — the islands scroll only through their own scrollbars.
            ("crates/netscope-gui/src/app/mod.rs",
             b'node.closest(".region-scroll, .manage-item-list")'),
            ("crates/netscope-gui/src/app/mod.rs", b"page.scrollBy(0, event.deltaY * unit);"),
            ("assets/main.css", b".region-scroll::-webkit-scrollbar-thumb {"),
            ("assets/main.css", b".manage-item-list::-webkit-scrollbar-thumb {"),
            # Item 6 — every island follows the global pause button again.
            ("crates/netscope-gui/src/app/mod.rs",
             b"let unfrozen_groups = use_signal(|| [false, false, false, false]);"),
            ("crates/netscope-gui/src/app/mod.rs", b"fn effective_scan_flags("),
            ("crates/netscope-gui/src/app/mod.rs", b"fn plain_scan_flags(settings: &Settings) -> ScanGroupFlags {"),
            ("crates/netscope-gui/src/app/mod.rs",
             b"let scan_allowed = scan_flags.iter().any(|&on| on);"),
            ("crates/netscope-gui/src/ui/pages.rs",
             b"frozen: snapshot.paused && !unfrozen[0],"),
            ("crates/netscope-gui/src/ui/pages.rs",
             b"unfrozen_groups.with_mut(|slots| slots[0] = true);"),
            # The v0.9.45 contract that locks all six fixes.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0945_full_hide_reveal_rearm_above_cloud_slide_skins_island_wheels_and_pause"),
            # v0.9.44 legacy — Solar Fury + the cloud manual hide stay locked.
            ("crates/netscope-core/src/theme/catalog.rs", b'slug: "solar-fury",'),
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0944_solar_fury_manual_cloud_highlighted_toggle_floor_pairing_and_scan_swap"),
            ("assets/main.css", b".app-shell { min-width: 700px; }"),
            # v0.9.43 legacy — the new artwork + zero-warning build stay locked.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"v0943_new_artwork_and_a_zero_warning_build"),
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

    # guards: the retired names/rules must NOT ship.
    with zipfile.ZipFile(OUT) as z:
        css = z.read("assets/main.css")
        pages = z.read("crates/netscope-gui/src/ui/pages.rs")
        app = z.read("crates/netscope-gui/src/app/mod.rs")
        # The lane's retired stacking z-indexes are gone for good.
        if b"width: 18px; z-index: 55;" in css:
            raise SystemExit("FAIL: the retired lane z-index still ships in main.css")
        if b"cursor: pointer; z-index: 56;" in css:
            raise SystemExit("FAIL: the retired toggle z-index still ships in main.css")
        # The narrow cloud's retired snap parking is gone for good.
        if b".app-body.sidebar-narrow > .sidebar { position: absolute; top: var(--sidebar-float-gap); bottom: var(--sidebar-float-gap); inset-inline-start: calc(-1 * (var(--sidebar-width) + var(--sidebar-float-gap)));" in css:
            raise SystemExit("FAIL: the retired snap-parking narrow rule still ships in main.css")
        if b"z-index: 58; transition: inset-inline-start .34s" in css:
            raise SystemExit("FAIL: the retired inset-inline-start narrow transition still ships")
        # The v0.9.32 stranding resume never comes back: no frozen-pill
        # handler zeroes another group's saved flag, and none lifts the
        # global pause any more.
        for zeroed in (b"next.scan_inside_providers = false;",
                       b"next.scan_global_sites = false;",
                       b"next.scan_inside_sites = false;",
                       b"next.scan_global_providers = false;"):
            if zeroed in pages:
                raise SystemExit(f"FAIL: the stranding resume still ships in pages.rs: {zeroed}")
        if b"next.window_control_style = value;" in pages:
            raise SystemExit("FAIL: stale setting form ships in pages.rs")
        # The packaged icon is still exactly the v0.9.43 artwork.
        icon = z.read("assets/icon.png")
        if fnv1a64(icon) != NEW_ICON_FNV1A64:
            raise SystemExit("FAIL: assets/icon.png is not the v0.9.43 artwork")
        print("  ok: the artwork and every retired rule/name stay verified")
    print("repack verified.")


if __name__ == "__main__":
    main()
