#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
#
# night-cyber-blade-1: the isolated signing lane of the three-stage
# release pipeline (BUILD -> ISOLATED SIGNING -> PUBLISH, the LTS
# signing architecture). One script, two modes, so the sign job and
# the publish job share the exact same verification grammar instead
# of two hand-copied gpg incantations that can drift apart.
#
#   sign    import the SIGN-CI subkey into an isolated throwaway
#           GNUPGHOME, validate it against the pin, sign every
#           artifact detached, verify every signature with the repo's
#           pinned public key, stage the .asc files.
#   verify  public-key-only re-verification of a dist tree whose
#           .asc files already sit next to their artifacts (the
#           publish stage's own gate before anything is uploaded).
#
# Secrets contract:
#   GPG_SUBKEY_SEC  the ASCII-armored SIGN-CI subkey export (sign
#                   mode only). Consumed via stdin into a 0700 temp
#                   keyring, never echoed, never written to disk
#                   outside that keyring, wiped on exit.
#   GPG_SUBKEY_PW   the SIGN-CI passphrase (sign mode only, optional
#                   only in the sense that an unpassphrased key
#                   rejects an empty value). Passed to gpg over
#                   --passphrase-fd, never exported into the step
#                   environment, never logged.
#   SIGNING_FPR     the full 40-hex fingerprint of the SIGN-CI
#                   subkey. The key is selected explicitly by this
#                   fingerprint and the keyring is refused unless it
#                   contains exactly that one usable signing key.
#   PUBLIC_KEY_FILE the repo's pinned public key export
#                   (assets/gpg/maintainer-9877FF11433117A3.asc).
#
# Fail-closed laws (acceptance criteria of the migration):
#   - a missing secret is a HARD failure, never the old
#     skip-and-ship-checksums-only path;
#   - a secret keyring carrying the primary key (`sec`) or any extra
#     key is refused before a single byte is signed;
#   - every signature is verified against the pinned public key and
#     the VALIDSIG signer fingerprint must equal SIGNING_FPR;
#   - a tampered artifact (sidecar checksum mismatch) is refused
#     before signing.
#
# Usage:
#   sign-release-artifacts.sh sign <dist-dir> <staging-dir>
#   sign-release-artifacts.sh verify <dist-dir>
# Environment: SIGNING_FPR, PUBLIC_KEY_FILE, GPG_SUBKEY_SEC (sign),
#   GPG_SUBKEY_PW (sign).

set -euo pipefail

MODE="${1:-}"
DIST_DIR="${2:-}"
STAGE_DIR="${3:-}"

# The LTS SIGN-CI signing subkey (04A4E2E83F008DB5EDD3E3C8FE651912005874A7),
# pinned by full fingerprint - the workflow passes the same value, this
# constant is the grammar check that refuses a half-truncated pin.
readonly SIGNING_FPR_EXPECTED='^[0-9A-F]{40}$'

die() {
    echo "::error::$1" >&2
    exit 1
}

note() {
    echo "  $1"
}

require_fpr() {
    [[ -n "${SIGNING_FPR:-}" ]] || die "SIGNING_FPR is not set - refusing to continue"
    [[ "${SIGNING_FPR}" =~ ${SIGNING_FPR_EXPECTED} ]] \
        || die "SIGNING_FPR is not a 40-hex fingerprint: '${SIGNING_FPR}'"
}

require_public_key() {
    [[ -n "${PUBLIC_KEY_FILE:-}" ]] || die "PUBLIC_KEY_FILE is not set"
    [[ -s "${PUBLIC_KEY_FILE}" ]] || die "pinned public key not found: ${PUBLIC_KEY_FILE}"
}

# The paired census: every signable artifact must have exactly one
# .asc sibling and every .asc must have its artifact. Any gap fails.
# Recursive: the CI artifact tree is nested (dist/<artifact-name>/).
check_pairing() {
    local dir="$1" artifact sig count_a=0 count_s=0
    while IFS= read -r -d '' artifact; do
        [[ -e "${artifact}.asc" ]] || die "missing signature for ${artifact}"
        count_a=$((count_a + 1))
    done < <(find "${dir}" -type f \( -name '*.tar.gz' -o -name '*.zip' \) -print0)
    while IFS= read -r -d '' sig; do
        [[ -e "${sig%.asc}" ]] || die "orphan signature (no artifact): ${sig}"
        count_s=$((count_s + 1))
    done < <(find "${dir}" -type f \( -name '*.tar.gz.asc' -o -name '*.zip.asc' \) -print0)
    [[ ${count_a} -gt 0 ]] || die "no signable artifacts under ${dir}"
    [[ ${count_a} -eq ${count_s} ]] \
        || die "signature census mismatch: ${count_a} artifacts vs ${count_s} signatures"
}

