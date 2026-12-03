---
type: Analysis
title: "Tier 0 private site: login forwards each customer to /c/<handle>, a four-step device guide"
description: "What the private site is, how it is protected, the four steps, and where it falls short of being simple enough for a non-technical user."
tags: [tier-0, portal, onboarding, proxy, usability]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:48Z }
sources:
  - id: code
    resource: crates/md-portal/src/
    title: "Portal source: handlers, views, start, private, content, data, shop, store"
    author: claude-fable-5-2
  - id: ia
    resource: docs/architecture/20261117_054155_tier0_portal_information_architecture.md
    title: "Tier 0 portal information architecture (sections 1 to 15)"
    author: claude-fable-5-2
  - id: session
    resource: conversation 2026-11-15 to 2026-11-18
    title: "Working session with the project owner"
    author: human:weiyeh
---

# Tier 0 private site and device setup

## What it is

Every activated customer has the address `/c/<handle>`, where the handle is their proxy username. Login forwards there; `/my` is the navigation link. Only the owner can open it; any other handle answers "not found".

## The four steps

1. Choose the device: iPhone or iPad, Android, Windows, Mac. The page pre-selects from the browser's User-Agent, which is not stored.
2. Your four details: server, port, username, and a password revealed only on request; each reveal is audited.
3. Numbered instructions for that device with the customer's own details written into them.
4. "Check it worked": polls the customer's container and reports starting, nothing yet, or working.

## What "private" means today

A private address on the shared portal that shows and points at the customer's own container. The page is not served from inside the container.

## Where it falls short for a non-technical user

- After setup no website opens until each class is enabled on the dashboard (default deny). This is the likeliest place to give up.
- Phones need about ten manual steps; an authenticated proxy cannot be installed from a web page.
- Android wording varies by maker.
- Step 4 cannot tell devices apart.
- The device steps were written from knowledge, not tried on devices.

## Goal relationship

The firewall only protects devices that are actually pointed at it; this page is that step. See [Portal pages and user states](2026-11-18_000847_tier0-portal-pages-and-user-states.md), [Running Tier 0 locally](2026-11-18_000845_tier0-running-locally.md) and [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
