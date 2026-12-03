---
type: Analysis
title: "Tier 0 My data: readable downloads of everything held for a customer, and change password"
description: "The /account/data page, the six downloads, what they never contain, the 10,000-record cap, and the change-password form."
tags: [tier-0, portal, data-export, privacy]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:50Z }
sources:
  - id: code
    resource: crates/md-portal/src/
    title: "Portal source: handlers, views, start, private, content, data, shop, store"
    author: claude-fable-5-2
  - id: ia
    resource: docs/architecture/20261117_054155_tier0_portal_information_architecture.md
    title: "Tier 0 portal information architecture (sections 1 to 15)"
    author: claude-fable-5-2
  - id: contract
    resource: contracts/portal/README.md
    title: "Portal contract: stores, routes, marketing-controlled content"
    author: claude-fable-5-2
---

# Tier 0 My data downloads

## The page

`/account/data`, for any logged-in user. It lists what is held and where: in the customer's container or in their account.

## The downloads

`connections.csv`, `connections.json`, `switchboard.json`, `audit-chain.json`, `account.json`, `everything.json`. Orders with their delivery address are in the account file. Every download is recorded as `data.downloaded` in the account's audit trail.

## What a download never contains

Proxy password, management or hosting token, pseudonym, mailbox id, password hash, session or CSRF token, internal ids, or another user's data. Files are built from explicitly chosen fields. Unclassified audit payload fields are dropped and named in `payload_fields_omitted`.

## The cap

The box returns at most the newest 10,000 connection records with no paging. The page and the JSON files report `truncated` and `limit`; the CSV reports it in response headers. Audit events page fully, with a safety ceiling of 100,000.

## CSV safety

Cells beginning with `=`, `+`, `-`, `@`, tab or carriage return get a leading quote, because host names come from the network.

## Change password

A form on `/account`. Success stores the new hash, logs out the user's other sessions and records `password.changed`.

## Not the migration bundle

The encrypted bundle for moving to a box is separate; see [Per-customer resources and migration](2026-11-18_000846_tier0-per-customer-resources-and-migration.md).

## Goal relationship

A customer who can read everything held about them can check the product's claims. See [Portal pages and user states](2026-11-18_000847_tier0-portal-pages-and-user-states.md) and [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
