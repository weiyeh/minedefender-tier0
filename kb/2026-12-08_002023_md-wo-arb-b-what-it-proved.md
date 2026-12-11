---
type: Finding Log
title: "arb-b: a test address that must be dead is held from first bind to the end of the scenario (not merged)"
description: "What order arb-b proved about the flaky md-hosting test mgmt_passthrough_box_down_is_502_without_identifiers: its cause, the held-port fix, and the limits of the timed-wait inventory. QA round 4 PASS; merged once and reverted, so it waits to merge with arb-w."
tags: [tier-0, md-wo, proof, arb-b, flaky-test, test-harness, held-port, not-merged]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T20:20:23Z }
sources:
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/arb-b-evidence.tar.gz
    title: "The order's evidence folder as it stood on 2026-12-08"
  - id: scratch
    resource: /opt/git/minedefender-tier0/archive/md-wo/arb-b-scratch-logs.tar.gz
    title: "Small text results from the QA round 3 clone (one file)"
  - id: scripts
    resource: /opt/git/minedefender-tier0/archive/md-wo/arb-b-scripts.tar.gz
    title: "The worktree's tmp/scripts (cargo-test-loop.sh, reuseport-step0.py, arb-b-c1-jobs.sh, arb-b-c2-wait-grep.sh, qa-arb-b-loops-and-gate.sh) and the QA clones' tmp/ (qa4-bind-stop-grep.sh)"
  - id: register
    resource: docs/regression-register.md
    title: "RG-052 and RG-053 as written on branch wo/arb-b (renumbered RG-057/058 at the reverted merge step)"
  - id: questions
    resource: docs/build-questions.md
    title: "Escalation E-11 and the night rows on arb-b's QA rounds and the reverted merge"
  - id: rulings
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/20261207T051500Z-arb-b-merge.md
    title: "The ARB's ruling on the failed merge gate (arb-b waits for arb-w)"
---
# arb-b: a test address that must be dead is held from first bind to the end of the scenario (not merged)

## What the order was
The ARB's SPEC section B (ARB-09): find and fix the cause of the flaky md-hosting test `mgmt_passthrough_box_down_is_502_without_identifiers`; step 1 had to reproduce the flake deterministically or the order stops (order.md). After QA round 1 the ruling widened it: any address a test treats as dead, or will serve on again, is held from first bind to the end of the scenario (ruling 20261207T044150Z-arb-b.md).
- Branch wo/arb-b, tip 2852495eea424cc60e2290fb14d141b57c0099ad.
- NOT merged. It was merged as 7a19fc45d0f846226709c4e7f1583c99001bb4f7 and reverted by ad6f0fb3f05a327e31d119cb14b03e2f3376ef8d because the merge gate failed (run 20261207T045236Z, test step). Per the ARB it merges together with arb-w.
- QA: round 1 FAIL (at d664313), round 2 FAIL and round 3 FAIL (both at 2852495, on the completeness of a timed-wait inventory), round 4 PASS at 2852495 against the closed list 2a to 2d (qa4/handover.md).

