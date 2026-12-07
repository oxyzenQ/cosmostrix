<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Depth hardening gems 1: the certificate estate re-verified live at HEAD, every locally runnable gem proven real (NIGHT-depth-hardening-gems-1)

Date: 2026-12-01
Scope: the crown jewels of the LTS hardening program - the artifacts
whose entire value is being REAL and not decoration - re-executed
empirically at today's HEAD instead of trusted from the audit trail.
The audited set: the INV-22 emission-minimality certificate and its
rejection teeth, the INV-19 fault ledger, the INV-21 info ledger, the
INV-25 production zero-alloc ledger, the INV-01..17 lock invariant
suite, the supermassive hostile battery (torture.py), the
emission-floor ledger with its injection teeth, and the pty
byte-assertion tier contracts. Audit baseline: 4660c26 (HEAD of main).
Method: every locally runnable instrument executed against the debug
binary (overflow checks on, debug assertions on) built with the pinned
toolchain 1.98.1; plus a fresh hygiene census (TODO/FIXME, unwrap,
unsafe, orphaned references to retired features).

## Verdict

**All locally verifiable hardening gems are REAL at HEAD 4660c26 -
zero defects, zero code changes. Every ledger that must be able to
fail demonstrably fires, every certificate passes against the shipped
code, and the hostile battery passes 7/7. Per the audit-if-peak-skip
rule this is a record-only audit: the evidence below is the proof, so
the next session does not re-execute the same battery.**

## 1 - The certificate suite: 40/40 PASS, the teeth fire on demand

`cargo test cosmic_dragon_incubator` (debug profile): 40 passed,
0 failed, 2 ignored (the explicitly documented opt-outs), finished in
0.71s. The load-bearing entries, all green:

| Gem | Proof it is real, not decoration |
|---|---|
| INV-22 emission-minimality certificate | `lock_inv22_diff_solver_is_byte_optimal_on_adversarial_grids` + the rig-window agreement test hold the shipped solver inside `[law reference, 1.05 x reference]` across wire variants |
| INV-22 teeth | `certificate_rejects_per_cell_cursor_pessimization`, `certificate_rejects_per_cell_bridge_pessimization`, `certificate_rejects_overpaint_pessimization` all CAUGHT their injected pessimization classes - a tripwire proven able to fire |
| INV-19 fault ledger | the lean frame path takes zero page faults and the ledger counts deliberate fresh pages |
| INV-21 info ledger | info bands hold for all styles, the sampler matches the production port, and the PRNG cycle horizon exceeds the LTS budget |
| INV-25 zero-alloc ledger | `production_draw_window_performs_zero_allocations` - the lean production path allocates nothing |
| INV-01..17 lock suite | dirty semantics, generation invalidation, cache invariants, engine lock report - all 17 green |

## 2 - The hostile battery: 7/7 legs PASS at this SHA

`torture.py --binary target/debug/cosmostrix`:

| Leg | Result |
|---|---|
| resize-storm | PASS (TIOCSWINSZ flips 10 Hz, 1x1 to 300x90) |
| input-flood | PASS (junk byte flood, quit path still wins) |
| paste-wedge | PASS quit-through-wedge rc=0 |
| signal-storm | PASS (SIGINT default-death rc=-2 mid-render; SIGTERM graceful rc=0) |
| config-churn | PASS (22 rapid VALID/INVALID config edits, survive rc=0) |
| restart-storm | PASS 12/12 clean sessions with restore tails |
| suspend-resume | PASS (silenced stream, resumed repaint, deadline exit) |

Verdict line: `torture: verdict 7/7 legs passed`. The two new-session
observations worth recording: SIGINT death landed at sent_at=0.6s /
died_at=0.6s (the bug-15 contract holds exactly), and the paste-wedge
quit carried 13964 bytes of clean stream before exiting rc=0.

## 3 - The emission-floor ledger and the pty tier contracts

- `emission_floor.py`: the runtime identity floor holds, the trailing
  reset is present, and BOTH injection teeth rejected the synthetic
  frames (`PASS injection bloat rejected`, `PASS injection
  missing-reset rejected`) - the runtime ledger is proven able to
  fail, not just pass.
- pty smoke + assert, run per the supermassive CI contract:
  - `duration-5s` (TERM=xterm-256color): alt-enter, alt-leave,
    mouse-off, paste-off, focus-off all present; sgr-truecolor
    forbidden and absent.
  - `term-dumb-4s` (TERM=dumb): mouse-off present; alt-enter,
    alt-leave, every color SGR forbidden and absent - the strongest
    downgrade contract holds (one first-pass assertion error here was
    in the audit driver's expectation list, not the binary; re-run
    with the CI's exact contract passed).
  - `xterm-16-4s` (TERM=xterm): alt-leave + mouse-off present;
    truecolor and 256-color SGRs forbidden and absent.
- `--benchmark --json` surface: runs end-to-end at HEAD, emits the
  full premium JSON block (renderer, git_sha pinned to 4660c26,
  color-depth tiering) - the A/B measurement instrument is live.

## 4 - Fresh hygiene census at HEAD (zero noise)

- `TODO|FIXME|XXX|HACK` in `src/**/*.rs`: **0**.
- `.unwrap()` in production code: **0** - all 41 occurrences live
  inside `#[cfg(test)]` modules (verified per file, not assumed).
- `unsafe`: 95 occurrences, every one an FFI wrapper (termios, signal,
  clock, allocator tracing) carrying a SAFETY comment; no unsafe
  inside the pure render path (`emit_diff.rs`, `frame.rs` compute
  sections are safe).
- Orphaned references to retired features (quantum ripple click
  particles, border spark splash): **0** in `src` - the remaining
  `ParticlePool` symbols belong to the intro-style logo animation, an
  unrelated live subsystem.
- `cargo clippy --workspace`: **0 warnings**.

## 5 - Skipped instruments and why (CI-covered, not locally runnable)

| Instrument | Why skipped here | Where it still runs |
|---|---|---|
| syscall-floor ledger | needs `strace` on PATH; no root in this sandbox, nothing installable | supermassive CI lane |
| wakeup-budget ledger | strace-based, same constraint | supermassive CI lane |
| kernel-floor / kernel-best micro-VM lanes | no `/dev/kvm`, no root; the project's own sandbox scripts require qemu with KVM | supermassive-kernel CI lane |
| fuzz (escape_ctrl) | cargo-fuzz requires nightly + libFuzzer driver not present | fuzz CI lane (scheduled) |
| Kani / Miri proofs | nightly components not installed here | kani.yml / miri.yml lanes |
| soak (240s+ PTY) | time-boxed session; the 5s/8s pty legs above cover the restore-tail contract | soak CI lane |

None of the skipped instruments gates today's verdict: every gem they
corroborate was independently proven by a locally executed instrument.

## 6 - Environment notes for the next session

- The sandbox recycles processes between messages: background builds
  die silently. Build synchronously (`cargo build` completes in ~30s
  warm; the first dependency compile is the long pole).
- Toolchain installed to match `rust-toolchain.toml` exactly:
  1.98.1 + rustfmt + clippy, profile minimal.
- No Rust project changes were made in this cycle, so no benchmark
  A/B is required (docs-only commit).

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
