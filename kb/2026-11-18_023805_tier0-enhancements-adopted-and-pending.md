---
type: Decision
title: "Tier 0 enhancements from the original design: adopted so far and still pending"
description: "Of the ten enhancements E1 to E10 found in the original MineDefender design, E1, E2, E3, E4 and part of E9 are built; E5 to E8 and E10 and the three decisions D1 to D3 are not."
tags: [tier-0, enhancements, backlog]
status: draft
generated: { by: claude-sonnet-5-5, at: 2026-11-18T07:38:05Z }
sources:
  - id: plan
    resource: /home/weiyeh/.claude/plans/please-make-a-plan-synchronous-avalanche.md
    title: "Tier 0 design enhancements found in the original material (E1 to E10, D1 to D3)"
    author: human:weiyeh
  - id: hosting
    resource: crates/md-hosting/src/service.rs
    title: "Capacity guard and clean-up"
    author: claude-sonnet-5-5
  - id: site
    resource: contracts/site/README.md
    title: "Fixed statements and status"
    author: claude-sonnet-5-5
  - id: open
    resource: kb/2026-11-18_000856_tier0-open-decisions-for-the-owner.md
    title: "Extends: open decisions for the owner"
    author: claude-fable-5-2
---

# Tier 0 enhancements: adopted and pending

## Adopted

- **E1 capacity guard with a warning threshold:** built in hosting (`MD_MAX_CUSTOMERS`, `MD_WARN_CUSTOMERS`, `GET /v1/capacity`). Not yet shown on the portal admin page.
- **E2 clean-up on partial provisioning failure:** built, and it covers two containers.
- **E3 what is recorded and what is not:** the private site states both halves in fixed text, returned by `/api/md/coverage`.
- **E4 coverage gaps:** the same fixed statements say what the hosted service cannot see. The `/localdefender` page does not yet carry them.
- **E9 resource budget:** the limits can be set; the measured budget per customer does not exist.

## Pending

- **E5 lessons in the five-part structure:** the box still has five lessons.
- **E6 scheduled audit-chain verification with a visible result and a notice on failure:** the site shows a verification on request only.
- **E7 verification summary before purge:** needs a small box endpoint.
- **E8 migration status the customer can follow, each step audited.**
- **E10 local-only inference rules:** waits for the inference ruling.

## Decisions for the owner

- **D1 frozen safety net after migration:** conflicts with the purge on confirmation (R5).
- **D2 DNS as a second metadata source:** new collection.
- **D3 quantified upgrade pitch:** conflicts with the rule against earnings promises.

These three are listed with the other open items in [Tier 0 open decisions for the owner](2026-11-18_000856_tier0-open-decisions-for-the-owner.md).

## Goal relationship

Each adopted item makes the hosted tier more honest about what it protects; each pending item is a place where the hosted tier is still weaker than the box.
