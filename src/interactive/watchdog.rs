// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Watchdog thread and global atomic flags for the interactive runtime.
//!
//! Manages the global frame counter (used by benchmarking too), shutdown
//! flags, mouse capture state, and the background watchdog thread that
//! restores the terminal if the main loop gets stuck.

use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::constants::*;

/// Global flag set when mouse capture was successfully enabled.
/// Signal handlers check this to decide whether DisableMouseCapture is needed.
pub(crate) static MOUSE_CAPTURE_ACTIVE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Clear the global `MOUSE_CAPTURE_ACTIVE` flag. Called by `Terminal` when
/// mouse capture is disabled (e.g. on drop) so that signal handlers don't
/// attempt a redundant `DisableMouseCapture` on an already-restored terminal.
pub(crate) fn clear_mouse_capture_flag() {
    MOUSE_CAPTURE_ACTIVE.store(false, Ordering::Release);
}

/// Global frame counter for the watchdog thread (AtomicU64 for lock-free watchdog).
pub(crate) static FRAME_COUNTER: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

/// NIGHT-ultimate-1: adaptive stuck-loop threshold, in seconds.
///
/// The historical fixed 1s threshold had zero margin against the
/// slowest LEGAL frame cadence: `--fps 1` produces a 1.0s frame period
/// (the power manager floors effective fps at 1.0), so one slightly
/// overshot sleep — exactly the condition drain-backoff models — made
/// two consecutive 1s samples read the same FRAME_COUNTER and the
/// watchdog killed a perfectly healthy session.
///
/// The threshold now scales with the user's target fps: at least 3x
/// the longest legitimate inter-frame gap (ceil(3 / fps)), floored at
/// WATCHDOG_INTERVAL_SECS so fast sessions keep the historical 1s
/// detection latency. `--fps 1` → 3s, `--fps 2` → 2s, `--fps >= 3` →
/// 1s. Updated by the power manager whenever the target changes
/// (startup + live reload); pause mode's 250ms cadence stays safely
/// under every threshold value.
pub(crate) static WATCHDOG_STUCK_THRESHOLD_SECS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(WATCHDOG_INTERVAL_SECS);

/// NIGHT-ultimate-1: recompute the stuck-loop threshold from a target
/// fps. Called by `PowerManager::new` + `PowerManager::set_target_fps`
/// so live-reloading `fps` also retunes the watchdog.
pub(crate) fn note_target_fps(fps: f64) {
    let fps = fps.max(1.0);
    let threshold = ((3.0 / fps).ceil() as u64).max(WATCHDOG_INTERVAL_SECS);
    WATCHDOG_STUCK_THRESHOLD_SECS.store(threshold, Ordering::Release);
}

/// Global shutdown flag. Set to `true` when the main loop exits so the
/// watchdog thread can terminate instead of running forever.
pub(super) static SHUTDOWN: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Graceful shutdown request flag. Set by signal handler threads instead of
/// calling `restore_terminal_best_effort()` + `process::exit()` directly.
/// The main loop checks this flag each iteration and exits cleanly, allowing
/// `Terminal::drop()` to restore the terminal without racing on stdout.
/// Signal handler threads simply set this flag and then block until `SHUTDOWN`
/// is observed.  If the main loop is truly stuck (e.g. crossterm 0.29's mio
/// read() spins forever on a dead PTY — EIO/EOF don't break the inner loop),
/// the watchdog (2 s timeout) is the sole fallback that calls
/// `restore_terminal_best_effort()` + `process::exit()`.
pub(crate) static GRACEFUL_SHUTDOWN: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Request graceful shutdown from any thread or module.
///
/// Used by the P3 stdout-fallback path in `Terminal::flush_ansi` to flag
/// that the primary stdout fd is broken and the process should exit via
/// the normal shutdown path rather than crashing on the next write.
/// Visibility is `pub(crate)` so the terminal module
/// (`engine/cosmic_dragon_engine/terminal/mod.rs`) can call it without
/// exposing the flag setter to downstream crates.
#[cfg(unix)]
pub(crate) fn request_graceful_shutdown() {
    GRACEFUL_SHUTDOWN.store(true, Ordering::Release);
}

