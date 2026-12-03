---
type: Design Note
title: "The privacy curriculum is a test oracle"
description: "The curriculum's 'what it does not mean' sentences are assertable disclosures that make the Privacy Education Agent testable."
tags: [qa, agents]
status: stable
generated: { by: sa.arb/claude-fable-5-1, at: 2026-11-01T07:30:00Z }
sources:
  - id: curriculum
    resource: /docs/PrivacyEducationProgram.docx
    title: "Privacy Education Program (April 2026)"
    author: human:weiyeh
---
# The privacy curriculum is a test oracle

The Privacy Education Program gives twelve lessons, each with "what it does not mean" and an "agent
teaching note". Those sentences are assertable: an agent answer about Netflix at Tier 0 must say
streaming is not captured; a first consent must be preceded by a Product Card walkthrough; an
`egress.anomaly` must be surfaced unprompted. That makes the Privacy Education Agent testable in the
kit's style — a disclosure test per lesson, run against replayed customer data — rather than judged by
impression. The [The warrant argument: why move from Tier 0 to Tier 1](warrant-argument.md) lesson joins the set once written.

## Related notes

- [The warrant argument: why move from Tier 0 to Tier 1](warrant-argument.md)
- [Contracts first, simulators second](contracts-first-and-simulators.md)
