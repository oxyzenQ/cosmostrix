// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! # Central Control — Dragon Power
//!
//! Single source of truth for every power management, performance
//! adaptive, and thermal/perf threshold parameter. This is the
//! plug-and-play control file for the entire power stack — modeled
//! after `central_control_rains.rs` for rain visuals.
//!
//! ## Scope
//!
//! Every constant in this file directly controls *how cosmostrix
//! manages power, performance, and adaptive behavior*. Anything that
//! affects FPS detection, perf_pressure accumulation, self-healer
//! thresholds, idle tiers, endurance health scoring, xterm.js byte
//! budgets, or fd health probes lives here. Non-power constants
//! (terminal limits, density sizing, rain visuals) stay in
//! `constants.rs` / `central_control_rains.rs`.
//!
//! ## How to fine-tune
//!
//! 1. Find the section you want to adjust below.
//! 2. Change the value(s).
//! 3. `cargo build --release` — that's it.
//!
//! All consumers reference `crate::constants::*` which re-exports
//! everything from this module via `pub use central_control_power_dragon::*;`.
//! No call-site changes needed when tuning.
//!
//! ## Feature inventory (12 features)
//!
//! | #  | Feature                    | Main file                       | Modifies                       |
//! |----|----------------------------|---------------------------------|--------------------------------|
//! | 1  | crystal-dragon            | crystal_dragon_engine/          | ambient palette drift          |
//! | 2  | dynamic-default-fps       | termdetect/, main.rs            | target_fps                     |
//! | 3  | xterm.js cap + Tier 2     | termdetect/, tier2.rs           | target_fps + ANSI bytes        |
//! | 4  | adaptive throttling       | event_loop.rs, activity.rs      | frame_period (idle × 0.5)      |
//! | 5  | phase predictor (P1)      | adaptive.rs                     | is_idle (OR'd with reactive)   |
//! | 6  | adaptive resync (P2)      | adaptive.rs                     | resync interval (20s/60s/120s) |
//! | 7  | reclaim state (P4)        | adaptive.rs                     | madvise(MADV_DONTNEED)         |
//! | 8  | endurance health (P5)     | adaptive.rs                     | score (RSS+jitter+ctxt)        |
//! | 9  | performance self-healer   | adaptive.rs, event_loop.rs      | scene + force_draw + madvise   |
//! | 10 | ambient scheduler         | ambient.rs, ambient_scheduler.rs| scene + palette                |
//! | 11 | climate post-FX           | chroma/post/climate.rs          | per-cell RGB + spawn_scale     |
//! | 12 | perf_pressure pipeline    | event_loop.rs, cloud/rain.rs    | spawn + sim + glitch + vignette|
//!
//! ## Clash zones (5 high-risk areas)
//!
//! These are areas where multiple writers compete for the same resource
//! without a coordinator. The PowerThresholds struct below is the first
//! step toward centralizing them.
//!
//! 1. FPS / frame_period — 4 independent writers (dynamic-default-fps,
//!    xterm.js cap, adaptive throttling, self-healer via low-power scene,
//!    ambient via scene). See the FPS Precedence Chain doc in
//!    `termdetect/mod.rs` for the resolution order.
//!    audit note (FPS-F2/F3): the "self-healer via low-power
//!    scene" and "ambient via scene" writers do NOT actually write
//!    `target_fps` at runtime — `Cloud::apply_scene_runtime` only applies
//!    `rain_style/color/charset/speed/density/glitch_level`, NOT `fps`.
//!    Scene-level `fps =` is startup-only by design. The CPU shed
//!    from a self-healer downgrade to "low-power" comes from
//!    `speed=5`+`density=0.45`+`glitch_level=None`, not from `fps=30`.
//!    This is intentional — letting the self-healer override the user's
//!    `--fps` would create a precedence ambiguity (which user intent
//!    wins?). The runtime layers (idle factor, pause period) are the
//!    only runtime FPS modifiers.
//! 2. Scene / palette — 2 writers (crystal-dragon, self-healer
//!    downgrade, ambient scheduler). scene_generation counter is reactive
//!    guard, not a mutex.
//! 3. Spawn rate / density — 4 layered multipliers in cloud/rain.rs
//!    (perf_pressure clamp → entropy → profile → gust → storytelling →
//!    resume_blend → glyph_entry_ramp). None are aware of each other.
//! 4. Kernel memory (madvise) — 2 writers (reclaim state rate-limited
//!    1h, self-healer P2 bypass cooldown). Self-healer can defeat
//!    rate-limiting purpose.
//! 5. Per-cell color — 2 writers (climate always-on + atmospheric
//!    post-FX). Compose multiplicatively, interaction undocumented.
//!
//! ## Section map
//!
//! | Section                        | Controls                                          |
//! |--------------------------------|---------------------------------------------------|
//! | Perf pressure pipeline         | Increment, decay, spawn factor, classification    |
//! | Idle tiers                     | Threshold, FPS factor, resync intervals           |
//! | Self-healer (P1 + P2)          | Pressure thresholds, downgrade/restore windows    |
//! | Endurance health (P5)          | Investigate threshold, cooldown                   |
//! | Pause / shutdown               | Pause period, shutdown timeout                    |
//! | Stuck-cell sweep (P4)          | Sweep interval, max-per-sweep                     |
//! | FD health probe (P5)           | Probe interval                                    |
//! | xterm.js Tier 2                | Byte budget, window, RIS reset, hard ceiling      |
//! | PowerThresholds struct         | Grouped thresholds for PowerManager                |
//!
//! ## Calibration history
//!
//! - (power audit consolidation): extracted all power management
//!   constants from `constants.rs` into this file. Established single
//!   source of truth. Added `PowerThresholds` struct as the foundation
//!   for a future `PowerManager` coordinator that will own all signal
//!   sampling and expose unified `effective_pressure` / `effective_fps`
//!   / `is_idle` APIs.
//! - (Phase 2 migration): behavior code moved from
//!   `src/interactive/adaptive.rs` into submodules of this directory.
//!   Each submodule owns one subsystem (phase_predictor, reclaim_state,
//!   endurance_health, self_healer). `interactive/adaptive.rs` becomes
//!   a thin re-export shim. Layout mirrors `central_control_rains.rs`.
//! - (Phase 3 PowerManager): `power_manager` submodule added.
//!   `PowerManager` is the unified coordinator owning `perf_pressure`
//!   accumulation, `is_idle` detection, and effective FPS resolution.
//!   Exposes `effective_pressure()` / `effective_fps()` / `is_idle()`
//!   as the single read APIs for downstream consumers. Thermal guard
//!   (feature #13) is implemented as INPUT to `effective_pressure()`.

