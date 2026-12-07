#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — cosmostrix is a Linux terminal renderer.
#
# IP-EVIDENCE TRIPLE-HASH AND MASTER-IMMUTABILITY CHECK
#
# The enforcement seat of the asset-governance standard
# (docs/MASTER-ASSET-GOVERNANCE.md): the owner-approved master is
# frozen for the project's lifetime, and the evidence system under
# IP-EVIDENCE/ carries its provenance under three independent hash
# lanes (BLAKE3, SHA-512, SHAKE256 at a 64-byte output). This gate
# verifies, in order:
#
#   1. the evidence structure is present (the five provenance
#      directories' files, the two prose records, the three manifests);
#   2. the BLAKE3 lane verifies - with the official b3sum CLI when it
#      is on PATH, otherwise with the project's own pure-Python BLAKE3
#      mirror (the same mirror assets/signature-assets.md pins for the
#      asset sidecar, proven byte-identical to the official CLI), so
#      the freeze never sleeps on a machine that lacks one tool;
#   3. the SHA-512 lane verifies (sha512sum -c);
#   4. the SHAKE256 lane verifies (recomputed per file with the
#      standard's pinned call, hashlib.shake_256(data).hexdigest(64),
#      and compared against the manifest);
#   5. the selected master stays byte-identical to the active asset
#      - an edit to either copy of the frozen master turns the build
#      red here, which is the freeze working as a rule instead of a
#      sentence;
#   6. the archive law - no superseded logo state lives in assets/;
#      superseded states belong under IP-EVIDENCE/01-design-iterations/,
#      an old state in the active asset directory is a gate failure,
#      not a heritage display.
#
# The manifests must be pure `DIGEST  RELATIVE-PATH` lines (paths
# relative to IP-EVIDENCE/, byte-sorted); the one recalculation
# recipe is scripts/dev/generate-evidence-manifests.sh, and a
# hand-edited manifest that disagrees with the bytes fails here.
#
# Usage: bash scripts/gates/check-evidence-hashes.sh
# Platform: UNIX-only (b3sum or python3, sha512sum, cmp). Not for Windows.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}"

EVIDENCE_DIR="IP-EVIDENCE"
SELECTED="02-selected-master/cosmostrix-original-logo-2026.png"
ACTIVE_ASSET="assets/cosmostrix-original-logo-2026.png"
RETIRED_ASSET="assets/cosmostrix-original-logo-2026-old.png"

FAILED=0

fail_line() {
	echo "  FAIL: $1"
	FAILED=1
}

# 1. The structure. A missing piece is a finding, not a re-creation:
# the evidence set is deliberately this exact list.
for required in \
	"${EVIDENCE_DIR}/00-original-master/cosmostrix-logo.png" \
	"${EVIDENCE_DIR}/01-design-iterations/cosmostrix-original-logo-2026-old.png" \
	"${EVIDENCE_DIR}/01-design-iterations/cosmostrix-original-logo-2026-updated.png" \
	"${EVIDENCE_DIR}/${SELECTED}" \
	"${EVIDENCE_DIR}/03-human-design-contributions/HUMAN-RECORD.md" \
	"${EVIDENCE_DIR}/04-prompts-and-decisions/DECISIONS.md" \
	"${EVIDENCE_DIR}/05-source-files/CONVERSION.md" \
	"${EVIDENCE_DIR}/manifests/BLAKE3SUMS" \
	"${EVIDENCE_DIR}/manifests/SHA512SUMS" \
	"${EVIDENCE_DIR}/manifests/SHAKE256-512SUMS" \
	"${EVIDENCE_DIR}/timeline.md" \
	"${EVIDENCE_DIR}/README.md" \
	"${ACTIVE_ASSET}"; do
	if [ ! -f "${required}" ]; then
		fail_line "evidence structure missing: ${required}"
	fi
done
if [ "${FAILED}" -eq 1 ]; then
	echo "FAIL: the evidence structure is incomplete (every file in the"
	echo "  standard's layout must exist; restore it or regenerate the"
	echo "  manifests after a documented, owner-approved change)."
	exit 1
fi
echo "  evidence structure: 12 files + the active master present"

