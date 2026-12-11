#!/usr/bin/env python3
"""v0.9.91 responsive sweep — render EVERY snapshot view at six terminal
sizes and validate the sandwich invariants:

* the frame fills EXACTLY the terminal height (a section carries `rows`
  display lines — the tabs island opens it, the foot island closes it);
* no row overflows the width;
* the page is never blank;
* the required anchors survive at every size (the tabs map, the foot
  island, and each view's own island titles).

Runs the crate's own `render_snapshot` example (plain text, no escape
sequences). Usage:

    python3 scripts/responsive_check_v0991.py
"""

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SIZES = [(118, 40), (100, 30), (80, 24), (70, 20), (64, 18), (58, 16)]

# Every view must keep its own anchors at ANY size (the too-small page
# shows the plain message instead).
ANCHORS = {
    "Dashboard": ["Network environment"],
    "Settings": ["Settings"],
    "Settings · Manage items": ["Manage items"],
    "Settings · NetScope proxy": ["NetScope proxy"],
    "Provider details": ["Provider details"],
    "Glossary": ["Reading the screen"],
    "About": ["Sakura NetScope"],
    "Find": ["find"],
    "Diagnostics": ["TOOLS"],
    "Configs": ["TOOLS"],
    "Configs · busy": ["Progress"],
    "Configs · Passwords": ["NPV passphrases"],
    "SSH": ["SSH"],
    "System Mirrors": ["Current mirrors"],
    "Traffic": ["traffic"],
    "Traffic · applied prefix": ["traffic"],
    "Traffic · detail page": ["Connection details"],
    "Traffic · preset editor": ["traffic"],
}


def sections_of(text: str):
    """Split the snapshot into `{view: [lines]}` on the `══ name ══` headers
    (the example's trailing blank separator line is stripped)."""
    out = {}
    current = None
    for line in text.splitlines():
        if line.startswith("══ ") and line.endswith(" ══"):
            # "══ Dashboard (118x40) ══" -> "Dashboard"
            current = line[3:-3].rsplit(" (", 1)[0]
            out[current] = []
        elif current is not None:
            out[current].append(line)
    for name in out:
        while out[name] and not out[name][-1].strip():
            out[name].pop()
    return out


def main() -> int:
    failures = []
    for cols, rows in SIZES:
        run = subprocess.run(
            [
                "cargo",
                "run",
                "-q",
                "-p",
                "sakura-netscope-tui",
                "--example",
                "render_snapshot",
                "--",
                str(cols),
                str(rows),
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        if run.returncode != 0:
            print(f"render failed at {cols}x{rows}: {run.stderr[-400:]}")
            return 1
        views = sections_of(run.stdout)
        if len(views) != len(ANCHORS):
            failures.append(
                f"{cols}x{rows}: expected {len(ANCHORS)} views, saw {len(views)}"
            )
        for name, lines in views.items():
            label = f"{cols}x{rows} {name}"
            too_small = any("Terminal too small" in line for line in lines[:3])
            if len(lines) != rows:
                failures.append(f"{label}: {len(lines)} lines (want {rows})")
            for line in lines:
                if len(line) > cols:
                    failures.append(f"{label}: row overflows ({len(line)}): {line!r}")
                    break
            if not any(line.strip() for line in lines):
                failures.append(f"{label}: the page is blank")
                continue
            if too_small:
                continue
            # The sandwich: the tabs island opens, the foot island
            # closes (its title sits in the LAST three rows).
            if "tabs" not in lines[0]:
                failures.append(f"{label}: the tabs island does not open the frame")
            if not any("tab shortcuts" in line for line in lines[-3:]):
                failures.append(f"{label}: the foot island does not close the frame")
            for anchor in ANCHORS.get(name, []):
                if not any(anchor in line for line in lines):
                    failures.append(f"{label}: anchor {anchor!r} missing")
    if failures:
        for failure in failures:
            print(f"FAIL {failure}")
        return 1
    print(f"PASS — {len(ANCHORS)} views x {len(SIZES)} sizes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