// ─── Behavior submodules ────────────────────────────────────────────────────
//
// Each submodule owns one adaptive subsystem. They are declared here so
// `crate::central_control_power_dragon::*` re-exports their public items
// to all consumers via `crate::constants::*` (which itself re-exports
// this module).

mod endurance_health;
mod phase_predictor;
mod power_manager;
pub(crate) mod reader_cost;
mod reclaim_state;
mod self_healer;
mod thermal_sampler;

pub(crate) use endurance_health::*;
pub(crate) use phase_predictor::*;
pub(crate) use power_manager::*;
pub(crate) use reclaim_state::*;
pub(crate) use self_healer::*;
pub(crate) use thermal_sampler::*;

#[cfg(test)]
#[path = "../../test/central_control_power_dragon/audit_tests.rs"]
mod audit_tests;

// ─── Perf pressure pipeline ─────────────────────────────────────────────────
//
// perf_pressure is a 0.0–1.0 scalar tracking how overloaded the renderer
// is relative to the target frame period. It accumulates on overshoot
// frames (work_s > frame_period_s) and decays on normal frames. Fed into:
//   - adaptive density throttle (v80.0.0-beta.1 owner masterclass — see
//     `central_control_rains::compute_spawn_scale`: banded curve with the
//     configured density as ceiling; replaces the v50 linear
//     PERF_PRESSURE_SPAWN_FACTOR 0.75/0.9 spawn-scaling curve)
//   - self-healer P1 (downgrade/restore scene)
//   - self-healer P2 (health mitigation)
//   - perf stats summary (low/medium/high classification)

/// Performance pressure increment per overshoot frame.
pub(crate) const PERF_PRESSURE_INCREMENT: f32 = 0.25;

/// Performance pressure decay per normal frame.
pub(crate) const PERF_PRESSURE_DECAY: f32 = 0.02;

/// Perf-pressure classification threshold: below this = "low" pressure.
/// Used in the post-run perf report to bucket the average pressure into
/// low/medium/high. 0.05 = 5% average overshoot.
pub(crate) const PERF_PRESSURE_CLASS_LOW: f64 = 0.05;

