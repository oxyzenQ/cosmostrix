// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Central CLI user-experience contract (owner mandate 2026-09-04).
//!
//! THE single source of truth for every user-facing CLI error, tip,
//! usage line, and help footer in cosmostrix. All fatal CLI paths
//! render through this module so the output shape is identical no
//! matter which layer rejected the input:
//!
//! 1. clap parse errors (unknown argument, missing value, invalid
//!    value) flow through [`exit_clap_error`];
//! 2. pre-clap argv errors (removed-flag migration hints, the -mfs
//!    typo guard) flow through [`die_input_with_usage`];
//! 3. post-parse value validation errors flow through [`die_input`];
//! 4. config-file / runtime failures flow through [`die_config`];
//! 5. the mixed Err stream out of config_apply (config-file failures
//!    AND CLI value errors) flows through [`die_config_apply_error`],
//!    which classifies each message into family 3 or 4.
//!
//! Canonical shapes (the whole point of this module — before it,
//! identical error kinds rendered with different shapes, duplicate
//! tip lines, and a misleading suggestion-narrowed usage line):
//!
//! ```text
//! error: a value is required for '--glitch-ms <GLITCH_MS>' but none was supplied
//!
//! Usage: cosmostrix [options]
//!
//! For more information, try '--help'.
//! ```
//!
//! Layers 1-2 append the real usage line ("Usage: cosmostrix
//! [options]" — never clap's suggestion-narrowed "Usage: cosmostrix
//! --testconf", which reads as if the suggested option were required)
//! plus the help footer. Layers 3-4 append the footer only: their
//! messages already carry the valid range or migration guidance, so a
//! usage line would add noise, not information.
//!
//! Exit-code contract: every fatal CLI error exits 2 (clap's usage
//! code; also the pre-existing ux convention). Config errors share
//! the code 2 deliberately — see `die_config` below.
//!
//! Rendering: layered on `crate::output` (branded color primitives +
//! line-aware labeled blocks). Suggestion/tip lines render white per
//! the S-master-HUNT-5 owner color contract; clap-side tips render
//! white via the `valids` style in `cli::clap_styles()`.

use clap::builder::Command;
use clap::error::{ContextKind, ContextValue};

use crate::output::eprintln_safe;

// ── Canonical suffixes ─────────────────────────────────────────────────────

/// Help footer matching clap's canonical wording, appended to every
/// fatal CLI error so all layers end identically. The usage line is
/// built from `Command::render_usage()` for clap-rendered errors and
/// hardcoded in `print_usage_line` for ux-rendered errors — both
/// verified against each other by the tests below.
const HELP_FOOTER: &str = "For more information, try '--help'.";

// ── Fatal exit helpers (moved from output/ux.rs) ───────────────────────────
//
// Re-exported at the crate root (`crate::ux`) by main.rs so all
// pre-existing call sites resolve unchanged.

/// Print `msg` to stderr in branded red and exit 2 (invalid input / usage error).
#[cold]
pub(crate) fn die_input(msg: impl AsRef<str>) -> ! {
    print_branded_error(msg.as_ref());
    eprintln_safe!(
        "\n{}{}{}",
        crate::output::grey_open(),
        HELP_FOOTER,
        crate::output::reset()
    );
    std::process::exit(2);
}

/// Print `msg`, the real usage line, and the help footer; exit 2.
///
/// For pre-clap structural errors: unknown flags typed by the user
/// before clap ever parses (removed-flag migration hints, the -mfs
/// typo guard). Mirrors the clap UnknownArgument shape.
#[cold]
pub(crate) fn die_input_with_usage(msg: impl AsRef<str>) -> ! {
    print_branded_error(msg.as_ref());
    print_usage_line();
    eprintln_safe!(
        "\n{}{}{}",
        crate::output::grey_open(),
        HELP_FOOTER,
        crate::output::reset()
    );
    std::process::exit(2);
}

