// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Terminal restore + reset + blank cell helpers — extracted from
//! `terminal/mod.rs` to keep that file under the 800-LOC hard cap
//! (see `src/RULES_LOC.md`).
//!
//! Owns:
//! - `restore_terminal_best_effort()`: graceful terminal restore
//!   (disable mouse capture, focus change, bracketed paste, reset
//!   attributes + color). Called on normal exit + panic hook.
//! - `reset_terminal_emergency()`: 5-layer last-resort reset for
//!   `--reset-terminal` (ANSI restore + ANSI reset + crossterm +
//!   stty sane + reset + tput).
//! - `blank_cell()`: empty Cell with optional bg.
//! - `TERMINAL_RESTORE_SEQUENCE` + `TERMINAL_RESET_SEQUENCE` constants.
//!
//! Re-exported from `terminal/mod.rs` via `pub(crate) use` so all
//! existing `crate::terminal::restore_terminal_best_effort()` +
//! `crate::terminal::reset_terminal_emergency()` + `crate::terminal::
//! blank_cell()` call sites resolve unchanged.

#[cfg(unix)]
use std::io::{IsTerminal, stdin};
use std::io::{Write, stdout};
#[cfg(unix)]
use std::process::Command;

use crossterm::ExecutableCommand as _;
use crossterm::cursor;
use crossterm::event;
use crossterm::style::{Attribute, Color, ResetColor, SetAttribute};
use crossterm::terminal as crossterm_terminal;

use crate::cell::Cell;

#[cold]
pub(crate) fn restore_terminal_best_effort() {
    let mut out = stdout();
    let _ = out.execute(event::DisableMouseCapture);
    let _ = out.execute(event::DisableFocusChange);
    // night-frontier-Z5a: no crossterm DisableBracketedPaste command here
    // - bracketed paste is compiled out (Cargo.toml) and never enabled.
    // The raw sequence below still carries the ESC[?2004l disable as a
    // baseline reset for paste mode a previous process may have armed.
    //
    // night-netrunner-Z2 (the dumb-terminal leak): the raw sequence
    // carries ESC[?1049l, but a `dumb` terminal has no alternate
    // screen at all — the pty battery's term-dumb leg forbids the
    // byte, and cleanup_terminal() already gates its own leave on
    // the same capability probe. This restore path used to emit the
    // sequence unconditionally: on a clean exit the fork-guard child
    // (spawn_kill9_terminal_guard) can still see a still-broken
    // termios snapshot in its PDEATHSIG race window and fire this
    // function AFTER the parent's correct dumb-path cleanup —
    // appending the forbidden leave byte to an already-clean stream
    // (measured: 1 stray 1049l per TERM=dumb run on the pro-musl
    // shape; A/B with COSMOSTRIX_NO_FORK_GUARD=1 zero). Split the
    // sequence at the leave byte: the pre-leave head (mouse, paste,
    // focus, kitty pop, sync end) and the post-leave tail (scroll
    // region, charset, wrap, cursor show) always run; the 1049l
    // slice rides only when TERM reports alt-screen capability —
    // the same decision cleanup_terminal() makes.
    let term = std::env::var("TERM").unwrap_or_default();
    let has_alt = !term.eq_ignore_ascii_case("dumb") && !term.is_empty();
    if has_alt {
        let _ = out.write_all(TERMINAL_RESTORE_SEQUENCE.as_bytes());
    } else {
        let _ = out.write_all(TERMINAL_RESTORE_SEQUENCE_NO_ALT.as_bytes());
    }
    let _ = out.execute(SetAttribute(Attribute::Reset));
    let _ = out.execute(ResetColor);
    let _ = out.execute(cursor::Show);
    let _ = out.execute(crossterm_terminal::EnableLineWrap);
    // Only leave alternate screen if the terminal supports it.
    // The Linux virtual console (TERM=linux) DOES support the alt screen
    // buffer (\x1b[?1049l via vt.c, kernel 2.6.x+) — see `termdetect/mod.rs`
    // for the full history. Only `dumb` terminals and an unset TERM
    // lack alt screen support. TERMINAL_RESTORE_SEQUENCE already includes
    // \x1b[?1049l, so crossterm's LeaveAlternateScreen is redundant in
    // most cases, but crossterm may do additional internal state cleanup.
    if has_alt {
        let _ = out.execute(crossterm_terminal::LeaveAlternateScreen);
    }
    let _ = crossterm_terminal::disable_raw_mode();
    let _ = out.flush();
}

