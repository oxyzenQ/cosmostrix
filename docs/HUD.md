<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Live HUD Overlay

The HUD is cosmostrix's live performance overlay for interactive mode.
Toggle it with the `i` key. Zero cost when off (all methods short-circuit
on `visible == false`). Metrics recompute at 1 Hz (matches htop,
mangoHUD, Steam FPS counter, and `nvidia-smi` — faster rates cause
number flicker without improving diagnostic value).

The HUD has grown across versions (expansion history in
[CHANGELOG-V50-ERA.md](archive/CHANGELOG-V50-ERA.md),
[CHANGELOG-V80-ERA.md](archive/CHANGELOG-V80-ERA.md), and
[CHANGELOG-V100-ERA.md](archive/CHANGELOG-V100-ERA.md)),
adding the owner-mandated metric lines (ehs / prs / sped / dsty / scn /
chr / clr) plus the dragon indicator lines (prdr / crdr). The `h` shortkey
that previously toggled the HUD position (left <-> right corner) was
**completely removed** as unused maintenance cost; the HUD now always
renders flush-left at column 0 (the previous default). There is no `h`
binding — it is silently ignored (catch-all).

v80.0.0-beta.1 row reorder (owner mandate 2026-08-31, "reorder/tidying HUD
metrics"): the identity lines (scn / chr / clr) moved up directly under
the health pair (ehs / prs), the user-adjustable controls (sped / dsty)
follow them, the dragon + tuning state (prdr / crdr / ambt / glth /
ctun / mnst) rides the bright head band, and the session footer (cid /
up / screensize) closes the dashboard — the build identity keeps a
prominent position and the terminal size stays the visual anchor at
the very bottom.

This document is the canonical reference for what each HUD line means,
why it can disagree with `--benchmark` numbers, and how to use it to
diagnose common issues. New users: start with the [Quick Reference](#quick-reference)
table and the [How to Read the HUD in 10 Seconds](#how-to-read-the-hud-in-10-seconds)
section. Veterans jump straight to [Diagnostic Recipes](#diagnostic-recipes)
or [Common Misreadings](#common-misreadings--pitfalls).

---

## Quick Reference

At-a-glance table for users who just pressed `i` and need to know what
each line means without reading the full reference below.

| Row | Label        | Unit           | What it tells you in one sentence                                                                  |
|-----|--------------|----------------|----------------------------------------------------------------------------------------------------|
| 0   | `fps:`      | FPS (number)   | Render-work throughput = `1000 / avg_work_ms`. Often 10-100× higher than `tgt:` because loop sleep is excluded. |
| 1   | `tgt:`      | FPS (number)   | **Target** FPS cap from `--fps` / `config.toml` / a `[scene-custom.<name>]` block's `fps` field. v80.0.0-beta.2: an explicit `fps = 60` from config or a scene-custom block is honored even on high-refresh terminals (the 144 dynamic default only applies when NO layer expressed fps intent). The cap you configured, with optional `idle` / `paused` mode suffix. |
| 2   | `max:`      | ms             | Maximum frame time observed in the last 60 seconds. Auto-resets so a startup spike does not dominate forever. |
| 3   | `p99:`      | ms             | 99th-percentile frame time. The slowest 1% of recent frames — catches spikes `avg` hides.          |
| 4   | `cpu:`      | percent        | Process CPU usage. 0-5% typical single-threaded; can briefly exceed 100% on multi-threaded builds. |
| 5   | `rss:`      | KiB / MiB      | Process resident set size (memory). Watch for steady growth -> possible leak.                       |
| 6   | `ehs:`      | 0-100 (int)    | **Endurance Health Score** — long-endurance process stability from RSS variance + frame jitter + ctxt-switch rate. 100 = stable, <50 = degraded. |
| 7   | `prs:`      | 0.00-1.00      | **Effective Pressure** — the APPLIED (power-dragon-gated, EMA-smoothed) pressure driving spawn rate, phosphor decay, glitch gate, and the sim cap. 0.0 = no pressure, 1.0 = max throttle. Raw fast-attack pressure (drain pacing, self-healer) is internal-only since NIGHT-hunter-2. |
| 8   | `scn:`      | string         | **Scene name** — current scene (e.g. `cinematic`, `matrix`, or a custom scene). Confirms `x` cycle position. NIGHT-hunter-20: long custom names render in full (up to 58 chars; the old 14-char hard cut that displayed `scn: example_1234_t` for `example_1234_test_this_long` is gone). |
| 9   | `chr:`      | string         | **Charset preset** — current charset (e.g. `binary`, `zen`). Confirms `s`/`S` cycle position. |
| 10  | `clr:`      | string (Debug) | **Color scheme** — active scheme name via Debug format (e.g. `NeonGreen`, `FancyDiamond`), or the custom palette name. v80.0.0-beta.2: the name follows the palette on every activation path (startup `--colors-custom`, config `color = <custom>`, scene-custom `colors-custom`, ambient fire, live-reload rebuild) — the Cloud tracks it, not just the startup config. Confirms `c`/`C` cycle. |
| 11  | `sped:`     | chars/sec (1dp) | **Speed** — chars-per-second. User adjusts via `Up`/`Down`. Confirms the actual sanitized value (matches `--speed`). |
| 12  | `dsty:`     | multiplier (2dp) | **Density** — droplet density multiplier. User adjusts via `[`/`]`. Label is `dsty` (NOT `den`) per owner mandate. v80.0.0-beta.1: DYNAMIC when `prdr:` is on — shows the banded throttle target (dead zone below 5% pressure = the configured density; low 0.84-0.70 / medium 0.70-0.50 / high 0.50-0.10; the configured density is the ceiling). STATIC (fixed configured density) when `prdr:` is off. |
| 13  | `prdr:`     | on/off         | **Power Dragon** — live power-management state (throttle + idle FPS reduction). Reflects config live-reload. |
| 14  | `crdr:`     | on/off         | **Crystal Dragon** — live ambient palette-drift state. Reflects config live-reload. |
| 15  | `ambt:`     | on/off         | **Ambient scheduler** — whether `config.toml` ambient time-window entries are active. |
| 16  | `glth:`     | level          | **Glitch level** — none / subtle / default / intense (from `--glitch-level`). |
| 17  | `ctun:`     | state          | **Color tuning** — `default` (all factors 1.0) or `custom` (any `--color-tune-*` factor differs). |
| 18  | `mnst:`     | size           | **Monolith size** — small / normal / large, or `unknown` for non-monolith scenes. |
| 19  | `rain:`     | label          | **Rain style** (NIGHT-hunter-9) — the active rain style label: glyph / monolith / vortex / flux / lorenz / dragon / physarum. Mirrors the `RainStyle::as_str()` output so the HUD label matches `--show-scene` / `--list-scenes` output exactly. Position above `dcel:` per owner mandate — the user reads the active motion DNA before the cell-efficiency metrics. |
| 20  | `dcel:`     | count/percent  | Dirty cell count + ratio % (rolling avg over 60 frames). Count is humanized (1.2K for 1200). |
| 21  | `tcel:`     | count          | Total cells in screen (width × height). Stable between resizes. |
| 22  | `cid:`      | hex short SHA  | Build commit id (7-char git short SHA). Lets you verify the exact build without quitting cosmostrix. |
| 23  | `up:`       | MM:SS / Xh:MMm / Xd:HHh:MMm / Xmo:DDd:HHh:MMm / Xy:... | Session uptime since process start (tiered — see section 8). |
| 24  | (no label)   | WxH auto/fix   | Terminal size in columns × rows, plus `auto` (follows resize) or `fix` (`--screen-size`).          |

**Symbol legend:**

| Symbol / Suffix | Meaning                                                                                          |
|-----------------|--------------------------------------------------------------------------------------------------|
| `idle`         | After `tgt:` — adaptive idle throttle engaged (no input for 30s; effective FPS = `tgt × 0.5`).   |
| `paused`       | After `tgt:` — user pressed `p`; loop ticking at 4 Hz just to keep event loop alive.             |
| `ms`            | Milliseconds (frame time unit). 1ms = 0.001s. A 60 FPS target = 16.67ms budget per frame.        |
| `KiB` / `MiB`   | 1024 bytes / 1024² bytes (binary, NOT decimal SI units).                                         |
| `%`             | Percent of one CPU core. 100% = one full core. Multi-threaded spills can exceed 100%.            |
| `—` (em dash)   | Metric unavailable: unsupported platform (non-unix for `cpu:`) or pre-delta window (first ~1s).  |
| `auto` / `fix`  | After screensize: `auto` = follows terminal resize, `fix` = `--screen-size WxH` locked.          |
| `cid:`          | Commit id line — 7-char lowercase hex git short SHA injected at compile time by `build.rs` (git, `GITHUB_SHA`, or `.cargo_vcs_info.json` for crates.io builds). Falls back to `unknown` only when no source revision was recoverable. |

---

## Annotated HUD Layout

What you actually see in the top-left corner after pressing `i`. All 25
rows are visible at once; this mockup annotates each:

```text
┌─────────────────────────┐
│ fps: 451      ◄── 0.  render-work throughput (NOT the cap)
│ tgt: 60       ◄── 1.  your --fps cap, "60" = sixty FPS target
│ max: 1.204ms  ◄── 2.  worst frame in last 60s (auto-resets)
│ p99: 0.832ms  ◄── 3.  slowest 1% of frames (spike detector)
│ cpu: 1.43%    ◄── 4.  process CPU% (one core = 100%)
│ rss: 8.2MiB   ◄── 5.  process memory (leak detector)
│ ehs: 87       ◄── 6.  endurance health score (0-100, 100=stable)
│ prs: 0.12     ◄── 7.  applied pressure (smoothed; drives spawn+phosphor+sim)
│ scn: cinematic ◄── 8.  scene name (x/X cycle confirmation)
│ chr: binary   ◄── 9.  charset preset (s/S cycle confirmation)
│ clr: NeonGreen ◄── 10. color scheme (c/C cycle confirmation)
│ sped: 14.0    ◄── 11. chars/sec speed (Up/Down adjustable)
│ dsty: 1.00    ◄── 12. density multiplier ([/]) — `dsty` per owner mandate
│ prdr: on      ◄── 13. power-dragon (throttle + idle FPS reduction)
│ crdr: off     ◄── 14. crystal-dragon (ambient palette drift)
│ ambt: off     ◄── 15. ambient scheduler (config.toml time windows)
│ glth: default ◄── 16. glitch level (none/subtle/default/intense)
│ ctun: default ◄── 17. color tuning (default or custom factors)
│ mnst: normal  ◄── 18. monolith size (small/normal/large/unknown)
│ rain: lorenz  ◄── 19. rain style (glyph/monolith/vortex/flux/lorenz/dragon/physarum — NIGHT-hunter-9)
│ dcel: 57/2.96%   ◄── 20. dirty cells + ratio (humanized count — lower ratio = more efficient)
│ tcel: 1.9K    ◄── 21. total cells in screen (width × height)
│ cid: 6ed244b  ◄── 22. build commit id (verify without quitting)
│ up: 1d:07h:22m◄── 23. session uptime (tiered: MM:SS under 1h, then unit-suffixed)
│ 200x50 auto   ◄── 24. terminal size + mode (auto/fix)
└─────────────────────────┘
```

**Color gradient (top dim -> bottom bright):** the HUD mirrors a falling
rain droplet — the bottom rows (the session footer: `cid`, `up`,
screensize) earn the brightest `head` stops (rain leading character),
the top row (`fps`) is the dimmest `tail` (rain trailing fade). The
screensize row at the very bottom is the visual anchor; the `cid` line
keeps a prominent head-band position (row 22, NIGHT-hunter-9 — was row
21 in Z-master-1X round 5; moved down to make room for the new `rain:`
line at row 19) so the owner can verify which commit is running. The
`rain:` line (NIGHT-hunter-9 — active rain style label, sits at row 19
above `dcel:` per owner mandate so the user can read the active motion
DNA before the cell-efficiency metrics) plus the `dcel`/`tcel` cell
efficiency metrics sit at rows 19-21 (rain at 19, dcel at 20, tcel at
21 — all directly above `cid` at 22) per owner mandate. See [HUD Color Scheme](#hud-color-scheme)
below for the full palette mapping.

**Width is dynamic:** the HUD grows to fit the longest line (capped at
64 cols, floored at 12 cols; NIGHT-hunter-20 raised the cap 24 → 64 so
long custom scene names render in full instead of hard-cut — see the
`scn:` row note above). High-FPS values like `fps: 11000` push
the width out; short values like `fps: 30` let it shrink. The identity
string rows (scn/chr/clr) truncate their values at 58 chars
(`HUD_IDENTITY_VALUE_MAX_CHARS` = 64 − 6-char label prefixes) so no
line can exceed the cap and the chroma border column can never land
mid-text.

---

## How to Read the HUD in 10 Seconds

1. **Check `tgt:` first** — confirms your `--fps` setting was applied.
   If you ran `--fps 30` and `tgt:` shows `30`, the cap is in effect.
   If `tgt:` shows `30 idle`, the idle throttle kicked in (no input
   for 30s) — effective rate is ~15 FPS. If `tgt:` shows `30 paused`,
   you pressed `p` — press again to resume.

2. **Compare `fps:` to `tgt:`** — `fps:` is render-work throughput
   (how fast the renderer *could* draw), `tgt:` is the cap (how fast
   it *is* drawing). If `fps:` >> `tgt:`, the renderer has huge
   headroom and the loop is sleeping. If `fps:` ≈ `tgt:`, the
   renderer is the bottleneck (work_ms approaches the frame period).

3. **Check `p99:` and `max:` together** — `p99:` catches recurring
   spikes, `max:` catches one-off spikes. If `max:` >> `p99:`, the
   worst frame was a fluke (resize, signal, cold cache). If `max:` ≈
   `p99:`, the slow path is recurring — investigate.

4. **Watch `rss:` over time** — a flat `rss:` is healthy. Steady growth
   across minutes suggests a memory leak; see `docs/ENDURANCE.md` for
   the leak-detection methodology.

5. **Glance at `cpu:`** — single-threaded builds typically read 0-5%
   during active rendering (the loop sleeps most of the frame). If
   `cpu:` reads >50% on a single-threaded build, the renderer is CPU-
   bound. On multi-threaded builds, brief spikes above 100% are normal.

The remaining sections go deeper into each line, edge cases, and
diagnostic recipes for specific symptoms.

---

## HUD Lines (top-to-bottom)

The HUD writes its full row set into the frame buffer at the top-left corner
(column 0). Each row is one metric. Rows 0-5 are the performance core
(unchanged since v50), rows 6-7 are the health pair (ehs / prs), rows
8-10 are the identity lines (scn / chr / clr), rows 11-12 are the
user-adjustable controls (sped / dsty), rows 13-18 are the dragon +
tuning state (prdr / crdr / ambt / glth / ctun / mnst), and rows 19-21
are the session footer (cid / up / screensize) — the v80.0.0-beta.1 owner reorder
(2026-08-31).

### 1. `fps: <N>`

**Render-work throughput** = `1000 / rolling_avg_ms`.

This is the inverse of the average wall-clock time the renderer spent
producing one frame (work_ms = the time between `cloud.rain_at()` start
and `term.draw()` finish). It is NOT the loop's frame-rate cap, and it
is NOT the same as the `avg_fps` field in `--benchmark` output.

**Why this number is often huge (e.g. `fps: 11000` when you set
`--fps 30`):** the loop sleeps between frames to maintain the `--fps`
cap. The sleep time is NOT part of `work_ms`. So if your `--fps 30`
cap means each frame takes 33.3ms total but only 0.1ms of that is
actual render work, `fps:` will show `1000 / 0.1 = 10000`. The other
33.2ms was the loop sleeping to maintain the cap. This is correct
behavior, not a bug.

**To see the actual cap**, look at the `tgt:` line below.

**Format rules:**

- `fps >= 10000` -> humanized (e.g. `11.0k`, `1.2M`) to fit HUD width
- `fps >= 100` -> integer (e.g. `451`)
- `fps < 100` -> 1 decimal (e.g. `59.8`)

### 2. `tgt: <N>[ idle| paused]`

**User-configured target FPS cap** (from `--fps` or config.toml `fps =`),
with an optional mode suffix indicating whether the cap is currently in
effect. The label `tgt` is short for **target** — it is the frame-rate
ceiling the loop is aiming for, distinct from `fps:` which is the
render-work throughput (often far above the cap because loop sleep is
excluded from `work_ms`). Read the two lines together: `tgt:` is the
goal, `fps:` is the headroom.

- `tgt: 30` — active, loop targeting 30 FPS
- `tgt: 30 idle` — adaptive idle throttle engaged (effective rate is
  `target_fps * IDLE_FPS_FACTOR`, typically 0.5×, so ~15 FPS). Triggered
  after `IDLE_THRESHOLD_SECS` (30s) of no input.
- `tgt: 30 paused` — user pressed `p`. Loop ticks at
  `PAUSE_PERIOD_MS` (250ms = 4 Hz) just to keep the event loop alive.

**Why this line exists:** before v30 (2026-08-05), the HUD only had
`fps:`. Users who set `--fps 30` saw `fps: 11000` and thought the
flag was broken. The `tgt:` line disambiguates the cap (what you
configured) from the throughput (what the renderer is actually doing).
See `docs/archive/specs/ATMOSPHERE_ENGINE.md` for the original
discussion (atmosphere engine archival — the HUD `tgt:` line was added
in the same Dragon Hunt v2 Phase 6 window).

### 3. `max: <ms>`

**Maximum frame time** observed in the last 60 seconds. Auto-resets
every `MAX_RESET_INTERVAL_SECS` (60s) so a startup spike from 10
minutes ago doesn't dominate the display forever.

Use `max` together with `p99`: if `max` is much larger than `p99`,
the spike was a one-off (likely a resize event, signal, or first-frame
cold cache). If `max` is close to `p99`, the slow path is recurring.

### 4. `p99: <ms>`

**99th-percentile frame time** in milliseconds, computed from a ring
buffer of recent frame times (stack-allocated sort, ~300ns, called
once per second).

p99 is the slowest 1% of frames — it's the metric that catches
infrequent spikes that `avg` hides. A healthy p99 is `< 2× avg`. A p99
that is `10× avg` means there are periodic stalls (GC pauses, kernel
scheduling, terminal-emulator backpressure).

### 5. `cpu: <percent>`

**Process CPU%** with 2-decimal precision. Sampled at 1 Hz as the
delta between two `cpustat::current_cpu_ns()` readings (Linux:
`/proc/self/stat` field 14 + 15; macOS: `task_info` with
`TASK_THREAD_TIMES_INFO_COUNT`; BSD/Android: `getrusage(RUSAGE_SELF)`).

On a single-threaded build, `cpu:` typically reads 0-5% during active
rendering (the loop sleeps most of the frame period). On a build with
worker threads, it can briefly exceed 100% — clamped at 999.99% for
display width safety.

Shows `—` (em dash) on unsupported platforms (non-unix) or during the
brief pre-delta window (first ~1s after HUD toggle-on).

### 6. `rss: <size>`

**Process RSS** (resident set size) in KiB or MiB. Sampled at 1 Hz via
`memstat::current_rss_kb()` (reads `/proc/self/status` on Linux,
`task_info` on macOS, `getrusage` on BSD/Android).

On Linux, `rss` includes all resident pages (code + heap + mmap'd
files). A growing `rss` over a long session suggests a memory leak
— check `docs/ENDURANCE.md` for the leak-detection methodology.

### 7. `cid: <short-SHA>`

**Build commit id** — the 7-character lowercase hex git short SHA
injected at compile time by `build.rs` via the `COSMOSTRIX_GIT_SHA`
env var, resolved through a three-step chain: `git rev-parse
--short=7 HEAD` (git checkouts), the `GITHUB_SHA` env var (CI), then
`.cargo_vcs_info.json` (crates.io tarball builds such as `cargo
install cosmostrix` — cargo embeds the packaging commit's sha1 in the
published tarball). Falls back to the literal string `unknown` only
for builds with no recoverable source revision.

**Why this line exists:** the owner needs to verify which exact commit
is running without quitting cosmostrix. Previously, checking the build
version required `q` to exit, then `git log -1` or `cosmostrix
--version`, then re-launching — disruptive to long-running sessions.
The `cid:` line puts the answer in the corner at all times when the
HUD is visible.

**Why the text never changes:** the SHA is baked into the binary at
compile time. The line is set once in `HudState::new()` and only its
color is refreshed by `refresh_colors` whenever the palette generation
changes (it occupies a
head-band stop at row 22 — the bright footer region — because the
build identity is the most definitive info the owner reads to verify
which commit is running).

**Cross-reference:** the same SHA is printed by `cosmostrix --version`
and emitted in `--benchmark` JSON output as the `git_sha` field.

### 8. `up: <duration>`

**Session uptime** since the HUD was created (process startup). Format
(v80.0.0-alpha.1 S-master-HUNT-5, owner task 2026-09-03 — the tiered
ladder; the old 3-tier format lost minutes past 1 day and had no
month/year scale):

- `< 1h`: `MM:SS` (e.g. `59:03`) — stopwatch precision
- `< 1d`: `Xh:MMm` (e.g. `8h:01m`) — explicit unit suffixes
- `< 30d`: `Xd:HHh:MMm` (e.g. `1d:07h:22m`) — minutes survive the day crossing
- `< 365d`: `Xmo:DDd:HHh:MMm` (e.g. `1mo:01d:22h:10m`) — server-class scale
- `>= 365d`: `Xy:MOmo:DDd:HHh:MMm` (e.g. `1y:02mo:03d:22h:10m`)

Design contract (single source: `clock::format_uptime_tiered`):
calendar-fixed elapsed units (1mo = 30d, 1y = 365d — uptime is a
duration, not a calendar date); zero-padded non-leading units (width
stability — the HUD box and its chroma border stay still between tier
crossings); a 19-char value budget (derived when HUD_MAX_WIDTH was 24 —
the cap is 64 since NIGHT-hunter-20, but the ladder's mathematical max
is 19 anyway, so the budget stays tight and the line compact) with
least-significant-unit degradation at
decade+ scale (`10y:11mo:28d:23h`) — mathematically guaranteed to fit
even at `u64::MAX` seconds. Pause freeze still applies (paused time
excluded; `up:` pins at its freeze-time value).

### 9. `<W>x<H> <mode>`

**Terminal size** as `columns x rows`, with mode:

- `auto` — dynamic (follows terminal resize)
- `fix` — fixed via `--screen-size WxH` (ignores resize)

---

## Pause Freeze (v80.0.0-beta.1)

Press `p` and the dashboard stops with the rain. Owner bug fix
(2026-08-30): previously the HUD kept "running" while paused — uptime
counted on, fps/p99 absorbed the 4 Hz input-poll ticks, cpu/rss/ehs
kept sampling. Now every running metric FREEZES at its last active
value and resumes with precision:

| Line | While paused | On resume |
|------|--------------|-----------|
| `up:` | Frozen (paused time is excluded via an accumulated pause total + open segment) | Continues from exactly where it froze — a 10-minute pause costs 0 uptime seconds |
| `fps:` / `max:` / `p99:` | Frozen (paused frames are NOT pushed into the ring buffer) | Window continues from the last active samples |
| `cpu:` | Frozen at last active percent — but the sampler baseline keeps ticking so the first post-resume delta stays a ~1 s window (not the whole pause span) | Precise within one 1 Hz tick |
| `rss:` | Frozen | Resamples normally |
| `prs:` / `ehs:` | Frozen (pressure measured over input polls is meaningless; endurance score no longer inflated by near-zero paused work times) | Resume immediately |
| `tgt:` | **LIVE** — the `paused` suffix keeps rendering so you see WHY the dashboard froze | Suffix drops |
| `scn`/`chr`/`clr`/`prdr`/`crdr`/`ambt`/`glth`/`ctun`/`mnst`/screensize | LIVE (state labels, not measurements — a config.toml live-reload during pause still shows) | unchanged |

The freeze window opens the instant `p` is pressed (the deceleration
phase counts as paused — same `is_paused_or_decelerating()` predicate
the shortkey pause guard uses) and closes on resume. While paused,
only `p` (resume) and `q` (quit) respond — `i` cannot even toggle the
HUD off/on during a freeze (see docs/RULES.md keybind policy).

Implementation: `HudState::set_metrics_paused()` (called every frame
from the event loop) + freeze gates inside the samplers
(`push_frame_time` / `maybe_sample_rss` / `maybe_sample_cpu` /
`set_effective_pressure` / `set_endurance_health_score`) — see
`src/interactive/hud/metrics.rs`. Locked by
`test/interactive/hud/tests_pause_freeze.rs`.

---

## HUD vs `--benchmark` — Why They Disagree

The HUD and `--benchmark` measure DIFFERENT things:

| Metric | HUD | `--benchmark` |
|--------|-----|---------------|
| `fps` / `avg_fps` | `1000 / work_ms` (render-work throughput, sleep excluded) | `frames / wall_clock_s` (true throughput, sleep included) |
| `target_fps` | shown as `tgt:` | printed in CONFIG section |
| Frame time source | rolling ring buffer (recent frames) | full-session aggregate |

**Typical disagreement:** with `--fps 60` on a fast machine, the HUD
`fps:` line may show `5000` (because render work takes 0.2ms), while
`--benchmark` `avg_fps` reports `~60` (because the loop sleeps to
maintain the cap). Both are correct — they measure different things.

The HUD `fps:` line is most useful for catching RENDER SLOWDOWNS (when
`work_ms` spikes, `fps:` drops). The `--benchmark` `avg_fps` is most
useful for measuring USER-PERCEIVED throughput (what the user actually
sees on screen).

---

## HUD vs `target_fps` (the `--fps` confusion)

**Common confusion (the one that prompted the `tgt:` line in v30):**

User runs `cosmostrix --fps 30`, presses `i`, sees:

```
 fps: 11000
 tgt: 30
 max: 0.150ms
 ...
```

The `fps: 11000` is correct — it's the render-work throughput. The
loop is doing 0.09ms of work per frame and then sleeping 33.2ms to
hit the 30 FPS cap. The `tgt: 30` confirms the cap is in effect.

Without the `tgt:` line (pre-v30), the same display showed only
`fps: 11000` and the user thought `--fps 30` was broken.

**Rule of thumb:**

- Use `tgt:` to verify your `--fps` setting was applied.
- Use `fps:` to see how much headroom the renderer has. If `fps:`
  drops close to `tgt:`, the renderer is the bottleneck (work_ms
  approaches the frame period). If `fps:` is 100× `tgt:`, the
  renderer is idle most of the frame.

---

## HUD Color Scheme

HUD colors come from the active rain palette, hue-preserving brightened
via HSV value scaling so the HUD follows the rain's actual color scheme
(green rain -> green HUD, amber rain -> amber HUD) instead of washing
out to grey.

### Rain-aesthetic gradient (top dim -> bottom bright)

The 25 HUD lines form a vertical brightness gradient that mirrors a
falling rain droplet — the bottom lines (the session footer:
`screensize`, `up`, `cid`) are the brightest `head` (palette last-stop,
the rain's leading bright character), and the top lines (`fps`, `tgt`)
are the dimmest `tail` (palette index 1, the rain's trailing fade).
Mid lines span `trail` and `mid` so the eye reads the HUD as a small
rain column hanging in the corner, not as a flat block of
equally-bright text.

| Row | Line         | Color level | Palette position         |
|-----|--------------|-------------|--------------------------|
| 0   | `fps`        | dim         | palette index 1 (tail)   |
| 1   | `tgt`        | dim         | palette index 1 (tail)   |
| 2   | `max`        | trail       | palette index n/4        |
| 3   | `p99`        | trail       | palette index n/4        |
| 4   | `cpu`        | mid         | palette index n/2 (body) |
| 5   | `rss`        | mid         | palette index n/2 (body) |
| 6   | `ehs`        | mid         | palette index n/2 (body) |
| 7   | `prs`        | mid         | palette index n/2 (body) |
| 8   | `scn`        | trail       | palette index n/4        |
| 9   | `chr`        | trail       | palette index n/4        |
| 10  | `clr`        | trail       | palette index n/4        |
| 11  | `sped`       | trail       | palette index n/4        |
| 12  | `dsty`       | trail       | palette index n/4        |
| 13  | `prdr`       | head        | palette last stop        |
| 14  | `crdr`       | head        | palette last stop        |
| 15  | `ambt`       | head        | palette last stop        |
| 16  | `glth`       | head        | palette last stop        |
| 17  | `ctun`       | head        | palette last stop        |
| 18  | `mnst`       | head        | palette last stop        |
| 19  | `rain`       | head        | palette last stop        |
| 20  | `dcel`       | head        | palette last stop        |
| 21  | `tcel`       | head        | palette last stop        |
| 22  | `cid`        | head        | palette last stop        |
| 23  | `up`         | head        | palette last stop        |
| 24  | `screensize` | head        | palette last stop        |

This inverts the original pre-v50-alpha.4 mapping where `fps`/`tgt`/`max`
were the brightest at the TOP. The owner explicitly flagged the inversion:
"rain tail is dim head is white" — the bright head must lead at the
bottom, matching a real falling rain stream.

### Chroma dragon border (v80.0.0-beta.1, owner mandate 2026-09-02)

The HUD draws an L-shape chroma dragon border on the right + bottom
edges of the HUD area, using the same chroma dragon palette integration
as the message border (`-mb` / `--message-border`, see
`cloud/message_draw.rs` BC-01..05). Same simple function as the message
border, different position: the message border is a full rectangle
around the centered message box; the HUD border is an L-shape closing
the top-left HUD block (top + left edges are implied by the screen edge
at column 0, row 0).

**Shape:**
- **Right edge** (column = `hud_width`, rows 0..24): vertical `│`
  characters, one per HUD row.
- **Bottom edge** (row 25, columns 0..=`hud_width`): horizontal `─`
  characters.
- **Corner** (column `hud_width`, row 25): `╯` (light up-left corner)
  connecting the right + bottom edges.

**Color sweep:**
- The right edge uses a per-row chroma color sweep — row 0 (top, `fps`)
  gets the dimmest tail color (palette index 1), row 24 (bottom,
  `screensize`) gets the brightest head color (palette last stop). This
  mirrors the HUD's own 25-row gradient and the message border's
  clockwise sweep philosophy, applied per-LINE instead of per-CELL.
- The bottom edge + corner use the single bright head color (palette
  last stop) for a clean closing line.

**Properties:**
- Uses `frame.set()` (not `set_force`) so unchanged border cells aren't
  marked dirty — when the HUD width is stable, the border is a
  one-time write that the terminal never re-sends.
- Frame's `set()` silently skips out-of-bounds cells, so a terminal too
  short for row 25 (e.g. height < 26) simply omits the bottom edge
  without panicking. (NIGHT-hunter-9 leftover fix, 2026-09-06: the code
  drew the bottom edge on row 24 — on top of the screensize text —
  while this document already described the correct row-25 geometry;
  the code now matches.)
- The border is drawn only when the HUD is visible (`visible == true`)
  and `hud_width > 0`.

**Dynamic clean movement (owner bug fix 2026-09-02):** the border
position tracks `current_width` directly (NOT `max(cur, prev)`), so it
moves left/right immediately when metric values change width (e.g.
`dcel` value grows/shrinks). When the HUD shrinks (`prev > cur`), the
old border cells at col `prev` (right edge) and cols `cur+1..=prev` at
row 24 (bottom edge + corner) are explicitly blanked BEFORE drawing
the new border — the metrics padding loop only blanks cols
`text_len..max(cur,prev)`, which excludes col `prev` itself (the old
border column). Without this clearing, the border leaves a visible
"stain" or "ghost" at its old position when it moves left (owner
reported as "glitch effect" / "stain left behind after movement"). With the
fix, the border moves cleanly with zero residue.

**Edge fade (owner mandate 2026-09-02, "visual 9/10 — border ends
must fade to semi black for an elegant look"):** the border edges fade toward
the screen edge (top-left corner of screen) so the border "emerges
from shadow" instead of popping in abruptly. This mirrors the message
border's triangle-wave fade (`cloud/message_draw.rs` BD-02:
dark→bright→dark around perimeter), applied per-edge with a linear
ramp:
- Right edge: row 0 (top, near screen top) = max fade (0.6 blend
  toward bg = semi-black), row 24 (bottom, head anchor) = no fade.
  `factor = 0.6 * (1.0 - row / 24.0)`.
- Bottom edge: col 0 (left, near screen left) = max fade, col cur
  (corner anchor) = no fade. `factor = 0.6 * (1.0 - col / cur)`.
- The corner cell (col cur, row 24) is always full-bright (the anchor
  point).

Uses `chroma_dragon_engine::palette::blend_toward_bg` for the fade —
the same blend helper the rain droplets use. When `bg` is `None`
(transparent terminal), it defaults to black `Rgb(0,0,0)`.

### Instant palette refresh (no delay on runtime changes)

Color refresh is split out of the 1 Hz metric tick — `HudState::refresh_colors`
is invoked every frame but (NIGHT-perf-1) early-returns unless
`Cloud::palette_gen` changed, the single counter every palette mutation
(color key, live reload, ambient drift) funnels through. Steady frames
pay one integer compare; a runtime palette change still recomputes the
24-stop gradient and is reflected on the very next frame, with no
perceptible delay. The 1 Hz rate limit only governs text reformatting (p99 sort,
`format!` calls, RSS string) — that's what causes the numbers to update
once per second, but the COLORS track the rain immediately.

This matters for: `c`/`C` key color cycling, `--crystal-dragon`,
live-config reload (`config.toml` edit while running), and scene
transitions (`x` key). All of these change the palette at runtime; the
HUD must keep up without a visible "lag" where the rain has new colors
but the HUD still shows the old palette.

Brightening is hue-preserving (not a white blend) so the HUD stays
readable on dark rain palettes without desaturating the rain's color
identity. The `dim` (tail) level is brightened just like the others —
TARGET_V = 200 guarantees readability on a black background even when
the palette's tail stop is very dark (e.g. RGB(0,50,0) is boosted to
RGB(0,200,0), preserving the green hue).

---

## Design Constraints

1. **Zero cost when off.** `visible == false` short-circuits all HUD
   work. The `i` key press is the only thing that activates it.

2. **Metrics at 1 Hz.** p99 sort + string formatting only every 1000ms.
   Faster rates (e.g. the previous 4 Hz cadence) made FPS/p99 visibly
   flicker 4×/sec which read as "wasteful" even though CPU cost was
   negligible (~30 µs/s).

3. **Frame buffer integration.** HUD cells written via `frame.set()`
   (not `set_force`) so unchanged cells are NOT marked dirty — the
   terminal skips re-sending them. When metrics are stable, only the
   uptime seconds change between frames.

4. **Dynamic width.** Lines are formatted WITHOUT fixed-width padding.
   The HUD width grows/shrinks to fit the longest line. Capped at
   `HUD_MAX_WIDTH` (64 cols) to prevent the HUD from eating the whole
   terminal. Floor at `HUD_MIN_WIDTH` (12 cols) for short values.

5. **No `\x1b[2K` line clear.** The HUD writes only `current_width`
   characters per line — rain on the rest of the line is preserved.
   This was the root cause of the historical "blank space above rain"
   bug: `\x1b[2K` cleared all columns, not just the HUD area.

---

## Diagnostic Recipes

Symptom -> likely cause -> what to check -> action. Use this table when
the HUD is showing something unexpected and you need a starting point.

| Symptom                                            | Likely cause                                         | What to check                                             | Action                                                                                          |
|----------------------------------------------------|------------------------------------------------------|-----------------------------------------------------------|-------------------------------------------------------------------------------------------------|
| `fps:` shows a huge number (e.g. `11000`) with `--fps 30` | Loop sleeping to maintain cap (NOT a bug)      | `tgt:` line — should show `30`                            | None needed. Read `tgt:` to verify the cap, ignore `fps:` for cap verification.                 |
| `tgt:` shows `30 idle`                             | No input for 30s, idle throttle engaged              | Recent keyboard/mouse activity                            | Press any key or click to return to active mode; `tgt:` reverts to `30`.                        |
| `tgt:` shows `30 paused`                           | `p` was pressed                                      | Recent key presses                                        | Press `p` again to resume.                                                                      |
| `p99:` >> `avg` (e.g. p99=10ms, avg=0.5ms)         | Periodic stalls (GC, kernel scheduling, terminal backpressure) | Recent terminal activity, other running processes | Investigate with `strace`/`perf` on Linux; check terminal GPU acceleration settings.            |
| `max:` >> `p99:` (e.g. max=50ms, p99=2ms)          | One-off spike (resize, signal, first-frame cold cache) | Whether a resize or signal happened around the spike time | Safe to ignore unless it recurs. `max:` auto-resets every 60s.                                  |
| `rss:` grows steadily over minutes                 | Possible memory leak                                 | `rss:` trend over 5-10 minutes                            | See `docs/ENDURANCE.md` for leak-detection methodology. Run `--benchmark` for a fixed-duration sample. |
| `cpu:` shows `—` (em dash)                         | Unsupported platform (non-unix) or pre-delta window  | Platform; time since HUD toggle-on                        | On unix, the em dash should disappear within 1s. On non-unix, `cpu:` is permanently unavailable. |
| `cpu:` > 100%                                      | Multi-threaded build spilling onto another core      | Build flags (single-threaded vs multi-threaded)           | Brief spikes are normal. Sustained >100% suggests worker threads are saturated.                 |
| `up:` shows wrong uptime                           | `session_start` set at HUD creation, not process start | Process start time vs HUD toggle-on time                  | `up:` measures time since the `HudState` was constructed (process startup), not since `i` press. |
| Screensize shows `200x50 fix` when terminal resized | `--screen-size WxH` was passed, locking the size     | CLI options / config.toml                                   | Remove `--screen-size` to let the size follow terminal resize (`auto` mode).                    |
| HUD does not appear after pressing `i`             | HUD is off; or terminal width too small for the HUD_MIN_WIDTH floor (12 cols) | Check terminal size, or toggle off/on again          | The HUD always renders at column 0 (top-left). If invisible, verify the terminal width is ≥ 12 cols. |
| HUD numbers flicker / change too fast              | Expected at 1 Hz — if faster, check for a regression | `HUD_METRIC_INTERVAL` constant in `src/interactive/hud/mod.rs` | 1 Hz is the established standard for live HUDs (htop, mangoHUD). Do not increase the rate.                    |
| HUD colors look grey / washed out                  | Palette has very dim stops; brighten fallback engaged | Active palette (`c`/`C` to cycle, or check config)        | Pure-black palette stops fall back to neutral grey RGB(120,120,120). Use a palette with non-black stops. |

---

## Common Misreadings & Pitfalls

Explicit list of ways users get confused by the HUD. Each entry states
the wrong reading, the correct reading, and why the difference matters.

### Misreading 1: "fps: 11000 means my `--fps 30` flag is broken"

**Wrong:** `fps:` is the loop's frame-rate cap.
**Correct:** `fps:` is render-work throughput = `1000 / work_ms`. The
loop sleeps between frames to maintain the `--fps` cap, and sleep time
is NOT part of `work_ms`. So a 30 FPS cap with 0.1ms render work shows
`fps: 10000` — the renderer could draw 10000 frames/sec if unconstrained,
but the cap holds it to 30.
**Why it matters:** users file bug reports about `--fps` being ignored
when it is actually working correctly. Always cross-check `tgt:` to
verify the cap.
**Fix:** v30 (2026-08-05) added the `tgt:` line specifically to
disambiguate this. See [HUD vs `target_fps`](#hud-vs-target_fps-the---fps-confusion).

### Misreading 2: "cpu: 0.50% means the renderer is doing nothing"

**Wrong:** `cpu:` measures total process activity.
**Correct:** `cpu:` measures process CPU% as a fraction of one core.
A single-threaded build at 0.5% means the renderer is doing 0.5% of
one core's work — the other 99.5% is loop sleep (maintaining the cap)
or kernel-side I/O. On a 60 FPS cap with 0.1ms render work, the loop
is active 0.3% of the time (0.1ms / 33.3ms).
**Why it matters:** users think the renderer is stalled when it is
actually just idle-throttled by design.

### Misreading 3: "rss: 8.2MiB is a memory leak"

**Wrong:** Any non-zero `rss:` indicates a leak.
**Correct:** `rss:` is the resident set size — all resident pages
including code, heap, and mmap'd files. A flat `rss:` around 8-15 MiB
is normal for cosmostrix. A leak shows as STEADY GROWTH across minutes
or hours, not as a fixed elevated value.
**Why it matters:** users file leak reports for normal startup RSS.
Check the trend, not the absolute value.

### Misreading 4: "max: 50ms means the renderer is slow"

**Wrong:** `max:` reflects current renderer performance.
**Correct:** `max:` is the worst frame time in the last 60 seconds.
A single resize event or signal can produce a 50ms spike that has
nothing to do with render performance. Compare `max:` to `p99:` — if
`p99:` is low (e.g. 2ms) and `max:` is high (e.g. 50ms), the spike was
a one-off, not a recurring slow path.
**Why it matters:** users optimize for a one-off spike that will never
recur. `max:` auto-resets every 60s to surface only recent peaks.

### Misreading 5: "tgt: 30 idle means the renderer is broken"

**Wrong:** `idle` suffix means the renderer crashed or stalled.
**Correct:** `idle` means the adaptive idle throttle engaged after 30s
of no input. The loop is intentionally running at half-rate (`target_fps
× IDLE_FPS_FACTOR`, typically 0.5×) to save CPU when no one is watching.
Any input (key press, mouse click, mouse move) returns to active mode.
**Why it matters:** users think the program is hung. Press any key to
verify it snaps back to `tgt: 30` (no suffix).

### Misreading 6: "screensize 80x24 auto changes when I resize my window"

**Wrong:** `auto` means it auto-detects once at startup.
**Correct:** `auto` means the size follows terminal resize events in
real time. `fix` means `--screen-size WxH` was passed and the size is
locked (resize events are ignored). If you see `fix` and want resize
to work, remove `--screen-size` from your CLI / config.
**Why it matters:** users think resize is broken when they accidentally
passed `--screen-size`.

### Misreading 7: "the HUD colors are wrong — they don't match my palette"

**Wrong:** HUD colors are hardcoded.
**Correct:** HUD colors come from the active rain palette, hue-preserving
brightened via HSV value scaling. A green rain produces a green HUD; an
amber rain produces an amber HUD. If the HUD looks grey, the palette's
tail stop is probably pure black (RGB 0,0,0), which falls back to
neutral grey RGB(120,120,120) because hue cannot be preserved on black.
**Why it matters:** users think the HUD is decoupled from the palette.
Cycle palettes with `c`/`C` to see the HUD track the rain's color.

### Misreading 8: "p99: 0.000ms means frames are taking zero time"

**Wrong:** `p99: 0.000ms` means the renderer is infinitely fast.
**Correct:** `p99: 0.000ms` usually means the ring buffer is empty
(no frames have been recorded yet) or all recorded frames rounded to
0.000ms at 3-decimal precision. This is common in the first second
after HUD toggle-on. Once frames accumulate, `p99:` shows real values.
**Why it matters:** users think the HUD is broken. Wait 1-2 seconds
for the ring buffer to fill.

---

## See Also

- [`docs/BENCHMARKING.md`](BENCHMARKING.md) — `--benchmark` report
  fields and methodology
- [`docs/PERFORMANCE_ACROSS_SCALES.md`](PERFORMANCE_ACROSS_SCALES.md) —
  scaling audit from 6×6 to 400×200
- [`docs/ENDURANCE.md`](ENDURANCE.md) — endurance testing methodology
  (uses HUD `rss` and `p99` for leak / stall detection)
- [`docs/RULES.md`](RULES.md) — project conventions and CLI option policy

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
