#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# PLATFORM: UNIX-only (Linux, macOS, BSD). Optimal for Unix-like
#   systems only; not for Windows cmd.exe or PowerShell (use WSL or
#   Git Bash on Windows).
#
# ─────────────────────────────────────────────────────────────────────────────
# cosmostrix Visual Preset Switcher — Preset Battle Round 2
#
# Switches the visual preset package across src/central_control_rains
# (mod.rs, atmosphere.rs, parallax.rs) between the round-2 preset tables,
# so each can be A/B tested on a real terminal. The 2026-08-23 owner
# verdict crowned Deep Focus; docs/VISUAL_IDENTITY.md is the single
# source of truth for the current identity and cinema-noir is the
# documented revert seat.
#
# USAGE:
#   ./scripts/depth/apply-visual-preset.sh <preset>   # apply a preset
#   ./scripts/depth/apply-visual-preset.sh show       # detect the active preset
#   ./scripts/depth/apply-visual-preset.sh list       # list available presets
#
# After applying, rebuild for the change to take effect:
#   ./scripts/build.sh release   (named-alias dispatch: cargo pro-linux-amd64-v3-musl on AVX2 hosts)
#
# The script patches ONLY the 16 switchable battle parameters (the preset
# identity package). The 17th battle constant, PHOSPHOR_DECAY_RATE, went
# calibration-derived (phosphor_calibration.rs) after the battle and is
# no longer preset-switchable, so it left the tables. The Option F
# inherited values (speed / length / density / selfbloom / monolith
# layers) are identical in every preset and are never touched.
#
# Preset definitions and design rationale:
#   docs/research/PRESET_BATTLE_2.md
# Current visual identity (single source of truth):
#   docs/VISUAL_IDENTITY.md
# ─────────────────────────────────────────────────────────────────────────────
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CR_BASE="${REPO_ROOT}/src/central_control_rains"

# The battle constants were relocated by the atmosphere and parallax
# extractions; each preset constant now lives in exactly one of these
# three files (see CONST_HOME in the embedded reader below).
for f in mod.rs atmosphere.rs parallax.rs; do
	if [ ! -f "${CR_BASE}/${f}" ]; then
		echo "ERROR: ${CR_BASE}/${f} not found" >&2
		exit 1
	fi
done

python3 - "$CR_BASE" "$@" <<'PYTHON_SCRIPT'
import re
import sys
from pathlib import Path

# ── Preset table (17 battle parameters per preset) ─────────────────────────
# Values are formatted exactly as they appear in the source file.

