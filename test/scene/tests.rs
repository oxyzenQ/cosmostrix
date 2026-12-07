// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Scene catalog tests — extracted from mod.rs.

#[allow(unused_imports)]
use super::*;

#[test]
fn cycle_scene_forward_order() {
    // NIGHT-lts-5 (owner-approved order): the signature pair
    // leads — cinematic (the glyph default, the launch default,
    // the owner's first signature) first, sorgonemous_intrascals
    // (the black hole, the second signature) second — then
    // monolith and lorenz; matrix, vortex and the style flagships
    // follow; the tail wraps back to the glyph default.
    assert_eq!(cycle_scene("cinematic", 1), "sorgonemous_intrascals");
    assert_eq!(cycle_scene("sorgonemous_intrascals", 1), "monolith");
    assert_eq!(cycle_scene("monolith", 1), "lorenz");
    assert_eq!(cycle_scene("lorenz", 1), "matrix");
    assert_eq!(cycle_scene("matrix", 1), "vortex");
    assert_eq!(cycle_scene("vortex", 1), "flux");
    assert_eq!(cycle_scene("flux", 1), "cosmic_dragon");
    assert_eq!(cycle_scene("cosmic_dragon", 1), "physarum");
    assert_eq!(cycle_scene("physarum", 1), "aeolian");
    assert_eq!(cycle_scene("aeolian", 1), "solar_flare");
    // NIGHT-research-7: dna_helix at cycle position 12 —
    // the double helix (the rain writes the genome);
    // murmuration at cycle position 13 — the boids flock.
    assert_eq!(cycle_scene("solar_flare", 1), "dna_helix");
    assert_eq!(cycle_scene("dna_helix", 1), "murmuration");
    // NIGHT-research-8: quasar at cycle position 14 — the
    // feeding engine (the rain feeds the engine).
    assert_eq!(cycle_scene("murmuration", 1), "quasar");
    // NIGHT-research-9: neural at cycle position 15 — the
    // training network (the rain trains the network).
    assert_eq!(cycle_scene("quasar", 1), "neural");
    assert_eq!(cycle_scene("neural", 1), "classic");
    // NIGHT-hunter-15: the dragon_hunt milestone sits in the cycle
    // right after the cosmic-dragon milestone (positions 25-26).
    assert_eq!(cycle_scene("cosmic-dragon", 1), "dragon_hunt");
    assert_eq!(cycle_scene("dragon_hunt", 1), "carbonic");
    // Tail of the cycle wraps back to the head (the glyph default).
    assert_eq!(cycle_scene("curiosity", 1), "cinematic");
}

#[test]
fn cycle_scene_backward_order() {
    // NIGHT-lts-5: backward from matrix hits lorenz (position 4);
    // monolith backward is the black hole (the second signature);
    // the head (the glyph default) backward wraps to the tail.
    assert_eq!(cycle_scene("matrix", -1), "lorenz");
    assert_eq!(cycle_scene("monolith", -1), "sorgonemous_intrascals");
    // One X-press backward from the black hole returns to the
    // launch default (the owner's first signature — the pairing
    // the NIGHT-lts-5 order exists to express).
    assert_eq!(cycle_scene("sorgonemous_intrascals", -1), "cinematic");
    // Head wraps backward to the tail.
    assert_eq!(cycle_scene("cinematic", -1), "curiosity");
}

#[test]
fn cycle_scene_unknown_returns_default() {
    assert_eq!(cycle_scene("nonexistent", 1), DEFAULT_SCENE);
    assert_eq!(cycle_scene("nonexistent", -1), DEFAULT_SCENE);
}

#[test]
fn cycle_scene_wraps_around() {
    // Quintuple forward from matrix (NIGHT-lts-2 order): matrix ->
    // vortex -> flux -> cosmic_dragon -> physarum -> aeolian.
    assert_eq!(
        cycle_scene(
            cycle_scene(cycle_scene(cycle_scene(cycle_scene("matrix", 1), 1), 1), 1),
            1
        ),
        "aeolian"
    );
    // Double backward from matrix: matrix -> lorenz -> monolith.
    assert_eq!(cycle_scene(cycle_scene("matrix", -1), -1), "monolith");
    // Full lap forward returns to start.
    let mut cur = "cinematic";
    for _ in 0..SCENE_ORDER.len() {
        cur = cycle_scene(cur, 1);
    }
    assert_eq!(cur, "cinematic");
}

