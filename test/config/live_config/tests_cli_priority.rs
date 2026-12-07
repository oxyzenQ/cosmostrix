// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Z-master-1-v2 regression tests: defining features (colors-custom /
//! charset-custom / scene-custom) live-reload priority contract.
//!
//! Extracted from `live_config/tests.rs` to keep that file under the
//! 800-LOC hard cap (see `src/RULES_LOC.md`). Uses the same
//! `minimal_cloud_config` / `cfg2base` helpers via `super::tests`.
//!
//! v80.0.0-beta.2 (S-master-LOGIC-3): the runtime precedence contract is
//! INVERTED from the v80.0.0-beta.1 Z1-1/Z2-1 gates. The CLI wins ONLY
//! at startup; at runtime a present config value (including the active
//! [scene-custom.<name>] block's fields) wins over the locked CLI
//! value. The CLI lock survives as the FALLBACK when the config key is
//! removed (pinned in tests_cli_fallback.rs). The block-field tests
//! below pin the new owner-facing behavior: `-c test -C test` +
//! live-reload to a scene-custom block switches color/charset.

use super::tests::{cfg2base, minimal_cloud_config};
use super::*;

// ── v80.0.0-beta.2 (S-master-LOGIC-3): runtime config-wins contract ────
// The CLI wins ONLY at startup. These tests pin the INVERTED contract: a
// present scene-custom block field (config content — the most recent user
// intent via the config save) OVERRIDES the locked CLI value at runtime.
// Owner bug this pins: `cosmostrix --scene hacker-mode -c test -C test`
// + config `scene = cp77` (block: colors-custom = cyberpunk_2077,
// charset-custom = cyberpunk_2077) — the HUD must switch clr/chr to the
// block values, not stay on the stale CLI test/test.

/// Block speed field overrides the CLI --speed lock at runtime.
///
/// v80.0.0-beta.2 (S-master-HUNT): the config `scene` key names the custom
/// scene, so the block layer is CONFIG-OWNED (no per-field CLI gates —
/// S-master-LOGIC-3 contract). The lock-owned companion test below pins
/// the gated behavior.
#[test]
fn rebuild_scene_custom_speed_field_overrides_cli_lock_at_runtime() {
    let mut cfg = HashMap::new();
    cfg.insert("scene".to_string(), "test-scene".to_string());
    cfg.insert(
        "scene-custom.test-scene.speed".to_string(),
        "40".to_string(),
    );
    let mut base = minimal_cloud_config();
    base.speed = 12.0;
    base.cli_explicit.speed = true;
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.speed, 40.0,
        "block speed field must override the CLI --speed lock (config wins at runtime)"
    );
}

/// Block density field overrides the CLI --density lock at runtime
/// (config `scene` key selects the custom scene — config-owned layer).
#[test]
fn rebuild_scene_custom_density_field_overrides_cli_lock_at_runtime() {
    let mut cfg = HashMap::new();
    cfg.insert("scene".to_string(), "test-scene".to_string());
    cfg.insert(
        "scene-custom.test-scene.density".to_string(),
        "2.5".to_string(),
    );
    let mut base = minimal_cloud_config();
    base.density = 0.75;
    base.cli_explicit.density = true;
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.density, 2.5,
        "block density field must override the CLI --density lock (config wins at runtime)"
    );
}

/// Block color field overrides the CLI --color lock at runtime
/// (config `scene` key selects the custom scene — config-owned layer).
#[test]
fn rebuild_scene_custom_color_field_overrides_cli_lock_at_runtime() {
    let mut cfg = HashMap::new();
    cfg.insert("scene".to_string(), "test-scene".to_string());
    cfg.insert(
        "scene-custom.test-scene.color".to_string(),
        "green".to_string(),
    );
    let mut base = minimal_cloud_config();
    base.cli_explicit.color = true;
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.color_scheme,
        crate::runtime::ColorScheme::Green,
        "block color field must override the CLI --color lock (config wins at runtime)"
    );
}

