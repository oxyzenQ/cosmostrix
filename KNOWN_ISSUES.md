# Known Issues
<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

This file documents known platform-specific quirks, workarounds, and
planned fixes for cosmostrix. Items here are not bugs in the renderer
itself — they are interactions with terminal emulators, OS event
delivery, or PTY behavior that cosmostrix cannot fully work around.

For design-scope limitations (CPU-only, no audio, terminal-bounded FPS),
see the **Limitations** section of [README.md](README.md).

---

## Color16/256 sessions: HUD overlay and intro indexed-color emission — RESOLVED (night-frontier-Z3 3a)

### Symptom (historical)

On a `--color-mode 16` session, the rain emitted classic `3x`/`9x`
codes (task-17), but the task-17-era probe observed a stray `38;5;N`
per session (1 indexed vs 24,408 classic sequences), attributed to the
HUD/intro surfaces drawing through crossterm's queue API.

### Resolution (verified empirically, night-frontier-Z3)

The residual no longer reproduces. The HUD writes its cells into the
frame buffer (`HudState::write_to_frame`) and the intro renders through
the same diff pipeline, so every HUD/intro color rides the exact
emission-boundary quantizer the rain uses — there is no separate
crossterm emission path left to leak indexed codes. A PTY probe on the
release shape (80x24 pinned, `--color-mode 16`, HUD toggled mid-run via
the supermassive battery's `--inject i@5.5`, post-intro) captured zero
indexed sequences across 786 KB of wire bytes: `38;5` = 0, `48;5` = 0.

Deepening note (night-frontier-Z3a, found by the deepened bg-form
probe): the first probe pass on the dumb lane caught exactly one
`48;5` SGR per session — the first-frame blanket canvas paint queued
`SetBackgroundColor(frame.blank.bg)` through raw crossterm, the one
color emission that never rode the quantizer (the fg side was
quantized, so the earlier fg-only probe could not see it). Fixed at
the emission boundary, and the CI capture forensics (the smoke
captures upload as the dataset row) then pinned the deeper half: on
the CI pty the 0x0 clamp skips the intro at 1x1, so the blanket is
the session's only color emission, and it fired while the quantizer
was STILL UNWIRED - `set_color_cache` arms it after the palette is
built, which the first drawn frame precedes. The quantizer now arms
at Terminal construction from the session's detected color mode
(`SgrMode::from_color_mode`); `set_color_cache` re-arms from the
cache's authoritative mode once the palette is built, so an explicit
`--color-mode` override self-corrects. Truecolor sessions stay
`None` - the raw wire is unchanged. The forbid probe pins both forms
on every downgrade lane.

### Enforced contract

The probe is now a standing CI invariant: the supermassive pty battery's
color-16 HUD leg (`scripts/supermassive/pty_smoke.py --inject`, leg 7)
toggles the HUD mid-run on a pinned 80x24 screen and asserts
`--forbid sgr-256 --forbid sgr-256-bg --forbid sgr-truecolor
--forbid sgr-truecolor-bg` over the whole capture — the residual can
never silently return. The forbid probe is symmetric since the
night-frontier-Z3 deepening: the fg forms (38;5, 38;2) and the bg
forms (48;5, 48;2) are both pinned, matching the empirical claim
above (the earlier probe covered the fg forms only). The same leg
also asserts `--expect-text " fps: "` — metrics.rs composes that
literal as the HUD's first line and no other surface prints it, so a
swallowed or ignored `i` injection can no longer yield a green
purity row. The sibling downgrade legs (no-color, dumb, xterm-16)
carry the matching bg-form forbids.

---

## Windows / Android (Termux): `i` key (HUD toggle) may cause sudden exit

### Symptom

Pressing `i` (lowercase only — uppercase `I` is a no-op) to toggle the live HUD
during an interactive run sometimes causes cosmostrix to exit abruptly
on **Windows** (Windows Terminal, ConHost, PowerShell) and **Android**
(Termux). The exit is unexpected — no panic message, no error, just a
return to the shell prompt.

### Affected platforms

- **Windows 10/11**: Windows Terminal, ConHost (`cmd.exe`), PowerShell,
  Windows Terminal Preview. Reproducible on some configurations but not
  others — appears related to the host's keyboard event coalescing and
  the crossterm event polling interval.
- **Android (Termux)**: All recent Termux versions. The Termux terminal
  emulator delivers key events through a different path than Linux PTYs,
  and certain printable-key sequences arrive inconsistently when the
  process is in raw mode.

### Root cause (pinned by mechanism, night-frontier-Z3 3a)

The exit was the event loop treating ONE terminal-gone error
(`is_terminal_gone`: EIO/EBADF/BrokenPipe from crossterm's
poll/read) as a dead PTY and stopping the session. On Windows and
Termux the documented delivery pattern is a key event followed
immediately by a synthetic EOF / transient I/O error — a SINGLE error
from a perfectly alive terminal. A real dead PTY errors
persistently; the two classes separate on persistence, and the event
loop had no persistence check.

This is a **platform event-delivery issue**, not a renderer bug — the
render pipeline itself is unaffected. The renderer continues correctly
up to the moment of exit.

### Partial mitigation (v30)

The v30 event loop restructure added a guard that checks for the HUD
toggle key BEFORE the screensaver-exit check, preventing the self-exit
on Termux when the terminal delivers a synthetic EOF immediately after
the `i` key event. This guard is active in all current builds
(`hud_toggle_accepted` in `src/interactive/input.rs`).

However, the root cause (synthetic focus-loss / EOF events on Windows)
is not fully filtered. The partial mitigation reduces the Termux case
but does not eliminate the Windows ConHost case.

### Workarounds

Pick whichever applies to your setup:

1. **Avoid pressing `i`.** The HUD is purely informational — you can
   run cosmostrix without it indefinitely. All HUD info (FPS, frame
   time, droplet count) is also available in `--benchmark --json`
   output for scripted collection.

2. **Use `--benchmark` instead of interactive mode** for any
   measurement where you need guaranteed stability. Benchmark mode does
   not enter the interactive event loop, so the `i` key issue does not
   arise.

3. **On Windows, use Windows Terminal Preview** instead of ConHost.
   The Preview build has improved keyboard event delivery that
   reduces (but does not eliminate) the issue.

4. **On Termux, run cosmostrix inside `tmux`**. The tmux layer
   normalizes key event delivery and absorbs the synthetic EOF that
   causes the abrupt exit. Start `tmux`, then run `cosmostrix` inside
   the tmux session.

### Status

**Quarantined (night-frontier-Z3 3a).** The event loop now runs the
synthetic terminal-gone quarantine (`src/interactive/terminal_gone.rs`):
a terminal-gone error that lands within 150 ms of an accepted key event
AND is the first in that window is absorbed and the loop re-polls; any
error outside the window, or a second one inside it, is persistent real
death and exits exactly as fast as before (the post-SIGHUP fast-exit
contract is untouched, and write-side failures are never quarantined —
a write error is the kernel reporting a broken fd from the syscall
itself). The guard's guarantees are pinned by unit tests
(`interactive::terminal_gone`); the supermassive PTY battery proves
non-regression (a real EIO mid-run still exits, the quit paths are
unchanged). Honest limits: Windows ConHost and Termux cannot be
exercised in this repo's CI — the quarantine covers the DOCUMENTED
single-error-after-key pattern on both platforms by mechanism, and any
further platform-specific delivery quirk outside that pattern remains
subject to the standard terminal-gone exit.

---

## Windows Terminal: forced-termination cleanup is best-effort

### Symptom

Forced termination of cosmostrix on Windows Terminal / ConHost (via
task kill, window close, or signout) may leave the terminal in a
degraded state: scrolled buffer visible, cursor hidden, alternate
screen not restored.

### Workaround

Run `cosmostrix --reset-terminal` to perform 5-layer recovery
(ANSI + crossterm + stty + reset + alternate-screen).

### Status

This is a fundamental limitation — no process can intercept forced
termination. Tracked in
[#15](https://github.com/oxyzenQ-systems/cosmostrix/issues/15). Not planned
for fix; the `--reset-terminal` recovery path is the official remedy.

---

## TTY / Linux VT: screen cleared after quit ('q')

### Symptom

After running cosmostrix on a real TTY (Linux virtual console, e.g.
Ctrl+Alt+F1) and pressing 'q' to quit, the terminal screen is cleared.
Previous terminal history (e.g., `echo hello` output) is gone — the
screen is blank with only the shell prompt visible.

### Affected platforms

- **Linux virtual console** (TTY1-TTY6, TERM=linux): screen clear after
  quit is a terminal-level behavior. The Linux VT's alternate screen
  buffer implementation (vt.c, kernel 2.6.x+) may clear the visible
  screen content when switching back from the alternate screen, even
  though cosmostrix does NOT emit Clear(All) during cleanup.

### Root cause

This is a **terminal-level limitation**, not a cosmostrix bug. cosmostrix
performs the following scrollback-safe cleanup on normal exit (see
`docs/TERMINAL_KILL_CLEANUP.md` for the full sequence):

1. Disable mouse capture, bracketed paste, focus events
2. Reset text attributes and colors
3. Show cursor, enable line wrap
4. Emit SYNC_END (if sync_output supported)
5. Flush BufWriter BEFORE LeaveAlternateScreen (v50 fix)
6. LeaveAlternateScreen (restores main screen buffer)
7. Disable raw mode
8. Final flush

No `Clear(All)` (`\x1b[2J`), no RIS (`\x1bc`), no scrollback-modifying
sequences are emitted during normal exit. The cleanup is intentionally
non-destructive.

However, some TTY/terminal implementations clear the visible screen as
a side effect of the alternate screen switch (`\x1b[?1049l`). This is
terminal-level behavior that cosmostrix cannot control — the escape
sequence for leaving the alternate screen is standardized, but how each
terminal implements the screen restoration varies.

### Workaround

No workaround available. This is a terminal-level limitation of the Linux
VT's alternate screen implementation. On terminal emulators (GNOME Terminal,
Alacritty, kitty, etc.) that properly implement alternate screen buffers,
the screen is restored correctly after quit.

### Status

**Accepted as a known limitation.** No further fix planned — the issue
is in the terminal, not in cosmostrix.

---

## VTE-Based Terminals (Konsole, GNOME Terminal): Fullscreen Performance

### Symptom

When running cosmostrix in **fullscreen** on VTE-based terminals
(Konsole, GNOME Terminal, most terminals in GNOME/KDE environments),
performance drops below 100 FPS. Visual effects (particle sparks,
mouse-click ripples) experience lag and leave stale trails on screen.
The issue occurs in **all scenes**, not just specific ones. Alacritty
is unaffected.

### Affected platforms

- **Konsole** (KDE): all versions. CPU-rendered (QPainter-based KonsolePart).
- **GNOME Terminal / kgx (GNOME Console)**: all versions. VTE-based,
  CPU-rendered.
- **Other VTE-based terminals**: XFCE Terminal, Mate Terminal, etc.
- **foot**: CPU-rendered (fast parser, but the paint pass is CPU).
  HUNT-24 removed foot from the high-perf tier — the old 144 FPS
  default was 2.4x the byte rate a CPU renderer can drain at
  fullscreen; foot now defaults to 60 FPS with cosmetic effects
  auto-disabled, same as the VTE family.
- **Not affected**: Alacritty, kitty, WezTerm, ghostty (GPU-rendered
  or heavily optimized renderers that sustain the ANSI throughput).

### Root cause

VTE terminals are **CPU-rendered** (software rendering), unlike Alacritty
which uses GPU acceleration. At fullscreen cell counts, the ANSI byte
volume overwhelms VTE's parser, causing the lag. The self-healer
`aggressive_throttle` and phosphor decay boost hysteresis reduce dirty
cells, and the v50.0.0-beta.6 phosphor decay rate increase (5.5 to 8.0
for cross-terminal consistency) shortened trails to ~400 ms on all
terminals, but VTE's internal buffering creates a feedback delay that
prevents perfect stabilization under sustained fullscreen load.

### Workarounds

1. **Use Alacritty** (or another GPU-accelerated terminal) for the best
   performance — and for the cosmetic effects layer (particles, flash
   waves, anomaly zones), which HUNT-24 auto-disables on CPU-rendered
   terminals. See `docs/TERMINAL_COMPATIBILITY.md` for the full list
   of recommended terminals.
2. **Run cosmostrix in a smaller window** (non-fullscreen) on VTE
   terminals. The lag only manifests at high cell counts (typically
   >5000 cells = ~120x40+).
3. **For benchmarking or performance-critical use**, always use
   Alacritty. The `--benchmark` mode is terminal-independent (headless),
   but interactive fullscreen requires a fast terminal.
4. **Cosmetic effects on a CPU-rendered terminal**: automatic since
   HUNT-24 (no manual action needed) — the effects layer silences
   itself at startup on VTE/konsole/foot/xterm.js/console-TTY. On a
   terminal the env markers miss, the runtime congestion gate
   (`--verbose` shows `[auto-fx]` diagnostics) disables them after 4s
   of sustained output congestion. `--no-effects` remains the explicit
   manual equivalent.

### Status

**Particle stuck/hang FIXED (HUNT-21 + HUNT-22 + HUNT-23 + HUNT-24 +
HUNT-25 + HUNT-26 + NIGHT-hunt-43) — seven layers, the last four
strategic.** HUNT-23 (round 3) is the
systemic output layer; HUNT-24 (round 4) is the terminal-class gate;
HUNT-25 (round 5) is the resync redraw fix; NIGHT-hunt-43 (round 7) is
the missed second MADV reclaim site; the first three are
summarized below and detailed in the CHANGELOG.

*Layer 6 (HUNT-26): the park-epoch bug + the P2 resync cascade — the ACTUAL
"glitch rain shift" root cause.* The owner's post-e3d1834 report (glitch
in the first 9-40 s, monolith immune, first charset/color shortkey
re-triggering it) finally decomposed the symptom empirically with
content-level PTY analysis: the phosphor park branch gated "blanked this
frame" on the content EPOCH (so every vacated cell parked forever, the
afterglow never rendered, and the active list grew to 9,500 cells until
the next semantic event dumped it as a mass flash), the P2 self-healer
bombed healthy fast terminals with a full-body-draw flash every 30 s
(ehs misreads a healthy 144 fps terminal), and the MADV reclaim path
emitted NUL bytes after HUNT-25 removed the gen bump its contract
assumed. Fixes: per-frame write stamps for the park and capture paths,
full-body draw only on true content invalidation, reclaimed-cell
normalization, and an amortized post-skip thaw budget (600 cells/frame).
See the CHANGELOG entry for the measured evidence.

