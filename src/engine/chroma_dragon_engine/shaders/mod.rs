// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! # Chroma Dragon — Shaders
//!
//! Pure color-decision functions extracted from the Cosmic Dragon's
//! `cloud::render::DrawCtx::get_attr()` in Phase 2 of the Chroma Dragon
//! migration.
//!
//! ## Design
//!
//! Each shader is a free function `fn(shader: &ShaderCtx, …) -> (Color, bool)`
//! that takes a read-only borrow view of the per-frame inputs plus per-cell
//! coordinates. No allocation, no virtual dispatch, no trait objects — the
//! hot path is 100–300 calls/frame and must remain monomorphic and inlinable.
//!
//! ## Module layout
//!
//! | Module | Concern                                                          |
//! |--------|------------------------------------------------------------------|
//! | `base` | `ShaderCtx`, `CharLoc`, `resolve_cell_color()`, `color_uses_previous_palette()`, `TRAIL_EXP_LUT` |
//! | `transition` | Phase 5: `TransitionLTable`, `apply_l_smoothing()` — perceptual L smoothing at palette transition wave |
//!
//! Sub-modules: `base` (cell shader), `transition` (Phase 5/8 perceptual L
//! + chroma smoothing).
//!
//! The oklab/dither/halo/climate concerns live in
//! `chroma_dragon_engine/gradient/`, `chroma_dragon_engine/shaders/base/`,
//! and `chroma_dragon_engine/post/climate/` respectively — not under this
//! namespace.

pub(crate) mod base;
pub(crate) mod transition;
