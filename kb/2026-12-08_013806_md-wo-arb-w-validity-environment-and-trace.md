---
type: Finding Log
title: "Order arb-w step 1 (timed waits): what each result depends on, the tools and load it was shown under, and the chain from the ARB's rulings to the inventory (not merged)"
description: "Companion to the arb-w note. It records the dependencies, the load figures the evidence holds, the trace through escalation E-11 and the ARB rulings of 04:41Z to 06:30Z, and what must happen before the unmerged results count."
tags: [tier-0, md-wo, proof, arb-w, timed-waits, flaky-tests, unmerged, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:38:06Z }
sources:
  - id: extends
    resource: kb/2026-12-08_001825_md-wo-arb-w-what-it-proved.md
    title: "Extends: the arb-w note; nothing in it is repeated or changed here"
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/arb-w-evidence.tar.gz
    title: "Read: orders/arb-w/qa-step1/findings.tsv (head), facts.md (version grep); names of the rest"
  - id: scripts
    resource: /opt/git/minedefender-tier0/archive/md-wo/arb-w-scripts-handovers.tar.gz
    title: "Listed by name only"
  - id: order
    resource: /mnt/tmp/md-wo/arb-w/tmp/orders/arb-w/order.md
    title: "Order text: builder opus, QA a fresh opus, PASS list"
  - id: rulings
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/20261207T062000Z-arb-w-forms.md
    title: "Also 20261207T044150Z-arb-b.md, 20261207T061000Z-arb-w-scope.md, 20261207T063000Z-arb-w-undecided.md, 20261207T045500Z-daily-run4.md (names and heads only)"
  - id: rules
    resource: /mnt/tmp/minedefender-tier0/docs/build-questions.md
    title: "Night rows 'New order arb-w', 04:41 (E-11), 04:52 and 04:55 (K16-INT); escalation E-11"
  - id: takeover
    resource: /mnt/tmp/minedefender-tier0/kb/2026-12-05_082652_takeover-notes-for-the-next-architect.md
    title: "Section 7 item 3 (known timing flakes) and section 12 (flake rule)"
  - id: effort
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_004500_md-wo-agent-effort-per-order-from-session-records.md
    title: "arb-w build and QA rows"
---

# Order arb-w step 1: validity, environment and trace

