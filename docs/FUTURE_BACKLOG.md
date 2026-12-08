<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Future Backlog — Doc Maintenance Cleanup

> **Status**: EXECUTED and re-triaged (2026-09-20, NIGHT-hunt-5 — the
> post-v100.0.2 total staleness pass). This backlog is the standing
> doc-cleanup ledger. Earlier passes, in order: NIGHT-hunt-45 + docs-6
> (2026-09-14, first full triage), NIGHT-hunt-46 + docs-7 (2026-09-14,
> README flag audit + docs-audit truth-column refresh), NIGHT-cleanup-1
> (2026-09-20, dead-script sweep — 27 one-off harnesses removed),
> NIGHT-cleanup-2 (2026-09-20, engine lock-protocol retirement),
> NIGHT-hunt-5 (2026-09-20, this pass), NIGHT-boost-6 (2026-09-24,
> post-reorg flat-path citation sweep + NIGHT-perf-1 HUD.md drift),
> night-depth-cleanup-2 (2026-11-20, the end-to-end living-corpus
> depth pass), night-depth-cleanup-Z-1 (2026-12-01, the Z-1 total
> depth pass — outcome below), night-depth-cleanup-Z-1 second pass
> (2026-12-08, at the post-night-cyber-blade-6 head — outcome
> directly below the first).
>
> **night-depth-cleanup-Z-1 second-pass outcome** (2026-12-08) — the
> org-move head (night-cyber-blade-6) made the live tree's references
> organization-canonical, and this pass re-baselined the cleanup floor
> on top of it. The mechanical floor held: language-audit, stale-hunt,
> emoji-audit, scope-census, codespell, shfmt, bash -n, and yamllint
> all PASS clean before the pass started. The depth hunt found three
> drifts the gates either mis-parse or self-carry: (1) the docs-audit
> negation-context window was one wrapped-prose line too narrow — the
> aur.yml dated record's "was removed" verb sat four lines below its
> citation, so a correctly-kept historical record read as a defect;
> the trailing window widens from 2 to 4 lines. (2) The docs-audit
> truth-note constants themselves had drifted (3138 test fns / 547
> `.rs` files, recounted 2026-11-20) — the gate that hunts stale
> counts carried stale counts; recounted to 3145 (2546 in `test/` +
> 599 in `src/` + 11 in `build.rs`) and 550 tracked `.rs` files,
> 79 shell/python scripts in `scripts/` (44 `.sh` + 35 `.py`).
> (3) Section 3's triaging guidance mirrored the same drift and is
> refreshed with the same recount. Standing policy: re-count the
> truth-note constants at every depth pass, not just at every corpus
> rule change.
>
> **night-depth-cleanup-Z-1 outcome** (2026-12-01) — the same directive
> at the new head, source code = truth. The mechanical floor was at
> peak again (docs-audit: 74 live-corpus files, zero defects across
> broken refs / stale paths / stale counts; stale-hunt: 0 stale file
> paths). The depth hunt fixed what the gates parse but the corpus
> had drifted: 23 moved-artifact citations repointed at the
> post-reorg homes across 12 dated research + bench-lab records —
> the `scripts/harness/` → `scripts/depth/` rename, the flat gate
> scripts → `scripts/gates/`, the NIGHT-hunter-1 test-tree migration
> (`src/**/tests_*.rs` → `test/**`), and the border-touch audit's
> `src/` vs `test/` misdirection; plus the ellipsis shorthand in
> `cloud/mod.rs`'s flux_field comment expanded to the real
> `#[path]`-mounted path. One real gate defect fixed: stale-hunt's
> NEGATION_RE lacked `retired`, the project's standard removal word
> its sibling docs-audit gate has always carried, so the two
> intentional `--sig` retirement-contract mentions in
> `src/cli/argv_expand.rs` false-flagged. The removed one-off smoke
> harnesses still cited by dated records are registered once in
> section 2; the dated records' pre-restructure flat-layout
> citations stay verbatim (point-in-time snapshots,
> disclaimer-covered).
>
> **night-depth-cleanup-2 outcome** (2026-11-20) — the owner's
> directive was an end-to-end total master depth cleaning of all docs
> and commented code, archive excluded, tell-once preserved. The
> mechanical floor was already at peak: docs-audit, stale-hunt,
> emoji-audit, check-comment-style, check-hype-words and
> language_audit all ran green before any edit, and the stale-hunt
> duplicate-comment groups triaged as the intentional per-file SAFETY
> contracts and provenance stamps they are. The depth hunt fixed what
> the gates cannot parse: the ghost `--update` flag name in
> SECURITY_AUDIT.md (the surface says `--check-update`), the retired
> `pro-linux-v3` alias + gnu target path in HIST_BENCH.md's living
> reproduce/release-rule sections (dated records stay verbatim), the
> chroma lock count 19 → 22 in THREE_DRAGON_ENGINES.md
> (lock_inv20_z4a + lock_inv22_z5b joined the family; incubator 17
> confirmed), the drifted dependency census in MAINTENANCE.md (12
> runtime deps, 2 dev, 124 lock packages), MAINTENANCE.md's second
> telling of the workflow table replaced by a link to its home (rule
> 1: it had lost four of fifteen workflows and still showed retired
> path-filtered triggers), the missing `soak.yml` row + the stale
> five-lane Sunday count + the brittle 38-job parenthetical in
> ABOUT_CI.md, the docs-audit truth notes (3138 / 547 / 22), section
> 3's recount below, and ten registry-orphan rows added to
> docs/README.md (rule 3). Verified zero residual on the sweep
> classes the gates already own; the accepted-set below is unchanged.
>
> **NIGHT-boost-6 outcome** — 23 flat `scripts/*.sh|py` citations in
> the live corpus repointed at the post-reorg homes (8 docs-audit
> flags + 6 manual-sweep finds the history-context exemption had
> accidentally absorbed + wrapped re-frames); the NIGHT-lts-1 debt
> record corrected to the one live LOC_EXEMPT (depthbore.py); HUD.md
> palette-refresh section rewritten to the `palette_gen` gate reality.
> Standing note for future auditors: the docs-audit
> history-context exemption has a false-negative class — a tool
> citation sitting near history words about a DIFFERENT subject
> passes; the belt-and-suspenders move is the manual
> `scripts/X.sh|py` existence sweep over the live corpus.
>
> **NIGHT-hunt-5 outcome** — fixed in this pass:
>
> - `docs/ENDURANCE.md` — the dead-script how-to sections (how to run,
>   smoke test, process resolution, summary output, header validation,
>   no-logs guidance) for the removed `monitor-cosmostrix.sh` +
>   `endurance-summary.sh` were deleted (~127 lines); the historical
>   record (CSV format spec, acceptance criteria, past results, run
>   template) is kept and the format framing moved to past tense.
> - `test/engine/chroma_dragon_engine/tests/lock.rs` — the suite header
>   still said "Phase 9-C" while `CHROMA_DRAGON_ENGINE_VERSION` is
>   "9-D (locked)"; the header is aligned to 9-D.
> - `src/engine/chroma_dragon_engine/README.md` — the phase-history 9-C
>   row now names both removed variants (Cartesian + sRGB-linear),
>   matching commit `2e20f6cc` and the lock-suite narrative.
> - `docs/THREE_DRAGON_ENGINES.md` — the lock-suite sentence pointed at
>   a wrong glob; it now names the two real lock suites (Chroma 19
>   invariants, Cosmic renderer 17 invariants) and the Crystal
>   per-subsystem test suites.
> - `docs/VERIFY_RELEASE.md` — the key-details "verified against" line
>   was refreshed from the v100.0.1 to the v100.0.2 release signatures.
> - `.github/workflows/aur.yml` — the `repository_dispatch` trigger
>     comment described a "backward compat, keep until" state that no
>     longer matched reality; it now describes the live mechanism
>     (release.yml posts the event after a release publishes). The
>     workflow itself was removed on 2026-12-07 when the AUR lane
>     retired (night-cyber-blade-5) — this bullet stays as the dated
>     record of the earlier comment refresh.
> - `scripts/gates/docs-audit.py` — truth notes refreshed (2952 `#[test]`
>   fns = 2418 in `test/` + 534 in `src/`), the corpus rules encoded
>   (see section 1), and sections 1-3 gained negation/history context
>   awareness so intentional history is no longer tool noise.
>
> **Standing policy** — every remaining stale-path mention in the live
> corpus is a negation-context record (see section 2); a bare path,
> count, or phase claim with no history framing is a defect. The
> "project ships 80+ .md files" line inside the injected
> `COSMOSTRIX-DISCLAIMER` blocks is a lower bound that stays true and is
> re-injected verbatim by `scripts/gates/inject-disclaimer.sh` (updating it
> would fork the disclaimer into two variants across the historical
> corpus — accepted as-is).