/// NIGHT-termux-hang (owner report, Termux screen lock): the
/// deadlock-proof force exit — raw fds, no std locks, no blocking
/// writes, unconditional exit.
///
/// The hang's anatomy (traced via /proc task syscalls on a
/// never-drained PTY, the Termux screen-lock reproduction): when
/// Android locks the screen, Termux stops reading its PTY master;
/// the slave buffer fills and the main thread parks inside
/// write(2) — WHILE HOLDING the `std::io::stdout()` ReentrantMutex
/// (std takes it per write syscall). Every thread that then touches
/// std::io::stdout() — the watchdog's is_terminal() probe, the
/// SIGTERM thread's 3 s-grace force exit, the restore writes —
/// futex-wedges on that lock, so nothing ever enforces the exit:
/// screen frozen, no shortcut answered, `pkill -f cosmostrix`
/// (SIGTERM) a no-op, only `kill -9` worked.
///
/// This path therefore never touches std::io::stdout()/stderr():
/// 1. O_NONBLOCK is flipped on fds 1 and 2 (fcntl — lock-free).
/// 2. `disable_raw_mode` runs FIRST — a termios ioctl, not a write;
///    it always completes, and it is the one restore step the
///    user's shell cannot live without after cosmostrix dies.
/// 3. The restore escapes go straight to fd 1 via raw write()
///    (EAGAIN drops them — a dropped escape is cosmetic; a blocked
///    exit thread is the hang). The diagnostic note goes to fd 2.
/// 4. `process::exit` is unconditional.
///
/// Windows: ConPTY has no paused-reader semantics; the body
/// degrades to the previous restore + exit behavior.
#[cold]
pub(crate) fn force_exit_terminal_restored(code: i32, note: &str) -> ! {
    #[cfg(unix)]
    {
        let _ = crate::terminal_tty::set_fd_nonblocking(1);
        let _ = crate::terminal_tty::set_fd_nonblocking(2);
        let _ = crossterm_terminal::disable_raw_mode();
        // Raw-fd writes only: std::io::stdout()'s ReentrantMutex is
        // held by the main thread's blocked write — touching it here
        // would trade the exit for a futex wait.
        crate::terminal_tty::write_fd_best_effort(1, TERMINAL_RESTORE_SEQUENCE.as_bytes());
        crate::terminal_tty::write_fd_best_effort(2, note.as_bytes());
        std::process::exit(code);
    }
    #[cfg(not(unix))]
    {
        restore_terminal_best_effort();
        use std::io::Write;
        let _ = std::io::stderr().write_fmt(format_args!("{note}"));
        let _ = std::io::stderr().flush();
        std::process::exit(code);
    }
}

/// NIGHT-termux-hang: the raw-fd, lock-free, non-exiting restore.
///
/// For paths that must SURVIVE the restore (unlike
/// `force_exit_terminal_restored`, which exits): the SIGTSTP suspend
/// handler has to reach `raise(SIGSTOP)` even when the PTY is jammed
/// and the main thread holds the std stdout lock inside a blocked
/// write — so this restore never touches std::io::stdout(). Raw mode
/// is restored via the termios ioctl; the escape bytes go to fd 1
/// under a temporary O_NONBLOCK (dropped on EAGAIN — safe by design:
/// the SIGCONT resume path re-initializes the terminal (TermReinit)
/// and repaints the full frame); the original flags are put back so
/// the post-resume render loop keeps its normal blocking semantics.
#[cfg(unix)]
pub(crate) fn restore_terminal_best_effort_nonblocking() {
    let prev = crate::terminal_tty::set_fd_nonblocking(1);
    let _ = crossterm_terminal::disable_raw_mode();
    crate::terminal_tty::write_fd_best_effort(1, TERMINAL_RESTORE_SEQUENCE.as_bytes());
    crate::terminal_tty::restore_fd_flags(1, prev);
}