#[test]
fn scene_names_are_present() {
    assert_eq!(DEFAULT_SCENE, "cinematic");
    // v80.0.0 masterclass: all_scene_names() is DERIVED from SCENES
    // (single source of truth — no hand-maintained duplicate array to
    // drift). This pin documents the full 26-scene catalog and is a
    // deliberate change-detector: adding a scene must update this list,
    // which is exactly the moment a reviewer should see the catalog grow.
    // NIGHT-research-5/6: cosmic_dragon + physarum joined at cycle
    // positions 7-8; physarum sorts alphabetically after orange-cat.
    // NIGHT-hunter-15: dragon_hunt joined at cycle position 19; sorts
    // alphabetically after curiosity, before flux.
    // NIGHT-special-1: sorgonemous_intrascals joined at cycle
    // position 9 (now cycle position 2 — the NIGHT-lts-5 owner
    // approval seats the black hole second, behind the glyph
    // default); sorts alphabetically after signal, before storm.
    // NIGHT-special-2: aeolian joined at cycle position 10;
    // NIGHT-special-4: solar_flare joined at cycle position 11
    // (replacing the retired aurora veil, NIGHT-special-3). Both
    // sort alphabetically before calm.
    // NIGHT-research-7: dna_helix joined at cycle position 12;
    // sorts alphabetically after curiosity, before dragon_hunt.
    // NIGHT-research-8: quasar joined at cycle position 14;
    // sorts alphabetically after physarum, before signal.
    // NIGHT-research-9: neural joined at cycle position 15;
    // sorts alphabetically after neon, before north-stars.
    assert_eq!(
        all_scene_names(),
        vec![
            "aeolian",
            "calm",
            "carbonic",
            "cinematic",
            "classic",
            "cosmic-dragon",
            "cosmic_dragon",
            "cosmos",
            "crystal-dragon",
            "curiosity",
            "dna_helix",
            "dragon_hunt",
            "flux",
            "hacker",
            "lorenz",
            "low-power",
            "matrix",
            "matrix_film",
            "monolith",
            "murmuration",
            "neon",
            "neural",
            "north-stars",
            "orange-cat",
            "physarum",
            "quasar",
            "signal",
            "solar_flare",
            "sorgonemous_intrascals",
            "storm",
            "vortex",
        ]
    );
    for name in all_scene_names() {
        assert!(get_scene(name).is_some(), "missing scene {name}");
    }
}

#[test]
fn cosmos_scene_spacious_drift_density() {
    // v80.0.0 masterclass tune: density 0.80 -> 0.70 (regression lock).
    // "Spacious starlit drift" at the 0.78 catalog median was not
    // spacious. 0.70 restores room while keeping the nebula visibly
    // fuller than the milestone sibling cosmic-dragon (0.65).
    let s = get_scene("cosmos").expect("cosmos scene");
    assert_eq!(s.config.color, Some("nebula"));
    assert_eq!(s.config.charset, Some("binary"));
    assert_eq!(s.config.fps, Some(60.0));
    assert_eq!(s.config.speed, Some(11.0));
    assert_eq!(s.config.density, Some(0.70));
    assert_eq!(s.config.glitch_level, Some(GlitchLevel::Subtle));
    assert_eq!(s.config.rain_style, RainStyle::Glyph);
}

#[test]
fn neon_scene_breathing_room_density() {
    // v80.0.0 masterclass tune: density 0.90 -> 0.78 (regression lock).
    // The description promises "breathing room"; 0.90 sat within 5% of
    // hacker's 0.95 (imperceptible). 0.78 gives real separation from
    // hacker while staying denser than matrix (0.65) so neon still pops.
    let s = get_scene("neon").expect("neon scene");
    assert_eq!(s.config.color, Some("neon"));
    assert_eq!(s.config.charset, Some("cyberpunk"));
    assert_eq!(s.config.fps, Some(60.0));
    assert_eq!(s.config.speed, Some(16.0));
    assert_eq!(s.config.density, Some(0.78));
    assert_eq!(s.config.glitch_level, Some(GlitchLevel::Default));
    assert_eq!(s.config.rain_style, RainStyle::Glyph);
}

