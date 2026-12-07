// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Message overlay reset — extracted from `cloud/mod.rs` to keep that
//! file under the 800-LOC hard cap (see `src/RULES_LOC.md`).
//!
//! Owns `Cloud::reset_message()` / `Cloud::relayout_message()` —
//! rebuilds the message cell grid (content + border) from
//! `message_text`, computes the clockwise `border_order`
//! (BN-01/02 Dragon Hunt), and clears stale `border_pulses`.
//!
//! NIGHT-hunter-26 (owner report 2026-09-10): resize must NOT restart
//! the message reveal. Two entry points now split the two concerns
//! that used to be conflated here:
//!
//! - `reset_message()` — geometry rebuild + fresh-reveal resets
//!   (sidecar reset + pulse wipe). Callers: `set_message` (new
//!   message), `set_msg_fill_style` (reveal restarts by contract),
//!   `restart_message_typewriter` (the 'r' relaunch — owner-excluded
//!   from hunter-26).
//! - `relayout_message()` — geometry rebuild ONLY. The reveal
//!   timeline, the in-flight engrave sparks / scorch smoke, and the
//!   touch pulses all CONTINUE (they are time-derived or physically
//!   decaying; none is geometry-anchored). Callers: the resize path
//!   (`reset_with_bounds`) and the border toggle
//!   (`set_message_border` — the overlay gains/loses a border ring,
//!   the message itself is not new). This is the fix for the
//!   owner-visible "half little reload" on every mfs style during
//!   resize: sparks/smoke vanished and a spurious burst fired at the
//!   current reveal head because the movement detector re-armed.
//!
//! Implemented as a separate `impl Cloud` block (Rust allows multiple
//! impl blocks across files for the same type).

use super::border;
use super::state::MsgChr;

impl super::Cloud {
    /// Full reset: rebuild the layout AND arm a fresh reveal (sidecars
    /// and pulses dropped). Only for paths where the reveal timeline
    /// itself restarts (set_message, set_msg_fill_style,
    /// restart_message_typewriter).
    pub(crate) fn reset_message(&mut self) {
        self.relayout_message();
        // Pulses from the previous overlay are stale; drop them.
        self.border_pulses.clear();
        // v80.0.0-beta.1 engrave/scorch: same staleness — sparks/smoke
        // spawned against the old overlay must not keep flying, and the
        // movement detector must re-arm for the fresh reveal.
        self.engrave.reset();
        self.scorch.reset();
    }

