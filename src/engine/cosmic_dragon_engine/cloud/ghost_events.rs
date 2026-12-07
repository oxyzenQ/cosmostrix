// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Cinematic Event Engine — ghost-kanji event system.
//!
//! Manages lifecycle of discrete cinematic visual events. Each event
//! implements `GhostEvent`; new types are added without modifying
//! the renderer.
//!
//! ## Lifecycle
//!
//! ```text
//! Active → (recycle when is_finished())
//! ```
//!
//! Events are spawned `Active`, render every frame until `is_finished()`
//! returns true, then are recycled. The earlier `Decay` phase was
//! aspirational — no event implementation ever produced it, and the
//! `seed_phosphor`/`clean_stale_phosphor` machinery that depended on it
//! was unreachable. Both were removed in the v30 dragon-egg hunt.
use super::events::GhostEvent;
use crate::constants::*;
use crate::frame::Frame;
use rand::{SeedableRng, distr::Distribution, rngs::StdRng};
use smallvec::SmallVec;
use std::time::Instant;

// ── Public types ──────────────────────────────────────────────────────────

/// Read-only rendering context passed to event `render()` methods.
pub(crate) struct EventCtx {
    /// Terminal dimensions.
    pub cols: u16,
    pub lines: u16,
    /// Phase 3-I (Chroma Dragon Innovation I): palette-aware ghost base
    /// color. Derived from the current palette's darkest stop via
    /// `chroma::post::ghost::ghost_base_color()`. Replaces the hardcoded
    /// `(18, 22, 18)` in `cloud::events::ghost` — ghosts now match the
    /// scene's color scheme (green palette → dark green ghosts, red
    /// palette → dark red ghosts, etc.).
    pub ghost_base_color: (u8, u8, u8),
    /// (chroma audit, A9): cached ColorPipeline so the ghost event
    /// render can route its opacity fade through chroma::palette (chroma
    /// path) or chroma::legacy (legacy fallback). Copy enum, predicted-
    /// true in production.
    pub color_pipeline: crate::runtime::ColorPipeline,
    /// v30 Hinnant: frame-start Instant captured once in `rain_at()` and
    /// shared with all event `is_finished()` / `render()` calls. Removes
    /// 3 hidden `Instant::now()` syscalls per active event per frame (one
    /// in `is_finished` called from `render_phase`, one in `is_finished`
    /// called from `update`, one in `render`).
    pub now: Instant,
}

/// Trait for atmospheric event types.
///
/// Each event precomputes data at spawn; `render()` iterates stored data
/// with zero per-frame allocation. Lifecycle is binary: an event is
/// either alive (rendered each frame) or finished (recycled).
///
/// v30: renamed from `AtmosphericEvent` to `CinematicEvent` to avoid
/// collision with the `GhostEvent` struct (which implements this trait)
/// and to disambiguate from the deleted atmosphere engine subsystem.
/// The scheduler (`GhostEventScheduler`) is currently scoped to ghost
/// events only; the trait name is broader to allow future non-ghost
/// cinematic events without rename churn.
pub(crate) trait CinematicEvent: Send {
    /// Returns true when the event has finished and can be recycled.
    /// v30 Hinnant: takes `ctx` so implementations use `ctx.now` instead
    /// of `self.spawn_time.elapsed()` (which issues an `Instant::now()`
    /// syscall per call).
    fn is_finished(&self, ctx: &EventCtx) -> bool;

    /// Called each frame while alive. Writes visual output to Frame.
    fn render(&self, ctx: &EventCtx, frame: &mut Frame);

    /// Returns true if this event should render before rain (behind droplets).
    /// Ghost events render pre-rain so rain partially overwrites them.
    fn is_pre_rain(&self) -> bool {
        false
    }

    /// NIGHT-hunter-8: shift the event's internal clock forward by a
    /// pause duration so a resume does not instantly age it.
    ///
    /// Events whose age derives from `ctx.now - spawn_time` (ghosts)
    /// implement this; events without wall-clock state keep the no-op
    /// default. Called from `toggle_pause()` BRANCH 2 for every active
    /// event — without the shift, a ghost mid-life at resume aged by the
    /// full pause duration, exceeded its lifetime, and vanished in one
    /// frame (a pop-out instead of the intended fade-out).
    fn shift_in_time(&mut self, _delta: std::time::Duration) {}
}

