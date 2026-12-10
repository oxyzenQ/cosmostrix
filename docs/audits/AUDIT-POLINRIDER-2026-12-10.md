<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# AUDIT-POLINRIDER-2026-12-10

Boring and Serious tone. No hallucinations. Every PASS below was
executed mechanically against the repository at commit f4ac52d
(main, post night-independent-1 merge).

## Task 1: File system anomaly scan

| Probe | Verdict | Evidence |
|-------|---------|----------|
| Python loader scan (`ethereum`, `eth_`, `web3`, `helloipbot`, `os.system`, `subprocess`+node/deno/bun) | **PASS** | No tracked `.py` file carries any loader marker. The tracked Python surface is the gate corpus (docs-audit, stale-hunt, language/emoji audits, axp1znq probe/refresh/resolve, supplychain-verdict, depthbore) - all repo-native tooling, no network fetches, no subprocess-to-runtime calls. |
| Padded-line scan (>500 chars, the vite.config.js space-padding smuggle) | **PASS** | Zero padded lines. The three long lines found were each individually inspected and are benign: `scripts/ci/wait-for-ci.sh:143` is the `INFRA_SIGNATURES` single-quoted regex of curl error codes; `scripts/gate-keepers.sh:815/838` are decorative census banner comments (27 unique characters, box-drawing repetition); `benchmark/bench-labs/*.json` are valid single-line machine-generated benchmark documents. |
| `.vscode/tasks.json` folderOpen autorun | **PASS** | No tracked `.vscode/tasks.json` exists. |
| `package.json` / `conftest.py` hooks | **PASS** | No `package.json` (no JavaScript surface at all), no `conftest.py`, no `vite.config.*`. |
| Git-URL dependencies in Cargo.toml | **PASS** | Zero `git = "..."` dependency entries; every dependency resolves from crates.io with the committed `Cargo.lock`. |
| serde family independence (night-independent-5) | **PASS** | `serde`, `serde_core`, `serde_derive`, `serde_json` absent from both `Cargo.toml` and `Cargo.lock`. `deny.toml` bans the family name-wide; the JSON lane is hand-written in `src/bench/bench_json.rs`. |

## Task 2: Git forensics and branch protection

- Main history: linear, monotonic timestamps (f4ac52d 2026-12-11 -> a8da3d3 2026-12-08 -> weekly bot commits -> owner commits), no interleaved rewrites visible in the 50-commit window. The clone is shallow (depth 1-50): deep pre-history rewrite forensics are out of scope of this seat; the release verification chain (per-release GPG signature + BLAKE3/SHA-512/SHAKE256 manifests, `docs/VERIFY_RELEASE.md`) covers shipped artifacts.
- GPG: commits are signed with the pinned maintainer key fingerprint `42A3798A67CAA831A6B3A9269877FF11433117A3` per the release verification lane; `--show-signature` requires the local keyring import which CI performs (the `cosmic-dragon-guard.yml` keyserver fetch + `check-evidence-hashes.sh` verify the frozen asset masters on every push).

Branch protection (API evidence, 2026-12-10):

| Ruleset | Rules | Bypass list | Verdict |
|---------|-------|-------------|---------|
| `main-quality-oxyzenQ` (id 28302836, active) | pull_request required (approvals 0, merge methods **merge + rebase only**), required status check `build.sh check-all -q` | **EMPTY** | PASS - no actor can bypass |
| `main-safety-oxyzenQ` (id 28302849, active) | non_fast_forward (no force push), deletion (no branch delete) | **EMPTY** | PASS |

The retired `MAINTENANCE_PAT` bypass push path is dead: the secret is
deleted and the bypass lists are empty. This audit's companion change
(maintenance.yml + ship-dependency-lane.sh, night-independent-4)
removes the last workflow reference to that dead credential.

## Task 3: Dependency and supply chain

- `Cargo.toml`: 12 runtime + 2 dev direct dependencies, all from crates.io, all bounded (clap `>=4.5,<4.7`, crossterm 0.29, rand 0.10 family, bitvec, ctrlc, libc, notify, proptest, loom, signal-hook, smallvec, unicode-width).
- `Cargo.lock` committed (121 crates, 126 package entries) and matches the source tree (lock-census gate: "exactly the pinned graph; zero malicious-family crates").
- The arrayref/proc-macro1 attack family is banned name-wide in `deny.toml` and cross-checked by lock-census on every push.
- The serde family is banned name-wide (deny.toml `[bans]`), with the hand-written JSON lane in `src/bench/bench_json.rs` replacing it - the "no serde for JSON" independence law holds with zero exceptions in this repo.

## Verdict

**PASS - zero PolinRider-class compromise indicators.** No loaders,
no padded payloads, no autorun tasks, no install hooks, no git-URL
dependencies, no serde drift, bypass lists empty, force-push and
deletion blocked, required check enforced.

Honest scope notes: (1) the sibling zejtron repo shows one long line
(`scripts/supermassive/surfaces/storm.sh:233`) which is a quoted
diagnostic echo string, benign on inspection - not part of this
repo's audit surface; (2) deep history rewrite forensics are bounded
by the shallow clone; the release-signature lane covers shipped
artifacts cryptographically; (3) `require_extra_approval_for_unattributed_changes`
reads false in the API dump - the owner should re-check that toggle
if the intent was ON (screenshot-driven settings can silently fail
to save); it does not affect the bot lane because github-actions[bot]
pushes are attributed actors.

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
