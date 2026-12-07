// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Charset-aware glyph mapping for Monolith Rain.

use super::super::super::render::DrawCtx;
use super::monolith::SegmentKind;

const SPINE_PERIOD: u16 = 3;

pub(crate) fn segment_char(
    ctx: &DrawCtx<'_>,
    line: u16,
    col: u16,
    kind: SegmentKind,
    pos_from_bottom: u8,
) -> char {
    let seed = segment_seed(kind, pos_from_bottom);
    safe_pool_char(ctx, line, col, seed)
}

pub(crate) fn spine_char(ctx: &DrawCtx<'_>, line: u16, col: u16) -> char {
    let phase = ((line / SPINE_PERIOD) + col) % 3;
    // Use cached pool_is_binary from DrawCtx instead of iterating the
    // entire char pool on every call. This was the #2 per-cell bottleneck
    // in the monolith render path (after color_to_rgb).
    if ctx.pool_is_binary {
        return if phase == 0 { '0' } else { '1' };
    }

    match phase {
        0 => safe_pool_char(ctx, line, col, 1),
        1 => '.',
        _ => '-',
    }
}

fn segment_seed(kind: SegmentKind, pos_from_bottom: u8) -> u16 {
    let base = match kind {
        SegmentKind::Micro => 1,
        SegmentKind::Short => 7,
        SegmentKind::Medium => 19,
        SegmentKind::Hero => 37,
    };
    base + pos_from_bottom as u16 * 11
}

fn safe_pool_char(ctx: &DrawCtx<'_>, line: u16, col: u16, seed: u16) -> char {
    let ch = ctx.get_char(line, col, seed);
    match ch {
        '#' => '+',
        ch if ch.is_control() => '.',
        ch => ch,
    }
}
