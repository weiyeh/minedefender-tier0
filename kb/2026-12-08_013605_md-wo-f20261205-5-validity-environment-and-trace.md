---
type: Finding Log
title: "f20261205-5 validity, environment and trace: what each result rests on, where it ends, how it was checked"
description: "Companion to the what-it-proved note of f20261205-5."
tags: [tier-0, md-wo, f20261205-5, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:40:00Z }
sources:
  - id: extends
    resource: kb/2026-12-08_001916_md-wo-f20261205-5-what-it-proved.md
    title: "Extends: the what-it-proved note of this order (results, recipes, times)"
  - id: evidence
    resource: archive/md-wo/f20261205-5-evidence.tar.gz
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
    resource: kb/md-wo-results-register/f20261205-5.tsv
    title: "The machine-readable register written with this note"
  - id: spec
    resource: tmp/orders/f20261205-5/spec-arb.md
    title: "The ARB's SPEC and amendment 1"
---
# f20261205-5 validity, environment and trace: what each result rests on, where it ends, how it was checked

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| Hosting refuses 6 pairs, starts 5 | crates/md-hosting Config::validate / check_address_pair; features/hosting/customer_lifecycle.feature | a new bind class or shown-address form | `tmp/orders/f20261205-5/runs/focused.sh green` (archive) |
| One rule, generated table | tests::proxy_address_pair_table_every_cell_gives_its_result_and_message | a new setting that feeds the pair | `cargo test -p md-hosting --locked -- --exact tests::proxy_address_pair_table_every_cell_gives_its_result_and_message` |
| Mutation noticed | tmp/scripts/qa-mutate-address-pair.sh; crates/md-hosting/src/config.rs | a rewrite of check_address_pair | `tmp/scripts/qa-mutate-address-pair.sh <outdir>` (clean tree) |
| Binary stops, names both settings | test an_unworkable_address_pair_stops_the_binary_and_names_both_variables | a change to startup or MD_PROXY_BIND_IP, MD_PUBLIC_HOST | `cargo test -p md-hosting --locked --test startup` |
| Compose binds loopback; LAN file refuses unset MD_LAN_HOST | docker-compose.yml, docker-compose.local.yml, docker-compose.lan.yml, scripts/dc.sh (Compose 2.24 or later for !override) | a change to any compose file | `scripts/dc.sh config` and `scripts/dc.sh -f docker-compose.lan.yml config` |
| RG-051 red and green | tests/regression/test_hosting.py (offline row); gate regression step | a new RG row or a change to the floor count | `scripts/verify.sh` ends PASS |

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
| Docker and compose | not recorded; the compose rows use scripts/dc.sh `config` only (existing note: Compose 2.24 or later is needed, the default is 2.21) | Docker client 29.10.1, server 24.0.6; compose v5.8.1 (plugin path) and v2.21.0 (default plugin) |

