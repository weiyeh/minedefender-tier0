---
type: Finding Log
title: "arb-h validity, environment and trace: what each result rests on, where it ends, how it was checked"
description: "Companion to the what-it-proved note of arb-h (QA round 2 PASS, ready to merge, not merged)."
tags: [tier-0, md-wo, arb-h, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:40:00Z }
sources:
  - id: extends
    resource: kb/2026-12-08_002117_md-wo-arb-h-what-it-proved.md
    title: "Extends: the what-it-proved note of this order (results, recipes, times)"
  - id: evidence
    resource: archive/md-wo/arb-h-evidence.tar.gz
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
    resource: kb/md-wo-results-register/arb-h.tsv
    title: "The machine-readable register written with this note"
  - id: rulings
    resource: tmp/orders/arb-rulings/
    title: "The ARB's rulings on arb-h"
  - id: scripts
    resource: archive/md-wo/arb-h-scripts.tar.gz
    title: "Listed by name only"
---
# arb-h validity, environment and trace: what each result rests on, where it ends, how it was checked

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| E1 closed allow list | landing.rs; test arbh_e1; f20261205-4's lint | a new allow or expect in md-portal | `cargo test -p md-portal arbh_e1` |
| E2 lint tables pinned | test c3_clippy_toml_lists_are_exactly_the_closed_lists; Cargo.toml | an edit to a Cargo.toml lint table | `cargo test -p md-portal c3_clippy_toml_lists` |
| E3 #[path] or include! | test arbh_e3 | a new module path outside the scanned tree | `cargo test -p md-portal arbh_e3` |
| N1 second closed list | landing.rs N1 test and its samples | a new data-carrying landing variant | `cargo test -p md-portal` (205 expected) |
| RG-057 red and green | tests/regression/test_portal.py; crates/md-portal tests.rs | a change to the N1 list | `scripts/pytest.sh -k rg_057` |
| Crate and workspace green | `cargo test -p md-portal`; `cargo clippy --workspace --all-targets --locked -- -D warnings` | any md-portal change | those two commands |
| Gate at tip | scripts/verify.sh; floors 205 and 56 | a merge with arb-b (RG number clash) | `scripts/verify.sh` |
| Samples cover route-changing branches | paystub::local_path; ruling 20261207T055500Z (a branch owes a sample only if it changes the path template) | a new helper that changes the route | QA's reading in qa2/handover.md |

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
| owner's words | none; the requirement is the ARB's ruling on QA round 3 of f20261205-4: E1 to E3 and N1 go to this order, F2 stays a stated limit | docs/build-questions.md row 107 |
| rulings, BQ, ARB | Q7, Q8, Q10, M2b plants amendment (row 114); N1 second closed list (row 123, 04:40); honest samples give two rows (row 125); samples ruling and the bound ("a branch owes a sample only if it can change the route"); QA X1 answered no | docs/build-questions.md rows 114, 123, 125; tmp/orders/arb-rulings/20261207T045000Z-arb-h.md, 20261207T053500Z-arb-h-samples.md, 20261207T055500Z-arb-h-branch-bound.md |
| order and branch | arb-h, branch wo/arb-h, base 0a1f7a1, tip 6c5a233; NOT merged, ready to merge | existing note |
| commits | 552bfe8 (draft), f077159 (QA1), 4101c46 (RG-057 green), 6c5a233 (QA2 PASS) | existing note |
| tests | 205 passed; clippy exit 0; gate 20261207T052210Z PASS (an earlier run 20261207T045043Z failed at the N1 draft) | evidence/gate/ |
| RG rows | RG-057 on the branch; the reverted arb-b merge also used RG-057 and RG-058 for its rows: a clash to settle at merge | existing note; BQ rows 99 to 103 on numbering |

## Where each result ends
| result | covers | explicitly outside, with source |
|---|---|---|
| E1, E2, E3 | named plants Q7, Q8, Q10 | Q9 (escaped literal) is the stated limit F2 (ruling on QA round 3) |
| N1 | each variant's route-changing branch has a sample | a host-only sample with a trailing slash gives 0/0 (ruling's stated limit); branches that change only text after "?" or spelling owe none (ruling 20261207T055500Z) |
| RG-057 and the N1 test | one regression row | the N1 landing test is under no RG row (gate-verdict.sh counts tests:: names only) |
| Gate | six steps at 6c5a233 | a merge gate on integration has not run |

## How independent the check was
| result | check | round |
|---|---|---|
| E1, E2, E3 | qa: replayed plants | QA round 2 (qa2/replay/plants.tsv, 241 s) |
| N1 | qa: plants and row removals | QA round 2 |
| RG-057 | builder only | none |
| Crate and workspace green | qa: clone runs in qa2/ | QA round 2 |
| Gate | builder only (verify-c1 verdict) | none |
| Samples cover branches | review only (QA read arm by arm) | QA round 2 |

## Load sensitivity
None recorded. The N1 plants and the gate have no load figure; the earlier failed gate run 20261207T045043Z was at the N1 draft, not a load failure.

## Depends on, and depended on by
- Rests on: f20261205-4's lint (base 0a1f7a1: landing.rs, clippy.toml, c3 tripwire tests).
- Depended on by: nothing merged. f20261205-4's open items E1 to E3 and N1 close only when this merges; arb-b and arb-h both claim RG-057 and must be ordered at merge.

## Routing lessons
- Builder: executors -09 and -10 (BQ rows 123 and 125 name them); model not recorded. QA: model not recorded in the files read; effort file lists 3 QA agents.
- Rounds: QA 1 FAIL (one major M1, two minor, escalation X1), 2 PASS. The ARB's bound (20261207T055500Z point 3) says the rule had no stated end and compares it to E-08 and the arb-b escalation: specification 1, builder 0.
- Effort: build 29 min in two sessions, QA 41 min in three agents (kb/2026-12-08_004500_md-wo-agent-effort-per-order-from-session-records.md).

## Handling class of the evidence
By file names alone: no secret-like or customer-like name appears in the evidence archive (checked for token, secret, .env, key, cookie, dockercfg, customer, pem, passw). The scripts archive holds loop-skeleton/src/scripts/gen-secrets.sh, a script name only; it was not opened and must not be run to see what it does. The reconstructed plants (patches) are source diffs, quotable. An agent may quote verdicts and logs. Standing rule (feedback F20261205-6, the owner: "just make sure you don't copy source code or any artifacts off this server"): quote and copy only within this server.

## When to check again
- Last shown 2026-12-07 at 6c5a233 (gate 20261207T052210Z PASS; QA round 2 PASS).
- It does not count on integration until wo/arb-h merges and the merge gate passes on the merge commit with RG numbers settled against arb-b. Check again when clippy.toml, landing.rs, a Cargo.toml lint table or the clippy version changes.

## Goal relationship
It serves point 1 indirectly: it keeps the guard that returns a customer to their next set-up step from being bypassed. It is not merged.