#[test]
fn scene_catalog_has_twenty_six_entries() {
    // NIGHT-research-5/6: catalog grew from 21 to 23 scenes
    // (cosmic_dragon + physarum joined at cycle positions 7-8 —
    // the serpentine-dragon and slime-mold rain styles).
    // NIGHT-hunter-15: dragon_hunt joined at cycle position 19 —
    // the biggest-bug-hunt milestone (glitch rain shift).
    // NIGHT-special-1: sorgonemous_intrascals joined at cycle position
    // 9 — the black hole flagship (stage 1: the event-horizon ball).
    // NIGHT-special-2: aeolian joined at cycle position 10 — the
    // invented string weave (the rain plays the instrument).
    // NIGHT-research-7: dna_helix joined at cycle position 12 —
    // the double helix (the rain writes the genome);
    // murmuration joined at cycle position 13 — the boids flock
    // (the rain is a flock).
    // NIGHT-research-9: neural joined at cycle position 15 — the
    // training network (the rain trains the machine).
    assert_eq!(SCENES.len(), 31, "catalog must contain 31 built-in scenes");
}

#[test]
fn matrix_film_scene_uses_film_accurate_values() {
    let s = get_scene("matrix_film").expect("matrix_film scene");
    assert_eq!(s.config.color, Some("neon-green"));
    assert_eq!(s.config.charset, Some("matrix"));
    assert_eq!(s.config.fps, Some(60.0));
    assert_eq!(s.config.speed, Some(22.0));
    assert_eq!(s.config.density, Some(0.85));
    assert_eq!(s.config.glitch_level, Some(GlitchLevel::Subtle));
    assert_eq!(s.config.rain_style, RainStyle::Glyph);
    // description must reference the 1999 cinematic homage so the
    // scene's purpose is self-documenting via --list-scenes / --show-scene.
    assert!(
        s.description.contains("1999"),
        "matrix_film description must reference 1999: {}",
        s.description
    );
}

#[test]
fn matrix_film_distinct_from_matrix_scene() {
    // matrix_film is the film-faithful homage; matrix is the modern
    // organic cascade. They must differ on density and speed so that
    // cycling into matrix_film is visually distinct from matrix.
    let matrix = get_scene("matrix").expect("matrix scene");
    let film = get_scene("matrix_film").expect("matrix_film scene");
    assert_ne!(
        matrix.config.density, film.config.density,
        "matrix_film must have different density than matrix"
    );
    assert_ne!(
        matrix.config.speed, film.config.speed,
        "matrix_film must have different speed than matrix"
    );
}

#[test]
fn cosmic_dragon_scene_marks_temporal_prediction_milestone() {
    let s = get_scene("cosmic-dragon").expect("cosmic-dragon scene");
    assert_eq!(s.config.color, Some("cosmos"));
    assert_eq!(s.config.charset, Some("binary"));
    assert_eq!(s.config.fps, Some(60.0));
    assert_eq!(s.config.speed, Some(12.0));
    assert_eq!(s.config.density, Some(0.65));
    assert_eq!(s.config.glitch_level, Some(GlitchLevel::Subtle));
    assert_eq!(s.config.rain_style, RainStyle::Glyph);
    // description must mention temporal-prediction milestone so the
    // scene's purpose is self-documenting via --list-scenes / --show-scene.
    assert!(
        s.description.contains("temporal-prediction"),
        "cosmic-dragon description must reference temporal-prediction: {}",
        s.description
    );
}

