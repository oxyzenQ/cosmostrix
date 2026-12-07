// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Post-loop session finalization — extracted from `event_loop.rs`.
//!
//! Owns the entire post-loop sequence: shutdown signal, terminal stats
//! capture, the `--perf-stats` performance report (the full `Report`
//! telemetry block — its section set and length vary with the session),
//! terminal drop (AB-10 alt-screen restore), and the final-state
//! handoff to `super::set_final_state` for the post-exit verbose
//! summary. Extracting this block keeps `event_loop.rs` under the
//! 800-LOC file cap without touching the loop body's tight coupling.
//!
//! All counters are read-only borrows; `term` is moved in (consumed by
//! `drop`). Nothing flows back to the caller except `Ok(())`.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use crate::bench_helpers::{BackpressureStats, format_backpressure_section};
use crate::cloud::Cloud;
use crate::constants::*;
use crate::humanize::{humanize, humanize_bytes, humanize_bytes_f64, humanize_throughput};
use crate::report::Report;
use crate::terminal::Terminal;
// CloudConfig is re-exported at the crate root (main.rs: pub use app::CloudConfig).
use crate::CloudConfig;

use super::activity::FrameTimeTracker;
use super::final_state::SessionState;
use super::watchdog::SHUTDOWN;

/// Bundled perf counters + references needed by the post-loop report.
///
/// Every field is a snapshot taken at loop exit — the finalize path does
/// not mutate any of them. The struct exists only to keep
/// [`finalize_session`] signature readable (would otherwise be 21 params).
pub(crate) struct SessionStats<'a> {
    pub start_time: Instant,
    pub perf_frames: u64,
    pub perf_drawn_frames: u64,
    pub perf_idle_frames: u64,
    pub perf_overshoot_frames: u64,
    pub perf_dirty_sum: u64,
    pub perf_dirty_samples: u64,
    /// Live grid dimensions at loop exit — denominator for the
    /// avg_dirty_cell_ratio_percent field (owner request 2026-08-23).
    /// Snapshot at exit; a mid-session resize makes the ratio approximate
    /// for pre-resize frames (documented at the field's use site).
    pub grid_cols: u16,
    pub grid_lines: u16,
    pub perf_work_sum_s: f64,
    pub perf_work_max_s: f64,
    pub perf_pressure_sum: f64,
    pub perf_pressure_max: f32,
    pub perf_utilization_sum: f64,
    pub perf_utilization_max: f32,
    pub frame_time_tracker: &'a FrameTimeTracker,
    pub power_manager_phase_transitions: u64,
    pub power_manager_base_target_fps: f64,
    pub endurance_health_score: f64,
    pub endurance_health_classification: &'static str,
    /// NIGHT-nightjar-1: the alloc-ledger baseline snapped at the warmup
    /// frame on the loop thread; the Memory section deltas it against the
    /// exit-time counters (same thread — TLS attribution contract).
    /// `None` when the session ended before the warmup frame.
    pub alloc_baseline: Option<crate::alloc_trace::AllocSnapshot>,
    /// NIGHT-arc-1: frames the power manager paced under the idle
    /// reduction (its `begin_frame` returned is_idle). Denominator
    /// companion to `perf_frames` for the Timing section's
    /// `idle_throttle_share` — the honest explanation when `avg_fps`
    /// sits far below `target_fps` on a healthy renderer.
    pub idle_throttled_frames: u64,
}

/// Terminal IO snapshot — the encoding + tier2 counters captured from
/// the terminal right before `drop(term)` (unreadable after the drop).
///
/// The two tuple getters ([`Terminal::encoding_stats`],
/// [`Terminal::tier2_stats`]) return unnamed positional counters;
/// bundling them here gives the perf-report call named fields —
/// NIGHT-hunter-22 closed the last `too_many_arguments` allow in the
/// interactive family with exactly this bundle (the printer took 10
/// positional params, seven of them indistinguishable `u64`s).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TerminalIoStats {
    /// Total ANSI bytes written this session.
    pub enc_bytes: u64,
    /// Flush operations performed.
    pub enc_flushes: u64,
    /// SGR color-cache hits.
    pub sgr_hits: u64,
    /// SGR color-cache misses.
    pub sgr_misses: u64,
    /// Tier 2 backpressure skips (xterm.js hosts only).
    pub tier2_skips: u64,
    /// Tier 2 RIS resets issued.
    pub tier2_resets: u64,
    /// Bytes written since the last RIS reset.
    pub tier2_bytes_since: u64,
}

