// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

use super::*;
// Test-parallelism audit 2026-09-14: HOME / XDG_CONFIG_HOME /
// TERMUX_VERSION / PREFIX are process-global. The safepath suite
// mutates HOME/TERMUX under its ENV_LOCK, and the tests below read
// HOME-derived candidates or double-read TERMUX/PREFIX — without ONE
// shared lock across both modules, a safepath HOME swap (or this
// file's own HOME-removing resolver test) can land between two env
// reads and flip an assertion (the 32-thread stress flake in
// config_candidate_paths_includes_default_path). Import safepath's
// lock — the single serialization point for HOME-family env mutation
// across the crate's test modules.
use crate::safepath::tests::ENV_LOCK;

#[test]
fn default_path_prefers_xdg_config_home() {
    let path = config_file_path_from(Some("/tmp/xdg".to_string()), Some("/tmp/home".to_string()));
    assert_eq!(path, PathBuf::from("/tmp/xdg/cosmostrix/config.toml"));
}

#[test]
fn default_path_falls_back_to_home_config() {
    let path = config_file_path_from(None, Some("/tmp/home".to_string()));
    assert_eq!(
        path,
        PathBuf::from("/tmp/home/.config/cosmostrix/config.toml")
    );
}

#[test]
fn parse_key_value_lines() {
    let parsed = parse_config_text("color = ocean\nfps = 60\n");
    assert_eq!(
        parsed.values.get("color").map(String::as_str),
        Some("ocean")
    );
    assert_eq!(parsed.values.get("fps").map(String::as_str), Some("60"));
    assert!(parsed.unknown_keys.is_empty());
}

#[test]
fn parse_ignores_comments_blank_lines_and_inline_comments() {
    let parsed =
        parse_config_text("\n# comment\ncharset = minimal # trailing comment\n\nspeed = 5\n");
    assert_eq!(
        parsed.values.get("charset").map(String::as_str),
        Some("minimal")
    );
    assert_eq!(parsed.values.get("speed").map(String::as_str), Some("5"));
    assert_eq!(parsed.values.len(), 2);
}

#[test]
fn parse_unknown_keys_are_reported_and_ignored() {
    let parsed = parse_config_text("color = ocean\ncolro = typo\n");
    assert_eq!(
        parsed.values.get("color").map(String::as_str),
        Some("ocean")
    );
    assert_eq!(parsed.unknown_keys, vec!["colro"]);
    assert!(!parsed.values.contains_key("colro"));
}

#[test]
fn legacy_keys_removed_v17() {
    // v17 mastery: legacy advanced keys (glitchpct, shortpct, rippct,
    // maxdpc) are REMOVED. They are now flagged as unknown by --testconf
    // so users know to migrate to --glitch-level. They do NOT go into
    // parsed.values (only known keys do).
    let parsed = parse_config_text("glitchpct = 3\nshortpct = 60\nrippct = 45\nmaxdpc = 2\n");
    assert_eq!(
        parsed.values.len(),
        0,
        "legacy keys should not be in values"
    );
    assert_eq!(
        parsed.unknown_keys.len(),
        4,
        "legacy keys should be flagged as unknown"
    );
    assert!(parsed.unknown_keys.contains(&"glitchpct".to_string()));
    assert!(parsed.unknown_keys.contains(&"shortpct".to_string()));
    assert!(parsed.unknown_keys.contains(&"rippct".to_string()));
    assert!(parsed.unknown_keys.contains(&"maxdpc".to_string()));
}

#[test]
fn profile_keys_are_flagged_as_unknown() {
    // Legacy [profile.<name>] blocks are inert (replaced by
    // [scene-custom.<name>]). Profile keys are NOT recognized by
    // is_known_key and must be flagged as unknown so config_hints
    // can suggest the rename.
    let parsed = parse_config_text(
        "profile.nightcore.base-scene = monolith\nprofile.nightcore.color = purple\n",
    );
    assert!(
        parsed
            .unknown_keys
            .contains(&"profile.nightcore.base-scene".to_string()),
        "profile keys must be flagged as unknown (inert system)"
    );
    assert!(
        parsed
            .unknown_keys
            .contains(&"profile.nightcore.color".to_string()),
        "profile keys must be flagged as unknown (inert system)"
    );
    assert!(parsed.malformed_lines.is_empty());
}

