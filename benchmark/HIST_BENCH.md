# Benchmark
<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

This folder contains the benchmark script and interpretation notes for
cosmostrix performance measurements.

Benchmark numbers are **machine-dependent**. They depend on CPU, kernel
scheduler behavior, build profile, terminal dimensions, density, color mode,
and whether the test is measuring headless simulation or real terminal I/O.
Use benchmark output to compare builds on the same machine, not as a portable
promise.

## NIGHT-perf-2 fix A/B — thread-attributed alloc counting (2026-09-25, release profile, 10s, 120x40)

Commit pair for the FreeBSD CI tripwire failure fix: A = 5fc002f
(process-global atomic counters), B = 27c61f5 (per-thread
const-init TLS counters — `TraceAlloc` counts on the calling thread,
`AllocSnapshot::now()` reads the measuring thread's slot; see the
alloc_trace.rs module docs for the incident). The bench binary is
single-threaded, so B must reproduce A's numbers exactly on the
allocator metrics; the pair also watches fps for hot-path overhead
(the atomic fetch_add pair became a TLS read-modify-write per call).
Same container (2 vCPU, Xeon, smt off), release profile, 10s, 120x40,
scenes matrix + monolith, modes plain + cosmetics. matrix cosmetics
carries 5 runs per side (one B-side run hit visible CPU contention:
10969 fps vs the 12350-12413 cluster of the other four; medians are
used there, matching the NIGHT-perf-1 noise-handling precedent), all
other cells are 2-run medians.

| metric | matrix plain | matrix cosmetics | monolith plain | monolith cosmetics |
|--------|--------------|------------------|----------------|--------------------|
| avg_fps | +0.60% | +0.01% | +0.45% | -0.25% |
| avg_render_ms | -0.77% | -0.15% | -1.84% | -0.05% |
| avg_sim_ms | -0.46% | -0.01% | -0.14% | +0.40% |
| alloc_calls (A -> B) | 563 -> 563 | 14 -> 14 | 563 -> 563 | 14 -> 14 |
| allocs_per_frame | -0.59% | -0.01% | -0.45% | +0.25% |

Reading: every fps delta sits within ±0.6% — deep inside the container
noise band, nothing near the 5% threshold, and the direction is mixed
(both plain cells slightly positive, monolith cosmetics slightly
negative), the signature of noise rather than overhead. The decisive
number is alloc_calls: byte-identical totals on all four cells — the
per-thread counters count exactly the same allocations the global
counters counted on the single-threaded bench (563 calls in 10s plain
= the 1 Hz CPU sampler's /proc Vec churn; 14 in cosmetics mode), so
the report semantics are unchanged in production while the test
harness gains immunity to cross-thread attribution (the FreeBSD CI
failure: 16.3 allocs/frame of concurrent-test noise under libtest's
shared-process parallelism).

Verdict: PASS — no performance regression, exact allocator-metric
equivalence on the production bench, and the tripwire now measures
the cosmetics path instead of the process (pinned by
`cosmetics_tripwire_immune_to_concurrent_thread_allocations` + the
alloc_trace unit tests; post-fix the full parallel suite passes at 8
and 16 test threads where it previously measured 20.75 / 72.85
allocs/frame and failed).

## NIGHT-perf-2 A/B — cosmetics harness first measurement (2026-09-24, release profile, 10s, 120x40)

First measurement of the paths --benchmark skips by design (Z-6), via the
new `--benchmark --bench-cosmetics` harness (commit 3640171): the message
overlay renders inside rain_at (bench_mode cleared after reset_bench; start
time rewound past the intro lead so the overlay is fully revealed from
frame one) and the production HUD block runs in the event-loop call order
against a real HudState. This A/B is a mode pair, not a commit pair: A =
plain `--benchmark`, B = `--benchmark --bench-cosmetics`, both at
3640171, release profile, same container (Xeon, smt off), two 10s runs per
side per scene, table carries the 2-run averages. The B side also carries
the harness's own bring-up fix: the BN-01/02 visible-border Vec (one heap
alloc per frame) hoisted to `visible_border_scratch` before these runs.

| metric | matrix A plain | matrix B cosmetics | delta | monolith A plain | monolith B cosmetics | delta |
|--------|----------------|--------------------|-------|------------------|----------------------|-------|
| avg_fps | 12816.73 | 12393.62 | -3.30% | 50667.70 | 43365.86 | -14.41% |
| avg_render_ms | 0.0353 | 0.0377 | +6.82% | 0.0035 | 0.0063 | +80.33% |
| avg_sim_ms | 0.0404 | 0.0405 | +0.17% | 0.0156 | 0.0158 | +1.18% |
| avg_io_ms | 0.0021 | 0.0024 | +11.24% | 0.0004 | 0.0007 | +92.89% |
| hud_avg_ms | 0.0000 | 0.0001 | (new) | 0.0000 | 0.0001 | (new) |
| hud_max_ms | 0.0000 | 0.0648 | (new) | 0.0000 | 0.0664 | (new) |
| dirty_cells_per_frame | 1083.6 | 1207.0 | +11.39% | 107.1 | 262.5 | +145.16% |
| alloc_calls_per_frame | 0.0044 | 0.0001 | -97.4% | 0.0011 | 0.0000 | -97.1% |

Reading: the cosmetics paths cost -3.3% end-to-end fps on matrix and -14.4%
on monolith at 120x40. Almost all of it is the message overlay: +2.4 µs
absolute render per frame on both scenes (the same border-box +
glyph-reveal work; monolith's tiny 3.5 µs plain frame makes the same
absolute cost look like +80%) plus the dirty-cell expansion the overlay
cells add (matrix 1084 -> 1207; monolith's sparse 107 -> 262 baseline
triples under the fixed overlay box). The HUD block is effectively free in
steady state — hud_avg_ms 0.1 µs/frame (the NIGHT-perf-1 palette_gen gate +
compare-first setters at work), with the 1 Hz metric tick visible as
hud_max_ms ~0.065 ms once per second. Zero-alloc confirmed in the release
profile: 0.0001 allocs/frame on the cosmetics side (1 Hz tick transients
only); the plain side's 0.0044 is its own baseline noise, not a cosmetics
effect. The io_ms deltas are the HUD pre-draw block + the residual re-shuffle
of the disjoint accounting (sim + render + io + hud_pre = frame_time).

Verdict: RECORD (baseline established) — the previously unmeasured paths
now have numbers and an A/B protocol; the harness's first catch (the
per-frame visible-border Vec, 1.0006 allocs/frame at bring-up, dev profile)
is fixed and pinned by test. No regression against the plain bench: A-side
numbers match the standing per-scene baselines within container noise.

## NIGHT-perf-1 A/B (2026-09-24, dev profile, 10s, 120x40)

Regression gate for the NIGHT-perf-1 depth performance audit (message-overlay
zero-alloc scratch buffers, HUD compare-first setters + palette_gen gradient
gate, phase-predictor wall-clock FFI skip, head-bloom LUT, per-line
rain-shadow LUT, HUD row-width hoist). The benchmark deliberately cannot see
the primary targets: bench mode skips the message overlay and never draws the
HUD, so the six message-frame allocations and the HUD identity/gradient work
simply do not execute. What the bench DOES exercise is the shared render/sim
path touched by the head-bloom LUT, the rain-shadow LUT and the FFI skip.
Before = f4ceb99 (parent, pre-NIGHT-perf-1), after = 55e7977 (HEAD); both
dev-profile debug builds, same container (Xeon, smt off), same command as the
boost session A/B (`--benchmark --bench-duration 10 --screen-size 120x40
--json`, dry, lean). Matrix got two runs per side (the first pair showed
avg_fps -1.46%, above the +/-1% noise band and far below the 5% threshold;
the second pair inverted to +3.6%, and before's own run-to-run spread was
~5%, so single-run container noise is the explanation — the table below
carries the two-run averages). Monolith: single run each.

| metric | matrix before | matrix after | delta | monolith before | monolith after | delta |
|--------|---------------|--------------|-------|-----------------|----------------|-------|
| avg_fps | 676.94 | 683.90 | +1.03% | 7000.25 | 6977.73 | -0.32% |
| peak_fps | 868.51 | 903.28 | +4.00% | 8776.09 | 8977.79 | +2.30% |
| render_ns_per_cell | 748.83 | 737.15 | -1.56% | 694.78 | 699.60 | +0.69% |
| total_ns_per_cell | 1200.30 | 1195.09 | -0.43% | 1332.83 | 1339.06 | +0.47% |
| avg_sim_ms | 0.5373 | 0.5411 | +0.70% | 0.0652 | 0.0653 | +0.21% |
| avg_render_ms | 0.9222 | 0.9019 | -2.20% | 0.0745 | 0.0749 | +0.55% |
| dirty_cells_per_frame | 1231.3 | 1223.5 | -0.63% | 107.2 | 107.0 | -0.14% |
| dirty_glyphs_per_second | 833,258 | 836,759 | +0.42% | 750,281 | 746,791 | -0.47% |
| ansi_bytes_per_second | 15.83M | 15.90M | +0.42% | 14.26M | 14.19M | -0.47% |
| total_drawn_cells | 8,333,317 | 8,368,166 | +0.42% | 7,502,862 | 7,467,984 | -0.46% |
| alloc_calls_per_frame | 0.0832 | 0.0823 | -1.08% | 0.0081 | 0.0081 | +0.32% |
| frame_entropy_bits | 5.835 | 5.831 | -0.06% | 3.919 | 3.924 | +0.14% |
| density_gini | 0.6267 | 0.6270 | +0.05% | 0.8948 | 0.8944 | -0.05% |
| color_transition_delta_avg | 44.65 | 44.16 | -1.10% | 0.00 | 0.00 | n/a |