/// Block charset field overrides the CLI --charset lock at runtime
/// (config `scene` key selects the custom scene — config-owned layer).
#[test]
fn rebuild_scene_custom_charset_field_overrides_cli_lock_at_runtime() {
    let mut cfg = HashMap::new();
    cfg.insert("scene".to_string(), "test-scene".to_string());
    cfg.insert(
        "scene-custom.test-scene.charset".to_string(),
        "retro".to_string(),
    );
    let mut base = minimal_cloud_config();
    base.cli_explicit.charset = true;
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.charset_preset, "retro",
        "block charset field must override the CLI --charset lock (config wins at runtime)"
    );
}

/// Block glitch-level field overrides the CLI --glitch-level lock at
/// runtime (preset values re-derived from the block value).
/// (config `scene` key selects the custom scene — config-owned layer).
#[test]
fn rebuild_scene_custom_glitch_field_overrides_cli_lock_at_runtime() {
    let mut cfg = HashMap::new();
    cfg.insert("scene".to_string(), "test-scene".to_string());
    cfg.insert(
        "scene-custom.test-scene.glitch-level".to_string(),
        "intense".to_string(),
    );
    let mut base = cfg2base();
    base.cli_explicit.glitch_level = true;
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.glitch_level,
        crate::config::GlitchLevel::Intense,
        "block glitch-level must override the CLI lock (config wins at runtime)"
    );
    assert!(new.glitch_enabled);
}

/// Block colors-custom field overrides the CLI --color lock at runtime —
/// the block's palette reference swaps in even under an explicit -c.
/// (config `scene` key selects the custom scene — config-owned layer).
#[test]
fn rebuild_scene_custom_colors_custom_field_overrides_cli_lock_at_runtime() {
    let mut cfg = HashMap::new();
    cfg.insert("scene".to_string(), "test-scene".to_string());
    cfg.insert("colors-custom.p1.bg".to_string(), "#0a0a0a".to_string());
    cfg.insert(
        "colors-custom.p1.rain".to_string(),
        "#00ff41,#00b32d,#005c17".to_string(),
    );
    cfg.insert(
        "scene-custom.test-scene.colors-custom".to_string(),
        "p1".to_string(),
    );
    let mut base = minimal_cloud_config();
    base.custom_palette = None;
    base.custom_palette_name = None;
    base.cli_explicit.color = true;
    let new = rebuild_cloud_config(&base, &cfg);
    assert!(
        new.custom_palette.is_some(),
        "block colors-custom must override the CLI --color lock (config wins at runtime)"
    );
    assert_eq!(new.custom_palette_name.as_deref(), Some("p1"));
}

/// Block colors-custom field also overrides a CLI-owned --colors-custom
/// palette reference (the config save is the more recent intent).
/// (config `scene` key selects the custom scene — config-owned layer).
#[test]
fn rebuild_scene_custom_colors_custom_field_overrides_colors_custom_flag() {
    let mut cfg = HashMap::new();
    cfg.insert("scene".to_string(), "test-scene".to_string());
    cfg.insert("colors-custom.p1.bg".to_string(), "#0a0a0a".to_string());
    cfg.insert(
        "colors-custom.p1.rain".to_string(),
        "#00ff41,#00b32d,#005c17".to_string(),
    );
    cfg.insert("colors-custom.p2.bg".to_string(), "#000022".to_string());
    cfg.insert(
        "colors-custom.p2.rain".to_string(),
        "#41b6ff,#2d81b6,#17532d".to_string(),
    );
    cfg.insert(
        "scene-custom.test-scene.colors-custom".to_string(),
        "p2".to_string(),
    );
    let mut base = minimal_cloud_config();
    base.custom_palette = Some(crate::palette::Palette {
        colors: vec![crossterm::style::Color::Rgb {
            r: 0,
            g: 255,
            b: 65,
        }],
        bg: None,
    });
    base.custom_palette_name = Some("p1".to_string());
    base.cli_explicit.colors_custom = true;
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.custom_palette_name.as_deref(),
        Some("p2"),
        "block colors-custom must override the CLI --colors-custom palette (config wins at runtime)"
    );
}