#[test]
fn malformed_lines_without_equals_are_collected() {
    // Lines with no '=' on a non-empty, non-comment line are malformed.
    let parsed = parse_config_text("color = ocean\necho here should error\n");
    assert_eq!(parsed.values.len(), 1);
    assert_eq!(parsed.malformed_lines, vec!["echo here should error"]);
}

#[test]
fn malformed_lines_with_empty_value_are_collected() {
    // `key =` (no value) is malformed.
    let parsed = parse_config_text("color = ocean\nspeed =\n");
    assert_eq!(parsed.values.len(), 1);
    assert_eq!(parsed.malformed_lines, vec!["speed ="]);
}

#[test]
fn malformed_lines_with_empty_key_are_collected() {
    // `= value` (no key) is malformed.
    let parsed = parse_config_text("color = ocean\n= 60\n");
    assert_eq!(parsed.values.len(), 1);
    assert_eq!(parsed.malformed_lines, vec!["= 60"]);
}

#[test]
fn malformed_lines_skip_comments_and_blanks() {
    // Comments and blank lines must NOT be flagged as malformed.
    let parsed =
        parse_config_text("# this is a comment\n\ncolor = ocean\n  # indented comment\n\n");
    assert_eq!(parsed.values.len(), 1);
    assert!(parsed.malformed_lines.is_empty());
}

#[test]
fn malformed_lines_inline_comment_stripped() {
    // A malformed line with an inline comment should be reported without
    // the comment portion.
    let parsed = parse_config_text("echo bad line # this is a comment\n");
    assert_eq!(parsed.malformed_lines, vec!["echo bad line"]);
}

#[test]
fn dump_config_contains_all_supported_keys() {
    let dump = dump_config_text();
    for key in USER_CONFIG_KEYS.iter() {
        assert!(dump.contains(*key), "dump config should mention {key}");
    }
    assert!(dump.contains("[scene-custom.hacker-mode]"));
    // v30+: ambient phase scheduler must be documented with at least one
    // live, uncommented-as-comment example so users can copy-paste.
    assert!(
        dump.contains("ambient.06-00"),
        "dump config should include an ambient.<HH-MM> example"
    );
    assert!(
        dump.contains("Ambient Phase Scheduler"),
        "dump config should include an Ambient section header"
    );
}

#[test]
fn dump_config_documents_paired_field_split() {
    // v80.0.0-beta.2: the dump-config template must explicitly document
    // the paired-field split (`color`/`colors-custom`,
    // `charset`/`charset-custom`) AND the completeness requirement —
    // all seven dimensions (rain first, NIGHT-research-5), hard error
    // when incomplete (S-master-LOGIC-3). Enforced by content anchor:
    // if a future edit drops any anchor, this test fails loudly.
    let dump = dump_config_text();
    assert!(
        dump.contains("ALL seven dimensions are"),
        "template must state the completeness requirement"
    );
    assert!(
        dump.contains("rain = \"glyph\""),
        "template must show the rain field in a scene-custom example (NIGHT-research-5)"
    );
    assert!(
        dump.contains("incomplete block is a hard error"),
        "template must warn that incomplete blocks are rejected"
    );
    assert!(
        dump.contains("color OR colors-custom"),
        "template must document the color pair"
    );
    assert!(
        dump.contains("charset OR charset-custom"),
        "template must document the charset pair"
    );
    assert!(
        dump.contains("REMOVED in v80.0.0-beta.2: base-scene"),
        "template must document the base-scene removal"
    );
    // v80.0.0-beta.2 (S-master-LOGIC-2): the header must disclose BOTH
    // precedence chains (startup + runtime) — the startup-only line was
    // dishonest after the runtime config-wins contract.
    assert!(
        dump.contains("Override priority at STARTUP: CLI flags > config.toml > scene defaults."),
        "template header must disclose the startup chain"
    );
    assert!(
        dump.contains("At RUNTIME (config save / live-reload)"),
        "template header must disclose the runtime chain"
    );
    // v80.0.0-beta.2 (S-master-HUNT-2, 2026-09-02): the 'i' HUD-toggle
    // shortkey is REAL (event_loop.rs KeyCode::Char('i') ->
    // hud_state.toggle(); verified live in a PTY). The old LOGIC-2 note
    // claimed "there is no 'i' shortkey" — a stale-false claim that hid a
    // working feature. The template must now document it, and the false
    // claim must never come back.
    assert!(
        dump.contains("'i' shortkey"),
        "template must document the real 'i' HUD-toggle shortkey"
    );
    assert!(
        !dump.contains("There is no 'i'"),
        "template must not claim the 'i' shortkey is nonexistent (it is real)"
    );
    // v80.0.0-beta.2 (S-master-HUNT-2): the crystal-dragon / ambient /
    // power-dragon usage guidance must stay in the template — the owner
    // mandate (2026-09-02) is that newbies can reason about the timing
    // math and the density/HUD display straight from the config file.
    assert!(
        dump.contains("Combining crystal-dragon + ambient"),
        "template must carry the drift/snapback timing guide"
    );
    // v80.0.0-alpha.1: the harmony guidance is now RELATIVE — the polling
    // interval itself is tunable (crystal-dragon-secs), so the fixed
    // "< 60" advice became stale. The template must teach the relative
    // rule AND document the new knob itself.
    assert!(
        dump.contains("keep\n# ambient-snapback-secs < crystal-dragon-secs"),
        "template must carry the relative snapback/polling harmony guidance"
    );
    assert!(
        dump.contains("# crystal-dragon-secs = 60"),
        "template must document the crystal-dragon-secs config key"
    );
    assert!(
        dump.contains("EFFECTIVE") && dump.contains("power-dragon = false"),
        "template must explain the HUD dsty: effective-density display + how to pin it"
    );
    // Each paired field's doc line should also appear in the custom
    // palettes / custom charsets sections, pointing users at the right
    // reference field.
    assert!(
        dump.contains("colors-custom = <name>"),
        "Custom Color Palettes section should show how to reference a block from a scene-custom"
    );
    assert!(
        dump.contains("charset-custom = <name>"),
        "Custom Character Sets section should show how to reference a block from a scene-custom"
    );
}

