// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Unified report formatting engine for all cosmostrix diagnostics output.
//!
//! Provides the zelynic output canon (night-dragon-maintenance-1) across
//! --doctor, --perf-stats, --benchmark, and any future diagnostics:
//!
//! - a `━━━ TITLE ━━━` banner in bold brand purple — the heavy-rule
//!   canon; titles ride the zelynic report-title canon since night-T-1
//!   (2026-11-11): program-led lowercase shapes like
//!   "cosmostrix diagnostics report doctor" (BRANDING.md carries the
//!   surviving all-caps family, and the CI lanes grep the new literal)
//! - lean single-column fields: two-space indent, colon-attached key,
//!   values aligned on one padded column per section — zelynic's
//!   `  {:<11} {}` shape, widened per section when its keys run long
//! - `! message` advisory bullets (zelynic's warnings grammar), the
//!   mark painted in bold warning yellow when ANSI is available
//! - a closing usage pointer (night-T-1): every helper output ends
//!   with `Usage: cosmostrix [options] e.g ...` — the one-line way
//!   back to the CLI, painted in the calm grey grammar tier.
//!   night-cafe-3 exemption (owner parity directive, 2026-11-13):
//!   the `--check-update` report does NOT close with the pointer —
//!   the sibling's update check ends on its Source line, and this
//!   surface rides the zelynic shape field-for-field.
//!   night-moonlight-1 exemption (owner bug report, 2026-11-20):
//!   surfaces that close a screen session — `--reset-terminal` after
//!   the 5-layer reset, the interactive-exit performance report and
//!   the benchmark reports printed after the alt-screen restore —
//!   opt out via [`Report::without_usage_note`]: any trailing text
//!   lands as residual dirt on the freshly restored screen, right
//!   above the user's prompt.
//!
//! The render is machine-friendly by construction: piped surfaces lose
//! every escape (the capability ladder returns plain text), and the
//! `  key:` line prefix survives untouched, so text scrapers keep
//! working across the restyle.

use std::io::IsTerminal;

/// The banner's heavy-rule glyph (U+2501, the zelynic canon box
/// drawing weight — three glyphs per side, exactly as the sibling
/// paints its flagship titles).
const BANNER_GLYPH: &str = "\u{2501}";

/// The label-column floor: zelynic's `  {:<11} {}` field shape pads
/// the colon-attached label to 11 columns, then one separating space
/// puts the value 14 columns in. Sections whose longest key+colon
/// exceeds the floor widen to fit — alignment stays exact either way.
const LABEL_WIDTH_FLOOR: usize = 11;

/// night-T-1 (owner directive, 2026-11-11): the usage pointer every
/// helper output closes with — the whole grammar plus one concrete
/// example on one line, so any report names its own way back to the
/// CLI (the zelynic helper-output canon: "each helper output adds
/// usage").
/// NIGHT-dragon-fly-1 (field-audit C4 fix): the example was glued on
/// with a bare "e.g" (no separator, no period) — reworded to proper
/// parenthesized form without changing the canon shape.
pub(crate) const USAGE_NOTE: &str = "Usage: cosmostrix [options] (e.g. cosmostrix -c rainbow -v)";

/// Build the `━━━ TITLE ━━━` banner line (plain text; the renderer
/// wraps it in bold brand purple when the surface supports ANSI).
/// pub(crate) so the update check's report rides the same canon
/// builder — one banner shape, zero drift between surfaces.
pub(crate) fn banner_line(title: &str) -> String {
    format!(
        "{BANNER_GLYPH}{BANNER_GLYPH}{BANNER_GLYPH} {title} {BANNER_GLYPH}{BANNER_GLYPH}{BANNER_GLYPH}"
    )
}

/// Emit the closing usage pointer for helper outputs that are not
/// Report-rendered (the discovery list printers). Same canon as the
/// report tail: one blank line, then the grammar-plus-example line,
/// painted in the calm grey grammar tier when `ansi` is available.
pub(crate) fn print_usage_note(ansi: bool) {
    crate::output::println_safe!();
    if ansi {
        crate::output::println_safe!(
            "{}{USAGE_NOTE}{}",
            crate::output::grey_open(),
            crate::output::reset()
        );
    } else {
        crate::output::println_safe!("{USAGE_NOTE}");
    }
}

/// Build one aligned field line: two-space indent, colon-attached key
/// padded to `width`, then the value. pub(crate) so the update check's
/// report rides the same canon builder (the zelynic `  {:<11} {}`
/// field grammar) instead of hand-aligned literals.
pub(crate) fn field_line(key: &str, value: &str, width: usize) -> String {
    format!("  {:<width$} {}", format!("{key}:"), value)
}

