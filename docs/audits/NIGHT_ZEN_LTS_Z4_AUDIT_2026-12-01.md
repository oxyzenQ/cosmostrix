<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Sharpest-skill depth audit Z-4: the frame core and the live event loop at the new head (NIGHT-zen-lts-Z-4)

Date: 2026-12-01
Scope: the two sharpest surfaces the Z-series had not yet audited at
line level - (a) the frame core (`frame.rs`: the dirty-semantics
substrate every emission byte depends on) and (b) the live process
surface (`interactive/event_loop.rs` + `signal_handlers.rs`: the only
place where wall-clock, signals, input floods, config churn and
suspend/resume meet the renderer). Plus the determinism crown proof:
the pinned replay digest re-measured at this head. Audit baseline:
b48cd9f (HEAD of main). Method: full read of the audited functions,
the complete test suites executed, the replay oracle run twice, the
doctor and fail-loud paths probed live.

## Verdict

**Both surfaces are at peak at b48cd9f - zero defects, zero code
changes. The determinism digest is STILL the pinned value first
recorded at NIGHT-depth-hardening-4 and re-confirmed at
NIGHT-zen-lts-Z-2: the shipped byte stream has not moved across the
entire delta from 258a415 through today's head.**

## 1 - The determinism crown proof: the pinned digest holds

`cosmostrix --bench-replay` executed twice at this head:

- run 1: `replay-digest: b3:7e938efa5efcb659dc214a9bf1fc84afdbbe8d6b8e0aab9f67b0b3606f1578d7`
- run 2: `replay-digest: b3:7e938efa5efcb659dc214a9bf1fc84afdbbe8d6b8e0aab9f67b0b3606f1578d7`

Identical across runs, and identical to the values recorded by
NIGHT-depth-hardening-4 and NIGHT-zen-lts-Z-2 at 258a415. Nothing
stronger than this can be measured for the no-regression claim: the
pinned virtual screen's 300-frame byte sequence is bit-stable across
every commit of the delta, including the Z9-C solver extraction.

## 2 - The frame core read: the dirty substrate is exact

- `Frame::set` (the 15M-calls/sec path): the bug-11 regression guard
  (width==1 debug assertion, compiles out in release), the
  generation-stamped blank read (`cell_gen[i] == gen` else
  `self.blank`), the equality early-exit, the HUNT-26 unconditional
  stamp doubling as "written this frame" bookkeeping, and the
  dirty-list push gated on `!dirty_all` with the stamp dedup. Every
  one of these behaviors is pinned by the lock suite
  (INV-04/05/06/07/10/13) - the code and its proofs agree line for
  line.
- `set_force`: skips the 24-byte Cell equality only where the caller
  owns the change knowledge (monolith cleanup); the stamp and push
  discipline is identical, so no force-set can leak a duplicate dirty
  entry (INV-10 pins it).
- `index()`: bounds-checked Option; the two direct-indexing call
  sites (emit solver, set) each document why the check upstream
  already gated them, and both carry debug asserts that keep an
  accidental bypass loud.

## 3 - The live event loop read: hostile-input physics are bounded

- The main `while ctx.cloud.raining` loop checks the
  `GRACEFUL_SHUTDOWN` acquire-load first (the SIGTERM path - proven
  live by signal-storm leg), drains config events through the
  extractor modules, applies rebuilds, and exits on the `--duration`
  deadline via the already-captured `loop_now` (no extra
  `Instant::now()` on the exit path).
- NIGHT-frontier-Z5a: the per-frame event drain is wall-clock bounded
  (2 ms budget) - a hostile junk storm cannot spin the drain forever;
  overflow stays queued and drains across later frames. The
  input-flood torture leg is the empirical proof of exactly this
  fuse.
- The SIGTSTP suspend/resume terminal swap: the old terminal is
  marked externally-restored BEFORE reassignment so its Drop cannot
  emit a restore sequence that undoes the fresh terminal's init, and
  the resume path re-applies the pre-suspend termios snapshot
  byte-exactly. The suspend-resume torture leg (silenced stream,
  resumed repaint, deadline exit) exercises this entire seam live.

## 4 - Empirical battery at this head

| Suite | Result |
|---|---|
| full `cargo test` | **3131 passed, 0 failed**, 2 ignored (documented), 13.06s |
| `cargo test interactive` | 231 passed, 0 failed |
| `cargo test engine::cosmic_dragon_engine` | 872 passed, 0 failed |
| `cargo test cosmic_dragon_incubator` | 40 passed, 0 failed (gems-1) |
| `--doctor` | full diagnostics block, rc=0 |
| malformed config (`fps = "not-a-number"`) | fail-loud: names the field, the expected domain, prints the `--testconf` hint, **exit code 2** - no silent fallback-to-default path exists |
| `--bench-replay` x2 | identical pinned digests |

## 5 - Skipped and why

- The loom concurrency proof rides its own CI lane (cfg(loom) build);
  the sandbox lacks the nightly loom harness - CI-covered, green on
  this delta.
- No code changes were made in this cycle, so no benchmark A/B is
  required (docs-only commit).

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