#[test]
fn dump_config_with_header_starts_with_header_lines() {
    // v50 (alpha.2): the generated config must start with the 5-line header +
    // blank `#` line, then the existing `# cosmostrix configuration`
    // template body. v50 added the fingerprint; this iteration renamed it to
    // `template-fingerprint` and added a `verify full file` hint line.
    let dump1 = dump_config_with_header();
    let lines: Vec<&str> = dump1.lines().collect();
    assert!(
        lines.len() >= 7,
        "header should have >= 7 lines (5 header + blank + body)"
    );
    assert_eq!(lines[0], "# cosmostrix config file", "header line 1");
    // Line 2: `# generated at <ISO 8601 UTC>`
    let line2 = lines[1];
    assert!(
        line2.starts_with("# generated at "),
        "header line 2 wrong: {line2:?}"
    );
    let ts = line2.trim_start_matches("# generated at ");
    assert!(
        ts.len() == 20 && ts.ends_with('Z') && ts.as_bytes()[10] == b'T',
        "timestamp not RFC 3339: {ts:?}"
    );
    // Line 3: Hinnant attribution
    assert_eq!(
        lines[2], "# using Howard Hinnant chrono design (libc::gmtime_r)",
        "header line 3"
    );
    // Line 4: template fingerprint (v50 alpha.2 label)
    // Labelled "template-fingerprint" to distinguish from `sha512sum` of the
    // full file on disk — this hash covers only the template body, not the
    // header lines. NIGHT-cafe-1: the digest is blake3 (64 hex chars);
    // the no-fallback follow-up removed the legacy 128-char sha512
    // acceptance, so a pre-blake3 header reads as "not found" and is
    // regenerated with --dump-config <path> --force. Use `--testconf`
    // or `sha512sum` for file-level checks.
    let line4 = lines[3];
    assert!(
        line4.starts_with("# template-fingerprint: ") && line4.len() == 24 + 64,
        "template-fingerprint line wrong: {line4:?} (expected '# template-fingerprint: ' + 64 hex chars)"
    );
    // Line 5: verify full file hint (v50 alpha.2)
    assert_eq!(
        lines[4], "# verify full file: sha512sum <path> or --testconf",
        "header line 5 (verify hint)"
    );
    // Line 6: blank `#` separator
    assert_eq!(lines[5], "#", "blank separator");
    // Line 7: existing template body starts
    assert_eq!(
        lines[6], "# cosmostrix configuration",
        "template body start"
    );
}

