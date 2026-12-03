---
type: Analysis
title: "Tier 0 LocalDefender shop: product page, orders with delivery address, order status and guided transfer"
description: "What was built for buying a LocalDefender and moving data to it, how orders tie to payment, and what remains unbuilt."
tags: [tier-0, portal, localdefender, orders, migration]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:51Z }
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

# Tier 0 LocalDefender orders and transfer

## Product page

`/localdefender` describes the box and lists the two models from the plans table with Order buttons. Its text promises no hardware details, delivery times, regions or warranty.

## Orders

`/order/{plan}` collects a delivery address, then continues to the existing checkout. An order becomes `placed` when the subscription becomes active, on either the return page or the webhook; a unique index on the subscription makes that idempotent. A customer who pays through the old checkout link gets an order with an empty address.

## Order status

`/account/order` shows ordered, shipped, delivered, data moved. The address is editable while the order is `placed`. Admins mark orders shipped (only with a complete address) and delivered from `/admin`.

## Address handling

The delivery address is personal data held in the portal database only. It is never sent to hosting, the customer's container or the payment processor, and never logged.

## Guided transfer

`/account/transfer` wraps the existing export and purge actions in four steps: export, import on the box, check, remove the hosted copy.

## What remains unbuilt

Real payment, fulfilment and shipping, the box's own first-start or import screen, automatic transfer, and any Tier 1 device image.

## Review item

The LocalDefender Plus plan summary seeded in the database makes a hardware claim (more memory, GPU, voice).

## Goal relationship

This is the path from the hosted tier to the firewall the project exists to build. See [Per-customer resources and migration](2026-11-18_000846_tier0-per-customer-resources-and-migration.md), [Real payment path](2026-11-18_000854_tier0-real-payment-path.md) and [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