*Layer 7 (NIGHT-hunt-43): the P4 idle-resync reclaim site missed the
HUNT-26 normalization — the residual "glitch shift rain" stuck cells.*
The owner's third-round report (stuck glyph cells on the Glyph type
after ~1:43 of an unattended `-v -s` screensaver run, surviving until a
random droplet happened to pass through them) traced to the SECOND
`hint_reclaim_pages` call site: the idle resync path advised
`MADV_DONTNEED` on `frame.cells` without the `normalize_reclaimed_cells`
fix HUNT-26 had applied to the P2 self-heal site, and its SAFETY comment
still claimed the next `rain_at()` bumps the content generation — true
only for the thirteen structured styles (their force path runs
`clear_with_bg`), false for the Glyph droplet family since HUNT-25
(`force_repaint`, no gen bump). A gen-matched zeroed cell was emitted as
a raw NUL byte that terminals silently drop, so the pre-reclaim glyph
stayed on screen while the model said blank — and no model-side cleanup
could see it (the stuck-cell sweep skips fg-less cells; phosphor only
arms cells written this frame). Fix: both event-loop reclaim sites route
through the new `reclaim_frame_cells` helper (madvise + normalize +
cooldown mark travel together), making the normalize step structural.
Regression tests: `tests_stuck_cells_hunt43.rs`.

