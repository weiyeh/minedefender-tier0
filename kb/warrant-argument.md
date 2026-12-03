---
type: Decision
title: "The warrant argument: why move from Tier 0 to Tier 1"
description: "The Tier 0 to Tier 1 incentive is the warrant distinction; it requires a verifiable purge of the cloud copy after migration."
tags: [product, legal, ruling]
status: stable
generated: { by: sa.arb/claude-fable-5-1, at: 2026-11-01T07:30:00Z }
sources:
  - id: log
    resource: /docs/architecture/DECISIONS_LOG.md
    title: "Operator decisions log (rulings quoted verbatim)"
    author: human:weiyeh
  - id: curriculum
    resource: /docs/PrivacyEducationProgram.docx
    title: "Privacy Education Program (April 2026)"
    author: human:weiyeh
---
# The warrant argument: why move from Tier 0 to Tier 1

## Ruling (R5)

The incentive to migrate is privacy under law: data held on a server by a third party
can be obtained by subpoena or order (third-party doctrine, Stored Communications Act, with Carpenter
narrowing it for some categories); data on a device in the home needs a warrant. The Privacy Education
Agent conveys this.

## Design consequences

- At Tier 0, MineDefender is the third party; the education must say plainly that Tier 0 data is
  compellable from MineDefender. That is honest and is the upgrade argument.
- The argument holds after migration only if the cloud copy is destroyed: the upgrade path needs a
  purge step with its own audit event (`hosting.purge`, sibling of `export.upgrade`), verifiable by
  the customer.
- Counsel should vet the lesson's wording: exigent circumstances, consent searches and border searches
  are exceptions customers will hear about.

## Counsel review deferred until the Tier 1 design is stable (R62)

Offered a phased review, one full review now, or deferral, the operator chose deferral: "c".[^log] The lesson's wording is reviewed with the rest of the legal list once the Tier 1 design is stable. Whether Tier 0, which teaches this lesson in Phase 1, launches before that review is open (Q72) (ARB confirmed 2026-11-07).

## The backup must be zero-knowledge for the argument to hold

R26 adds an encrypted cloud backup. It stays consistent with the warrant argument only if MineDefender verifiably cannot decrypt it: client-side encryption, keys derived from the customer's password and device keys, no escrow. The lesson should say "we hold your backup; we cannot read it."

## Buyers pay in a MineDefender token, eventually (R36)

Businesses will buy a MineDefender cryptocurrency to obtain time-limited, rescindable grants to data customers opted in; the buyer side is identified, the customer side stays pseudonymous. See [Voice front end and agents that act](voice-front-end-and-agent-actions.md).

## The argument holds at the cloud too (R45)

Layer-1 holds no household's vectors at rest, only finished k-anonymised aggregates under live grants, pulled per grant and deleted after the build. See [Layer-1 holds no per-box vectors at rest](bounded-contribution-and-cohort-cache.md).

## Related notes

- [Tiers and release order](tiers-and-release-order.md)
- [The footprint migration bundle (Tier 0 → Tier 1)](footprint-migration-bundle.md)
- [The privacy curriculum is a test oracle](privacy-education-as-test-oracle.md)

[^log]: Ruling R62, operator's words, in the decisions log.
