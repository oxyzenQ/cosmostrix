// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Terminal cell representation.
//!
//! A `Cell` is the atomic unit of the frame buffer — a single terminal
//! position containing a character, foreground/background colors, and a
//! bold flag. Cells are copied by value (16 bytes) throughout the renderer.
//! `Option<Color>` is niche-optimized to 4 bytes (same as `Color`), so the
//! total is 4+4+4+1(+3 pad) = 16 bytes.

use crossterm::style::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub bold: bool,
}

impl Cell {
    #[must_use]
    pub fn blank_with_bg(bg: Option<Color>) -> Self {
        Self {
            ch: ' ',
            fg: None,
            bg,
            bold: false,
        }
    }
}
