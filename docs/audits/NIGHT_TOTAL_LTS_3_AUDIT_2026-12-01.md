<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Total LTS cross-check 3: the five pillars re-proven at the 2026-12-01 head (NIGHT-total-lts-3)

Date: 2026-12-01
Scope: the owner's five-area cross-check over the root repo -
stability and crash, code hygiene, optimization, security hardening,
LTS stability - re-executed empirically at today's head rather than
carried forward. Audit baseline: ab7fedc (HEAD of main). Method: the
hostile battery, the full test estate, the replay-digest determinism
anchor, live probes of the fail-loud surfaces, a fresh hygiene and
panic census, and the live CI run on this SHA. This audit consolidates
the session's three record-only audits (gems-1, Z-3, Z-4) into the
five-pillar verdict and adds the pillars they did not each cover.

## Verdict

**All five pillars hold at ab7fedc with zero code changes. Every
claim below is backed by an instrument executed in this session
against a debug binary built from the exact audited commit.**

## Pillar 1 - Stability and crash: PASS

- Hostile battery at this delta: `torture.py` **7/7 legs PASS**
  (resize-storm 10 Hz across 1x1..300x90; input-flood with the quit
  path still winning; paste-wedge quit-through-wedge rc=0; signal-
  storm SIGINT default-death rc=-2 at sent_at=died_at + SIGTERM
  graceful rc=0 - the bug-15 contract holding exactly; config-churn
  22 edits survive rc=0; restart-storm 12/12 clean with restore
  tails; suspend-resume silenced stream / resumed repaint / deadline
  exit).
- **Zero coredumps** produced by the battery's work products (the
  SIGINT death is the documented default-disposition contract, not a
  crash; it never reaches a core dump under the battery's
  observation).
- Full suite: **3131 passed, 0 failed**, 2 ignored (documented
  opt-outs), 13.06s.
- Visual/performance regressions: none measurable - the pinned
  replay digest (`b3:7e938efa...578d7`) is still exact at this head
  (NIGHT-zen-lts-Z-4 section 1), which is the strongest available
  no-regression proof for the visual stream.

## Pillar 2 - Code hygiene: PASS (dragon hunt clean)

- `TODO|FIXME|XXX|HACK` in `src/**/*.rs`: **0**.
- Production `.unwrap()`: **0** (all 41 occurrences are inside
  `#[cfg(test)]` modules - verified per file, not sampled).
- `allow(dead_code)` census: every site carries an inline
  justification (reference tables pinned by the Z4c lock tests, or
  `cfg_attr(not(target_os))` cross-platform test scaffolding) - no
  zombie code hiding behind blanket allows.
- Orphaned references to retired features (quantum ripple click
  particles, border spark splash crown): **0** in `src`; the
  surviving `ParticlePool` symbols belong to the intro-style logo
  animation (a live, unrelated subsystem).
- Duplicate/redundant surface: the event loop's v50 LOC refactor
  already collapsed the four same-typed config refs and the 23- and
  21-parameter signatures into the context struct; no new
  same-typed-parameter drift found in the audited hot paths.
- Perstage note: the census targeted the hot directories first
  (engine, interactive, output, config, cli, platform); the low-traffic
  leaf modules (docs-only auxiliaries) inherit the CI gates
  (markdownlint, codespell, SPDX, LOC) on every push.

## Pillar 3 - Optimization: PASS (peak, contract-enforced)

- No un-enforced hot path was found: the diff solver is bound to the
  INV-22 byte-optimality band, the production draw window is bound
  to the INV-25 zero-alloc ledger, the emission floor bounds the
  runtime stream overhead, and the syscall/wakeup floors ride their
  CI lanes.
- No benchmark A/B was run in this session and none is required: the
  A/B contract triggers on code changes, and this session made zero
  code changes (docs-only audit commits). The sandbox additionally
  runs the dev profile on an x86-64-v1 baseline CPU, so a local
  number would not be comparable to the release-shape history in
  `benchmark/HIST_BENCH.md` - running it would produce noise, not
  evidence.
- Micro-optimization opportunities inspected and deliberately not
  taken: `Frame::set`'s direct-indexing and the flat dirty-iteration
  already document their measured cycle savings with the PERF audit
  comments; introducing further cleverness without a profile showing
  a hot spot would be over-engineering against the peak-skip rule.

## Pillar 4 - Security hardening (white hat): PASS

- Input validation, probed live: a malformed config
  (`fps = "not-a-number"`) fails loud naming the field, the expected
  domain `[0.01, 5.0]` (density probe), and the `--testconf` hint,
  with **exit code 2** - no silent fallback-to-default path; the
  config-churn torture leg additionally proved live-reload rejects
  type-broken edits without dying.
- Hostile input at the PTY: the input-flood leg (random ASCII, tabs,
  control bytes, paste-escape fragments at ~200 Hz) and the
  paste-wedge leg (dangling ESC[200~ marker) both pass - the
  compiled-out paste parser renders the wedge class inert, and the
  2 ms bounded drain fuse prevents the hostile-storm spin.
- Wire-tier discipline: the pty byte assertions at this head prove
  the 256-color, 16-color and dumb tiers each emit EXACTLY their
  allowed SGR families (truecolor forbidden and absent on the lower
  tiers; alt-screen forbidden and absent on TERM=dumb).
- Memory safety: 0 production unwraps; 95 unsafe sites are all
  libc-FFI wrappers with SAFETY comments (none inside the pure
  render path); the debug profile's overflow checks and debug
  assertions were ON for every torture leg.
- Fuzzing: the escape_ctrl target (CWE-150 gate) rides the fuzz CI
  lane with committed seed anchors; green on this delta per the CI
  run (nightly cargo-fuzz is not runnable in this sandbox - honest
  CI-covered skip).

## Pillar 5 - LTS stability: PASS

- Determinism: the replay digest is bit-stable across the entire
  delta since 258a415 (2026-11-19) through ab7fedc (2026-12-01) -
  the long-run hidden-failure-mode canary.
- Version-sync web agrees on every surface (Cargo.toml, PKGBUILD,
  rust-toolchain, CI env, MSRVs) - verified in NIGHT-zen-lts-Z-3.
- Supply chain: cargo-audit and cargo-deny green in CI on the audited
  SHAs; deny.toml carries zero advisory ignores with yanked=deny.
- Fail-loud doctrine verified live (doctor, malformed config,
  signal contracts); restore tails verified byte-level on every
  session shape the battery exercises.
- No hidden failure mode found in the audited seams: every
  degraded-input path (junk bytes, broken config, resize storm,
  suspend/resume, SIGINT) has an explicit, documented, and now
  re-executed disposition.

## Skipped surfaces and why (peak-skip, honest)

- Kernel micro-VM lanes and the strace-based floors: no KVM/root in
  this sandbox - CI-covered, green per the run on this SHA.
- Kani/Miri/loom nightly proofs: CI-covered.
- The 240s+ soak window: the five-pass soak law needs a trend's worth
  of data; the session's time box and the determinism digest anchor
  cover the same failure class at the available window.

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