/// Perf-pressure classification threshold: below this = "medium" pressure.
/// 0.30 = 30% average overshoot — sustained mild overload. Above = "high".
pub(crate) const PERF_PRESSURE_CLASS_MEDIUM: f64 = 0.30;

// ─── Output drain backoff (S-master-HUNT-23) ─────────────────────────────────
//
// The output side of the renderer was OPEN-LOOP before HUNT-23: the frame
// pacing (`effective_fps`) responded to pause and idle, but never to the
// terminal's actual drain rate. On CPU-rendered terminals (VTE, foot at
// fullscreen), cosmostrix's ANSI byte rate can exceed what the terminal
// drains, the PTY buffer fills, and the frame's flush() syscall blocks
// until the terminal catches up — freezing input processing, particles,
// and everything else in between. The sim-time dilation (max_sim_delta)
// and the spawn throttle reduce the PRODUCED bytes, but nothing paced the
// OUTPUT cadence itself.
//
// The drain backoff closes that loop: write latency overshoot (measured
// per drawn frame, content write + flush syscall) raises `drain_backoff`,
// which scales the effective FPS down toward the terminal's sustainable
// rate; clean writes decay it back toward full speed. Gated on
// power_dragon for consistency with the idle FPS reduction (owner Option
// D contract: adaptive cadence protection is user-switchable).

/// Maximum fraction of base FPS the drain backoff can remove.
/// 0.75 → the floor is 25% of base (144→36, 60→15 FPS). Combined with the
/// sim-time dilation and the spawn throttle, this is enough headroom to
/// match any terminal that can drain at least a quarter of the attempted
/// byte rate; terminals slower than that are paced by the (now bounded)
/// blocking flush itself.
pub(crate) const OUTPUT_DRAIN_BACKOFF_MAX: f64 = 0.75;

/// Drain backoff rise per unit of write overshoot per frame.
/// A fully blocked flush (write_overshoot = 2.0) engages the maximum
/// backoff in ~10 frames (~170 ms at 144 FPS) — fast enough to interrupt
/// a congestion spiral before the self-healer's 30 s windows matter.
pub(crate) const OUTPUT_DRAIN_BACKOFF_RISE: f32 = 0.05;

/// Drain backoff decay per clean-write frame. Slow on purpose (full
/// recovery ≈ 500 frames ≈ 8 s at 60 FPS): prevents flapping on
/// alternating fast/slow frames and gives the terminal time to prove
/// sustained drain headroom before cadence returns to full speed.
pub(crate) const OUTPUT_DRAIN_BACKOFF_FALL: f32 = 0.002;

/// Absolute FPS floor under full drain backoff. Never raises the target
/// above a user-configured base below this (the floor is
/// `min(this, base_target_fps)`).
pub(crate) const OUTPUT_DRAIN_FPS_FLOOR: f64 = 12.0;

/// Time constant (seconds) of the visual-pressure EMA
/// (NIGHT-hunter-2, 2026-09-04).
///
/// `perf_pressure` is a fast-attack control signal: a saturated PTY can
/// drive write-overshoot to 2.0, and `PERF_PRESSURE_INCREMENT` (0.25) then
/// pins raw pressure at 1.0 within 2-4 frames. That is correct for the
/// CONTROL side (drain pacing, self-healer, P2 congestion guard) — those
/// consumers must react before the pipe spirals. But the VISUAL side was
/// reading the same raw value, and the two sides want different clocks:
///
/// - The pressure spikes of output congestion last ~0.5-2 s (measured on
///   a rate-limited PTY: pressure strobes 0.0 to 1.0 with a ~1-2 s period
///   while the drain loop hunts). Feeding that waveform straight into
///   `cloud.set_perf_pressure` made every visual subsystem strobe with it:
///   the phosphor decay pass skipped/resumed 9 times in 45 s (each resume
///   re-rendering the whole aged afterglow set at once — the owner's
///   "glitch rain shift"), the spawn scale thinned and refilled, glitch
///   spans toggled, and the sim cap clamped droplet clocks into
///   lag-then-catch-up wobble.
/// - The protections those thresholds exist for (VTE stale trails,
///   xterm.js backlog) develop over TENS of seconds. They do not need
///   sub-second reactions — they need the signal to still be there after
///   a few seconds of sustained congestion.
///
/// The EMA answers both: with tau = 2.5 s, a sustained full-pressure burst
/// crosses 0.35 (glitch gate) at ~1.1 s, 0.50/0.70 (phosphor skip
/// hysteresis) at ~1.7/3.0 s, and saturates ~0.98 by 10 s — so sustained
/// congestion still fully engages every protection. A 1.5 s transient
/// spike peaks at ~0.45 and a 0.5 s spike at ~0.18: below every visual
/// threshold, invisible. The raw control signal is untouched.
pub(crate) const VISUAL_PRESSURE_EMA_TAU_SECS: f32 = 2.5;