/// (Z1-2): conflict determinism — when a block defines BOTH `color` and
/// `colors-custom`, startup keeps the scheme and never loads the palette
/// (`apply_profile_overrides` skips colors-custom when color is present).
/// The live-reload field layer must match: no palette, scheme applied.
#[test]
fn rebuild_scene_custom_block_color_beats_colors_custom() {
    let mut cfg = HashMap::new();
    cfg.insert("colors-custom.p1.bg".to_string(), "#0a0a0a".to_string());
    cfg.insert(
        "colors-custom.p1.rain".to_string(),
        "#00ff41,#00b32d,#005c17".to_string(),
    );
    cfg.insert(
        "scene-custom.test-scene.color".to_string(),
        "green".to_string(),
    );
    cfg.insert(
        "scene-custom.test-scene.colors-custom".to_string(),
        "p1".to_string(),
    );
    let new = rebuild_cloud_config(&minimal_cloud_config(), &cfg);
    assert_eq!(
        new.color_scheme,
        crate::runtime::ColorScheme::Green,
        "block color field must apply"
    );
    assert!(
        new.custom_palette.is_none(),
        "block colors-custom must be skipped when color is present (startup parity)"
    );
}

/// (Z1-2): conflict determinism — `charset` beats `charset-custom` inside a
/// block (mirrors the startup skip rule in `apply_profile_overrides`).
#[test]
fn rebuild_scene_custom_block_charset_beats_charset_custom() {
    let mut cfg = HashMap::new();
    cfg.insert("charset-custom.zen2.set".to_string(), "ABCDEF".to_string());
    cfg.insert(
        "scene-custom.test-scene.charset".to_string(),
        "retro".to_string(),
    );
    cfg.insert(
        "scene-custom.test-scene.charset-custom".to_string(),
        "zen2".to_string(),
    );
    let new = rebuild_cloud_config(&minimal_cloud_config(), &cfg);
    assert_eq!(
        new.charset_preset, "retro",
        "block charset field must win over charset-custom (startup parity)"
    );
    assert_eq!(
        new.chars,
        crate::charset::build_chars(
            crate::charset::Charset::BOXDRAW,
            &new.user_ranges,
            new.def_ascii
        ),
        "chars must come from the charset field, not charset-custom"
    );
}

// ── v80.0.0-beta.2: base-scene is REMOVED (inert keys) ────────────────
// The `base-scene` field is no longer parsed (unknown key upstream, with
// a config_hints migration hint). These tests lock the inertness: a
// hand-built cfg map carrying a base-scene key must have NO effect —
// the block's own (complete) field set is the only layer.

#[test]
fn rebuild_base_scene_key_is_inert_for_speed() {
    let mut cfg = HashMap::new();
    cfg.insert(
        "scene-custom.test-scene.base-scene".to_string(),
        "cinematic".to_string(),
    );
    let mut base = minimal_cloud_config();
    base.speed = 20.0;
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.speed, 20.0,
        "base-scene key must be inert (removed in v80.0.0-beta.2)"
    );
}

#[test]
fn rebuild_base_scene_key_is_inert_for_color() {
    let mut cfg = HashMap::new();
    cfg.insert(
        "scene-custom.test-scene.base-scene".to_string(),
        "cinematic".to_string(),
    );
    let base = minimal_cloud_config();
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.color_scheme,
        crate::runtime::ColorScheme::NeonPurple,
        "base-scene key must be inert (removed in v80.0.0-beta.2)"
    );
}

#[test]
fn rebuild_base_scene_key_is_inert_for_glitch() {
    let mut cfg = HashMap::new();
    cfg.insert(
        "scene-custom.test-scene.base-scene".to_string(),
        "cinematic".to_string(),
    );
    let base = cfg2base();
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.glitch_level,
        crate::config::GlitchLevel::None,
        "base-scene key must be inert (removed in v80.0.0-beta.2)"
    );
    assert!(!new.glitch_enabled);
}

