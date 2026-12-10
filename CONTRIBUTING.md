# Contributing to cosmostrix
<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

> cosmostrix is a professional-grade cinematic Matrix rain renderer built in Rust. Contributions are welcome — especially bug fixes, platform compatibility improvements, and documentation. See [TRADEMARK.md](TRADEMARK.md) §4a for the contribution fork policy. By submitting a PR you accept the [Contributor License Agreement](CLA.md) — the DCO-style `Signed-off-by:` commit line is the acceptance mechanism (Section 3).

## 1. Getting Started

**Prerequisites**: Rust 1.98.1 (pinned in `rust-toolchain.toml` — `rustup` auto-installs it); Git; Linux/macOS recommended (Windows works but some scripts need Git Bash); `shellcheck` + `shfmt` (shell triad of the gatekeeper — install the latest shfmt from [mvdan/sh releases](https://github.com/mvdan/sh/releases); apt lags far behind upstream, and CI installs the latest upstream release at run time, so match it locally)

**Clone + Build**:

```bash
git clone https://github.com/oxyzenQ-systems/cosmostrix.git
cd cosmostrix
cargo build                # debug build
cargo build --release      # optimized release build
```

**Verify your build**:

```bash
cargo test --all --locked      # run full test suite
./scripts/build.sh check-all   # full gatekeeper (fmt + clippy + test + audit)
```

**Fast local test runs (optional, 2026-09-20)**: install
[cargo-nextest](https://nexte.st) once (`cargo install cargo-nextest
--locked`) and every build.sh test invocation automatically upgrades to
it — the runner detects `cargo-nextest` on PATH and prefers it
(`scripts/build.sh`, `NEXTEST_AVAILABLE`), with the plain `cargo test`
path kept as the zero-dependency fallback. nextest schedules tests
better and compiles with the same `[profile.test]` (opt-level 1, see
Cargo.toml). CI runs the suite through nextest in two parallel
count-balanced partitions (ci.yml `test_partitions`); locally the plain
`cargo nextest run --workspace --locked` is the equivalent single-node
form. Doc tests are not executed by nextest — the crate currently has
zero compiled doc tests (every fenced doc block is `text`/`ignore`).

All gatekeeper checks must pass before any commit.

## 2. Coding Conventions

**Rust**: formatting via `cargo fmt --all` (enforced by gatekeeper); linting via `cargo clippy -- -D warnings` (all warnings are errors); source cap 800 LOC per `.rs` file, 500 soft target for new files (see `src/RULES_LOC.md` — split large files using the `#[path = "..."] mod` pattern); no production `unwrap()` (all `.unwrap()` calls must be in `#[cfg(test)]` modules — production code uses `?`, `Option`, or `match Ok/Err`); no `unsafe` without SAFETY comment (every `unsafe` block must document why it's sound).

**Shell scripts**: all `scripts/**/*.sh` must pass the triad `bash -n` + `shellcheck` + `shfmt -d` (default style: tab indent, function braces on own line); every file must have the copyright + SPDX header.

**Python scripts**: all `scripts/**/*.py` must pass `ruff check` + `ruff format --check`.

**File permissions (2026-09-13 owner rule)**: git-tracked files are 644, git-tracked executables (any file with a shebang, plus already-executable tools) and every repository directory are 755. The gatekeeper enforces this (`scripts/gates/check-permissions.sh`, check 14). A umask 002 checkout materializes 664/775 bits, which the guard flags; `./scripts/gate-keepers.sh --fix-all` restores the canonical modes. All repo scripts are optimized for Unix-like systems (Linux, macOS, BSD) — on Windows use WSL or Git Bash (each script header carries the platform note).

**Language (pure English, 2026-09-11 owner rule)**: commit messages, code comments, strings, docs, and diagnostic output are English only. The gatekeeper enforces this (`scripts/gates/language_audit.py`, check 13) — it fails on human-language content (non-Latin letter runs of two or more characters, and Latin-script words with diacritics outside the scientific proper-noun allowlist). Functional categories are kept by design: isolated math/unit letters (µs, π/2, Δx), charset glyph data lines (the themed presets are data, not prose), and the unicode-stress fixture files listed with reasons inside the script. New non-English prose must be translated before commit; new glyph-data contexts get a documented exemption entry in the script, never a silent pass.

**Naming**: the project name is always lowercase `cosmostrix` — never any capitalized or mixed-case form — including at the start of sentences, in headings, and in file paths (lowercase-brand convention, like `iPhone`). This matches the binary name, the Cargo package name, and the repository URL. The gatekeeper enforces this (`scripts/gates/check-name-case.py`, check 18): every tracked file and path is scanned with nothing excluded — `docs/archive/` included; the only uppercase survivors are the `COSMOSTRIX_*`/`COSMOSTRIX-*` identifier family, the `scripts/` banner titles, and the all-caps display banners the binary prints (see `docs/BRANDING.md` section 2). Dragon names are separate proper nouns and keep their capitals: Cosmic Dragon, Chroma Dragon, Crystal Dragon.

## 3. Commit + PR Guidelines

**Commit message format**:

```
type(scope): summary line

Body explaining what + why (not how).
```

Types: `fix`, `feat`, `refactor`, `docs`, `chore`, `perf`, `test`. Examples: `fix(visual): internal independent QA — H1 resize color cache`, `refactor(split-E1): extract sanitize_message_text from main.rs to src/output/message.rs`, `docs(bench): add v50 reference matrix`.

**Commit sign-off (CLA acceptance)**: every commit in a PR carries a
`Signed-off-by: Your Name <you@example.com>` line — `git commit -s`
adds it automatically from your git identity. This DCO-style line is
the acceptance of the [Contributor License Agreement](CLA.md): it
grants the Owner the right to dual-license the project
(AGPL-3.0-only + Commercial, see [COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md))
while you keep full copyright to your Contribution. PRs without a
sign-off can instead post the comment `I have read the CLA and I agree`
on the PR itself.

**Before committing**: (1) Run `./scripts/build.sh check-all` — all checks must pass; (2) Run `cargo fmt --all` if formatting issues; (3) Verify no debug `eprintln!` / `println!` in production code paths (use `push_runtime_warning` for diagnostics during rain — see AB-10).

**Pull request checklist**:

- [ ] All tests pass (`cargo test --all --locked`)
- [ ] Gatekeeper passes (`./scripts/build.sh check-all`)
- [ ] No new `unwrap()` in non-test code
- [ ] No new `unsafe` without SAFETY comment
- [ ] No `eprintln!`/`write_fmt` in rain-active code paths (use buffer)
- [ ] File LOC stays under the 800 hard cap (500 soft target — see `src/RULES_LOC.md`; split with the `#[path = "..."] mod` pattern or an `// LOC_EXEMPT:` marker with justification)
- [ ] SPDX header on new files
- [ ] Every commit carries `Signed-off-by:` — CLA acceptance ([CLA.md](CLA.md))
- [ ] Commit message follows the format above

## 4. Forking Policy

- **Contribution forks** (PRs back to upstream): allowed without permission. Keep the cosmostrix name/logo/branding unchanged. See [TRADEMARK.md §4a](TRADEMARK.md).
- **Non-contribution forks** (rebrand, relaunch, derivative product): require owner discussion first. See [TRADEMARK.md §4b](TRADEMARK.md).

Community interactions in every project space follow the [Code of Conduct](CODE_OF_CONDUCT.md) — the "Boring and Serious" rules. Enforcement reports go to the maintainer privately.

## 5. Architecture Quick Reference

| Subsystem | Module | Purpose |
|-----------|--------|---------|
| Cosmic Dragon | `src/engine/cosmic_dragon_engine/frame.rs`, `src/engine/cosmic_dragon_engine/terminal/`, `src/engine/cosmic_dragon_engine/runtime.rs` | Diff-based rendering engine |
| Chroma Dragon | `src/engine/chroma_dragon_engine/` | OKLab color engine |
| Cloud | `src/engine/cosmic_dragon_engine/cloud/` | Rain simulation + spawn + render |
| Droplet | `src/droplet/mod.rs` | Per-droplet visual effects pipeline |
| Power | `src/central_control_power_dragon/` | Self-healer + power management |
| Ambient | `src/engine/crystal_dragon_engine/ambient*/mod.rs` | Time-of-day scene scheduling |
| Live reload | `src/config/live_config*/mod.rs` | Config file watcher + rebuild |
| Interactive | `src/interactive/` | Event loop + HUD + input + intro |
| Config | `src/config/configfile.rs`, `src/config/*.rs` | Flat-file parser + validation |

Full audit: [`docs/archive/audits/COSMIC_DRAGON_AUDIT.md`](docs/archive/audits/COSMIC_DRAGON_AUDIT.md)

Copyright (c) 2025-2026 rezky_nightky (oxyzenQ). All rights reserved.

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
