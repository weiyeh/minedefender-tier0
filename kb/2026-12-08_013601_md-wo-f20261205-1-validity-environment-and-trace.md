---
type: Finding Log
title: "f20261205-1 validity, environment and trace: what each result rests on, where it ends, how it was checked"
description: "Companion to the what-it-proved note of f20261205-1: dependencies, tool versions recorded, trace to the owner's words, independence, routing, handling class."
tags: [tier-0, md-wo, f20261205-1, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:40:00Z }
sources:
  - id: extends
    resource: kb/2026-12-08_001503_md-wo-f20261205-1-what-it-proved.md
    title: "Extends: the what-it-proved note of this order (results, recipes, times)"
  - id: evidence
    resource: archive/md-wo/f20261205-1-evidence.tar.gz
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
    resource: kb/md-wo-results-register/f20261205-1.tsv
    title: "The machine-readable register written with this note"
  - id: report
    resource: archive/md-wo/f20261205-1-evidence.tar.gz (orders/f20261205-1/report.md, qa/verdict-r1.json, gate/)
    title: "Read from the archive"
  - id: scripts
    resource: archive/md-wo/f20261205-1-scripts.tar.gz
    title: "Listed by name only"
---
# f20261205-1 validity, environment and trace: what each result rests on, where it ends, how it was checked

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| Red tests (11) | crates/md-portal (invites_ tests); red-run.log | a change to the invite code or tests in md-portal | `cargo test -p md-portal invites_` (0 failed expected now) |
| 139 passed | crates/md-portal; schema 7 migration | any md-portal change that drops or alters an invites_ test | `cargo test -p md-portal` |
| Admin-only, one-time, log silence (3 mutations) | crates/md-portal invite_withdraw, consume_invite, invite_create; qa-scratch-r1 mutate.py in the scripts archive | change to those three functions | the 11 `invites_` tests |
| Gate PASS | scripts/verify.sh, scripts/pytest.sh, tests/regression, six steps | a change to the gate or any gated path | `scripts/verify.sh` ends PASS |
| Offline regression (40) | scripts/pytest.sh, tests/regression, docs/regression-register.md | a new RG row or a changed regression test | `scripts/pytest.sh -m "not stack"` |
| Schema 7 upgrade | the old binary at 4acbf93 and the migration code | a new schema version above 7 | QA's run_walk_and_mutations.sh (scripts archive qa-scratch-r1/) |
| Page walk, log silence | tmp/scripts/walk_invites.py, a debug md-portal binary | a change to the admin page or signup | `tmp/scripts/walk_invites.py` (usage in tmp/scripts/README.md, scripts archive) |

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
| owner's words | "doesn't there need to be a preseeded admin account that can invite others?" and "Right now, I cannot signup because I don't have an invitation."; bar "my mother should be able to use it" (quoted by the existing note from order.md; NOT in feedback.md, which holds F20261205-5 and -6 only) | existing note, section What the order was; order.md in the evidence archive |
| rulings, BQ, ARB | none found for this order by grep in docs/build-questions.md and docs/arb-questions.md; standing rule: sign-up stays invited | CLAUDE.md; builder escalations in report.md sections 3 and 4 (archive) |
| order and branch | f20261205-1, branch wo/f20261205-1, base 4acbf93, tip 9bb290d | existing note |
| commits | c4f87ab (tests and feature), 9bb290d (clippy fix), merge 58431c5 | existing note |
| tests | 11 `invites_` tests in crates/md-portal; gate run 20261205T052302Z PASS | gate/latest.json in the archive |
| RG rows | RG-041, red at 4acbf93, fixed at 58431c5 | docs/regression-register.md line 90 |

## Where each result ends
| result | covers | explicitly outside, with source |
|---|---|---|
| Red tests | 11 tests fail without product code | the tests-only state is not reproducible (existing note, open item 1) |
| 139 passed / gate | md-portal tests; six gate steps | RG-041 passing was shown by the merge step, not here (open item 2) |
| Mutations | three named defects | further mutations not tried; QA finding F1-1 (race between check and use shows the wording "just used") left as minor, qa/verdict-r1.json |
| Schema 7 upgrade, walk | one old database; seeded codes | `/signup?invite=` pre-fill never built; CSRF-style refusal wording; nine sentences await approval (open items 3, 4, 6) |

## How independent the check was
| result | check | round |
|---|---|---|
| Red tests | qa: QA spot-checked red.json against red-run.log; not re-run | QA round 1 |
| 139 passed | reproduced: builder three runs, QA's scratch clone 139 passed | QA round 1 (cargo-test-1.log) |
| Mutations | qa: three QA mutations (builder's own log too) | QA round 1 |
| Gate | reproduced: builder run 20261205T052302Z and QA run 20261205T054845Z | QA round 1 |
| 40 regression tests | builder only | none |
| Schema 7 upgrade | qa: QA ran old then new binary | QA round 1 |
| Page walk | builder only | none |

## Load sensitivity
None recorded. No result carries a load figure; gate run times (327 s) have no load beside them. The register row RG-045 (docs/regression-register.md, QA of order 26) records a suite run failing while other test runs loaded the machine, which applies to any timing read of this table.

## Depends on, and depended on by
- Rests on: integration 4acbf93 (the schema-6 baseline QA upgraded from).
- Depended on by: no order or ruling found by grep names it as a dependency; later orders build on integration after 58431c5. The invite-only rule in CLAUDE.md is what it keeps.

## Routing lessons
- Builder: model not recorded in the files read. QA: independent opus (verdict-r1.json says "independent QA (opus)" and "opus (Claude Opus 5.5)").
- Rounds: 1 build, 1 QA, no failed round. Gate run 1 failed at clippy (builder's own code, fixed in 9bb290d); that is not a QA round.
- Failed rounds by cause: specification 0, builder 0.

## Handling class of the evidence
The evidence is internal build evidence (logs, verdicts, diffs, command lines). By file names alone: no secret-like or customer-like name appears in the evidence archive (checked for token, secret, .env, key, cookie, dockercfg, customer, pem, passw). The scripts archive holds loop-skeleton/src/scripts/gen-secrets.sh, a script name only; it was not opened and must not be run to "see what it does". portal.log is a test-portal log with fake hosting; the order shows codes never reach it. An agent may quote verdicts, hashes, counts and command lines. Standing rule (feedback F20261205-6, the owner: "just make sure you don't copy source code or any artifacts off this server"): quote and copy only within this server.

## When to check again
- Last shown 2026-12-05 at 9bb290d (gate 20261205T052302Z, QA rerun 20261205T054845Z); merged 58431c5.
- Check again when: the invites code or admin page in md-portal changes, the schema moves past 7, or the gate's regression step changes. After any of these run the `invites_` tests and `scripts/verify.sh`.

## Goal relationship
It serves point 1 (usable by the owner's mother): a person can now be invited without a fixed list in a configuration file. Sign-up stays invited, so it keeps the default closed for point 4.
