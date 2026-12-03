---
type: Decision
title: "Privacy by default and customer ownership"
description: "The box collects nothing by default; the customer owns the box and all data and chooses what is collected."
tags: [principle, ruling]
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
# Privacy by default and customer ownership

## Ruling (R2)

The customer owns the box and all collected data and chooses what is collected.
## Ruling (R1)

The box collects nothing by default; each miner is an explicit opt-in.

This is stronger than the sources' "customer-activated, never auto-enabled" and should be written into
ADR-002 as the gate's authority model: the agent and the miners may observe only what the collection
policy declares, and the policy is checked by something that is not the agent (ADR-0013 in the kit:
a gate declares its authority model).

The principle also fixes what the cloud may ever see: raw ore, session ids, URLs and queries never
leave the box; only consented refined vectors, scrubbed telemetry and signed images cross the home
boundary ([Layers and interfaces](layers-and-interfaces.md)).

## Retention is the customer's too (R14)

"OreCarts have PII and very valuable raw data. the customer can control retention on everything. They just have to have enough disk storage for it."[^log] Retention is a per-class setting beside the consent switches; the Privacy Education Agent reports disk use and projections; when the disk is full the box refuses or warns rather than silently dropping. The audit chain stays outside the retention control (Principle 5), confirmed by R73. Storage is expandable: the box has spare USB ports and accepts commodity disks, which the software must detect, encrypt at rest and mount, because the ore on them is PII and a removable disk can walk; the key is held on the box and wrapped into the backup (R75).

## Privacy by Design. Privacy by Default. (R48)

The governing principle, stated by the operator in those words. By design: privacy is a
property of the architecture built before data moves (the spine before any product, the
pseudonymisation boundary before any buyer, the gate outside the agent before any action).
By default: the untouched configuration is the most private one (nothing collected, every new
connection off, weakness counts off, nothing leaves the box until a switch is set,
push-to-talk voice). Every ADR carries a "by design" and a "by default" fitness line.
REQ-PRV-08. The seven foundational principles behind the phrase are each already present in
rulings R1 to R47.

## Related notes

- [Tiers and release order](tiers-and-release-order.md)
- [Consent model: what is still undecided](consent-model-open-questions.md)
- [Where the threat model should start](threat-model-targets.md)

[^log]: Operator decisions log (rulings quoted verbatim)
