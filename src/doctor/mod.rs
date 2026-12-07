// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Doctor diagnostics: environment, locale, charset, and terminal compatibility check.

use std::env;

use crate::charset::{Charset, charset_from_str};
use crate::config::{Args, ColorBg, config_io, configfile, configfile_load};
use crate::constants::{DENSITY_AUTO_DEFAULT_COLS, DENSITY_AUTO_DEFAULT_LINES};
use crate::diagnostics;
use crate::renderer_info;
use crate::report::Report;
use crate::runtime::{ColorMode, ColorPipeline};
use std::path::Path;

use super::{color_mode_label, default_to_ascii, detect_color_mode, detect_color_mode_auto};

// NIGHT-dragon-fly-2: main.rs no longer re-exports the charset helpers
// (the startup resolution moved into charset_custom) — import from the
// defining module instead of the crate-root relay.
use crate::cli::normalize_charset_preset_name;

#[cfg(target_os = "linux")]
use super::env_var_truthy;

pub(crate) fn print_doctor_report(args: &Args) {
    let lang = env::var("LANG").unwrap_or_default();
    let lc_all = env::var("LC_ALL").unwrap_or_default();
    let lc_ctype = env::var("LC_CTYPE").unwrap_or_default();
    let term = env::var("TERM").unwrap_or_default();
    let colorterm = env::var("COLORTERM").unwrap_or_default();
    let term_program = env::var("TERM_PROGRAM").unwrap_or_default();

    let stdin_tty = std::io::IsTerminal::is_terminal(&std::io::stdin());
    let stdout_tty = std::io::IsTerminal::is_terminal(&std::io::stdout());

    let locale_blob = format!("{}{}{}", lc_all, lc_ctype, lang);
    let locale_utf8 = locale_blob.to_ascii_uppercase().contains("UTF");

    let auto = detect_color_mode_auto();
    let effective = detect_color_mode(args);
    let def_ascii = default_to_ascii();

    // Environment detections
    let terminal_family = terminal_family(&term);
    let tmux = env::var("TMUX").is_ok() || terminal_family == "tmux";
    let ssh = env::var("SSH_CONNECTION").is_ok() || env::var("SSH_TTY").is_ok();
    let headless = !stdin_tty && !stdout_tty;

    let cpu = diagnostics::detect_cpu_info();
    let ri = renderer_info::renderer_info(effective);

    let mut r = Report::new("cosmostrix diagnostics report doctor");

    // v17: BUILD section (merged from --info)
    {
        let s = r.section("Build");
        s.field("version", &format!("v{}", env!("CARGO_PKG_VERSION")));
        // NIGHT-dinner-3: keys aligned with the bench report and the
        // bench JSON (git_sha / rustc_version) — the same data carried
        // three different key names across the surfaces; the machine
        // contract (bench-labs parses it) wins, the doctor follows.
        if let Some(sha) = crate::info::build_commit_short() {
            s.field("git_sha", sha);
        }
        s.field("variant", cpu.variant);
        s.field("optimization", env!("COSMOSTRIX_OPTIMIZATION"));
        s.field("dispatch", cpu.dispatch);
        s.field("cpu_baseline", env!("COSMOSTRIX_CPU_BASELINE"));
        s.field("target_features", env!("COSMOSTRIX_TARGET_FEATURES"));
        s.field("rustc_version", env!("COSMOSTRIX_RUSTC_VERSION"));
        s.field("lto", env!("COSMOSTRIX_LTO"));
        s.field("panic", env!("COSMOSTRIX_PANIC"));
        s.field("strip", env!("COSMOSTRIX_STRIP"));
    }

    // night-frontier-Z1 (Proof Moat 1c): the embedded engine oracle —
    // the same capability proof the `sig` D4 row carries, surfaced in
    // the diagnostics report so a user can quote a verified render
    // contract alongside the build identity. Milliseconds,
    // single-threaded, no terminal I/O: the pinned 16-frame synthetic
    // sequence renders in-memory and folds against the compile-time
    // vector. A FAIL here says the running binary does not render the
    // pinned release-lane sequence (a modified engine, or a build
    // outside the pinned lane) — quote the digest divergence, not a
    // guess.
    {
        let s = r.section("Engine oracle");
        match crate::bench::engine_oracle::run_engine_oracle() {
            Ok(digest) => {
                s.field("engine_oracle", &crate::output::ok_bold("pass"));
                s.field(
                    "digest",
                    &format!("b3:{}", crate::bench::frame_digest::hex32(&digest)),
                );
            }
            Err(divergence) => {
                s.field("engine_oracle", &crate::output::warn_bold("FAIL"));
                s.field("detail", &divergence);
            }
        }
        s.field(
            "vector",
            "16-frame pinned synthetic replay (60x20, anchored virtual clock)",
        );
    }

    // v17: RENDERER section (merged from --info)
    {
        let s = r.section("Renderer");
        s.field("backend", ri.backend);
        s.field("pacing", ri.pacing);
        s.field("unicode", ri.unicode);
        s.field("frame_strategy", ri.frame_strategy);
        s.field("dirty_tracking", ri.dirty_tracking);
        s.field("io_strategy", ri.io_strategy);
        s.field("color_depth", ri.color_depth);
        // (chroma dragon audit): disclose the active color pipeline
        // alongside color_depth. The user runs `cosmostrix --doctor` to
        // verify the runtime environment -- without `color_pipeline` they
        // could see `color_depth: 24-bit truecolor` and still not know
        // whether the chroma dragon engine was actually driving the
        // palette construction or whether the bypasses were doing raw RGB
        // math. Owner directive: "all color -> chroma dragon first ->
        // fallback legacy rgb/srgb".
        let pipeline = ColorPipeline::detect(effective);
        // night-dragon-maintenance-1, the zelynic verdict canon: the
        // pipeline value rides the ok-green tier when the chroma
        // dragon drives the palette, and the warning-yellow tier when
        // a bypass is active — the same verdict grammar the sibling's
        // doctor paints its YES/SUPPORTED lines with. Piped surfaces
        // lose the escape (the capability ladder returns plain text),
        // so the machine-readable label stays byte-identical there.
        let disable_reason = pipeline.disable_reason(effective);
        let pipeline_verdict = if disable_reason.is_some() {
            crate::output::warn_bold(pipeline.label())
        } else {
            crate::output::ok_bold(pipeline.label())
        };
        s.field("color_pipeline", &pipeline_verdict);
        s.field("color_pipeline_detail", pipeline.description());
        if let Some(reason) = disable_reason {
            s.field("chroma_disable_reason", reason);
        }
        s.field("identity", ri.identity);
        s.field("gpu_usage", "not_applicable");
        s.field(
            "gpu_basis",
            "CPU+stdout renderer; no GPU context is ever created",
        );
    }

    // v17: CAPACITY section (merged from --info — uses actual terminal size)
    {
        let s = r.section("Capacity");
        let (tw, th) = crossterm::terminal::size()
            .unwrap_or((DENSITY_AUTO_DEFAULT_COLS, DENSITY_AUTO_DEFAULT_LINES));
        s.field("terminal_size", &format!("{tw}x{th}"));
        s.field(
            "est_memory_per_frame",
            &crate::info::format_bytes(crate::info::estimate_memory_budget(tw, th)),
        );
    }

    // v18: FEATURES section — surfaces the cinematic & endurance subsystems
    // so users can verify claims (HUD, parallax, phosphor, endurance) via
    // `cosmostrix --doctor`. Previously these were invisible at runtime.
    {
        let s = r.section("Features");
        s.field(
            "hud_overlay",
            "yes (toggle with 'i' key; flush-left at column 0)",
        );
        s.field(
            "parallax_layers",
            &format!(
                "{} (far/mid/near: speed {:?}, brightness {:?})",
                crate::constants::PARALLAX_LAYERS,
                crate::constants::PARALLAX_SPEED_MULT
                    .iter()
                    .map(|v| format!("{v:.2}"))
                    .collect::<Vec<_>>(),
                crate::constants::PARALLAX_BRIGHTNESS_MULT
                    .iter()
                    .map(|v| format!("{v:.2}"))
                    .collect::<Vec<_>>(),
            ),
        );
        s.field(
            "phosphor_persistence",
            &format!(
                "yes (tail_residual={}, decay_rate={:.2}, bottom_rows={})",
                crate::constants::PHOSPHOR_TAIL_RESIDUAL,
                crate::constants::PHOSPHOR_DECAY_RATE,
                crate::constants::PHOSPHOR_BOTTOM_ROWS,
            ),
        );
        s.field(
            "depth_fog",
            &format!(
                "yes (rows={}, min_factor={:.2})",
                crate::constants::FOG_ROWS,
                crate::constants::FOG_MIN_FACTOR,
            ),
        );
        s.field(
            "idle_throttling",
            &format!(
                "yes (threshold={:.0}s, fps_factor={:.2})",
                crate::constants::IDLE_THRESHOLD_SECS,
                crate::constants::IDLE_FPS_FACTOR,
            ),
        );
        s.field(
            "click_wave",
            &format!(
                "yes (wave-equation solve: c={:.0} cells/s, damping k={:.1}/s, CFL={:.3}<=1, settle_eps={:.4})",
                crate::constants::MOUSE_FLASH_SPEED,
                crate::constants::MOUSE_FLASH_WAVE_DAMPING,
                {
                    // The Courant sum at the solver's sub-step ceiling —
                    // printed so the CFL margin is visible in the doctor.
                    let rx = crate::constants::MOUSE_FLASH_SPEED * crate::constants::MOUSE_FLASH_DT_MAX;
                    let ry = rx / 2.0;
                    rx * rx + ry * ry
                },
                crate::constants::MOUSE_FLASH_SETTLE_EPS,
            ),
        );
        s.field(
            "endurance_subsystem",
            "PAP (phase prediction) + IPAC (idle coalescing) + MPAR (memory reclaim) + EHS (health score 0-100)",
        );
        s.field(
            "color_tuning",
            "yes ([color.tune] config section: head/body/tail brightness & saturation)",
        );
        // v30 strengthen (Bug #11): surface crystal-dragon state in --doctor.
        // Previously the doc claimed --doctor emitted it, but the actual
        // implementation did not. Now it does.
        s.field(
            "crystal_dragon",
            if args.crystal_dragon.unwrap_or(false) {
                "on (Crystal Dragon ambient color drift — point-based temperature group system)"
            } else {
                "off (default — palette is sticky for the entire session)"
            },
        );
        s.field(
            "color_ecosystem",
            "always-on (luminance/saturation/hue climate drift modulates rendering params)",
        );
    }

    // SYSTEM section
    //
    // v30 audit: removed duplicate `variant` and `optimization` fields.
    // Both already appear in the BUILD section above (BUILD.variant is the
    // runtime host CPU capability, BUILD.optimization is the build-time
    // target baseline). Repeating them in SYSTEM added noise without new
    // information. SYSTEM now focuses on the actual process environment
    // (TTY status + the COSMOSTRIX_BUILD label, which is distinct from
    // BUILD.variant because BUILD.variant describes the host CPU while
    // build_variant describes the build profile chosen at compile time).
    {
        let s = r.section("System");
        s.field("stdin_tty", if stdin_tty { "yes" } else { "no" });
        s.field("stdout_tty", if stdout_tty { "yes" } else { "no" });
        s.field("build", cpu.build_variant);
    }

    // CRYSTAL DRAGON ENGINE section — ambient intelligence diagnostics.
    //
    // Shows default config + fresh sensor probe. This is NOT the runtime
    // sensor (which is owned by the event loop); it is a diagnostic probe
    // that takes one CPU sample right now. The point/group will differ
    // from runtime at any given moment — the purpose is to verify that
    // the sensor subsystem works (CPU detection, fallback, etc.).
    {
        let s = r.section("Crystal Dragon engine");
        let now = std::time::Instant::now();
        let control = crate::crystal_dragon_engine::CrystalDragonControl::default();
        let sensor = crate::crystal_dragon_engine::CrystalDragonSensor::new(now, control);
        let point = sensor.current_point();
        let group = sensor.current_group();
        s.field("current_point", &point.to_string());
        s.field("temperature_group", group.label());
        s.field(
            "sensor_mode",
            if sensor.cpu_supported() {
                "cpu (primary)"
            } else {
                "clock (fallback — cpu unsupported)"
            },
        );
        match sensor.cpu_ema() {
            Some(cpu) => {
                s.field("cpu_ema_percent", &format!("{:.2}", cpu));
            }
            None => {
                s.field("cpu_ema_percent", "n/a (no sample yet)");
            }
        }
        // v80.0.0-alpha.1: renamed polling_secs -> polling_secs_default so
        // the label is honest (this probe always shows the DEFAULT 60.0 —
        // the runtime value may be user-tuned via --crystal-dragon-secs /
        // the crystal-dragon-secs config key; see CRYSTAL_DRAGON_ENGINE.md).
        s.field("polling_secs_default", &control.polling_secs.to_string());
        s.field("drift_chance", &control.drift_chance.to_string());
        s.field("source", "diagnostic probe (not runtime state)");
    }

    // ENVIRONMENT section
    {
        let s = r.section("Environment");
        s.field("locale", if lang.is_empty() { "(unset)" } else { &lang });
        s.field("locale_utf8", if locale_utf8 { "yes" } else { "no" });
        s.field("tmux", if tmux { "yes" } else { "no" });
        s.field("ssh", if ssh { "yes" } else { "no" });
        s.field("headless", if headless { "yes" } else { "no" });
    }

    // Config file section (NIGHT-hunt-47-depthbore).
    //
    // The runtime loader treats a present-but-unreadable default config
    // as "no config" (S-master-3-v2: the size-capped read funnels every
    // failure into the system-wide fallback or built-in defaults, by
    // design), and --testconf reports the read failure with rc=2. But
    // the doctor report showed nothing at all: `cosmostrix --doctor`
    // printed a fully healthy report while the user's actual settings
    // were silently ignored (invalid UTF-8, permission denied, or a
    // file past the 1 MiB cap). This section closes that diagnostic
    // asymmetry by naming the resolved path and the read outcome.
    // Exit codes are unchanged: the strict rc=2 contract stays
    // reserved for config parse errors (hunt-44); a read failure on
    // the default path is a reportable condition, not a startup error.
    {
        let s = r.section("Config file");
        for (name, value) in config_file_status(
            args.config.as_deref(),
            &configfile::default_config_file_path(),
        ) {
            s.field(&name, &value);
        }
    }

    // TERMINAL section
    //
    // v30 audit: removed duplicate `color_mode` field. It was reading from
    // the same `ri.color_depth` source as RENDERER.color_depth above, so it
    // always printed the identical string in two sections. The TERMINAL
    // section now shows only terminal-environment-specific fields:
    // `color_auto_detected` (what the terminal reports) and `color_forced`
    // (only present when --color-mode overrides the auto-detection). The
    // effective color mode the renderer is operating in lives in
    // RENDERER.color_depth.
    {
        let s = r.section("Terminal");
        s.field("TERM", if term.is_empty() { "(unset)" } else { &term });
        s.field("family", terminal_family);
        s.field(
            "COLORTERM",
            if colorterm.is_empty() {
                "(unset)"
            } else {
                &colorterm
            },
        );

        #[cfg(target_os = "linux")]
        {
            let no_fork_guard = env_var_truthy("COSMOSTRIX_NO_FORK_GUARD");
            s.field(
                "fork_guard",
                if no_fork_guard { "disabled" } else { "enabled" },
            );
        }
        #[cfg(not(target_os = "linux"))]
        {
            s.field("fork_guard", "n/a (non-linux)");
        }

        s.field("color_auto_detected", color_mode_label(auto));
        if args.colormode.is_some() {
            s.field("color_forced", color_mode_label(effective));
        }
    }

    // COMPATIBILITY section
    {
        let s = r.section("Compatibility");
        s.field("terminal_class", terminal_family);
        s.field("color_capability", color_capability(effective));
        s.field("background", background_guidance(args.color_bg));
        s.field("normal_exit", "non-destructive mode/style restore");
        s.field(
            "reset_terminal",
            "explicit destructive recovery: clears visible screen and attempts scrollback purge",
        );
        s.field(
            "signal_exit",
            "catchable cleanup (SIGTERM/SIGHUP/SIGQUIT; SIGINT deprecated)",
        );
        s.field("sigkill", "cannot be caught or guaranteed");
        s.field("terminal_writer", "single-owner");
        s.field(
            "mouse_mode",
            "always-on (glow + click wave; blocks selection)",
        );
        let hints = environment_hints(&term, &colorterm, locale_utf8, tmux, ssh, headless);
        let hint_text = if hints.is_empty() {
            "none".to_string()
        } else {
            hints.join(", ")
        };
        s.field("environment_hints", &hint_text);
    }

    // CHARSET section
    {
        let s = r.section("Charset");
        s.field(
            "preset",
            if args.charset.is_empty() {
                "(empty)"
            } else {
                &args.charset
            },
        );
        let charset_preset = normalize_charset_preset_name(&args.charset);
        if charset_preset != args.charset {
            s.field("preset_normalized", &charset_preset);
        }
        s.field("default_to_ascii", if def_ascii { "yes" } else { "no" });
    }

    // Sample glyphs section (only if locale is UTF-8)
    if locale_utf8 {
        let cs = match charset_from_str(&normalize_charset_preset_name(&args.charset), def_ascii) {
            Ok(v) => v,
            Err(e) => {
                // Add parse error as a note
                let s = r.section("Charset");
                s.field("parse_error", &e);
                Charset::NONE
            }
        };

        let uses_katakana = cs.contains(Charset::KATAKANA);

        let s = r.section("Sample glyphs");
        s.field("ascii", "01 ABC abc !@#");
        if uses_katakana {
            s.field(
                "katakana",
                "\u{FF71}\u{FF72}\u{FF73}\u{FF74}\u{FF75}\u{FF76}\u{FF77}\u{FF78}\u{FF79}\u{FF7A}",
            );
        }
        if cs.contains(Charset::GREEK) {
            s.field("greek", "\u{03A9}\u{03BB}\u{03C0}\u{0394}");
        }
        if cs.contains(Charset::CYRILLIC) {
            s.field("cyrillic", "\u{042F}\u{0416}\u{042E}\u{0428}");
        }
        if cs.contains(Charset::HEBREW) {
            s.field("hebrew", "\u{05D0}\u{05D1}\u{05D2}\u{05D3}");
        }
        if cs.contains(Charset::BRAILLE) {
            s.field("braille", "\u{28FF}\u{28F7}\u{28EF}\u{28DF}");
        }
        if cs.contains(Charset::RUNIC) {
            s.field("runic", "\u{16A0}\u{16A2}\u{16A6}\u{16A8}");
        }
        if cs.contains(Charset::SYMBOLS) {
            s.field("symbols", "\u{221E}\u{2211}\u{222B}\u{221A}\u{03C0}");
        }
        if cs.contains(Charset::ARROWS) {
            s.field("arrows", "\u{2190}\u{2192}\u{2191}\u{2193}");
        }
        if cs.contains(Charset::BLOCKS) {
            s.field("blocks", "\u{2591}\u{2592}\u{2593}\u{2588}");
        }
        if cs.contains(Charset::BOXDRAW) {
            s.field(
                "boxdraw",
                "\u{250C}\u{2510}\u{2514}\u{2518}\u{2500}\u{2502}",
            );
        }
        if cs.contains(Charset::MINIMAL) {
            // Owner decision 2026-08-30: single nabla glyph (U+2207).
            s.field("minimal", "\u{2207}");
        }
    }

    // ADVICE section
    {
        let s = r.section("Advice");

        if !stdin_tty || !stdout_tty {
            // night-dragon-fly-2: the old line recommended --doctor while
            // running --doctor (self-referential). The honest wording:
            // diagnostics work fine in pipes; it is the interactive rain
            // that wants a terminal.
            s.advice("headless/non-TTY detected; diagnostics work fine in pipes (--doctor, --list-colors, --list-charsets, --list-scenes, --show-scene, --config-path, --dump-config, --docs, --benchmark, --help) — interactive rain wants a terminal");
        }
        if !locale_utf8 {
            s.advice("locale does not look like UTF-8; unicode charsets may render incorrectly");
            s.advice(
                "use a UTF-8 locale or choose an ASCII-safe charset such as --charset zen or --charset ascii",
            );
        }
        if should_advise_truecolor(&term, &colorterm, effective) {
            if terminal_family == "tmux" || terminal_family == "screen" || tmux {
                s.advice("256-color multiplexer detected; for truecolor, the outer terminal and tmux/screen config must both support RGB");
            } else {
                s.advice("256-color terminal detected; set COLORTERM=truecolor only if truecolor output is desired");
            }
        } else if effective == ColorMode::Color16 {
            s.advice("limited color terminal detected; try --color-mode 256 or a truecolor-capable terminal");
        }
        if ssh {
            s.advice(
                "SSH detected; remote TERM/COLORTERM should match the local terminal capability",
            );
        }
        if tmux && effective == ColorMode::TrueColor {
            s.advice("tmux/screen detected; if colors look wrong, verify the outer terminal and multiplexer truecolor settings");
        }

        // Font + terminal recommendation (masterclass curation — REZKY×DEEPSEEK
        // verdict). cosmostrix cannot detect the user's font (no escape
        // sequence for it), but it CAN detect the terminal emulator via
        // TERM_PROGRAM and recommend a font that pairs well with cosmostrix's
        // chroma dragon gradients.
        if !term_program.is_empty() {
            s.advice(&format!(
                "TERM_PROGRAM={} detected; for the masterclass chroma dragon look, pair this terminal with JetBrains Mono, Iosevka, or Monaspace Krypton (see README 'Recommended Fonts')",
                term_program
            ));
        } else {
            s.advice("TERM_PROGRAM unset; for the masterclass chroma dragon look, use JetBrains Mono, Iosevka, or Monaspace Krypton (see README 'Recommended Fonts')");
        }

        // Re-check unicode usage for advice
        let cs = match charset_from_str(&normalize_charset_preset_name(&args.charset), def_ascii) {
            Ok(v) => v,
            Err(_) => Charset::NONE,
        };
        let uses_katakana = cs.contains(Charset::KATAKANA);
        let uses_unicode = uses_katakana
            || cs.contains(Charset::GREEK)
            || cs.contains(Charset::CYRILLIC)
            || cs.contains(Charset::HEBREW)
            || cs.contains(Charset::BRAILLE)
            || cs.contains(Charset::RUNIC)
            || cs.contains(Charset::SYMBOLS)
            || cs.contains(Charset::ARROWS)
            || cs.contains(Charset::BLOCKS)
            || cs.contains(Charset::BOXDRAW)
            || cs.contains(Charset::MINIMAL);

        if uses_unicode {
            s.advice("selected charset uses unicode glyphs; if you see \u{25A1}\u{25A1}, change your terminal font");
            if uses_katakana {
                // KATAKANA preset uses half-width katakana (U+FF66–U+FF9D),
                // which are single-cell glyphs — NOT full-width CJK. The
                // Cosmic Dragon principle forbids wide chars permanently.
                s.advice("font suggestions (half-width katakana): Noto Sans CJK JP, Source Han Sans, IPAexGothic");
            } else {
                s.advice("font suggestions: Noto Sans Mono, DejaVu Sans Mono");
            }
        }

        #[cfg(target_os = "linux")]
        {
            if env_var_truthy("COSMOSTRIX_NO_FORK_GUARD") {
                s.advice("fork-based SIGKILL terminal guard is disabled; SIGKILL (-9) may leave your terminal broken");
            }
        }
        s.advice(
            "lifecycle contract: see docs/TERMINAL_LIFECYCLE_MATRIX.md for all terminal paths",
        );

        // If no advice was added, add the all-clear
        if !s.has_advice() {
            s.advice("no issues detected");
        }
    }

    r.print();
}

