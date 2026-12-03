---
type: Reference
title: "Source summary: Privacy Education Program (April 2026)"
description: "The twelve lessons the Privacy Education Agent teaches, each with the current reality, the MineDefender difference, what it means, what it does not mean, and an agent teaching note; plus delivery guidelines."
tags: [source, curriculum, agents, education]
status: stable
generated: { by: sa.arb/claude-fable-5-1, at: 2026-11-01T09:20:00Z }
sources:
  - id: curriculum
    resource: /docs/PrivacyEducationProgram.docx
    title: "Privacy Education Program (April 2026)"
    author: human:weiyeh
---
# Source summary: Privacy Education Program (April 2026)

Audience: the Privacy Education Agent first, customers second. Every lesson has five parts: the current reality, the MineDefender difference, what this means for you, what it does not mean, and an agent teaching note. Each "what it does not mean" and teaching note is an assertable behaviour (see [The privacy curriculum is a test oracle](privacy-education-as-test-oracle.md)).

## The twelve lessons

1. **Who collects your data now** — brokers, invisibly; MineDefender does not erase existing broker profiles; the agent must say "no" to "am I fully protected".
2. **Who profits, and why that changes** — the customer becomes the supplier; revenue is real but not guaranteed; give ranges from the customer's own miner configuration.
3. **What consent means** — per-transaction, informed, reversible; revocation stops future use but does not undo a completed sale; say so before the first sale. (Amended by R7/R10/R13: consent per connection class; revocation per stage and on the cloud; buyers named and approved; time-limited grants.)
4. **What MineDefender can and cannot see** — Tier 0 browser traffic only (to be rewritten for metadata-only, R21); Tier 1 adds all home devices and streaming metadata; neither sees encrypted content; the agent must proactively state what it cannot see.
5. **What "anonymised" means** — the Refinery strips URLs, queries, merchants, session ids and exact times; three levels; no anonymisation is perfect; Level 3 is stronger; not selling is always available.
6. **The audit trail** — every movement recorded; anomalies notified; it does not cover brokers outside MineDefender; the agent explains event types in plain language.
7. **Reading a Product Card** — seven fields; locked cards as disclosures of what is not captured; walk the customer through the first card before consent. (Amended by R13: the card names the buyer and the grant term.)
8. **The upgrade path** — Tier 0 vs Tier 1 capability table; what Tier 1 still cannot see (encrypted content, traffic away from home, pinned apps); personalised uplift estimates labelled as inference.
9. **MineDefender vs a VPN** — complementary: a VPN hides your IP from sites, MineDefender makes your data visible to you; it does not make you anonymous to sites.
10. **What MineDefender does and does not do with your data** — local storage, local refining, local agents, consent-gated sale, audit log; never to external AI providers, never for training, never without consent; "an engineer cannot bypass it by changing a configuration".
11. **How timing affects value** — the latency tiers and their premiums; real-time applies only to cohort products; show the earnings delta to the next tier.
12. **The services and how anonymity determines what you sell** — cohort services (Group Buy, Flash Sale, Investment), pseudonymous (Ad Marketplace, Search Proxy, News, Donation), rights-monetising (Privacy Delete, Privacy Legal); each independent; per-sale or revocable subscription consent.

## Delivery guidelines

Teach in context, triggered by actions, never as unsolicited lectures; always state both halves; use the customer's own data as the example; show missed earnings; show the latency premium concretely; escalate audit anomalies unprompted; introduce Privacy Delete and Privacy Legal at onboarding; do not oversell — understate and over-deliver. New lesson to add: the warrant argument (ruling R5).
