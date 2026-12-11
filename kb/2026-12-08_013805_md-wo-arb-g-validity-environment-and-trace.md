---
type: Finding Log
title: "Order arb-g (one source for regression rows): what each result depends on, the tools and load it was shown under, and the chain from the ARB's verdict to test (not merged)"
description: "Companion to the arb-g note. It records the dependencies, the recorded tool versions and load figures, the trace through the ARB ruling of 05:05Z, and what must happen before the unmerged results count."
tags: [tier-0, md-wo, proof, arb-g, gate, unmerged, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:38:05Z }
sources:
  - id: extends
    resource: kb/2026-12-08_001824_md-wo-arb-g-what-it-proved.md
    title: "Extends: the arb-g note; nothing in it is repeated or changed here"
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/arb-g-evidence.tar.gz
    title: "Read: verify/20261207T050532Z/steps/*.json, orders/arb-g/facts.md; names of runs/*.load"
  - id: order
    resource: /mnt/tmp/md-wo/arb-g/tmp/orders/arb-g/order.md
    title: "Order text: builder opus, QA a fresh opus, PASS list"
  - id: ruling
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/20261207T050500Z-arb-g-and-run5.md
    title: "ARB ruling r1"
  - id: rules
    resource: /mnt/tmp/minedefender-tier0/docs/build-questions.md
    title: "Night section: rows 03:35 (stack rows), 03:50 (RG numbers), 04:15 (floor discovery), 05:05 (arb-g)"
  - id: register
    resource: /mnt/tmp/minedefender-tier0/docs/regression-register.md
    title: "Integration ends at RG-056; RG-057 is arb-g's and provisional"
  - id: effort
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_004500_md-wo-agent-effort-per-order-from-session-records.md
    title: "arb-g build and scout rows"
---

# Order arb-g: validity, environment and trace

Not a formal proof. The order is NOT merged and has had no QA. Codegraph hangs on this host and no graphify graph exists, so this note used ls, grep, tar and reading (the documented fallback).

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| each table cell gives the wanted verdict (row 1) | scripts/verify.sh (regression step, about L122 and L160 to 165); scripts/tests/gate-verdict.sh (23 "rows once" cases); tmp/orders/arb-g/table.md | an edit of the regression step, the register-agreement check or the stack deselection | `scripts/tests/gate-verdict.sh` ends `578 passed, 0 failed, 578 cases executed (expected 578)` at d84544c |
| one discovery source (row 2) | tests/regression/test_*.py discovery of `test_rg_` functions; test_register_agrees_with_tests in tests/regression/test_gate.py | a new test directory or naming rule | same suite |
| history rule and closing lines (row 3) | the 5 r1 cases; docs/regression-register.md history; conftest.py closing line under `-m stack` | a change of the register's columns | same suite |
| the 46 "rust tools" failures were arb-g's own defect (row 4) | the case expectation of 57 rows against the 56 the step runs; commit 14b4521 and d84544c | a new register row (the count moves: RG-057 is a stack row) | same suite: 0 failures at d84544c |
| gate passes at final commit (row 5) | scripts/verify.sh at d84544c, tree clean | any later commit; a merge that renumbers RG-057 | `scripts/verify.sh`; read tmp/verify/latest.json |
| floor only rises (row 6) | ops/gate/test-floor.json (regression_tests 56, gate-verdict 578, loop-skeleton 118) | a floor change without a reasons entry; the floor-history defect that two branches adding reasons cannot both merge (merge-arb-b note) | compare orders/arb-g/impl/floor.json with `git diff` of the floor file |

