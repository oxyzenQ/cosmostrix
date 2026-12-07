// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! scene_custom tests, extracted from inline `mod tests { ... }` block.
//!
//! Uses `use super::*;` to access parent's private items unchanged.
//!
//! v80.0.0-beta.2 (S-master-LOGIC-3) + NIGHT-research-5: the schema is
//! seven required dimensions (rain, color|colors-custom,
//! charset|charset-custom, fps, speed, density, glitch-level);
//! base-scene/bold/shading-mode/async-mode are removed. These tests pin
//! the contract, including the per-block rain style selection.

#[test]
fn scene_custom_keys_are_recognized() {
    // v80.0.0-beta.2: `base-scene` is REMOVED — custom scenes are complete
    // self-contained profiles with no built-in inheritance. The legacy
    // `preset` field remains removed.
    assert!(!is_scene_custom_config_key(
        "scene-custom.hacker-mode.base-scene"
    ));
    assert!(!is_scene_custom_config_key(
        "scene-custom.hacker-mode.preset"
    ));
    assert!(is_scene_custom_config_key(
        "scene-custom.nightcore.glitch-level"
    ));
    assert!(is_scene_custom_config_key(
        "scene-custom.nightcore.colors-custom"
    ));
    assert!(is_scene_custom_config_key(
        "scene-custom.nightcore.charset-custom"
    ));
    assert!(!is_scene_custom_config_key(
        "scene-custom.hacker-mode.unknown"
    ));
    assert!(!is_scene_custom_config_key("scene-custom..base"));
    assert!(!is_scene_custom_config_key("profile.nightcore.base"));
    // v80.0.0-beta.2 removal lock: density-map is no longer a valid
    // scene-custom field (the burden function was retired).
    assert!(!is_scene_custom_config_key(
        "scene-custom.hacker-mode.density-map"
    ));
}

#[test]
fn collect_custom_scenes_groups_fields_by_name() {
    let cfg = HashMap::from([
        (
            "scene-custom.hacker-mode.color".to_string(),
            "green".to_string(),
        ),
        ("scene-custom.nightcore.speed".to_string(), "24".to_string()),
    ]);
    let scenes = collect_custom_scenes(&cfg);
    assert_eq!(scenes.len(), 2);
    assert_eq!(scenes["hacker-mode"].color.as_deref(), Some("green"));
    assert_eq!(scenes["nightcore"].speed.as_deref(), Some("24"));
}

#[test]
fn collect_custom_scenes_ignores_profile_keys() {
    let cfg = HashMap::from([
        (
            "profile.nightcore.color".to_string(),
            "monolith".to_string(),
        ),
        (
            "scene-custom.nightcore.color".to_string(),
            "purple".to_string(),
        ),
    ]);
    let scenes = collect_custom_scenes(&cfg);
    assert_eq!(scenes.len(), 1);
    assert_eq!(scenes["nightcore"].color.as_deref(), Some("purple"));
}

#[test]
fn validate_custom_scene_name_accepts_valid() {
    assert_eq!(
        validate_custom_scene_name("hacker-mode").unwrap(),
        "hacker-mode"
    );
    assert_eq!(
        validate_custom_scene_name("Nightcore_42").unwrap(),
        "nightcore_42"
    );
}

#[test]
fn validate_custom_scene_name_rejects_invalid() {
    assert!(validate_custom_scene_name("").is_err());
    assert!(validate_custom_scene_name("with space").is_err());
    assert!(validate_custom_scene_name("dot.name").is_err());
}

#[test]
fn scene_custom_namespace_constant_matches_prefix() {
    assert_eq!(SCENE_CUSTOM_NAMESPACE, "scene-custom");
}

// ── resolve_rain_style (NIGHT-research-5: custom scenes pick the rain
// style via the block's `rain` field; fallback is Glyph) ──

#[test]
fn resolve_rain_style_builtin_scene_returns_its_rain_style() {
    // Monolith is the canonical Monolith-rain built-in.
    let cfg = HashMap::new();
    let rs = resolve_rain_style(Some("monolith"), &cfg);
    assert_eq!(rs, crate::rain_style::RainStyle::Monolith);
}

