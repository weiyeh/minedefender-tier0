---
type: Finding Log
title: "Order 01b: validity, environment and trace of the jq argument-limit fix"
description: "Companion to the what-it-proved note of order 01b: dependencies, environment, trace, limits, independence, load sensitivity and routing."
tags: [tier-0, md-wo, proof, wo-01b, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:44:22Z }
sources:
  - id: extends
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_001507_md-wo-01b-what-it-proved.md
    title: "Extends: the first note of order 01b"
  - id: archives
    resource: /opt/git/minedefender-tier0/archive/md-wo/01b-evidence.tar.gz
    title: "facts.md, qa/verdict.json, scratch-head and qa/gate step files, final-suite.txt, headroom files; file names of the 01b scripts archive"
  - id: questions
    resource: /mnt/tmp/minedefender-tier0/docs/build-questions.md
    title: "BQ-19 and BQ-20 (no escalation row for this order)"
  - id: host
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_010500_build-host-environment-on-2026-12-08.md
    title: "The host today"
---

# Order 01b: validity, environment and trace

Not a formal proof. `codegraph` hangs on this host and no graphify graph exists; ls, grep, tar and reading were used (documented fallback). Register: `kb/md-wo-results-register/01b.tsv` (13 lines: 9 results, 4 open).

## Valid while
| Result | Depends on | Voided by | Quick check |
|---|---|---|---|
| Cause: one jq argument of 131072 bytes or more is refused | the Linux limit for one argument; `write_artifact` in `scripts/verify.sh`; jq 1.6 | a different kernel or jq that changes the limit; a new caller that passes a big value as an argument | `orders/01b/qa/e2big/result.txt` shows the recipe |
| 541 of 550 red on the old script, 550 of 550 green | `scripts/tests/gate-verdict.sh`, afb1786's `verify.sh` kept as a git object | a change to the suite; a rebased history that loses afb1786 | `scripts/tests/gate-verdict.sh` |
| Evidence of any size works (3000 names, two names of 140008 characters) | helper `jqv` in `scripts/verify.sh`, a mode-700 `.jqv.XXXXXX` folder | removal of `jqv`; a read-only run folder | the same suite |
| Byte-identical normal runs | recorded texts from afb1786 in the gate-verdict cases | any deliberate change of the verdict layout | the identity case of the suite |
| No unbounded jq argument (RG-050) | `tests/regression/test_gate.py::test_rg_050_...`, key `RG050_BOUNDED` | a new `jq --arg` form the check does not read (QA planted four forms) | `scripts/pytest.sh -m "not stack"` |
| Gate PASS 20261206T130205Z | `scripts/verify.sh`, six steps | any later commit | `scripts/verify.sh` |

## The environment it was shown in
| Tool | Recorded in the evidence | Host today |
|---|---|---|
| clippy | 0.1.99 (58cf8f9c35 2026-10-13), `orders/01b/qa/gate/steps/02-clippy.json` | 0.1.99 |
| pytest | 9.2.0 with Python 3.13.18, `orders/01b/qa/gate/steps/06-regression.json` and `final-suite.txt` | Python 3.13.18; pytest not recorded here |
| node | v22.5.1, `04-site-test.json` | v22.5.1 |
| jq | 1.6 ("jq 1.6 on this server", `orders/01b/facts.md`) | 1.6 |
| processors, load | not recorded | 40 processors; load not recorded |
| rustc, cargo, bash, git, kernel, Docker | not recorded | rustc and cargo 1.99.1; bash 5.1.16; git 2.34.1; kernel 6.8.0-149-generic; Docker client 29.10.1 |