// ─── Idle tiers ──────────────────────────────────────────────────────────────
//
// When no user input arrives for IDLE_THRESHOLD_SECS, the renderer enters
// idle mode: frame_period is multiplied by IDLE_FPS_FACTOR (0.5 = half
// FPS), and the resync interval climbs through three tiers (20s → 60s →
// 120s) based on how long the idle has lasted. Any input instantly
// restores full performance.

/// Seconds of no user input before entering idle mode. In idle mode the
/// effective FPS target is reduced to conserve CPU/battery, and
/// atmospheric subsystem tick rates are lowered.
pub(crate) const IDLE_THRESHOLD_SECS: f64 = 30.0;

/// Idle threshold for the ambient scheduler's auto-snapback. After
/// the user presses `x`/`c`/`s` (manual override) and is then idle for
/// this many seconds, the event loop automatically re-applies the current
/// ambient phase — no manual shortcut, no new CLI flag.
///
/// Why 30s: long enough that an active user cycling through scenes won't
/// be interrupted, short enough that a user who pressed `x` to peek then
/// walked away gets ambient back within half a minute. To tune, edit this
/// constant and rebuild — `cargo build --release`.
///
/// See `src/interactive/event_loop.rs` (auto-snapback block) and
/// `src/interactive/input.rs::try_auto_snapback`.
pub(crate) const AUTO_SNAPBACK_DELAY_SECS: f64 = 30.0;

/// Effective FPS multiplier while idle. 0.5 = 30 FPS at 60 target.
/// Raised from 0.25 (v25) to keep phosphor decay visually smooth.
pub(crate) const IDLE_FPS_FACTOR: f64 = 0.5;

/// Wall-clock interval for one-shot full redraws while idle. Keeps
/// terminal/compositor state synchronized when idle FPS makes frame-count
/// drift correction too sparse.
pub(crate) const IDLE_REDRAW_RESYNC_INTERVAL_SECS: f64 = 20.0;

/// One hour in seconds — boundary between standard and 1-hour idle tier.
pub(crate) const SECS_PER_HOUR: f64 = 3600.0;

/// Four hours in seconds — boundary between 1-hour and 4-hour idle tier.
pub(crate) const SECS_PER_4_HOURS: f64 = 14400.0;

/// Resync interval (seconds) for 1–4 hours of sustained idle.
/// 3× reduction from the standard 20s interval.
pub(crate) const IDLE_RESYNC_TIER_2_SECS: f64 = 60.0;

/// Resync interval (seconds) for >4 hours of sustained idle.
/// 6× reduction from the standard 20s interval.
pub(crate) const IDLE_RESYNC_TIER_3_SECS: f64 = 120.0;

// ─── Self-healer P1 + P2 ─────────────────────────────────────────────────────
//
// P1 — Auto scene downgrade: when perf_pressure stays high for a sustained
//      window, switch to a lighter scene (low-power) to shed load. When
//      pressure recovers for a sustained window, restore the prior scene.
//
// P2 — Endurance-health mitigations: when the EnduranceHealth score
//      (RSS variance + frame work utilization + context switches) drops
//      into the "investigate" band, trigger an immediate frame
//      invalidate + memory reclaim hint to clear potential stuck state.
//      (HUNT-23: the frame signal is utilization, not absolute ms, and
//      the frame invalidate is skipped under output congestion — see
//      self_healer.rs + event_loop_self_heal.rs.)

/// perf_pressure threshold above which sustained-pressure accumulation
/// counts toward the auto-downgrade trigger. Set below the phosphor skip
/// gate (0.7) so the downgrade fires before visual quality degrades.
pub(crate) const SELF_HEAL_PRESSURE_HIGH: f32 = 0.6;

/// perf_pressure threshold below which sustained-pressure recovery counts
/// toward the auto-restore trigger. Hysteresis gap (0.6 → 0.3) prevents
/// oscillation when pressure hovers near the boundary.
pub(crate) const SELF_HEAL_PRESSURE_LOW: f32 = 0.3;

/// Seconds of sustained high perf_pressure before auto-downgrade fires.
/// 30s rides out transient spikes (compile jobs, window drags) but catches
/// genuine sustained overload before the user kills the process.
pub(crate) const SELF_HEAL_DOWNGRADE_SECS: f64 = 30.0;