/// (Z1-4): switching the config `scene` key away from a palette-owning
/// custom scene must clear the stale custom palette — create_cloud applies
/// the palette after the scheme, so a lingering palette made the scene
/// switch a visual no-op for color.
#[test]
fn rebuild_scene_switch_clears_stale_custom_palette() {
    let mut cfg = HashMap::new();
    cfg.insert("scene".to_string(), "cinematic".to_string());
    let mut base = minimal_cloud_config();
    base.custom_palette = Some(crate::palette::Palette {
        colors: vec![crossterm::style::Color::Rgb {
            r: 0,
            g: 255,
            b: 65,
        }],
        bg: None,
    });
    base.custom_palette_name = Some("p1".to_string());
    let new = rebuild_cloud_config(&base, &cfg);
    assert!(
        new.custom_palette.is_none(),
        "stale custom palette must be cleared on scene switch"
    );
    assert!(new.custom_palette_name.is_none());
    assert_eq!(
        new.color_scheme,
        crate::runtime::ColorScheme::EnergyZen,
        "cinematic's energy-zen scheme must actually take effect"
    );
}

// ── Z-master-2-v2: CLI intent preservation for config keys ────────────

/// (Z2-1, v80.0.0-beta.1 rewrite): config `bold` key PRESENT wins over the CLI
/// `--bold` lock at runtime (temporal precedence). The CLI value is the
/// fallback when the key is commented out — pinned in
/// tests_cli_fallback.rs (`fallback_bold_key_absent_keeps_cli_lock`).
#[test]
fn rebuild_bold_key_overrides_cli_lock_when_present() {
    let mut cfg = HashMap::new();
    cfg.insert("bold".to_string(), "2".to_string());
    let mut base = minimal_cloud_config();
    base.bold_mode = crate::runtime::BoldMode::Off;
    base.cli_explicit.bold = true;
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.bold_mode,
        crate::runtime::BoldMode::All,
        "config bold key present must override the CLI --bold lock (v80.0.0-beta.1)"
    );
}

/// (Z2-1, v80.0.0-beta.1 rewrite): config `shading-mode` key PRESENT wins over
/// the CLI lock at runtime; the CLI value is the fallback on absence.
#[test]
fn rebuild_shading_mode_key_overrides_cli_lock_when_present() {
    let mut cfg = HashMap::new();
    cfg.insert("shading-mode".to_string(), "1".to_string());
    let mut base = minimal_cloud_config();
    base.shading_mode = crate::runtime::ShadingMode::Random;
    base.cli_explicit.shading_mode = true;
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.shading_mode,
        crate::runtime::ShadingMode::DistanceFromHead,
        "config shading-mode key present must override the CLI lock (v80.0.0-beta.1)"
    );
}

/// (Z2-1, v80.0.0-beta.1 rewrite): config `color-bg` key PRESENT wins over the
/// CLI lock at runtime; the CLI value is the fallback on absence.
#[test]
fn rebuild_color_bg_key_overrides_cli_lock_when_present() {
    let mut cfg = HashMap::new();
    cfg.insert("color-bg".to_string(), "black".to_string());
    let mut base = minimal_cloud_config();
    base.default_bg = true;
    base.cli_explicit.color_bg = true;
    let new = rebuild_cloud_config(&base, &cfg);
    assert!(
        !new.default_bg,
        "config color-bg key present must override the CLI --color-bg lock (v80.0.0-beta.1)"
    );
}

