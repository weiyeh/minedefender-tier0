---
type: Finding Log
title: "Order 26b: how long its results stay valid, where they were shown, and the chain behind them"
description: "Companion to the what-it-proved note of order 26b: dependencies, environment, trace, limits, independence, load sensitivity and routing, so the work need not be doubted or redone."
tags: [tier-0, md-wo, proof, wo-26b, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-08T01:38:39Z }
sources:
  - id: extends
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_001503_md-wo-26b-what-it-proved.md
    title: "Extends: the first note of order 26b"
  - id: archives
    resource: /opt/git/minedefender-tier0/archive/md-wo/26b-evidence.tar.gz
    title: "facts.md, report.md, qa/verdict-r1..r3.json, gate verdict and step files; file names of the other two 26b archives"
  - id: host
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_010500_build-host-environment-on-2026-12-08.md
    title: "The host today (not re-measured here)"
  - id: names
    resource: docs/naming-conventions.md
    title: "Registry revisions 46 and 48"
  - id: register
    resource: docs/regression-register.md
    title: "Rows RG-041 to RG-044"
---

# Order 26b: validity, environment and trace

Not a formal proof. `codegraph` hangs on this host and no graphify graph exists, so this note was made with ls, grep, tar and reading (the documented fallback). No recipe was run. Register: `kb/md-wo-results-register/26b.tsv` (13 lines: 8 results, 5 open).

## Valid while
| Result | Depends on | Voided by | Quick check |
|---|---|---|---|
| RG-041 to RG-044 guarded | `tests/regression/test_portal.py`, fixture `rust_tests` in `tests/regression/conftest.py`, the four portal fixes | removal of a fix, a renamed Rust test, a change of the fixture | `scripts/pytest.sh -m "not stack"` |
| Suite ends clean | `scripts/pytest.sh`, floor `regression_tests` (44 then; later raised) | a new row, a change of the wrapper | the same, closing line `RESULT: all N regression tests ran and passed` |
| Steering-file refusals | `scripts/pytest.sh`, revision 46 (and 48) of `docs/naming-conventions.md` | a new kind of steering file; a cargo or rustup change in how the toolchain is found | gate-verdict.sh sections 14 to 17 |
| New gate-verdict cases | `scripts/tests/gate-verdict.sh` | removal of a case; order 26c's envelope guard | `scripts/tests/gate-verdict.sh` (516 cases then; 539 after 26c; 550 after 01b per the 26c note) |
| CARGO_ / RUST probe | the wrapper's environment clean-up | a change to which names are dropped | the probe case (its name was not read) |
| Timings | cargo 1.99.1, load 49 to 73 | any change of toolchain or hardware | not a check; do not use as a limit |
| Gate PASS | `scripts/verify.sh`, `ops/gate/test-floor.json` | any later commit | `scripts/verify.sh`, then `tmp/verify/latest.json` |

## The environment it was shown in
| Tool | Recorded in the evidence | Host today |
|---|---|---|
| cargo | 1.99.1, `orders/26b/facts.md` | cargo and rustc 1.99.1 |
| clippy | 0.1.99 (58cf8f9c35 2026-10-13), `steps/02-clippy.json` of the gate runs | 0.1.99 |
| pytest | 9.2.0, `steps/06-regression.json` | not stated in the host note |
| Python | 3.13.18, `orders/26b/qa/verdict-r1.json` | 3.13.18 (conda); /usr/bin/python3 3.10.12 |
| node | v22.5.1, `steps/04-site-test.json` | v22.5.1 |
| processors | 40, `orders/26b/qa/verdict-r1.json` | 40 |
| load | 49 to 73 during the timed runs (`orders/26b/cold-build.txt`, `c1/cold-run.txt`, `c1/suite-cold.txt`) | not applicable |
| rustc, bash, jq, git, kernel, Docker | not recorded | rustc 1.99.1; bash 5.1.16; jq 1.6; git 2.34.1; Linux 6.8.0-149; Docker client 29.10.1, server 24.0.6 |

The versions come from the order's facts and the gate step files, not from a line printed beside each result. Only the gate result has its own step files.

