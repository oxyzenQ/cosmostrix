// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The `sig` command surface — the six-depth signature report
//! (night-signature-advanced-3, extended by night-netrunner-Z1).
//!
//! The owner runs sibling tools across the fleet (zejtron prints the
//! same depth shape), so `cosmostrix sig` renders the same verdict
//! ladder over cosmostrix's own provenance layers:
//!
//!   D0  runtime-identity — the masked manifest materializes, carries
//!       the marker and the identity shape.
//!   D1  embedded-marker — the masked authors layer materializes and
//!       binds to the manifest identity (coherent pair).
//!   D2  anchor-integrity — the embedded blake3 anchor recomputes from
//!       the materialized payload (the cryptographic seal).
//!   D3  binary-self-hash — blake3 over the running executable image.
//!   D4  engine-oracle — the binary renders a pinned synthetic sequence
//!       in-memory and matches the compile-time vector (night-frontier-Z1,
//!       Proof Moat 1c: the capability proof).
//!   D5  commit-signature — the commit the binary claims is GPG-
//!       signed by the pinned maintainer key, verified at build time
//!       against the repo's own pinned public key (night-netrunner-Z1,
//!       the zelynic night-solid-defense-2 lane ported; see
//!       [`sig_commit_sig`]). This is the row that binds the provenance
//!       chain to the release channel: with the maintainer key verified
//!       out-of-band and releases cut from signed tags, D5 closes the
//!       MITM hole where a swapped release-page binary replays its own
//!       claims — the chain runs key to tag to commit to binary with
//!       no silent channel left.
//!
//! # The three-state law (night-independent-9, the zejtron parity pass)
//!
//! A depth verdict is never a boolean. It is one of three states, each
//! with its own word and its own verdict semantics (the zejtron
//! contract, ported verbatim):
//!
//!   - `pass` — the depth verified against this binary.
//!   - `unavailable` — the depth cannot run here, the reason named,
//!     never guessed. An unavailable depth is a named absence, never
//!     tampering evidence: the verdict stays AUTHENTIC with the
//!     unavailable depths named in the verdict line (the honest
//!     partial-authentic arm — a non-Linux host where the self-image
//!     lane cannot run still proves five of six depths).
//!   - `refused` — the depth ran and contradicted the claim (or names
//!     the state that cannot bind, on D5). A refusal fails the ladder:
//!     the verdict names the first refusing depth.
//!
//! # The exit law (night-independent-9, the zejtron parity pass)
//!
//! Only AUTHENTIC exits 0. UNSIGNED and TAMPERED both exit 1 — a
//! runtime failure with the labeled `error: SIGNATURE: ...` line on
//! stderr (the report itself stays on stdout, pipe-clean). Usage
//! errors (an unexpected token after `sig`) stay exit 2 above this
//! module, in the dispatcher. The retired law (tamper exit 2) lived
//! one telling in the argv dispatcher's comment and one in the docs;
//! both moved with this pass.
//!
//! Numbering note: these D0-D5 are the six VERIFICATION depths (the
//! zejtron-parity ladder extended by the capability depth in
//! night-frontier-Z1 and the commit-signature depth in
//! night-netrunner-Z1). The `-V` Depth-matrix line's d0:-d3: tokens are
//! the four STORAGE layers
//! (masked manifest, masked authors, FNV fingerprints, blake3 anchor)
//! — a different axis, established in night-signature-advanced-2 and
//! unchanged. The two numbering systems are documented here so a
//! reader never has to guess which axis a `D2` refers to.
//!
//! The first three depths are the `-V` Depth-matrix line rendered per
//! depth; they reuse `provenance_view()`'s single pass (the invariant
//! documented in `signature.rs` — the report shows exactly the bytes
//! the integrity folds verify). D3, D4 and D5 are exclusive to this
//! command: D3 reads the whole image, D4 runs the engine oracle, and
//! D5 reports the build-time commit-signature stamp — all three stay
//! off the `-V` path.
//!
//! # Honest limits of D3
//!
//! A self-hash cannot embed its own digest (the chicken-and-egg law of
//! hashing), so D3 is a FINGERPRINT, not a self-verifying seal: it is
//! the value to compare against a published release hash (or a
//! previously recorded local hash) to prove the exact image running.
//! `pass` means the image was read in full and hashed; the comparison
//! is the caller's. The docs and the report text below say this
//! plainly — no fake "verified against itself" claim anywhere.
//!
//! # Honest limits of D5
//!
//! D5 reports the BUILD's verdict, stamped by build/gpg.rs when the
//! binary was compiled: it proves the commit the binary was built
//! from carried the maintainer's signature at build time, nothing
//! more. It does not re-verify at runtime (the private key never
//! touched this machine, and a runtime keyring read would widen the
//! attack surface); it does not prove the tag the release was cut
//! from (that is the consumer's out-of-band `git tag -v` step); and
//! on a tree whose HEAD is unsigned it honestly REFUSES — a signed
//! release channel is the owner's discipline, the row's job is to
//! refuse to lie about it.

