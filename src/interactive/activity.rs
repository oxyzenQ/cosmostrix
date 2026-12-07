// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Activity tracking, idle detection, and frame pacing utilities.
//!
//! Provides helpers for detecting idle state (no user input), managing
//! resync scheduling, and tracking frame timing for performance reports.

use std::time::Instant;

use crate::constants::*;

/// Spin-wait until `deadline` is reached, capped at 1ms to avoid wasting CPU
/// on pathological cases (clock jumps, VM pauses).
///
/// Used for the final sub-millisecond portion of frame pacing where OS sleep
/// granularity (~0.5–2ms) is insufficient. The busy-wait ensures we hit the
/// frame deadline with microsecond precision rather than millisecond.
///
/// P2 optimization: call Instant::now() ONCE per iteration (cached in `now`),
/// then use it for both the deadline check and the spin-limit check.
/// The previous version called Instant::now() twice per iteration (once
/// explicit, once inside `.elapsed()`), doubling the timing overhead.
/// At 60 FPS with a 500µs spin budget, this saves ~12,500 Instant::now()
/// calls per frame (~250µs/frame at 20ns/call).
///
/// (perf audit): the spin limit is now `FRAME_SPIN_LIMIT` from
/// constants.rs — was a hardcoded `Duration::from_micros(1000)` inline.
#[inline]
pub(super) fn spin_wait(deadline: Instant) {
    let spin_limit = FRAME_SPIN_LIMIT;
    let spin_start = Instant::now();
    loop {
        let now = Instant::now();
        if now >= deadline || now.duration_since(spin_start) >= spin_limit {
            break;
        }
        std::hint::spin_loop();
    }
}

/// Whether the runtime is idle long enough to warrant an adaptive
/// resync. Test-only — the production event loop delegates idle
/// detection to `PowerManager::begin_frame()`. Tests use this to
/// verify the idle-detection threshold logic in isolation.
#[inline]
#[cfg(test)]
pub(super) fn is_runtime_idle(last_input_time: Instant, now: Instant) -> bool {
    now.saturating_duration_since(last_input_time).as_secs_f64() >= IDLE_THRESHOLD_SECS
}

/// Whether the runtime is idle long enough to warrant an adaptive
/// resync. Test-only — the production event loop inlines the
/// idle-and-interval check directly (event_loop.rs) rather than
/// calling this helper. Tests use it to verify the idle-detection
/// threshold logic in isolation.
#[inline]
#[cfg(test)]
pub(super) fn idle_resync_due(is_idle: bool, last_resync_time: Instant, now: Instant) -> bool {
    is_idle
        && now
            .saturating_duration_since(last_resync_time)
            .as_secs_f64()
            >= IDLE_REDRAW_RESYNC_INTERVAL_SECS
}

/// Record user activity: reset the idle timer (via `PowerManager`)
/// and conditionally schedule a resync.
///
/// # Arguments
/// - `power_manager` — owns the idle timer; `note_activity(now)` is
///   called to reset it.
/// - `last_resync_time` — updated to `now` only when returning `true`.
/// - `now` — the activity timestamp.
/// - `was_idle` — whether the process was idle immediately before this
///   activity. When `true`, a resync is scheduled (returns `true`).
/// - `force_resync` — when `true`, a resync is scheduled regardless of
///   `was_idle`.
///
/// # Returns
/// `true` if the caller should force a full redraw (`cloud.force_draw_everything()`).
#[inline]
pub(super) fn register_activity(
    power_manager: &mut PowerManager,
    last_resync_time: &mut Instant,
    now: Instant,
    was_idle: bool,
    force_resync: bool,
) -> bool {
    power_manager.note_activity(now);
    if was_idle || force_resync {
        *last_resync_time = now;
        true
    } else {
        false
    }
}

/// Rolling frame time tracker: allocation-free fixed-size ring buffer.
///
/// Tracks the last 60 frame times in milliseconds. Only used when
/// `--perf-stats` is enabled; otherwise has zero cost.
pub(super) struct FrameTimeTracker {
    times: [f64; 60],
    index: usize,
    count: usize,
}

impl FrameTimeTracker {
    pub(super) const fn new() -> Self {
        Self {
            times: [0.0; 60],
            index: 0,
            count: 0,
        }
    }

    pub(super) fn push(&mut self, ms: f64) {
        self.times[self.index] = ms;
        self.index = (self.index + 1) % 60;
        if self.count < 60 {
            self.count += 1;
        }
    }

    fn rolling_avg(&self) -> f64 {
        if self.count == 0 {
            return 0.0;
        }
        let sum: f64 = self.times[..self.count].iter().sum();
        sum / self.count as f64
    }

    fn std_dev(&self) -> f64 {
        if self.count < 2 {
            return 0.0;
        }
        let mean = self.rolling_avg();
        let variance: f64 = self.times[..self.count]
            .iter()
            .map(|&t| (t - mean) * (t - mean))
            .sum::<f64>()
            / (self.count - 1) as f64;
        variance.sqrt()
    }

    pub(super) fn jitter_classification(&self) -> &'static str {
        let sd = self.std_dev();
        if sd < 0.5 {
            "low"
        } else if sd < 2.0 {
            "medium"
        } else {
            "high"
        }
    }

    pub(super) fn rolling_avg_ms(&self) -> f64 {
        self.rolling_avg()
    }

    /// p99 frame time (ms) computed from the ring buffer.
    ///
    /// Sorts a stack-allocated snapshot of the buffer on every call —
    /// 60 elements is ~300ns, and the fixed-size array avoids a heap
    /// allocation on the HUD refresh path (1 Hz). Used by the live HUD
    /// overlay to highlight tail spikes alongside the rolling avg.
    pub(crate) fn p99_ms(&self) -> f64 {
        if self.count == 0 {
            return 0.0;
        }
        // Stack-anchored snapshot — no Vec allocation. The ring buffer
        // is fixed at 60 entries, so a fixed array covers every call.
        let mut snapshot: [f64; 60] = self.times;
        snapshot[..self.count]
            .sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let p99_idx = ((self.count as f64) * 0.99) as usize;
        snapshot[p99_idx.min(self.count - 1)]
    }
}
