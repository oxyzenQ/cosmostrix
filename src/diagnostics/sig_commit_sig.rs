// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The D5 commit-signature policy (night-netrunner-Z1): the runtime
//! half of the GPG commit binding, pure over the build-time stamp so
//! every verdict class is unit-testable without a keyring. Port of
//! the zelynic night-solid-defense-2 lane (the estate's mature
//! reference), adapted to cosmostrix's diagnostics tree and env
//! naming (`COSMOSTRIX_VCS_COMMIT_SIG`).
//!
//! night-independent-9 (the zejtron parity pass): the verdict now
//! speaks the ladder's three-state `DepthStatus` (pass / unavailable
//! / refused) instead of a boolean — every non-verified stamp state
//! is a REFUSAL (the row ran and contradicts the provenance claim,
//! or names the state that cannot bind), never an unavailability,
//! and the sentence bodies ride ASCII hyphens exactly as the zejtron
//! sibling renders them, so a diff between the two tools' D5 rows
//! reads as a domain difference, never a contract drift.
//!
//! The gap this row closes (the supply-chain hole the owner's
//! adversarial review named): D0-D2 prove the ownership claim, D3
//! fingerprints the whole image, D4 seals the engine's pinned replay
//! — but the `commit` line the report carries was a CLAIM, not a
//! bound fact. A binary swapped on the release channel replays its
//! own claims and the ladder had no row that could disagree. D5
//! closes exactly that: build.rs verified the commit the binary was
//! built from against the PINNED maintainer public key (the repo's
//! own tracked copy under `assets/gpg/`, imported into an isolated
//! throwaway keyring — never the building user's), and this row
//! turns that verdict into the ladder's sixth depth. The out-of-band
//! twin: a consumer who verified the maintainer key (keyservers,
//! GitHub, docs/VERIFY_RELEASE.md) verifies the SIGNED TAG the
//! release was cut from, the tag names the commit, and D5 proves the
//! binary really was built from a commit signed by that same key —
//! the chain from key to tag to commit to binary closes with no
//! channel left to MITM silently.
//!
//! The pinned fingerprint is the SAME file build/gpg.rs reads —
//! `include_str!` on both sides, one source of truth, zero drift
//! between the verifier and the reporter.

use super::sig_report::DepthStatus;

/// The maintainer's pinned primary key fingerprint (ed25519,
/// `42A3798A67CAA831A6B3A9269877FF11433117A3`, long id
/// `9877FF11433117A3` — the identity that signs the release
/// archives and tags per docs/VERIFY_RELEASE.md). Single-sourced
/// from `assets/gpg/pinned-maintainer-fpr.txt` (no trailing newline:
/// the include is the value), itself inside the signed asset set
/// (assets/signature.b3sum), so even the pin is tamper-evident.
pub(crate) const PINNED_MAINTAINER_KEY_FPR: &str =
    include_str!("../../assets/gpg/pinned-maintainer-fpr.txt");

/// The stamp's state word (`verified`, `unsigned`, `wrong-key`, ...),
/// split off the `state[:evidence]` shape the build stamps. The depth
/// ladder uses it to tell a MISSING provenance link (`unsigned`) from
/// an active signature anomaly (foreign key, failed check) when it
/// renders the verdict class (night-hit-2, the zelynic
/// night-dragon-fly-4 port).
#[must_use]
pub(crate) fn commit_signature_state(stamp: &str) -> &str {
    match stamp.split_once(':') {
        Some((state, _)) => state,
        None => stamp,
    }
}