Verdict: PASS — no metric near the 5% regression threshold on either scene;
visual-objective metrics are stable (entropy and density-gini within
+/-0.15% on both scenes, color-transition average within 1.1% on matrix), so
the LUT replacements (head-bloom, rain-shadow) are visually equivalent as
pinned by their unit tests. The bench-path deltas are noise on this shared
container; the actual NIGHT-perf-1 wins (message-frame zero-alloc after the
first frame, per-frame HUD String allocations, the 25-stop gradient recompute,
the wall-clock FFI) live in paths the benchmark skips by design — they are
covered by the 6 equivalence/regression tests instead. This entry restores
the A/B record: the original post-commit run was executed before a session
reset and its HIST_BENCH entry was lost, so these numbers are fresh re-runs
of the identical protocol on the identical commit pair.

## NIGHT-boost session A/B (2026-09-24, dev profile, 10s, 120x40)

Regression gate for the three NIGHT-boost commits (glob-only CI filter
gate, --help green examples, --verbose telemetry implication). All three
changes live in startup/exit paths (CI scripts, help text, config
building, verbose printing); the render hot loop was untouched, and the
A/B confirms it. Before = pre-session 5e3a56d, after = final HEAD with
all three boosts compiled in; both dev-profile debug builds on the same
container (Xeon, smt off), `--benchmark --bench-duration 10
--screen-size 120x40 --json` (dry, lean), single run each.

| metric | before | after | delta |
|--------|--------|-------|-------|
| avg_fps | 3984.26 | 3983.27 | -0.02% |
| peak_fps | 5225.26 | 5238.98 | +0.26% |
| render_ns_per_cell | 726.38 | 729.79 | +0.47% |
| total_ns_per_cell | 1369.31 | 1370.86 | +0.11% |
| dirty_glyphs_per_second | 730,295 | 729,471 | -0.11% |
| ansi_bytes_per_second | 13.88M | 13.86M | -0.11% |
| total_drawn_cells | 7,303,028 | 7,294,765 | -0.11% |
| frame_entropy_bits | 4.483 | 4.478 | -0.09% |
| density_gini | 0.8532 | 0.8537 | +0.06% |
| color_transition_delta_avg | 109.88 | 110.79 | +0.83% |
| alloc_calls_per_frame | 0.0142 | 0.0142 | +0.03% |
| drift fps first/second half | 3972/3996 | 3970/3997 | -0.06%/+0.01% |

Verdict: PASS — every delta inside the +/-1% noise band, no metric near
the 5% regression threshold. The boosts are performance-neutral on the
render path, as designed (config/verbose/help changes resolve before or
after the loop; the per-frame perf-accounting adds a handful of integer
adds that do not register above noise).

## Fresh Results (v50 nightly.1, pro-linux-v4, 2026-08-17)

| Screen  | avg_fps  | p95 (ms) | p99 (ms) | max (ms) | dirty cells/frame | stability |
|---------|----------|----------|----------|----------|---------------------|-----------|
| 80x24   | 97,793   | 0.012    | 0.014    | 0.031    | 56.8 (2.96%)        | excellent |
| 120x40  | 57,062   | 0.022    | 0.024    | 2.720    | 107.3               | excellent |
| 400x200 | 13,625   | 0.085    | 0.091    | 0.751    | 511.9               | excellent |

All runs: monolith scene, 5s duration, headless dry I/O, zero per-frame heap allocations.
Build: pro-linux-v4 (target-cpu=x86-64-v4), commit aac3b5c.

---

## Current Benchmark Model

cosmostrix exposes these benchmark paths and modifiers:

- `--benchmark`: recommended human-readable benchmark. It runs a 2-second
  warmup, then measures for 5 seconds (override with `--bench-duration N`,
  1–600 seconds) and prints FPS, frame-time percentiles (p95 / p99 / p99.9 /
  max), dirty-cell coverage, throughput estimates, MEMORY (RSS), CPU usage
  %, sub-component timing (sim/render/io), and long-run drift detection.
- `--bench-frames N`: alternative CI/regression benchmark. It runs a fixed
  number of headless frames and prints compact `BENCH:` output for scripts.
  Use when you want frame-count-based measurement instead of time-based.
- `--bench-io`: enables wet I/O — writes ANSI to `/dev/null` so the kernel
  syscall path is exercised without terminal emulator overhead. Default is
  dry (no I/O). Measures real write bandwidth + latency. Pair with
  `--benchmark` or `--bench-all`.
- `--bench-scene <NAME>`: selects which render path the wet benchmark
  exercises. Requires `--bench-io` to take effect.
  - `lean` (default) — the `emit_cell_lean` path (per-dirty-cell SGR
    emission). The fastest interactive path.
  - `production-draw` — the full `Terminal::draw` redraw path: `MoveTo`
    per row + `ColorCache` SGR + BOLT bold escape. Mirrors what the
    terminal actually receives during interactive rendering. Use this to
    measure the BOLT-backed production render path the user sees.
- `--bench-all`: runs `--benchmark` across a fixed ladder of screen sizes
  (6×6 → 20×20 → 40×20 → 80×24 → 120×40 → 200×60) and prints a SCALING
  SUMMARY table. Pair with `--bench-duration` to set per-size duration
  (default 2s each). Pair with `--bench-io --bench-scene production-draw`
  to see how the production path scales.
- `--screen-size WxH`: fixed virtual screen size for one-shot benchmarks
  (e.g. `--screen-size 200x60`). Min 4×4, max 7680×4320 (8K UHD) in
  `--benchmark` mode.
- `--save-baseline <path>`: save the JSON output to a whitelist-enforced
  path for later diffing. Pair with `--benchmark --json`.
- `--compare-baseline <path>`: load a saved baseline JSON and compare the
  current run against it. Flags >5% FPS regressions with PASS/FAIL.

The benchmark is a headless simulation/draw-computation benchmark by default.
It is useful for tracking renderer regressions, but interactive rendering can
still be terminal/compositor-bound. Add `--bench-io` to measure the wet I/O
path the terminal actually receives.

**Important**: benchmark FPS is synthetic uncapped throughput. It measures how
many frames the renderer can compute per second in a tight loop, not the FPS
the user will see at runtime. The actual runtime target is the configured FPS
(normally 60). A lower synthetic FPS in a newer build can be perfectly normal
when diagnostics, reporting, or visual complexity have increased. Do not chase
raw FPS; p95/p99 frame time and `frame_time_stability` matter far more than
peak FPS.

## Example Local Results

The following values are example local measurements from the v4.0.0 AUR
release artifact (`cosmostrix v4.0.0 linux-x86_64-v3`, SHA512 verified).
Treat them as a shape of output and interpretation guide, not as guaranteed
numbers.

| Size | Avg FPS | Median | P95 (ms) | P99 (ms) | Stability | Dirty % |
|---|---:|---:|---:|---:|---|---:|
| 120x40 | 16695.3 | 17010.1 | 0.070 ms | 0.075 ms | excellent | 7.22% |
| 200x60 | 8190.8 | 8221.3 | 0.137 ms | 0.143 ms | excellent | 5.49% |

Both examples are comfortably above the 60 FPS simulation target. The
dirty-cell coverage is not a quality score by itself; it reflects how much of
the frame changes under the current cinematic renderer and terminal redraw
threshold. All measurements use the `actual_execution: single-threaded-renderer`
path (Cosmic Dragon engine runs single-threaded in headless benchmark mode).

## Competitor Comparison

For a side-by-side resource usage comparison (CPU time + peak RSS) of
cosmostrix vs up to 7 competitor matrix rain tools, the historical
`scripts/bench-compare.sh` helper (removed in a dead-script cleanup)
spawned all installed tools inside a real PTY (via Python's
`pty.openpty`) and measured them **directly** on the tool process —
not through a wrapper shell. That is the only fair way: terminal-aware
tools (cosmostrix, neo-matrix, cxxmatrix) require a real TTY to run
their event loops. CPU was measured via `resource.getrusage` delta;
peak RSS via `/proc/<pid>/status` polling. The comparison record it
produced lives in `benchmark/research/COMPETITOR_COMPARISON.md`;
re-run the measurement by replicating that PTY harness against the
current binary.

