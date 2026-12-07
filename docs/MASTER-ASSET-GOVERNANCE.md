<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# The Master Asset Governance

The owner's permanent standard for the project's visual identity,
adopted 2026-11-30 (night-art-master-1). The selected master logo is
the one and only original master identity: approved once by the
owner, frozen for the project's lifetime, and protected by the
evidence system and the gate this document names. This page states
the rules; the proof lives in `IP-EVIDENCE/` and in the enforcement
lane (`scripts/gates/check-evidence-hashes.sh`, the gate-keepers
"evidence hashes" section).

## 1. Master identity - immutable

The owner-approved logo is the one and only original master identity.
Once approved, the design is frozen for the lifetime of the project:

- no redesign, regeneration, replacement, or reinterpretation;
- no changes to geometry, proportions, emblem, colors, or visual
  character;
- no unauthorized variations or derivative identities;
- only technically necessary asset conversions are permitted, and
  every exported asset must preserve the original visual identity.

The master artwork is the single source of truth. Long-term support
means no future redesign: engineering continues, the identity stays.

## 2. The production asset standard

Production-ready means consistent, technically correct deployment
across the project's ecosystem - never identical packaging across
different technology stacks. Dimensions and formats follow the target
platform.

| Asset | Role in this project |
|---|---|
| Original master | The immutable source of truth (`assets/cosmostrix-original-logo-2026.png`, mirrored byte-identically in `IP-EVIDENCE/02-selected-master/`) |
| High-resolution PNG | Primary visual deployment (the README artwork and demo imagery) |
| Showcase media | The README demo loop (`assets/cosmostrix-video.webp`) and the 4-scene capture, pinned in `assets/signature.b3sum` |
| Source master | Long-term archival and reproducibility (`IP-EVIDENCE/00-original-master/` plus the production facts in `05-source-files/`) |
| Evidence manifests | Integrity pins in three independent lanes (`IP-EVIDENCE/manifests/`) |

SVG, favicon, and platform-icon seats do not apply to this project's
current surface set (a CLI and its repository); the standard admits
them the day a surface needs them, with fidelity preserved. Nothing
is force-fitted ahead of a real surface.

## 3. Platform implementation

cosmostrix is a Rust / Linux terminal renderer, so the implementation
rules of the standard take this shape:

- the identity travels in repository artwork and documentation only;
- no image dependency, no decoder, and no branding byte enters the
  runtime, the binary, or the publish tarball - the crate manifest's
  exclude lane (`Cargo.toml`) keeps every asset and every evidence
  byte out of the shipped package;
- logo usage rules are governed in `docs/BRANDING.md` section 3 and
  `TRADEMARK.md`; this document governs the bytes, not the usage law.

Universal rule: implementation changes; identity never changes.

## 4. Archive policy

Historical artwork is never destroyed. Superseded visual states are
archived under `IP-EVIDENCE/01-design-iterations/` with their
provenance notes, while the git history remains the canonical
chronology. Only the officially selected master belongs in the active
asset directory (`assets/`); an old logo state found there is a gate
failure, not a heritage display.

## 5. Ownership and provenance

The evidence system under `IP-EVIDENCE/` is the project's internal
chronology and integrity record, organized per the standard's
directory layout and verified under three hash lanes:

1. **BLAKE3** (256-bit default output) - the project's primary
   digest, the same lane the asset signature registry
   (`assets/signature.b3sum`) already uses.
2. **SHA-512** - the SHA-2 family's independent verification view.
3. **SHAKE256** at an explicit 64-byte output - the SHA-3 XOF view,
   recomputed with the standard's pinned call
   (`hashlib.shake_256(data).hexdigest(64)`).

Three algorithm families, three design lineages: a change in tooling
or in one family's standing never orphans the evidence. SHA-256
remains an optional compatibility digest, generated only when an
external consumer requires it - it is not part of this system's
obligations.

The identity's creation is disclosed where the law already states it
(`TRADEMARK.md`): AI-assisted generation under the owner's direct
creative direction and prompting, with the selection, direction, and
iteration decisions recorded as the owner's creative acts in
`IP-EVIDENCE/03-human-design-contributions/`.

The honesty boundary, stated where the hashes live so no reader
over-trusts them: timestamps and hashes establish supporting
chronology and file integrity; they do not independently guarantee
the outcome of a legal ownership dispute. The system keeps the
record complete so a real dispute starts from proof, not from
memory.

## 6. Enforcement

The freeze is a rule the build enforces, not a sentence in a
document: the gate-keepers "evidence hashes" section verifies all
three lanes, the byte-identity of the frozen master with its active
copy, and the archive law on every local wholesale run and on every
push in CI. Any edit to a master or evidence byte turns the build
red, with the one healing recipe named
(`scripts/dev/generate-evidence-manifests.sh`, for documented,
owner-approved identity changes only).

## 7. The governance principles

1. Originality - one approved master.
2. Immutability - no unauthorized visual changes.
3. Production integrity - technically correct asset deployment.
4. Platform adaptation - different implementation, identical identity.
5. Archival continuity - historical assets preserved, never destroyed.
6. Provenance - a verifiable creation history under three hash lanes.
7. Long-term support commitment - no redesign, no replacement.

The owner's declaration, kept in force by everything above: the
selected master identity is permanent - not a temporary concept, not
a disposable design, not an asset awaiting another redesign. It is
the original identity of the project. One master. One identity.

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
