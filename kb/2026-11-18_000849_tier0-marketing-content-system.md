---
type: Analysis
title: "Tier 0 marketing content system: editable sections, variants, preview and the content-editor role"
description: "Page text lives in the portal database as named slots that are drafted, previewed and published per variant without a deploy; what stays in code and why."
tags: [tier-0, portal, content, marketing, personalisation]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:49Z }
sources:
  - id: contract
    resource: contracts/portal/README.md
    title: "Portal contract: stores, routes, marketing-controlled content"
    author: claude-fable-5-2
  - id: code
    resource: crates/md-portal/src/
    title: "Portal source: handlers, views, start, private, content, data, shop, store"
    author: claude-fable-5-2
  - id: ia
    resource: docs/architecture/20261117_054155_tier0_portal_information_architecture.md
    title: "Tier 0 portal information architecture (sections 1 to 15)"
    author: claude-fable-5-2
---

# Tier 0 marketing content system

## Slots

A slot is a named section of a page, for example `START-HERO-HEADLINE`. Its built-in text is in the registry in `crates/md-portal/src/content.rs` and shows until something is published. The build reports count 157 slots across every customer page. Editing is at `/admin/content`.

## Publishing without a deploy

Text is stored in the `content` table. Each slot is drafted and published on its own and goes live on the next page load. Every save, publish and removal is audited.

## Variants and personalisation

Each slot can hold several versions; the most specific published one wins: `user:<email>`, then `state:<stage>`, then `for:<audience>`, then `default`. Tokens `{first_name}` and `{email}` are filled per viewer.

## Preview

`?preview=1` shows drafts in place, to admins and content editors only.

## Safety

Stored text is never emitted as HTML. Line slots are plain text; inline and rich slots accept bold, code, headings, lists and links to site paths, `https://` or `mailto:`; everything else is escaped.

## The content-editor role

Admins grant it per user from `/admin`. Editors publish everything except the privacy notice and terms, which they may only draft. Editors cannot open the admin tables.

## What stays in code

Buttons, forms, data values, and statements fixed by rulings: metadata only, off by default, never sold on the hosted plan, secrets shown once, purge is permanent.

## Review item

Five editable slots sit near fixed rules: `ONB-2-WAITING`, `ONB-3-EGRESS`, `DASH-ASK-HELP`, `MIGRATE-STEP-3`, `ACCT-MIGRATE-EXPLAIN`.

## Goal relationship

Wording can improve without code changes while the security promises cannot be edited away. See [Portal pages and user states](2026-11-18_000847_tier0-portal-pages-and-user-states.md), [Open decisions for the owner](2026-11-18_000856_tier0-open-decisions-for-the-owner.md) and [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