/// Compute a section's label column from its keys: zelynic's 11-column
/// floor, widened to the longest `key:` plus two spaces when a section
/// runs longer keys.
fn section_width(fields: &[Field]) -> usize {
    fields
        .iter()
        .map(|f| f.key.len() + 1 + 2) // "key:" plus two trailing spaces
        .max()
        .unwrap_or(0)
        .max(LABEL_WIDTH_FLOOR)
}

/// A structured report with a title and named sections.
pub(crate) struct Report {
    title: String,
    sections: Vec<Section>,
    /// night-moonlight-1: whether the closing night-T-1 usage pointer
    /// rides at the end of the rendered lines. Defaults to true (the
    /// helper-output canon); screen-session surfaces opt out.
    usage_note: bool,
}

/// A named section within a report, containing key-value fields.
pub(crate) struct Section {
    name: String,
    fields: Vec<Field>,
    /// Optional advisory lines (printed as `  ! message`).
    advice: Vec<String>,
}

/// A single key-value field within a section.
pub(crate) struct Field {
    key: String,
    value: String,
}

impl Report {
    pub(crate) fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            sections: Vec::new(),
            usage_note: true,
        }
    }

    /// Opt out of the closing usage pointer (night-moonlight-1).
    ///
    /// Surfaces that close a screen session — the `--reset-terminal`
    /// 5-layer reset, the interactive-exit performance report and the
    /// benchmark reports printed after the alt-screen restore — must
    /// leave the restored screen completely clean: any trailing text
    /// lands as residual dirt right above the user's prompt. The
    /// night-T-1 pointer stays on the plain stdout helper surfaces
    /// (`--doctor`, `--docs`, the discovery list printers) where it is
    /// wanted content.
    pub(crate) fn without_usage_note(mut self) -> Self {
        self.usage_note = false;
        self
    }

    /// Add a section and return a mutable reference for chaining fields.
    pub(crate) fn section(&mut self, name: &str) -> &mut Section {
        self.sections.push(Section {
            name: name.to_string(),
            fields: Vec::new(),
            advice: Vec::new(),
        });
        self.sections.last_mut().expect("just pushed")
    }

    /// Render the report lines (pure — no I/O, no capability sniffing
    /// when `ansi` is false, so tests pin the exact shape).
    ///
    /// Format:
    /// ```text
    /// ━━━ TITLE ━━━
    ///
    /// SECTION
    ///   key:   value
    ///   key:   value
    ///   ! advice
    ///
    /// SECTION
    ///   key:   value
    /// ```
    // NIGHT-echo-1: pub(crate) so sibling report builders (bench_helpers'
    // backpressure verdict) can assert rendered lines in their tests —
    // print()/emit() stay the only runtime entry points.
    pub(crate) fn render_lines(&self, ansi: bool) -> Vec<String> {
        let mut lines = Vec::new();

        let banner = banner_line(&self.title);
        lines.push(if ansi {
            crate::output::brand_bold(&banner)
        } else {
            banner
        });

        for section in &self.sections {
            lines.push(String::new());

            let header = section.name.clone();
            lines.push(if ansi {
                crate::output::brand_bold(&header)
            } else {
                header
            });

            let width = section_width(&section.fields);
            for field in &section.fields {
                lines.push(field_line(&field.key, &field.value, width));
            }
            for advice in &section.advice {
                let mark = if ansi {
                    crate::output::warn_bold("!")
                } else {
                    "!".to_string()
                };
                lines.push(format!("  {mark} {advice}"));
            }
        }

        // night-T-1: the usage pointer closes every helper output —
        // one blank line, then the grammar-plus-example line in the
        // calm grey grammar tier when ANSI is available. Surfaces that
        // close a screen session opt out (night-moonlight-1): the
        // pointer would land as residual dirt on the restored screen.
        if self.usage_note {
            lines.push(String::new());
            lines.push(if ansi {
                format!(
                    "{}{USAGE_NOTE}{}",
                    crate::output::grey_open(),
                    crate::output::reset()
                )
            } else {
                USAGE_NOTE.to_string()
            });
        }

        lines
    }

    /// Print the report to stdout with the zelynic output canon.
    pub(crate) fn print(&self) {
        self.emit(false);
    }

    /// Print the report to stderr.
    ///
    /// Use this when the report must survive an alt-screen restore (e.g.
    /// `--perf-stats` post-loop output). stdout is captured by the alt
    /// screen buffer and lost when `Terminal::drop()` restores the main
    /// screen; stderr is not. This matches the AB-10 rain-screen
    /// cleanliness pattern used by `final_fps_line` and `lr_trace!`.
    pub(crate) fn eprint(&self) {
        self.emit(true);
    }

    /// Shared emit logic for `print()` (stdout) and `eprint()` (stderr).
    fn emit(&self, to_stderr: bool) {
        // Mirror the canonical gate in `output::detect_color_capability`
        // (night-dragon-fly-2: the report lane previously ignored
        // CLICOLOR_FORCE=1 — a forced pipe kept every safe-lane line
        // colored while this report rendered plain in the same stream).
        // Precedence: NO_COLOR and CLICOLOR=0 always win; CLICOLOR_FORCE
        // or a TTY on the target stream enables ANSI.
        let target_is_tty = if to_stderr {
            std::io::stderr().is_terminal()
        } else {
            std::io::stdout().is_terminal()
        };
        let supports_ansi = std::env::var_os("NO_COLOR").is_none()
            && !matches!(std::env::var("CLICOLOR").ok().as_deref(), Some("0"))
            && (matches!(std::env::var("CLICOLOR_FORCE").ok().as_deref(), Some("1"))
                || target_is_tty);

        let out_fn: fn(&str) = if to_stderr {
            |s: &str| eprintln_safe!("{s}")
        } else {
            |s: &str| println_safe!("{s}")
        };

        for line in self.render_lines(supports_ansi) {
            out_fn(&line);
        }
    }
}

