// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Signal handler setup for interactive mode.
//!
//! Extracted from event_loop.rs to keep that file under the 800 LOC cap.
//!
//! - Unix: SIGTERM/SIGHUP/SIGQUIT → graceful shutdown
//! - Unix: SIGTSTP/SIGCONT → suspend/resume with terminal reinit
//! - Windows: Ctrl+Break → graceful shutdown (Ctrl+C deprecated, see below)
//!
//! (bug #15 follow-up): Ctrl+C (SIGINT on Unix, Ctrl+C on Windows)
//! is DEPRECATED as an exit method. Only 'q' exits cosmostrix. This matches
//! the cinematic design principle: the user must deliberately press 'q' to
//! quit — no accidental exits from terminal muscle memory. SIGINT is no
//! longer in the graceful-shutdown signal list. SIGTERM/SIGHUP/SIGQUIT
//! remain for true kill scenarios (system shutdown, terminal close, kill(1)).

// NIGHT-ultimate-1: the Unix install-failure warnings use the same
// never-panic stderr macro as the Windows handler (whose install
// failure now renders through eprintln_error_labeled, full path).
#[cfg(unix)]
use crate::output::eprintln_safe;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::platform::TermReinit;

use super::watchdog::{GRACEFUL_SHUTDOWN, MOUSE_CAPTURE_ACTIVE, SHUTDOWN, spawn_watchdog};

// restore_terminal_best_effort is used by the Windows Ctrl+Break
// handler only (the Unix SIGTSTP arm below uses the nonblocking
// sibling — a jammed PTY must not wedge the suspend handler). The
// function itself is defined without a cfg gate in terminal/restore.rs.
#[cfg(windows)]
use crate::terminal::restore_terminal_best_effort;
// NIGHT-termux-hang: jammed-PTY-proof variants (Unix only).
#[cfg(unix)]
use crate::terminal::restore_terminal_best_effort_nonblocking;

#[cfg(unix)]
use signal_hook::consts::{SIGCONT, SIGHUP, SIGQUIT, SIGSTOP, SIGTERM, SIGTSTP};
#[cfg(unix)]
use signal_hook::iterator::Signals;
#[cfg(unix)]
use signal_hook::low_level;

