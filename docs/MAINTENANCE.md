# Maintenance Guide
<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

Single reference for maintaining cosmostrix during dormant mode (5-10 year maintenance cycle). Covers build, test, dependency updates, security response, and health-check log.

cosmostrix is built to survive. The owner may go dormant for 5-10 years. When returning, this file is the only document needed to bring the project back to a fully passing CI state. Every command, every check, every response procedure is here.

## 1. Quick Reference

| Task | Command |
|------|---------|
| Build (debug) | `cargo build` |
| Build (release) | `cargo build --release` |
| Build (optimized, host-native) | `cargo pro-native-musl` (static) or `cargo pro-native-gnu` (glibc hosts) |
| Build (PGO nitro) | `./scripts/build.sh pgo` |
| Test (full suite) | `cargo test --all --locked` |
| Test (build-script suite) | `rustc --edition 2024 --test build.rs -o /tmp/cosmostrix-build-script-tests && /tmp/cosmostrix-build-script-tests` |
| Gatekeeper (all checks) | `./scripts/build.sh check-all` |
| Format check | `cargo fmt --all --check` |
| Lint | `cargo clippy -- -D warnings` |
| Security audit | `cargo deny check all` |
| Validate config | `cosmostrix --testconf` |
| Diagnostics | `cosmostrix --doctor` |
| Uninstall | `./scripts/package/uninstall.sh --user` |
| Version bump | `./scripts/dev/version-to.sh vX.Y.Z` |

## 2. Build Environments

**Pinned toolchain**: Rust 1.98.1 (`rust-toolchain.toml`), MSRV 1.98 (`Cargo.toml` `rust-version`), profile: minimal + rustfmt + clippy.

**Upgrading Rust**: one command — `./scripts/dev/bump-rust-to.sh X.Y.Z` (owner-facing entry point; `scripts/dev/rust-version-to.sh` is the implementation). It updates the `rust-toolchain.toml` channel plus its version comments, the `Cargo.toml` and `pgo-runner/Cargo.toml` `rust-version` MSRV pair, and every `.github/workflows/*.yml` `RUST_VERSION` pin, then verifies sync via `scripts/gates/check-rust-version-sync.sh`. It also audits narrative docs (`docs/`, `README.md`, `CONTRIBUTING.md`) and warns about stale version references instead of auto-editing them — release dates and rationale need editorial review, so update those by hand. Afterwards: `rustup install X.Y.Z`, `./scripts/build.sh check-all`, `cargo test --all --locked`, then commit.

**Dependencies**: `Cargo.lock` committed (reproducible builds), 12 unique runtime direct deps (9 cross-platform + `signal-hook`/`libc` on unix, `ctrlc` on windows; plus `proptest` and `loom` as the dev-dependencies) / 124 packages in the lock, `deny.toml` + CI `cargo deny check all` weekly (the estate-wide Sunday lane). To update: `cargo update` -> `cargo deny check advisories` -> `cargo test --all --locked` -> `./scripts/build.sh check-all`. Commit `Cargo.lock` only if all checks pass.

## 3. CI/CD Pipeline

The complete workflow table — every workflow, its trigger, and its
purpose — has a single home:
[workflow/ABOUT_CI.md](workflow/ABOUT_CI.md) (docs/DOC_AUDIT.md
rule 1, tell once: a second telling of that table lived here and had
already drifted behind the estate — path-filtered trigger
descriptions the 2026-10-27 unfiltered law retired, and four of the
fifteen workflows missing). The dormant-mode shape in one line:
every push burns the full battery (strict build + test + clippy +
fmt + deny + MSRV, the gate-keepers, Miri, CodeQL, Kani, Loom, fuzz,
supermassive, supermassive-kernel, soak), the scheduled back-stop
lanes share the estate-wide Sunday 10:00 WIB slot, the daily lane
janitor (lane-janitor.yml, same 10:00 WIB clock hour every day —
verdict-less hygiene, night-independent-8) closes any unmerged
dependency-lane pull request past its one-day TTL and sweeps the
lane branches no open pull request claims, and the publish
channels (release.yml, crates-io.yml) fire on tags and
release events only.