/// Print `msg` to stderr in red and exit 2 (config / runtime failure).
///
/// Config failures exit 2 (not 1): the historical contract matched
/// --testconf's invalid-config exit code, and the doc header of the
/// old output/ux.rs claiming exit 1 was stale — code 2 is the shipped
/// behavior every script and test relies on. No usage line: a config
/// problem is not an invocation problem.
///
/// NOT for value-validation errors that the user just typed on the
/// CLI — those belong to [`die_input`]. See
/// [`die_config_apply_error`] for the classifier that splits the two
/// families.
#[cold]
pub(crate) fn die_config(msg: impl AsRef<str>) -> ! {
    print_branded_error(msg.as_ref());
    std::process::exit(2);
}

/// True when a fatal message is a CONFIG-FILE failure, not a CLI value
/// error. The classifier behind [`die_config_apply_error`].
///
/// Contract: every config-file failure bubbling out of
/// `config_apply::apply_config_and_runtime_defaults` carries the
/// "error: invalid config" prefix (malformed lines, unknown keys,
/// invalid file values — three sites in config_apply.rs, plus the
/// testconf strict-validation wrap). Messages WITHOUT the prefix are
/// value-validation failures that originate from CLI flags the user
/// typed (`--scene`, `--scene-custom`, `--intro-color`, profile
/// names) — the die_input family.
fn is_config_file_failure(msg: &str) -> bool {
    msg.starts_with("error: invalid config")
}

/// Exit for a fatal error bubbling out of
/// `config_apply::apply_config_and_runtime_defaults`.
///
/// That function returns `Err(String)` for two error families that
/// render differently (the layer split documented at the top of this
/// module):
///
/// 1. Config-file failures ("error: invalid config" prefix) keep the
///    [`die_config`] shape: no help footer. The message already
///    points the user at `--testconf`, and a config problem is not
///    an invocation problem.
/// 2. Value-validation failures that originate from CLI options
///    (unknown `--scene` / `--scene-custom` / profile names, invalid
///    `--intro-color`) take the [`die_input`] shape: help footer
///    appended. Same user mistake, same shape as `-C asciix` (unknown
///    charset) and every other post-parse validator, so a typed typo
///    renders identically no matter which option tripped it.
///
/// Owner report 2026-09-04 (the `--scene cosmosm` case): the whole
/// Err stream used to flow through `die_config`, so the scene error
/// ended without the "For more information, try '--help'." footer
/// while the charset error (same error kind, die_input family) ended
/// with it — the exact shape inconsistency this classifier closes.
#[cold]
pub(crate) fn die_config_apply_error(e: String) -> ! {
    if is_config_file_failure(&e) {
        die_config(e)
    } else {
        die_input(e)
    }
}

/// The real full usage line as a `StyledStr`, in the help canon.
///
/// `Command::render_usage()` spells the options placeholder in clap's
/// own all-caps house style ("Usage: cosmostrix [OPTIONS]"), while
/// every cosmostrix surface — the curated `--help` manual, the
/// ux-rendered usage line, the report usage pointer — spells it
/// lowercase ("cosmostrix [options]"). The token is rewritten here so
/// clap-rendered errors carry the same grammar; the styles already
/// embedded in the rendered string pass through untouched (the token
/// is plain text, never split by a style boundary).
fn real_usage_styled(cmd: &mut Command) -> clap::builder::StyledStr {
    let rendered = cmd.render_usage();
    let normalized = rendered
        .ansi()
        .to_string()
        .replace("[OPTIONS]", "[options]");
    clap::builder::StyledStr::from(normalized)
}

/// Print an error message in branded red. Strips a leading "error: " prefix
/// if present (since `eprintln_error_labeled` adds its own "error:" label).
fn print_branded_error(msg: &str) {
    let stripped = msg.strip_prefix("error: ").unwrap_or(msg);
    crate::output::eprintln_error_labeled(stripped);
}

/// Print the real usage line, styled to match clap's error-usage
/// rendering (the "Usage:" label in brand purple bold, which is the
/// same RGB as the clap `usage` style in `clap_styles()`), with a
/// separating blank line before it — clap's canonical error shape.
fn print_usage_line() {
    eprintln_safe!(
        "\n{}Usage:{} cosmostrix [options]",
        crate::output::brand_bold_open(),
        crate::output::reset()
    );
}

// ── Combinators ────────────────────────────────────────────────────────────

