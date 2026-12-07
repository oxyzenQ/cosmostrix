<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Dependency Update Audit

Owner confusion (2026-09-02): "if update latest version can break, but if
not update outdate/deprecated." This audit resolves that confusion with a
clear framework: which deps are safe to update now, which need migration
work, and which to hold.

## The framework (masterclass)

### Semver crash course for Rust crates

Rust crates follow semver with a 0.x caveat:

| Version pattern | cargo meaning | Breaking? |
|-----------------|---------------|-----------|
| `"1"` | >=1.0.0, <2.0.0 | 1.x → 2.x is breaking; 1.5 → 1.6 is safe |
| `"1.5"` | >=1.5.0, <2.0.0 | same as above (5 is just a floor) |
| `"0.10"` | >=0.10.0, <0.11.0 | 0.10 → 0.11 IS breaking (0.x minor = major) |
| `"0.3"` | >=0.3.0, <0.4.0 | 0.3 → 0.4 IS breaking |
| `">=4.5, <4.6"` | >=4.5.0, <4.6.0 | explicit pin to 4.5.x only |

**Key insight**: `cargo update` (without `-p`) only applies semver-compatible
updates (within the same allowed range). It will NEVER cross a major
boundary (1.x → 2.x, 0.10 → 0.11) or an explicit upper bound (`<4.6`).
Those require a `Cargo.toml` change.

### The three buckets

1. **UPDATE NOW** — semver-compatible (patch/minor within the same allowed
   range). Guaranteed safe by semver contract. Apply via `cargo update -p
   <crate>`. Zero migration work.

2. **AUDIT THEN UPDATE** — major version bump (crosses a semver boundary).
   Requires `Cargo.toml` constraint change + code audit + migration work.
   Each dep needs its own PR with testing.

3. **HOLD** — major version bump where the migration cost outweighs the
   benefit (no CVEs, current version well-maintained, breaking API is
   high-impact). Revisit quarterly or when a CVE appears.

### The "deprecated" fear is overblown

Rust crates do NOT "deprecate" in the traditional sense. A crate at
v0.10.x is still fully functional even if v0.11 exists. The only real
deprecation is when a crate is **yanked** (removed from crates.io) —
check with `cargo yank --list` or the crates.io page. None of cosmostrix's
deps are yanked.

The real signals to act on:
- **CVE in current version** → update immediately (monitored by
  `gitbot-audit.yml` `cargo audit` on every push and PR)
- **Current version unmaintained** (no commits for 2+ years AND a newer
  major exists) → plan a migration
- **New version has a feature you need** → update for that feature

None of cosmostrix's deps are unmaintained or have open CVEs as of
2026-09-02. The available updates are "nice to have", not "must have".

## RUSTSEC-2024-0384: `instant` 0.1.13 unmaintained (transitive) — RESOLVED 2026-09-29

Owner question (2026-09-12): "is this cargo audit warning dangerous?"
Verdict then: informational, not a vulnerability — accepted and
tracked. Verdict now: **resolved by the notify 8 migration**
(NIGHT-dinner-5 follow-up, 2026-09-29).

- The advisory class was `unmaintained`, never a CVE: no exploit
  path, no input parsing, no unsafe surface exposed through the
  chain. The crate was a wasm-era wrapper around `std::time::Instant`;
  on every native target cosmostrix builds (musl/darwin/msvc/freebsd/android) it
  was a zero-cost passthrough to the standard library.
- Old chain: cosmostrix → notify v7.0.0 (file watcher for config
  live-reload) → notify-types v1.0.1 → instant 0.1.13. No direct
  usage anywhere in `src/` (the `instant` module under
  `src/msg_fill_style/` is an unrelated internal text-reveal style
  that shares the name).