/// The D5 verdict: `(status, detail)` for the sig ladder's
/// commit-signature row. Every state of the build-time stamp maps to
/// an honest sentence; only a verified match against the pinned
/// fingerprint passes — unsigned, foreign-key, broken, missing and
/// unknown all REFUSE, naming their shape (the estate's
/// fails-by-name law).
#[must_use]
pub(crate) fn commit_signature_verdict(stamp: &str, commit_sha: &str) -> (DepthStatus, String) {
    let (state, evidence) = match stamp.split_once(':') {
        Some((state, evidence)) => (state, Some(evidence)),
        None => (stamp, None),
    };
    match state {
        "verified" => {
            let fpr = evidence.unwrap_or_default();
            if fpr == PINNED_MAINTAINER_KEY_FPR {
                (
                    DepthStatus::Pass,
                    format!(
                        "commit {commit_sha} carries a GPG signature by the pinned \
                         maintainer key {} (verified against the repo's pinned public \
                         key at build time)",
                        short_fpr(fpr)
                    ),
                )
            } else {
                // A VALIDSIG that is not the pin: the signature is
                // real but the signer is not the maintainer — the
                // MITM shape, named by fingerprint.
                (
                    DepthStatus::Refused,
                    format!(
                        "commit {commit_sha} is signed by {} - NOT the pinned \
                         maintainer key {}",
                        short_fpr(fpr),
                        short_fpr(PINNED_MAINTAINER_KEY_FPR)
                    ),
                )
            }
        }
        "wrong-key" => (
            DepthStatus::Refused,
            format!(
                "commit {commit_sha} carries a valid GPG signature by {} - NOT the \
                 pinned maintainer key {}",
                short_fpr(evidence.unwrap_or("an unknown key")),
                short_fpr(PINNED_MAINTAINER_KEY_FPR)
            ),
        ),
        "no-key" => (
            DepthStatus::Refused,
            format!(
                "commit {commit_sha} carries a signature the pinned maintainer key \
                 does not cover{} - not the maintainer's signature",
                evidence
                    .map(|fpr| format!(" (signed by {fpr})"))
                    .unwrap_or_default()
            ),
        ),
        "bad-signature" => (
            DepthStatus::Refused,
            format!(
                "commit {commit_sha} carries a GPG signature that FAILED the \
                 cryptographic check"
            ),
        ),
        "unsigned" => (
            DepthStatus::Refused,
            format!(
                "commit {commit_sha} carries NO GPG signature - the provenance \
                 chain stops at an unbound commit; bind releases to signed \
                 commits/tags"
            ),
        ),
        "no-vcs" => (
            DepthStatus::Refused,
            "built from a source snapshot without VCS evidence - the commit \
             signature cannot be verified here"
                .to_string(),
        ),
        "unavailable" => (
            DepthStatus::Refused,
            "signature evidence exists but the build machine could not verify \
             (git/gpg unavailable at build time)"
                .to_string(),
        ),
        // "unstamped" and anything a future stamp grammar emits but
        // this binary does not know: fail closed, never a silent
        // pass (the D4 missing-stamp law).
        other => (
            DepthStatus::Refused,
            format!("no commit-signature verdict ({other}) - fail-closed"),
        ),
    }
}

