---
type: Index
title: "Tier 0 knowledge map: where each fact about the hosted service lives"
description: "Hub note for Tier 0. Links every Tier 0 note written on 2026-11-18 and the older notes they build on."
tags: [tier-0, index, map]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:42Z }
sources:
  - id: session
    resource: conversation 2026-11-15 to 2026-11-18
    title: "Working session with the project owner"
    author: human:weiyeh
  - id: ia
    resource: docs/architecture/20261117_054155_tier0_portal_information_architecture.md
    title: "Tier 0 portal information architecture (sections 1 to 15)"
    author: claude-fable-5-2
---

# Tier 0 knowledge map

Start here for anything about Tier 0, the hosted MineDefender service. Each linked note holds one idea. State is as of 2026-11-18.

## What Tier 0 is and where it stands

- [Tier 0 scope and status](2026-11-18_000843_tier0-scope-and-status.md)
- [Verification and test reliability](2026-11-18_000852_tier0-verification-and-test-reliability.md)
- [Blockers before outside users](2026-11-18_000853_tier0-blockers-before-outside-users.md)
- [Open decisions for the owner](2026-11-18_000856_tier0-open-decisions-for-the-owner.md)

## How it is built and run

- [Tier 0 services and ports](2026-11-18_000844_tier0-services-and-ports.md)
- [Running Tier 0 locally](2026-11-18_000845_tier0-running-locally.md)
- [Per-customer resources and migration](2026-11-18_000846_tier0-per-customer-resources-and-migration.md)
- [Tooling caveats: codegraph and graphify](2026-11-18_000857_tier0-tooling-caveats-codegraph-and-graphify.md)

## The customer-facing portal

- [Portal pages and user states](2026-11-18_000847_tier0-portal-pages-and-user-states.md)
- [Private site and device setup](2026-11-18_000848_tier0-private-site-and-device-setup.md)
- [Marketing content system](2026-11-18_000849_tier0-marketing-content-system.md)
- [My data downloads](2026-11-18_000850_tier0-my-data-downloads.md)
- [LocalDefender orders and transfer](2026-11-18_000851_tier0-localdefender-orders-and-transfer.md)

## What comes next

- [Real payment path](2026-11-18_000854_tier0-real-payment-path.md)
- [rde components proposal](2026-11-18_000855_tier0-rde-components-proposal.md)

## Older notes these build on

- [Tiers and release order](tiers-and-release-order.md)
- [Phase 1 done and alpha](phase-1-done-and-alpha.md)
- [Phase 1 reference build](phase-1-reference-build.md)
- [The customer portal, payments and hosting controller](phase-1-customer-portal-and-migration.md)
- [Tier 0 connection metadata collection](tier0-connection-metadata-collection.md)
- [Project goal: AI-resistant personal firewall](2026-11-12_045200_project-goal-ai-resistant-personal-firewall.md)

## Goal relationship

Tier 0 is the hosted forerunner of the LocalDefender box. It runs the same customer-side software in a container, so what is learned here about consent, audit and migration carries to the firewall the project exists to build.
