---
type: Finding Log
title: "f20261205-3 validity, environment and trace: what each result rests on, where it ends, how it was checked"
description: "Companion to the what-it-proved note of f20261205-3."
tags: [tier-0, md-wo, f20261205-3, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:40:00Z }
sources:
  - id: extends
    resource: kb/2026-12-08_001705_md-wo-f20261205-3-what-it-proved.md
    title: "Extends: the what-it-proved note of this order (results, recipes, times)"
  - id: evidence
    resource: archive/md-wo/f20261205-3-evidence.tar.gz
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
    resource: kb/md-wo-results-register/f20261205-3.tsv
    title: "The machine-readable register written with this note"
  - id: scripts
    resource: archive/md-wo/f20261205-3-scripts.tar.gz
    title: "Listed by name only"
  - id: e10
    resource: docs/build-questions.md E-10
    title: "Escalation of three failed QA rounds"
---
# f20261205-3 validity, environment and trace: what each result rests on, where it ends, how it was checked

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| Continue twice, RG-046 | tests/regression/test_portal.py; crates/md-portal src; rg046-defect-back.diff | any change to checkout or settle code | `scripts/pytest.sh -m "not stack" -k rg_046` |
| 288-combination table | tests::pay_once_c5_generated_state_table; lists of askers and states | a new asker, state or processor answer | `cargo test -p md-portal pay_once_c5_generated_state_table` |
| Simultaneous settles | the two named pay_once_c5 tests | change to the settle function | `cargo test -p md-portal --lib -- pay_once_` |
| No processor call at sign-in; wait limit | MD_PROCESSOR_ASK_WAIT_MS (default 3000); pay_once_c6 tests | a change to that setting or to sign-in | same filter plus `checkout_creates_pending` |
| One settle function everywhere | guard test over src/*.rs but tests.rs; plant.py in the scripts archive | any new .rs file in md-portal src or a new processor query | `cargo test -p md-portal` (guard test) |
| 10 mutants | tmp/scripts/mutate_c6.py, c6_chain.sh, c6/mut-*.diff | change to the settle code | `tmp/scripts/c6_chain.sh <worktree>` (scripts archive) |
| Stable under load | c6/load.txt: 16 busy loops, 189 tests | a large rise in test count or time | step 4 of c6_chain.sh |
| Suite and gate | scripts/verify.sh, scripts/pytest.sh, register RG-046 to RG-049 | a new RG row (the gate wants one result per row) | `scripts/verify.sh` ends PASS |
| RG-049 red and green | c5_chain.sh; rg049-defect-back.diff | change to the open-payment condition | `scripts/pytest.sh -k rg_049` |

## The environment it was shown in
| tool | version recorded in the evidence, with the evidence file | the host today |
|---|---|---|
| rustc and cargo | not recorded (steps/01-build.json keeps the command `cargo build --workspace --locked`, no version) | rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 |
| clippy | clippy 0.1.99 (58cf8f9c35 2026-10-13), gate/<run>/steps/02-clippy.json (tool_version) | clippy 0.1.99 |
| pytest | pytest 9.2.0, gate/<run>/steps/06-regression.json (tool_version) | not measured by the ARB |
| Python | 3.13.18, pytest header of the regression log (a .venv inside the worktree) | 3.13.18 (conda); /usr/bin/python3 3.10.12 |
| node | v22.5.1, gate step json (node_version) | v22.5.1 |
| jq, git, bash | not recorded | jq 1.6, git 2.34.1, bash 5.1.16 |
| Linux, Ubuntu, CPUs, RAM | not recorded | Linux 6.8.0-149-generic, Ubuntu 22.04.5, 40 processors, 125 GB |
| Docker and compose | not recorded (the gate's compose step runs `docker compose config` and keeps only a hash of the output) | Docker client 29.10.1, server 24.0.6; compose v5.8.1 (plugin path) and v2.21.0 (default plugin) |

## Trace
| link | what | where written |
|---|---|---|
| owner's words | Feedback F20261205-3: "a customer cannot end up paying twice" (as the existing note quotes order.md; not in feedback.md); defect found in the builder's walkthrough of 2026-12-05 | existing note; order.md |
| rulings, BQ, ARB | BQ-15 (two existing tests assert values the ruled fix must change); escalation E-10 (one settle function with two outcomes) | docs/build-questions.md line 24 and line 144 |
| order and branch | f20261205-3, branch wo/f20261205-3, base 2f17d03, tip b4b4d3b | existing note |
| commits | 63cda3a (RG-046), 80123e7 (r1), 382c8f0 (r2), bc333be (r3), e06c9c0 (r4), b4b4d3b (r5); RG-049: 2ac939f tests, 0dd2c1b fix, 86a81f2 row; merge afb1786 | existing note; qa/verdict-r1 to r5 |
| tests | 189 passed in md-portal; 49 regression tests ran; gate 20261206T021643Z PASS | c6/load.txt; c6/pytest-not-stack.log; gate/ |
| RG rows | RG-046, RG-047, RG-048, RG-049 | docs/regression-register.md lines 95 to 98 |

## Where each result ends
| result | covers | explicitly outside, with source |
|---|---|---|
| RG-046 | two open checkouts from a double press | the stack test is not part of this folder (existing note, open) |
| Table and settle | every state and asker in the generated lists | no real processor was used; fake and simulated only |
| Guard over every file | src/*.rs but tests.rs; planted askers | QA r5 minor F5-1 (planted asker V8); outcome in qa/verdict-r5.json |
| Mutants | 10 mutants, 10 runs each | one unrelated test failed once in 10 under mutation 5: possible flake, not investigated |

## How independent the check was
| result | check | round |
|---|---|---|
| RG-046 red and green | builder only (c1) | build round 1 |
| 288 table | qa: round 5 PASS with the table in place | QA round 5 |
| Simultaneous settles | qa | QA round 5 |
| No processor call | qa | QA round 5 |
| One settle function | reproduced: builder c6 mutations 4, 9, 10 and QA r5 plant.py V1 to V8, S1 to S3 | QA round 5 |
| 10 mutants | builder only | none |
| Load | builder only | none |
| Suite and gate | qa: round 5 PASS at b4b4d3b | QA round 5 |
| RG-049 | builder only (c5) | none |

## Load sensitivity
Shown under load once: `cargo test -p md-portal` five times under 16 busy loops at b4b4d3b, 5 of 5, 189 passed, 17.0 to 17.4 s each (c6/load.txt). One test failed once in 10 runs under mutation 5 and never unmutated (pass.md): cause unknown. Run times of the other rows have no load recorded. RG-045 (register) records a suite failure under load in order 26.

## Depends on, and depended on by
- Rests on: f20261205-2 (its QA found paying twice) and integration 2f17d03.
- Depended on by: f20261205-4 (base afb1786, this merge); BQ-17b one-live-row follow-up and the E-10 settle rule that later orders may not bypass.

## Routing lessons
- Builder: six sessions c1 to c6, model not recorded in the files read. QA: independent opus (verdict r1 to r5 say opus).
- Rounds: 5 QA verdicts, 4 FAIL (8.8, 9.0, 9.0, 9.6) then PASS 9.8. E-10 (docs/build-questions.md line 144) says the first three failures came from the architect's case-by-case rulings: specification 3. Round 4's cause is not attributed in the files I read. Builder 0 stated (round 1 also named two builder tests that missed mutants, in verdict-r1).
- Effort file: see kb/2026-12-08_004500_md-wo-agent-effort-per-order-from-session-records.md.

## Handling class of the evidence
By file names alone: no secret-like or customer-like name appears in the evidence archive (checked for token, secret, .env, key, cookie, dockercfg, customer, pem, passw). The scripts archive holds loop-skeleton/src/scripts/gen-secrets.sh, a script name only; it was not opened and must not be run to see what it does. Customer-like content is limited to fake and simulated processor data in tests. An agent may quote verdicts, mutation diffs and logs. Standing rule (feedback F20261205-6, the owner: "just make sure you don't copy source code or any artifacts off this server"): quote and copy only within this server.

## When to check again
- Last shown 2026-12-06 at b4b4d3b (gate 20261206T021643Z 02:16 to 02:21Z); merged afb1786.
- Check again when: the settle function, checkout, return page, webhook or sign-in code changes, a new processor adapter is added, or a new asker is added. Re-run the generated table and the guard test.

## Goal relationship
It serves point 1: a non-technical customer cannot be charged twice by a double click or a back button. It also protects the customer's own money, which supports point 4 in plain terms.