*Layer 5 (HUNT-25): stop resetting render state at maintenance redraws —
the "glitch rain shift" on ALL terminals.* The owner's post-HUNT-24
report: snow-ice confirmed fixed, but the rain still suddenly shifted
sideways for a few seconds around the first minute ("at certain
minutes, or simply at 57 seconds from start") — including on
GPU-accelerated Alacritty, ruling out the CPU-renderer story. Empirical
PTY audit (90s capture, per-frame size/content analysis): glyph
positions never shift and the forced repaints were content-identical,
but every periodic maintenance redraw (idle resync every 20s, stuck-cell
sweep every 3600 frames, ANSI drift redraw every 18000 frames) called
`frame.clear_with_bg` + wiped the whole `phosphor_base_ch` array —
resetting the phosphor decay state wholesale and emitting a 12-18 frame,
2-3x-sized ANSI burst (3-4.5MB) that terminals cannot drain instantly,
visibly tearing the screen. Fix: resyncs now use the new
`Frame::force_repaint` (sets only the repaint flag — cells, generation,
and phosphor bookkeeping untouched) and `phosphor_decay_pass` prefers
the dirty-index scan on resync frames. Verified: frame sizes uniform
(max 133KB vs 297KB; zero frames above 180KB vs 40+ before).

*Layer 4 (HUNT-24): stop feeding the pipe — the effects auto-gate.*
The owner's post-HUNT-23 report (foot + GNOME/kgx still reproducing
snow-ice sparks, plus a new congestion-stretched "glitch rain"
visual drift) plus an empirical PTY audit (the ANSI stream itself is
cursor-consistent — zero wrap/width violations across 583 KB of
congested output; the app's own screen content shows no horizontal
drift) pinned the remaining reproductions on one fact: a pure-CPU
renderer cannot drain the effects layer's ANSI volume at fullscreen
cell counts, so every congestion symptom regenerates the moment the
layer runs there — no matter how correct its clocks are. The fix is
the owner's own directive: **cosmetic effects (particles, flash
waves, anomaly zones, ghost events, hover glow, CRT vignette) are
now auto-disabled on CPU-rendered and TTY terminals** — detected via
`VTE_VERSION` (GNOME Terminal/kgx/Xfce/Mate), `KONSOLE_VERSION`,
`TERM=foot`/`TERM_PROGRAM=foot`, xterm.js hosts, and `TERM=linux`/
`TERM=dumb` (raw console). foot and konsole were also removed from
the high-perf tier (they are CPU renderers, not 144 FPS terminals —
that misclassification was the foot flood amplifier). A dynamic
congestion gate disables effects mid-session (sticky, 4s sustained
drain backoff) for CPU terminals the env markers cannot see. GPU
terminals and unknown terminals keep effects; `--no-effects`
remains the explicit manual equivalent. Rain-core visuals are
untouched everywhere.

