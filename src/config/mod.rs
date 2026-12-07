// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! CLI argument definitions and help output generators.
//!
//! cosmostrix follows a curated simplicity philosophy:
//! - `--help` prints the full curated reference manual (single-tier help)
//! - `--glitch-level` provides a grouped interface over individual tuning knobs
//! - Advanced parameters remain functional but hidden from the casual user.

// Submodule declarations: config.rs / live_config.rs / test dirs are
// siblings under src/config/, re-exported `pub` so main.rs's
// `pub(crate) use config::*;` keeps the existing call sites working.
// ORDER MATTERS: live_config_trace precedes live_config (lr_trace! scope).
pub mod config_apply;
#[cfg(test)]
#[path = "../../test/config/config_apply_tests/mod.rs"]
pub mod config_apply_tests;
pub mod config_hints;
pub mod config_io;
#[cfg(test)]
#[path = "../../test/config/config_io_tests/mod.rs"]
pub mod config_io_tests;
pub mod configfile;
// NIGHT-hunter-22 (wart F1): loader + startup-parse memo (configfile re-export).
pub mod configfile_load;
#[cfg(test)]
#[path = "../../test/config/configfile_tests/mod.rs"]
pub mod configfile_tests;
pub mod fps_intent; // v80.0.0-beta.2 explicit-fps intent tracker
#[macro_use]
pub mod live_config_trace;
pub mod live_config;
pub mod live_config_poll;
pub mod live_config_state;

use std::io::IsTerminal;
use std::path::PathBuf;

use clap::Parser;

use crate::intro_style::IntroType;
use crate::msg_fill_style::MsgFillStyle;
use crate::runtime::MonolithSize;

#[must_use]
pub(crate) fn color_enabled_stdout() -> bool {
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    if matches!(std::env::var("CLICOLOR").ok().as_deref(), Some("0")) {
        return false;
    }
    // night-cafe-1: CLICOLOR_FORCE=1 forces colors even when piped -
    // the same env contract the capability ladder honors
    // (detect_color_capability names it "matches cargo behavior", the
    // zelynic forced-lane law). The gate used to ignore the force, so
    // a piped --help rendered plain while every other surface obeyed
    // the contract - one env, two laws. The probe answers for stdout,
    // so the force applies to stdout surfaces; stderr probes stay on
    // the ladder's own gate.
    if matches!(std::env::var("CLICOLOR_FORCE").ok().as_deref(), Some("1")) {
        return true;
    }
    std::io::stdout().is_terminal()
}

// v80.0.0-beta.2 fps-intent tracker (extracted to fps_intent.rs for the LOC cap). Re-exported for the call sites.
pub(crate) use fps_intent::{fps_explicit_source, record_fps_explicit};

// NIGHT-perf-2 LOC refactor (the fps_intent.rs precedent): the CLI value
// types (ColorBg, GlitchLevel, U16Range) + the explicit-bool value_parser
// moved to cli_value_types.rs to keep mod.rs under the 800-LOC cap after
// --bench-cosmetics joined Args. Pure code motion; re-exported so every
// existing `crate::config::X` path resolves unchanged.
mod cli_value_types;
pub(crate) use cli_value_types::parse_true_false;
#[cfg(test)]
pub(crate) use cli_value_types::test_parse_true_false;
pub use cli_value_types::{ColorBg, GlitchLevel, U16Range};

// Args — curated two-tier help design
//
// VISIBLE args appear in --help (the first impression).
// HIDDEN args are still fully functional but intentionally undocumented.