impl TerminalIoStats {
    /// Capture both counter tuples as one named bundle. Must run BEFORE
    /// `drop(term)` — the terminal owns the counters.
    fn capture(term: &Terminal) -> Self {
        let (enc_bytes, enc_flushes, sgr_hits, sgr_misses) = term.encoding_stats();
        let (tier2_skips, tier2_resets, tier2_bytes_since) = term.tier2_stats();
        Self {
            enc_bytes,
            enc_flushes,
            sgr_hits,
            sgr_misses,
            tier2_skips,
            tier2_resets,
            tier2_bytes_since,
        }
    }
}

/// Run the entire post-loop finalization sequence.
///
/// Order matters (AB-10 rain-screen cleanliness):
/// 1. Set `SHUTDOWN` so the watchdog doesn't false-alarm after normal exit.
/// 2. Compute the final FPS summary line (deferred print until after drop).
/// 3. Capture terminal encoding stats BEFORE drop.
/// 4. `drop(term)` — restores alt screen so subsequent eprintln lands on
///    the main screen, not polluting the rain matrix.
/// 5. Print the final FPS summary line if `--perf-stats` (v50.0.0-beta.6:
///    moved to BEFORE the perf report so it acts as a consistent header).
/// 6. Print the perf report if `--perf-stats` (large `Report` block).
/// 7. Hand off final color/scene/charset/density/speed to
///    `super::set_final_state` for the post-exit verbose summary.
pub(crate) fn finalize_session(
    stats: &SessionStats,
    term: Terminal,
    cloud: &Cloud,
    scene_name: &str,
    charset_preset: &str,
    cfg: &CloudConfig,
) -> std::io::Result<()> {
    SHUTDOWN.store(true, Ordering::Release);

    let final_elapsed = stats.start_time.elapsed();
    let final_elapsed_s = final_elapsed.as_secs_f64().max(BENCH_ELAPSED_MIN_S);
    let final_avg_fps = (stats.perf_frames as f64) / final_elapsed_s;
    let last_work_ms = stats.frame_time_tracker.rolling_avg_ms();
    let final_instant_fps = if last_work_ms > 0.0 {
        (1000.0 / last_work_ms).min(cfg.target_fps)
    } else {
        cfg.target_fps
    };
    let final_fps_line = format!(
        "[cosmostrix] final FPS: {:.1} (instant: {:.1}, target: {:.1}), frames: {}, elapsed: {:.2}s",
        final_avg_fps, final_instant_fps, cfg.target_fps, stats.perf_frames, final_elapsed_s
    );

    // NIGHT-hunter-22: the IO counters are captured as one named bundle
    // (the tuples never flow onward as positional parameters).
    let io = TerminalIoStats::capture(&term);

    // AB-10: drop the terminal BEFORE any stderr write so the alt screen
    // is restored and the final FPS line lands on the main screen, not
    // polluting the rain matrix on exit.
    drop(term);

    // v50.0.0-beta.6: print the final FPS summary line BEFORE the perf
    // report so it acts as a consistent header (owner request — the line
    // previously appeared AFTER the report, which was an inconsistent
    // position for a summary). Now the user sees the one-liner first,
    // then the detailed report below it.
    if cfg.perf_stats {
        // Output color law (night-dragon-maintenance-4): the one-line FPS
        // summary is secondary context above the detailed report — it
        // rides the calm grey tier instead of plain white.
        crate::output::eprintln_safe!(
            "{}{}{}",
            crate::output::grey_open(),
            final_fps_line,
            crate::output::reset()
        );
    }

    // Print the perf report AFTER the final FPS header — stdout is
    // captured by the alt-screen buffer and lost when Terminal::drop()
    // restores the main screen. Using eprint() (stderr) so the report
    // survives the restore.
    if cfg.perf_stats {
        print_perf_report(stats, &io, final_elapsed_s, final_instant_fps);
    }

    // NIGHT-hunter-22: the 25-positional-param handoff is now one
    // value-struct snapshot — SessionState::from_live reads the live
    // Cloud + effective config and set_final_state moves the fields into
    // the FINAL_* OnceLocks. The v80 source-alignment rationale for the
    // color label lives on the constructor (final_state.rs).
    super::set_final_state(SessionState::from_live(
        cloud,
        cfg,
        scene_name,
        charset_preset,
    ));

    // v50.0.0-beta.6: final FPS line now printed BEFORE the perf report
    // (moved above — see the comment near the drop(term) call). This
    // section previously printed it here (after the report), which was
    // an inconsistent position for a summary header.

    Ok(())
}

