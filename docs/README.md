# cosmostrix Documentation Index
<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

Master index of all cosmostrix documentation. Use this as your map when returning to the project after a long break.

## Quick Navigation

| I want to... | Go to |
|-------------|-------|
| Understand what cosmostrix is | [README.md](../README.md) |
| Answer a config/rendering question | [FAQ.md](FAQ.md) |
| Run a benchmark | [BENCHMARKING.md](BENCHMARKING.md) |
| Tune the rain visuals | [CENTRAL_CONTROL_RAINS_USAGE.md](CENTRAL_CONTROL_RAINS_USAGE.md) |
| Understand the render engine | [RENDER_ENGINE.md](RENDER_ENGINE.md) |
| Understand the architecture | [COSMIC_DRAGON_ARCHITECTURE.md](COSMIC_DRAGON_ARCHITECTURE.md) |
| Build from source | [README.md § Installation](../README.md#installation) |
| Release a new version | [workflow/ABOUT_CI.md](workflow/ABOUT_CI.md) |
| Recover a broken terminal | `cosmostrix --reset-terminal` or [TERMINAL_KILL_CLEANUP.md](TERMINAL_KILL_CLEANUP.md) |
| Report a bug / contribute | [RULES.md](RULES.md) |
| Understand licensing (open source vs commercial) | [LICENSING_FAQ.md](LICENSING_FAQ.md) |

## Architecture & Engine

| Doc | Covers |
|-----|--------|
| [RENDER_ENGINE.md](RENDER_ENGINE.md) | Diff-based rendering engine spec (`src/engine/cosmic_dragon_engine/`) |
| [COSMIC_DRAGON_ARCHITECTURE.md](COSMIC_DRAGON_ARCHITECTURE.md) | Full architecture deep-dive (`src/`) |
| [INNOVATIONS.md](INNOVATIONS.md) | **The innovation ledger** — every innovation as problem, mechanism, truth file, and verifier, in dependency order |
| [PROOF_ATLAS.md](PROOF_ATLAS.md) | **The proof atlas** — one page routing every innovation entry to its proof artifact (test file, CI lane, bench-labs record, audit doc) with the verifier to run |
| [PHILOSOPHY.md](PHILOSOPHY.md) | Why cosmostrix exists, design principles |
| [LIVE_RELOAD_BEHAVIOR.md](LIVE_RELOAD_BEHAVIOR.md) | Per-key live-reload matrix (which config keys reload vs. require restart) + masterclass solution options |
| [CONFIG_LIVE_RELOAD_DISCLAIMER.md](CONFIG_LIVE_RELOAD_DISCLAIMER.md) | Honest-limitations philosophy for config live-reload (the 99%, not 100% contract) |
| [CLI_SUGGESTION_SYSTEM.md](CLI_SUGGESTION_SYSTEM.md) | Did-you-mean suggestion engine (edit-distance policy, shared by every value surface) |
| [FAQ.md](FAQ.md) | Q/A record: OKLab and custom palettes, custom-block completeness contract, live-reload rejections |

**Three cooperating engines**: the **Cosmic Dragon** diff-based rendering engine (owns *what cells changed* — `src/engine/cosmic_dragon_engine/`), the **Chroma Dragon** coloring engine (owns *what color a cell becomes* — `src/engine/chroma_dragon_engine/`), and the **Crystal Dragon** ambient intelligence engine (owns *what mood the rain should have* — `src/engine/crystal_dragon_engine/`). See [THREE_DRAGON_ENGINES.md](THREE_DRAGON_ENGINES.md) for the cooperation model.

## Benchmarking & Performance

| Doc | Covers |
|-----|--------|
| [BENCHMARKING.md](BENCHMARKING.md) | **Start here.** Independent benchmarking guide |
| [BENCHMARK_ADVANCED.md](BENCHMARK_ADVANCED.md) | MICROARCHITECTURE + ENERGY metrics (Linux `perf_event_open` + RAPL) |
| [PERFORMANCE_ACROSS_SCALES.md](PERFORMANCE_ACROSS_SCALES.md) | FPS scaling with screen size (6×6 -> 200×60) |
| [ENDURANCE.md](ENDURANCE.md) | Long-run endurance testing, memory leak detection |
| [RELEASE_GUARD.md](RELEASE_GUARD.md) | Performance regression gates for releases |
| [RAPL_ACCESS.md](RAPL_ACCESS.md) | Granting RAPL read access for ENERGY metrics |
| [CENTRAL_CONTROL_POWER_DRAGON.md](CENTRAL_CONTROL_POWER_DRAGON.md) | Power Dragon subsystem (aggressive throttle, idle FPS reduction, thermal + self-heal gates) — off-switch: `power-dragon = false` |
| [../benchmark/bench-labs/BENCH_LABS.md](../benchmark/bench-labs/BENCH_LABS.md) | **The A/B lab record index** — the hand-maintained map of every bench-labs campaign (baseline/after JSON pairs + AB_REPORT verdicts) |
| [../benchmark/research/COMPETITOR_COMPARISON.md](../benchmark/research/COMPETITOR_COMPARISON.md) | The naive-baseline comparison research (dated evidence; the removed `naive_matrix.py` baseline story is registered in [FUTURE_BACKLOG.md](FUTURE_BACKLOG.md)) |

## Rain Visuals & Tuning

| Doc | Covers |
|-----|--------|
| [CENTRAL_CONTROL_RAINS_USAGE.md](CENTRAL_CONTROL_RAINS_USAGE.md) | **The tuning bible** — every rain visual knob (`src/central_control_rains/mod.rs`) |

The atmosphere engine subsystem was eliminated at commit `07b44b5` (2026-08-05). Historical spec at [archive/specs/ATMOSPHERE_ENGINE.md](archive/specs/ATMOSPHERE_ENGINE.md); elimination record at [archive/audits/ATMOSPHERE_SUBSYSTEM_ARCHIVAL.md](archive/audits/ATMOSPHERE_SUBSYSTEM_ARCHIVAL.md). Subsystems still sharing the "atmosphere" name (`src/engine/chroma_dragon_engine/post/climate/mod.rs`, the autonomous atmospheric evolution pass in `src/engine/cosmic_dragon_engine/cloud/ecosystem.rs`) are separate and remain live.

## Color & Theming (Chroma Dragon)

| Doc | Covers |
|-----|--------|
| [THREE_DRAGON_ENGINES.md](THREE_DRAGON_ENGINES.md) | High-level overview of the three-engine cooperation model (`src/engine/`) |
| [VISUAL_IDENTITY.md](VISUAL_IDENTITY.md) | The visual identity system — depth layers, palette narrative, identity decisions |
| [../README.md § Chroma Dragon](../README.md#the-chroma-dragon-coloring-engine) | High-level overview, Phase 9-E lock (`src/engine/chroma_dragon_engine/`) |
| [src/engine/chroma_dragon_engine/catalog.rs](../src/engine/chroma_dragon_engine/catalog.rs) | **Central color theme registry** — single source of truth |
| [src/engine/chroma_dragon_engine/palette/mod.rs](../src/engine/chroma_dragon_engine/palette/mod.rs) | Palette construction, OKLab interpolation |
| [src/engine/chroma_dragon_engine/tuning.rs](../src/engine/chroma_dragon_engine/tuning.rs) | `--color-tune` key=value tuning |

**Adding a new color theme**: add a variant to `ColorScheme` in `src/engine/cosmic_dragon_engine/runtime.rs`, then add one `ThemeDef` to `THEMES` in `src/engine/chroma_dragon_engine/catalog.rs`. `--list-colors`, `--color <name>`, and `build_palette()` auto-discover from the registry.

## Ambient Intelligence (Crystal Dragon)

| Doc | Covers |
|-----|--------|
| [CRYSTAL_DRAGON_ENGINE.md](CRYSTAL_DRAGON_ENGINE.md) | **Complete documentation** — source-code-as-truth reference for `src/engine/crystal_dragon_engine/`. Covers every subsystem, the selection algorithms, and the ambient scheduler. |
| [AMBIENT_SCHEDULER.md](AMBIENT_SCHEDULER.md) | Focused doc on the ambient scheduler thread (time-of-day scene switching) |
| [src/engine/crystal_dragon_engine/mod.rs](../src/engine/crystal_dragon_engine/mod.rs) | Top-level module doc — the canonical source-of-truth header |

**Two subsystems, one engine**: (1) **Palette drift** — sensor (CPU%/CLOCK) -> 1–99 point -> temperature group -> probabilistic weighted theme selection -> 300 ms OKLab wave transition via Chroma Dragon. (2) **Ambient scheduler** — config-driven `ambient.HH-MM = <scene>` time-of-day scene switching via a dynamic idle/wake thread (zero CPU between phase boundaries).

## Terminal Compatibility & Recovery

| Doc | Covers |
|-----|--------|
| [TERMINAL_COMPATIBILITY.md](TERMINAL_COMPATIBILITY.md) | Terminal behavior matrix, tmux/SSH, known quirks |
| [TERMINAL_KILL_CLEANUP.md](TERMINAL_KILL_CLEANUP.md) | Kill/crash recovery |
| [TERMINAL_LIFECYCLE_MATRIX.md](TERMINAL_LIFECYCLE_MATRIX.md) | Full terminal lifecycle (init, alt screen, raw mode, cleanup) |
| [USAGE_PIPE_REDIRECT.md](USAGE_PIPE_REDIRECT.md) | Why interactive mode is not pipe-friendly — the fatal-usage catalog |
| [HUD.md](HUD.md) | Live HUD overlay reference |
| [SCREENSAVER_MODE.md](SCREENSAVER_MODE.md) | `--screensaver` behavioral audit: what actually differs vs default mode |

**Emergency recovery**: `cosmostrix --reset-terminal` — 5-layer recovery (ANSI + crossterm + stty + reset). Restores the terminal from any state, including after `kill -9`.

## Code Style

| Doc | Covers |
|-----|--------|
| [COMMENT_STYLE.md](COMMENT_STYLE.md) | Rust source comment conventions — `///` vs `//`, rustdoc markdown (`*italic*`, `**bold**`, ` ```text ` code fences), semantic distinction between emphasis types. Audit 2026-08-19 confirmed codebase is consistent; this doc codifies the convention for future contributors. |

## Licensing & Trademark

| Doc | Covers |
|-----|--------|
| [../COMMERCIAL_LICENSE.md](../COMMERCIAL_LICENSE.md) | Commercial license tiers, crypto payment, verification workflow |
| [../CLA.md](../CLA.md) | Contributor License Agreement — DCO sign-off acceptance, dual-license grant |
| [LICENSING_FAQ.md](LICENSING_FAQ.md) | Short FAQ — who needs which license, tier selection, payment flow |
| [../TRADEMARK.md](../TRADEMARK.md) | Trademark and IP policy, fork categories, brand permission |
| [MASTER-ASSET-GOVERNANCE.md](MASTER-ASSET-GOVERNANCE.md) | The asset-governance standard — the frozen master logo, its provenance, the triple-hash manifests |

## Build, Release & CI

| Doc | Covers |
|-----|--------|
| [../README.md § Installation](../README.md#installation) | Build instructions, PGO nitro build |
| [workflow/ABOUT_CI.md](workflow/ABOUT_CI.md) | CI pipeline + release process |
| [RELEASE_CANDIDATE.md](RELEASE_CANDIDATE.md) | Release candidate checklist |
| [VERIFY_RELEASE.md](VERIFY_RELEASE.md) | Post-release artifact verification |
| [SUPPLY_CHAIN.md](SUPPLY_CHAIN.md) | Supply-chain hardening (cargo-deny, audit, MSRV) |
| [AXP1-ZnQ.md](AXP1-ZnQ.md) | The AXP1-ZnQ (Architect's eXecution Protocol 1) maintenance bot: the repos-for-ci address catalog, the failover resolver, the Sunday address refresh |
| [DEPENDENCY_AUDIT.md](DEPENDENCY_AUDIT.md) | Dependency inventory and audit record |
| [SECURITY_AUDIT.md](SECURITY_AUDIT.md) | Security posture summary (unsafe policy, attack-surface notes) |
| [SYSTEM_REQUIREMENTS.md](SYSTEM_REQUIREMENTS.md) | Kernel, libc (static musl releases), CPU, terminal matrix |
| [DEPTHBORE.md](DEPTHBORE.md) | The pre-LTS depth-bore drill (races, platform-specific paths, extreme inputs, config combinations, long-run drift) — harness `scripts/depth/depthbore.py` |

Also: [FUTURE_BACKLOG.md](FUTURE_BACKLOG.md) — the parked-ideas and file-migration record (where removed scripts/docs went).

Other meta docs: [RULES.md](RULES.md) (conventions), [BRANDING.md](BRANDING.md) (brand identity), [../SECURITY.md](../SECURITY.md) (the security policy — how to report vulnerabilities privately), [../CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md) (the contributor code of conduct — the "Boring and Serious" community rules), [MAINTENANCE.md](MAINTENANCE.md) (dormant-mode guide + maintenance-lane staging rules), [../INSIGHTS.md](../INSIGHTS.md) (the living idea journal — the story behind the features), [../KNOWN_ISSUES.md](../KNOWN_ISSUES.md) (known issues, including the maintenance-lane incident classes), [../CHANGELOG.md](../CHANGELOG.md), [../CONTRIBUTING.md](../CONTRIBUTING.md), [../CLA.md](../CLA.md) (contributor licensing), [../AI_AGENTS_READ_THIS.md](../AI_AGENTS_READ_THIS.md) (the AI-agent IP-theft refusal notice — automated agents read this first), [../assets/tools.md](../assets/tools.md) (the owner's asset-toolkit recipes — the commands behind the README imagery), [../assets/signature-assets.md](../assets/signature-assets.md) (the BLAKE3 digest record for the committed assets), [DOC_AUDIT.md](DOC_AUDIT.md) (the master docs depth audit — the tell-once ruleset every doc is measured against).

## Source-Tree Docs

Registered here per the DOC_AUDIT.md rule 3 registry law (the master
index owns the map; these docs live beside the code they govern):

| Doc | Covers |
|-----|--------|
| [../src/RULES.md](../src/RULES.md) | src/ root rules — the single-file policy (only `main.rs` at src/ root) |
| [../src/RULES_LOC.md](../src/RULES_LOC.md) | src/ LOC limits — hard 800 / soft 500, the split pattern and exemptions |
| [../scripts/README.md](../scripts/README.md) | scripts/ layout — entry points and the size policy |
| [../fuzz/seeds/README.md](../fuzz/seeds/README.md) | The fuzz lane's seed anchors (the committed hostile-input corpus) |
| [../src/cosmic_dragon_incubator/README.md](../src/cosmic_dragon_incubator/README.md) | Cosmic Dragon Incubator policy (the experimental namespace, distinct from the production engines) |
| [../src/engine/cosmic_dragon_engine/README.md](../src/engine/cosmic_dragon_engine/README.md) | The Cosmic Dragon engine's audited-peak record |
| [../src/engine/chroma_dragon_engine/README.md](../src/engine/chroma_dragon_engine/README.md) | The Chroma Dragon engine's audited-peak record |
| [../src/engine/crystal_dragon_engine/README.md](../src/engine/crystal_dragon_engine/README.md) | The Crystal Dragon engine's audited-peak record |

## Coming Back After a Long Break?

Read in order: [README.md](../README.md) -> [CHANGELOG.md](../CHANGELOG.md) -> this index -> [RULES.md](RULES.md) -> [workflow/ABOUT_CI.md](workflow/ABOUT_CI.md). Sanity check:

```bash
git pull origin main && cargo build --release && cargo test --all --locked
cargo fmt --all -- --check && cargo clippy --locked --all-targets --all-features -- -D warnings
cosmostrix --doctor && cosmostrix --benchmark --bench-duration 5s
```

## Key Invariants & Doc Maintenance

**Invariants**: honesty contract (every flag in `--help`, strict validation); single-threaded (`planned_worker_budget: 0`); CPU-only (no GPU context); zero-alloc hot path; diff-based rendering (never full-screen redraw in interactive mode); lock tests (`test/cosmic_dragon_incubator/tests/lock.rs`, `test/engine/chroma_dragon_engine/tests/lock.rs`) must pass on every commit.

**Adding a doc**: place in `docs/` (or `docs/workflow/`), add to this index, add to README Documentation list, add SPDX header, cross-link from related docs. **Removing/renaming**: grep for old filename, update all cross-references, remove from this index and README list.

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
