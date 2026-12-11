# GitHub Actions workflows
<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

CI and release pipeline reference. Workflow files live under `.github/workflows/`.

## Workflows

| Workflow | Trigger | Purpose |
|----------|---------|---------|
| `ci.yml` | every push + every PR (unfiltered) | fmt, clippy, test, build, security audit, version sync, the canonical local gate `build.sh check-all -q` (the `check` seat: the literal invocation the `main-quality-oxyzenQ` ruleset keys its required status check on — night-focus-1), the registry tarball's size cap (the `package_size` seat: `scripts/gates/check-package-size.sh` asserts the .crate byte count under crates.io's 10,485,760-byte upload cap — the 413 refusal class fails here, not at the registry) |
| `release.yml` | tag push `v*` (CI-gated: waits for the `ci.yml` run on the tagged SHA — NIGHT-improve-1) | 7-platform binaries + checksums + GPG sign + GitHub Release (PGO nitro release packages retired — night-dragon-maintenance-T1) |
| `kani.yml` | every push + manual dispatch (night-fly-1: no schedule) | Bounded model checking over the proof harnesses (`#[cfg(kani)] kani_proofs`): density band, reseed ladder, density calibration (must refute), blend hull - one micro job per harness, 15-minute cap (night-depth-cleanup-2; tightened from the 30-minute cap of NIGHT-depth-hardening-3) |
| `loom.yml` | every push + manual dispatch (night-fly-1: no schedule) | Exhaustive interleaving model of the two-flag shutdown handshake under `--cfg loom` (NIGHT-depth-hardening-3) |
| `maintenance.yml` | weekly cron (Sun 03:00 UTC / 10:00 WIB) + manual dispatch | `cargo update` in every committed workspace (root, `fuzz/`, `pgo-runner/` — night-zen-1) + audit + ship if validation passes. The ship job rides the Actions job token alone (zero-secret law, night-independent-4: the retired `MAINTENANCE_PAT` bypass push is gone with the emptied ruleset bypass list): `scripts/ci/ship-dependency-lane.sh` pushes the lane branch, opens the lane pull request, approves the pending pull_request run, dispatches the fast lane on `ci.yml`'s new `workflow_dispatch` trigger, arms auto-merge (MERGE), and rides the watchdog — green merges automatically, a red required check closes the pull request and deletes the branch (CALL OWNER) |
| `gitbot-audit.yml` | every push/PR (unfiltered) + manual dispatch (night-fly-1: no schedule) | `cargo audit` + `cargo deny` (observation-only) |
| `crates-io.yml` | tag push `v*` (stable + pre-release, same CI gate) | Publish the crate to crates.io (`cargo publish --locked`, idempotent) |
| `miri.yml` | every push (unfiltered) + manual dispatch (night-fly-1: no schedule) | Undefined behavior detection |
| `fuzz.yml` | every push (unfiltered) + manual dispatch (night-fly-1: no schedule) | `cargo fuzz` regression net on the terminal-safety sink (`escape_ctrl`, the CWE-150 gate): 60s per push, accumulating corpus cache + committed seed anchors (night-dragon-maintenance-5) |
| `codeql.yml` | every push + every PR (unfiltered) + manual dispatch (night-fly-1: no schedule) | CodeQL static analysis, auto-detected languages |
| `cosmic-dragon-guard.yml` | every push + every PR (unfiltered) | `gate-keepers.sh`: shell triad, yamllint, actionlint, TOML, markdownlint, codespell, ruff, naming, SPDX, LOC, version sync, disclaimer, actions-pin health |
| `supermassive.yml` | every push (unfiltered) + manual dispatch | Runtime E2E on the five-minute law (night-T-1): one artifact build, then pty smoke (six real-pty legs), 4-shard musl workspace nextest, render soak, hostile torture — every battery leg targets ≤5 minutes |
| `supermassive-kernel.yml` | every push (unfiltered) + manual dispatch | KVM micro-VM lanes on the five-minute law (night-T-1): two artifact builds (baseline-musl floor payload, pro-v3-musl best payload), then the REAL 2.6.27 minimum-kernel floor battery + the latest-mainline best-specs pty battery (night-dragon-maintenance-2) |
| `resource-contract.yml` | every push (unfiltered) + manual dispatch | The realtime resource contract test (night-cyber-blade-4): one artifact build, then the compiled release binary measured end to end at 10 Hz - cold start under a real pty, warmup, sustained full-rate benchmark - with every phase verified against the pinned thresholds (peak RSS 8192 KiB, sustained RSS drift 512 KiB, CPU share, threads, fd delta, major faults); the measurement window is capped at 300 s by the harness, the ten-minute ceiling holds per job, and the harness (`scripts/bench/resource_contract.py`) owns the law while this file only schedules and budgets it |
| `soak.yml` | weekly cron (Sun 03:00 UTC / 10:00 WIB) + manual dispatch (maintenance-class lane, night-fly-1) | The 24h determinism-anchored soak (night-frontier-Z6, S5): one long-lived headless render inside the replay-digest anchor (INNOVATIONS entry 32) + the /proc RSS/fd leak census; hosted profile 150 min, `soak_minutes=1440` dispatches the real 24h window on a self-hosted runner — the harness law lives in `scripts/depth/soak_determinism.sh`, this file only schedules and budgets it |
| `lane-janitor.yml` | daily cron (03:00 UTC / 10:00 WIB) + manual dispatch | The lane janitor (night-independent-8, the zejtron contract ported): two measured hygiene passes on the Actions job token — `scripts/ci/lane-expiry.sh` closes every open `chore/deps-weekly-*` pull request older than the TTL (default 86400 s, one day; a draft is the owner's parking brake and is never closed; a pull request cannot be deleted through the API, so auto-close plus branch deletion is the honest anti-spam contract), then `scripts/ci/lane-janitor.sh` deletes every lane branch no open pull request claims (merged lanes included — GitHub's auto-delete setting never fires for a job-token merge — via the git refs endpoint, the nested-name law) so the never-linger law holds day-by-day, not week-by-week; the `expiry_sec` dispatch input is the owner's instant lever |

