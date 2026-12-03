---
type: Design Note
title: "Phase 1 done: green suite, staff dogfood, invited alpha before counsel's review"
description: "Phase 1 is done when the acceptance suite is green in staging, staff use Tier 0 on their own traffic, and an invited alpha under NDA and consent has run, all before counsel's full review; customer sign-up stays disabled; cite R114."
tags: [phase-1, tier-0, launch, alpha, counsel]
status: stable
generated: { by: sa.arb.delegate/claude-fable-5-1, at: 2026-11-11T00:00:00Z }
sources:
  - id: log
    resource: /docs/architecture/DECISIONS_LOG.md
    title: "Decisions log — ruling R114"
    author: human:weiyeh
---
# Phase 1 done: green suite, staff dogfood, invited alpha before counsel's review

## Three parts to "done" (R114)

The operator chose option B on G1.[^log] Phase 1 is done when the acceptance suite (feature files and contracts) is green in staging, MineDefender staff have used Tier 0 on their own traffic under an internal consent form, and an invited alpha of outside testers has run under NDA and consent. REQ-PRD-19; ADR-119; build spec §4.1.

## Customers still wait for counsel

R63 keeps Tier 0 from customers until the full legal review, held once the Tier 1 design is stable (R62). Sign-up stays disabled (REQ-PRD-08); staff and alpha accounts exist only through an invited path (pending ARB review).

## Is an alpha tester a customer?

The option's cost was that it strains R63. Whether an unpaid, invited tester under NDA is a customer in R63's sense is a legal reading, so it goes to counsel, with what counsel must see before the alpha starts, the alpha's size, duration, hosting and deletion at its end (Q111).

## Related notes

- [Tiers and release order](tiers-and-release-order.md)
- [The warrant argument: why move from Tier 0 to Tier 1](warrant-argument.md)

[^log]: Ruling R114, operator's words, in the decisions log.
