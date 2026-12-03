---
type: Analysis
title: "Tier 0 services and ports: eight compose services plus one container per customer"
description: "The services of the Phase 1 compose stack, what each does, its port, and who is allowed to talk to whom."
tags: [tier-0, architecture, docker, ports]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:44Z }
sources:
  - id: readme
    resource: README-PHASE1.md
    title: "Phase 1 README: how to run, service map, ruling map, stand-ins"
    author: claude-fable-5-2
  - id: compose
    resource: docker-compose.yml
    title: "Compose stack and dev defaults"
    author: claude-fable-5-2
---

# Tier 0 services and ports

## The services

| Service | Crate | Host port | Role |
|---|---|---|---|
| portal | md-portal | 8000 | Web UI, accounts, plans, orders, marketing content |
| payments-sim | md-payments-sim | 8103 | Stripe-Checkout-shaped payment simulator |
| hosting | md-hosting | 8104 | Creates one container per customer; relays management calls |
| mailbox | md-mailbox | 8100 | Keyed mailbox exchange (I19) |
| layer1 | md-layer1 | 8101 | Anonymous Message Service, consent projection, anchor sink |
| inference-sim | md-inference-sim | 8102 | Canned completions (I4) |
| localdefender-a | md-localdefender | 13128 proxy, 8080 mgmt | Staff dogfood box |
| localdefender-box | md-localdefender | 13129 proxy, 8081 mgmt | Fresh box awaiting a migration bundle |

## Customer containers

`md-customer-<id>` is created by hosting at activation, with its own volume and a proxy port from 20000 to 20099. It is not in the compose file and survives `docker compose down`.

## Who talks to whom (R24)

The browser talks only to the portal and the payment page. The portal talks to hosting with a bearer token. Hosting talks to Docker, the mailbox admin endpoint and each box's management API. The portal never sees a management token, mailbox id or pseudonym.

## Message security

Every mailbox message is signed with ML-DSA-65 and sealed with ML-KEM-768 plus AES-256-GCM (R27). Transport between containers is plain HTTP on the compose network.

## Goal relationship

The identified side (portal, hosting) and the pseudonymous side (mailbox, Layer-1) are separate by construction. See [Per-customer resources and migration](2026-11-18_000846_tier0-per-customer-resources-and-migration.md) and [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
