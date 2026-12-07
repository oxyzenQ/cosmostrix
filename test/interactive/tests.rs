// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

#[cfg(test)]
mod cases {
    use std::time::{Duration, Instant};

    use crate::platform::{TermReinit, default_term_reinit};

    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use crate::cloud::Cloud;
    use crate::constants::*;
    use crate::frame::Frame;

    use crate::interactive::activity::{idle_resync_due, is_runtime_idle, register_activity};
    use crate::interactive::input::{
        KeybindingCtx, PasteBurstGuard, handle_keybinding, runtime_speed_clamp,
    };
    use crate::{CloudConfig, PowerManager, cycle_charset_preset, cycle_color_scheme};

    fn key(ch: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE)
    }

    fn repeat_key(ch: char) -> KeyEvent {
        KeyEvent {
            code: KeyCode::Char(ch),
            modifiers: KeyModifiers::NONE,
            kind: crossterm::event::KeyEventKind::Repeat,
            state: crossterm::event::KeyEventState::NONE,
        }
    }

    #[test]
    fn idle_resync_uses_wall_clock_time() {
        let start = Instant::now();
        let due = start + Duration::from_secs_f64(IDLE_REDRAW_RESYNC_INTERVAL_SECS + 0.1);
        let early = start + Duration::from_secs_f64(IDLE_REDRAW_RESYNC_INTERVAL_SECS - 0.1);

        assert!(!idle_resync_due(true, start, early));
        assert!(idle_resync_due(true, start, due));
        assert!(!idle_resync_due(false, start, due));
    }

    #[test]
    fn idle_to_active_activity_schedules_resync() {
        let start = Instant::now();
        let activity_time = start + Duration::from_secs(60);
        let mut pm = PowerManager::new(60.0, start);
        let mut last_resync_time = start;

        assert!(register_activity(
            &mut pm,
            &mut last_resync_time,
            activity_time,
            true,
            false,
        ));
        assert_eq!(last_resync_time, activity_time);
        // PowerManager's idle timer is now reset — verify via is_idle().
        assert!(!pm.is_idle());
    }

    #[test]
    fn active_mouse_activity_does_not_force_resync_every_frame() {
        let start = Instant::now();
        let activity_time = start + Duration::from_secs(1);
        let mut pm = PowerManager::new(60.0, start);
        let mut last_resync_time = start;

        assert!(!register_activity(
            &mut pm,
            &mut last_resync_time,
            activity_time,
            false,
            false,
        ));
        assert_eq!(last_resync_time, start);
        // PowerManager's idle timer is still reset (note_activity fires).
        assert!(!pm.is_idle());
    }

    #[test]
    fn focus_activity_can_force_resync_while_active() {
        let start = Instant::now();
        let activity_time = start + Duration::from_secs(1);
        let mut pm = PowerManager::new(60.0, start);
        let mut last_resync_time = start;

        assert!(register_activity(
            &mut pm,
            &mut last_resync_time,
            activity_time,
            false,
            true,
        ));
        assert_eq!(last_resync_time, activity_time);
    }

    #[test]
    fn idle_state_stays_idle_until_activity_resets_timer() {
        let start = Instant::now();
        let idle_now = start + Duration::from_secs_f64(IDLE_THRESHOLD_SECS + 0.1);
        let later_idle_now = idle_now + Duration::from_secs(5);
        let active_now = start + Duration::from_secs(1);

        assert!(!is_runtime_idle(start, active_now));
        assert!(is_runtime_idle(start, idle_now));
        assert!(is_runtime_idle(start, later_idle_now));
    }

    #[test]
    fn plain_shortcut_key_is_not_ignored_without_burst() {
        let now = Instant::now();
        let mut guard = PasteBurstGuard::default();

        // Fewer than PASTE_BURST_ARM_KEYS presses inside the arm window
        // arm nothing: human typing (even rapid distinct presses) must
        // pass through. This is the critical case for printable shortcuts
        // like C (color cycle), S (charset), P (pause) on terminals that
        // emit Press+Release pairs — previously the queue-ready heuristic
        // would drop the Press because the Release was already queued.
        assert!(!guard.ignore_plain_key(&key('p'), now));
        assert!(!guard.ignore_plain_key(&key('c'), now + Duration::from_millis(5)));
        assert!(!guard.ignore_plain_key(&key('s'), now + Duration::from_millis(120)));
    }

    #[test]
    fn paste_burst_arms_on_third_rapid_press() {
        // night-frontier-Z5a burst-rate arming: three plain-printable
        // Presses inside the 50 ms window are the terminal paste
        // signature. The first two stay live (the documented residual),
        // the third completes the signature and arms the window.
        let now = Instant::now();
        let mut guard = PasteBurstGuard::default();

        assert!(!guard.ignore_plain_key(&key('x'), now));
        assert!(!guard.ignore_plain_key(&key('y'), now + Duration::from_millis(10)));
        assert!(guard.ignore_plain_key(&key('z'), now + Duration::from_millis(20)));
    }

    #[test]
    fn paste_burst_suppresses_printables_until_window_expires() {
        // Once armed, plain printables inside the window are dropped so
        // pasted text never triggers shortcuts like c/s/p; after the
        // suppress window elapses, an isolated key passes through again.
        let now = Instant::now();
        let mut guard = PasteBurstGuard::default();

        assert!(!guard.ignore_plain_key(&key('a'), now));
        assert!(!guard.ignore_plain_key(&key('b'), now + Duration::from_millis(10)));
        assert!(guard.ignore_plain_key(&key('c'), now + Duration::from_millis(20)));
        assert!(guard.ignore_plain_key(&key('s'), now + Duration::from_millis(30)));
        assert!(guard.ignore_plain_key(&key('p'), now + Duration::from_millis(40)));
        // After PASTE_BURST_SUPPRESS_MS (50ms) past the last suppressed
        // press, plain keys must pass through again.
        assert!(!guard.ignore_plain_key(&key('q'), now + Duration::from_millis(100)));
    }

    #[test]
    fn burst_does_not_arm_from_presses_spread_beyond_the_window() {
        // Human-typing pace: presses spaced wider than the arm window
        // never accumulate into a signature, no matter how many arrive.
        let now = Instant::now();
        let mut guard = PasteBurstGuard::default();

        assert!(!guard.ignore_plain_key(&key('h'), now));
        assert!(!guard.ignore_plain_key(&key('e'), now + Duration::from_millis(60)));
        assert!(!guard.ignore_plain_key(&key('l'), now + Duration::from_millis(120)));
        assert!(!guard.ignore_plain_key(&key('l'), now + Duration::from_millis(180)));
        assert!(!guard.ignore_plain_key(&key('o'), now + Duration::from_millis(240)));
    }

    #[test]
    fn auto_repeat_never_arms_the_burst() {
        // Auto-Repeat rides ONE physical press (Android accepts Repeat;
        // kitty report-events terminals emit it too). Repeats must not
        // count toward the paste signature, or hold-to-repeat would arm
        // the window and freeze legitimate repeat-driven cycling.
        let now = Instant::now();
        let mut guard = PasteBurstGuard::default();

        // One physical press, then a long hold: ten repeats inside the
        // arm window. Every one of them must pass through (the window
        // stays unarmed - a single press is human input, not a paste).
        assert!(!guard.ignore_plain_key(&key('c'), now));
        for i in 1..=10 {
            assert!(!guard.ignore_plain_key(&repeat_key('c'), now + Duration::from_millis(i)));
        }
        // A second distinct press: still only two presses in the ring -
        // the repeats contributed nothing, so the window stays unarmed
        // and the press passes through.
        assert!(!guard.ignore_plain_key(&key('c'), now + Duration::from_millis(12)));
        // The third distinct press completes a REAL three-press burst
        // signature (the repeats were irrelevant to it) and arms.
        assert!(guard.ignore_plain_key(&key('c'), now + Duration::from_millis(14)));
    }

    #[test]
    fn paste_burst_ignores_shortcut_letters() {
        // Non-printable / modified keys are neither suppressed nor
        // counted: they can neither trigger the window nor be eaten by
        // it (a paste must not swallow Ctrl+C-class presses).
        let now = Instant::now();
        let mut guard = PasteBurstGuard::default();

        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert!(!guard.ignore_plain_key(&ctrl_c, now));
        assert!(!guard.ignore_plain_key(&ctrl_c, now + Duration::from_millis(1)));
        assert!(!guard.ignore_plain_key(&ctrl_c, now + Duration::from_millis(2)));
        // The Ctrl presses above must not have contributed to any burst;
        // plain keys still pass.
        assert!(!guard.ignore_plain_key(&key('p'), now + Duration::from_millis(3)));
    }

    #[test]
    fn runtime_speed_control_clamps_to_safe_limits() {
        assert_eq!(
            runtime_speed_clamp(f32::NAN, crate::rain_style::RainStyle::Glyph),
            RUNTIME_SPEED_MIN
        );
        assert_eq!(
            runtime_speed_clamp(-10.0, crate::rain_style::RainStyle::Glyph),
            RUNTIME_SPEED_MIN
        );
        assert_eq!(
            runtime_speed_clamp(9999.0, crate::rain_style::RainStyle::Glyph),
            RUNTIME_SPEED_MAX
        );
        assert_eq!(
            runtime_speed_clamp(9999.0, crate::rain_style::RainStyle::Monolith),
            MONOLITH_EFFECTIVE_SPEED_MAX
        );
    }

    // --- Tab key safety tests ---
    // These tests verify that Tab and BackTab are safely ignored and do not
    // cause ghost background artifacts, state mutations, or visual flicker.

    fn make_test_cloud() -> Cloud {
        let mut cloud = Cloud::new(
            crate::runtime::ColorMode::Mono,
            crate::runtime::ShadingMode::Random,
            crate::runtime::BoldMode::Off,
            false,
            true,
            crate::runtime::ColorScheme::Green,
            crate::rain_style::RainStyle::Glyph,
        );
        cloud.init_chars(vec!['0', '1']);
        cloud.reset(20, 10);
        // Clear flags set by init_chars/reset so tests start from a clean
        // state. Without this, semantic_invalidate and force_draw_everything
        // are already true from initialization, causing test assertions to
        // fail even when the tested key is a no-op.
        cloud.clear_redraw_flags_for_test();
        cloud
    }

    fn make_test_config() -> CloudConfig {
        CloudConfig {
            color_mode: crate::runtime::ColorMode::Mono,
            shading_mode: crate::runtime::ShadingMode::Random,
            bold_mode: crate::runtime::BoldMode::Off,
            async_mode: false,
            default_bg: true,
            color_scheme: crate::runtime::ColorScheme::Green,
            custom_palette: None,
            custom_palette_name: None,
            rain_style: crate::rain_style::RainStyle::Glyph,
            glitch_enabled: false,
            glitch_level: crate::config::GlitchLevel::None,
            glitch_pct: 0.0,
            glitch_low: 0,
            glitch_high: 0,
            linger_low: 0,
            linger_high: 0,
            short_pct: 0.0,
            die_early_pct: 0.0,
            max_dpc: 1,
            density: 0.8,
            speed: 8.0,
            monolith_size: crate::runtime::MonolithSize::Normal,
            chars: vec!['0', '1'],
            message: None,
            message_border: false,
            // v80.0.0-beta.2 msg-fill-style: pinned to Typewriter explicitly so these
            // style-agnostic tests never depend on the champion default (engrave
            // since v80.0.0-beta.2 - the default contract is locked separately in
            // tests_msg_fill_style.rs and clap_suggestion.rs).
            msg_fill_style: crate::msg_fill_style::MsgFillStyle::Typewriter,
            target_fps: 60.0,
            xtermjs_host: false,
            default_fps_cap: 240.0,
            duration_s: None,
            bench_frames: None,
            benchmark: false,
            bench_duration: None,
            save_baseline: None,
            compare_baseline: None,
            bench_io: false,
            bench_all: false,
            bench_scene: None,
            bench_cosmetics: false,
            screen_size: None,
            color_tune: crate::color_tune::ColorTune::IDENTITY,
            json: false,
            verbose: false,
            density_auto: false,
            base_density: 0.8,
            perf_stats: false,
            screensaver: false,
            intro: crate::intro_style::IntroType::None,
            intro_color: None,
            mouse: false,
            charset_preset: String::from("binary"),
            user_ranges: vec![],
            def_ascii: true,
            crystal_dragon: false,
            power_dragon: true,
            msg_mode: true,
            effects_enabled: true,
            config_path_for_watcher: None,
            scene_name: "monolith".to_string(),
            scene_custom_name: None,
            // v80.0.0-beta.2 (S-master-HUNT): lock default — see CloudConfig doc.
            scene_custom_config_owned: false,
            cli_explicit: crate::app::CliExplicit::default(),
            ambient_schedule: crate::crystal_dragon_engine::ambient::AmbientSchedule::default(),
            ambient_snapback_secs: None,
            crystal_dragon_secs: None,
        }
    }

    fn tab_key() -> KeyEvent {
        KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)
    }

    fn backtab_key() -> KeyEvent {
        KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT)
    }

    fn call_handle_keybinding(
        cloud: &mut Cloud,
        frame: &mut Frame,
        key: &KeyEvent,
        charset_preset: &mut String,
        cfg: &CloudConfig,
        term_reinit: &TermReinit,
    ) -> bool {
        let mut scene_name = String::from("monolith");
        let mut scene_generation: u64 = 0;
        call_handle_keybinding_with_scene(
            cloud,
            frame,
            key,
            charset_preset,
            &mut scene_name,
            &mut scene_generation,
            cfg,
            term_reinit,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn call_handle_keybinding_with_scene(
        cloud: &mut Cloud,
        frame: &mut Frame,
        key: &KeyEvent,
        charset_preset: &mut String,
        scene_name: &mut String,
        scene_generation: &mut u64,
        cfg: &CloudConfig,
        term_reinit: &TermReinit,
    ) -> bool {
        let user_ranges: [(char, char); 0] = [];
        handle_keybinding(
            &mut KeybindingCtx {
                cloud,
                frame,
                charset_preset,
                scene_name,
                scene_generation,
                user_ranges: &user_ranges,
                def_ascii: true,
                cfg,
                term_reinit,
                cfg_map: None,
            },
            key,
        )
        .wakes_renderer()
    }

    #[test]
    fn lowercase_x_cycles_scene_forward() {
        let mut cloud = make_test_cloud();
        let mut frame = Frame::new(cloud.cols, cloud.lines, cloud.palette.bg);
        let mut charset_preset = String::from("binary");
        let mut scene_name = String::from("monolith");
        let mut scene_generation: u64 = 0;

        call_handle_keybinding_with_scene(
            &mut cloud,
            &mut frame,
            &key('x'),
            &mut charset_preset,
            &mut scene_name,
            &mut scene_generation,
            &make_test_config(),
            &default_term_reinit(),
        );

        assert_eq!(scene_name, "lorenz");
        assert_eq!(cloud.active_scene(), "lorenz");
    }

    #[test]
    fn x_repeated_uses_forward_scene_order() {
        // v30 simplify: lowercase-only shortcuts. Uppercase 'X' removed;
        // this test now verifies lowercase 'x' repeated cycles forward.
        let mut cloud = make_test_cloud();
        let mut frame = Frame::new(cloud.cols, cloud.lines, cloud.palette.bg);
        let mut charset_preset = String::from("binary");
        let mut scene_name = String::from("monolith");
        let mut scene_generation: u64 = 0;
        let mut visited = Vec::new();

        for _ in 0..4 {
            call_handle_keybinding_with_scene(
                &mut cloud,
                &mut frame,
                &key('x'),
                &mut charset_preset,
                &mut scene_name,
                &mut scene_generation,
                &make_test_config(),
                &default_term_reinit(),
            );
            visited.push(scene_name.clone());
        }

        // 31-scene cycle (NIGHT-lts-5 owner approval: the signature
        // pair leads, monolith sits at position 3): from monolith
        // the forward order is lorenz -> matrix -> vortex -> flux.
        assert_eq!(visited, ["lorenz", "matrix", "vortex", "flux"]);
        assert_eq!(cloud.active_scene(), "flux");
    }

    #[test]
    fn uppercase_x_cycles_scene_in_reverse() {
        // v50.0.0-beta.7: uppercase 'X' now cycles scenes in reverse
        // (same pattern as c/C for colors and s/S for charsets).
        let mut cloud = make_test_cloud();
        let mut frame = Frame::new(cloud.cols, cloud.lines, cloud.palette.bg);
        let mut charset_preset = String::from("binary");
        let mut scene_name = String::from("monolith");
        let mut scene_generation: u64 = 0;

        call_handle_keybinding_with_scene(
            &mut cloud,
            &mut frame,
            &key('X'),
            &mut charset_preset,
            &mut scene_name,
            &mut scene_generation,
            &make_test_config(),
            &default_term_reinit(),
        );

        // 'X' on monolith (index 2 in SCENE_ORDER, NIGHT-lts-5) should
        // go to sorgonemous_intrascals (index 1, the black hole, the
        // second signature).
        assert_eq!(
            scene_name, "sorgonemous_intrascals",
            "uppercase X must cycle scene in reverse"
        );
    }

    #[test]
    fn uppercase_c_reverses_color_cycle() {
        // shift+c (KeyCode::Char('C')) cycles the color scheme backward.
        // Restored per owner instruction: shift+c/s is the simple reverse-
        // cycle binding (c/C = forward/backward color, s/S = forward/backward
        // charset). Replaces the v30-simplify removal of uppercase 'C'.
        let mut cloud = make_test_cloud();
        let mut frame = Frame::new(cloud.cols, cloud.lines, cloud.palette.bg);
        let mut charset_preset = String::from("binary");
        let mut scene_name = String::from("monolith");
        let mut scene_generation: u64 = 0;

        // Snapshot the forward-cycle neighbor so we can verify 'C' lands on
        // the same scheme that 'c' would have produced on a fresh cloud —
        // i.e. pressing 'C' on the default scheme yields the scheme that sits
        // immediately before it in the catalog (wrap-around to the last).
        let forward_neighbor = {
            let mut probe = make_test_cloud();
            probe.set_color_scheme(cycle_color_scheme(probe.color_scheme(), 1));
            probe.color_scheme()
        };
        // Pressing 'C' once should wrap to the scheme that, when cycled
        // forward once, returns to the default. So 'C' then 'c' == default.
        let default_scheme = cloud.color_scheme();

        call_handle_keybinding_with_scene(
            &mut cloud,
            &mut frame,
            &key('C'),
            &mut charset_preset,
            &mut scene_name,
            &mut scene_generation,
            &make_test_config(),
            &default_term_reinit(),
        );

        // 'C' must change the scheme (not be a no-op)...
        assert_ne!(
            cloud.color_scheme(),
            default_scheme,
            "uppercase C should reverse-cycle the color scheme"
        );
        // ...and it must land on the scheme immediately before the default
        // (i.e. cycling forward from the 'C' result returns to default).
        assert_eq!(
            cycle_color_scheme(cloud.color_scheme(), 1),
            default_scheme,
            "uppercase C should produce the reverse neighbor of the default scheme"
        );
        // Sanity: 'C' produces the wrap-around neighbor (last in catalog),
        // which is also the scheme that 'c' starting from the default's
        // reverse neighbor would produce. Concretely: 'c' from default gives
        // forward_neighbor; 'C' from default gives forward_neighbor's
        // reverse neighbor (== default). Verify the inverse relationship.
        let _ = forward_neighbor; // silence unused warning if cycle order changes
    }

    #[test]
    fn uppercase_s_reverses_charset_cycle() {
        // shift+s (KeyCode::Char('S')) cycles the charset preset backward.
        // Restored per owner instruction. See uppercase_c_reverses_color_cycle
        // for the rationale.
        let mut cloud = make_test_cloud();
        let mut frame = Frame::new(cloud.cols, cloud.lines, cloud.palette.bg);
        let mut charset_preset = String::from("binary");
        let mut scene_name = String::from("monolith");
        let mut scene_generation: u64 = 0;
        let charset_before = charset_preset.clone();

        call_handle_keybinding_with_scene(
            &mut cloud,
            &mut frame,
            &key('S'),
            &mut charset_preset,
            &mut scene_name,
            &mut scene_generation,
            &make_test_config(),
            &default_term_reinit(),
        );

        // 'S' must change the charset preset (not be a no-op)...
        assert_ne!(
            charset_preset, charset_before,
            "uppercase S should reverse-cycle the charset preset"
        );
        // ...and cycling forward from the result returns to the original.
        assert_eq!(
            cycle_charset_preset(&charset_preset, 1),
            charset_before,
            "uppercase S should produce the reverse neighbor of the original preset"
        );
    }

    #[test]
    fn tab_key_is_ignored() {
        let mut cloud = make_test_cloud();
        let mut frame = Frame::new(cloud.cols, cloud.lines, cloud.palette.bg);
        let mut charset_preset = String::from("binary");

        let shading_before = cloud.shading_distance;
        let pause_before = cloud.pause;
        let color_before = cloud.color_scheme();

        let result = call_handle_keybinding(
            &mut cloud,
            &mut frame,
            &tab_key(),
            &mut charset_preset,
            &make_test_config(),
            &default_term_reinit(),
        );

        assert!(!result, "Tab should not signal a keybinding action");
        assert_eq!(
            cloud.shading_distance, shading_before,
            "Tab should not toggle shading mode"
        );
        assert_eq!(cloud.pause, pause_before, "Tab should not toggle pause");
        assert_eq!(
            cloud.color_scheme(),
            color_before,
            "Tab should not change color scheme"
        );
    }

    #[test]
    fn backtab_key_is_ignored() {
        let mut cloud = make_test_cloud();
        let mut frame = Frame::new(cloud.cols, cloud.lines, cloud.palette.bg);
        let mut charset_preset = String::from("binary");

        let shading_before = cloud.shading_distance;

        let result = call_handle_keybinding(
            &mut cloud,
            &mut frame,
            &backtab_key(),
            &mut charset_preset,
            &make_test_config(),
            &default_term_reinit(),
        );

        assert!(!result, "BackTab should not signal a keybinding action");
        assert_eq!(
            cloud.shading_distance, shading_before,
            "BackTab should not toggle shading mode"
        );
    }

    #[test]
    fn tab_does_not_toggle_pause() {
        let mut cloud = make_test_cloud();
        let mut frame = Frame::new(cloud.cols, cloud.lines, cloud.palette.bg);
        let mut charset_preset = String::from("binary");

        assert!(!cloud.pause, "cloud should start unpaused");

        call_handle_keybinding(
            &mut cloud,
            &mut frame,
            &tab_key(),
            &mut charset_preset,
            &make_test_config(),
            &default_term_reinit(),
        );

        assert!(!cloud.pause, "Tab should not pause the rain");
    }

    #[test]
    fn tab_does_not_change_color_or_charset() {
        let mut cloud = make_test_cloud();
        let mut frame = Frame::new(cloud.cols, cloud.lines, cloud.palette.bg);
        let mut charset_preset = String::from("binary");

        let color_before = cloud.color_scheme();

        call_handle_keybinding(
            &mut cloud,
            &mut frame,
            &tab_key(),
            &mut charset_preset,
            &make_test_config(),
            &default_term_reinit(),
        );

        assert_eq!(
            cloud.color_scheme(),
            color_before,
            "Tab should not change color scheme"
        );
        assert_eq!(
            charset_preset, "binary",
            "Tab should not change charset preset"
        );
    }

    #[test]
    fn tab_does_not_force_ghost_background_redraw() {
        let mut cloud = make_test_cloud();
        let mut frame = Frame::new(cloud.cols, cloud.lines, cloud.palette.bg);
        let mut charset_preset = String::from("binary");

        call_handle_keybinding(
            &mut cloud,
            &mut frame,
            &tab_key(),
            &mut charset_preset,
            &make_test_config(),
            &default_term_reinit(),
        );

        assert!(
            !cloud.is_semantic_invalidate(),
            "Tab should not set semantic_invalidate"
        );
        assert!(
            !cloud.is_force_draw_everything(),
            "Tab should not set force_draw_everything"
        );
    }

    #[test]
    fn repeated_tab_is_stable() {
        let mut cloud = make_test_cloud();
        let mut frame = Frame::new(cloud.cols, cloud.lines, cloud.palette.bg);
        let mut charset_preset = String::from("binary");

        let shading_before = cloud.shading_distance;
        let pause_before = cloud.pause;

        for _ in 0..10 {
            call_handle_keybinding(
                &mut cloud,
                &mut frame,
                &tab_key(),
                &mut charset_preset,
                &make_test_config(),
                &default_term_reinit(),
            );
        }

        assert_eq!(
            cloud.shading_distance, shading_before,
            "10 Tab presses should not change shading mode"
        );
        assert_eq!(
            cloud.pause, pause_before,
            "10 Tab presses should not change pause state"
        );
        assert!(
            !cloud.is_semantic_invalidate(),
            "10 Tab presses should not set semantic_invalidate"
        );
        assert!(
            !cloud.is_force_draw_everything(),
            "10 Tab presses should not set force_draw_everything"
        );
    }

    // ───  regression: mouse click during idle must wake renderer ────────
    //
    // Bug: the mouse click handler used `let _ = register_activity(...)`,
    // silently discarding the return value. When the cloud was idle (30s
    // no input), a click did NOT trigger force_draw_everything or
    // next_frame=now. The click effect rendered at the throttled 30 FPS
    // idle cadence, causing the quantum ripple lifespan to expire before
    // the effect was fully visible — the "click effect immediately gone"
    // bug. Key presses already had the wake-on-idle behavior; mouse
    // clicks now match. (night-moonlight-1 note: the quantum ripple this
    // regression was filed against is removed outright — the wake-on-idle
    // fix stays required, because a click effect rendered at the 30 FPS
    // idle cadence still stutters its first frames.)
    //
    // This test verifies the register_activity contract: a click during
    // idle returns true (caller should force_draw + advance next_frame).

    #[test]
    fn mouse_click_during_idle_schedules_resync() {
        let start = Instant::now();
        let activity_time = start + Duration::from_secs(60);
        let mut pm = PowerManager::new(60.0, start);
        let mut last_resync_time = start;

        // Simulate a click during idle (was_idle = true).
        let should_force_draw = register_activity(
            &mut pm,
            &mut last_resync_time,
            activity_time,
            true,  // was_idle
            false, // force_resync
        );

        assert!(
            should_force_draw,
            "click during idle must return true (caller should force_draw + next_frame=now)"
        );
        assert_eq!(
            last_resync_time, activity_time,
            "click during idle must update last_resync_time"
        );
        assert!(
            !pm.is_idle(),
            "click must reset the idle timer so next frame runs at full FPS"
        );
    }

    #[test]
    fn mouse_click_while_active_does_not_force_resync() {
        let start = Instant::now();
        let activity_time = start + Duration::from_secs(1);
        let mut pm = PowerManager::new(60.0, start);
        let mut last_resync_time = start;

        // Simulate a click while active (was_idle = false).
        let should_force_draw = register_activity(
            &mut pm,
            &mut last_resync_time,
            activity_time,
            false, // was_idle
            false, // force_resync
        );

        assert!(
            !should_force_draw,
            "click while active must NOT force_draw (avoids redundant full redraws)"
        );
        assert_eq!(
            last_resync_time, start,
            "click while active must NOT update last_resync_time"
        );
        assert!(!pm.is_idle(), "click must still reset the idle timer");
    }
}

/// NIGHT-hunter-22 (F2): `duration_s` is the single duration source of
/// truth in CloudConfig. The raw `duration` twin (a verbatim copy of
/// `args.duration` one line away, same `Option<f64>` type — the
/// cross-wire hazard the hunter-3 audit cataloged as wart F2) was
/// deleted; these source-text contract assertions pin the deletion so
/// the twin cannot silently return.
#[cfg(test)]
mod nh22_f2_duration_single_source {
    const APP_RS: &str = include_str!("../../src/cli/app.rs");
    const BUILD_CLOUD_CFG_RS: &str = include_str!("../../src/cli/build_cloud_cfg.rs");
    const EVENT_LOOP_RS: &str = include_str!("../../src/interactive/event_loop.rs");

    #[test]
    fn cloudconfig_declares_exactly_one_duration_field() {
        // The validated field is present...
        assert!(
            APP_RS.contains("pub duration_s: Option<f64>"),
            "CloudConfig must declare the validated duration_s field"
        );
        // ...and the raw twin is gone (the whole point of F2: two
        // same-typed Option<f64> fields one line apart is the exact
        // shape that becomes a bug the day one gains another writer).
        assert!(
            !APP_RS.contains("pub duration: Option<f64>"),
            "the raw duration twin must not come back to CloudConfig"
        );
        // clone_config copies exactly one duration field.
        assert!(
            !APP_RS.contains("duration: self.duration,"),
            "clone_config must not copy a removed duration twin"
        );
    }

    #[test]
    fn build_cloud_cfg_threads_only_the_validated_field() {
        assert!(
            !BUILD_CLOUD_CFG_RS.contains("duration: args.duration,"),
            "build_cloud_cfg must not stuff the raw args.duration into CloudConfig"
        );
        assert!(
            BUILD_CLOUD_CFG_RS.contains("duration_s,"),
            "build_cloud_cfg threads the validated duration_s"
        );
    }

    #[test]
    fn event_loop_reads_only_duration_s() {
        // The pre-F2 end-time computation read duration_s as the trigger
        // and then cross-read `cfg.duration.unwrap_or(s)` — dead
        // defensiveness (the fields coincided by construction) that the
        // audit flagged. The single-source read replaces it.
        assert!(
            !EVENT_LOOP_RS.contains("cfg.duration.unwrap_or"),
            "the event loop must not cross-read a second duration field"
        );
        assert!(
            EVENT_LOOP_RS.contains("cfg\n        .duration_s"),
            "the end-time derivation reads duration_s (single source of truth)"
        );
    }
}
