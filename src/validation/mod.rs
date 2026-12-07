// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Result-returning argument validation functions.
//!
//! Replaces the old `require_*_range` helpers with proper `Result`-returning
//! functions so that validation errors can be propagated without `process::exit`.

use std::ffi::OsString;

use crate::constants::{DENSITY_CLAMP_MAX, SPEED_MAX, SPEED_MIN};

// ── "tip: a similar argument exists" CLI option suggestion ────────────────
//
// v50.0.0-beta.7: the custom Levenshtein-based suggestion engine
// (KNOWN_LONG_FLAGS + cli_edit_distance + suggest_cli_flag) has been
// REMOVED. It was replaced by extract_clap_suggestion() in main.rs,
// which read clap's OWN "tip:" line and reformatted it as
// "tip: a similar argument exists: '--<option>'". Since
// v100.0.0-nightly.1 that parser is gone too — clap's own render is
// the single tip source (see the history note in cli/suggestion.rs),
// with cli::ux::enrich_unknown_arg_suggestion rescuing the
// case-variant typos clap's case-sensitive jaro cannot see. This
// eliminates:
//
//   1. The hand-maintained KNOWN_LONG_FLAGS list (drift-prone — the
//      --disable-effects -> --no-effects rename missed it, which was
//      the root cause of the inconsistency bug).
//   2. The duplicate Levenshtein engine (clap already has `suggestions`
//      feature enabled, which uses jaro similarity).
//   3. The disagreement between the two engines (e.g. --clr showed
//      tip: --color-bg but Did-you-mean: --color).
//
// The REMOVED_FLAGS table below is KEPT — it provides migration hints
// for options removed across v14-v30 (e.g. --noglitch -> --glitch-level
// none), which is a different concern from typo suggestions.

