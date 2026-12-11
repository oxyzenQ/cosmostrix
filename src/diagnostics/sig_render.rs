// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The `sig` render surface (night-independent-9, the zejtron
//! render-boundary split): the human depth-matrix report. The matrix
//! core — the three-state depths, the verdict classifier, the
//! collector, and the shared non-authentic exit lane (`fail_lane`)
//! — lives in `sig_report.rs`; this module owns the bytes a human
//! reads (the row shape, the facts block, the verdict line, the TTY
//! banner law). The shapes are the zejtron contract: `{:<21}` row
//! labels, `{:<12}` facts labels, the contact line only when the
//! layers bound, the verdict naming its refusing or unavailable
//! depths.

use crate::output::println_safe;

use super::sig_report::{SigMatrix, SigVerdict, collect, fail_lane};

/// The human matrix. Byte-deterministic: fixed row labels, fixed
/// padding, the facts block, and the verdict plus the self-hash note
/// as the closing lines. The row and facts shapes are the zejtron
/// contract (night-independent-9): `{:<21}` row labels, `{:<12}`
/// facts labels, the contact line only when the layers bound, the
/// verdict line naming its refusing or unavailable depths.
#[must_use]
pub(crate) fn matrix_report(matrix: &SigMatrix) -> String {
    let mut out = String::new();
    out.push_str("\u{2501}\u{2501}\u{2501} cosmostrix signature \u{2014} depth matrix \u{2501}\u{2501}\u{2501}\n");
    for row in &matrix.rows {
        out.push_str(&format!("{:<21}", format!("{} {}", row.id, row.name)));
        out.push_str(&format!("{} \u{2014} {}\n", row.status.word(), row.detail));
    }
    out.push('\n');
    out.push_str(&format!("{:<12}{}\n", "identity", matrix.identity));
    // The contact line rides only when the layers bound: an absent
    // fact renders absent, never an empty row.
    if !matrix.contact.is_empty() {
        out.push_str(&format!("{:<12}{}\n", "contact", matrix.contact));
    }
    out.push_str(&format!(
        "{:<12}fp={:016x} (fnv1a64, dual-layer)\n",
        "fingerprint", matrix.fingerprint
    ));
    out.push_str(&format!("{:<12}b3:{}\n", "anchor", matrix.anchor));
    out.push_str(&format!("{:<12}{}\n", "commit", matrix.commit));
    out.push_str(&format!("{:<12}{}\n", "build-time", matrix.build_time));
    out.push('\n');
    out.push_str(&format!("verdict: {}\n", matrix.verdict_text()));
    // night-hit-2: the unsigned class carries its own note — the
    // verdict names the missing link honestly, and the self-hash note
    // below stays the closing line for every verdict.
    if matrix.verdict == SigVerdict::Unsigned {
        out.push_str(
            "note: an unsigned commit is a missing provenance link, not a\n\
             modification \u{2014} every integrity depth above verifies; releases\n\
             still bind to signed commits/tags.\n",
        );
    }
    out.push_str("note: the self-hash is a fingerprint to compare against a\n");
    out.push_str("published release hash; it cannot embed its own digest.\n");
    out
}

/// Print the report (the `sig` dispatch calls this, then exits 0 on
/// the authentic path; `fail_lane` owns both non-zero exits).
///
/// night-signature-advanced-4 (owner directive): the banner line rides
/// the bold brand purple tier — the zelynic report-title canon
/// (`report.rs` paints every `━━━ TITLE ━━━` banner this way). The
/// gate is a real stdout TTY, exactly like `version_report`'s purple
/// header; the capability-aware openers additionally fold in the
/// NO_COLOR/CLICOLOR contract, so piped output keeps every byte plain.
pub(crate) fn print_sig_report() {
    let matrix = collect();
    let text = matrix_report(&matrix);
    // The report builder terminates its last line with a newline, and
    // println adds the final newline itself; printing the body
    // untrimmed would emit a blank line at the very end of the report.
    let text = text.trim_end_matches('\n');
    let is_tty = std::io::IsTerminal::is_terminal(&std::io::stdout());
    match text.split_once('\n') {
        Some((banner, rest)) => {
            if is_tty {
                println_safe!(
                    "{}{banner}{}",
                    crate::output::brand_bold_open(),
                    crate::output::reset()
                );
            } else {
                println_safe!("{banner}");
            }
            println_safe!("{rest}");
        }
        None => println_safe!("{text}"),
    }
    if !matrix.is_authentic() {
        fail_lane(&matrix);
    }
}

