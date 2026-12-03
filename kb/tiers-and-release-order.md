---
type: Decision
title: "Tiers and release order"
description: "Tier 0 cloud proxy ships first and only educates; Tier 1 box is opt-in and the first opportunity to monetise."
tags: [product, ruling]
status: stable
generated: { by: sa.arb/claude-fable-5-1, at: 2026-11-01T07:30:00Z }
sources:
  - id: log
    resource: /docs/architecture/DECISIONS_LOG.md
    title: "Operator decisions log (rulings quoted verbatim)"
    author: human:weiyeh
  - id: arch
    resource: /docs/MineDefenderArchitecture.md
    title: "MineDefender Architecture (April 2026)"
    author: human:weiyeh
  - id: pitch
    resource: /docs/ElevatorPitch.docx
    title: "MineDefender Elevator Pitch (April 2026)"
    author: human:weiyeh
---
# Tiers and release order

## Ruling (R1)

Tier 0, the cloud proxy, is the initial release. Tier 1 is the box the customer buys,
owns and controls; it collects nothing by default, the customer opts in miner by miner, and Tier 1 is
the **first opportunity to monetise** the data footprint. Tier 0 collects and educates; it does not sell.

## Consequences for the source documents

Phase 1 success metrics (15 transactions, $75 fees), the
pitch's Tier 0 revenue row ($3–8/mo) and the Tier 0 consent-key clause all assumed Tier 0 sales and
need revision. The Phase 1 Marketplace alpha with simulated buyers becomes a test harness.

## The Phase 1 design gate (Q110, operator 2026-11-07)

"Define done. Adopt Q110's gate: every starred question answered or explicitly deferred past Phase 1, interfaces I1 to I22 at a first contract version, the threat model filed. Everything else is post-Phase-1 by default." This is the test for "Tier 1 design stable" that R62 and R63's counsel review waits on. ADR-115.

## Tiers 2 and 3

add hardware (ODROID-H4+, H4 Ultra), larger local models, more agents, and at Tier 3
per-user household controls. Tier 0 and Tier 1 run the same customer-side software; they are two
deployment targets of one codebase.

## A hardware axis beside the service tiers (R39)

The box comes in hardware tiers: the base gateway, and an upper tier with more memory, GPU power and voice. The service tiers (Tier 0 cloud proxy, Tier 1 box) are a different axis. See [Voice front end and agents that act](voice-front-end-and-agent-actions.md).

## The minimum Phase 1 cloud (R47)

The Tier 0 proxy with metadata collection, education, accounts and billing, plus the privacy
spine: the Anonymous Message Service, the consent projection and the audit-anchor sink, each
built as a contract, a simulator and a service, so Tier 1 lands on a boundary that already
exists. The Security Service is the first Tier 1 cloud increment; backup store, contribution
puller and cohort cache, marketplace and grant ledger, co-signer and remediation feed follow in
levelized order. Q15 closed.

## Tier 0's launch waits for counsel review (R62, R63)

Counsel review is deferred until the Tier 1 design is stable ("c", R62), and Tier 0's customer launch waits for that review ("C", R63).[^log] Tier 0 is still the first release and Phase 1 still builds it; the launch gate means the Tier 1 design must settle before any customer uses Tier 0 (ARB confirmed 2026-11-07). REQ-PRD-08; ADR-065.

## Related notes

- [Privacy by default and customer ownership](privacy-by-default-and-ownership.md)
- [The warrant argument: why move from Tier 0 to Tier 1](warrant-argument.md)
- [Layers and interfaces](layers-and-interfaces.md)

[^log]: Rulings R62 and R63, operator's words, in the decisions log.