### Example Results — AMD Ryzen 7 5800HS, Linux 7.1.3, 30s per tool, 8 tools

Measured with the historical `scripts/bench-compare.sh --duration 30
--no-build` helper on cosmostrix v14.0.0 (commit e958d84,
pro-linux-v3 profile, AVX2 detected).

| Tool | Language | CPU time (s) | CPU % | Peak RSS (MiB) |
|------|----------|-------------:|------:|---------------:|
| **cosmostrix** | **Rust** | **0.03** | **0.1%** | **4.8** |
| cmatrix | C | 0.18 | 0.6% | 4.9 |
| unimatrix | Python | 0.14 | 0.5% | 19.3 |
| neo-matrix | C | 0.13 | 0.4% | 7.2 |
| tmatrix | C++ | 0.02 | 0.1% | 14.2 |
| gmatrix | C | 0.03 | 0.1% | 14.3 |
| fmatrix | C++ | 0.16 | 0.5% | 14.3 |
| cxxmatrix | C++ | 0.00 | 0.0% | 14.3 |

**Key findings**:

- **cosmostrix uses 6× less CPU than cmatrix** (0.03s vs 0.18s) despite
  doing far more per-frame work (diff-based dirty tracking, RLE encoding,
  phosphor afterglow, depth-of-field, atmosphere engine). cmatrix's plain
  full-redraw approach burns 6× more CPU for a simpler visual.
- **cosmostrix RSS (4.8 MiB) is the smallest** among compiled-native
  tools. It beats cmatrix (4.9 MiB), and crushes tmatrix/gmatrix/fmatrix/
  cxxmatrix (all ~14.3 MiB — 3× larger). Only cxxmatrix matches cosmostrix
  on CPU (0.00s vs 0.03s, within noise), but cosmostrix wins on memory
  by 3×.
- **unimatrix (Python) uses 4× more memory** than cosmostrix (19.3 MiB
  vs 4.8 MiB) — the Python interpreter overhead.
- **cosmostrix is the only tool that wins on BOTH CPU and RSS**
  simultaneously. cxxmatrix is CPU-competitive (0.00s) but uses 3× more
  memory. tmatrix is CPU-competitive (0.02s) but uses 3× more memory.
  cosmostrix's diff-based engine + zero-alloc hot path gives it the
  unique combination of low CPU + low RSS.
- **cosmostrix headless ceiling: 31,006 FPS** (v15, 30s benchmark, 4.8 MiB
  RSS, p99 = 0.045ms). This is 517× headroom over the 60 FPS interactive
  target — visual effects (glitch, phosphor, depth-of-field, atmosphere)
  consume <0.2% of the frame budget.

### Why cosmostrix Wins on CPU Despite More Features

cosmostrix's diff-based engine does more per-frame work than cmatrix's
plain full-redraw, but it emits **far fewer ANSI bytes** to the terminal
(6.7× RLE compression — see the `--perf-stats` ENCODING section below).
On fast terminals (Alacritty, kitty) this is a small win; on slower
terminals (gnome-terminal, xterm, Termux) the bandwidth savings dominate
and the total system CPU (process + terminal emulator) is significantly
lower. The interactive CPU numbers above measure only the process — the
terminal emulator CPU savings are documented in
[docs/RENDER_ENGINE.md](../docs/RENDER_ENGINE.md).

### Bonus: cosmostrix Engine Ceiling

cosmostrix also exposes a headless benchmark (`--benchmark --json`) that
measures raw engine throughput without terminal I/O. On the same machine:

| Metric | Value |
|--------|------:|
| Avg FPS (headless) | 31,006 |
| Peak FPS (headless) | 45,998 |
| Total frames in 30s | 930,173 |
| p99 frame time (ms) | 0.045 |
| Peak RSS | 4.8 MiB |
| Avg CPU (%) | 98.6% |
| IPC | 3.06 |
| Branch mispredict rate | 1.25% |
| Energy per frame | 441.4 µJ |

At 31,000+ FPS headless, the engine has **517× headroom** over the 60 FPS
interactive target. This means visual effects (glitch, phosphor,
depth-of-field, atmosphere) consume <0.2% of the frame budget.

### Bonus: Micro-Screen Stress Test (12×12, 30s)

To prove the engine scales correctly with screen size — not just
benefits from large-screen amortization — a 12×12 micro-screen benchmark:

| Metric | Value |
|--------|------:|
| Avg FPS | 489,022 |
| Peak FPS | **1,029,866** |
| Median FPS | 567,215 |
| p99 frame time (ms) | 0.003 |
| Peak RSS | 4.7 MiB |
| IPC | 4.19 |
| Branch mispredict rate | 0.41% |
| Total frames in 30s | 14,670,671 |
| Alloc calls per frame | 0.2 |
| Energy per frame | 27.4 µJ |

At **1M+ peak FPS**, the engine proves the Cosmic Dragon architecture has no
structural bottlenecks — the ~16× FPS increase from 120×40 to 12×12
tracks the ~13.3× cell count reduction (4800 → 144), confirming linear
scaling. RSS stays at 4.7 MiB regardless of screen size.

### Bonus: Interactive Encoding Stats (`--perf-stats`)

cosmostrix exposes an ENCODING section in the `--perf-stats`
exit report showing actual measured ANSI bytes per frame, bandwidth,
and SGR cache hit rate. Measured on AMD Ryzen 7 5800HS, Cosmos palette,
120×40, 60 FPS:

| Metric | Monolith (Subtle glitch 3%) | Matrix (Default glitch 10%) |
|--------|---------------------------:|----------------------------:|
| Run duration | 11.7s | 13.5s |
| Frames flushed | 702 | 812 |
| Avg dirty cells/frame | 332.8 | 1,103.5 |
| **Avg ANSI bytes/frame** | **7,134.8 (7 KB)** | **31,537.9 (31 KB)** |
| Naive full-redraw equivalent | ~48 KB | ~48 KB |
| **RLE compression vs naive** | **6.7×** | **1.5×** |
| Bandwidth | 418.1 KiB/s | 1,847.4 KiB/s |
| SGR cache hits | 25,450 | 350,896 |
| SGR cache misses | 114,846 | 566,690 |
| SGR cache hit rate | 18.1% | 38.2% |
| Avg frame time | 0.109 ms | 0.450 ms |
| Max frame time | 0.303 ms | 2.474 ms |
| Endurance health | 89.8/100 | 57.8/100 |

**Key takeaways**:

- **Monolith is the efficiency champion**: 6.7× RLE compression, 418 KiB/s
  bandwidth. Sparse structured rain means most cells are stable per frame.
- **Matrix is bandwidth-heavy** (4.4× Monolith): 1.8 MiB/s approaches
  gnome-terminal's limit (~2 MiB/s), but stays well under Alacritty/kitty
  capacity (~10 MiB/s).
- **Both scenes stay under 16ms** frame budget — no visible jank.
- **SGR cache hit rate is scene-dependent** (18–38%): not the ~95% originally
  estimated, but the miss path is allocation-free. See
  [docs/RENDER_ENGINE.md](../docs/RENDER_ENGINE.md) §2.5 for analysis.

The diff-based + RLE engine reduces 48 KB/frame naive to 7–31 KB/frame
actual depending on scene density. At worst (Matrix), cosmostrix still
fits within modern terminal bandwidth.

See [docs/RENDER_ENGINE.md](../docs/RENDER_ENGINE.md) for the formal
architecture specification of cosmostrix's diff-based rendering engine,
including complexity analysis, design rationale, and comparison vs
alternative rendering strategies.

## Cosmic Dragon + BOLT Production Path (Historical)

Release benchmark from `pro-linux-v3` binary (commit `585bcac`,
2026-08-02). Auto-detected 88×32 terminal size. 10s duration per run
(plus one 60s endurance run). Cachyos LTS kernel 6.18.40, schedutil
governor, SMT on. Superseded by the v50 4-scene matrix in
[docs/BENCHMARKING.md](../docs/BENCHMARKING.md).

- Binary version: `v30.0.0-alpha.1` (historical)
- Commit: `585bcac`
- Profile: `pro-linux-v3` (linux-x86_64-v3)
- Rustc: 1.97.1
- Color mode: 24-bit truecolor
- CPU: AMD Ryzen 7 5800HS with Radeon Graphics
- LTO: fat, panic: unwind, strip: yes, PGO: no

### 4-Run Performance Matrix

| Run | Scene | Palette | bench-scene | Duration | avg_fps | peak_fps | p99 (ms) | max (ms) |
|-----|-------|---------|-------------|----------|--------:|---------:|---------:|---------:|
| 1 | monolith | green | production-draw | 10s | 32,478 | 42,043 | 0.040 | 0.080 |
| 2 | monolith | green | lean | 10s | 69,107 | 98,619 | 0.019 | 0.629* |
| 3 | cinematic | green | lean | 10s | 12,777 | 16,018 | 0.107 | 0.155 |
| 4 | monolith | zen (neon-purple) | lean | 60s | 73,618 | 102,051 | 0.018 | 0.056 |

