<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Terminal Kill Cleanup

cosmostrix uses crossterm alternate screen mode. Normal exit, Ctrl-C, and
SIGTERM (`pkill -f cosmostrix`) should all restore the terminal cleanly
without leaving residue in scrollback or on the prompt line.

## Process Model

`pgrep -af cosmostrix` shows two processes. This is expected:

- **Parent** (PID 1): The main render process — interactive event loop,
  signal handling, cloud simulation, rendering.
- **Child** (`cx-term-guard`, PID 2): A fork-based guard process created
  at startup (Linux only). It sleeps in `sigwait()` and restores terminal
  modes if the parent is killed with SIGKILL (`kill -9`), which cannot be
  caught by any signal handler.

The child inherits the parent's command line, so `pgrep -f cosmostrix`
matches both. The child renames itself to `cx-term-guard` via `prctl`
(`PR_SET_NAME`), but `pgrep -a` matches against the command line, not the
`comm` name.

To disable the fork guard: `COSMOSTRIX_NO_FORK_GUARD=1 cosmostrix`

## Expected Behavior

### Normal Exit (q / duration timeout)

Terminal::drop() runs, which:

1. Disables mouse capture and bracketed paste
2. Resets text attributes and colors
3. Shows cursor
4. Enables line wrap
5. Emits SYNC_END if sync_output is enabled (closes sync mode on alt screen)
6. **Flushes the BufWriter BEFORE LeaveAlternateScreen** (v50 fix — see below)
7. Leaves alternate screen (revealing original terminal content)
8. Disables raw mode
9. Flushes the buffered writer

No screen clear, no scrollback modification. The original terminal content
is preserved underneath the alternate screen buffer. Normal exit does NOT
clear the visible screen and is intentionally non-destructive.

#### v50 TTY Scrollback Fix (2026-08-17)

**Bug**: On TTY terminals (and terminals where `sync_output` is false),
the terminal screen was cleared after quit/'q' — the user's previous
terminal history (e.g., `echo hello`) was gone.

**Root cause**: The `flush()` before `LeaveAlternateScreen` was inside
the `if self.term_caps.sync_output` block. When `sync_output` was false
(which is the case for TTY terminals, Linux VTs, and many terminal
emulators), no flush was performed before the screen switch. This meant
any pending rain content in the BufWriter (from the last frame's draw())
was flushed AFTER `LeaveAlternateScreen` (in the final flush at the end
of `cleanup_terminal`), landing on the MAIN screen and overwriting the
user's terminal history.

**Fix**: Moved `flush()` OUTSIDE the `if sync_output` block — it now
always runs before `LeaveAlternateScreen`, regardless of sync_output
capability. This ensures ALL pending content is sent to the alt screen
BEFORE the screen switch, so the main screen is untouched when
`LeaveAlternateScreen` reveals it.

### Signal Exit (SIGTERM / SIGHUP / SIGQUIT)

SIGINT (Ctrl+C) is no longer caught — see "Ctrl-C (SIGINT)"
section below for the deprecated behavior.

Signal handler sets `GRACEFUL_SHUTDOWN` and a `signal_exit` flag. Main loop
notices `GRACEFUL_SHUTDOWN`, exits the render loop, sets `SHUTDOWN`, and
`Terminal::drop()` runs cleanup.

- **No extra viewport clear on signal exit**: the cleanup path is
  byte-identical to a normal `q` exit. The old signal-exit viewport clear
  (`MoveTo(0,0)` + `Clear(All)` + flush before `LeaveAlternateScreen`)
  was removed — an in-alt-screen `\x1b[2J` can wipe the main screen's
  scrollback on VTE-based emulators (see the "REMOVED Clear(All)" note
  in `src/engine/cosmic_dragon_engine/terminal/cleanup.rs`).
  `LeaveAlternateScreen` alone swaps the alternate buffer out invisibly,
  so rain residue never reaches the main screen; terminal mode, cursor,
  and color state are still fully restored.

The signal handler thread blocks until `SHUTDOWN` is observed (with a
3-second force-exit fallback if graceful cleanup wedges).

### Ctrl-C (SIGINT) — DEPRECATED

**Change**: SIGINT is no longer in the graceful-shutdown signal
list. Only `q` exits cosmostrix. This deprecation aligns with the
cinematic design principle.

- Ctrl+C at the key level: ignored (no match in `input.rs`).
- `kill -INT cosmostrix`: OS default SIGINT disposition applies
  (terminate without graceful cleanup). Use `kill -TERM` for graceful
  shutdown, or press `q`.

SIGTERM/SIGHUP/SIGQUIT remain caught and follow the signal-exit path
above.

### SIGTERM (`pkill -f cosmostrix`)

Follows the signal-exit path above. Both parent and child fork-guard
process receive SIGTERM. The parent handles all terminal cleanup via
`Terminal::drop()`. The child polls the captured original parent pid
(NIGHT-hunt-47-depthbore liveness semantics): while the parent is still
alive it exits silently without touching stdout, avoiding a race with
the parent's buffered writer; once the parent is gone (reparented to
init or a subreaper) the restore is idempotent belt-and-suspenders on
top of the parent's own cleanup.

