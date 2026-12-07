#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — cosmostrix is a Linux terminal renderer.
#
# IP-EVIDENCE TRIPLE-HASH MANIFEST GENERATOR
#
# Regenerates the three evidence manifests under IP-EVIDENCE/manifests/
# (BLAKE3, SHA-512, SHAKE256 with a 64-byte output) over every evidence
# file except the manifests themselves - the three lanes exclude each
# other by design, so no lane's edit ever churns its siblings. The
# manifest names are extensionless on purpose (the SHA256SUMS Unix
# convention): a .txt manifest would fight the repo's ignore rules and
# silently miss commits.
#
# The governance standard (docs/MASTER-ASSET-GOVERNANCE.md, section 5)
# requires recalculating the manifests whenever an evidence file
# changes; this script is the one recalculation recipe, so a hand-
# edited manifest can never drift from the bytes it covers.
#
# The BLAKE3 lane prefers the official b3sum CLI. On a host without
# b3sum it falls back to the project's own pure-Python BLAKE3 mirror
# in scripts/release/generate-provenance-words.py - the same mirror
# assets/signature-assets.md pins for the asset sidecar, vector-pinned
# to the blake3 crate and proven byte-identical to the official CLI
# against the tracked sidecar. Either writer emits the identical
# `DIGEST  RELATIVE-PATH` format, so the gate cannot tell which ran -
# by design.
#
# Manifest format: pure `DIGEST  RELATIVE-PATH` lines, paths relative
# to IP-EVIDENCE/, sorted byte-wise (LC_ALL=C) for stable diffs. No
# comment lines - the BLAKE3 checker rejects them, so the format stays
# one thing everywhere. The format contract lives in the gate
# (scripts/gates/check-evidence-hashes.sh) and IP-EVIDENCE/README.md.
#
# Usage: run from the repository root:
#   bash scripts/dev/generate-evidence-manifests.sh
#
# Platform: UNIX-only (b3sum or python3, sha512sum). Not for Windows.

set -euo pipefail

if ! command -v sha512sum >/dev/null 2>&1; then
	echo "FAIL: sha512sum not on PATH - the SHA-512 lane needs it."
	exit 1
fi
if ! command -v python3 >/dev/null 2>&1; then
	echo "FAIL: python3 not on PATH - the SHAKE256 lane and the BLAKE3"
	echo "fallback lane need it."
	exit 1
fi

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}"

cd IP-EVIDENCE

# The covered set: every evidence file, manifests excluded, byte-sorted.
FILES=$(find . -type f ! -path './manifests/*' | sed 's|^\./||' | LC_ALL=C sort)
if [ -z "${FILES}" ]; then
	echo "FAIL: no evidence files under IP-EVIDENCE/ - refusing to write"
	echo "empty manifests (an empty lane would verify nothing)."
	exit 1
fi

# BLAKE3 lane - the project's primary digest (256-bit default output).
# shellcheck disable=SC2086
if command -v b3sum >/dev/null 2>&1; then
	b3sum ${FILES} >manifests/BLAKE3SUMS
	BLAKE3_WRITER="b3sum"
else
	# shellcheck disable=SC2086
	python3 - ${FILES} >manifests/BLAKE3SUMS <<'PYEOF'
import importlib.util
import sys
from pathlib import Path

repo_root = Path.cwd().parent
src = repo_root / "scripts" / "release" / "generate-provenance-words.py"
spec = importlib.util.spec_from_file_location("gpw", src)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

for path in sys.argv[1:]:
	print("%s  %s" % (module.blake3(Path(path).read_bytes()).hex(), path))
PYEOF
	BLAKE3_WRITER="the in-repo pure-Python BLAKE3 mirror"
fi

# SHA-512 lane - the SHA-2 family's independent verification view.
# Intentional word splitting: FILES is the newline-sorted file list.
# shellcheck disable=SC2086
sha512sum ${FILES} >manifests/SHA512SUMS

# SHAKE256 lane - the SHA-3 XOF view at an explicit 512-bit output
# (hashlib.shake_256(data).hexdigest(64), the standard's pinned call).
# shellcheck disable=SC2086
python3 - ${FILES} >manifests/SHAKE256-512SUMS <<'PYEOF'
import hashlib
import sys

for path in sys.argv[1:]:
	with open(path, "rb") as fh:
		digest = hashlib.shake_256(fh.read()).hexdigest(64)
	print("%s  %s" % (digest, path))
PYEOF

echo "OK: three lanes regenerated over $(printf '%s\n' "${FILES}" | wc -l) evidence files"
echo "  BLAKE3 writer: ${BLAKE3_WRITER}"
echo "  manifests/BLAKE3SUMS"
echo "  manifests/SHA512SUMS"
echo "  manifests/SHAKE256-512SUMS"