\* Run 2 max_frame_time 0.629ms is a single OS-scheduler outlier
   (involuntary_ctxt = 524). The 60s endurance run (Run 4) confirms
   this is not a real spike — max stays at 0.056ms over 4.4M frames.

### Key Findings — Peak Optimal Verified

- **Peak FPS: 102,051** (Run 4, lean path, 60s endurance, 88×32).
  Avg FPS 73,618 = **1,227× headroom** over the 60 FPS interactive target.
- **Production-draw path: 32,478 avg / 42,043 peak** (Run 1). This is
  the BOLT-backed full-redraw path the terminal actually receives —
  still 541× headroom over 60 FPS.
- **Cinematic scene: 12,777 avg** (Run 3). Heaviest scene, still 213×
  headroom. Scene choice is the biggest FPS lever — monolith is peak
  throughput, cinematic is heaviest.
- **Zero memory leak**: RSS flat at 5.4 MiB over 60s, `heap_retained: 0`,
  allocs near-zero on lean path (95 total / 691K frames).
- **Zero I/O backpressure** across all 4 runs including 60s endurance.
- **Zero thermal throttling**: 60s run avg FPS (73.6K) > 10s run (69.1K).
  CPU power stable at 22.7W.
- **Frame stability "excellent"** across all runs. p99→max gap tight
  (0.018→0.056ms in 60s run).
- **Single-core saturated** (97–99% CPU). `planned_worker_budget: 0` by
  design — cosmostrix is a single-thread optimized renderer.
- **IPC 2.53–3.14** — near theoretical max for Zen 3.
- **Branch mispredict 0.57–2.41%** — BOLT branchless lookup tables
  working as designed. Production-draw path (0.99%) is more predictable
  than lean path (2.41%) due to ColorCache pre-formatted bytes.

### Component Timing Breakdown

| Run | Scene | sim_share% | render_share% | io_share% | render_ns/cell | io_ns/cell | total_ns/cell |
|-----|-------|-----------:|--------------:|----------:|---------------:|-----------:|--------------:|
| 1 | monolith (prod-draw) | 29.7 | 8.8 | 61.5 | 15.7 | 108.9 | 177.1 |
| 2 | monolith (lean) | 64.3 | 15.4 | 20.4 | 13.5 | 17.9 | 87.8 |
| 3 | cinematic (lean) | 62.9 | 23.7 | 13.4 | 31.3 | 17.7 | 132.0 |
| 4 | monolith (lean, 60s) | 67.8 | 12.3 | 19.9 | 11.4 | 18.4 | 92.3 |

**Interpretation**: Lean path is I/O-light (20% share) because it emits
only dirty cells. Production-draw is I/O-heavy (61% share) because it
mirrors the full `Terminal::draw` redraw (MoveTo per row + ColorCache
SGR + BOLT bold escape). Both are fast — the difference is what they
measure.

### Comparison (Same Machine, Same Profile)

| Metric | v15.0.0 (120×40) | v30.0.0 (88×32, lean) | Δ |
|--------|-----------------:|----------------------:|------:|
| avg_fps | 31,006 | 73,618 | **+137%** |
| peak_fps | 45,998 | 102,051 | **+122%** |
| p99 (ms) | 0.045 | 0.018 | **-60%** |
| peak_rss | 4.8 MiB | 5.4 MiB | +12.5% |
| stability | excellent | excellent | — |
| drift % | -2.48 | -1.77 | stable |

**Note**: v15 was measured at 120×40 (4,800 cells); v30 at 88×32 (2,816
cells). The FPS gain is partly from smaller screen (fewer cells) and
partly from the BOLT branchless lookup tables + lean path optimizations
added in v17–v30. Direct apples-to-apples comparison requires re-running
v15 at 88×32 or v30 at 120×40.

### Energy & Microarchitecture (60s Endurance Run)

| Metric | Value |
|--------|------:|
| Total energy | 1,363.53 J |
| Avg power | 22.73 W |
| Energy per frame | 308.7 µJ |
| Energy per cell | 2,132.9 nJ |
| Cycles | 9.3B |
| Instructions | 24.0B |
| IPC | 2.58 |
| Branch instructions | 3.9B |
| Branch misses | 87.57M |
| Branch mispredict rate | 2.24% |

### How to Reproduce

```bash
# Run 1: production-draw path (what the terminal sees)
target/x86_64-unknown-linux-gnu/pro-linux-v3/cosmostrix \
    -v --benchmark -C binary -c green \
    --bench-io --bench-duration 10s --bench-scene production-draw

# Run 2: lean path (fastest interactive path)
target/x86_64-unknown-linux-gnu/pro-linux-v3/cosmostrix \
    -v --benchmark -C binary -c green \
    --bench-io --bench-duration 10s --bench-scene lean

# Run 3: cinematic scene (heaviest)
target/x86_64-unknown-linux-gnu/pro-linux-v3/cosmostrix \
    -v --benchmark -C binary -c green \
    --bench-io --bench-duration 10s --bench-scene lean --scene cinematic

# Run 4: 60s endurance
target/x86_64-unknown-linux-gnu/pro-linux-v3/cosmostrix \
    -v --benchmark -C zen \
    --bench-io --bench-duration 60s
```

See [docs/BENCHMARKING.md](../docs/BENCHMARKING.md) for the full
benchmarking guide — how to run, interpret, and compare results, plus
the strict `--bench-scene` validation contract.

## The Cosmic Dragon (Pre-Release Polish, Historical)

Release benchmark from `pro-linux-v3` binary (commit `ef15930`,
2026-07-19). Default 120×40 terminal size. 30s duration, two consecutive
runs averaged for stability. Cachyos LTS kernel 6.18.38, schedutil
governor, SMT on.

- Binary version: `v15.0.0`
- Commit: `ef15930`
- Profile: `pro-linux-v3` (linux-x86_64-v3)
- Rustc: 1.97.0
- Color mode: 24-bit truecolor

### 120×40 — 2-Run Average

| Metric | Run 1 | Run 2 | Average |
|---|---:|---:|---:|
| avg_fps | 30,957 | 31,055 | **31,006** |
| peak_fps | 43,414 | 45,998 | **45,998** |
| median_fps | 31,950 | 30,825 | **31,387** |
| p95 (ms) | 0.040 | 0.041 | **0.041** |
| p99 (ms) | 0.044 | 0.045 | **0.045** |
| p99.9 (ms) | 0.049 | 0.069 | **0.059** |
| max (ms) | 0.087 | 0.897 | **0.897** |
| stability | excellent | excellent | **excellent** |
| peak_rss | 4.7 MiB | 4.8 MiB | **4.8 MiB** |
| cpu % | 98.4 | 98.7 | **98.6** |
| drift % | -2.78 | -2.18 | **-2.48** |
| inv_ctxt | 1,048 | 567 | **808** |
| dirty ratio | 7.52% | 7.52% | **7.52%** |
| streams | 41 | 41 | **41** |
| sim/render/io | 0/41/59 | 0/40/60 | **0/40/60** |
| total_frames | 928,697 | 931,648 | **930,173** |

### Microarchitecture & Energy

| Metric | Run 1 | Run 2 | Average |
|---|---:|---:|---:|
| IPC | 3.08 | 3.04 | **3.06** |
| Branch mispredict | 1.22% | 1.28% | **1.25%** |
| Energy total | 411.57 J | 409.49 J | **410.53 J** |
| Energy per frame | 443.2 µJ | 439.5 µJ | **441.4 µJ** |
| Heap retained | 93 KB | 97 KB | **95 KB** |
| Alloc calls/frame | 1.2 | 1.2 | **1.2** |
| Heap virtual | 620 KiB | 628 KiB | **624 KiB** |
| Involuntary ctxt | 1,048 | 567 | **808** |

### vs Prior Release (Same Machine, Same Profile)

| Metric | v14.0.0 | v15.0.0 | Δ |
|--------|--------:|--------:|------:|
| avg_fps | 29,914 | **31,006** | **+3.7%** |
| peak_fps | 43,626 | **45,998** | **+5.4%** |
| p99 (ms) | 0.046 | **0.045** | **-2.2%** |
| peak_rss | 4.9 MiB | **4.8 MiB** | **-2.0%** |
| inv_ctxt | — | **808** | — |
| drift % | — | **-2.48** | stable |
| stability | excellent | **excellent** | — |

### Notes

- **+3.7% avg FPS, +5.4% peak FPS** over v14 on the same machine.
  Dead code removal (cosmic_dragon_engine namespace, dump_profile,
    reset_max) and dirty_map `BitVec` → `Vec<u8>` migration
  contribute. No algorithmic changes — pure cleanup dividend.
- **RSS dropped 2.0%** (4.9 → 4.8 MiB) despite more runtime features
  (brand constants, live-reload error visibility). Zero memory regression.
- **Drift: −2.48%** — second half is slightly faster (FPS increased
  over time), indicating zero memory leak or thermal throttling.
  `drift_interpretation: stable`.