## The environment it was shown in
| tool | version recorded in the evidence, with the evidence file | the host today |
|---|---|---|
| rustc, cargo | not recorded | 1.99.1 and 1.99.1 |
| clippy | 0.1.99 (58cf8f9c35 2026-10-13): verify/20261207T050532Z/steps/02-clippy.json | 0.1.99 |
| node | v22.5.1: verify/20261207T050532Z/steps/04-site-test.json | v22.5.1 |
| Python, pytest | Python 3.13.18: verify/20261207T050532Z/steps/06-regression.log; pytest 9.2.0: steps/06-regression.json and runs/test-setup.log | 3.13.18 conda; 3.10.12 system |
| git, jq, bash | not recorded | 2.34.1, 1.6, 5.1.16 |
| Docker, compose | not needed offline; the stack cells were not run | client 29.10.1, server 24.0.6; compose v5.8.1 and v2.21.0 |
| hardware and load | 40 cores (`nproc`); load at start 9.89 to 14.60 (runs/*.load); daily run 5 was running beside it (facts.md) | 40 processors, 125 GB RAM; Linux 6.8.0-149-generic, Ubuntu 22.04.5 |

## Trace
| link | where it is written |
|---|---|
| Requirement: a stack-marked RG row failed every gate; the gate must judge each row exactly once, where it can run | ARB verdict (2) on feedback order f20261205-5, tmp/orders/f20261205-5/spec-arb-amend-1.md item (2); tmp/orders/arb-g/order.md; plan 13.1 and 13.4; owner's own words: none recorded |
| Rulings | BQ night rows 03:35 (the gate fix is a new order arb-g), 03:50 (contiguous RG numbers in merge order), 04:15 (floor discovery joins arb-g), 05:05 and tmp/orders/arb-rulings/20261207T050500Z-arb-g-and-run5.md (`stack` alone only as one half of a pair; history rule; closing lines; 46 cases solo rerun); ARB night rule B (smaller and stricter) |
| Escalations | none |
| Order and branch | order arb-g; `wo/arb-g`, base 0a1f7a1, tip d84544ce1d119d22e61e9844f50ecce7f61a0de0 |
| Commits | b106455 (tests first, red), 8b5bc54 (first green with 46 failures), bb3e78d (577 of 578), 14b4521 (r1 tests, red), d84544c |
| Tests | the 23 "rows once" cases and 5 r1 cases in scripts/tests/gate-verdict.sh (578 cases); `test_register_agrees_with_tests` |
| RG rows | RG-057 (a stack row, "Passes at" empty until the executor asks; the number is provisional, renumbered at merge) |

## Where each result ends
| result | covers | explicitly outside |
|---|---|---|
| rows 1 to 3 | the gate's decision per row, offline | the stack cells: pass condition (3), the f20261205-5 stack test against the running stack, is not shown; "deferred by ARB verdict" for f20261205-5 |
| row 4 | the 46 cases at 8b5bc54 | the first run's load: not recorded, not recoverable (facts.md) |
| row 5 | the six-step gate at d84544c | the merge gate; QA has not run |
| row 6 | the floor on this branch | the night rule that arb-b's floor of 50 with its reasons entry is accepted until arb-g merges: not exercised by a run |
| whole order | offline half | `daily-build.sh` (untracked) still needs the `stack-suite.sh` line; RG-057 "Passes at" |

## How independent the check was
| result | check | round |
|---|---|---|
| rows 1 to 4, 6 | shown by the builder only | no QA round yet (a fresh opus QA is ordered, not started) |
| row 5 | builder's verify run; no second run | none |
| row 4 | reproduced once: the same 46 failed alone at 8b5bc54 (gv-green2) and in the first run | builder, two runs |

## Load sensitivity
- The gate-verdict suite ran at load 9.89 to 14.60 on 40 cores (runs/gv-red-14b4521.load, gv-green-d84544c.load, verify-d84544c.load) and passed; no run at low load is recorded, so insensitivity is not shown.
- The 46 failures were not load: they recurred alone at load 10.12 10.58 9.70 (runs/gv-green2.load) and had a code cause. The first run's load was never recorded.
- The suite's speed is guarded elsewhere (RG-014, E-02); that is not a result of this order.

## Depends on, and depended on by
| direction | order | why |
|---|---|---|
| rests on | f20261205-5 | its RG row and stack test are the case that exposed the defect (order.md) |
| rests on | 26, 26b, 26c | the regression step, register and floor it changes; one case failed on "order 26b c2" text (bb3e78d) |
| rests on | 11 (lane order) | order.md: "Lane: gate, after order 11 and BEFORE arb-f"; no code dependency is stated |
| rested on by | 11 c2 | "11 c2 after arb-g" (BQ night row) |
| rested on by | arb-b | its floor entry is accepted "until arb-g merges"; arb-b's `test_floor_does_not_exceed_tests` finding joined this order (BQ row 04:15) |
| rested on by | daily-run5 note | the stack cells wait on the daily stack suite; run 6 failed on disk, so they remain unshown |

## Routing lessons
Builder opus, QA "a fresh opus" (order.md); no QA round has run. 1 builder session plus the ARB's r1 amendment. Agent effort: build 1 agent, 19 minutes; scout 1 agent, 15 minutes (agent-effort note).
| event | cause | cited by |
|---|---|---|
| 8b5bc54: 46 failing cases | builder (cases expected 57 rows, the step runs 56); the ARB first read it as load | arb-g note; runs/gv-green2.log and .load |
| bb3e78d: 1 failing case | builder (closing line lacked "; <s> left to the stack") | runs/gv-green-bb3e78d.log |
| r1 amendment | specification tightened by the ARB ("alone" only as a pair, plus history rule) before QA, to avoid a major | ruling 20261207T050500Z |
No failed QA round, so no escalation.

## Handling class of the evidence
arb-g-evidence (1,365 files) holds gate logs, a red tree copy (orders/arb-g/red-tree/) and run logs. By file names only: no .env, key, pem or customer name; `ustopic_tracking-cookies.md` (crate documentation) and `proxy_credentials.feature` (a feature file of the repository) appear and were not opened. An agent may quote verdict lines, counts, load figures and hashes; the red tree is a copy of repository files and carries no secrets by name.

## When to check again
| result | last shown | trigger for a new check |
|---|---|---|
| rows 1 to 6 | 2026-12-07 (d84544c; gate-verdict green 05:03:26Z to 05:05:17Z, verify 05:05:32Z to 05:13:37Z) | any edit of verify.sh's regression step, test-floor.json, the register layout or the stack-suite check; the merge (renumbering) |
| count as a result at all | not merged | the stack cells run and recorded (`MD_REQUIRE_STACK=1 scripts/pytest.sh -m stack ...`, then `scripts/stack-suite.sh`), a QA round PASS, a merge gate PASS, RG-057 given its number and commit |

## Goal relationship
The order makes the gate judge each regression row once, in the place that can run it, so a stack test no longer breaks every gate. It supports the verified loop only after QA and the stack cells, which are not done.