Job naming: night-focus-1 (2026-11-30) landed the canonical local
gate as its own job (id `check`), whose display name IS the literal
invocation — "build.sh check-all -q" — and whose step runs exactly
that command (the zelynic NIGHT-boost-11 law: the name is the
invocation, not a description of it). The estate's branch rulesets
(main-quality-oxyzenQ, imported from zelynic) key the required status
check on that exact string, so the context, the display name, and the
local command are one copy-paste-able contract. The older keystone
job (id `build_test`, the strict debug build gate every downstream
job depends on) keeps its own descriptive name, "Cosmic Dragon Guard
- strict debug build + replay oracle", since NIGHT-boost-5's claim
that it mirrored the local command had drifted (its steps run the
strict build script, not check-all; NIGHT-boost-5, 2026-09-24).

## The ten-minute CI law (owner rule, night-audit-2)

Every `ci.yml` job carries an explicit `timeout-minutes` and must
finish within 10 minutes — most legs run 5, the heaviest get 10, and
the supermassive lanes target the five-minute law of night-T-1
(every battery leg <= 5 minutes), and the model-checking micro jobs
(`kani.yml`, `loom.yml`) carry the 15-minute cap of the owner's
micro-split rule (night-depth-cleanup-2: anything that would run
past 15 minutes must be split into micro runs, never raised). A job
that legitimately needs more than 10 minutes is a build-health
problem to fix, not a cap to raise: split the job, cache the
toolchain, or move the work to a release lane. The publish pipelines
(`release.yml`, `crates-io.yml`) are the deliberate exception — they
build every release platform in one job and carry their own larger
caps, and the Sunday soak lane is the other (its long window IS the
test). The `macos_build` native lane carries its own documented
15-minute ceiling for the same runaway-guard reason
(night-depth-hardening-Z1: the cold aarch64 release build needs the
machine's real cost — a congested macos-26 pool ran the lane 15.5
minutes under a 5-minute guard). The night-focus-1 canonical-gate job
(`check`, display name
"build.sh check-all -q") rides the same documented 15-minute ceiling
as the model-checking jobs, never above it: its runtime IS the local
contract the required check names, so splitting it would break the
single context the estate's branch rulesets key on — if it ever
exceeds 15 minutes, the fix is caching or splitting the local
contract itself, exactly what the law prescribes.

## Unfiltered triggers (what fires a CI run)

Owner decision (night-dragon-maintenance-2, 2026-10-27): every
push-triggered workflow runs on EVERY push — any branch, any tag, any
file. The former per-workflow `paths:`/`branches:` filters are gone.
The rationale is cost and honesty at once: a filter list is a spelling
that six workflows must keep in sync (the estate-wide sync tax), and a
forgotten entry silently skips the jobs that compile the very surface
that changed — the 2026-09-13 incident below is that exact failure
class. Blind triggers retire the spelling entirely: a change burns
every lane, nothing can be silently skipped, and the run history on
every commit is the complete picture.

The publish channels stay the deliberate exception — a registry or
release publish can never ride a blind trigger:

- `crates-io.yml` — tag push `v*` only (a crates.io publish is
  irreversible).
- `release.yml` — tag push `v*` only.

