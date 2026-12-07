# cosmostrix Project Rules
<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

## Source file size

All Rust source files under `src/` must stay **under 800 gross lines** (hard limit, enforced by `scripts/gates/check-rs-loc.sh`). The **soft target for new files is 500 lines**. See `src/RULES_LOC.md` for the full policy (when to split, when NOT to split, generated-code exemption, migration path from the previous 1500-line cap).

**Scope**: `src/**/*.rs`, `build.rs`, `*.toml`, `.cargo/config.toml`, `rust-toolchain.toml`, `*.sh`, `scripts/**/*.sh`, `benchmark/*.sh`, `.github/workflows/*.yml`, `.github/FUNDING.yml`. **Excluded**: `*.md`, `docs/**/*.md`, `*.txt`, assets, images, videos, `Cargo.lock`, `target/`, `.git/`.

## Scripts file size

All shell and Python scripts under `scripts/` (any depth — subdirectories such as `scripts/depth/` included) must stay **at or below 1000 gross lines** (hard limit, enforced by `scripts/gates/check-scripts-loc.sh`, wired into `gate-keepers.sh` as check 17 and `build.sh check-all`). A script that legitimately cannot be split self-declares with a `# LOC_EXEMPT: <one-line justification>` marker comment — tracked migration debt, the same semantics as the Rust `// LOC_EXEMPT:` mechanism (see `src/RULES_LOC.md`). Removing the marker re-enforces the cap on that script; no guard-side list edits are ever needed.

## Module organization

Prefer splitting modules by responsibility over allowing large files. `main.rs` should remain bootstrap and wiring only (target 100–300 LOC long-term). `cli.rs` may be larger if it contains mostly Clap command definitions, but must stay under 800 LOC (hard limit). Module directories (e.g. `src/engine/cosmic_dragon_engine/cloud/`, `src/interactive/`) use `mod.rs` as the public entry point and split implementation into focused submodules (soft target 500 LOC per file). Tests are colocated with their module in dedicated `tests/` subdirectories.

## Validation

Behavior-preserving refactors must pass the full validation suite:

```bash
scripts/gates/check-rs-loc.sh
scripts/gates/check-scripts-loc.sh
scripts/gates/check-headers.sh
cargo fmt --all
cargo test --all --locked
cargo clippy --locked --all-targets --all-features -- -D warnings
./scripts/build.sh check-all
```

## License headers

All core, config, and script files must carry an SPDX license identifier. See `scripts/gates/check-headers.sh` for the enforced format.

## Code quality

- Clippy must pass with `-D warnings` (warnings are errors).
- `cargo fmt` must report no differences.
- All tests must pass on every commit.
- MSRV: Rust 1.98.1 (pinned in `rust-toolchain.toml`).

## Project Name Casing

- The project name is lowercase `cosmostrix` in every context — prose,
  titles, headings, code, CLI output, comments, commit subjects, and
  file paths — the nginx/curl convention (BRANDING section 2,
  NIGHT-dinner-2 owner mandate). No context capitalizes it, including
  the start of a sentence.
- The uppercase survivors are identifiers and display banners, never
  the name as a word: the `COSMOSTRIX_*` environment variables, the
  `<!-- COSMOSTRIX-DISCLAIMER -->` marker and its `COSMOSTRIX-*`
  siblings, the all-caps banner comment titles heading the `scripts/`
  gate files, and the all-caps display titles the binary prints
  (`COSMOSTRIX BENCHMARK`,
  `COSMOSTRIX PERFORMANCE REPORT`) plus the em-dash hero line in
  diagnostics output. night-T-1 (2026-11-11): the diagnostics report
  title rides the zelynic report-title canon instead — program-led
  lowercase, `cosmostrix diagnostics report doctor` — and the CI
  lanes grep that literal.
- Nothing is excluded from the scan: every tracked file and every
  tracked path is checked, hidden trees (`.github/`, `.cargo/`) and
  `docs/archive/` included. Archived historical documents were
  reworded to the lowercase form in the same task; their content is
  otherwise untouched.

### Enforcement

`scripts/gates/check-name-case.py` (gate-keepers section 18) walks
`git ls-files`, classifies every name token case by case, and fails
the build on any casing outside the legal families above, reporting
`file:line:token`. The checker is self-clean by construction: it
builds the all-caps form at runtime, so its own source carries no
literal it would flag.

## Output Glyph Policy (v80.0.0-beta.2)

**Rule (owner directive, 2026-09-02):** everything the binary — or any
script in `scripts/` — prints as diagnostics (warnings, errors, status
lines, banners, bench/test output) uses **ASCII symbols only**. Icon
glyphs are forbidden: some OS/terminal combinations render them as tofu
or garbage. The trigger was a live-reload warning line carrying an
icon-glyph warning-sign prefix in verbose output (owner proof:
`! [live-reload] native watcher silent 852s ...` after the fix).

