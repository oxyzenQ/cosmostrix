// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! CloudConfig construction — extracted from `main.rs` to keep that file
//! under the 800-LOC cap. Pure code motion — no behavior change.
//!
//! Builds the final `CloudConfig` from validated CLI args + config file
//! values. The ~155-field struct literal is the largest single block in
//! main.rs; extracting it as a function keeps main.rs readable.

use crate::app::CloudConfig;
use crate::config::Args;
use crate::configfile;
use crate::termdetect::TerminalCaps;
use crate::ux;

use crate::color_tune::ColorTune;
use crate::palette::Palette;
use crate::rain_style::RainStyle;
use crate::runtime::{BoldMode, ColorMode, ColorScheme, ShadingMode};
use crate::types::constants::{MESSAGE_MAX_LEN, default_message_text};

/// Inputs collected from CLI arg validation in `main()`.
pub(crate) struct CfgInputs<'a> {
    pub args: &'a Args,
    pub color_mode: ColorMode,
    pub shading_mode: ShadingMode,
    pub bold_mode: BoldMode,
    pub effective_async: bool,
    pub default_bg: bool,
    pub color_scheme: ColorScheme,
    pub custom_palette: Option<Palette>,
    pub custom_palette_name: Option<String>,
    pub rain_style: RainStyle,
    pub glitch_pct: f32,
    pub glitch_low: u16,
    pub glitch_high: u16,
    pub linger_low: u16,
    pub linger_high: u16,
    pub short_pct: f32,
    pub die_early_pct: f32,
    pub max_dpc: u8,
    pub base_density: f32,
    pub density_auto: bool,
    pub speed: f32,
    pub chars: Vec<char>,
    pub charset_preset: String,
    pub user_ranges: Vec<(char, char)>,
    pub def_ascii: bool,
    pub target_fps: f64,
    pub color_tune: ColorTune,
    pub screen_size: Option<(u16, u16)>,
    pub term_caps: &'a TerminalCaps,
    pub duration_s: Option<f64>,
    pub bench_mode: bool,
    pub cli_explicit: crate::app::CliExplicit,
}

/// NIGHT-boost-3 (2026-09-24): resolve the effective perf-stats flag.
///
/// `--verbose` implies the full session telemetry in interactive mode
/// — the per-frame perf accounting (drawn/idle frames, dirty cells, work
/// time, pressure, utilization) AND the exit performance report print
/// with it. Rationale: the exit report is the single most valuable
/// debugging artifact a verbose session can produce (what the engine
/// actually DID, not just what it was configured to do), and requiring
/// a second, hidden flag for it buried the instrument. Benchmark mode
/// is excluded: it prints its own comprehensive report and would only
/// double-report (bench_helpers warns on the explicit flag for the
/// same reason).
#[must_use]
pub(crate) fn effective_perf_stats(explicit: bool, verbose: bool, bench_mode: bool) -> bool {
    explicit || (verbose && !bench_mode)
}

