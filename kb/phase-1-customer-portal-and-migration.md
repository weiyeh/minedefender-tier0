---
type: Decision
title: "The customer portal, payments and hosting controller: sign up, pay, activate, one container per customer, migrate to a LocalDefender"
description: "R116 orders a public landing page with plans, sign-up, payment and activation, a logged-in customer UI with its own database, no gathering before activation, one container per customer and a verified migration to a LocalDefender; the reference build adds the portal, a payments simulator and a hosting controller; cite R116."
tags: [phase-1, tier-0, portal, billing, hosting, migration, onboarding]
status: stable
generated: { by: sa.arb.delegate/claude-fable-5-1, at: 2026-11-12T00:00:00Z }
sources:
  - id: log
    resource: /docs/architecture/DECISIONS_LOG.md
    title: "Decisions log — ruling R116"
    author: human:weiyeh
---
# The customer portal, payments and hosting controller: sign up, pay, activate, one container per customer, migrate to a LocalDefender

## What the operator ruled (R116)

"There should be a company landing page for anyone who is not logged in and can use to signup, pay for, and activate their subscription with a page that displays the choices of plans (plan 0 is hosted only, plan 1 is LocalDefender, etc)."[^log] Once logged in, a UI with its own database carries the whole first-day flow; "Only once they are logged in properly will it make sense to start gathering data on their behalf."[^log] Every customer's gathered data is held in a separate container that can be migrated to the LocalDefender on upgrade, and the operator wants that verified. REQ-PRD-20, REQ-PRD-21, REQ-PRV-18, REQ-OPS-06, REQ-OPS-07; ADR-121.

## The shape in the reference build

The portal is the identified side of the hosting layer: email, password hash, plan, payment references and the account→container link live there and nowhere else (R24). Activation asks the hosting controller for a container; the controller allocates a setup code at the mailbox, creates one container and one volume, and keeps the only mapping. The customer's devices use the container's proxy with per-customer credentials; a request without them is refused and records nothing (R41). The dashboard reaches the container only through the controller's reverse proxy; the browser never sees a management token, mailbox id or pseudonym.

## Migration on upgrade (R6, R26, R81, R5)

The hosted container exports one encrypted bundle (I11) under a key shown once to the customer; the new LocalDefender imports it, verifies the audit chain and continues it from a `restore` entry; the customer confirms, and the hosted copy is purged with an audited `hosting.purge`.

## Stand-ins, not answers

A-10 Rust + htmx + SQLite for the portal (the operator's "e.g. htmx + pocketbase" is an example); A-11 a simulated processor behind an adapter (R36 card first); A-12 placeholder plans and prices (Q118); A-13 sign-up `invited` by default (R63, R114; Q117); A-14 per-customer proxy credentials; A-15 a random migration key shown once (the fob is Tier 1).

## Related notes

- [Phase 1 reference build](phase-1-reference-build.md)
- [Phase 1 done: green suite, staff dogfood, invited alpha before counsel's review](phase-1-done-and-alpha.md)
- [Tiers and release order](tiers-and-release-order.md)

[^log]: Ruling R116, operator's words, in the decisions log.