### SIGHUP (terminal disconnect)

Same signal-exit path as SIGTERM/SIGQUIT via the shared signal handler.

### SIGKILL (`kill -9`, `pkill -9`)

**Cannot be caught by any process.** No signal handler runs. The terminal
may be left in raw mode with the alternate screen active.

On Linux, cosmostrix spawns a fork-based guard process (`cx-term-guard`)
that watches for the parent's death. If the parent is killed with SIGKILL,
the kernel sends SIGTERM to the child via `PR_SET_PDEATHSIG`, and the
child restores the original `termios` state via `tcsetattr(TCSANOW)` and
calls `restore_terminal_best_effort()`.

NIGHT-hunt-47-depthbore race fix (2026-09-14): the old guard decided with
`getppid() == 1`, which loses the kernel reparent race — PDEATHSIG wakes
the guard microseconds after the parent task exits, but the reparent
takes up to ~200 ms, so the guard read the DEAD parent's pid and silently
skipped the restore (the depthbore SIGKILL bore measured only 25-75%
restore rates). It also broke under subreaper containers, where orphans
land on a subreaper pid instead of 1. The guard now captures the
renderer's pid at fork time and polls up to 6 s for the reparent to land
(`getppid() != orig_ppid` → parent gone → restore; unchanged after the
wait → the pkill case, the parent's own cleanup owns the terminal). The
6 s patience also covers the watchdog's force-exit window for a wedged
parent. Measured after the fix: 8/8 restores on SIGKILL, SIGINT and
SIGTERM kills.

This guard does NOT run if:

- `COSMOSTRIX_NO_FORK_GUARD=1` is set
- stdin/stdout are not a TTY
- not running on Linux (macOS/BSD are not covered)

## Stuck-Loop Fallback

If the main loop is truly stuck (deadlock inside a syscall, infinite loop
that doesn't check `GRACEFUL_SHUTDOWN`), the watchdog thread detects the
stuck state (frame counter frozen for `WATCHDOG_INTERVAL_SECS`) and
force-exits via the raw-fd restore below as a last resort.

## Jammed-PTY Exits (NIGHT-termux-hang, 2026-09-12)

**Bug (owner report, Termux)**: when Android locks the screen, Termux
stops draining its PTY master. The slave buffer fills, the render
loop's write(2) parks — while holding the `std::io::stdout()`
ReentrantMutex. Every exit path that touched std::io::stdout() then
futex-wedged on that lock: the watchdog's is_terminal() probe, the
SIGTERM thread's force exit, the restore writes. The result: frozen
screen, dead shortcuts, `pkill -f cosmostrix` (SIGTERM) a no-op —
only `kill -9` worked.

**Fix**: all enforcement paths are now raw-fd and lock-free:

- The watchdog's dead-PTY probe uses raw `isatty(1)` (no std lock).
- `force_exit_terminal_restored()` (the watchdog's stuck/dead-PTY
  arms, the SIGTERM thread's 3 s-grace fallback) flips fds 1 and 2
  to O_NONBLOCK, disables raw mode (a termios ioctl — always
  completes, and the one restore step the shell truly needs), writes
  the restore escapes directly to fd 1 and the diagnostic to fd 2
  (EAGAIN drops the bytes), then exits. It never touches
  std::io::stdout()/stderr().
- The SIGTSTP suspend handler uses the same raw-fd restore (dropped
  bytes are safe: the SIGCONT resume re-initializes the terminal and
  repaints the full frame).

**Behavior on a jammed PTY**: the watchdog fires within ~2-3 s of the
frame counter freezing (a jam during the intro included — the intro
bumps the same counter), and SIGTERM kills within its 3 s grace
window. Dropped restore escapes on a jammed terminal are cosmetic;
`cosmostrix --reset-terminal` recovers the rest.

Reproduction/verification harness: `scripts/depth/termux_hang_harness.py`
(spawns the binary on a PTY that is never drained; asserts both the
jam-only exit and the jam + SIGTERM exit).

## Recovery Commands

If the terminal is left in a broken state after any kill method:

```bash
# Reset terminal emulator state
printf '\033c'

# Restore sane TTY line discipline
stty sane

# Last resort (clears screen and scrollback)
cosmostrix --reset-terminal
```

## Normal Exit vs --reset-terminal

Normal exit only restores terminal modes and leaves the alternate screen.
It does NOT clear the screen or scrollback. This is intentional — the
alternate screen buffer preserves the original terminal content.

Signal exit (SIGTERM/SIGHUP/SIGQUIT; SIGINT deprecated) runs the same
byte-identical cleanup as a normal `q` exit: `LeaveAlternateScreen`
alone swaps the alternate buffer out invisibly (the old signal-exit
viewport clear was removed — see "No extra viewport clear on signal
exit" above and Phase 4B below). It does NOT purge scrollback or
modify the main screen.

`--reset-terminal` is the explicit destructive recovery option. It clears
the screen, purges scrollback, runs `stty sane` and `reset`, and should
only be used when the terminal is in a broken state.

## Phase 4 Fix (v4.8)

The signal handler fallback path previously called
`restore_terminal_best_effort()` + `process::exit()` after a 1-second
timeout. This raced on stdout with the main loop's buffered writer and
skipped `Terminal::drop()`, causing interleaved escape sequences that
left glyph residue in scrollback.

Fix: signal handler threads now set `GRACEFUL_SHUTDOWN` and block until
`SHUTDOWN` is observed, never calling `restore_terminal_best_effort()`
or `process::exit()` themselves. The watchdog thread (20 s timeout)
remains the sole fallback for truly stuck loops.

## Phase 4B Fix (v4.8)

After Phase 4, owner-side testing confirmed that `pkill -TERM` still
left visible rain residue on the main screen. Two root causes were
identified and fixed:

### Root Cause 1: Fork Guard Stdout Race

The fork guard child (`cx-term-guard`) previously called
`restore_terminal_best_effort()` on any SIGTERM, including when the
parent received `pkill -TERM` and was handling cleanup itself. This
caused both parent and child to write ANSI escape sequences to the same
stdout fd simultaneously, producing interleaved/garbled output.

Fix: the child now checks `getppid()` before restoring. If ppid is not 1
(parent still alive), the child exits silently. Only when the parent is
already dead (ppid == 1, indicating SIGKILL or crash) does the child
perform terminal restoration. (NIGHT-hunt-47-depthbore later replaced
the `ppid == 1` heuristic itself with orig-ppid liveness polling — see
the SIGKILL section above for the reparent-window race it lost.)

### Root Cause 2: No Viewport Clear Before Alternate Screen Switch

On signal-exit, `Terminal::drop()` left the alternate screen without
first clearing the visible viewport. The last rain frame content could
momentarily appear on the main screen during the terminal emulator's
alternate-to-main buffer switch, leaving visible glyph residue.

Fix (historical): `Terminal` accepted a `signal_exit: Arc<AtomicBool>`
flag. When set (by signal handlers for SIGTERM/SIGHUP/SIGQUIT; SIGINT
deprecated), `cleanup_terminal()` wrote `MoveTo(0,0)` + `Clear(All)` +
flush to the alternate screen buffer before issuing
`LeaveAlternateScreen`.

Superseded: that in-alt-screen viewport clear was later REMOVED (see
the "REMOVED Clear(All)" note in
`src/engine/cosmic_dragon_engine/terminal/cleanup.rs` and "No extra
viewport clear on signal exit" above) — an in-alt-screen `\x1b[2J`
can wipe the main screen's scrollback on VTE-based emulators. Signal
exit today is byte-identical to a normal `q` exit:
`LeaveAlternateScreen` alone swaps the alternate buffer out invisibly.

### Manual Test

```bash
# Terminal 1
printf '\033c'
stty sane
pkill -TERM -f cosmostrix || true
pgrep -af cosmostrix || echo "no cosmostrix process"

cosmostrix -mb "seriously matrix rain" \
  --charset hacker --color forest --scene matrix

# Terminal 2
pgrep -af cosmostrix
pkill -TERM -f cosmostrix
sleep 1
pgrep -af cosmostrix || echo "cosmostrix stopped"

# Terminal 1 (after pkill)
echo pkill-term-clean
```

Expected: no rain glyphs left on visible shell output, prompt not
stained, terminal input normal.

v4.8 merge remains blocked until owner-side visual smoke confirms the fix.

## Terminal Lifecycle Matrix

A comprehensive matrix covering all terminal lifecycle paths (normal exit,
SIGINT (deprecated), SIGTERM, SIGHUP, SIGQUIT, SIGTSTP/SIGCONT, SIGKILL, `--reset-terminal`,
Windows Terminal, tmux, ssh, headless, benchmark mode, piped/redirected
stdout, and doctor mode)
is maintained in `docs/TERMINAL_LIFECYCLE_MATRIX.md`. That document is
the authoritative reference for cleanup guarantees across all paths.
This document covers the signal handling implementation details.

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
