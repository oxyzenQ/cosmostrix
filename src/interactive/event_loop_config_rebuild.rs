// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Config rebuild — extracted from `event_loop.rs` to keep that file
//! under the 800-LOC cap. Pure code motion — no behavior change.
//!
//! NIGHT-hunter-21: takes the loop context — the old 23-parameter
//! signature carried four same-typed CloudConfig refs
//! (base/startup/current/cfg), the `ctx.scene.charset_preset`/`ctx.scene.scene_name`
//! `&mut String` pair, and the `w`/`h` `u16` pair; every one of them
//! is a named ctx field now and cannot be transposed at a call site.

use std::collections::HashMap;

use super::event_loop_ctx::LoopCtx;
use crate::color_cache::ColorCache;
use crate::effective_density;
use crate::frame::Frame;

/// Apply pending Cloud rebuild (swaps Cloud + Frame between frames).
///
/// Handles the full live-reload rebuild path: scene base resolution
/// (v80.0.0-beta.1 CLI-locked fallback), config rebuild, ecosystem inheritance,
/// palette transition, HUD sync, ambient schedule reload + consistency
/// fix, and ambient entry application.
///
/// Returns true if a rebuild was applied, false if `ctx.config.pending`
/// was None.
///
/// NIGHT-hunter-21: the former 23 positional parameters are ctx fields
/// (see the module doc). The config-layer reads/writes are
/// `ctx.config.{base,startup,current,pending,last_applied_map}` — named
/// fields, so the four same-typed refs can never be cross-wired again.
pub(crate) fn apply_config_rebuild(ctx: &mut LoopCtx) -> bool {
    if let Some(new_cfg_map) = ctx.config.pending.take() {
        // v80.0.0-beta.1 masterclass: CLI-locked fallback (owner contract, 2026-09-01).
        //
        // Startup:  CLI > config.toml > scene defaults.
        // Runtime:  config key present > CLI lock (locked startup value).
        //
        // `ctx.config.startup` is the pristine startup snapshot (never mutated);
        // `ctx.config.base` may only diverge from it via the runtime scene sync
        // below (shortkey/ambient preservation). The v50.0.0-beta.6 model
        // (zero cli_explicit + unconditional runtime-scene sync) retired the
        // CLI at the first reload AND permanently contaminated ctx.config.base's
        // scene family — so commenting the config `scene` key back out left
        // the engine stuck on the config-driven scene (the owner's bug:
        // `--scene crystal-dragon` + `scene = cinematic` + re-comment →
        // stayed cinematic). The delta-based resolution below fixes both:
        //
        //   key present        → rebuild_cloud_config applies it (config
        //                        wins — most recent user intent);
        //   key just removed   → restore the LOCKED startup scene family
        //                        (CLI crystal-dragon returns, no rerun);
        //   key never present  → keep the runtime scene (shortkey x/X
        //                        cycles, ambient fires, startup scene) by
        //                        syncing its managed defaults into base.
        //
        // cli_explicit is NOT zeroed anymore — the flags stay alive as the
        // locked layer for rebuild_cloud_config's fallback arms and the
        // scene-default gates.
        //
        // v80.0.0-beta.1 ambient overlay rule (owner contract extension): the
        // `ambient.*` keys are a config-family overlay on the scene family.
        // When they are removed at runtime (all commented out) while the
        // ambient phase OWNS the visual state (no user shortkey/CLI
        // override since the last ambient apply, and the live scene is the
        // one ambient applied), the SyncRuntime arm upgrades to
        // RestoreLocked — the overlay lifts and the scene family falls
        // back to the locked startup values, mirroring the plain
        // `scene`-key contract (config present wins, absent reverts to the
        // CLI lock). Without this, commenting out `ambient.*` left the
        // engine stuck on the ambient-applied scene (the same "last value
        // sticks" defect family v80.0.0-beta.1 fixed for the scene key). A user
        // override (x/c/s keys) keeps SyncRuntime — the user's scene
        // survives ambient removal (shortkeys outrank the ambient overlay
        // at runtime).
        let scene_base_action = super::event_loop_scene_sync::resolve_scene_base_with_ambient(
            &new_cfg_map,
            ctx.config.last_applied_map.as_ref(),
            &ctx.scene.scene_name,
            ctx.cloud.user_override_since_ambient,
            ctx.ambient
                .last_applied_entry
                .as_ref()
                .map(|e| e.scene.as_str()),
        );
        match scene_base_action {
            super::event_loop_scene_sync::SceneBaseAction::ApplyConfig => {
                // The scene block inside rebuild_cloud_config applies the
                // config scene (including the managed defaults, gated on
                // the CLI locks per field).
            }
            super::event_loop_scene_sync::SceneBaseAction::RestoreLocked => {
                // v80.0.0-beta.1: the config `scene` key was removed. v80.0.0-beta.1: OR the
                // ambient schedule was removed while it owned the visual
                // state. Either way the override layer lifts and the scene
                // family reverts to the locked startup snapshot.
                crate::lr_trace!(
                    "scene override removed — reverting to the locked startup scene '{}' (runtime was '{}')",
                    ctx.config.startup.scene_name,
                    ctx.scene.scene_name
                );
                super::event_loop_scene_sync::restore_locked_scene_family(
                    &mut ctx.config.base,
                    &ctx.config.startup,
                );
            }
            super::event_loop_scene_sync::SceneBaseAction::SyncRuntime => {
                super::event_loop_scene_sync::sync_base_cfg_with_runtime_scene(
                    &mut ctx.config.base,
                    &ctx.scene.scene_name,
                    &new_cfg_map,
                );
            }
        }
        let new_cfg = crate::live_config::rebuild_cloud_config(&ctx.config.base, &new_cfg_map);
        // v50.0.0-alpha.7: track latest config for finalize_session.
        ctx.config.current = new_cfg.clone();
        let density = effective_density(new_cfg.base_density, ctx.w, new_cfg.density_auto);
        // v25: bulletproof trace that rebuild reached render thread.
        crate::live_config_trace::trace_rebuild_applied(
            &new_cfg.color_scheme,
            new_cfg.charset_preset.as_str(),
            new_cfg.speed,
            new_cfg.density,
            new_cfg.target_fps,
        );

        // field-level config diff trace (extracted to live_config_trace.rs).
        crate::live_config_trace::trace_config_diff(
            ctx.config.last_applied_map.as_ref(),
            &new_cfg_map,
        );
        ctx.config.last_applied_map = Some(new_cfg_map.clone());
        // Phase D #9: preserve ecosystem + post-FX across reload.
        // AB-02: capture override state for schedule-empty restore.
        let preserve_user_override = ctx.cloud.user_override_since_ambient;
        let preserved_color_scheme = ctx.cloud.color_scheme;
        let preserved_palette = ctx.cloud.palette.clone();
        // S-master-HUNT-8: capture BOTH the canonical `chars` (for change
        // detection) AND the shuffled `char_pool` (for the transition
        // source). The shader reads `previous_char_pool` as the "below
        // the wave" glyph source, so we need the actual shuffled pool —
        // but change detection must use `chars` because `char_pool` is
        // re-shuffled by rebuild_char_pools on every init_chars call
        // (random sampling via self.mt), so two rebuilds with the SAME
        // charset produce different `char_pool` Vecs (false-positive
        // change trigger). `chars` is the canonical input — stable
        // across shuffles, so `ctx.cloud.chars != preserved_chars` is the
        // correct same-charset no-op guard.
        let preserved_chars = ctx.cloud.chars.clone();
        let preserved_char_pool = ctx.cloud.char_pool.clone();
        let preserved_scene_name = ctx.scene.scene_name.clone();
        let mut new_cloud = new_cfg.create_cloud(density);
        new_cloud.inherit_ecosystem_state(&ctx.cloud);
        ctx.cloud = new_cloud;
        // v80.0.0-alpha.2 (S-master-HUNT-4): restore the ambient deferral
        // flag the fresh Cloud just reset to false (Cloud::new default —
        // inherit_ecosystem_state does not carry it). Without this, ANY
        // config edit destroyed the startup CLI deferral
        // ("CLI wins first, then ambient takes over after
        // ambient-snapback-secs"): the next rx event / snapback read the
        // reset flag as "ambient owns" and applied the ambient phase
        // instantly — the owner's "sometimes works, sometimes not"
        // timing-dependent fallback. The arms below still own the flag
        // for their cases (re-apply → false, defer/empty → true); this
        // restore only covers the no-branch path (e.g. the ambient-adding
        // edit before the first rx event arrives).
        ctx.cloud.user_override_since_ambient = preserve_user_override;
        ctx.cloud.reset(ctx.w, ctx.h);
        ctx.cloud.enable_events();
        ctx.cloud.set_component_timing(new_cfg.perf_stats);
        // v50.0.0-beta.6: re-apply phosphor tuning + speed after rebuild.
        let c = ctx.term.phosphor_tuning();
        ctx.cloud.set_phosphor_tuning(c.0, c.1, c.2);
        // Smooth palette transition on live config reload.
        //
        // Previously, the Cloud rebuild produced an instant color jump
        // (transition_start = None on the fresh Cloud). Now, if the
        // color scheme changed, we store the old palette in the circular
        // buffer's previous slot and activate the 300ms wave — matching
        // the smooth transition used by 'c' keypress, crystal-dragon,
        // and scene runtime. The shader's apply_l_smoothing will
        // interpolate between old and new via OKLab L + polar chroma.
        // S-master-HUNT-9: palette transition on live config reload — now
        // driven by CONTENT equality, not scheme-enum equality.
        //
        // Previously this check was `ctx.cloud.color_scheme != preserved_color_scheme`
        // (enum-only). That MISSED two cases that produced an instant color
        // jump because the fresh Cloud's `transition_start` stayed None:
        //
        // 1. Custom palette edits (same scheme enum, different palette
        //    content). `create_cloud` calls `set_palette` -> `apply_new_palette`
        //    which rotates the palette slot + sets transition_start, BUT
        //    does NOT populate the prev_slot with the OLD palette (the
        //    fresh Cloud's prev_slot is None). So the shader reads None
        //    from prev_slot -> cannot interpolate -> instant jump.
        //
        // 2. Color-tune edits (`[color.tune] sat=1.5`). `apply_tune_to_palette`
        //    mutates `ctx.cloud.palette` in place AFTER set_palette (or with
        //    no set_palette call at all for built-in schemes). No
        //    transition is armed -> instant jump.
        //
        // The content check `ctx.cloud.palette != preserved_palette` is a
        // strict superset of the enum check: if the enum changed, the
        // content changed too (different scheme -> different colors).
        // So the enum check is now redundant and removed. The content
        // check covers all three cases (enum change, custom palette
        // change, color-tune change) with a single call.
        //
        // The PartialEq derive on `Palette` (chroma_dragon_engine/palette/
        // mod.rs) makes this a deep content comparison: `colors: Vec<Color>`
        // + `bg: Option<Color>`. Both `Color` (crossterm enum) and
        // `Vec`/`Option` implement PartialEq, so the derive is safe.
        //
        // Same-palette no-op guard: when the config edit did NOT touch
        // the palette (same scheme + same custom palette + same tune),
        // `ctx.cloud.palette == preserved_palette` and the wave stays dormant
        // (no false trigger). The `start_transition_from_previous_palette`
        // contract handles the arming: it overwrites prev_slot with the
        // OLD palette (so the shader can interpolate old <-> new via
        // OKLab L + polar chroma) + sets transition_start + force_draw
        // flags idempotently.
        //
        // Note: `preserved_color_scheme` is still captured above because
        // it is used later (line ~374, ambient-schedule-empty branch) to
        // preserve the user's color override when the schedule is emptied.
        if ctx.cloud.palette != preserved_palette {
            ctx.cloud
                .start_transition_from_previous_palette(preserved_palette);
        }
        // S-master-HUNT-8: charset transition parity for live config reload.
        //
        // Previously the Cloud rebuild produced an instant glyph swap
        // (charset_transition_start = None on the fresh Cloud — init_chars
        // is the instant path, called inside create_cloud). Now, if the
        // charset changed, we seed `previous_char_pool` with the OLD
        // shuffled pool and activate the 500ms wave — matching the smooth
        // transition used by the 's'/'S' shortkey (transition_chars) and
        // scene runtime. The shader's `charset_wave_line` consults
        // `previous_char_pool` for cells below the wave and `char_pool`
        // for cells above it, producing the top-to-bottom sweep.
        //
        // Same-charset no-op guard: when the config edit did NOT touch
        // the charset, `ctx.cloud.chars == preserved_chars` (canonical input
        // — stable across the rebuild's re-shuffle) and the wave stays
        // dormant — no false trigger (mirrors the color check above).
        // The `!preserved_char_pool.is_empty()` guard skips the very
        // first reload on a fresh session (no previous pool to
        // transition from). Note: we compare `chars` (canonical), NOT
        // `char_pool` (shuffled) — see the capture comment above for
        // the rationale.
        if ctx.cloud.chars != preserved_chars && !preserved_char_pool.is_empty() {
            ctx.cloud
                .start_transition_from_previous_charset(preserved_char_pool);
        }
        // Fresh Cloud from rebuild — reset self-healer.
        ctx.self_healer.reset();
        // Rebuild color cache + frame + fill bg + charset.
        ctx.term
            .set_color_cache(ColorCache::new(&ctx.cloud.palette));
        ctx.frame = Frame::new(ctx.w, ctx.h, ctx.cloud.palette.bg);
        super::fill_terminal_bg(ctx.cloud.palette.bg);
        ctx.scene.charset_preset = new_cfg.charset_preset.clone();
        //  recompute target FPS from new config.
        let safe_fps = new_cfg.resolve_capped_fps(ctx.config.startup.target_fps);
        ctx.power_manager.set_target_fps(safe_fps);
        // v30: keep HUD tgt: in sync with live-reloaded fps.
        ctx.hud_state.set_target_fps(safe_fps);
        // AB-07: count every config rebuild for diagnostics.
        super::ambient_diag_config_rebuild();
        // Ambient: push new schedule to scheduler if it changed.
        if new_cfg.ambient_schedule != ctx.ambient.last_schedule {
            super::ambient_diag_schedule_reload();
            ctx.ambient.handle.reload(new_cfg.ambient_schedule.clone());
            ctx.ambient.last_schedule = new_cfg.ambient_schedule.clone();
            if new_cfg.ambient_schedule.entries.is_empty() {
                super::ambient_diag_schedule_empty();
                if let Some(ref le) = ctx.ambient.last_applied_entry
                    && ctx.scene.scene_name == le.scene
                {
                    ctx.scene.scene_name = new_cfg.scene_name.clone();
                    ctx.scene.scene_generation = ctx.scene.scene_generation.wrapping_add(1);
                }
                ctx.ambient.last_applied_entry = None;
                ctx.cloud.ambient_palette_locked = false;
                ctx.cloud.user_override_since_ambient = true;
                ctx.ambient.snapback_killed = true;
                super::ambient_diag_snapback_killed();
            }
        }
        // AB-07: consistency fix — if rebuilt config has empty schedule
        // but stale state remains, clean up immediately.
        if new_cfg.ambient_schedule.entries.is_empty() {
            if ctx.ambient.last_applied_entry.is_some()
                || ctx.cloud.ambient_palette_locked
                || !ctx.ambient.last_schedule.entries.is_empty()
            {
                super::ambient_diag_consistency_fix();
                if !ctx.ambient.last_schedule.entries.is_empty() {
                    ctx.ambient.handle.reload(new_cfg.ambient_schedule.clone());
                    ctx.ambient.last_schedule = new_cfg.ambient_schedule.clone();
                    super::ambient_diag_schedule_reload();
                    super::ambient_diag_schedule_empty();
                }
                ctx.ambient.last_applied_entry = None;
                ctx.cloud.ambient_palette_locked = false;
                ctx.cloud.user_override_since_ambient = true;
                ctx.ambient.snapback_killed = true;
                super::ambient_diag_snapback_killed();
            }
        } else if ctx.ambient.snapback_killed {
            ctx.ambient.snapback_killed = false;
        }
        // re-apply last ambient entry to fresh Cloud.
        //
        // v80.0.0-beta.2 (S-master-LOGIC-3): the `!ctx.cloud.custom_palette_active`
        // guard is REMOVED. It encoded "an explicit palette outranks the
        // ambient overlay", which contradicts the owner's runtime chain
        // (user shortkeys > ambient scene > config keys > CLI lock): a
        // config `color = <custom palette>` edit set the flag on the
        // rebuilt ctx.cloud and silently SKIPPED this re-apply, so the
        // ambient scene's color/charset lost to the config value (owner
        // bug: ambient hacker-mode active, user set color=test — HUD kept
        // clr:test instead of the ambient scene's green). The ambient
        // entry now always re-asserts ownership on rebuild; a user
        // SHORTKEY override is still respected via the rx-event path's
        // user_override_since_ambient deferral (snapback re-asserts after
        // ambient-snapback-secs of idle).
        //
        // v80.0.0-beta.2 (S-master-HUNT) deferral parity: the re-apply is
        // now gated on the PRE-rebuild `user_override_since_ambient`
        // (captured in `preserve_user_override` above). Without the gate,
        // ANY config edit during the startup CLI deferral window (CLI
        // flags present -> ambient deferred ambient-snapback-secs) jumped
        // the ambient scene ahead of the deferral contract ("CLI wins
        // first, then ambient takes over after the delay") — an unrelated
        // config edit at t=2s applied the ambient scene instantly (owner
        // bug 1: commenting `scene` during the window left the runtime on
        // the ambient scene, so the CLI `--scene carbonic` fallback looked
        // broken and timing-dependent — "sometimes works, sometimes not").
        // The gate mirrors the rx-event path exactly (poll_ambient_events:
        // user_override -> store the entry, let try_auto_snapback apply it
        // after the delay): ambient-owned state (user_override == false)
        // still re-asserts on every rebuild (the LOGIC-3 contract), a
        // config edit never sets user_override, so config-vs-ambient
        // precedence is unchanged.
        if let Some(ref last_entry) = ctx.ambient.last_applied_entry {
            let still_in = new_cfg
                .ambient_schedule
                .entries
                .iter()
                .any(|e| e == last_entry);
            if still_in && !preserve_user_override {
                let cm = ctx.config.last_applied_map.clone().unwrap_or_default();
                ctx.scene.charset_preset = ctx.cloud.apply_ambient_entry(
                    last_entry,
                    &ctx.scene.charset_preset,
                    &ctx.user_ranges,
                    ctx.def_ascii,
                    &cm,
                );
                ctx.scene.scene_name = last_entry.scene.clone();
                ctx.scene.scene_generation = ctx.scene.scene_generation.wrapping_add(1);
                ctx.cloud.user_override_since_ambient = false;
                ctx.cloud.ambient_palette_locked = true;
                super::ambient_diag_reapply();
                super::ambient_diag_scene_change("rebuild-reapply");
                ctx.term
                    .set_color_cache(ColorCache::new(&ctx.cloud.palette));
                ctx.frame = Frame::new(ctx.w, ctx.h, ctx.cloud.palette.bg);
                super::fill_terminal_bg(ctx.cloud.palette.bg);
                // v80.0.0-beta.2 (S-master-LOGIC-3): the ambient scene owns
                // fps for the same reason it owns color/charset/speed/
                // density/glitch — apply the scene's declared fps (built-in
                // default or scene-custom field) to the power manager, HUD
                // and the effective-config tracker. A scene that declares
                // no fps leaves the current target untouched.
                if let Some(fps) = crate::scene_custom::ambient_scene_fps(&last_entry.scene, &cm) {
                    apply_ambient_fps(fps, ctx);
                }
            } else if still_in && preserve_user_override {
                // S-master-HUNT: deferred — the ambient was NOT applied yet
                // (startup CLI deferral) or the user overrode it with a
                // shortkey. Keep the tracker armed and re-assert the
                // user-override flag on the fresh ctx.cloud so the deferral
                // contract survives the rebuild: try_auto_snapback applies
                // the entry after ambient-snapback-secs of idle.
                ctx.cloud.user_override_since_ambient = true;
                crate::lr_trace!(
                    "ambient: rebuild defers re-apply (user override / CLI deferral active) — snapback will re-assert"
                );
            } else if !still_in {
                crate::lr_trace!("ambient: last entry no longer in schedule — clearing tracker");
                ctx.ambient.last_applied_entry = None;
            }
        }
        // AB-05: full visual-state restore when schedule emptied.
        if new_cfg.ambient_schedule.entries.is_empty() {
            if preserve_user_override {
                // v50 fix: only preserve the user's color override if
                // the new config did NOT explicitly change the color
                // scheme. If the config's color_scheme differs from
                // the preserved value, the user edited config.toml to
                // change the color — respect that change instead of
                // reverting to the old scheme. This fixes the bug
                // where editing config.toml (e.g. color to "greens")
                // left the HUD showing the old scheme name.
                if new_cfg.color_scheme == preserved_color_scheme {
                    ctx.cloud.color_scheme = preserved_color_scheme;
                }
                // v50 fix: same pattern for ctx.scene.scene_name — only preserve
                // if the config didn't explicitly change the scene. When
                // the config DID change the scene (new != preserved),
                // respect it by applying the new scene's runtime defaults
                // (mirrors the non-preserve branch below). Without this
                // else branch, the local `ctx.scene.scene_name` variable — the
                // HUD's source of truth (line 925: set_scene_name) — was
                // left stale at the old value, so the `scn:` HUD line
                // showed the previous scene even after the user edited
                // config.toml. Unlike `ctx.cloud.color_scheme` (a Cloud field
                // auto-refreshed by `ctx.cloud = new_cloud` at line 297),
                // `ctx.scene.scene_name` is a local variable and must be explicitly
                // updated here.
                if new_cfg.scene_name == preserved_scene_name {
                    ctx.scene.scene_name = preserved_scene_name;
                } else {
                    ctx.scene.scene_name = new_cfg.scene_name.clone();
                    ctx.scene.scene_generation = ctx.scene.scene_generation.wrapping_add(1);
                    // v80.0.0-alpha.2 (S-master-HUNT-4, owner bug: color/charset
                    // came back as the scene's defaults instead of the CLI
                    // setup): set the LABEL only — create_cloud already baked
                    // the correct family (new_cfg's color/charset carry the
                    // restore/sync/config layering WITH the CLI locks).
                    // apply_scene_runtime re-derives the scene's DEFAULTS
                    // unconditionally (no cli_explicit gates) and stomped
                    // the locks: `--scene cosmos -c carbon -C zen` + comment
                    // out scene/ambient.* returned nebula/binary instead of
                    // carbon/zen. The S-master-HUNT note below assumed only
                    // CUSTOM scenes stomp — built-in scenes carry color/charset
                    // too. Mirrors revert_ambient_owned_scene's verbatim-
                    // snapshot contract.
                    ctx.cloud.set_scene_label(&ctx.scene.scene_name);
                    ctx.scene.charset_preset = new_cfg.charset_preset.clone();
                    ctx.term
                        .set_color_cache(ColorCache::new(&ctx.cloud.palette));
                    ctx.frame = Frame::new(ctx.w, ctx.h, ctx.cloud.palette.bg);
                    super::fill_terminal_bg(ctx.cloud.palette.bg);
                }
            } else {
                ctx.scene.scene_name = new_cfg.scene_name.clone();
                ctx.scene.scene_generation = ctx.scene.scene_generation.wrapping_add(1);
                // v80.0.0-alpha.2: label-only, same rationale as the preserve
                // branch above (create_cloud baked the family; re-deriving
                // the scene defaults stomps the CLI locks).
                ctx.cloud.set_scene_label(&ctx.scene.scene_name);
                ctx.scene.charset_preset = new_cfg.charset_preset.clone();
                ctx.term
                    .set_color_cache(ColorCache::new(&ctx.cloud.palette));
                ctx.frame = Frame::new(ctx.w, ctx.h, ctx.cloud.palette.bg);
                super::fill_terminal_bg(ctx.cloud.palette.bg);
            }
            ctx.cloud.user_override_since_ambient = true;
            ctx.cloud.ambient_palette_locked = false;
        }
    }

    false
}