> **Owner directive**: "log broken links to FUTURE_BACKLOG.md (35+
> historical broken refs in CHANGELOG/CONTRIBUTING — deferred per
> historical record contract, but could be noted for future cleanup)."

## 1. Corpus rules (what `scripts/gates/docs-audit.py` audits)

The live corpus is every git-tracked `.md` file EXCEPT the historical
snapshots, which are never rewritten:

- `docs/archive/**` — archived everything (audits, research,
  specs, and — since NIGHT-dinner-4 — the era changelogs
  `CHANGELOG-V50-ERA.md`, `CHANGELOG-V80-ERA.md`, and
  `CHANGELOG-V100-ERA.md`, moved from the repo root).
- `docs/research/**` — dated investigation logs.
- `docs/audits/**` — dated audit reports.
- `benchmark/bench-labs/**` A/B artifacts, except the hand-maintained
  index `benchmark/bench-labs/BENCH_LABS.md`.
- `benchmark/bench-labs/sweep_*.md` — machine-generated (pre-existing
  rule).
- `CHANGELOG.md` below the `## Unreleased` section — released history;
  only the `## Unreleased` section is live.

Within the live corpus, a reference to a path that no longer exists is
a defect UNLESS its context marks it as intentional history — explicit
removal/retirement/move/example framing on the line, in the preceding
3 lines, or under the nearest markdown heading (the same awareness
`scripts/gates/stale-hunt.py` applies to Rust comments).

