#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.56) into the release zip.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.55 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0956.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.56.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.56.zip")

SKIP_DIRS = {".git", "target", "out", "SakuraDevInv"}   # never package these
SKIP_FILES = set()                                      # nothing this release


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

    # self-check: the packaged tree must carry the v0.9.56 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.56"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.56"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.56"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.56"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.56"'),
            # v0.9.56: the changelog entry (Persian).
            ("CHANGELOG.md", "## 0.9.56".encode()),
            ("CHANGELOG.md", "usage_increments".encode()),
            # Item 1 — the light-appearance normal-family ink.
            ("crates/netscope-gui/src/app/mod.rs",
             b'"data-appearance": "{appearance_slug}"'),
            ("assets/main.css",
             b'[data-appearance="light"] .window-controls-row.style-normal .window-control.close'),
            # Item 2 — the setup screen's window-control dock.
            ("crates/netscope-gui/src/app/mod.rs",
             b'WindowControlsIsland { t: *t, control_style: setup_control_style.clone(), material_style: setup_material_style.clone() }'),
            ("assets/main.css",
             b".requirements-screen .island { position: relative; }"),
            # Item 3 — the system proxy + policy-routed TUN recognition.
            ("crates/netscope-core/src/services/environment.rs",
             b"pub async fn system_proxy_endpoint() -> Option<(String, u16)>"),
            ("crates/netscope-core/src/services/environment.rs",
             b'"route", "show", "table", "all"'),
            ("crates/netscope-core/src/services/traffic.rs",
             b'return (RouteClass::Proxy, "system proxy".into());'),
            ("crates/netscope-core/src/model/traffic.rs",
             b"lowered.contains(\"tun\")"),
            ("crates/netscope-core/src/model/traffic.rs",
             b"/sys/class/net/{name}/tun_flags"),
            # Item 4 — the structured Prefixes island.
            ("crates/netscope-core/src/model/traffic.rs",
             b"pub struct TrafficPrefix {"),
            ("crates/netscope-core/src/model/traffic.rs",
             b"pub const PREFIX_ICONS: [&str; 8]"),
            ("crates/netscope-core/src/model/traffic.rs",
             b"pub fn matches_connection(&self, connection: &TrafficConnection) -> bool {"),
            ("crates/netscope-gui/src/ui/pages.rs",
             b"label: t.make_prefix.to_string()"),
            ("crates/netscope-gui/src/ui/pages.rs",
             b"class: \"prefix-editor\""),
            ("crates/netscope-gui/src/ui/pages.rs",
             b"prefix-icon-pick picked"),
            ("crates/netscope-gui/src/ui/pages.rs",
             b"let mut delete_prefix_at = move |index: usize| {"),
            ("crates/netscope-core/src/i18n.rs",
             b'prefix_island: "Prefixes"'),
            ("crates/netscope-core/src/i18n.rs",
             'prefix_island: "پیشوندها"'.encode()),
            ("crates/netscope-core/src/i18n.rs",
             b'make_prefix: "Make prefix"'),
            ("crates/netscope-core/src/i18n.rs",
             'make_prefix: "ساخت پیشوند"'.encode()),
            # Item 5 — the refresh pairing + the constant toggle label.
            ("crates/netscope-core/src/i18n.rs",
             b'auto_refresh_toggle: "Auto-refresh"'),
            ("crates/netscope-core/src/i18n.rs",
             'auto_refresh_toggle: "رفرش خودکار"'.encode()),
            ("crates/netscope-gui/src/ui/pages.rs",
             b'"{t.auto_refresh_toggle}"'),
            # Item 6 — the incremental usage walk, both frontends.
            ("crates/netscope-core/src/services/usage.rs",
             b"pub fn usage_increments("),
            ("crates/netscope-core/src/services/usage.rs",
             b"pub fn usage_session_accumulate("),
            ("crates/netscope-core/src/services/usage.rs",
             b"take(80_000)"),
            ("crates/netscope-gui/src/app/mod.rs",
             b"let increments = usage_increments(&current, &previous);"),
            ("crates/netscope-tui/src/app.rs",
             b"let increments = usage_increments(&current, &previous);"),
            # The contract battery pins the release.
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"fn v0956_light_controls_setup_dock_system_proxy_prefixes_and_usage()"),
        ):
            assert marker in names, f"{marker} missing from the zip"
            payload = z.read(marker)
            assert needle in payload, f"{needle!r} missing from {marker}"
    print("self-check: all v0.9.56 markers ride the zip")


if __name__ == "__main__":
    main()