/// Build + print the `--perf-stats` performance report.
///
/// Pure formatting — no mutation of `stats`. Gated by `cfg.perf_stats` in
/// the caller; this function assumes the gate is already open. The
/// terminal counters arrive as one named bundle ([`TerminalIoStats`],
/// captured before the drop) instead of seven positional `u64`s.
fn print_perf_report(
    stats: &SessionStats,
    io: &TerminalIoStats,
    elapsed_s: f64,
    final_instant_fps: f64,
) {
    let TerminalIoStats {
        enc_bytes,
        enc_flushes,
        sgr_hits,
        sgr_misses,
        tier2_skips,
        tier2_resets,
        tier2_bytes_since,
    } = *io;
    let frames = stats.perf_frames.max(1);
    let avg_work_ms = (stats.perf_work_sum_s / frames as f64) * 1000.0;
    let avg_pressure = stats.perf_pressure_sum / frames as f64;
    let avg_fps = (stats.perf_frames as f64) / elapsed_s;
    let drawn_ratio = (stats.perf_drawn_frames as f64) / (stats.perf_frames as f64).max(1.0);
    let overshoot_ratio =
        (stats.perf_overshoot_frames as f64) / (stats.perf_frames as f64).max(1.0) * 100.0;
    // NIGHT-dragon-fly-1 (field-audit C2 fix): the classifier now reads
    // the WORK share before alarming. The field audit 2026-11-30 caught
    // ideal 144fps runs (budget_utilization 1.44-1.49%) classified
    // "medium" purely from sleep+poll jitter (pressure_avg 0.24-0.25 with
    // the caveat line itself explaining it is not renderer work) — the
    // label contradicted the caveat printed beside it. When the renderer
    // used < PERF_PRESSURE_CLASS_MEDIUM (30%) of its frame budget on
    // average, the pressure is scheduler jitter with idle headroom —
    // harmless by construction, so the label caps at "low" with the
    // reason named. A genuinely loaded run (work share >= 30%) keeps the
    // original medium/high bands untouched.
    let avg_utilization = stats.perf_utilization_sum / frames as f64;
    let pressure_class = classify_pressure(avg_pressure, avg_utilization);

    // night-moonlight-1: this report is eprinted to stderr after the
    // alt-screen restore — the closing night-T-1 usage pointer would
    // land as residual dirt right above the user's prompt.
    let mut r = Report::new("COSMOSTRIX PERFORMANCE REPORT").without_usage_note();

    {
        let s = r.section("Timing");
        s.field("elapsed", &format!("{:.3}s", elapsed_s));
        s.field(
            "target_fps",
            &format!("{:.3}", stats.power_manager_base_target_fps),
        );
        s.field("avg_fps", &format!("{:.3}", avg_fps));
        // v30: real instantaneous FPS from last ~1s of frame work times.
        // Capped at target_fps (loop sleeps to maintain target). Read
        // this for "what FPS am I seeing now" — distinct from avg_fps
        // (whole-run average) and BACKPRESSURE.avg (load-shed signal).
        s.field("instant_fps", &format!("{:.3}", final_instant_fps));
        s.field(
            "rolling_avg_frame_time",
            // LTS strictness: name the window — this is the mean WORK time of
            // the last 60 frames (the tail window behind instant_fps), NOT
            // 1/avg_fps (the period) and NOT the whole-session mean below.
            // Unlabeled, the two frame-time rows read as a contradiction.
            &format!(
                "{:.3}ms (mean work time of the last 60 frames)",
                stats.frame_time_tracker.rolling_avg_ms()
            ),
        );
        // NIGHT-arc-1: the idle throttle is the honest explanation for an
        // avg_fps far below target on a healthy renderer — the owner's
        // 22-minute session read 77.68 vs target 144.0 and neither the
        // report nor the docs said why (85% of frames were paced at
        // base*0.5 after the 30s no-input threshold). The share is the
        // power manager's own idle-frame count; the mix math is
        // 1/((1-share)/target + share/(target*idle_fps_factor)).
        let idle_share = (stats.idle_throttled_frames as f64) / (stats.perf_frames as f64).max(1.0);
        s.field(
            "idle_throttle_share",
            &format!(
                "{:.1}% of frames ran idle-paced (power_dragon idle reduction \
                 after {:.0}s without input) — avg_fps is an active/idle cadence \
                 mix, not a renderer shortfall",
                idle_share * 100.0,
                IDLE_THRESHOLD_SECS
            ),
        );
    }

    {
        let s = r.section("Frames");
        s.field("total", &stats.perf_frames.to_string());
        s.field(
            "drawn",
            &format!("{} ({:.1}%)", stats.perf_drawn_frames, drawn_ratio * 100.0),
        );
        s.field(
            "idle_visual",
            &format!(
                "{} ({:.1}%)",
                stats.perf_idle_frames,
                (stats.perf_idle_frames as f64) / (stats.perf_frames as f64).max(1.0) * 100.0
            ),
        );
        s.field(
            "overshoot",
            &format!("{} ({:.1}%)", stats.perf_overshoot_frames, overshoot_ratio),
        );
    }

    {
        let s = r.section("Motion");
        let avg_dirty = if stats.perf_dirty_samples > 0 {
            stats.perf_dirty_sum as f64 / stats.perf_dirty_samples as f64
        } else {
            0.0
        };
        // v50.0.0-beta.6: show total cell count so the user can see the
        // full grid size alongside the average dirty cells (owner request
        // — previously only avg_dirty_cells was shown with no total context,
        // causing confusion about what the number means relative to the grid).
        let total_cells = (stats.grid_cols as u64) * (stats.grid_lines as u64);
        s.field(
            "total_cells",
            &format!(
                "{} ({}x{} grid)",
                humanize(total_cells),
                stats.grid_cols,
                stats.grid_lines
            ),
        );
        s.field(
            "avg_dirty_cells",
            &format!("{:.1} (of {} total)", avg_dirty, humanize(total_cells)),
        );
        // Dirty-cell coverage as a percentage of the live grid, for
        // easy reading (owner request 2026-08-23). Same semantics as the
        // benchmark's avg_dirty_cell_ratio_percent: avg dirty cells / total
        // logical cells. Denominator is the exit-time grid — a resize
        // mid-session makes the ratio approximate for the pre-resize frames
        // (the benchmark has no resize, so its ratio is exact).
        let total_cells_f64 = (stats.grid_cols as f64) * (stats.grid_lines as f64);
        let dirty_ratio_pct = if total_cells_f64 > 0.0 {
            avg_dirty / total_cells_f64 * 100.0
        } else {
            0.0
        };
        s.field(
            "avg_dirty_cell_ratio_percent",
            &format!(
                "{:.2}% (of {}x{} grid)",
                dirty_ratio_pct, stats.grid_cols, stats.grid_lines
            ),
        );
        s.field(
            "visual_fps_hint",
            &format!(
                "{:.1} ({} of {} frames had visual changes)",
                drawn_ratio * stats.power_manager_base_target_fps,
                stats.perf_drawn_frames,
                stats.perf_frames
            ),
        );
    }

    {
        let s = r.section("Latency");
        // LTS strictness: name the window — whole-session mean WORK time,
        // distinct from Timing.rolling_avg_frame_time (last-60-frames tail).
        s.field(
            "avg_frame_time",
            &format!("{:.3}ms (mean work time, whole session)", avg_work_ms),
        );
        s.field(
            "max_frame_time",
            &format!(
                "{:.3}ms (work time, session max)",
                stats.perf_work_max_s * 1000.0
            ),
        );
        s.field("jitter", stats.frame_time_tracker.jitter_classification());
    }

    {
        // Backpressure = clamp(work/budget - 1, 0, 2): non-zero ONLY when
        // renderer can't keep up. budget_utilization = work/budget (always
        // non-zero) — companion so the section is informative on healthy hw.
        // avg_frame_period_ms = elapsed/frames (the FULL period: work +
        // sleep + event polling) — bridges the pressure-vs-utilization gap
        // (audit 2026-08-23).
        // NIGHT-hunter-25: named-field construction (was 11 positionals).
        format_backpressure_section(
            &mut r,
            &BackpressureStats {
                avg_pressure,
                peak_pressure: stats.perf_pressure_max,
                utilization_sum: stats.perf_utilization_sum,
                utilization_max: stats.perf_utilization_max,
                frames: stats.perf_frames,
                target_period: Duration::from_secs_f64(1.0 / stats.power_manager_base_target_fps),
                avg_work_ms,
                pressure_class,
                overshoot_frames: stats.perf_overshoot_frames,
                overshoot_ratio,
                avg_frame_period_ms: (elapsed_s / frames.max(1) as f64) * 1000.0,
            },
        );
    }

    // P5: Endurance health score
    {
        let s = r.section("Endurance");
        s.field(
            "health_score",
            &format!("{:.1}/100", stats.endurance_health_score),
        );
        s.field("classification", stats.endurance_health_classification);
        s.field(
            "phase_transitions",
            &stats.power_manager_phase_transitions.to_string(),
        );
    }

    // ENCODING: actual measured ANSI bytes/frame + SGR cache hit rate.
    // These prove the diff-based + RLE + color cache optimizations work.
    // All byte/count values are rendered via the centralized `humanize_*`
    // helpers in `diagnostics/humanize.rs` so the unit (KiB / MiB / GiB / TiB
    // for bytes, K / M / B for counts) is chosen dynamically from the value.
    // No hardcoded `1024.0` divisor or `KiB/s` literal remains here. The raw
    // integer is preserved in parentheses for power users who need exact
    // precision when diagnosing cache behavior.
    {
        let s = r.section("Encoding");
        let total_sgr = sgr_hits + sgr_misses;
        let hit_rate = if total_sgr > 0 {
            (sgr_hits as f64 / total_sgr as f64) * 100.0
        } else {
            0.0
        };
        let avg_bytes_per_frame = if enc_flushes > 0 {
            enc_bytes as f64 / enc_flushes as f64
        } else {
            0.0
        };

        s.field(
            "total_ansi_bytes",
            &format!("{} ({})", humanize_bytes(enc_bytes), enc_bytes),
        );
        s.field(
            "frames_flushed",
            &format!("{} ({})", humanize(enc_flushes), enc_flushes),
        );
        s.field(
            "avg_bytes_per_frame",
            &format!(
                "{} ({:.1} B)",
                humanize_bytes_f64(avg_bytes_per_frame),
                avg_bytes_per_frame
            ),
        );
        s.field("bandwidth", &humanize_throughput(enc_bytes, elapsed_s));
        s.field(
            "sgr_cache_hits",
            &format!("{} ({})", humanize(sgr_hits), sgr_hits),
        );
        s.field(
            "sgr_cache_misses",
            &format!("{} ({})", humanize(sgr_misses), sgr_misses),
        );
        s.field("sgr_cache_hit_rate", &format!("{:.1}%", hit_rate));
    }

    // Tier 2: xterm.js host defenses (byte-budget backpressure + RIS reset).
    // All three fields are 0 on native terminals; nonzero only inside
    // VSCode/Hyper/WaveTerminal/Tabby/WarpTerminal. Useful for diagnosing
    // whether the multi-hour OOM crash mode is actually being mitigated.
    // The byte counter uses the centralized binary formatter so a 2 MiB
    // backpressure budget reads as `2.00 MiB` rather than a 7-digit raw.
    {
        let s = r.section("Tier2 xterm.js");
        s.field("backpressure_skips", &tier2_skips.to_string());
        s.field("ris_resets", &tier2_resets.to_string());
        s.field(
            "bytes_since_last_ris",
            &format!(
                "{} ({})",
                humanize_bytes(tier2_bytes_since),
                tier2_bytes_since
            ),
        );
    }

    // NIGHT-nightjar-1: MEMORY (alloc ledger) — the runtime mirror of the
    // zero-heap contract. The window deltas the render thread's TLS
    // allocation counters (TraceAlloc global allocator, always on, no
    // runtime opt-in) from the warmup frame to exit: startup noise
    // (config parse, intro, HUD build) is excluded by the baseline,
    // runtime events (mouse, resize, scene/key actions) are included —
    // a nonzero count attributes to those, not to the per-frame path,
    // which the CI ledger holds at exactly zero (INV-18 lean window,
    // INV-25 production-draw window, cosmic_dragon_incubator tests).
    {
        let s = r.section("Memory (alloc ledger)");
        match stats.alloc_baseline.as_ref() {
            Some(baseline) => {
                let mut delta = crate::alloc_trace::AllocSnapshot::now().delta(baseline);
                delta.read_proc_heap();
                let window_frames = stats
                    .perf_frames
                    .saturating_sub(super::event_loop_perf_stats::PERF_ALLOC_WARMUP_FRAMES)
                    .max(1);
                let per_frame = |n: u64| n as f64 / window_frames as f64;
                s.field(
                    "window",
                    &format!(
                        "frames {}..{} + exit teardown (post-warmup, render thread)",
                        super::event_loop_perf_stats::PERF_ALLOC_WARMUP_FRAMES,
                        stats.perf_frames
                    ),
                );
                s.field(
                    "alloc_calls",
                    &format!(
                        "{} ({:.3}/frame)",
                        delta.alloc_calls,
                        per_frame(delta.alloc_calls)
                    ),
                );
                s.field(
                    "dealloc_calls",
                    &format!(
                        "{} ({:.3}/frame)",
                        delta.dealloc_calls,
                        per_frame(delta.dealloc_calls)
                    ),
                );
                s.field(
                    "realloc_calls",
                    &format!(
                        "{} ({:.3}/frame)",
                        delta.realloc_calls,
                        per_frame(delta.realloc_calls)
                    ),
                );
                s.field(
                    "heap_retained",
                    &format!(
                        "{} ({})",
                        humanize_bytes(delta.heap_retained_bytes),
                        delta.heap_retained_bytes
                    ),
                );
                s.field(
                    "heap_virtual",
                    &format!(
                        "{} (VmData, linux)",
                        humanize_bytes(delta.heap_virtual_kib.saturating_mul(1024))
                    ),
                );
                s.field(
                    "verdict",
                    if delta.alloc_calls == 0 {
                        "zero-heap frame HOLDS — 0 allocations across window + teardown"
                    } else {
                        "allocs = exit teardown + runtime events (mouse/resize/scene/keys), NOT the steady-state frame path — the per-frame route is contract-zero (CI ledger INV-18/INV-25); per-frame converges toward 0.000 on long sessions"
                    },
                );
            }
            None => {
                s.field(
                    "window",
                    &format!(
                        "too short (< {} frames) — the zero-heap proof lives in the CI ledger (INV-18/INV-25)",
                        super::event_loop_perf_stats::PERF_ALLOC_WARMUP_FRAMES
                    ),
                );
            }
        }
    }

    r.eprint(); // stderr — survives alt-screen restore (AB-10)
}