## 2. Intentional-history register (live corpus, kept by design)

| File | Reference | Framing |
|------|-----------|---------|
| `docs/ENDURANCE.md` | removed `monitor-cosmostrix.sh` / `endurance-summary.sh` | removal note (commit `936c7ba`) + "historical sampling script" narration |
| `docs/RELEASE_GUARD.md` | removed `rc-smoke.sh` / `release-benchmark-report.sh` | "previously ran ... removed" history notes |
| `docs/RULES.md` | removed `gen-density-presets.py` | "was deleted" (density-map retirement) |
| `docs/VISUAL_IDENTITY.md` | removed `PRESET_BATTLE_VERDICT.md` | "was deleted by the 2026-08 orphan-doc cleanup" |
| `docs/THREE_DRAGON_ENGINES.md` | retired `KEY.md` / `RULES.md` / `dragon-history.sh` | "former ... was retired 2026-09-20" narration |
| `benchmark/HIST_BENCH.md` | removed `bench-compare.sh` / `release-benchmark-report.sh` | "historical ... removed" measurement records |
| `docs/LIVE_RELOAD_BEHAVIOR.md` | removed `live_pty_trace.log` (v51.2 ambient lab evidence) | "the trace log itself was later removed in a benchmark-artifact cleanup" framing (registered NIGHT-improve-2) |
| `benchmark/bench-labs/v51_2_pdragon_ambient/README.md` | removed `live_pty_trace.log` | "(removed in a later benchmark-artifact cleanup)" bullet framing (registered NIGHT-improve-2) |
| `benchmark/research/COMPETITOR_COMPARISON.md` | removed `naive_matrix.py` | "was written as a baseline" |
| `src/cosmic_dragon_incubator/README.md` | pre-restructure flat paths (`src/cloud/`, `src/frame.rs`, `src/runtime.rs`, the `cosmic_dragon_egg_io_uring` experiment) | "at that time" history section |
| `src/RULES.md` | `src/A/B_tests.rs` → `test/A/B_tests.rs`, `src/my_group/submodule_a.rs` | illustrative mirror-mapping / re-export-pattern examples |
| `CHANGELOG.md` (Unreleased) | removed scripts + paths inside cleanup entries | the entries document the removals themselves |
| dated research + bench-lab records (NIGHT_RESEARCH_*, NIGHT_LTS_*, NIGHT_HUNTER_20, NIGHT_DEPTHTEST_3, NIGHT_DINNER_9/11, NIGHT_DRAGON_MAINTENANCE_0, bench-labs AB_REPORTs) | removed one-off smoke/audit harnesses (`genesis_smoke.py`, `quasar_smoke.py`, `neural_smoke.py`, `hud_long_scene_e2e.py`, `hud_order_e2e.py`, `ansi_screen.py`, `endurance_probe.py`, `depthtest3_config_e2e.py`, `generate-release-notes.sh`, `check-release-notes-shapes.sh`, `sha2-ab-check`) | removed in the NIGHT-cleanup-1 dead-script sweep (2026-09-20, 27 harnesses); the dated records' mentions stay point-in-time (registered night-depth-cleanup-Z-1) |