use std::io::Read;

use super::signature::{CONTACT, identity_core, provenance_view};

/// The D5 commit-signature policy (night-netrunner-Z1): pinned
/// fingerprint and the honest verdict sentence for every stamp state.
use super::sig_commit_sig::{commit_signature_state, commit_signature_verdict};

/// The build-time D5 stamp accessor (see `info::vcs_commit_sig`).
use super::info::vcs_commit_sig;

/// Local alias for the engine-oracle runner (Proof Moat 1c): the
/// bench-owned oracle is the one renderer of the pinned sequence, and
/// the depth matrix consumes its verdict.
use crate::bench::engine_oracle::run_engine_oracle;

/// One depth's verdict on this binary (night-independent-9, the
/// zejtron three-state law): verified, named-absent, or contradicted —
/// never a boolean, because a boolean cannot tell an honest absence
/// from an active contradiction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DepthStatus {
    /// The depth verified against this binary.
    Pass,
    /// The depth cannot run here — named, never guessed.
    Unavailable,
    /// The depth ran and contradicted the claim — the fake-build arm.
    Refused,
}

impl DepthStatus {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Unavailable => "unavailable",
            Self::Refused => "refused",
        }
    }
}

/// The verdict class of the whole matrix (night-hit-2, the zelynic
/// night-dragon-fly-4 shape). The unsigned class splits out of the
/// tamper class: an unsigned commit is a missing provenance link, not
/// a modification — every integrity depth above it verifies. Both
/// non-authentic classes exit 1 (the any-refused-depth contract);
/// only AUTHENTIC exits 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SigVerdict {
    /// Every depth that could run here passed (unavailable depths
    /// named in the verdict line, never counted as refusals).
    Authentic,
    /// The commit-signature depth is the ONE refusal and its stamp
    /// state is `unsigned` — the pristine-no-GPG build's truth.
    Unsigned,
    /// At least one depth contradicted the claim — the fake-build
    /// arm. The verdict names the first contradicting depth.
    Tampered,
}

/// One row of the matrix: the depth id, its name, the status, and the
/// one-line fact or reason the row renders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DepthRow {
    pub id: &'static str,
    pub name: &'static str,
    pub status: DepthStatus,
    pub detail: String,
}

