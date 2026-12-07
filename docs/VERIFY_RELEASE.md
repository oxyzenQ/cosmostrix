<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Verifying Release Artifacts

Every release ships **three checksum files** + **one GPG signature** per archive. Verify at least one checksum + the GPG signature before trusting a downloaded binary.

## 1. GPG Signature Verification (recommended)

### Import the maintainer's public key

Import the key from the Ubuntu keyserver (the estate's source of
truth):

```bash
gpg --keyserver keyserver.ubuntu.com --recv-keys 42A3798A67CAA831A6B3A9269877FF11433117A3
```

Note: `keys.openpgp.org` is a verifying keyserver and serves this key
with a reduced identity set (only the `oxyzenQ@proton.me` UID is
verified there), so import from `keyserver.ubuntu.com` (the estate's
documented source of truth) or from the GitHub channel
(`https://github.com/oxyzenQ.gpg`) to get the full identity set.

**Key fingerprint**: `42A3 798A 67CA A831 A6B3  A926 9877 FF11 4331 17A3`. **Key details**: Master key (ed25519) `42A3798A67CAA831A6B3A9269877FF11433117A3` — Certify-only, does not expire (the LTS key from the night-cyber-blade-1 migration, live as of 2026-12-07, verified against the keyserver, the GitHub gpg_keys channel, and the maintainer keyring — the same fingerprint the repo pins byte-exact in `assets/gpg/pinned-maintainer-fpr.txt`). Signing subkeys (ed25519) rotate on the hygiene cycle described below; the active set: `FE651912005874A7` (full fingerprint `04A4E2E83F008DB5EDD3E3C8FE651912005874A7` — this full form is what `gpg` prints in its `using EDDSA key` line; matching it back to this subkey confirms the signature chain, it is not a new master key) — release artifacts, the only subkey the CI signing stage holds (expires 2029-12-05); `6CB3A1E31A796990` (full fingerprint `825D1B98FC8233A21FDF33266CB3A1E31A796990`) — release tags and maintainer git commits (expires 2028-12-01); `82250FCAB4F1A497` (full fingerprint `0051401CBEB3D3A64836969282250FCAB4F1A497`) — authentication only, signs nothing (expires 2029-12-01). The keyserver always carries the current set — trust it over this list after a rotation. UIDs: `rezky_nightky (oxyzenQ) <130107241+oxyzenQ@users.noreply.github.com>` and `rezky_nightky [oxyzenQ master] <oxyzenQ@proton.me>`.

**Legacy key (retired 2026-12-07)**: releases signed before the LTS key migration were signed by the previous master `F5324E0967F104D58CE025F347A50AEF4B65AAC2`. Its signatures stay cryptographically valid forever; to verify an old archive, import that fingerprint from the same keyserver. The retired key signs nothing going forward and is not the key any new release carries.

### Signing key expiry policy

The signing subkeys have a **bounded expiry cycle** for security hygiene (the current artifact-signing subkey runs a ~2-year cycle, the tag-signing subkey a 5-year cycle) — the master key generates a fresh subkey before the current one expires, and the new subkey is published to the keyservers. Signatures made before expiry remain cryptographically valid forever — GPG verifies them against the public key at the time of signing; the expiry only prevents *new* signatures, not validation of old ones. GPG may print `WARNING: signature key expired` alongside the `Good signature` line — **this is expected and safe**. Import the latest public key from the keyserver to suppress the warning. If GPG refuses to verify at all (rare, only with very old GPG versions), use checksum verification (section 2) as a fallback — it does not depend on GPG key state. Renewal timeline: the maintainer rotates the signing subkeys at least 30 days before expiry; the updated public key appears on keyservers within minutes; CI monitors key expiry automatically (see `maintenance.yml`).

### Verify the signature

```bash
# Download the archive + its .asc signature from the GitHub Release page
# e.g. cosmostrix-vX.Y.Z-linux-amd64-v3-musl.tar.gz
#      cosmostrix-vX.Y.Z-linux-amd64-v3-musl.tar.gz.asc

gpg --verify cosmostrix-vX.Y.Z-linux-amd64-v3-musl.tar.gz.asc
```

Expected output: `gpg: Good signature from "rezky_nightky [oxyzenQ master] <oxyzenQ@proton.me>"` followed by `gpg:                 aka "rezky_nightky (oxyzenQ) <130107241+oxyzenQ@users.noreply.github.com>"` — either UID line identifies the same key. A `Good signature` line confirms authenticity. The `WARNING: This key is not certified with a trusted signature` notice is normal for first-time imports — verify the fingerprint matches `42A3 798A 67CA A831 A6B3  A926 9877 FF11 4331 17A3` and that the `using EDDSA key` line names the `04A4E2E83F008DB5EDD3E3C8FE651912005874A7` signing subkey.

## 1a. The `sig` commit-signature depth (night-netrunner-Z1)