/// Seconds of sustained low perf_pressure before auto-restore fires.
/// Deliberately longer than the downgrade window (60s vs 30s) to give the
/// restored scene a stable runway. Prevents flapping under borderline load.
pub(crate) const SELF_HEAL_RESTORE_SECS: f64 = 60.0;

/// EnduranceHealth score below which immediate mitigations fire.
/// Matches the "investigate" band from EnduranceHealth::classification().
pub(crate) const SELF_HEAL_HEALTH_INVESTIGATE: f64 = 60.0;

/// Minimum seconds between consecutive health-triggered mitigations.
/// 30s cooldown prevents a persistently unhealthy process from
/// force-redrawing every recompute cycle (≈1s).
pub(crate) const SELF_HEAL_HEALTH_COOLDOWN_SECS: f64 = 30.0;

// ─── Pause / shutdown ────────────────────────────────────────────────────────

/// Pause polling period in milliseconds. When cloud.pause is true, the
/// frame_period is replaced with this value (250ms = 4 FPS).
pub(crate) const PAUSE_PERIOD_MS: u64 = 250;

/// Graceful shutdown timeout in seconds (force-exit if flush blocks).
pub(crate) const SHUTDOWN_TIMEOUT_SECS: u64 = 2;

/// Monotonic clock jump guard: skip frame if elapsed exceeds this.
pub(crate) const CLOCK_JUMP_GUARD_SECS: f64 = 10.0;

// ─── P3: stdout /dev/tty fallback ────────────────────────────────────────────

/// Maximum consecutive /dev/tty fallback recoveries before propagating
/// the underlying stdout error. Defensive bound against pathological loops.
#[cfg(unix)]
pub(crate) const STDOUT_FALLBACK_MAX_RECOVERIES: u32 = 3;

// ─── P4: stuck-cell sweep ────────────────────────────────────────────────────

/// Frames between stuck-cell sweeps. 600 frames ≈ 10s at 60 FPS.
/// NIGHT-hunter-17: reduced from 3600 (60s) to 600 (10s). The old 60s
/// interval relied on the full-redraw to catch most stuck cells between
/// sweeps, but HUNT-27's cell-level skip in the full-redraw path means
/// unchanged cells are skipped — stuck cells (whose frame content
/// matches last frame's screen) are never cleared by the full redraw.
/// The sweep is now the ONLY mechanism that clears stuck cells, so it
/// must run more frequently. 10s is short enough that the owner won't
/// perceive stuck cells as "permanent" but long enough to avoid
/// measurable overhead (O(W×H + droplets) ≈ 12K ops every 10s).
pub(crate) const STUCK_CELL_SWEEP_INTERVAL_FRAMES: u64 = 600;

/// Maximum stuck cells the sweep clears per pass. Prevents a pathological
/// case (e.g., after a resize race) from clearing tens of thousands of
/// cells in one sweep. The next full redraw catches the rest.
pub(crate) const STUCK_CELL_MAX_PER_SWEEP: usize = 256;

// ─── P5: fd health probe ─────────────────────────────────────────────────────

/// Frames between proactive stdout fd health probes. 600 frames ≈ 10s
/// at 60 FPS. Matches the P4 stuck-cell sweep cadence (NIGHT-hunter-17
/// reduced both from 3600/60s to 600/10s) — both are "background
/// hygiene" passes on the same slow tick.
pub(crate) const FD_HEALTH_PROBE_INTERVAL_FRAMES: u64 = 600;

// ─── Feature #13: thermal sensor sampling ────────────────────────────────────
//
// Linux exposes per-zone CPU/SoC temperatures under
// /sys/class/thermal/thermal_zone*/temp (millidegrees Celsius). The
// sampler reads the hottest zone and normalizes to 0.0–1.0 via the
// linear ramp below. The result is fed into
// PowerManager::set_thermal_pressure() so every downstream consumer
// of effective_pressure() (spawn cascade, self-healer, sim factor)
// automatically responds to thermal throttling without per-consumer
// wiring.
//
// The sampler is best-effort: if /sys/class/thermal is missing
// (container, chroot), the call returns None and the previous
// thermal_pressure value is preserved — a transient read failure
// must NOT reset the thermal input to 0.0 (which would un-throttle
// the renderer mid-emergency).

