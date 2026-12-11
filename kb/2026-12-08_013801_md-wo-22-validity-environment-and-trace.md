---
type: Finding Log
title: "Order 22 (contract-check): what each result depends on, the tools it was shown with, and the chain from requirement to test"
description: "Companion to the order 22 note. It says what each result rests on and what voids it, the tool versions the evidence recorded, the trace from requirement to RG rows, where each result ends, how independent the check was, and when to look again."
tags: [tier-0, md-wo, proof, order-22, contract-check, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:38:01Z }
sources:
  - id: extends
    resource: kb/2026-12-08_001820_md-wo-22-what-it-proved.md
    title: "Extends: the order 22 note (results, recipes, times); nothing in it is repeated or changed here"
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/22-evidence.tar.gz
    title: "Read: orders/22/facts.md, c5/gate-old/steps/*.json, c10/gate-old/run/steps/06-regression.json, gate/latest.json, qa/verdict*.json, c4/logs/probe.out (file names only for the rest)"
  - id: scratch
    resource: /opt/git/minedefender-tier0/archive/md-wo/22-scratch-logs.tar.gz
    title: "Listed by name only (no file opened)"
  - id: rules
    resource: /mnt/tmp/minedefender-tier0/docs/build-questions.md
    title: "BQ-22 row; escalations E-05 and E-08"
  - id: arbq
    resource: /mnt/tmp/minedefender-tier0/docs/arb-questions.md
    title: "ARB-10 and ARB-11"
  - id: order
    resource: /mnt/tmp/md-wo/22/tmp/orders/22/order.md
    title: "Order text: source plan section, MODEL: opus"
  - id: effort
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_004500_md-wo-agent-effort-per-order-from-session-records.md
    title: "Agent effort table (round 10 only for order 22)"
---

# Order 22 (contract-check): validity, environment and trace

Not a formal proof. Results are named by the first words of the claim in the existing note. Codegraph hangs on this host and no graphify graph exists, so this note was made with ls, grep, tar and reading (the documented fallback).

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| not-a-schema refusal held (row 1) | scripts/contract-check.py; scripts/tests/contract-check.sh; both interpreters (conda Python 3.13.18 with PyYAML 6.0.3, /usr/bin/python3 3.10.12 with PyYAML 5.4.1; jsonschema 4.26.0 and 3.2.0, from orders/22/facts.md) | an edit of the refusal in `schema_rule`; a different YAML library major version | `MD_LOOP_HOME=<empty dir> scripts/tests/contract-check.sh` ends `974 of 974 passed, 0 failed` |
| two other unlisted refusals held (row 2) | same files; the cases `no-body-unsaid`, `cmd-open` and `c10-cmd-open` | removal or loosening of either refusal | same command; mutation: `python3 tmp/scripts/mut-c10.py` (needs 22-scripts-handovers.tar.gz) must go red |
| suite passes under two interpreters (row 3) | scripts/tests/contract-check.sh; ops/regression/suites/contract-check.yaml; the contract files in contracts/loop/ and contracts/portal/ops-openapi.yaml | any edit of the checker, a case, or a contract file; a change of Python or PyYAML | the same command under each PATH |
| every rule has a case in every cell (row 4) | orders/22/c10/coverage.tsv (139 rules, 495 cells); the guard case `c7-coverage-guard` | a new or renamed rule without a table row | the suite; the guard case fails on a missing cell |
| every rule was mutated and the suite went red (row 5) | mutation scripts tmp/scripts/mut-c1.py to mut-c10.py (in the scripts archive); the rule code at 0f94175 and later | any change of rule code after the round that carried the proof (the 217 carried proofs rest on identical code, c6/carried-proof.txt) | rerun the round's script; "all caught: yes" |
| reviewer's own planted faults refused (row 6) | qa10/qa-mutations.tsv; same checker | checker change | not rerunnable from the evidence (arguments not quoted) |
| hostile inputs agree across interpreters (row 7) | adv-c4.py, adv-c5.sh, adv-c6.sh, adv-c8.sh, adv-c9.sh; both interpreters | checker change; a new interpreter | not rerunnable from the evidence; c10 did not rerun them |
| real contract lints clean (row 8) | the files named above; `scripts/contract-check.py --lint` | any contract edit | `./scripts/contract-check.py --lint` gives rc 0, 0 findings, 25 `: open ` lines |
| gate PASS at final commit (row 9) | scripts/verify.sh; tree at 3f7d265 (merged tree 8286a35 was not read) | any later commit | `scripts/verify.sh` and read `tmp/verify/latest.json` |