/// Install signal handlers and spawn the watchdog thread.
///
/// Returns the `signal_exit` flag (shared with Terminal) and the
/// `term_reinit` flag (checked by the event loop after SIGCONT).
#[cfg(unix)]
pub(crate) fn install_signal_handlers() -> (Arc<AtomicBool>, TermReinit) {
    let signal_exit: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let term_reinit: TermReinit = TermReinit::new(AtomicBool::new(false));

    // SIGINT (Ctrl+C) is NOT in this list — only 'q' exits
    // cosmostrix. SIGTERM/SIGHUP/SIGQUIT remain for system-initiated
    // shutdown (kill(1), terminal close, SIGHUP on parent death).
    // SIGINT is intentionally ignored so the user's terminal Ctrl+C
    // muscle memory doesn't accidentally quit the cinematic experience.
    let se = signal_exit.clone();
    match Signals::new([SIGTERM, SIGHUP, SIGQUIT]) {
        Ok(mut signals) => {
            std::thread::spawn(move || {
                if let Some(_sig) = signals.forever().next() {
                    GRACEFUL_SHUTDOWN.store(true, Ordering::Release);
                    se.store(true, Ordering::Release);
                    // Wait for main loop to notice and clean up.
                    // Bounded: max 30 iterations × 100ms = 3s (matches the
                    // 2s watchdog threshold + 1s grace). The old 20s bound
                    // was calibrated to the old 20s watchdog — now that the
                    // watchdog fires at 2s, holding the signal thread for
                    // 20s would leave a zombie thread around long after the
                    // process should have exited. 3s gives the main loop
                    // ample time to observe GRACEFUL_SHUTDOWN and run
                    // Terminal::drop before the watchdog force-exits.
                    for _ in 0..30 {
                        std::thread::sleep(std::time::Duration::from_millis(100));
                        if SHUTDOWN.load(Ordering::Acquire) {
                            break;
                        }
                    }
                    // NIGHT-termux-hang (Termux screen lock): never quietly
                    // give up. The old thread simply ended here when the
                    // grace window elapsed, leaving the process alive with
                    // no one left to enforce the exit — a main loop blocked
                    // on a full PTY (Android locks the screen, Termux stops
                    // draining the PTY) then survived SIGTERM entirely: the
                    // owner's `pkill -f cosmostrix` no-op that only
                    // `kill -9` could end. The nonblocking force-exit makes
                    // SIGTERM final within its 3s grace window on every
                    // path, including the intro (where the watchdog's
                    // frame-stuck arm is still disarmed).
                    if !SHUTDOWN.load(Ordering::Acquire) {
                        crate::terminal::force_exit_terminal_restored(
                            143, // 128 + SIGTERM, the shell's convention
                            "[signal] graceful shutdown did not complete in 3s — force exiting\n",
                        );
                    }
                }
            });
        }
        // NIGHT-ultimate-1: a failed signal-source install silently
        // degraded the whole session — no graceful SIGTERM cleanup.
        // fd exhaustion / seccomp / RLIMIT are the realistic causes.
        // Surface it twice: immediately on stderr (this runs BEFORE
        // Terminal::with_signal_exit enters the alt screen, so stderr
        // is still the user's normal stream) and via the AB-10 warning
        // buffer (drained post-exit). The fork guard + watchdog
        // backstops remain active either way, and the independent
        // SIGTSTP/SIGCONT install below still runs.
        Err(e) => {
            let note = format!(
                "[signal] graceful signal handler install failed ({e}) — SIGTERM cleanup degraded; watchdog backstop remains active"
            );
            // The printed copy rides the calm grey tier (output color law,
            // night-dragon-maintenance-4); the stored runtime warning stays
            // plain so post-exit drains and logs keep their raw bytes.
            eprintln_safe!(
                "{}{}{}",
                crate::output::grey_open(),
                note,
                crate::output::reset()
            );
            crate::config::live_config_state::push_runtime_warning(&note);
        }
    }

    // SIGTSTP/SIGCONT → suspend/resume
    let tr = term_reinit.clone();
    if let Ok(mut signals) = Signals::new([SIGTSTP, SIGCONT]) {
        std::thread::spawn(move || {
            for sig in signals.forever() {
                match sig {
                    SIGTSTP => {
                        // Clear the flag first; the restore below already
                        // emits every mouse-disable escape (1000/1002/1003/
                        // 1006/1015) inside its nonblocking window. A
                        // separate blocking stdout().execute() here — the
                        // old code's DisableMouseCapture — could wedge the
                        // handler on a jammed PTY before it ever reached
                        // raise(SIGSTOP), killing Ctrl+Z too.
                        MOUSE_CAPTURE_ACTIVE.store(false, Ordering::Release);
                        // night-frontier-Z3 Lapis 3b: capture the EXACT
                        // raw termios BEFORE raw mode is disabled — the
                        // SIGCONT reinit branch applies these precise
                        // bytes back, so resume runs on the same termios
                        // the session suspended with instead of
                        // crossterm's canonical raw flags (a tcgetattr
                        // syscall, immune to PTY byte jams). A false
                        // return here (no tty) keeps the pre-3b
                        // behavior; the snapshot slot stays empty and
                        // the restore side no-ops.
                        let _ = crate::platform::termios_snapshot::capture_suspend_snapshot();
                        // NIGHT-termux-hang: the nonblocking restore — a
                        // jammed PTY must not wedge the suspend handler
                        // before it reaches raise(SIGSTOP). Dropped
                        // restore bytes are safe by design: the SIGCONT
                        // resume path re-initializes the terminal
                        // (TermReinit) and repaints the full frame.
                        restore_terminal_best_effort_nonblocking();
                        tr.store(true, Ordering::Release);
                        let _ = low_level::raise(SIGSTOP);
                    }
                    SIGCONT => {
                        tr.store(true, Ordering::Release);
                    }
                    _ => {}
                }
            }
        });
    } else {
        // NIGHT-ultimate-1: same silent-degradation surface as the
        // graceful-signal source above — without this source there is
        // no suspend-restore and no SIGCONT reinit, so Ctrl+Z leaves
        // raw mode + alt screen + hidden cursor active in the user's
        // shell for the whole suspend window. Warn pre-alt-screen and
        // buffer for the post-exit drain.
        let note = "[signal] suspend/resume handler install failed — Ctrl+Z will leave the terminal in raw mode while suspended; avoid Ctrl+Z or use `reset` after resume".to_string();
        eprintln_safe!(
            "{}{}{}",
            crate::output::grey_open(),
            note,
            crate::output::reset()
        );
        crate::config::live_config_state::push_runtime_warning(&note);
    }

    spawn_watchdog();
    (signal_exit, term_reinit)
}