/// Best-effort terminal restore sequence.
///
/// Disables all optional terminal modes that cosmostrix may have enabled:
/// - Mouse reporting (1000, 1002, 1003, 1006, 1015)
/// - Bracketed paste (2004) — baseline reset only: cosmostrix no longer
///   enables bracketed paste itself (night-frontier-Z5a, compiled-out
///   crossterm feature), but the sequence still disarms the mode in case
///   an earlier process (shell, multiplexer) left it enabled
/// - Focus events (1004)
/// - Kitty keyboard protocol (`\x1b[<1u` — pop DISAMBIGUATE_ESCAPE_CODES)
///   Added v50: panic recovery must pop kitty keyboard flags, otherwise the
///   user's shell receives CSI-u sequences for every keypress (arrow keys,
///   Home/End, etc. break) until they reset their terminal. The pop is a
///   no-op on terminals that never had a push (kitty protocol is a stack —
///   popping an empty stack is well-defined as a no-op on compliant
///   terminals; on non-compliant terminals the bytes are inert control
///   sequences that get discarded).
/// - Alternate screen (1049)
/// - Synchronized output (2026) — added v15, prevents stuck sync mode
/// - Cursor hide (25 → show)
/// - SGR reset (0m)
///
/// Also resets:
/// - Scroll region to full screen (`\x1b[r`) — in case cosmostrix set one
/// - Character set to US ASCII (`\x1b(B`) — in case cosmostrix changed it
/// - Auto-wrap enabled (`\x1b[?7h`) — in case it was disabled
///
/// Does NOT clear screen or scrollback — that's the destructive
/// TERMINAL_RESET_SEQUENCE used only by --reset-terminal.
pub(crate) const TERMINAL_RESTORE_SEQUENCE: &str = "\x1b[0m\
     \x1b[?2026l\
     \x1b[<1u\
     \x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?1006l\x1b[?1015l\
     \x1b[?2004l\
     \x1b[?1004l\
     \x1b[?1049l\
     \x1b[r\
     \x1b(B\
     \x1b[?7h\
     \x1b[?25h\
     \x1b[0m";

/// The no-alt-screen variant of [`TERMINAL_RESTORE_SEQUENCE`] — every
/// byte of it minus the `\x1b[?1049l` leave (night-netrunner-Z2, the
/// dumb-terminal leak). A `dumb` terminal has no alternate screen at
/// all: the leave byte is not a restore there, it is forbidden noise
/// (the pty battery's term-dumb leg fails on it). Kept as a sibling
/// constant so the two sequences stay byte-reviewable against each
/// other: same head, same tail, the alt-screen slice alone removed.
pub(crate) const TERMINAL_RESTORE_SEQUENCE_NO_ALT: &str = "\x1b[0m\
     \x1b[?2026l\
     \x1b[<1u\
     \x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?1006l\x1b[?1015l\
     \x1b[?2004l\
     \x1b[?1004l\
     \x1b[r\
     \x1b(B\
     \x1b[?7h\
     \x1b[?25h\
     \x1b[0m";

/// Destructive terminal reset sequence (used by --reset-terminal).
///
/// Includes everything in TERMINAL_RESTORE_SEQUENCE plus:
/// - Cursor home (`\x1b[H`)
/// - Clear screen (`\x1b[2J`)
/// - Clear scrollback (`\x1b[3J`)
/// - Cursor home again (after clear)
///
/// This is the "last resort" — it wipes the visible screen AND the
/// scrollback buffer. Use only when the terminal is in a broken state
/// (e.g., after SIGKILL left cosmostrix's alternate screen + raw mode
/// active and the user can't see their shell prompt).
pub(crate) const TERMINAL_RESET_SEQUENCE: &str = "\x1b[0m\
     \x1b[?2026l\
     \x1b[<1u\
     \x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?1006l\x1b[?1015l\
     \x1b[?2004l\
     \x1b[?1004l\
     \x1b[?1049l\
     \x1b[r\
     \x1b(B\
     \x1b[?7h\
     \x1b[?25h\
     \x1b[H\x1b[2J\x1b[3J\x1b[H\
     \x1b[0m";

