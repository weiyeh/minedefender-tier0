---
type: Analysis
title: "Tier 0 portal pages and user states: the site map and who sees what"
description: "The nine user states, the pages of the portal grouped by purpose, and the navigation; the information architecture document is authoritative."
tags: [tier-0, portal, information-architecture, pages]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:47Z }
sources:
  - id: ia
    resource: docs/architecture/20261117_054155_tier0_portal_information_architecture.md
    title: "Tier 0 portal information architecture (sections 1 to 15)"
    author: claude-fable-5-2
  - id: contract
    resource: contracts/portal/README.md
    title: "Portal contract: stores, routes, marketing-controlled content"
    author: claude-fable-5-2
  - id: code
    resource: crates/md-portal/src/
    title: "Portal source: handlers, views, start, private, content, data, shop, store"
    author: claude-fable-5-2
---

# Tier 0 portal pages and user states

## User states

Visitor; member (account, no plan); paid (hosted plan, no container); awaiting box; starting; onboarding; active; migrated; admin. A content editor is an extra capability, not a state.

## Public pages

`/` start page, `/learn`, `/plans`, `/localdefender`, `/signup`, `/login`, `/about`, `/help`, `/contact`, `/privacy`, `/terms`, `/forgot-password`.

## Purchase and activation

`/checkout/{plan}`, the external payment page, `/checkout/return`, `/activate`, `/order/{plan}` for box plans.

## Customer pages

`/c/<handle>` private site (login lands here), `/my`, `/onboarding`, `/setup`, `/app` dashboard, `/account`, `/account/data`, `/account/order`, `/account/transfer`.

## Staff pages

`/admin` (users, subscriptions, containers, orders), `/admin/content` (editors and admins).

## Start page personalisation

`/?for=family|privacy|curious` changes the wording. A logged-in user is greeted by name and shown a next-step panel. A script lists what the visitor's browser discloses; it sends and stores nothing.

## Known gaps

Password reset does not work (no outbound email). Privacy and terms are placeholder drafts. Ruling tags such as "(R4)" still appear in older customer text. No one has reviewed the pages in a browser.

## Authoritative sources

`docs/architecture/20261117_054155_tier0_portal_information_architecture.md` and `contracts/portal/README.md`.

## Goal relationship

The pages are how a non-technical customer reaches the consent switches. See [Private site and device setup](2026-11-18_000848_tier0-private-site-and-device-setup.md), [Marketing content system](2026-11-18_000849_tier0-marketing-content-system.md), [My data downloads](2026-11-18_000850_tier0-my-data-downloads.md), [LocalDefender orders and transfer](2026-11-18_000851_tier0-localdefender-orders-and-transfer.md) and [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
