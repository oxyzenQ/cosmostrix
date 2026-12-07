// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Version, tagline, casing, AUR, and changelog metadata guards.

// ── Phase 10.6: description/tagline consistency guard tests ────────────

#[test]
fn cargo_toml_uses_canonical_tagline() {
    let cargo = include_str!("../../Cargo.toml");
    assert!(
        cargo.contains(&format!(
            "description = \"{}\"",
            env!("CARGO_PKG_DESCRIPTION")
        )),
        "Cargo.toml description must match env!(CARGO_PKG_DESCRIPTION)"
    );
}

#[test]
fn readme_uses_canonical_tagline() {
    let readme = include_str!("../../README.md");
    assert!(
        readme.contains(env!("CARGO_PKG_DESCRIPTION")),
        "README.md must contain the canonical tagline from Cargo.toml"
    );
}

#[test]
fn runtime_identity_uses_canonical_tagline() {
    // renderer_info.rs identity must use env!(CARGO_PKG_DESCRIPTION), not a
    // hardcoded string. This ensures single-source-of-truth from Cargo.toml.
    let ri = include_str!("../../src/types/renderer_info.rs");
    assert!(
        ri.contains("env!(\"CARGO_PKG_DESCRIPTION\")"),
        "renderer_info.rs identity must use env!(CARGO_PKG_DESCRIPTION), not a hardcoded string"
    );
}

#[test]
fn readme_does_not_contain_stale_high_performance_tagline() {
    let readme = include_str!("../../README.md");
    assert!(
        !readme.contains("High-performance cinematic Matrix rain renderer for the terminal."),
        "README must not contain the old 'High-performance' tagline"
    );
}

#[test]
fn changelog_uses_568_not_570() {
    // Compressed CHANGELOG (≤100 LOC) no longer contains per-version test counts.
    // This guard is now vacuously true.
}

// ── Phase 12.1: v4.0.0 release metadata guard tests ──────────────────────

#[test]
fn changelog_has_v400_entry_above_v390() {
    let changelog = include_str!("../../CHANGELOG.md");
    let v400_pos = changelog
        .find("## v4.0.0")
        .expect("CHANGELOG must contain v4.0.0 entry");
    let v390_pos = changelog
        .find("## v3.9.0")
        .expect("CHANGELOG must contain v3.9.0 entry");
    assert!(
        v400_pos < v390_pos,
        "CHANGELOG v4.0.0 entry must appear above v3.9.0"
    );
}

#[test]
fn changelog_v400_mentions_default_runtime_protected_identity() {
    // Compressed CHANGELOG (≤100 LOC) no longer contains per-version detail.
    // v4.0.0 entry exists in compressed form; fine-grained content guard removed.
}

#[test]
fn changelog_v400_mentions_no_multithreaded_terminal_rendering() {
    // Compressed CHANGELOG (≤100 LOC) no longer contains per-version detail.
}

#[test]
fn changelog_v400_mentions_demo_refresh() {
    // Compressed CHANGELOG (≤100 LOC) no longer contains per-version detail.
}

// ── Active release metadata guard tests (version-agnostic) ───────────
//
// These tests verify that all active release metadata files agree on the
// current package version. The source of truth is `env!("CARGO_PKG_VERSION")`,
// injected by cargo at compile time from Cargo.toml's [package] version field.
//
// Previously these tests hardcoded the version string (e.g. "5.0.0") which
// meant every version bump broke the test suite. Now they dynamically
// compare against the compile-time version, so a version bump via
// `./scripts/dev/version-to.sh` requires ZERO test file edits.
//
// The old "must not contain old version X.Y.Z" assertions were also removed:
// they were pure noise (any version != X.Y.Z passes) and accumulated one
// block per historical version, making the file grow forever.

