---
type: Finding Log
title: "Order 26c: how long its results stay valid, where they were shown, and the chain behind them"
description: "Companion to the what-it-proved note of order 26c: dependencies, environment, trace, limits, independence, load sensitivity and routing, so the work need not be doubted or redone."
tags: [tier-0, md-wo, proof, wo-26c, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:35:17Z }
sources:
  - id: extends
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_001501_md-wo-26c-what-it-proved.md
    title: "Extends: the first note of order 26c"
  - id: archives
    resource: /opt/git/minedefender-tier0/archive/md-wo/26c-evidence.tar.gz
    title: "Gate verdict and step files (orders/26c/gate/c4/run1), facts.md; file names of the three 26c archives"
  - id: questions
    resource: docs/build-questions.md
    title: "Escalation E-09"
  - id: names
    resource: docs/naming-conventions.md
    title: "Registry revisions 50 and 51"
  - id: takeover
    resource: kb/2026-12-05_082652_takeover-notes-for-the-next-architect.md
    title: "Lesson: no test may pass or fail by machine load"
---

# Order 26c: validity, environment and trace

Not a formal proof. `codegraph` hangs on this host and no graphify graph exists, so this note was made with ls, grep, tar and reading (the documented fallback). Register: `kb/md-wo-results-register/26c.tsv` (13 lines: 8 results, 5 open).

## Valid while
| Result | Depends on | Voided by | Quick check |
|---|---|---|---|
| Cause A and its fix | `scripts/tests/gate-verdict.sh` (the "same results" comparison), `scripts/pytest.sh` | a change to the summary-line comparison or to pytest's output format | `scripts/tests/gate-verdict.sh` and RG-045 |
| Fix holds under load | the same, plus `tmp/scripts/26c-load.sh` (archive only) | a new pytest major version; a heavier load than 144 | `tmp/scripts/26c-load.sh OUT 8 6 gv <commit>` (arguments of the recorded run not saved) |
| RG-014 per case | `tests/regression/test_gate.py`, 3.0 s limit | a change of the limit or of the per-case cost | `scripts/pytest.sh -m "not stack"` |
| Clock audit, cause B | tagged clock lines in `scripts/tests/gate-verdict.sh` and `scripts/tests/loop-skeleton.sh` | an untagged clock line | `tests/regression/test_gate.py::test_rg_045_clean_run_failed_under_load` |
| F11-3, F3-1, F3-2 | `scripts/pytest.sh`, gate-verdict cases | edits of the wrapper start line | gate-verdict.sh (539 cases) |
| Envelope | checkout at most 200 bytes, listed characters, POSIX disk | a deeper checkout; a new character in a path | gate-verdict.sh `section_envelope` cases |
| Gate PASS | `scripts/verify.sh`, `ops/gate/test-floor.json` | any later commit | `scripts/verify.sh`, then `tmp/verify/latest.json` |

## The environment it was shown in
| Tool | Recorded in the evidence | Host today |
|---|---|---|
| clippy | 0.1.99 (58cf8f9c35 2026-10-13), `orders/26c/gate/c4/run1/steps/02-clippy.json` | 0.1.99 |
| pytest | 9.2.0, `steps/06-regression.json` | not recorded here |
| Python | 3.13.18, `orders/26c/verify/pytest.txt` | 3.13.18 (conda); /usr/bin/python3 3.10.12 |
| node | v22.5.1, `steps/04-site-test.json` | v22.5.1 |
| bash | 5.1.16, `orders/26c/facts.md` | 5.1.16 |
| processors | 40, `orders/26c/facts.md` (load 14 to 15 before any run) | 40 |
| rustc, cargo, jq, git, kernel, Docker | not recorded | rustc and cargo 1.99.1; jq 1.6; git 2.34.1; Linux 6.8.0-149 |

## Trace
| Link | What and where |
|---|---|
| Requirement | "a clean run never reports a failure that is not a defect": `order.md` of 26c (not in the archive; quoted in the first note); the takeover note lesson 3 "No test may pass or fail by machine load" (`kb/2026-12-05_082652_takeover-notes-for-the-next-architect.md`). The owner's own words were not found in the files read |
| Rulings and escalation | E-09 (`docs/build-questions.md`, 2026-12-05); registry revisions 50 and 51 (`docs/naming-conventions.md`); architect's ruling on RG-014 (round 1 F1) |
| Order and branch | order 26c, branch `wo/26c` from `38ff35fa`, merge `4b34902088290280700df64aff4d0d04d5248cc3` |
| Commits | `ee292a64` and `fdea05bd` (red), `f70de81d` (fix), `a4028411`, `067ef283` (tests), final `e5570d4a922e62ad7927ceecaa51f0d77457236b` |
| Tests | gate-verdict.sh 539 cases; `tests/regression/test_gate.py::test_rg_045_clean_run_failed_under_load` |
| RG rows | RG-045 (new), RG-014 (reworded), `docs/regression-register.md` |

## Where each result ends
| Result | Covers | Explicitly outside |
|---|---|---|
| Fix under load | the loads 144, 115, 75 tried | every other load (report.md; open row 2) |
| Envelope | 200 bytes, 240 for scratch, listed characters (revision 51) | longer unguarded fixture paths of 246 and 259 bytes; fallback form above about 170 bytes |
| Cause B | the code reading and the marker | reproduction (never seen) |
| Gate PASS | commit `e5570d4` | later commits |

## How independent the check was
| Result | Check |
|---|---|
| Cause A, RG-014, F-points, gate | QA round 4 PASS, all eight items 10.0 (`orders/26c/qa/verdict-r4.json`) |
| Load fix, envelope | reproduced: QA repeated the proof runs; QA also saw the old limit fail at 926.6, 935.0, 930.0 s |
| Cause B | builder only (review only) |

## Load sensitivity
Known: cause A, the load before/after runs (load max 144.08, 114.88, 75.40, 135, 52, 113), RG-014 (1.612 s per case alone, 1.74 to 1.79 under 32 loops) and the envelope runs. RG-045 is static and needs no load. The gate's own load was not recorded.

## Depends on, and depended on by
Rests on order 26 (the suite, RG-014), 26b (the cases that must pass from a path with a space) and 01 (the gate-verdict wrapper). Order 01b later raised the gate-verdict count to 550; the first note of 26b says 26c's envelope guard must keep 26b's cases passing.

## Routing lessons
Written by claude-sonnet-5-5 per the first note; the builder model was not named in the files read. Four QA rounds, three failed. E-09 puts the cause of rounds 1 to 3 in the specification ("a clean run never reports a failure" named no conditions): specification 3, builder 0 by that row. The builder also ran out of tool budget in round 0 and a second agent wrote the first report.

## Handling class of the evidence
No file name in the three archives looks secret or customer-like (`26c-scratch-logs.tar.gz` has 2558 members; names are logs and clones' results). May quote: results, commits, file names. Do not copy: the 49 MB `tmp/red` logs (not archived whole).

## When to check again
Last shown 2026-12-05 at `e5570d4` (gate 18:21Z). Check again when pytest, bash or the runner of `scripts/pytest.sh` changes, when a path rule changes, or when RG-045 or the floor 539 changes.

## Goal relationship
This order lets the owner trust a red result of `scripts/pytest.sh` as a defect, not load. It supports the loop's rule that no test may pass or fail by machine load.
