// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Crystal Dragon Engine — ambient intelligence for palette drift and
//! time-of-day scene scheduling.
//!
//! ## Subsystems
//!
//! ### 1. Palette drift (CPU/CLOCK → theme)
//!
//! Maps system state (CPU usage or wall-clock time) to a point (1–99),
//! classifies the point into a temperature group (Cold / Medium / Hot),
//! and selects a color theme from that group via probabilistic weighted
//! selection (calc-v1). The selected theme is handed to the Chroma Dragon
//! engine for a smooth 300 ms OKLab wave transition.
//!
//! ### 2. Ambient scheduler (time-of-day → scene)
//!
//! Time-of-day scene switches via `ambient.HH-MM = <scene>` in config.toml.
//! Fires at scheduled times, applies scene+palette, locks Crystal Dragon
//! drift while active. User overrides (`c`/`x` keys) clear the lock;
//! auto-snapback restores it after idle.
//!
//! ## Architecture
//!
//! | File | Role |
//! |------|------|
//! | `crystal_dragon_control` | Config struct + defaults (polling interval, sensor mode, calc method) |
//! | `sensor` | CPU sampling (sysinfo/procfs) + CLOCK fallback (UTC time-based) |
//! | `palette_groups` | 44 themes partitioned into Cold(14) / Medium(14) / Hot(14) + Reserved(2) |
//! | `point_system` | calc-v1: probabilistic weighted theme selection within a group |
//! | `ambient` | Time-of-day schedule types, parsing, validation, startup apply |
//! | `ambient_scheduler` | Background thread that fires schedule entries |
//! | `ambient_diag` | Diagnostics counters (exit summary) |
//!
//! ## Owner decisions
//!
//! - Option A (Silent-Elegant): no HUD indicator, no verbose logging of drift events
//! - calc-v1: probabilistic weighted selection (not pattern-based calc-v2)
//! - Polling 60 s: sensor sampling every 60 seconds
//! - CPU primary, CLOCK fallback when CPU sampling is unsupported
//!
//! ## Point system
//!
//! ```text
//! Points 1–33  → Cold group  (cool, calm, serene)
//! Points 34–66 → Medium group (balanced, green/purple)
//! Points 67–99 → Hot group   (warm, fiery, energetic)
//! ```
//!
//! CPU usage maps via a sqrt curve to the 1–99 point range:
//! ```text
//! point = clamp(1, 99, round(sqrt(cpu_percent) * 9.9))
//! ```
//! This spreads cosmostrix's typical low CPU (0.5–8%) across the full
//! Cold group range, and makes Medium (greens/purples) reachable at
//! ~12% CPU, Hot (yellows/reds/fire) at ~50% CPU.
//!
//! When CPU is unavailable (CLOCK fallback), the point is derived from
//! UTC hour + minute so the terminal still drifts through the day:
//! ```text
//! point = clamp(1, 99, round((hour * 4.125 + minute * 0.06875)))
//! ```
//! This produces low points in early morning, high points in the afternoon.

//! night-frontier-Z5c: this tree is compiler-forbidden unsafe —
//! `#![forbid(unsafe_code)]` turns the no-unsafe-in-renderer law into a
//! build error. The audited OS boundary (raw fd I/O, libc calls,
//! signal plumbing) lives OUTSIDE these trees (clock/, platform/,
//! interactive/watchdog.rs, the cosmic engine's terminal/ recovery
//! ladder) and is pinned line-by-line by the unsafe-census gate
//! (scripts/gates/unsafe-census.py).

#![forbid(unsafe_code)]

pub(crate) mod ambient;
pub(crate) mod ambient_diag;
pub(crate) mod ambient_scheduler;
pub(crate) mod crystal_dragon_control;
pub(crate) mod palette_groups;
pub(crate) mod point_system;
pub(crate) mod sensor;

pub(crate) use crystal_dragon_control::CrystalDragonControl;
pub(crate) use sensor::CrystalDragonSensor;