## What it proved
These are results of running code and tests on the cases tried, not formal proofs; the column says what kind each is.
| Claim | How it was shown | The numbers | Evidence file (inside the archive, under orders/arb-b/) | kind of evidence |
|---|---|---|---|---|
| The flake's cause: a test's "dead" address was a port bound then dropped, and a parallel test's fake box took it, so a request got 401 "bad management token" instead of 502 | Test `dead_url_stays_dead_when_another_fake_box_takes_its_port` run 10 times before and after the fix | before (8d84aaf): ALL_FAIL 10/10, left 401 right 502 at tests.rs:1416, 46 s; after (874562a): ALL_PASS 10/10, 16 s | runs/red-8d84aaf/verdict.json, runs/green-874562a/verdict.json | red then green |
| The whole md-hosting suite and md-localdefender stay green with the fix | Five runs of the suite | 5 of 5 pass, 79 tests each | runs/hosting-suite-874562a, runs/localdefender-874562a | measurement |
| A stopped in-test mailbox's address stays dead, even if a thief tries to bind it (RG-053) | Test `services::tests::stopped_mailbox_address_stays_dead_when_a_thief_binds_its_port`, 10 runs each side | before (7c26a76): 10 of 10 fail, `the stopped mailbox's address was answered: 200 OK "thief"`; after (91dec45): 10 of 10 pass | c1/runs/red-7c26a76, c1/runs/green-91dec45 | red then green |
| The three named audit scenarios pass 10 times at the fix | Scenario runs | `3 scenarios (3 passed)` 10 times | c1/runs/scenarios-91dec45/log.txt | measurement |
| The kernel lets a placeholder hold a port that plain, SO_REUSEADDR and port-0 binds never get, and a listener can bind beside it, stop, and bind again at once | A small script (step 0) | 11 checks OK, `STEP0 PASS` (kernel 6.8.0-149) | c1/step0/step0.log | test |
| The gate passes at the final commit | `scripts/verify.sh` | PASS, run 20261207T041610Z, commit 2852495, tree clean, six steps; `all 53 regression tests ran and passed`, test_rg_052 and test_rg_053 PASSED | c1/gate/verdict.json, c1/gate/latest.json | test |
| Every timed wait found by the ruled grep is classed (A, B, C, N) and class A (a wait that stands in for an address) has no hit on the closed list | Grep of tests, harness and scripts, read by hand | builder: 830 hit lines in 46 files; QA round 3 reproduced the same hits (886 lines with headers) but found 16 timed waits the pattern missed (all class B); QA round 4, closed syntactic list: 341 hit lines in 32 files, 24 places, class A 0 | c2/grep.txt, qa3/handover.md, qa4/places.md, qa4/places-raw.txt | review only |

## How to reproduce the proof
Before you start: a copy of the repository on a POSIX filesystem (ext4); `scripts/test-setup.sh` once per checkout; cargo at /home/weiyeh/.cargo/bin/cargo; about 17 GB free for the build tree. No stack and no Docker daemon are needed for the cargo rows; the gate's compose step only runs `scripts/dc.sh config`. Run from the repository root. The helper scripts named below are in arb-b-scripts.tar.gz (tmp/scripts/ and qa4-clone/tmp/scripts/); extract them under the worktree's tmp/.
| Row | Where | Command, as run | What you should see | Time and load | Original output |
|---|---|---|---|---|---|
| RG-052 red | 8d84aaff91c2ab634a7356d6df87ccf48b1e2647 (test added, helper unchanged), tracked tree clean | `tmp/scripts/cargo-test-loop.sh runs/red-8d84aaf 10 -p md-hosting --locked dead_url_stays_dead -- --exact tests::dead_url_stays_dead_when_another_fake_box_takes_its_port` | verdict ALL_FAIL, 10 failed, 10 lines with the 401 body | 46 s for 10 runs | runs/red-8d84aaf/ |
| RG-052 green | 874562a5cbf7c31684878b7e0b8d24e3ebbab89a | same | ALL_PASS 10/10 | 16 s | runs/green-874562a/ |
| RG-053 red | 7c26a764a1569a5957e91ea5c7292e6c3ca71aa2 (test first) | `tmp/scripts/cargo-test-loop.sh <dir> 10 -p md-acceptance --locked --lib -- --exact services::tests::stopped_mailbox_address_stays_dead_when_a_thief_binds_its_port` | 10 of 10 fail with the "thief" line | not recorded | c1/runs/red-7c26a76/ |
| RG-053 green | 91dec45d2567484b85605b912bc66c97ea0c098f | same | ALL_PASS 10/10 | not recorded | c1/runs/green-91dec45/ |
| Step 0 | any commit of the branch | `.venv/bin/python -I tmp/scripts/reuseport-step0.py` | 11 checks OK, STEP0 PASS | not recorded | c1/step0/step0.log |
| Gate | 2852495eea424cc60e2290fb14d141b57c0099ad, clean tree | `scripts/verify.sh` started directly | PASS, six steps, all 53 regression tests ran and passed | about 6 to 10 minutes (order's estimate) | c1/gate/ |
| Wait inventory | 2852495 in a clone | `tmp/scripts/arb-b-c2-wait-grep.sh` | 830 hit lines in 46 files | not recorded | c2/grep.txt, qa3/grep-rerun.txt |
| Three scenarios 10 times | 91dec45d2567484b85605b912bc66c97ea0c098f | `tmp/scripts/cargo-test-loop.sh <C>/runs/scenarios-<H> 10 -p md-acceptance --locked --test acceptance -- --name '^(A local anchor is written when the mailbox is unreachable\|The local anchor is retried once the mailbox is back\|The consent update is queued and delivered when the mailbox comes back)$'` (line 8 of tmp/scripts/arb-b-c1-jobs.sh, which also runs step 0 and the thief loop) | `3 scenarios (3 passed)` 10 times | not recorded | c1/runs/scenarios-91dec45/log.txt |
| Hosting suite 5 times | 874562a5cbf7c31684878b7e0b8d24e3ebbab89a | the exact line was not recorded (the green loop and the QA green loops use `cargo-test-loop.sh <dir> 5 -p md-hosting --locked`; QA's four green calls are in `tmp/scripts/qa-arb-b-loops-and-gate.sh`) | ALL_PASS 5/5, 79 tests each | not recorded | runs/hosting-suite-874562a, runs/localdefender-874562a, qa/ |
| "No class A remains" | QA round 4 clone at 2852495eea424cc60e2290fb14d141b57c0099ad | `qa4-bind-stop-grep.sh OUTFILE` (pattern `bind\|listen\|TcpListener\|UnixListener\|:0\b\|stop\|start_again\|fn start ...` over crates/*/tests, crates/*/src/tests.rs, crates/md-acceptance, tests, scripts/tests), then each place decided by reading | 341 hit lines in 32 files; 24 places, class A 0 (the reading is a judgement, not a run) | not recorded | qa4/places-raw.txt, qa4/places.md, scripts archive qa4-clone/tmp/scripts/qa4-bind-stop-grep.sh |
Of the 7 claims, 6 now have a full recipe; the hosting suite 5/5 lacks its exact command (see "not proven"). The reading of the places is a review, with its grep script recorded.

## How long it took
Run times come from verdict files (start and end), log lines (`finished in`, pytest summary) or the loop helper's `seconds` field; nothing is estimated.
| Recipe row | Run time | Load | Where recorded |
|---|---|---|---|
| RG-052 red | 46 s for 10 runs | not recorded | runs/red-8d84aaf/verdict.json |
| RG-052 green | 16 s for 10 runs | not recorded | runs/green-874562a/verdict.json |
| RG-053 red | 5 s for 10 runs | not recorded | c1/runs/red-7c26a76/verdict.json |
| RG-053 green | 4 s for 10 runs | not recorded | c1/runs/green-91dec45/verdict.json |
| Step 0 | not recorded (the registry says about 3 min; that is an estimate, not counted) | not recorded | c1/step0/step0.log |
| Gate | 312 s (04:16:10Z to 04:21:22Z) | not recorded | c1/gate/verdict.json |
| Wait inventory | not recorded | not recorded | c2/grep.txt |
| Three scenarios 10 times | 65 s | not recorded | c1/runs/scenarios-91dec45/verdict.json |
| Hosting suite 5 times | 54 s | not recorded | runs/hosting-suite-874562a/verdict.json |
| No class A remains | not recorded | not recorded | qa4/places.md |

Effort for the order as a whole:
- Branch: 8 commits on first-parent ac90511..2852495: first 2026-12-07T07:37:14+04:00, last 2026-12-07T08:16:06+04:00 (39 min).
- Sessions: the first builder plus correction rounds c1 and c2 (the ARB ruled no c3); 4 QA rounds (FAIL, FAIL, FAIL, PASS).
- Accounting records: 0 found, so tool calls and tokens are not recorded.

To repeat every recipe in this note once, allow about 502 s (about 8.4 min); 3 of 10 run times were not recorded.

## What was tried and did not work
- QA round 1 FAIL: the first fix covered only the md-hosting helper; the in-test mailbox in md-acceptance frees its port on stop and later restarts on it with a sleep and retry, so the address was alive for another scenario's server (F1). The ARB widened the rule: an address a test will treat as dead, or will serve on again, is held; c1 delivered it (RG-053).
- QA round 2 FAIL: `restart_box` in world.rs (stop, sleep 100 ms, start) and a grep that covered only services.rs and hosted.rs (F1, F2, blocking); the ARB then narrowed the address rule and fixed the classes A, B, C, N (c2).
- QA round 3 FAIL: the grep missed 16 timed waits (class B, none class A) and a label. Escalation E-11: the same failure as E-08, "the list is complete" made a pass condition although a list defined by a search pattern can always be extended. The ARB ruled no c3; the inventory of timed waits moved to step 1 of arb-w with a closed rule; arb-b is scored on the closed list 2a to 2d. Round 4 passed.
- The merge gate failed on audit_chain_and_anchor.feature:62 ("The local anchor is retried once the mailbox is back": 0 anchor.sent events, expected 1). It passed 10 of 10 alone at 91dec45, but arb-b had changed the mailbox stop/start path, so the "untouched crates only" flake rule did not apply. The executor reverted the merge. The ARB's ruling: read first whether the scenario's call path touches arb-b's changed lines; if it does, run it at the base up to 30 times; if 30 of 30 pass, it is not shown pre-existing, arb-b does not merge, and it waits for arb-w, which is built on top of wo/arb-b.

## What is still not proven or open
- Whether the failure at feature:62 existed before arb-b is not proven. The path check (tmp/orders/arb-b/merge/path-check.md) is not in the archive and the folder; a later ruling (20261207T061000Z-arb-w-scope.md) says arb-b still merges together with the arb-w order that covers :62. The log of the failed gate is in /mnt/tmp/md-wo/merge-arb-b/tmp/verify/20261207T045236Z/steps/03-test.log (outside the seven folders, not archived).
- The inventory of timed waits (16 class B waits, world.rs:400 and inprocess.rs:362 among them) is handed to arb-w.
- `scripts/tests/release-identity.sh` retries a health check in a loop; it was ruled class B, not changed, and cannot run here (its images are absent).
- The hosting-suite 5/5 run: the exact command line was not recorded (the command was not recorded; only the loop helper and the result files exist).
- The handover tmp/orders/arb-b/handovers/arb-b.md is from the c2 builder (stale: it says ESCALATED); the current state is qa4/handover.md and the ARB rulings.

## What guards it now
Nothing yet on integration: RG-052 and RG-053 (renumbered RG-057 and RG-058 in the reverted merge, in docs/regression-register.md of the branch) exist only on wo/arb-b. Once merged: `tests/regression/test_hosting.py::test_rg_052_...`, the acceptance regression test for RG-053, and the two Rust tests above.

## The folder on disk
| Path | Size | What it is | DELETE or KEEP | Reason |
|---|---|---|---|---|
| /mnt/tmp/md-wo/arb-b | 17G | Worktree of an UNMERGED order | KEEP source | The branch wo/arb-b and its tmp/orders must survive until it merges with arb-w |
| source, .git link | small | Tracked files and the worktree link | KEEP | Unmerged work |
| tmp/orders | 2.7M | Evidence, handovers, rulings copy | KEEP | Unmerged; also archived (223 files) |
| tmp/scripts | small | Builder scripts and their registry | KEEP | Needed to rerun the recipes |
| target | 17G | Rust build output | DELETE | Rebuilt by cargo; results in the archive |
| tmp/qa3-clone | 217M | Finished QA round 3 clone (source) | DELETE | One small result file archived in arb-b-scratch-logs.tar.gz (1 file, 512 bytes; the clone's scripts README) |
| tmp/qa4-clone | 19M | Finished QA round 4 clone | DELETE | QA4's results are in orders/arb-b/qa4 |
| .venv, tmp/loop-skeleton, tmp/pytest-scratch, tmp/tmpdir | 28M, 11M, 5M, small | Test setup and scratch | DELETE | Rebuilt by `scripts/test-setup.sh` |

## Goal relationship
It removes a test-only source of random failures from the gate, so that a red gate means a real defect; this serves reliable releases of Tier 0. It does not change what customers see.
