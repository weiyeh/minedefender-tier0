---
type: Finding Log
title: "Order 03 (release identity): what each result depends on, the tools it was shown with, and the chain from requirement to test"
description: "Companion to the order 03 note. It records what each result rests on and what voids it, the few tool versions the evidence holds, the trace through BQ-12 and registry revisions 14 and 18, and where each result ends."
tags: [tier-0, md-wo, proof, order-03, release-identity, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:38:03Z }
sources:
  - id: extends
    resource: kb/2026-12-08_001822_md-wo-03-what-it-proved.md
    title: "Extends: the order 03 note; nothing in it is repeated or changed here"
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/03-evidence.tar.gz
    title: "Read: orders/03/facts.md, gate/verdict.json, qa/gate-r2/steps/*.json, qa/verdict*.json (key names)"
  - id: scripts
    resource: /opt/git/minedefender-tier0/archive/md-wo/03-scripts-handovers.tar.gz
    title: "Listed by name only"
  - id: order
    resource: /mnt/tmp/md-wo/03/tmp/orders/03/order.md
    title: "Order text and amendments (BQ-12, round 1 amendments F1 to F4, A1, A2)"
  - id: rules
    resource: /mnt/tmp/minedefender-tier0/docs/build-questions.md
    title: "BQ-12 row"
  - id: effort
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_004500_md-wo-agent-effort-per-order-from-session-records.md
    title: "Records for 2026-12-04 were not found; order 03 is absent from the table"
---

# Order 03 (release identity): validity, environment and trace

Not a formal proof. Codegraph hangs on this host and no graphify graph exists, so this note used ls, grep, tar and reading (the documented fallback).

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| same content id for two builds (row 1) | docker/Dockerfile (ARG GIT_SHA, final stages); the content-id step that hashes the binary and static files; tmp/scripts/build-chain.sh; Docker layer cache state | a change of the Dockerfile, of any file hashed into an image, or of the toolchain | `scripts/tests/release-identity.sh` (58 cases, needs the 24 built images) |
| one portal line changes only the portal id (row 2) | same; crates/md-portal static files | same | same suite |
| QA's own rebuild agrees (row 3) | md-inference-sim source at the QA round 1 and 2 commits; the three GIT_SHA values | any change of crates/md-inference-sim or its image | rebuild by `git archive` with three GIT_SHA values, compare /etc/md/content-id (build commands not recorded) |
| `/healthz` commit rule (row 4) | crates/md-core `commit_from` / `build_commit`; crates/md-core/tests/build_commit.rs; crates/md-mailbox/tests/healthz_commit.rs; the exact-body tests in crates/md-mailbox/tests/api.rs and crates/md-layer1/src/tests.rs | an edit of `commit_from` (7 to 64 lower-case hex, no trimming) | `cargo test -p md-core --test build_commit` (8 passed); `cargo test -p md-mailbox --test healthz_commit` (1 passed) |
| footer shows 12 characters to administrators only (row 5) | crates/md-portal footer code; tests `the_build_note_is_twelve_characters_for_an_administrator_only`, `the_footer_shows_the_build_to_an_administrator_and_to_nobody_else` | a footer or role change | `cargo test -p md-portal the_footer_shows_the_build_to_an_administrator_and_to_nobody_else` |
| health contracts name `commit` (row 6) | contracts/I19/openapi.yaml, contracts/I4, the payments and hosting openapi files (Health schemas); tmp/scripts/check-health-contracts.py | an edit of any Health schema | `python3 tmp/scripts/check-health-contracts.py` gives `20 ok` |
| content-id.sh reads one file and runs nothing (row 7) | scripts/content-id.sh (`docker create`, `docker cp ... -`, `docker rm`); the suite's hostile cases | a change of the script; a Docker that changes `docker cp` tar output | release-identity.sh cases `content-id.sh: dir\|dir2\|nul\|nulmid\|nl3`; QA's 25 images are not reproducible (build commands not recorded) |
| suite passes and cleans up (row 8) | scripts/tests/release-identity.sh, EXPECTED_CASES=58 | a new case without the count update | the suite; exit 3 if images are missing |
| gate PASS at final commit (row 9) | scripts/verify.sh, five steps | any later commit | `scripts/verify.sh`; read tmp/verify/latest.json |

## The environment it was shown in
| tool | version recorded in the evidence, with the evidence file | the host today |
|---|---|---|
| rustc, cargo | not recorded | 1.99.1 and 1.99.1 |
| clippy | 0.1.99 (58cf8f9c35 2026-10-13): orders/03/qa/gate-r2/steps/02-clippy.json | 0.1.99 |
| node | v22.5.1: orders/03/qa/gate-r2/steps/04-site-test.json | v22.5.1 |
| Python, PyYAML | not recorded (the contract check script ran on whatever python3 was first) | 3.13.18 conda; 3.10.12 system |
| Docker, compose | not recorded: orders/03/facts.md says "Not checked (stopped before building): docker host facts" | client 29.10.1, server 24.0.6; compose v5.8.1 and v2.21.0 |
| git, jq, bash | not recorded | 2.34.1, 1.6, 5.1.16 |
| operating system, hardware, load | not recorded ("load not recorded" in the existing note) | Linux 6.8.0-149-generic, Ubuntu 22.04.5, 40 processors, 125 GB RAM |

