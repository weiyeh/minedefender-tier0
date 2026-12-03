---
type: Status Note
title: "Tier 0 hosting changes: capacity guard, failure clean-up, resource limits"
description: "Hosting now refuses customers at a configured maximum, removes everything a failed provisioning created, and can cap memory and CPU of each box and site container."
tags: [tier-0, hosting, capacity, limits]
status: draft
generated: { by: claude-sonnet-5-5, at: 2026-11-18T07:38:03Z }
sources:
  - id: config
    resource: crates/md-hosting/src/config.rs
    title: "Hosting configuration table"
    author: claude-sonnet-5-5
  - id: service
    resource: crates/md-hosting/src/service.rs
    title: "provision, capacity, clean-up"
    author: claude-sonnet-5-5
  - id: old
    resource: kb/2026-11-18_000846_tier0-per-customer-resources-and-migration.md
    title: "Extends: per-customer resources (no limits, 100-port ceiling)"
    author: claude-fable-5-2
---

# Tier 0 hosting: capacity guard, clean-up, limits

## Capacity guard

`MD_MAX_CUSTOMERS` and `MD_WARN_CUSTOMERS` bound non-purged customers. At the maximum a new customer gets 409 `at_capacity` and nothing is created. The warning defaults to 80 percent of the maximum and is logged; `GET /v1/capacity` answers `customers`, `max`, `warn` and `state` (`ok`, `warn`, `full`). The 409 applies only when the maximum is set explicitly; without it running out of the proxy port range still answers 503 `no_ports`, as before.

## Clean-up of a failed provisioning

Before, a failure left a row with status `error`. Now every container and volume the call created is removed, newest first, and the row is deleted, so the port and the customer reference are free again and a retry can succeed. A removal step that fails is logged and does not hide the original error. The same applies to a site created lazily for a customer who has none.

## Resource limits

Optional: `MD_CUSTOMER_MEMORY_MB`, `MD_CUSTOMER_CPUS` for the box and `MD_SITE_MEMORY_MB`, `MD_SITE_CPUS` for the site. Unset means no limit. CPUs are converted to billionths of a CPU for Docker. Nobody has measured what one customer needs; the original design budgeted about 270 MB for one idle box and two containers need their own figure.

## Status

The customer status answer gains `site: {status}` with `starting`, `healthy`, `unhealthy` or `absent`. A site stays `starting` unless the image has a Docker HEALTHCHECK, which it has.

## What this does not do

It does not add hosts, move customers or check real memory use. The port range still caps one host at the size of `MD_PROXY_PORT_RANGE`.

## How it was checked

Unit tests in `md-hosting`; acceptance scenarios for the second customer refused with 409 and for a failed site creation (no box, no row, the lowest port free again, retry succeeds). Not checked: the Docker runtime with real daemon failures.

## Goal relationship

A hosting service that refuses honestly and leaves nothing half-made keeps one customer's failure from becoming another customer's exposure.
