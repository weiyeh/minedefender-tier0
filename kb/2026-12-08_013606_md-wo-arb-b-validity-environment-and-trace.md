---
type: Finding Log
title: "arb-b validity, environment and trace: what each result rests on, where it ends, how it was checked"
description: "Companion to the what-it-proved note of arb-b (QA round 4 PASS, not merged)."
tags: [tier-0, md-wo, arb-b, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:40:00Z }
sources:
  - id: extends
    resource: kb/2026-12-08_002023_md-wo-arb-b-what-it-proved.md
    title: "Extends: the what-it-proved note of this order (results, recipes, times)"
  - id: evidence
    resource: archive/md-wo/arb-b-evidence.tar.gz
    title: "Gate verdict and step json (tool versions), QA verdicts, reports; read member by member"
  - id: feedback
    resource: tmp/daily/20261205/feedback.md
    title: "The owner's words of 2026-12-05 (holds F20261205-5 and -6 only)"
  - id: bq
    resource: docs/build-questions.md
    title: "BQ rows, escalations E-10 and E-11, night section of 2026-12-07 to 08"
  - id: arbq
    resource: docs/arb-questions.md
    title: "ARB-01 to ARB-05"
  - id: register
    resource: docs/regression-register.md
    title: "RG rows and their red and fixed commits"
  - id: register-tsv
    resource: kb/md-wo-results-register/arb-b.tsv
    title: "The machine-readable register written with this note"
  - id: spec
    resource: tmp/orders/arb-20261207-followups/spec-arb.md
    title: "SPEC section B"
  - id: rulings
    resource: tmp/orders/arb-rulings/
    title: "The ARB's night rulings 20261207T044150Z to T052500Z"
---
# arb-b validity, environment and trace: what each result rests on, where it ends, how it was checked

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| Flake cause, RG-052 | crates/md-hosting tests (dead_url_stays_dead_when_another_fake_box_takes_its_port); test_hosting.py | a change to the fake box or the dead-address helper | `tmp/scripts/cargo-test-loop.sh <dir> 10 -p md-hosting --locked dead_url_stays_dead -- --exact tests::dead_url_stays_dead_when_another_fake_box_takes_its_port` expect ALL_PASS |
| Hosting suite and localdefender | crates/md-hosting, crates/md-localdefender | a change to either crate | `cargo-test-loop.sh <dir> 5 -p md-hosting --locked` |
| Thief cannot take a stopped mailbox, RG-053 | crates/md-acceptance services::tests | a change to the in-test mailbox | `cargo-test-loop.sh <dir> 10 -p md-acceptance --locked --lib -- --exact services::tests::stopped_mailbox_address_stays_dead_when_a_thief_binds_its_port` |
| Three scenarios 10 times | crates/md-acceptance, features/ | a change to those scenarios | the cargo-test-loop.sh scenarios line in the existing note |
| Step 0 kernel facts | the host kernel (6.8.0-149 in step0.log) | a kernel upgrade | `.venv/bin/python -I tmp/scripts/reuseport-step0.py` |
| Gate at 2852495 | scripts/verify.sh; 53 regression tests | a merge with other branches (the merge gate at 7a19fc4 FAILED) | `scripts/verify.sh` |
| Wait inventory, no class A | closed list 2a to 2d; qa4/places.md | any new bind, listen, stop or rebind site | `qa4-bind-stop-grep.sh OUTFILE` (scripts archive) |

