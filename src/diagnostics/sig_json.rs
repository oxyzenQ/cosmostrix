// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The `sig --print-json` lane (night-independent-9, the zejtron
//! parity pass): the depth matrix's facts as ONE typed JSON line,
//! jq-ready — the estate's universal typed-JSON law (`--print-json`),
//! ported from the zejtron sibling's `matrix_json` verbatim in field
//! order and absence semantics:
//!
//! - absent facts ride JSON `null`, never an empty string (the
//!   night-remake-2 absence law: a contact the layers cannot bind, a
//!   self-hash the host cannot read);
//! - every depth row rides the three-state status word
//!   (pass / unavailable / refused), never a boolean;
//! - `verified` is the "n/6" string, the same token the text verdict
//!   renders;
//! - `payload_tag` carries the anchor's domain-separation tag, the
//!   `b3:` lane's namespacing fact.
//!
//! The hand-written serializer stays the estate's law (the runtime
//! graph gains no crate): the one shared escape helper is the bench
//! JSON lane's `push_json_string` — one implementation, no drift.

use crate::output::println_safe;

use super::sig_report::{SigMatrix, SigVerdict, collect, fail_lane};
use super::signature::ANCHOR_DOMAIN;

/// The one-line JSON matrix (see the module docs for the field law).
#[must_use]
pub(crate) fn matrix_json(matrix: &SigMatrix) -> String {
    use crate::bench::bench_json::push_json_string as write_string;
    let mut out = String::with_capacity(1024);
    out.push_str("{\"identity\":");
    write_string(&mut out, &matrix.identity);
    // The absence law: a fact that could not materialize rides null,
    // never an empty string (the contact seat).
    out.push_str(",\"contact\":");
    if matrix.contact.is_empty() {
        out.push_str("null");
    } else {
        write_string(&mut out, &matrix.contact);
    }
    out.push_str(",\"authors\":");
    write_string(&mut out, &matrix.authors);
    out.push_str(",\"commit\":");
    write_string(&mut out, &matrix.commit);
    out.push_str(",\"build_time\":");
    write_string(&mut out, &matrix.build_time);
    out.push_str(",\"payload_tag\":");
    write_string(&mut out, std::str::from_utf8(ANCHOR_DOMAIN).unwrap_or(""));
    out.push_str(",\"fingerprint\":");
    write_string(&mut out, &format!("{:016x}", matrix.fingerprint));
    out.push_str(",\"anchor\":");
    write_string(&mut out, &matrix.anchor);
    out.push_str(",\"binary_self_hash\":");
    match &matrix.binary_self_hash {
        Some(hash) => write_string(&mut out, hash),
        None => out.push_str("null"),
    }
    out.push_str(",\"depths\":[");
    for (index, row) in matrix.rows.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str("{\"depth\":");
        write_string(&mut out, row.id);
        out.push_str(",\"name\":");
        write_string(&mut out, row.name);
        out.push_str(",\"status\":");
        write_string(&mut out, row.status.word());
        out.push_str(",\"detail\":");
        write_string(&mut out, &row.detail);
        out.push('}');
    }
    out.push_str("],\"verdict\":");
    write_string(
        &mut out,
        match matrix.verdict {
            SigVerdict::Authentic => "AUTHENTIC",
            SigVerdict::Unsigned => "UNSIGNED",
            SigVerdict::Tampered => "TAMPERED",
        },
    );
    out.push_str(",\"verified\":");
    write_string(&mut out, &format!("{}/6", matrix.verified));
    out.push('}');
    out
}

/// Print the JSON line (the `sig --print-json` dispatch calls this,
/// then exits 0 on the authentic path; `fail_lane` owns both
/// non-zero exits — the SAME exit law as the text lane, so a script
/// gating on the exit code never parses the lane first).
pub(crate) fn print_sig_json_report() {
    let matrix = collect();
    println_safe!("{}", matrix_json(&matrix));
    if !matrix.is_authentic() {
        fail_lane(&matrix);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The JSON lane is parseable by shape (no serde in the runtime
    /// graph — the assertions walk the string the way a jq consumer
    /// would): the field order is the zejtron contract, the verdict
    /// token matches the text lane's class, and the depths array
    /// carries every three-state word the rows can render.
    #[test]
    fn json_lane_speaks_the_zejtron_field_contract() {
        let matrix = collect();
        let json = matrix_json(&matrix);
        assert!(json.starts_with("{\"identity\":"), "{json}");
        for field in [
            "\"contact\":",
            "\"authors\":",
            "\"commit\":",
            "\"build_time\":",
            "\"payload_tag\":\"cosmostrix/depth-matrix/v1\"",
            "\"fingerprint\":",
            // The JSON anchor carries the bare hex (the text lane's
            // facts block adds the b3: prefix; the JSON lane stays
            // prefix-free, the zejtron field shape).
            "\"anchor\":\"",
            "\"binary_self_hash\":",
            "\"depths\":[",
            "\"verdict\":",
            "\"verified\":",
        ] {
            assert!(json.contains(field), "missing field {field}:\n{json}");
        }
        // The depths array: six rows, ids in ladder order, each with
        // the three-state status word.
        for depth in [
            "\"depth\":\"D0\"",
            "\"depth\":\"D1\"",
            "\"depth\":\"D2\"",
            "\"depth\":\"D3\"",
            "\"depth\":\"D4\"",
            "\"depth\":\"D5\"",
        ] {
            assert!(json.contains(depth), "missing {depth}:\n{json}");
        }
        assert_eq!(
            json.matches("\"status\":\"pass\"").count()
                + json.matches("\"status\":\"unavailable\"").count()
                + json.matches("\"status\":\"refused\"").count(),
            6,
            "every row carries exactly one status word:\n{json}"
        );
        // The verdict token and the verified count ride the same
        // class the text lane renders.
        let expected_verdict = match matrix.verdict {
            SigVerdict::Authentic => "\"verdict\":\"AUTHENTIC\"",
            SigVerdict::Unsigned => "\"verdict\":\"UNSIGNED\"",
            SigVerdict::Tampered => "\"verdict\":\"TAMPERED\"",
        };
        assert!(json.contains(expected_verdict), "{json}");
        assert!(
            json.contains(&format!("\"verified\":\"{}/6\"", matrix.verified)),
            "{json}"
        );
        // The absence law: contact is either a quoted string or null,
        // never an empty string.
        assert!(
            !json.contains("\"contact\":\"\""),
            "an absent contact rides null, never an empty string:\n{json}"
        );
        assert!(
            !json.contains("\"binary_self_hash\":\"\""),
            "an absent self-hash rides null, never an empty string:\n{json}"
        );
    }

    #[test]
    fn json_lane_is_one_line() {
        // jq-ready means exactly one line, no embedded newline.
        let json = matrix_json(&collect());
        assert!(!json.contains('\n'), "{json}");
        assert!(json.ends_with('}'), "{json}");
    }
}