/// Unwrap a `Result<T, E>` whose `Err` carries a pre-formatted error string.
///
/// On `Err` the message is printed to stderr and the process exits 2.
/// On `Ok` the inner value is returned directly — no `?`, no propagation.
///
/// # Example
///
/// ```ignore
/// let speed = ux::or_exit(validate_speed(args.speed));
/// ```
pub(crate) fn or_exit<T, E: AsRef<str>>(r: Result<T, E>) -> T {
    match r {
        Ok(v) => v,
        Err(e) => die_input(e),
    }
}

/// NIGHT-dragon-fly-1 (field-audit C5 fix): like `or_exit`, but the
/// error renders the usage line between the message and the footer —
/// the same scaffold every clap value-parser error prints. The field
/// audit 2026-11-30 caught `--screen-size '0x10'` rendering WITHOUT
/// the `Usage: cosmostrix [options]` line while all its sibling input
/// errors (`--fps 999`, `--speed 500`, `--duration 2d`, ...) carried
/// it — one error family, two shapes. Manual CLI VALUE parse errors
/// (screen-size, --bench-duration) route through this variant so the
/// scaffold is uniform again.
pub(crate) fn or_exit_with_usage<T, E: AsRef<str>>(r: Result<T, E>) -> T {
    match r {
        Ok(v) => v,
        Err(e) => die_input_with_usage(e),
    }
}

// ── Clap error bridge ──────────────────────────────────────────────────────

/// Case-insensitive option-suggestion fallback for clap UnknownArgument
/// errors (owner report 2026-09-04, the `--LIS` case).
///
/// clap's own did-you-mean engine compares case-SENSITIVELY (strsim
/// Jaro, confidence > 0.7), so `--lis` suggests `--list-scenes` while
/// `--LIS` — zero matching chars — renders tip-less. When an unknown
/// long option carries no SuggestedArg context, this injects the best
/// case-insensitive match (same Jaro metric + threshold, lowercased
/// both sides) as clap's OWN `SuggestedArg` context, so the tip
/// renders in clap's canonical position and `valid` (white) style —
/// no custom printing, no second tip, no render surgery.
///
/// Safety of the delta: for already-lowercase input the scores are
/// identical to clap's (ASCII option names are lowercase), and the candidate
/// set is a SUBSET of clap's keymap (non-hidden primary long names
/// only — a hidden flag must never surface via a typo rescue). The
/// fallback therefore fires only where clap was silent, and only for
/// case-variant typos clap's engine structurally cannot see.
///
/// No-op for: every non-UnknownArgument error kind, errors that
/// already carry a suggestion (clap's tip is never duplicated), and
/// dashes-only inputs (short options like `-x` — Jaro of a single char
/// never clears 0.7, matching clap's own silence).
pub(crate) fn enrich_unknown_arg_suggestion(e: &mut clap::Error, cmd: &Command) {
    if e.kind() != clap::error::ErrorKind::UnknownArgument {
        return;
    }
    if e.get(ContextKind::SuggestedArg).is_some() {
        return;
    }
    // The typed option lives in the InvalidArg context ("--LIS" / "-x");
    // strip the dashes so bare flag names compare against bare names.
    let typed = match e.get(ContextKind::InvalidArg) {
        Some(ContextValue::String(s)) => s.trim_start_matches('-').to_string(),
        _ => return,
    };
    if typed.is_empty() {
        return;
    }
    let candidates: Vec<&str> = cmd
        .get_arguments()
        .filter(|arg| !arg.is_hide_set())
        .filter_map(|arg| arg.get_long())
        .collect();
    if let Some(best) = crate::cli::suggestion::closest_long_flag_ci(&typed, &candidates) {
        e.insert(
            ContextKind::SuggestedArg,
            ContextValue::String(format!("--{best}")),
        );
    }
}

