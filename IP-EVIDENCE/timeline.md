<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# The master identity timeline

Every row carries its commit pin, so each fact is checkable against
the repository history instead of this page. Byte counts and blob
identity for the archived states were re-derived from the pinned
commits when this system was assembled, not copied from prose.

| Date | Commit | Event |
|---|---|---|
| 2026-06-04 | `47ca858` | The raw artwork pick enters the repository as `assets/cosmostrix-logo.png` (1,793,227 bytes, 1254x1254). |
| 2026-06-05 | `68a9ed9` | The rounded refresh (1,255,879 bytes) becomes the active logo. Its bytes stay identical through `9e78988`, the mode-only `b53f77b`, and the rename below. |
| 2026-10-27 | `78f79ec` | The active logo is renamed to `assets/cosmostrix-original-logo-2026.png`; the bytes do not change. |
| 2026-10-27 | `70f03b9` | The logo is updated (1,577,518 bytes); the rounded state retires into `assets/cosmostrix-original-logo-2026-old.png`. |
| 2026-11-01 | `5b2d97c` | The official master is finalized: the upgraded artwork (1,288,029 bytes) becomes the active master. The `70f03b9` state was superseded without an archive copy and survived only in git history - this evidence system recovered it from its pinned commit. |
| 2026-11-01 | `c1e637e` | The asset signature registry pins every asset png under BLAKE3; the webp and gpg trust anchors follow in `95be797`, `6117354`, `058b112`, and `6d71e6c`/`6f4b578`. |
| 2026-11-30 | this commit | The asset-governance standard is adopted for this project (`docs/MASTER-ASSET-GOVERNANCE.md`): the master is frozen for the project's lifetime, the evidence system is built from git-pinned bytes, the superseded state retires out of the active asset directory, and the triple-hash manifests go under gate enforcement. |

From this commit forward, the master identity is immutable by rule
and by gate: any edit to the selected master, its active copy, or any
evidence byte turns the gate red before it can reach `main`.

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
