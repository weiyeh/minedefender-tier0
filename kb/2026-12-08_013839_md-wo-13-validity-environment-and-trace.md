---
type: Finding Log
title: "Order 13: how long its results stay valid, where they were shown, and the chain behind them"
description: "Companion to the what-it-proved note of order 13: dependencies, environment, trace, limits, independence, load sensitivity and routing, so the work need not be doubted or redone."
tags: [tier-0, md-wo, proof, wo-13, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-08T01:38:39Z }
sources:
  - id: extends
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_001504_md-wo-13-what-it-proved.md
    title: "Extends: the first note of order 13"
  - id: archives
    resource: /opt/git/minedefender-tier0/archive/md-wo/13-evidence.tar.gz
    title: "facts.md, report.md, qa/verdict*.json, c10/load-proof.txt, gate step files; file names of the other two 13 archives"
  - id: questions
    resource: docs/build-questions.md
    title: "Escalations E-04 and E-07; BQ-09 (approval of G9)"
  - id: names
    resource: docs/naming-conventions.md
    title: "Registry revisions 22, 25, 29 and 45"
  - id: host
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_010500_build-host-environment-on-2026-12-08.md
    title: "The host today (not re-measured here)"
---

# Order 13: validity, environment and trace

Not a formal proof. `codegraph` hangs on this host and no graphify graph exists, so this note was made with ls, grep, tar and reading (the documented fallback). No recipe was run. Register: `kb/md-wo-results-register/13.tsv` (14 lines: 7 results, 7 open).

## Valid while
| Result | Depends on | Voided by | Quick check |
|---|---|---|---|
| Stub suite covers limits, canary, holds, exit codes | `scripts/session.sh`, `scripts/tests/session-canary.sh` | a change of the limits table or the canary | `MD_LOOP_HOME=$PWD/tmp/<name> scripts/tests/session-canary.sh` (about 20 minutes) |
| Personal-data check by allow-list and vectors | `scripts/pii-check.sh`, the architect's vector file (path not recorded) | a change of the vectors or of revisions 22, 25, 29 | the same suite (vectors are part of it) |
| Real sessions pass | `claude` 2.1.333 at `/usr/bin/claude`, the four prompts, the launcher at `2ad82c2` | any later launcher change; a new `claude` version | `scripts/tests/session-canary.sh --real-only` (about 0.3 USD, one invocation, throw-away loop home) |
| Reads of the loop home guarded | `scripts/session.sh`, `scripts/loop-lock.sh`, revision 45 | a new read of the loop home; a change of the lock helper | cases K30, K31 and the read-audit rows |
| One word on descriptor 8 | `scripts/session.sh` exit handler | a change of the exit handler or of timing | K17-early under busy loops |
| loop-skeleton and regression pass | `scripts/tests/loop-skeleton.sh`, `scripts/pytest.sh` | a change of the install names | those two scripts |
| Gate PASS | `scripts/verify.sh` | any later commit | `scripts/verify.sh`, then `tmp/verify/latest.json` |

## The environment it was shown in
| Tool | Recorded in the evidence | Host today |
|---|---|---|
| claude | 2.1.333 at `/usr/bin/claude`, `orders/13/facts.md` | not stated in the host note |
| clippy | 0.1.99 (58cf8f9c35 2026-10-13), `steps/02-clippy.json` of every gate run | 0.1.99 |
| pytest | 9.2.0, `steps/06-regression.json` | not stated in the host note |
| Python | 3.13.18 | 3.13.18 (conda); /usr/bin/python3 3.10.12 |
| node | v22.5.1, `steps/04-site-test.json` | v22.5.1 |
| processors | 40, `orders/13/c10/load-proof.txt` | 40 |
| load | 10 to 20 under 6 busy loops for K17-early; otherwise not recorded | not applicable |
| bash, jq, git, rustc, kernel, Docker | not recorded | bash 5.1.16; jq 1.6; git 2.34.1; rustc and cargo 1.99.1; Linux 6.8.0-149; Docker client 29.10.1, server 24.0.6 |

The versions come from facts and gate step files, not from a line beside each result.