## The environment it was shown in
| tool | version recorded in the evidence, with the evidence file | the host today |
|---|---|---|
| rustc, cargo | not recorded | rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 |
| clippy | 0.1.99 (58cf8f9c35 2026-10-13): orders/22/c5/gate-old/steps/02-clippy.json | 0.1.99 |
| Python | 3.13.18 (conda) and 3.10.12 (/usr/bin/python3): orders/22/facts.md (2026-12-04, at d4f1fce) | 3.13.18 conda; /usr/bin/python3 3.10.12 |
| PyYAML, jsonschema | 6.0.3 and 5.4.1; 4.26.0 and 3.2.0: orders/22/facts.md; PyYAML 6.0.3 also c4/logs/probe.out | not measured by the ARB |
| pytest | 9.2.0: orders/22/c10/gate-old/run/steps/06-regression.json | not measured by the ARB |
| node | v22.5.1: orders/22/c5/gate-old/steps/04-site-test.json | v22.5.1 |
| git, jq, bash | not recorded | git 2.34.1, jq 1.6, bash 5.1.16 |
| Docker, compose | not recorded (not needed for rows 1 to 8) | client 29.10.1, server 24.0.6; compose v5.8.1 and v2.21.0 (default plugin) |
| operating system, hardware | not recorded | Linux 6.8.0-149-generic, Ubuntu 22.04.5, 40 processors, 125 GB RAM |

## Trace
| link | where it is written |
|---|---|
| Requirement: "write the exact form of every interface one order builds and another uses; no service code" | plan/2026-12-02_tier0-loop-work-orders.md "WO-22" as amended by the architect's brief of 2026-12-04 (correction K6 split), via /mnt/tmp/md-wo/22/tmp/orders/22/order.md; owner's own words: none recorded for this order |
| Rulings | BQ-22 (a) and (b) in docs/build-questions.md; ARB-10 (QA22R9-1 is a minor outside the rule list) and ARB-11 (keep refusing boolean schemas) in docs/arb-questions.md; registry revisions 41, 44, 47, 49, 52, 55 and 56 |
| Escalations | E-05 (rounds 1 to 3, same tool) and E-08 (rounds 3 to 6, mutation promise unbounded) in the Escalations table of docs/build-questions.md |
| Order and branch | order 22; `wo/22`, base d4f1fce, tip 3f7d265edfe78631da5b5105ecaf8900aee2ba71 |
| Commits | QA rounds at 648e185, a330024, b424d3f, c963625, 323ad69, 0f94175, a2f3467, 4a3cf68, 3f7d265; merge 8286a35 on integration |
| Tests | scripts/tests/contract-check.sh (974 cases), case `c7-coverage-guard`, suite ops/regression/suites/contract-check.yaml |
| RG rows | none added by this order (note section "What guards it now") |

## Where each result ends
| result | covers | explicitly outside |
|---|---|---|
| rows 1 to 3 | the cases in the suite under the two named interpreters | a third interpreter or YAML library; registry revision 49 bounds the promise to the listed rules |
| row 4 | rules in the rule list, every cell | names of cases, rules and mutations as registry rows: the architect's choice (verdict-c11 note N-1); naming-conventions in the worktree is revision 47, the authority is 55/56 |
| row 5 | the 139 listed rules, the survivors explained | "full mutation coverage" as an open promise: withdrawn by E-08 and revision 49 |
| row 8 | the real contract files at 3f7d265 | boolean schemas: refused on purpose (ARB-11, revision 35); semantic validation by openapi_spec_validator: absent on both interpreters (facts.md) |
| row 9 | the six-step gate at 3f7d265 | the merge gate at 8286a35: not read for the existing note |