/// Migration map for CLI options removed across v14–v30.
///
/// Each entry maps a removed long-option name to a single-line migration message
/// that points the user to its replacement.
///
/// The matcher in [`check_removed_flags`] uses exact token equality
/// (`token == *option`), so the order of entries in this table does not affect
/// matching — `--preset` and `--list-presets` are distinct tokens and never
/// collide. Entries are kept in a roughly longest-first order for human
/// readability when scanning the table.
pub(crate) const REMOVED_FLAGS: &[(&str, &str)] = &[
    (
        "--list-presets",
        "error: --list-presets has been removed in v14.0.0.\n  Use --list-scenes to see all built-in and custom scenes.",
    ),
    (
        "--list-profiles",
        "error: --list-profiles has been removed in v14.0.0.\n  Use --list-scenes to see all built-in and custom scenes.",
    ),
    (
        "--list-colors-detail",
        "error: --list-colors-detail has been removed in v14.0.0.\n  Use --list-colors to see all color themes.",
    ),
    (
        "--show-preset",
        "error: --show-preset has been removed in v14.0.0.\n  Use --show-scene <name> to preview a built-in or custom scene.",
    ),
    (
        "--dump-profile",
        "error: --dump-profile has been removed in v14.0.0.\n  Use --show-scene <name> to display a custom scene's configuration.",
    ),
    (
        "--tune-visual",
        "error: --tune-visual has been removed in v14.0.0.\n  Use --benchmark for performance measurement.",
    ),
    (
        "--defaults",
        "error: --defaults has been removed in v14.0.0.\n  Use --dump-config to see the default configuration template.",
    ),
    (
        "--low-power",
        "error: --low-power has been removed in v14.0.0.\n  Use --scene low-power instead.",
    ),
    (
        "--preset",
        "error: --preset has been removed in v14.0.0.\n  Use --scene <name> instead. All former presets (classic, cinematic, calm, monolith, storm, cosmos, neon, hacker, low-power) are now built-in scenes. Run --list-scenes to see them.",
    ),
    (
        "--profile",
        "error: --profile has been removed in v14.0.0.\n  Use --scene-custom <name> instead. Rename [profile.<name>] to [scene-custom.<name>] in config.toml (prefix-only rename — fields are identical).",
    ),
    (
        "--mouse",
        "error: --mouse has been removed in v17.0.0.\n  Mouse hover/click visual effects are now ALWAYS ON (cursor glow + dual-ring click wave).\n  Mouse reporting is also always active (blocks text selection).\n  No option needed — the effect is part of cosmostrix's signature interactive experience.",
    ),
    (
        "--charset-file",
        "error: --charset-file has been removed in v25.0.0.\n  Custom charsets now live in config.toml under [charset-custom.<name>] and are loaded via --charset <name>.\n  Migration: move your custom characters from the file into a [charset-custom.<name>] block, then activate with --charset <name> or `charset = \"<name>\"` in config.\n  Example:\n    [charset-custom.zen]\n    set = \"|\"\n  Then: cosmostrix --charset zen\n  See `cosmostrix --dump-config` for the full template.",
    ),
    (
        "--chars",
        "error: --chars has been removed (audit docs/archive/research/FLAGS_AUDIT_bench-frames_chars_bold.md §2).\n  Custom charsets now exclusively come from config.toml under [charset-custom.<name>] and are loaded via --charset <name>.\n  Migration: --chars accepted hex Unicode ranges (e.g. \"0x30-0x39,0x41-0x5A\"). The [charset-custom.<name>] block accepts literal characters directly in the `set` field — TOML is UTF-8 native, so you can type the actual characters you want.\n  Example: --chars \"0x30-0x39,0x41-0x5A\" becomes\n    [charset-custom.my-range]\n    set = \"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ\"\n  Then: cosmostrix --charset my-range\n  See `cosmostrix --dump-config` for the full template.",
    ),
    (
        "--completions",
        "error: --completions <shell> has been removed in v15.0.0.\n  Shell completion scripts are no longer shipped. The `clap_complete` dependency was dropped to reduce maintenance surface.\n  To regenerate completions externally, use `clap_complete` in a downstream tool, or write them by hand from `cosmostrix --help`.",
    ),
    (
        "--fullwidth",
        "error: --fullwidth has been removed in v25.0.0-alpha.3.\n  The legacy horizontal-spacing mode (which doubled the column stride for monolith streams) was purged.\n  The Cosmic Dragon principle forbids wide chars permanently; the charset is always single-width.\n  No replacement needed — monolith streams now render at the natural single-cell stride, which is the only mode that has ever been the default.",
    ),
    (
        "--noglitch",
        "error: --noglitch has been removed in v30.0.0-alpha.1.\n  It was a strict duplicate of `--glitch-level none` (the only behavior --noglitch\n  had was to disable glitch, which is exactly what `--glitch-level none` does).\n  Use `--glitch-level none` instead. Glitch parameters are now fully owned by\n  --glitch-level (the documented contract from configfile.rs is now enforced).",
    ),
    (
        "--help-detail",
        "error: --help-detail has been removed in v30.0.0-alpha.1.\n  The curated advanced reference manual that --help-detail used to print is now\n  printed by --help itself. cosmostrix now has a single-tier help surface.\n  Use `cosmostrix --help` instead.",
    ),
    (
        "--check-bitcolor",
        "error: --check-bitcolor has been removed in v30.0.0-alpha.1.\n  It was a strict subset of `--doctor` output — every field it printed\n  (COLORTERM, TERM, auto_detected, forced, effective color depth) is already\n  shown by `cosmostrix --doctor` under the RENDERER and COLOR sections, plus\n  much more (terminal caps, env, perf hints, config paths).\n  Use `cosmostrix --doctor` instead.",
    ),
    // audit (CLI-R-2): 12 entries that were missing — each was producing
    // clap's generic "unexpected argument" instead of a friendly migration hint.
    (
        "--no-lightning",
        "error: --no-lightning has been removed (pre-v10.0.0).\n  The lightning feature never converged visually and was deleted.\n  No replacement — use --scene storm or --scene cosmos for similar energy.",
    ),
    (
        "--async",
        "error: --async / -a has been removed in v17.0.0.\n  Async variable-pacing (different droplet speeds per column) is now controlled by --async-mode.\n  Use --async-mode false to disable (uniform column speeds) or --async-mode true to enable.",
    ),
    (
        "--uniform",
        "error: --uniform has been removed in v50-beta.3.\n  Replaced by --async-mode false (same effect: uniform column speeds).\n  Example: cosmostrix --async-mode false",
    ),
    (
        "--disable-effects",
        "error: --disable-effects has been removed in v50.0.0-beta.7 (renamed).\n  Replaced by --no-effects (same effect: disable ALL cosmetic particle effects).\n  Example: cosmostrix --no-effects",
    ),
    (
        "--check-updated",
        "error: --check-updated has been removed in v50.0.0-alpha.7.\n  Replaced by --check-update (the canonical option name).\n  Example: cosmostrix --check-update",
    ),
    (
        "--brightness",
        "error: --brightness has been removed in v17.0.0.\n  Replaced by --color-tune bright=<0..200> (percent) and the [color.tune] config block.\n  Example: cosmostrix --color-tune bright=120  (or bright=80 in config.toml).",
    ),
    (
        "--saturation",
        "error: --saturation has been removed in v17.0.0.\n  Replaced by --color-tune sat=<0..200> (percent) and the [color.tune] config block.\n  Example: cosmostrix --color-tune sat=150  (or sat=80 in config.toml).",
    ),
    (
        "--info",
        "error: --info / -i has been removed in v17.0.0.\n  Merged into --doctor (BUILD / RENDERER / CAPACITY sections).\n  Use `cosmostrix --doctor` instead.",
    ),
    (
        "--glitchpct",
        "error: --glitchpct / -G has been removed in v17.0.0.\n  Subsumed by --glitch-level presets (none / subtle / default / intense).\n  Use `--glitch-level intense` (≈25% glitch) or `--glitch-level subtle` (≈3%).",
    ),
    (
        "--shortpct",
        "error: --shortpct has been removed in v17.0.0.\n  Subsumed by --glitch-level presets (the short-droplet ratio is now derived from the chosen level).\n  Use `--glitch-level subtle` / `default` / `intense`.",
    ),
    (
        "--rippct",
        "error: --rippct / -r has been removed in v17.0.0.\n  Subsumed by --glitch-level presets (the ripple chance is now derived from the chosen level).\n  Use `--glitch-level subtle` / `default` / `intense`.",
    ),
    (
        "--maxdpc",
        "error: --maxdpc has been removed in v17.0.0.\n  Subsumed by --glitch-level presets (max droplets per column is derived from the chosen level).\n  Use `--glitch-level subtle` / `default` / `intense`.",
    ),
    (
        "--architecture",
        "error: --architecture has been removed in v20.0.0.\n  Renamed to --docs (broader scope: now also lists design principles and audit trails).\n  Use `cosmostrix --docs` instead.",
    ),
    (
        "--atmosphere-mode",
        "error: --atmosphere-mode has been removed in v30.0.0.\n  The atmosphere engine subsystem was fully eliminated (-7,875 LOC).\n  For time-of-day scene scheduling, use the ambient scheduler instead:\n    [ambient.\"22-10\"]\n    scene = \"aurora\"\n  See `cosmostrix --dump-config` for the ambient block template.",
    ),
    (
        "--atmosphere-regime",
        "error: --atmosphere-regime has been removed in v30.0.0.\n  The atmosphere engine subsystem was fully eliminated (-7,875 LOC).\n  For time-of-day scene scheduling, use the ambient scheduler instead:\n    [ambient.\"22-10\"]\n    scene = \"aurora\"\n  See `cosmostrix --dump-config` for the ambient block template.",
    ),
    (
        "--message",
        "error: --message has been removed in v50.0.0.\n  Use -m <text> for overlay message, or -mb <text> for message with border.",
    ),
    (
        "--message-border",
        "error: --message-border has been removed in v50.0.0.\n  Use -mb <text> for overlay message with border.\n  Use -m <text> for overlay message without border.",
    ),
];