/// (Z2-2, v80.0.0-beta.1 rewrite): a config `color` key switching to a builtin
/// now CLEARS a CLI-owned custom palette (`--colors-custom`) — the key
/// is the most recent user intent. The palette RETURNS when the key is
/// commented back out (base carries the locked palette) — pinned in
/// tests_cli_fallback.rs (`fallback_color_key_absent_restores_cli_palette`).
/// Startup still checks `--colors-custom` FIRST (CLI > config at
/// startup — the temporal inversion is runtime-only).
#[test]
fn rebuild_color_key_clears_cli_colors_custom_palette_when_present() {
    let mut cfg = HashMap::new();
    cfg.insert("color".to_string(), "snow".to_string());
    let mut base = minimal_cloud_config();
    base.custom_palette = Some(crate::palette::Palette {
        colors: vec![crossterm::style::Color::Rgb {
            r: 0,
            g: 255,
            b: 65,
        }],
        bg: None,
    });
    base.custom_palette_name = Some("p1".to_string());
    base.cli_explicit.colors_custom = true;
    let new = rebuild_cloud_config(&base, &cfg);
    assert!(
        new.custom_palette.is_none(),
        "config color key present must clear the CLI-owned palette (v80.0.0-beta.1)"
    );
    assert_eq!(new.color_scheme, crate::runtime::ColorScheme::Snow);
}

/// (Z2-3, v80.0.0-beta.1 rewrite): a config `scene` key PRESENT now replaces the
/// CLI-selected custom scene (`--scene-custom`) — the key is the most
/// recent user intent. The custom scene RETURNS when the key is
/// commented back out (base.scene_custom_name is never cleared — pinned
/// in tests_cli_fallback.rs,
/// `fallback_scene_key_absent_restores_cli_scene_custom`).
#[test]
fn rebuild_scene_key_replaces_cli_scene_custom_when_present() {
    let mut cfg = HashMap::new();
    cfg.insert("scene".to_string(), "cinematic".to_string());
    let mut base = minimal_cloud_config();
    base.cli_explicit.scene_custom = true;
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.scene_name, "cinematic",
        "config scene key present must replace the CLI --scene-custom selection (v80.0.0-beta.1)"
    );
    assert_eq!(
        new.scene_custom_name, None,
        "switching to a builtin scene clears the custom-scene tracker (startup parity)"
    );
    assert_eq!(
        new.color_scheme,
        crate::runtime::ColorScheme::EnergyZen,
        "cinematic's energy-zen default applies"
    );
}

// ── v80.0.0-beta.2: removed style fields are inert in blocks ──────────
// `bold` / `shading-mode` are no longer scene-custom fields (top-level
// keys only). These tests lock the inertness for hand-built cfg maps.

#[test]
fn rebuild_scene_custom_bold_field_is_inert() {
    let mut cfg = HashMap::new();
    cfg.insert("scene-custom.test-scene.bold".to_string(), "2".to_string());
    let mut base = minimal_cloud_config();
    base.bold_mode = crate::runtime::BoldMode::Off;
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.bold_mode,
        crate::runtime::BoldMode::Off,
        "block bold key must be inert (removed in v80.0.0-beta.2; use the top-level bold key)"
    );
}

#[test]
fn rebuild_scene_custom_shading_field_is_inert() {
    let mut cfg = HashMap::new();
    cfg.insert(
        "scene-custom.test-scene.shading-mode".to_string(),
        "1".to_string(),
    );
    let mut base = minimal_cloud_config();
    base.shading_mode = crate::runtime::ShadingMode::Random;
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.shading_mode,
        crate::runtime::ShadingMode::Random,
        "block shading-mode key must be inert (removed in v80.0.0-beta.2; use the top-level key)"
    );
}

/// (Z2-4): build_cli_explicit must track the five new flags from real
/// argv (bold, shading-mode, color-bg, colors-custom, scene-custom).
#[test]
fn build_cli_explicit_tracks_z_master_2_v2_flags() {
    use crate::config::Args;
    let matches = <Args as clap::CommandFactory>::command()
        .try_get_matches_from([
            "cosmostrix",
            "--bold",
            "0",
            "--shading-mode",
            "1",
            "--color-bg",
            "black",
            "--colors-custom",
            "p1",
            "--scene-custom",
            "my-scene",
        ])
        .unwrap();
    let (_, cli) = crate::cli::cli_explicit::build_cli_explicit(&matches);
    assert!(cli.bold, "--bold must be tracked");
    assert!(cli.shading_mode, "--shading-mode must be tracked");
    assert!(cli.color_bg, "--color-bg must be tracked");
    assert!(cli.colors_custom, "--colors-custom must be tracked");
    assert!(cli.scene_custom, "--scene-custom must be tracked");
}