**Symbol vocabulary** (mirrors `src/output/mod.rs` print helpers and
`scripts/build.sh` log badges):

| Meaning | Symbol | Where |
|---|---|---|
| warning | `!` | `eprintln_warn_labeled` (yellow, bold) |
| error | `error:` | `eprintln_error_labeled` (red, bold) |
| pass / positive | `OK` / `+` | lock banner, bench status column |
| fail / negative | `X` / `-` | lock banner, bench status column |
| shell badges | `[INFO]` `[OK]` `[!]` `[X]` `[>]` | `build.sh` log_* functions |
| banner rules | `──` box-drawing | report headers (allowed, see below) |

**Forbidden classes** (mechanically enforced): U+2300–23FF (misc
technical — clocks, media controls, key caps), U+2600–27BF (misc
symbols + dingbats — warning sign, check/cross marks), U+2B00–2BFF
(stars), U+FE0F (emoji variation selector), U+200D (zero-width joiner),
U+1F000–1FFFF (all astral emoji).

**Allowed non-ASCII** (typographic house style — text-presentation
glyphs; the owner's own proof line keeps its em dash): `— – … • →`
(including prose `old → new` transitions), U+2500–25FF box drawing +
geometric (banner rules, rain art), math operators (`± × ≤ ≥ −`).
The rain charset pools in `src/scene/charset.rs` are ART —
runtime-width-filtered per terminal support, not diagnostics.
`sanitize_message_text` already replaces emoji in user message text
with `?` (bug #11), so user-supplied text never prints icons either.

**Enforcement:** `scripts/gates/check-symbol-only-output.sh` — a hard gate
wired into `gate-keepers.sh` (check #11) and `build.sh check-all`.
Scope: `src/**/*.rs`, `build.rs`, `scripts/**/*.sh|py`, `benchmark/*.sh`,
`.github/workflows/*.yml`, `pgo-runner/src/**/*.rs` (that binary prints
diagnostics too). It is a whole-file scan (comments included — a
comment must never keep
showcasing a stale icon-format output line). Exemptions are file-level,
short, and justified in the script: the check script itself (it embeds
the denylist) and `src/output/message.rs` (sanitizer test INPUT needs a
real emoji as data to verify replacement). Doc-prose styling was out of
scope for this gate until NIGHT-hunt-48 (owner rule 2026-09-14): the
project carries no emoji anywhere, so `scripts/gates/emoji-audit.py` became a
strict repo-wide detector wired into `gate-keepers.sh` as check #15 —
it scans every git-tracked file that decodes as strict UTF-8 (`*.md`,
`*.rs`, `*.sh`, `*.py`, `*.yml`, `*.toml`, extensionless text; binaries
fail the decode and are skipped) with the same forbidden classes above,
and exits 1 on any hit. `--fix` maps icons to `OK`/`X` (the check/cross
marks were reclassified as icons in this same rule) and rewrites only
fail-class characters, so allowed glyphs such as the geometric ART in
doc-comment state diagrams survive a fix pass. Archive and bench-labs
artifacts stay excluded (frozen/generated); the two data exemptions
above carry over unchanged.

History: pre-beta.2 the runtime warning prefix, bench status marks
(check BETTER / cross WORSE), the Chroma Dragon lock-inventory banner,
`build.sh` log badges, and one Python stress-test report all carried
icons — inconsistent with the terminals-first contract. All converted
in v80.0.0-beta.2.

## Test discipline

Tests must verify **behavior**, never **identity**. A tautological assertion (a constant matching itself) provides zero information and breaks the suite on every unrelated change.

**Forbidden** (tautological version assertions — Cargo.toml/PKGBUILD/README always contain their own version):

```rust
assert!(include_str!("../Cargo.toml").contains("version = \"5.0.1\""));
assert!(include_str!("../aur/cosmostrix-bin/PKGBUILD").contains("pkgver=5.0.1"));
assert!(include_str!("../README.md").contains(r#"TAG="v5.0.1""#));
```

**Allowed** (dynamic, via `env!()` — single source of truth):

```rust
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
assert!(include_str!("../Cargo.toml").contains(&format!("version = \"{}\"", CURRENT_VERSION)));
assert!(include_str!("../aur/cosmostrix-bin/PKGBUILD").contains(&format!("pkgver={}", CURRENT_VERSION)));
```

**Forbidden**: test-on-test meta-pattern — tests must not assert that *other test files* contain a particular literal string (e.g. `assert!(p14.contains("3.1.0"))`). Every version bump would force manual edits across multiple test files just to satisfy one meta-test.

**Allowed**: historical CHANGELOG assertions (e.g. `assert!(changelog.contains("## v13.0.0"))`, `assert!(changelog.contains("## v50.0.0-alpha.5"))`) — those entries are immutable historical record and remain valid forever.

**Enforcement**: `scripts/gates/check-version-anti-patterns.sh` (run by `build.sh check-all`) scans `src/**/*.rs` for forbidden patterns and fails the build if detected: `contains("version = \"X.Y.Z\"")`, `contains("pkgver=X.Y.Z")`, `contains(r#"TAG="vX.Y.Z""#)`. If a future test genuinely needs the current package version, use `env!("CARGO_PKG_VERSION")` — never hardcode the literal string.

## Cosmic Dragon Architecture

### Atmosphere Engine (REMOVED 2026-08-05)

Fully eliminated at commit `07b44b5` (Dragon Hunt v2 Phase 6 Tier E item 31). All `src/atmosphere_*.rs` source files, `--atmosphere-mode` / `--atmosphere-regime` CLI options, `atmosphere-mode` / `atmosphere-regime` / `adaptive-custom.*` config keys, and `atmosphere-*` scene-custom presets have been removed. Historical reference: `docs/archive/specs/ATMOSPHERE_ENGINE.md` (design spec), `docs/archive/specs/CINEMATIC_BREATHING.md` (vocabulary spec), `docs/archive/audits/ATMOSPHERE_SUBSYSTEM_ARCHIVAL.md` (full elimination record). Subsystems still sharing the "atmosphere" name but NOT deleted (separate subsystems): `src/engine/chroma_dragon_engine/post/climate/mod.rs` (Chroma Dragon post-FX shader), the autonomous atmospheric evolution pass in `src/engine/cosmic_dragon_engine/cloud/ecosystem.rs` (cloud drift/gust events).

### Live Config Reload + Config Validation

Watches `config.toml` via `notify` crate (background thread). Full Cloud rebuild on change (not delta apply). `--testconf` validates all keys + values strictly. Startup rejects invalid config (exit 2). Live reload rejects invalid config (exit 2, error printed to stderr AFTER terminal restore). Malformed lines (no `=` or empty key/value) -> error. Unknown keys -> error. Invalid values -> error. Duplicate keys or duplicate `[section]` headers -> error (NIGHT-depthtest-2: real TOML rejects both; the forgiving parser records them in `ParsedConfig.duplicate_keys` / `duplicate_sections` and all three surfaces — startup, `--testconf`, watcher — reject in lockstep, while the values map keeps the historical merge/last-wins semantics for the `COSMOSTRIX_SKIP_STARTUP_VALIDATION` bypass). An explicit `--config <path>` that cannot be read (missing, unreadable, oversized) -> hard error with the read reason (NIGHT-depthtest-2: previously a silent empty parse ran pure defaults; the default-path load still falls back to `/etc` + built-in defaults — a missing default config is a normal first run). No silent fallback. No warnings. Errors only. Modules: `src/config/live_config/`, `src/testconf/` (shared validation), `src/config/config_apply/config_apply_diagnostics.rs` (startup parse-error message construction).

### CLI Option Policy

- **Suggestion coverage** (v80.0.0-beta.1 audit + Z-master-1X consistency audit — every CLI/value surface suggests on typos, unified to the `tip: a similar ... exists` format; the legacy `Did you mean` format was fully removed):
  - Long-option typos (`--scne`): clap's built-in `suggestions` feature (jaro similarity) renders `tip: a similar argument exists: '--<flag>'` itself — v100.0.0-nightly.1 (2026-09-04) deleted the `extract_clap_suggestion()` string-parser that used to re-append a second tip line (the duplicate-tip bug the owner reported); clap's own render is the single source, styled white via the `valid` style in `cli::clap_styles()`, with the real usage line + help footer appended by `cli::ux::exit_clap_error` (the custom Levenshtein engine + hand-maintained KNOWN_LONG_FLAGS list were removed in v50.0.0-beta.7 after the `--disable-effects` rename drift bug). Case-variant typos clap's case-sensitive Jaro cannot see (`--LIS`, `--HELPSS`) are rescued by `cli::ux::enrich_unknown_arg_suggestion`: a case-insensitive Jaro pass (`jaro_ci`/`closest_long_flag_ci` in `cli/suggestion.rs`, same > 0.7 threshold, ties to the last candidate mirroring clap's sort-then-pop) injects the match as clap's OWN `SuggestedArg` context before the render — same tip position and style, never a second tip, silent wherever clap is silent.
  - Enum-value typos on clap `value_enum` options (`--intro`, `--msg-fill-style`, `--bench-scene`, ...): clap's built-in `tip: a similar value exists`.
  - Enum-value typos on prevalidator-intercepted options (`--glitch-level`, `--monolith-size`, `--color-bg`): `validate_enum_value()` in `src/validation/mod.rs` appends `tip: a similar value exists: '<value>'` via the shared `format_value_suggestion` + `closest_value_match` (edit distance ≤ 2).
  - Color values (`-c`/`--color`): `closest_color_name()` in `src/cli/mod.rs` (edit distance ≤ 2 over builtin names + aliases).
  - Scene values (`--scene`): `scene_suggestion_tip()` in `src/config/config_apply.rs` (builtin scenes + `[scene-custom.<name>]` blocks).
  - Charset values (`-C`/`--charset`/`--charset-custom`): `charset_from_str()` suggests from `CHARSET_PRESET_NAMES` (custom `[charset-custom.<name>]` names are listed by `--list-charsets` but not suggested — the parser has no config access).
  - Custom palette names (`--colors-custom`, `color =`): `load_custom_palette()` suggests from the defined `[colors-custom.<name>]` blocks.
  - Custom scene names (`--scene-custom`): `unknown_custom_scene_error()` in `src/scene_custom/mod.rs`.
  - Short-option shorthand typos (`-mfss`): `cli/argv_expand.rs` exits with `Did you mean --msg-fill-style?`.
  - Removed flags (`--preset`, `--low-power`, ...): migration-hint table in `src/validation/mod.rs` (REMOVED_FLAGS — a different concern: renamed/removed flags get migration guidance, not typo suggestions).
  - Unknown config.toml keys: `config_hints` suggests known-key patterns.
  - Shared engine: `edit_distance` + `closest_value_match` live in `src/cli/suggestion.rs` (edit distance ≤ 2, case-insensitive, deterministic first-best tie-break) — the same policy everywhere.

- **Quit**: only `q` exits. Esc, Ctrl+C (SIGINT deprecated — only SIGTERM/SIGHUP/SIGQUIT trigger graceful shutdown), Ctrl+Z (in-app suspend removed; OS SIGTSTP still works), Tab/BackTab, and all other unrecognized keys are silently ignored (catch-all `_ => {}` in `handle_keybinding`).
- **Active runtime keybinds** (complete set, see `--help` RUNTIME CONTROLS):
  - `q` Quit · `r` restart from zero (NIGHT-lts-3: same behavior as a fresh launch — RNG re-seeded, birth sequences replayed for the choreographed families) + restart message typewriter · `c`/`C` cycle color scheme fwd/back · `s`/`S` cycle charset preset fwd/back · `p` pause/resume · `x`/`X` cycle scene fwd/back · `Up`/`Down` speed up/down · `[`/`]` density down/up · `i` toggle live HUD
  - **Pause isolation**: while paused or decelerating toward pause (`cloud.is_paused_or_decelerating()`), ONLY `p` (resume) and `q` (quit) respond — every other key is silently ignored, `i` included (`i` is dispatched in the event loop BEFORE `handle_keybinding`, so it is gated by `input::hud_toggle_accepted()` which applies the same predicate). While paused, HUD running metrics freeze (see docs/HUD.md) and mouse click waves are suppressed.
  - Shift is the ONLY accepted modifier (owner policy). Cycle keys `c`/`s`/`x` accept their uppercase form (`C`/`S`/`X` = reverse cycle, produced by Shift or CapsLock); every other key responds only to the bare lowercase press. Ctrl/Alt/Super/Hyper/Meta/Fn combinations are unconditionally rejected by the `is_unmodified_or_shift` allowlist.
  - Kitty-protocol terminals (kitty, Alacritty, WezTerm, ghostty, foot, konsole) report Shift+letter as the BASE lowercase codepoint + SHIFT (`CSI 120;2u` for Shift+X); legacy terminals report the shifted uppercase char. `normalize_shifted_char()` in `src/interactive/input.rs` maps both shapes to the same match arms, so Shift+X/C/S reverse-cycle identically on both terminal families.
- **Screensaver mode**: all the above keys work normally. Only `q` exits.
- **Exhaustive no-op lock** (v80.0.0-beta.1 audit): `test/interactive/tests_v51_shortkey_noop.rs` verifies that every key OUTSIDE the active set is a complete no-op — no redraw, no state change (color scheme, charset, scene, density, speed, pause, raining, async_mode all pinned). Covers the owner's exact scenario (`a` — old-version async-toggle muscle memory), every non-active letter a–z/A–Z, digits, punctuation, the removed density aliases (`-`/`_`/`+`/`=`), and non-active special keys (Tab/BackTab/Enter/Backspace/Delete/Insert/Home/End/PageUp/PageDown/Left/Right/Esc/F-keys). Positive controls assert every ACTIVE key still has its documented effect (only `p` returns true from `handle_keybinding`; the other active keys signal redraw via internal force-draw flags).
- **Removed legacy keybinds** (silently ignored via catch-all, were never in `--help`): `-` `_` `+` `=` (density aliases for `[` / `]`); `Ctrl+Z` (in-app suspend); `h` (HUD position toggle — **completely removed**, no binding exists, silently ignored; HUD always renders flush-left at column 0 per v50.0.0-beta.6; HUD visibility is toggled with `i`, not `h`); `Tab`/`BackTab` explicit no-op arm (now catch-all; historical shading-mode toggle that caused phosphor ghost flood — see `tests.rs::tab_*`). Stale doc references to `a`, `m`, `g`, `b`/`B` as "interactive" keys were purged — these were never active.
- **Removed flags** (each has a migration error in `src/validation/mod.rs` `REMOVED_FLAGS` table): v14.0.0 (`--preset`, `--profile`, `--low-power`, `--list-presets`, `--list-profiles`, `--show-preset`, `--dump-profile`, `--list-colors-detail`, `--defaults`, `--tune-visual`); v15.0.0 (`--completions <shell>`); v17.0.0 (`--mouse`, `--info`/`-i`, `--async`/`-a`, `--brightness`/`--saturation`, `--glitchpct`/`--shortpct`/`--rippct`/`--maxdpc`); v25.0.0 (`--charset-file <path>`); v25.0.0-alpha.3 (`--fullwidth`); v50.0.0-beta.3 (`--uniform`); v50.0.0-beta.7 (`--disable-effects`, NIGHT-hunt-46 — the rename drifted out of the table until the pre-LTS CLI-typo audit re-seated it; `jaro("disable-effects","no-effects") = 0.6944 < 0.7`, so no suggestion fired either).
- **Android/Termux**: accept Press + Repeat key events (skip Release).

### Config Path Whitelist (Security)

**Removed feature (v80.0.0-beta.2)**: the `density-map` per-column spawn-weight config field was retired — a burden function that was rare to use and costly to maintain (CSV parser, `Box::leak` dedup cache, entry cap, testconf validation, generator script, doc surface). Monolith spawn distribution is uniform now; the value-noise density in `living_rain.rs` is untouched (different subsystem). Configs still carrying `scene-custom.<name>.density-map` or a top-level `density-map` get a targeted removal hint from `config_hints`. `scripts/gen-density-presets.py` was deleted.

**Config path whitelist** (enforced by `src/safepath/mod.rs`, `is_safe_path`): the platform-by-platform whitelist and rejection list are documented once in the README Configuration section — cite that section (or the source) instead of re-enumerating the directories here (NIGHT-docs-8 tell-once rule).

### Verbose Output

**Verbose**: startup dumps full config to stderr (no borders, purple brand color). Runtime: changes tracked silently (no eprintln during rain — causes flicker). After exit: final runtime state section always prints (v50.0.0-beta.6) — first line is `exit_time: <YYYY-MM-DD HH:MM:SSZ>` (UTC, ISO 8601) and `duration: <Xm Ys>` showing the total process lifetime. UTC chosen for LTS stability (no DST transitions, no tzdata drift). Changed live-reload fields follow (only if any value changed during the session). Format: `[verbose] field: value (was old_value)`. v80.0.0-beta.2 (S-master-LOGIC-1): the tracked set is COMPLETE — every live-reload-able dimension gets a line when it changed (fps, glitch_level, bold, shading, monolith, color_bg, color_tune joined the pre-v80 set; glitch_level is derived from the live Cloud so ambient applies are reflected). The section closes with the ambient diagnostics summary.

**Install**: GitHub Releases prebuilt tarballs (BLAKE3 checksum-verified), `cargo install cosmostrix --locked`, or from source with `./scripts/build.sh release` (auto-detects CPU — AVX-512 -> pro-linux-amd64-v4-musl, AVX2 -> pro-linux-amd64-v3-musl, baseline -> pro-native-musl, or `cargo pro-native-gnu` on glibc hosts) and copy the binary out of the printed target path to `~/.local/bin`.

### Naming Collision Policy (v50.0.0-beta.6 Option D)

When a custom config block (`[charset-custom.<name>]`, `[colors-custom.<name>]`, `[scene-custom.<name>]`) has the same name as a builtin preset/scene/theme, **custom always wins**. A collision warning is emitted to stderr at startup so the user knows the builtin is being shadowed:

```
! custom charset 'zen' overrides builtin — custom wins (Option D policy)
  builtin: builtin preset (see --list-charsets)
  custom:  1 char(s) from [charset-custom.zen]
  To use the builtin, rename the custom block in config.toml.
```

(The `!` prefix is the v80.0.0-beta.2 symbol-only rule — see Output
Glyph Policy above.)

This policy is consistent across all 3 systems (charset, colors, scene). Previously they had inconsistent behavior: charset was custom-wins, colors was builtin-wins, scene was builtin-wins. Now all three are custom-wins with visible warning. The user can always use the explicit flags (`--colors-custom`, `--scene-custom`, `--charset-custom`) for unambiguous intent.

### Custom Block LTS Bounds (v50.0.0-beta.6 + NIGHT-hunt-37 + NIGHT-hunt-39 + NIGHT-hunt-40)

All 4 user-extensible namespaces (the 3 custom-block systems plus the
ambient scheduler) share ONE entry policy (NIGHT-hunt-39, owner
mandate 2026-09-13, tightened by NIGHT-hunt-40, owner mandate
2026-09-13): **min 1, max 24 entries**. A custom block with
zero field entries is the header-only case — a hard error (the
NIGHT-hunt-37 completeness contract); 24 blocks per namespace is the
ceiling (generous — built-in themes are ~44, built-in scenes are 26,
built-in charsets ~25); ambient schedules hold 1..=24 entries (0 = the
scheduler is simply off). Max **64 char names** (built-in names are
≤22 chars; longer = likely typo). Since NIGHT-hunt-37 (2026-09-13)
every cap in this table is a HARD validation error on every surface —
no silent drops remain (see the per-cap semantics below).

**Unified bounds table:**

| System | Max entries | Max name len | Max content | Rationale |
|--------|-------------|--------------|-------------|-----------|
| colors-custom | 24 blocks (`COLORS_CUSTOM_MAX_BLOCKS`) | 64 (`COLORS_CUSTOM_MAX_NAME_LEN`) | 9 rain stops (`COLORS_CUSTOM_MAX_RAIN_STOPS`) | the OKLab engine resamples every palette to exactly 9 perceptual samples (`COLORS_CUSTOM_PALETTE_STEPS`), so stops beyond 9 are provably discarded input; 24 blocks covers built-in themes (~44) only after considering the name resolution rules (customs win over built-ins on collision) |
| charset-custom | 24 blocks (`CHARSET_CUSTOM_MAX_BLOCKS`) | 64 (`CHARSET_CUSTOM_MAX_NAME_LEN`) | 256 glyphs (`CHARSET_CUSTOM_MAX_LEN`) | Bounded glyph pool; prevents 10K-char paste bloat |
| scene-custom | 24 blocks (`SCENE_CUSTOM_MAX_BLOCKS`) | 64 (`SCENE_CUSTOM_MAX_NAME_LEN`) | 7 fields (completeness) | v80.0.0-beta.2 removed the density-map field (and its 1024-entry cap) entirely; the content bound is now the all-seven-fields completeness contract |
| ambient schedule | 24 entries (`AMBIENT_MAX_ENTRIES`) | — (HH-MM grammar) | 1 scene name per entry | NIGHT-hunt-39 + NIGHT-hunt-40: one phase per hour is already dense; the old contract silently TRUNCATED at 256 in the collector with zero signal — now 25+ is a hard error on every surface (`validate_ambient_entries`), and exactly 24 stays legal |

When a cap is hit, behavior depends on the cap type:

- **Content cap** (rain stops): HARD validation error on every surface since NIGHT-hunt-37 (was: a silent collector truncation with a buffered runtime warning — the owner's 67-stop repro passed every gate). The collector's truncation remains as defense-in-depth for `COSMOSTRIX_SKIP_STARTUP_VALIDATION` bypass runs only, warning via `push_runtime_warning` (drained after Terminal::drop).
- **Block cap** (total blocks per category): HARD validation error on every surface since NIGHT-hunt-37 (was: a silent skip with unspecified survivors — the last silent-skip in the collectors). Validators: `colors_custom::strictness::validate_block_count`, `charset_custom::validate_charset_custom_block_count`, `scene_custom::name_len::validate_scene_custom_block_count`. NIGHT-hunt-39 lowered the shared ceiling from 100 to 64 (the owner's min-1/max-64 entry policy) and added the ambient sibling: `validate_ambient_entries` rejects 65+ schedule entries (the collector's silent 256-truncate is demoted to defense-in-depth for bypass runs). NIGHT-hunt-40 (2026-09-13, owner mandate) tightened the shared ceiling further from 64 to 24 (the owner's min-1/max-24 entry policy): 25+ entries is now the hard error on every surface.
- **Name length cap** (NIGHT-depthtest-3, 2026-09-11): HARD validation error on every surface — `--testconf` exit 2, startup exit 2, live-reload watcher reject. Previously the collector's silent skip made a complete block with a 65+-char name invisible to `--testconf` (PASS) and `--list-*` (never listed), and a `scene = <oversized>` reference died at startup with a misleading "unknown scene". The validators are `scene_custom::validate_scene_custom_name_len` (pre-scan inside `validate_scene_custom_completeness`), `colors_custom::validate_colors_custom_name_len` (pre-scan inside `validate_colors_custom_blocks`), and `charset_custom::validate_charset_custom_name_len`. The list printers additionally append a `hidden:` warning line for collector-dropped names. Exactly 64 chars stays legal (boundary pinned by tests).

NIGHT-hunt-37 (owner mandate, 2026-09-13) also closed the completeness gap: custom blocks must define ALL their required fields — `[colors-custom.<name>]` needs BOTH `bg` and `rain` (the deprecated `stops` alias satisfies the rain slot; `rain` + `stops` together is an overload error), `[charset-custom.<name>]` needs `set`, and a header-only block (every field line commented out or missing) is now visible to validation via the parser's `custom_block_headers` record. Values must not be empty (existing per-key validators). The header-completeness validator is `testconf::custom_block_headers::validate_custom_block_headers`, wired into all three surfaces.

All 4 namespaces are now aligned: same max entries (24), same max name len (64) where names exist, same complete-fields contract, and the same error semantics — every cap hard-errors on every surface. This makes the LTS contract predictable across colors, charset, scene custom blocks and the ambient schedule.

### Config value quoting invariant (bug #19, v80.0.0-beta.1)

A double-quoted value is NEVER an array. `parse_config_text` snapshots
`raw_is_quoted` (value starts AND ends with `"`) BEFORE quote-stripping,
and both array branches (the bug #7 unquoted-`#` rejection and the v25
multi-line array consumer) are gated on `!raw_is_quoted`. Reason: a
charset like `set = "["` (single-bracket glyph) quote-strips to a bare
`[`, which the array consumer used to mistake for an unterminated array —
rejecting the whole line as "array never closed" or silently absorbing
following lines. Owner-found 2026-08-30 while previewing single-glyph
charset candidates.

Consequences, locked by `test/config/configfile_tests/bug19.rs` and the
charset-custom validation tests:

- Any single-width glyph — including `[`, `]`, `#`, `=` — is a legal
  quoted `set` value and is stored verbatim.
- Unquoted `[` values remain array openers (bug #7 semantics unchanged).
- Unquoted values starting with `=` are rejected as the `==` typo class
  (NIGHT-hunt-38-supermassive: `set == "x"` used to silently store
  `= "x"` as the charset). Quote `=`-leading pools: `set = "=x"`.
- No escape sequences exist: a lone `"` glyph is not expressible (the
  quote is the string delimiter); mid-pool quotes are kept.
- Duplicate `[section]` headers are last-wins in the forgiving parser
  (same key overwrite, no error).

### Scene-custom block value validation (v80.0.0-beta.2 S-master-HUNT)

`[scene-custom.<name>]` block field VALUES are validated by
`validate_config_strictly` with the same rules as `--testconf` (field
allowlist, `colors-custom`/`charset-custom` reference existence with a
BUILT-IN-name hint, `fps`/`speed`/`density` ranges, `glitch-level` enum).
Startup (exit 2), the live-reload watcher (reject + exit 2), and
`--testconf` reject in lockstep — an invalid reference like
`colors-custom = "cosmos"` (a built-in color name) is a hard error, never
a silent runtime no-op. The runtime precedence of the block layer is
ownership-gated (config/ambient-selected blocks override CLI locks;
CLI-selected ones keep CLI-shadowed fields locked) — see
`docs/LIVE_RELOAD_BEHAVIOR.md` §16.

### Defining-feature warning routing (v80.0.0-beta.1 hardening)

Warnings that can fire on BOTH sides of the interactive session boundary (charset
wide-char skip notes, custom-vs-builtin name collisions, scene-custom invalid
field notes) route through `output::warn_runtime_or_now`: direct stderr before
the rain session starts, buffered `push_runtime_warning` while the alternate
screen is active (AB-10 — a stderr line must never leak into the rain matrix).
The session gate is `INTERACTIVE_SESSION_ACTIVE`, set once at the top of
`run_interactive`. The runtime warning log also dedups identical messages —
several defining-feature notes re-fire per scene change / config save, and the
post-exit summary must stay readable.

v80.0.0-alpha.1 (S-master-HUNT-3): the SELF-HEAL family (predictive
throttle, sustained pressure, throttle released, power-dragon release)
routes through a separate verbose-only channel — `push_runtime_diag` /
`drain_runtime_diags` — drained post-exit ONLY when the session ran
`--verbose`/`-v`. Those messages report automatic engine behavior with
no user action required; a non-verbose exit stays clean (owner bug:
the predictive-throttle line exposed after every plain run).
Actionable warnings stay on the always-drained channel.

### Dynamic `dsty:` Metric (v50.0.0-beta.6 Option D + v80.0.0-beta.1 banded masterclass)

The `dsty:` HUD metric (row 12) is **dynamic when power-dragon is ON** — it reflects the effective density after the v80.0.0-beta.1 banded throttle. When power-dragon is OFF, `dsty:` is **static** (shows the user's configured density — v80.0.0-beta.1 also gates the pressure FEED itself to 0.0, so the render path matches the display).

**How it works:**

- `dsty:` = `user_density * compute_spawn_scale(pressure, aggressive, user_density)` — the target lands on the banded curve in ABSOLUTE density space
- `compute_spawn_scale()` is a shared function (`central_control_rains/density_throttle.rs`) — the **same function** used by `rain_at()` in the render path. No formula drift.
- `pressure` = the APPLIED pressure (v80.0.0-beta.1: gated to 0.0 when power-dragon is off; raw `power_manager.effective_pressure()` otherwise)
- `aggressive` = `cloud.aggressive_throttle` (set by self-healer on sustained high CPU; released when power-dragon turns off)
- v80.0.0-beta.1 bands: dead zone p <= 0.05, low 0.84-0.70, medium 0.70-0.50, high (rare) 0.50-0.10; aggressive reads the pressure +0.20 deeper (same band edges)

**Behavior table:**

| State | `dsty:` shows | Example |
|-------|--------------|---------|
| power-dragon OFF | user density (static, feed gated) | `dsty: 0.75` |
| power-dragon ON, pressure in dead zone (p <= 0.05) | user density (full) | `dsty: 0.72` |
| power-dragon ON, 50% pressure | medium band | `dsty: 0.57` (0.72-ceiling, band target 0.5667) |
| power-dragon ON, 60% pressure | medium-band floor | `dsty: 0.50` (monolith 0.85's owner-observed regime) |
| power-dragon ON, 100% pressure | high-band floor | `dsty: 0.10` |
| power-dragon ON + aggressive | reads one band deeper | `dsty: 0.40` (p=0.5 reads 0.7) |
| CLI `--density 1.0` + max pressure | CLI is the ceiling, throttle reduces | `dsty: 0.10` |
| cheap scene (density 0.30), medium pressure | untouched (below band edges) | `dsty: 0.30` |

**CLI wins at startup:** the user's configured density (CLI `-d` > config `density` > scene builtin — the startup resolution order) is the **ceiling** — the throttle only ever reduces below it, never above it. At runtime a config `density` edit updates the effective density (and thus the ceiling) live, per the S-master-LOGIC-3 runtime contract. Cheap scenes (density below the band edges) self-harmonize: they stay untouched until the deep bands cross them.

Custom blocks have a **strict field allowlist** — unknown fields are rejected as errors, NOT auto-promoted to root scope. This prevents silent side-effects like `color = green` inside `[charset-custom.quantum]` changing the global color scheme.

**Allowed fields per block type:**

| Block | Allowed fields | Source |
|-------|---------------|--------|
| `[colors-custom.<name>]` | `bg`, `rain`, `stops` (deprecated alias) | `is_valid_colors_custom_field()` |
| `[charset-custom.<name>]` | `set` only | `is_charset_custom_key()` |
| `[scene-custom.<name>]` | `rain`, `color`, `colors-custom`, `charset`, `charset-custom`, `fps`, `speed`, `density`, `glitch-level` (all seven dimensions required — v80.0.0-beta.2: `base-scene`/`bold`/`shading-mode`/`async-mode` removed; NIGHT-research-5: `rain` added) | `SCENE_CUSTOM_FIELDS` |

Any other field inside these blocks surfaces as an `unknown_key` -> `--testconf` reports the error, live-reload rejects the config. The auto-promote path (which previously moved top-level keys like `color`/`intro`/`speed` from inside a custom block to root scope) is **disabled** when `current_section` starts with `charset-custom.`, `colors-custom.`, or `scene-custom.`.

Auto-promote still works for non-custom sections (e.g. `[color.tune]` — a top-level key accidentally nested under it still promotes to root). Only custom blocks are strict.

<!-- COSMOSTRIX-DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — the project ships 80+ .md files and
  perfect sync is a known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`) is the single source of truth.
  Always cross-check against the actual `.rs` files before relying on
  any specific number (test count, LOC, FPS, ms timeout), file path,
  function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->