// ── Event Manager ─────────────────────────────────────────────────────────
/// Manages active atmospheric events. Owned by Cloud.
pub(crate) struct GhostEventScheduler {
    /// Active events (trait objects for polymorphism).
    events: SmallVec<[Box<dyn CinematicEvent>; 2]>,
    /// Dedicated RNG for deterministic event generation.
    rng: StdRng,
    /// Events are opt-in; disabled by default (tests, bench).
    events_enabled: bool,
}

impl GhostEventScheduler {
    /// Create a new event manager.
    ///
    /// The `now` parameter is unused by the event manager itself but is kept
    /// to match the uniform `Subsys::new(now)` constructor pattern used by
    /// every cloud subsystem (ColorEcosystem, EntropyDrift,
    /// RendererMemory, StorytellingState, GustState). See `cloud/mod.rs:397-405`
    /// for the constructor batch — every subsystem takes `now` so the batch
    /// reads symmetrically.
    pub(crate) fn new(_now: Instant) -> Self {
        let event_seed = RNG_INITIAL_SEED ^ EVENT_RNG_XOR;
        let rng = StdRng::seed_from_u64(event_seed);

        Self {
            events: SmallVec::new(),
            rng,
            events_enabled: false,
        }
    }

    /// Reset all state (terminal resize, scene change).
    ///
    /// Drops all active events — events are stateless between frames (no
    /// finalizer callback). The `now` parameter follows the same uniform-
    /// constructor convention documented on `new()`.
    pub(crate) fn reset(&mut self, _now: Instant) {
        self.events.clear();
    }

    /// NIGHT-lts-3: fresh-start re-seed for the 'r' restart.
    ///
    /// `reset` drops active events but keeps the event RNG mid-course,
    /// so a restarted session would draw a different event sequence
    /// than a fresh launch. A restart is a relaunch: re-seed the
    /// dedicated RNG from the construction constant so the event
    /// stream replays the startup sequence.
    pub(crate) fn restart_rng(&mut self) {
        self.events.clear();
        self.rng = StdRng::seed_from_u64(RNG_INITIAL_SEED ^ EVENT_RNG_XOR);
    }

    /// Returns true if no events are active.
    pub(crate) fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Number of active events. Test-only accessor used by the Ghost AI
    /// pressure-scaling regression tests (Dragon Engine v2 depth-verify):
    /// lets tests count spawns across many evaluate_triggers() calls
    /// without touching the private `events` field from outside.
    #[cfg(test)]
    pub(crate) fn ghost_count(&self) -> usize {
        self.events.len()
    }

    /// Enable atmospheric events (called when entering interactive mode).
    pub(crate) fn enable_events(&mut self) {
        self.events_enabled = true;
    }

    /// NIGHT-hunter-8: shift every active event's clock forward by the
    /// pause duration (see `CinematicEvent::shift_in_time`). Called from
    /// `toggle_pause()` BRANCH 2 alongside the other §8.5 timestamp
    /// shifts. O(active events) — typically 0-2.
    pub(crate) fn shift_in_time(&mut self, delta: std::time::Duration) {
        for event in &mut self.events {
            event.shift_in_time(delta);
        }
    }

    // ── Trigger Evaluation ────────────────────────────────────────────────
    /// Evaluate triggers and spawn new ghost events as appropriate.
    /// Called once per frame before simulation update.
    ///
    /// v30 dragon-egg hunt: dropped three legacy parameters (`now`,
    /// `anomaly_density`, `palette_color`) that were computed by the
    /// caller every frame just to be passed in here and then ignored.
    /// The remaining parameters are all read by the trigger logic.
    pub(crate) fn evaluate_triggers(
        &mut self,
        perf_pressure: f32,
        cols: u16,
        lines: u16,
        is_paused: bool,
        in_transition: bool,
    ) {
        // Events are opt-in — disabled in tests/benchmarks by default.
        if !self.events_enabled {
            return;
        }
        // Dragon Engine v2: ghost AI — hard gate still applies (no ghosts
        // under extreme pressure or pause), but the spawn probability is
        // now pressure-scaled (see try_spawn_ghost). Ghosts become a
        // living system health indicator: many ghosts = relaxed system,
        // few ghosts = busy system.
        if perf_pressure > EVENT_PERF_GATE || is_paused {
            return;
        }
        if in_transition {
            return;
        }

        self.try_spawn_ghost(cols, lines, perf_pressure);
    }