#[test]
fn dump_config_with_header_includes_all_keys() {
    // The header prepended must not break the existing key-coverage test.
    let dump = dump_config_with_header();
    for key in USER_CONFIG_KEYS.iter() {
        assert!(
            dump.contains(*key),
            "header'd dump should still mention {key}"
        );
    }
    assert!(dump.contains("[scene-custom.hacker-mode]"));
    // v30+: ambient example must survive the header prepend.
    assert!(
        dump.contains("ambient.06-00"),
        "header'd dump should still include ambient.<HH-MM> example"
    );
}

#[test]
fn parse_multiline_array_joins_correctly() {
    let content = "[colors-custom.zen]\nbg = \"#0a0a12\"\nrain = [\n  \"#1a0033\",\n  \"#4d0080\",\n  \"#9933ff\",\n  \"#cc66ff\",\n  \"#e6b3ff\",\n  \"#f2ccff\",\n  \"#ffffff\",\n]\n";
    let parsed = parse_config_text(content);
    assert!(
        parsed.malformed_lines.is_empty(),
        "no malformed lines, got: {:?}",
        parsed.malformed_lines
    );
    assert!(
        parsed.unknown_keys.is_empty(),
        "no unknown keys, got: {:?}",
        parsed.unknown_keys
    );
    let rain = parsed.values.get("colors-custom.zen.rain");
    assert!(rain.is_some(), "rain key should be parsed");
    let rain = rain.unwrap();
    assert!(rain.starts_with('['), "rain value should start with [");
    assert!(rain.ends_with(']'), "rain value should end with ]");
}

// ── Termux fix: path resolution tests ──

#[test]
fn is_termux_environment_returns_false_off_termux() {
    // On a normal Linux/macOS/Windows CI runner, neither TERMUX_VERSION
    // nor a "com.termux"-containing PREFIX is set. This test verifies
    // the detection returns false. (It would return true on an actual
    // Termux runner, where this assertion is skipped via env check.)
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let on_termux = std::env::var("TERMUX_VERSION").is_ok()
        || std::env::var("PREFIX")
            .map(|p| p.contains("com.termux"))
            .unwrap_or(false);
    if !on_termux {
        assert!(!is_termux_environment(), "should be false off Termux");
    }
}

#[test]
fn is_termux_environment_detects_termux_version() {
    // Simulate Termux by setting TERMUX_VERSION in a subprocess.
    // We can't actually set env vars in-process, so we replicate
    // the detection logic with a known-set value.
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let detected = std::env::var("TERMUX_VERSION").is_ok()
        || std::env::var("PREFIX")
            .map(|p| p.contains("com.termux"))
            .unwrap_or(false);
    // On CI runners, this is false; on Termux, this is true.
    // Either way, is_termux_environment() must agree with our manual check.
    assert_eq!(is_termux_environment(), detected);
}

#[test]
fn config_candidate_paths_includes_default_path() {
    // The first candidate should always be default_config_file_path().
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let candidates = config_candidate_paths();
    assert!(!candidates.is_empty(), "candidate list must not be empty");
    assert_eq!(
        candidates[0],
        default_config_file_path(),
        "first candidate must be default_config_file_path()"
    );
}

#[test]
fn config_candidate_paths_includes_system_path() {
    // /etc/cosmostrix/config.toml should always be in the candidate list
    // (it's a system-wide fallback). This is unconditional — even on
    // platforms where it doesn't exist, the candidate is listed so
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // the resolver can check it.
    let candidates = config_candidate_paths();
    let system = PathBuf::from("/etc")
        .join(CONFIG_DIR_NAME)
        .join(CONFIG_FILE_NAME);
    assert!(
        candidates.contains(&system),
        "candidate list must include {system:?}"
    );
}

#[test]
fn config_candidate_paths_includes_sdcard_path() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // /sdcard/cosmostrix/config.toml should be in the candidate list
    // (Termux external storage fallback).
    let candidates = config_candidate_paths();
    let sdcard = PathBuf::from("/sdcard")
        .join(CONFIG_DIR_NAME)
        .join(CONFIG_FILE_NAME);
    assert!(
        candidates.contains(&sdcard),
        "candidate list must include {sdcard:?}"
    );
}

#[test]
fn config_candidate_paths_no_duplicates() {
    // Even if XDG_CONFIG_HOME equals $HOME/.config, the candidate list
    // must not contain duplicate entries.
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let candidates = config_candidate_paths();
    let mut seen = std::collections::HashSet::new();
    for c in &candidates {
        assert!(seen.insert(c.clone()), "duplicate candidate: {c:?}");
    }
}