## How independent the check was
| result | check | round |
|---|---|---|
| rows 1, 2, 3 | confirmed by independent QA (claude-opus-5-5) | round 10 verdict-c11 PASS, all scores 10.0 |
| row 4 | confirmed by QA | rounds 7 and 8 failed on this table; round 10 PASS |
| row 5 | confirmed by QA with its own mutants | rounds 4 to 6, 9, 10 |
| row 6 | QA itself (it is QA's work) | round 10 |
| row 7 | builder runs; QA reran adversary sets in several rounds (qa/verdict-r2.json "adv.py rerun") | rounds 2 to 4; not rerun in c10 |
| rows 8, 9 | reproduced more than once | builder gate/latest.json (run 20261206T143740Z) and QA gates qa9/ and qa10/ (qa10 at 2026-12-07T02:41:03Z, 3f7d265, PASS) |

## Load sensitivity
None recorded. Every run time in the existing note says load was not recorded; the c10 pipeline ran the two interpreters in parallel with other agents on the machine.

## Depends on, and depended on by
| direction | order | why |
|---|---|---|
| rests on | 01 | the gate-step schema and verify.sh (facts.md: ops/schemas holds only gate-step.schema.json) |
| rests on | 03 and 10 | the hosting contract the checker lints already carries `commit` in Health and the setMaintenance route (facts.md) |
| not depended on | 13, 26 | facts.md states schemas and the regression layout of these were not used |
| rested on by | the later loop orders | they build the routes, commands and schemas that this checker refuses to let drift (note "What the order was") |
| rested on by | the daily build | daily runs 5 and 6 each record `974 of 974` |

## Routing lessons
Builder opus (order.md "MODEL: opus"), reviewer independent QA claude-opus-5-5 (qa/verdict.json, verdict-r2.json). About 13 builder sessions and 10 QA rounds; the last PASS came after a paperwork fix.
| round | cause | cited by |
|---|---|---|
| 1 to 3 | specification: the order let YAML read types by version-dependent rules and listed no allow-lists | E-05 (registry revisions 41, 44) |
| 3 to 6 | specification: "full mutation coverage" was open-ended | E-08 (revision 49) |
| 7, 8 | not classified by any ruling read; the guard for a missing coverage cell was added | existing note; revision 52 history file |
| 9 | not classified; ARB-10 calls it a minor outside the rule list | ARB-10 |
| 10 | one paperwork line (names.md), builder | qa10/verdict.json QA22R10-1 |
Effort table covers round 10 only: 4 QA agents, 171 agent-minutes (agent-effort note).

## Handling class of the evidence
22-evidence (16,366 files) and 22-scratch-logs (109,931 files) hold test output and copies of scratch loop homes. By file names only: no .env, key, pem, cookie or docker-config name was found; 11,889 file names in the scratch logs and 49 in the evidence contain a broad word such as "token" or "secret"; the same kind of name in the daily archive (for example `sec-table-token-bad.out`) is a case of the checker's own security table, so these are most likely case names, not tokens, but they were not opened to confirm. No customer file name was found. An agent may quote verdict lines, counts, commit hashes and file names; it should not copy whole scratch-home folders and should not open any file whose name looks like a credential. No file was opened for this check.

## When to check again
| result | last shown | trigger for a new check |
|---|---|---|
| rows 1 to 8 | 2026-12-06 (c10 pipeline, 3f7d265); QA round 10 PASS on the same commit | any commit touching scripts/contract-check.py, scripts/tests/contract-check.sh or a contract under contracts/; a Python or PyYAML upgrade |
| row 9 | 2026-12-06T14:37:40Z (builder), 2026-12-07T02:41:03Z (QA10 gate), 3f7d265 | any new commit; the merge commit 8286a35 has no read verdict |

## Goal relationship
This order makes the loop's interfaces machine-checked, so later orders cannot silently disagree. It supports the aim of a verified loop for the hosted service but proves only the checker, not the loop built on it.