PRESETS = {
    # Reigning champion (battle 1, 2026-08-17) — the current shipped default.
    "cinema-noir": {
        "EDGE_FADE_TOP_MIN": "0.45",
        "EDGE_FADE_BOTTOM_MIN": "0.65",
        "EDGE_FADE_BOTTOM_ROWS": "10",
        "EDGE_FADE_BOTTOM_LIP": "0.80",
        "VIGNETTE_INTENSITY": "0.20",
        "VIGNETTE_INNER_RADIUS": "0.7",
        "CRT_VIGNETTE_EDGE_FACTOR": "0.85",
        "RAIN_SHADOW_PCT": "0.15",
        "RAIN_SHADOW_FLOOR": "0.55",
        "PARALLAX_BRIGHTNESS_MULT": "[0.52, 0.80, 1.10]",
        "PARALLAX_SATURATION_MULT": "[0.50, 0.84, 1.12]",
        "PARALLAX_HEAD_BLOOM_MULT": "[0.48, 0.74, 1.30]",
        "PARALLAX_CONTRAST_REDUCTION": "[0.50, 0.18, 0.0]",
        "PHOSPHOR_LAYER_DECAY_MULT": "[2.0, 1.2, 0.6]",
        "PHOSPHOR_BOTTOM_DECAY_MULT": "2.0",
        "HEAD_BLOOM_INTENSITY": "0.40",
    },
    # Challenger 1 — endurance refinement of the noir narrative.
    "deep-focus": {
        "EDGE_FADE_TOP_MIN": "0.48",
        "EDGE_FADE_BOTTOM_MIN": "0.68",
        "EDGE_FADE_BOTTOM_ROWS": "12",
        "EDGE_FADE_BOTTOM_LIP": "0.82",
        "VIGNETTE_INTENSITY": "0.14",
        "VIGNETTE_INNER_RADIUS": "0.75",
        "CRT_VIGNETTE_EDGE_FACTOR": "0.87",
        "RAIN_SHADOW_PCT": "0.13",
        "RAIN_SHADOW_FLOOR": "0.58",
        "PARALLAX_BRIGHTNESS_MULT": "[0.56, 0.82, 1.08]",
        "PARALLAX_SATURATION_MULT": "[0.52, 0.84, 1.10]",
        "PARALLAX_HEAD_BLOOM_MULT": "[0.48, 0.74, 1.24]",
        "PARALLAX_CONTRAST_REDUCTION": "[0.50, 0.18, 0.0]",
        "PHOSPHOR_LAYER_DECAY_MULT": "[1.9, 1.15, 0.65]",
        "PHOSPHOR_BOTTOM_DECAY_MULT": "1.8",
        "HEAD_BLOOM_INTENSITY": "0.36",
    },
    # Challenger 2 — 35mm film-stock authenticity.
    "celluloid": {
        "EDGE_FADE_TOP_MIN": "0.42",
        "EDGE_FADE_BOTTOM_MIN": "0.62",
        "EDGE_FADE_BOTTOM_ROWS": "14",
        "EDGE_FADE_BOTTOM_LIP": "0.78",
        "VIGNETTE_INTENSITY": "0.24",
        "VIGNETTE_INNER_RADIUS": "0.66",
        "CRT_VIGNETTE_EDGE_FACTOR": "0.83",
        "RAIN_SHADOW_PCT": "0.17",
        "RAIN_SHADOW_FLOOR": "0.52",
        "PARALLAX_BRIGHTNESS_MULT": "[0.46, 0.78, 1.06]",
        "PARALLAX_SATURATION_MULT": "[0.44, 0.80, 1.06]",
        "PARALLAX_HEAD_BLOOM_MULT": "[0.44, 0.70, 1.22]",
        "PARALLAX_CONTRAST_REDUCTION": "[0.58, 0.22, 0.04]",
        "PHOSPHOR_LAYER_DECAY_MULT": "[2.2, 1.3, 0.55]",
        "PHOSPHOR_BOTTOM_DECAY_MULT": "2.4",
        "HEAD_BLOOM_INTENSITY": "0.34",
    },
    # Challenger 3 — luminous comfort for bright rooms and dark-adverse panels.
    "late-broadcast": {
        "EDGE_FADE_TOP_MIN": "0.55",
        "EDGE_FADE_BOTTOM_MIN": "0.72",
        "EDGE_FADE_BOTTOM_ROWS": "8",
        "EDGE_FADE_BOTTOM_LIP": "0.84",
        "VIGNETTE_INTENSITY": "0.10",
        "VIGNETTE_INNER_RADIUS": "0.8",
        "CRT_VIGNETTE_EDGE_FACTOR": "0.91",
        "RAIN_SHADOW_PCT": "0.10",
        "RAIN_SHADOW_FLOOR": "0.65",
        "PARALLAX_BRIGHTNESS_MULT": "[0.60, 0.84, 1.12]",
        "PARALLAX_SATURATION_MULT": "[0.56, 0.86, 1.14]",
        "PARALLAX_HEAD_BLOOM_MULT": "[0.52, 0.76, 1.28]",
        "PARALLAX_CONTRAST_REDUCTION": "[0.42, 0.14, 0.0]",
        "PHOSPHOR_LAYER_DECAY_MULT": "[1.8, 1.1, 0.55]",
        "PHOSPHOR_BOTTOM_DECAY_MULT": "1.7",
        "HEAD_BLOOM_INTENSITY": "0.42",
    },
}

PRESET_LABELS = {
    "cinema-noir": "Cinema Noir (round-2 incumbent, the revert seat)",
    "deep-focus": "Deep Focus (round-2 champion, the current identity)",
    "celluloid": "Celluloid (challenger 2 - film stock)",
    "late-broadcast": "Late Broadcast (challenger 3 - luminous)",
}


