---
type: Design Note
title: "The footprint migration bundle (Tier 0 → Tier 1)"
description: "The Tier 0 to Tier 1 export is a level-1 contract: versioned format, schema, round-trip test, purge event."
tags: [architecture, contract, ruling]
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
---
# The footprint migration bundle (Tier 0 → Tier 1)

## Ruling (R6)

The customer's digital footprint is collected so that it migrates easily to the
Tier 1 device.

## What it is in kit terms

A level-1 contract: a versioned export format with a schema and a
round-trip test, built before either side's software depends on it. Contents per the sources:
OreCart files (plain SQLite), the customer's pgvector slice (`pg_dump --schema=cust_{id}`), agent
context and Open-WebUI history, and the customer's audit history. Proposed as interface I11 in the
topology draft.

## Coupled to

the [The warrant argument: why move from Tier 0 to Tier 1](warrant-argument.md): migration must end with a verifiable purge of the cloud copy,
or the privacy gain is nominal. Coupled to [Tier 0 collects connection metadata](tier0-connection-metadata-collection.md): what the bundle carries
depends on the Tier 0 collection mechanism.

## The same bundle backs the encrypted backup service (R26)

"Note that we will give the customers an encrypted backup service in case their localdirector crashes. Then only with their password and keys can we as MineDefender restore a new box with their data."[^log] The backup is zero-knowledge: the box encrypts its state with keys derived from the customer's password and device keys, MineDefender stores ciphertext only, and a replacement box is restored only with the customer's secrets — no escrow. Scope: settings, preferences and data — network and class settings, consent switches, approved buyers and grants, allowed patterns, OreCarts, vectors, agent context and the local audit copy — so a restored box is the same box to the customer. One bundle format serves migration and backup. Key loss means data loss, so onboarding issues a recovery key; backups are audited and disclosed as a consent class the customer can turn off. Restoring the backup is the single replacement and migration path, and it carries and continues the audit chain (R81); the recovery key is the fob and its 2-of-3 recovery (R78, R80).

## Related notes

- [The warrant argument: why move from Tier 0 to Tier 1](warrant-argument.md)
- [Layers and interfaces](layers-and-interfaces.md)
- [Contracts first, simulators second](contracts-first-and-simulators.md)

[^log]: Operator decisions log (rulings quoted verbatim)
