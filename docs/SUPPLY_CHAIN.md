# Supply Chain Security
<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

Policies, tooling, and procedures that govern the integrity of the cosmostrix software supply chain — from dependency selection through release distribution.

## 1. Dependency Policy

Every dependency that ships with cosmostrix must be auditable. The CI pipeline enforces this contract by running `cargo audit` (known CVE scanning) and `cargo deny check all` (license, source, and duplicate-policy enforcement) on every pull request and release build. No dependency enters the lockfile without passing both gates.

### Direct Dependencies

| Crate | Version Constraint | Purpose | Network? | Crypto? |
|---|---|---|---|---|
| `clap` | `>=4.5, <4.7` (derive feature; relaxed from `<4.6` in NIGHT-dinner-5, locked at 4.6.7) | CLI argument parsing via derive macros | No | No |
| `crossterm` | `0.29` | Cross-platform terminal manipulation (colors, cursor, events) | No | No |
| `rand` | `0.10` (migrated from 0.9 in NIGHT-dinner-8, locked at 0.10.3; sequence-identical by parity proof) | Deterministic seeded RNG for rain columns (StdRng + Uniform) | No | No |
| `bitvec` | `1` | Compact bit-vector storage for per-column state | No | No |
| `smallvec` | `1` | Stack-allocated small vectors — avoids heap allocation in hot paths | No | No |
| `unicode-width` | `0.2` | Correct character width calculation for CJK and wide glyphs | No | No |
| `signal-hook` | `0.4` (Unix only; migrated from 0.3 in NIGHT-dinner-8, locked at 0.4.4) | Graceful shutdown on SIGTERM/SIGHUP/SIGQUIT (v25.13: SIGINT deprecated) | No | No |
| `libc` | `0.2` (Linux only) | Low-level syscall bindings for terminal size queries | No | No |
| `ctrlc` | `3.4` (Windows only) | Graceful shutdown handler for Windows console Ctrl-C/SIGBREAK | No | No |
| `notify` | `>=8, <9` (default-features = false; migrated from 7.x in NIGHT-dinner-5 follow-up, locked at 8.2.0) | Cross-platform filesystem watcher for live config reload | No | No |
| `sha2` | `0.11` (migrated from 0.10 in NIGHT-diner-9, locked at 0.11.0) | SHA-512 for config.toml hashing (live-reload change detection, dump/testconf fingerprints) | No | No |

### Dependency update policy

cosmostrix uses a three-bucket framework for dependency updates:
**UPDATE NOW** (semver-compatible), **AUDIT THEN UPDATE** (major bump,
needs migration), **HOLD** (breaking + low ROI). See
[`docs/DEPENDENCY_AUDIT.md`](DEPENDENCY_AUDIT.md) for the full
framework, per-dependency analysis, and the action plan.

