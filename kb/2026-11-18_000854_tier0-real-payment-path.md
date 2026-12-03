---
type: Analysis
title: "Tier 0 real payment: what exists, the owner decisions needed, and the code work"
description: "The simulator copies Stripe Checkout behind one adapter; real payment needs a processor account, five decisions and five pieces of code."
tags: [tier-0, payment, stripe, billing]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:54Z }
sources:
  - id: code
    resource: crates/md-portal/src/
    title: "Portal source: handlers, views, start, private, content, data, shop, store"
    author: claude-fable-5-2
  - id: session
    resource: conversation 2026-11-15 to 2026-11-18
    title: "Working session with the project owner"
    author: human:weiyeh
---

# Tier 0 real payment path

## What exists

A simulator shaped like Stripe Checkout: session, hosted page, signed webhook. The processor sits behind one `Processor` adapter in the portal. No card data touches the portal. The Hosted plan is labelled monthly but is charged once: no renewal, failed-payment handling or cancellation.

## Decisions only the owner can make

Processor (R36: card first); prices and terms (Q118); business entity and bank account; tax collection; publishing terms, privacy and refund text and clearing the counsel gate.

## Code work

1. A real processor adapter beside the simulator, selected by configuration.
2. Webhook verification in the processor's format, with replay protection.
3. Subscriptions for the Hosted plan, and a policy for a container whose payment lapses.
4. Customer billing pages: cancel, update card, receipts; admin refunds.
5. Order records for the box, which now exist; see [LocalDefender orders and transfer](2026-11-18_000851_tier0-localdefender-orders-and-transfer.md).

## Deployment prerequisites

HTTPS on a real domain for the return page and webhook; outbound email; production secrets supplied by the owner. Live keys are not for an AI agent to handle.

## Suggested order

Test-mode keys, then the adapter and one-time payments, then subscriptions, then HTTPS and legal text, then live keys after counsel.

## Goal relationship

Payment makes someone a customer, which triggers the legal gate. See [Blockers before outside users](2026-11-18_000853_tier0-blockers-before-outside-users.md) and [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