#[test]
fn dragon_hunt_scene_marks_biggest_bug_hunt_milestone() {
    // NIGHT-hunter-15: the dragon_hunt milestone commemorates the
    // biggest bug hunt in cosmostrix history — the "glitch rain
    // shift" run to ground across HUNT-23..26. Lorenz rain in the
    // nebula palette with the blocks charset (owner spec);
    // glitch level none — the glitch is dead.
    let s = get_scene("dragon_hunt").expect("dragon_hunt scene");
    assert_eq!(s.config.color, Some("nebula"));
    assert_eq!(s.config.charset, Some("blocks"));
    assert_eq!(s.config.fps, Some(60.0));
    assert_eq!(s.config.speed, Some(22.0));
    assert_eq!(s.config.density, Some(0.70));
    assert_eq!(s.config.glitch_level, Some(GlitchLevel::None));
    assert_eq!(s.config.rain_style, RainStyle::Lorenz);
    assert!(
        s.description.contains("glitch rain shift"),
        "dragon_hunt description must reference the bug hunt: {}",
        s.description
    );
}

#[test]
fn scene_cycle_order_is_preserved() {
    // NIGHT-lts-5 owner-approved first four (2026-09-10 approval):
    // the signature pair (glyph default + black hole) then monolith
    // and lorenz. Full coverage: every SCENES entry appears exactly
    // once (a new scene that forgets to join the cycle fails here).
    assert_eq!(
        &SCENE_ORDER[..4],
        &["cinematic", "sorgonemous_intrascals", "monolith", "lorenz"]
    );
    assert_eq!(
        SCENE_ORDER.len(),
        31,
        "all built-in scenes must be cyclable"
    );
    // Every SCENES entry must appear in SCENE_ORDER exactly once —
    // a new scene that forgets to join the cycle fails here.
    for s in SCENES {
        assert!(
            SCENE_ORDER.contains(&s.name),
            "scene '{}' missing from SCENE_ORDER",
            s.name
        );
    }
    let mut sorted = SCENE_ORDER.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(
        sorted.len(),
        SCENE_ORDER.len(),
        "SCENE_ORDER has duplicates"
    );
}

#[test]
fn classic_scene_uses_cinematic_sparse_values() {
    let s = get_scene("classic").expect("classic scene");
    assert_eq!(s.config.color, Some("green"));
    assert_eq!(s.config.charset, Some("matrix"));
    assert_eq!(s.config.fps, Some(60.0));
    assert_eq!(s.config.speed, Some(12.0));
    assert_eq!(s.config.density, Some(0.70));
    assert_eq!(s.config.glitch_level, Some(GlitchLevel::Subtle));
    assert_eq!(s.config.rain_style, RainStyle::Glyph);
}

#[test]
fn storm_scene_uses_intense_cyberpunk_values() {
    let s = get_scene("storm").expect("storm scene");
    assert_eq!(s.config.color, Some("purple"));
    assert_eq!(s.config.charset, Some("cyberpunk"));
    assert_eq!(s.config.fps, Some(120.0));
    assert_eq!(s.config.speed, Some(28.0));
    assert_eq!(s.config.density, Some(1.10));
    assert_eq!(s.config.glitch_level, Some(GlitchLevel::Intense));
}

#[test]
fn low_power_scene_caps_fps_at_thirty() {
    let s = get_scene("low-power").expect("low-power scene");
    assert_eq!(s.config.fps, Some(30.0));
    assert_eq!(s.config.speed, Some(5.0));
    assert_eq!(s.config.density, Some(0.45));
    assert_eq!(s.config.color, Some("green"));
    assert_eq!(s.config.charset, Some("binary"));
    assert_eq!(s.config.glitch_level, Some(GlitchLevel::None));
}

#[test]
fn hacker_scene_uses_hacker_charset() {
    let s = get_scene("hacker").expect("hacker scene");
    assert_eq!(s.config.charset, Some("hacker"));
    assert_eq!(s.config.speed, Some(24.0));
    assert_eq!(s.config.density, Some(0.95));
}

#[test]
fn calm_scene_uses_ocean_zen_density() {
    let s = get_scene("calm").expect("calm scene");
    assert_eq!(s.config.color, Some("ocean"));
    assert_eq!(s.config.charset, Some("minimal"));
    assert_eq!(s.config.speed, Some(6.0));
    assert_eq!(s.config.density, Some(0.40));
    assert_eq!(s.config.glitch_level, Some(GlitchLevel::None));
}

