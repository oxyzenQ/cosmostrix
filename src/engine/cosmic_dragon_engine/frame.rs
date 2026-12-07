// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Differential frame buffer with double-buffered (generation-based) dirty
//! tracking.
//!
//! The frame buffer is the central data structure between simulation and
//! output. It stores a 2D grid of [`Cell`] values and tracks which cells
//! have changed since the last draw call.
//!
//! ## Dirty Tracking Strategy — Double-Buffered Generations
//!
//! Two independent generation systems coexist:
//!
//! 1. Content generation (`r#gen` + `cell_gen: Vec<u32>`): tracks whether
//!    each cell holds live content for the current logical frame or is
//!    effectively blank. Bumped by [`clear_with_bg`] on semantic resets
//!    (resize, theme change). See existing docs below.
//!
//! 2. Dirty generation (`dirty_gen` + `dirty_cell_gen: Vec<u32>`): tracks
//!    which cells were dirtied this render frame. Bumped by [`clear_dirty`]
//!    at end of every frame. This is the double-buffer trick: instead of
//!    memset-clearing a per-cell dirty flag array (O(N) every frame), we bump
//!    a single u32 counter. All previous dirty stamps become "stale"
//!    (don't match the new counter) and are effectively clean. Cost: one
//!    integer add. No memset, no iteration.
//!
//! Dirty indices are still collected into a [`SmallVec`] with 256 inline slots
//! for fast iteration — the dirty list is needed by renderers that iterate
//! only-changed cells. The SmallVec's `clear()` is O(1) (just resets len), so
//! the per-frame cost is dominated by the generation bump.
//!
//! The generation system allows cells to be "logically cleared" without
//! physically overwriting them — [`clear_with_bg`] bumps the content generation,
//! making all previous cells appear blank without a full buffer zeroing.

//! night-frontier-Z5c: this tree is compiler-forbidden unsafe —
//! `#![forbid(unsafe_code)]` turns the no-unsafe-in-renderer law into a
//! build error. The audited OS boundary (raw fd I/O, libc calls,
//! signal plumbing) lives OUTSIDE these trees (clock/, platform/,
//! interactive/watchdog.rs, the cosmic engine's terminal/ recovery
//! ladder) and is pinned line-by-line by the unsafe-census gate
//! (scripts/gates/unsafe-census.py).

#![forbid(unsafe_code)]

use smallvec::SmallVec;

use crate::cell::Cell;
use crate::constants::{
    BENCH_MAX_COLS, BENCH_MAX_LINES, DIRTY_CAPACITY_CAP, DIRTY_CAPACITY_DIVISOR, MAX_TERMINAL_COLS,
    MAX_TERMINAL_LINES, MIN_TERMINAL_COLS, MIN_TERMINAL_LINES,
};

// Note: dirty tracking uses a double-buffered generation system.
// Previously this was a Vec<u8> dirty_map (1 byte per cell) that had to be
// memset-cleared every frame. The generation system replaces that memset with
// a single u32 bump — old dirty stamps become stale instantly. Memory cost
// is 4x (4 bytes/cell vs 1 byte/cell), but the per-frame clear drops from
// O(N) memset to O(1) integer add. At 200x60=12000 cells, the old memset was
// ~150 AVX2 stores; the new bump is 1 add. Net win on every frame, especially
// the dirty_all path which previously forced a full memset.

/// Inline capacity for dirty indices SmallVec (256 usize = 2048 bytes on stack).
/// T1.2: pre-grown from 64 -> 256 to cover typical dirty counts (100-500 per
/// frame on a 200x60 terminal) without heap spill. The `with_capacity` call in
/// `new_with_bounds` only heap-allocates when `(len / 8).min(8192) > 256`, i.e.
// terminal area > 2048 cells (e.g. 90x24=2160 still fits inline). Eliminates
/// heap allocation entirely for small/medium terminals — major win for the
/// `--benchmark` realloc counters on common screen sizes.
const DIRTY_INLINE_CAPACITY: usize = 256;

/// Reset threshold for generation counters: reset well before u32::MAX to
/// avoid a surprise memset stall during benchmarks or demos. At 60 FPS,
/// u32::MAX ≈ 2.27 years. We reset at this threshold (~2.1 years) to add
/// a ~3-month safety margin. The memset at 4K resolution (33M cells × 4B)
/// is ~132ms — amortized over 2+ years, negligible.
const GEN_RESET_THRESHOLD: u32 = u32::MAX - 50_000_000;

