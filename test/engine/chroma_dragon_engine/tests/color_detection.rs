// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Color detection and canonicalization tests.
//!
//! Extracted from main.rs to keep that file under 800 LOC.

use std::sync::atomic::{AtomicU64, Ordering};

use clap::{CommandFactory, FromArgMatches};

use crate::cli::detect_color_mode_from_terms;
use crate::config::Args;
use crate::config_apply::apply_config_and_runtime_defaults;
use crate::runtime::ColorMode;

/// Global counter for unique temp file names. Prevents collisions when
/// multiple tests run in parallel and `SystemTime::now()` returns the
/// same nanosecond on fast CI runners.
static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Set COSMOSTRIX_TEST_CONFIG_DIR so is_safe_path allows the actual temp
/// directory during tests. Uses `std::env::temp_dir()` instead of hardcoding
/// `/tmp` because on some CI runners (Arch Linux packaging environments)
/// temp_dir() returns `/var/cache/makepkg-build/tmp/` rather than `/tmp`,
/// causing path validation to reject config files in the "wrong" temp
/// location.
fn ensure_test_config_dir_allowed() {
    // night-frontier-Z5c: the env mutation routes through the
    // crate-root test_support helper - this tree carries
    // forbid(unsafe_code), and the audited unsafe lives there.
    crate::test_support::set_env_var("COSMOSTRIX_SKIP_STARTUP_VALIDATION", "1");
    crate::test_support::set_env_var(
        "COSMOSTRIX_TEST_CONFIG_DIR",
        &std::env::temp_dir().to_string_lossy(),
    );
}

fn args_from_empty_config(cli: &[&str]) -> Args {
    ensure_test_config_dir_allowed();
    let mut path = std::env::temp_dir();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
        .max(1);
    let seq = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
    path.push(format!(
        "cosmostrix-main-color-test-{}-{nanos}-{seq}.toml",
        std::process::id(),
    ));
    std::fs::write(&path, "").expect("write temp config");

    let path_string = path.to_string_lossy().into_owned();
    let mut argv = vec!["cosmostrix", "--config", path_string.as_str()];
    argv.extend_from_slice(cli);

    let cmd = Args::command();
    let matches = cmd.get_matches_from(argv);
    let mut args = Args::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    apply_config_and_runtime_defaults(&matches, &mut args).expect("apply config");
    crate::canonicalize_runtime_args(&mut args);

    let _ = std::fs::remove_file(path);
    args
}

#[test]
fn runtime_profile_color_display_uses_canonical_alias_names() {
    for (alias, canonical) in [("white", "snow"), ("silver", "gray"), ("grey", "gray")] {
        let args = args_from_empty_config(&["--color", alias, "--doctor"]);
        assert_eq!(args.color, canonical);
    }
}

#[test]
fn term_xterm_direct_detects_truecolor_without_colorterm() {
    assert_eq!(
        detect_color_mode_from_terms("", "xterm-direct"),
        ColorMode::TrueColor
    );
}

#[test]
fn term_tmux_direct_detects_truecolor_without_colorterm() {
    assert_eq!(
        detect_color_mode_from_terms("", "tmux-direct"),
        ColorMode::TrueColor
    );
}

#[test]
fn term_xterm_256color_preserves_256color_detection() {
    assert_eq!(
        detect_color_mode_from_terms("", "xterm-256color"),
        ColorMode::Color256
    );
}

#[test]
fn colorterm_truecolor_still_overrides_term() {
    assert_eq!(
        detect_color_mode_from_terms("truecolor", "xterm"),
        ColorMode::TrueColor
    );
}