/// v80.0.0-beta.2 (S-master-LOGIC-3): apply an ambient-owned fps target to
/// the event-loop frame pacing (power manager + HUD) and the effective
/// config tracker (`ctx.config.current.target_fps` — the source the
/// post-exit final-runtime-state verbose reads).
///
/// Shared by `apply_config_rebuild`'s ambient re-apply and (via the
/// return-value plumbing in `event_loop.rs`) the rx-event / snapback /
/// overlay-lift paths in `event_loop_ambient.rs`.
///
/// NIGHT-hunter-21: takes the context — the old five-parameter list
/// paired a `&CloudConfig` (startup) with a `&mut CloudConfig`
/// (current), a same-type cross-wire hazard, and carried a stale
/// `too_many_arguments` allow (the threshold is 7; the list was 5).
/// NIGHT-hunter-27: event-loop follow-up for the 'r' full-fresh restart.
///
/// The input layer's 'r' arm re-applied the current scene's builtin
/// defaults (color/charset/speed/density/glitch/rain style) and
/// relaunched the cloud from zero. The scene FAMILY also owns fps,
/// and the Cloud does not pace frames — this re-asserts the scene's
/// fps intent through `apply_ambient_fps` below: the power manager,
/// the HUD, and the effective-config tracker stay in sync — exactly
/// as an ambient scene fire would.
///
/// Builtin scenes declare their fps in the catalog
/// (`scene_info.config.fps`); custom scenes resolve it from the
/// `[scene-custom.<name>].fps` block in the last-applied config map
/// (the same map the live-reload rebuild uses). No fps field → no
/// pacing change (the current cadence stands).
pub(super) fn apply_fresh_scene_fps(ctx: &mut LoopCtx) {
    let empty_map = HashMap::new();
    let cfg_map = ctx.config.last_applied_map.as_ref().unwrap_or(&empty_map);
    let scene = ctx.scene.scene_name.clone();
    if let Some(fps) = crate::scene_custom::ambient_scene_fps(&scene, cfg_map) {
        crate::lr_trace!(
            "fresh-scene 'r': re-asserting scene fps intent {:.1} (scene {})",
            fps,
            scene
        );
        apply_ambient_fps(fps, ctx);
    }
}

pub(crate) fn apply_ambient_fps(fps: f64, ctx: &mut LoopCtx) {
    ctx.config.current.target_fps = fps;
    let safe_fps = ctx
        .config
        .current
        .resolve_capped_fps(ctx.config.startup.target_fps);
    ctx.power_manager.set_target_fps(safe_fps);
    ctx.hud_state.set_target_fps(safe_fps);
    crate::lr_trace!(
        "ambient: fps intent {:.1} applied (capped {:.1}, was startup {:.1})",
        fps,
        safe_fps,
        ctx.config.startup.target_fps
    );
}
