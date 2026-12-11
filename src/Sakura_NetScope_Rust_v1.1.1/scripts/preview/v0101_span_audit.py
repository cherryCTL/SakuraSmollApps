#!/usr/bin/env python3
"""v0.9.101 spans audit — verify the ground band + the faster impact
straight from the dumped preview spans (the same numbers the browser
will animate)."""
import json
import re
import sys
from pathlib import Path

SPANS = json.loads(Path("/home/z/my-project/work/scripts/preview/v0101_spans.json").read_text())
STAGE_H = 776.0          # the sidebar island's midground height
BAND = 0.20 * STAGE_H    # the ground band (155.2 px)
fails = []


def num(css: str, name: str) -> float | None:
    m = re.search(re.escape(name) + r":(-?[0-9.]+)", css)
    return float(m.group(1)) if m else None


def audit(scene: str, body: str) -> dict:
    members = [s for s in SPANS[scene] if s["body"] == body]
    landings = []
    windows = []
    window_frac = []
    for s in members:
        css = s["css"]
        y = num(css, "--p10y")
        d = num(css, "--d")
        idur = num(css, "--idur")
        idelay = num(css, "--idelay")
        if y is None or d is None or idur is None:
            fails.append(f"{scene}/{body}: missing vars in {css[:80]}")
            continue
        # The held landing (the last waypoint) — the impact point.
        landings.append(y)
        windows.append(idur)
        window_frac.append(idur / d)
        # The impact must start where the fall ends — LIVE-AGE aware:
        # --idelay is the REMAINING wait (d*f - age) and --age is the
        # negative flight delay, so idelay + idur == d + (--age).
        age = num(css, "--age")
        if idelay is not None and age is not None and abs((idelay + idur) - (d + age)) > 0.02:
            fails.append(f"{scene}/{body}: window {idur:.3f}+{idelay:.3f} != duration {d:.3f} + age {age:.3f}")
    return {
        "n": len(members),
        "landing_min": min(landings) if landings else None,
        "landing_max": max(landings) if landings else None,
        "idur_min": min(windows) if windows else None,
        "idur_max": max(windows) if windows else None,
        "window_frac": (min(window_frac), max(window_frac)) if window_frac else None,
    }


rain = audit("calm_rain", "rain") | {"scene": "calm_rain"}
storm = audit("storm", "rain") | {"scene": "storm"}
snow = audit("calm_snow", "snow") | {"scene": "calm_snow"}
bliz_snow = audit("blizzard", "snow") | {"scene": "blizzard"}
bliz_rain = audit("blizzard", "rain") | {"scene": "blizzard (mixed sleet)"}

for r in (rain, storm, snow, bliz_snow, bliz_rain):
    print(f'{r["scene"]:26} n={r["n"]:3}  landing y: {r["landing_min"]:.1f}..{r["landing_max"]:.1f}'
          f'  idur: {r["idur_min"]:.3f}..{r["idur_max"]:.3f}s'
          f'  idur/d: {r["window_frac"][0]:.4f}..{r["window_frac"][1]:.4f}')

# ── The ground band: every landing inside [STAGE_H - BAND, STAGE_H - 1]
for r in (rain, storm, snow, bliz_snow, bliz_rain):
    lo, hi = STAGE_H - BAND, STAGE_H - 1.0
    if r["n"] and (r["landing_min"] < lo - 0.6 or r["landing_max"] > hi + 0.6):
        fails.append(f'{r["scene"]}: landing {r["landing_min"]:.1f}..{r["landing_max"]:.1f} escapes the ground band {lo:.1f}..{hi:.1f}')

# ── The spread: the landings must genuinely cover the band (the old
#    code hugged the bottom edge — the v0.9.100 rain landed 772..775).
for r in (rain, storm, snow, bliz_snow):
    if r["n"] and (r["landing_max"] - r["landing_min"]) < BAND * 0.55:
        fails.append(f'{r["scene"]}: the landing spread {r["landing_max"] - r["landing_min"]:.1f}px is too narrow for the {BAND:.1f}px ground')

# ── The 20% faster impact: idur/d must be exactly (1-f) for the new
#    fractions — rain 1/6 = 0.16667 (was 0.2), snow 4/49 = 0.08163 (was 0.1).
for r in (rain, storm, bliz_rain):
    if r["n"] and not (0.1660 <= r["window_frac"][0] and r["window_frac"][1] <= 0.1673):
        fails.append(f'{r["scene"]}: rain window fraction {r["window_frac"]} != 1/6 (0.16667)')
for r in (snow, bliz_snow):
    if r["n"] and not (0.0810 <= r["window_frac"][0] and r["window_frac"][1] <= 0.0822):
        fails.append(f'{r["scene"]}: snow window fraction {r["window_frac"]} != 4/49 (0.08163)')

# ── The fall keeps its speed: d * f (the fall) stays inside the
#    v0.9.100 rain window (0.16 × 8.5..15 s = 1.36..2.4 s) for calm rain.
if rain["n"]:
    for s in [s for s in SPANS["calm_rain"] if s["body"] == "rain"]:
        d = num(s["css"], "--d")
        fall = d * (5.0 / 6.0)
        if not (1.35 <= fall <= 2.41):
            fails.append(f"calm_rain: fall {fall:.2f}s escapes the v0.9.100 fall window")

if fails:
    print("\nFAILURES:")
    for f in fails:
        print(" -", f)
    sys.exit(1)
print("\nALL SPAN CHECKS PASS — the ground band holds and both impacts run exactly 20% faster.")
