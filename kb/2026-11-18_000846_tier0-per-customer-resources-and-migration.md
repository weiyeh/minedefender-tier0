---
type: Analysis
title: "Tier 0 per-customer resources: what is isolated, what migrates to a LocalDefender, and the limits"
description: "Each customer has a container, volume, proxy port and credentials that export as one encrypted bundle; the web UI and account are shared; no resource limits; 100-customer port ceiling."
tags: [tier-0, isolation, migration, scaling]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:46Z }
sources:
  - id: readme
    resource: README-PHASE1.md
    title: "Phase 1 README: how to run, service map, ruling map, stand-ins"
    author: claude-fable-5-2
  - id: ia
    resource: docs/architecture/20261117_054155_tier0_portal_information_architecture.md
    title: "Tier 0 portal information architecture (sections 1 to 15)"
    author: claude-fable-5-2
  - id: session
    resource: conversation 2026-11-15 to 2026-11-18
    title: "Working session with the project owner"
    author: human:weiyeh
---

# Tier 0 per-customer resources and migration

## What each customer has alone

One container running the LocalDefender software; one volume holding identity keys, switchboard, connection records (OreCart), audit chain and outbox, each a SQLite file or JSON; one proxy port and one set of proxy credentials.

## What is shared

The portal web UI, the account, billing, orders and marketing content live in the shared portal database and do not migrate.

## How data moves to a LocalDefender

The container exports one encrypted bundle (I11) under a key shown once. A fresh box imports it, verifies the audit chain and continues it from a `restore` entry (R81). The customer then confirms and the hosted copy is purged with an audited `hosting.purge` (R5).

## Limits found

- No CPU or memory limits on customer containers.
- The port range 20000 to 20099 caps one host at 100 customers.
- The box's import is an API call only; no customer-usable screen exists.

## Corrections to assumptions

There is no PocketBase; the portal is Rust, htmx and SQLite (stand-in A-10). There are no RDF traces yet; Phase 1 stores plain metadata rows.

## Open architecture question

Serving the dashboard from inside the customer's container, at a per-customer path, would let the UI migrate with the data. It conflicts with R24, which keeps the browser away from the container. See [Open decisions for the owner](2026-11-18_000856_tier0-open-decisions-for-the-owner.md).

## Goal relationship

Isolation per customer and a verifiable migration are what make the hosted tier a safe on-ramp to the box. See [Private site and device setup](2026-11-18_000848_tier0-private-site-and-device-setup.md) and [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