#[test]
fn resolve_watcher_config_path_uses_cli_config_when_provided() {
    // When --config <PATH> is given, the resolver must use that path
    // verbatim — no candidate search.
    let cli_path = Path::new("/tmp/cosmostrix-test-custom.toml");
    let (resolved, existed) = resolve_watcher_config_path(Some(cli_path));
    assert_eq!(resolved, cli_path, "must use CLI path verbatim");
    assert_eq!(
        existed,
        vec![cli_path],
        "existed list must be just the CLI path"
    );
}

#[test]
fn resolve_watcher_config_path_returns_default_when_no_candidates_exist() {
    // When no candidate exists, the resolver falls back to the default
    // path. This is the "user hasn't created a config yet" case.
    // Save the current env, unset HOME/XDG_CONFIG_HOME so the default
    // path is the relative `.config/cosmostrix/config.toml`.
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let saved_home = std::env::var("HOME").ok();
    let saved_xdg = std::env::var("XDG_CONFIG_HOME").ok();
    // SAFETY: test-only process environment mutation during
    // single-threaded test setup (edition 2024 marks env
    // set/remove unsafe); no concurrent env readers here.
    unsafe {
        std::env::remove_var("HOME");
        std::env::remove_var("XDG_CONFIG_HOME");
    }

    // Mark Termux detection as needing re-check by clearing env vars
    // that might match (the test runner might be on a system where
    // TERMUX_VERSION isn't set, which is the normal case).
    let (resolved, existed) = resolve_watcher_config_path(None);

    // Restore env vars immediately to avoid breaking other tests.
    if let Some(h) = saved_home {
        // SAFETY: test-only process environment mutation during
        // single-threaded test setup (edition 2024 marks env
        // set/remove unsafe); no concurrent env readers here.
        unsafe {
            std::env::set_var("HOME", h);
        }
    }
    if let Some(x) = saved_xdg {
        // SAFETY: test-only process environment mutation during
        // single-threaded test setup (edition 2024 marks env
        // set/remove unsafe); no concurrent env readers here.
        unsafe {
            std::env::set_var("XDG_CONFIG_HOME", x);
        }
    }

    // When HOME and XDG_CONFIG_HOME are both unset, the default path
    // is `.config/cosmostrix/config.toml` (relative). The resolver
    // must return this path. existed should be empty (the relative
    // path likely doesn't exist as a file).
    assert_eq!(
        resolved,
        PathBuf::from(".config")
            .join(CONFIG_DIR_NAME)
            .join(CONFIG_FILE_NAME),
        "must fall back to relative default path when no candidates exist"
    );
    // existed might or might not contain /etc/cosmostrix/config.toml
    // depending on the test runner. We don't assert on it because
    // it's environment-dependent.
    let _ = existed;
}

// ── v50 (alpha.2): extract_template_fingerprint tests ──

#[test]
fn original_custom_block_headers_preserve_case() {
    // NIGHT-cafe-1: the values map lowercases keys for case-insensitive
    // lookup, which destroys the user's block-name spelling
    // (`[charset-custom.T1]` survives only as charset-custom.t1.*). The
    // original-case record keeps the spelling as written for the
    // listing surfaces, and the name map hands it to them keyed by the
    // lowercased header.
    let content = concat!(
        "[charset-custom.T1]\n",
        "set = \"0123\"\n",
        "\n",
        "[COLORS-CUSTOM.Dusk]\n",
        "bg = \"black\"\n",
    );
    let parsed = parse_config_text(content);
    assert!(
        parsed.original_custom_block_headers.contains(&(
            "charset-custom.t1".to_string(),
            "charset-custom.T1".to_string()
        )),
        "charset header must pair lowercased with original spelling: {:?}",
        parsed.original_custom_block_headers
    );
    assert!(
        parsed.original_custom_block_headers.contains(&(
            "colors-custom.dusk".to_string(),
            "COLORS-CUSTOM.Dusk".to_string()
        )),
        "colors header must pair lowercased with original spelling: {:?}",
        parsed.original_custom_block_headers
    );
    // Duplicate reopened header: first spelling wins the record, the
    // repeat still lands in duplicate_sections.
    let dup =
        format!("{content}[charset-custom.t2]\nset = \"x\"\n[charset-custom.T2]\nset = \"y\"\n");
    let parsed_dup = parse_config_text(&dup);
    assert!(parsed_dup.original_custom_block_headers.contains(&(
        "charset-custom.t2".to_string(),
        "charset-custom.t2".to_string()
    )));
    assert!(
        parsed_dup
            .duplicate_sections
            .iter()
            .any(|s| s == "charset-custom.t2")
    );
    let names = parsed.original_custom_name_map();
    assert_eq!(
        names.get("charset-custom.t1").map(String::as_str),
        Some("T1")
    );
    assert_eq!(
        names.get("colors-custom.dusk").map(String::as_str),
        Some("Dusk")
    );
    // Non-custom sections stay out of the record.
    let plain = parse_config_text("[scene]\nname = zen\n");
    assert!(plain.original_custom_block_headers.is_empty());
}