#[derive(Clone, Debug)]
pub struct Frame {
    pub width: u16,
    pub height: u16,
    pub cells: Vec<Cell>,
    /// Content generation counter. Bumped by `clear_with_bg` on semantic
    /// resets. A cell is "live" iff `cell_gen[i] == r#gen`. Exposed as
    /// `pub(crate)` so the Cosmic Dragon lock suite
    /// (`test/cosmic_dragon_incubator/tests/`) can verify the overflow
    /// safety invariant.
    pub(crate) r#gen: u32,
    pub(crate) cell_gen: Vec<u32>,
    pub(crate) blank: Cell,
    dirty_all: bool,
    /// Current dirty generation. Bumped by `clear_dirty()` at end of every
    /// frame. A cell is "dirty this frame" iff `dirty_cell_gen[i] == dirty_gen`.
    /// Replaces the old `dirty_map: Vec<u8>` which required an O(N) memset
    /// every frame. The bump is O(1).
    ///
    /// Exposed as `pub(crate)` so the lock suite can verify the u32 overflow
    /// safety invariant.
    pub(crate) dirty_gen: u32,
    pub(crate) dirty_cell_gen: Vec<u32>,
    dirty: SmallVec<[usize; DIRTY_INLINE_CAPACITY]>,
    /// Semantic generation counter: incremented when the renderer's semantic
    /// identity changes (charset switch, shading mode toggle, theme change).
    /// The Terminal's LastFrame cache tracks this value — a mismatch forces
    /// a full redraw regardless of cell-level diff results, eliminating stale
    /// glyph residue from semantic mutations.
    pub semantic_gen: u32,
}

impl Frame {
    pub fn new(width: u16, height: u16, bg: Option<crossterm::style::Color>) -> Self {
        // Interactive safety clamp: prevent OOM from absurd terminal sizes
        // (e.g. 65535 × 65535). 1024×500 = 512K cells × ~48 B ≈ 24 MiB.
        Self::new_with_bounds(width, height, bg, MAX_TERMINAL_COLS, MAX_TERMINAL_LINES)
    }

    /// Benchmark constructor: clamps to `bench_max_cols` × `bench_max_lines`
    /// (8K UHD = 7680×4320 by default). Use this for stress benchmarks that
    /// need to exceed the interactive 1024×500 safety cap.
    ///
    /// The bench_helpers layer already clamps CLI `--screen-size` against
    /// `BENCH_MAX_COLS/LINES`, so callers can pass raw values here.
    pub fn new_bench(width: u16, height: u16, bg: Option<crossterm::style::Color>) -> Self {
        Self::new_with_bounds(width, height, bg, BENCH_MAX_COLS, BENCH_MAX_LINES)
    }

    /// Core constructor: clamps `width`/`height` to `[MIN, max]` and allocates
    /// the cell grid. Factored out so interactive and benchmark paths share
    /// one allocation routine.
    fn new_with_bounds(
        width: u16,
        height: u16,
        bg: Option<crossterm::style::Color>,
        max_cols: u16,
        max_lines: u16,
    ) -> Self {
        let width = width.clamp(MIN_TERMINAL_COLS, max_cols);
        let height = height.clamp(MIN_TERMINAL_LINES, max_lines);
        let len = width as usize * height as usize;
        let blank = Cell::blank_with_bg(bg);
        let r#gen = 1u32;
        // dirty_gen starts at 1; all dirty_cell_gen entries start at 0 (stale).
        // So every cell is initially "clean" from the dirty-tracking POV,
        // and dirty_all=true forces the first frame to be a full redraw.
        Self {
            width,
            height,
            cells: vec![blank; len],
            r#gen,
            cell_gen: vec![r#gen; len],
            blank,
            dirty_all: true,
            dirty_gen: 1,
            dirty_cell_gen: vec![0u32; len],
            dirty: SmallVec::with_capacity((len / DIRTY_CAPACITY_DIVISOR).min(DIRTY_CAPACITY_CAP)),
            semantic_gen: 0,
        }
    }

    pub fn clear_with_bg(&mut self, bg: Option<crossterm::style::Color>) {
        self.blank = Cell::blank_with_bg(bg);
        self.r#gen = self.r#gen.wrapping_add(1);
        if self.r#gen == 0 || self.r#gen >= GEN_RESET_THRESHOLD {
            self.cell_gen.fill(0);
            self.r#gen = 1;
        }
        self.dirty_all = true;
        self.dirty.clear();
    }