#[test]
fn resolve_rain_style_custom_scene_with_rain_field_returns_it() {
    // NIGHT-research-5 core contract: a custom scene's `rain` field
    // selects the rain style. The owner's canonical example is
    // `rain = "lorenz"` — it must resolve to the Lorenz style, not the
    // Glyph fallback.
    let cfg = HashMap::from([(
        "scene-custom.hacker-mode.rain".to_string(),
        "lorenz".to_string(),
    )]);
    let rs = resolve_rain_style(Some("hacker-mode"), &cfg);
    assert_eq!(rs, crate::rain_style::RainStyle::Lorenz);
}

#[test]
fn resolve_rain_style_custom_scene_rain_field_accepts_all_styles() {
    // Every canonical label must round-trip through the block's `rain`
    // field (glyph, monolith, vortex, flux, lorenz, dragon, physarum) —
    // the same set RainStyle::from_label accepts and the HUD row 19
    // renders. Guards against a future style landing without its
    // scene-custom label wiring.
    let cases = [
        ("glyph", crate::rain_style::RainStyle::Glyph),
        ("monolith", crate::rain_style::RainStyle::Monolith),
        ("vortex", crate::rain_style::RainStyle::Vortex),
        ("flux", crate::rain_style::RainStyle::Flux),
        ("lorenz", crate::rain_style::RainStyle::Lorenz),
        ("dragon", crate::rain_style::RainStyle::Dragon),
        ("physarum", crate::rain_style::RainStyle::Physarum),
    ];
    for (label, expected) in cases {
        let cfg = HashMap::from([("scene-custom.any-scene.rain".to_string(), label.to_string())]);
        let rs = resolve_rain_style(Some("any-scene"), &cfg);
        assert_eq!(
            rs, expected,
            "rain = '{label}' must resolve to {expected:?}"
        );
    }
}

#[test]
fn resolve_rain_style_custom_scene_rain_label_is_case_insensitive() {
    // resolve_rain_style normalizes the scene name to lowercase before
    // building the lookup key, and RainStyle::from_label is
    // case-insensitive — "Monolith" in the block must still resolve.
    let cfg = HashMap::from([(
        "scene-custom.hacker-mode.rain".to_string(),
        "Monolith".to_string(),
    )]);
    let rs = resolve_rain_style(Some("HACKER-MODE"), &cfg);
    assert_eq!(rs, crate::rain_style::RainStyle::Monolith);
}

#[test]
fn resolve_rain_style_custom_scene_invalid_rain_label_falls_back_to_glyph() {
    // A typo'd label (e.g. the retired "ripple") must fall back to
    // Glyph instead of failing — startup already warned via
    // apply_profile_overrides, strict validation rejects it earlier
    // in the normal flow, and this is the defense-in-depth default.
    let cfg = HashMap::from([(
        "scene-custom.hacker-mode.rain".to_string(),
        "ripple".to_string(),
    )]);
    let rs = resolve_rain_style(Some("hacker-mode"), &cfg);
    assert_eq!(rs, crate::rain_style::RainStyle::Glyph);
}

#[test]
fn resolve_rain_style_custom_scene_without_rain_field_defaults_to_glyph() {
    // v80.0.0-beta.2: base-scene inheritance removed — a custom scene
    // with NO `rain` field (even one whose legacy config still carries
    // a base-scene key, which the parser now rejects) resolves to
    // Glyph rain. The `rain` field is the ONLY way to pick a non-Glyph
    // style for a custom scene (NIGHT-research-5).
    let cfg = HashMap::from([
        (
            "scene-custom.afternoon.color".to_string(),
            "green".to_string(),
        ),
        (
            "scene-custom.afternoon.base-scene".to_string(),
            "monolith".to_string(),
        ),
    ]);
    let rs = resolve_rain_style(Some("afternoon"), &cfg);
    assert_eq!(rs, crate::rain_style::RainStyle::Glyph);
}

#[test]
fn resolve_rain_style_none_name_defaults_to_glyph() {
    let cfg = HashMap::new();
    let rs = resolve_rain_style(None, &cfg);
    assert_eq!(rs, crate::rain_style::RainStyle::Glyph);
}

#[test]
fn resolve_rain_style_unknown_name_defaults_to_glyph() {
    let cfg = HashMap::new();
    let rs = resolve_rain_style(Some("no-such-scene"), &cfg);
    assert_eq!(rs, crate::rain_style::RainStyle::Glyph);
}