/// Scan raw argv for any option removed in v14.0.0 and return a migration error.
///
/// This runs before clap parsing so we can intercept the removed option with a
/// clear, actionable message rather than letting clap report it as an
/// "unexpected argument". The matcher accepts both `--option value` and
/// `--option=value` forms because we only inspect the option token itself.
///
/// Returns `Ok(())` if no removed option is found, or `Err(message)` with the
/// migration hint for the first match. The check is case-sensitive on the
/// long-option prefix (clap long options are always lowercase).
pub(crate) fn check_removed_flags(argv: &[OsString]) -> Result<(), String> {
    for arg in argv.iter().skip(1) {
        let Some(s) = arg.to_str() else {
            continue;
        };
        // Normalize `--option=value` to `--option` for matching purposes.
        let token = s.split_once('=').map_or(s, |(flag, _)| flag);
        // night-dragon-fly-2: the four retired SHORT spellings advertised
        // in the hint texts (`-G`, `-r`, `-i`, `-a`) never matched — the
        // matcher skipped every non-`--` token, so users got clap's
        // generic "did you mean" tip instead of the migration hint. Map
        // them onto their long names before the lookup; live shorts
        // (`-c`, `-m`, `-s`, …) are not in the table and pass through.
        let token = match token {
            "-G" => "--glitchpct",
            "-r" => "--rippct",
            "-i" => "--info",
            "-a" => "--async",
            t => t,
        };
        // Skip non-option tokens (positional values, etc.).
        if !token.starts_with("--") {
            continue;
        }
        // Exact-match lookup: token is normalized to "--option" form above
        // (split on '='), and REMOVED_FLAGS contains only exact option names.
        // No prefix matching, so order does not affect correctness.
        for (flag, message) in REMOVED_FLAGS {
            if token == *flag {
                return Err((*message).to_string());
            }
        }
    }
    Ok(())
}