# Refuse duplicate basenames across the artifact tree - signatures
# are staged flat, so a name collision would silently overwrite.
assert_unique_basenames() {
    local dup
    dup="$(find "$1" -type f \( -name '*.tar.gz' -o -name '*.zip' \) -printf '%f\n' | sort | uniq -d | head -n1)"
    [[ -z "${dup}" ]] || die "duplicate artifact basename across the tree: ${dup}"
}

# Verify one .asc against its artifact inside the isolated public
# keyring: exit code AND the VALIDSIG signer fingerprint must both
# agree with the pin. --status-fd 2 rides the machine-readable status
# lines onto stderr (plain --verify prints none of them); the fpr is
# read from the VALIDSIG record, and a missing record is an explicit
# failure, never a silent pass.
verify_one() {
    local home="$1" sig="$2" artifact="$3" stderr
    stderr="$(mktemp)"
    if ! GNUPGHOME="${home}" gpg --batch --status-fd 2 --verify \
            "${sig}" "${artifact}" 2>"${stderr}"; then
        rm -f "${stderr}"
        die "signature FAILED verification: ${sig}"
    fi
    local signer
    signer="$(grep -oE 'VALIDSIG [0-9A-F]{40}' "${stderr}" \
        | awk '{print $2}' | head -n1 || true)"
    rm -f "${stderr}"
    [[ "${signer}" == "${SIGNING_FPR}" ]] \
        || die "signature is valid but signed by ${signer:-unknown}, not the pinned SIGN-CI subkey: ${sig}"
}

# The build stage's mandatory sidecars bind the artifact bytes to the
# build job that produced them; the signing stage refuses to sign
# anything whose sidecar no longer matches (provenance gate). The
# census walks the whole tree: CI downloads artifacts into
# dist/<artifact-name>/ subdirectories, never flat.
verify_sidecars() {
    local dir="$1" sidecar
    while IFS= read -r -d '' sidecar; do
        (cd "$(dirname "${sidecar}")" && sha512sum -c "$(basename "${sidecar}")") \
            || die "checksum sidecar FAILED - artifact does not match the build job's bytes: ${sidecar}"
    done < <(find "${dir}" -type f -name '*.sha512sum' -print0)
}