#[cfg(test)]
mod tests {
    use super::super::info::vcs_commit_sig;
    use super::super::sig_commit_sig::{PINNED_MAINTAINER_KEY_FPR, commit_signature_state};
    use super::super::sig_report::{DepthRow, DepthStatus, verdict_class};
    use super::*;

    /// A row factory for the pure-classifier tests: six depths, the
    /// statuses the test names.
    fn rows_of(statuses: [DepthStatus; 6]) -> Vec<DepthRow> {
        let names = [
            "runtime-identity",
            "embedded-marker",
            "anchor-integrity",
            "binary-self-hash",
            "engine-oracle",
            "commit-signature",
        ];
        statuses
            .into_iter()
            .enumerate()
            .map(|(i, status)| DepthRow {
                id: match i {
                    0 => "D0",
                    1 => "D1",
                    2 => "D2",
                    3 => "D3",
                    4 => "D4",
                    _ => "D5",
                },
                name: names[i],
                status,
                detail: String::new(),
            })
            .collect()
    }

    #[test]
    fn pristine_build_reports_the_stamped_signature_truth() {
        let matrix = collect();
        let text = matrix_report(&matrix);
        // The ladder's honesty law (night-netrunner-Z1, the zelynic
        // night-solid-defense-2 precedent): the D5 row reports the
        // BUILD's own verified verdict, so a tree on an unsigned HEAD
        // reads refused "carries NO GPG signature" and the UNSIGNED
        // verdict class (night-hit-2: a missing provenance link, not
        // a modification — 5/6 with the unsigned note), a tree on an
        // anomalous stamp (no-vcs, unavailable, unstamped) stays
        // TAMPERED fail-closed, and a tree whose HEAD is signed by
        // the pinned maintainer key reads AUTHENTIC 6/6 — all are
        // the pristine truth for their build, and the report must
        // never claim otherwise.
        let stamp = vcs_commit_sig();
        let sig_verified = stamp
            .strip_prefix("verified:")
            .is_some_and(|fpr| fpr == PINNED_MAINTAINER_KEY_FPR);
        if sig_verified {
            assert_eq!(matrix.verdict, SigVerdict::Authentic, "{text}");
            assert!(
                text.contains("SIGNATURE: AUTHENTIC (6/6 depths verified)"),
                "{text}"
            );
        } else if commit_signature_state(stamp) == "unsigned" {
            assert_eq!(matrix.verdict, SigVerdict::Unsigned, "{text}");
            assert!(
                text.contains("SIGNATURE: UNSIGNED (5/6 depths verified)"),
                "{text}"
            );
            assert!(
                text.contains("missing provenance link, not a"),
                "the unsigned note must name the class:\n{text}"
            );
        } else {
            assert_eq!(matrix.verdict, SigVerdict::Tampered, "{text}");
        }
        let d5 = text
            .lines()
            .find(|line| line.starts_with("D5 commit-signature"))
            .unwrap_or_else(|| panic!("the D5 row must exist:\n{text}"));
        if !sig_verified {
            assert!(
                d5.contains(" refused "),
                "an unstamped-truth build must refuse D5 by name:\n{text}"
            );
        }
        for row in [
            "D0 runtime-identity",
            "D1 embedded-marker",
            "D2 anchor-integrity",
            "D3 binary-self-hash",
            "D4 engine-oracle",
            "D5 commit-signature",
        ] {
            assert!(text.contains(row), "missing depth row {row}:\n{text}");
        }
    }