#[derive(Parser, Debug, Clone)]
#[command(
    name = "cosmostrix",
    version,
    disable_version_flag = true,
    disable_help_flag = true,
    about = env!("CARGO_PKG_DESCRIPTION"),
    after_help = "cosmostrix uses a diff-based rendering engine — only changed cells are redrawn, not the full screen.\nSee `cosmostrix --docs` for the full technical breakdown."
)]
pub struct Args {
    // === Common options (visible in --help) ===
    #[arg(
        short = 'c',
        long = "color",
        default_value = "green",
        help_heading = "Common options",
        display_order = 10,
        help = "Color theme or custom palette name (see --list-colors)"
    )]
    pub color: String,

    #[arg(
        long = "colors-custom",
        value_name = "NAME",
        help_heading = "Common options",
        display_order = 12,
        help = "Load a custom color palette from config (see --list-colors). Equivalent to -c <name> for custom palettes."
    )]
    pub colors_custom: Option<String>,

    #[arg(
        long = "color-tune",
        help_heading = "Common options",
        display_order = 11,
        help = "Tune theme colors (keys: sat=, bright=, head=, body=, tail=; range 0.0-3.0)"
    )]
    pub color_tune: Option<String>,

    // v30 simplify: --brightness/--saturation skip fields REMOVED (v17
    // ghosts — never read; the color-tune path has its own field below).
    #[arg(
        short = 'C',
        long = "charset",
        // depth-test fix: --charset-custom alias (UX parity with
        // --colors-custom/--scene-custom; clap alias keeps suggestions).
        alias = "charset-custom",
        default_value = "binary",
        help_heading = "Common options",
        display_order = 20,
        help = "Character set (see --list-charsets). Accepts built-in presets or custom names from [charset-custom.<name>]."
    )]
    pub charset: String,

    // v25: --charset-file CLI flag REMOVED. Custom charsets live in
    // config.toml under [charset-custom.<name>]; see --dump-config.
    #[arg(
        short = 'f',
        long = "fps",
        default_value_t = 60.0,
        help_heading = "Common options",
        display_order = 30,
        help = "Target FPS (interactive mode frame limiter). The loop sleeps \
                between frames to maintain this cap; press 'i' to see it as \
                `tgt:` in the HUD. In --benchmark mode sets simulation rate \
                only — does NOT cap render throughput (avg_fps in the report \
                is unconstrained; check `target_fps` to confirm what you set)."
    )]
    pub fps: f64,

    #[arg(
        short = 'S',
        long = "speed",
        default_value_t = 30.0,
        help_heading = "Common options",
        display_order = 40,
        help = "Rain speed"
    )]
    pub speed: f32,

    #[arg(
        short = 'd',
        long = "density",
        default_value_t = 1.0,
        help_heading = "Common options",
        display_order = 50,
        help = "Rain density"
    )]
    pub density: f32,

    #[arg(
        long = "monolith-size",
        default_value = "normal",
        value_enum,
        help_heading = "Advanced",
        display_order = 56,
        help = "Monolith segment cell scale"
    )]
    pub monolith_size: MonolithSize,

    #[arg(
        long = "async-mode",
        value_name = "BOOL",
        num_args = 1,
        value_parser = parse_true_false,
        help_heading = "Advanced",
        display_order = 57,
        help = "Async variable column speeds (true|false, default: true). false = uniform column speeds"
    )]
    pub async_mode: Option<bool>,

    #[arg(
        short = 's',
        long = "screensaver",
        help_heading = "Common options",
        display_order = 60,
        help = "Screensaver mode: only 'q' exits; interactive keys still work (see docs/SCREENSAVER_MODE.md)"
    )]
    pub screensaver: bool,

    #[arg(
        long = "intro",
        help_heading = "Common options",
        display_order = 61,
        value_enum,
        num_args = 0..=1,
        default_missing_value = "logo",
        help = "Show cinematic intro before rain begins (cosmic|logo|none, default: logo)"
    )]
    pub intro: Option<IntroType>,

    /// v50: intro color override. CLI flag `--intro-color <name>` accepts
    /// any builtin theme name (see --list-colors) or custom palette name.
    /// Also configurable via `intro-color = "energy-zen"` in config.toml.
    /// When set, the intro uses that theme; when unset, the intro uses
    /// the brand energy-zen palette (never the rain color).
    #[arg(
        long = "intro-color",
        value_name = "NAME",
        help_heading = "Common options",
        display_order = 62,
        help = "Intro color override (builtin theme name or custom palette, see --list-colors)"
    )]
    pub intro_color: Option<String>,

    // v17 mastery: --mouse flag DELETED. Mouse hover/click visual effects
    // are now ALWAYS ON (glow + the wave-equation click shockwave; reporting
    // always on, blocks text selection).
    #[arg(
        short = 'm',
        help_heading = "Common options",
        display_order = 70,
        help = "Overlay message (no border). Use -mb for border."
    )]
    pub message: Option<String>,

    /// v80.0.0-beta.1 msg-fill-style: reveal style (engrave default from
    /// beta.2 = owner champion; typewriter was the pre-beta.2 default;
    /// engrave adds the spark sidecar, hologram a scanline pass, glitch a
    /// CellReveal glyph_override, scorch a tint + smoke sidecar, cascade
    /// reuses slide_rows for drop-from-above). Also settable via the
    /// `msg-fill-style` config key; `-mfs` argv-expands to this flag.
    #[arg(
        long = "msg-fill-style",
        default_value = "engrave",
        value_enum,
        help_heading = "Common options",
        display_order = 71,
        help = "Message overlay reveal style (typewriter|fade|words|slide|instant|engrave|hologram|glitch|scorch|cascade|radar, default: engrave)"
    )]
    pub msg_fill_style: MsgFillStyle,

    #[arg(
        long = "glitch-level",
        default_value = "default",
        value_enum,
        help_heading = "Common options",
        display_order = 90,
        help = "Glitch intensity"
    )]
    pub glitch_level: GlitchLevel,

    #[arg(
        long = "scene",
        help_heading = "Common options",
        display_order = 96,
        help = "Apply a built-in scene (curated color + charset + speed + density, see --list-scenes)"
    )]
    pub scene: Option<String>,

    #[arg(
        long = "scene-custom",
        value_name = "NAME",
        help_heading = "Common options",
        display_order = 98,
        help = "Apply a user-defined custom scene from config (see --list-scenes)"
    )]
    pub scene_custom: Option<String>,

    // === CONFIG (visible in --help) ===
    #[arg(
        long = "config",
        value_name = "PATH",
        help_heading = "Config",
        display_order = 98,
        help = "Load config from an explicit file path"
    )]
    pub config: Option<PathBuf>,

    #[arg(
        long = "dump-config",
        help_heading = "Config",
        display_order = 99,
        num_args = 0..=1,
        default_missing_value = "",
        help = "Print example config to stdout, or write to <path> (whitelist-enforced)"
    )]
    pub dump_config: Option<String>,

    // v30 (2026-08-05): --force flag. Scoped to --dump-config ONLY (allows
    // overwriting an existing file); other write ops are unaffected.
    #[arg(
        long = "force",
        help_heading = "Config",
        display_order = 100,
        help = "Force overwrite when writing files. Currently affects \
                --dump-config ONLY: allows overwriting an existing file \
                at the target path. Other write operations are unaffected."
    )]
    pub force: bool,

    #[arg(
        long = "config-path",
        help_heading = "Config",
        display_order = 101,
        help = "Print the default config path and exit"
    )]
    pub config_path: bool,

    #[arg(
        long = "testconf",
        help_heading = "Config",
        display_order = 102,
        help = "Validate config.toml and report errors"
    )]
    pub testconf: bool,

    // === DIAGNOSTICS (visible in --help) ===
    #[arg(
        long = "doctor",
        help_heading = "Diagnostics",
        display_order = 100,
        help = "System compatibility report"
    )]
    pub doctor: bool,

    #[arg(
        long = "docs",
        help_heading = "Diagnostics",
        display_order = 105,
        help = "Print engine documentation and architecture overview"
    )]
    pub docs: bool,

    // night-signature-advanced-4 + night-frontier-Z1 + night-netrunner-Z1:
    // the six-depth
    // signature report is a
    // SUBCOMMAND (`cosmostrix sig`), dispatched pre-clap in
    // argv_expand.rs — the retired `--sig` flag spelling is reported by
    // clap as any unknown flag (owner directive: subcommand only).
    #[arg(
        long = "benchmark",
        help_heading = "Diagnostics",
        display_order = 110,
        help = "Renderer benchmark (5s default; override with --bench-duration)"
    )]
    pub benchmark: bool,

    #[arg(
        long = "bench-duration",
        help_heading = "Diagnostics",
        display_order = 111,
        help = "Benchmark duration (default 5s; max 24h — hard OS-protection ceiling). Accepts: 5, 6s, 30m, 1h30m, 0.5d"
    )]
    pub bench_duration: Option<String>,

    #[arg(
        long = "screen-size",
        help_heading = "Diagnostics",
        display_order = 113,
        help = "Fixed screen size WxH (e.g. 120x40). Min 1x1, \
                max 1024x500 interactive / 7680x4320 (8K UHD) bench"
    )]
    pub screen_size: Option<String>,

    #[arg(
        long = "json",
        help_heading = "Diagnostics",
        display_order = 112,
        help = "Output benchmark as JSON (use with --benchmark)"
    )]
    pub json: bool,

    #[arg(
        long = "save-baseline",
        help_heading = "Diagnostics",
        display_order = 114,
        help = "Save benchmark JSON to file (whitelist-enforced)"
    )]
    pub save_baseline: Option<String>,

    #[arg(
        long = "compare-baseline",
        help_heading = "Diagnostics",
        display_order = 115,
        help = "Compare benchmark against saved baseline JSON"
    )]
    pub compare_baseline: Option<String>,

    #[arg(
        long = "bench-io",
        help_heading = "Diagnostics",
        display_order = 116,
        help = "Benchmark with wet terminal I/O (writes ANSI to /dev/null). \
                Measures real write bandwidth + latency. Default: dry (no I/O)."
    )]
    pub bench_io: bool,

    #[arg(
        long = "bench-all",
        help_heading = "Diagnostics",
        display_order = 117,
        help = "Run benchmark across multiple screen sizes (6x6 to 200x60). \
                Prints a Scaling summary table. Use with --bench-duration for \
                per-size duration (default 2s each)."
    )]
    pub bench_all: bool,

    #[arg(
        long = "bench-scene",
        value_name = "NAME",
        value_parser = ["lean", "production-draw"],
        help_heading = "Diagnostics",
        display_order = 118,
        help = "Benchmark I/O scene: 'lean' (default, emit_cell_lean) or \
                'production-draw' (mirrors Terminal::draw full-redraw path — \
                MoveTo per row + ColorCache SGR + BOLT bold escape). Use \
                'production-draw' to measure the BOLT-backed production \
                render path; pair with --bench-io to write ANSI to /dev/null. \
                Strict: typos are rejected at parse time, not silently \
                fallback'd to the default lean path."
    )]
    pub bench_scene: Option<String>,

    /// NIGHT-perf-2: dedicated benchmark harness for the render paths the
    /// Z-6 bench-mode contract deliberately skips (message overlay
    /// draw_message + border-cross detection, plus the per-frame HUD
    /// refresh_colors/write_to_frame/metric-tick block). Opt-in: use with
    /// --benchmark. Default bench stays critical-path-only (owner
    /// directive, Z-6); this flag exists so the skipped paths get their
    /// own A/B-able 10s measurement instead of staying invisible to
    /// --benchmark forever.
    #[arg(
        long = "bench-cosmetics",
        help_heading = "Diagnostics",
        display_order = 119,
        requires = "benchmark",
        help = "Benchmark the bench-skipped cosmetics paths: message overlay \
                + HUD write into the measured frame (use with --benchmark). \
                Measures what Z-6 bench mode deliberately skips; pair with \
                --message/--msg-fill-style/--message-border to pick the \
                overlay configuration."
    )]
    pub bench_cosmetics: bool,

    // v30 simplify: --info skip field REMOVED. Was a v17 ghost (CLI flag
    // deleted in v17, merged into --doctor). No consumer ever read this.
    // NIGHT-dragon-fly-1 (field-audit C7 fix): was `bool` (clap SetTrue),
    // which REJECTED a repeated `--reset-terminal --reset-terminal` with
    // "cannot be used multiple times" (exit 2) — bad UX for an emergency
    // recovery flag a user may paste twice in a panic. ArgAction::Count
    // makes the flag repeat-safe (idempotent): any count > 0 fires the
    // reset, extra occurrences are harmless.
    #[arg(
        long = "reset-terminal",
        help_heading = "Diagnostics",
        display_order = 130,
        action = clap::ArgAction::Count,
        help = "Destructive terminal recovery: clears screen, purges scrollback, resets modes (repeat-safe: harmless to run twice)"
    )]
    pub reset_terminal: u8,

    // === DISCOVERY (visible in --help) ===
    #[arg(
        long = "list-colors",
        help_heading = "Discovery",
        display_order = 200,
        help = "Show compact color theme names"
    )]
    pub list_colors: bool,

    #[arg(
        long = "list-charsets",
        help_heading = "Discovery",
        display_order = 210,
        help = "Show available charset presets"
    )]
    pub list_charsets: bool,

    #[arg(
        long = "list-scenes",
        help_heading = "Discovery",
        display_order = 230,
        help = "Show available built-in and custom scenes"
    )]
    pub list_scenes: bool,

    #[arg(
        long = "show-scene",
        value_name = "NAME",
        help_heading = "Discovery",
        display_order = 231,
        help = "Show full details for a built-in or custom scene"
    )]
    pub show_scene: Option<String>,

    // === HELP (visible in --help) ===
    //
    // v30 simplify: --help-detail was merged into --help. The curated
    // advanced reference manual that --help-detail used to print is now
    // printed by --help itself. cosmostrix now has a single-tier help
    // surface: --help is the full reference, not a stripped-down summary.
    //
    // disable_help_flag = true on the #[command] macro prevents clap from
    // auto-generating its own --help (which would only print the {all-args}
    // auto-list). We define our own --help field below and intercept it in
    // main.rs to call help_detail::print_help().
    #[arg(
        long = "help",
        short = 'h',
        help_heading = "Help",
        display_order = 300,
        help = "Print the full reference manual"
    )]
    pub help: bool,

    #[arg(
        long = "version",
        short = 'V',
        help_heading = "Help",
        display_order = 320,
        help = "Print complete version and build information"
    )]
    pub version: bool,

    #[arg(
        long = "check-update",
        help_heading = "Help",
        display_order = 330,
        help = "Check the latest upstream release"
    )]
    pub check_update: bool,

    #[arg(
        long = "verbose",
        short = 'v',
        help_heading = "Diagnostics",
        display_order = 130,
        help = "Print diagnostic info + session telemetry to stderr (debugging)"
    )]
    pub verbose: bool,

    // v50-beta.3: --async-mode CLI flag now exists (was config-only).
    // See the ADVANCED section above for the flag definition.
    #[arg(
        short = 'b',
        long = "bold",
        default_value_t = 1,
        hide = true,
        help = "Bold style: 0=off, 1=random, 2=all (min 0 max 2)"
    )]
    pub bold: u8,

    #[arg(
        long = "color-bg",
        default_value_t = ColorBg::Black,
        value_enum,
        hide = true,
        help = "Background mode (black, default-background)"
    )]
    pub color_bg: ColorBg,

    #[arg(
        long = "duration",
        hide = true,
        value_parser = crate::cli::cli_parse::parse_secs_f64,
        help = "Stop after N seconds (min 0.1 max 86400 = 24h hard ceiling; accepts 5, 5s, 1m, 1h30m, 0.5d; 0 disables)"
    )]
    pub duration: Option<f64>,

    #[arg(
        long = "perf-stats",
        hide = true,
        help = "Print performance statistics summary on exit"
    )]
    pub perf_stats: bool,

    #[arg(
        long = "bench-frames",
        hide = true,
        help = "Run headless benchmark for N frames and exit",
        // Phase 5 (P3-6): reject 0 — a 0-frame benchmark produces a 0-FPS
        // report with warmup running, which looks like a real measurement.
        // value_parser range(1..) makes clap reject --bench-frames 0 at
        // parse time with a clear error before any allocation or warmup.
        //
        // night-dragon-fly-2: `1..` exposed the full u64 range, so a
        // typo'd frame count ran unbounded — the only time knob without
        // the courteous-guest ceiling. 1e9 is far past any real workload
        // (even an 8K bench at ~6 fps would need ~4.7 years) and matches
        // the documented ceiling in the --bench-frames help section.
        value_parser = clap::value_parser!(u64).range(1..=1_000_000_000)
    )]
    pub bench_frames: Option<u64>,

    /// night-frontier-Z1 (Proof Moat 1a): the deterministic replay
    /// oracle. Renders a fixed-seed, anchored-clock, pinned-screen
    /// frame sequence headlessly and prints one blake3 hash line per
    /// N frames plus a folded `replay-digest:` line — two runs of the
    /// same invocation must produce byte-identical digests (asserted
    /// in-process by the replay tests and across processes by the CI
    /// replay-oracle step). `--bench-frames` and `--screen-size` stay
    /// honored as deterministic inputs to the sequence; everything
    /// host-dependent (env screen, terminal size, Crystal Dragon
    /// polling) is force-disabled so the digest pins the render
    /// contract, not the machine.
    #[arg(
        long = "bench-replay",
        hide = true,
        help = "Run the deterministic replay oracle (pinned blake3 frame-sequence hashes) and exit"
    )]
    pub bench_replay: bool,

    /// Crystal Dragon Engine: ambient intelligence for palette drift.
    ///
    /// Maps system state (CPU or clock) to a temperature group
    /// (Cold/Medium/Hot) and selects color themes probabilistically.
    /// Polls every `--crystal-dragon-secs` (default 60) with 300ms OKLab
    /// transitions. v50-beta.3: explicit `true`/`false` value required
    /// (bare flag errors to prevent silent toggle).
    #[arg(
        long = "crystal-dragon",
        value_name = "BOOL",
        num_args = 1,
        value_parser = parse_true_false,
        help = "Enable Crystal Dragon ambient color drift (true|false, default: false)"
    )]
    pub crystal_dragon: Option<bool>,

    /// v80.0.0-alpha.1: Crystal Dragon drift cadence (seconds).
    ///
    /// Tunable harmony knob for combining crystal-dragon with ambient
    /// snapback — the drift cycle and the snapback timer share one
    /// timeline, so the owner/user can align both online (CLI, config,
    /// live-reload). Range 0.0..=86400.0 (same as ambient-snapback-secs);
    /// default 60.0. v80.0.0-alpha.1 (S-master-HUNT-3): the min-dwell anti-flicker floor
    /// is min(60s, cadence) — an explicit faster cadence lowers the
    /// floor to match (the knob is real); at/above default the 60s floor
    /// applies. 86400 = once per 24h; 0.0 = poll every tick (degenerate).
    /// Config key: `crystal-dragon-secs`. v80.0.0-alpha.2: accepts the shared
    /// human duration vocabulary (60, 60s, 1m, 1h30m, 45.5s) at clap level
    /// (`cli::cli_parse::parse_secs_f64`); field stays `Option<f64>`.
    #[arg(
        long = "crystal-dragon-secs",
        value_name = "SECS",
        num_args = 1,
        value_parser = crate::cli::cli_parse::parse_secs_f64,
        help = "Crystal Dragon drift cadence (0.0-86400.0 seconds = 24h ceiling, default: 60; accepts 60, 60s, 1m, 1h30m, 0.5d) — tune harmony with ambient-snapback-secs"
    )]
    pub crystal_dragon_secs: Option<f64>,

    /// v50: Power Dragon toggle. CLI flag `--power-dragon <true|false>`.
    /// When false, disables aggressive_throttle + idle FPS reduction
    /// (rain stays at user density/speed regardless of CPU pressure;
    /// v80.0.0-beta.1 enforced on the render path — pressure feed gated
    /// to 0.0, stale aggressive_throttle released). Default: true.
    /// Bare flag errors (explicit true/false required).
    #[arg(
        long = "power-dragon",
        value_name = "BOOL",
        num_args = 1,
        value_parser = parse_true_false,
        help = "Power Dragon adaptive protection (true|false, default: true)"
    )]
    pub power_dragon: Option<bool>,

    /// v50-beta.3: msg-mode toggle. Master switch for the message overlay
    /// subsystem: when false, disables BOTH the default message AND any
    /// `message`/`message-border` config key; CLI `-m`/`-mb` always wins
    /// over this. Default: true. Also configurable via `msg-mode = false`
    /// in config.toml. Bare `--msg-mode` (no value) errors (no silent toggle).
    #[arg(
        long = "msg-mode",
        value_name = "BOOL",
        num_args = 1,
        value_parser = parse_true_false,
        help = "Message overlay master switch (true|false, default: true)"
    )]
    pub msg_mode: Option<bool>,

    /// PERF-4: disable ALL cosmetic effects — every subsystem in the
    /// --no-effects inventory (enumerated once in `cli/help_text.rs`).
    /// CLI-only, no config. When set, set_mouse_click skips wave
    /// injection, detect_border_touch returns early, and spawn_anomaly
    /// returns early. Useful for VTE terminals where particle effects
    /// cause lag.
    /// Default: false (effects on).
    ///
    /// Renamed from --disable-effects to --no-effects in v50.0.0-beta.7 for
    /// CLI ergonomics (the common `--no-*` CLI naming convention). Typing
    /// --disable-effects now triggers clap's built-in "did you mean?" hint
    /// (enabled via the `suggestions` clap feature in Cargo.toml).
    #[arg(
        long = "no-effects",
        help = "Disable all cosmetic effects (click flash, anomaly zones, border-touch glow, CRT vignette) — useful for slow terminals"
    )]
    pub no_effects: bool,

    // Helper: default true for power_dragon (clap defaults bool to false,
    // so we set it true in main.rs after parse).
    // The config_apply.rs parse path overrides this when config.toml
    // has `power-dragon = false`.
    #[arg(
        short = 'g',
        long = "glitch-ms",
        default_value = "300,400",
        hide = true,
        help = "Glitch duration range in ms: LOW,HIGH (min 1 max 5000)"
    )]
    pub glitch_ms: U16Range,

    // v17 mastery: --glitchpct CLI flag REMOVED. Use --glitch-level instead.
    // Field kept for internal use (set by glitch_level preset via config_apply).
    #[arg(skip = 10.0_f32)]
    pub glitch_pct: f32,

    #[arg(
        short = 'l',
        long = "linger-ms",
        default_value = "1,3000",
        hide = true,
        help = "Linger time range in ms: LOW,HIGH (min 1 max 60000)"
    )]
    pub linger_ms: U16Range,

    #[arg(
        short = 'M',
        long = "shading-mode",
        default_value_t = 1,
        hide = true,
        help = "Shading: 0=random, 1=cinematic (min 0 max 1)"
    )]
    pub shading_mode: u8,

    // Hidden boolean: set only by the -mb argv pre-expansion in main.rs.
    // No long form exposed; users interact via -m / -mb exclusively.
    #[arg(
        long = "message-border",
        hide = true,
        help = "(internal) message box border option; use -mb instead"
    )]
    pub message_border: bool,

    // v17 mastery: --maxdpc CLI flag REMOVED. Use --glitch-level instead.
    #[arg(skip = 3u8)]
    pub max_droplets_per_column: u8,

    // v30 simplify: --noglitch CLI flag REMOVED — a strict duplicate of
    // `--glitch-level none`; see REMOVED_FLAGS in src/validation/mod.rs.
    //
    // v17 mastery: --rippct / -r CLI flag REMOVED. Use --glitch-level instead.
    #[arg(skip = 33.33333_f32)]
    pub rippct: f32,

    // v17 mastery: --shortpct CLI flag REMOVED. Use --glitch-level instead.
    #[arg(skip = 50.0_f32)]
    pub shortpct: f32,

    #[arg(
        long = "color-mode",
        hide = true,
        help = "Force color mode (allowed: 0,16,8/256,24/32). Default: 24-bit if supported (COLORTERM), else 8-bit (TERM=...256color), else 16-color"
    )]
    pub colormode: Option<u16>,
}

// v50.0.0-beta.7 LOC refactor: list-printer functions extracted to
// list_printers.rs + colorize_help to colorize_help.rs to keep mod.rs
// under the 800-LOC hard cap.
mod colorize_help;
mod list_printers;
pub(crate) use colorize_help::colorize_help;
pub(crate) use list_printers::{
    print_list_charsets, print_list_colors, print_list_scenes, print_show_scene,
};
