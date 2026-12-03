---
type: Status Note
title: "How the five 2026-11-18 Tier 0 components were built and graded, and what is unverified"
description: "Components A, B, S, P and X were built by separate agents to a written contract, then integrated; this note lists the method, the test counts and what only the operator can verify with Docker."
tags: [tier-0, verification, process]
status: draft
generated: { by: claude-sonnet-5-5, at: 2026-11-18T07:38:04Z }
sources:
  - id: plan
    resource: conversation 2026-11-18 (execution plan: levelized build, grading to 98 of 100)
    title: "Execution plan of the working session"
    author: human:weiyeh
  - id: contract
    resource: contracts/site/README.md
    title: "Site contract all components were built to"
    author: claude-sonnet-5-5
  - id: readme
    resource: backend/site/README.md
    title: "Manual verification section of the site image"
    author: claude-sonnet-5-5
  - id: old
    resource: kb/2026-11-18_000852_tier0-verification-and-test-reliability.md
    title: "Extends: verification and test reliability"
    author: claude-fable-5-2
---

# How the 2026-11-18 components were built and verified

## The components

A is the payment stub, B hosting (second container, relay, capacity, clean-up, limits), S the site image (PocketBase hooks, htmx), P the portal relay, X the integration (acceptance stand-in and features, compose, scripts, documents). Level 1 (A, B, S) was built in parallel against the written site contract; P followed A; X last. Each agent edited only its own files.

## How they were graded

The plan sets five criteria totalling 100 points: works (30), matches the brief (25), security and privacy (20), meaningful negative tests (15), clear code and honest documentation (10), with 98 required. The grades themselves belong to the coordinating session and are not recorded here.

## Test state when X started

`md-portal` 115 tests, `md-hosting` 55, the site's node tests 57. The acceptance baseline was 13 features, 87 scenarios, 713 steps; X adds two features.

## How the real site is covered without Docker

The acceptance suite replaces the site image with an in-process stand-in that implements contract sections 3 and 4 and calls the customer's real in-process box. That proves the relay chain and that a switch reaches the box's audit chain. It does not prove the real image.

## What is unverified

- The PocketBase image has never been built or run here: the pinned download, the hooks under the real goja engine, the health check.
- `scripts/site-test.sh` and the compose changes have not been run; only their syntax was checked.
- No real browser has used the page, so htmx behaviour and the CSP are untested.
- Timing under load: some acceptance steps with a time limit are known to be flaky on a busy machine.

## Operator checklist

Build the images, run `scripts/site-test.sh`, then `docker compose up --build` and `scripts/demo.sh`. See [Tier 0 verification and test reliability](2026-11-18_000852_tier0-verification-and-test-reliability.md).

## Goal relationship

Writing down what was not run keeps a green test count from being read as a security claim.