# 2. The BLAKE3 lane. The checker resolves manifest paths against the
# current directory, so every lane check runs from IP-EVIDENCE/, the
# same base the generator wrote the paths against. The official b3sum
# CLI verifies when it is on PATH; the in-repo mirror is the pinned
# fallback, never a second opinion after a real mismatch.
if command -v b3sum >/dev/null 2>&1; then
	if (cd "${EVIDENCE_DIR}" && b3sum -c manifests/BLAKE3SUMS >.verify-b3.out 2>&1); then
		echo "  BLAKE3 lane (official b3sum): 9/9 files OK"
	else
		cat "${EVIDENCE_DIR}/.verify-b3.out"
		fail_line "BLAKE3 lane mismatch - regenerate with scripts/dev/generate-evidence-manifests.sh after a documented change, or restore the bytes"
	fi
elif python3 - "${REPO_ROOT}" <<'PYEOF'; then
import importlib.util
import sys
from pathlib import Path

repo = Path(sys.argv[1])
ev = repo / "IP-EVIDENCE"
src = repo / "scripts" / "release" / "generate-provenance-words.py"
spec = importlib.util.spec_from_file_location("gpw", src)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

failures = 0
checked = 0
for line in (ev / "manifests" / "BLAKE3SUMS").read_text(encoding="utf-8").splitlines():
	if not line.strip():
		continue
	digest, rel = line.split("  ", 1)
	actual = module.blake3((ev / rel).read_bytes()).hex()
	checked += 1
	if actual != digest:
		failures += 1
		print("  BLAKE3 mismatch: %s" % rel)
print("  BLAKE3 lane (in-repo mirror): %d/%d files OK" % (checked - failures, checked))
print("  (official b3sum not on PATH - the mirror is the pinned fallback)")
sys.exit(1 if failures else 0)
PYEOF
	echo ""
else
	fail_line "BLAKE3 lane mismatch (mirror fallback failed)"
fi
rm -f "${EVIDENCE_DIR}/.verify-b3.out"

# 3. The SHA-512 lane.
if (cd "${EVIDENCE_DIR}" && sha512sum -c --quiet manifests/SHA512SUMS); then
	echo "  SHA-512 lane: 9/9 files OK"
else
	fail_line "SHA-512 lane mismatch"
fi

# 4. The SHAKE256 lane (explicit 512-bit output, recomputed per file).
if (cd "${EVIDENCE_DIR}" && python3 - <<'PYEOF'); then
import hashlib
import sys

failures = 0
checked = 0
with open("manifests/SHAKE256-512SUMS", encoding="utf-8") as fh:
	for line in fh:
		line = line.rstrip("\n")
		if not line:
			continue
		digest, path = line.split("  ", 1)
		with open(path, "rb") as evidence:
			actual = hashlib.shake_256(evidence.read()).hexdigest(64)
		checked += 1
		if actual != digest:
			failures += 1
			print("  SHAKE256 mismatch: %s" % path)
print("  SHAKE256 lane: %d/%d files OK" % (checked - failures, checked))
sys.exit(1 if failures else 0)
PYEOF
	:
else
	fail_line "SHAKE256 lane mismatch"
fi

# 5. The frozen master's byte identity with the active asset.
if cmp -s "${EVIDENCE_DIR}/${SELECTED}" "${ACTIVE_ASSET}"; then
	echo "  master immutability: evidence copy == active asset (byte-identical)"
else
	fail_line "the frozen master diverged from the active asset - the governance standard forbids editing either; restore both to the approved bytes"
fi

# 6. The archive law: the active asset directory holds the one master,
# not a heritage display of superseded states.
if [ -f "${RETIRED_ASSET}" ]; then
	fail_line "a superseded logo state lives in assets/ (${RETIRED_ASSET}) - superseded states belong under IP-EVIDENCE/01-design-iterations/"
else
	echo "  archive law: no superseded state in the active asset directory"
fi

if [ "${FAILED}" -eq 1 ]; then
	echo ""
	echo "FAIL: the evidence system disagrees with itself or with the"
	echo "  frozen master. The freeze is enforced: fix the bytes back to"
	echo "  the approved state (or regenerate the manifests through the one"
	echo "  recipe after a documented, owner-approved identity change)."
	exit 1
fi

echo ""
echo "OK: all three hash lanes verify and the frozen master is intact."
exit 0
