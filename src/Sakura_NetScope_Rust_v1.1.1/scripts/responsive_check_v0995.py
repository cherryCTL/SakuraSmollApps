#!/usr/bin/env python3
"""v0.9.95 responsive sweep — render EVERY snapshot view at six terminal
sizes and validate the sandwich invariants:

* the frame fills EXACTLY the terminal height (a section carries `rows`
  display lines — the tabs island opens it, the foot island closes it);
* no row overflows the width;
* the page is never blank;
* the required anchors survive at every size (the tabs map, the foot
  island, and each view's own island titles);
* v0.9.92: NO blank rows in the content region — the islands own every
  row between the two shortcut islands (the dashboard's own fill
  convention, «شبیه به dash بشن فاصله ی بین جزیره ها»).

Runs the crate's own `render_snapshot` example (plain text, no escape
sequences). Usage:

    python3 scripts/responsive_check_v0995.py
"""

# v0.9.95: the sweep grew to the example's full 25 views — the v0.9.93
# lifecycle pages (Setup, Install, Uninstall), the SSH Advanced menu and
# the Configs · fetching state joined the anchored set, and those pages'
# islands now STRETCH to close the frame (the v0.9.92 edge-to-edge rule
# finally reaches them — the raw blank slack above the foot island is
# gone).

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SIZES = [(118, 40), (100, 30), (80, 24), (70, 20), (64, 18), (58, 16)]

# Every view must keep its own anchors at ANY size (the too-small page
# shows the plain message instead). v0.9.92: the Traffic table's title IS
# the counts line (the plain `traffic` word retired), the `/` search page
# joined the views, and the Speed Test page rides the sweep too.
ANCHORS = {
    "Dashboard": ["Network environment"],
    "Settings": ["Settings"],
    "Settings · Manage items": ["Manage items"],
    "Settings · NetScope proxy": ["NetScope proxy"],
    "Provider details": ["Provider details"],
    "Glossary": ["Reading the screen"],
    "About": ["Sakura NetScope"],
    "Find": ["Find", "Results"],
    "Diagnostics": ["TOOLS"],
    "Configs": ["TOOLS", "Progress"],
    "Configs · busy": ["Progress"],
    "Configs · Passwords": ["NPV passphrases"],
    "Speed Test": ["Results"],
    "SSH": ["SSH"],
    "System Mirrors": ["Current mirrors"],
    "Traffic": ["ALL ·", "Prefixes"],
    "Traffic · applied prefix": ["ALL ·"],
    "Traffic · detail page": ["Connection details"],
    "Traffic · search page": ["connections"],
    "Traffic · preset editor": ["Prefixes"],
    # v0.9.95: the v0.9.93 pages join the anchored sweep (they rendered
    # in the example but were never counted or anchored before). The
    # Install page anchors on its title alone — its checkbox family IS
    # the page, and on the shortest terminals the pair may still give
    # ground to it. The Setup gate's pair never gives ground (the
    # requirement columns shrink first), so `Live` anchors it.
    "Configs · fetching": ["Progress"],
    "SSH · Advanced": ["Advanced settings", "EFFECTIVE SSH SECURITY SETTINGS"],
    "Setup": ["Setup", "Live"],
    "Install": ["Install"],
    "Uninstall": ["Removable items"],
}

# Centered dialog pages may legitimately pad around the card.
EXEMPT_FROM_FILL = {"Provider details"}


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
            if too_small:
                # The page's own minimum — the actionable message is the
                # whole page; nothing else may be asserted here.
                if not any(line.strip() for line in lines):
                    failures.append(f"{label}: the too-small page is blank")
                continue
            if len(lines) != rows:
                failures.append(f"{label}: {len(lines)} lines (want {rows})")
            for line in lines:
                if len(line) > cols:
                    failures.append(f"{label}: row overflows ({len(line)}): {line!r}")
                    break
            if not any(line.strip() for line in lines):
                failures.append(f"{label}: the page is blank")
                continue
            # The sandwich: the tabs island opens, the foot island
            # closes (its title sits in the LAST three rows).
            if "tabs" not in lines[0]:
                failures.append(f"{label}: the tabs island does not open the frame")
            if not any("tab shortcuts" in line for line in lines[-3:]):
                failures.append(f"{label}: the foot island does not close the frame")
            # v0.9.92: the content region is continuous island surface —
            # no blank row between the two shortcut islands.
            if name not in EXEMPT_FROM_FILL:
                body = lines[3:len(lines) - 3] if len(lines) > 6 else []
                if any(not line.strip() for line in body):
                    failures.append(f"{label}: a blank row splits the islands")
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
