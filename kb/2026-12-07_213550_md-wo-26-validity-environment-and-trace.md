---
type: Finding Log
title: "Order 26: validity, environment and trace of the regression suite results"
description: "Companion to the what-it-proved note of order 26: dependencies, environment, trace, limits, independence, load sensitivity and routing."
tags: [tier-0, md-wo, proof, wo-26, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:35:50Z }
sources:
  - id: extends
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_001502_md-wo-26-what-it-proved.md
    title: "Extends: the first note of order 26"
  - id: archives
    resource: /opt/git/minedefender-tier0/archive/md-wo/26-evidence.tar.gz
    title: "Gate step files (orders/26/gate), qa verdicts r2 and r10; file names of the 26 archives"
  - id: questions
    resource: docs/build-questions.md
    title: "Escalations E-02, E-03, E-06"
---

# Order 26: validity, environment and trace

Not a formal proof. `codegraph` hangs on this host and no graphify graph exists; ls, grep, tar and reading were used (documented fallback). Register: `kb/md-wo-results-register/26.tsv` (14 lines: 9 results, 5 open).

## Valid while
| Result | Depends on | Voided by | Quick check |
|---|---|---|---|
| 40 tests, red demonstrations | `tests/regression/`, `docs/regression-register.md`, `scripts/pytest.sh`, `.venv` from `scripts/test-setup.sh` | a removed row or test; a new pytest major version | `scripts/pytest.sh -m "not stack"` |
| Sixth gate step | `scripts/verify.sh`, `ops/gate/test-floor.json` key `regression_tests` | a lowered floor; a change of the step list | `scripts/tests/gate-verdict.sh` |
| Forgery refusals | `pytest.ini` (three keys allowed), `tests/regression/conftest.py`, `scripts/pytest.sh` | a new allowed key; code that runs in-process | the attack cases of gate-verdict.sh |
| Direct start only | `bash -p` line of `scripts/pytest.sh` and `scripts/verify.sh` | an edit of the first line | the 21 new gate-verdict cases |
| RG-014 limit | `tests/regression/test_gate.py` (reworded by 26c) | order 26c's per-case limit now holds, not 900 s | RG-014 |
| Gate PASS | `scripts/verify.sh` | any later commit | `scripts/verify.sh` |

## The environment it was shown in
| Tool | Recorded in the evidence | Host today |
|---|---|---|
| clippy | 0.1.99 (58cf8f9c35 2026-10-13), `orders/26/gate/steps/02-clippy.json` | 0.1.99 |
| pytest | 9.2.0, `orders/26/gate/steps/06-regression.json` | not recorded here |
| Python | 3.13.18, `orders/26/c2/pytest-offline-final.out`; python3 3.10 and Python 3.10.12 also appear in the scratch logs | 3.13.18 and 3.10.12 |
| bash, node | bash 5.1.16 and node v12.22.9, `orders/26/qa/verdict-r10.json` | bash 5.1.16; node v22.5.1 (the evidence's node v12.22.9 differs: not explained in the files read) |
| processors | 40 cores, `orders/26/qa/verdict-r2.json` | 40 |
| rustc, cargo, jq, git, kernel, Docker | not recorded | rustc and cargo 1.99.1; jq 1.6; git 2.34.1 |

## Trace
| Link | What and where |
|---|---|
| Requirement | "one front door, pytest at the repository root" (`order.md`, not in the archive; quoted in the first note); owner's own words not found in the files read |
| Rulings | E-02 (RG-014 limit set unmeasured), E-03 (where the gate's promise ends), E-06 (the line the owner reads), all in `docs/build-questions.md` |
| Order and branch | order 26, branch `wo/26` from `ebfadb46`, merge `4acbf93a56eebd08011790e36d8824b9caa2b615` |
| Commits | `42830f26` (round 1 fail), `f11a591`, `532eb3da`, `2c979ed8`, `8f22e45a` (red), final `d55d010ea9241bc7731fa629893afbc26ecae946` |
| Tests | 40 `test_rg_` tests; gate-verdict.sh 465 cases |
| RG rows | RG-001 to RG-040, `docs/regression-register.md` (back-filled) |

## Where each result ends
| Result | Covers | Explicitly outside |
|---|---|---|
| Forgery refusals | forgeries by committed files that act outside the process | code a person commits that runs in-process: accepted residue, answered by order 11 (E-03, E-06) |
| RG-014 | a runaway above 900 s of processor time | speed; replaced by 3.0 s per case in 26c (order 26c) |
| Direct start | `bash -p scripts/pytest.sh` | `bash scripts/pytest.sh` with a hostile BASH_ENV (open row 12) |

## How independent the check was
| Result | Check |
|---|---|
| All results | QA round 11 PASS, lowest 9.8 (`orders/26/qa/verdict-r11.json`); eleven QA rounds |
| Direct start | red on the old wrapper, then QA tried the same: reproduced |
| Residue items | QA found them (rounds 8 to 10); builder did not close them |

## Load sensitivity
RG-014 failed twice under load (E-02); 356.9 s processor time at 2c979ed, 321 to 403 s elsewhere. The gate's test step was flaky once on `consent_update_is_queued_while_the_mailbox_is_down_and_delivered_when_back` and once on an acceptance scenario; load was not recorded.

## Depends on, and depended on by
Rests on order 01 (the gate) and order 12 (RG-025 to RG-040 test the loop skeleton). Orders 26b, 26c, 01b, 13 and later ones rest on this suite and its sixth step; 26c changed RG-014.

## Routing lessons
Written by claude-sonnet-5-5; builder and QA models were not named in the files read. Eleven QA rounds, ten failed. Specification: E-02, E-03, E-06 (three escalations, covering rounds 2, 3 to 5 and 6 to 8 by their own text); builder: not classified by an escalation for the other rounds.

## Handling class of the evidence
No secret-like names in the evidence archive. The scratch archive holds QA attack logs with names such as `mini-forge_flags_only_pythonpath_allpass-venv.txt` (forgery tests, not secrets). May quote results and commits; nothing to copy that is private.

## When to check again
Last shown 2026-12-05 at `d55d010ea9241bc7731fa629893afbc26ecae946` (gate 03:57:45Z to 04:03:17Z). Check again when pytest, bash, `pytest.ini` or the wrapper changes, and when any RG row is removed.

## Goal relationship
This order gives the owner one front door that proves every past defect is still fixed. It serves the loop's need for a gate whose result cannot be forged.
