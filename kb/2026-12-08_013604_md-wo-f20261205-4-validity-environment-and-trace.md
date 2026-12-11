---
type: Finding Log
title: "f20261205-4 validity, environment and trace: what each result rests on, where it ends, how it was checked"
description: "Companion to the what-it-proved note of f20261205-4: dependencies, tool versions, trace to SPEC 2.4, independence across three QA rounds, routing."
tags: [tier-0, md-wo, f20261205-4, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:40:00Z }
sources:
  - id: extends
    resource: kb/2026-12-08_001827_md-wo-f20261205-4-what-it-proved.md
    title: "Extends: the what-it-proved note of this order (results, recipes, times)"
  - id: evidence
    resource: archive/md-wo/f20261205-4-evidence.tar.gz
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
    resource: kb/md-wo-results-register/f20261205-4.tsv
    title: "The machine-readable register written with this note"
  - id: spec
    resource: tmp/orders/f20261205-4/spec-arb.md
    title: "The ARB's c3 SPEC, section 2.4"
  - id: scripts
    resource: archive/md-wo/f20261205-4-scripts.tar.gz
    title: "Listed by name only"
---
# f20261205-4 validity, environment and trace: what each result rests on, where it ends, how it was checked

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| Landing table | crates/md-portal/src (landing module, tests f4_); state-table.md | a new customer state or entry page | `cargo test -p md-portal f4_` |
| RG-054, RG-055 | tests/regression/test_portal.py; crates/md-portal views | change to onboarding or the device-guide rule | `scripts/pytest.sh -m "not stack" -k rg_05` |
| RG-056 headings | crates/md-portal/src/views.rs | a new heading with a step number | `scripts/pytest.sh -k rg_056` |
| Redirect only in landing | crates/md-portal/clippy.toml (disallowed-methods), landing.rs, gate clippy `-D warnings` | any edit to clippy.toml, landing.rs or Cargo.toml lints (2.4: review items) | `cargo clippy -p md-portal --all-targets --locked -- -D warnings` |
| Compiler refuses disguises | clippy.toml; spike clone at ed1681f | a clippy version change (0.1.99 recorded) | `sh tmp/scripts/c3_clippy_spike.sh` (scripts archive) |
| Hand-made 3xx tripwire | test c3_no_hand_made_redirect_outside_landing | a new way to write a status plus Location | `cargo test -p md-portal c3_` |
| QA round 3 plants | qa3/plants.tsv; qa3_f4_plants.py | closing E1 to E3, N1 (arb-h) | `python3 tmp/scripts/qa3_f4_plants.py` |
| Gate at 9685c8e | scripts/verify.sh; floor 55 regression tests | a new RG row without the floor count | `scripts/verify.sh` ends PASS |
| Stable under load | c2/load5.txt at ed1681f | test count above 198 or slower hosts | `sh tmp/scripts/load5.sh` |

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
| owner's words | F20261205-4 (leaving set-up, signing in again lands on the device guide): the owner's words are NOT in feedback.md; the requirement is register row RG-052 and the builder's walkthrough of 2026-12-05 | existing note; docs/regression-register.md line 101 |
| rulings, BQ, ARB | ARB-01 (guard promise ends; compiler chosen by the owner), ARB-02 (headings), ARB-03 (S2 withdrawn); BQ-16, BQ-17, BQ-21 (QA round 2 failed, same cause as E-03, E-07, E-08); night rows for class D 1 to 3 and QA round 3 findings E1 to E3, N1 | docs/arb-questions.md lines 21 to 23; docs/build-questions.md lines 25, 37, 41, 89, 90, 99, 107 |
| spec | c3 SPEC: 2.4 Where the promise ends (inside: any axum Redirect, tokens of 2.3, fixed setup-step paths; outside: header built at run time, macro hiding an attribute, unsafe code, edits to clippy.toml, landing.rs or the gate) | tmp/orders/f20261205-4/spec-arb.md lines 84 to 92 |
| order and branch | f20261205-4, branch wo/f20261205-4, base afb1786, QA'd 9685c8e, tip ff24ef3, merge 0a1f7a1 | existing note |
| commits | 1c5cfd2 (landing table), bbe095c (QA1), ed1681f (QA2), 9685c8e (QA3 PASS), cd105e1 (renumbered rows) | existing note |
| tests | 195 then 200 md-portal passed; 55 regression tests; gate 20261207T032643Z; merge gate 20261207T041640Z PASS | c3/gate; BQ row 126 |
| RG rows | RG-052 to RG-056. Numbers moved: BQ row 99 gave f4 RG-051..054 then c3 RG-055..059; BQ row 103 renumbered up when f20261205-5 took RG-051. The note's row title "RG-051 to RG-056" uses mixed numbering | docs/build-questions.md rows 99, 103; register lines 101 to 105 |