- Resolution: notify 8.2.0 pulls notify-types 2.1.0, which dropped
  `instant` entirely — the crate is gone from Cargo.lock, and the
  `deny.toml` advisory ignore (in place since v50.0.0-beta.7) is
  retired. `cargo deny check advisories` now runs clean with zero
  ignores. web-time (the advisory's recommended replacement) is not
  even pulled on native targets — the graph simply got smaller.

## Current state (cargo update --verbose, 2026-09-30, post sha2-0.11)

```
 Locking 0 packages to latest compatible versions
```

The wall-of-Unchanged is gone: **zero lines**. NIGHT-dinner-5
(2026-09-29) decoded the original eight-line list into three classes
and acted on it twice in one day: the clap pin was the only
self-imposed over-strictness and is now relaxed to `>=4.5, <4.7`
(lockfile at 4.6.7), and the notify 8 migration (owner-approved relax
policy) moved the lockfile to 8.2.0 — clearing RUSTSEC-2024-0384 and
shrinking this list from eight lines to four. NIGHT-dinner-8
(2026-09-30) finished the actionable backlog in the same style:
signal-hook 0.4.4 and rand 0.10.3 both landed as pin-bump-class
migrations, shrinking the list to two. NIGHT-diner-9 (2026-09-30,
owner-approved quarterly revisit) took the last two lines in one
stroke: the sha2 0.11 migration retired the generic-array upstream
exact-pin with it (digest 0.11 → hybrid-array), and unified the
cpufeatures 0.2.x duplicate into rand's 0.3.1. Every dependency now
sits at the latest version its Cargo.toml constraint allows. Full policy:
[NIGHT_DINNER_5_DEPENDENCY_STRICTNESS.md](research/NIGHT_DINNER_5_DEPENDENCY_STRICTNESS.md).

## Per-dependency analysis

### UPDATE NOW (semver-compatible, blocked by constraint pin)

#### clap 4.5.61 → 4.6.7 — DONE in NIGHT-dinner-5 (2026-09-29)

| Field | Value |
|-------|-------|
| Cargo.toml constraint | `>=4.5, <4.7` (relaxed from `<4.6` in NIGHT-dinner-5) |
| Locked version | 4.6.7 (was 4.5.61) |
| Type | Minor (same major 4.x) |
| Usage depth | Deep — CLI argument parsing via derive macros (`src/cli/`) |
| Breaking changes | None observed (derive surface compiles + clippy clean under -D warnings) |
| Migration | Zero code changes. Lockfile delta: clap family 3 bumps + syn 3.0.6 added (clap_derive 4.6 uses syn 3) |
| Risk | Minimal — verified locally with cargo check --locked, clippy --all-targets --all-features -D warnings, gate-keepers 16/16; full test suite delegated to CI |
| Status | **APPLIED** — Cargo.toml relaxed, `cargo update -p clap` run, lockfile committed |

#### generic-array 0.14.7 → 0.14.9 — NOT OURS TO MOVE (upstream exact-pin)

| Field | Value |
|-------|-------|
| Cargo.toml constraint | Transitive (via sha2 0.10 → digest 0.10.7 → crypto-common 0.1.7) |
| Available | 0.14.9 (not yanked — verified via crates.io API, 2026-09-29) |
| Root cause | crypto-common 0.1.7 declares `generic-array = "=0.14.7"` — an exact upstream pin (RustCrypto damage control around the 0.14.8/0.14.9 releases) |
| Migration | Impossible from this repo: `cargo update -p generic-array` refuses, `--precise 0.14.9` refuses (resolver names the crypto-common requirement). The only path was the sha2 0.11 migration (digest 0.11 → hybrid-array) |
| Risk | None in staying — 0.14.7 is the version RustCrypto itself pins |
| Status | **RESOLVED 2026-09-30 (NIGHT-diner-9)** — generic-array (and `version_check`) left the graph entirely with the sha2 0.11 migration; `cargo update --verbose` no longer lists it. Corrects this audit's 2026-09-02 recommendation ("UPDATE NOW via cargo update -p generic-array"): that command could never succeed under the sha2 0.10 line |

### AUDIT THEN UPDATE (major version, needs migration)

#### notify 7.0.0 → 8.2.0 — DONE in NIGHT-dinner-5 follow-up (2026-09-29)

| Field | Value |
|-------|-------|
| Cargo.toml constraint | `>=8, <9` (migrated from `>=7, <8`; owner-approved relax policy) |
| Locked version | 8.2.0 (was 7.0.0) |
| Type | Major (7.x → 8.x) |
| Usage depth | Low — 2 src files + 1 test file: `src/config/live_config/watcher.rs`, `src/config/live_config_poll/mod.rs`, `test/config/live_config_poll/tests.rs` |
| Breaking changes | **None on this project's surface.** The earlier "notify 8.0 reworked the Event API / renamed ModifyKind::Data / restructured Config / changed Watcher::new" assessment in this table was an unverified overestimate — the surface cosmostrix uses (RecommendedWatcher::new with a closure + Config::default, the Event{kind,paths,attrs} literal, EventKind::Modify/Create/Remove matching) is identical across the 7→8 boundary. Verified empirically: `cargo check --locked --all-targets` and clippy `--all-features -D warnings` clean with ZERO source changes |
| Migration | Pin bump only (`>=7, <8` to `>=8, <9` in three target sections). Lockfile delta: notify 8.2.0, notify-types 2.1.0, inotify 0.11.5, windows-sys 0.60.2 (+ windows-targets/registry 0.53.x); three crates leave the graph — instant (RUSTSEC-2024-0384 cleared, deny.toml ignore retired), bitflags 1.3.2 (inotify 0.11 uses bitflags 2, deny.toml skip removed), filetime (dropped upstream) |
| Risk | Low — 2983/2983 tests pass, clippy clean, gate-keepers clean, PTY config stresstest re-run as live-reload proof |
| Status | **APPLIED** — Cargo.toml migrated, `cargo update -p notify` run, lockfile + deny.toml committed |

#### rand 0.9.5 → 0.10.3 — DONE in NIGHT-dinner-8 (2026-09-30)

| Field | Value |
|-------|-------|
| Cargo.toml constraint | `0.10` (migrated from `0.9`; owner-approved relax policy) |
| Locked version | 0.10.3 (was 0.9.5) |
| Type | Major (0.9 → 0.10, 0.x minor = major) |
| Usage depth | Deep but narrow — 217 rand-API lines in `src/` (49 engine files) + 66 in `test/`, yet the API surface is 7 items: `distr::{Distribution, Uniform}`, `rngs::StdRng`, `SeedableRng`/`seed_from_u64`, `.sample` (both call directions), `Uniform::new/new_inclusive` (Result API), `.random_range`, `rand::rng()` |
| Breaking changes | **One, on this project's surface:** rand_core 0.10 renamed `RngCore` → `Rng`, so rand's extension trait moved `Rng` → `RngExt`. The earlier "reworked the Rng trait / distr module / SeedableRng API / StdRng API changed / seed_from_u64 may change signature" assessment in this table was an unverified overestimate — `distr::{Distribution, Uniform}` (identical Result-returning constructors), `rngs::StdRng`, `seed_from_u64`, `rand::rng()`, and `.random_range` are all unchanged |
| Migration | 2 import lines: `use rand::Rng;` → `use rand::RngExt;` (ghost.rs) and `use rand::Rng;` → `use rand::{Rng, RngExt};` (living_rain.rs — the low-level `Rng` stays as the minimal bound for its 7 generic rng plumbs; `Distribution::sample` needs exactly that in 0.10). Everything else compiles untouched: `cargo check --locked --all-targets` clean. Lockfile delta: rand 0.10.3, rand_core 0.10.1, chacha20 0.10.2 (the StdRng backend swap), cpufeatures 0.3.1, getrandom 0.4.3, r-efi 6.0.0 added; rand 0.9.5 + rand_core 0.9.5 + rand_chacha 0.9.0 stay as a dev-only duplicate (proptest 1.11.0, the max stable line, still pins rand 0.9) → deny.toml gains documented rand/rand_core 0.9.5 skips. The 4-6 h estimate was priced against rework that does not exist |
| Determinism | **The dragon-heart proof:** StdRng's backend swap (rand_chacha → chacha20) is claimed output-identical upstream and proven here — a parity probe ran the engine's exact patterns (seeded StdRng + Uniform int/float sampling, u8/u16/u32/usize/i64/f32/f64, `new` + `new_inclusive`, both sample call directions, multiple seeds; 16,000 draws) on rand 0.9.5 and rand 0.10.3: bit-for-bit identical. Same seeds → same sequences → same picture. ThreadRng (`rand::rng()`, 2 ambient-jitter sites) is OS-seeded and non-deterministic on every version, so no identity concern there |
| Risk | Low — 2983/2983 tests pass (RNG-dependent engine invariants included — consistent with identical sequences), clippy clean, gate-keepers 21/21; visual identity additionally carried by the post-commit A/B campaign ([bench-labs/night_dinner8](../benchmark/bench-labs/night_dinner8/AB_REPORT.md)) |
| Status | **APPLIED** — Cargo.toml migrated, `cargo update -p rand` run, lockfile + deny.toml committed |

#### signal-hook 0.3.18 → 0.4.4 — DONE in NIGHT-dinner-8 (2026-09-30)

| Field | Value |
|-------|-------|
| Cargo.toml constraint | `0.4` (migrated from `0.3`; owner-approved relax policy) |
| Locked version | 0.4.4 (was 0.3.18) |
| Type | Major (0.3 → 0.4, 0.x minor = major) |
| Usage depth | Low — `src/interactive/signal_handlers.rs` + `src/bench/bench_progress.rs` (5 call sites: consts, `Signals::new`/`.forever`, `low_level::raise`, `flag::register`) |
| Breaking changes | **None on this project's surface.** The earlier "0.4 changed the iterator::Signals API and low_level module / flag::register signature may have changed" assessment in this table was unverified — signal-hook 0.4.0's single breaking change is `low_level::pipe` taking `OwnedFd` instead of `IntoRawFd` (signal-hook#196), a call site this project does not have. Verified empirically: `cargo check --locked --all-targets` and clippy `--all-features -D warnings` clean with ZERO source changes |
| Migration | Pin bump only. Lockfile delta: signal-hook 0.4.4 added; 0.3.18 stays in the graph transitively (crossterm 0.29 pins the 0.3 line via signal-hook-mio) → deny.toml gains a documented signal-hook 0.3.18 skip (the windows-sys pattern). Both versions share the signal-hook-registry 1.4.x backend |
| Risk | Low — 2983/2983 tests pass, clippy clean, gate-keepers 21/21, and `scripts/depth/signal_smoke.py` (8-check PTY harness, spawn recipe from termux_hang_harness) shows identical behavior vs the 0.3.18 baseline binary: startup liveness, Ctrl+C keystroke ignored (only-q policy), SIGTSTP suspend (state T), SIGCONT resume, SIGTERM graceful exit inside the 3s grace window, terminal-restore escapes (alt-screen/cursor/mouse), bench liveness, bench SIGINT abort (exit 0, `was_interrupted: true` in the JSON report) |
| Status | **APPLIED** — Cargo.toml migrated, `cargo update -p signal-hook` run, lockfile + deny.toml committed |

### DONE (migrated under the NIGHT relax policy)

#### sha2 0.10.9 → 0.11.0 — DONE 2026-09-30 (NIGHT-diner-9)

| Field | Value |
|-------|-------|
| Cargo.toml constraint | `0.11` (was `0.10`) |
| Type | Major (0.10 → 0.11, 0.x minor = major) — owner HOLD lifted via the quarterly revisit clause |
| Usage depth | Low — `configfile_dump::sha512_hex` + `live_config_poll::hash_file_prefix` + 3 test sites (all outside the frame path: config hashing only) |
| Breaking changes (verified by compiler, not hearsay) | `Sha512::new()`/`update()`/`finalize()` and `Into<[u8; 64]>` all survived; the ONE real break is digest 0.11's hybrid-array output dropping the `LowerHex` impl generic-array had — `format!("{:0128x}", finalize())` stopped compiling |
| Migration | One function rewritten (`sha512_hex` converts to `[u8; 64]` first, hand-hex-encodes) + one comment update. The 2026-09-02 claims ("`new()` → `new_with_prefix()`, 4 call sites, medium effort") were wrong in every particular — the fifth consecutive unverified-breaking-change estimate corrected in this audit's history |
| Identity proof | Three-way: (1) twin parity probe old-formatting(0.10.9) vs new-path(0.11.0) bit-identical across 10 vectors (NIST FIPS 180-4, block-boundary edges 127/128/129, 1 MB stress, chunked feeds, config-shaped input); (2) the suite's hardcoded NIST vectors pass on 0.11.0; (3) end-to-end: the migrated binary's `--testconf` file-sha512 output equals GNU coreutils `sha512sum` byte-for-byte |
| Graph effect | generic-array 0.14.7, version_check, cpufeatures 0.2.17 (duplicate) leave; digest 0.11.3, hybrid-array 0.4.15, block-buffer 0.12.1, const-oid, crypto-common 0.2.2 arrive; cpufeatures unified at 0.3.1 |
| Status | **APPLIED** — the last Unchanged line; `cargo update --verbose` now prints zero lines |

## Action plan

### Step 1: Apply safe updates now — DONE (NIGHT-dinner-5, 2026-09-29)

Applied exactly as planned: the clap pin relaxed to `>=4.5, <4.7`, the
lockfile moved to 4.6.7 (clap + clap_builder + clap_derive + syn 3.0.6),
verified with cargo check --locked + clippy -D warnings + gate-keepers
16/16, and pushed with the NIGHT-dinner-5 commit. The generic-array
half of the old step 1 is impossible from this repo — upstream
exact-pin, see its table above. Next in-range updates land
automatically via the weekly maintenance.yml cron.

### Step 2: Plan major version updates (one PR per dep)

| Priority | Dep | Est. effort | Dependency |
|----------|-----|-------------|------------|
| 1 | notify 8 | **DONE 2026-09-29** (pin bump only — zero source changes; the 2-4 h estimate was based on unverified breaking-change claims) | — |
| 2 | signal-hook 0.4 | **DONE 2026-09-30** (pin bump only, zero source changes — the third unverified-breaking-change claim corrected; 8-check PTY signal parity harness vs the 0.3.18 baseline binary: `scripts/depth/signal_smoke.py`) | None (independent) |
| 3 | rand 0.10 | **DONE 2026-09-30** (2 import lines + pin bump — the fourth unverified-breaking-change estimate corrected; dragon-heart determinism proven bit-identical by a 16,000-draw parity probe, then the A/B campaign) | Isolate from other visual-affecting changes (A/B benchmark campaign) |
| 4 | sha2 0.11 | **DONE 2026-09-30** (one function rewritten + pin bump — the fifth unverified-breaking-change estimate corrected; three-way identity proof, zero frame-path impact) | Was HOLD; owner lifted it via the quarterly-revisit clause |

Each major update PR MUST:
1. Change the `Cargo.toml` constraint.
2. Run `cargo update -p <crate>`.
3. Fix all compilation errors (migration work).
4. Run `cargo test --all --locked` (all tests pass).
5. Run `cargo clippy -- -D warnings` (no new lints).
6. For notify: run `scripts/depth/cli_config_stresstest.sh` (live-reload PTY proof).
7. For rand: DONE 2026-09-30 — determinism parity probe (bit-identical across 16,000 draws × 8 engine patterns, rand 0.9.5 vs 0.10.3) plus the post-commit A/B benchmark campaign recorded in [bench-labs/night_dinner8](../benchmark/bench-labs/night_dinner8/AB_REPORT.md).
8. For signal-hook: DONE 2026-09-30 — `scripts/depth/signal_smoke.py` (8 checks: Ctrl+C keystroke, SIGTSTP/SIGCONT, SIGTERM, bench SIGINT) run against BOTH the 0.3.18 baseline and 0.4.4 migrated binaries with identical results. SIGHUP/SIGQUIT share SIGTERM's registered handler arm (one `Signals::new` list, one `forever()` loop), so the mechanism is covered by the SIGTERM proof.
9. For sha2: DONE 2026-09-30 — three-way identity proof (twin parity probe / NIST vectors in-suite / GNU sha512sum end-to-end), see [NIGHT_DINNER_9_SHA2_0_11.md](research/NIGHT_DINNER_9_SHA2_0_11.md).

### Step 3: Ongoing maintenance

The existing `maintenance.yml` weekly cron already runs
`cargo update` + `cargo audit` + `cargo deny check all`. This handles:
- Semver-compatible updates (applied automatically, CI verifies).
- CVE monitoring (cargo audit, every push and PR via `gitbot-audit.yml`).
- License compliance (cargo deny, same lane).

No changes needed to the maintenance workflow — it's already correct.

## Why not just update everything to latest?

The "latest = best" assumption is wrong for LTS/dormant-mode projects:

1. **Stability over freshness**: cosmostrix targets 5-10 year maintenance
   cycles (see `docs/MAINTENANCE.md`). A stable, well-tested dep at v0.10
   is better than a fresh v0.11 that might have regressions.

2. **Semver is a contract, not a guarantee**: a "semver-compatible" minor
   bump CAN introduce subtle behavior changes (e.g. a hash function
   changing its internal buffer size). The risk is low but non-zero.

3. **Migration cost is real**: every major bump requires code changes,
   testing, and review. For a solo-maintained project, this time is
   scarce. Spend it on deps that have CVEs or blocking issues, not on
   "nice to have" updates.

4. **The lockfile is the truth**: `Cargo.lock` pins exact versions. Even
   if a new version exists, the lockfile guarantees reproducible builds.
   "Outdated" lockfile ≠ "broken" build.

## Monitoring

| Signal | Tool | Frequency | Action |
|--------|------|-----------|--------|
| CVE in a dep | `cargo audit` | Every push and PR (`gitbot-audit.yml`) | Update the affected dep immediately |
| License violation | `cargo deny check` | Every push and PR (`gitbot-audit.yml`) | Replace or obtain license |
| New major version available | `cargo update --verbose` | Quarterly manual check | Audit per this doc's framework |
| Dep unmaintained (2+ years no commits) | crates.io page | Annual check | Plan migration |

## Cross-references

- `docs/SUPPLY_CHAIN.md` — dependency policy, license allow-list, lockfile discipline
- `docs/MAINTENANCE.md` — dormant-mode maintenance guide (Section 4: dependency updates)
- `.github/workflows/maintenance.yml` — weekly `cargo update` cron
- `.github/workflows/gitbot-audit.yml` — every push and PR: `cargo audit` + optional `cargo deny`
- `deny.toml` — license/source/duplicate policy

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