/// (Z2-4): the five new flags must NOT be flagged explicit when absent
/// from argv (default clap value sources must not leak into the tracker).
#[test]
fn build_cli_explicit_absent_flags_stay_false() {
    use crate::config::Args;
    let matches = <Args as clap::CommandFactory>::command()
        .try_get_matches_from(["cosmostrix"])
        .unwrap();
    let (_, cli) = crate::cli::cli_explicit::build_cli_explicit(&matches);
    assert!(!cli.bold);
    assert!(!cli.shading_mode);
    assert!(!cli.color_bg);
    assert!(!cli.colors_custom);
    assert!(!cli.scene_custom);
}

// ── v80.0.0-beta.2 (S-master-HUNT): lock-owned tracker — per-field CLI gates ──
// The tracker is LOCK-owned when the startup snapshot selected the custom
// scene (`--scene <custom>` / `--scene-custom`) or when
// `restore_locked_scene_family` rolled the family back after the config
// `scene`/`ambient.*` overlay lifted. The block layer still re-applies
// (live block EDITS keep working for non-shadowed dimensions) but every
// dimension the user pinned with an explicit CLI flag keeps its LOCKED
// startup value — the startup resolution already shadowed the block there.
// Owner bug this pins: `--scene tron_legacy -c test -C test` + comment out
// `scene`/`ambient.*` -> charset/color must come back to the CLI setup,
// not stay stuck on the block values.

/// Lock-owned tracker: a CLI-locked field (charset) survives the block
/// layer; non-locked fields (speed) still apply (block-edit feature).
#[test]
fn rebuild_lock_owned_tracker_cli_locked_charset_survives_block_layer() {
    let mut cfg = HashMap::new();
    cfg.insert(
        "scene-custom.test-scene.charset-custom".to_string(),
        "test-scene".to_string(),
    );
    cfg.insert(
        "charset-custom.test-scene.set".to_string(),
        "01".to_string(),
    );
    cfg.insert(
        "scene-custom.test-scene.speed".to_string(),
        "40".to_string(),
    );
    let mut base = minimal_cloud_config();
    base.scene_custom_config_owned = false; // lock-owned (startup/restore)
    base.charset_preset = "test".to_string(); // CLI -C test locked value
    base.cli_explicit.charset = true;
    base.speed = 12.0;
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.charset_preset, "test",
        "lock-owned tracker: CLI -C lock must survive the block layer"
    );
    assert_eq!(
        new.speed, 40.0,
        "lock-owned tracker: non-locked block fields still apply (block-edit feature)"
    );
}

/// Lock-owned tracker: a CLI-locked palette (-c test) survives the block's
/// colors-custom reference — the owner bug-2 core scenario.
#[test]
fn rebuild_lock_owned_tracker_cli_locked_palette_survives_block_layer() {
    let mut cfg = HashMap::new();
    cfg.insert("colors-custom.p1.bg".to_string(), "#0a0a0a".to_string());
    cfg.insert(
        "colors-custom.p1.rain".to_string(),
        "#00ff41,#00b32d,#005c17".to_string(),
    );
    cfg.insert(
        "scene-custom.test-scene.colors-custom".to_string(),
        "p1".to_string(),
    );
    let mut base = minimal_cloud_config();
    base.scene_custom_config_owned = false; // lock-owned (startup/restore)
    base.cli_explicit.color = true;
    base.custom_palette = Some(crate::palette::Palette {
        colors: vec![crossterm::style::Color::Rgb {
            r: 0,
            g: 255,
            b: 65,
        }],
        bg: None,
    });
    base.custom_palette_name = Some("test".to_string()); // CLI -c test
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.custom_palette_name.as_deref(),
        Some("test"),
        "lock-owned tracker: CLI -c palette must survive the block's colors-custom field (owner bug 2)"
    );
}