## Where each result ends
| result | covers | explicitly outside, with source |
|---|---|---|
| Landing table | 60 of 60 state and entry cells | twenty simultaneous POST /activate: NOT closed (BQ-17b follow-up, ARB-04) |
| Redirect rule and spike | every axum Redirect form the compiler resolves | SPEC 2.4: header built at run time, hiding macro, unsafe, edits to clippy.toml or landing.rs; amendments: E1 to E3 and N1 go to arb-h (night row of 04:05); F2 escaped literal stays a stated limit |
| QA plants | 19 plants | 5 gaps: Q7, Q8, Q9, Q10, M2b (qa3/plants.tsv); four are closed only by arb-h, not merged |
| Gate | six steps at 9685c8e | the landing module's tests cannot map to an RG row (gate-verdict.sh counts tests:: names only) |

## How independent the check was
| result | check | round |
|---|---|---|
| Landing table | qa: QA rounds 1 to 3 re-ran it | QA rounds 1 to 3 |
| RG-054, RG-055 | qa: merge step red and green | QA round 1 and merge step |
| RG-056 | qa | QA round 2 and merge step |
| Redirect only in landing | qa: round 3 PASS with 19 plants | QA round 3 |
| Spike | builder only | none |
| Tripwire | qa: Q6 and Q6b by QA | QA round 3 |
| QA plants | qa | QA round 3 |
| Gate | reproduced: builder 20261207T032643Z and QA 20261207T033327Z | QA round 3 |
| Load | builder only, at ed1681f not the final commit | none |

## Load sensitivity
Shown under load: five runs under 16 busy loops at ed1681f (c2), 198 passed each, 15.5 to 16.3 s (c2/load5.txt); this was before c3, so it is not at the final commit (200 passed). No other run has a load figure. Daily run 4 failed at session-canary.sh case K16-INT before stack-up (BQ row 126); the merge gate of this order passed, and the ARB's daily-run ruling is in tmp/orders/arb-rulings/20261207T045500Z-daily-run4.md (not read).

## Depends on, and depended on by
- Rests on: f20261205-3 (base afb1786) and f20261205-2 (path redirects, RG-043).
- Depended on by: arb-h (its base is 0a1f7a1; it hardens this order's lint), f20261205-5 (RG numbering: this order renumbered up), arb-g (floor count after the 56 vs 55 gate failure), BQ-17b follow-up (activate rows).

## Routing lessons
- Builder: a first builder, then a second builder for c3 (BQ-21: "the builder becomes opus (it is)"). QA: opus every round (verdicts say opus and claude-opus-5-5).
- Rounds: QA 1 FAIL (B2 9.0), 2 FAIL (B2 7.0), 3 PASS. BQ-21 gives the cause as the specification: a text guard has no end unless its boundary is written down, the same root as E-03, E-07 and E-08. Failed rounds: specification 2, builder 0.
- Effort: kb/2026-12-08_004500_md-wo-agent-effort-per-order-from-session-records.md (build 50 min, QA 83 min in the session records).

## Handling class of the evidence
By file names alone: no secret-like or customer-like name appears in the evidence archive (checked for token, secret, .env, key, cookie, dockercfg, customer, pem, passw). The scripts archive holds loop-skeleton/src/scripts/gen-secrets.sh, a script name only; it was not opened and must not be run to see what it does. Customer-like: tests use stub portal and fake hosting on loopback. An agent may quote verdicts, plants and logs. Standing rule (feedback F20261205-6, the owner: "just make sure you don't copy source code or any artifacts off this server"): quote and copy only within this server.

## When to check again
- Last shown 2026-12-07 at 9685c8e (gate 20261207T032643Z; QA 20261207T033327Z); merge gate 20261207T041640Z PASS at 0a1f7a1.
- Check again when: clippy.toml, landing.rs, a Cargo.toml lint table or the clippy version changes; after arb-h merges; or when a new redirect form is planted. Re-run the plants and the gate.

## Goal relationship
It serves point 1: a customer who leaves set-up and returns finds the step they left, one next step at a time. It does not touch the other three points.