/// Validate that a `f64` value is finite and within `[min, max]`.
pub(crate) fn validate_f64_range(name: &str, v: f64, min: f64, max: f64) -> Result<f64, String> {
    if !v.is_finite() {
        return Err(format!(
            "error: invalid value for {name}: {v}\nexpected a finite number"
        ));
    }
    if v < min || v > max {
        return Err(range_error(name, v, min, max));
    }
    Ok(v)
}

/// Validate user-facing rain speed.
pub(crate) fn validate_speed(v: f32) -> Result<f32, String> {
    validate_f32_range("--speed", v, SPEED_MIN, SPEED_MAX)
}

pub(crate) fn parse_canonical_speed(name: &str, raw: &str) -> Result<f32, String> {
    let min = SPEED_MIN as u32;
    let max = SPEED_MAX as u32;
    if !is_canonical_integer(raw) {
        return Err(expected_canonical_integer_error(name, raw, min, max));
    }
    let value = raw
        .parse::<u32>()
        .map_err(|_| expected_canonical_integer_error(name, raw, min, max))?;
    if value < min || value > max {
        return Err(expected_canonical_integer_error(name, raw, min, max));
    }
    Ok(value as f32)
}

pub(crate) fn parse_canonical_u8_range(
    name: &str,
    raw: &str,
    min: u8,
    max: u8,
) -> Result<u8, String> {
    let value = parse_canonical_u32_range(name, raw, min as u32, max as u32)?;
    Ok(value as u8)
}

pub(crate) fn parse_canonical_u32_range(
    name: &str,
    raw: &str,
    min: u32,
    max: u32,
) -> Result<u32, String> {
    if !is_canonical_integer(raw) {
        return Err(expected_range_error(name, raw, min, max));
    }
    let value = raw
        .parse::<u32>()
        .map_err(|_| expected_range_error(name, raw, min, max))?;
    if value < min || value > max {
        return Err(expected_range_error(name, raw, min, max));
    }
    Ok(value)
}