/// Frames between thermal sensor samples. 600 frames ≈ 10s at 60 FPS.
/// Thermal mass is slow — sub-second sampling adds syscall cost
/// without changing the result. 10s cadence catches a thermal ramp
/// within ~1 effective_pressure recompute window.
pub(crate) const THERMAL_SAMPLER_INTERVAL_FRAMES: u64 = 600;

/// Temperature (°C) at which thermal_pressure = 0.0 (cool). Below this
/// the device is cool enough that no throttling is expected.
//
// On non-Linux targets the only consumer is `normalize_celsius`, which is
// itself only used by tests there (see thermal_sampler.rs). Without this
// allow, FreeBSD's clippy `-D warnings` gate would flag the constant as
// dead in the bin build.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) const THERMAL_PRESSURE_ZERO_C: i32 = 50;

/// Temperature (°C) at which thermal_pressure = 1.0 (throttle). At or
/// above this the device is at or past the throttle threshold and the
/// renderer should shed maximum load. 90 °C matches the typical
/// junction-temperature throttle band of x86_64 mobile and desktop
/// SoCs.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) const THERMAL_PRESSURE_ONE_C: i32 = 90;

// ─── Tier 2: xterm.js byte-budget + RIS reset ────────────────────────────────
//
// Three defense layers against xterm.js V8 OOM (SIGTRAP) over multi-hour
// runs. All gated on `xtermjs_host` (VSCode, Hyper, WaveTerminal, Tabby,
// WarpTerminal, and any future Electron+xterm.js host):
//
//   1. Byte budget per window — suppresses flush when rolling window
//      exceeds XTERMJS_BYTE_BUDGET_PER_WINDOW.
//   2. RIS reset threshold — emits ESC c when cumulative bytes cross
//      XTERMJS_RIS_RESET_BYTES, clearing xterm.js's in-memory buffer.
//   3. Hard ceiling — forces RIS at XTERMJS_HARD_CEILING_BYTES regardless
//      of window state. Defensive last resort.
//
// All thresholds sized for the 30 FPS cap from Tier 1: at ~7 MB/sec worst
// case, the 10-second window budget of 40 MB gives ~5x headroom.

/// Byte budget per window for xterm.js hosts. 40 MB ≈ 5 seconds of
/// sustained 7 MB/sec output. When exceeded, `flush_ansi` suppresses the
/// write to let xterm.js drain.
pub(crate) const XTERMJS_BYTE_BUDGET_PER_WINDOW: u64 = 40 * 1024 * 1024;

/// Frames in the rolling byte-budget window. 600 frames ≈ 10s at 60 FPS,
/// ≈ 20s at the 30 FPS xterm.js cap.
pub(crate) const XTERMJS_BYTE_BUDGET_WINDOW_FRAMES: u64 = 600;

/// Cumulative bytes since last RIS reset that triggers an ESC c emission.
/// 50 MB ≈ 7 seconds at the 7 MB/sec Tier 1 cap.
pub(crate) const XTERMJS_RIS_RESET_BYTES: u64 = 50 * 1024 * 1024;

/// Absolute cumulative ceiling before a forced RIS, even mid-flush.
/// 200 MB is the "xterm.js approaching V8 heap pressure" zone.
pub(crate) const XTERMJS_HARD_CEILING_BYTES: u64 = 200 * 1024 * 1024;

// ─── PowerThresholds struct (foundation for PowerManager) ────────────────────
//
// grouped all power management thresholds into a single type.
// PowerManager (in power_manager.rs) now consumes this struct.
// PowerManager owns an instance plus all signal sampling state
// (perf_pressure accumulator, idle timer, phase predictor, thermal
// pressure input) and exposes the unified APIs:
//   - effective_pressure() -> f32       (replaces scattered perf_pressure reads)
//   - effective_fps() -> f64            (replaces the 4-writer FPS cascade)
//   - is_idle() -> bool                 (replaces reactive || predicted OR)
//
// The constants above remain the active source of truth for the
// PowerThresholds::defaults() constructor. PowerManager reads them
// indirectly through the struct fields.