## Trace
| link | what | where written |
|---|---|---|
| owner's words | "I cannot actually set my proxy to localhost 20000 using my mobile phone browser.  It has to be exposed on the actual server." Asked where to publish: "Every interface". About the existing container: "Leave it, new sign-up." | tmp/daily/20261205/feedback.md, F20261205-5 |
| rulings, BQ, ARB | BQ-18 (SPEC not written; owner chose (a), hosting refuses a pair that cannot work); ARB-05; ARB-16 (the ruling in DECISIONS_LOG.md is the owner's hand entry before main); night rows on RG numbering, squash and amendment 1 | docs/build-questions.md rows 38, 55, 86 to 88, 91 to 102; docs/arb-questions.md lines 25, 37 |
| spec | SPEC and amendment 1 | tmp/orders/f20261205-5/spec-arb.md |
| order and branch | f20261205-5, branch wo/f20261205-5, base eb6ad1e, tip 3f6f12c; backup branch at 5ecb1b4; merge ac90511 | existing note |
| commits | c68a6b5 tests, 0c1aac3 code, 170c976 register, squashed into 3f6f12c (BQ row 102) | existing note |
| tests | 12 scenarios (12 passed), table test, startup tests; gate PASS; QA's run 20261207T032018Z | runs/green.log; qa/gate.verdict |
| RG rows | RG-051 (provisional RG-060, renumbered by the ARB, contiguous in merge order) | docs/regression-register.md line 100 |

## Where each result ends
| result | covers | explicitly outside, with source |
|---|---|---|
| Pairs refused or started | the bind and shown-address pairs of SPEC section 1 | a phone actually reaching a proxy: no phone test in the evidence; the stack test was NOT RUN (ARB deferred to the executor) |
| Compose | `config` output only; 20 ports on 127.0.0.1 | the portal on 127.0.0.1:8000 so the guide cannot be opened from the phone (raised to the owner, not asked for); the existing container stays on 127.0.0.1:20000 by the owner's answer |
| RG-051 | the offline row | the stack row is unregistered because the gate deselects stack tests (BQ row 94, ruling row 97); the DECISIONS_LOG entry is the owner's (ARB-16) |

## How independent the check was
| result | check | round |
|---|---|---|
| Pairs refused or started | qa: QA read the run logs and ran the compose checks | QA round 1 |
| Table rule | qa | QA round 1 |
| Mutation | reproduced: builder log and QA's M1 to M5 script | QA round 1 |
| Binary stops | qa | QA round 1 |
| Compose | reproduced: runs/compose-config.txt and qa/compose-config.txt | QA round 1 |
| RG-051 | reproduced: builder gate (232 s) and QA gate 20261207T032018Z (regression step 169 s) | QA round 1 |

## Load sensitivity
None recorded for the results. One failed gate run is recorded without a pytest version (`.venv/bin/python` missing), a setup state, not load.

## Depends on, and depended on by
- Rests on: ARB-05 and ARB-16, integration eb6ad1e (the f20261205-3 era).
- Depended on by: f20261205-4 (renumbered its RG rows up because RG-051 was taken here), arb-g (stack-test registration lane), the daily build (the proxy override on every `up`, BQ row 88), scripts/run-native.sh (needed MD_PROXY_BIND_IP=127.0.0.1, BQ row 95).

## Routing lessons
- Builder: opus (BQ-18, "the opus list of plan 14.2"; ARB row 55 "Order f20261205-5, opus"). QA: opus (verdict says opus (claude-opus-5-5)).
- Rounds: 1 QA round, PASS 9.8. Before it, gate runs gate-c1-FAIL (a gap the ARB amended: specification) and gate-c2-FAIL (the register floor-history rule after RG-060 to RG-051 renumbering: ruling, specification). Failed QA rounds: specification 0, builder 0.

## Handling class of the evidence
By file names alone: no secret-like or customer-like name appears in the evidence archive (checked for token, secret, .env, key, cookie, dockercfg, customer, pem, passw). The scripts archive holds loop-skeleton/src/scripts/gen-secrets.sh, a script name only; it was not opened and must not be run to see what it does. Customer-like: the stack test names a customer_ref pattern regression-lan-<MD_LAN_HOST with dots as hyphens>; nothing of a real customer is in the archive, and no md-customer-* container may be deleted. The address 192.168.100.14 in the evidence is a local network address. An agent may quote verdicts, command lines and logs. Standing rule (feedback F20261205-6, the owner: "just make sure you don't copy source code or any artifacts off this server"): quote and copy only within this server.

## When to check again
- Last shown 2026-12-07 at 3f6f12c (gate 03:15 to 03:19Z; QA run 20261207T032018Z); merged ac90511.
- Check again when: Config::validate, MD_PROXY_BIND_IP, MD_PUBLIC_HOST, MD_LAN_HOST or any compose file changes, or after the first real run of the stack test and the first phone test.

## Goal relationship
It serves point 1: the owner's mother must be able to point a phone at the proxy; and point 4: the base compose file stays on loopback and exposure to the local network is an explicit file. Nothing else is claimed.