pub(crate) fn parse_canonical_f32_range(
    name: &str,
    raw: &str,
    min: f32,
    max: f32,
) -> Result<f32, String> {
    if !is_canonical_decimal(raw) {
        return Err(expected_range_error(name, raw, min, max));
    }
    let value = raw
        .parse::<f32>()
        .map_err(|_| expected_range_error(name, raw, min, max))?;
    validate_f32_range(name, value, min, max).map_err(|_| expected_range_error(name, raw, min, max))
}

pub(crate) fn parse_canonical_f64_range(
    name: &str,
    raw: &str,
    min: f64,
    max: f64,
) -> Result<f64, String> {
    if !is_canonical_decimal(raw) {
        return Err(expected_range_error(name, raw, min, max));
    }
    let value = raw
        .parse::<f64>()
        .map_err(|_| expected_range_error(name, raw, min, max))?;
    validate_f64_range(name, value, min, max).map_err(|_| expected_range_error(name, raw, min, max))
}

pub(crate) fn prevalidate_cli_args(argv: &[OsString]) -> Result<(), String> {
    // Stage 4b: intercept options removed in v14.0.0 with migration hints.
    // This runs before any other validation so users see the migration
    // message instead of clap's generic "unexpected argument" error.
    check_removed_flags(argv)?;

    let mut idx = 1usize;
    while idx < argv.len() {
        let Some(arg) = argv[idx].to_str() else {
            idx += 1;
            continue;
        };
        if let Some((flag, value)) = arg.split_once('=') {
            validate_cli_value(flag, value)?;
            idx += 1;
            continue;
        }
        if let Some(spec) = cli_spec(arg) {
            let Some(value) = argv.get(idx + 1).and_then(|v| v.to_str()) else {
                return Ok(());
            };
            validate_cli_value(spec.name, value)?;
            idx += 2;
            continue;
        }
        // night-dragon-fly-2: attached-short values (`-S12.5`, `-f60`,
        // `-d0.75`) must pass the same prevalidation as their long forms.
        // The branch above only matches whole tokens and `=` forms, so
        // `-S12.5` reached clap unvalidated while `--speed 12.5` was
        // rejected — two spellings of one option disagreed on the
        // canonical-integer grammar. The spec'd shorts are exactly
        // `-f`/`-S`/`-d`; the multi-char shorthands `-m…`/`-mb`/`-mfs`
        // (rewritten downstream in argv_expand) have no spec entry and
        // pass through untouched, as do flag shorts without values.
        if !arg.starts_with("--")
            && let Some(short) = arg.strip_prefix('-')
            && short.len() > 1
            && let Some(spec) = cli_spec(&format!("-{}", &short[..1]))
        {
            validate_cli_value(spec.name, &short[1..])?;
            idx += 1;
            continue;
        }
        idx += 1;
    }
    Ok(())
}

fn validate_cli_value(flag: &str, value: &str) -> Result<(), String> {
    let Some(spec) = cli_spec(flag) else {
        return Ok(());
    };
    match spec.kind {
        CliKind::Speed => parse_canonical_speed(spec.name, value).map(|_| ()),
        CliKind::DecimalF32 { min, max } => {
            parse_canonical_f32_range(spec.name, value, min, max).map(|_| ())
        }
        CliKind::DecimalF64 { min, max } => {
            parse_canonical_f64_range(spec.name, value, min, max).map(|_| ())
        }
        CliKind::HumanSecs { min, max } => match crate::cli::cli_parse::parse_secs_f64(value) {
            Ok(secs) if (min..=max).contains(&secs) => Ok(()),
            Ok(_) => Err(format!(
                "error: invalid value for {}: {}\nexpected: duration in range {} (accepts 5, 5s, 1m, 1h30m)",
                spec.name,
                value,
                format_range(min, max)
            )),
            // Parse errors pass the parser's own message through (rather
            // than the generic "expected: duration in range" line) — the
            // 24h-ceiling rejection carries the policy reason (owner
            // mandate: reject WITH the reason), and unknown-unit errors
            // keep their "use s/m/h/d/w" guidance.
            Err(e) => Err(format!(
                "error: invalid value for {}: {}\n{e}",
                spec.name, value
            )),
        },
        CliKind::Enum { allowed } => validate_enum_value(spec.name, value, allowed),
    }
}