// ── RainStyle label API (NIGHT-research-5: the `rain` field surface) ──
//
// from_label / valid_labels_hint / as_str form the label round-trip the
// scene-custom `rain` field, the HUD row 19, and --list-scenes all share.

#[test]
fn rain_style_from_label_accepts_every_canonical_label() {
    use crate::rain_style::RainStyle;
    let cases = [
        ("glyph", RainStyle::Glyph),
        ("monolith", RainStyle::Monolith),
        ("vortex", RainStyle::Vortex),
        ("flux", RainStyle::Flux),
        ("lorenz", RainStyle::Lorenz),
        ("dragon", RainStyle::Dragon),
        ("physarum", RainStyle::Physarum),
    ];
    for (label, expected) in cases {
        assert_eq!(
            RainStyle::from_label(label),
            Some(expected),
            "from_label('{label}') must resolve"
        );
    }
}

#[test]
fn rain_style_from_label_is_case_insensitive_and_trims() {
    use crate::rain_style::RainStyle;
    assert_eq!(RainStyle::from_label("Lorenz"), Some(RainStyle::Lorenz));
    assert_eq!(RainStyle::from_label("  VORTEX "), Some(RainStyle::Vortex));
}

#[test]
fn rain_style_from_label_rejects_invalid_and_retired_labels() {
    use crate::rain_style::RainStyle;
    // Retired label (task-19 replaced ripple with flux) and typos must
    // return None so the caller can render the valid-labels hint.
    for bad in ["ripple", "lorenzz", "", "glyph2", "unknown"] {
        assert_eq!(
            RainStyle::from_label(bad),
            None,
            "from_label('{bad}') must be None"
        );
    }
}

#[test]
fn rain_style_as_str_round_trips_through_from_label() {
    use crate::rain_style::RainStyle;
    for style in [
        RainStyle::Glyph,
        RainStyle::Monolith,
        RainStyle::Vortex,
        RainStyle::Flux,
        RainStyle::Lorenz,
        RainStyle::Dragon,
        RainStyle::Physarum,
    ] {
        let label = style.as_str();
        assert_eq!(
            RainStyle::from_label(label),
            Some(style),
            "as_str()->from_label() must round-trip for {label}"
        );
    }
}

#[test]
fn rain_style_valid_labels_hint_lists_all_seven_labels() {
    // The hint is rendered in warn_invalid messages and config hints —
    // it must name every label from_label accepts (and must NOT name
    // the retired ripple).
    let hint = crate::rain_style::RainStyle::valid_labels_hint();
    for label in [
        "glyph", "monolith", "vortex", "flux", "lorenz", "dragon", "physarum",
    ] {
        assert!(
            hint.contains(label),
            "valid_labels_hint must list '{label}', got: {hint}"
        );
    }
    assert!(
        !hint.contains("ripple"),
        "valid_labels_hint must not list the retired ripple, got: {hint}"
    );
}

#[test]
fn override_fields_match_v80_beta2_schema() {
    // v80.0.0-beta.2 (S-master-LOGIC-3) + NIGHT-research-5: exactly the
    // seven scene-family dimensions. base-scene/bold/shading-mode/
    // async-mode/monolith-size/color-bg are REMOVED; `preset` remains
    // removed.
    for field in &[
        "rain",
        "color",
        "colors-custom",
        "charset",
        "charset-custom",
        "fps",
        "speed",
        "density",
        "glitch-level",
    ] {
        assert!(
            PROFILE_FIELDS.contains(field),
            "PROFILE_FIELDS must include '{field}'"
        );
        assert!(
            SCENE_CUSTOM_FIELDS.contains(field),
            "SCENE_CUSTOM_FIELDS must include '{field}'"
        );
    }
    for removed in &[
        "base-scene",
        "bold",
        "shading-mode",
        "async-mode",
        "monolith-size",
        "color-bg",
        "preset",
        "atmosphere-regime",
        "nonexistent-field",
    ] {
        assert!(
            !PROFILE_FIELDS.contains(removed),
            "PROFILE_FIELDS must NOT include '{removed}' (removed in v80.0.0-beta.2)"
        );
        assert!(
            !SCENE_CUSTOM_FIELDS.contains(removed),
            "SCENE_CUSTOM_FIELDS must NOT include '{removed}'"
        );
    }
}