/// Render a clap parse error in the canonical cosmostrix shape and
/// exit 2. The single exit path for `try_get_matches_from` and
/// `from_arg_matches` failures.
///
/// Fixes three historical defects of the raw `e.exit()` path:
///
/// 1. Duplicate tip lines — the old main.rs interceptor printed
///    clap's error (which already contains the tip) and then appended
///    its own "tip: a similar argument exists" line extracted by
///    string-parsing the rendered error.
/// 2. Misleading usage — clap injects the suggested flag into the
///    usage generation, so `--test` rendered "Usage: cosmostrix
///    --testconf" (reads as if --testconf were required). The usage
///    context is replaced with the real full usage.
/// 3. Shape drift — missing-value errors rendered with no usage line
///    at all while unknown-argument errors carried one. Every error
///    kind now carries the same usage + footer suffix.
///
/// Note: no suggestion extraction is needed anymore. clap's own
/// render already prints the "tip: a similar argument exists" line
/// from the `SuggestedArg` context (styled white via the `valids`
/// entry in `clap_styles()`), so this function never appends a
/// second one. Case-variant typos clap's engine cannot see (`--LIS`)
/// are rescued first by [`enrich_unknown_arg_suggestion`] — injected
/// as clap's own context, rendered exactly once by clap's formatter.
pub(crate) fn exit_clap_error(mut e: clap::Error, cmd: &mut Command) -> ! {
    // Case-insensitive rescue first (owner `--LIS` report): injects
    // the SuggestedArg context when clap's case-sensitive engine
    // found nothing, so the render below carries the tip exactly once
    // in clap's canonical position and style.
    enrich_unknown_arg_suggestion(&mut e, cmd);

    // Replace (or add) the usage context with the real full usage.
    // RichFormatter renders the Usage context verbatim; without this,
    // suggestion-carrying errors show the narrowed usage and
    // missing-value errors show none.
    let real_usage = real_usage_styled(cmd);
    e.insert(ContextKind::Usage, ContextValue::StyledStr(real_usage));

    // Re-render with the command's styles applied, then print to the
    // error's own stream (stderr for error kinds). Broken pipe is
    // swallowed, matching clap's own `exit()` behavior.
    let e = e.format(cmd);
    let _ = e.print();

    // clap cannot render the "For more information" footer here: the
    // footer key comes from an ArgAction::Help argument, and cosmostrix
    // intercepts --help manually to print its curated reference manual
    // (see early_returns). Append the footer ourselves so clap-side
    // errors end exactly like ux-side errors.
    eprintln_safe!(
        "\n{}{}{}",
        crate::output::grey_open(),
        HELP_FOOTER,
        crate::output::reset()
    );
    std::process::exit(2);
}

// ── Value suggestion formatting (moved from cli/suggestion.rs) ─────────────

/// Format a VALUE suggestion as a consistent "tip:" line.
///
/// Returns `\n  tip: a similar value exists: '<value>'`. This is the
/// canonical format for all enum/value typo suggestions (colors,
/// scenes, charsets, glitch-level, msg-fill-style, etc.) — the same
/// wording clap uses for its built-in ValueEnum suggestions, so the
/// custom engine and clap's engine render identically.
///
/// Presentation lives here (the UX contract module); the suggestion
/// ENGINE (edit distance, closest-match) stays in `cli/suggestion.rs`.
pub(crate) fn format_value_suggestion(suggestion: &str) -> String {
    format!("\n  tip: a similar value exists: '{suggestion}'")
}

// ── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ContextKind;

    #[test]
    fn help_footer_matches_clap_wording() {
        assert_eq!(HELP_FOOTER, "For more information, try '--help'.");
    }

    // ── die_config_apply_error classifier ──────────────────────────────────

    /// The config-file family keeps the "error: invalid config" prefix
    /// (three sites in config_apply.rs + the testconf wrap) and must
    /// keep the footer-less die_config shape.
    #[test]
    fn config_file_failures_are_classified_as_config() {
        for msg in [
            "error: invalid config — malformed line(s): 'x' (expected 'key = value' syntax)\n\n  Fix the error above, or run 'cosmostrix --testconf' for details.",
            "error: invalid config — unknown key(s): 'sene' (run 'cosmostrix --testconf' for known keys)\n\n  Fix the error above, or run 'cosmostrix --testconf' for details.",
            "error: invalid config — unknown scene 'zzz' (run `cosmostrix --list-scenes` for valid names)\n\n  Fix the error above, or run 'cosmostrix --testconf' for details.",
        ] {
            assert!(
                is_config_file_failure(msg),
                "config-file failure must classify as config: {msg:?}"
            );
        }
    }

    /// CLI value errors (the owner's 2026-09-04 report family: unknown
    /// scene, invalid intro-color, profile names) must classify as
    /// INPUT errors so they gain the help footer.
    #[test]
    fn cli_value_errors_are_classified_as_input() {
        for msg in [
            "error: unknown scene 'cosmosm'\n  tip: a similar value exists: 'cosmos'\n\n  Use --list-scenes to see available scenes.",
            "error: invalid intro-color='nebla' — not a builtin theme or custom palette.\n  tip: a similar value exists: 'nebula'\n\n  Use --list-colors to see all available themes.",
            "error: unknown profile 'cinemtic'\nexpected one of: cinematic, matrix\n\n  Use --list-scenes to see available scenes.",
            "error: invalid profile: bad name!\nexpected: letters, digits, '-' or '_'",
        ] {
            assert!(
                !is_config_file_failure(msg),
                "CLI value error must classify as input: {msg:?}"
            );
        }
    }

    #[test]
    fn value_suggestion_shape_is_two_space_indented_tip() {
        assert_eq!(
            format_value_suggestion("subtle"),
            "\n  tip: a similar value exists: 'subtle'"
        );
    }

    // ── Case-insensitive flag-suggestion fallback (owner --LIS report) ───

    /// The owner's exact case: `--LIS` (uppercase prefix of
    /// --list-scenes). clap's case-sensitive engine scores zero
    /// matches; the fallback must inject `--list-scenes` as clap's OWN
    /// SuggestedArg context so the canonical render carries exactly
    /// one tip, the real usage, and the footer shape.
    #[test]
    fn case_insensitive_fallback_rescues_lis() {
        use clap::{CommandFactory, Parser};
        let mut err = crate::config::Args::try_parse_from(["cosmostrix", "--LIS"])
            .expect_err("--LIS must be unknown");
        assert!(
            err.get(ContextKind::SuggestedArg).is_none(),
            "precondition: clap's case-sensitive engine must miss --LIS"
        );
        let mut cmd = crate::config::Args::command();
        enrich_unknown_arg_suggestion(&mut err, &cmd);
        match err.get(ContextKind::SuggestedArg) {
            Some(ContextValue::String(s)) => assert_eq!(
                s, "--list-scenes",
                "--LIS must rescue --list-scenes, got {s:?}"
            ),
            other => panic!("expected a rescued SuggestedArg, got {other:?}"),
        }
        // Full render contract: one tip, the suggested option, the real
        // (never narrowed) usage — same invariants as clap's own path.
        let real_usage = real_usage_styled(&mut cmd);
        err.insert(ContextKind::Usage, ContextValue::StyledStr(real_usage));
        let err = err.format(&mut cmd);
        let rendered = err.render().to_string();
        assert_eq!(
            rendered.matches("tip: a similar argument exists").count(),
            1,
            "exactly one tip line expected, got: {rendered}"
        );
        assert!(
            rendered.contains("'--list-scenes'"),
            "tip must name --list-scenes, got: {rendered}"
        );
        assert!(
            rendered.contains("Usage: cosmostrix [options]"),
            "rendered error must show the real usage, got: {rendered}"
        );
    }

    /// A case variant clap itself catches (`--helpss`): the fallback
    /// must stay silent — clap's tip is never replaced or duplicated.
    #[test]
    fn fallback_never_touches_errors_clap_already_suggested() {
        use clap::{CommandFactory, Parser};
        let mut err = crate::config::Args::try_parse_from(["cosmostrix", "--helpss"])
            .expect_err("--helpss must be unknown");
        let cmd = crate::config::Args::command();
        enrich_unknown_arg_suggestion(&mut err, &cmd);
        match err.get(ContextKind::SuggestedArg) {
            Some(ContextValue::String(s)) => assert_eq!(
                s, "--help",
                "clap's own suggestion must survive untouched, got {s:?}"
            ),
            other => panic!("clap's suggestion must be present, got {other:?}"),
        }
    }

    /// Silence parity: inputs where clap stays silent must stay silent
    /// after the fallback too (short flags, single chars, distant
    /// typos) — the rescue adds signal, never noise.
    #[test]
    fn fallback_stays_silent_where_clap_is_silent() {
        use clap::{CommandFactory, Parser};
        for typed in ["-x", "--x", "--zzzzqqqq"] {
            let mut err = crate::config::Args::try_parse_from(["cosmostrix", typed])
                .expect_err(&format!("{typed} must be an unknown-arg error"));
            let cmd = crate::config::Args::command();
            enrich_unknown_arg_suggestion(&mut err, &cmd);
            assert!(
                err.get(ContextKind::SuggestedArg).is_none(),
                "{typed} must stay tip-less (clap silence parity)"
            );
        }
    }

    /// The enrichment is scoped to UnknownArgument errors only — a
    /// missing-value error (e.g. `--fps` without a value) must pass
    /// through untouched.
    #[test]
    fn fallback_ignores_non_unknown_argument_errors() {
        use clap::{CommandFactory, Parser};
        let mut err = crate::config::Args::try_parse_from(["cosmostrix", "--fps"])
            .expect_err("--fps without a value must be a missing-value error");
        let cmd = crate::config::Args::command();
        enrich_unknown_arg_suggestion(&mut err, &cmd);
        assert!(
            err.get(ContextKind::SuggestedArg).is_none(),
            "missing-value errors must not gain an argument suggestion"
        );
    }

    /// The real-usage contract: `Command::render_usage()` (the raw
    /// material `real_usage_styled` hands to `exit_clap_error`) must be
    /// the plain full-usage form, never a suggestion-narrowed form —
    /// and the styled helper must rewrite clap's all-caps options
    /// placeholder into the lowercase help canon.
    #[test]
    fn render_usage_is_full_usage_not_narrowed() {
        use clap::CommandFactory;
        let mut cmd = crate::config::Args::command();
        let usage = cmd.render_usage().to_string();
        assert!(
            usage.contains("Usage: cosmostrix [OPTIONS]"),
            "render_usage must produce the full usage line, got: {usage:?}"
        );
        let normalized = super::real_usage_styled(&mut cmd).to_string();
        assert!(
            normalized.contains("Usage: cosmostrix [options]"),
            "the styled usage must carry the lowercase canon, got: {normalized:?}"
        );
        assert!(
            !normalized.contains("[OPTIONS]"),
            "no all-caps placeholder may survive the rewrite, got: {normalized:?}"
        );
    }

    /// Regression (owner report 2026-09-04, the `--test` case):
    /// a suggestion-carrying clap error must be re-writable with the
    /// real usage via the Usage context — the mechanism
    /// `exit_clap_error` relies on. This locks the clap API contract
    /// (message is context-driven, so `insert` steers the render).
    #[test]
    fn usage_context_insert_steers_clap_render() {
        use clap::{CommandFactory, Parser};
        let err = crate::config::Args::try_parse_from(["cosmostrix", "--test"])
            .expect_err("--test must be unknown");
        // The parser stored the suggestion-narrowed usage.
        let narrowed = match err.get(ContextKind::Usage) {
            Some(ContextValue::StyledStr(s)) => s.to_string(),
            other => panic!("expected a Usage context, got {other:?}"),
        };
        assert!(
            narrowed.contains("--testconf"),
            "precondition: parser usage is narrowed to the suggestion, got {narrowed:?}"
        );
        // Override and re-render: the rendered output must now carry
        // the real usage instead.
        let mut err = err;
        let mut cmd = crate::config::Args::command();
        let real_usage = real_usage_styled(&mut cmd);
        err.insert(ContextKind::Usage, ContextValue::StyledStr(real_usage));
        let err = err.format(&mut cmd);
        let rendered = err.render().to_string();
        assert!(
            rendered.contains("Usage: cosmostrix [options]"),
            "rendered error must show the real usage, got: {rendered}"
        );
        assert!(
            !rendered.contains("Usage: cosmostrix --testconf"),
            "rendered error must not show the narrowed usage, got: {rendered}"
        );
        // The tip line renders exactly once (clap's own; the old
        // interceptor's duplicate append is gone).
        assert_eq!(
            rendered.matches("tip: a similar argument exists").count(),
            1,
            "exactly one tip line expected, got: {rendered}"
        );
    }
}