/// Build the Config file section fields for the doctor report
/// (NIGHT-hunt-47-depthbore; see the section comment in
/// `print_doctor_report` for the diagnostic asymmetry this closes).
///
/// Pure apart from one bounded disk read (`read_config_capped`, the same
/// helper every config read path funnels through), so the regression
/// suite can pin every branch: readable, missing on the default path
/// (first run, with the effective fallback source), and each unreadable
/// reason (invalid UTF-8, permission denied, past the 1 MiB cap) with
/// the hint pointing at `--testconf`. The default path is injected
/// (rather than resolved inside) so tests are deterministic regardless
/// of the machine's real `~/.config/cosmostrix`. An explicit `--config`
/// override never reports here in practice (an unreadable override
/// hard-fails startup before the doctor report), but the branch is
/// still covered for totality.
#[must_use]
pub(crate) fn config_file_status(explicit: Option<&Path>, default: &Path) -> Vec<(String, String)> {
    let mut fields = Vec::new();
    let path = explicit
        .map(Path::to_path_buf)
        .unwrap_or_else(|| default.to_path_buf());
    fields.push(("path".to_string(), path.display().to_string()));
    match config_io::read_config_capped(&path) {
        Ok(content) => {
            fields.push((
                "status".to_string(),
                format!("readable ({} bytes)", content.len()),
            ));
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if explicit.is_some() {
                fields.push(("status".to_string(), format!("missing: {e}")));
            } else {
                fields.push(("status".to_string(), "missing (first run)".to_string()));
                // Which source actually applies: the same chain as
                // parse_config_at (user default, then system-wide, then
                // built-in defaults).
                let sys = configfile_load::system_wide_config_path();
                if config_io::read_config_capped(&sys).is_ok() {
                    fields.push((
                        "effective".to_string(),
                        format!("system-wide {} is readable and applies", sys.display()),
                    ));
                } else {
                    fields.push(("effective".to_string(), "built-in defaults".to_string()));
                }
            }
        }
        Err(e) => {
            fields.push(("status".to_string(), format!("unreadable: {e}")));
            if explicit.is_none() {
                let sys = configfile_load::system_wide_config_path();
                let source = if config_io::read_config_capped(&sys).is_ok() {
                    format!("system-wide {} is readable and applies", sys.display())
                } else {
                    "built-in defaults".to_string()
                };
                fields.push(("effective".to_string(), source));
                fields.push((
                    "hint".to_string(),
                    "run `cosmostrix --testconf` for the read error and repair hints".to_string(),
                ));
            }
        }
    }
    fields
}

