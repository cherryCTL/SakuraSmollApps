#!/usr/bin/env python3
"""Generate the TUI's physical-key tables from the system's xkb data.

The v0.9.91 layout-independence rule: TUI shortcuts must fire on the
PHYSICAL key, whatever layout produced the character. Terminals report
the PRODUCED character (crossterm's `KeyCode::Char`), so the TUI needs
a produced-char -> US-layout-char table for the common non-Latin
layouts. This script reads the distro's own xkb symbols files (the
same data `setxkbmap` loads), resolves their includes, converts every
keysym through libxkbcommon, and emits the sorted Rust table that
`crates/netscope-tui/src/keyboard.rs` embeds.

Priority order (a char produced by several layouts maps through the
first layout that owns it): fa, ar, ru, el, he.

Usage: python3 scripts/gen_keyboard_tables.py > /tmp/keyboard_table.rs
"""

import ctypes
import re
import sys
from pathlib import Path

XKB = Path("/usr/share/X11/xkb/symbols")

# file -> (title, priority)
LAYOUTS = [
    ("ir", "Persian (ISIRI 9147)"),
    ("ara", "Arabic (basic)"),
    ("ru", "Russian (default)"),
    ("gr", "Greek (basic)"),
    ("il", "Hebrew (basic)"),
]

# xkb keycode -> the US (pc101) characters the same physical key
# produces at level 1 (unshifted) and level 2 (shifted).
US_KEYS = {
    "AE01": ("1", "!"), "AE02": ("2", "@"), "AE03": ("3", "#"),
    "AE04": ("4", "$"), "AE05": ("5", "%"), "AE06": ("6", "^"),
    "AE07": ("7", "&"), "AE08": ("8", "*"), "AE09": ("9", "("),
    "AE10": ("0", ")"), "AE11": ("-", "_"), "AE12": ("=", "+"),
    "AD01": ("q", "Q"), "AD02": ("w", "W"), "AD03": ("e", "E"),
    "AD04": ("r", "R"), "AD05": ("t", "T"), "AD06": ("y", "Y"),
    "AD07": ("u", "U"), "AD08": ("i", "I"), "AD09": ("o", "O"),
    "AD10": ("p", "P"), "AD11": ("[", "{"), "AD12": ("]", "}"),
    "AC01": ("a", "A"), "AC02": ("s", "S"), "AC03": ("d", "D"),
    "AC04": ("f", "F"), "AC05": ("g", "G"), "AC06": ("h", "H"),
    "AC07": ("j", "J"), "AC08": ("k", "K"), "AC09": ("l", "L"),
    "AC10": (";", ":"), "AC11": ("'", '"'),
    "AB01": ("z", "Z"), "AB02": ("x", "X"), "AB03": ("c", "C"),
    "AB04": ("v", "V"), "AB05": ("b", "B"), "AB06": ("n", "N"),
    "AB07": ("m", "M"), "AB08": (",", "<"), "AB09": (".", ">"),
    "AB10": ("/", "?"),
    "TLDE": ("`", "~"), "BKSL": ("\\", "|"),
}

KEY_RE = re.compile(r"key\s*<(?P<code>[A-Z0-9]+)>\s*\{\s*\[(?P<syms>[^\]]*)\]")
INCLUDE_RE = re.compile(r'include\s*"(?P<target>[^"]+)"')
GROUP_RE = re.compile(r'xkb_symbols\s*"(?P<name>[^"]+)"')
DEFAULT_RE = re.compile(r"^\s*default\s", re.M)

lib = ctypes.CDLL("libxkbcommon.so.0")
lib.xkb_keysym_from_name.argtypes = [ctypes.c_char_p, ctypes.c_int]
lib.xkb_keysym_from_name.restype = ctypes.c_uint32
lib.xkb_keysym_to_utf32.argtypes = [ctypes.c_uint32]
lib.xkb_keysym_to_utf32.restype = ctypes.c_uint32