The scheduled lanes are maintenance-class only (night-fly-1, the
owner's push-triggered law: every test fires on the commit, no
schedule — the weekly cron left the fuzz, kani, loom, miri, codeql,
and gitbot-audit lanes). Two lanes keep the estate-wide Sunday
10:00 WIB slot (night-consistent-1): `maintenance.yml` (dependency
maintenance) and `soak.yml` (the endurance lane whose long window IS
the test — one long-lived process that cannot be micro-split into
per-push shards without falsifying it). One scheduled lane rides the
same clock hour every day (night-independent-8): `lane-janitor.yml`
is verdict-less hygiene — expired lane pull requests and deleted
lane branches, no verdict for the owner to read — so it joins the
03:00 UTC hour daily instead of the Sunday verdict sweep, and its
tip-age guard makes the Sunday overlap with the sweep itself
harmless.

Incident (2026-09-13, commit 5553174): a push touching only
`test/engine/cosmic_dragon_engine/cloud/tests/tests_black_hole/infall.rs`
matched no `paths:` entry, so the Test + Build job never ran for the very
commit that repaired a test contract. The unfiltered posture above is
the terminal fix: there is no filter left that can forget a surface.

Entry form policy (owner rule 2026-09-24, NIGHT-boost-1): if a
`paths:`/`paths-ignore:` entry is ever reintroduced, an entry that
points inside a directory must be a directory glob (`scripts/**`,
`src/**`, `docs/**`), never a hardcoded filename (`scripts/example.sh`).
A filename entry silently rots the moment the file is renamed or
deleted — the workflow stops triggering while the filter still looks
alive, the same failure class as the 2026-09-13 incident. Root-level
entries (`Cargo.toml`, `deny.toml`, `*.sh`) carry no slash and are
exempt. Enforced by gate-keepers.sh check 16
(`scripts/gates/check-ci-path-filters.py`), which stays in the gate
battery as the guard for any future reintroduction.

## CI duration ceiling (owner mandate night-zen-2, 2026-11-12)

Every push/PR-triggered workflow run must finish in **10 minutes or
less** of wall clock. The feedback loop is part of the product: a lane
that answers in minutes gets watched on every push; a lane that
answers in quarters gets ignored. The ceiling formalizes the shape the
estate already has (median wall time over the recent run history:
Gate-keepers ~1.3, Security Audit ~0.5, Fuzz ~1.5, Supermassive Kernel
~3.2, Maintenance ~3.1, Miri ~4.1, CodeQL ~5.8, Supermassive ~5.9,
CI ~8.3 minutes) — it demands no new work, it forbids drift.

Consequences:

