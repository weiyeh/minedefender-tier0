---
type: Status Note
title: "Tier 0 open decisions for the owner as of 2026-11-18"
description: "The decisions raised during the 2026-11-15 to 2026-11-18 session that are still waiting on the project owner."
tags: [tier-0, decisions, open-questions]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:56Z }
sources:
  - id: session
    resource: conversation 2026-11-15 to 2026-11-18
    title: "Working session with the project owner"
    author: human:weiyeh
  - id: ia
    resource: docs/architecture/20261117_054155_tier0_portal_information_architecture.md
    title: "Tier 0 portal information architecture (sections 1 to 15)"
    author: claude-fable-5-2
  - id: rde
    resource: docs/architecture/20261117_043734_proposal_rde_components_for_tier0.md
    title: "Proposal: rde components for Tier 0"
    author: claude-fable-5-2
---

# Tier 0 open decisions for the owner

## Architecture

- Serve the dashboard from the customer's container at a per-customer path, allowing the browser to reach the container (changes R24)?
- Add CPU and memory limits to customer containers?
- Lift R86 for `rdlmt`, `ralb`, `rdlcc` and their prerequisites, or close the rate-limiting gaps with third-party crates?
- Accept a summarised refusal count in the audit chain (changes what R8 records)?

## Content and legal

- Lock any of the five editable slots near fixed rules back into code?
- Who may publish the privacy notice and terms: any admin, or a separate approval?
- Does `/learn` stay public before counsel reviews the lessons?
- Reword the LocalDefender Plus hardware claim?
- Are family, privacy and curious the right three audiences?

## Product

- Hide "Dashboard" and the private-site link from users with no container?
- Keep default deny for a first device, given it stops a new user's first website from loading?
- Prices, models and billing terms (Q118); the payment processor; who ships the box.

## Tooling

- Exclude `tmp/` and `target/` from the codegraph index, or delete the stale cargo cache under `tmp/phase1_build`?

## Goal relationship

Several of these trade ease of adoption against the security rules; they are the owner's to rule on. See [Marketing content system](2026-11-18_000849_tier0-marketing-content-system.md), [Per-customer resources and migration](2026-11-18_000846_tier0-per-customer-resources-and-migration.md), [Real payment path](2026-11-18_000854_tier0-real-payment-path.md) and [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
