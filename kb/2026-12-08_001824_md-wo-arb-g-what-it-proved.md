---
type: Finding Log
title: "Order arb-g (gate: one source for regression tests, stack rows) proved offline: every register row is checked once, in the place that can run it"
description: "Order arb-g changed the gate so a regression-register row is judged exactly once, either by a result in verify.sh or by one deselection by the stack marker plus one result in the daily stack suite. The offline half is done and gated at d84544c; the stack cells and QA are not done and the branch is not merged."
tags: [tier-0, md-wo, proof, arb-g, gate, regression-register, stack-rows, unmerged]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T20:18:24Z }
sources:
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/arb-g-evidence.tar.gz
    title: "The order's evidence folder as it stood on 2026-12-08 (without release-env.env, a test fixture file excluded by name)"
  - id: register
    resource: docs/regression-register.md
    title: "Row RG-057 (on branch wo/arb-g only; renumbered at merge after arb-b's RG-057/058) that guards the f20261205-5 stack test"
  - id: rulings
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/20261207T050500Z-arb-g-and-run5.md
    title: "The ARB's ruling of 2026-12-07 05:05Z on arb-g's open items (pair, history rule, closing line, the 46 cases)"
  - id: handover
    resource: /mnt/tmp/md-wo/arb-g/tmp/orders/arb-g/handovers/arb-g.md
    title: "Builder's handover 2026-12-07 05:15Z, BLOCKED waiting for run 5"
---

# Order arb-g (gate: one source for regression tests, stack rows) proved offline: every register row is checked once, in the place that can run it

## What the order was
- Requirement (tmp/orders/arb-g/order.md, ARB verdict (2) on feedback order f20261205-5): verify.sh deselects stack tests but requires one result per register row, so a stack-marked RG row failed every gate. The gate now has one source for "which regression tests exist" (discovery of every `test_rg_` function under tests/regression/, never a list of file names), used by the register-agreement check, the row-per-result check and the floor. Then register the f20261205-5 stack test.
- Branch `wo/arb-g`, tip `d84544ce1d119d22e61e9844f50ecce7f61a0de0`, tree clean. Merge: **not merged**. QA: none yet (a fresh opus QA is ordered but not started).
- ARB ruling r1 (05:05Z) added: a fixed row may carry `stack` alone only as one half of a pair; a history rule (a row the gate has run is never stack-only later; the mark may be added only in the registering commit); the gate's closing line states rows run and rows left to the stack; conftest's closing line under `-m stack` counts what ran; the 46 "rust tools" cases get one solo rerun.

## What it proved
These are results of running code and tests on the cases tried, not formal proofs; the column says what kind each is.

| claim | how it was shown | the numbers | kind of evidence | evidence file (in the archive) |
|---|---|---|---|---|
| Each cell of the table (row kind offline or stack, place gate or daily stack suite, count 0, 1, 2) gives the wanted verdict | 23 "rows once" cases in scripts/tests/gate-verdict.sh, red on the old gate, green on the fix | red at b106455: 505 passed, 68 failed of 573; green at 8b5bc54: all 23 "rows once" cases ok (the other 46 failures are the next row) | red then green | orders/arb-g/table.md, red.json (23 entries, each red then green), runs/gv-red-b106455.log, runs/gv-green-8b5bc54.log |
| One discovery source: a new registered test file is counted by the floor; a planted unregistered `test_x.py` fails the gate; a fixed row may carry `stack` only alone | cases in the same suite | red FAIL, green ok for each (the planted unregistered file fails in both, as the ruling asks) | red then green | orders/arb-g/table.md |
| The history rule (never stack-only after the gate ran it; mark only in the registering commit) and the two closing lines | 5 new cases (3 history including a control, 2 closing lines) | red at 14b4521: 529 passed, 49 failed of 578; green at d84544c: 578 passed, 0 failed, 578 executed (expected 578) | red then green | orders/arb-g/runs/gv-red-14b4521.log, gv-green-d84544c.log, red.json key r1 |
| The 46 "rust tools" cases failing in gate-verdict.sh were arb-g's own defect, not machine load | solo rerun at 8b5bc54, load recorded | the same 46 failed alone (527 passed, 46 failed, 573) at load 10.12 10.58 9.70 on 40 cores; cause: the cases expected 57 rows, the step runs 56 (RG-057 is a stack row); 0 failures at d84544c | measurement | orders/arb-g/runs/gv-green2.log, gv-green2.load, facts.md lines 12 to 19 |
| The six-step gate passes at the final commit | `scripts/verify.sh` started directly, tree clean | run 20261207T050532Z, 05:05:32Z to 05:13:37Z, PASS; build 52 s, clippy 52, test 116, site-test 1, compose-config 1, regression 222; closing line "RESULT: all 56 r..." (cut in the handover) | test | orders/arb-g/runs/verify-d84544c.log, verify-d84544c.verdict.json, verify-d84544c.load |
| The floor only rises | floor script_cases gate-verdict 550 to 578; regression_tests 56 on the branch | test-floor.json on the branch holds regression_tests 56, gate-verdict 578, loop-skeleton 118 | test | orders/arb-g/impl/floor.json |