#[test]
fn list_custom_scenes_text_renders_plain_names() {
    // v80.0.0-beta.2: no base-scene annotation — custom scenes are
    // self-contained. Every entry renders as just `name`.
    let cfg = HashMap::from([
        ("scene-custom.alpha.color".to_string(), "storm".to_string()),
        ("scene-custom.beta.color".to_string(), "neon".to_string()),
    ]);
    let scenes = collect_custom_scenes(&cfg);
    let text = list_custom_scenes_text(&scenes, &std::collections::HashMap::new());
    assert!(text.contains("alpha"), "list must include alpha: {text}");
    assert!(text.contains("beta"), "list must include beta: {text}");
    assert!(
        !text.contains("(base:"),
        "no base annotation may render post-removal: {text}"
    );
}

#[test]
fn list_custom_scenes_text_escapes_control_bytes_in_scene_name() {
    // NIGHT-cybersecurity-1, two layers:
    // (1) SOURCE: collect_custom_scenes rejects hostile names —
    //     is_scene_custom_config_key runs is_valid_profile_name, so an
    //     ESC-bearing scene name never enters the listing map.
    // (2) SINK: list_custom_scenes_text still escapes whatever it is
    //     handed — defense-in-depth so a future collector change cannot
    //     silently reopen the shared-config injection class.
    let hostile_name = "evil\u{1b}]52;c;a2V5"; // OSC 52 clipboard probe
    let cfg = HashMap::from([(
        format!("scene-custom.{hostile_name}.color"),
        "storm".to_string(),
    )]);
    let scenes = collect_custom_scenes(&cfg);
    assert!(
        scenes.is_empty(),
        "source layer: hostile name must be rejected by the collector"
    );
    // Sink layer: a synthetic map (as if a future collector regressed)
    // must still render the control byte as a visible literal.
    let mut synthetic = std::collections::BTreeMap::new();
    synthetic.insert(
        hostile_name.to_string(),
        crate::scene_custom::UserProfile::default(),
    );
    let text = list_custom_scenes_text(&synthetic, &std::collections::HashMap::new());
    assert!(
        !text.chars().any(|c| c != '\n' && c.is_control()),
        "raw control byte leaked into --list-scenes output: {text:?}"
    );
    assert!(
        text.contains("\\u001b"),
        "ESC must render as the visible \\u001b literal: {text:?}"
    );
}

#[test]
fn show_custom_scene_text_escapes_control_bytes_in_name_and_values() {
    // NIGHT-cybersecurity-1: the seven field values (rain, color, ...)
    // are raw config VALUES, and the displayed name is a raw config key.
    // The S-night-R4 probe shape (`rain = "glyph<ESC>[2Jx"`) must render
    // as visible literals through --show-scene — never as live escapes.
    let cfg = HashMap::from([
        (
            "scene-custom.evil.rain".to_string(),
            "glyph\u{1b}[2Jx".to_string(),
        ),
        (
            "scene-custom.evil.color".to_string(),
            "green\u{7}".to_string(),
        ),
    ]);
    let scenes = collect_custom_scenes(&cfg);
    let text = show_custom_scene_text("evil\u{1b}]0;pwned", &scenes["evil"]);
    assert!(
        !text.chars().any(|c| c != '\n' && c.is_control()),
        "raw control byte leaked into --show-scene output: {text:?}"
    );
    assert!(
        text.contains("\\u001b") && text.contains("\\u0007"),
        "ESC and BEL must render as visible literals: {text:?}"
    );
}