/// Grouped power management thresholds. Consumed by `PowerManager`
/// (see `power_manager.rs`) and `PerformanceSelfHealer` (see
/// `self_healer.rs`). The constants above remain the active source
/// of truth; `PowerThresholds::defaults()` reads them at
/// construction time.
///
/// `PerformanceSelfHealer::observe()` now reads all 6
/// self-healer fields (`pressure_high`, `pressure_low`,
/// `downgrade_secs`, `restore_secs`, `health_investigate`,
/// `health_cooldown_secs`) from this struct instead of from the
/// standalone constants. The struct is now the sole consumer-facing
/// API for these thresholds; the standalone constants remain as the
/// canonical values that `defaults()` copies into the struct.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PowerThresholds {
    /// perf_pressure threshold for P1 downgrade trigger (0.6).
    pub pressure_high: f32,
    /// perf_pressure threshold for P1 restore trigger (0.3).
    pub pressure_low: f32,
    /// Seconds of sustained high pressure before downgrade (30.0).
    pub downgrade_secs: f64,
    /// Seconds of sustained low pressure before restore (60.0).
    pub restore_secs: f64,
    /// EnduranceHealth score below which P2 mitigation fires (60.0).
    pub health_investigate: f64,
    /// Minimum seconds between P2 mitigations (30.0).
    pub health_cooldown_secs: f64,
    /// Seconds of no input before idle mode (30.0).
    pub idle_threshold_secs: f64,
    /// FPS multiplier while idle (0.5 = half FPS).
    pub idle_fps_factor: f64,
    /// perf_pressure increment per overshoot frame (0.25).
    pub pressure_increment: f32,
    /// perf_pressure decay per normal frame (0.02).
    pub pressure_decay: f32,
}

impl PowerThresholds {
    /// Default thresholds matching the constants above. `PowerManager`
    /// is constructed with this and then optionally tuned via
    /// `with_thresholds()` in tests.
    #[must_use]
    pub(crate) fn defaults() -> Self {
        Self {
            pressure_high: SELF_HEAL_PRESSURE_HIGH,
            pressure_low: SELF_HEAL_PRESSURE_LOW,
            downgrade_secs: SELF_HEAL_DOWNGRADE_SECS,
            restore_secs: SELF_HEAL_RESTORE_SECS,
            health_investigate: SELF_HEAL_HEALTH_INVESTIGATE,
            health_cooldown_secs: SELF_HEAL_HEALTH_COOLDOWN_SECS,
            idle_threshold_secs: IDLE_THRESHOLD_SECS,
            idle_fps_factor: IDLE_FPS_FACTOR,
            pressure_increment: PERF_PRESSURE_INCREMENT,
            pressure_decay: PERF_PRESSURE_DECAY,
        }
    }
}

