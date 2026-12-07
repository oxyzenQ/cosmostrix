// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Cosmic Dragon Engine tests (Pattern C — dedicated tests/ subdir).
//!
//! Previously co-located as `cosmic_dragon/lock_tests.rs`, loaded via
//! `#[path]` from `cosmic_dragon/mod.rs` (Pattern B). Moved to a
//! dedicated `tests/` subdir (Pattern C).

#[cfg(test)]
mod alloc_ledger;
// The emission conformance law (night-netrunner-Z2, the zelynic Z10
// shape): a strict VT model applied to the shipped diff solver's
// emission stream must reconstruct the target screen — the semantic
// half of the certificate INV-22's byte economy cannot see. Lemma-
// decomposed (L1 reconstruction / L2 idle identity / L3 payload
// accounting) per the Z12 lesson, with its own regression store.
#[cfg(test)]
mod emission_conformance;
// The emission-minimality certificate (INV-22, night-frontier-Z9-C):
// the shipped diff solver and the lean writer bound against an
// independent law reference — pure frame math, cross-architecture-safe
// by construction (no OS surface) — compiled on every host.
#[cfg(test)]
mod emission_ledger;
// The fault-floor ledger reads /proc/thread-self/stat - a Linux 4.1+
// contract surface (the kernel-floor family is Linux-anchored; see
// the module docs). The gate IS the honest scope: other hosts keep
// the INV-18 allocator ledger only.
#[cfg(all(test, target_os = "linux"))]
mod fault_ledger;
// The information ledger (INV-21, night-frontier-Z9): the field's
// per-style entropy and Gini bands, cross-architecture-safe by
// construction (no OS surface, pure frame math) — compiled on every
// host.
#[cfg(test)]
mod info_ledger;
#[cfg(test)]
mod lock;
// The production-draw zero-alloc ledger (INV-25, night-netrunner-Z1):
// the production emission window the --bench-scene production-draw
// benchmark measures, pinned at zero steady-state heap events — pure
// counting-allocator math, cross-architecture-safe by construction.
#[cfg(test)]
mod production_alloc_ledger;