The `maintenance.yml` Sunday cron (03:00 UTC / 10:00 WIB,
night-consistent-1) runs the AXP1-ZnQ (Architect's eXecution Protocol 1) supply-chain verdict
(night-solid-defense-1): a pre-pass audits every committed workspace
lockfile against the RustSec database and snapshots the findings, the
night-zen-1 walk updates every lock, and the verdict re-audits the
swept lane — a finding the sweep cleared ships in that run with a
loud notice, and a finding that survives the sweep fails the lane
hard (CALL OWNER; the commit job never runs). `cargo deny check all`
re-runs changed-gated, and the full validation lane (fmt, builds,
tests, clippy) gates the commit. Semver-compatible updates are
applied automatically with CI verification; major version bumps
require manual audit (never auto-applied). CVE monitoring runs on
every push and PR via `gitbot-audit.yml` (night-fly-1 removed its
weekly cron — the owner's push-triggered law).

### Policy Rules

1. **No new dependencies without explicit justification.** Any PR that introduces a new crate (direct or transitive) must describe why the crate is necessary, what alternatives were evaluated, and why they were rejected. Justification must appear in the PR description.
2. **License compliance.** `deny.toml` allow-list permits only OSI-approved and widely-adopted licenses: AGPL-3.0-only, Apache-2.0, MIT, GPL-3.0-or-later, BSD-2-Clause, BSD-3-Clause, ISC, Unicode-3.0, Zlib, Unicode-DFS-2016, MPL-2.0, CC0-1.0. Any dependency carrying a license outside this set will cause CI to fail.
3. **Source restriction.** All crates must originate from the official crates.io registry. Git dependencies and unknown registries are denied at the CI level via `cargo deny` source checks.
4. **Lockfile discipline.** `Cargo.lock` is committed. All CI builds use `--locked` to guarantee exact dependency versions verified in the lockfile are used at compile time, preventing supply-chain drift between audit and build.
5. **Lock census.** The crate-name surface of `Cargo.lock` is pinned by `scripts/gates/lock-census.py` (gate-keepers check 25, night-frontier-Z6): 121 names across 124 package entries at the pin. A new crate name, a new version line of a known name, or any member of the 2026-08-20 arrayref attack family is a finding — advisory or no advisory. The census closes the pre-advisory window that `cargo audit` and `cargo deny` cannot: the arrayref attack shipped inside ~90 minutes, before RustSec had anything to scan for. The pin re-lands only with owner approval, in the same commit that carries the new graph.

## 2. Release Verification

### SHA-512 Sidecar Checksums

Every release binary published to GitHub Releases is accompanied by a `.sha512sum` sidecar file, generated during the release workflow immediately after the tarball or zip archive is created, using `sha512sum` or `shasum -a 512`. The model is straightforward and deterministic: (1) **Build** — binary compiled with the appropriate profile using fat LTO, single codegen unit, `strip = true`. (2) **Package** — binary + `LICENSE` + `README.md` placed into a flat archive (`cosmostrix-vX.Y.Z-<platform>.tar.gz` or `.zip`); flat layout maintains compatibility with the AUR PKGBUILD `prepare()` function. (3) **Hash** — archive hashed with SHA-512, hex digest written to a same-named `.sha512sum` file in the format `<digest>  <filename>`, uploaded alongside the archive as a release asset.

Verify any downloaded artifact:

```bash
sha512sum --check cosmostrix-vX.Y.Z-linux-amd64-v3-musl.tar.gz.sha512sum
```

### AUR Package Verification

The AUR package (`cosmostrix-bin`) is published automatically via `aur.yml`, triggered after a successful GitHub Release. PKGBUILD uses `sha512sums` verification to ensure the archive downloaded from GitHub Releases matches the expected hash; `prepare()` dynamically selects the correct platform asset and verifies its SHA-512 checksum before extracting. The AUR sync workflow is **deterministic** (same tag -> identical `pkgver`, `_tag`, `.SRCINFO`), **idempotent** (re-running for an already-published tag is a no-op, detected via `git diff --quiet`), and **retry-safe** (transient SSH failures to `aur.archlinux.org` retried up to 3 times with 10-second backoff). AUR host key pinned to a known Ed25519 fingerprint, preventing MITM attacks during the SSH push.

### Binary Reproducibility Goals

Full deterministic reproduction (bit-for-bit identical binaries across different build environments) is a long-term goal. Current release process already enforces: fixed toolchain version (rustc 1.98.1, pinned in `rust-toolchain.toml` and every workflow via `dtolnay/rust-toolchain`); profile standardization (`opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "unwind"`, `strip = true`, `incremental = false`); `--locked` flag (guarantees exact dependency tree from `Cargo.lock`); embedded build metadata verification (each release build self-reports variant, LTO mode, panic strategy, strip status via `cosmostrix --doctor`, which CI asserts against expected values). Future work: `cargo +nightly -Z build-std` for fully deterministic standard library builds and `sha512sum` digest comparison across independent build machines.

## 3. GitHub Actions Hardening

**Action References Float on Major Tags (owner decision 2026-08-30)**: every third-party action in CI and release workflows is referenced by its major version tag (`actions/checkout@v7`, `Swatinem/rust-cache@v2`, `dtolnay/rust-toolchain@stable`), and CI-installed deps (shfmt, codespell, ruff, cargo-audit, cargo-deny, Android NDK, ...) resolve their latest upstream release at run time. This "dynamic latest, minimal maintenance, boring but strong" policy deliberately replaced the earlier SHA-pinning migration plan: exact-pinning every action and tool multiplies maintenance work (dozens of pins to review and bump forever) while the remaining attack surface — a maintainer moving a major tag — is a low-likelihood event already mitigated by the controls below. Compensating controls: all workflows run with minimal permissions (`contents: read` everywhere except release/maintenance writers), `release.yml`/`crates-io.yml` only trigger on owner-pushed `v*` tags, CodeQL scans every push, and `cargo audit` + `cargo deny` run on every push and PR (night-fly-1 removed the weekly cron — the estate-wide Sunday slot now carries only `maintenance.yml` and `soak.yml`). If a higher-assurance posture is ever needed, re-introduce SHA pins via Dependabot automation (which removes the manual bump burden) rather than hand-maintained hashes. See `docs/workflow/ABOUT_CI.md` (Dependency version policy).

**Minimal Permissions**: `ci.yml` `contents: read` (builds and audits only); `gitbot-audit.yml` `contents: read`, `actions: read` (observation-only); `aur.yml` `contents: read` (no write to this repo; SSH key handles AUR push); `release.yml` `contents: write`, `actions: write` (creates GitHub Releases; write is necessary); `maintenance.yml` `contents: write` (commits validated lockfile updates directly to `main`). No workflow requests `attestations: write`. If binary attestation via GitHub's Sigstore integration is adopted in the future, that permission will be scoped exclusively to `release.yml` and pinned to a single job.

**Branch Protection**: `ci.yml` triggers on both `push` to `main` and `pull_request` against `main`. The estate ruleset (`main-quality-oxyzenQ`) is active on `main` and declines pushes that act as the `github-actions[bot]` identity — the weekly `maintenance.yml` commit phase died exactly there with GH013 rule violations (runs #65/#66/#67, 2026-11-29/30) until night-simple-2 routed its checkout through the `MAINTENANCE_PAT` secret: a fine-grained PAT with repository contents write that acts as the owner identity, which the ruleset bypass list admits. The ruleset itself stays untouched. The direct-to-main weekly commit stays acceptable because it only modifies `Cargo.lock` files and the repos-for-ci catalog (exact-path allowlist), is preceded by a full validation pipeline (AXP1-ZnQ pre-pass + verdict, deny, fmt, builds, tests, clippy), fails fast on a missing, expired, or push-denied credential, and stops before any commit when validation fails.

## 4. Toolchain Requirements

**`cargo audit`** (Rust Security Advisory working group): scans the project's dependency tree against the RustSec Advisory Database for known CVEs, advisory withdrawals, unmaintained crates. Installed via `taiki-e/install-action` in CI; runs as the first gate in the `security` job. `gitbot-audit.yml` runs `cargo audit` on every push and PR as observation-only (night-fly-1: the owner's push-triggered law — the earlier weekly-cron wording was also stale, the lane never ran daily at 00:00 UTC); if vulnerabilities detected, the Sunday `maintenance.yml` run (Sunday 03:00 UTC / 10:00 WIB, night-consistent-1) resolves them through the AXP1-ZnQ (Architect's eXecution Protocol 1) verdict (night-solid-defense-1): the dependency sweep takes every fix inside the current version requirements and the fix ships in that run, while a finding that survives the sweep — no patched version released, or a fix outside the current requirements — fails the lane with CALL OWNER instead of shipping.

**`cargo deny`** enforces organizational policies across four dimensions, configured in `deny.toml`: advisories (cross-references RustSec, zero ignored, and `yanked = "deny"` — the 2026-08-20 arrayref attack shipped as a malicious republish that lived 86 minutes before being yanked, so a yanked version must never enter a build here, advisory or no advisory); licenses (permits only the license set in §1, confidence threshold 0.8); bans (duplicate crate versions warn against the pinned skip table, wildcard requirements are **denied** — a wildcard delegates the version decision to whoever publishes next — and the 2026-08-20 arrayref attack family (`proc-macro1`, `proc-macro-en`, `aovine`, `arone`, `aronenao`, `tinymember`, `arrayref`, `internment`, `append-only-vec`) is banned name-wide, any version); sources (restricts all crate origins to the official crates.io registry; git sources and unknown registries are **denied**, not warned — the graph carries zero of either, so any entry is a finding). Both tools run in CI (`ci.yml` deny job, `release.yml` audit+deny) and in `maintenance.yml`.

**MSRV**: Rust 1.98.1, declared in `Cargo.toml` as `rust-version = "1.98"`, pinned in `rust-toolchain.toml` (`channel = "1.98.1"`), enforced in every CI workflow via `dtolnay/rust-toolchain` action with `toolchain: 1.98.1`. CI includes a dedicated MSRV job that compiles and tests under this exact version. Developers: `rustup install 1.98.1 && rustup default 1.98.1`.

## 5. Update Process

**Routine Dependency Updates** (weekly `maintenance.yml`): (1) the AXP1-ZnQ (Architect's eXecution Protocol 1) pre-pass audits every committed workspace lockfile against the RustSec database and snapshots the findings (night-solid-defense-1); (2) `cargo update` runs in every committed workspace — the walk auto-detects each `Cargo.toml` (root, `fuzz/`, `pgo-runner/`; night-zen-1) and bumps all deps in every workspace `Cargo.lock` to latest compatible versions; (3) the AXP1-ZnQ (Architect's eXecution Protocol 1) verdict re-audits the swept lane unconditionally and diffs against the snapshot — a finding the sweep cleared stays green with a loud notice, a surviving finding fails the lane before the heavy checks (scenario B, CALL OWNER); (4) the dependency-only diff gate records whether any lock moved; (5) `cargo deny check all` confirms continued policy compliance (runs when locks moved); (6) `cargo fmt --all -- --check`; (7) `cargo build` (dev, release, pro profiles — the plain `pro` profile since the 2026-08-23 owner directive, not a pinned microarch level); (8) `cargo test --all --locked`; (9) `cargo clippy --locked --all-targets --all-features -- -D warnings`; (10) the AXP1-ZnQ (Architect's eXecution Protocol 1) address refresh re-probes the whole `repos-for-ci/` catalog through each family's real artifact and writes back the tested survivors ([AXP1-ZnQ.md](AXP1-ZnQ.md), night-learning-into-darkness-1); (11) commit and push to `main` if all checks pass - the one weekly commit carries dependencies AND addresses.

**Security Advisory Response** (when `cargo audit` or the weekly `gitbot-audit.yml` run detects a vulnerability):

| Severity | Response Time | Action |
|---|---|---|
| **Critical** (CVSS >= 9.0) | Immediate | Emergency `cargo update` targeting the affected crate, full CI validation, direct push to `main`. New patch release if main is clean. |
| **High** (CVSS 7.0–8.9) | Within 24 hours | Next scheduled `maintenance.yml` run resolves it when the sweep can take the fix — the fix ships in that run (AXP1-ZnQ (Architect's eXecution Protocol 1) scenario A). A surviving finding fails the lane hard (CALL OWNER); maintainers can trigger the run manually via `workflow_dispatch`. |
| **Medium** (CVSS 4.0–6.9) | Next release cycle | Addressed during next regular dep update cycle (weekly) or next feature release. |
| **Low** (CVSS < 4.0) | Next minor release | Tracked and resolved at project's discretion during normal maintenance. |

For advisories the sweep cannot clear (no patched version released, or a fix outside the current version requirements), the AXP1-ZnQ (Architect's eXecution Protocol 1) verdict fails the lane by design — a temporary `deny.toml` ignore entry cannot silence it, because the verdict reads the scanner report directly rather than the deny policy. The owner decides: bump the requirement to reach the fix, disable the affected functionality, or replace the dependency.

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
