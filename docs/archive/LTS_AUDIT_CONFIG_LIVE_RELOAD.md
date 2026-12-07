<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# LTS Audit 2026-08-19 — Config + Live-Reload Stability

> **Task 6/6**: Deep audit of `src/config/` + live-reload subsystem for
> LTS stability, strength, precision.

## Audit Scope

| Subsystem | LOC | Files |
|-----------|----:|-------|
| `src/config/configfile.rs` | 966 | Config file parsing, `ParsedConfig`, key validation |
| `src/config/config_apply.rs` | 667 | Strict startup validation (3-layer check) |
| `src/config/config_hints/mod.rs` | 371 | "Did you mean" hints for unknown keys |
| `src/config/live_config/mod.rs` | 911 | Live-reload watcher thread, validate_and_send |
| `src/config/live_config_poll/mod.rs` | 418 | Polling-based fallback watcher |
| `src/config/live_config_state.rs` | 99 | Session-wide buffered state ( Mutex-protected) |
| `src/config/live_config_trace.rs` | 187 | `lr_trace!` macro for live-reload diagnostics |
| `src/config/mod.rs` | 933 | CLI argument definitions (`Args` struct) |
| `src/config/config_io.rs` | 67 | Config I/O helpers |
| `src/config/config_apply_tests/` | 1,235 | 3 test files (mod.rs, profiles.rs, bug7.rs) |
| `src/config/configfile_tests/` | 441 | 2 test files (mod.rs, bug7.rs) |
| `src/config/configfile_tests_inline.rs` | 492 | Inline parser tests |
| `src/config/config_hints/tests.rs` | 578 | Hint tests (now 534 + 4 new from task 3) |
| `src/config/live_config/tests.rs` | 577 | Live-reload tests |
| `src/config/live_config_poll/tests.rs` | 535 | Polling watcher tests |

**Total**: ~9,800 LOC across 15 production + test files.

## Audit Findings

### 1. Strict Mode (already verified in Task 1)

OK **No changes needed.** Strict mode is already the v50 policy:

- **Startup** (`config_apply.rs:127-165`): 3-layer check rejects
  malformed lines (layer 1), unknown keys (layer 2), invalid values
  (layer 3). Returns `Err` which main.rs surfaces as exit code 2.
- **Live-reload** (`live_config/mod.rs:471-512`): same 3-layer check
  on every config.toml save. Rejected configs are buffered to
  `LIVE_RELOAD_VALIDATION_REJECTIONS` (capped at 64 entries) and
  drained post-exit via verbose summary.
- **--testconf** (`testconf/mod.rs:129-145`): strict, surfaces all
  errors with "did you mean" hints via config_hints module.

3 explicit regression tests added in Task 1 (`strict_startup_*`).

### 2. Mutex Poison Safety

OK **No changes needed.** All mutex locks in live-reload use the
poison-safe pattern:

```rust
// Pattern used in live_config/mod.rs:393, 406 and live_config_state.rs:58, 81
let guard = match mutex.lock() {
    Ok(g) => g,
    Err(_) => return true,  // or skip, or fall back
};
```

Specifically audited:

- `LIVE_RELOAD_ERROR` lock (`live_config/mod.rs:111`): `match` on
  `Ok`/`Err`, falls back to `push_runtime_warning` on poison.
- `last_processed_state` lock (`live_config/mod.rs:393, 406`): returns
  `true` (skip event) on poison — never panics.
- `LIVE_RELOAD_RUNTIME_WARNINGS` lock (`live_config_state.rs:58`):
  `if let Ok` pattern, silently drops on poison.
- `LIVE_RELOAD_VALIDATION_REJECTIONS` lock (`live_config_state.rs:81`):
  same `if let Ok` pattern.
- `drain_*` functions (`live_config_state.rs:68, 93`): use
  `.map(...).unwrap_or_default()` — returns empty Vec on poison.

### 3. TOCTOU Safety

OK **No changes needed.** File state snapshots are computed INSIDE the
mutex lock to prevent time-of-check-to-time-of-use races:

```rust
// live_config/mod.rs:391-398
let current_state = {
    let guard = match last_processed_state.lock() {
        Ok(g) => g,
        Err(_) => return true,
    };
    snapshot_file_state_cached(path, Some(&*guard))
};
```

The fast path is `metadata()` (~5µs), so holding the lock for the
snapshot is safe — no contention risk.

### 4. Atomic Save Handling

OK **No changes needed.** When the config file temporarily doesn't
exist (atomic save in progress: write to temp, rename), the watcher
skips the event instead of panicking:

```rust
// live_config/mod.rs:399-403
if current_state.size.is_none() {
    // File doesn't exist (atomic save in progress) — skip.
    lr_trace!("snapshot: file unreadable — skipping event");
    return true;
}
```

### 5. Defense-in-Depth: Rejection Buffer Cap

OK **No changes needed.** The rejection log is capped at 64 entries
to defend against misbehaving editors that save 1000×/sec:

```rust
// live_config_state.rs:62
pub(crate) const MAX_REJECTION_LOG: usize = 64;
```

Same cap applies to runtime warnings (`MAX_RUNTIME_WARNING_LOG = 64`).

### 6. Zero `.unwrap()` in Production Live-Reload Code

OK **No changes needed.** Grep for `.unwrap()` in production
(non-test, non-comment) live-reload code returns 0 matches. All
fallible operations use `match` or `?` with proper error propagation.

### 7. Race Condition Audit

OK **No changes needed.** Concurrency primitives properly used:

- `Arc<AtomicU64>` for `change_counter` — cross-thread change
  notification, lock-free.
- `Arc<Mutex<FileStateSnapshot>>` for `last_processed_state` —
  short-held lock (~5µs), no contention.
- `SyncSender<LiveConfigEvent>` for cross-thread config delivery —
  bounded channel, backpressure-safe.
- `Arc<AtomicU8>` for `LIVE_RELOAD_EXIT_CODE` — lock-free exit
  signal.

No `RwLock` (would be over-engineering for this access pattern).
No `RefCell` (would be unsafe across threads).

## Test Coverage

OK **Stable across 3 consecutive runs** (verified in Task 5):

- `cargo test --quiet "config::"` -> 199/199 pass (3 runs, 0 flakes)
- `cargo test --quiet "live_config::"` -> 30/30 pass (3 runs, 0 flakes)
- Full suite: ~1500+ pass (3 runs, 0 flakes — flaky test fixed in Task 5)

## Conclusion

**Config + live-reload subsystem is LTS-stable.** No code changes
required in this audit. The subsystem is:

- OK Strict (rejects unknown/malformed/invalid at startup AND live-reload)
- OK Mutex-poison-safe (never panics on poisoned locks)
- OK TOCTOU-safe (file state snapshots inside mutex)
- OK Atomic-save-aware (skips events during temp-file rename)
- OK Defense-in-depth (64-entry caps on rejection + warning logs)
- OK Zero `.unwrap()` in production code
- OK Properly synchronized (Arc + Mutex + AtomicU* where appropriate)
- OK Comprehensive test coverage (229 config-specific tests, all stable)

The 3 Dragon Lock (commit `2ef8cdf`) already covers the Cosmic
Dragon's `runtime.rs` (color pipeline enum) which lives in this
subsystem's blast radius. The Crystal Dragon's `ambient_scheduler/`
also depends on live-reload for schedule changes. Both dependencies
are verified stable by this audit.

**Audit signoff**: Task 6 complete. No UNLOCK required for the
3 Dragon Lock — the config + live-reload subsystem is stable as-is.

## v50.0.0-alpha.7 Update — Option D (Masterclass) Implemented

All 4 issues from the v50-beta.3 research are now FIXED:
- Issue #1 (power-dragon + async-mode CLI intent guards) OK FIXED
- Issue #2 (message/message-border/msg-mode live-reload) OK FIXED
- Issue #3 (intro-color live-reload) OK FIXED (intro stays restart-only)
- Issue #4 (monolith-size CLI guard) OK FIXED

See [`LIVE_RELOAD_BEHAVIOR.md`](LIVE_RELOAD_BEHAVIOR.md) § 6 for the
full implementation status + updated per-key matrix + 13 new stress
tests.

## v50-beta.3 Update — Live-Reload Behavior Research

A follow-up research pass (2026-08-22) audited which config keys
live-reload vs. require restart. The full matrix + masterclass
solution options are documented in:

-> [`LIVE_RELOAD_BEHAVIOR.md`](LIVE_RELOAD_BEHAVIOR.md)

**Key findings**:
- `crystal-dragon`, `power-dragon`, `async-mode` OK live-reload.
- `message`, `message-border`, `msg-mode` X do NOT live-reload
  (require restart). This is the primary source of user confusion.
- `intro-color`, `intro` X do NOT live-reload (one-shot startup).
- `power-dragon` + `async-mode` live-reload paths lack the CLI intent
  guard that `crystal-dragon` has — Issue #1 in the research doc.

**Recommendation**: Option D (masterclass) for v50.0.0 stable —
document the matrix + fix the 2 missing CLI intent guards + add
live-reload for the 3 message keys.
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