impl Section {
    /// Add a key-value field. Returns `&mut Self` for chaining.
    pub(crate) fn field(&mut self, key: &str, value: &str) -> &mut Self {
        self.fields.push(Field {
            key: key.to_string(),
            value: value.to_string(),
        });
        self
    }

    /// Add an advisory line (printed as `  ! message`).
    pub(crate) fn advice(&mut self, message: &str) -> &mut Self {
        self.advice.push(message.to_string());
        self
    }

    /// Returns true if no advisory lines have been added.
    pub(crate) fn has_advice(&self) -> bool {
        !self.advice.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_uses_the_heavy_rule_canon() {
        // Three glyphs per side, spaces around the title — the exact
        // zelynic flagship shape.
        assert_eq!(
            banner_line("cosmostrix diagnostics report doctor"),
            "\u{2501}\u{2501}\u{2501} cosmostrix diagnostics report doctor \u{2501}\u{2501}\u{2501}"
        );
    }

    #[test]
    fn short_keys_pad_to_the_zelynic_column() {
        // "build:" is 6 chars; the 11-rung label floor plus the
        // separating space puts the value at column 14 — byte-for-byte
        // where zelynic's `  {:<11} {}` puts it.
        assert_eq!(
            field_line("build", "freebsd-amd64", 11),
            "  build:      freebsd-amd64"
        );
    }

    #[test]
    fn long_keys_widen_without_breaking_the_column() {
        // "color_pipeline_detail:" is 22 chars — padded to 24, the
        // separating space keeps two gaps after the pad.
        assert_eq!(
            field_line("color_pipeline_detail", "chroma", 24),
            "  color_pipeline_detail:   chroma"
        );
    }

    #[test]
    fn section_width_floors_at_the_zelynic_rung() {
        let fields = vec![Field {
            key: "lto".to_string(),
            value: "fat".to_string(),
        }];
        assert_eq!(section_width(&fields), 11);
    }

    #[test]
    fn section_width_widens_for_long_keys() {
        let fields = vec![Field {
            key: "color_pipeline_detail".to_string(), // 21 + 3 = 24
            value: "x".to_string(),
        }];
        assert_eq!(section_width(&fields), 24);
    }

    #[test]
    fn without_usage_note_ends_the_report_after_the_last_field() {
        // night-moonlight-1: a screen-session report (interactive exit,
        // benchmark, --reset-terminal) must leave the restored screen
        // completely clean — no closing usage pointer and no trailing
        // blank line after the last field.
        let mut report = Report::new("R").without_usage_note();
        report.section("Build").field("build", "freebsd-amd64");
        let lines = report.render_lines(false);
        assert_eq!(lines.len(), 4); // banner, blank, header, field
        assert!(!lines.iter().any(|l| l.contains("Usage:")));
    }

    #[test]
    fn render_is_tidy_end_to_end() {
        let mut report = Report::new("R");
        {
            let s = report.section("Build");
            s.field("build", "freebsd-amd64");
            s.field("lto", "fat");
            s.advice("check the linker flags");
        }
        let lines = report.render_lines(false);
        assert_eq!(
            lines[0],
            "\u{2501}\u{2501}\u{2501} R \u{2501}\u{2501}\u{2501}"
        );
        assert_eq!(lines[1], "");
        assert_eq!(lines[2], "Build");
        // Both values align on one column (14 chars in).
        assert_eq!(lines[3], "  build:      freebsd-amd64");
        assert_eq!(lines[4], "  lto:        fat");
        // The advisory rides the zelynic warnings grammar.
        assert_eq!(lines[5], "  ! check the linker flags");
        // night-T-1: the usage pointer closes the report.
        assert_eq!(lines[6], "");
        assert_eq!(
            lines[7],
            "Usage: cosmostrix [options] (e.g. cosmostrix -c rainbow -v)"
        );
        assert_eq!(lines.len(), 8);
    }
}