    /// Geometry-only rebuild (NIGHT-hunter-26): re-center the overlay
    /// for the current dimensions, keep the reveal timeline, the
    /// in-flight sidecars, and the touch pulses running. A resize is an
    /// interrupt, not a replay — same philosophy as the Phase D
    /// drift-state contract in `reset_with_bounds`.
    ///
    /// NIGHT-hunt-36: this is also where the stuck-cell sweep's exemption
    /// rectangle (`message_sweep_*`) is refreshed. The sweep must run even
    /// while the overlay is visible (the default interactive config always
    /// carries the built-in fallback message, so a whole-function message
    /// gate meant the sweep NEVER ran on a default run — the owner's
    /// stuck-rain-cell report); only the overlay box itself is spared.
    pub(crate) fn relayout_message(&mut self) {
        let Some(text) = self.message_text.as_deref() else {
            // Defensive: no text means no overlay — collapse the sweep
            // exemption rectangle so the sweep covers the full frame.
            self.message_sweep_top = 0;
            self.message_sweep_bottom = 0;
            self.message_sweep_left = 0;
            self.message_sweep_right = 0;
            return;
        };

        let pad_x: u16 = 2;
        let pad_y: u16 = 1;

        let border: u16 = if self.message_border { 1 } else { 0 };

        let min_box_w = (2u16.saturating_mul(border))
            .saturating_add(2u16.saturating_mul(pad_x))
            .max(1);
        let min_box_h = (2u16.saturating_mul(border))
            .saturating_add(2u16.saturating_mul(pad_y))
            .max(1);
        if self.cols < min_box_w || self.lines < min_box_h {
            self.message.clear();
            self.border_order.clear();
            // NIGHT-hunt-36: the overlay does not fit — no exemption.
            self.message_sweep_top = 0;
            self.message_sweep_bottom = 0;
            self.message_sweep_left = 0;
            self.message_sweep_right = 0;
            return;
        }

        let max_content_w = self
            .cols
            .saturating_sub(2u16.saturating_mul(border))
            .saturating_sub(2u16.saturating_mul(pad_x))
            .max(1);
        let max_content_h = self
            .lines
            .saturating_sub(2u16.saturating_mul(border))
            .saturating_sub(2u16.saturating_mul(pad_y))
            .max(1);

        let mut content_lines: Vec<Vec<char>> = Vec::new();
        for raw_line in text.split('\n') {
            if content_lines.len() as u16 >= max_content_h {
                break;
            }

            let mut buf: Vec<char> = Vec::new();
            for ch in raw_line.chars() {
                if buf.len() >= max_content_w as usize {
                    content_lines.push(std::mem::take(&mut buf));
                    if content_lines.len() as u16 >= max_content_h {
                        break;
                    }
                }
                buf.push(ch);
            }

            if content_lines.len() as u16 >= max_content_h {
                break;
            }

            if raw_line.is_empty() {
                content_lines.push(Vec::new());
            } else if !buf.is_empty() {
                content_lines.push(buf);
            }
        }

        if content_lines.is_empty() {
            content_lines.push(Vec::new());
        }

        let mut content_w: u16 = 1;
        for l in &content_lines {
            content_w = content_w.max(l.len().min(max_content_w as usize) as u16);
        }
        let content_h: u16 = (content_lines.len().min(max_content_h as usize)) as u16;

        let box_w = content_w
            .saturating_add(2u16.saturating_mul(border))
            .saturating_add(2u16.saturating_mul(pad_x));
        let box_h = content_h
            .saturating_add(2u16.saturating_mul(border))
            .saturating_add(2u16.saturating_mul(pad_y));

        // BD-01 (Border Dragon): precise centering using (cols - box_w) / 2
        // instead of cols/2 - box_w/2. The old formula lost 1px on odd-width
        // boxes due to double integer truncation, causing bottom-left corner
        // (╰) to appear 1 cell too far forward and bottom-right (╯) 1 cell
        // too far back — owner-reported visual asymmetry at round corners.
        let start_col = self.cols.saturating_sub(box_w) / 2;
        let start_line = self.lines.saturating_sub(box_h) / 2;

        self.message.clear();

        for y in 0..box_h {
            let line = start_line.saturating_add(y);
            if line >= self.lines {
                continue;
            }

            for x in 0..box_w {
                let col = start_col.saturating_add(x);
                if col >= self.cols {
                    continue;
                }

                let mut ch = ' ';
                // v80.0.0-alpha.1 (S-master-HUNT-3, owner bug: message dash swallowed): the
                // border-vs-content split is POSITIONAL, not glyph-based.
                // Only the perimeter cells the layout itself stamps with a
                // border glyph carry `is_border = true`; user text is always
                // content, whatever glyph it carries ('-', '+', '|', or even
                // a box-drawing char — the old `is_border_char(val)` test
                // rendered those as blank "border" cells).
                let mut is_border_cell = false;
                if border == 1 {
                    let is_top = y == 0;
                    let is_bottom = y + 1 == box_h;
                    let is_left = x == 0;
                    let is_right = x + 1 == box_w;
                    is_border_cell = is_top || is_bottom || is_left || is_right;
                    // v25 cinematic border: rounded corners + smooth lines.
                    ch = if is_top && is_left {
                        '╭'
                    } else if is_top && is_right {
                        '╮'
                    } else if is_bottom && is_left {
                        '╰'
                    } else if is_bottom && is_right {
                        '╯'
                    } else if is_top || is_bottom {
                        '─'
                    } else if is_left || is_right {
                        '│'
                    } else {
                        ' '
                    };
                }

                {
                    let content_start_y = border.saturating_add(pad_y);
                    let content_start_x = border.saturating_add(pad_x);

                    if y >= content_start_y
                        && y < content_start_y.saturating_add(content_h)
                        && x >= content_start_x
                        && x < content_start_x.saturating_add(content_w)
                    {
                        let inner_y = y - content_start_y;
                        let inner_x = x - content_start_x;

                        let li = inner_y as usize;
                        if let Some(line_chars) = content_lines.get(li) {
                            let line_len = line_chars.len().min(content_w as usize);
                            let left_pad = (content_w as usize)
                                .saturating_sub(line_len)
                                .saturating_div(2);
                            let ix = inner_x as usize;
                            if ix >= left_pad && ix < left_pad + line_len {
                                ch = line_chars[ix - left_pad];
                            }
                        }
                    }
                }

                self.message.push(MsgChr {
                    line,
                    col,
                    val: ch,
                    is_border: is_border_cell,
                });
            }
        }

        // BN-01/02 (Dragon Hunt v3): rebuild the cached border order here
        // (rare — only fires on `--message` set or border toggle) so
        // draw_message can borrow it instead of recomputing per frame.
        self.border_order = border::build_border_order(&self.message);

        // v80.0.0-beta.1 msg-fill-style (words): rebuild the per-cell word ordinals.
        // A "word" is a maximal run of content cells (layout border cells and
        // spaces — v80.0.0-alpha.1 (S-master-HUNT-3): POSITIONAL border test, not glyph-based,
        // so a user '-' or '+' inside text no longer ends a word) between
        // non-content cells. Ordinals are 1-based; a non-content cell carries
        // the ordinal of the word that just ended (leading padding carries 0)
        // so spaces fade in together with the word they follow.
        // Z-5: hoisted buffer (clear() keeps the allocation — zero-alloc
        // after the first rebuild).
        self.message_word_ordinals.clear();
        self.message_word_ordinals.reserve(self.message.len());
        {
            let mut word_ord: u32 = 0;
            let mut in_word = false;
            for mc in &self.message {
                if mc.is_border || mc.val == ' ' {
                    // Layout border glyph or space: ends the current word.
                    // The next content cell starts a new one.
                    in_word = false;
                    self.message_word_ordinals.push(word_ord);
                } else {
                    if !in_word {
                        word_ord = word_ord.saturating_add(1);
                        in_word = true;
                    }
                    self.message_word_ordinals.push(word_ord);
                }
            }
        }

        // NIGHT-hunt-36: cache the overlay-box rectangle for the
        // stuck-cell sweep. Half-open [top, bottom) x [left, right),
        // covering border AND padding AND content for both the bordered
        // (`-mb`) and borderless (`-m`) layouts — `draw_message` owns and
        // rewrites every cell in this region via `set_force`, so any
        // glyph found there is overlay-managed, not stuck. Cells OUTSIDE
        // the rectangle are back under sweep jurisdiction even while the
        // overlay is visible — that is the whole point of the fix (the
        // old whole-function `!message.is_empty()` return turned the
        // sweep off for every default interactive run, because the
        // default config always carries the built-in fallback message).
        self.message_sweep_top = start_line;
        self.message_sweep_bottom = start_line.saturating_add(box_h);
        self.message_sweep_left = start_col;
        self.message_sweep_right = start_col.saturating_add(box_w);

        // RAIN_BORDER_TOUCH_GLOW: cache top-border geometry for the droplet
        // advance loop's touch detection. Only relevant when the overlay
        // is bordered (`-mb`); for `-m` (no border), the top edge is the
        // first content row, which is not a "border touch" event. We
        // leave `message_top_line = u16::MAX` sentinel in that case so
        // `head_put_line >= top_line` is always false.
        if self.message_border && box_h > 0 {
            self.message_top_line = start_line;
            self.message_left_col = start_col;
            // box_w is at most cols, so saturating_add won't overflow u16
            // for any practical terminal width (u16::MAX = 65535 cols).
            self.message_right_col = start_col.saturating_add(box_w);
        } else {
            self.message_top_line = u16::MAX;
            self.message_left_col = 0;
            self.message_right_col = 0;
        }
        // NIGHT-hunter-26: pulses + engrave/scorch sidecars intentionally
        // SURVIVE here (see relayout_message doc). In-flight sparks/smoke
        // are physically decaying particles, not layout-anchored state;
        // the draw pass bounds-checks every pulse index against the
        // rebuilt grid (message_draw.rs), and the engrave/scorch movement
        // detectors only fire on FORWARD head movement (no spurious
        // burst at the current head after a remap).
    }
}