- Every workflow job keeps an explicit `timeout-minutes` cap (5, or 10
  where a job's measured runtime demands it). The cap is the
  back-stop; the 10-minute ceiling is the design target. A lane
  drifting over the ceiling is a signal to split or parallelize the
  work, never to raise the cap.
- The tag-triggered publish lanes are the measured exception:
  `release.yml` (the 7-target build + sign, ~15.3 minutes) and
  `crates-io.yml` (~12.8 minutes) fire on tags only, sit outside the
  feedback loop, and keep their larger 40-minute job caps — a timeout
  kill mid-publish corrupts a release or an irreversible crates.io
  version, so the ceiling must never break them.
- This is the workflow-level sibling of the five-minute law the
  supermassive battery legs already follow (night-T-1): per-leg five
  minutes, per-run ten.

## Dependency version policy (owner decision 2026-08-30)

Zero hardcoded dependency versions in `.github/*`. The rule is
"dynamic latest, minimal maintenance, boring but strong":

- **GitHub Actions** float on their major tag (`actions/checkout@v7`,
  `Swatinem/rust-cache@v2`). Minor and patch releases arrive
  automatically; a new major requires a one-character review. The
  policy has an automated seat since night-improve-8 (zelynic
  NIGHT-improve-39/40 lineage): gate-keepers check 20
  (`scripts/gates/check-actions-pins.sh`) reads every `uses:` pin
  against the upstream release surface on every gate run - CI
  passes the run's ephemeral Actions token, locally the machine's
  own push credential pays. A newer major prints the classified
  table and proceeds (advisory warn default); the heal itself is a
  reviewed, human-committed diff (`scripts/ci/actions-version-
  sweep.sh --apply`, or `git config cosmostrix.actionsHealthCheck
  strict` / `auto` to opt into blocking and auto-heal seats).
  Verdicts cache under `.git/cosmostrix/` keyed on the workflows
  hash with a 6h TTL - a warm run costs zero API calls.
- **CI-installed deps** (shfmt, codespell, ruff, yamllint, shellcheck,
  markdownlint-cli, actionlint, cargo-audit, cargo-deny, Android NDK)
  resolve their latest upstream release at run time. shfmt is fetched
  from the `mvdan/sh` GitHub releases API; pip/npm/go/apt installs are
  unpinned; the Android NDK is resolved by
  `scripts/ci/resolve-latest-ndk.py` (see the correction below).
- **Android NDK correction (2026-08-30, same day)**: `nttld/setup-ndk`
  has NO `latest` support — it splices the value literally into the
  download URL, so `ndk-version: latest` produced
  `android-ndk-latest-linux-x86_64.zip` → 404 and turned the
  `android-aarch64` job red on three consecutive pushes before it was
  noticed. The policy now holds via
  `scripts/ci/resolve-latest-ndk.py`: it reads Google's official SDK
  repository manifest (`repository2-3.xml`, the same source
  `sdkmanager` uses), keeps stable-channel packages with final
  (non-beta/rc/canary) Linux archives, picks the highest revision, and
  hands the r-style name (e.g. `r29`) to `nttld/setup-ndk`. It fails
  loudly when nothing resolves — never a silent fallback to a pin.
  Second same-day blind spot found while verifying: `crates-io.yml`
  carried a 216-character line (born in 6031438) that only the
  dedicated workflow-ci workflow caught at the time — the local
  `gate-keepers.sh` yamllint check ran with `line-length: disable`,
  so it could never see what CI enforces. Gate check 2 now lints
  `.github/**` under the repo `.yamllint` config (exact CI parity)
  and keeps the relaxed inline config only for `.cargo` (not
  CI-linted). The dedicated workflow-ci.yml was removed in
  NIGHT-enhanced-hunt-C because `cosmic-dragon-guard.yml` running
  `gate-keepers.sh` now covers actionlint + yamllint + TOML syntax
  for every `.github/**` file on every push + PR to main. Lesson
  recorded: after any `.github/*` or policy change, verify the
  affected CI JOBS (not just the Gate-keepers workflow) actually ran
  green once — and local gates must enforce the same rules CI
  enforces, or they are theater.
- **Rust toolchain is the deliberate exception**: it is LTS-locked, not
  floating. `rust-toolchain.toml` is the single source of truth; CI jobs
  that pass an explicit version use the `RUST_VERSION` env, which gate
  check 9 (`check-rust-version-sync.sh`) keeps in lockstep. Bumping is
  one command: `./scripts/dev/bump-rust-to.sh X.Y.Z` (the owner-facing entry
  point; it forwards to `scripts/dev/rust-version-to.sh`, the implementation).
  A floating Rust toolchain can silently break the build the day a new
  stable ships; the lock is what makes CI boring.

Trade-off accepted by the owner: a future tool release with new default
rules (e.g. ruff, shfmt formatting) can turn the gate red. The fix is a
one-commit tree refresh (`./scripts/gate-keepers.sh
--fix-all`, fix new lint findings), which is cheaper than carrying version pins for every tool
and bumping them forever.

## Runner image policy (owner directive night-runner-pin, 2026-11-17)

Every `runs-on` label in the estate is pinned to an explicit image.
The `-latest` aliases migrate silently (`ubuntu-latest` began its
Ubuntu 26 rollout on 2026-10-19; `macos-latest` already resolved to
macOS 26), and a silent OS swap invalidates the whole point of the
pinned-toolchain, static-musl, reproducibility contract. An OS bump
must always be a reviewed commit, never a runner-side surprise.

Current pins (all proven green in the estate's own runs):

| Label | Image | Used by |
| --- | --- | --- |
| `ubuntu-24.04` | Ubuntu 24.04 x64 | every Linux lane |
| `ubuntu-24.04-arm` | Ubuntu 24.04 ARM64 | supermassive ARM battery |
| `macos-26` | macOS 26 (Arm64) | ci.yml + release.yml darwin legs |
| `windows-2025` | Windows Server 2025 | ci.yml + release.yml MSVC legs |
| `windows-11-arm` | Windows 11 ARM64 | release.yml arm64 artifact |

Notes for the next bump:
- `ubuntu-latest` still resolves to Ubuntu 24.04 today; when its
  Ubuntu 26 rollout completes, nothing in this estate changes because
  no job rides the alias.
- GitHub retires old images by announcement, then brownouts, then
  removal (macOS 14 retired 2026-11-02 as the reference example).
  A pinned label degrades loudly with notice, never silently.
- The bump procedure is one reviewed commit per image line here, in
  the workflow files, and in this table, then one green CI run
  before the old image ages out.

## Strict CI policy (owner mandate 2026-09-02)

Warnings are NOT ignored. Any rustc/cargo warning during a CI build
fails the build — same severity as a hard error. This keeps the build
output clean and forces every contributor to fix warnings before merge,
not "later" (later never comes).

### How it is enforced

1. **Global `RUSTFLAGS: "-D warnings"` env** at the top of `ci.yml`
   applies to every job that does not override `RUSTFLAGS`. `-D warnings`
   is the rustc flag that promotes every warning to a hard error.
2. **Global `RUSTDOCFLAGS: "-D warnings"` env** covers `cargo doc`
   failures (rustdoc emits its own warnings for broken intra-doc
   links, missing `#[doc]` attributes, etc.).
3. **Per-job `RUSTFLAGS` overrides re-append `-D warnings`** — the
   macos (`-C target-cpu=native`), linux v3/v4 matrix
   (`-C target-cpu=x86-64-v3`/`-v4`), and windows (`-C target-cpu=x86-64`)
   build jobs each set their own `RUSTFLAGS` env (which REPLACES the
   global one), so each override string has `-D warnings` appended
   to preserve strictness alongside the target-cpu tuning.
   The maintenance workflow's alias validation build
   (`pro-linux-amd64-v3-musl`) carries the same step-level override
   (night-dragon-maintenance-11): cargo precedence gives the
   `RUSTFLAGS` env shadow over the alias's `--config build.rustflags`,
   so a bare global env silently drops the alias's target-cpu token
   and build.rs rejects the claimed x86-64-v3 baseline
   (missing avx2,bmi2,fma). The env REPLACES, never merges.
4. **`scripts/ci/ci-strict-build.sh` wrapper** — a belt-and-suspenders
   post-build scanner. Every `cargo build` invocation in a bash-shell
   CI step runs through this wrapper, which:
   - Captures the full cargo output to a temp log.
   - Scans for lines matching `^(warning|error)(\[|:)` (the standard
     rustc/cargo diagnostic prefixes).
   - If ANY warning or error line is found, OR cargo exited non-zero,
     prints a `FAILED CI BUILD` summary block listing every
     warning/error line, then exits 1.
   - This makes the failure immediately visible at the bottom of the
     step log without scrolling through thousands of compilation lines.
   - pwsh-shell build steps (windows) cannot use the bash wrapper, so
     they rely on `RUSTFLAGS` alone — strictness is still enforced,
     just without the pretty summary block.
   - The scan is a build-lane check only: a `test`/`nextest` lane is
     verdict-by-exit-code (night-dragon-maintenance-12) — the harness
     echoes captured test output verbatim and a hostile-input battery
     legitimately prints diagnostic-looking `error: ...` lines, so a
     line-scan would fail a fully green suite. Compile warnings on a
     test lane stay hard-denied by the `RUSTFLAGS` env.

### What this means for contributors

A PR that introduces a new warning (unused import, dead code, missing
`#[doc]` link, clippy lint, etc.) will fail CI. Fix the warning before
pushing — do not suppress with `#[allow(...)]` unless there is a
documented reason in the commit message and a follow-up issue.

The local equivalent: `./scripts/build.sh check-all` runs
`cargo clippy -- -D warnings` (clippy is already strict pre-v80.0.0-beta.1).
To check `cargo build` locally with the same strictness as CI:

```bash
RUSTFLAGS="-D warnings" cargo build --profile dev --locked
# or via the wrapper:
bash scripts/ci/ci-strict-build.sh -- build --profile dev --locked
```

## Release channels (tag conventions)

One classification law (night-dragon-maintenance-3): the FIRST hyphen
after the version makes the tag a pre-release — no channel enumeration,
any suffix is legal.

- `vX.Y.Z-<suffix>` (e.g. `vX.Y.Z-beta.1`, `vX.Y.Z-example.1`) -> GitHub **prerelease** + crates.io publish
- `vX.Y.Z` -> GitHub **normal release** (eligible for Latest) + crates.io publish

### Commit + tag pushed together (NIGHT-improve-1)

The documented release recipe is `git push origin main vX.Y.Z` — commit
and tag in one push. Before NIGHT-improve-1 that raced: the
tag-triggered workflows (release.yml, crates-io.yml) started building
and publishing while the branch CI (`ci.yml`) was still running the
same SHA, so a broken commit could ship a release — and a bad crates.io
version (irreversible) — before CI passed judgment. Both tag pipelines
now open with a `ci_gate` job (`scripts/ci/wait-for-ci.sh`) that
polls the Actions API until the `ci.yml` push-run for the exact tagged
SHA completes, then requires `conclusion=success` before any build or
publish step runs. A cancelled or failed CI blocks the release with a
recovery hint; a SHA whose `ci.yml` push-run never appears within a
90 s grace window passes the gate on the same leniency (a release
practiced off the normal push path — an amended history, a rebase —
is not held hostage by a run that will never exist). Cost: the
release serializes behind CI (total wall time = CI + release instead
of `max(CI, release)`).

### Infra-failure carve-out (NIGHT-dinner-1)

GitHub's own infrastructure fails sometimes: a release-asset URL
answering 500 mid-download (observed in the owner's fleet: the shfmt
install step, `curl: (22)`, the run dying before a single gate
executed), the shfmt version resolve answering 403 after the shared
runner IP spent its unauthenticated API pool (gate-keepers run 926:
seven `curl: (22)` lines, the step dead before a single gate ran), a
runner evicted mid-job, a workflow that never started. A
red gate that is GitHub's fault must never read as a code fault — and
an irreversible release or crates.io publish must not stall on it.
The mitigation is layered, each layer aimed at an observed failure
class:

1. **The curl retry contract** (`--retry 6 --retry-all-errors
   --retry-delay 10 --retry-max-time 300 --connect-timeout 15`, with
   `-f` wherever a response body must not masquerade as a file) rides
   every tool download in the workflows: the shfmt version resolve +
   binary download (cosmic-dragon-guard.yml), both rustup.rs downloads
   (ci.yml's FreeBSD lane, release.yml's FreeBSD lane), and the
   crates.io idempotency probe (crates-io.yml — a flaky 5xx there
   reads "not published", falls through to `cargo publish`, and dies
   as a duplicate-version error: an infra flake perfectly disguised as
   a code failure). Without
   `--retry-all-errors`, curl's `--retry` refuses exit-22 re-attempts
   (the class `--fail` produces from a 5xx); without `-f`, a 5xx error
   page lands in the file and dies later inside tar/shfmt with a
   misleading error.
2. **apt rides its own retry knob** (`-o Acquire::Retries=5`) on
   every `apt-get update`/`install` in the workflows (ci.yml,
   release.yml, cosmic-dragon-guard.yml) — a flaky mirror fetch must
   not read as a code failure.
3. **The ci_gate itself classifies before blocking**
   (`scripts/ci/wait-for-ci.sh`): on a red waited run it fetches
   the failed jobs' logs and hunts known infra signatures (curl
   transport errors, 5xx texts, download faults, DNS/route failures,
   runner eviction, apt fetch faults). When every failed job carries
   one it requests one re-run of the failed jobs (the job carries
   `permissions: actions: write` — the ephemeral `github.token` can
   re-run this repo's CI and nothing else) and keeps polling, up to
   `WAIT_INFRA_RETRIES` (default 2) times. Safety property:
   classification only ever buys a re-run — a real code failure fails
   the re-run too, burns the budget, and blocks exactly as before;
   unfetchable logs block (never auto-retry what cannot be seen).
4. **User-facing downloads carry the same contract**: the README
   install snippet's `curl_flags` (which gains
   `--retry-all-errors`) — a transient GitHub-side 5xx must not fail
   a user's install either.
5. **The api.github.com resolve rides the run's token**
   (cosmic-dragon-guard.yml): unauthenticated reads of
   `api.github.com` share the 60 req/hour per-IP pool on the
   hosted-runner egress, so a busy pool answers 403 to the shfmt
   version resolve — and a quota outlives the 300 s retry window, so
   the retry contract alone cannot clear it (observed: gate-keepers
   run 926, seven `curl: (22)` lines, zero gates executed). The
   resolve now sends the run's ephemeral `GH_TOKEN` as the Bearer
   header plus the `X-GitHub-Api-Version` date header, lifting the
   cap to the authenticated 1,000 req/hour; `persist-credentials`
   stays false and no standing secret is added. The binary download
   keeps its bare curl on purpose: it redirects onto the release
   CDN, and an Authorization header forwarded across that redirect
   can taint the signed asset URL.

## crates.io publishing

The crate is published by `crates-io.yml` on every owner-pushed `v*` tag
(stable and pre-release both trigger). One-time setup: create a
crates.io API token (Account Settings -> API Tokens; the
`publish-new` scope is enough) and add it as the `CRATES_IO_TOKEN`
repository secret (Settings -> Secrets and variables -> Actions).

Workflow safety properties: it fails fast if the tag does not match
`Cargo.toml`'s version, skips the upload when the version is already on
the registry (re-pushed tags / re-runs stay green), and publishes with
`--locked` so the shipped dependency tree is exactly the tagged
`Cargo.lock`. Users install with `cargo install cosmostrix` (see README
-> Installation).

## Build matrix (release.yml)

Linux x86_64 static musl (`v3`, `v4` — the night-dragon-maintenance-6 pair), macOS aarch64, Windows x86_64, Windows aarch64, FreeBSD amd64 (native on the release lane), Android aarch64 (cross-compiled). The PGO nitro release packages are retired (night-dragon-maintenance-T1); the nitro build remains a local capability (`./scripts/build.sh pgo`).

Linux x86_64 baselines: `v3` = `-C target-cpu=x86-64-v3` + musl static, `v4` = `-C target-cpu=x86-64-v4` + musl static (the shipped static pair). v1/v2 were dropped in v10.0.0 (modern CPUs support v3).

## Packaging output

Each build produces `cosmostrix-<tag>-<platform>.tar.gz` + `.sha512sum` (+ `.zip` + `.sha512sum` for Windows). Archive contains `cosmostrix` binary, `README.md`, `LICENSE`.

Verify a download:

```bash
sha512sum -c cosmostrix-vX.Y.Z-linux-amd64-v3-musl.tar.gz.sha512sum
```

## Version bump

Single source of truth: `Cargo.toml` `[package] version`. Every other active version reference is derived from it — via `env!("CARGO_PKG_VERSION")` at compile time, or `./scripts/dev/version-to.sh` for files that must contain a literal version string.

### Bump + build

```bash
./scripts/dev/version-to.sh X.Y.Z        # bump across all active files
./scripts/build.sh release           # build a release binary
./scripts/build.sh pgo --auto        # or a PGO nitro build
./scripts/build.sh version-sync      # verify all version refs agree (no build)
```

If the repo is already at the requested version, `version-to.sh` is a no-op.

### What `version-to.sh` updates

```bash
./scripts/dev/version-to.sh X.Y.Z
git diff
git commit -m "chore: bump version to vX.Y.Z"
git tag vX.Y.Z
git push origin main vX.Y.Z
```

The script updates:

- `Cargo.toml` (package version)
- `Cargo.lock` (root package version only)
- `README.md` (the `TAG="vX.Y.Z"` install snippet)
- every ride-along crate manifest under the repo root (night-cafe-mclaren-1: each `[package]` manifest other than the primary `Cargo.toml` - `pgo-runner`, `cosmostrix-fuzz`, and any crate added tomorrow, wherever it lives - follows the root's version instead of shipping a drifting label; discovery is dynamic via `scripts/lib/ridealong.sh`, so a new `Cargo.toml` is adopted by the next bump and caught by `version-sync` with no script edit; there is no birth-version courtesy - a stale 0.0.0/0.1.0 label beside a v100 binary fails the check)
- each ride-along crate's `Cargo.lock` (the name-anchored crate entry, manifest value only; a crate that has never been locked has no entry to move and warns instead)
- `CHANGELOG.md` (the release ledger: a bare `vX.Y.Z` line under `## Released`, newest first - the section is created above `## Unreleased` on the first bump, pre-release and stable alike; every write verifies in place - a line that does not land inside the section restores the file and fails the bump)
- `docs/workflow/ABOUT_CI.md` (the `TAG="vX.Y.Z"` install snippet, if present)

Historical CHANGELOG narrative is never rewritten (night-improve-9): the ledger lane only appends the bare release line under `## Released`. It runs as a verified pre-flight (the zelynic NIGHT-bump-1 port, `scripts/lib/changelog-ledger.sh`): a missing file or a missing `## Unreleased` anchor warns and writes nothing; a release line stranded outside `## Released` heals in place; a foreign ledger shape (duplicated headings, foreign content inside the section, a lost spacer) refuses the bump loudly; a stale-tree downgrade refuses unless `--force` records the reset. Per-era archive files stay a manual cut, and workflow files are audited for hardcoded versions (workflows should derive versions from `GITHUB_REF_NAME`).

`version-to.sh` accepts both stable (`X.Y.Z`) and pre-release
(`X.Y.Z-<suffix>` — the hyphen after the patch makes it a pre-release,
no channel enumeration) versions; the tag for a release is created
manually by the owner
(`git tag vX.Y.Z`), and `git push origin main vX.Y.Z` (commit and tag
together) is safe — the tag pipelines wait for the branch CI on the
tagged SHA via the NIGHT-improve-1 gate.

The `--force` flag records a deliberate release-line reset: the new
version takes the ledger's top position while sorting below the
current top (a bump below the ledger's top refuses without it).

Verify the current version without changes:

```bash
./scripts/dev/version-to.sh --check X.Y.Z
```

## CI fail-fast guard

CI runs `./scripts/build.sh version-sync` as a dedicated job **before** any Rust build, so a version desync fails the pipeline in seconds. `scripts/gates/check-version-anti-patterns.sh` blocks re-introduction of hardcoded version assertions in `src/`. The compile-time guard in `test/docs_tests/metadata.rs` asserts `Cargo.toml` and the README install tag agree with `env!("CARGO_PKG_VERSION")`.

## Supermassive (runtime E2E, night-improve-7)

`supermassive.yml` is the zelynic supermassive lineage scaled to a userspace TUI: no micro-VM, no container leg, no eBPF leg - the runtime contract of a renderer is byte sequences on a tty, so the battery runs the binary under a REAL pseudo-terminal instead of a guest kernel. Since night-T-1 (the owner's five-minute law, 2026-11-11) the workflow is an artifact relay: `build_musl` compiles the `pro-linux-amd64-v3-musl` release shape once (the same from-source law - named alias, `--locked`, the step-level RUSTFLAGS contract) and every battery leg downloads that binary instead of repeating the compile; each battery leg now targets five minutes or less. The jobs:

- `pty_smoke` (every push): six legs through `scripts/supermassive/pty_smoke.py` (transport: `pty.fork`, full byte capture, internal watchdog budget) and `scripts/supermassive/pty_assert.py` (byte assertions over named sequences). The three quit paths are each proven end to end: the `--duration` deadline exit, the `q` quit key delivered as live tty input, and SIGTERM graceful shutdown (SIGINT is deliberately not a quit signal since the bug-15 follow-up). Every leg asserts the restore tail (alt-screen leave, mouse/paste/focus disables) that the unit suite can only check on synthetic strings.
- `musl_compile` + `musl_shards` (every push, the night-T-1 shape): one compile job builds the whole workspace test battery into a `cargo nextest archive` under `x86_64-unknown-linux-musl`, then four parallel shards download the archive and execute it with `--partition count:N/4` - partitioning splits execution, not compilation, so no shard pays the compile again. The static musl artifact `release.yml` ships (`pro-linux-amd64-v3-musl`) was built but never executed by CI before this leg existed.
- `soak` (every qualifying push since night-improve-10; the weekly cron was removed because it rendered the job as a permanent "(push) Skipped" row on every code commit and detached each dataset point from the commit that produced it): a single 240 s render (night-T-1 trimmed the 300 s window so the whole leg - artifact download, render, ceiling check - fits the five-minute target; the dataset stays longitudinal) with VmRSS sampled every 10 s into the step summary. The bound is an anti-runaway ceiling (peak under 1.5 GB; the 25 s debug calibration read a flat 9.5 MB), not a performance claim.
- `syscall_floor` + `wakeup_floor` + `emission_floor` (every push): the ledger family on the release shape. `syscall_floor` proves exactly one `write()` per drawn frame under strace; `wakeup_floor` pins the whole-frame budget (one blocking wait, one bounded probe, zero sleeps/yields/inputs, wake precision) with per-TID attribution; `emission_floor` (night-frontier-Z9-C) runs the release binary on a real pty, splits the stream into the synchronized frames, and asserts the emission identity - every frame carries at least its changed cells' payload, the style bridges, and the trailing reset - plus calibrated overhead bands, with injection teeth (bloated and reset-less synthetic frames must FAIL the same checker).
- `torture` (every push, night-dragon-maintenance-4 owner directive - the exacting server-simulation leg): `scripts/supermassive/torture.py` runs five hostile load shapes under a real pty and asserts the contracts hold UNDER ATTACK, not merely on a quiet bench: a 10 Hz `TIOCSWINSZ` resize hammer across extreme sizes (1x1 to 300x90), a ~200 writes/second junk-byte flood the `q` quit path must win through, a signal leg pinning the shipped contract in two sessions since night-dragon-maintenance-5 (SIGINT is deliberately unhandled and kills by default disposition at the mark; a clean session shuts down gracefully on SIGTERM with the full restore tail), a live-reload config churn mixing valid and type-broken edits at 5 Hz against the safepath-whitelisted default config path (the lazy event catch must apply valid edits and reject broken ones without dying), and twelve randomized-size restart sessions. Restore tails are asserted through the same `pty_assert.py` SEQ_TABLE grammar; every checked fact lands a MASS-RESULT row and the Verdict fails on any FAIL row. The harness was smoke-proven 5/5 against a contract-stub renderer before landing.

The color downgrade battery rides inside `pty_smoke` as three env legs (NO_COLOR, TERM=dumb, TERM=xterm). The assertions pin the calibrated runtime contract: TERM=dumb is the strongest downgrade (no color, no alternate screen at all, restore-without-alt-screen still emitted); NO_COLOR renders the grayscale indexed range (232-243) with chromatic direct-color forbidden; TERM=xterm renders basic 16-color SGRs only. Relay rows (`MASS-RESULT`) and the per-job verdict mirror the zelynic sentinel shape, and every job appends its rows to the run step summary so the Actions history reads as the dataset.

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