pub(super) fn spawn_watchdog() {
    let counter = &FRAME_COUNTER as &std::sync::atomic::AtomicU64;
    let shutdown = &SHUTDOWN as &std::sync::atomic::AtomicBool;
    // Track whether the main loop has started advancing the frame counter.
    // We don't start monitoring for "stuck" until at least one frame has
    // been rendered — this avoids false positives during the intro (which
    // can take several seconds before the rain main loop starts).
    let mut armed: bool = false;
    let mut last_counter: u64 = 0;
    // NIGHT-ultimate-1: wall-clock anchor of the last observed frame
    // progress. The stuck check compares against the adaptive
    // WATCHDOG_STUCK_THRESHOLD_SECS instead of assuming one sample
    // interval without progress means "stuck" (false-kills --fps 1).
    let mut last_progress: std::time::Instant = std::time::Instant::now();
    // Capture stdout's terminal status at watchdog spawn time. The
    // dead-PTY probe only fires if stdout WAS a terminal at startup but
    // is NO LONGER one — this avoids false positives when stdout was
    // intentionally redirected from the start (e.g. `cosmostrix > file`
    // for debugging, though this is rare since cosmostrix requires a TTY
    // for interactive mode).
    let stdout_was_terminal = stdout_is_terminal();
    std::thread::spawn(move || {
        loop {
            // Check shutdown flag before each sleep cycle
            if shutdown.load(Ordering::Acquire) {
                return;
            }
            std::thread::sleep(Duration::from_secs(WATCHDOG_INTERVAL_SECS));
            if shutdown.load(Ordering::Acquire) {
                return;
            }

            // ── Cross-platform dead-PTY probe ───────────────────────────
            //
            // Check if stdout is still a terminal. When the user force-closes
            // the terminal, the PTY master disappears and stdout's fd is no
            // longer connected to a tty. This is detectable via
            // `std::io::IsTerminal` on ALL platforms (Unix + Windows),
            // independent of crossterm's event source.
            //
            // This is the FIRST check because it catches the dead-PTY case
            // even when crossterm 0.29's mio source is stuck spinning inside
            // `read()` (EIO/EOF don't break the inner loop on Unix). The
            // frame-counter check below only fires if crossterm returns, but
            // crossterm may never return — so the isatty check is the
            // reliable cross-platform signal.
            //
            // The check runs every WATCHDOG_INTERVAL_SECS (1s). Cost: one
            // isatty syscall per second. Negligible.
            //
            // Platform notes:
            // - Linux: isatty() succeeds when fd is a PTY, fails after force-close
            // - macOS/BSD: same (kqueue-based, same behaviour)
            // - Windows: ConPTY handle becomes invalid after force-close,
            //   IsTerminal returns false
            // - SSH disconnect: sshd closes the PTY master, same signal
            //
            // False-positive guard: only fire if stdout WAS a terminal at
            // watchdog spawn time. If stdout was redirected from the start
            // (rare for interactive mode, but possible), we don't fire —
            // the user intentionally set up that redirection.
            if stdout_was_terminal && !stdout_is_terminal() {
                // stdout is no longer a terminal — terminal was force-closed
                // or SSH disconnected. Exit immediately without waiting for
                // the frame-counter check (which may never fire if crossterm
                // is stuck).
                //
                // NIGHT-termux-hang: the force-exit helper flips stdout AND
                // stderr to O_NONBLOCK before the restore writes — the old
                // inline path blocked on its own stderr/restore writes when
                // the fd was jammed, deadlocking the watchdog that existed
                // to break exactly that class of deadlock.
                crate::terminal::force_exit_terminal_restored(
                    1,
                    "[watchdog] stdout no longer a terminal — restoring and exiting\n",
                );
            }

            let current = counter.load(Ordering::Relaxed);
            // Arm the watchdog once the main loop has rendered at least one
            // frame. Before that, the counter is 0 (intro playing or startup
            // in progress) — a "stuck" reading would be a false positive.
            if !armed {
                if current > 0 {
                    armed = true;
                    last_counter = current;
                    last_progress = std::time::Instant::now();
                }
                continue;
            }
            if current != last_counter {
                // Progress observed — reset the stuck clock.
                last_counter = current;
                last_progress = std::time::Instant::now();
                continue;
            }
            // No progress since the last sample. This alone is NOT proof of
            // a stuck loop: NIGHT-ultimate-1, `--fps 1` has a legal 1.0s
            // frame period (power manager floors effective fps at 1.0), so
            // the kill threshold is adaptive — ceil(3 / target_fps)
            // seconds, min 1s (see WATCHDOG_STUCK_THRESHOLD_SECS). Only a
            // gap that no legitimate cadence can explain fires the exit.
            let threshold_secs = WATCHDOG_STUCK_THRESHOLD_SECS.load(Ordering::Acquire);
            if last_progress.elapsed().as_secs() < threshold_secs {
                continue;
            }
            // Main loop has not advanced the frame counter in
            // `threshold_secs` seconds — far beyond any legal frame period
            // (pause mode renders at 250ms; --fps 1 at 1.0s) — the main
            // loop is definitely stuck.
            //
            // The most common cause is crossterm 0.29's mio source
            // spinning forever inside `read()` on a dead PTY: EIO and EOF
            // don't break the inner loop (only WouldBlock/Interrupted do),
            // so once the user force-closes the terminal, the main thread
            // is trapped inside `crossterm::event::read()` and never
            // returns to check `GRACEFUL_SHUTDOWN`. The watchdog is the
            // only escape — restore the terminal and force-exit.
            //
            // NIGHT-termux-hang: "stuck" also covers the jammed-PTY case
            // (Termux screen lock: the PTY reader stops draining, the
            // frame flush blocks in write()). The old exit path could
            // block on its own restore write into that same full PTY,
            // wedging the watchdog — the owner's unkillable process
            // (`pkill` dead, only `kill -9` worked). The nonblocking
            // force-exit guarantees the process dies here.
            crate::terminal::force_exit_terminal_restored(
                1,
                &format!(
                    "[watchdog] main loop stuck for {threshold_secs}s — restoring terminal and exiting\n"
                ),
            );
        }
    });
}

