// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Physarum slime-mold trail-field rain style + extracted helpers.
//!
//! Layout (mirrors the monolith family split):
//! - `physarum.rs` - stigmergic sense/decide/move/deposit +
//!   trail decay core.
//! - `physarum_helpers.rs` - trail sampling, render/level helpers,
//!   deterministic tie-break rolls, test hooks.

pub(crate) mod physarum;
pub(crate) mod physarum_helpers;

pub(crate) use physarum::{PhysarumRain, PhysarumRandom, PhysarumSpawnParams, PhysarumStep};