## Trace
| Link | What and where |
|---|---|
| Requirement | feedback F20261205-1 and F20261205-2 (the owner's session of 2026-12-05) named in the register rows RG-041 to RG-044; the order text is `orders/26b/order.md` in the evidence archive |
| Rulings | registry revision 46 (after QA round 1) and revision 48 (during QA round 2), `docs/naming-conventions.md`; no escalation row in `docs/build-questions.md` (handover) |
| Order and branch | order 26b, branch `wo/26b` from `bc02fbffd7efd4f5b66b0a371c3ca2e9748bde5b`, merge `114df9bb4f4b21c33255ab4d3e5d8c87529f09b2` |
| Commits | `eadf2ad2a5022672930b8e45aaf70f28ca9d9f8d` (round 0), `fec7aab3043b087e86d87174fd9544524cd7d1da` (tests-first red), `3ae711b232e16468167c94dee719599a4a49ffd5` (round 1), final `1a9da7f9e87a14cecf9d9297ad7dabbcf08bf250` |
| Tests | `tests/regression/test_portal.py`; gate-verdict.sh sections 14 to 17 (516 cases) |
| RG rows | RG-041 (fixed 58431c5), RG-042 to RG-044 (fixed 891800f), `docs/regression-register.md` |

## Where each result ends
| Result | Covers | Explicitly outside |
|---|---|---|
| Four rows guarded | the four defects, each undone once in a scratch copy | any other portal defect |
| Steering refusals | the file types and cases listed in revision 46 and QA's reproductions | a library loaded by `LD_PRELOAD` from a user-owned file; code injected into the wrapper through the loader (revision 48) |
| Plain failure line | the first line of the failure text | the pytest `FAILED` line, trimmed to the terminal width |
| Gate PASS | commit `1a9da7f` | later commits; the gate's own build, clippy and test steps use the PATH cargo, not the 26b rule |

## How independent the check was
| Result | Check |
|---|---|
| Steering-file attacks | QA reproduced them in rounds 1 and 2 (`orders/26b/c1/qa-f1-reproductions.txt`, `c2/qa-repro*.out`); the QA scripts' location is not recorded |
| Gate PASS, final state | QA round 3 PASS at `1a9da7f`, lowest item 9.8 (`orders/26b/qa/verdict-r3.json`) |
| Red then green, timings, new cases, probe | builder's own runs; whether QA repeated them is not recorded |

## Load sensitivity
Known: the timings (97 s cold, 117 s at load 65 to 73; suite 195 s at 49 to 60; cold clone 307 s at 56 to 60). The existing SIGINT case failed once at load 49 (fixed by order 26c). Gate run 1 of round 1 failed only at `audit_chain_and_anchor.feature:62`, called a known flake in `report.md`; load not recorded. F3 (a 291 s ceiling reachable under load) was replaced by 3600 s. Other results: not recorded.

## Depends on, and depended on by
Rests on order 26 (`scripts/pytest.sh`, the suite and the floor) and order 01 (the gate-verdict wrapper). Order 26c's envelope guard must keep 26b's cases passing from a path with a space (first note of 26b; the 26c note says the same). Order 01b later raised the gate-verdict count to 550. The four product rows depend on the portal code fixed in F20261205-1 and F20261205-2.

## Routing lessons
Builder: Claude Opus 5.5, about 41 tool calls in round 0 (`orders/26b/report.md`); QA round 1 file names "Claude Opus 5.5" in its `model` field; later rounds' models not recorded. Three QA rounds, two failed (7.0, then 9.6). No escalation row exists; revisions 46 and 48 restate the promise after round 1 and during round 2. Read that way the cause is specification 2, builder 0 recorded; no file classifies the rounds, so this is my reading. The round 1 design also lacked the steering-file refusal, which is a builder gap in the same round.

## Handling class of the evidence
No secret-like name in the three archives except `tools-h0_unreadable_passwd_empty.out` (two copies in the scratch archive; a test output about an unreadable or empty passwd file of a scratch home; not opened, judged by name only). May quote: results, commits, file names. Do not copy: the 2.0 GB of QA and mutation clones (not archived).

## When to check again
Last shown 2026-12-05 at `1a9da7f` (gate 20261205T100108Z, 10:01Z to 10:06Z). Check again when cargo, rustup, pytest or `scripts/pytest.sh` changes, when a steering-file type is added, when order 26c's envelope rule changes, and when a product row RG-041 to RG-044 is touched.

## Goal relationship
This order lets the suite check the product's own behaviour and refuse a false pass caused by a stray file outside the repository. It supports the aim that a customer-facing defect, once fixed, stays fixed.
