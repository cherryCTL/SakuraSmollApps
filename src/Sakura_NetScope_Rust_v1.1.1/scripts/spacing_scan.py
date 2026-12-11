#!/usr/bin/env python3
"""Scan the snapshot views for BLANK ROWS in the content region (between
the tabs island and the foot island) — the dashboard's convention is
continuous island surface there, so every blank line is a spacing offender
(the exception: a page whose too-small message replaced the content, and
the Details dialog page which is intentionally centered)."""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SIZES = [(118, 40), (100, 30), (80, 24), (70, 20), (64, 18), (58, 16)]

EXEMPT = {"Provider details"}  # centered dialog pages


def sections_of(text: str):
    out = {}
    current = None
    for line in text.splitlines():
        if line.startswith("══ ") and line.endswith(" ══"):
            current = line[3:-3].rsplit(" (", 1)[0]
            out[current] = []
        elif current is not None:
            out[current].append(line)
    for name in out:
        while out[name] and not out[name][-1].strip():
            out[name].pop()
    return out


def main() -> int:
    for cols, rows in SIZES:
        run = subprocess.run(
            ["cargo", "run", "-q", "-p", "sakura-netscope-tui",
             "--example", "render_snapshot", "--", str(cols), str(rows)],
            cwd=ROOT, capture_output=True, text=True,
        )
        if run.returncode != 0:
            print(f"render failed at {cols}x{rows}: {run.stderr[-300:]}")
            return 1
        for name, lines in sections_of(run.stdout).items():
            if name in EXEMPT:
                continue
            if any("Terminal too small" in line for line in lines[:3]):
                continue
            # content region: rows 3 .. len-3 (between the two islands)
            body = lines[3:len(lines) - 3] if len(lines) > 6 else []
            blanks = [i for i, line in enumerate(body) if not line.strip()]
            if blanks:
                # report contiguous blank ranges
                ranges = []
                start = prev = blanks[0]
                for b in blanks[1:]:
                    if b == prev + 1:
                        prev = b
                    else:
                        ranges.append((start, prev))
                        start = prev = b
                ranges.append((start, prev))
                rng = ", ".join(f"{a + 4}-{b + 4}" for a, b in ranges)
                print(f"{cols}x{rows} {name}: blank rows {rng}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