impl Default for PowerThresholds {
    fn default() -> Self {
        Self::defaults()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_thresholds_defaults_match_constants() {
        // The defaults MUST match the standalone constants — the struct is
        // the migration target, so any drift here would silently change
        // behavior when call sites switch from constants to struct fields.
        let t = PowerThresholds::defaults();
        assert!((t.pressure_high - SELF_HEAL_PRESSURE_HIGH).abs() < 1e-6);
        assert!((t.pressure_low - SELF_HEAL_PRESSURE_LOW).abs() < 1e-6);
        assert!((t.downgrade_secs - SELF_HEAL_DOWNGRADE_SECS).abs() < 1e-6);
        assert!((t.restore_secs - SELF_HEAL_RESTORE_SECS).abs() < 1e-6);
        assert!((t.health_investigate - SELF_HEAL_HEALTH_INVESTIGATE).abs() < 1e-6);
        assert!((t.health_cooldown_secs - SELF_HEAL_HEALTH_COOLDOWN_SECS).abs() < 1e-6);
        assert!((t.idle_threshold_secs - IDLE_THRESHOLD_SECS).abs() < 1e-6);
        assert!((t.idle_fps_factor - IDLE_FPS_FACTOR).abs() < 1e-6);
        assert!((t.pressure_increment - PERF_PRESSURE_INCREMENT).abs() < 1e-6);
        assert!((t.pressure_decay - PERF_PRESSURE_DECAY).abs() < 1e-6);
    }

    #[test]
    fn power_thresholds_default_trait_matches_defaults_method() {
        // Default::default() must equal PowerThresholds::defaults().
        let a = PowerThresholds::default();
        let b = PowerThresholds::defaults();
        assert!((a.pressure_high - b.pressure_high).abs() < 1e-6);
        assert!((a.idle_fps_factor - b.idle_fps_factor).abs() < 1e-6);
    }

    #[test]
    fn power_thresholds_is_copy() {
        // PowerThresholds must be Copy — PowerManager stores it by value
        // and passes copies to sub-functions without ownership transfer.
        let a = PowerThresholds::defaults();
        let b = a; // copy, not move
        let _ = a; // a is still valid (Copy)
        assert!((a.pressure_high - b.pressure_high).abs() < 1e-6);
    }

    #[test]
    fn xtermjs_byte_budget_constants_are_sized_correctly() {
        // black_box prevents const-folding so clippy doesn't flag the
        // assertions as assertions_on_constants.
        let budget = std::hint::black_box(XTERMJS_BYTE_BUDGET_PER_WINDOW);
        let ris = std::hint::black_box(XTERMJS_RIS_RESET_BYTES);
        let ceiling = std::hint::black_box(XTERMJS_HARD_CEILING_BYTES);
        let window = std::hint::black_box(XTERMJS_BYTE_BUDGET_WINDOW_FRAMES);
        // The byte budget must be larger than a single frame's worst-case
        // output (≈200 KB at 1024×500) to avoid suppressing every flush.
        assert!(budget > 200 * 1024);
        // RIS reset must fire before the hard ceiling.
        assert!(ris < ceiling);
        // Window frames must be long enough to smooth single-frame spikes
        // but short enough to catch sustained bursts.
        assert!(window >= 100);
        assert!(window <= 10_000);
    }

    #[test]
    fn self_heal_hysteresis_gap_prevents_oscillation() {
        // black_box prevents const-folding so clippy doesn't flag.
        let high = std::hint::black_box(SELF_HEAL_PRESSURE_HIGH);
        let low = std::hint::black_box(SELF_HEAL_PRESSURE_LOW);
        let downgrade = std::hint::black_box(SELF_HEAL_DOWNGRADE_SECS);
        let restore = std::hint::black_box(SELF_HEAL_RESTORE_SECS);
        // The gap between pressure_high and pressure_low is the hysteresis
        // dead zone. Without it, the self-healer would flap on every frame
        // when pressure hovers near the boundary.
        assert!(high > low);
        // The gap must be meaningful — at least 0.2 to ride out normal
        // frame-to-frame variance.
        assert!(high - low >= 0.2);
        // Restore window must be longer than downgrade window to give the
        // restored scene a stable runway (prevents flapping).
        assert!(restore > downgrade);
    }

    #[test]
    fn idle_resync_tiers_are_monotonically_increasing() {
        // black_box prevents const-folding so clippy doesn't flag.
        let tier1 = std::hint::black_box(IDLE_REDRAW_RESYNC_INTERVAL_SECS);
        let tier2 = std::hint::black_box(IDLE_RESYNC_TIER_2_SECS);
        let tier3 = std::hint::black_box(IDLE_RESYNC_TIER_3_SECS);
        // Each idle tier must have a longer resync interval than the last.
        assert!(tier2 > tier1);
        assert!(tier3 > tier2);
    }

    #[test]
    fn fd_health_probe_matches_stuck_cell_sweep_cadence() {
        // black_box prevents const-folding so clippy doesn't flag.
        let probe = std::hint::black_box(FD_HEALTH_PROBE_INTERVAL_FRAMES);
        let sweep = std::hint::black_box(STUCK_CELL_SWEEP_INTERVAL_FRAMES);
        // Both are background hygiene passes on the same slow tick.
        // Keeping them in sync simplifies reasoning about background cost.
        assert_eq!(probe, sweep);
    }

    #[test]
    fn thermal_ramp_constants_are_well_ordered() {
        // The ramp window must be non-empty and in a physically
        // plausible range. Sanity-checked here so a typo in mod.rs
        // (e.g., 500 instead of 50) is caught at test time, not at
        // runtime when the renderer silently never throttles.
        let lo = std::hint::black_box(THERMAL_PRESSURE_ZERO_C);
        let hi = std::hint::black_box(THERMAL_PRESSURE_ONE_C);
        assert!(hi > lo, "hi ({hi}) must be > lo ({lo})");
        // Plausible CPU junction temperature range. Below 0 °C the
        // device is in a freezer; above 150 °C the silicon is dead.
        assert!((0..=100).contains(&lo));
        assert!((50..=150).contains(&hi));
    }

    #[test]
    fn thermal_sampler_interval_is_reasonable() {
        // 600 frames = 10s at 60 FPS. The sampler must NOT run more
        // often than every ~1s (would waste syscalls on slow-moving
        // thermal data) and NOT less often than every ~60s (would
        // miss a thermal ramp until well after it matters).
        let n = std::hint::black_box(THERMAL_SAMPLER_INTERVAL_FRAMES);
        assert!(n >= 60, "interval {n} too short — wastes syscalls");
        assert!(n <= 3600, "interval {n} too long — misses thermal ramps");
    }
}