/// The collected matrix — the data every renderer speaks (the text
/// report, the JSON lane, and the exit law cannot disagree).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SigMatrix {
    pub rows: Vec<DepthRow>,
    /// The owner's claim as the manifest materializes it (the yearless
    /// identity core, night-ux-orion-2).
    pub identity: String,
    /// The owner contact the authors layer carries. Empty when the
    /// layers do not bind — an absent fact renders absent, never
    /// guessed (the zejtron night-remake-2 law).
    pub contact: String,
    /// The authors string as the masked layer materializes it.
    pub authors: String,
    /// The embedded manifest fingerprint (the `fp=` value).
    pub fingerprint: u64,
    pub commit: String,
    pub build_time: String,
    /// The runtime-recomputed anchor hex (equals the embedded
    /// `DEPTH_ANCHOR` exactly when the layers verify).
    pub anchor: String,
    /// The D3 self-hash of the running image (`None` when the image
    /// lane is unavailable).
    pub binary_self_hash: Option<String>,
    /// The first refused depth (the Tampered verdict names it in the
    /// line and the error line); `None` on the authentic and unsigned
    /// classes' render paths — the unsigned line carries the count,
    /// not a depth name.
    pub refused: Option<(&'static str, String)>,
    /// The verdict class (night-hit-2): Authentic, Unsigned (the
    /// lone-D5-unsigned shape), or Tampered.
    pub verdict: SigVerdict,
    /// The unavailable depth ids, in row order.
    pub unavailable_ids: Vec<&'static str>,
    /// How many of the six depths verified.
    pub verified: usize,
}

/// Pure verdict classifier (night-hit-2, the zelynic
/// night-dragon-fly-4 port; reworked onto the refused-row shape in
/// night-independent-9): given the rows and the D5 stamp's state word,
/// name the verdict class. UNSIGNED fires only when the
/// commit-signature depth is the ONE refusal and its stamp state is
/// `unsigned` — a missing provenance link, not a modification. Any
/// integrity-depth refusal or signature anomaly (foreign key, failed
/// check, unknown state) stays TAMPERED: tampering-class, not
/// absent-provenance-class. An unavailable row is a named absence,
/// never tampering evidence.
pub(crate) fn verdict_class(rows: &[DepthRow], sig_state: &str) -> SigVerdict {
    let refused_rows: Vec<&DepthRow> = rows
        .iter()
        .filter(|row| row.status == DepthStatus::Refused)
        .collect();
    if refused_rows.is_empty() {
        SigVerdict::Authentic
    } else if refused_rows.len() == 1 && refused_rows[0].id == "D5" && sig_state == "unsigned" {
        SigVerdict::Unsigned
    } else {
        SigVerdict::Tampered
    }
}

