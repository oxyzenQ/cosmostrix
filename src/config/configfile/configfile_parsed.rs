// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! `ParsedConfig` — the diagnostic record `parse_config_text` returns.
//!
//! Extracted from `configfile.rs` to keep that file under the 800-LOC
//! hard cap (see `src/RULES_LOC.md`), following the same pattern as
//! `configfile_dump.rs` / `configfile_promote.rs` / `configfile_load.rs`.
//! Re-exported from `configfile.rs` via `pub(crate) use` so every
//! historical `configfile::ParsedConfig` path keeps resolving.

use std::collections::HashMap;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct ParsedConfig {
    pub values: HashMap<String, String>,
    pub unknown_keys: Vec<String>,
    /// Non-empty, non-comment lines that do not match `key = value` syntax.
    ///
    /// Tracked so `--testconf` can report them as errors and `load_config_file`
    /// can warn on stderr. A line lands here when it has no `=` at all, or when
    /// either side of `=` is empty after trimming.
    pub malformed_lines: Vec<String>,
    /// keys auto-promoted from a nested section to root scope:
    /// `(original_nested_key, promoted_root_key)`. A top-level key
    /// written after a `[section]` header parses as nested; when the
    /// un-prefixed form is a known top-level key it is re-homed so
    /// top-level keys and blocks coexist without TOML scope lessons.
    pub promoted_keys: Vec<(String, String)>,
    /// NIGHT-depthtest-2: keys defined more than once in the same
    /// scope (`rain = "glyph"` twice under one `[scene-custom.x]`,
    /// or `fps` twice at root). Real TOML rejects duplicate keys
    /// with a hard parse error; cosmostrix's forgiving parser used
    /// to let the LAST writer silently win with zero signal. The
    /// parser now records every repeat here (the map still keeps
    /// last-wins so the value layer stays unchanged when validation
    /// is bypassed via COSMOSTRIX_SKIP_STARTUP_VALIDATION) and all
    /// three validation surfaces (startup, --testconf, the
    /// live-reload watcher) reject the file. This is the
    /// duplicate-name contract for the charset-custom,
    /// colors-custom and scene-custom namespaces: a duplicate
    /// `[colors-custom.zen]` header AND a duplicate
    /// `colors-custom.zen.rain` key both land in these vectors.
    pub duplicate_keys: Vec<String>,
    /// NIGHT-depthtest-2: `[section]` headers opened more than once
    /// (case-insensitive — the parser lowercases section names, so
    /// `[SCENE-CUSTOM.x]` after `[scene-custom.x]` is a repeat).
    /// Real TOML rejects table redefinition; the parser used to
    /// silently merge the blocks. The merge behavior is kept for
    /// the values map, but the repeat is recorded so the
    /// validation layers reject the file.
    pub duplicate_sections: Vec<String>,
    /// NIGHT-cafe-1 (2026-11-25): custom-block section headers paired
    /// `(lowercased header, header as written)`. The parser lowercases
    /// section names so the values map stays case-insensitive — which
    /// also destroys the user's block-name spelling for the user-named
    /// custom namespaces (`[charset-custom.T1]` survives only as
    /// charset-custom.t1.*). This record lets the listing surfaces
    /// display the name exactly as the config spells it. Built from the
    /// first spelling seen per lowercased header (duplicates land in
    /// `duplicate_sections`), filtered to the custom namespaces, sorted
    /// by the lowercased header for determinism.
    pub original_custom_block_headers: Vec<(String, String)>,
    /// NIGHT-hunt-37: every `[scene-custom.<name>]`,
    /// `[colors-custom.<name>]` and `[charset-custom.<name>]` section
    /// header the parser saw (plus the bare namespace forms),
    /// deduplicated and sorted.
    ///
    /// The values map carries no trace of a header-only block — a
    /// `[charset-custom.zen]` whose fields are all commented out
    /// produces zero keys, so the block is invisible to every
    /// key-level validator. Completeness validation needs this
    /// record to see the block at all (the owner's incomplete-block
    /// mandate: a custom block must be complete, never half-open).
    /// Built by `custom_block_headers_from` from the seen-section
    /// set at the end of the parse; duplicate headers land in
    /// `duplicate_sections` and appear here once.
    pub custom_block_headers: Vec<String>,
    /// disk-level read failure for an EXPLICIT
    /// `--config <path>` (file missing, unreadable, or over the size
    /// cap). `parse_config_text` never sets this — only
    /// `configfile_load::parse_config_at` does, and only when no
    /// fallback applies (the default-path load falls back to
    /// /etc and to empty-defaults by design, so a missing DEFAULT
    /// config stays silent — that is a normal first run). Surfaced
    /// by startup as a hard error: the user named a specific file,
    /// and silently running defaults on a typo'd path is the exact
    /// silent-failure class NIGHT-depthtest-2 hunts.
    pub read_error: Option<String>,
}