/// Config-owned tracker (the ambient-scene sync writes it): the same
/// CLI-locked palette IS overridden by the block — ambient selection is
/// runtime config intent (S-master-LOGIC-3).
#[test]
fn rebuild_config_owned_tracker_block_overrides_cli_palette() {
    let mut cfg = HashMap::new();
    cfg.insert("colors-custom.p1.bg".to_string(), "#0a0a0a".to_string());
    cfg.insert(
        "colors-custom.p1.rain".to_string(),
        "#00ff41,#00b32d,#005c17".to_string(),
    );
    cfg.insert(
        "scene-custom.test-scene.colors-custom".to_string(),
        "p1".to_string(),
    );
    let mut base = minimal_cloud_config();
    base.scene_custom_config_owned = true; // ambient-synced / scene-key selected
    base.cli_explicit.color = true;
    base.custom_palette_name = Some("test".to_string());
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.custom_palette_name.as_deref(),
        Some("p1"),
        "config-owned tracker: the block layer wins over the CLI lock (ambient/config selection)"
    );
}

/// The restore path's verbatim contract at the rebuild level: after
/// `restore_locked_scene_family` (base reset to the startup snapshot with
/// scene_custom_config_owned = false), a rebuild from a map with the
/// scene key REMOVED must keep the restored family — the tail block must
/// not re-derive the block's fields over the lock (owner bug 2).
#[test]
fn rebuild_after_restore_keeps_locked_startup_family_verbatim() {
    // Simulate the owner's exact bug-2 shape: startup resolved
    // scene=tron_legacy (custom), charset=test (CLI -C), palette=test
    // (CLI -c). The config map now has the block but NO `scene` key and
    // no ambient entries (both commented out).
    let mut cfg = HashMap::new();
    cfg.insert(
        "scene-custom.tron_legacy.charset-custom".to_string(),
        "tron_legacy".to_string(),
    );
    cfg.insert(
        "charset-custom.tron_legacy.set".to_string(),
        "01<>|=".to_string(),
    );
    cfg.insert(
        "scene-custom.tron_legacy.colors-custom".to_string(),
        "tron_legacy".to_string(),
    );
    cfg.insert(
        "colors-custom.tron_legacy.bg".to_string(),
        "#020808".to_string(),
    );
    cfg.insert(
        "colors-custom.tron_legacy.rain".to_string(),
        "#00ffff,#00aaff".to_string(),
    );
    cfg.insert(
        "scene-custom.tron_legacy.speed".to_string(),
        "8".to_string(),
    );
    cfg.insert("scene-custom.tron_legacy.fps".to_string(), "75".to_string());
    let mut base = minimal_cloud_config();
    base.scene_name = "tron_legacy".to_string();
    base.scene_custom_name = Some("tron_legacy".to_string());
    base.scene_custom_config_owned = false; // restored lock
    base.charset_preset = "test".to_string(); // CLI -C test
    base.cli_explicit.charset = true;
    base.custom_palette_name = Some("test".to_string()); // CLI -c test
    base.cli_explicit.color = true;
    base.speed = 8.0; // block speed baked at startup (no CLI flag)
    let new = rebuild_cloud_config(&base, &cfg);
    assert_eq!(
        new.charset_preset, "test",
        "restore: charset must stay the CLI-locked startup value"
    );
    assert_eq!(
        new.custom_palette_name.as_deref(),
        Some("test"),
        "restore: palette must stay the CLI-locked startup value"
    );
    assert_eq!(
        new.speed, 8.0,
        "restore: non-locked block fields keep the baked startup value"
    );
    assert_eq!(new.scene_name, "tron_legacy");
}