case "${MODE}" in
    sign)
        [[ -n "${DIST_DIR}" && -d "${DIST_DIR}" ]] || die "sign mode needs an existing dist directory"
        [[ -n "${STAGE_DIR}" ]] || die "sign mode needs a staging directory"
        require_fpr
        require_public_key
        [[ -n "${GPG_SUBKEY_SEC:-}" ]] \
            || die "GPG_SUBKEY_SEC is not configured - signing cannot proceed (fail-closed, no checksums-only release)"

        # Isolated secret keyring: mktemp under RUNNER_TMP-equivalent,
        # 0700, wiped on any exit path. The only copy of signing
        # material lives here.
        SEC_HOME="$(mktemp -d)"
        PUB_HOME="$(mktemp -d)"
        chmod 700 "${SEC_HOME}" "${PUB_HOME}"
        cleanup() {
            rm -rf "${SEC_HOME}" "${PUB_HOME}"
        }
        trap cleanup EXIT

        # Import the armored subkey export through stdin.
        printf '%s' "${GPG_SUBKEY_SEC}" \
            | GNUPGHOME="${SEC_HOME}" gpg --batch --yes --import \
            || die "GPG_SUBKEY_SEC import failed"

        # The anti-blind-signer census: exactly one usable secret
        # key, it is a SUBKEY (no sec record - the primary secret
        # must never travel to CI), and its fingerprint equals the
        # pin. Colon layout: f1=sec/ssb, f5=keyid, f10=fpr,
        # f12=usage (uppercase on secret records).
        SECRET_MAP="$(GNUPGHOME="${SEC_HOME}" gpg --batch --with-colons --list-secret-keys)" \
            || die "imported keyring unreadable"
        if grep -q '^sec:' <<<"${SECRET_MAP}"; then
            # A subkey-only export legitimately carries a `sec` stub:
            # the '#' marker (secret part absent) rides the sec record
            # as its own colon field - the verified SIGN-CI export
            # shape. A locally stored primary secret shows '+'. The
            # marker is located BY SHAPE (a '#' field on the record),
            # never by a version-fragile field index - the same law
            # build/gpg.rs applies to VALIDSIG. Record fields on this
            # line (hex ids, epochs, capability letters) cannot carry
            # '#' or '+', so the match is unambiguous.
            SEC_REC="$(grep '^sec:' <<<"${SECRET_MAP}" | head -n1)"
            if [[ "${SEC_REC}" != *'#'* ]]; then
                die "the export carries a usable PRIMARY secret key (no stub marker on the sec record) - refuse: CI must hold only the SIGN-CI subkey"
            fi
        fi
        SSBS="$(grep -c '^ssb:' <<<"${SECRET_MAP}" || true)"
        [[ "${SSBS}" == "1" ]] || die "expected exactly 1 secret subkey, found ${SSBS}"
        SSB_REC="$(grep '^ssb:' <<<"${SECRET_MAP}" | head -n1)"
        [[ "${SSB_REC}" == *'+'* ]] \
            || die "imported subkey secret is a stub (no local-storage marker on the ssb record) - no usable signing secret"
        SIGNED_FPR="$(awk -F: '/^ssb:/{getline fpr; if (fpr ~ /^fpr:/) print fpr}' <<<"${SECRET_MAP}" | cut -d: -f10)"
        [[ "${SIGNED_FPR}" == "${SIGNING_FPR}" ]] \
            || die "imported subkey fingerprint ${SIGNED_FPR:-unknown} does not match the pinned SIGN-CI fingerprint ${SIGNING_FPR}"
        USAGE="$(awk -F: '/^ssb:/{print $12; exit}' <<<"${SECRET_MAP}")"
        [[ "${USAGE}" == *[Ss]* ]] || die "imported subkey carries no signing capability (usage '${USAGE}')"
        note "SIGN-CI subkey ${SIGNED_FPR} imported and validated (isolated keyring)"

        # Provenance gate: sidecar census before anything is signed.
        verify_sidecars "${DIST_DIR}"

        # Signable census + collision guard, then sign each one.
        # (The .asc pairing census is the verify mode's job -
        # signatures are staged separately here.)
        assert_unique_basenames "${DIST_DIR}"
        ARTIFACTS="$(find "${DIST_DIR}" -type f \
            \( -name '*.tar.gz' -o -name '*.zip' \) | wc -l)"
        [[ ${ARTIFACTS} -gt 0 ]] || die "no signable artifacts under ${DIST_DIR}"
        mkdir -p "${STAGE_DIR}"
        while IFS= read -r -d '' artifact; do
            note "signing $(basename "${artifact}")"
            printf '%s' "${GPG_SUBKEY_PW}" \
                | GNUPGHOME="${SEC_HOME}" gpg --batch --yes --detach-sign --armor \
                    --local-user "${SIGNING_FPR}" \
                    --pinentry-mode loopback \
                    --passphrase-fd 0 \
                    --output "${STAGE_DIR}/$(basename "${artifact}").asc" \
                    "${artifact}" \
                || die "detached signature failed for ${artifact}"
        done < <(find "${DIST_DIR}" -type f \( -name '*.tar.gz' -o -name '*.zip' \) -print0 | sort -z)

        # Verify every produced signature with the repo's pinned
        # public key before the staging is declared good.
        GNUPGHOME="${PUB_HOME}" gpg --batch --import <"${PUBLIC_KEY_FILE}" \
            || die "pinned public key import failed"
        while IFS= read -r -d '' sig; do
            verify_one "${PUB_HOME}" "${sig}" \
                "$(find "${DIST_DIR}" -type f -name "$(basename "${sig%.asc}")")"
        done < <(find "${STAGE_DIR}" -type f -name '*.asc' -print0 | sort -z)
        note "all signatures verified against the pinned public key"
        ;;

    verify)
        [[ -n "${DIST_DIR}" && -d "${DIST_DIR}" ]] || die "verify mode needs an existing dist directory"
        require_fpr
        require_public_key
        PUB_HOME="$(mktemp -d)"
        chmod 700 "${PUB_HOME}"
        cleanup() {
            rm -rf "${PUB_HOME}"
        }
        trap cleanup EXIT
        GNUPGHOME="${PUB_HOME}" gpg --batch --import <"${PUBLIC_KEY_FILE}" \
            || die "pinned public key import failed"
        check_pairing "${DIST_DIR}"
        while IFS= read -r -d '' sig; do
            verify_one "${PUB_HOME}" "${sig}" "${sig%.asc}"
        done < <(find "${DIST_DIR}" -type f \( -name '*.tar.gz.asc' -o -name '*.zip.asc' \) -print0 | sort -z)
        note "publish gate: every artifact/signature pair verified against the pinned public key"
        ;;

    *)
        die "usage: sign-release-artifacts.sh {sign <dist-dir> <staging-dir> | verify <dist-dir>}"
        ;;
esac
