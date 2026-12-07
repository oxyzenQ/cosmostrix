// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Terminal ANSI flush + write recovery — extracted from `terminal/mod.rs`
//! to keep that file under the 800-LOC hard cap (see `src/RULES_LOC.md`).
//!
//! Owns the I/O recovery methods on `Terminal`:
//! - `flush_ansi()`: write the pending ANSI buffer to stdout, optionally
//!   wrapped in BSU/ESU sync markers for tear-free rendering.
//! - `emit_ris_reset()`: emit RIS (reset to initial state) escape sequence.
//! - `write_with_recovery()`: write with P3 broken-pipe recovery.
//! - `recover_to_tty()`: recover a broken stdout by routing through
//!   `/dev/tty` (Unix) or propagate the error (non-Unix).

// Bring the tty fallback helpers into scope so recover_to_tty can call
// them by bare name (matching the original in mod.rs). The crate-level
// re-exports (crate::terminal::is_terminal_gone etc) stay in mod.rs.
#[cfg(unix)]
use crate::terminal_tty::{is_recoverable_io_error, open_tty_fallback};

// Imports shared with terminal/mod.rs (kept in sync). These are the same
// paths the original methods used when they lived inline in mod.rs.
use std::io::Result;
use std::io::Write as _;

use crate::tier2::{should_backpressure, should_ris_reset};

// Re-exported from terminal/restore.rs so recover_to_tty can call it.
// Unix-only: the caller (recover_to_tty's Unix branch) is cfg(unix), so
// the import must match or Windows builds flag it as unused (-D warnings).
#[cfg(unix)]
use super::restore::restore_terminal_best_effort;

