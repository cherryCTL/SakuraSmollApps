#!/usr/bin/env python3
"""v0.9.93 verification captures: render the TUI snapshot views and paint
each key page as a PNG (the terminal frontend's own visual review).

Usage: python3 scripts/preview/v0993_shots.py
"""

import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

WORK = Path(__file__).resolve().parents[2]
OUT_DIR = Path("/home/z/my-project/download")
COLS, ROWS = 118, 36

FONT_CANDIDATES = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
]


def load_font(size: int) -> ImageFont.FreeTypeFont:
    for candidate in FONT_CANDIDATES:
        if Path(candidate).exists():
            return ImageFont.truetype(candidate, size)
    raise SystemExit("no monospace font found")


def snapshot_text() -> str:
    result = subprocess.run(
        [
            "cargo", "run", "-q", "-p", "sakura-netscope-tui",
            "--example", "render_snapshot", "--", str(COLS), str(ROWS),
        ],
        cwd=WORK, capture_output=True, text=True, check=True,
    )
    return result.stdout


def view_chunk(text: str, title: str) -> str:
    header = f"══ {title} ({COLS}x{ROWS}) ══"
    start = text.find(header)
    if start < 0:
        raise SystemExit(f"view not found: {title}")
    end = text.find("\n══ ", start + 5)
    return text[start:end if end > 0 else len(text)]


def paint(chunk: str, out_name: str) -> None:
    font = load_font(15)
    ascent, descent = font.getmetrics()
    cell_w = font.getbbox("M")[2] - font.getbbox("M")[0]
    line_h = ascent + descent
    lines = chunk.splitlines()
    width = cell_w * max(len(line) for line in lines) + 24
    height = line_h * len(lines) + 24
    image = Image.new("RGB", (width, height), (18, 14, 24))
    draw = ImageDraw.Draw(image)
    for index, line in enumerate(lines):
        draw.text((12, 12 + index * line_h), line, font=font, fill=(238, 230, 244))
    OUT_DIR.joinpath(out_name).write_bytes(b"")
    image.save(OUT_DIR / out_name)
    print(f"painted {out_name} ({width}x{height})")


def main() -> None:
    text = snapshot_text()
    shots = [
        ("Setup", "sakura_v0993_setup_page.png"),
        ("Install", "sakura_v0993_install_page.png"),
        ("Uninstall", "sakura_v0993_uninstall_page.png"),
        ("SSH · Advanced", "sakura_v0993_ssh_advanced.png"),
        ("Configs · fetching", "sakura_v0993_stats_two_rows.png"),
        ("Settings", "sakura_v0993_settings_three_tabs.png"),
        ("Configs · busy", "sakura_v0993_scan_outcome.png"),
    ]
    for title, name in shots:
        paint(view_chunk(text, title), name)


if __name__ == "__main__":
    main()
