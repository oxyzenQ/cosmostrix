// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! # Cosmic Dragon Egg — Experimental Benchmarks
//!
//! Standalone benchmarks that probe the cost of low-level operations
//! (syscalls, allocator behavior, cache effects) to inform future
//! optimization decisions. Each module is `#[cfg(test)]`-gated and
//! compiles only under `cargo test`.
//!
//! ## Inhabitants
//!
//! - [`io_uring_rejected`] — measures `write()` syscall overhead and computes
//!   what io_uring would theoretically save at cosmostrix's 60 FPS write rate.
//!   Verdict: io_uring is NOT worth it at 60 writes/sec — the overhead of
//!   adding the `io_uring` crate + async runtime exceeds the ~54µs/sec savings.
//!   Renamed in v30 from `io_uring.rs` to make the conclusion visible in the
//!   file name itself. (Unix-only — uses `libc::write` to `/dev/null`.)
//! - [`threshold_sweep`] — measures whether the optimal `DIRTY_THRESHOLD_RATIO`
//!   varies across terminal sizes. Verdict: the crossover is size-independent
//!   (linear cost model), so a static bump from `const = 3` to `const = 8`
//!   captures the crossover without adaptive `match` logic.
//!
//! ## Policy
//!
//! Cosmic Dragon-egg benchmarks are honest experiments: they measure, report
//! findings, and inform decisions. They do NOT become production code paths.
//! When an experiment concludes, its findings are documented in
//! `docs/archive/cosmic_dragon/FINDINGS.md` and the benchmark itself stays here as a
//! reproducible record.

#[cfg(all(test, unix))]
pub mod io_uring_rejected;

#[cfg(test)]
pub mod threshold_sweep;
