<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Release Guard

This document defines the mandatory pre-tag gates that must pass before
creating a release tag.  It exists because a prior release almost
shipped without a benchmark report in `benchmark/HIST_BENCH.md`.  The guard
prevents that class of mistake from recurring.

## Pre-Tag Gates

All gates must pass before signing and pushing a release tag.  Gates are
ordered; earlier gates should be completed first because later gates may
depend on their output.

### Gate 1 — Version metadata check

Verify the version is correct across all metadata files:

```bash
./scripts/dev/version-to.sh --check <VERSION>
```

This validates `Cargo.toml`, `Cargo.lock`, `PKGBUILD`, and `.SRCINFO`
all agree on the target version. The CHANGELOG release ledger is
verified positionally too: the release line must sit inside
`## Released` - a line stranded below `## Unreleased` fails the
check (the shape gate `scripts/gates/check-release-ledger.sh` owns
the full ledger shape contract).

### Gate 2 — Full validation

Run the complete check suite:

```bash
cargo fmt --all -- --check
cargo test --all --locked
cargo clippy --locked --all-targets --all-features -- -D warnings
./scripts/build.sh check-all -q
./scripts/gate-keepers.sh
./scripts/release/verify-release-build.sh
```

All tests must pass.  Clippy must produce zero warnings.  The
build.sh comprehensive check, the gate-keeper sweep, and the
release-build verification (binary sizes, `--doctor`, metadata,
strip status) must all pass.

> History: this gate previously ran `scripts/rc-smoke.sh`, removed
> in a dead-script cleanup; its coverage lives on in
> `gate-keepers.sh` + `verify-release-build.sh`.

### Gate 3 — Final release binary build

Build the release binary with the optimized profile:

```bash
cargo pro-linux-amd64-v3-musl
```

Verify the binary reports the correct version and commit:

```bash
target/x86_64-unknown-linux-musl/pro-linux-amd64-v3-musl/cosmostrix -V
```

### Gate 4 — 5-run benchmark

Run 5 benchmark iterations and record the results.  The historical
`scripts/release-benchmark-report.sh` helper was removed in a
dead-script cleanup; the manual loop below is the canonical process
(`--benchmark --json` per run, 5 runs plus one 60 s drift run):

```bash
BIN="target/x86_64-unknown-linux-musl/pro-linux-amd64-v3-musl/cosmostrix"
for i in 1 2 3 4 5; do
  echo "RUN $i"
  "$BIN" --benchmark
  sleep 3
done
```

Record: avg_fps, median_fps, p95_frame_time, p99_frame_time,
p99_9_frame_time, max_frame_time, frame_time_stability,
avg_dirty_cell_ratio, active_streams_avg, actual_execution,
terminal_writer, compute_parallelism, peak_rss (Linux/macOS),
avg_cpu_percent (Linux/macOS), fps_drift_percent (DRIFT section).

For long-run drift verification, also run once with a longer duration:

```bash
"$BIN" --benchmark --bench-duration 60
```

Record the `fps_drift_percent` and `drift_interpretation` from the DRIFT
section. A `stable` interpretation on the release machine is the expected
baseline; `degraded` indicates thermal throttle or allocator pressure
worth investigating before tagging.

### Gate 5 — Update benchmark/HIST_BENCH.md

Add a release benchmark section for the new version to
`benchmark/HIST_BENCH.md`.  The section must include:

* Final commit hash
* Benchmark run count (5)
* Build profile
* Binary version output
* Per-run table
* Mean avg_fps
* Invariants table
* Notes about workload scope and honest FPS boundaries
* Added in later releases: MEMORY section (peak_rss), CPU section (avg_cpu_percent),
  COMPONENT TIMING section (sim/render/io share), and DRIFT section
  (fps_drift_percent + interpretation). These are additive — a release
  that omits them fails this gate.

This gate is **mandatory**.  Never tag before the benchmark report is
committed.

### Gate 6 — Docs guard tests

Ensure docs guard tests pass.  For the benchmark report specifically,
the following guards must be satisfied (see `test/docs_tests/metadata.rs`):

* Benchmark README mentions the current release version
* Benchmark README mentions "release benchmark"
* Benchmark README mentions the run count
* Benchmark README states `terminal_writer: single-owner`
* Benchmark README states `compute_parallelism: disabled`
* Benchmark README states 50k was not reached / not promised
* Benchmark README reports `actual_execution: single-threaded-renderer`
* Added in later releases: Benchmark README mentions the MEMORY and DRIFT section names
  (guard test to be added alongside the next release report).