    /// Invalidate the renderer's semantic identity. Call when charset,
    /// shading mode, or theme changes. Increments `semantic_gen` and
    /// performs a full logical clear via `clear_with_bg`, ensuring the
    /// Terminal's differential renderer detects the semantic change and
    /// forces a complete redraw — eliminating stale glyph residue from
    /// the previous renderer configuration.
    pub fn invalidate_semantic(&mut self, bg: Option<crossterm::style::Color>) {
        self.semantic_gen = self.semantic_gen.wrapping_add(1);
        self.clear_with_bg(bg);
    }

    /// S-master-HUNT-25: force the next emit to repaint every cell WITHOUT
    /// clearing cell content, bumping the generation, or touching dirty
    /// bookkeeping.
    ///
    /// This is the correct primitive for resync redraws (idle resync,
    /// stuck-cell sweep, ANSI drift redraw, paste/focus regain): the frame
    /// still holds the app's current truth, and the terminal's shadow may
    /// have drifted — the only required action is a full re-emit. The
    /// pre-HUNT-25 force path used `clear_with_bg` for this, which also
    /// wiped every cell and reset the phosphor bookkeeping: the phosphor
    /// decay state (which trails are dim, bright, or gone) was perturbed
    /// wholesale at every periodic maintenance redraw, producing a
    /// multi-frame transient with 2-3x the normal visible glyph count and
    /// frame size (measured 211-294KB vs 107-148KB steady state at
    /// 200x60) — the "rain suddenly shifts for a few seconds, then
    /// returns to normal" glitch reported on every terminal class.
    ///
    /// Real semantic changes (charset/palette/style switch) must still go
    /// through `invalidate_semantic`, which clears content and bumps the
    /// generation so every cell re-renders under the new semantics.
    pub fn force_repaint(&mut self) {
        self.dirty_all = true;
    }

    #[must_use]
    pub fn is_dirty_all(&self) -> bool {
        self.dirty_all
    }

    /// Returns the current frame generation counter.
    /// Cells whose `cell_gen` matches this value were written in the current frame.
    #[must_use]
    #[inline]
    pub fn current_gen(&self) -> u32 {
        self.r#gen
    }

    /// Returns the generation counter for a cell at the given flat index.
    /// Useful for checking whether a cell was written in the current frame
    /// without incurring the blank-fallback logic of `cell_at_index_ref`.
    #[must_use]
    #[inline]
    pub fn cell_gen_at_index(&self, i: usize) -> u32 {
        // Cosmic Dragon egg #6: direct indexing. Caller is expected to pass a valid
        // index (from dirty_indices() or index()). Using .get().copied().unwrap_or(0)
        // adds Option alloc + unwrap_or branching. Direct indexing is a single load.
        // If i is out of bounds, this panics (same as cells[i] would) — which is
        // the correct behavior for a bug in the caller.
        self.cell_gen[i]
    }

    #[must_use]
    pub fn dirty_indices(&self) -> &[usize] {
        &self.dirty
    }

    pub fn clear_dirty(&mut self) {
        // Double-buffered clear: bump the dirty generation counter. All
        // previous `dirty_cell_gen[i]` values become stale (don't match the
        // new `dirty_gen`) and are instantly "clean" — no memset, no
        // iteration over cells. The dirty SmallVec's `clear()` is O(1)
        // (just resets len).
        //
        // This replaces the old `dirty_map.fill(0)` which was O(N) every
        // frame. At 200x60=12000 cells, the old memset was ~150 AVX2 stores;
        // the new bump is 1 integer add. Net win on every frame.
        //
        // dirty_all is also reset here — the renderer's full-redraw flag
        // applies per-frame, not across frames.
        self.dirty_gen = self.dirty_gen.wrapping_add(1);
        if self.dirty_gen == 0 || self.dirty_gen >= GEN_RESET_THRESHOLD {
            // Overflow safety: reset all stamps well before u32::MAX.
            // At 60 FPS, the threshold is reached after ~2.1 years.
            // Cost: one O(N) memset — amortized over 2+ years, negligible.
            self.dirty_cell_gen.fill(0);
            self.dirty_gen = 1;
        }
        self.dirty_all = false;
        self.dirty.clear();
    }