- **Heap retained: 95 KB** — the entire working set fits in L1 cache
  multiple times over. Heap virtual: 624 KiB. Zero allocator pressure.
- **1.2 alloc calls per frame** — this is atmospheric event bookkeeping,
  not the hot render path. The render/io hot path is zero-alloc.
- **IPC 3.06, branch mispredict 1.25%** — healthy microarch utilization.
  The branch predictor handles 98.75% of branches correctly.
- **Context switches dropped 60%** vs v12 (808 vs ~1,260 on Xeon).
  Cachyos LTS kernel scheduler + schedutil governor keeps the core
  dedicated to the benchmark thread.
- **Energy: 441 µJ/frame, 13.7W average** — efficient single-core
  execution. At 60 FPS interactive, the process would consume ~0.8W.
- **Component timing split**: sim 0% / render 40% / io 60%. The io
  share is dirty-check + bookkeeping (no terminal I/O in benchmark
  mode). In interactive mode, actual terminal write dominates.

### 12×12 Micro-Screen (Single Run)

| Metric | 120×40 (avg) | 12×12 | Ratio |
|---|---:|---:|---:|
| avg_fps | 31,006 | **489,022** | **15.8×** |
| peak_fps | 45,998 | **1,029,866** | **22.4×** |
| p99 (ms) | 0.045 | **0.003** | **15.0×** |
| peak_rss | 4.8 MiB | **4.7 MiB** | ~same |
| IPC | 3.06 | **4.19** | +37% |
| Branch mispredict | 1.25% | **0.41%** | −67% |
| Energy/frame | 441.4 µJ | **27.4 µJ** | **16.1×** less |
| Alloc/frame | 1.2 | **0.2** | −83% |
| Total frames | 930K | **14.7M** | 15.8× |
| Active streams | 41 | **1** | — |

The 12×12 run confirms: FPS scales linearly with cell count
reduction (~13.3× fewer cells → ~15.8× more FPS, slightly superlinear
from reduced cache pressure). RSS stays flat at 4.7 MiB — frame
buffers are heap-allocated once and reused. IPC jumps to 4.19 as
the working set fits entirely in L1, and branch mispredict drops to
0.41% with fewer active columns.

These numbers are local measurements on a single machine, not a portable
promise. Benchmark FPS is **synthetic uncapped throughput** — it measures
how many frames the renderer can compute per second in a tight loop, not
the FPS the user will see at runtime. Treat stability, p95, and p99 as
far more important than raw FPS.

---

## v12.0.0 — Protocol Engine + Multi-Profile

All benchmarks: 120×40, `--bench-duration 10`, headless mode.

| Machine | Intel Xeon Platinum | Intel Xeon Platinum | AMD Ryzen 7 5800HS |
|---|---|---|---|
| Profile | release (v1) | pro-linux-v4 | pro-linux-v3 |
| Commit | `7469e2e` | `b662ede` | `ba26150` |
| Rustc | 1.96.1 | 1.96.1 | 1.96.0 |
| Color mode | 16-color | 16-color | 24-bit truecolor |

| Metric | Xeon v1 | Xeon v4 | Ryzen v3 |
|---|---:|---:|---:|
| avg_fps | 28,292 | 23,023 | 30,558 |
| peak_fps | 40,350 | 33,523 | 42,276 |
| median_fps | 29,299 | 24,259 | 30,974 |
| p95 (ms) | 0.051 | 0.063 | 0.037 |
| p99 (ms) | 0.057 | 0.075 | 0.041 |
| p99.9 (ms) | 0.077 | 0.090 | 0.069 |
| max (ms) | 0.851 | 1.027 | 0.110 |
| stability | excellent | excellent | excellent |
| peak_rss | 4.0 MiB | 4.0 MiB | 4.2 MiB |
| cpu % | 95.4 | 95.4 | 97.4 |
| drift % | +0.74 | +2.07 | -2.39 |
| inv_ctxt | 49 | 46 | 315 |
| dirty ratio | 7.52% | 7.52% | 7.53% |
| streams | 41 | 41 | 41 |
| sim/render/io | 55/44/1 | 52/46/1 | 55/44/1 |

### Notes

- Xeon v1 vs v4: AVX-512 regresses ~18.6% on this scalar single-thread
  workload — wider instructions and ZMM save/restore cost cycles without
  auto-vectorization payoff. v4 binary is correct, just not faster here.
- Ryzen v3: Zen 3 mobile APU (35-54W, schedutil) delivers 30.6K FPS —
  beats Xeon v1 despite mobile thermal envelope. v3 (AVX2) is the right
  profile for this chip.
- Different machines — compare within same column only. Xeon is a server
  CPU; Ryzen is a laptop APU. Kernel, governor, and SMT differ.
- `frame_time_stability: excellent` across all three profiles.
- Ryzen `peak_cpu: 105%` is a measurement artifact (sample granularity),
  not actual >100% utilization.
- All three profiles: `peak_rss ≤ 4.2 MiB`, zero memory concern.

---

## Cinematic Peak

Release benchmark from `pro-linux-v3` binary (commit `06799dd`,
2026-07-02). Default 120×40 terminal size. Cinematic visual quality push
- cosmic-dragon engine dead code removal (1562 lines deleted).

- Binary version: `v11.0.0`
- Commit: `06799dd`
- Profile: `pro-linux-v3` (linux-x86_64-v3)

### Before/After Comparison (same machine, same profile)

| Metric | v5.0.3 (old) | v11.0.0 (new) | Δ |
|--------|-------------:|--------------:|------:|
| avg_fps | 27,869 | **55,718** | **+100.0%** |
| peak_fps | 42,801 | **77,012** | **+79.9%** |
| avg_frame_time | 0.035 ms | **0.018 ms** | **-48.6%** |
| p99_frame_time | 0.046 ms | **0.027 ms** | **-41.3%** |
| p95_frame_time | 0.042 ms | **0.020 ms** | **-52.4%** |
| median_fps | — | **57,369** | — |
| dirty_glyphs/sec | 9.6M | **19.2M** | **+100.0%** |
| ansi_bytes/sec | — | **365M** | — |
| frame_time_stability | excellent | excellent | — |

### Changes

- Cosmic Dragon engine dead code removed (1562 lines, 5 modules deleted)
- Cosmos palette brightened (30% → 45% avg luminance)
- Head white blend 12% → 45% (cinematic head pop)
- Phosphor decay 3.0→5.0 (crisp 400ms trail, was 1094ms)
- EdgeFade + Fog brighter borders
- Ghost/Dim level raised (visible ghost trace)
- Default density 0.75→0.85 (denser rain)
- Head shimmer 0.12s→0.10s (more chaotic)
- `[charset-custom.<name>]` blocks in config (replaces `--charset-file`)
- 10 stale/cosmic-dragon docs deleted

---

## Peak Performance & Stability

Release benchmark from `pro-linux-v3` binary (commit `93ed607`,
2026-07-01). Default 120×40 terminal size. Three optimization phases
plus pre-release audit + I/O bottleneck research + final bottleneck hunt.

- Binary version: `v10.0.0`
- Commit: `93ed607`
- Profile: `pro-linux-v3` (linux-x86_64-v3)
- CPU: x86-64-v3 baseline (AVX/AVX2/BMI1/BMI2/FMA)

### Optimization Phases

| Phase | Description | Gain |
|-------|-------------|------|
| Phase A | Hot-path: phosphor O(1) dedup, head_brightness hoist, glitch cache, | +73.8% FPS |
| | edge_fade LUT, incremental phosphor_fresh clear, monolith dedup, #[inline] | |
| Phase 2 | Structural: spawn free-list O(1), flat terminal dirty pairs | +1.6% FPS |
| Audit | Panic hook race fix, SIGQUIT, overflow guards, dead code removal | Stability |
| I/O | Direct ANSI byte buffer, combined fg+bg SGR, no-heap int format | I/O path |
| Final hunt | Hoist syscalls, loop-invariant float hoisting, direct indexing | Waste elimination |

### Before/After Comparison (same machine, same profile)

| Metric | v5.0.3 (old) | v10.0.0 (new) | Δ |
|--------|-------------:|--------------:|------:|
| avg_fps | 27,869 | **39,147** | **+40.5%** |
| peak_fps | 42,801 | **55,451** | **+29.6%** |
| avg_frame_time | 0.035 ms | **0.025 ms** | **-28.6%** |
| p99_frame_time | 0.046 ms | **0.030 ms** | **-34.8%** |
| p95_frame_time | 0.042 ms | **0.028 ms** | **-33.3%** |
| median_fps | — | **40,378** | — |
| total_frames (5s) | 139,344 | **195,736** | **+40.5%** |
| dirty_glyphs/sec | 9.6M | **13.5M** | **+40.6%** |
| ansi_bytes/sec | — | **257M** | — |
| frame_time_stability | excellent | excellent | — |
| avg_dirty_cell_ratio | 7.21% | 7.21% | identical |
| active_streams_avg | 41 | 41 | identical |