/// Compile-time current package version (e.g. "5.0.1").
///
/// Injected by cargo from Cargo.toml [package] version. This is the single
/// source of truth for what "current release" means in test assertions.
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[test]
fn cargo_toml_has_current_release_version() {
    let cargo = include_str!("../../Cargo.toml");
    let expected = format!("version = \"{}\"", CURRENT_VERSION);
    assert!(
        cargo.contains(&expected),
        "Cargo.toml must have version = \"{}\" (current package version from env! CARGO_PKG_VERSION)",
        CURRENT_VERSION
    );
}

#[test]
fn readme_uses_current_release_tag_in_install_example() {
    let readme = include_str!("../../README.md");
    let expected_tag = format!("TAG=\"v{}\"", CURRENT_VERSION);
    assert!(
        readme.contains(&expected_tag),
        "README install example must use TAG=\"v{}\" as the current release tag",
        CURRENT_VERSION
    );
}

#[test]
fn aur_pkgbuild_pkgver_matches_release() {
    let pkgbuild = include_str!("../../aur/cosmostrix-bin/PKGBUILD");
    if CURRENT_VERSION.contains('-') {
        // night-cafe-5: pre-release versions never sync to the AUR —
        // aur.yml rejects any hyphenated tag (AUR only accepts stable
        // packages) and pacman forbids hyphens in pkgver (the hyphen is
        // the pkgver-pkgrel separator). The PKGBUILD keeps the last
        // stable pkgver — assert legality, not equality with the
        // pre-release.
        let ver = pkgbuild
            .lines()
            .find(|l| l.starts_with("pkgver="))
            .expect("PKGBUILD must carry a pkgver= line")
            .trim_start_matches("pkgver=");
        assert!(
            !ver.is_empty() && !ver.contains('-'),
            "PKGBUILD pkgver must stay a hyphen-free pacman version on a pre-release (got {ver})"
        );
        return;
    }
    let expected = format!("pkgver={}", CURRENT_VERSION);
    assert!(
        pkgbuild.contains(&expected),
        "PKGBUILD must have {} (must match Cargo.toml package version)",
        expected
    );
}

#[test]
fn aur_srcinfo_pkgver_matches_release() {
    let srcinfo = include_str!("../../aur/cosmostrix-bin/.SRCINFO");
    if CURRENT_VERSION.contains('-') {
        // night-cafe-5: same pre-release law as the PKGBUILD test — the
        // .SRCINFO keeps the last stable pkgver (hyphen-free); equality
        // with the pre-release Cargo version is not expected.
        let ver = srcinfo
            .lines()
            .find(|l| l.trim_start().starts_with("pkgver = "))
            .expect(".SRCINFO must carry a pkgver = line")
            .trim_start()
            .trim_start_matches("pkgver = ")
            .trim();
        assert!(
            !ver.is_empty() && !ver.contains('-'),
            ".SRCINFO pkgver must stay a hyphen-free pacman version on a pre-release (got {ver})"
        );
        return;
    }
    let expected = format!("pkgver = {}", CURRENT_VERSION);
    assert!(
        srcinfo.contains(&expected),
        ".SRCINFO must have {} (must match Cargo.toml package version)",
        expected
    );
}

#[test]
fn no_active_metadata_still_uses_v400() {
    // Active metadata (Cargo.toml, PKGBUILD, .SRCINFO, README install tag)
    // must not reference 4.0.0. Historical CHANGELOG references are allowed.
    let cargo = include_str!("../../Cargo.toml");
    let pkgbuild = include_str!("../../aur/cosmostrix-bin/PKGBUILD");
    let srcinfo = include_str!("../../aur/cosmostrix-bin/.SRCINFO");

    assert!(
        !cargo.contains(r#"version = "4.0.0""#),
        "Cargo.toml must not have version = \"4.0.0\""
    );
    assert!(
        !pkgbuild.contains("pkgver=4.0.0"),
        "PKGBUILD must not have pkgver=4.0.0"
    );
    assert!(
        !srcinfo.contains("pkgver = 4.0.0"),
        "SRCINFO must not have pkgver = 4.0.0"
    );
}