/// The display shape for fingerprints: 16-hex long id when the input
/// carries at least that much, else the input as-is (an honest
/// shorter token beats a truncated lie).
fn short_fpr(fpr: &str) -> String {
    if fpr.len() >= 16 {
        fpr[fpr.len() - 16..].to_string()
    } else {
        fpr.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PINNED: &str = PINNED_MAINTAINER_KEY_FPR;

    #[test]
    fn pinned_fpr_is_the_estate_key() {
        // The pin file's exact value, pinned: the estate master key
        // (docs/VERIFY_RELEASE.md). If this ever changes, the docs,
        // the keyserver import command, and this test must move
        // together — a drifted pin silently breaks the whole D5
        // chain.
        assert_eq!(PINNED, "42A3798A67CAA831A6B3A9269877FF11433117A3");
    }

    #[test]
    fn state_word_splits_off_the_evidence() {
        // night-hit-2: the verdict class reads the state word; the
        // split must survive both stamp shapes and fail closed on the
        // bare form (the build's unstamped default).
        assert_eq!(
            commit_signature_state("verified:AAAA9877FF11433117A3"),
            "verified"
        );
        assert_eq!(commit_signature_state("unsigned"), "unsigned");
        assert_eq!(commit_signature_state("unstamped"), "unstamped");
        assert_eq!(
            commit_signature_state("no-key:FFFF9877FF11433117A3"),
            "no-key"
        );
    }

    #[test]
    fn verified_stamp_with_pinned_key_passes() {
        let (status, detail) = commit_signature_verdict(&format!("verified:{PINNED}"), "089badd");
        assert_eq!(status, DepthStatus::Pass, "{detail}");
        assert!(detail.contains("089badd"), "names the commit: {detail}");
        assert!(
            detail.contains("9877FF11433117A3"),
            "names the key: {detail}"
        );
        assert!(
            detail.contains("verified against the repo's pinned public key"),
            "names the verification lane: {detail}"
        );
    }

    #[test]
    fn verified_stamp_with_foreign_key_fails_by_name() {
        // The MITM shape: a real VALIDSIG by some other key.
        let foreign = "0123456789ABCDEF0123456789ABCDEF01234567";
        let (status, detail) = commit_signature_verdict(&format!("verified:{foreign}"), "deadbee");
        assert_eq!(
            status,
            DepthStatus::Refused,
            "a foreign signer must refuse: {detail}"
        );
        assert!(detail.contains("NOT the pinned maintainer key"), "{detail}");
        assert!(
            detail.contains("9877FF11433117A3"),
            "names the pin: {detail}"
        );
    }

    #[test]
    fn wrong_key_stamp_fails_by_name() {
        let (status, detail) =
            commit_signature_verdict("wrong-key:AAAA9877FF11433117A3", "cafeba1");
        assert_eq!(status, DepthStatus::Refused, "{detail}");
        assert!(detail.contains("NOT the pinned maintainer key"), "{detail}");
    }

    #[test]
    fn no_key_stamp_fails_naming_the_signer() {
        let (status, detail) = commit_signature_verdict("no-key:FFFF9877FF11433117A3", "cafeba1");
        assert_eq!(status, DepthStatus::Refused, "{detail}");
        assert!(detail.contains("does not cover"), "{detail}");
        assert!(
            detail.contains("signed by FFFF9877FF11433117A3"),
            "{detail}"
        );
        let (status, _) = commit_signature_verdict("no-key", "cafeba1");
        assert_eq!(
            status,
            DepthStatus::Refused,
            "evidenceless no-key also refuses"
        );
    }

    #[test]
    fn bad_signature_stamp_fails() {
        let (status, detail) = commit_signature_verdict("bad-signature", "cafeba1");
        assert_eq!(status, DepthStatus::Refused, "{detail}");
        assert!(
            detail.contains("FAILED the cryptographic check"),
            "{detail}"
        );
    }

    #[test]
    fn unsigned_stamp_fails_with_the_binding_directive() {
        // The most common honest state on main: HEAD unsigned (agent
        // pushes, rebases) — the row REFUSES and says what to do.
        let (status, detail) = commit_signature_verdict("unsigned", "6d71e6c");
        assert_eq!(status, DepthStatus::Refused, "{detail}");
        assert!(detail.contains("NO GPG signature"), "{detail}");
        assert!(detail.contains("bind releases to signed"), "{detail}");
    }

    #[test]
    fn no_vcs_and_unavailable_stamps_fail_honestly() {
        let (status, detail) = commit_signature_verdict("no-vcs", "unknown");
        assert_eq!(status, DepthStatus::Refused, "{detail}");
        assert!(detail.contains("without VCS evidence"), "{detail}");
        let (status, detail) = commit_signature_verdict("unavailable", "unknown");
        assert_eq!(status, DepthStatus::Refused, "{detail}");
        assert!(detail.contains("could not verify"), "{detail}");
    }

    #[test]
    fn unstamped_and_unknown_states_fail_closed() {
        // The default when build.rs never stamped (a stale cache, a
        // foreign build path) and any future grammar this binary does
        // not know: never a silent pass.
        for stamp in ["unstamped", "future-state:whatever", ""] {
            let (status, detail) = commit_signature_verdict(stamp, "abc1234");
            assert_eq!(
                status,
                DepthStatus::Refused,
                "stamp {stamp:?} must refuse closed: {detail}"
            );
        }
    }

    #[test]
    fn short_fpr_shapes_fingerprints_honestly() {
        assert_eq!(short_fpr(PINNED), "9877FF11433117A3");
        assert_eq!(short_fpr("short"), "short");
        assert_eq!(short_fpr(""), "");
    }
}
