---
type: Status Note
title: "Tier 0 scope and status: built and tested locally, not finished, not open to customers"
description: "What Tier 0 does and does not do, and how it stands against the three-part definition of Phase 1 done (R114)."
tags: [tier-0, phase-1, status]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:43Z }
sources:
  - id: readme
    resource: README-PHASE1.md
    title: "Phase 1 README: how to run, service map, ruling map, stand-ins"
    author: claude-fable-5-2
  - id: session
    resource: conversation 2026-11-15 to 2026-11-18
    title: "Working session with the project owner"
    author: human:weiyeh
---

# Tier 0 scope and status

## What Tier 0 is

A hosted proxy, one container per customer, that records connection metadata only: host, port, time, bytes and connection class. It never opens TLS (R4, R21). Everything starts switched off; the customer enables each class (R8, R41). It teaches what that metadata reveals. It never sells data (R1).

## What Tier 0 is not

No marketplace, refinery, vaults, PII, Security Service, RDF traces or real LLM. The "Ask" feature answers from a canned simulator. Payment is a simulator.

## Status against "Phase 1 done" (R114)

- **Acceptance suite green in staging:** green natively (87 scenarios, 713 steps). No staging environment exists.
- **Staff dogfood:** not started. The compose stack has a staff box for it.
- **Invited alpha under NDA:** not started.

## First Docker run

The stack first built and ran healthy under Docker on the owner's machine on 2026-11-17, after a Dockerfile fix. See [Running Tier 0 locally](2026-11-18_000845_tier0-running-locally.md).

## Repository rename

The repository moved from `/opt/git/st_minedefender` to `/opt/git/minedefender-tier0` on 2026-11-17; a symlink keeps the old path working.

## Goal relationship

Tier 0 exercises the consent, audit-chain and migration machinery that the LocalDefender firewall will carry. See [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