#[test]
fn show_custom_scene_text_includes_fields_and_usage() {
    let cfg = HashMap::from([
        (
            "scene-custom.hacker-mode.rain".to_string(),
            "lorenz".to_string(),
        ),
        (
            "scene-custom.hacker-mode.color".to_string(),
            "green".to_string(),
        ),
        (
            "scene-custom.hacker-mode.charset".to_string(),
            "hacker".to_string(),
        ),
        ("scene-custom.hacker-mode.fps".to_string(), "60".to_string()),
        (
            "scene-custom.hacker-mode.speed".to_string(),
            "24".to_string(),
        ),
        (
            "scene-custom.hacker-mode.density".to_string(),
            "1.2".to_string(),
        ),
        (
            "scene-custom.hacker-mode.glitch-level".to_string(),
            "intense".to_string(),
        ),
    ]);
    let scenes = collect_custom_scenes(&cfg);
    let scene = &scenes["hacker-mode"];
    let text = show_custom_scene_text("hacker-mode", scene);
    assert!(
        text.contains("Custom scene: hacker-mode"),
        "header missing: {text}"
    );
    // NIGHT-research-5: `rain` field renders first (above color).
    assert!(
        text.contains("rain               = lorenz"),
        "rain field missing (NIGHT-research-5): {text}"
    );
    assert!(
        text.contains("color              = green"),
        "color field missing: {text}"
    );
    assert!(
        text.contains("charset            = hacker"),
        "charset field missing: {text}"
    );
    assert!(
        text.contains("speed              = 24"),
        "speed field missing: {text}"
    );
    assert!(
        text.contains("cosmostrix --scene-custom hacker-mode"),
        "usage hint missing: {text}"
    );
    // Complete block — no incompleteness warning may render.
    assert!(
        !text.contains("incomplete"),
        "complete block must not warn: {text}"
    );
}

#[test]
fn show_custom_scene_text_handles_empty_scene() {
    let scene = UserProfile::default();
    let text = show_custom_scene_text("empty", &scene);
    assert!(
        text.contains("no fields set"),
        "empty scene must say so: {text}"
    );
    // v80.0.0-beta.2: an empty block is INCOMPLETE — the display warns
    // with the missing-dimension list (completeness is a hard contract).
    assert!(
        text.contains("incomplete"),
        "empty scene must warn incomplete: {text}"
    );
}

#[test]
fn show_custom_scene_text_warns_on_partial_block() {
    let cfg = HashMap::from([(
        "scene-custom.partial.color".to_string(),
        "green".to_string(),
    )]);
    let scenes = collect_custom_scenes(&cfg);
    let text = show_custom_scene_text("partial", &scenes["partial"]);
    assert!(
        text.contains("incomplete"),
        "partial block must warn: {text}"
    );
    assert!(
        text.contains("missing rain"),
        "warning must name the missing rain field (NIGHT-research-5): {text}"
    );
    assert!(
        text.contains("charset|charset-custom"),
        "warning must name the missing pair: {text}"
    );
}

// ── scene-custom field allowlist / forbidden-field tests ──

#[test]
fn is_scene_custom_config_key_rejects_removed_style_fields() {
    // v80.0.0-beta.2 (S-master-LOGIC-3): base-scene/bold/shading-mode/
    // async-mode are REMOVED from the schema — the parser rejects the
    // keys (unknown key + config_hints migration hint).
    for field in &[
        "base-scene",
        "bold",
        "shading-mode",
        "async-mode",
        "monolith-size",
        "color-bg",
        "ambient",
        "crystal-dragon",
        "intro",
        "density-map",
    ] {
        let key = format!("scene-custom.test.{field}");
        assert!(
            !is_scene_custom_config_key(&key),
            "is_scene_custom_config_key must REJECT '{key}' (removed/forbidden in v80.0.0-beta.2)"
        );
    }
}

#[test]
fn collect_custom_scenes_silently_drops_removed_fields() {
    // Removed fields are filtered out by is_scene_custom_config_key, so
    // collect_custom_scenes never sees them — the six surviving
    // dimensions parse normally.
    let cfg = HashMap::from([
        ("scene-custom.test.color".to_string(), "green".to_string()),
        ("scene-custom.test.bold".to_string(), "1".to_string()),
        (
            "scene-custom.test.shading-mode".to_string(),
            "1".to_string(),
        ),
        (
            "scene-custom.test.async-mode".to_string(),
            "true".to_string(),
        ),
    ]);
    let scenes = collect_custom_scenes(&cfg);
    let scene = &scenes["test"];
    assert_eq!(scene.color.as_deref(), Some("green"));
    // The removed fields are not representable on UserProfile anymore
    // (compile-time guarantee) — the block counts as having ONLY color.
    let missing = missing_scene_custom_fields(scene);
    assert!(
        missing.contains(&"charset|charset-custom".to_string()),
        "charset pair must be missing: {missing:?}"
    );
}