/// blake3 over the running executable image, read in chunks (the
/// release artifact is ~10 MB; streaming keeps the allocation flat).
/// `Err` names the failure honestly (unreadable image, mid-read error)
/// and renders the depth UNAVAILABLE instead of guessing — the
/// three-state law (night-independent-9): a depth that cannot run is
/// a named absence, never tampering evidence.
fn binary_self_hash() -> Result<String, String> {
    let path =
        std::env::current_exe().map_err(|e| format!("cannot locate the running image: {e}"))?;
    let mut file =
        std::fs::File::open(&path).map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0usize;
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("read error on {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n;
    }
    if total == 0 {
        return Err("image is empty".to_string());
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest.as_bytes() {
        hex.push_str(&format!("{byte:02x}"));
    }
    Ok(hex)
}

/// Collect the six depths from this running binary. One unmask pass
/// (inside the provenance view) feeds D0, D1, and D2; one image read
/// feeds D3; the in-memory pinned replay feeds D4; the build-time
/// commit-signature stamp feeds D5.
#[must_use]
pub(crate) fn collect() -> SigMatrix {
    let view = provenance_view();

    // D0: the manifest materialized and carries the identity shape.
    // The display carries the identity CORE (night-ux-orion-2): the
    // marker's tail minus the embedded year — the year belongs to the
    // frozen embedded claim, not to the handle the report shows.
    let identity = identity_core(&view.manifest)
        .map(str::to_string)
        .unwrap_or_default();
    let d0 = if identity.is_empty() {
        (
            DepthStatus::Refused,
            "the manifest no longer carries the identity shape - tampered".to_owned(),
        )
    } else {
        (DepthStatus::Pass, identity.clone())
    };

    // D1: the authors layer materialized and binds to the identity.
    // The same shared core extraction the binding law uses: the
    // marker/year shape must survive, or the claim is incoherent.
    let binding_ok =
        identity_core(&view.manifest).is_some_and(|core| view.authors.starts_with(core));
    let d1 = if binding_ok {
        (
            DepthStatus::Pass,
            "the masked authors layer binds to the manifest identity".to_owned(),
        )
    } else {
        (
            DepthStatus::Refused,
            "the authors layer does not bind to the manifest identity - incoherent rebrand"
                .to_owned(),
        )
    };

    // D2: the cryptographic anchor (already recomputed in the same
    // single pass that produced the display bytes). The refusal
    // splits on the fingerprint seam (night-independent-9, the zejtron
    // contract): fingerprints that hold while the anchor does not
    // recompute name the anchor break; a broken fingerprint fold
    // names the deeper tamper.
    let d2 = if view.verified {
        (
            DepthStatus::Pass,
            format!("b3:{} recomputes from the masked payload", view.anchor_hex),
        )
    } else if view.fingerprints_ok {
        (
            DepthStatus::Refused,
            "the masked payload does not recompute the anchor - tampered or fake build".to_owned(),
        )
    } else {
        (
            DepthStatus::Refused,
            "the fingerprint fold disagrees with the compile-time digests - the masked layers are tampered"
                .to_owned(),
        )
    };

    // D3: the running image's own blake3 fingerprint — `pass` or a
    // named `unavailable` (an unreadable image is an absence, not
    // tampering evidence; the three-state law).
    let mut self_hash_value = None;
    let d3 = match binary_self_hash() {
        Ok(hex) => {
            self_hash_value = Some(hex.clone());
            (DepthStatus::Pass, format!("b3:{hex}"))
        }
        Err(reason) => (DepthStatus::Unavailable, reason),
    };

    // D4 (night-frontier-Z1, Proof Moat 1c): the embedded engine
    // oracle. Milliseconds, single-threaded, no terminal I/O: the
    // pinned 16-frame synthetic sequence renders in-memory and folds
    // against the compile-time vector. `Err` carries the recomputed
    // vs pinned divergence for the depth row — a divergence is a
    // contradiction, refused by name (the oracle always runs; it has
    // no unavailability shape).
    let engine = run_engine_oracle();
    let d4 = match &engine {
        Ok(digest) => (
            DepthStatus::Pass,
            format!(
                "b3:{} recomputes in-memory (16-frame pinned replay)",
                crate::bench::frame_digest::hex32(digest)
            ),
        ),
        Err(divergence) => (
            DepthStatus::Refused,
            format!("pinned lane vector mismatch: {divergence}"),
        ),
    };

    // D5 (night-netrunner-Z1): the commit-signature binding. The
    // stamp is the build's own verified verdict over the claimed
    // commit (build/gpg.rs, verified against the pinned public key
    // in an isolated keyring); the policy — pinned fingerprint,
    // honest sentence for every state, fail-closed on the unknown —
    // lives in sig_commit_sig.rs. The state word rides alongside for
    // the verdict class (night-hit-2): `unsigned` names a missing
    // provenance link, everything else an anomaly.
    let commit = super::info::build_commit_short()
        .unwrap_or("unknown")
        .to_owned();
    let commit_stamp = vcs_commit_sig();
    let (d5_status, d5_detail) = commit_signature_verdict(commit_stamp, &commit);
    let commit_sig_state = commit_signature_state(commit_stamp);

    let rows = vec![
        DepthRow {
            id: "D0",
            name: "runtime-identity",
            status: d0.0,
            detail: d0.1,
        },
        DepthRow {
            id: "D1",
            name: "embedded-marker",
            status: d1.0,
            detail: d1.1,
        },
        DepthRow {
            id: "D2",
            name: "anchor-integrity",
            status: d2.0,
            detail: d2.1,
        },
        DepthRow {
            id: "D3",
            name: "binary-self-hash",
            status: d3.0,
            detail: d3.1,
        },
        DepthRow {
            id: "D4",
            name: "engine-oracle",
            status: d4.0,
            detail: d4.1,
        },
        DepthRow {
            id: "D5",
            name: "commit-signature",
            status: d5_status,
            detail: d5_detail,
        },
    ];

    let refused = rows.iter().find_map(|row| match row.status {
        DepthStatus::Refused => Some((row.id, row.detail.clone())),
        _ => None,
    });
    let unavailable_ids: Vec<&'static str> = rows
        .iter()
        .filter(|row| row.status == DepthStatus::Unavailable)
        .map(|row| row.id)
        .collect();
    let verified = rows
        .iter()
        .filter(|row| row.status == DepthStatus::Pass)
        .count();
    // night-hit-2 (the zelynic night-dragon-fly-4 port): the verdict
    // splits the unsigned class out of TAMPERED — an unsigned commit
    // is a missing provenance link, not a modification. The pure
    // classifier is unit-tested (`verdict_class_names_the_unsigned_link`)
    // so the contract does not depend on this build's own stamp.
    let verdict = verdict_class(&rows, commit_sig_state);

    SigMatrix {
        rows,
        identity,
        // An absent fact renders absent (the zejtron night-remake-2
        // law): the contact line rides only when the layers bound.
        contact: if binding_ok {
            CONTACT.to_owned()
        } else {
            String::new()
        },
        authors: view.authors,
        fingerprint: super::signature::manifest_fingerprint(),
        commit,
        build_time: option_env!("COSMOSTRIX_BUILD_TIME")
            .unwrap_or("unknown")
            .to_owned(),
        anchor: view.anchor_hex,
        binary_self_hash: self_hash_value,
        refused,
        verdict,
        unavailable_ids,
        verified,
    }
}

impl SigMatrix {
    /// The verdict line's tail: AUTHENTIC with the verified count
    /// (naming the unavailable depths when a lane cannot run here),
    /// UNSIGNED for the lone-unsigned-D5 shape, or TAMPERED naming
    /// the first contradicting depth.
    #[must_use]
    pub(crate) fn verdict_text(&self) -> String {
        match self.verdict {
            SigVerdict::Authentic => {
                let mut line = format!("SIGNATURE: AUTHENTIC ({}/6 depths verified", self.verified);
                if !self.unavailable_ids.is_empty() {
                    line.push_str(&format!(
                        "; {} unavailable on this host",
                        self.unavailable_ids.join(", ")
                    ));
                }
                line.push(')');
                line
            }
            SigVerdict::Unsigned => {
                format!("SIGNATURE: UNSIGNED ({}/6 depths verified)", self.verified)
            }
            SigVerdict::Tampered => match &self.refused {
                Some((id, reason)) => {
                    let name = self
                        .rows
                        .iter()
                        .find(|row| row.id == *id)
                        .map(|row| row.name)
                        .unwrap_or("unknown");
                    format!("SIGNATURE: TAMPERED ({id} {name} — {reason})")
                }
                None => "SIGNATURE: TAMPERED (no depth named - report the shape)".to_owned(),
            },
        }
    }

    /// True when every depth that could run here verified and none
    /// refused. The sig surface maps this to the exit code: only the
    /// authentic class exits 0 — the unsigned class is still a
    /// refused depth (the any-refused-depth contract), exit 1.
    #[must_use]
    pub(crate) fn is_authentic(&self) -> bool {
        self.verdict == SigVerdict::Authentic
    }
}

/// The non-authentic exit lane (night-independent-9, the zejtron
/// parity pass): flush the report, then the labeled `error:
/// SIGNATURE: ...` line on stderr, then exit 1 — for BOTH the
/// unsigned and the tamper class. The unreachable authentic arm stays
/// a named string, never a panic (the estate's named-error law).
pub(crate) fn fail_lane(matrix: &SigMatrix) -> ! {
    // Flush the report before the hard exit: the verdict IS the
    // error surface, and a swallowed buffer would hide it.
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let error_line = match matrix.verdict {
        SigVerdict::Unsigned => format!(
            "SIGNATURE: UNSIGNED ({}/6 depths verified) - a missing provenance link, \
             not a modification; releases still bind to signed commits/tags",
            matrix.verified
        ),
        SigVerdict::Tampered => match &matrix.refused {
            Some((id, reason)) => format!("SIGNATURE: TAMPERED ({id}: {reason})"),
            None => "SIGNATURE: TAMPERED (no depth named - report the shape)".to_owned(),
        },
        SigVerdict::Authentic => "SIGNATURE: AUTHENTIC reached the error surface".to_owned(),
    };
    crate::output::eprintln_error_labeled(&error_line);
    std::process::exit(1);
}

/// The human report and the JSON lane render this matrix:
/// `sig_render.rs` (the text matrix, the TTY banner law) and
/// `sig_json.rs` (the one-line jq lane). The split is the zejtron
/// render-boundary precedent (night-independent-9): the matrix core
/// and the surfaces that speak it are separate modules under the
/// 800-line no-mercy cap.
#[cfg(test)]
mod tests {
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
    fn verdict_class_names_the_unsigned_link() {
        // night-hit-2: the pure classifier — UNSIGNED is the 5/6
        // missing-provenance-link class, not a tampering verdict.
        let pass = DepthStatus::Pass;
        let refused = DepthStatus::Refused;
        assert_eq!(
            verdict_class(&rows_of([pass; 6]), "verified"),
            SigVerdict::Authentic
        );
        // The owner's case: pristine local build, no GPG, everything
        // else verifies — UNSIGNED (5/6), exit 1, never TAMPERED.
        assert_eq!(
            verdict_class(
                &rows_of([pass, pass, pass, pass, pass, refused]),
                "unsigned"
            ),
            SigVerdict::Unsigned
        );
        // A signature that EXISTS but is wrong stays tampering-class.
        assert_eq!(
            verdict_class(
                &rows_of([pass, pass, pass, pass, pass, refused]),
                "wrong-key"
            ),
            SigVerdict::Tampered
        );
        assert_eq!(
            verdict_class(
                &rows_of([pass, pass, pass, pass, pass, refused]),
                "bad-signature"
            ),
            SigVerdict::Tampered
        );
        // Fail-closed on the unknown: not an `unsigned` link.
        assert_eq!(
            verdict_class(&rows_of([pass, pass, pass, pass, pass, refused]), "no-vcs"),
            SigVerdict::Tampered
        );
        assert_eq!(
            verdict_class(
                &rows_of([pass, pass, pass, pass, pass, refused]),
                "unstamped"
            ),
            SigVerdict::Tampered
        );
        // Two refusals (unsigned + a broken integrity depth) is a
        // tampering verdict — the link class needs 5/6 exactly.
        assert_eq!(
            verdict_class(
                &rows_of([pass, pass, pass, refused, pass, refused]),
                "unsigned"
            ),
            SigVerdict::Tampered
        );
        // And any integrity-depth refusal with a verified stamp.
        assert_eq!(
            verdict_class(
                &rows_of([pass, pass, refused, pass, pass, pass]),
                "verified"
            ),
            SigVerdict::Tampered
        );
    }

    #[test]
    fn self_hash_hashes_the_test_image() {
        // In the test build the "running image" is the test harness
        // binary; the only honest invariant available here is that the
        // hash succeeds and is 64 lowercase hex chars (or renders as
        // an unavailable depth with a named reason on exotic hosts —
        // both are honest outcomes).
        match binary_self_hash() {
            Ok(hex) => {
                assert_eq!(hex.len(), 64);
                assert!(
                    hex.chars()
                        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                );
            }
            Err(e) => assert!(!e.is_empty(), "failure must name a reason"),
        }
    }
}