/// Cross-platform check: is stdout still a terminal?
///
/// Wrapper around `std::io::IsTerminal` that works on Unix, Windows, and
/// all other platforms. Returns `true` when stdout is connected to a TTY
/// (normal interactive use), `false` when stdout has been redirected or
/// the TTY has been destroyed (terminal force-close, SSH disconnect).
///
/// Used by the watchdog thread to detect dead-PTY scenarios that
/// crossterm's event source cannot escape from (notably the mio 0.29
/// inner-loop bug where `read()` spins forever on EIO/EOF).
///
/// # Platform behaviour
///
/// - Linux: `isatty(STDOUT_FILENO)`. Returns 0 (false) after the
///   PTY master is closed.
/// - macOS / BSD: same `isatty()` semantics via kqueue.
/// - Windows: checks if the stdout handle is a console buffer.
///   ConPTY handle becomes invalid after force-close.
/// - Redirected stdout (`cosmostrix > file`): returns false. The
///   watchdog's `stdout_was_terminal` guard suppresses the dead-PTY probe
///   in this case — the probe only fires when stdout WAS a terminal at
///   startup but is no longer one (force-close, SSH disconnect).
///
/// Note: this is intentionally a free function (not a method on
/// `Terminal`) so the watchdog thread can call it without holding a
/// reference to the `Terminal` struct (which lives on the main thread).
/// NIGHT-hunter-6 (owner hunt 2026-09-05): warning text shown at frame
/// zero when interactive mode starts with stdout piped or redirected.
/// Pure ASCII (symbol-only output rule). Teaches the correct tool for
/// each intent instead of letting the user discover the frame dump
/// empirically.
pub(crate) const STDOUT_NOT_TTY_WARNING: &str = "stdout is not a terminal (piped or redirected); interactive rain writes raw ANSI frames to stdout, so the pipe or file receives unbounded frame data until the periodic stdout-health probe exits the run. Use --benchmark for measurement pipelines, or --doctor/--dump-config/--docs for text output. See docs/USAGE_PIPE_REDIRECT.md";

/// NIGHT-hunter-6: fire-and-forget startup warning when stdout is not a
/// TTY. Called at the very top of `run_interactive` — BEFORE the
/// alternate screen is entered and BEFORE
/// `live_config::set_interactive_session_active()` starts buffering
/// runtime warnings to post-exit (AB-10) — so the stderr line reaches
/// the user immediately.
///
/// Why warn instead of refuse: the lifecycle contract
/// (docs/TERMINAL_LIFECYCLE_MATRIX.md section 12) deliberately allows a
/// controlling-terminal session with piped stdout — the rain renders
/// through the pipe (`cosmostrix | less` renders inside the pager), and
/// a broken pipe after the reader quits is recovered via /dev/tty
/// (P3). The gap was pedagogy, not safety: until the P5 stdout-health
/// probe synthesizes the graceful exit after
/// `FD_HEALTH_PROBE_INTERVAL_FRAMES` (600) sample passes -- the
/// constant, not this doc, is the single source of truth for the
/// cadence -- the process burns a full CPU core writing
/// escape-sequence frames with no line breaks into a pipe or file. A
/// warning at frame zero converts that into a taught moment without
/// breaking the documented matrix.
pub(crate) fn warn_if_stdout_not_terminal() {
    if !stdout_is_terminal() {
        crate::output::eprintln_warn_labeled(STDOUT_NOT_TTY_WARNING);
    }
}

