<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# cosmostrix Commercial License

cosmostrix is dual-licensed:

- **AGPL-3.0-only** for open-source use — see [LICENSE](LICENSE).
- **Commercial License** for proprietary and commercial use — this document.

If your use of cosmostrix satisfies the AGPL-3.0-only copyleft terms, you may
use it for free under the open-source license. If it cannot — because you
ship a closed-source product, run a paid hosted service, or keep internal
business tooling proprietary — you need a commercial license. This document
defines who needs one, what each tier grants, and how to buy it.

## Who Needs a Commercial License

You need a commercial license if any of the following applies:

- Your company runs cosmostrix in production as part of its business.
- You offer a SaaS or any paid hosted service built on cosmostrix.
- You build internal business tools around cosmostrix and cannot release
  the surrounding proprietary code under AGPL-3.0-only.
- You redistribute cosmostrix, in whole or in part, inside a product you
  distribute or sell.
- Any other use that cannot meet the copyleft obligations of AGPL-3.0-only.

## Who Does NOT Need a Commercial License

You do not need a commercial license for:

- Personal use, hobby projects, and experimentation.
- Non-commercial research and evaluation.
- Education and teaching.
- Open-source contributions back to the upstream project — contribution
  forks are covered by AGPL-3.0-only and [TRADEMARK.md](TRADEMARK.md) §4a.

In all of these cases the AGPL-3.0-only license in [LICENSE](LICENSE) is
sufficient and no payment is required.

## Pricing