// ── v80.0.0-beta.2 (S-master-LOGIC-3): completeness validation ──

#[test]
fn completeness_validation_accepts_a_complete_block() {
    let cfg = HashMap::from([
        ("scene-custom.full.rain".to_string(), "glyph".to_string()),
        ("scene-custom.full.color".to_string(), "green".to_string()),
        (
            "scene-custom.full.charset".to_string(),
            "hacker".to_string(),
        ),
        ("scene-custom.full.fps".to_string(), "90".to_string()),
        ("scene-custom.full.speed".to_string(), "12".to_string()),
        ("scene-custom.full.density".to_string(), "0.90".to_string()),
        (
            "scene-custom.full.glitch-level".to_string(),
            "none".to_string(),
        ),
    ]);
    assert!(
        validate_scene_custom_completeness(&cfg).is_ok(),
        "a completely filled block must pass"
    );
}

#[test]
fn completeness_validation_accepts_alternative_pair_keys() {
    // colors-custom / charset-custom satisfy the pair dimensions too.
    let cfg = HashMap::from([
        ("scene-custom.full.rain".to_string(), "monolith".to_string()),
        (
            "scene-custom.full.colors-custom".to_string(),
            "cyberpunk_2077".to_string(),
        ),
        (
            "scene-custom.full.charset-custom".to_string(),
            "cyberpunk_2077".to_string(),
        ),
        ("scene-custom.full.fps".to_string(), "12".to_string()),
        ("scene-custom.full.speed".to_string(), "12".to_string()),
        ("scene-custom.full.density".to_string(), "0.90".to_string()),
        (
            "scene-custom.full.glitch-level".to_string(),
            "none".to_string(),
        ),
    ]);
    assert!(
        validate_scene_custom_completeness(&cfg).is_ok(),
        "pair-alternative keys must satisfy completeness"
    );
}

#[test]
fn completeness_validation_rejects_a_partial_block() {
    // Only color + speed — the other five dimensions are missing.
    // NIGHT-research-5: `rain` is now also required (added to the
    // missing list).
    let cfg = HashMap::from([
        (
            "scene-custom.partial.color".to_string(),
            "green".to_string(),
        ),
        ("scene-custom.partial.speed".to_string(), "12".to_string()),
    ]);
    let err = validate_scene_custom_completeness(&cfg).unwrap_err();
    assert!(
        err.contains("scene-custom 'partial' is incomplete"),
        "error must name the block: {err}"
    );
    assert!(
        err.contains("missing rain, charset|charset-custom, fps, density, glitch-level"),
        "error must list the missing dimensions: {err}"
    );
}

#[test]
fn completeness_validation_reports_every_missing_dimension() {
    let cfg = HashMap::from([("scene-custom.bare.fps".to_string(), "60".to_string())]);
    let err = validate_scene_custom_completeness(&cfg).unwrap_err();
    for missing in &[
        "rain",
        "color|colors-custom",
        "charset|charset-custom",
        "speed",
        "density",
        "glitch-level",
    ] {
        assert!(err.contains(missing), "error must list '{missing}': {err}");
    }
    assert!(
        !err.contains("missing fps"),
        "fps IS set — must not be reported in the missing list: {err}"
    );
}

#[test]
fn completeness_validation_ok_when_no_blocks_exist() {
    assert!(validate_scene_custom_completeness(&HashMap::new()).is_ok());
}

#[test]
fn required_fields_hint_renders_the_seven_dimensions() {
    let hint = scene_custom_required_fields_hint();
    assert!(
        hint.contains("rain")
            && hint.contains("color|colors-custom")
            && hint.contains("charset|charset-custom")
            && hint.contains("fps")
            && hint.contains("speed")
            && hint.contains("density")
            && hint.contains("glitch-level"),
        "hint must render all seven dimensions: {hint}"
    );
}

// ── ambient_scene_fps (v80.0.0-beta.2: ambient scene owns fps) ──

#[test]
fn ambient_scene_fps_resolves_builtin_scene_default() {
    // storm declares fps 120 — a built-in ambient entry owns that fps.
    let fps = ambient_scene_fps("storm", &HashMap::new());
    assert_eq!(fps, Some(120.0));
}