impl ParsedConfig {
    /// NIGHT-hunt-37: collect the custom-block section headers from
    /// the parser's seen-section set, sorted for a deterministic
    /// first-reported-block contract in the header-completeness
    /// validator (`testconf::custom_block_headers`).
    #[must_use]
    pub(crate) fn custom_block_headers_from(
        seen: &std::collections::HashSet<String>,
    ) -> Vec<String> {
        let mut headers: Vec<String> = seen
            .iter()
            .filter(|s| is_custom_block_section(s))
            .cloned()
            .collect();
        headers.sort();
        headers
    }

    /// NIGHT-cafe-1: build the original-case custom-block header record
    /// from the parser's lowercased-header -> first-seen-original map.
    /// Keys arrive lowercased, so `is_custom_block_section` filters them
    /// directly; the pair is sorted by the lowercased header so the
    /// record order is deterministic regardless of HashMap iteration.
    #[must_use]
    pub(crate) fn original_custom_block_headers_from(
        seen_originals: &std::collections::HashMap<String, String>,
    ) -> Vec<(String, String)> {
        let mut headers: Vec<(String, String)> = seen_originals
            .iter()
            .filter(|(s, _)| is_custom_block_section(s))
            .map(|(s, o)| (s.clone(), o.clone()))
            .collect();
        headers.sort_by(|a, b| a.0.cmp(&b.0));
        headers
    }

    /// NIGHT-cafe-1: the lowercased custom-block header mapped to the
    /// block NAME exactly as the config spells it. The listing surfaces
    /// look up a collected lowercase key's full header here
    /// (`format!("charset-custom.{key}")`) and display the original
    /// spelling, falling back to the lowercase key when the record has
    /// no match (e.g. a hand-built values map with no parse record).
    ///
    /// The slice is byte-safe: the lowercased header is produced by
    /// `to_ascii_lowercase`, which preserves byte lengths, so the name
    /// part starts at the same offset in the original spelling.
    #[must_use]
    pub(crate) fn original_custom_name_map(&self) -> std::collections::HashMap<String, String> {
        let mut out = std::collections::HashMap::new();
        for (lower_header, original) in &self.original_custom_block_headers {
            for prefix in ["charset-custom.", "colors-custom.", "scene-custom."] {
                if lower_header.starts_with(prefix) {
                    out.insert(lower_header.clone(), original[prefix.len()..].to_string());
                    break;
                }
            }
        }
        out
    }
}

/// NIGHT-hunt-37: true for section names that open a custom block —
/// the three custom namespaces, with or without a trailing `.<name>`
/// (a bare `[colors-custom]` header is a malformed block open: any
/// key under it fails as unknown, and a header-only occurrence needs
/// the completeness validator to see it).
#[must_use]
pub(crate) fn is_custom_block_section(section: &str) -> bool {
    section == "scene-custom"
        || section.starts_with("scene-custom.")
        || section == "colors-custom"
        || section.starts_with("colors-custom.")
        || section == "charset-custom"
        || section.starts_with("charset-custom.")
}
