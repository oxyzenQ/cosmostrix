#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR Commercial
# PLATFORM: UNIX-only (Linux, macOS, BSD). Optimal for Unix-like
#   systems only; not for Windows cmd.exe or PowerShell (use WSL or
#   Git Bash on Windows).
#
# Pre-commit gatekeeper script for cosmostrix.
# Runs all non-code linters/checks before allowing a commit.
#
# Usage:
#   ./scripts/gate-keepers.sh           # Run all checks
#   ./scripts/gate-keepers.sh --fix    # Run with auto-fix where possible
#
# Python bytecode guard (night-dragon-maintenance-T1): the checks below
# shell out to python3 repeatedly (tomllib TOML validation, the
# scripts/gates/*.py audits, ruff). PYTHONDONTWRITEBYTECODE=1 keeps
# them from writing __pycache__/ bytecode caches into the source tree;
# when tooling runs as root those caches are root-owned and later block
# a normal user's rm -rf of the checkout. See KNOWN_ISSUES.md.
export PYTHONDONTWRITEBYTECODE=1
#
# Checks performed (exclude Rust core code — use `cargo clippy` for that):
#   1.  Shell scripts (strict triad):
#         1a. bash -n   — syntax check (fast fail-fast pre-filter)
#         1b. shellcheck — static analysis (default rule set)
#         1c. shfmt -d  — canonical formatting (tabs, function braces
#             on own line, case branches expanded); --fix-all runs
#             `shfmt -w` to auto-canonicalize
#   2.  yamllint on all .yml/.yaml files
#   3.  actionlint on all .github/workflows/*.yml
#   4.  TOML syntax validation (python3 tomllib)
#   5.  markdownlint on all .md files
#   6.  codespell on all text files
#   7.  SPDX license header check
#   8.  LOC guard (800-line hard cap on .rs files, per src/RULES_LOC.md)
#   9.  Rust version sync check
#  10.  Documentation disclaimer check (the "source code is truth,
#       cross-check before relying" disclaimer sits at the BOTTOM of
#       every living .md file - placement law, never mid-file)
#  11.  Symbol-only output guard (v80.0.0-beta.2 owner rule — no icon
#       glyphs anywhere in src/test/scripts output surfaces; ASCII
#       symbols only: "!" = warning, "OK"/"+" = pass, "X"/"-" = fail;
#       test/ joined the scan scope in NIGHT-hunter-5)
#  12.  Comment style guard (2026-09-04 owner rule — no decorative
#       markdown emphasis, bold/italic asterisk markers, in any comment
#       type; comments are plain prose, see docs/COMMENT_STYLE.md;
#       covers src/ AND the mirrored test/ tree since NIGHT-hunter-5)
#  13.  Language audit (2026-09-11 owner rule, NIGHT-depthtest-2 —
#       pure English: commit messages, comments, strings, docs and
#       diagnostics; scripts/gates/language_audit.py classifies functional
#       glyph data, math notation and unicode-stress fixtures as kept)
#  14.  File permission guard (2026-09-13 owner rule — git-tracked
#       files 644, tracked executables and directories 755, shebang
#       parity; scripts/gates/check-permissions.sh, --fix-all chmods)
#  15.  Emoji sweep (2026-09-14 owner rule, NIGHT-hunt-48 — repo-wide:
#       no emoji-class codepoints in ANY tracked text file, not just
#       docs; strict detector scripts/gates/emoji-audit.py, exit 1 on hits;
#       fail classes mirror the RULES.md Output Glyph Policy blocks)
#  16.  CI path-filter hygiene (2026-09-24 owner rule, NIGHT-boost-1 —
#       workflow paths/paths-ignore entries that point inside a
#       directory must be globs ('scripts/**'), never hardcoded
#       filenames ('scripts/example.sh') that rot on rename;
#       scripts/gates/check-ci-path-filters.py, root-level files exempt)
#  17.  Scripts LOC guard (2026-09-24 owner rule, NIGHT-lts-1 — every
#       .sh/.py under scripts/ at any depth stays at or below 1000
#       gross lines; scripts/gates/check-scripts-loc.sh mirrors check 8's
#       marker-exemption semantics for shell and Python)
#  18.  Name-case rule (owner mandate, NIGHT-dinner-2 —
#       scripts/gates/check-name-case.py: the project name is
#       lowercase cosmostrix in every context, paths included; the
#       uppercase survivors are the identifier family (COSMOSTRIX_*
#       environment variables, the COSMOSTRIX-* markers), the
#       all-caps banner titles heading the scripts/ gate files, and
#       the all-caps display banners the binary prints. Every
#       tracked file and path is scanned — nothing excluded, the
#       archive included — and any other casing fails the push.
#       (Supersedes the old section 6c naming check, which caught
#       one casing, exempted the archive, and never looked at
#       paths.)
#  19.  Release-notes shape contract (zelynic NIGHT-dinner-26
#       lineage, dinner-11 — scripts/gates/check-release-notes-
#       shapes.sh): the release-body generator is re-executed
#       through its real positional CLI against a hermetic temp
#       git repo for every documented invocation shape — stable
#       (PREV == LAST_STABLE, single range), pre-release (WARNING
#       alert), dual range (both distances), initial release
#       (present-but-empty optional args, the legal-empty class
#       zelynic's v11.0.0 stable publish died on), and the
#       missing-argument usage error.
#  20.  Actions-pin health (night-improve-8, zelynic NIGHT-improve-
#       39/40 lineage — scripts/gates/check-actions-pins.sh): every
#       `uses:` pin in .github/workflows/*.yml is read against the
#       upstream release surface; the estate's float-on-major-tag
#       policy gets its automated seat. Warn default (advisory):
#       behind prints the classified table, the gate proceeds.
#       Strict (git config cosmostrix.actionsHealthCheck strict)
#       blocks on a KNOWN-stale verdict only. Auto heals via
#       scripts/ci/actions-version-sweep.sh --apply, stages
#       .github/workflows/, and fails the gate once for review.
#       Every remote-fact skip (offline, quota, overrun,
#       unparsable) stays a skip, never a block; verdicts cache
#       under $GIT_DIR/cosmostrix/ keyed on the workflows hash with
#       a 6h TTL, so a warm run costs zero API calls.
#
#  21.  Hype-vocabulary rule (owner mandate, night-dragon-maintenance-5
#       — scripts/gates/check-hype-words.py): the grandiose-claim
#       family named in docs/BRANDING.md section 6 fails the push in
#       every tracked file except the frozen records and the law's
#       own home doc. The banned token list lives only in the
#       BRANDING fence and the gate parses it at runtime, so the
#       list is never duplicated in code. Owner rationale: an
#       unverifiable superlative reads as bluster to every AI agent
#       and skeptic that cannot self-verify it, and invites the
#       toy-project dismissal; the measured properties underneath
#       earn the respect instead. "masterclass" and "curiosity"
#       stay, by name.
#  22.  Release-ledger shape (night-bump-1 port, zelynic lineage -
#       scripts/gates/check-release-ledger.sh): the CHANGELOG.md
#       release ledger is a machine-checked shape, not prose the
#       owner's eyes re-audit. One '## Released' heading above one
#       '## Unreleased', the blank spacer under the heading, only
#       bare vX.Y.Z version lines inside, no version line stranded
#       outside the section (the fatal class the v80.0.x bump rode
#       into zelynic's ledger), no duplicate release lines. The
#       bump's writer verifies its own writes in place; this gate
#       catches hand-edit drift between bumps.
#  23.  Unsafe census pin (night-frontier-Z5c —
#       scripts/gates/unsafe-census.py): the unsafe surface is a
#       closed, audited list pinned line-by-line (61 lines across 17
#       OS-boundary files at the Z5c SHA), and the engine render core
#       (chroma, crystal, cosmic cloud/frame/runtime) carries
#       forbid(unsafe_code) at build time. Growth, shrinkage or a new
#       file on the surface is a finding - the surface can only change
#       on purpose.
#  24.  Scope census pin (night-frontier-Z6 —
#       scripts/gates/scope-census.py): the never-be contract is
#       enforced, not declared. The direct dependency manifest is
#       pinned exactly (twelve runtime crates and two test-only dev
#       crates, all local-capability), src/ is swept zero-tolerance
#       for the capability markers each forbidden identity needs
#       (sockets, embedded network stacks, audio backends, windowing
#       toolkits, dynamic-library loaders, ML runtimes), and the
#       process::Command census is pinned to its two sanctioned sites.
#       A dependency, capability marker or child-process site that
#       crosses the README's never-be contract is a finding - the
#       contract can only change on purpose.
#  25.  Lock census pin (night-frontier-Z6 —
#       scripts/gates/lock-census.py): the 2026-08-20 arrayref attack
#       landed as a trusted crate growing a NEW dependency on a
#       freshly-published payload crate, inside the window before any
#       advisory existed. The census closes that gap structurally:
#       Cargo.lock's crate-name surface (121 names across 124 package
#       entries at the pin SHA) is a closed, audited list - a new
#       crate name, a new version line of a known name, or any member
#       of the named attack family is a finding the moment it reaches
#       the lock, advisory or no advisory. The lock's structure can
#       only change on purpose.
# Exit codes:
#   0 = all checks passed
#   1 = one or more checks failed
#
#   The summary prints passed / failed / skipped, and skipped gates
#   are listed by name: a check whose tool is absent in this seat
#   did not run here, and a partial run must never masquerade as a
#   full one (night-dragon-maintenance-7, the zejtron/zelynic
#   verdict port). Exit codes are unchanged - the local seat stays
#   usable on minimal machines, and the CI wholesale seat
#   (cosmic-dragon-guard.yml, which installs every pinned tool)
#   stays the enforcer.

