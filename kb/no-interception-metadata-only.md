---
type: Decision
title: "No TLS interception by default; content classes are separate opt-ins"
description: "Tier 0 never intercepts and nothing intercepts by default; search, cart and payment are separate opt-ins for which the LocalDefender may terminate TLS, mechanism to be determined."
tags: [ruling, architecture, open]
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
  - id: curriculum
    resource: /docs/PrivacyEducationProgram.docx
    title: "Privacy Education Program (April 2026)"
    author: human:weiyeh
---
# No TLS interception at any tier

## Ruling (R4)

"Tier-0 will not intercept, it will only gather the metadata." No tier decrypts content.

## Why it matters

It removes the CA-key custody problem from both tiers, keeps the legal posture
(metadata versus content, one-party consent) uniform, and makes Tier 1's passive-bridge story true
everywhere.

## What it breaks in the sources

The documented Tier 0 stack is mitmproxy with a customer-installed
CA, and the three OreCart schemas use decrypted fields: `browsing_ore.url`, `page_title`,
`scroll_depth`; `search_ore.query`, `clicked_url`; `purchase_ore.amount_cents`, `event_type`. None
exist in metadata. A non-intercepting proxy sees the destination host (CONNECT/SNI), timing and bytes.

What Tier 0 collects instead (Q3b, R21) and the candidate mechanisms are in [Tier 0 collects connection metadata to show what trackers see](tier0-connection-metadata-collection.md).

## Amendment (R22): content classes as separate opt-ins, possibly by TLS termination on the box

"I believe the LocalDefender could act as the TLS owner to the final destination site. Of course we would only do that if the customer signed on for search collection or cart collection or payment collection. Each are different opt-ins."[^log] So "no interception" holds at Tier 0 and by default everywhere; on the LocalDefender a customer may opt into search, cart or payment collection separately, and for those classes only the box may terminate TLS — or a client-side source may be chosen instead; the best way is still to be determined (Q35). If termination is chosen: a device-generated CA whose key never leaves the box, a per-class rule, a pinning bypass list, minimise-at-capture for payment (never card numbers or credentials), and disclosure that these classes are content inspection, not metadata.

## Related notes

- [Tier 0 collects connection metadata to show what trackers see](tier0-connection-metadata-collection.md)
- [Tiers and release order](tiers-and-release-order.md)
- [The footprint migration bundle (Tier 0 → Tier 1)](footprint-migration-bundle.md)
- [Open questions — pointer](open-questions.md)

[^log]: Operator decisions log (rulings quoted verbatim)
