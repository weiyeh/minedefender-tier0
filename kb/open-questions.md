---
type: Reference
title: "Open questions — pointer"
description: "Pointer to the live open-question list in the decisions log, with the architecture-changing ones named."
tags: [index, open]
status: draft
generated: { by: sa.arb/claude-opus-5-5, at: 2026-11-10T00:00:00Z }
sources:
  - id: log
    resource: /docs/architecture/DECISIONS_LOG.md
    title: "Operator decisions log (rulings quoted verbatim)"
    author: human:weiyeh
---
# Open questions — pointer

## Where the live list is

The live list with status is the table in `docs/architecture/DECISIONS_LOG.md`; `docs/requirements_questions.txt` is generated from it by `tools/export_open_questions.py` and prints only the open rows and the to-do owners. Rulings outrank both.

## Status as of 2026-11-10 (Phase 1 focus, P4)

The operator adopted the Phase 1 design gate on 2026-11-07 (Q110, ADR-115; see [tiers and release order](tiers-and-release-order.md)) and on 2026-11-10 ruled that everything not needed for Phase 1 is deferred (P4). Open: Q76 (mailbox granularity), Q88 (post-quantum study), Q107 (lookup tables), each pending grilling decision G2. The seven ★ questions are deferred with reasons. The Phase 1 decisions G1–G15 live in `docs/architecture/20261110_phase1_tier0_build_specification.md`. 38 questions are deferred and 6 are to-do work with an owner role. Closed by the operator: Q14, Q91, Q96, Q109's formula part.

## How questions are asked now

Consumer-driven since 2026-11-07: an unknown returns as a question only when it blocks a feature-file scenario or an interface contract, in build order; the ARB reviews the delegate's readings every ten rulings.

## Related notes

- [Consent model: what is still undecided](consent-model-open-questions.md)
- [No TLS interception at any tier](no-interception-metadata-only.md)
- [Tiers and release order](tiers-and-release-order.md)