#[test]
fn sorgonemous_intrascals_scene_marks_black_hole_flagship() {
    // NIGHT-special-1 stage 1: the black hole flagship — owner spec
    // is the energy-zen palette, binary charset, a centered medium
    // ball with a black empty core. The description must reference
    // the black hole so the scene's purpose is self-documenting via
    // --list-scenes / --show-scene.
    let s = get_scene("sorgonemous_intrascals").expect("sorgonemous_intrascals scene");
    assert_eq!(s.config.color, Some("energy-zen"));
    assert_eq!(s.config.charset, Some("binary"));
    assert_eq!(s.config.fps, Some(60.0));
    assert_eq!(s.config.rain_style, RainStyle::BlackHole);
    assert!(
        s.description.contains("black hole"),
        "sorgonemous_intrascals description must reference the black hole: {}",
        s.description
    );
}

#[test]
fn scenes_select_expected_rain_style() {
    assert_eq!(rain_style_for_scene("matrix"), Some(RainStyle::Glyph));
    assert_eq!(rain_style_for_scene("signal"), Some(RainStyle::Glyph));
    assert_eq!(rain_style_for_scene("monolith"), Some(RainStyle::Monolith));
}

#[test]
fn monolith_scene_uses_premium_motion_defaults() {
    let monolith = get_scene("monolith").expect("monolith scene");
    assert_eq!(monolith.config.speed, Some(30.0));
    assert_eq!(monolith.config.density, Some(0.85));
    assert_eq!(monolith.config.charset, Some("zen"));
}

#[test]
fn scene_parser_is_case_insensitive() {
    assert_eq!(validate_scene_name("SIGNAL").unwrap(), "signal");
    assert_eq!(validate_scene_name(" Monolith ").unwrap(), "monolith");
}

#[test]
fn invalid_scene_error_mentions_discovery() {
    let err = validate_scene_name("nonexistent").unwrap_err();
    assert!(
        err.contains("error: unknown scene"),
        "scene error must use 'unknown' terminology: {err}"
    );
    assert!(
        err.contains("--list-scenes"),
        "scene error must reference --list-scenes: {err}"
    );
}

#[test]
fn list_scenes_output_includes_all_scenes() {
    let text = list_scenes_text();
    for name in all_scene_names() {
        assert!(text.contains(name), "missing scene {name}");
    }
    assert!(
        text.contains("low-power"),
        "list must include low-power scene"
    );
    assert!(text.contains("storm"), "list must include storm scene");
}

#[test]
fn show_scene_text_includes_header_and_usage() {
    let info = get_scene("storm").expect("storm scene");
    let text = show_scene_text(info);
    assert!(text.starts_with("Scene: storm"), "header missing: {text}");
    assert!(
        text.contains("Description:"),
        "description label missing: {text}"
    );
    assert!(
        text.contains("Configuration:"),
        "config label missing: {text}"
    );
    assert!(
        text.contains("color        = purple"),
        "color field missing: {text}"
    );
    assert!(
        text.contains("fps          = 120"),
        "fps field missing: {text}"
    );
    assert!(
        text.contains("rain-style   = glyph"),
        "rain-style missing: {text}"
    );
    assert!(
        text.contains("cosmostrix --scene storm"),
        "usage hint missing: {text}"
    );
}

#[test]
fn show_scene_text_handles_partial_scene() {
    // v18: all scenes now set all fields. This test verifies that
    // show_scene_text correctly renders a fully-populated scene.
    let info = get_scene("matrix").expect("matrix scene");
    let text = show_scene_text(info);
    assert!(text.contains("Scene: matrix"), "header missing: {text}");
    assert!(
        text.contains("rain-style   = glyph"),
        "rain-style missing: {text}"
    );
    // v18: matrix now sets color, charset, fps, speed, density
    assert!(
        text.contains("color        = neon-green"),
        "color field missing: {text}"
    );
    assert!(
        text.contains("charset      = matrix"),
        "charset field missing: {text}"
    );
    assert!(
        text.contains("fps          = 60"),
        "fps field missing: {text}"
    );
}

// Submodules (moved from src/ root for clean src/ layout)