impl super::Terminal {
    /// Flush the ANSI buffer to stdout via a single write_all call.
    /// When synchronized output is supported, wraps the frame in
    /// `ESC[?2026h` / `ESC[?2026l` markers for tear-free rendering.
    ///
    /// Also accumulates `ansi_buf.len()` into `total_ansi_bytes` and
    /// increments `flush_count` for `--perf-stats` reporting. The sync
    /// wrapper bytes (SYNC_START 8 + SYNC_END 8 = 16 bytes per frame;
    /// the syscall-floor ledger pins that number byte-exactly against
    /// the kernel trace) are NOT counted — only the actual frame
    /// content.
    ///
    /// P3 optimization: when sync_output is enabled, combine the 3
    /// write_all calls (SYNC_START + ansi_buf + SYNC_END) into a single
    /// write_all via a combined buffer. This reduces syscalls from 3 to 1
    /// per frame. At 60 FPS, saves 120 syscalls/second (3→1 × 60).
    /// Each syscall is ~1µs, so saves ~120µs/second of syscall overhead.
    ///
    /// The combined buffer is reused across frames (self.combined_flush_buf)
    /// to avoid per-frame allocation. It grows as needed but never shrinks.
    #[inline]
    pub(super) fn flush_ansi(&mut self) -> Result<()> {
        if self.ansi_buf.is_empty() {
            return Ok(());
        }
        // Accumulate encoding stats BEFORE clearing the buffer.
        // Only count frame content, not sync wrappers.
        let frame_bytes = self.ansi_buf.len() as u64;
        self.total_ansi_bytes += frame_bytes;
        self.flush_count += 1;
        // night-frontier-Z3 Lapis 3c: the last drawn frame's byte volume,
        // read by the power system for the reader-aware backoff. Written
        // before the empty-buffer early return can matter — this line
        // only runs on non-empty buffers (a flush with content), which
        // is exactly the frame the model should see.
        self.last_frame_bytes = frame_bytes;

        // Tier 2 -- RIS reset (xterm.js hosts only).
        //
        // Check BEFORE backpressure: a RIS emission is itself ~20 bytes
        // (RIS + re-enter-alternate-screen + cursor hide + SGR mouse
        // mode), negligible vs the threshold, so even if we are about
        // to suppress this flush for backpressure, the RIS still fires
        // and resets xterm.js's buffer.
        if self.term_caps.xtermjs_host {
            let cumulative = self.bytes_since_ris + frame_bytes;
            if should_ris_reset(cumulative, self.bytes_since_ris) {
                self.emit_ris_reset()?;
                // bytes_since_ris was reset inside emit_ris_reset; the
                // upcoming flush's frame_bytes will be added below.
            }
        }

        // Tier 2 -- byte-budget backpressure (xterm.js hosts only).
        // If the rolling window exceeds the budget, suppress this flush.
        // Rain state still advances (event loop calls cloud.rain_at()
        // BEFORE term.draw()), so the user sees a brief stutter. The 0
        // byte count is pushed into the window so the budget recovers
        // as old frames age out, and the shadow-honesty arm below makes
        // the next draw re-emit the full frame once it does.
        if self.term_caps.xtermjs_host {
            let window_sum = self.byte_window.sum();
            if should_backpressure(window_sum, self.bytes_since_ris) {
                self.backpressure_skips += 1;
                self.byte_window.push(0);
                // signal backpressure so the event loop injects
                // a synthetic write_overshoot (otherwise suppression
                // masks itself: no write → stale latency → no
                // perf_pressure → self-healer never fires).
                self.last_flush_suppressed = true;
                self.ansi_buf.clear();
                // NIGHT-hunter-34 (shadow honesty, sibling fix): the
                // callers updated the LastFrame shadow BEFORE flushing,
                // so dropping these bytes desyncs the shadow from the
                // physical screen — every cell this frame changed is
                // now believed-written but was never emitted, and the
                // HUNT-27 cell-skip would refuse to re-emit it. The
                // pre-34 comment ("a brief stutter rather than a
                // permanent desync") was wrong: it IS a permanent
                // desync of exactly those cells. Arm the unknown flag
                // so the next draw re-emits the full current frame
                // once the byte budget recovers.
                if let Some(last) = self.last.as_mut() {
                    last.force_full_emit = true;
                }
                return Ok(());
            }
        }

        // Extract ansi_buf so write_with_recovery can borrow `*self`
        // mutably for the recovery path. The Vec's allocation is preserved
        // across take + restore -- zero per-frame alloc cost.
        let mut ansi_buf = std::mem::take(&mut self.ansi_buf);

        let write_result = if self.term_caps.sync_output {
            // P3: combine SYNC_START + ansi_buf + SYNC_END into one write.
            // Reuse the combined buffer to avoid per-frame allocation.
            let mut combined = std::mem::take(&mut self.combined_flush_buf);
            combined.clear();
            combined.extend_from_slice(crate::termdetect::SYNC_START);
            combined.extend_from_slice(&ansi_buf);
            combined.extend_from_slice(crate::termdetect::SYNC_END);
            let r = self.write_with_recovery(&combined);
            // Restore the combined buffer for reuse next frame.
            self.combined_flush_buf = combined;
            r
        } else {
            self.write_with_recovery(&ansi_buf)
        };

        match write_result {
            Ok(()) => {
                // Success: clear ansi_buf (preserves allocation for reuse).
                ansi_buf.clear();
                self.ansi_buf = ansi_buf;
                // Tier 2: record this frame's byte contribution.
                if self.term_caps.xtermjs_host {
                    self.byte_window.push(frame_bytes);
                    self.bytes_since_ris += frame_bytes;
                }
                // clear backpressure flag (this flush went through).
                self.last_flush_suppressed = false;
                Ok(())
            }
            Err(e) => {
                // NIGHT-dragon-lts-1 (shadow honesty, sibling fix): the
                // draw paths mutate the LastFrame shadow BEFORE this
                // flush, so a failed write leaves every changed cell
                // believed-written but never emitted — the same bug class
                // NIGHT-hunter-34 closed for the backpressure and RIS
                // arms in this module. Arm the unknown flag so the next
                // draw re-emits the full frame.
                //
                // Reachability, honestly: every caller today propagates
                // this error and unwinds the session (the guards own the
                // terminal from there), so no next draw actually happens
                // yet. The arm ships anyway — symmetric with the two
                // reachable sibling arms, and it keeps the class closed
                // by construction if a future caller ever tolerates a
                // failed flush instead of unwinding.
                if let Some(last) = self.last.as_mut() {
                    last.force_full_emit = true;
                }
                // Keep the bytes available for a verbatim retry — but
                // note the draw paths clear the buffer at frame start,
                // so this restore is insurance for a future retrying
                // caller, not the recovery path itself.
                self.ansi_buf = ansi_buf;
                Err(e)
            }
        }
    }

