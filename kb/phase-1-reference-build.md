---
type: Decision
title: "Phase 1 reference build: Rust workspace, four containers, 63 scenarios, nine recorded stand-ins"
description: "The operator directed a Phase 1 build on 2026-11-12; the delegate built the ruled scope (R47) as a Rust workspace with a Dockerfile and compose stack, an acceptance suite over the feature files, and nine stand-ins for open decisions recorded as assumptions, not answers; cite R115."
tags: [phase-1, tier-0, build, docker, rust, acceptance, contracts]
status: stable
generated: { by: sa.arb.delegate/claude-fable-5-1, at: 2026-11-12T00:00:00Z }
sources:
  - id: log
    resource: /docs/architecture/DECISIONS_LOG.md
    title: "Decisions log — ruling R115"
    author: human:weiyeh
---
# Phase 1 reference build: Rust workspace, four containers, 63 scenarios, nine recorded stand-ins

## The direction (R115)

"Please build Phase 1 now.  spawn off coding agents.  QA the results and if they pass, then write it into the /opt/git/st_minedefender repo." and "continue until you have a working docker implementation of Phase 1".[^log] The delegate built the ruled scope, R47 (the Tier 0 hosted proxy plus the Layer-1 privacy spine), because the ARB's box-first proposal (RQ1) is unruled.

## What exists in the repository

A Rust workspace of six crates: `md-core` (envelope, ML-DSA-65 signatures, ML-KEM-768 sealing, SHA3-256 audit chain, OreCart, JSON schemas), `md-mailbox` (I19), `md-layer1` (I14 Anonymous Message Service with the per-transaction lookup table, I15 consent projection, I10 anchor sink, I8 metrics sink), `md-localdefender` (the Tier 0 device software), `md-inference-sim` (I4) and `md-acceptance` (cucumber-rs). `contracts/` holds v1 contract files for the seven Phase 1 interfaces and skeleton READMEs for the fifteen others; `features/` holds ten PO-style feature files, 63 scenarios tagged by ruling. One Dockerfile builds four images; the compose stack runs the spine, the simulator and two Tier 0 customer containers. ADR-120; REQ-OPS-05.

## What the build proved

The first QA pass failed on four findings, all fixed; crate tests 196 passed; the acceptance suite 63 scenarios and 452 steps passed; a native end-to-end run passed the ten-step smoke walk (default-deny 403, notice, enable, permitted, OreCart row, chain verifies, consent reaches Layer-1, I4 answers). The Docker image build itself awaits the operator: the delegate's sandbox has no daemon access.

## Nine stand-ins, recorded as assumptions

Scope R47 (RQ1 open); Rust (G11 open, Q114); Docker for the LXC host; one-time setup codes for factory-pressed keys (R68, Q105); a static class catalogue for MDSS (R70); ML-DSA-65, ML-KEM-768, SHA3-256 for the Q88 study; bearer token plus LAN CIDR guard for Q90; an explicit CONNECT proxy for the collection path (G3); a canned-completion simulator for I4 (Q112). Each is replaced when its decision is ruled; none answers it.

## What it does not settle

Q113 (which Phase 1 scope the build serves if RQ1 is ruled box-first), Q114 (the stack), Q115 (the `hosting` layer is level 3 and R47 wants the threat model before level-3 work; this stack ran before the INFOSEC seat exists).

## Related notes

- [Phase 1 done: green suite, staff dogfood, invited alpha before counsel's review](phase-1-done-and-alpha.md)
- [Tiers and release order](tiers-and-release-order.md)
- [Open questions](open-questions.md)

[^log]: Ruling R115, operator's words, in the decisions log.