#[must_use]
fn terminal_family(term: &str) -> &'static str {
    let term = term.to_ascii_lowercase();
    if term.is_empty() || term == "dumb" {
        "dumb/unknown"
    } else if term.contains("tmux") {
        "tmux"
    } else if term.contains("screen") {
        "screen"
    } else if term == "xterm-direct" || term.ends_with("-direct") {
        "xterm-direct"
    } else if term.contains("256color") {
        "xterm-256color"
    } else {
        "dumb/unknown"
    }
}

#[must_use]
fn color_capability(mode: ColorMode) -> &'static str {
    match mode {
        ColorMode::TrueColor => "truecolor",
        ColorMode::Color256 => "256-color",
        ColorMode::Color16 => "16-color/mono",
        ColorMode::Mono => "16-color/mono",
    }
}

#[must_use]
fn background_guidance(color_bg: ColorBg) -> &'static str {
    match color_bg {
        ColorBg::Black => "black paints solid black",
        ColorBg::DefaultBackground => "default-background uses terminal default background",
    }
}

#[must_use]
fn environment_hints(
    term: &str,
    colorterm: &str,
    locale_utf8: bool,
    tmux: bool,
    ssh: bool,
    headless: bool,
) -> Vec<&'static str> {
    let mut hints = Vec::new();
    let family = terminal_family(term);
    if tmux || family == "tmux" {
        hints.push("tmux detected");
    }
    if family == "screen" {
        hints.push("screen detected");
    }
    if ssh {
        hints.push("ssh detected");
    }
    if headless {
        hints.push("headless/non-TTY detected");
    }
    if colorterm.trim().is_empty() {
        hints.push("COLORTERM missing");
    }
    if !locale_utf8 {
        hints.push("locale not UTF-8");
    }
    hints
}

#[must_use]
fn should_advise_truecolor(term: &str, colorterm: &str, effective: ColorMode) -> bool {
    effective == ColorMode::Color256
        && colorterm.trim().is_empty()
        && terminal_family(term) != "xterm-direct"
}

#[cfg(test)]
#[path = "../../test/doctor/tests.rs"]
mod tests;
