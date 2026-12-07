<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# What the repository proves about the master's production

This seat records the conversion facts that are mechanically
verifiable from the repository's own bytes - and states, just as
clearly, what is not verifiable from here. The evidence system's
honesty depends on that line being exact.

## The verified lineage

Four distinct visual states exist in the master's history, each
pinned by its git blob identity (a blob SHA is computed from the raw
bytes alone, so matching SHAs are byte identity, not a naming
convention):

| State | Bytes | Blob SHA | Entered at |
|---|---|---|---|
| The raw pick | 1,793,227 | `d2ca8bada3d5ea61bf33f84d43b5ce99c90fefa8` | `47ca858` |
| The rounded refresh | 1,255,879 | `5ab3f11805a64981f7fb4899d44e9ae4e3b13835` | `68a9ed9` |
| The 2026-10-27 update | 1,577,518 | `3af8956b3c3366717e10db9d7b26cb80bc5c95f4` | `70f03b9` |
| The selected master | 1,288,029 | `5c6404b35e56dc1775b0227dd29dcccac324d003` | `5b2d97c` |

All four states are 1254x1254 PNGs, and all four carry the same
corner signature: a small transparent fraction concentrated at the
corners (about 0.243 percent of the canvas for the three later
states). The archived rounded state and the selected master's corner
geometry agree with the house rounding recipe below to within
antialiasing tolerance: a hard-edged 1254x1254 mask sweep fits the
master's alpha best at radius 66, differing on 48 of 1,572,516 alpha
pixels (0.003 percent) - the residue an antialiased render leaves
against a hard-edged probe, and consistent with the documented
radius-68 recipe.

## What is not claimed

The master's RGB content does not match any prior state in the
repository: it is not a rounding, re-composition, or re-render of a
tracked image. It is the owner's upgraded artwork that entered at
commit `5b2d97c`, produced in the owner's design environment from
inputs this repository does not hold. The full production chain of
that upgrade lives in the owner's records; this directory pins the
approved result, not a reconstruction of it.

Byte-identity across ImageMagick or encoder versions is likewise
deliberately not claimed - encoder metadata can differ between
builds. The evidence system does not need it: the master's integrity
is carried by the three hash lanes in `manifests/`, which pin the
approved bytes themselves, not a re-rendering of them.

## The house recipe

The toolkit recipe the repository documents for the identity family
(`assets/tools.md`, the rounding command used across the asset
estate):

```sh
magick input.png \
  \( -size 1254x1254 xc:none -fill white \
     -draw 'roundrectangle 0,0 1253,1253 68,68' \) \
  -alpha off -compose CopyOpacity -composite \
  output.png
```

- Parameters: a 1254x1254 canvas, a white rounded rectangle spanning
  the full canvas with a 68-pixel corner radius, composed as the
  alpha mask (`CopyOpacity`) - the corners become transparent, every
  interior pixel keeps its original color.
- Role here: the recipe documents the corner treatment the identity
  family shares. It is not claimed as the full production chain of
  the selected master (see above).

The master is the owner-approved artwork, pinned byte-for-byte under
three hash lanes - one master, one identity, no reinterpretations.

<!-- COSMOSTRIX-DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — the project ships 80+ .md files and
  perfect sync is a known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`) is the single source of truth.
  Always cross-check against the actual `.rs` files before relying on
  any specific number (test count, LOC, FPS, ms timeout), file path,
  function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->