**Bot lane staging rule (night-zen-1 hotfix)**: the commit job stages an explicit path list derived from the manifest walk, never a glob, and the download-artifact staging directory lives under `runner.temp`, outside the work tree (`.auto-update/` is gitignored as a second wall). The allowed set is the workspace lockfile walk plus exactly the AXP1-ZnQ (Architect's eXecution Protocol 1) address-refresh manifest (night-learning-into-darkness-1): the catalog files the Sunday refresh rewrote ride the same exact-path law, and the one weekly commit carries dependencies AND addresses. Incident class write-up: [KNOWN_ISSUES.md](../KNOWN_ISSUES.md).

## 4. Security Advisory Response

If `cargo deny check advisories` or GitHub Dependabot reports a vulnerability:

1. **Assess severity**: direct dep or transitive? Does the vulnerable code path execute?
2. **Update the dependency**: `cargo update -p <crate-name>` -> `cargo deny check advisories` -> `cargo test --all --locked` -> `./scripts/build.sh check-all`.
3. **Commit**: `security: update <crate> for CVE-XXXX-XXXXX`.
4. **Tag release** if user-facing: `./scripts/dev/version-to.sh vX.Y.Z`.

### Symlink Handling

`--config <path>` enforces a directory whitelist via `validate_config_path()` (see `src/safepath/mod.rs`). Symlinks pointing outside the whitelist are rejected at the validation layer. The configfile parser reads the target strictly as TOML text — no `eval`, `include`, or recursive resolution; no env vars, secrets, or shell expansion. A symlink swap can at most feed different TOML content, which `--testconf` catches. The watcher (`src/config/live_config_poll/`) re-validates on every reload. **Future hardening** (not required for v50 stable): switch to `fstatat` with `AT_SYMLINK_NOFOLLOW` and reject any path crossing a symlink boundary.

## 5. Periodic Health Check

**Schedule**: every 6 months (or when returning from dormant period).

If returning after 5-10 years of dormancy, follow this exact sequence. No steps may be skipped.

1. **Clean clone**: `git clone https://github.com/oxyzenQ-systems/cosmostrix.git && cd cosmostrix`
2. **Install toolchain**: `rustup install 1.98.1 && rustup default 1.98.1` (or whatever `rust-toolchain.toml` says)
3. **Build**: `cargo build --release`
4. **Test**: `cargo test --all --locked`
5. **Gatekeeper**: `./scripts/build.sh check-all -q`
6. **Security audit**: `cargo deny check all`
7. **Dependency update** (if any CVEs): `cargo update` -> repeat steps 4-6
8. **Rust toolchain upgrade** (if current Rust is EOL): see Section 2 "Upgrading Rust"
9. **Benchmark** (optional): `./target/release/cosmostrix --benchmark --scene monolith --bench-duration 5`
10. **Log result** in the table below.

### Health Check Log

| Date | Rust Version | Result | Notes |
|------|-------------|--------|-------|
| 2026-08-13 | 1.97.1 | PASS | Full audit session — ~1649 tests (then), all quality gates green. |

## 6. Dormant Mode Contract

cosmostrix is designed for long-term stability. The owner may go dormant for 5-10 years without touching the codebase. When returning, the project must compile and pass all tests on the pinned toolchain with zero intervention beyond `cargo build && cargo test`.

### What "dormant" means

- No commits, no releases, no dependency updates during the dormant period.
- CI continues running automatically: every test lane (CI, security audits, Miri, CodeQL, fuzz, model checking) fires on every push (night-fly-1, the owner's push-triggered law), and the maintenance-class lanes keep the estate-wide Sunday 10:00 WIB slot (night-consistent-1): dependency maintenance (`maintenance.yml`) and the determinism-anchored soak (`soak.yml`).
- Issues and PRs may accumulate; the maintenance workflow handles stale management: the weekly lane supersedes leftovers, and the daily lane janitor (night-independent-8, lane-expiry.sh + lane-janitor.sh) closes any unmerged lane pull request past its one-day TTL and deletes the lane branches no open pull request claims.
- The `Cargo.lock` is committed and immutable during dormancy — it is the single source of truth for dependency versions.

### What "returning from dormancy" means

- Follow the Periodic Health Check (Section 5) exactly. No steps may be skipped.
- If the pinned Rust toolchain is EOL or unavailable: upgrade per Section 2.
- If CVEs exist in dependencies: update per Section 4.
- If CI is red: fix it before any feature work.
- The project must be at a fully green CI state before any new development.
- Do not batch unrelated changes with the return-from-dormancy commit. One commit per concern.

### Build-script test suite (standalone runner)

`cargo test` NEVER executes the `#[cfg(test)]` tests inside `build.rs` —
cargo compiles the build script as a build dependency, not as a test
target, so those assertions are invisible to `cargo test --all --locked`
and CI. This is exactly how the NIGHT-hunt-3 epoch drift survived:
two constants silently disagreed with their claimed calendar dates
because nothing ever ran the suite. Run it standalone instead:

```sh
rustc --edition 2024 --test build.rs -o /tmp/cosmostrix-build-script-tests
/tmp/cosmostrix-build-script-tests
```

The runner needs only `rustc` (no cargo, no dependencies — `build.rs` is
pure `std`), finishes in under a second, and must be green before any
release tag. The epoch constants in the suite are date-verified via
`date -u -d '<ISO date>' +%s` (see the comments in `build.rs`).

### Offline build resilience

After 5-10 years of dormancy, external services may be unavailable. The pinned toolchain and locked dependencies provide a survival baseline:

- **rustup**: the toolchain installer caches locally (`~/.rustup/toolchains/`). If rustup.rs is unreachable, an existing local installation still works. As a backup, Rust toolchain archives are mirrored on GitHub Releases (`rust-lang/rust`), and many Linux distros ship Rust in their package repositories.
- **crates.io**: `Cargo.lock` pins exact dependency versions. If crates.io is unreachable, the global cargo cache (`~/.cargo/registry/`) from the last successful build still contains the sources. For long-term archival, archive the `~/.cargo/registry/` directory alongside the repo.
- **Cargo deny**: if `cargo-deny` is unavailable or its advisory database is unreachable, skip `cargo deny check all` and proceed with the remaining checks. Re-enable once connectivity is restored.

### Dormant-mode invariants (must hold after any maintenance session)

- `cargo build --release` compiles with zero warnings on the pinned toolchain.
- `cargo test --all --locked` passes all tests.
- The standalone build-script suite passes: `rustc --edition 2024 --test build.rs -o /tmp/cosmostrix-build-script-tests && /tmp/cosmostrix-build-script-tests`.
- `./scripts/build.sh check-all -q` passes all quality gates.
- `cargo deny check all` reports no advisories (or is skipped if offline).
- `cosmostrix --testconf` validates the default config without errors.
- `cosmostrix --doctor` reports no hard failures (warnings are acceptable).
- No new dependencies were added without owner approval.
- No existing CLI option, config key, scene name, color theme, or charset preset was removed or renamed.
- All CI workflows pass on push to main.
- No behavioral regression: `--benchmark` throughput on the pinned toolchain must not decrease by more than 5% from the last logged Health Check result.

## 7. API Stability Promise

From v100.0.0 onward, the following are **frozen** (no breaking changes
without a major version bump; the freeze originally took effect at
v50.0.0 and carries forward through every major since):

- **CLI options**: all options in `--help` (names, short/long forms, value types)
- **Config format**: `config.toml` keys, value types, and TOML structure
- **Scene names**: all built-in scene names
- **Color scheme names**: all built-in color scheme names (`THEME_COUNT` in `src/theme/mod.rs`)
- **Charset preset names**: all built-in charset names
- **Runtime controls**: all keyboard shortcuts (q, r, c/C, s/S, p, x/X, i, [/], Up/Down)
- **Output format**: `--json` benchmark output schema, `--doctor` report format

Breaking changes require a major version bump — the next breaking
window is **v101.0.0**. Minor versions (v100.1.0) may add new features
but must not change or remove existing API surface.

## 8. Architecture Reference

- [`docs/archive/audits/COSMIC_DRAGON_AUDIT.md`](archive/audits/COSMIC_DRAGON_AUDIT.md) — comprehensive audit (visual quality, stability, power management, competitive depth)
- [`docs/archive/audits/UNSAFE_SOUNDNESS_AUDIT.md`](archive/audits/UNSAFE_SOUNDNESS_AUDIT.md) — unsafe block soundness audit + Miri methodology
- [`docs/README.md`](README.md) — docs index with source module map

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
