---
type: Status Note
title: "Tier 0 verification state: what was tested, what was not, and the load-related acceptance flake"
description: "Test counts after the 2026-11-17 work, what has never been verified, and the intermittent acceptance failures traced to export timeouts under host load."
tags: [tier-0, testing, acceptance, reliability]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:52Z }
sources:
  - id: session
    resource: conversation 2026-11-15 to 2026-11-18
    title: "Working session with the project owner"
    author: human:weiyeh
  - id: qa2
    resource: docs/architecture/20261113_012801_phase1_qa_report_2.md
    title: "Phase 1 QA report, build increment 2"
    author: claude-fable-5-2
---

# Tier 0 verification and test reliability

## Verified on 2026-11-17

`md-portal`: 89 tests pass, clippy clean with warnings denied. Acceptance suite: 13 features, 87 scenarios, 713 steps pass. An all-slots test publishes a marker into every content slot and checks it appears on a page.

## Never verified

- No page has been reviewed in a browser by the builder.
- The device setup steps have not been tried on real devices.
- The order, transfer, data and content pages are covered by portal tests only; the acceptance suite does not exercise them.
- The Docker build of the 2026-11-17 portal changes had not been confirmed at the time of writing.

## The intermittent acceptance failure

One run failed one scenario; another failed five. All five were `POST /v1/account/export` on the box timing out in the test client, in `export_import_bundle.feature`. The host load average was about 50. The same code passed on rerun. The single earlier failure was not captured and is only presumed to share the cause.

## How the work was done

Three sequential Sonnet subagents built content slots, My data, and the shop; each result was re-run independently before the next started. They could not run in parallel: one crate, and no commits to branch from.

## Earlier QA

The second QA pass found and fixed a high-severity relay path bypass in hosting.

## Goal relationship

Claims about a security product are only worth what was actually checked. See [Tier 0 scope and status](2026-11-18_000843_tier0-scope-and-status.md) and [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