set -euo pipefail

# ── Colors ─────────────────────────────────────────────────────────────────
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

PASS=0
FAIL=0
SKIP=0
FIX_MODE=false
# The verdict port (night-dragon-maintenance-7, zelynic
# night-dragon-maintenance-10 lineage): a summary that counts only
# passes and failures absorbs a skipped gate into silence - the
# zelynic night-dragon-maintenance-9 false green (markdownlint
# absent locally, seventeen violations counted only in CI) was
# exactly that shape. Every skipped or failed gate is recorded by
# name and the summary prints both lists, so a partial run can
# never masquerade as a full one.
SKIPPED_SECTIONS=()
FAILED_SECTIONS=()

if [[ "${1:-}" == "--fix" || "${1:-}" == "--fix-all" ]]; then
	FIX_MODE=true
fi

info() { echo -e "${GREEN}[PASS]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
# A skipped gate is a gate that did not run in this seat -
# tallied and named in the summary, never silently absorbed into
# a pass line. The CI wholesale seat installs every pinned tool
# and runs every section on every push, so anything skipped here
# is still enforced somewhere.
skip() {
	warn "$1"
	SKIP=$((SKIP + 1))
	SKIPPED_SECTIONS+=("$1")
}
fail() {
	echo -e "${RED}[FAIL]${NC} $1"
	FAIL=$((FAIL + 1))
	FAILED_SECTIONS+=("$1")
}
header() {
	echo ""
	echo "── $1 ──"
}

# ── 1. Shell scripts (strict triad: bash -n + shellcheck + shfmt -d) ───────
# Resolve the .sh file list once and reuse across the three sub-checks.
# Excludes .git and target/ trees; .git is repo metadata, target/ is build
# output (vendor-generated scripts there are not our concern).
SHELL_FILES=$(find . -name '*.sh' -not -path './.git/*' -not -path './target/*' 2>/dev/null)

# ── 1a. bash -n (syntax check) ─────────────────────────────────────────────
# Fast-fail pre-filter: if bash itself rejects the syntax, there is no
# point running shellcheck or shfmt — the file is not parseable. This
# catches unbalanced quotes/braces/heredocs in milliseconds, before the
# slower static-analysis tools even start.
header "bash -n (syntax)"
if [ -n "$SHELL_FILES" ]; then
	BASHN_ERR=0
	# shellcheck disable=SC2086 # word splitting is intentional for file list
	for f in $SHELL_FILES; do
		if ! bash -n "$f" 2>&1; then
			fail "bash -n: syntax error in $f"
			BASHN_ERR=$((BASHN_ERR + 1))
		fi
	done
	if [ "$BASHN_ERR" -eq 0 ]; then
		info "bash -n: all .sh files syntax-clean"
		PASS=$((PASS + 1))
	fi
else
	info "bash -n: no .sh files found"
	PASS=$((PASS + 1))
fi

# ── 1b. shellcheck (static analysis) ───────────────────────────────────────
header "shellcheck"
if command -v shellcheck >/dev/null 2>&1; then
	if [ -n "$SHELL_FILES" ]; then
		# shellcheck disable=SC2086 # word splitting is intentional for file list
		if shellcheck ${SHELL_FILES} 2>&1; then
			info "shellcheck: all .sh files pass"
			PASS=$((PASS + 1))
		else
			fail "shellcheck: errors found in .sh files"
		fi
	else
		info "shellcheck: no .sh files found"
		PASS=$((PASS + 1))
	fi
else
	skip "shellcheck not installed — skipping (apt-get install shellcheck)"
fi

# ── 1c. shfmt -d (format check) ────────────────────────────────────────────
# Canonical style is shfmt's default: tab indent, function braces on
# their own line, case branches expanded. --fix-all runs `shfmt -w` to
# auto-canonicalize; the diff is then empty on the next run.
header "shfmt -d (format)"
if command -v shfmt >/dev/null 2>&1; then
	if [ -n "$SHELL_FILES" ]; then
		# shellcheck disable=SC2086 # word splitting is intentional for file list
		if shfmt -d ${SHELL_FILES} 2>&1; then
			info "shfmt: all .sh files formatted"
			PASS=$((PASS + 1))
		else
			if $FIX_MODE; then
				# shellcheck disable=SC2086 # word splitting is intentional for file list
				if shfmt -w ${SHELL_FILES} 2>&1; then
					info "shfmt: auto-canonicalized (review $(git diff))"
					PASS=$((PASS + 1))
				else
					fail "shfmt: auto-format failed (review errors above)"
				fi
			else
				fail "shfmt: .sh files not formatted (run with --fix-all to auto-format)"
			fi
		fi
	else
		info "shfmt: no .sh files found"
		PASS=$((PASS + 1))
	fi
else
	skip "shfmt not installed — skipping (https://github.com/mvdan/sh)"
fi

# ── 2. Yamllint ────────────────────────────────────────────────────────────
header "Yamllint"
if command -v yamllint >/dev/null 2>&1; then
	# CI parity (2026-08-30 lesson): .github/** must pass the repo
	# .yamllint config — the same one CI enforces
	# (line-length max 200 included). The old relaxed-only inline
	# config hid a 216-char line in crates-io.yml for three pushes.
	GITHUB_YAML=$(find .github -name '*.yml' -o -name '*.yaml' 2>/dev/null)
	OTHER_YAML=$(find aur .cargo -name '*.yml' -o -name '*.yaml' 2>/dev/null)
	YAML_OK=0
	if [ -n "$GITHUB_YAML" ]; then
		# shellcheck disable=SC2086 # word splitting is intentional for file list
		yamllint -c .yamllint ${GITHUB_YAML} 2>&1 || YAML_OK=1
	fi
	if [ -n "$OTHER_YAML" ]; then
		# aur/.cargo are not linted by CI; keep the relaxed inline
		# config for them.
		# shellcheck disable=SC2086 # word splitting is intentional for file list
		yamllint -d "{extends: default, rules: {line-length: disable, document-start: disable, truthy: disable}}" ${OTHER_YAML} 2>&1 || YAML_OK=1
	fi
	if [ "$YAML_OK" -eq 0 ]; then
		info "yamllint: all YAML files pass (.github under repo config, aur/.cargo relaxed)"
		PASS=$((PASS + 1))
	else
		fail "yamllint: errors found in YAML files"
	fi
else
	skip "yamllint not installed — skipping (pip install yamllint)"
fi

# ── 3. Actionlint ──────────────────────────────────────────────────────────
header "Actionlint"
if command -v actionlint >/dev/null 2>&1; then
	if actionlint .github/workflows/*.yml 2>&1; then
		info "actionlint: all workflow files pass"
		PASS=$((PASS + 1))
	else
		fail "actionlint: errors found in workflow files"
	fi
else
	skip "actionlint not installed — skipping (go install github.com/rhysd/actionlint/cmd/actionlint@latest)"
fi

# ── 4. TOML Syntax ─────────────────────────────────────────────────────────
header "TOML Syntax"
if command -v python3 >/dev/null 2>&1; then
	TOML_ERR=0
	while IFS= read -r -d '' f; do
		if ! python3 -c "import tomllib, sys; tomllib.load(open(sys.argv[1], 'rb'))" "$f" 2>/dev/null; then
			echo -e "${RED}INVALID TOML: ${f}${NC}"
			TOML_ERR=$((TOML_ERR + 1))
		fi
	done < <(find . -name '*.toml' -not -path './target/*' -not -path './.git/*' -print0 2>/dev/null)
	if [ "$TOML_ERR" -eq 0 ]; then
		info "TOML: all .toml files valid"
		PASS=$((PASS + 1))
	else
		fail "TOML: ${TOML_ERR} file(s) have syntax errors"
	fi
else
	skip "python3 not installed — skipping (TOML syntax unchecked)"
fi

# ── 5. Markdownlint ────────────────────────────────────────────────────────
header "Markdownlint"
if command -v markdownlint >/dev/null 2>&1 || command -v npx >/dev/null 2>&1; then
	MD_LINT="markdownlint"
	if ! command -v markdownlint >/dev/null 2>&1; then
		MD_LINT="npx --yes markdownlint-cli"
	fi
	# shellcheck disable=SC2086 # MD_LINT may contain spaces (npx --yes ...)
	if $MD_LINT --config .markdownlint.yaml '**/*.md' --ignore 'docs/archive/**' --ignore 'target/**' --ignore '.git/**' 2>&1; then
		info "markdownlint: all .md files pass"
		PASS=$((PASS + 1))
	else
		if $FIX_MODE; then
			warn "markdownlint: auto-fixing..."
			# shellcheck disable=SC2086 # MD_LINT may contain spaces
			$MD_LINT --fix --config .markdownlint.yaml '**/*.md' --ignore 'docs/archive/**' --ignore 'target/**' --ignore '.git/**' 2>&1 || true
			info "markdownlint: fixed (review changes)"
			PASS=$((PASS + 1))
		else
			fail "markdownlint: errors found in .md files (run with --fix to auto-fix)"
		fi
	fi
else
	skip "markdownlint not installed — skipping (npm install -g markdownlint-cli)"
fi

# ── 6. Codespell ──────────────────────────────────────────────────────────
header "Codespell"
if command -v codespell >/dev/null 2>&1; then
	if codespell --config .codespellrc . --skip '.git,target,*.lock,Cargo.lock' 2>&1; then
		info "codespell: no spelling errors"
		PASS=$((PASS + 1))
	else
		# Deliberately NOT auto-fixed even under --fix-all: codespell -w
		# would rewrite identifiers, ASCII art, and URLs where apparent
		# misspellings are intentional (see .codespellrc ignore history).
		if $FIX_MODE; then
			fail "codespell: spelling errors found (never auto-fixed - review manually)"
		else
			fail "codespell: spelling errors found"
		fi
	fi
else
	skip "codespell not installed — skipping (pip install codespell)"
fi

# ── 6b. Python lint (ruff) ─────────────────────────────────────────────────
# Parity with the CI job "Project lint (codespell + ruff)"
# (.github/workflows/ci.yml -> project_lint). Before this check existed,
# python files passed gate-keepers locally but failed that CI job - the
# gatekeeper was not a faithful pre-commit proxy. Runs the exact two
# commands the CI job runs. NIGHT-hunt-47-depthbore: the glob widened
# from maxdepth 1 to the whole scripts/ tree (recursive, mirroring the
# .sh convention above) so scripts/depth/*.py cannot escape the
# gate just by living in a subdirectory.
header "Python lint (ruff)"
PY_FILES=$(find scripts -name '*.py' -not -path '*/target/*' 2>/dev/null)
if [ -n "$PY_FILES" ]; then
	if command -v ruff >/dev/null 2>&1; then
		RUFF_OK=0
		if $FIX_MODE; then
			# Auto-fix: apply lint fixes (safe rules only) + format.
			# shellcheck disable=SC2086 # word splitting is intentional for file list
			if ! ruff check --fix ${PY_FILES} 2>&1; then
				fail "ruff check: unfixable python lint errors remain (fix manually)"
				RUFF_OK=1
			fi
			# shellcheck disable=SC2086 # word splitting is intentional for file list
			ruff format ${PY_FILES} 2>&1 || true
		else
			# shellcheck disable=SC2086 # word splitting is intentional for file list
			if ! ruff check ${PY_FILES} 2>&1; then
				fail "ruff check: python lint errors found (auto-fixable via --fix-all)"
				RUFF_OK=1
			fi
			# shellcheck disable=SC2086 # word splitting is intentional for file list
			if ! ruff format --check ${PY_FILES} 2>&1; then
				fail "ruff format: python files not formatted (auto-fixable via --fix-all)"
				RUFF_OK=1
			fi
		fi
		# CI parity guard: ruff's EXE001 flags shebang'd files that lack the
		# executable bit. Same rule, checked locally so the gatekeeper
		# catches it before CI does (incident run #1484).
		# shellcheck disable=SC2086 # word splitting is intentional for file list
		for py in ${PY_FILES}; do
			if head -n 1 "$py" | grep -q '^#!' && [ ! -x "$py" ]; then
				if $FIX_MODE; then
					chmod +x "$py"
					echo "  fixed: chmod +x $py (EXE001)"
				else
					fail "ruff EXE001 parity: $py has a shebang but is not executable (auto-fixable via --fix-all)"
					RUFF_OK=1
				fi
			fi
		done
		if [ "$RUFF_OK" -eq 0 ]; then
			info "ruff: all python files lint-clean and formatted"
			PASS=$((PASS + 1))
		fi
	else
		skip "ruff not installed — skipping (pip install ruff, or fetch the static binary from https://github.com/astral-sh/ruff/releases)"
	fi
else
	info "ruff: no .py files found"
	PASS=$((PASS + 1))
fi

# ── 7. SPDX License Header Check ──────────────────────────────────────────
header "SPDX License Headers"
if [ -f scripts/gates/check-headers.sh ]; then
	if bash scripts/gates/check-headers.sh 2>&1; then
		info "SPDX headers: all files have license headers"
		PASS=$((PASS + 1))
	else
		if $FIX_MODE; then
			# No auto-injector for SPDX headers exists (deliberate: the
			# correct header text varies by file type, and a wrong header
			# is worse than a missing one). The check output above lists
			# exactly which files need the two-line header:
			#   # SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
			#   # SPDX-License-Identifier: AGPL-3.0-only OR Commercial
			fail "SPDX headers: some files missing license headers (no auto-fix - add the 2-line header listed above)"
		else
			fail "SPDX headers: some files missing license headers"
		fi
	fi
else
	skip "check-headers.sh not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── 8. LOC Guard (800-line hard cap) ───────────────────────────────────────
# NIGHT-enhanced-hunt-F: capture the full check-rs-loc.sh output and
# only surface it when the check FAILS. The previous `| tail -3` pipe
# printed the "OK (with migration debt): N file(s) exceed 800" success-
# path summary even when there were zero violations — noise that
# contradicts the gate-keepers "only show what matters" principle.
# On failure, print the full output (not just tail -3) so the
# contributor sees the VIOLATES lines AND the FAIL summary block.
header "LOC Guard"
if [ -f scripts/gates/check-rs-loc.sh ]; then
	# NIGHT-lts-1 fix: the previous bare `LOC_OUTPUT=$(...)` capture
	# at top level under `set -euo pipefail` let errexit kill the
	# gatekeeper silently on a violation - the else-branch below (the
	# NIGHT-enhanced-hunt-F full-output surface) was dead code and the
	# COMMIT BLOCKED summary never printed. Capturing inside the if
	# test position exempts the assignment from errexit, so a real
	# violation now prints the per-file VIOLATES lines and the FAIL
	# summary before the exit.
	if LOC_OUTPUT=$(bash scripts/gates/check-rs-loc.sh 2>&1); then
		info "LOC guard: all .rs files ≤800 lines"
		PASS=$((PASS + 1))
	else
		echo "$LOC_OUTPUT"
		fail "LOC guard: some .rs files exceed 800 lines"
	fi
else
	skip "check-rs-loc.sh not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── 9. Rust Version Sync ───────────────────────────────────────────────────
header "Rust Version Sync"
if [ -f scripts/gates/check-rust-version-sync.sh ]; then
	if bash scripts/gates/check-rust-version-sync.sh 2>&1; then
		info "Rust version: all sources in sync"
		PASS=$((PASS + 1))
	else
		fail "Rust version: sources out of sync"
	fi
else
	skip "check-rust-version-sync.sh not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── 10. Documentation Disclaimer ───────────────────────────────────────────
header "Documentation Disclaimer"
if [ -f scripts/gates/inject-disclaimer.sh ]; then
	if bash scripts/gates/inject-disclaimer.sh --check 2>&1; then
		info "Documentation disclaimer: every living .md carries the bottom block"
		PASS=$((PASS + 1))
	else
		if $FIX_MODE; then
			# Idempotent injector: strips misplaced blocks and re-appends the
			# canonical block as the file's final block (placement law).
			# Excluded patterns stay excluded.
			if bash scripts/gates/inject-disclaimer.sh 2>&1 | tail -3; then
				warn "disclaimer: injector ran - re-run gatekeeper to verify"
			else
				fail "Documentation disclaimer: injector failed"
			fi
		else
			fail "Documentation disclaimer: blocks missing or misplaced"
			echo "  Fix: gate-keepers.sh --fix-all (or: bash scripts/gates/inject-disclaimer.sh)"
		fi
	fi
else
	skip "inject-disclaimer.sh not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── 11. Symbol-Only Output Guard (v80.0.0-beta.2) ──────────────────────────
header "Symbol-Only Output"
if [ -f scripts/gates/check-symbol-only-output.sh ]; then
	if bash scripts/gates/check-symbol-only-output.sh 2>&1; then
		info "symbol-only: no icon glyphs in output surfaces"
		PASS=$((PASS + 1))
	else
		fail "symbol-only: icon glyphs found in output surfaces (v80.0.0-beta.2 rule)"
	fi
else
	skip "check-symbol-only-output.sh not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── 12. Comment Style (markdown emphasis ban, 2026-09-04) ──────────────────
# Owner mandate: comments are plain prose — no **bold** / *italic* markers
# in any comment type. Functional rustdoc (backticks, fences, links,
# headings) is unaffected. See docs/COMMENT_STYLE.md section 2.
header "Comment Style (no markdown emphasis)"
if [ -f scripts/gates/check-comment-style.py ] && command -v python3 >/dev/null 2>&1; then
	if python3 scripts/gates/check-comment-style.py 2>&1; then
		PASS=$((PASS + 1))
	else
		fail "comment-style: decorative markdown emphasis in comments (see docs/COMMENT_STYLE.md)"
	fi
else
	skip "check-comment-style.py or python3 not found — skipping"
fi

# ── 13. Language Audit (pure-English rule, 2026-09-11) ─────────────────────
# Owner mandate (NIGHT-depthtest-2): commit messages, comments, strings,
# docs, and diagnostics are English only. The detector classifies
# non-ASCII content: letter runs of 2+ in a non-Latin script and
# non-allowlisted Latin diacritic words are language (fail); isolated
# math/unit letters, charset glyph data lines, and unicode-stress
# fixture files are functional (kept, each exemption carries its
# reason in the script).
header "Language Audit (pure English)"
if [ -f scripts/gates/language_audit.py ] && command -v python3 >/dev/null 2>&1; then
	if python3 scripts/gates/language_audit.py 2>&1; then
		PASS=$((PASS + 1))
	else
		fail "language-audit: non-English human language content found (see scripts/gates/language_audit.py)"
	fi
else
	skip "language_audit.py or python3 not found — skipping"
fi

# ── 14. File Permission Guard (644/755 owner rule, 2026-09-13) ─────────────
# Tracked files 644 (755 when executable), directories 755, shebang
# parity. Generalizes the EXE001 lesson from CI run #1484 beyond
# scripts/*.py to every tracked script, including .sh and benchmark/
# tools. --fix-all runs the guard with --fix (chmod in place; the
# 644/755 exec-bit flips are visible in git diff, the umask-level
# 664/775 repairs are invisible because git records only the exec bit).
header "Permission Guard (644/755)"
if [ -f scripts/gates/check-permissions.sh ]; then
	if $FIX_MODE; then
		if bash scripts/gates/check-permissions.sh --fix 2>&1; then
			info "permissions: violations auto-fixed (review git diff for exec-bit changes)"
			PASS=$((PASS + 1))
		else
			fail "permissions: violations not fully auto-fixable (review output above)"
		fi
	else
		if bash scripts/gates/check-permissions.sh 2>&1; then
			info "permissions: files 644, executables and directories 755"
			PASS=$((PASS + 1))
		else
			fail "permissions: violations found (auto-fixable via --fix-all)"
		fi
	fi
else
	skip "check-permissions.sh not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── 15. Emoji Sweep (repo-wide, NIGHT-hunt-48) ─────────────────────────
# Owner rule (2026-09-14): the project carries no emoji anywhere —
# docs, source, scripts, configs alike; diagnostics already use the
# ASCII symbol vocabulary (check 11), this extends the ban to every
# tracked text file. The detector scans anything that decodes as
# strict UTF-8, so file types cannot escape it by extension.
# Excluded: docs/archive/** (frozen history), bench-labs artifacts,
# and two justified data exemptions (the denylist script itself +
# the message.rs sanitizer test input). --fix maps icons to OK/X.
header "Emoji Sweep (repo-wide)"
if [ -f scripts/gates/emoji-audit.py ] && command -v python3 >/dev/null 2>&1; then
	if python3 scripts/gates/emoji-audit.py 2>&1; then
		info "emoji sweep: no emoji-class codepoints in tracked text files"
		PASS=$((PASS + 1))
	else
		fail "emoji sweep: emoji found (python3 scripts/gates/emoji-audit.py --fix, then review the replacements)"
	fi
else
	skip "emoji-audit.py or python3 not found — skipping"
fi

# ── 16. CI Path-Filter Hygiene (glob-only, NIGHT-boost-1) ─────────────
# Owner mandate (2026-09-24): CI path filters gate on directories, not
# files. A `paths:` entry that names a specific file inside a directory
# (`scripts/example.sh`) silently rots when the file is renamed — the
# workflow stops triggering while the filter still looks alive. The
# detector flags any slash-carrying entry without a glob metacharacter
# in the paths/paths-ignore blocks of .github/workflows/*.yml;
# root-level entries (Cargo.toml, deny.toml) are exempt.
header "CI Path-Filter Hygiene (glob-only)"
if [ -f scripts/gates/check-ci-path-filters.py ] && command -v python3 >/dev/null 2>&1; then
	if python3 scripts/gates/check-ci-path-filters.py 2>&1; then
		PASS=$((PASS + 1))
	else
		fail "ci-path-filters: hardcoded filename entries in workflow path filters (see scripts/gates/check-ci-path-filters.py)"
	fi
else
	skip "check-ci-path-filters.py or python3 not found — skipping"
fi

# ── 17. Scripts LOC Guard (1000-line hard cap, NIGHT-lts-1) ─────────────
# Owner rule (2026-09-24): every shell and Python script under
# scripts/ (recursive - subdirectories included) stays at or below
# 1000 gross lines. Mirrors the Rust 800 cap of check 8: wc -l
# gross counting, # LOC_EXEMPT: marker exemptions as tracked debt,
# exit 1 on non-exempt violations. Capture-in-if pattern so a
# violation surfaces the full per-file output before the exit.
header "Scripts LOC Guard"
if [ -f scripts/gates/check-scripts-loc.sh ]; then
	if SLOC_OUTPUT=$(bash scripts/gates/check-scripts-loc.sh 2>&1); then
		info "scripts LOC guard: all script files ≤1000 lines"
		PASS=$((PASS + 1))
	else
		echo "$SLOC_OUTPUT"
		fail "scripts LOC guard: some scripts exceed 1000 lines without a # LOC_EXEMPT: marker"
	fi
else
	skip "check-scripts-loc.sh not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── 18. Name-Case Rule (owner mandate, NIGHT-dinner-2) ─────────────────
# The project name is lowercase cosmostrix in every context — the
# nginx/curl convention docs/BRANDING.md section 2 codifies.
# check-name-case.py scans EVERY tracked file and every tracked
# path (git ls-files — the .cargo/ and .github/ hidden trees
# included, the archive included: nothing is excluded), classifies
# each name token case by case, and fails on any casing outside
# the legal families: lowercase, the identifier family
# (COSMOSTRIX_* environment variables, the COSMOSTRIX-* markers),
# the scripts/ banner titles, and the all-caps display banners the
# binary prints. Supersedes the old section 6c one-casing check.
header "Name-Case Rule (check-name-case.py)"
if [ -f scripts/gates/check-name-case.py ] && command -v python3 >/dev/null 2>&1; then
	if python3 scripts/gates/check-name-case.py 2>&1; then
		info "name-case: the project name is lowercase everywhere (identifier/banner/display families legal)"
		PASS=$((PASS + 1))
	else
		fail "name-case: wrong-case project name found (see the file:line:token list above)"
	fi
elif [ ! -f scripts/gates/check-name-case.py ]; then
	skip "check-name-case.py not found — skipping (tree fault: the gate script itself is missing)"
else
	skip "python3 not installed — skipping (name-case unchecked)"
fi

# ── 19. Release-notes shape contract (dinner-11) ───────────────────────
# The release-body generator had zero automated coverage: a regression
# in its positional CLI or its render guards would only surface at the
# next release publish — exactly the geometry that killed zelynic's
# v11.0.0 stable (its generator's flag parser rejected the legal-empty
# --since-stable "" that only a stable cut produces; the rc series
# never tripped it). check-release-notes-shapes.sh re-executes the
# generator through its real CLI against a hermetic temp git repo for
# every documented shape, so the contract is enforced on every push
# instead of at the next tag.
header "Release-Notes Shape Contract (check-release-notes-shapes.sh)"
if [ -f scripts/gates/check-release-notes-shapes.sh ]; then
	if bash scripts/gates/check-release-notes-shapes.sh 2>&1; then
		info "release-notes shapes: the generator honors its full invocation contract"
		PASS=$((PASS + 1))
	else
		fail "release-notes shapes: the generator broke its shape contract (see the shape list above)"
	fi
else
	skip "check-release-notes-shapes.sh not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── 20. Actions-Pin Health (night-improve-8) ────────────────────────────
# zelynic NIGHT-improve-39/40 lineage: the CI estate's `uses:` pins
# are read against the upstream release surface on every gate run.
# Warn default keeps the gate advisory (remote facts never block);
# the verdict caches under $GIT_DIR/cosmostrix/ keyed on the
# workflows hash with a 6h TTL, so a warm run costs zero API calls
# and no network. Capture-in-if pattern so a stale verdict surfaces
# the full classified table before the (advisory) pass or the
# (strict/auto) fail.
header "Actions-Pin Health (check-actions-pins.sh)"
if [ -f scripts/gates/check-actions-pins.sh ]; then
	if AP_OUTPUT=$(bash scripts/gates/check-actions-pins.sh 2>&1); then
		if [ -n "$AP_OUTPUT" ]; then
			echo "$AP_OUTPUT"
		fi
		info "actions-pin health: pins read against upstream (current or honestly skipped)"
		PASS=$((PASS + 1))
	else
		echo "$AP_OUTPUT"
		fail "actions-pin health: pins behind in strict mode, or an auto-heal landed and needs review (re-run the gate)"
	fi
else
	skip "check-actions-pins.sh not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── 21. Hype-Vocabulary Rule (night-dragon-maintenance-5) ────────────────
# The owner's skeptic-defense law (docs/BRANDING.md section 6): the
# grandiose-claim family reads as bluster to every AI agent and human
# skeptic that cannot self-verify it, and invites the toy-project
# dismissal; the measured properties earn the respect instead. The
# gate parses the banned list from the BRANDING fence at runtime —
# one home, no copied grammar — and scans every tracked text file
# except the frozen records and the law's home doc.
header "Hype-Vocabulary Rule (check-hype-words.py)"
if [ -f scripts/gates/check-hype-words.py ] && command -v python3 >/dev/null 2>&1; then
	if python3 scripts/gates/check-hype-words.py 2>&1; then
		info "hype-vocabulary: the banned family is absent from the living tree (masterclass and curiosity stay)"
		PASS=$((PASS + 1))
	else
		fail "hype-vocabulary: banned hype token found (see the file:line:token list above)"
	fi
elif [ ! -f scripts/gates/check-hype-words.py ]; then
	skip "check-hype-words.py not found — skipping (tree fault: the gate script itself is missing)"
else
	skip "python3 not installed — skipping (hype-vocabulary unchecked)"
fi

# ── 22. Release-Ledger Shape (night-bump-1 port) ────────────────────────
# The CHANGELOG.md release ledger had no automated shape guard: the
# bump's writer verifies its writes in place (the zelynic
# NIGHT-bump-1 port in scripts/lib/changelog-ledger.sh), but a
# hand-edit between bumps could strand a version line below the
# unreleased section - the fatal class the owner hit on the v80.0.x
# line - and nothing would notice until the next release published
# a broken ledger. The gate asserts the writer's own shape laws
# against the real file on every push (the probes are sourced from
# the lib - one implementation, no copied grammar).
header "Release-Ledger Shape (check-release-ledger.sh)"
if [ -f scripts/gates/check-release-ledger.sh ]; then
	if bash scripts/gates/check-release-ledger.sh 2>&1; then
		info "release ledger: the CHANGELOG.md ledger holds its shape (one Released above one Unreleased, pure version lines, no strands)"
		PASS=$((PASS + 1))
	else
		fail "release ledger: CHANGELOG.md broke its shape contract (see the failing law above)"
	fi
else
	skip "check-release-ledger.sh not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── 23. Unsafe Census Pin (night-frontier-Z5c) ──────────────────────────
# The unsafe surface is a closed, audited list: the OS-boundary
# modules (clock, platform guards, watchdog, reclaim, sysstat, the
# terminal/tty recovery ladder, the io_uring rejection record) carry a
# fixed number of reviewed unsafe lines, everything else in src/ stays
# unsafe-free, and the engine render core carries
# forbid(unsafe_code) at build time. The gate pins the census
# line-by-line: growth, shrinkage or a new file on the surface is a
# finding - the surface can only change on purpose.
header "Unsafe Census Pin (unsafe-census.py)"
if [ -f scripts/gates/unsafe-census.py ] && command -v python3 >/dev/null 2>&1; then
	if python3 scripts/gates/unsafe-census.py 2>&1; then
		PASS=$((PASS + 1))
	else
		fail "unsafe-census: the unsafe surface drifted from its pin (see the census report above)"
	fi
else
	skip "unsafe-census.py or python3 not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─# ── 24. Scope census pin (night-frontier-Z6) ─
# The README's never-be contract, enforced. cosmostrix will never be a
# daemon, a sound engine, a game, a network service, a GUI application,
# an ML runtime, a plugin host, or a cloud system - and a contract
# nobody enforces is a press release. The gate pins the direct
# dependency manifest (twelve runtime + two dev crates, all
# local-capability), sweeps src/ zero-tolerance for the capability
# markers those identities need (sockets, embedded network stacks,
# audio backends, windowing toolkits, dynamic-library loaders, ML
# runtimes), and pins the process::Command census to its two
# sanctioned sites. Any drift is a finding - the contract can only
# change on purpose.
header "Scope Census Pin (scope-census.py)"
if [ -f scripts/gates/scope-census.py ] && command -v python3 >/dev/null 2>&1; then
	if python3 scripts/gates/scope-census.py 2>&1; then
		PASS=$((PASS + 1))
	else
		fail "scope-census: the dependency or capability surface drifted from the never-be pin (see the census report above)"
	fi
else
	skip "scope-census.py or python3 not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─# ── 25. Lock census pin (night-frontier-Z6) ─
# The 2026-08-20 arrayref supply-chain attack landed as a trusted
# crate growing a NEW dependency on a freshly-published payload
# crate, inside the ~90-minute window before an advisory exists.
# cargo-audit and cargo-deny catch a crate once the advisory is
# written; this gate closes that gap structurally. The crate-name
# surface of Cargo.lock is a closed, audited list: a new name, a
# new version line of a known name, or any member of the named
# attack family is a finding the moment it reaches the lock.
# The lock's structure can only change on purpose.
header "Lock Census Pin (lock-census.py)"
if [ -f scripts/gates/lock-census.py ] && command -v python3 >/dev/null 2>&1; then
	if python3 scripts/gates/lock-census.py 2>&1; then
		PASS=$((PASS + 1))
	else
		fail "lock-census: the dependency graph drifted from the pinned census (see the census report above)"
	fi
else
	skip "lock-census.py or python3 not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── 26. CAS census pin (night-netrunner-Z2) ──────────────────────────────
# The standing NO behind the interleaving-theorem question: the 2026-
# 11-24 census proved the zelynic night-frontier-Z17 instrument has no
# target here - zero CAS-family primitives (a lock-free multi-step
# protocol cannot be built without them), zero pointer-cast atomics
# (the kernel map-value shape), and exactly one cfg(loom) model (the
# two-flag shutdown handshake, already exhaustive for-all up to the
# preemption bound). This gate re-reads the tree on every push and
# fails the day the basis moves, so the NO is enforced, not archived:
# any finding reopens the interleaving-theorem question deliberately.
header "CAS Census Pin (cas-census.py)"
if [ -f scripts/gates/cas-census.py ] && command -v python3 >/dev/null 2>&1; then
	if python3 scripts/gates/cas-census.py 2>&1; then
		PASS=$((PASS + 1))
	else
		fail "cas-census: the interleaving-theorem NO's basis moved (see the census report above)"
	fi
else
	skip "cas-census.py or python3 not found — skipping (tree fault: the gate script itself is missing)"
fi

# ── Evidence hashes (IP-EVIDENCE triple-hash + master immutability) ────────
# The asset-governance standard's enforcement seat
# (docs/MASTER-ASSET-GOVERNANCE.md): the IP-EVIDENCE provenance record
# verifies under its three hash lanes (BLAKE3, SHA-512, SHAKE256 at a
# 64-byte output) and the frozen master stays byte-identical to the
# active asset. The gate's BLAKE3 lane prefers the official b3sum CLI
# and falls back to the project's own pure-Python mirror, so python3
# and sha512sum are the only hard requirements - the freeze never
# sleeps behind a missing tool.
if command -v python3 >/dev/null 2>&1 && command -v sha512sum >/dev/null 2>&1; then
	if bash scripts/gates/check-evidence-hashes.sh; then
		PASS=$((PASS + 1))
		info "evidence hashes: all three lanes verify and the frozen master is intact"
	else
		fail "evidence hashes"
	fi
else
	skip "evidence hashes (python3 or sha512sum not installed — the freeze still runs in the CI wholesale seat)"
fi

# ── Summary ────────────────────────────────────────────────────────────────
echo ""
echo "═══════════════════════════════════════════════════════════════"
echo -e "  Gatekeeper Results: ${GREEN}${PASS} passed${NC}, ${RED}${FAIL} failed${NC}, ${YELLOW}${SKIP} skipped${NC}"
if [ "$SKIP" -gt 0 ]; then
	echo "  Skipped gates - not run in this seat; the CI wholesale seat"
	echo "  (cosmic-dragon-guard.yml) installs every pinned tool and"
	echo "  enforces them on every push:"
	for section in "${SKIPPED_SECTIONS[@]}"; do
		echo "    - ${section}"
	done
fi
echo "═══════════════════════════════════════════════════════════════"

if [ "$FAIL" -gt 0 ]; then
	echo -e "${RED}COMMIT BLOCKED: ${FAIL} check(s) failed.${NC}"
	echo "Failed sections:"
	for section in "${FAILED_SECTIONS[@]}"; do
		echo "  - ${section}"
	done
	if ! $FIX_MODE; then
		echo "Fix the issues above, or run: ./scripts/gate-keepers.sh --fix-all"
		echo "(codespell findings are never auto-fixed - review those manually)"
	else
		echo "Auto-fixes applied where possible; remaining findings need manual"
		echo "attention. Re-run plain ./scripts/gate-keepers.sh to confirm."
	fi
	exit 1
else
	echo -e "${GREEN}All checks passed — safe to commit.${NC}"
	exit 0
fi