### Gate 7 — Terminal lifecycle verification

If terminal code has changed since the last release, verify the terminal
lifecycle matrix paths:

1. Run `--doctor` and confirm the report includes lifecycle contract
   fields (signal_exit, sigkill, terminal_writer, reset_terminal).
2. Test normal `q` exit — no visible residue, prompt clean.
   (Esc and Ctrl+C are intentionally ignored — only `q` quits.
   SIGINT is also deprecated at the signal level — `kill -INT`
   uses OS default; use `kill -TERM` for graceful shutdown.)
3. Test `pkill -TERM -f cosmostrix` — no visible residue (Phase 4B
   cleanup).
4. Run `cosmostrix --reset-terminal` — confirms destructive recovery works.
5. Review `docs/TERMINAL_LIFECYCLE_MATRIX.md` for accuracy.
6. **Do not claim SIGKILL cleanup.** SIGKILL cannot be caught. The fork
   guard is best-effort and Linux-only. Document honestly.

If no terminal code changed since the last release, this gate is a
lightweight review (confirm matrix doc exists, no changes needed).

See `docs/TERMINAL_LIFECYCLE_MATRIX.md` for the full matrix of all
15 lifecycle paths and their expected behavior.

### Gate 8 — CI green

The CI workflow must pass on `main` at the commit that will be tagged.
Do not tag until CI is green.

### Gate 9 — Signed tag

Create a signed tag only after all above gates pass:

```bash
git tag -s vX.Y.Z -m "vX.Y.Z"
git push origin vX.Y.Z
```

### Gate 10 — GitHub release

Create the GitHub release only after the tag workflow passes and CI
artifacts are available.  The release workflow (`.github/workflows/release.yml`)
handles this automatically when triggered by the tag.

### Gate 11 — AUR publish

Publish to AUR only after release assets and checksums exist on GitHub.
Verify the binary checksum matches before updating the AUR package.

## Honesty Rules

* **Never tag before benchmark report.**  The benchmark report in
  `benchmark/HIST_BENCH.md` is a required pre-tag artifact.

* **Never claim benchmark results from a different workload as the
  default benchmark.**  Heavy message mode, matrix mode, and other
  non-default workloads will yield different FPS.  Only the default
  renderer workload (cosmic rain at 120x40) is the standard benchmark.

* **Heavy message/matrix mode is not comparable to the default
  benchmark.**  These modes have different computational costs and
  must not be used to inflate or deflate release benchmark numbers.

* **SIGKILL cleanup cannot be guaranteed.**  No process can intercept
  SIGKILL.  Terminal residue after SIGKILL is expected and documented
  in `docs/TERMINAL_KILL_CLEANUP.md`.

* **FPS numbers are not a release promise.** Measured headless figures
  vary by hardware and build (from ~28K avg FPS on a laptop Ryzen —
  `docs/RENDER_ENGINE.md` — to ~100K+ on a 2-vCPU cloud Xeon —
  `docs/PERFORMANCE_ACROSS_SCALES.md`). No FPS figure is promised for
  any release. Do not reference an FPS figure in release notes,
  CHANGELOG, or marketing material as an achieved or guaranteed
  target.

* **Renderer invariants are non-negotiable.**  Every release must
  honestly report:
  * `actual_execution: single-threaded-renderer`
  * `terminal_writer: single-owner`
  * `compute_parallelism: disabled`

* **Terminal lifecycle matrix is authoritative.**  The matrix in
  `docs/TERMINAL_LIFECYCLE_MATRIX.md` defines expected cleanup behavior
  for all 15 lifecycle paths.  Owner visual smoke testing is required
  before release if terminal code changes.

* **Owner visual smoke remains required before release** if terminal
  code changes.  Automated tests cannot verify visible terminal residue.
  The owner must manually test normal exit, Ctrl-C, and SIGTERM paths.

## Pattern for Future Releases

When preparing release N:

1. Complete all feature work and validation.
2. Run the benchmark collection loop (Gate 4 — the 5-run manual
   loop above; the historical report helper was removed):

   ```bash
   BIN="target/x86_64-unknown-linux-musl/pro-linux-amd64-v3-musl/cosmostrix"
   for i in 1 2 3 4 5; do "$BIN" --benchmark; sleep 3; done
   ```

3. Review the generated Markdown, then add it to
   `benchmark/HIST_BENCH.md` (Gate 5).
4. Add a docs guard test for the new version in
   `test/docs_tests/metadata.rs` following the existing pattern.
5. Ensure all gates pass.
6. Tag only after CI green.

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