    /// Render pre-rain events (ghosts, behind droplets).
    pub(crate) fn render_pre_rain(&self, ctx: &EventCtx, frame: &mut Frame) {
        self.render_phase(ctx, frame, true);
    }

    /// Render post-rain events.
    pub(crate) fn render(&self, ctx: &EventCtx, frame: &mut Frame) {
        self.render_phase(ctx, frame, false);
    }

    fn render_phase(&self, ctx: &EventCtx, frame: &mut Frame, pre_rain: bool) {
        for event in &self.events {
            if !event.is_finished(ctx) && event.is_pre_rain() == pre_rain {
                event.render(ctx, frame);
            }
        }
    }

    /// Recycle finished events. Called once per frame after rendering.
    ///
    /// v30 dragon-egg hunt: removed the `now` parameter (was only passed
    /// to `event.update(now)`, which was a no-op for every implementation)
    /// and the phosphor-seeding path that fired on Active→Decay
    /// transitions (no event ever entered Decay).
    ///
    /// v30 Hinnant: `ctx` is required to call `is_finished(ctx)` without
    /// issuing an `Instant::now()` syscall per event per frame.
    pub(crate) fn update(&mut self, ctx: &EventCtx) {
        let mut i = 0;
        while i < self.events.len() {
            if self.events[i].is_finished(ctx) {
                self.events.swap_remove(i);
                // Don't increment i — swap_remove moved last element to i
            } else {
                i += 1;
            }
        }
    }

    // ── Private Helpers ────────────────────────────────────────────────────

    /// Try to spawn a ghost kanji character.
    ///
    /// Dragon Engine v2: ghost AI — spawn probability is pressure-scaled.
    /// At 0% pressure: full spawn chance (ghosts frequent = system relaxed).
    /// At EVENT_PERF_GATE pressure: 0% spawn chance (no ghosts = system busy).
    /// Linear interpolation between 0 and EVENT_PERF_GATE. Ghosts become a
    /// living system health indicator — the user subconsciously reads ghost
    /// frequency as "how hard is my system working".
    fn try_spawn_ghost(&mut self, cols: u16, lines: u16, perf_pressure: f32) {
        // Max 1 ghost active
        if self.events.iter().filter(|e| e.is_pre_rain()).count() >= GHOST_MAX_ACTIVE {
            return;
        }
        let uniform = rand::distr::Uniform::new(0.0f64, 1.0f64).expect("[0,1) valid");
        // Dragon Engine v2: pressure-scaled spawn chance.
        // At pressure=0.0 → full GHOST_SPAWN_CHANCE_PER_TICK.
        // At pressure=EVENT_PERF_GATE → 0.0 (no spawn).
        // Linear ramp: chance = base * (1 - pressure / gate).
        let pressure_factor = 1.0 - (perf_pressure / EVENT_PERF_GATE).clamp(0.0, 1.0) as f64;
        let scaled_chance = GHOST_SPAWN_CHANCE_PER_TICK * pressure_factor;
        if uniform.sample(&mut self.rng) >= scaled_chance {
            return;
        }
        let col = if cols > 5 {
            1 + (uniform.sample(&mut self.rng) * (cols - 5) as f64) as u16
        } else {
            1
        };
        let line = if lines > 3 {
            1 + (uniform.sample(&mut self.rng) * (lines - 3) as f64) as u16
        } else {
            1
        };
        let now = Instant::now();
        let event: Box<dyn CinematicEvent> =
            Box::new(GhostEvent::new(col, line, now, &mut self.rng));
        self.events.push(event);
    }
}