/// Emergency terminal reset — the "last resort" for broken terminals.
///
/// Called by `--reset-terminal`. This is the most aggressive recovery
/// path, used when cosmostrix (or any terminal app) was killed with
/// SIGKILL and left the terminal in a broken state:
/// - Alternate screen still active (rain visible, shell hidden)
/// - Raw mode still on (no echo, can't type commands)
/// - Mouse reporting still on (clicks do weird things)
/// - Cursor hidden
/// - Synchronized output stuck (terminal buffers output)
///
/// Recovery sequence (defense-in-depth, 5 layers):
///
/// 1. ANSI restore sequence — disables all optional modes
/// 2. ANSI reset sequence — clears screen + scrollback + cursor home
/// 3. crossterm commands — LeaveAlternateScreen, Clear, Show cursor
/// 4. stty sane — restores terminal line discipline (raw mode off)
/// 5. reset — external utility that does a full terminal reset
///    (clears screen, resets modes, restores tabs, etc.)
///
/// Each layer is best-effort — failures are silently ignored because
/// the terminal may be in a state where some operations don't work.
/// The goal is maximum recovery probability, not perfection.
pub(crate) fn reset_terminal_emergency() {
    // Layer 1: ANSI restore sequence (disable all optional modes)
    restore_terminal_best_effort();

    let mut out = stdout();

    // Layer 2: ANSI reset sequence (clear screen + scrollback)
    let _ = out.write_all(TERMINAL_RESET_SEQUENCE.as_bytes());
    let _ = out.flush();

    // Layer 3: crossterm commands (redundant with ANSI but belt-and-suspenders)
    let _ = out.execute(SetAttribute(Attribute::Reset));
    let _ = out.execute(ResetColor);
    let _ = out.execute(cursor::Show);
    let _ = out.execute(crossterm_terminal::LeaveAlternateScreen);
    let _ = out.execute(cursor::MoveTo(0, 0));
    let _ = out.execute(crossterm_terminal::Clear(
        crossterm_terminal::ClearType::All,
    ));
    let _ = out.execute(crossterm_terminal::Clear(
        crossterm_terminal::ClearType::Purge,
    ));
    let _ = out.execute(cursor::MoveTo(0, 0));
    let _ = out.execute(crossterm_terminal::EnableLineWrap);
    let _ = out.flush();

    // Layer 4+5: external utilities (Unix only)
    #[cfg(unix)]
    {
        if stdin().is_terminal() || stdout().is_terminal() {
            // stty sane: restores terminal line discipline (raw mode off,
            // echo on, canonical mode on, etc.). This is critical after
            // SIGKILL because raw mode persists in the kernel's termios
            // state — ANSI escapes alone cannot fix it.
            let _ = Command::new("stty").arg("sane").status();

            // reset: full external terminal reset utility. Clears screen,
            // resets modes, restores tab stops, sends terminal init string.
            // May not exist on all systems (embedded, minimal containers)
            // — failure is silently ignored.
            let _ = Command::new("reset").status();

            // tput reset: alternative if 'reset' not available. Uses
            // terminfo database to send the appropriate reset sequences.
            // Some systems have tput but not reset.
            let _ = Command::new("tput").arg("reset").status();
        }
    }
}

/// The canonical blank constructor is [`Cell::blank_with_bg`] in the
/// types layer; this wrapper keeps the terminal-module call sites (and
/// the `crate::terminal::blank_cell` re-export) path-stable.
#[must_use]
pub(crate) fn blank_cell(bg: Option<Color>) -> Cell {
    Cell::blank_with_bg(bg)
}
