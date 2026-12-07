// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Scene cycle tests — forward/backward cycling, roundtrips, scene order.

use super::make_monolith_cloud;
use crate::rain_style::RainStyle;

#[test]
fn scene_cycle_forward_updates_cloud_scene() {
    let mut cloud = make_monolith_cloud();
    let charset = "braille".to_string();
    let new_charset = cloud.apply_scene_runtime("matrix", &charset, &[], false);
    assert_eq!(cloud.active_scene(), "matrix");
    assert_eq!(cloud.rain_style(), RainStyle::Glyph);
    assert_eq!(new_charset, "matrix"); // v18: matrix now overrides charset to matrix
}

#[test]
fn scene_cycle_to_signal_updates_cloud_scene() {
    let mut cloud = make_monolith_cloud();
    let charset = "braille".to_string();
    let new_charset = cloud.apply_scene_runtime("signal", &charset, &[], false);
    assert_eq!(cloud.active_scene(), "signal");
    assert_eq!(cloud.rain_style(), RainStyle::Glyph);
    assert_eq!(new_charset, "retro"); // signal overrides charset to code
}

#[test]
fn cycle_monolith_signal_monolith_roundtrip() {
    let mut cloud = make_monolith_cloud();
    let mut charset = "braille".to_string();
    // monolith -> signal
    let c = cloud.apply_scene_runtime("signal", &charset, &[], false);
    charset = c.to_string();
    assert_eq!(cloud.rain_style(), RainStyle::Glyph);
    assert_eq!(cloud.active_scene(), "signal");
    // signal -> monolith
    let c = cloud.apply_scene_runtime("monolith", &charset, &[], false);
    charset = c.to_string();
    assert_eq!(cloud.rain_style(), RainStyle::Monolith);
    assert_eq!(cloud.active_scene(), "monolith");
    // monolith's scene-default charset is "zen" (Cosmic Dragon journey default).
    assert_eq!(charset, "zen");
}
