---
type: Design Note
title: "The privacy-request service: deletion requests to third parties and buyers"
description: "A high-volume Layer-1 service sends GDPR/CCPA (or similar) delete requests to all third-party data-gathering companies on the customer's behalf, and to buyers when a PII grant ends; cite R98."
tags: [privacy, gdpr, ccpa, layer-1, data-brokers]
status: stable
generated: { by: sa.arb.delegate/claude-opus-5-5, at: 2026-11-06T00:00:00Z }
sources:
  - id: log
    resource: /docs/architecture/DECISIONS_LOG.md
    title: "Decisions log — ruling R98"
    author: human:weiyeh
---
# The privacy-request service: deletion requests to third parties and buyers

## Deletion requests to third-party data gatherers (R98)

"In Layer-1, there is a service to send GDPR/CCPA/etc delete requests to all 3rd party data gathering companies."[^log] On the customer's behalf, Layer-1 asks data brokers and other gatherers to delete what they hold. Component C33; interface I21; REQ-PRV-14; ADR-100.

## The same service revokes buyers

"This high volume service can be also used for the buyers as well."[^log] When a PII grant ends, the buyer receives a deletion request from the same service ([PII sales](pii-sales-time-limited.md), R97).

## A request needs identity

A deletion request must identify the person to the recipient, so this service handles PII at Layer-1 (ARB confirmed 2026-11-07). Which PII leaves the box for it, MineDefender's authority to act as the customer's agent in each jurisdiction (counsel, R62), which companies are covered, default enrolment and how non-compliance is tracked are open (Q101).

## Related notes

- [PII is sold time-limited, directly, to authenticated companies only](pii-sales-time-limited.md)
- [One PII vault per person](pii-vaults-per-person.md)
- [The warrant argument: why move from Tier 0 to Tier 1](warrant-argument.md)

[^log]: Ruling R98, operator's words, in the decisions log.