*Layer 3 (HUNT-23): the output-side feedback loop.* The particle
clock was real-time after HUNT-22, yet foot and GNOME/kgx still
reproduced: slow over minutes, stuck for a few seconds,
auto-dismiss. The freeze lived upstream of particle physics —
three interlocking output-side defects:

1. **Open-loop output pacing.** `effective_fps()` responded to
   pause/idle but never to the terminal's drain rate. When the ANSI
   byte rate exceeds what a CPU-rendered terminal drains (VTE at
   60 FPS, foot at its 144 FPS high-perf default), the PTY buffer
   fills and the frame's `flush()` syscall blocks until the terminal
   catches up — the whole event loop freezes with it.
2. **The blocking syscall was untimed.** `last_write_ns` timed only
   the in-memory `write_all` into the 256 KB BufWriter; the
   `BufWriter::flush()` — where the block actually happens — was
   invisible to the power system.
3. **P2 health mitigation failure loop.** `EnduranceHealth` scored frame
   work in ABSOLUTE ms (`100 - ms*10`, zero at >= 10ms — an
   Alacritty-class calibration). A healthy busy VTE/foot frame
   (12ms of a 16.7ms budget) was classified "investigate"
   permanently, arming the P2 self-healer every 30s. Its cure,
   `force_draw_everything()`, is the largest possible ANSI burst
   (100-400 KB) — bombed into the already saturated pipe, it
   produced multi-second freezes ("stuck") followed by mass
   particle expiry on drain ("auto-dismiss"). Persistent clicking
   deepened the congestion and stretched frames past the 250ms
   particle anti-teleport cap — bursts lost their velocity in 1-2
   giant decay steps and hung as near-motionless sparks (the
   "snow/sleet" degradation).