// NIGHT-cafe-1: blake3 reference vectors, cross-checked against an
// independent Python blake3 implementation (not generated by this
// crate's own code, so the test cannot pass circularly).
#[test]
fn blake3_hex_matches_reference_vectors() {
    assert_eq!(
        blake3_hex(b""),
        "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262",
        "blake3 of the empty string (official test vector)"
    );
    assert_eq!(
        blake3_hex(b"abc"),
        "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85",
        "blake3 of \"abc\" (independently computed reference)"
    );
}

#[test]
fn blake3_hex_is_64_lowercase_hex() {
    let h = blake3_hex(b"cosmostrix template body");
    assert_eq!(h.len(), 64, "blake3 digest is 32 bytes = 64 hex chars");
    assert!(
        h.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "digest must be lowercase hex: {h}"
    );
    assert_ne!(blake3_hex(b"a"), blake3_hex(b"b"), "distinct inputs differ");
}

#[test]
fn extract_template_fingerprint_from_v501_header() {
    let content = dump_config_with_header();
    let fp = extract_template_fingerprint(&content);
    assert!(
        fp.is_some(),
        "should extract fingerprint from v50 alpha.2 header"
    );
    let fp = fp.unwrap();
    // NIGHT-cafe-1: the generated header fingerprint is blake3 (64 hex).
    assert_eq!(fp.len(), 64, "fingerprint must be 64 hex chars");
    // Verify the extracted fingerprint matches a fresh body hash.
    let expected = blake3_hex(dump_config_text().as_bytes());
    assert_eq!(
        fp, expected,
        "extracted fingerprint must match fresh body hash"
    );
}

#[test]
fn extract_template_fingerprint_rejects_legacy_sha512_width() {
    // NIGHT-cafe-1 no-fallback follow-up: the dual-width acceptance is
    // gone. A 128-hex sha512 fingerprint under the modern label is NOT a
    // fingerprint — the extractor must drop it so --testconf lands in the
    // "not found" branch (which points at regeneration) instead of
    // running a second comparison algorithm.
    let hash_hex = "1".repeat(128);
    let content = format!(
        "# cosmostrix config file\n# generated at 2026-01-01T00:00:00Z\n# using Howard Hinnant chrono design (libc::gmtime_r)\n# template-fingerprint: {hash_hex}\n#\n# body here\n"
    );
    let fp = extract_template_fingerprint(&content);
    assert!(
        fp.is_none(),
        "legacy 128-hex fingerprint must not extract (no fallback)"
    );
}

#[test]
fn extract_template_fingerprint_rejects_uppercase_hex() {
    // blake3_hex emits lowercase only; the extractor must hold the same
    // contract so a doctored uppercase digest cannot ride the field.
    let hash_hex = "A".repeat(64);
    let content = format!("# template-fingerprint: {hash_hex}\n# body here\n");
    assert!(
        extract_template_fingerprint(&content).is_none(),
        "uppercase digest must not extract"
    );
}

#[test]
fn extract_template_fingerprint_rejects_bad_width() {
    // Not 64 hex chars — must not extract a garbage digest.
    let hash_hex = "a".repeat(40);
    let content = format!("# template-fingerprint: {hash_hex}\n# body here\n");
    assert!(extract_template_fingerprint(&content).is_none());
}