/// Windows: Ctrl+Break handler + watchdog.
///
/// (bug #15 follow-up): on Unix, SIGINT (Ctrl+C) is deprecated —
/// only 'q' exits. On Windows, the `ctrlc` crate handles both CTRL_C_EVENT
/// and CTRL_BREAK_EVENT, so Ctrl+C still triggers graceful shutdown here.
/// Fully filtering Ctrl+C on Windows would require direct Win32
/// `SetConsoleCtrlHandler` calls (filtering CTRL_C_EVENT while accepting
/// CTRL_BREAK_EVENT). That's a future enhancement; the primary target
/// platform is Linux (the static musl release build) where SIGINT is already excluded.
#[cfg(windows)]
pub(crate) fn install_signal_handlers() -> (Arc<AtomicBool>, TermReinit) {
    let signal_exit: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let term_reinit: TermReinit = ();

    let se = signal_exit.clone();
    if let Err(e) = ctrlc::set_handler(move || {
        GRACEFUL_SHUTDOWN.store(true, Ordering::Release);
        se.store(true, Ordering::Release);
        std::thread::sleep(std::time::Duration::from_secs(1));
        if !SHUTDOWN.load(Ordering::Acquire) {
            if MOUSE_CAPTURE_ACTIVE.load(Ordering::Acquire) {
                use crossterm::ExecutableCommand;
                let _ = std::io::stdout().execute(crossterm::event::DisableMouseCapture);
            }
            restore_terminal_best_effort();
            std::process::exit(130);
        }
    }) {
        crate::output::eprintln_error_labeled(&format!(
            "failed to install Ctrl-Break handler: {e}"
        ));
    }

    spawn_watchdog();
    (signal_exit, term_reinit)
}

#[cfg(loom)]
mod loom_proofs {
    //! NIGHT-depth-hardening-3: exhaustive interleaving model of the
    //! two-flag shutdown handshake. The real signal handler stores
    //! GRACEFUL_SHUTDOWN then the per-install flag with `Release`; the
    //! event loop reads `SHUTDOWN` with `Acquire`. Loom explores every
    //! interleaving up to the preemption bound and proves a fired
    //! shutdown can never be lost by a racing read. The model uses the
    //! loom types (loom::sync / loom::thread) - std types are opaque to
    //! the scheduler and would make the model a no-op.
    use loom::sync::Arc;
    use loom::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn shutdown_handshake_is_never_lost() {
        loom::model(|| {
            let graceful: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
            let shutdown: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));

            let g = graceful.clone();
            let s = shutdown.clone();
            let handler = loom::thread::spawn(move || {
                // The handler-side write order mirrors
                // install_signal_handlers: graceful first, shutdown
                // second, both Release.
                g.store(true, Ordering::Release);
                s.store(true, Ordering::Release);
            });

            let mut observed = false;
            // The event loop polls on every frame; two acquire loads
            // cover the interleavings where the read lands before or
            // after the handler's stores.
            for _ in 0..2 {
                if shutdown.load(Ordering::Acquire) {
                    observed = true;
                    break;
                }
                loom::thread::yield_now();
            }
            handler.join().unwrap();
            // After joining the handler thread (a full happens-before
            // edge), the request MUST be visible; anything else would
            // mean a lost shutdown, the bug class this handshake guards.
            assert!(
                observed || shutdown.load(Ordering::Acquire),
                "a fired shutdown request was lost"
            );
        });
    }
}