def keysym_char(name: str):
    """A keysym name -> the character it produces, or None."""
    name = name.strip()
    if not name or name in {"any", "voidSymbol", "None"}:
        return None
    sym = lib.xkb_keysym_from_name(name.encode(), 0)
    if sym == 0:
        return None
    code = lib.xkb_keysym_to_utf32(sym)
    if code == 0:
        return None
    return chr(code)


def parse_group(path: Path, group: str, cache={}):
    """One xkb group's key map, with includes resolved (base first)."""
    cache_key = (path.name, group)
    if cache_key in cache:
        return cache[cache_key]
    text = "\n".join(
        line.split("//")[0] for line in path.read_text().splitlines()
    )
    groups = list(GROUP_RE.finditer(text))
    chosen = None
    for index, match in enumerate(groups):
        end = groups[index + 1].start() if index + 1 < len(groups) else len(text)
        body = text[match.end():end]
        if match.group("name") == group:
            chosen = body
            break
    if chosen is None:
        return {}
    keys = {}
    for inc in INCLUDE_RE.finditer(chosen):
        target = inc.group("target")
        if "(" in target:
            base, _, variant = target.partition("(")
            variant = variant.rstrip(")")
        else:
            base, variant = target, None
        base_path = XKB / base
        if base_path.exists():
            for code, syms in parse_group(
                base_path, variant or default_group(base_path)
            ).items():
                keys.setdefault(code, syms)
    for match in KEY_RE.finditer(chosen):
        syms = [s.strip() for s in match.group("syms").split(",")]
        # `any` means "leave this level untouched" — the overlay keeps
        # the included group's symbol at that level.
        base = keys.get(match.group("code"), [])
        merged = list(base) + ["any"] * max(0, len(syms) - len(base))
        for index, sym in enumerate(syms):
            if sym != "any":
                merged[index] = sym
        keys[match.group("code")] = merged
    cache[cache_key] = keys
    return keys


def default_group(path: Path):
    """The group marked `default` in one file."""
    text = "\n".join(
        line.split("//")[0] for line in path.read_text().splitlines()
    )
    groups = list(GROUP_RE.finditer(text))
    for index, match in enumerate(groups):
        start = text.rfind("\n", 0, match.start())
        prefix = text[start + 1:match.start()]
        if "default" in prefix:
            return match.group("name")
    return groups[0].group("name") if groups else ""


def main():
    table = {}  # produced char -> us char
    collisions = []
    for file, title in LAYOUTS:
        path = XKB / file
        keys = parse_group(path, default_group(path))
        own = 0
        for code, syms in sorted(keys.items()):
            us = US_KEYS.get(code)
            if us is None or len(us) != 2:
                continue  # LSGT and friends: no US twin
            for level, produced in enumerate((syms + ["", ""])[:2]):
                char = keysym_char(produced)
                if char is None or char.isascii():
                    continue  # ASCII passes through untouched (identity)
                if char.isspace():
                    continue
                if char in table and table[char] != us[level]:
                    collisions.append(
                        (char, file, us[level], table[char])
                    )
                    continue
                if char not in table:
                    table[char] = us[level]
                    own += 1
        print(f"// {title}: {own} keys", file=sys.stderr)
    for char, later, wanted, kept in collisions:
        print(
            f"// collision: {char!r} ({later} wanted {wanted!r},"
            f" kept {kept!r})",
            file=sys.stderr,
        )
    pairs = sorted(table.items(), key=lambda item: ord(item[0]))

    def rust_char(c):
        if c == "'":
            return "'\\''"
        if c == "\\":
            return "'\\\\'"
        return "'" + c + "'"

    for char, us in pairs:
        print(f"    ({rust_char(char)}, {rust_char(us)}),")
    print(f"// total: {len(pairs)}", file=sys.stderr)


if __name__ == "__main__":
    main()
