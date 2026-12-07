// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Chroma Dragon tests (Pattern C — dedicated tests/ subdir).
//!
//! Previously co-located as `chroma/color_detection_tests.rs` and
//! `chroma/lock_tests.rs`, loaded via `#[path]` from `chroma/mod.rs`
//! (Pattern B). Moved to a dedicated `tests/` subdir (Pattern C).

#[cfg(test)]
mod color_detection;
#[cfg(test)]
mod lock;
#[cfg(test)]
mod lock_inv13_19;
#[cfg(test)]
mod lock_inv20_z4a;
#[cfg(test)]
mod lock_inv22_z5b;
#[cfg(test)]
mod night_research1;