    /// Tier 2: emit an RIS (Reset to Initial State) sequence -- ESC c.
    ///
    /// This forces xterm.js to clear its in-memory scrollback buffer,
    /// preventing the unbounded growth that leads to V8 OOM (SIGTRAP)
    /// over multi-hour runs. After the RIS, we re-enter the alternate
    /// screen and re-hide the cursor -- RIS in some terminals exits the
    /// alternate screen and resets cursor visibility, which would leave
    /// the user with a scrambled display.
    ///
    /// Cost: ~20 bytes of ANSI (RIS + alternate screen + cursor hide +
    /// SGR mouse mode). Fires at most every ~7 seconds under sustained
    /// max load (50 MB threshold / 7 MB/sec rate), so the per-frame
    /// amortized cost is ~3 bytes -- negligible.
    ///
    /// After emission, `bytes_since_ris` and `byte_window` are reset
    /// since the buffer they were tracking has been nuked.
    fn emit_ris_reset(&mut self) -> Result<()> {
        // Build the reset sequence: RIS + re-enter alternate screen +
        // re-hide cursor. RIS alone is sufficient for xterm.js (its
        // implementation preserves alternate screen state), but the
        // extra bytes are cheap insurance against stricter terminals
        // (e.g., a future xterm.js host that fully resets on RIS).
        //
        // Sequence breakdown:
        //   ESC c            -- RIS (Reset to Initial State)
        //   ESC [ ? 1049 h   -- Enter alternate screen (DECSET 1049)
        //   ESC [ ? 25 l     -- Hide cursor (DECTCEM off)
        //   ESC [ ? 1006 h   -- Re-enable SGR mouse mode (in case RIS
        //                      reset it -- xterm.js preserves this, but
        //                      other hosts might not)
        const RIS_RECOVERY: &[u8] = b"\x1bc\x1b[?1049h\x1b[?25l\x1b[?1006h";

        self.write_with_recovery(RIS_RECOVERY)?;
        self.ris_resets += 1;
        self.bytes_since_ris = 0;
        self.byte_window.reset();
        // NIGHT-hunter-34 (shadow honesty, sibling fix): RIS resets the
        // physical screen state (and re-entering the alternate screen
        // starts it blank), but the LastFrame shadow still describes
        // the pre-RIS screen. Every cell whose frame value is unchanged
        // since then would be skipped by the HUNT-27 cell-skip and stay
        // physically missing. Arm the unknown flag so the next draw
        // repaints the full frame under the post-RIS reality.
        if let Some(last) = self.last.as_mut() {
            last.force_full_emit = true;
        }
        Ok(())
    }

    /// P3: write a buffer to stdout, attempting a /dev/tty fallback when
    /// the primary fd is broken mid-run (SSH disconnect, terminal crash,
    /// parent death). On a recoverable error:
    ///
    ///   1. Lazily open `/dev/tty` (Unix) or `CONOUT$` (Windows).
    ///   2. Write the buffer to the fallback handle.
    ///   3. Set `GRACEFUL_SHUTDOWN` so the main loop exits cleanly via
    ///      the normal shutdown path (Terminal::drop still runs).
    ///   4. Bump `tty_recoveries`. If it exceeds
    ///      `STDOUT_FALLBACK_MAX_RECOVERIES`, propagate the original
    ///      error — /dev/tty itself is likely broken too.
    ///
    /// Zero per-frame overhead in the steady state: the happy path is a
    /// single `write_all` on the BufWriter. Fallback only fires on error.
    #[inline]
    fn write_with_recovery(&mut self, buf: &[u8]) -> Result<()> {
        // Time the write so the event loop can detect slow downstream
        // terminals. Instant::now() is ~20ns — negligible vs the write.
        let start = std::time::Instant::now();
        let result = self.stdout.write_all(buf);
        self.last_write_ns = start.elapsed().as_nanos() as u64;
        match result {
            Ok(()) => Ok(()),
            Err(e) => self.recover_to_tty(buf, e),
        }
    }

