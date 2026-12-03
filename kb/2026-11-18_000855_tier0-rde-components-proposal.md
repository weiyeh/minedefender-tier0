---
type: Analysis
title: "Tier 0 and rde: six weak points found and the rde components proposed for them"
description: "Summary of the 2026-11-17 proposal: rde cannot replace the framework but its throttle, rate limiter and fixed queue would close real gaps; on hold under R86."
tags: [tier-0, rde, rate-limiting, scalability, security]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:55Z }
sources:
  - id: rde
    resource: docs/architecture/20261117_043734_proposal_rde_components_for_tier0.md
    title: "Proposal: rde components for Tier 0"
    author: claude-fable-5-2
  - id: session
    resource: conversation 2026-11-15 to 2026-11-18
    title: "Working session with the project owner"
    author: human:weiyeh
---

# Tier 0 and rde components

## What rde offers

A Rust port of Bloomberg's BDE with 350 components accepted at its 98-point bar and no `unsafe` by default. It has no networking, async runtime, database or post-quantum cryptography, so it cannot replace tokio, axum, rusqlite or the ML-DSA and ML-KEM crates.

## Weak points found in Tier 0

- W1: no rate limiting or connection cap anywhere; the proxy spawns a task per connection.
- W2: login runs Argon2 per attempt with no attempt limit.
- W3: every refused proxy request writes an audit event without bound.
- W4: SQLite writes run on async workers under a mutex, one commit per row.
- W5: mailbox `setup` and `reauth` are unauthenticated and unlimited.
- W6: secrets sit in ordinary memory.

## Proposed uses

`rdlmt::Throttle` and `ralb::LeakyBucket` or `RateLimiter` for W1, W2 and W5; a per-class throttle for W3; `rdlcc::FixedQueue` feeding one batching writer thread for W4; guard-paged memory for W6 only with a design note.

## Conditions

R86 holds rde until technology selection. rde's licence is pre-release. It must be a pinned git dependency or vendored for the Docker build. Assessments were not read in full and nothing was benchmarked.

## Not recommended

Swapping `base64`, `hex`, `chrono` or `tracing` for rde equivalents, or enabling `hw-accel`.

## Goal relationship

Bounded resource use is part of resisting a patient automated attacker. See [Blockers before outside users](2026-11-18_000853_tier0-blockers-before-outside-users.md), [Open decisions for the owner](2026-11-18_000856_tier0-open-decisions-for-the-owner.md) and [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