fn validate_enum_value(name: &str, raw: &str, allowed: &[&str]) -> Result<(), String> {
    if allowed.iter().any(|value| raw.eq_ignore_ascii_case(value)) {
        Ok(())
    } else {
        // v80.0.0-beta.1 did-you-mean audit: the prevalidator intercepts these enum
        // values BEFORE clap's ValueEnum parser sees them, so clap's built-in
        // "tip: a similar value exists" never fires for --glitch-level /
        // --monolith-size / --color-bg. Append the same style of suggestion
        // clap would have produced (edit distance <= 2, same policy as
        // closest_color_name) so every enum surface suggests on typos.
        let suggestion = crate::cli::suggestion::closest_value_match(raw, allowed);
        let tip = match &suggestion {
            Some(s) => crate::cli::ux::format_value_suggestion(s),
            None => String::new(),
        };
        Err(format!(
            "error: invalid value for {name}: {raw}\nexpected one of: {}{tip}",
            allowed.join(", ")
        ))
    }
}

#[derive(Clone, Copy)]
struct CliSpec {
    name: &'static str,
    kind: CliKind,
}

#[derive(Clone, Copy)]
enum CliKind {
    Speed,
    DecimalF32 {
        min: f32,
        max: f32,
    },
    DecimalF64 {
        min: f64,
        max: f64,
    },
    /// v80.0.0-alpha.2: human-duration seconds option (bare `5`, `5s`,
    /// `1m`, `1h30m` — the shared cli_parse::parse_secs_f64 grammar).
    /// The prevalidator must accept the SAME surface as the clap
    /// value_parser or human forms would die here before clap runs.
    HumanSecs {
        min: f64,
        max: f64,
    },
    Enum {
        allowed: &'static [&'static str],
    },
}

fn cli_spec(flag: &str) -> Option<CliSpec> {
    let spec = match flag {
        "--fps" | "-f" => CliSpec {
            name: "--fps",
            kind: CliKind::DecimalF64 {
                min: 1.0,
                max: 240.0,
            },
        },
        "--speed" | "-S" => CliSpec {
            name: "--speed",
            kind: CliKind::Speed,
        },
        "--density" | "-d" => CliSpec {
            name: "--density",
            kind: CliKind::DecimalF32 {
                min: 0.01,
                max: DENSITY_CLAMP_MAX,
            },
        },
        "--duration" => CliSpec {
            name: "--duration",
            // v80.0.0-alpha.2: accepts the human duration grammar (5,
            // 5s, 1m, 1h30m) — mirrors the clap value_parser
            // (cli::cli_parse::parse_secs_f64).
            //
            // S-master-HUNT-5 (2026-09-03): min lowered 0.1 → 0.0.
            // The option's documented contract is "<=0 disables" — but the
            // prevalidator's old 0.1 floor rejected `--duration 0`
            // BEFORE main.rs's disable special-case could honor it (a
            // regression introduced when the HumanSecs spec landed in
            // v80.0.0-alpha.2: the help text and the prevalidator
            // contradicted each other). 0 is the disable sentinel;
            // positive values are still floor-checked at 0.1 by the
            // post-parse range gate in main.rs.
            kind: CliKind::HumanSecs {
                min: 0.0,
                max: 86400.0,
            },
        },
        // v17 mastery: --glitchpct, --shortpct, --rippct, --maxdpc CLI options
        // REMOVED. Use --glitch-level instead. Removed from prevalidator.
        "--monolith-size" => CliSpec {
            name: "--monolith-size",
            kind: CliKind::Enum {
                allowed: &["small", "normal", "large"],
            },
        },
        "--color-bg" => CliSpec {
            name: "--color-bg",
            kind: CliKind::Enum {
                // CLI exposes only the canonical kebab-case name.
                // Config.toml also accepts "default_background" (snake_case)
                // via its own match arms (config_apply.rs, scene_custom.rs, etc.).
                allowed: &["black", "default-background"],
            },
        },
        "--glitch-level" => CliSpec {
            name: "--glitch-level",
            kind: CliKind::Enum {
                allowed: &["none", "subtle", "default", "intense"],
            },
        },
        _ => return None,
    };
    Some(spec)
}