#[inline]
fn stdout_is_terminal() -> bool {
    #[cfg(unix)]
    {
        // NIGHT-termux-hang: raw isatty(1), never std::io::stdout() —
        // std's IsTerminal takes the global stdout ReentrantMutex,
        // which a main thread parked in a jammed-PTY write(2) holds
        // forever. The old probe futex-wedged the watchdog on that
        // lock (traced: the watchdog thread sat in futex_wait while
        // the main thread sat in write), so the stuck-loop exit it
        // existed to enforce never fired and only SIGKILL worked.
        // SAFETY: isatty never blocks and fd 1 exists for the whole
        // process lifetime; the return is a plain c_int.
        unsafe { libc::isatty(1) == 1 }
    }
    #[cfg(not(unix))]
    {
        use std::io::IsTerminal;
        std::io::stdout().is_terminal()
    }
}

#[cfg(test)]
mod night_hunter_6_tests {
    use super::*;

    /// NIGHT-hunter-6: the warning must teach both escape hatches
    /// (benchmark for pipelines, text modes for reports) and point at
    /// the fatal-usage catalog doc.
    #[test]
    fn stdout_not_tty_warning_is_actionable() {
        assert!(STDOUT_NOT_TTY_WARNING.contains("--benchmark"));
        assert!(STDOUT_NOT_TTY_WARNING.contains("--dump-config"));
        assert!(STDOUT_NOT_TTY_WARNING.contains("--doctor"));
        assert!(STDOUT_NOT_TTY_WARNING.contains("docs/USAGE_PIPE_REDIRECT.md"));
        // Symbol-only output rule: pure ASCII in anything the binary
        // prints.
        assert!(STDOUT_NOT_TTY_WARNING.is_ascii());
    }

    /// NIGHT-ultimate-1: the stuck-loop threshold must scale with the
    /// target fps so the slowest LEGAL cadence (--fps 1 → 1.0s frame
    /// period, floored by the power manager) can never trip the 1s
    /// sampler: ceil(3/fps) seconds, minimum 1s.
    #[test]
    fn stuck_threshold_scales_with_target_fps() {
        // Fast sessions keep the historical 1s detection latency.
        note_target_fps(60.0);
        assert_eq!(WATCHDOG_STUCK_THRESHOLD_SECS.load(Ordering::Acquire), 1);
        note_target_fps(3.0);
        assert_eq!(WATCHDOG_STUCK_THRESHOLD_SECS.load(Ordering::Acquire), 1);
        note_target_fps(240.0);
        assert_eq!(WATCHDOG_STUCK_THRESHOLD_SECS.load(Ordering::Acquire), 1);
        // The --fps 1 corner: 3s margin over the 1.0s legal period.
        note_target_fps(1.0);
        assert_eq!(WATCHDOG_STUCK_THRESHOLD_SECS.load(Ordering::Acquire), 3);
        note_target_fps(2.0);
        assert_eq!(WATCHDOG_STUCK_THRESHOLD_SECS.load(Ordering::Acquire), 2);
        note_target_fps(1.5);
        assert_eq!(WATCHDOG_STUCK_THRESHOLD_SECS.load(Ordering::Acquire), 2);
        // Degenerate inputs clamp to the 1.0 floor exactly like
        // PowerManager::set_target_fps (fps.max(1.0)).
        note_target_fps(0.0);
        assert_eq!(WATCHDOG_STUCK_THRESHOLD_SECS.load(Ordering::Acquire), 3);
        note_target_fps(f64::NAN);
        assert_eq!(WATCHDOG_STUCK_THRESHOLD_SECS.load(Ordering::Acquire), 3);
        // Restore the default for any test that runs after this one.
        note_target_fps(60.0);
    }
}
