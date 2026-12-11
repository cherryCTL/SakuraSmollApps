#!/usr/bin/env python3
"""v0.9.17 traffic-screen smoke: navigate to Traffic Watch, toggle the
usage measurement, use the search bar, verify the render and a clean exit."""
import sys, time

sys.path.insert(0, "scripts")
from pty_tui_smoke import run_tui

binary = sys.argv[1] if len(sys.argv) > 1 else "target/debug/sakura-netscope-tui"

# Ctrl+5 opens Traffic Watch (registry order: dashboard, configs, mirrors,
# speedtest, traffic). Then: wait for data, m (measure on), 3s, m (off),
# / (search focus), type "ss", Enter, q (quit).
keys = [
    ("\x15", 2.5),   # Ctrl+U? no — Ctrl+5 is not a standard chord; use the sidebar
]
# Ctrl+digit: terminals send ^5 as Ctrl+E? Actually Ctrl+5 sends 0x1d? The
# TUI decodes CtrlDigit — crossterm maps the terminal byte. Simplest robust
# path: 't' is not a shortcut; use the registry chord 0x1d ("Ctrl+5").
plan = [
    ("\x1d", 2.5),   # Ctrl+5 → Traffic Watch
    ("m", 3.5),      # start measuring (3.5s of sampling)
    ("m", 1.0),      # stop + commit
    ("/", 0.4),      # focus the search bar
    ("s", 0.2),
    ("s", 0.6),      # type the query
    ("\r", 0.5),     # blur the search bar
    ("q", 1.0),      # leave the screen / quit
]
out, exited, status = run_tui(binary, 118, 40, plan, 30)
text = out.decode("utf-8", "replace")

checks = {
    "EXITED": exited,
    "STATUS": status,
    "NO_PANIC": "panicked" not in text,
    "TRAFFIC_SCREEN": ("Connection" in text) or ("اتصال" in text),
    "SEARCH_ROW": ("search:" in text) or ("جستجو" in text),
    "USAGE_SEEN": ("USAGE" in text) or ("مصرف" in text),
    "RESTORED_ALT_SCREEN": "\x1b[?1049l" in text,
}
for key, value in checks.items():
    print(f"{key}: {value}")
print("OUTPUT_BYTES:", len(out))
ok = exited and checks["NO_PANIC"] and checks["TRAFFIC_SCREEN"] and checks["SEARCH_ROW"]
sys.exit(0 if ok else 1)
