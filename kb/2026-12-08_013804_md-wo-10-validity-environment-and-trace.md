---
type: Finding Log
title: "Order 10 (hosting maintenance and in-progress): what each result depends on, the tools it was shown with, and the chain from requirement to test"
description: "Companion to the order 10 note. It records what each result rests on and what voids it, the few tool versions in the evidence, the trace through BQ-14 and registry revision 21, and where each result ends."
tags: [tier-0, md-wo, proof, order-10, hosting, maintenance, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:38:04Z }
sources:
  - id: extends
    resource: kb/2026-12-08_001823_md-wo-10-what-it-proved.md
    title: "Extends: the order 10 note; nothing in it is repeated or changed here"
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/10-evidence.tar.gz
    title: "Read: orders/10/facts.md, gate/verdict.json, qa/gate-r2/steps/*.json, qa/verdict-r2.json (key names)"
  - id: scripts
    resource: /opt/git/minedefender-tier0/archive/md-wo/10-scripts-handovers.tar.gz
    title: "Listed by name only"
  - id: order
    resource: /mnt/tmp/md-wo/10/tmp/orders/10/order.md
    title: "Order text: MODEL opus, BQ-14 amendment"
  - id: rules
    resource: /mnt/tmp/minedefender-tier0/docs/build-questions.md
    title: "BQ-14 row"
  - id: effort
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_004500_md-wo-agent-effort-per-order-from-session-records.md
    title: "Records for 2026-12-04 were not found; order 10 is absent from the table"
---

# Order 10 (hosting maintenance and in-progress): validity, environment and trace

Not a formal proof. Codegraph hangs on this host and no graphify graph exists, so this note used ls, grep, tar and reading (the documented fallback).

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| new behaviour absent before the code (row 1) | commit 365bb7a (tests first); the 16 tests in crates/md-hosting/src/tests.rs and features/hosting/hosting_maintenance.feature | not voidable: it is a record of the red state | `cargo test -p md-hosting --lib -- wo10` at 365bb7a fails 16 |
| `in_progress` counts work in flight (row 2) | crates/md-hosting/src/service.rs; the semaphore-gated test wrapper in tests.rs | change of the counter or of `ensure_site` | `cargo test -p md-hosting --lib -- wo10` gives `17 passed; 0 failed` |
| maintenance on gives 503 and creates nothing (row 3) | service.rs, http.rs; features/hosting/hosting_maintenance.feature; crates/md-acceptance/tests/steps/hosting_maintenance.rs and steps/mod.rs | change of the 503 path or of the contract | `cargo test -p md-acceptance --test acceptance` (exact line not recorded): 5 scenarios, 36 steps |
| flag survives restart; unrecognised value means maintenance (row 4) | store.rs (new `settings` table and its migration list); tests `startup_with_an_unrecognised_value_*` | change of the stored-flag read | `cargo test -p md-hosting --lib -- wo10` |
| extra field in the body gives 400 (row 5) | http.rs (closed body); contracts/hosting/openapi.yaml | change of the body type; note the open QA10-R2-1 (a JSON array is accepted) | same unit command |
| count before flag (row 6) | `start_new_work_with` in service.rs; tests `new_work_is_counted_before_the_flag_is_read_and_accepted_when_off` and `..._refused_when_on`; tmp/scripts/c1-mutate-m4.sh | reordering inside the helper (the tests pin the helper, not production wiring, QA10-R2-2) | `tmp/scripts/c1-mutate-m4.sh <log>` gives `15 passed; 2 failed` |
| QA's own mutations caught (row 7) | qa/mutate.log, qa/mutate-r2.log | any code change | per-mutant counts were not read for the existing note; rerun not possible from the evidence |
| stuck row counted; openapi route needs the token (row 8) | the scenarios above; crates/md-hosting/src/http.rs route table | change of startup count or of the bearer check | the acceptance run |
| existing tests pass, two exact-body tests gained two keys (row 9) | the two `/v1/capacity` tests; BQ-14 | a third edit of an existing test | `scripts/verify.sh --no-fail-fast` |
| gate PASS at final commit (row 10) | scripts/verify.sh at 089c9e4 | any later commit | `scripts/verify.sh --no-fail-fast`; read tmp/verify/latest.json |

## The environment it was shown in
| tool | version recorded in the evidence, with the evidence file | the host today |
|---|---|---|
| rustc, cargo | not recorded | 1.99.1 and 1.99.1 |
| clippy | 0.1.99 (58cf8f9c35 2026-10-13): orders/10/qa/gate-r2/steps/02-clippy.json | 0.1.99 |
| node | v22.5.1: orders/10/qa/gate-r2/steps/04-site-test.json | v22.5.1 |
| Python, pytest | not recorded (no regression step in this gate: five steps) | 3.13.18 conda; 3.10.12 system |
| Docker, compose | not needed; hosting tests use a stand-in container runtime (existing note) | client 29.10.1, server 24.0.6; compose v5.8.1 and v2.21.0 |
| git, jq, bash | not recorded | 2.34.1, 1.6, 5.1.16 |
| operating system, hardware, load | not recorded; the existing note says the tests ran on a loaded machine with no figures | Linux 6.8.0-149-generic, Ubuntu 22.04.5, 40 processors, 125 GB RAM |

