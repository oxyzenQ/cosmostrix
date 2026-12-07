// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Post-config bench dispatch.
//!
//! Extracted from `main.rs` to keep that file under the 800-LOC cap.
//! Pure code motion — no behavior change.
//!
//! Routes to the appropriate runner based on bench flags:
//! - `--bench-all` → scaling benchmark (JSON output if --json)
//! - `--benchmark` → premium benchmark (report-engine output)
//! - `--bench-replay` → deterministic replay oracle (night-frontier-Z1)
//! - `--bench-frames N` → legacy CI benchmark (parseable BENCH: format)
//! - (none) → interactive mode (the main rain loop)
//!
//! Returns `Some(Ok(()))` when a bench dispatch fires (caller returns
//! immediately). Returns `None` for the interactive path (caller invokes
//! `run_interactive` separately so it can route errors through the
//! post-exit verbose dump).

use crate::app::CloudConfig;
use crate::bench;
use crate::config::Args;
use crate::output::{eprintln_safe, println_safe};

/// Check post-config bench dispatchers.
///
/// Returns `Some(Ok(()))` when a bench dispatch fires (caller should
/// return the result immediately). Returns `None` when no bench flag
/// matched — caller should proceed to interactive mode.
pub(crate) fn dispatch_bench(
    args: &Args,
    cloud_cfg: &CloudConfig,
    fps_user_set: bool,
) -> Option<std::io::Result<()>> {
    if args.bench_all {
        crate::bench_helpers::warn_bench_noop_flags(args, fps_user_set);
        let duration =
            crate::bench_helpers::resolve_bench_duration_args(&args.bench_duration).unwrap_or(2);
        match crate::bench_scale::run_scaling_benchmark(cloud_cfg, duration) {
            Ok(results) => {
                if args.json {
                    println_safe!(
                        "{}",
                        crate::bench_scale::build_scaling_json(&results, &cloud_cfg.scene_name)
                    );
                }
                return Some(Ok(()));
            }
            Err(e) => return Some(Err(e)),
        }
    }

    if args.benchmark {
        crate::bench_helpers::warn_bench_noop_flags(args, fps_user_set);
        // NIGHT-perf-2: the cosmetics harness routes through the silent
        // measurement loop (bench_cosmetics::run_cosmetics_benchmark);
        // the plain premium loop stays the default Z-6 critical-path run.
        if cloud_cfg.bench_cosmetics {
            return Some(crate::bench_cosmetics::run_cosmetics_benchmark(cloud_cfg));
        }
        return Some(bench::run_premium_benchmark(cloud_cfg));
    }

    // night-frontier-Z1 (Proof Moat 1a): the replay oracle routes BEFORE
    // the plain --bench-frames branch so `--bench-replay --bench-frames N`
    // reaches the oracle with N as the sequence length (the oracle is the
    // more specific dispatch; the legacy benchmark keeps every other
    // --bench-frames invocation).
    if args.bench_replay {
        crate::bench_helpers::warn_bench_noop_flags(args, fps_user_set);
        return Some(bench::run_replay(cloud_cfg));
    }

    if let Some(_bench_frames) = args.bench_frames {
        crate::bench_helpers::warn_bench_noop_flags(args, fps_user_set);
        return Some(bench::run_benchmark(cloud_cfg));
    }

    // night-dragon-fly-2: --json and the baseline flags are benchmark
    // reporting knobs with no interactive effect — a silent drop
    // contradicts the no-silent-failure contract (finding 14 of the
    // night-dragon-fly-1 audit), so the no-op is announced before the
    // rain starts.
    if args.json {
        eprintln_safe!(
            "! --json has no effect in interactive mode (it reports \
             benchmarks; use --benchmark)"
        );
    }
    if args.save_baseline.is_some() {
        eprintln_safe!(
            "! --save-baseline has no effect in interactive mode (use \
             --benchmark)"
        );
    }
    if args.compare_baseline.is_some() {
        eprintln_safe!(
            "! --compare-baseline has no effect in interactive mode (use \
             --benchmark)"
        );
    }

    None
}