All prices are annual and pegged to USD (see [Payment](#payment)). Tiers
are self-declared by the buyer in good faith.

| Tier                 | Price          | Target                                                        |
| -------------------- | -------------- | ------------------------------------------------------------- |
| Personal             | Free (AGPL-3.0) | Hobby, personal, non-commercial, open-source contributions    |
| Professional        | $1,899/year    | Solo devs, freelancers, and teams up to 5 seats, revenue under $500K/year, priority support with SLA |
| Business             | $12,999/year   | SMB, revenue $100K–$10M/year                                  |
| Enterprise Internal  | $64,999/year   | Enterprise (>$10M/year), internal use only, NO redistribution |
| OEM / Redistribution | $149,999/year  | Embedding the architectural patterns in a shipped product     |

**OEM pricing note:** the OEM tier offers two equivalent paths —
annual ($149,999/year) for buyers who prefer opex, and perpetual
($249,999 one-time + $49,999.80/year maintenance, i.e. 20%) for
buyers who prefer capex and want to cap long-term risk. Total cost
comparison over multi-year horizons (annual figures undiscounted):

- 1 year: annual = $149,999; perpetual = $299,998.80
- 3 years: annual = $449,997; perpetual = $399,998.40
- 5 years: annual = $749,995; perpetual = $499,998
- 10 years: annual = $1,499,990; perpetual = $749,997

The perpetual option is not stackable with the multi-year discount
(already priced as a multi-year commitment). Grandfathering applies to
whichever path the buyer purchased (see [Grandfathering](#grandfathering)).

**The Professional tier.** Professional ($1,899/year) is the entry
paid tier: a single seat for solo developers and freelancers with
revenue under $100K, and up to 5 seats for teams at revenue under
$500K, with priority support and a response SLA. The 7 architectural
patterns licensed are identical across every paid tier — Professional
adds seats and support, not patterns.

**Why $1,899 not $99.** This is a serious LTS project, not a toy:
the claims ship with audits, formal declarations, and verifiable
numbers, and every hardening pass compounds the value the license
buys. The commercial buyer is a professional whose infrastructure
value pays off the license in one shift. The $99 tier was retired in
this revision — the ladder matches the serious-tool standard the
owner's portfolio carries (zelynic, zejtron).

Multi-year contracts are available at the owner's discretion: 20% off a
2-year contract, 30% off a 3-year contract. No free tier above Personal is
granted without explicit owner approval.

## Grandfathering

Buyers who paid before a price move are grandfathered at the price they
bought, for the term they bought. Existing Business-tier customers at
$5,199 and Company-tier customers at $100,199 keep their purchased price
for their purchased term; new licenses follow the current table.
Individual-tier customers who bought before the November 2026
revision are grandfathered at $99 for the term they bought. A
grandfathered buyer who renews after their term ends renews at the
current table — the grandfathering protects the purchased term, not a
perpetual rate.

### Pricing Philosophy

cosmostrix is a professional-grade renderer, and it is priced like one.
Every hardening pass, dependency audit, LTS release, and benchmark
campaign raises the value of the codebase year by year — the paid
commercial tiers track that rising value deliberately. A company
buying a license is not buying a screensaver; it is buying the
accumulated engineering of hundreds of audited releases, and the
price will keep increasing as that engineering compounds. Budget
accordingly: today's price is the lowest it will ever be.

Recorded raises:

- October 2026 (night-improve-6): Business $5,000 to $5,199/year,
  Company $50,199 to $100,199/year.
- October 2026 (this revision): Business $5,199 to $12,999/year,
  Company $100,199 split into Enterprise Internal ($64,999/year,
  internal-only) and OEM / Redistribution ($149,999/year,
  embedding rights).
- November 2026 (night-price-2): the $99 Individual tier retires;
  the entry paid tier is Professional ($1,899/year). Individual-tier
  buyers keep their $99 price for the term they bought.

The Personal tier is deliberately untouched across every raise — the
increases track the compounding engineering value and apply only to
the tiers that profit commercially from it. The $99 Individual tier
was the other fixed point until the November 2026 revision retired
it; the entry paid tier is Professional now.

### Why cosmostrix is priced above the infrastructure tools

cosmostrix licenses more architectural surface than any other project
in the owner's portfolio, and the price tracks that surface. Every
figure below is measurable from this repository (cloc 2.04, with
`target/`, `.git/`, and `docs/archive/` excluded from the count):

- **Code depth.** cloc reports 110,453 lines of Rust code across 519
  `.rs` files, plus 59,266 lines of documentation comments — a 54%
  comment ratio, the discipline that makes the architectural patterns
  legible to a licensee.
- **Documentation depth.** 173 markdown documents and 27,685 content
  lines (the frozen `docs/archive/` history excluded, matching the
  count's shape) — the architecture records, audits, research ledgers,
  and operational playbooks that a pattern licensee actually reads.
- **Tooling depth.** 15,231 lines of shell, Python, and YAML across
  the test harnesses, CI workflows, and gate suite (7,004 shell +
  4,955 Python + 3,272 YAML).
- **Six original motion-math systems.** Navier-Stokes FLIP/PIC fluid
  projection, Physarum stigmergic network, Lorenz RK4 strange attractor,
  boids with a spatial-hash neighbor graph, FABRIK chain dynamics, and
  Keplerian orbital mechanics — all rendered inside a terminal's
  discrete cell grid.
- **Three locked engines.** Cosmic Dragon (diff-based renderer,
  back-buffer comparison, RLE-batched ANSI emission), Chroma Dragon
  (OKLab perceptual color pipeline, Phase 9-D locked), Crystal Dragon
  (time-of-day ambient scheduler, point-based temperature grouping).
- **Fourteen rain styles.** Three core atmospheres, seven style
  flagships (including the two invented-math styles, `aeolian` and
  `solar_flare`), curated, milestone, honor, and tribute scenes — the
  full scene registry is in the README.
- **Five-OS cross-platform.** Linux (musl static, v3 + v4 baselines),
  macOS (Apple Silicon), Windows (x86_64 + ARM64), Android (Termux),
  FreeBSD — each with its own build tier, CI lane, and release artifact.
- **Seven licensed architectural patterns.** See "What You're Actually
  Licensing" in the README for the pattern list a commercial tier grants.
- **PGO nitro build.** A 3-stage instrument → benchmark → optimize
  recipe (`./scripts/build.sh pgo`) that produces the fastest local
  artifact.

The Personal tier (AGPL-3.0) is free. The paid tiers license these
patterns for proprietary, closed-source, and SaaS use.

## What Each Tier Grants

Every paid tier grants the right to use cosmostrix in commercial work
without AGPL-3.0-only copyleft obligations, plus priority support from the
maintainer:

- **Professional ($1,899/year)** — the entry paid tier: solo
  developers and freelancers with annual revenue under $100K, and
  teams of up to 5 seats with annual revenue under $500K, priority
  support with a response SLA. Former Individual-tier customers keep
  their $99 price for the term they bought (see
  [Grandfathering](#grandfathering)).
- **Business ($12,999/year)** — small and medium businesses with
  annual revenue from $100K to $10M.
- **Enterprise Internal ($64,999/year)** — enterprises above $10M
  annual revenue for internal use only. This tier does NOT grant
  redistribution rights: the licensee may run cosmostrix in
  production, build internal tools around it, and deploy it inside
  the enterprise, but may not embed or resell it inside a
  distributed product.
- **OEM / Redistribution ($149,999/year)** — any buyer who needs to
  embed or resell cosmostrix inside their own product. This tier
  grants redistribution rights. Redistribution additionally requires
  trademark permission (see [TRADEMARK.md](TRADEMARK.md)).

## Unauthorized Use — Read This Before You Steal

Taking the cosmostrix source code — or any fork, copy, or derivative of
it — into a closed-source commercial product, hosted service, or paid
offering without contacting the owner and paying for the license is
not a gray area and not a loophole. It is theft.

This applies equally to companies and to individuals: lifting the code,
stripping the license, renaming the project, or laundering it through a
fork to dodge AGPL-3.0-only copyleft while shipping closed source for
money violates [LICENSE](LICENSE), this document, and
[TRADEMARK.md](TRADEMARK.md). The owner, rezky_nightky (oxyzenQ),
enforces these terms with takedown requests and legal action where
warranted (see [TRADEMARK.md §5](TRADEMARK.md)).

Be direct about the ethics: anyone who knows this license exists,
knows how to contact the owner, and still ships stolen cosmostrix code
as their own closed-source commercial product is acting in the worst
possible faith — that is theft, full stop. If the price is
the barrier, contact the owner: terms are discussed in good faith.
Choosing to steal instead is a choice, and it is the wrong one.

The raised prices sharpen this warning rather than soften it: a company
or individual that steals, illegally forks, or launders cosmostrix into
a closed-source commercial product — while the owner, rezky_nightky
(oxyzenQ), was one email and one license payment away — commits
theft, plainly. The rising price makes such
theft more deliberate, not less: the enforcements above apply to them
in full.

The Personal tier is the AGPL-3.0-only license itself — free, including its
copyleft obligations; no commercial license document is issued.

## Payment

Payment is USD-pegged: the settled amount equals the USD price of the
chosen tier at purchase time. No public receive addresses or payment
QR codes are published — settlement, including crypto settlement, is
arranged privately through the licensing contact. Start by emailing
[oxyzenQ@proton.me](mailto:oxyzenQ@proton.me); the owner replies with
the exact settlement instructions for the tier and region in question.

Warning: earlier revisions of this document and the README displayed
Solana, Ethereum, and Bitcoin Taproot receive addresses. Those
addresses are retired, the wallet behind them has been deleted, and no
one controls them anymore. Never send funds to them — however small
the amount, anything sent there is unrecoverable.

## Verification Process

1. Email your licensing inquiry to
   [oxyzenQ@proton.me](mailto:oxyzenQ@proton.me).
2. Agree on the tier, the term, and the settlement channel with the
   owner.
3. Settle the payment through the channel agreed in that exchange.
4. Upon confirmation, a license PDF is issued within 48 hours.

The issued license identifies the licensee, the purchased tier, and the
validity period.

## Contact

- Licensing email: [oxyzenQ@proton.me](mailto:oxyzenQ@proton.me)
- GitHub: [@oxyzenQ](https://github.com/oxyzenQ)

## Relationship to Trademarks and Donations

Commercial licensing is separate from trademark licensing — using the
cosmostrix name, logo, or branding in derivative products requires written
permission under [TRADEMARK.md](TRADEMARK.md). Voluntary support through
Open Collective ([opencollective.com/oxyzenQ-systems](https://opencollective.com/oxyzenQ-systems))
is a tip for the open-source project; it is separate from commercial
licensing and grants no commercial rights.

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
