<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# asset signature checksums

night-dragon-maintenance-X1 (2026-11-01): every image under `assets/`
(the two logo plates, the 4-scene capture, the three donation qr
codes, and the animated webp demo loop) carries a recorded BLAKE3
digest, so a future swap, duplicate, or re-encoded fake of the logo
is detectable against the committed bytes. The digests were produced
with `b3sum 1.8.7` and cross-verified against an independent BLAKE3
implementation before landing. The png table landed first; the webp
row was added in a same-day follow-up pass after the owner flagged
the demo loop as in-scope too.

night-netrunner-Z1 (2026-11-23): the signed set grew the two D5 GPG
trust anchors under `assets/gpg/` — the maintainer public key
(`maintainer-47A50AEF4B65AAC2.asc`, the armored export
`build/gpg.rs` imports into an isolated throwaway keyring) and the
pinned primary fingerprint (`pinned-maintainer-fpr.txt`, the single
source of truth both the build-time verifier and the runtime
`sig_commit_sig.rs` policy read through `include_str!`). Not images,
but the estate law (zelynic's `signature-assets.md`) counts trust
anchors as artifacts: a swapped or re-keyed key file must fail by
name before it can vouch for anything, so their bytes belong in the
record. The digests match the zelynic sidecar byte-for-byte — the
pin is estate-wide, one key, one identity.

night-cyber-blade-1 (2026-12-07): the trust anchors moved to the
maintainer's new LTS key. The pinned primary fingerprint is now
`42A3798A67CAA831A6B3A9269877FF11433117A3` (long id
`9877FF11433117A3`, ed25519, UIDs verified) and the armored export
under `assets/gpg/` is its public half
(`maintainer-9877FF11433117A3.asc`). Both bytes were fetched from
the three estate channels (keyserver.ubuntu.com,
keys.openpgp.org, github.com/oxyzenQ gpg_keys), cross-compared
against the maintainer keyring's fingerprint and subkey set, and
recorded here through the project's own regenerator. The retired
anchors (`F5324E0967F104D58CE025F347A50AEF4B65AAC2`, the
zelynic-shared pin) left the table; signatures made by that key
before the migration stay verifiable against the keyserver copy of
the old key, not against this file.

night-art-master-1 (2026-11-30): the superseded logo plate
(`cosmostrix-original-logo-2026-old.png`) retired from `assets/` into
the provenance record under the asset-governance standard
(`docs/MASTER-ASSET-GOVERNANCE.md`). Superseded states belong under
`IP-EVIDENCE/01-design-iterations/`, where the file keeps its bytes
verbatim (blob identity re-derived from the pinned commits) and is
now covered by the three evidence hash manifests
(`IP-EVIDENCE/manifests/`) instead of this table. The active signed
set carries one logo plate: the selected master.

night-business-1 (2026-12-01): the three donation qr codes retired
from `assets/` and from the signed set. The owner withdrew the crypto
receive addresses the codes encoded — the wallet behind them was
deleted, no one controls those addresses anymore, and the public
policy moved to Ko-fi plus direct email contact (README Support,
COMMERCIAL_LICENSE Payment). Their rows left this table and the
sidecar through the project's own regenerator; a re-created copy of
those files is not a signed asset, and the addresses must not return.

Tool: `cargo install b3sum` (the BLAKE3 team's canonical CLI). On a
host without b3sum, the project's own regenerator reproduces the
sidecar exactly (its pure-Python BLAKE3 mirror is vector-pinned to
the crate and proven byte-identical to b3sum against the tracked
sidecar):

```bash
python3 scripts/release/regenerate-signature-b3sum.py
```

Verify (the whole protocol — every line must print OK):

```bash
b3sum -c assets/signature.b3sum
```

Regenerate and compare against the table below — any mismatch means
the file on disk no longer matches the signed asset:

```bash
cd assets
b3sum $(find . \( -name '*.png' -o -name '*.webp' \) -o -path './gpg/*' | sort)
```

| file | bytes | blake3 |
|------|-------|--------|
| cosmostrix-4-scene.png | 184,815 | `65cd77593207b365f6c8f3fb00b70ffac77803918356b49f7873eec2fa6d93ed` |
| cosmostrix-original-logo-2026.png | 1,288,029 | `dd99531e39307c0ea0766ab28651bb64bb7f1f9ecbc18bb8746cc38c4795e4ab` |
| cosmostrix-video.webp | 9,217,878 | `554e86d755351c77d91c7e1d9a8fdd4c88760e174bc02b9bebd4eca24342751f` |
| gpg/maintainer-9877FF11433117A3.asc | 2,331 | `10b4519955df90ef34d85efc3c74dae6c968baaf01eaa3c063697062b2e35bca` |
| gpg/pinned-maintainer-fpr.txt | 40 | `82e5cf3a2f5d54cde3ac6023c164444c6a0841b0c37a5aef2429cea95a05b14f` |

The animated webp (`cosmostrix-video.webp`, the README demo loop) is
pinned on the same terms: it is as much a brand asset as the master
logo plate, so a re-encoded or substituted loop is detectable against the
committed bytes too. One caveat travels with the key: re-exporting
the maintainer key with a new UID or a pushed-out expiry changes the
armored bytes and moves the `.asc` digest — a legitimate change, but
the commit message must say so, same as a re-encoded logo.

When an asset legitimately changes, refresh the matching row in the
same commit that replaces the file. The toolkit commands that
produced these assets live in [tools.md](tools.md).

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
