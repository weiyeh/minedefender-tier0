---
type: Analysis
title: "Tier 0 private site per customer: architecture, relay chain and security rules"
description: "Each hosted customer gets a second container with PocketBase hooks and htmx; the browser reaches it only through the portal and hosting relays, and the box stays the enforcer."
tags: [tier-0, site, relay, security]
status: draft
generated: { by: claude-sonnet-5-5, at: 2026-11-18T07:38:02Z }
sources:
  - id: contract
    resource: contracts/site/README.md
    title: "Site contract v1 (normative)"
    author: claude-sonnet-5-5
  - id: siter
    resource: crates/md-portal/src/site.rs
    title: "Portal relay /md/{username}"
    author: claude-sonnet-5-5
  - id: hosting
    resource: crates/md-hosting/src/service.rs
    title: "Hosting site relay and allowlist"
    author: claude-sonnet-5-5
  - id: amend
    resource: docs/architecture/20261118_023954_proposed_amendment_r24_customer_site_relay.md
    title: "Proposed amendment: R24 and the customer site relay"
    author: claude-sonnet-5-5
  - id: old
    resource: kb/2026-11-18_000848_tier0-private-site-and-device-setup.md
    title: "Extends: private site and device setup"
    author: claude-fable-5-2
---

# Tier 0 private site per customer

## The two containers

Beside the box `md-customer-<id>` runs `md-customer-<id>-site`: PocketBase with JavaScript hooks and one htmx page, port 8090 on the compose network, no published port, its own volume at `/pb_data`. It stores only preferences and device names. Every switch, notice action and undo is passed to the box's management API, so default deny and the audit chain stay the box's work.

## The relay chain

Browser, then portal `/md/{handle}/...`, then hosting `/v1/customers/{id}/site/...`, then the site container. The browser never holds a site token or a management token. Hosting adds the site token; the site holds the management token only to call its own box.

## Rules at each hop

- **Portal:** owner only (another handle is a 404 identical to an unknown one); `X-CSRF-Token` required on every write; forwards method, raw path and query, `Content-Type` and body, nothing else; adds four security headers and never passes `Set-Cookie`; replaces the CSRF placeholder in the root page only; replaces an upstream error body with a short fixed sentence.
- **Hosting:** a strict allowlist of method and path pairs after one percent-decoding; dot segments, backslashes and non-ASCII are refused; 64 KiB request cap, 2 MiB response cap; creates a missing site lazily.
- **Site:** the token on every request except the health check; collections and the admin UI are never relayed and rules are locked.

## What the customer gets

Switchboard, notices, activity with undo, tracker view, devices, preferences, and the fixed statements of what is recorded, what is not and what is not covered. Login lands on `/md/{handle}/` once hosting reports a site; the portal dashboard `/app` still works.

## What is open

The relay changes how rule R24 was read. A proposal asks the operator to rule on it; until then it is a proposal ([R24 relay proposal](../docs/architecture/20261118_023954_proposed_amendment_r24_customer_site_relay.md)). The real PocketBase image has not been run by the builders, only by the operator's `scripts/site-test.sh`.

## Goal relationship

The site makes the hosted tier a usable teaching ground for the box without moving enforcement out of the box; every added hop is a risk to weigh against that.