## The environment it was shown in
| tool | version recorded in the evidence, with the evidence file | the host today |
|---|---|---|
| rustc and cargo | not recorded (steps/01-build.json keeps the command `cargo build --workspace --locked`, no version) | rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 |
| clippy | clippy 0.1.99 (58cf8f9c35 2026-10-13), gate/<run>/steps/02-clippy.json (tool_version) | clippy 0.1.99 |
| pytest | pytest 9.2.0, gate/<run>/steps/06-regression.json (tool_version) | not measured by the ARB |
| Python | 3.13.18, pytest header of the regression log (a .venv inside the worktree) | 3.13.18 (conda); /usr/bin/python3 3.10.12 |
| node | v22.5.1, gate step json (node_version) | v22.5.1 |
| jq, git, bash | not recorded | jq 1.6, git 2.34.1, bash 5.1.16 |
| Linux, Ubuntu, CPUs, RAM | kernel 6.8.0-149 (arb-b step 0 log); the rest not recorded | Linux 6.8.0-149-generic, Ubuntu 22.04.5, 40 processors, 125 GB |
| Docker and compose | not recorded (the gate's compose step runs `docker compose config` and keeps only a hash of the output) | Docker client 29.10.1, server 24.0.6; compose v5.8.1 (plugin path) and v2.21.0 (default plugin) |

## Trace
| link | what | where written |
|---|---|---|
| owner's words | none; the requirement is ARB-09 / BQ-20 (the flaky md-hosting test), SPEC section B | tmp/orders/arb-20261207-followups/spec-arb.md section B; docs/arb-questions.md |
| rulings, BQ, ARB | QA round 1 F1 ruled inside ARB-09 (address held from first bind to scenario end); round 2 narrow address rule; class A choice for md-localdefender; E-11 (rounds 2 and 3, the ARB's specification); merge failure ruling (arb-b merges with arb-w); floor-count discovery joins arb-g | tmp/orders/arb-rulings/20261207T044150Z-arb-b.md, 20261207T051500Z-arb-b-merge.md, 20261207T052500Z-integration-red.md; docs/build-questions.md rows 109, 110, 112, 117, 118, 124, 129 and E-11 line 145 |
| order and branch | arb-b, branch wo/arb-b, base ac90511, tip 2852495; merged 7a19fc4, reverted ad6f0fb; NOT merged now | git log of integration; existing note |
| commits | 8d84aaf red, 874562a fix, 7c26a76 and 91dec45 (RG-053), d664313 (QA1), 2852495 (QA2 to QA4) | existing note |
| tests | 10 of 10 loops; 53 regression tests; gate 20261207T041610Z PASS; merge gate 20261207T045236Z FAIL (test step) | c1/gate/verdict.json; BQ row 129 |
| RG rows | RG-052 and RG-053 on the branch, renumbered RG-057 and RG-058 in the reverted merge (arb-h also says RG-057: see report) | existing note; docs/regression-register.md has neither |

## Where each result ends
| result | covers | explicitly outside, with source |
|---|---|---|
| Flake fix and RG-052/053 | dead addresses held from first bind to scenario end (ARB-09 as widened) | timed waits: handed to arb-w (E-11): 16 class B waits found by QA round 3 are outside the promise; scored on the closed list 2a to 2d |
| Gate | six steps at 2852495 | the merge gate at 7a19fc4 failed on the scenario "The local anchor is retried once the mailbox is back" (0 anchor.sent events, expected 1; known timing flake, 10 of 10 alone at 91dec45); the ARB made arb-b merge together with arb-w |
| Wait inventory | closed list 2a to 2d | whether the :62 failure pre-dated arb-b is not proven (path-check.md absent) |

## How independent the check was
| result | check | round |
|---|---|---|
| Flake cause | qa: QA ran red-8d84aaf and green loops | QA rounds 1 and 2 |
| Hosting suite | qa | QA round 1 |
| Thief test | qa | QA round 2 |
| Three scenarios | qa | QA round 2 |
| Step 0 | builder only | none |
| Gate | qa: QA reran the gate | QA round 2 |
| Wait inventory | qa: round 3 re-ran the grep and found misses; round 4 closed list PASS | QA rounds 3 and 4 |

## Load sensitivity
This is the one load-sensitive order. The flake itself is a port race between parallel tests (existing note). The merge gate failed on a timing flake that passed 10 of 10 when run alone at 91dec45 (BQ row 129); the load at that time is not recorded. Loops of 10 and 5 runs have no load figure.

## Depends on, and depended on by
- Rests on: ac90511 (the f20261205-5 merge) as base; the closed list rule of arb-w.
- Depended on by: arb-w (takes the wait inventory and merges together with arb-b), arb-g (one discovery source for test_rg_ functions), integration, which is red and frozen at ad6f0fb until this merges.

## Routing lessons
- Builder: one first builder plus c1 and c2; model not recorded in the files read. QA: claude-opus-5-5 (qa/verdict.json, qa2/verdict.json).
- Rounds: QA 1 FAIL (d664313; the address-rule scope question, ruled inside ARB-09), 2 FAIL, 3 FAIL, 4 PASS. E-11: rounds 2 and 3 failed on a completeness test the ARB wrote into the SPEC, "the ARB's specification, not the builder". Failed rounds: specification 2, builder 0; round 1 is not attributed (a scope ruling, not a stated fault).
- Effort: build 19 min, QA 7 agents in the session records.

## Handling class of the evidence
By file names alone: no secret-like or customer-like name appears in the evidence archive (checked for token, secret, .env, key, cookie, dockercfg, customer, pem, passw). The scripts archive holds loop-skeleton/src/scripts/gen-secrets.sh, a script name only; it was not opened and must not be run to see what it does. The reverted merge's gate log lives outside the seven folders under merge-arb-b; not read. An agent may quote verdicts, loop results and command lines. Standing rule (feedback F20261205-6, the owner: "just make sure you don't copy source code or any artifacts off this server"): quote and copy only within this server.

## When to check again
- Last shown 2026-12-07 at 2852495 (gate 20261207T041610Z PASS); merge gate 20261207T045236Z FAILED.
- It counts as proven on integration only after it merges together with arb-w and the merge gate PASSes on the merge commit; until then every result here is a branch result. Re-run the flake loop and the gate on the merge.

## Goal relationship
It serves no one of the four points directly: it keeps the gate trustworthy, so claims made for points 1 to 4 are not hidden behind a flaky test. It is not merged.
