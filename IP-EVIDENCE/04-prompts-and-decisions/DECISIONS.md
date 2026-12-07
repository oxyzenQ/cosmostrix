<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# The decision log

The identity's decision chain, in order, each pinned to its commit.
The prompts and conversations that produced these decisions live with
the owner's records; the commits below are the repository-side
expression of each decision.

1. **Select the candidate** (commit `47ca858`, 2026-06-04): the
   owner's raw artwork pick enters the repository as
   `assets/cosmostrix-logo.png`.
2. **Refine the candidate** (commit `68a9ed9`, 2026-06-05): the
   rounded refresh becomes the active identity and survives,
   byte-identical, across three later commits.
3. **Name the master file** (commit `78f79ec`, 2026-10-27): the
   active logo is renamed to
   `assets/cosmostrix-original-logo-2026.png` with no byte change.
4. **Update and archive** (commit `70f03b9`, 2026-10-27): a new
   state becomes the active logo and the superseded state is
   archived as `assets/cosmostrix-original-logo-2026-old.png`
   instead of deleted.
5. **Approve the master** (commit `5b2d97c`, 2026-11-01): the
   upgraded artwork becomes the official master. The archived state
   retires; the `70f03b9` state was superseded before any archive
   caught it and survives only in git history.
6. **Pin the estate** (commits `c1e637e` through `6f4b578`,
   2026-11-01 to 2026-11-23): every asset carries a recorded BLAKE3
   digest, and the D5 GPG trust anchors join the signed set.
7. **Freeze the identity** (this commit, 2026-11-30): the master is
   declared permanent under the asset-governance standard; the
   evidence system (this directory), the triple-hash manifests, and
   the enforcement gate are installed; the freeze becomes a rule the
   build enforces, not a sentence in a document.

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