fn is_canonical_integer(raw: &str) -> bool {
    if raw.is_empty() || raw.starts_with(['+', '-']) {
        return false;
    }
    if raw.len() > 1 && raw.starts_with('0') {
        return false;
    }
    raw.bytes().all(|b| b.is_ascii_digit())
}

fn is_canonical_decimal(raw: &str) -> bool {
    if raw.is_empty() || raw.starts_with(['+', '-']) {
        return false;
    }
    if raw.eq_ignore_ascii_case("nan") || raw.eq_ignore_ascii_case("inf") {
        return false;
    }
    let Some((whole, frac)) = raw.split_once('.') else {
        return is_canonical_integer(raw);
    };
    if frac.is_empty() || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    if whole == "0" {
        return true;
    }
    is_canonical_integer(whole)
}

fn expected_range_error(
    name: &str,
    value: &str,
    min: impl std::fmt::Display,
    max: impl std::fmt::Display,
) -> String {
    format!(
        "error: invalid value for {name}: {value}\nexpected: number in range {}",
        format_range(min, max)
    )
}

fn expected_canonical_integer_error(
    name: &str,
    value: &str,
    min: impl std::fmt::Display,
    max: impl std::fmt::Display,
) -> String {
    format!(
        "error: invalid value for {name}: {value}\nexpected: canonical integer in range {}",
        format_range(min, max)
    )
}

fn format_number<T: std::fmt::Display>(value: T) -> String {
    format!("{value}")
}

fn format_range(min: impl std::fmt::Display, max: impl std::fmt::Display) -> String {
    format!("{}..={}", format_number(min), format_number(max))
}

pub(crate) fn range_error(
    name: &str,
    value: impl std::fmt::Display,
    min: impl std::fmt::Display,
    max: impl std::fmt::Display,
) -> String {
    format!(
        "error: invalid value for {name}: {value}\nallowed range: {}",
        format_range(min, max)
    )
}

/// Validate that a `f32` value is finite and within `[min, max]`.
pub(crate) fn validate_f32_range(name: &str, v: f32, min: f32, max: f32) -> Result<f32, String> {
    if !v.is_finite() {
        return Err(format!(
            "error: invalid value for {name}: {v}\nexpected a finite number"
        ));
    }
    if v < min || v > max {
        return Err(range_error(name, v, min, max));
    }
    Ok(v)
}

/// Validate that a `u8` value is within `[min, max]`.
pub(crate) fn validate_u8_range(name: &str, v: u8, min: u8, max: u8) -> Result<u8, String> {
    if v < min || v > max {
        return Err(range_error(name, v, min, max));
    }
    Ok(v)
}

/// Validate that a `u16` value is within `[min, max]`.
pub(crate) fn validate_u16_range(name: &str, v: u16, min: u16, max: u16) -> Result<u16, String> {
    if v < min || v > max {
        return Err(range_error(name, v, min, max));
    }
    Ok(v)
}

#[cfg(test)]
#[path = "../../test/validation/tests.rs"]
mod tests;

// v50.0.0-beta.7: suggest_cli_flag, cli_edit_distance, and KNOWN_LONG_FLAGS
// were REMOVED. The CLI suggestion path was briefly the
// extract_clap_suggestion() parser in main.rs; since
// v100.0.0-nightly.1 clap's own render is the single tip source. See
// the header comment at the top of this section for the full rationale.