## Trace
| link | where it is written |
|---|---|
| Requirement: every /healthz says which commit it was built from; each image holds its content id; footer shows 12 characters to administrators only | design 4.6; plan/2026-12-02_tier0-loop-work-orders.md "WO-03"; tmp/orders/03/order.md; owner's own words: none recorded for this order |
| Rulings | BQ-12 (add the single key `commit` to two exact-body health tests, nothing else); registry revisions 14 and 18 (section 20 wins); build plan correction K4 (no md.content label); round 1 amendments F1 to F4, A1, A2 in order.md |
| Escalations | none for order 03 in the Escalations table |
| Order and branch | order 03; `wo/03`, base 10797d9, tip 508209d8ec518e5450f45366036845e45ef46042 |
| Commits | 6c57c4b (QA round 1), 38f20a5 (round 2), 508209d (round 3); merge 419bcbd |
| Tests | the tests named in the "Valid while" table; `scripts/tests/release-identity.sh` (58 cases) |
| RG rows | none added |

## Where each result ends
| result | covers | explicitly outside |
|---|---|---|
| row 1 | determinism of the content id for 8 images, builds a and c | compiler determinism from b and later rebuilds: Docker cache hits (existing note) |
| row 4 | the strict 7 to 64 lower-case hex rule at the services listed in facts.md | who may read `/healthz`: the commit is visible to anyone who can reach it; left to the architect (QA open question) |
| row 7 | the 25 hostile images QA built and the suite's cases | tools missing on the host: with od, head or awk absent the script exits 1 instead of 3 (QA03-3-F1, not fixed) |
| row 8 | the suite when the images exist | the daily build: release-identity.sh exits 3 there because the images are missing (daily runs 5 and 6), so it is not exercised daily |
| row 9 | the five-step gate at 508209d | the merge gate at 419bcbd: not read |

## How independent the check was
| result | check | round |
|---|---|---|
| row 3 | confirmed by independent QA (own rebuilds) | rounds 1 and 2 |
| row 7 | confirmed by QA (25 images made by `docker import`) | round 3 PASS (reviewer claude-opus-5-5) |
| row 9 | reproduced: builder run 20261204T181848Z and QA's own run 20261204T182136Z | round 3 |
| rows 1, 2, 4, 5, 6, 8 | builder; QA judged them through its verdicts but no separate rerun is recorded | rounds 1 to 3 |

## Load sensitivity
None recorded. The existing note says load was not recorded for any run of this order; the builds b and later were Docker-cache hits (a timing, not a load, effect).

## Depends on, and depended on by
| direction | order | why |
|---|---|---|
| rests on | not stated | the evidence read names no other order; 10797d9 is only the base the branch was cut from |
| rested on by | 22 | the hosting contract the checker lints carries `commit` in Health (order 22 facts.md) |
| rested on by | the daily build | `/healthz` commit is how the stack's running commit is read (the daily-run5 note reads "healthz commit ac90511") |

## Routing lessons
Builder model: no MODEL line found in the order text read; reviewer independent QA claude-opus-5-5 (verdict-r3.json). 3 builder sessions, 3 QA rounds (2 failed). No escalation was raised.
| round | cause | cited by |
|---|---|---|
| 1 | mixed. Specification: three OpenAPI health contracts were not in FILES and the order named `${MD_TAG:-dev}` where the registry had removed it (amendments F1, F3 "Deviation from the order text, on purpose"). Builder: trimming `commit_from`, content-id.sh ran the image | order.md amendments of round 1; qa/verdict.json |
| 2 | builder: content-id.sh accepted directories and NUL files, suite leaked images, no case-count check | qa/verdict-r2.json (QA03-2-F1 to F3) |
Agent effort: not in the effort table (records of 2026-12-04 not found). Builder reports give about 72 tool calls in all.

## Handling class of the evidence
03-evidence (195 files) holds gate verdicts, red logs and QA verdicts, including lists of image names (`minedefender/md-qa3-test:wo-03-...`) that were removed. By file names only: nothing named .env, key, pem, cookie or customer was found; 11 names matched a broad word list (token, secret, customer and similar) and were not opened; the narrow list (.env, pem, key, cookie, credential, customer folders) matched none. Images made by QA are named in verdicts but not stored. An agent may quote verdict lines, hashes (content ids are public build hashes) and file names.

## When to check again
| result | last shown | trigger for a new check |
|---|---|---|
| rows 1 to 9 | 2026-12-04 (508209d; gate 18:18:48Z; QA run 18:21:36Z) | any change of docker/Dockerfile, scripts/content-id.sh, the md-core commit code, a Health schema or the portal footer; a Docker or compiler upgrade |
| row 1 compiler determinism | 2026-12-04, builds a against c only | a build without cache on the current toolchain (rustc 1.99.1 today; the build-time version is not recorded) |

## Goal relationship
The order lets anyone say which commit a running service came from and prove an image holds the content it claims. It supports the verified loop by making every later release identifiable, but the daily build does not yet run its image suite.