/// Build the final `CloudConfig` from validated inputs.
pub(crate) fn build_cloud_cfg(inp: CfgInputs<'_>) -> CloudConfig {
    // Note: `args` is `&Args` (immutable). The original main.rs used
    // `args.intro_color.take()` which mutates args. Since this function
    // receives an immutable reference, we clone instead — intro_color is
    // an Option<String>, cheap to clone once at startup.
    let CfgInputs {
        args,
        color_mode,
        shading_mode,
        bold_mode,
        effective_async,
        default_bg,
        color_scheme,
        custom_palette,
        custom_palette_name,
        rain_style,
        glitch_pct,
        glitch_low,
        glitch_high,
        linger_low,
        linger_high,
        short_pct,
        die_early_pct,
        max_dpc,
        base_density,
        density_auto,
        speed,
        chars,
        charset_preset,
        user_ranges,
        def_ascii,
        target_fps,
        color_tune,
        screen_size,
        term_caps,
        duration_s,
        bench_mode,
        cli_explicit,
    } = inp;
    // S-master-HUNT-24: the static CPU/TTY effects gate (owner directive:
    // pure-CPU/TTY terminals must not run the cosmetic effects layer).
    // Computed via the shared resolver (unit-tested against the exact
    // wiring inversion this gate shipped with in its first draft: the
    // `effects_auto_off_applicable` predicate answers "should effects be
    // OFF", so it must be NEGATED into the enable expression).
    let effects_enabled = resolve_effects_enabled(args.no_effects, bench_mode, term_caps);
    let cloud_cfg = CloudConfig {
        color_mode,
        shading_mode,
        bold_mode,
        async_mode: effective_async,
        default_bg,
        color_scheme,
        custom_palette,
        custom_palette_name,
        rain_style,
        glitch_enabled: args.glitch_level != crate::config::GlitchLevel::None,
        glitch_level: args.glitch_level,
        glitch_pct,
        glitch_low,
        glitch_high,
        linger_low,
        linger_high,
        short_pct,
        die_early_pct,
        max_dpc,
        density: base_density,
        speed,
        monolith_size: args.monolith_size,
        chars,
        // v50-beta.3: msg-mode gate + default message fallback.
        // Precedence (highest wins):
        //   1. CLI -m / -mb (always active — CLI wins over msg-mode=false)
        //   2. msg-mode=false → disable BOTH default AND config message
        //      (user must set msg-mode=true to use message/message-border config)
        //   3. config `message` / `message-border` (when msg-mode=true)
        //   4. default fallback "cosmostrix v<CARGO_PKG_VERSION>" with border
        //      (only when !bench_mode AND msg-mode=true)
        // Benchmark mode never shows a message overlay (keeps reports clean).
        // Version is dynamic (env! CARGO_PKG_VERSION), never hardcoded.
        message: {
            // msg_mode_effective: CLI flag wins (already applied via config_value
            // is_explicit); default true when neither CLI nor config sets it.
            let msg_mode_on = args.msg_mode.unwrap_or(true);
            // CLI explicit? Check is via clap's value_source — but for -m / -mb
            // we already have args.message set with the text. So:
            //   - If args.message is Some AND was set via CLI → always show
            //   - If args.message is Some AND was set via config → only if msg_mode_on
            //   - If args.message is None AND !bench_mode AND msg_mode_on → default
            // We can't easily distinguish CLI vs config origin here without
            // tracking is_explicit for the message flag. Instead: trust the
            // config_apply layer — when msg-mode=false AND no CLI -m/-mb,
            // args.message should already be None. main.rs doesn't need to
            // re-check. The msg_mode_on flag here only affects the DEFAULT
            // fallback (when args.message is None).
            let msg: Option<String> = if !bench_mode && args.message.is_none() && msg_mode_on {
                Some(default_message_text())
            } else {
                args.message.clone()
            };
            msg.as_deref().map(|m| {
                if m.len() > MESSAGE_MAX_LEN {
                    ux::die_input(format!(
                        "error: -m text exceeds {MESSAGE_MAX_LEN} character limit (got {})",
                        m.len()
                    ));
                }
                crate::message::sanitize_message_text(m)
            })
        },
        // v50: When the default message fallback fired (args.message was
        // None and !bench_mode), force border=true so the overlay looks
        // intentional. When the user explicitly set -m (no border), keep
        // their choice.
        message_border: args.message_border || (!bench_mode && args.message.is_none()),
        // v80.0.0-beta.2 msg-fill-style: pass the resolved reveal style through
        // (CLI -mfs/--msg-fill-style wins over the config key — resolved
        // earlier in config_apply; default engrave since the beta.2 champion).
        msg_fill_style: args.msg_fill_style,
        target_fps,
        xtermjs_host: term_caps.xtermjs_host, // (FPS-F1): live-reload cap
        default_fps_cap: term_caps.default_fps_cap,
        // NIGHT-hunter-22 F2: single duration source of truth — the
        // validated `duration_s` only (the raw args.duration twin was
        // deleted from CloudConfig).
        duration_s,
        bench_frames: args.bench_frames,
        benchmark: args.benchmark,
        bench_duration: crate::bench_helpers::resolve_bench_duration_args(&args.bench_duration),
        screen_size,
        color_tune,
        json: args.json,
        save_baseline: args.save_baseline.clone(),
        compare_baseline: args.compare_baseline.clone(),
        bench_io: args.bench_io,
        bench_all: args.bench_all,
        bench_scene: args.bench_scene.clone(),
        bench_cosmetics: args.bench_cosmetics,
        verbose: args.verbose,
        density_auto,
        base_density,
        perf_stats: effective_perf_stats(args.perf_stats, args.verbose, bench_mode),
        screensaver: args.screensaver,
        intro: resolve_intro_type(args.intro, term_caps, bench_mode),
        intro_color: args.intro_color.clone(),
        mouse: true, // v17: always-on (--mouse flag deleted)
        charset_preset,
        user_ranges,
        def_ascii,
        crystal_dragon: args.crystal_dragon.unwrap_or(false),
        power_dragon: args.power_dragon.unwrap_or(true),
        msg_mode: args.msg_mode.unwrap_or(true),
        // Auto-disable particle effects in bench mode — particles are
        // input-driven (mouse clicks, border touches) and never spawn
        // during a benchmark run. This means `cosmostrix --benchmark`
        // is equivalent to `cosmostrix --benchmark --no-effects` — the
        // user no longer needs to pass --no-effects explicitly to get
        // the cleanest bench numbers. The bench CONFIG report's
        // `no_effects` field will automatically show `true` for any
        // bench mode (--benchmark, --bench-all, --bench-frames).
        //
        // S-master-HUNT-24: the second half of the gate — CPU-rendered
        // terminals (VTE family, konsole, foot, xterm.js hosts, raw
        // console TTY) get effects auto-disabled at STARTUP (owner
        // directive: "effects like particles etc. must auto-disable when
        // a pure-CPU/TTY terminal is detected"). Three rounds of clock
        // fixes (HUNT-21/22/23) proved the particle family's clocks and
        // the output pacing were sound — the remaining reproductions on
        // foot/GNOME/kgx all trace to one fact: a CPU renderer cannot
        // drain the effects' ANSI volume at fullscreen cell counts, so
        // every congestion symptom (snow-ice sparks, stretched glitch
        // animations, stuck-then-dismiss) regenerates the moment the
        // effects layer runs there. The gate is static here (known
        // CPU-rendered) plus dynamic in the event loop (sustained drain
        // backoff disables effects mid-session for undetected CPU
        // terminals — see event_loop_post_draw.rs EffectsAutoGate).
        // `--no-effects` still wins outright; GPU terminals and unknown
        // terminals keep effects.
        effects_enabled,
        // ..and surface WHY when the auto-gate engaged (verbose channel;
        // also lands in the post-exit diagnostics so the behavior is
        // never mysterious).
        config_path_for_watcher: {
            // Termux fix: multi-candidate path resolution so the
            // watcher watches the file the user is ACTUALLY editing. On
            // Termux with XDG_CONFIG_HOME=$PREFIX/etc, the old single-
            // candidate resolver picked a system path the user wasn't
            // editing. The new resolver prioritizes $HOME/.config.
            let (resolved, existed) =
                configfile::resolve_watcher_config_path(args.config.as_deref());
            if crate::live_config_trace::live_reload_debug_enabled() {
                crate::live_config_trace::debug_trace(format_args!(
                    "watcher path resolved: {} (existed candidates: {})\n",
                    resolved.display(),
                    existed
                        .iter()
                        .map(|p| p.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            Some(resolved)
        },
        scene_name: {
            // NIGHT-firefly-1: display-only original-case swap. The
            // matching key stays lowercase (config_apply stores the
            // normalized name; every lookup normalizes internally), but
            // the string carried into runtime display state — the HUD
            // `scn:` line, the startup verbose `scene:` line, the
            // session report, the benchmark scene field — must show
            // what the config spells (`Tron_legacy`, not
            // `tron_legacy`), same contract the listings got in
            // NIGHT-cafe-1 and the charset preset in
            // NIGHT-dragon-fly-2. Builtin scenes and no-config runs
            // pass through unchanged (the helper returns None).
            let key = args.scene.as_deref().unwrap_or(crate::scene::DEFAULT_SCENE);
            crate::scene_custom::original_case_custom_scene_name(args.config.as_deref(), key)
                .unwrap_or_else(|| key.to_string())
        },
        // v20: track active custom scene name so live reload can re-apply
        // its fields when the user edits [scene-custom.<name>] in config.
        scene_custom_name: args.scene_custom.clone(),
        // v80.0.0-beta.2 (S-master-HUNT): the startup tracker is the LOCK —
        // the startup snapshot already resolved the block layer (explicit
        // CLI flags shadow block fields). The scene-custom tail block must
        // not re-derive fields over this lock; it re-fires only when the
        // config `scene` key or the ambient scheduler selects the block at
        // runtime (see CloudConfig::scene_custom_config_owned).
        scene_custom_config_owned: false,
        // Bug 3: tracker for CLI-explicit flags. v80.0.0-beta.1 owner contract: the
        // flags are the CLI LOCK — startup bakes CLI > config.toml > scene
        // defaults into this config; at runtime a config key overrides the
        // flag only while present (rebuild_cloud_config + the event-loop
        // scene-family restore fall back to these locked values when the
        // key is commented out).
        cli_explicit,
        // Ambient phase schedule (config-only). Collected from
        // `ambient.<HH-MM>` keys; empty = scheduler idles.
        ambient_schedule: crate::crystal_dragon_engine::ambient::collect_ambient_schedule(
            &configfile::load_config_file(args.config.as_deref()),
        ),
        // v50.0.0-beta.7: ambient-snapback-secs config key (config-only,
        // no CLI flag). None = use default AUTO_SNAPBACK_DELAY_SECS (30.0).
        // Range 0.0..=86400.0 validated by parse_secs_config. Invalid values
        // emit a startup error and fall back to None (default).
        // v80.0.0-alpha.2: human-duration forms accepted (30, 30s, 1m,
        // 1h30m) — same vocabulary as the -secs CLI flags.
        ambient_snapback_secs: configfile::load_config_file(args.config.as_deref())
            .get("ambient-snapback-secs")
            .and_then(|v| {
                crate::config_apply::parse_secs_config("ambient-snapback-secs", v, 0.0, 86400.0)
            }),
        // v80.0.0-alpha.1: crystal-dragon-secs — CLI > config merge already
        // resolved by apply_config_and_runtime_defaults into
        // args.crystal_dragon_secs (config_apply.rs). None = default 60.0
        // (CRYSTAL_DRAGON_POLLING_SECS). Same 0.0..=86400.0 range contract
        // as ambient-snapback-secs — the two knobs share one timeline.
        crystal_dragon_secs: args.crystal_dragon_secs,
    };

    // S-master-HUNT-24: surface the auto effects gate decision on the
    // verbose diagnostics channel — only when it actually changed the
    // outcome (not --no-effects, not bench mode; those silence effects
    // for different, already-documented reasons).
    if !args.no_effects && !bench_mode && effects_auto_off_applicable(term_caps) {
        crate::live_config::push_runtime_diag(&format!(
            "[auto-fx] cosmetic effects auto-disabled: CPU-rendered terminal detected via {} (a pure-CPU renderer cannot sustain the effects' ANSI rate; rain-core visuals are unaffected)",
            term_caps.effects_gate_source
        ));
    }

    // NIGHT-hunter-18 (2026-09-10 revision): the intro is identity —
    // it plays on EVERY terminal class, high or low. The earlier
    // auto-skip for low terminals was reverted by the owner's
    // directive ("don't disable any intro style for any condition
    // because that's important for the identity of cosmostrix");
    // only the cosmetic-effects layer is perf-gated (the auto-fx
    // gate above + --no-effects), never the intro.

    cloud_cfg
}

/// S-master-HUNT-24: the static CPU/TTY effects gate predicate.
///
/// True = cosmetic effects must be auto-disabled for this terminal:
/// `cpu_rendered` (VTE family / konsole / foot / xterm.js hosts) or
/// `console_tty` (raw Linux console / dumb). Extracted as a named
/// function so the gate is unit-testable without building a full
/// `CfgInputs` (the struct literal above stays a pure field map).
pub(crate) fn effects_auto_off_applicable(caps: &crate::termdetect::TerminalCaps) -> bool {
    caps.cpu_rendered || caps.console_tty
}

/// S-master-HUNT-24: resolve the final `CloudConfig.effects_enabled`.
///
/// Precedence: `--no-effects` wins outright; bench mode forces effects
/// off (particles never spawn there); otherwise the CPU/TTY auto-gate
/// turns effects OFF when [`effects_auto_off_applicable`] says the
/// terminal cannot sustain them.
///
/// NOTE the negation: `effects_auto_off_applicable` answers "should
/// effects be OFF" — the first draft of this gate ANDed the predicate
/// directly into the enable expression (inverting the gate: effects
/// stayed ON exactly on CPU terminals), caught only by the empirical
/// PTY harness. The resolver exists as one testable seam so the
/// wiring can never drift again.
pub(crate) fn resolve_effects_enabled(
    no_effects: bool,
    bench_mode: bool,
    caps: &crate::termdetect::TerminalCaps,
) -> bool {
    !no_effects && !bench_mode && !effects_auto_off_applicable(caps)
}

/// NIGHT-hunter-18 (2026-09-10 revision): resolve the final intro type.
///
/// The owner directive, revised: "don't disable any intro style for
/// any condition because that's important for the identity of
/// cosmostrix." The intro is identity — it plays on EVERY terminal
/// class, high-perf and low alike; only the cosmetic-effects layer is
/// perf-gated (S-master-HUNT-24's auto-fx + --no-effects), never the
/// intro. The earlier auto-skip of the built-in default on low
/// terminals (console TTY, dumb, pure-CPU renderers) was reverted by
/// this directive.
///
/// Precedence: an explicitly chosen `--intro` value ALWAYS wins (the
/// CLI-lock precedence chain); bench mode resolves to None (its args
/// pin it before this gate — a measurement run must not spend its
/// window on the intro); the built-in default stays Logo on every
/// terminal.
pub(crate) fn resolve_intro_type(
    intro: Option<crate::intro_style::IntroType>,
    caps: &crate::termdetect::TerminalCaps,
    bench_mode: bool,
) -> crate::intro_style::IntroType {
    use crate::intro_style::IntroType;
    let _ = caps; // identity contract: the terminal class never gates the intro
    if let Some(explicit) = intro {
        return explicit;
    }
    if bench_mode {
        return IntroType::None;
    }
    IntroType::Logo
}

#[cfg(test)]
mod hunt24_effects_gate_tests {
    //! S-master-HUNT-24: the static CPU/TTY effects gate predicate AND
    //! the wiring resolver. The resolver tests are the inversion guard:
    //! the first draft ANDed `effects_auto_off_applicable` (an
    //! "effects must be OFF" predicate) directly into the enable
    //! expression — effects stayed ON exactly on CPU terminals — and
    //! only the empirical PTY harness caught it. These tests lock the
    //! wiring semantics so a refactor can never re-invert it.

    use crate::termdetect::TerminalCaps;

    /// Minimal caps fixture with only the gate-relevant fields varied.
    fn caps(cpu_rendered: bool, console_tty: bool) -> TerminalCaps {
        TerminalCaps {
            sync_output: true,
            kitty_keyboard: false,
            has_alternate_screen: true,
            xtermjs_host: cpu_rendered,
            vscode_integrated: false,
            default_fps_cap: 240.0,
            dynamic_default_fps: 60.0,
            dynamic_fps_source: "test",
            phosphor_decay_mult: 1.0,
            ghost_brightness_cap: 0.0,
            speed_mult: 1.0,
            cpu_rendered,
            console_tty,
            effects_gate_source: "test",
        }
    }

    #[test]
    fn gate_off_on_gpu_and_unknown_terminals() {
        // GPU-classified and unknown terminals keep effects — the
        // dynamic congestion gate is their safety net, not a guess here.
        assert!(!super::effects_auto_off_applicable(&caps(false, false)));
    }

    #[test]
    fn gate_on_cpu_rendered_and_console_tty() {
        // Known CPU renderers (VTE / konsole / foot / xterm.js) and the
        // raw console TTY both silence effects at startup.
        assert!(super::effects_auto_off_applicable(&caps(true, false)));
        assert!(super::effects_auto_off_applicable(&caps(false, true)));
        assert!(super::effects_auto_off_applicable(&caps(true, true)));
    }

    #[test]
    fn resolver_keeps_effects_on_gpu_terminals() {
        assert!(super::resolve_effects_enabled(
            false,
            false,
            &caps(false, false)
        ));
    }

    #[test]
    fn resolver_disables_effects_on_cpu_terminals() {
        // THE inversion guard: cpu_rendered / console_tty must produce
        // effects_enabled == FALSE, not true.
        assert!(
            !super::resolve_effects_enabled(false, false, &caps(true, false)),
            "cpu_rendered must DISABLE effects (wiring inversion guard)"
        );
        assert!(
            !super::resolve_effects_enabled(false, false, &caps(false, true)),
            "console_tty must DISABLE effects (wiring inversion guard)"
        );
        assert!(
            !super::resolve_effects_enabled(false, false, &caps(true, true)),
            "cpu_rendered + console_tty must DISABLE effects"
        );
    }

    #[test]
    fn resolver_no_effects_and_bench_win() {
        // --no-effects wins on every terminal class (explicit user off).
        assert!(!super::resolve_effects_enabled(
            true,
            false,
            &caps(false, false)
        ));
        assert!(!super::resolve_effects_enabled(
            true,
            false,
            &caps(true, false)
        ));
        // Bench mode forces effects off everywhere (particles never
        // spawn there) — including GPU terminals.
        assert!(!super::resolve_effects_enabled(
            false,
            true,
            &caps(false, false)
        ));
        assert!(!super::resolve_effects_enabled(
            false,
            true,
            &caps(true, false)
        ));
    }
}

#[cfg(test)]
mod hunter18_intro_gate_tests {
    //! NIGHT-hunter-18 (2026-09-10 revision): the intro is identity —
    //! it plays on EVERY terminal class, high or low. The owner's
    //! revised directive ("don't disable any intro style for any
    //! condition because that's important for the identity of
    //! cosmostrix") reverted the earlier auto-skip for low terminals:
    //! only the cosmetic-effects layer is perf-gated (the hunt24
    //! tests next door), never the intro. An explicit --intro still
    //! always wins (CLI-lock precedence) and bench mode still pins
    //! None (a measurement window is not a terminal condition).

    use crate::intro_style::IntroType;
    use crate::termdetect::TerminalCaps;

    /// Minimal caps fixture with only the gate-relevant fields varied
    /// (same shape as the hunt24 fixture — stable test fixtures are
    /// this repo's accepted duplication).
    fn caps(cpu_rendered: bool, console_tty: bool) -> TerminalCaps {
        TerminalCaps {
            sync_output: true,
            kitty_keyboard: false,
            has_alternate_screen: true,
            xtermjs_host: cpu_rendered,
            vscode_integrated: false,
            default_fps_cap: 240.0,
            dynamic_default_fps: 60.0,
            dynamic_fps_source: "test",
            phosphor_decay_mult: 1.0,
            ghost_brightness_cap: 0.0,
            speed_mult: 1.0,
            cpu_rendered,
            console_tty,
            effects_gate_source: "test",
        }
    }

    #[test]
    fn high_perf_terminals_keep_the_logo_intro() {
        // Peak power on high-perf terminals: the built-in default
        // stays Logo (the full cinematic sequence plays).
        assert_eq!(
            super::resolve_intro_type(None, &caps(false, false), false),
            IntroType::Logo
        );
    }

    #[test]
    fn low_terminals_keep_the_logo_intro() {
        // The identity contract (owner revision 2026-09-10): console
        // TTYs, dumb terminals and pure-CPU renderers play the SAME
        // intro — the terminal class never gates it. The effects
        // layer auto-disables there (hunt24), the intro does not.
        assert_eq!(
            super::resolve_intro_type(None, &caps(true, false), false),
            IntroType::Logo
        );
        assert_eq!(
            super::resolve_intro_type(None, &caps(false, true), false),
            IntroType::Logo
        );
        assert_eq!(
            super::resolve_intro_type(None, &caps(true, true), false),
            IntroType::Logo
        );
    }

    #[test]
    fn explicit_intro_always_wins() {
        // The CLI-lock precedence chain: a user who explicitly asks
        // for an intro style gets it on any terminal.
        assert_eq!(
            super::resolve_intro_type(Some(IntroType::Logo), &caps(true, true), false),
            IntroType::Logo
        );
        assert_eq!(
            super::resolve_intro_type(Some(IntroType::Cosmic), &caps(true, true), false),
            IntroType::Cosmic
        );
        // And an explicit none stays none on a high-perf terminal.
        assert_eq!(
            super::resolve_intro_type(Some(IntroType::None), &caps(false, false), false),
            IntroType::None
        );
    }

    #[test]
    fn bench_mode_resolves_to_none() {
        // Bench mode never plays the intro; the resolver reflects it
        // even if the args arrive unpinned (a measurement window is
        // not a terminal condition — the identity rule does not
        // reach it).
        assert_eq!(
            super::resolve_intro_type(None, &caps(false, false), true),
            IntroType::None
        );
    }
    // ── NIGHT-boost-3: effective_perf_stats truth table ─────────────────
    //
    // The --verbose implication is the critical-infra contract: one flag
    // gives config (startup) + behavior (live diagnostics) + telemetry
    // (exit report). Each row pins one arm of the truth table so a future
    // refactor cannot silently drop an arm.

    #[test]
    fn perf_stats_explicit_flag_alone_enables() {
        assert!(super::effective_perf_stats(true, false, false));
    }

    #[test]
    fn perf_stats_verbose_implies_in_interactive_mode() {
        assert!(
            super::effective_perf_stats(false, true, false),
            "--verbose must imply the session telemetry in interactive mode"
        );
    }

    #[test]
    fn perf_stats_verbose_does_not_imply_in_bench_mode() {
        assert!(
            !super::effective_perf_stats(false, true, true),
            "benchmark mode emits its own report; the implication must not double-report"
        );
    }

    #[test]
    fn perf_stats_explicit_flag_survives_bench_mode() {
        // An explicit --perf-stats in bench mode still lands in the config
        // (bench_helpers warns about the redundancy; the flag is honored).
        assert!(super::effective_perf_stats(true, false, true));
    }

    #[test]
    fn perf_stats_neither_flag_is_off() {
        assert!(!super::effective_perf_stats(false, false, false));
    }

    #[test]
    fn perf_stats_both_flags_is_on() {
        assert!(super::effective_perf_stats(true, true, false));
    }
}