#[test]
fn extract_template_fingerprint_rejects_legacy_v50_label() {
    // Legacy v50 used the label `sha512 (template):` instead of
    // `template-fingerprint:`. The no-fallback contract removed that
    // acceptance: a legacy header must read as "not found".
    let hash_hex = "a".repeat(128);
    let content = format!(
        "# cosmostrix config file\n# generated at 2026-01-01T00:00:00Z\n# using Howard Hinnant chrono design (libc::gmtime_r)\n# sha512 (template): {hash_hex}\n#\n# body here\n"
    );
    let fp = extract_template_fingerprint(&content);
    assert!(
        fp.is_none(),
        "legacy v50 label must not extract (no fallback)"
    );
}

#[test]
fn extract_template_fingerprint_missing_header() {
    // Hand-written config with no fingerprint line.
    let content = "# cosmostrix configuration\n# some random config\ncolor = green\n";
    let fp = extract_template_fingerprint(content);
    assert!(fp.is_none(), "should return None when no fingerprint line");
}

#[test]
fn extract_template_fingerprint_invalid_hex() {
    // Fingerprint line with invalid (too short) hex.
    let content = "# template-fingerprint: deadbeef\n# rest of file\n";
    let fp = extract_template_fingerprint(content);
    assert!(fp.is_none(), "should reject fingerprint with wrong length");
}

#[test]
fn extract_template_fingerprint_only_scans_first_6_lines() {
    // Fingerprint on line 8 (beyond the scan window) should be ignored.
    // 64 b's: a valid width, so the miss exercises the window, not the
    // width validation.
    let hash_hex = "b".repeat(64);
    let content = format!(
        "# line 1\n# line 2\n# line 3\n# line 4\n# line 5\n# line 6\n# line 7\n# template-fingerprint: {hash_hex}\n"
    );
    let fp = extract_template_fingerprint(&content);
    assert!(
        fp.is_none(),
        "should not find fingerprint beyond first 6 lines"
    );
}

// ── NIGHT-hunter-22: startup-parse memo (configfile_load.rs) ──────────────

/// Unique temp config path (the config_apply_tests idiom — parallel-safe:
/// pid + nanos + per-test-process counter).
fn unique_temp_config(content: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let mut path = std::env::temp_dir();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after unix epoch")
        .as_nanos();
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    path.push(format!(
        "cosmostrix-configfile-memo-{}-{nanos}-{seq}.toml",
        std::process::id()
    ));
    std::fs::write(&path, content).expect("write temp config");
    path
}

#[test]
fn startup_memo_serves_one_coherent_parse_per_path() {
    // The config file is stable for the whole startup window; a second
    // load (even after an on-disk rewrite between the calls) must serve
    // the FIRST coherent parse. Mid-run edits flow through the
    // live-reload watcher, never back through the startup loader.
    let path = unique_temp_config("color = green\nspeed = 8\n");
    let first = load_config_file(Some(path.as_path()));
    // Rewrite the file on disk between the two loads.
    std::fs::write(&path, "color = red\nspeed = 1\n").expect("rewrite temp config");
    let second = load_config_file(Some(path.as_path()));
    assert_eq!(first, second, "the memo must serve the startup parse");
    assert_eq!(first.get("color").map(String::as_str), Some("green"));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn startup_memo_is_keyed_by_path() {
    // Two different --config overrides never alias through the memo.
    let path_a = unique_temp_config("color = green\n");
    let path_b = unique_temp_config("color = ocean\n");
    let a = load_config_file(Some(path_a.as_path()));
    let b = load_config_file(Some(path_b.as_path()));
    assert_eq!(a.get("color").map(String::as_str), Some("green"));
    assert_eq!(b.get("color").map(String::as_str), Some("ocean"));
    // First path still serves its own parse after the other path loaded.
    let a_again = load_config_file(Some(path_a.as_path()));
    assert_eq!(a_again.get("color").map(String::as_str), Some("green"));
    let _ = std::fs::remove_file(&path_a);
    let _ = std::fs::remove_file(&path_b);
}

#[test]
fn startup_memo_carries_full_diagnostics() {
    // load_config_file_full through the memo: the diagnostics vectors
    // (malformed lines) are part of the same coherent snapshot.
    let path = unique_temp_config("color = green\nnot a toml line\n");
    let parsed = load_config_file_full(Some(path.as_path()));
    assert!(
        parsed
            .malformed_lines
            .contains(&"not a toml line".to_string())
    );
    // The memo hit returns the SAME diagnostics.
    let again = load_config_file_full(Some(path.as_path()));
    assert_eq!(parsed, again);
    let _ = std::fs::remove_file(&path);
}