    #[test]
    fn unavailable_depth_is_an_absence_not_tampering() {
        // night-independent-9 (the zejtron three-state law): a depth
        // that cannot run here is a named absence — the verdict stays
        // AUTHENTIC, the verdict line names the unavailable depth, and
        // the exit lane never fires.
        let unavailable = DepthStatus::Unavailable;
        let pass = DepthStatus::Pass;
        let mut matrix = SigMatrix {
            rows: rows_of([pass, pass, pass, unavailable, pass, pass]),
            identity: "rezky_nightky (oxyzenQ)".to_owned(),
            contact: String::new(),
            authors: String::new(),
            fingerprint: 0,
            commit: "089badd".to_owned(),
            build_time: "unknown".to_owned(),
            anchor: String::new(),
            binary_self_hash: None,
            refused: None,
            verdict: SigVerdict::Authentic,
            unavailable_ids: vec!["D3"],
            verified: 5,
        };
        matrix.verdict = verdict_class(&matrix.rows, "verified");
        assert_eq!(matrix.verdict, SigVerdict::Authentic);
        assert!(matrix.is_authentic());
        assert_eq!(
            matrix.verdict_text(),
            "SIGNATURE: AUTHENTIC (5/6 depths verified; D3 unavailable on this host)"
        );
        // The refused word never appears for an absence.
        assert!(!matrix_report(&matrix).contains("refused"));
    }

    #[test]
    fn tampered_verdict_names_the_refusing_depth() {
        // night-independent-9: the verdict line and the fail lane both
        // name the first contradicting depth — the zejtron shape.
        let pass = DepthStatus::Pass;
        let refused = DepthStatus::Refused;
        let rows = rows_of([pass, pass, refused, pass, pass, pass]);
        let matrix = SigMatrix {
            refused: rows
                .iter()
                .find(|row| row.status == DepthStatus::Refused)
                .map(|row| {
                    (
                        row.id,
                        "the masked payload does not recompute the anchor - tampered or fake build"
                            .to_owned(),
                    )
                }),
            verdict: verdict_class(&rows, "verified"),
            rows,
            identity: String::new(),
            contact: String::new(),
            authors: String::new(),
            fingerprint: 0,
            commit: "deadbee".to_owned(),
            build_time: "unknown".to_owned(),
            anchor: String::new(),
            binary_self_hash: None,
            unavailable_ids: vec![],
            verified: 5,
        };
        assert_eq!(matrix.verdict, SigVerdict::Tampered);
        assert_eq!(
            matrix.verdict_text(),
            "SIGNATURE: TAMPERED (D2 anchor-integrity \u{2014} the masked payload does not recompute the anchor - tampered or fake build)"
        );
    }

    #[test]
    fn report_names_the_owner_identity() {
        let matrix = collect();
        let text = matrix_report(&matrix);
        // The identity block: the yearless identity core (the year
        // stays in the frozen embedded claim, never in the handle the
        // report shows) plus the owner contact line.
        assert!(
            text.contains("identity    rezky_nightky (oxyzenQ)\n"),
            "identity field must render the yearless core:\n{text}"
        );
        assert!(
            !text.contains("identity    rezky_nightky (oxyzenQ) 2026"),
            "identity field must not leak the embedded year:\n{text}"
        );
        assert!(
            text.contains("contact     oxyzenQ@proton.me\n"),
            "contact field must carry the owner address on a bound build:\n{text}"
        );
        assert!(
            text.contains("anchor      b3:"),
            "anchor field present:\n{text}"
        );
    }

    #[test]
    fn report_shape_is_stable() {
        let matrix = collect();
        let text = matrix_report(&matrix);
        assert!(text.starts_with("\u{2501}\u{2501}\u{2501} cosmostrix signature"));
        assert!(text.contains("verdict: SIGNATURE: "));
        assert!(text.contains("note: the self-hash is a fingerprint"));
        assert!(matches!(
            matrix.verdict,
            SigVerdict::Authentic | SigVerdict::Unsigned | SigVerdict::Tampered
        ));
    }
}