## Trace
| link | where it is written |
|---|---|
| Requirement: hosting counts work in progress, can pause new work, reports stuck provisions; `GET /v1/openapi.yaml` behind the bearer token | design 4.7 and 35.2; plan/2026-12-02_tier0-loop-work-orders.md "WO-10"; tmp/orders/10/order.md; owner's own words: none recorded for this order |
| Rulings | BQ-14 (a test that compares the whole `/v1/capacity` reply gains exactly the approved new fields; now a standing rule); registry revision 21 section 21 |
| Escalations | none in the Escalations table |
| Order and branch | order 10; `wo/10`, base 9b56b62441be66363ffe792641452912aeb92ac1, tip 089c9e408f3e063b0333a08e512c3f5c92936681 |
| Commits | 365bb7a (tests first), e0e36bf (gate FAIL, gate-fail-1), 03e1234 (QA round 1), 59bac4b (c1 red state), 089c9e4; merge f54afdb |
| Tests | 17 `wo10` unit tests in crates/md-hosting/src/tests.rs; 5 scenarios in features/hosting/hosting_maintenance.feature; M4 tests |
| RG rows | none added |

## Where each result ends
| result | covers | explicitly outside |
|---|---|---|
| rows 2, 3 | the stand-in container runtime and a semaphore gate | a real Docker container; a scenario that fails before "service is stopped" leaves its standalone hosting service until the process ends (report.md) |
| row 5 | objects with extra fields | the JSON array `["on"]`: still accepted (QA10-R2-1, not scored a failure) |
| row 6 | order inside `start_new_work_with` | production wiring (QA10-R2-2) |
| row 8 | the stuck count at startup | recomputing it later: by design a startup snapshot |
| row 7 | QA's mutations as logged | counts per mutant: not read |

## How independent the check was
| result | check | round |
|---|---|---|
| rows 2 to 5, 8, 9 | confirmed by independent QA (claude-opus-5-5 built none of it) | round 2 PASS (qa/verdict-r2.json), after round 1 found QA10-1 to QA10-4 |
| row 6 | confirmed by QA | round 2; builder's mutation M4 plus QA's mutate-r2.sh |
| row 7 | QA itself | rounds 1 and 2 |
| row 10 | reproduced: builder gate (20261204T190104Z) and QA's gate-r2 run | round 2 |
| row 1 | builder only (a record of the red state) | none |

## Load sensitivity
None recorded. Tests use a semaphore gate "no timing races" (existing note), so the unit and scenario rows are designed not to depend on load; the evidence has no load figure to confirm it.

## Depends on, and depended on by
| direction | order | why |
|---|---|---|
| rests on | 02 | facts.md: "WO-02 additions present" (`Config::validate`, `docker_runtime(cfg)`, `create_body_for`, `proxy_bind_ip`), untouched by this order |
| rested on by | 22 | the hosting contract the checker lints carries the setMaintenance route (order 22 facts.md) |
| possibly rested on by | the loop's maintenance command | order 22 lists a schema `md-deploy-maintenance`; whether it calls this route is not stated in the evidence read |

## Routing lessons
Builder opus (order.md "MODEL: opus; concurrency"), reviewer claude-opus-5-5 (verdict-r2.json). 2 builder sessions, 2 QA rounds, 1 failed. No escalation.
| round | cause | cited by |
|---|---|---|
| gate before QA | specification: two existing tests asserted the whole capacity object; the order's "existing routes unchanged" had to be amended | BQ-14 (architect), gate-fail-1 at e0e36bf |
| 1 | builder: QA10-1 (closed body not enforced), QA10-3 (unknown flag meant off), QA10-4 (order untested). QA10-2 (contract text said 409 "exactly when") touches the contract the builder had to update | qa/verdict.json (all four minor, scores 9.6 to 9.8) |
Agent effort: not in the effort table (records of 2026-12-04 not found); builder reports give about 79 tool calls.

## Handling class of the evidence
10-evidence (124 files) holds gate verdicts, unit and acceptance logs and QA logs. By file names only: no .env, key, pem, cookie or customer name matched the narrow list; 6 names matched a broad word list and were not opened. The hosting tests use a stand-in runtime, so no customer container is involved. An agent may quote verdict lines, test names, counts and hashes.

## When to check again
| result | last shown | trigger for a new check |
|---|---|---|
| rows 2 to 9 | 2026-12-04 (089c9e4; gate 19:01:04Z; QA round 2) | any change in crates/md-hosting, contracts/hosting, the maintenance feature, or the settings migration; a merge that reorders `start_new_work_with` |
| row 10 | 2026-12-04T19:01:04Z, 089c9e4; merge gate at f54afdb not read | any new commit |

## Goal relationship
The order lets hosting say what it is doing and be paused safely, which the loop needs before it replaces a running service. It supports the verified loop at unit and scenario level and does not prove behaviour with real containers.