## How to reproduce the proof
Before you start: a clean checkout of `wo/arb-g` on ext4; `scripts/test-setup.sh` once per checkout (arb-g's own log runs/test-setup.log: ".venv ready (pytest 9.2.0)"); no Docker and no stack for the offline rows; the gate-verdict suite is heavy (about 2 minutes at load 10 to 16 on 40 cores, other agents running). For the red state, check out `b1064558f693d492a8dc84246f41997e085c7672` (tests first, old gate: the red tree is also exported under orders/arb-g/red-tree/) or `14b4521a2fab79df9fb23a2ff27920cc89998e91` (r1 tests first).

| rows | where | command, from the repository root | what you should see | time | original output |
|---|---|---|---|---|---|
| 1, 2 red | `b1064558f693d492a8dc84246f41997e085c7672` | `scripts/tests/gate-verdict.sh` (the builder ran it through tmp/scripts/run-job.sh as job gv-red-b106455) | `== 505 passed, 68 failed, 573 cases executed (expected 573)`, `== RESULT FAIL` | not recorded for this run | runs/gv-red-b106455.log |
| 1, 2 green | `8b5bc54ca24b79b00c48ff0655d97db8748032bb` | same | `== 527 passed, 46 failed, 573 cases executed (expected 573)`: all 23 "rows once" cases ok, the 46 failures are the "rust tools" cases | not recorded | runs/gv-green-8b5bc54.log |
| 3 red | `14b4521a2fab79df9fb23a2ff27920cc89998e91` | same | `== 529 passed, 49 failed, 578 cases executed (expected 578)`, `== RESULT FAIL` | 04:59:02Z to 05:00:43Z (101 s), load 12.97 12.23 10.57 at start | runs/gv-red-14b4521.log, .load |
| 3 green | `d84544ce1d119d22e61e9844f50ecce7f61a0de0` | same | `== 578 passed, 0 failed, 578 cases executed (expected 578)`, `== RESULT PASS` | 05:03:26Z to 05:05:17Z (111 s), load 9.89 12.62 11.21 at start | runs/gv-green-d84544c.log, .load |
| 4 | `8b5bc54` | same, run alone (job gv-green2) | the same 46 FAIL alone | 04:55:23Z to 04:57:06Z, load 10.12 at start | runs/gv-green2.log, gv-green2.load |
| 5 | `d84544c`, clean tree | `scripts/verify.sh` started directly | `status PASS`, six steps PASS, `tree_clean true` | 8 min 5 s, load 14.60 at start | runs/verify-d84544c.log, tmp/verify/latest.json copy |
| 6 | `d84544c` | read `impl/floor.json` against `git diff` of ops/gate/test-floor.json | counts as above, no list shortened | seconds | impl/floor.json |

## How long it took
Run times of the commands in the recipe rows, from the evidence only (2026-12-07, Z; load at the start is in the .load files, 40 cores):
| command | run time | load at start | source |
|---|---|---|---|
| `gate-verdict.sh` at b106455 (red) | not recorded | not recorded | runs/gv-red-b106455.log |
| same at 8b5bc54 (green) | not recorded | not recorded | runs/gv-green-8b5bc54.log |
| same at 14b4521 (red) | 1 min 41 s (04:59:02 to 05:00:43) | 12.97 12.23 10.57 | runs/gv-red-14b4521.load |
| same at d84544c (green) | 1 min 51 s (05:03:26 to 05:05:17) | 9.89 12.62 11.21 | runs/gv-green-d84544c.load |
| same at 8b5bc54, alone (gv-green2) | 1 min 43 s (04:55:23 to 04:57:06) | 10.12 10.58 9.70 | runs/gv-green2.load |
| `scripts/verify.sh` at d84544c | 8 min 5 s (05:05:32 to 05:13:37; build 52 s, clippy 52, test 116, site-test 1, compose-config 1, regression 222) | 14.60 14.35 12.09 | runs/verify-d84544c.load |
| reading impl/floor.json against the diff | not recorded | | |

Effort of the order: first commit 2026-12-07T08:47:06+04:00, last 09:03:23+04:00 (16 min 17 s; 5 commits between base 0a1f7a1 and tip d84544c). Builder sessions: 1 handover (a fresh builder is to continue); correction rounds: the ARB's r1 amendment (14b4521 to d84544c); QA rounds: 0. Accounting records: 0 gave a tool-call or token number (the handover has none; the "TOKENS: unavailable" line found in the folder belongs to a copied plan-review file, not to this order).

To repeat every recipe in this note once, allow about 13 min 20 s; 3 of 7 run times were not recorded.

## What was tried and did not work
- At 8b5bc54 the first green showed 46 failing "rust tools" cases; the ARB first expected them to be load. Rerun alone at known load they failed too, so they were arb-g's own defect (expected 57 rows, the step runs 56); the first run's load was not recorded and cannot be recovered (facts.md). Fixed in 14b4521 and d84544c.
- bb3e78d (the history-rule fix) left one failure: 577 passed, 1 failed, 578 (runs/gv-green-bb3e78d.log): one rust-tools case (order 26b c2) lacked the closing line's "; <s> left to the stack". d84544c fixed it.
- The ARB's first reading of "a fixed row may carry stack alone" was tightened to a pair with a history rule; without the stack side shown red then green QA would have scored the loosening as a major weakening.

## What is still not proven or open
- The stack cells: bring the stack up (`scripts/dc.sh -f docker-compose.yml -f docker-compose.local.yml` plus the daily files, then check `ps` shows only 127.0.0.1), run `MD_REQUIRE_STACK=1 scripts/pytest.sh -m stack -p no:cacheprovider --junitxml=tmp/orders/arb-g/runs/stack.xml tests/regression`, then `scripts/stack-suite.sh tmp/orders/arb-g/runs/stack.xml`, and record the closing line. This waits on "run 5 ended" (it has ended; runs 5 and 6 both failed, see the daily-run5 note). The f20261205-5 stack test is therefore not yet shown passing against the stack.
- RG-057 "Passes at" is empty until the executor asks (renumbering at merge).
- `daily-build.sh` (untracked) needs the `stack-suite.sh` line after the stack pytest (executor, at merge).
- QA has not run. Handover: orders/arb-g/handovers/arb-g.md.
- Recipes: all 6 rows have a commit, a command and recorded output (6 of 6); the first-run load of the 46 failing cases at 8b5bc54 was not recorded, which is why row 4 rests on the solo rerun.
- One rule change not exercised by a run: the ARB's night rule that arb-b's floor of 50 with its reasons entry is accepted until arb-g merges.

## What guards it now
On wo/arb-g only: the 23 "rows once" cases and the 5 r1 cases in scripts/tests/gate-verdict.sh (578 cases), the history rule in `test_register_agrees_with_tests`, RG-057 as a stack row. Nothing of it is on integration yet.

## The folder on disk
| path | size | what it is | DELETE or KEEP | reason |
|---|---|---|---|---|
| /mnt/tmp/md-wo/arb-g source, .git link | small | worktree of unmerged wo/arb-g | KEEP | the stack cells and QA are still to do |
| arb-g/tmp/orders | 28 MB | evidence, red-tree export, spec files, handover | KEEP | unmerged |
| arb-g/tmp/verify, scripts, loop-skeleton, pytest-scratch | 516 KB, 16 KB, 11 MB, 4.9 MB | gate runs and small scratch | KEEP | small |
| arb-g/target | 11 GB | compiled output | DELETE | rebuildable |
| arb-g/.venv | 28 MB | test environment | KEEP | needed to resume |
| arb-g/tmp/orders/arb-g/red-tree/ops/fixtures/sessions/session-canary/valid/release-env.env | tiny | a fixture file that looks like a secret; not read, not archived | KEEP | reported by path only; it is part of an exported red tree |

## Goal relationship
A gate that counts every regression row exactly once, whatever its kind, means a fixed defect cannot silently drop out of the checks that keep it fixed. Until the stack cells and QA run, this is shown offline only.
