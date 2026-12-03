---
type: Analysis
title: "Running Tier 0 locally: compose commands, the Dockerfile stub fix, and reaching the UI"
description: "How to build and reach the stack under Docker, the build failure fixed on 2026-11-17 and its cause, and the localhost pitfalls."
tags: [tier-0, docker, build, runbook]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:45Z }
sources:
  - id: dockerfile
    resource: docker/Dockerfile
    title: "Multi-stage build"
    author: claude-fable-5-2
  - id: readme
    resource: README-PHASE1.md
    title: "Phase 1 README: how to run, service map, ruling map, stand-ins"
    author: claude-fable-5-2
  - id: session
    resource: conversation 2026-11-15 to 2026-11-18
    title: "Working session with the project owner"
    author: human:weiyeh
---

# Running Tier 0 locally

## Commands

`docker compose up --build -d` builds and starts everything; `docker compose up --build -d portal` rebuilds only the portal image. `scripts/smoke.sh` checks the staff box; `scripts/demo.sh` walks the customer journey. The UI is `http://localhost:8000`.

## The build failure of 2026-11-17 and its fix

The Dockerfile builds stub crates first to cache dependencies, then copies the real sources. `COPY` keeps host modification times, so the stubs looked newer and cargo linked an empty `md-core`: 57 "could not find ... in `md_core`" errors. The old step deleted fingerprint files by path and did not work. The fix runs `cargo clean -p` for each workspace crate and touches every copied source before the real build.

## Reaching the UI from elsewhere

Over SSH, tunnel ports 8000 and 8103. Browsing by server IP breaks the payment redirect, because the compose public URLs are `localhost`.

## Phones need a real proxy address

`MD_PUBLIC_HOST` defaults to `localhost`, which a phone cannot use. Set it on the hosting service to the server's address before activating a customer; it applies to customers activated afterwards.

## Native run

`scripts/run-native.sh` runs the stack without Docker using a fake container runtime; proxied steps of the demo cannot pass there.

## Goal relationship

A reproducible local stack is the precondition for staff dogfooding. See [Tier 0 services and ports](2026-11-18_000844_tier0-services-and-ports.md) and [Verification and test reliability](2026-11-18_000852_tier0-verification-and-test-reliability.md).