The fix closes the loop: the flush syscall is timed
(`flush_stdout_timed`), `PowerManager` converts write-latency
overshoot into a `drain_backoff` that scales `effective_fps` toward
the terminal's sustainable rate (up to 75%, floor 12, gated on
`power-dragon`), the P2 mitigation skips the full-redraw burst under
congestion (madvise kept; the redraw is reserved for
low-pressure/genuinely-unhealthy runs), and the health frame signal
is now utilization (`work_s / frame_period_s`, floored at 40) so
slow-but-keeping-up terminals score healthy. The HUD `tgt:` line
shows a `drain` suffix while the backoff is engaged. On a
saturated terminal the visible behavior is: cadence settles at what
the terminal can drain, blocked-write stalls shrink to pipe transit
time, and the 30s stuck-then-clear cycle is gone.

*Layer 1 (HUNT-21): motion/aging unification.* Particle aging was
real-time (`now - birth`) while motion used the clamped frame dt —
particles expired before finishing their trajectory. `sim_age` now
accumulates the same dt that drives motion. Correct but
insufficient: it made aging *consistent* with motion without fixing
what fed both clocks.

*Layer 2 (HUNT-22): the dilated clock itself.* Particle physics
integrated `dt = min(dt_raw, 1/30, max_sim_delta) * resume_blend` per
frame. On VTE (10-15 FPS real frames of 67-200ms, with
`max_sim_delta` pinned at 15ms under saturated perf pressure) each
frame admitted only 15-33ms of particle time — a permanent 10-30%
time dilation. A 4.0s click ripple stretched to 20-40 wall-clock
seconds of slow drift ("snow ice"), border-touch sparks lingered
~2.3s instead of 350ms, the velocity decay froze particles mid-air
("stuck"), and they only vanished once the diluted `sim_age` finally
crossed the lifetime ("disappears by itself"). The co-spawned flash
wave aged in real time, which is why the click ring looked normal
while its sparks crawled.

