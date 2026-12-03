---
type: Finding Log
title: "Tooling caveats on the Tier 0 repository: codegraph index polluted, graphify absent from the agent sandbox"
description: "Why codegraph queries hang or return third-party code here, and why the graphify index could not be queried or rebuilt from the agent sandbox."
tags: [tooling, codegraph, graphify, tier-0]
status: draft
generated: { by: claude-fable-5-2, at: 2026-11-18T05:08:57Z }
sources:
  - id: session
    resource: conversation 2026-11-15 to 2026-11-18
    title: "Working session with the project owner"
    author: human:weiyeh
---

# Tooling caveats: codegraph and graphify

## Codegraph

The index covers about 4,747 files, most of them third-party crate sources under `tmp/phase1_build/tmp/cargo-home/`. A `codegraph explore` query took over two minutes and returned `tower`, `reqwest`, `quinn`, `rusqlite` and `tokio` symbols instead of project code. The codegraph MCP server also timed out at session start. Until `tmp/` and `target/` are excluded and the repository re-indexed, reading source directly is the working fallback.

## Graphify

The `graphify` command was not on the path and the module was not importable inside the agent's sandbox, so the existing `graphify-out/` graph (4,676 nodes, built 2026-11-15) could not be queried or rebuilt there. Notes added after that date are not in the graph until the owner runs `graphify update .` from the repository root.

## Temp files

Temporary files go under the repository's `tmp/` directory, never `/tmp`. That directory held about 5.9 GB of build output on 2026-11-17.

## Docker

The agent sandbox cannot reach the Docker daemon; every Docker result in these notes was run by the owner.

## Goal relationship

Knowing which tools returned nothing prevents mistaking a tool failure for an absence of code or knowledge. See [Open decisions for the owner](2026-11-18_000856_tier0-open-decisions-for-the-owner.md) and [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).