## Trace
| Link | What and where |
|---|---|
| Requirement | the first note cites "order.md" (its presence in the 13 archive was not checked here); plan line 78 "G9 for 13" in `plan/2026-12-02_tier0-loop-work-orders.md`; BQ-09 answered 2026-12-04 "I approve G10, G12 and G9." (`docs/build-questions.md` line 33, per the handover) |
| Rulings and escalations | E-04 (2026-12-04, personal-data check; revision 29 restates rules 4 and 5); E-07 (2026-12-05, planted objects in the loop home; revision 45); revisions 22 and 25 are the two dot-rule wordings |
| Order and branch | order 13, branch `wo/13` from `60d8d2c`, merge `2f17d037ee78e07b36a808e78b47f0b5e5d4d15f` |
| Commits | `2ad82c24aba0b6c319816fa27544775e2cece237` (session 3), `dfc10e2d...` (round 4 red), `f48cc1f8...` (round 4 code), `84e9fa22...` (vectors red), `2340bed2...` (round 5), `98accd86...` (read-audit red), `9ea3520d...` (round 12 code), final `647a4ad3cf35fc72b55baa3ba106195a129d587c` |
| Tests | `scripts/tests/session-canary.sh` (242 cases at `9ea3520`); `scripts/tests/loop-skeleton.sh` (118 cases) |
| RG rows | none (the first note says so) |

## Where each result ends
| Result | Covers | Explicitly outside |
|---|---|---|
| Stub results | the stub, not the real model | model behaviour |
| Real sessions | one invocation at `2ad82c2`, made-up texts only | the launcher at later commits; real customer text (G11 not approved) |
| Read audit | 17 rows and the named object kinds | an object swapped in by another process of the same user during a run (revision 45); `loop-status.sh` and `loop-tick.sh` reads through links |
| Reading level | texts of 10 words or more | shorter texts |
| Gate PASS | commit `647a4ad` | later commits |

## How independent the check was
| Result | Check |
|---|---|
| Final state | QA round 11 PASS at `647a4ad`, lowest 9.8, B6 9.8 (`orders/13/qa/verdict-r11.json`) |
| Vectors | QA proposes new lines instead of arguing from prose (E-04); the file is owned by the architect |
| Real sessions | builder's own run; no QA repeat recorded |
| K17-early under load | builder's run; QA's own runs failed 2 of 3 under load against the builder's claim (first note, round 12) |

## Load sensitivity
Known: K17-early (10 of 10 under 6 busy loops at load 10 to 20) and the exit-word claim "load can move the moment but cannot change the result", which QA's runs contradicted (2 of 3 failed). Gate round 5 failed once on `crates/md-mailbox/tests/api.rs:472 reauth_stale_signed_at_401` ("skew 121", `orders/13/qa/verdict-r5.json`); load not recorded. Each read-audit row ends within 10 s under a 60 s timeout. Other results: not recorded.

## Depends on, and depended on by
Rests on order 12 (loop home, `loop-lock.sh`, install list; the first note says order 13 may change the lock helper for revision 45). Order 26c added clock tags to `loop-skeleton.sh`. Order 14 inherits the hold on real customer text (G11). Which later orders use the 13 JSON schemas and `scripts/json-check.sh`: not recorded here.

## Routing lessons
Builder round 0: claude-opus-5-5, 45 tool calls of 48, about 120k context (`orders/13/report.md`); later builder rounds' models not recorded; QA model not recorded. Eleven QA rounds, ten failed. E-04 puts B6 in specification (the architect wrote the dot rule twice in different words); E-07 puts rounds 6 to 9 in specification (nobody said who can plant objects). Specification 7 rounds by the rows (3 + 4); rounds 4, 5 and 10 are not classified by any row. The two files disagree on E-04: its own text says three rounds (1 to 3), the first note says "Rounds 1 to 5 (E-04)".

## Handling class of the evidence
`13-evidence` holds `real-s2-dbg-build-id.jsonl` (a debug record of a real `claude` session on made-up texts; not opened, name only; do not copy). The scratch archive left out two fixture files named `secret.txt` and `token.txt` on purpose; do not look for them. May quote: results, commits, counts, file names. Do not copy: any session log.

## When to check again
Last shown 2026-12-05 at `647a4ad` (gate 20261205T111451Z). Check again when `claude` is upgraded, when `scripts/session.sh`, `loop-lock.sh` or the vector file changes, when a prompt or schema changes, and before the loop first runs on real customer text.

## Goal relationship
This order is the safety boundary of the improvement loop: a hostile feedback text must not steer a session beyond its limits. It serves the aim of an unattended loop whose limits are checked, not trusted.
