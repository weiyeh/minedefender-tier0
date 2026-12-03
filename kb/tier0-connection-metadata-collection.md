---
type: Decision
title: "Tier 0 collects connection metadata to show what trackers see"
description: "Tier 0 is a non-intercepting proxy or VPN endpoint collecting connection metadata only, so the Privacy Education Agent can demonstrate what third-party trackers see and how they target ads (R21, Q3b)."
tags: [tier-0, metadata, education, ruling]
status: stable
generated: { by: sa.arb.delegate/claude-opus-5-5, at: 2026-11-02T05:29:16Z }
sources:
  - id: log
    resource: /docs/architecture/DECISIONS_LOG.md
    title: "Decisions log — ruling R21"
    author: human:weiyeh
---
# Tier 0 collects connection metadata to show what trackers see

## Q3b — ANSWERED: Tier 0 collects connection metadata to demonstrate what trackers see (R21)

"It only collects metadata, so it can illustrate to the customer the data that can be collected by third party trackers. It can also provide examples of how they would use that data to target ads to them."[^log] Tier 0 is a non-intercepting proxy or VPN endpoint: destination hosts, timing, byte counts, session shape, device fingerprint. The Privacy Education Agent reconstructs the tracker's view from that alone and shows worked targeting examples. The Tier 0 OreCart becomes a connection-metadata schema; Lesson 4's "what Tier 0 can see" list is rewritten to match; the migration bundle carries the same signal class Tier 1 produces. Open (Q34): the Search and Purchase miners need decrypted fields no tier can observe on the wire — retire them or add a client-side source.

## The three candidate mechanisms as originally posed

The Tier 0 collection mechanism must be one of:
1. a browser extension as the miner — keeps URLs, titles, searches and purchases client-side with
   permission; no proxy, no CA; the "pipe not pixel" coverage argument then applies from Tier 1 only;
2. a non-intercepting proxy or VPN endpoint — domains, timing, bytes; Search and Purchase miners
   cannot exist at Tier 0; Browsing reduces to domain and session patterns;
3. DNS only via unbound — domains and timing; least coverage, simplest setup.
The choice decides the Tier 0 OreCart schemas, which Phase 1 miners survive, what the Privacy Education
Agent can show, and whether the [The footprint migration bundle (Tier 0 → Tier 1)](footprint-migration-bundle.md) carries content-level or domain-level history.

## Related notes

- [No TLS interception by default; content classes are separate opt-ins](no-interception-metadata-only.md)
- [The footprint migration bundle (Tier 0 → Tier 1)](footprint-migration-bundle.md)
- [Tiers and release order](tiers-and-release-order.md)

[^log]: Ruling R21, operator's words, in the decisions log.