## 3. Stale count claims (historical — leave as-is)

The era files and dated records quote test counts and theme counts that
were accurate at their time; they stay verbatim. Current numbers for
anyone triaging (recounted 2026-12-08, night-depth-cleanup-Z-1): 3145
`#[test]` fns across the tracked tree (2546 in `test/`, 599 in
`src/`, 11 in `build.rs`), 44 builtin themes (`THEME_COUNT`,
`src/theme/mod.rs`), 550 tracked `.rs` files, 79 tracked shell/python
scripts in `scripts/` (44 `.sh` + 35 `.py`, plus the `entropy_seed.rs`
microvm payload). The chroma engine sits at Phase 9-E (the locked
current form). Historical entries are never retroactively updated.

## 4. Standing verification (run after any doc pass)

1. `python3 scripts/gates/docs-audit.py` — broken refs, stale paths, stale
   counts, duplicates over the live corpus. Expected: sections 1-3
   report nothing beyond context-exempt intentional history.
2. `python3 scripts/gates/stale-hunt.py` — comment-structure stale-reference
   scan over `src/**` + `test/**`. Expected: 0 stale flags, paths,
   modules. The duplicate-comment groups are the heuristic
   mirror-test pattern (parallel test families repeat their contract
   narration by design).
3. `bash scripts/gates/inject-disclaimer.sh --check` — every live `.md`
   file carries the disclaimer marker.
4. Commit: one micro-commit per task, per the micro-commit-push owner
   rule.

## 5. Hostile-input findings (resolved — kept for the record)

> **Opened**: night-dragon-maintenance-5 (the torture lane's first
> real-binary run — maintenance-4 had smoke-proven it against a
> contract stub only).

**5a. Dangling bracketed-paste start marker wedges the input path.**
`torture-input-flood`'s junk pool carried a bare `ESC [200~`
(bracketed-paste START with no `ESC [201~` END). The real binary never
quit through the flood: the input parser's paste buffer swallows every
later byte — the `q` quit key included — as paste content until an end
marker arrives, so the session hit the 30s watchdog SIGKILL (rc=-9,
`quit-through-flood rc=-9 bytes=4642`, first CI evidence
run 40466357873's torture leg).

**RESOLVED 2026-11-19 (night-frontier-Z5a) — structural kill, not a
mitigation.** The parked app-side options (cap/drain the buffer, or
time out unterminated pastes) were verified unimplementable: the paste
buffer lives inside crossterm 0.29's parser (unbounded `Vec<u8>`,
`Ok(None)` retention, no cap/timeout/public drain — read against the
actual registry source, recorded in
`docs/research/NIGHT_FRONTIER_Z5A_PASTE_FUSE.md`). The fix compiles
the paste parser branch out of the crossterm dependency (the
`bracketed-paste` feature removed), so a dangling START parses as an
ordinary unknown CSI sequence and is discarded; `Event::Paste` ceases
to exist and `EnableBracketedPaste` is never sent. The PasteBurstGuard
arms by burst rate (3 plain-printable Presses / 50 ms, auto-Repeat
excluded) and the per-frame event drain is wall-clock bounded (2 ms)
against the neighboring complete-junk-sequence storm class. Proof: the
dedicated `paste-wedge` torture leg (dangling START + `q` must quit,
rc=0, restore tail intact), the dangling marker back in the flood pool
as a regression canary, the rewritten guard unit suite, and the 10 s
A/B campaign (steady state unchanged). A real terminal always sends
the pair; the honest residual (two live head characters on a paste,
the upstream unterminated-CSI accumulation class) is documented in the
research doc.

**5b. SIGINT contract pinned as shipped (resolved this pass — kept for
the record).** The maintenance-4 harness expected five SIGINTs to be
ignored before a graceful SIGTERM; the shipped contract is the
opposite — SIGINT is deliberately NOT handled (docs/SECURITY_AUDIT.md
section 6: the catchable family is SIGTERM/SIGHUP/SIGQUIT), so a
direct SIGINT kills the process by default disposition (first CI
evidence: `sigterm-graceful rc=None sigints=1 lifetime=0.6s`). The
leg now pins the real contract in two sessions: SIGINT dies by
signal 2 at the mark, and a clean session shuts down gracefully on
SIGTERM with the full restore tail. If the owner ever wants SIGINT to
join the catchable family, that is a contract change landing in the
same commit as this leg's flip and the doctor's `signal_exit` row.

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
