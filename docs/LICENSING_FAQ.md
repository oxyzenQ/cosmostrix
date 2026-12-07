<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# cosmostrix Licensing FAQ

Short answers to the recurring licensing questions. cosmostrix is
dual-licensed — AGPL-3.0-only for open-source use, plus a Commercial License
for proprietary use. Full terms live in
[COMMERCIAL_LICENSE.md](../COMMERCIAL_LICENSE.md).

Index:

- [Enterprise use](#enterprise-use)
- [Tier selection](#tier-selection)
- [Pricing](#pricing)
- [Payment](#payment)
- [Hobby use](#hobby-use)
- [Unlicensed commercial use](#unlicensed-commercial-use)
- [Rebranding and resale](#rebranding-and-resale)
- [Contributing](#contributing)

## Enterprise use

### Q: Can I use this at my company for free?

A: Only if you comply with AGPL-3.0-only — which means releasing your
modifications and the combined work as open source under the same license.
If your company cannot meet those copyleft obligations, buy a commercial
license instead. See [COMMERCIAL_LICENSE.md](../COMMERCIAL_LICENSE.md) for
tiers and pricing.

## Tier selection

### Q: Which tier do I need?

A: Tiers follow team shape and annual revenue: the entry paid tier is
Professional ($1,899/year) — solo devs and freelancers, and up to 5
seats at revenue under $500K/year; $100K–$10M/year means Business,
above $10M/year means Enterprise Internal (internal use only, no
redistribution). Any
redistribution of cosmostrix — embedding or reselling it inside a
shipped product — requires the OEM / Redistribution tier regardless of
revenue.

### Q: I'm a team of 3 developers on a $250K/year revenue. Which tier?

A: Professional ($1,899/year) is the entry paid tier: it covers solo
developers and teams up to 5 seats at revenue under $500K, with
priority support. Business ($12,999) is for teams at revenue
$100K–$10M — but $12,999 is disproportionately heavy for a team of
3. Professional exists precisely to fill that gap. (The former $99
Individual tier is retired; customers who bought it before this
revision are grandfathered at $99 for the term they bought.)

## Pricing

### Q: Why do the paid-tier prices keep going up?

A: Because the product keeps going up. cosmostrix is priced as a
professional-grade renderer: every hardening pass, dependency audit, and
LTS release compounds the value of the codebase, and the paid tiers are
deliberately raised to track it year by year. The raise record lives in
the Pricing Philosophy section of
[COMMERCIAL_LICENSE.md](../COMMERCIAL_LICENSE.md): Business stands at
$12,999/year, and the former Company tier is split into Enterprise
Internal ($64,999/year, internal use only) and OEM / Redistribution
($149,999/year, embedding rights). The Personal tier stays free, and
the $99 Individual tier was retired in the November 2026 revision —
the entry paid tier is Professional ($1,899/year) now — so the
increases only touch business and enterprise buyers who profit from
the work.

## Unlicensed commercial use

### Q: What happens if a company uses cosmostrix commercially without a license?

A: It is theft, and it is treated as theft. Taking the code — or any
fork, copy, or derivative of it — into a closed-source commercial
product without contacting the owner and paying for the license violates
AGPL-3.0-only, the Commercial License, and [TRADEMARK.md](../TRADEMARK.md).
The owner rezky_nightky (oxyzenQ) pursues takedowns and legal action
where warranted. If the price is the barrier, contact the owner — terms
are discussed in good faith. See the full unauthorized-use warning in
[COMMERCIAL_LICENSE.md](../COMMERCIAL_LICENSE.md).

## Payment

### Q: How do I pay?

A: Payment is USD-pegged and settled privately — no public payment
addresses are published. Email
[oxyzenQ@proton.me](mailto:oxyzenQ@proton.me) and the owner sends the
exact settlement instructions for the tier and region in question
(crypto settlement included if preferred). The full process is in
[COMMERCIAL_LICENSE.md](../COMMERCIAL_LICENSE.md).

## Hobby use

### Q: Do I need a license for hobby use?

A: No. AGPL-3.0-only fully covers personal, hobby, educational, and other
non-commercial use at no cost. A commercial license only exists for
proprietary and commercial use.

## Rebranding and resale

### Q: Can I rebrand and sell it?

A: No. Redistribution requires the OEM / Redistribution tier, and using
the cosmostrix name, logo, or branding additionally requires trademark
permission — see
[TRADEMARK.md](../TRADEMARK.md). Non-contribution forks must use a different
name and branding, and must be discussed with the owner first.

## Contributing

### Q: Do I need to sign anything to contribute?

A: No separate signature. The DCO-style `Signed-off-by:` line on your
commits (`git commit -s` adds it automatically) accepts the
[Contributor License Agreement](../CLA.md), or you can comment
`I have read the CLA and I agree` on the PR. The CLA grants the owner
the right to dual-license the project (AGPL-3.0-only + Commercial)
while you keep full copyright to your contribution — without it, a
commercial license could not cover code that includes your work.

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
