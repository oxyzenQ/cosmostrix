<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# scripts/ Layout

Two entry points sit flat at the `scripts/` root — `build.sh` and
`gate-keepers.sh` — and every other script lives in a category
directory (the zelynic-shaped layout, night-improve-1). Categories
group scripts by the job they do, so the directory name tells you what
a script is for before you open it. All scripts are invoked from the
repository root unless a script's own header says otherwise (each
header also carries the platform note: UNIX-only — Linux, macOS, BSD).

| Entry point (root) | Purpose | Script |
|---|---|---|
| `build.sh` | Build pipeline orchestrator: check/build/pgo/miri/version-sync (sources the `lib/` modules: common, builds, quality, help, version-sync, miri, pgo — the NIGHT-lts-2 split of the former monolith) | `build.sh` |
| `gate-keepers.sh` | Every non-Rust quality gate in one run | `gate-keepers.sh` |

| Directory | Purpose | Scripts |
|---|---|---|
| `lib/` | Build pipeline modules sourced by `build.sh`, the release-ledger and adaptive ride-along modules sourced by `version-to.sh` and the ledger shape gate, plus the shared GitHub token resolution sourced by the actions-pin gates (env -> gh -> git credential helper, never a new standing secret) | `common.sh`, `builds.sh`, `quality.sh`, `help.sh`, `version-sync.sh`, `miri.sh`, `pgo.sh`, `github_token.sh`, `changelog-ledger.sh`, `ridealong.sh` |
| `gates/` | Quality gates: every `check-*` guard plus the audit corpus (docs truth audit, stale-comment hunt, language audit, emoji sweep, hype vocabulary, visual-mode audit), the census seats (lock pins, unsafe surface, scope contract, CAS probe) and the disclaimer and evidence-hash guards | `check-headers.sh`, `check-permissions.sh`, `check-rs-loc.sh`, `check-scripts-loc.sh`, `check-symbol-only-output.sh`, `check-version-anti-patterns.sh`, `check-rust-version-sync.sh`, `check-ci-path-filters.py`, `check-comment-style.py`, `check-name-case.py`, `check-release-ledger.sh`, `check-actions-pins.sh`, `check-hype-words.py`, `check-evidence-hashes.sh`, `check-package-size.sh`, `inject-disclaimer.sh`, `docs-audit.py`, `stale-hunt.py`, `language_audit.py`, `emoji-audit.py`, `visual-mode-audit.py`, `cas-census.py`, `lock-census.py`, `scope-census.py`, `unsafe-census.py` |
| `dev/` | Version dev tools: version bumping (project and Rust toolchain, the adaptive ride-along that adopts every `[package]` manifest under the repo root onto the root version, the CHANGELOG release ledger) and the IP-EVIDENCE triple-hash manifest generator | `version-to.sh`, `rust-version-to.sh`, `bump-rust-to.sh`, `generate-evidence-manifests.sh` |
| `ci/` | CI helper scripts: the strict CI cargo wrapper, the Android NDK resolver (catalog-fed), the tag-pipeline CI waiter, the CI actions version sweep (the heal engine behind gate-keepers check 20, night-improve-8), the workspace-wide update worker behind the maintenance lane, the zero-secret ship-lane orchestra behind the maintenance lane's pull request + auto-merge landing (night-independent-4), the lane janitor's two hygiene passes behind the never-linger law's day-by-day hold (night-independent-8: the lane pull request expiry + the lane branch sweep), the AXP1-ZnQ (Architect's eXecution Protocol 1) supply-chain verdict behind the maintenance lane's cleared-vs-survives contract (night-solid-defense-1), and the same bot's address-protocol core: the shared probe, the failover resolver and the Sunday refresher behind the repos-for-ci catalog (night-learning-into-darkness-1) | `ci-strict-build.sh`, `resolve-latest-ndk.py`, `wait-for-ci.sh`, `actions-version-sweep.sh`, `update-all-workspaces.sh`, `ship-dependency-lane.sh`, `lane-expiry.sh`, `lane-janitor.sh`, `supplychain-verdict.py`, `axp1znq_probe.py`, `axp1znq_resolve.py`, `axp1znq_refresh.py` |
| `depth/` | The LTS depth bore and the stress, end-to-end and hang harnesses that drive the built binary, the determinism-anchored soak (night-frontier-Z6 S5), plus the visual-preset comparison tool | `depthbore.py`, `cli_config_stresstest.sh`, `cli_suggestion_stresstest.sh`, `night_cbg34_e2e.py`, `nh2_shift_harness.py`, `signal_smoke.py`, `soak_determinism.sh`, `termux_hang_harness.py`, `apply-visual-preset.sh` |
| `supermassive/` | Runtime E2E truth harnesses on a real pty: transport smoke, byte-log assertions, the hostile torture battery, and the syscall/wakeup/emission floor ledgers | `pty_smoke.py`, `pty_assert.py`, `torture.py`, `syscall_floor.py`, `wakeup_budget.py`, `emission_floor.py` |
| `sandbox/` | Local experiment payloads: the KVM micro-kernel init and the entropy-seed and payload probes | `microvm-init.sh`, `best-payload.sh`, `floor-payload.sh`, `entropy_seed.rs` |
| `package/` | User-facing install and uninstall helpers | `install-on-my-machine.sh`, `uninstall.sh` |
| `bench/` | Benchmark tooling: the benchmark runner, the terminal-size scaling sweep, and the realtime resource contract (cold start, warmup, high operational measurement at 10 Hz with the pinned-threshold verify) | `bench-runner.py`, `run_scaling_benchmarks.py`, `resource_contract.py` |
| `release/` | Release flow: release-build verification and the reproducible rebuild seat, the provenance word generator (the truth source for the masked signature constants), the D5-lane proof harness and the signed-set B3SUM regenerator; the release page itself is the GitHub default - `generate_release_notes` renders the native What's Changed list, no custom generator since night-simple-1 | `verify-release-build.sh`, `repro-build.sh`, `generate-provenance-words.py`, `prove-d5-lane.py`, `regenerate-signature-b3sum.py` |

## Entry points

- `./scripts/build.sh help` — the build/check/pgo/miri/version-sync
  command list (canonical local verification entry point:
  `./scripts/build.sh check-all`).
- `./scripts/gate-keepers.sh` — every non-Rust quality gate in one
  run (`--fix-all` auto-fixes what can be auto-fixed).

## Size policy

Shell and Python scripts here stay at or below 1000 gross lines
(enforced by `gates/check-scripts-loc.sh`, gate-keepers check 17);
oversized scripts self-declare with a `# LOC_EXEMPT:` marker — the
policy is stated once in `docs/RULES.md` ("Scripts file size").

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