The `cosmostrix sig` report's sixth depth (`D5 commit-signature`)
binds the binary to the maintainer's key at the commit level:
build.rs verifies, at build time, that HEAD's commit carries a GPG
signature by the PINNED maintainer public key (the repo's own copy
under `assets/gpg/`, imported into an isolated throwaway keyring —
never the building user's), and the row reports the stamped verdict.
The pin is estate-wide (the same key files the zelynic sibling
ships, byte-identical, both inside the signed asset set
`assets/signature.b3sum`), so a swapped or re-keyed trust anchor
fails `b3sum -c assets/signature.b3sum` by name before it can vouch
for anything.

With the maintainer key verified out-of-band (section 1) and
releases cut from signed tags (`git tag -v` names the commit), the
chain runs key to tag to commit to binary with no channel left to
MITM silently — this closes the release-page swap hole where a
forged binary replayed its own claims and passed a ladder that only
ever verified self-claims. Honest limits: D5 reports the BUILD's
verdict (it does not re-verify at runtime, and it proves the commit,
not the tag — the consumer's `git tag -v` remains part of the
protocol); a tree on an unsigned HEAD honestly FAILS D5 by name
(`5/6 depths verified`), which is the honest verdict for that build
and the discipline the row exists to enforce — sign the release
commit, then rebuild.

## 2. Checksum Verification

Every archive ships three checksum files covering classical + post-quantum algorithms:

| File | Algorithm | Family | Quantum-safe? |
|------|-----------|--------|---------------|
| `*.sha512sum` | SHA-512 | SHA-2 | 256-bit (borderline) |
| `*.b3sum` | BLAKE3-256 | BLAKE3 | 128-bit |
| `*.shake256` | SHAKE256 | SHA-3 XOF (NIST PQ) | 256-bit |

Why the BLAKE3 digest is 256-bit where BLAKE2b-512 was 512-bit: the
sidecar's job is integrity (corruption/tamper detection), while
authenticity is anchored by the GPG signature. A 128-bit collision
bound (256-bit preimage classically) is unreachable for any realistic
adversary, and BLAKE3 is the faster, modern construction the sibling
project's prebuilt lane already standardizes on.

All three commands print `<filename>: OK` on success (or `FAILED` on mismatch):

```bash
# Classical (universal, every Linux has this)
sha512sum -c cosmostrix-vX.Y.Z-linux-amd64-v3-musl.tar.gz.sha512sum

# BLAKE3 — official CLI (`b3sum`); install via your distro package or
# `cargo install b3sum --locked` (not in GNU coreutils, not
# preinstalled everywhere — one-time optional install)
b3sum -c cosmostrix-vX.Y.Z-linux-amd64-v3-musl.tar.gz.b3sum

# Quantum-resistant — SHAKE256 (NIST PQ standard, via Python).
# openssl's -shake256 default output length varies by version/distro;
# Python hashlib.shake_256 is consistent (64 bytes = 128 hex chars)
COMPUTED=$(python3 -c "import hashlib; print(hashlib.shake_256(open('cosmostrix-vX.Y.Z-linux-amd64-v3-musl.tar.gz','rb').read()).hexdigest(64))")
EXPECTED=$(awk '{print $1}' cosmostrix-vX.Y.Z-linux-amd64-v3-musl.tar.gz.shake256)
[ "$COMPUTED" = "$EXPECTED" ] && echo "cosmostrix-vX.Y.Z-linux-amd64-v3-musl.tar.gz: OK" || echo "FAILED"
```

Replace `vX.Y.Z` and `linux-amd64-v3-musl` with the actual version and platform from the release page.

## 3. Why both GPG + checksums

- **GPG signature** proves the artifact was produced by the maintainer (authenticity).
- **Checksums** prove the artifact was not corrupted during download (integrity).
- **Three hash families** (SHA-2, BLAKE3, SHA-3) provide defense in depth — a future cryptanalytic break of any single family does not invalidate verification via the other two.

## 4. crates.io installs (`cargo install cosmostrix`)

Source installs from the registry do not need manual verification: cargo
itself checks the crate tarball's SHA-256 against the crates.io index
before extraction, and the published dependency tree is exactly the
tagged `Cargo.lock` (the `crates-io.yml` workflow publishes with
`--locked`). For a bit-for-bit reproducible install, pin the version:
`cargo install cosmostrix --version X.Y.Z --locked`. The registry never
lags behind a GitHub Release — both channels publish on the same tag
push (stable and pre-release alike).

## 4a. Reproducible release chain — rebuild the published hash yourself

(night-frontier-Z1) Checksums and signatures prove WHO shipped an
artifact; reproducibility proves WHAT it is: the published hash must be
the hash anyone can rebuild from source. The CI carries the standing
proof on every push
(`ci.yml`: `reproducible_build` + `reproducible_verify`) — two
INDEPENDENT runners build the pinned release shape
(`pro-linux-amd64-v3-musl`: static musl, x86-64-v3) from the same
commit with the same `SOURCE_DATE_EPOCH` pin (the commit timestamp),
the release lane's redacted path prefixes, and NO shared cache, and the
verify job requires byte identity (`cmp`). To re-verify locally on one
host (two clean builds, byte-identical):

```
bash scripts/release/repro-build.sh
```

The build time embedded in the binary (`COSMOSTRIX_BUILD_TIME`, shown
by `cosmostrix -V`) honors `SOURCE_DATE_EPOCH` — set it to the commit
timestamp (`git log -1 --format=%ct`) and your rebuild embeds the same
minute as the published artifact. Without the variable (plain dev
builds) the wall clock is used, exactly as before. The publish lane
itself carries the same law since night-frontier-Z1b closed the last
gap: the `release.yml` unix, windows, and android build steps export
the commit epoch and build `--locked`, so the shipped binaries embed
the pinned minute instead of the runner's wall clock (the freebsd KVM
lane keeps its own toolchain law and stays outside this claim).
What is NOT claimed honestly: the local two-pass proof shares one
checkout path and one host (the CI two-runner job is the stronger
cross-host proof), and the byte-identity proof covers the Linux
x86-64-v3 musl lane — the exact shape the release ships.