    #[must_use]
    #[inline]
    pub fn index(&self, x: u16, y: u16) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(y as usize * self.width as usize + x as usize)
    }

    #[must_use]
    // Test-facing accessor; renderer hot paths use `cell_at_index`.
    #[cfg(test)]
    pub fn get(&self, x: u16, y: u16) -> Option<&Cell> {
        self.index(x, y).map(|i| {
            // Cosmic Dragon egg #7: direct indexing — i from index() is bounds-checked.
            if self.cell_gen[i] == self.r#gen {
                &self.cells[i]
            } else {
                &self.blank
            }
        })
    }

    #[must_use]
    #[inline]
    pub fn cell_at_index(&self, i: usize) -> Cell {
        // P3: direct indexing (caller bounds-checks via index() or dirty_indices)
        if self.cell_gen[i] == self.r#gen {
            self.cells[i]
        } else {
            self.blank
        }
    }

    /// Borrow a cell by index without copying. Use when you only need to
    /// inspect the cell (e.g., check `fg.is_some()`) rather than move it.
    #[must_use]
    #[inline]
    pub fn cell_at_index_ref(&self, i: usize) -> &Cell {
        // P3: direct indexing
        if self.cell_gen[i] == self.r#gen {
            &self.cells[i]
        } else {
            &self.blank
        }
    }

    #[inline]
    pub fn set(&mut self, x: u16, y: u16, cell: Cell) {
        // Bug #11 regression guard: every char written to the frame buffer
        // MUST have unicode_width::width() == Some(1). Wide chars (CJK
        // fullwidth, emoji) advance the terminal cursor by 2 columns while
        // the renderer tracks only 1, desyncing every subsequent cell in
        // the row. Compiles out in release builds (zero runtime cost).
        #[cfg(debug_assertions)]
        {
            use unicode_width::UnicodeWidthChar;
            debug_assert!(
                UnicodeWidthChar::width(cell.ch) == Some(1),
                "Frame::set received width!=1 char {:?} (U+{:04X}) at ({}, {}) — Bug #11 regression",
                cell.ch,
                cell.ch as u32,
                x,
                y
            );
        }
        if let Some(i) = self.index(x, y) {
            // P3 cosmic dragon egg: direct indexing instead of .get().copied() == Some().
            // The index() call above already bounds-checked i. Using direct
            // indexing here avoids the redundant bounds check in .get() and
            // the Option allocation in .copied().
            //
            // BEFORE: self.cell_gen.get(i).copied() == Some(self.r#gen)
            //   = bounds check + Option<u32> alloc + copied + Option comparison
            // AFTER: self.cell_gen[i] == self.r#gen
            //   = direct load + u32 comparison
            //
            // Saves ~2-3 cycles per set() call. At 50K FPS × ~300 dirty cells/frame
            // = 15M set() calls/sec, saves ~30-45M cycles/sec = ~10-15ms/sec.
            let gen_matches = self.cell_gen[i] == self.r#gen;
            let cur = if gen_matches {
                self.cells[i]
            } else {
                self.blank
            };
            if cur == cell {
                return;
            }

            self.cells[i] = cell;
            self.cell_gen[i] = self.r#gen;
            // Double-buffered dirty mark: stamp the cell with the current dirty
            // generation. If the stamp already matches (cell already dirty this
            // frame), skip the push to avoid duplicate entries in the dirty list.
            // Replaces the old `dirty_map[i] == 0` byte check with a u32 compare.
            //
            // S-master-HUNT-26 (NIGHT-hunter-2 round 2): the STAMP is now
            // unconditional — it doubles as "this cell was written this frame"
            // bookkeeping (see Frame::cell_written_this_frame), which the
            // phosphor decay pass reads on its per-frame paths; only the
            // dirty-LIST push stays gated on !dirty_all (the list is ignored
            // when the emitter already repaints everything). The stamp leaks
            // nothing: clear_dirty bumps dirty_gen every frame, so stamps from
            // previous frames go stale on their own.
            if self.dirty_cell_gen[i] != self.dirty_gen {
                self.dirty_cell_gen[i] = self.dirty_gen;
                if !self.dirty_all {
                    self.dirty.push(i);
                }
            }
        }
    }

    /// Force-set a cell without equality comparison.
    /// Used when the caller knows the cell content has changed
    /// (e.g., monolith previous_cell cleanup clearing known-drawn cells).
    /// Skips the 24-byte Cell equality check, saving ~10-15ns per call
    /// in the monolith render hot path.
    #[inline]
    pub fn set_force(&mut self, x: u16, y: u16, cell: Cell) {
        // Bug #11 regression guard — see set() above.
        #[cfg(debug_assertions)]
        {
            use unicode_width::UnicodeWidthChar;
            debug_assert!(
                UnicodeWidthChar::width(cell.ch) == Some(1),
                "Frame::set_force received width!=1 char {:?} (U+{:04X}) at ({}, {}) — Bug #11 regression",
                cell.ch,
                cell.ch as u32,
                x,
                y
            );
        }
        if let Some(i) = self.index(x, y) {
            // Cosmic Dragon egg #1: direct indexing — index() already bounds-checked.
            self.cells[i] = cell;
            self.cell_gen[i] = self.r#gen;
            // Double-buffered dirty mark — see set() for explanation. HUNT-26:
            // stamp unconditionally (per-frame "written" bookkeeping), push
            // only when the dirty list is in use.
            if self.dirty_cell_gen[i] != self.dirty_gen {
                self.dirty_cell_gen[i] = self.dirty_gen;
                if !self.dirty_all {
                    self.dirty.push(i);
                }
            }
        }
    }

    /// Whether the cell's content was written THIS FRAME (via set/set_force).
    ///
    /// S-master-HUNT-26 (NIGHT-hunter-2 round 2): this is the per-frame
    /// signal the render passes were DOCUMENTED to use ("cells currently
    /// drawn by droplets", "blanked by a tail this frame") but previously
    /// approximated with the content-EPOCH check `cell_gen == r#gen` — which
    /// only clear_with_bg resets, so "this frame" silently meant "any time
    /// since the last semantic event". That approximation froze the phosphor
    /// decay pass's park branch on every cell a droplet ever vacated (the
    /// afterglow never rendered at steady state; the active list grew
    /// without bound until the next semantic event dumped it as a mass
    /// flash). The dirty-generation stamp above is bumped every frame by
    /// clear_dirty, so a matching stamp is exactly "written this frame".
    #[inline]
    #[must_use]
    pub fn cell_written_this_frame(&self, i: usize) -> bool {
        // P3 direct indexing: callers pass indices from index()/dirty_indices().
        self.dirty_cell_gen[i] == self.dirty_gen
    }

    /// Re-normalize cells zeroed by MADV_DONTNEED page reclaim.
    ///
    /// S-master-HUNT-26 (NIGHT-hunter-2 round 2): the P2 self-healer's
    /// hint_reclaim_pages can zap interior pages of `cells` between frames;
    /// a zapped Cell reads back as `{ch: '\0', fg: None, ...}` from the
    /// zero-fill, and a r#gen-matched cell in that state is emitted as a RAW
    /// NUL byte into the ANSI stream (terminals drop it — a silent
    /// model/screen divergence until the cell is rewritten). The old code
    /// assumed rain_at bumps the content generation after every force; it
    /// does not — HUNT-25 moved the glyph force path to force_repaint.
    /// This pass re-blanks exactly the zeroed cells (ch == '\0' is the
    /// zero-fill signature; no legitimate cell ever stores it) so they emit
    /// as proper blanks and the phosphor park branch sees them normally.
    /// O(cells) once per P2 mitigation (~30 s) — microseconds.
    pub fn normalize_reclaimed_cells(&mut self) {
        for i in 0..self.cells.len() {
            if self.cells[i].ch == '\0' {
                self.cells[i] = self.blank;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_with_bg_makes_cells_effectively_blank() {
        let mut f = Frame::new(2, 2, None);
        f.set(
            0,
            0,
            Cell {
                ch: 'x',
                fg: None,
                bg: None,
                bold: false,
            },
        );
        assert_eq!(f.get(0, 0).unwrap().ch, 'x');
        f.clear_with_bg(None);
        assert_eq!(f.get(0, 0).unwrap().ch, ' ');
    }

    #[test]
    fn top_row_glyph_to_blank_is_dirty() {
        let mut f = Frame::new(4, 4, None);
        f.clear_dirty();

        f.set(
            2,
            0,
            Cell {
                ch: 'x',
                fg: None,
                bg: None,
                bold: false,
            },
        );
        assert_eq!(f.dirty_indices(), &[2]);

        f.clear_dirty();
        f.set(2, 0, Cell::blank_with_bg(None));

        assert_eq!(f.dirty_indices(), &[2]);
        assert_eq!(f.get(2, 0).unwrap().ch, ' ');
    }
}
