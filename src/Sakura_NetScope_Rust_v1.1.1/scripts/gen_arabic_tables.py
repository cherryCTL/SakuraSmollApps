#!/usr/bin/env python3
"""Generate the Rust Arabic shaping tables for Sakura NetScope's TUI shaper.

Provenance (keep in sync with crates/netscope-tui/src/persian_shaper.rs):

* joining types  — HarfBuzz's own joining_table (hb-ot-shaper-arabic-table.hh,
  HarfBuzz 11.3.0), the exact data kitty's shaper uses.
* base → presentation forms — HarfBuzz's shaping_table[][4] (columns:
  INIT, MEDI, FINA, ISOL), filtered to entries whose forms ALL exist in BOTH
  bundled Vazirmatn weights (no tofu can ever be emitted).
* lam-alef ligature variants — the four FEF5..FEFC codepoints, verified in
  both cmaps (hardcoded in the Rust source, not generated).

Run from the workspace root after downloading the HarfBuzz source tarball:

    curl -sL https://codeload.github.com/harfbuzz/harfbuzz/tar.gz/refs/tags/11.3.0 -o /tmp/hb.tar.gz
    tar xzf /tmp/hb.tar.gz -C /tmp

    python3 scripts/gen_arabic_tables.py /tmp/harfbuzz-11.3.0/src/hb-ot-shaper-arabic-table.hh
"""

import re
import sys
from pathlib import Path

from fontTools.ttLib import TTFont

HB_TABLE = Path(sys.argv[1] if len(sys.argv) > 1 else
                "/tmp/harfbuzz-11.3.0/src/hb-ot-shaper-arabic-table.hh")
FONTS = [
    Path("assets/custom_fonts/Vazirmatn-Regular.ttf"),
    Path("assets/custom_fonts/Vazirmatn-Bold.ttf"),
]

JOINING_TYPES = {"U", "L", "R", "D", "C", "T"}


def parse_joining(text):
    """Parse HarfBuzz's joining_table + its offset annotations into
    (start, end, letter) runs for the ranges we care about."""
    # The table is a flat list with comments like `/* 0600 */` per 16-entry
    # row, plus `#define joining_offset_0x0600u N` markers.
    offset_defines = {}
    for m in re.finditer(r"#define joining_offset_0x([0-9a-fA-F]+)u (\d+)", text):
        offset_defines[int(m.group(1), 16)] = int(m.group(2))

    body = text[text.index("joining_table[] ="):text.index("}; /* Table items")]
    entries = []  # (absolute codepoint, letter)
    for row in re.finditer(r"/\* ([0-9A-Fa-f]{4}) \*/\s*([^\n]*)", body):
        row_start = int(row.group(1), 16)
        letters = re.findall(r"\b([ULRDCTX])\b", row.group(2))
        # The row comment names the FIRST codepoint of a 16-wide row, but a
        # row may continue a previous run; HarfBuzz's own offsets give the
        # absolute base of the whole table region. We reconstruct via the
        # defines: regions are 0x0600.. and 0x200C.. — the row comments are
        # absolute already (0600, 0610, ...), so trust them.
        if row_start < 0x0600 or row_start > 0x06F0:
            continue
        for i, letter in enumerate(letters):
            if letter in JOINING_TYPES:
                entries.append((row_start + i, letter))
    return entries


def parse_shaping(text):
    """Parse shaping_table[][4] → list of (base, init, medi, fina, isol)."""
    start = text.index("shaping_table[][4] =")
    body = text[start:text.index("};", start)]
    out = []
    for m in re.finditer(
            r"\{0x([0-9A-Fa-f]+)u, 0x([0-9A-Fa-f]+)u, 0x([0-9A-Fa-f]+)u, 0x([0-9A-Fa-f]+)u\}"
            r"\s*,\s*/\* U\+([0-9A-Fa-f]+)", body):
        init, medi, fina, isol, base = (int(m.group(i), 16) for i in range(1, 6))
        out.append((base, init, medi, fina, isol))
    return out


def main():
    text = HB_TABLE.read_text()
    joining = parse_joining(text)
    shaping = parse_shaping(text)

    cmaps = []
    for font in FONTS:
        cmaps.append(TTFont(str(font)).getBestCmap())

    # ── joining runs (compact) ────────────────────────────────────────────
    runs = []
    for cp, letter in joining:
        if runs and runs[-1][2] == letter and runs[-1][1] == cp - 1:
            runs[-1][1] = cp
        else:
            runs.append([cp, cp, letter])
    # Zero-width marks the table does not cover (they never join).
    extra = [(0x200B, 0x200B, "U"), (0x200C, 0x200C, "U"), (0x200D, 0x200D, "C"),
             (0x200E, 0x200F, "U"), (0x061C, 0x061C, "U")]

    print("// Joining runs: (first, last, type) — from HarfBuzz 11.3.0")
    print("// hb-ot-shaper-arabic-table.hh (joining_table), plus the")
    print("// zero-width marks. Types: U non-joining, R right-joining,")
    print("// D dual-joining, C join-causing, T transparent.")
    for first, last, letter in runs + extra:
        if letter == "T":
            continue  # transparent marks are classified by Unicode Mn locally
        kind = {"U": "Non", "R": "Right", "D": "Dual", "C": "Cause"}[letter]
        span = f"0x{first:04X}" if first == last else f"0x{first:04X}..=0x{last:04X}"
        print(f"    ({span}, Joining::{kind}),")

    print()
    # ── shaping entries (Vazirmatn-covered only) ─────────────────────────
    print("// Shaping entries: (base, initial, medial, final, isolated) —")
    print("// from HarfBuzz's shaping_table, kept only when every form glyph")
    print("// exists in BOTH bundled Vazirmatn weights.")
    kept = dropped = 0
    for base, init, medi, fina, isol in sorted(shaping):
        forms = [f for f in (init, medi, fina, isol) if f]
        if not all(f in cmap for f in forms for cmap in cmaps):
            dropped += 1
            continue
        kept += 1
        def ch(cp):
            return f"'\\u{{{cp:04X}}}'" if cp else "None"
        print(f"    ('\\u{{{base:04X}}}', {ch(init)}, {ch(medi)}, {ch(fina)}, {ch(isol)}),")
    print(f"// kept {kept}, dropped {dropped} (partial font coverage)", file=sys.stderr)


if __name__ == "__main__":
    main()