#[test]
fn ambient_scene_fps_resolves_custom_block_field() {
    let cfg = HashMap::from([("scene-custom.cp77.fps".to_string(), "12".to_string())]);
    let fps = ambient_scene_fps("cp77", &cfg);
    assert_eq!(fps, Some(12.0));
}

#[test]
fn ambient_scene_fps_none_when_scene_declares_no_fps() {
    // A custom block without fps, or an unknown scene → None (leave
    // the current target untouched).
    let cfg = HashMap::from([("scene-custom.bare.color".to_string(), "green".to_string())]);
    assert_eq!(ambient_scene_fps("bare", &cfg), None);
    assert_eq!(ambient_scene_fps("no-such-scene", &cfg), None);
}

#[test]
fn ambient_scene_fps_rejects_out_of_range_block_fps() {
    // Defense-in-depth: strict validation rejects the config upstream,
    // but the resolver still range-gates so a hand-built map cannot
    // sneak an out-of-range target into the power manager.
    let cfg = HashMap::from([("scene-custom.broken.fps".to_string(), "999".to_string())]);
    assert_eq!(ambient_scene_fps("broken", &cfg), None);
}

#[test]
fn ambient_scene_fps_is_case_insensitive_on_custom_name() {
    let cfg = HashMap::from([("scene-custom.cp77.fps".to_string(), "12".to_string())]);
    assert_eq!(ambient_scene_fps("CP77", &cfg), Some(12.0));
}

// ── v50.0.0-beta.6 LTS: bounds enforcement tests ─────────────────

#[test]
fn collect_custom_scenes_caps_total_blocks_at_max() {
    // A config with >SCENE_CUSTOM_MAX_BLOCKS blocks should only
    // keep the first MAX_BLOCKS entries, not allocate unbounded.
    let mut cfg = HashMap::new();
    for i in 0..(SCENE_CUSTOM_MAX_BLOCKS + 10) {
        cfg.insert(format!("scene-custom.scene{i}.color"), "green".to_string());
    }
    let scenes = collect_custom_scenes(&cfg);
    assert!(
        scenes.len() <= SCENE_CUSTOM_MAX_BLOCKS,
        "total blocks must be capped at {}, got {}",
        SCENE_CUSTOM_MAX_BLOCKS,
        scenes.len()
    );
}

#[test]
fn collect_custom_scenes_skips_oversized_names() {
    // A name longer than SCENE_CUSTOM_MAX_NAME_LEN should be
    // silently skipped (no allocation, no BTreeMap entry).
    // NIGHT-depthtest-3: the COLLECTOR still skips (this contract);
    // the config gate now hard-errors on the same shape — see the
    // completeness_validation_rejects_oversized_name test below.
    let mut cfg = HashMap::new();
    let long_name = "x".repeat(SCENE_CUSTOM_MAX_NAME_LEN + 1);
    cfg.insert(
        format!("scene-custom.{long_name}.color"),
        "green".to_string(),
    );
    let scenes = collect_custom_scenes(&cfg);
    assert!(
        scenes.is_empty(),
        "oversized name must be skipped, got {} entries",
        scenes.len()
    );
}
use super::*;

// ── v80.0.0-beta.2 display hardening ─────────────────────────────────────

#[test]
fn show_custom_scene_text_never_renders_removed_fields() {
    // The removed style fields cannot be represented on UserProfile
    // (compile-time guarantee); the display must not render them even
    // via field values smuggled through the six surviving dimensions.
    let scene = UserProfile {
        rain: Some("glyph".to_string()),
        color: Some("green".to_string()),
        charset: Some("hacker".to_string()),
        fps: Some("60".to_string()),
        speed: Some("24".to_string()),
        density: Some("1.2".to_string()),
        glitch_level: Some("intense".to_string()),
        colors_custom: None,
        charset_custom: None,
    };
    let text = show_custom_scene_text("test-scene", &scene);
    for banned in &[
        "base-scene",
        "monolith-size",
        "color-bg",
        "bold",
        "shading-mode",
        "async-mode",
    ] {
        assert!(
            !text.contains(banned),
            "removed field '{banned}' must not render: {text}"
        );
    }
}