Not a formal proof. The order is NOT merged; the branch has no commit of its own (tip 2852495 is arb-b's tip). Codegraph hangs on this host and no graphify graph exists, so this note used ls, grep, tar and reading (the documented fallback).

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| inventory complete and regenerable (row 1) | tmp/scripts/arb-w-timed-wait-inventory.py; tmp/orders/arb-w/c-sites.txt; the tree at 2852495; the ARB's closed primitive list and six forms (forms.txt, primitives.txt) | any commit that adds or removes a timed wait; a rebase on integration (counts move); a change of the rules in the 06:10Z, 06:20Z or 06:30Z rulings | `python3 -I tmp/scripts/arb-w-timed-wait-inventory.py tmp/orders/arb-w tmp/orders/arb-w/c-sites.txt` regenerates five files byte-identical; header "782 rows" |
| form 3 has no miss (row 2) | runs/inventory-c2/enclosing-check.txt; script arb-w-qa2-enclosing.py (command not quoted) | same as row 1 | not rerunnable from the evidence |
| anchor flake is a check-then-act race (row 3) | tmp/scripts/arb-w-anchor-repro.sh; runs/anchor-repro/injection.diff (test-only delay before `append_audit`, switch `MD_REPRO_ANCHOR_SENT_DELAY_MS`); features/device/audit_chain_and_anchor.feature :36-39 and :55-62; crates/md-acceptance/tests/steps/audit.rs:70 | a change of the steps or of `append_audit`; a fix in step 2 | `tmp/scripts/arb-w-anchor-repro.sh`: control `0 of 3 failed`, inject `3 of 3 failed`, twice |
| race is not on arb-b's changed path (row 4) | `git diff --stat ac90511 2852495 -- crates/md-acceptance crates/md-localdefender`; world.rs, steps/, md-localdefender/src untouched | any later arb-b or other commit in those crates | the same `git diff --stat` shows only hosted.rs, services.rs, tests/localdefender.rs (a reading, not a run) |
| K16-INT cause not established (row 5) | tmp/scripts/arb-w-k16-timing.sh (`--only K16-INT`, K16N, LOCKTIME=1); scripts/tests/session-canary.sh; scripts/loop-lock.sh (scratch copy logs the wait) | a code change to the launcher or its lock | rerun with `K16N=10`; a failure would give new evidence, passes prove nothing about the cause |
| c2 inventory meets the later rulings (row 6) | qa-step1-c2check/handover.md and findings.tsv | a ruling that changes the forms | a reading; rerun of the narrow check by a new QA |

## The environment it was shown in
| tool | version recorded in the evidence, with the evidence file | the host today |
|---|---|---|
| Python | not recorded (the generator runs as `python3 -I`; which interpreter is not stated) | 3.13.18 conda; 3.10.12 system |
| rustc, cargo | not recorded (a Rust build of 89 s for the anchor repro, 3.4 GB of target) | 1.99.1 and 1.99.1 |
| clippy, node, pytest | not recorded for arb-w; arb-b's gate steps in this archive record clippy 0.1.99, node v22.5.1, pytest 9.2.0 (orders/arb-b/c1/gate/steps), which belongs to the other order | 0.1.99; v22.5.1; pytest not measured by the ARB |
| git, jq, bash | not recorded | 2.34.1, 1.6, 5.1.16 |
| Docker, compose | not needed | client 29.10.1, server 24.0.6; compose v5.8.1 and v2.21.0 |
| hardware and load | load recorded in the runs (see below); 40 cores not stated in the evidence read | Linux 6.8.0-149-generic, Ubuntu 22.04.5, 40 processors, 125 GB RAM |

## Trace
| link | where it is written |
|---|---|
| Requirement: replace every timed wait in test and harness code by a marker or class C; step 1 only inventories and reproduces | tmp/orders/arb-w/order.md; tmp/orders/arb-w/spec-arb.md; owner's own words: none recorded |
| Rulings | BQ night rows "New order arb-w" and 04:41 (arb-b QA round 3: no c3, closed rule); ARB rulings 20261207T044150Z-arb-b.md, 20261207T061000Z-arb-w-scope.md (time passed into product code; 735 rows at that time), 20261207T062000Z-arb-w-forms.md (forms, E1 and E2 readings), 20261207T063000Z-arb-w-undecided.md; run 4 rulings 20261207T045500Z-daily-run4.md (K16-INT goes to arb-w) |
| Escalations | E-11 (arb-b rounds 2 and 3; the specification's open-ended list; same defect as E-08) |
| Order and branch | order arb-w; `wo/arb-w`, no commits of its own, tip 2852495eea424cc60e2290fb14d141b57c0099ad |
| Commits | 2852495 (arb-b tip, "QA round 4 PASS"); ac90511 (left side of the `git diff --stat` in row 4); 7a19fc4 (abandoned merge whose gate log is inputs/merge-gate-7a19fc4-03-test.log) |
| Tests | none added; the evidence is the inventory, runs/anchor-repro/verdict.txt, runs/k16-timing/verdict.txt, runs/k16-locktime/verdict.txt |
| RG rows | none; step 2 owes "an RG row per proven cause" (order.md PASS) |

## Where each result ends
| result | covers | explicitly outside |
|---|---|---|
| row 1 | the closed rule at 2852495: 545 in scope, 86 name-only, 151 step lines | a wait the forms do not name: the inventory is a work list, not a guard (ruling 062000Z); counts move after a rebase |
| row 3 | the two scenarios (:36-39, :55-62) with an injected 1500 ms delay | features/layer1/anchor_sink.feature was not examined (the "second anchor scenario" is the builder's choice, rule B) |
| row 4 | the call path of arb-b's diff | the corrected inputs/path-check.md claim "ON THE CHANGED PATH" |
| row 5 | 30 of 30 passes, load 3 to 22 | candidates (a) machine stall, (b) leftover launcher process: neither shown |
| step 2 | not started | replacing any S site; the 519 class D conversions |

## How independent the check was
| result | check | round |
|---|---|---|
| row 1 | confirmed by independent QA (rerun about 25 s, five outputs identical) | QA round 2 FAIL on form 3, then c2 narrow check PASS |
| row 2 | QA scripted check (arb-w-qa2-enclosing.py) | QA round 2 and c2 check |
| row 3 | reproduced: builder's repro (twice, both scenarios) and the real merge gate failure at 7a19fc4 with the same message | executor's merge gate, builder |
| rows 4, 5 | builder only | none |
| row 6 | confirmed by QA | c2 narrow check |

## Load sensitivity
| result | load recorded | reading |
|---|---|---|
| anchor repro (row 3) | 14.47 at start, 16.31 at end (runs/anchor-repro/verdict.txt) | control 0 of 3 failed at that load, so load alone did not produce the failure; the injected delay did |
| K16-INT first series | 14.05 to 18.07 (runs/k16-timing/verdict.txt) | 10 of 10 passed; times 1491 to 2523 ms |
| K16-INT second series | 4.70 to 4.80 (runs/k16-locktime/verdict.txt) | 10 more passed; a run of 24153 ms (about 15 times normal) was seen and not explained |
| the real flake at 7a19fc4 | not recorded | takeover notes list the audit-chain scenarios as failing "under load"; row 3 shows it can also be provoked by delay alone |

## Depends on, and depended on by
| direction | order | why |
|---|---|---|
| rests on | arb-b | the branch is at arb-b's tip; arb-b's classes A, B, C, N and facts-c1.md feed the inventory; counts change when rebased on integration, which lacks arb-b |
| rests on | merge-arb-b | its gate log (inputs/merge-gate-7a19fc4-03-test.log) is evidence for row 3 |
| rests on | daily run 4 | K16-INT was handed to arb-w by the ruling on run 4 |
| rested on by | arb-b | "arb-b merges together with the arb-w order covering :62" |
| rested on by | step 2 of this order | one crate or suite per order after the first fix at :62 |

## Routing lessons
Builder opus, QA a fresh opus (order.md). 4 builder orders (first, step 1 c1, continuation, c2) and 3 QA rounds (2 FAIL, then a narrow PASS). Agent effort: build 4 agents, 145 minutes; QA 3 agents, 84 minutes (agent-effort note).
| round | cause | cited by |
|---|---|---|
| 1 | builder: the generator missed primitives and helpers (findings M1 to M4, m1: cause column "cause in generator"); two readings (E1, E2) went to the ARB and were confirmed | qa-step1/findings.tsv; ruling 062000Z |
| 2 | builder: nested shell functions and the awk program `mkbig` (a quote across five lines); one new form | note "What was tried and did not work" |
| context | specification: arb-b's own rounds 2 and 3 failed on the search-pattern list, the ARB's fault; the closed rule came from that | E-11, ruling 044150Z |

## Handling class of the evidence
arb-w-evidence (243 files) holds inventory tables, reproduction runs, QA findings and a copy of one merge gate log. By file names only: nothing matched the narrow credential list; one name matched a broad word and was not opened. The scratch runs used a scratch copy of the loop scripts, not a customer home. An agent may quote counts, ids (M1 to M4, E1, E2) and file:line references.

## When to check again
| result | last shown | trigger for a new check |
|---|---|---|
| row 1, 2, 6 | 2026-12-07 (c2 at 2852495) | the rebase on integration; any commit adding a sleep, timeout or clock loop; a new ruling on forms |
| rows 3, 4 | 2026-12-07 (repro 05:01:40Z to 05:03:46Z) | step 2 changes the steps at :62 (then the repro must go green) |
| row 5 | 2026-12-07 (05:05Z to 05:30Z) | the next K16-INT failure anywhere; step 2 adds the lock-wait split to the case's message |
| count as a result at all | not merged | step 2 built and a QA PASS, a merge gate PASS together with arb-b, RG rows for proven causes |

## Goal relationship
The order turns "flaky tests" into a listed, regenerable set of waits and shows the anchor flake is a race in the test steps. It supports the verified loop by making a failed gate on :62 explainable, but it fixes nothing yet.