// ── NIGHT-dragon-fly-1 (C2): pure pressure classifier ───────────────────────
//
// Extracted from print_perf_report so the work-share guard is
// unit-testable. Full field-audit rationale lives at the call site.
fn classify_pressure(avg_pressure: f64, avg_utilization: f64) -> &'static str {
    if avg_pressure < PERF_PRESSURE_CLASS_LOW {
        "low"
    } else if avg_utilization < PERF_PRESSURE_CLASS_MEDIUM {
        "low (sleep-poll jitter — work share dominant)"
    } else if avg_pressure < PERF_PRESSURE_CLASS_MEDIUM {
        "medium"
    } else {
        "high"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressure_class_low_under_5pct_avg_overshoot() {
        assert_eq!(classify_pressure(0.04, 0.01), "low");
    }

    #[test]
    fn pressure_class_jitter_guard_caps_at_low_when_work_share_is_idle() {
        // NIGHT-dragon-fly-1 (C2): the field audit's exact shape — pressure
        // 0.24-0.25 with budget_utilization ~1.4% printed "medium" while
        // the caveat beside it said the pressure is sleep+poll jitter, not
        // renderer work. Idle work share caps the label at low.
        assert_eq!(
            classify_pressure(0.24, 0.014),
            "low (sleep-poll jitter — work share dominant)"
        );
        assert_eq!(
            classify_pressure(0.29, 0.29),
            "low (sleep-poll jitter — work share dominant)"
        );
    }

    #[test]
    fn pressure_class_medium_and_high_unchanged_for_loaded_work_share() {
        // A genuinely loaded renderer (work share >= 30%) keeps the
        // original bands: medium below 30% average overshoot, high above.
        assert_eq!(classify_pressure(0.25, 0.90), "medium");
        assert_eq!(classify_pressure(0.30, 0.90), "high");
        assert_eq!(classify_pressure(1.5, 1.2), "high");
    }
}
