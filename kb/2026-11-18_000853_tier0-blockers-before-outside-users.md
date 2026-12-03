---
type: Analysis
title: "Tier 0 blockers before any outside user: legal gate, TLS, secrets, sign-up mode, exposed ports"
description: "What must change before friendly users or customers can use Tier 0, separated into legal, deployment and product blockers."
tags: [tier-0, deployment, security, launch, counsel]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:53Z }
sources:
  - id: readme
    resource: README-PHASE1.md
    title: "Phase 1 README: how to run, service map, ruling map, stand-ins"
    author: claude-fable-5-2
  - id: compose
    resource: docker-compose.yml
    title: "Compose stack and dev defaults"
    author: claude-fable-5-2
  - id: session
    resource: conversation 2026-11-15 to 2026-11-18
    title: "Working session with the project owner"
    author: human:weiyeh
---

# Tier 0 blockers before outside users

## Legal gate

R63 and R114 keep customer sign-up disabled until counsel's review. Whether an invited tester under NDA is a customer is an open question for counsel (Q111, Q117). The lessons are marked "counsel review pending". Privacy notice and terms are placeholder drafts.

## Deployment blockers

- No TLS anywhere: the session cookie and proxy credentials travel in clear text.
- Every secret in the compose file is a published dev default.
- The dev compose sets sign-up to `open`; production must be `invited`.
- Internal ports 8100 to 8104 are published on the host.
- Hosting runs as root with the Docker socket; the threat model that should precede it (Q115) is not filed.

## Product blockers

- Payment is a simulator at placeholder prices (Q118).
- No outbound email, so no password reset or receipts.
- No rate limiting on login, sign-up, the proxy or the mailbox. See [rde components proposal](2026-11-18_000855_tier0-rde-components-proposal.md).

## Proposed alpha profile, not built

Invite-only sign-up, generated secrets, a TLS reverse proxy in front of the portal, internal ports unpublished, a comped hosted plan.

## Goal relationship

A product whose promise is that an attacker cannot get in must not be exposed with default credentials. See [Tier 0 scope and status](2026-11-18_000843_tier0-scope-and-status.md), [Real payment path](2026-11-18_000854_tier0-real-payment-path.md) and [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