(night-depth-hardening-Z1) The chain no longer asks you to TRUST that
the packaged artifact came from this process — every release run now
PROVES it before anything ships: `release.yml` carries a standing
`reproducible_crosscheck` job that checks out the exact release commit,
rebuilds the pinned v3-musl shape with the publish lane's verbatim
RUSTFLAGS composition and `SOURCE_DATE_EPOCH` pin on an independent
runner, extracts the packaged tarball, and requires byte identity
(`cmp`) against the fresh rebuild. The verdict line is
`REPRODUCIBLE RELEASE CHAIN (published == rebuilt): PASS`, and
`publish_release` GATES on the job — a release cannot publish while
the packaged artifact differs from what the source builds. The
"modified build without a trace" class is dead at the packaging
boundary, not merely detectable after the fact. The remaining honest
limits are unchanged: the crosscheck covers the Linux x86-64-v3 musl
lane (the shape this recipe rebuilds), the freebsd KVM lane keeps its
own toolchain law, and the GPG layer above stays the in-transit
integrity backstop.

## 5. Raw binary hygiene in the repository (night-cafe-1)

A raw compiled binary is a local build/extract product, never tracked
in git — the same law the sibling estate runs (the zelynic
`scripts/labs-exp/` vendored package). The tracked lane for a vendored
verification package is the `.gz` package plus its `.b3sum` sidecar:

```
# package (from source, at the session's HEAD):
cargo build --profile release
gzip -9 -k -n target/release/cosmostrix
mv target/release/cosmostrix.gz scripts/labs-exp/cosmostrix-fixed-cli-hardening-1.gz
b3sum scripts/labs-exp/cosmostrix-fixed-cli-hardening-1.gz \
    > scripts/labs-exp/cosmostrix-fixed-cli-hardening-1.b3sum

# verify on arrival:
b3sum -c scripts/labs-exp/cosmostrix-fixed-cli-hardening-1.b3sum
```

`-k` keeps the raw binary local (it is a build product, not an
artifact), `-n` stamps the original name and mtime so the package
bytes stay reproducible. The `.gitignore` wall carries the ignore
classes: the in-tree binary name and the raw extraction products under
`scripts/labs-exp/`, with the `.gz`/`.b3sum` pair re-included.

Tracked on purpose, not covered by the wall:

- `fuzz/seeds/escape_ctrl/*.bin` — 5-10 byte escape-sequence test
  fixtures consumed by the validator tests; text-class data, not
  build products.
- `assets/*.png`, `assets/*.webp` — source brand assets the README
  renders, not compiled output.

Operational note: a script run under sudo can leave root-owned
`__pycache__/` bytecode that later refuses `rm` as the normal user;
the `__pycache__/` + `*.pyc` ignore wall already keeps such files out
of git, and `sudo rm -rf scripts/lib/__pycache__` (or matching the
directory's owner) clears the stuck ones locally.

## Verification tools required

- `gpg` — GnuPG 2.x (preinstalled on virtually every Linux; on macOS: `brew install gnupg`)
- `sha512sum` — GNU coreutils (preinstalled on every Linux)
- `b3sum` — official BLAKE3 CLI; optional one-time install (distro package, `cargo install b3sum --locked`, or `brew install blake3`)
- `python3` — Python 3.6+ (for SHAKE256 verification; preinstalled on most systems)

`gpg`, `sha512sum`, and `python3` ship with Arch Linux, Debian, Ubuntu, Fedora, Alpine, and macOS (via Homebrew) by default. `b3sum` is the one exception — a small optional install; skipping it never blocks verification (`sha512sum` is mandatory, `b3sum`/`shake256` are belt-and-braces).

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