The fix: all transient particle systems (QuantumParticle click
ripples + border-touch sparks, EngraveSpark, ScorchSmoke) now
integrate REAL elapsed time bounded by the
`PARTICLE_MAX_FRAME_DT_SECS` (250ms) anti-teleport cap — the same
real-time clock the flash wave, border-touch pulse, and ghost events
already use. Effects complete in their intended wall-clock duration
at any terminal speed; pause decel/resume easing is preserved via
`resume_blend`, and unpause shifts the per-system clocks forward so
no anti-teleport budget is burned after a pause. The rain and
monolith deliberately keep the dilated `max_sim_delta` clock: the
rain is an ambient field where slow motion reads as calm, while
click sparks are interaction impulses whose latency is a
responsiveness signal. night-moonlight-1 (2026-11-20) update: the
QuantumParticle click ripples and border-touch sparks described above
are removed outright at the owner's decision; the real-time clock
discipline stays for the surviving impulse effects (the click
shockwave's bounded quantum clock, the border-touch pulse, and the
msg-fill sidecars).

The VTE ANSI throughput bottleneck itself (slow frame rate on CPU-rendered
terminals) was closed as a RENDERER-side tail in night-frontier-Z3 (3c,
the reader-aware cost model, INNOVATIONS entry 39): the producer now
paces to the family's sustainable drain rate BEFORE the pipe backs up —
the feedback delay this entry documented ("VTE's internal buffering
creates a feedback delay that prevents perfect stabilization under
sustained fullscreen load") is killed proactively instead of chased
reactively. What remains is a TERMINAL property, not a cosmostrix
defect: a CPU-rendered terminal still renders at its own speed, and the
documented place for that is [docs/TERMINAL_COMPATIBILITY.md](docs/TERMINAL_COMPATIBILITY.md),
not this file.

---

## All platforms: redirecting interactive output produces an ANSI frame dump

### Symptom

Running `cosmostrix > file` (or `nohup cosmostrix &`, which redirects
stdout to `nohup.out`) writes megabytes of raw ANSI escape-sequence
frames into the file: no line terminators, one giant "line", full
escape-sequence soup. The run burns a CPU core for roughly 30-40 s
(until the periodic stdout-health probe ends it gracefully) and the
user sees no rain — the frames went to the file.

### Hazard

The dump file is dangerous to inspect casually: `cat`-ing it into a
live terminal replays RIS/DECSET sequences, cursor addressing, and
alternate-screen toggles, which can clear the screen, resize the
viewport, or recolor the session. If you must inspect a dump, use
`less -R` on a copy, or simply delete it.

### Workaround

Do not pipe or redirect the interactive mode. Use `--benchmark` for
pipeline-friendly plain-text measurement, `--doctor` / `--dump-config`
/ `--docs` for text reports, or `-v 2> verbose.log` to capture verbose
stderr while watching the rain. A stderr warning at frame zero names
these alternatives whenever interactive mode starts with a non-tty
stdout. Full catalog: `docs/USAGE_PIPE_REDIRECT.md`
(NIGHT-hunter-6, 2026-09-05).

---

## All platforms: a config edit landing inside the cinematic intro window is absorbed by the watcher's initial snapshot

### Symptom

The live-reload watcher spawns only after the cinematic intro
finishes (the intro owns the terminal before the rain loop starts).
A config.toml edit that lands between process start and the watcher's
initial file snapshot is silently folded into that snapshot: the
startup values keep rendering, no rebuild fires, and the edit appears
lost until the next edit (any later change re-parses the whole file,
so the earlier keys apply then). With the default intro the window
is roughly 4 seconds.

### Hazard

Low. The edit is not corrupted and the render state is not wrong —
the change is simply deferred indefinitely. Users who edit configs
immediately after launch (scripted demo setups, config bots) will
see the stale state and may misread it as a failed reload.

### Workaround

Set `intro = "none"` in config.toml (or pass a CLI flag that skips
the intro) before scripting rapid start-then-edit sequences; the
NIGHT-depthtest-4 PTY probes did exactly this (hunt-33, 2026-09-12;
that one-off harness was removed in the NIGHT-cleanup-1 dead-script
sweep — the workaround stands on its own). For manual use, wait until
the rain is visible before editing the config.

---

## Developer tooling: root-run python scripts leave root-owned `__pycache__/` caches in the checkout

### Symptom

`rm -rf` of the checkout (or of `scripts/`) fails with
`Permission denied` on paths like
`scripts/__pycache__/<name>.cpython-314.pyc` and
`scripts/lib/__pycache__/*.pyc` when those caches were produced by a
python script that ran as root (CI container shells, recovery
sessions, `sudo`-invoked gates). The `.pyc` bytecode files (and their
`__pycache__/` directories) carry root ownership, so the normal user
account can no longer delete or replace them.

### Cause

CPython caches compiled bytecode in a `__pycache__/` directory next to
each imported module. The cache writer does not degrade privileges and
inherits the effective uid: run the tooling as root once and the
checkout gains root-owned state. This is standard python behavior, not
a cosmostrix bug — but project tooling (`scripts/gates/*.py`,
`scripts/supermassive/*.py`, `scripts/bench/*.py`, the tomllib TOML
probes) imports and executes enough python to hit it.

### Prevention (implemented, night-dragon-maintenance-T1)

The project's python-invoking shell entrypoints now export
`PYTHONDONTWRITEBYTECODE=1` before any python runs:

- `scripts/build.sh` (covers `lib/quality.sh` probes and everything it
  shells out to)
- `scripts/gate-keepers.sh` (covers the TOML validation, the gate
  scripts, and ruff invocations)

With the variable set, CPython skips bytecode writing entirely: no
`__pycache__/` directory is created, root or not. Developers running
the standalone python scripts directly (without the shell entrypoints)
should export the same variable in their environment.

### Remediation (existing contaminated checkouts)

Remove the root-owned caches with the privileges that created them,
then verify the tree is clean:

```sh
sudo find . -type d -name __pycache__ -prune -exec rm -rf {} +
sudo find . -type f -name '*.pyc' -delete
```

Re-running `rm -rf` as the normal user then succeeds. Running the
tooling as the normal user (never `sudo`) prevents recurrence.

### Status

Prevention merged in night-dragon-maintenance-T1. No runtime surface
is affected — this is developer tooling hygiene only.

---

## CI maintenance lane: in-tree artifact staging could sweep staging debris into the bot commit

### Symptom

A `maintenance.yml` run that updates dependencies could have committed
a stray `.auto-update/` directory (the download-artifact staging tree,
containing copies of every workspace lockfile) alongside the intended
`Cargo.lock` updates — hundreds of duplicated lines of debris in a bot
commit on `main`.

### Cause

Three independent defects stacked in the night-zen-1 commit:

1. `download-artifact` staged the artifact in-tree at `.auto-update/`.
2. The dependency-only diff gate used the path pattern `(^|/)Cargo\.lock$`,
   which an in-tree `.auto-update/Cargo.lock` satisfies — the gate was
   blind to the staging tree.
3. The commit step staged with the `:(glob)**/Cargo.lock` pathspec,
   which matches `.auto-update/**/Cargo.lock` too.

The lane never produced the debris on `main`: the trigger is the weekly
cron, and the defect was caught and fixed in review before the next
scheduled run. The failure mode was verified by local simulation of the
restore + gate + staging logic.

### Prevention (implemented, night-zen-1 hotfix)

All three layers are now structural, not cosmetic:

1. **Out-of-tree staging**: `download-artifact` lands under
   `${{ runner.temp }}/auto-update`, outside the work tree. No git
   pathspec can ever see it.
2. **Exact-path staging**: the commit step derives the expected
   lockfile set from the same manifest walk the validate job uses
   (`find ... -printf '%P\n'`) and stages exactly those paths — never a
   glob.
3. **Exact-set gate**: the diff gate compares changed files against the
   expected set (exact paths, `grep -vxF`) instead of a path pattern.

Additionally `.auto-update/` is listed in `.gitignore` as a second
wall: any future regression that lands staging in-tree is untrackable.

### Remediation (a contaminated checkout)

The debris never reached `main`, so no recovery is needed. If a local
checkout ever gains the directory, it is now ignored; to remove it:

```sh
git rm -rq --cached .auto-update 2>/dev/null || true
rm -rf .auto-update
```

### Rule going forward

Bot lanes stage an explicit path list, never a glob, and staging
directories live under `runner.temp`, never in the work tree.

### Status

Prevention merged in the night-zen-1 hotfix. No runtime surface is
affected — CI hygiene only.

---

## CI runner PTY race: the term-dumb pty-smoke leg can observe a stray alt-leave — FLAKE CONFIRMED (night-ux-orion-2, 2026-11-21)

### Symptom

The `Cosmic Dragon Guard - Supermassive` lane's
`pty smoke (quit paths and color tiers, x86_64)` job failed its
"Color tier downgrade battery" once (run 44880951123, attempt 1):
`MASS-RESULT: term-dumb-4s forbid alt-leave: FAIL` — the capture
carried the alternate-screen leave sequence (`ESC[?1049l`) that the
leg forbids under `TERM=dumb`.

### Evidence (the flake proof, gathered the same day)

- The aarch64 twin job ran the identical commit, the identical leg:
  green. One runner saw the byte, the other never did.
- Local replication of the exact leg (`cosmostrix --duration 4` under
  a real pty with `TERM=dumb`) five times: zero `alt-enter`, zero
  `alt-leave`, byte count identical across runs (4431) — the term-dumb
  behavior is deterministic; the commit's diff carries no alt-screen
  surface (comments, identity strings, and metadata only).
- The job re-run (attempt 2) passed with no code change.

### Resolution

Runner-side PTY timing race, not a behavior change: a race between the
leg's capture window and the binary's restore stack on the shared
runner. The verdict stands on the re-run plus the local determinism
pins. If the leg ever fails twice on the same SHA, stop and diff the
captured bytes against a local run instead of re-running blindly — a
second failure would mean a real regression, not weather.

---

## Reporting new issues

If you encounter an issue not listed here, please open a GitHub issue
at <https://github.com/oxyzenQ-systems/cosmostrix/issues> with:

1. **Platform**: OS version, terminal emulator, terminal version
2. **cosmostrix version**: `cosmostrix --version`
3. **Reproduction**: exact command and key sequence
4. **Expected vs actual**: what you expected, what happened
5. **Logs**: stderr output (use `-v` for verbose mode if available)

For crash-related issues, a `RUST_BACKTRACE=1` backtrace is invaluable.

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