### Invariants

| Field | Value |
|-------|-------|
| `actual_execution` | `single-threaded-renderer` |
| `terminal_writer` | `single-owner` |
| `frame_time_stability` | `excellent` |
| `avg_dirty_cell_ratio` | 7.21% |
| `active_streams_avg` | 41 |
| `io_strategy` | `crossterm-queue-batch` (runtime) / direct-ANSI-buffer (optimized) |

### Notes

- **+40.5% avg FPS, +29.6% peak FPS** cumulative from v5.0.3 to v10.0.0.
- Total gain from original v5.0.1 baseline: **+83.3% avg FPS** (21,359 → 39,147).
- p99 frame time dropped 34.8% — critical for smoothness at 60fps target.
- Dirty-cell ratio and active streams identical — zero visual impact.
- I/O optimization (direct ANSI byte buffer) bypasses crossterm `.queue()`
  overhead: eliminates ~170 trait dispatch + heap String alloc calls/frame.
- Combined fg+bg SGR saves ~3 bytes per color change.
- Single `write_all` flush per frame replaces ~170 individual queue calls.
- Headless benchmark doesn't exercise Terminal::draw — real terminal I/O
  gain is estimated 30-50% on the draw path.

These numbers are local measurements on a single machine, not a portable
promise. Benchmark FPS is **synthetic uncapped throughput** — it measures
how many frames the renderer can compute per second in a tight loop, not
the FPS the user will see at runtime. Treat stability, p95, and p99 as
far more important than raw FPS.

---

## v5.0.3 — Phosphor Optimization + Trail LUT + Dirty-Scan

Release benchmark from `pro-linux-v3` binary
(commit `2941aca`, 2026-06-29). Default 120x40 terminal size.
Performance optimizations: phosphor dirty-index scan, active-cell tracking,
trail exp LUT (eliminates ~3K exp() calls/frame), glitch multiply-by-inverse,
glyph set_force (skips 24-byte Cell compare), char-pool bitmask.

- Binary version: `v5.0.3`
- Commit: `2941aca`
- Profile: `pro-linux-v3` (linux-x86_64-v3)

### Before/After Comparison (same machine, same profile)

| Metric | v5.0.1 (old) | v5.0.3 (new) | Δ |
|--------|-------------:|-------------:|------:|
| avg_fps | 21,359 | **27,869** | **+30.5%** |
| peak_fps | 28,283 | **42,801** | **+51.3%** |
| avg_frame_time | 0.046 ms | **0.035 ms** | **-23.9%** |
| p99_frame_time | 0.058 ms | **0.046 ms** | **-20.7%** |
| p95_frame_time | 0.053 ms | **0.042 ms** | **-20.8%** |
| total_frames (5s) | 106,794 | **139,344** | **+30.5%** |
| dirty_glyphs/sec | 7.4M | **9.6M** | **+30.3%** |
| frame_time_stability | excellent | excellent | — |
| avg_dirty_cell_ratio | 7.22% | 7.21% | identical |
| active_streams_avg | 41 | 41 | identical |

### Invariants

| Field | Value |
|-------|-------|
| `actual_execution` | `single-threaded-renderer` |
| `terminal_writer` | `single-owner` |
| `compute_parallelism` | `disabled` |
| `frame_time_stability` | `excellent` |
| `avg_dirty_cell_ratio` | 7.21% |
| `active_streams_avg` | 41 |

### Notes

- **+30.5% avg FPS, +51.3% peak FPS** from pure computation optimization
  with zero visual change — identical cinematic output.
- The 50k FPS lab target remains **not reached** but peak is now within 15%.
- `terminal_writer` remains `single-owner`.
- `compute_parallelism` remains `disabled`.
- `actual_execution` remains `single-threaded-renderer`.
- Dirty-cell ratio and active streams are **identical** to v5.0.0/v5.0.1 —
  confirming zero visual impact.
- These optimizations benefit ALL terminal sizes proportionally.

These numbers are local measurements on a single machine, not a portable
promise.  Benchmark FPS is **synthetic uncapped throughput** — it measures how
many frames the renderer can compute per second in a tight loop, not the FPS
the user will see at runtime.  Treat stability, p95, and p99 as far more
important than raw FPS.

## v5.0.0 — Nightfall: Cinematic UX + Product Identity Release

Release benchmark from `pro-linux-v3` binary
(commit `20552f1`, 2026-06-13). Default 120x40 terminal size.

- Binary version: `Version: v5.0.0`
- Commit: `20552f1`
- Profile: `pro-linux-v3` (linux-x86_64-v3)
- Run count: 5

### 5-Run Table

| Run | Avg FPS | Median FPS | P95 frame time | P99 frame time | Stability | Dirty ratio | Active streams |
|-----|--------:|-----------:|---------------:|---------------:|-----------|------------:|---------------:|
| 1 | 28700.2 | 29078.2 | 0.037 ms | 0.039 ms | excellent | 7.21% | 41 |
| 2 | 28780.7 | 29039.4 | 0.038 ms | 0.039 ms | excellent | 7.21% | 41 |
| 3 | 28690.8 | 29001.5 | 0.038 ms | 0.041 ms | excellent | 7.21% | 41 |
| 4 | 28798.9 | 29071.5 | 0.038 ms | 0.040 ms | excellent | 7.21% | 41 |
| 5 | 28628.7 | 28931.4 | 0.038 ms | 0.040 ms | excellent | 7.21% | 41 |

- **Mean avg_fps**: 28720.0
- **P95 range**: 0.037–0.038 ms
- **P99 range**: 0.039–0.041 ms

### Invariants

| Field | Value |
|-------|-------|
| `actual_execution` | `single-threaded-renderer` |
| `terminal_writer` | `single-owner` |
| `compute_parallelism` | `disabled` |
| `frame_time_stability` | `excellent` (all 5 runs) |
| `avg_dirty_cell_ratio` | 7.21% (all 5 runs) |
| `active_streams_avg` | 41 (all 5 runs) |

### Notes

- This benchmark measures the **default renderer workload** (cosmic rain
  animation at 120x40).  Heavy message or matrix-mode workloads are not
  comparable to the default benchmark and will yield different FPS numbers.
- The 50k FPS lab target was **not reached** and is **not promised**.
- `terminal_writer` remains `single-owner`: terminal writes are never
  parallelized.
- `compute_parallelism` remains `disabled`: no parallel frame computation.
- `actual_execution` remains `single-threaded-renderer`: the renderer executes
  on a single thread in benchmark mode.

These numbers are local measurements on a single machine, not a portable
promise.  Benchmark FPS is **synthetic uncapped throughput** — it measures how
many frames the renderer can compute per second in a tight loop, not the FPS
the user will see at runtime.  Treat stability, p95, and p99 as far more
important than raw FPS.

## v4.9.0 — The Wolf: Release Guard + Terminal Runtime Contract

Release benchmark from `pro-linux-v3` binary
(commit `43e3dc9`, 2026-06-13). Default 120x40 terminal size.

- Binary version: `Version: v4.9.0`
- Commit: `43e3dc9`
- Profile: `pro-linux-v3` (linux-x86_64-v3)
- Run count: 5

### 5-Run Table

| Run | Avg FPS | Median FPS | P95 frame time | P99 frame time | Stability | Dirty ratio | Active streams |
|-----|--------:|-----------:|---------------:|---------------:|-----------|------------:|---------------:|
| 1 | 28324.7 | 28571.8 | 0.039 ms | 0.041 ms | excellent | 7.21% | 41 |
| 2 | 28287.3 | 28670.1 | 0.039 ms | 0.040 ms | excellent | 7.21% | 41 |
| 3 | 28290.1 | 28710.9 | 0.038 ms | 0.040 ms | excellent | 7.21% | 41 |
| 4 | 28380.4 | 28748.9 | 0.038 ms | 0.040 ms | excellent | 7.21% | 41 |
| 5 | 28305.8 | 28565.3 | 0.039 ms | 0.042 ms | excellent | 7.21% | 41 |

- **Mean avg_fps**: 28317.6
- **P95 range**: 0.038–0.039 ms
- **P99 range**: 0.040–0.042 ms

### Invariants

| Field | Value |
|-------|-------|
| `actual_execution` | `single-threaded-renderer` |
| `terminal_writer` | `single-owner` |
| `compute_parallelism` | `disabled` |
| `frame_time_stability` | `excellent` (all 5 runs) |
| `avg_dirty_cell_ratio` | 7.21% (all 5 runs) |
| `active_streams_avg` | 41 (all 5 runs) |

### Notes

- This benchmark measures the **default renderer workload** (cosmic rain
  animation at 120x40).  Heavy message or matrix-mode workloads are not
  comparable to the default benchmark and will yield different FPS numbers.
- The 50k FPS lab target was **not reached** and is **not promised**.
- `terminal_writer` remains `single-owner`: terminal writes are never
  parallelized.