## Trace
| Link | What and where |
|---|---|
| Requirement | `order.md` (not in the archive; quoted in the first note): find the cause, fix `verify.sh` without changing a verdict, add cases, add RG-050, raise two floor counts; only those files authorised. No plan-table row for 01b was found in `plan/2026-12-02_tier0-loop-work-orders.md` (grep) |
| Rulings | none by escalation. Architect rows after QA: BQ-19 (F1 name registry row for `.jqv.XXXXXX`; F2 guard keyed by text, not call site; both minor, merged at 8920471) and BQ-20 (the flaky `mgmt_passthrough` test; cause not established) |
| Order and branch | order 01b, branch `wo/01b` from `afb1786eaa8588b1270945aa1482c5f26125933e`; merge `89204711eddd36c2c16f47c055ae0281143a355c` (BQ-19 writes 8920471) |
| Commits | `ef4b4ad0eab085a341b792c6d87cf925ac45cd0f` (cases, red), `4ccd6cde372380b808094e517a71f1f9e4d2bd62` (fix), `91346c7725952870bfe0773167dfc2a5869ed5e6` (row, test, floor), final `f909c6785d595c3acaeac8a6cbcb3fe64e02f216` |
| Tests | gate-verdict 550 cases; `test_rg_050_gate_failed_with_argument_list_too_long` |
| RG rows | RG-050 (`docs/regression-register.md`): found in the gate run of F20261205-4 on 2026-12-06, fixed in 4ccd6cd. The merge step renumbered it from RG-051 |

## Where each result ends
| Result | Covers | Explicitly outside |
|---|---|---|
| Bounded arguments | the 18 `--arg` and `--argjson` calls of `verify.sh` moved to files | other programs started by the gate: checked by reading only (it starts only `scripts/pytest.sh` with fixed arguments) |
| Normal runs unchanged | the 539 earlier cases | `git_dirty_list` keeps one `--exclude` per ignore pattern (14 today); changing it would change git's precedence |
| RG-050 guard | argument text such as `"$1"`, `"$name"` | the call site (BQ-19 F2, left as minor) |
| Cure of the failing branch | scratch merge of 01b and F20261205-4 (02fa270): test step PASS, 620 tests | the merged result in `main`; the scratch merge's regression step failed once on two RG-050 rows from a number clash |

## How independent the check was
| Result | Check |
|---|---|
| Whole order | one QA round, PASS (B4 9.8, B6 9.8, rest 10.0), QA model opus (`orders/01b/qa/verdict.json`) |
| Red run | QA repeated it: 541 passed 9 failed (`qa/red.log`) |
| Static guard | QA planted four forms (`qa/plant/plant-result.json`); the builder did not |
| Cause measurement and scratch merge | the builder's own runs (`headroom-measured.txt`, `scratch-merge/`) |

## Load sensitivity
The first gate run (20261206T125653Z) failed only the test step, on `md-hosting tests::mgmt_passthrough_box_down_is_502_without_identifiers` (401 for 502); it passed on the rerun and in three later gates. The first note calls it a load flake; BQ-20 says the cause is not established. Both are given. No load figure was recorded. Only the final gate (335 s, 13:02:05Z to 13:07:40Z, run 2) is timed; the other recipe rows have no run time.

## Depends on, and depended on by
Rests on order 01 (the gate) and order 26 (the sixth step and pytest guard that holds RG-050). It unblocked the branch F20261205-4: that branch's gate failed without it. Orders after it count its 550 cases in the floor (not read in detail; 26c came before it, at 539 cases).

## Routing lessons
Written by claude-sonnet-5-5. One builder session, one QA round (opus), no failed round, no escalation: specification 0, builder 0. The builder model is not recorded in the files read. The task was small and well bounded (only named files authorised); the one trap, two branches adding the same RG number, was found by the builder's scratch merge.

## Handling class of the evidence
No secret-like names in the 01b archives (checked by file names only). `pass.md` is a QA pass list, not a password file. May quote results and commits; nothing private.

## When to check again
Last shown 2026-12-06 at `f909c6785d595c3acaeac8a6cbcb3fe64e02f216` (gate run 20261206T130205Z). Check again when jq, the kernel or `scripts/verify.sh` changes, when the number of tests nears the old limit again (987 bytes of room were measured at afb1786 before the fix), and once BQ-20's flaky test has a cause.

## Goal relationship
This order stopped a growing test suite from breaking the gate on its own. It serves the loop's need for a gate that keeps working as the work grows.