# Where each battle constant lives since the atmosphere and parallax
# extractions (mod.rs keeps the frame-treatment and bloom constants).
CONST_HOME = {
    "EDGE_FADE_TOP_MIN": "mod.rs",
    "EDGE_FADE_BOTTOM_MIN": "mod.rs",
    "EDGE_FADE_BOTTOM_ROWS": "mod.rs",
    "EDGE_FADE_BOTTOM_LIP": "mod.rs",
    "HEAD_BLOOM_INTENSITY": "mod.rs",
    "VIGNETTE_INTENSITY": "atmosphere.rs",
    "VIGNETTE_INNER_RADIUS": "atmosphere.rs",
    "CRT_VIGNETTE_EDGE_FACTOR": "atmosphere.rs",
    "RAIN_SHADOW_PCT": "atmosphere.rs",
    "RAIN_SHADOW_FLOOR": "atmosphere.rs",
    "PARALLAX_BRIGHTNESS_MULT": "parallax.rs",
    "PARALLAX_SATURATION_MULT": "parallax.rs",
    "PARALLAX_HEAD_BLOOM_MULT": "parallax.rs",
    "PARALLAX_CONTRAST_REDUCTION": "parallax.rs",
    "PHOSPHOR_LAYER_DECAY_MULT": "parallax.rs",
    "PHOSPHOR_BOTTOM_DECAY_MULT": "parallax.rs",
}


def const_pattern(name):
    return re.compile(
        r"^pub\(crate\) const " + name + r": [^=]+ = ([^;]+);$", re.MULTILINE
    )


def read_values(texts):
    """Extract the current value of every battle constant from its home file."""
    values = {}
    for name in next(iter(PRESETS.values())):
        m = const_pattern(name).search(texts[CONST_HOME[name]])
        if m is None:
            home = CONST_HOME[name]
            sys.exit(f"ERROR: constant {name} not found in {home} — aborting")
        values[name] = m.group(1).strip()
    return values


def main():
    base = Path(sys.argv[1])
    cmd = sys.argv[2] if len(sys.argv) > 2 else "show"

    if cmd == "list":
        for key, label in PRESET_LABELS.items():
            print(f"  {key:16} {label}")
        return

    texts = {name: (base / name).read_text() for name in set(CONST_HOME.values())}
    originals = dict(texts)
    current = read_values(texts)

    if cmd == "show":
        matches = [
            name
            for name, table in PRESETS.items()
            if all(current[k] == v for k, v in table.items())
        ]
        if len(matches) == 1:
            print(f"Active preset: {matches[0]} — {PRESET_LABELS[matches[0]]}")
        elif not matches:
            print("Active preset: CUSTOM (no preset table matches all 16 values)")
        else:
            print(f"Active preset: ambiguous ({', '.join(matches)})")
        print()
        print("Current battle values:")
        for k, v in current.items():
            print(f"  {k:32} = {v}")
        return

    if cmd not in PRESETS:
        sys.exit(
            f"ERROR: unknown preset '{cmd}'. Available: "
            + ", ".join(PRESETS) + " (or 'show' / 'list')"
        )

    table = PRESETS[cmd]
    changed = []
    for name, value in table.items():
        if current[name] == value:
            continue
        home = CONST_HOME[name]
        pattern = re.compile(
            r"^(pub\(crate\) const " + name + r": [^=]+ = )[^;]+;$", re.MULTILINE
        )
        matches = pattern.findall(texts[home])
        if len(matches) != 1:
            sys.exit(
                f"ERROR: expected exactly 1 definition of {name} in {home}, found "
                f"{len(matches)} — aborting without writing"
            )
        texts[home] = pattern.sub(
            lambda m: m.group(1) + value + ";", texts[home], count=1
        )
        changed.append((name, current[name], value))

    if not changed:
        print(f"Preset '{cmd}' is already active — nothing to do.")
        return

    for name, patched in texts.items():
        if patched != originals[name]:
            (base / name).write_text(patched)
    print(f"Applied preset: {cmd} — {PRESET_LABELS[cmd]}")
    print()
    print("Changed constants:")
    for name, old, new in changed:
        print(f"  {name:32} {old}  ->  {new}")
    print()
    print("Rebuild to see it:  ./scripts/build.sh release")
    print("Revert to identity: ./scripts/depth/apply-visual-preset.sh deep-focus")


main()


PYTHON_SCRIPT
