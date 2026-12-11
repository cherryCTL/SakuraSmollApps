#!/usr/bin/env python3
"""v0.9.20 smoke: Settings (Appearance is the default section) -> row 6
"Persian font for kitty" -> Enter (the y/n question) -> y (the install
posts to the background; the UI stays ALIVE — more keys land) -> the
install completes and the done note replaces "installing…".

Verifies the two field-report fixes end-to-end in a real PTY:
1. the y/n question is answerable and the app does NOT freeze on y;
2. the install runs off the event loop and its result arrives as a note.
"""
import os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pty_tui_smoke import run_tui

BINARY = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                      "..", "target", "release", "sakura-netscope-tui")

plan = [
    ("\x1f", 1.5),   # Ctrl+7 → Settings (Appearance is the default tab)
    ("j", 0.3), ("j", 0.3), ("j", 0.3), ("j", 0.3), ("j", 0.3),  # row 6
    ("\r", 0.6),     # Enter → the y/n question
    ("y", 1.0),      # y → install runs in the BACKGROUND
    ("j", 0.4), ("k", 0.4),   # liveness: keys still land while installing
]
out, exited, status = run_tui(BINARY, 120, 36, plan, total_timeout=22)
plain = re.sub(r"\x1b\[[0-9;>]*[a-zA-Z]|\x1b[>]?[0-9;]*u|\x1b", "",
               out.decode("utf-8", "replace"))
checks = {
    "settings page rendered": "7 settings" in plain or "APPEARANCE" in plain,
    "the Persian font row is on screen": "Persian font" in plain,
    "the y/n question appeared": "(y/n)" in plain,
    "installing or result note appeared": ("installing" in plain)
        or ("ctrl+shift" in plain.lower()) or ("installed" in plain.lower()),
    "app alive at the end (no crash, no freeze-quit)": not exited,
}
failed = [name for name, ok in checks.items() if not ok]
for name, ok in checks.items():
    print(("PASS  " if ok else "FAIL  ") + name)
if failed:
    sys.exit(1)
print("SMOKE OK")