- `compute_parallelism` remains `disabled`: no parallel frame computation.
- `actual_execution` remains `single-threaded-renderer`: the renderer executes
  on a single thread in benchmark mode.

These numbers are local measurements on a single machine, not a portable
promise.  Benchmark FPS is **synthetic uncapped throughput** — it measures how
many frames the renderer can compute per second in a tight loop, not the FPS
the user will see at runtime.  Treat stability, p95, and p99 as far more
important than raw FPS.

## Cosmic Dragon Integration + Terminal Cleanup Hardening

integrates the Cosmic Dragon color pipeline optimization and hardens terminal
cleanup on signal exit (fork-guard stdout race fix, viewport clear before
alternate screen switch). 5-run release benchmark from `pro-linux-v3` binary
(commit `ec1214b`), default 120x40 terminal size.

- Binary version: `v4.8.0`
- Commit: `ec1214b`
- Profile: `pro-linux-v3` (linux-x86_64-v3)
- Run count: 5

### 5-Run Table

| Run | Avg FPS | Median FPS | P95 frame time | P99 frame time | Stability | Dirty ratio | Active streams |
|-----|--------:|-----------:|---------------:|---------------:|-----------|------------:|---------------:|
| 1 | 28445.2 | 28737.3 | 0.039 ms | 0.042 ms | excellent | 7.21% | 41 |
| 2 | 28406.5 | 28808.1 | 0.039 ms | 0.041 ms | excellent | 7.21% | 41 |
| 3 | 28305.6 | 28565.7 | 0.039 ms | 0.041 ms | excellent | 7.21% | 41 |
| 4 | 28410.4 | 28582.9 | 0.038 ms | 0.040 ms | excellent | 7.21% | 41 |
| 5 | 28429.9 | 28769.1 | 0.038 ms | 0.040 ms | excellent | 7.21% | 41 |

- **Mean avg_fps**: 28399.5
- **P95 range**: 0.038–0.039 ms
- **P99 range**: 0.040–0.042 ms

### Invariants

| Field | Value |
|-------|-------|
| `actual_execution` | `single-threaded-renderer` |
| `terminal_writer` | `single-owner` |
| `compute_parallelism` | `disabled` |
| `frame_time_stability` | `excellent` (all 5 runs) |
| `avg_dirty_cell_ratio` | 7.21% (all 5 runs) |
| `active_streams_avg` | 41 (all 5 runs) |

### Notes

- This benchmark measures the **default renderer workload** (cosmic rain
  animation at 120x40).  Heavy message or matrix-mode workloads are not
  comparable to the default benchmark and will yield different FPS numbers.
- The 50k FPS lab target was **not reached** and is **not promised**.  The
  ~28,400 FPS plateau reflects the default workload on this machine.
- `terminal_writer` remains `single-owner`: terminal writes are never
  parallelized.
- `compute_parallelism` remains `disabled`: no parallel frame computation.
- `actual_execution` remains `single-threaded-renderer`: the renderer executes
  on a single thread in benchmark mode.

These numbers are local measurements on a single machine, not a portable
promise.  Benchmark FPS is **synthetic uncapped throughput** — it measures how
many frames the renderer can compute per second in a tight loop, not the FPS
the user will see at runtime.  Treat stability, p95, and p99 as far more
important than raw FPS.

## v4.7.0 Local Benchmark Baseline

The v4.7.0 release prep phase (profile ecosystem contract, profile examples,
config dump / list-profiles profile docs pointers, profile validation UX
polish, profile RC smoke coverage) is docs/test-only with no runtime
changes.  Local benchmark at 120x40 from `pro-linux-v3` binary (commit
`c07dc5f`):

- avg_fps: approximately 16,914
- median_fps: approximately 17,141
- p95_frame_time: approximately 0.069 ms
- p99_frame_time: approximately 0.072 ms
- frame_time_stability: excellent
- avg_dirty_cell_ratio_percent: approximately 7.22%
- actual_execution: single-threaded-renderer
- terminal_writer: single-owner

These numbers are approximate local measurements, not a portable promise.
Benchmark FPS is **synthetic uncapped throughput** — it measures how many
frames the renderer can compute per second in a tight loop, not the FPS the
user will see at runtime. Treat stability, p95, and p99 as far more
important than raw FPS.

## v4.6.0 Local Benchmark Baseline

The v4.6.0 release prep phase (atmosphere expansion contract, preset registry,
CLI discoverability, RC smoke coverage) is docs/test-only with no runtime
changes.  Local benchmark at 120x40 from `pro-linux-v3` binary (commit
`1729390`):

- avg_fps: approximately 16,674
- median_fps: approximately 16,918
- p95_frame_time: approximately 0.070 ms
- p99_frame_time: approximately 0.074 ms
- frame_time_stability: excellent
- avg_dirty_cell_ratio_percent: approximately 7.22%
- actual_execution: single-threaded-renderer
- terminal_writer: single-owner

These numbers are approximate local measurements, not a portable promise.
Benchmark FPS is **synthetic uncapped throughput** — it measures how many
frames the renderer can compute per second in a tight loop, not the FPS the
user will see at runtime. Treat stability, p95, and p99 as far more
important than raw FPS.

## v4.5.0 Local Benchmark Baseline

The v4.5 foundation phase (architecture split, depth regression, test
pressure relief) is docs-only with no runtime changes. 5-run local
benchmark plateau at 120x40 after v4.5.0 stabilization:

- avg_fps: approximately 16,700
- median_fps: approximately 17,000
- p99_frame_time: approximately 0.074 ms
- frame_time_stability: excellent

These numbers are approximate local measurements, not a portable promise.
Benchmark FPS is **synthetic uncapped throughput** — it measures how many
frames the renderer can compute per second in a tight loop, not the FPS the
user will see at runtime. Treat stability, p95, and p99 as far more
important than raw FPS. Do not treat a difference between 10k and 13k FPS
as a user-visible regression unless p99, frame_time_stability, runtime CPU,
or visual behavior also regress.

## Metric Notes

### Build Environment (SYSTEM section)

The SYSTEM section now records the full build + toolchain context so
benchmark reports are self-documenting for cross-machine comparison:

- `variant`: runtime-detected CPU microarchitecture (e.g. `x86_64-v4`).
- `optimization`: build-time optimization label (e.g. "x86-64-v4 baseline
  (AVX-512)").
- `build`: build variant ID (e.g. `linux-amd64-v3-gnu`).
- `rustc_version`: the Rust compiler version (captured at build time).
- `git_sha`: short git commit hash the binary was built from.
- `cpu_baseline`: claimed CPU baseline (e.g. `x86-64-v3`).
- `target_features`: compile-time enabled target features (e.g.
  `avx2,bmi2,fma`).
- `lto`: link-time optimization mode (`fat`, `thin`, or `off`).
- `panic`: panic strategy (`unwind` or `abort`).
- `strip`: symbol stripping (`yes`, `debuginfo`, or `no`).
- `pgo`: profile-guided optimization status (`no` — not currently used).
- `cpu_model`: runtime-detected CPU model string (e.g. "Intel(R) Core(TM)
  i7-12700K CPU @ 3.60GHz"). Linux reads `/proc/cpuinfo`; macOS reads
  `machdep.cpu.brand_string` via `sysctl`. Other platforms emit
  `unknown`.

- `draw_ratio` is a legacy compatibility field. It means frames with at least
  one dirty cell, not percentage of cell coverage.
- `active_frame_ratio_percent` is the clearer name for that same active-frame
  concept.
- `avg_dirty_cell_ratio_percent` is average dirty-cell coverage across all
  measured frames.
- `dirty_all_frames` counts logical frames where every cell was dirty.
- `estimated_full_redraw_frames` and
  `estimated_full_redraw_ratio_percent` estimate how often the terminal draw
  path is likely to cross its full-redraw threshold. They are not the same as
  `dirty_all_frames`.

### Throughput Stability

The premium benchmark (`--benchmark`) reports several frame-time stability
metrics alongside raw FPS:

- `p95_frame_time` and `p99_frame_time` are percentile measurements of frame
  computation time, computed after trimming the top and bottom 1% of samples
  to eliminate cold-path and OS scheduling noise.
- `p99_9_frame_time` is the 1-in-1000 worst frame time, computed
  from the FULL sorted array (not trimmed). Tighter than p99 on the long
  tail.
- `max_frame_time` is the single worst frame spike — page faults,
  OS scheduling glitches — that p99 smooths over. This is what users
  perceive as jank. The accompanying `max_frame_time_meaning` field explains
  this.
- The PERFORMANCE section displays these in monotonic order:
  `avg → p95 → p99 → p99.9 → max`.
- `frame_time_stability` classifies jitter (frame time standard deviation)
  as excellent (< 0.3ms), good (< 0.5ms), moderate (< 2.0ms), or high.
- `frame_jitter` reports the raw standard deviation in milliseconds.

**Interpreting stability**: A benchmark showing high `avg_fps` with
`frame_time_stability` of "moderate" or "high" indicates uneven frame
pacing that may cause visible micro-stutter despite the high average.
Always check `p95_frame_time` and `p99_frame_time` alongside `avg_fps`.

### MEMORY Section

Reports process resident set size (RSS) sampled during the measurement
window:

- `peak_rss`: highest observed RSS (human-readable KiB/MiB/GiB).
- `avg_rss`: mean of all samples.
- `rss_samples`: number of samples collected (100 ms interval).
- `rss_basis`: "resident set size sampled during measurement window".
- `rss_caveat`: "RSS includes shared pages; treat as order-of-magnitude
  footprint" — do not over-interpret as precise allocator accounting.

**Platform support**: Linux (`/proc/self/status`) and macOS
(`mach_task_basic_info`). Other platforms emit `unsupported` with a
`rss_reason` field explaining the limitation.

### CPU Section

Reports process CPU usage as a percentage of one core:

- `avg_cpu_percent`: mean per-interval CPU% over the measurement window.
- `peak_cpu_percent`: highest single-interval CPU% reading.
- `cpu_samples`: number of interval samples (200 ms interval).
- `cpu_basis`: "per-interval (cpu_ns_delta / wall_ns_delta) * 100;
  single-thread renderer".
- `cpu_caveat`: "~100% = one core saturated; >100% would indicate
  multi-threading or measurement error".

cosmostrix is single-threaded by design, so `cpu_percent` is bounded by
~100% on a single-core measurement. Values approaching 100% indicate the
renderer is saturating one core (expected at high `target_fps` on large
terminals).

**Platform support**: Linux (`/proc/self/stat` utime + stime) and macOS
(`mach_task_basic_info` `time_value_t`). Other platforms emit
`unsupported`.

### RESOURCE Section

Reports process resource usage deltas via `getrusage(RUSAGE_SELF)`. No
permissions required — cross-platform on all Unix systems.

- `minor_faults`: page reclaims from the page cache (no disk I/O). High
  values indicate memory pressure or frequent allocation patterns.
- `major_faults`: page faults requiring disk I/O. Non-zero indicates the
  process touched memory not resident in RAM (swap-in, cold-start file
  mapping).
- `voluntary_ctxt`: voluntary context switches (process yielded CPU via
  a blocking syscall like `read`/`sleep`). High = IO-bound.
- `involuntary_ctxt`: involuntary context switches (process preempted by
  scheduler, time slice expired). High = CPU contention.

Each field has a corresponding `*_meaning` string explaining it, plus a
`resource_basis` field: "getrusage(RUSAGE_SELF) deltas over the
measurement window".

**Why getrusage (not perf_event_open)?** `perf_event_open` gives hardware
counters (instructions, cycles, cache misses, branch misses, IPC) but is
Linux-only and permission-gated (`/proc/sys/kernel/perf_event_paranoid`).
`getrusage` is a POSIX syscall available on all Unix systems with no
permissions required. It does not give hardware counters, but the page
fault + context switch counters cover the scheduling-pressure story
without elevated privileges.

### COMPONENT TIMING Section

Breaks down per-frame time into three components, distinguishing
"benchmark mainan" from "profiling tool":

- `avg_sim_ms` / `max_sim_ms`: atmosphere events + spawn rate + droplet
  physics (everything in `cloud.rain_at()` before the first frame
  mutation).
- `avg_render_ms` / `max_render_ms`: phosphor decay + anomaly zones +
  atmospheric fx + message box (frame mutations inside `cloud.rain_at()`).
- `avg_io_ms` / `max_io_ms`: dirty checks + `clear_dirty` + loop
  bookkeeping. **Honestly labeled** in the `io_meaning` field: "NO
  terminal write in benchmark mode" — this is dirty-tracking overhead,
  not real terminal IO. Real terminal IO timing requires `--perf-stats`
  during live interactive runs.
- `sim_share_percent`, `render_share_percent`, `io_share_percent`:
  relative breakdown of the three components.

### DRIFT Section

Compares first-half FPS vs second-half FPS for long-run drift detection.
Use `--bench-duration N` (1–600 seconds) with a longer `N` to detect
thermal throttle, allocator fragmentation, or cache pressure that a 5s
run would miss:

- `first_half_fps`: FPS over the first half of the measurement window.
- `second_half_fps`: FPS over the second half.
- `fps_drift_percent`: `(first - second) / first * 100`. Positive = FPS
  degraded over time; negative = warmed up.
- `drift_interpretation`: `degraded` (> +10%), `improved` (< -10%), or
  `stable`.
- `drift_basis`: "first_half_fps vs second_half_fps; positive = FPS
  dropped over time".

If the benchmark is interrupted (Ctrl+C) before the halfway mark, the
section emits `drift_status: skipped` with a `drift_reason` explaining
that drift detection requires running past 50% of the target duration.

For detailed visual depth expectations and stability metric interpretation,
see [Atmosphere Engine](../docs/archive/specs/ATMOSPHERE_ENGINE.md) and
[Render Engine](../docs/RENDER_ENGINE.md).

## Benchmark Sizes

The default benchmark size is 120x40:

```bash
COSMOSTRIX_BENCH_COLS=120 COSMOSTRIX_BENCH_LINES=40 \
  target/x86_64-unknown-linux-musl/pro-linux-amd64-v3-musl/cosmostrix --benchmark
```

Use 200x60 for a larger terminal-like stress case:

```bash
COSMOSTRIX_BENCH_COLS=200 COSMOSTRIX_BENCH_LINES=60 \
  target/x86_64-unknown-linux-musl/pro-linux-amd64-v3-musl/cosmostrix --benchmark
```

## How to Reproduce

Build an optimized profile:

```bash
cargo pro-linux-amd64-v3-musl
```

Run the recommended benchmark:

```bash
target/x86_64-unknown-linux-musl/pro-linux-amd64-v3-musl/cosmostrix --benchmark
```

Run the legacy fixed-frame benchmark:

```bash
COSMOSTRIX_BENCH_COLS=120 COSMOSTRIX_BENCH_LINES=40 \
  target/release/cosmostrix --fps 60 --bench-frames 10000
```

Run the full comparison script:

```bash
bash benchmark/benchmark.sh
```

Generate a release benchmark report — the historical
`scripts/release-benchmark-report.sh` helper was removed in a
dead-script cleanup; the canonical process is the Gate 4 manual
loop (5 runs of `--benchmark` + one 60 s drift run) documented in
`docs/RELEASE_GUARD.md`, with the per-run metrics recorded into
this file per the Release Benchmark Rule below.

The comparison profile builder (`benchmark/benchmark.sh`) records
optional `hyperfine`, `perf`, and Valgrind outputs when those tools
are installed. CI intentionally does not gate on benchmark numbers;
they are measurement aids, not stable pass/fail thresholds.

## Release Benchmark Rule

Before tagging a stable release, update this file with a fresh local benchmark
from the release-candidate binary.

Required pre-tag flow:

```bash
cargo pro-linux-amd64-v3-musl
target/x86_64-unknown-linux-musl/pro-linux-amd64-v3-musl/cosmostrix --benchmark
```

Record at minimum:

- version / commit
- build variant
- terminal size
- cpu_model (runtime-detected)
- rustc_version (from SYSTEM section)
- lto / pgo status (from SYSTEM section)
- avg_fps
- median_fps
- p95_frame_time
- p99_frame_time
- p99_9_frame_time
- max_frame_time
- frame_time_stability
- avg_dirty_cell_ratio_percent
- actual_execution
- peak_rss (Linux/macOS only)
- avg_cpu_percent (Linux/macOS only)
- fps_drift_percent (from the DRIFT section)
- involuntary_ctxt (from the RESOURCE section — CPU contention indicator)

For long-run drift verification, also run once with a longer duration:

```bash
target/x86_64-unknown-linux-musl/pro-linux-amd64-v3-musl/cosmostrix --benchmark --bench-duration 60
```

Record the `fps_drift_percent` and `drift_interpretation` from the DRIFT
section. A `stable` interpretation on the release machine is the expected
baseline; `degraded` indicates thermal throttle or allocator pressure
worth investigating before tagging.

After the tag is published, verify the GitHub Release/AUR artifact separately.
Do not move or recreate a signed release tag just to update benchmark notes.
If benchmark documentation was missed, update `benchmark/HIST_BENCH.md` on `main`
as a post-release process fix and apply the rule to the next release.

## Generated Outputs

The comparison script generates gitignored files in this folder:

- `hyperfine.md` - release vs optimized comparison table
- `time-*.txt` - `/usr/bin/time -v` output
- `perf-*.txt` - `perf stat` output
- `massif-*-*.out` - Valgrind heap profiles
- `scaling_results.{json,md}` - per-size scaling sweep from `scripts/bench/run_scaling_benchmarks.py`

<!-- COSMOSTRIX-DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — the project ships 80+ .md files and
  perfect sync is a known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`) is the single source of truth.
  Always cross-check against the actual `.rs` files before relying on
  any specific number (test count, LOC, FPS, ms timeout), file path,
  function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->