    /// S-master-HUNT-23: flush the BufWriter to the real stdout fd, with
    /// the syscall latency ACCUMULATED into `last_write_ns`.
    ///
    /// Before this, only `write_with_recovery` was timed — but that writes
    /// into the 256 KB `BufWriter`, which is an in-memory copy for any
    /// frame smaller than the capacity (i.e. every normal frame). The
    /// actual blocking syscall — the one that stalls when the PTY buffer
    /// is full because the terminal cannot drain our ANSI rate — happens
    /// in `BufWriter::flush()`, which was completely untimed. On
    /// CPU-rendered terminals (VTE, foot) that saturate at fullscreen,
    /// the power system was blind to the exact latency signal that
    /// matters, so `perf_pressure` only rose via the coarser total
    /// frame-work overshoot and the drain never fed back into frame
    /// pacing.
    ///
    /// Accumulating (+=) rather than overwriting keeps the semantics
    /// "latency of the last DRAWN frame's terminal writes": content write
    /// (spillover syscalls for >256 KB frames) + final flush. Frames that
    /// do not draw leave `last_write_ns` stale; the event loop gates the
    /// overshoot computation on `did_draw` (see post_draw_accounting).
    #[inline]
    pub(super) fn flush_stdout_timed(&mut self) -> Result<()> {
        let start = std::time::Instant::now();
        let result = self.stdout.flush();
        self.last_write_ns += start.elapsed().as_nanos() as u64;
        result
    }

    /// P3 helper: attempt to recover a failed stdout write by routing the
    /// buffer through /dev/tty. See `write_with_recovery` for the full
    /// contract. Returns the original error if recovery is not possible.
    #[cfg(unix)]
    pub(super) fn recover_to_tty(
        &mut self,
        buf: &[u8],
        original_err: std::io::Error,
    ) -> Result<()> {
        use crate::constants::STDOUT_FALLBACK_MAX_RECOVERIES;
        // Non-recoverable errors (e.g., WriteZero, Interrupted) should
        // propagate unchanged. We only attempt /dev/tty when the primary
        // fd is observably broken.
        if !is_recoverable_io_error(&original_err) {
            return Err(original_err);
        }
        // Defensive cap: stop trying after N consecutive recoveries.
        if self.tty_recoveries >= STDOUT_FALLBACK_MAX_RECOVERIES {
            return Err(original_err);
        }
        // Lazily open /dev/tty on first recovery; cache for reuse.
        if self.tty_fallback.is_none() {
            self.tty_fallback = open_tty_fallback();
        }
        let Some(tty) = self.tty_fallback.as_mut() else {
            // No controlling terminal (e.g., `setsid` sandbox). Propagate
            // the original stdout error so the event loop exits normally.
            return Err(original_err);
        };
        // Best-effort write to /dev/tty. If this fails too, propagate the
        // original stdout error (more diagnostic than the tty error).
        if tty.write_all(buf).is_err() {
            return Err(original_err);
        }
        let _ = tty.flush();
        self.tty_recoveries += 1;
        // Signal the main loop to exit cleanly via the normal shutdown
        // path. This avoids racing on the broken stdout fd during cleanup.
        crate::interactive::request_graceful_shutdown();
        // AB-10 (rain-screen cleanliness): leave the alt screen BEFORE the
        // stderr write below. Without this, the notice leaks into the
        // rain matrix because the alt screen is still active (raw mode +
        // EnterAlternateScreen were sent at Terminal construction, and
        // stdout being broken doesn't unwind them). restore_terminal_best_effort
        // is idempotent — calling it here AND again later in the panic hook
        // or Terminal::drop is a no-op for the second call.
        restore_terminal_best_effort();
        // Broken-pipe-safe stderr notice — eprintln! would panic if stderr
        // is also broken (e.g., terminal fully gone), so use write_fmt.
        use std::io::Write as _;
        let _ = std::io::stderr().write_fmt(format_args!(
            "[terminal] stdout write failed ({}) — recovered via /dev/tty, exiting gracefully\n",
            original_err
        ));
        let _ = std::io::stderr().flush();
        Ok(())
    }

    /// P3 helper (Windows): /dev/tty fallback is Unix-only. On Windows,
    /// stdout corruption is rarer (the console API is more robust) and
    /// `CONOUT$` reopening requires unsafe Win32 calls. Propagate the
    /// original error for now; the watchdog still catches stuck loops.
    #[cfg(not(unix))]
    pub(super) fn recover_to_tty(
        &mut self,
        _buf: &[u8],
        original_err: std::io::Error,
    ) -> Result<()> {
        Err(original_err)
    }
}
