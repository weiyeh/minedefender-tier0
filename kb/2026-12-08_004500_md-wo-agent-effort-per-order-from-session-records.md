---
type: Estimate
title: "How much agent effort each order took, measured from the session records of 2026-12-06 and 2026-12-07"
description: "Per order folder: how many builder and reviewer agents worked on it, their minutes, turns, tool calls and output tokens, taken from 48 subagent session records. A guide to the effort of repeating an order's work. It covers only the two days whose records exist, and the split between builder and reviewer is approximate."
tags: [tier-0, md-wo, effort, measurement, model-routing, arb]
status: draft
generated: { by: claude-fable-5-2 (ARB), at: 2026-12-07T20:45:00Z }
sources:
  - id: owner
    resource: conversation 2026-12-08
    title: "Owner: 'do we know how long it took to generate each proof; we should capture that in our kb as well, so AIs trying to follow the recipe will have an idea of how much effort it is.'"
    author: human:weiyeh
  - id: records
    resource: ~/.claude/projects/-mnt-tmp-minedefender-tier0/<session>/subagents/*.jsonl
    title: "Session records of the subagents started by the architect and executor sessions (the ARB's own readers excluded)"
  - id: script
    resource: /mnt/tmp/minedefender-tier0/tmp/scripts/agent-effort-by-order.py
    title: "The script that produced the table; it prints numbers and folder names only"
  - id: index
    resource: kb/2026-12-08_002818_md-wo-index-what-each-order-folder-proved-and-what-can-be-deleted.md
    title: "Extends: the index of the 23 folder notes; each folder note has its own 'How long it took' section taken from the order's evidence"
---

# Agent effort per order, from the session records

## What this is, and its limits

Two different things answer "how long did it take":

1. **The run time of each recipe** (how long the command runs). That is in each folder
   note's section "How long it took", taken from the order's own evidence.
2. **The effort to get there** (agents, minutes, turns, tokens). That is this note.

Limits, stated plainly:
- Only 2026-12-06 and 2026-12-07 are covered. Session records of the orders built on
  2026-12-04 and 2026-12-05 (01, 02, 03, 10, 12, 13, 26, 26b, 26c, f20261205-1 to -3)
  were not found on this machine, so those orders are missing or partial here; their
  folder notes give what their evidence records.
- An agent is assigned to the folder its tool calls name most often.
- "QA" or "build" is guessed from words in the agent's first instruction. An executor
  or a correction builder whose order mentions QA is counted as QA. Read the two rows of
  an order together.
- "Agent-minutes" is the time from an agent's first to its last message, waiting for
  builds included. It is not processor time.
- The architect's, the executor's and the ARB's own sessions are not in the table.

## The table

| Order | Kind | Agents | Agent-minutes | Turns | Tool calls | Output tokens | Largest context |
|---|---|---:|---:|---:|---:|---:|---:|
| 01b | build | 1 | 37 | 36 | 19 | 41,489 | 75,775 |
| 01b | QA | 1 | 10 | 52 | 30 | 49,764 | 107,612 |
| 11 | build | 2 | 81 | 175 | 100 | 199,921 | 137,838 |
| 11 | QA | 4 | 52 | 267 | 142 | 271,529 | 122,547 |
| 22 (round 10 only) | QA | 4 | 171 | 278 | 157 | 231,884 | 139,570 |
| arb-b | build | 1 | 19 | 87 | 45 | 68,531 | 104,844 |
| arb-b | QA | 7 | 81 | 450 | 286 | 391,845 | 161,351 |
| arb-g | build | 1 | 19 | 80 | 45 | 73,850 | 132,566 |
| arb-g | scout | 1 | 15 | 92 | 52 | 115,632 | 152,173 |
| arb-h | build | 2 | 29 | 148 | 77 | 125,812 | 115,164 |
| arb-h | QA | 3 | 41 | 163 | 90 | 186,622 | 121,614 |
| arb-w | build | 4 | 145 | 352 | 200 | 463,998 | 150,592 |
| arb-w | QA | 3 | 84 | 166 | 88 | 186,505 | 130,253 |
| daily-run5 (runs 5 and 6) | build | 2 | 42 | 59 | 44 | 43,294 | 74,800 |
| f20261205-4 (corrections c1 to c3) | build | 2 | 50 | 159 | 84 | 279,450 | 158,310 |
| f20261205-4 | QA | 5 | 83 | 353 | 197 | 352,536 | 152,859 |
| f20261205-5 | build | 2 | 37 | 151 | 93 | 152,163 | 124,452 |
| f20261205-5 | QA | 1 | 7 | 46 | 25 | 35,728 | 90,513 |
| merge-arb-b | (one agent, likely an executor) | 1 | 43 | 210 | 181 | 146,856 | 214,649 |

## What an agent can take from it

- A small, closed order (01b, f20261205-5) cost about one builder and one reviewer,
  under an hour of agent time together, and 90,000 to 190,000 output tokens.
- An order that went several review rounds (arb-b, f20261205-4, 11) cost three to seven
  reviewer agents and 350,000 to 630,000 output tokens: the rounds, not the building,
  are the cost. arb-b's building took 19 minutes; its reviewing took four rounds.
- Reviewing costs as much as or more than building in every order here but arb-w.
- Several agents passed the 150,000-token context ceiling of the routing policy
  (largest context column).

## Goal relationship

An agent asked to repeat a result should know whether it is a ten-minute check or a
night's work before it starts; these are the only measured figures the project has
([index of the folder notes](2026-12-08_002818_md-wo-index-what-each-order-folder-proved-and-what-can-be-deleted.md)).
