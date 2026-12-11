#!/usr/bin/env python3
"""Package the Sakura NetScope source tree (v0.9.58) into the release zip.

Follows the layout of every previous source distribution (see the
Sakura_NetScope_Rust_v0.9.57 zip): the project root — Cargo workspace,
all four crates, assets, docs, references, CI workflows and the preview
tooling — WITHOUT .git/, target/ build output or the preview out/ dir.

Usage:  python3 scripts/repack_v0958.py
Output: /home/z/my-project/download/Sakura_NetScope_Rust_v0.9.58.zip
"""

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]          # the work/ project root
OUT = Path("/home/z/my-project/download/Sakura_NetScope_Rust_v0.9.58.zip")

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

    # self-check: the packaged tree must carry the v0.9.58 markers
    with zipfile.ZipFile(OUT) as z:
        names = set(z.namelist())
        for marker, needle in (
            ("Cargo.toml", b'version = "0.9.58"'),
            ("Cargo.lock", b'name = "sakura-netscope-core"\nversion = "0.9.58"'),
            ("Cargo.lock", b'name = "sakura-netscope-gui"\nversion = "0.9.58"'),
            ("Cargo.lock", b'name = "sakura-netscope-launcher"\nversion = "0.9.58"'),
            ("Cargo.lock", b'name = "sakura-netscope-tui"\nversion = "0.9.58"'),
            # v0.9.58: the changelog entry (Persian).
            ("CHANGELOG.md", "## 0.9.58".encode()),
            ("CHANGELOG.md", "رلهِ مبتنی بر شاهد".encode()),
            # Item 1 — the evidence-based relay verdict.
            ("crates/netscope-core/src/services/traffic.rs",
             b"let used_internally = ports.iter().any(|port| {"),
            ("crates/netscope-core/src/services/traffic.rs",
             b"|| (used_internally && forwards_onward && !dns_family);"),
            # Item 2 — the `unknown` aggregate never relabels UPSTREAM.
            ("crates/netscope-core/src/services/traffic.rs",
             b'connection.process != "unknown"'),
            # Item 3 — IPv4-mapped normalisation + the whole loopback range.
            ("crates/netscope-core/src/services/traffic.rs",
             b"fn normalise_ip(ip: IpAddr) -> String {"),
            ("crates/netscope-core/src/services/traffic.rs",
             b"if is_loopback_ip(peer) {"),
            # Item 4 — the prefix system stays exactly as v0.9.56 shipped it.
            ("crates/netscope-core/src/model/traffic.rs",
             'pub const PREFIX_ICONS: [&str; 8] = ["✿", "●", "♞", "⚓", "☂", "✈", "❄", "★"];'.encode()),
            ("crates/netscope-gui/src/ui/pages.rs",
             b"let mut prefix_editor_open = use_signal(|| false);"),
            ("crates/netscope-gui/src/ui/pages.rs",
             b"label: t.make_prefix.to_string()"),
            # The regression tests pin the release.
            ("crates/netscope-core/src/services/traffic.rs",
             b"fn a_plain_listener_with_outbound_sockets_is_not_a_relay()"),
            ("crates/netscope-core/src/services/traffic.rs",
             b"fn the_unnamed_root_aggregate_never_floods_upstream_rows()"),
            ("crates/netscope-core/tests/gui_contracts.rs",
             b"fn v0958_evidence_based_relay_no_unknown_flood_and_the_prefix_ui_intact()"),
        ):
            assert marker in names, f"{marker} missing from the zip"
            payload = z.read(marker)
            assert needle in payload, f"{needle!r} missing from {marker}"
    print("self-check: all v0.9.58 markers ride the zip")


if __name__ == "__main__":
    main()