// ── NIGHT-depthtest-3: oversized-name hard validation ──────────────

/// Helper: a COMPLETE v2 block for `<name>` (all seven dimensions).
fn complete_block(name: &str) -> HashMap<String, String> {
    HashMap::from([
        (format!("scene-custom.{name}.rain"), "glyph".to_string()),
        (format!("scene-custom.{name}.color"), "aurora".to_string()),
        (format!("scene-custom.{name}.charset"), "binary".to_string()),
        (format!("scene-custom.{name}.fps"), "90".to_string()),
        (format!("scene-custom.{name}.speed"), "12".to_string()),
        (format!("scene-custom.{name}.density"), "0.90".to_string()),
        (
            format!("scene-custom.{name}.glitch-level"),
            "none".to_string(),
        ),
    ])
}

#[test]
fn completeness_validation_rejects_oversized_name() {
    // The owner's repro (2026-09-11): a complete block with a 65+-
    // char name passed --testconf because the collector silently
    // dropped it before the completeness loop ever ran. The length
    // gate must fire FIRST, naming the limit.
    let long_name = "t".repeat(SCENE_CUSTOM_MAX_NAME_LEN + 1);
    let cfg = complete_block(&long_name);
    let err = validate_scene_custom_completeness(&cfg).unwrap_err();
    assert!(
        err.contains("exceeds the 64-char name limit"),
        "error must name the 64-char limit: {err}"
    );
    assert!(
        err.contains(&format!("is {} chars", SCENE_CUSTOM_MAX_NAME_LEN + 1)),
        "error must report the actual length: {err}"
    );
}

#[test]
fn completeness_validation_accepts_boundary_64_char_name() {
    // Exactly 64 chars is legal — the collector keeps it, so the
    // validator must not reject the boundary.
    let name = "a".repeat(SCENE_CUSTOM_MAX_NAME_LEN);
    let cfg = complete_block(&name);
    assert!(
        validate_scene_custom_completeness(&cfg).is_ok(),
        "a 64-char name is within the limit"
    );
}

#[test]
fn oversized_name_error_reports_additional_hidden_blocks() {
    let mut cfg = complete_block(&"a".repeat(SCENE_CUSTOM_MAX_NAME_LEN + 1));
    for k in complete_block(&"b".repeat(SCENE_CUSTOM_MAX_NAME_LEN + 2)) {
        cfg.insert(k.0, k.1);
    }
    let err = validate_scene_custom_completeness(&cfg).unwrap_err();
    assert!(
        err.contains("(+1 more oversized names)"),
        "both oversized names must be counted: {err}"
    );
}

#[test]
fn oversized_name_with_unknown_field_is_not_a_length_error() {
    // Unknown fields keep their own unknown-key error path — the
    // length gate only counts keys shaped like the collector accepts.
    let long_name = "x".repeat(SCENE_CUSTOM_MAX_NAME_LEN + 1);
    let cfg = HashMap::from([(
        format!("scene-custom.{long_name}.base-scene"),
        "hacker".to_string(),
    )]);
    assert!(
        validate_scene_custom_completeness(&cfg).is_ok(),
        "unknown fields are the unknown-key path's job, not the length gate's"
    );
}

#[test]
fn apply_scene_custom_layer_rejects_oversized_lookup_name() {
    // CLI shape: `--scene-custom <65+-char name>` used to dead-end in
    // the generic "unknown custom scene" error; now it says WHY (the
    // name can never match a block the collector would keep).
    use crate::config::Args;
    use clap::Parser as _;
    let name = "z".repeat(SCENE_CUSTOM_MAX_NAME_LEN + 5);
    let cfg = HashMap::new();
    let matches = clap::Command::new("cosmostrix")
        .arg(clap::Arg::new("scene_custom").long("scene-custom"))
        .try_get_matches_from(["cosmostrix"])
        .unwrap();
    let mut args = Args::try_parse_from(["cosmostrix"]).unwrap();
    let err = apply_scene_custom_layer(&matches, &mut args, &cfg, &name, true).unwrap_err();
    assert!(
        err.contains("exceeds the 64-char limit"),
        "must name the limit: {err}"
    );
    assert!(
        !err.contains("unknown custom scene"),
        "must not dead-end in the generic unknown error: {err}"
    );
}
