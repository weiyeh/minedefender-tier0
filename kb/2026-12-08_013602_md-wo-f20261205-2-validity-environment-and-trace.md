---
type: Finding Log
title: "f20261205-2 validity, environment and trace: what each result rests on, where it ends, how it was checked"
description: "Companion to the what-it-proved note of f20261205-2."
tags: [tier-0, md-wo, f20261205-2, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:40:00Z }
sources:
  - id: extends
    resource: kb/2026-12-08_001542_md-wo-f20261205-2-what-it-proved.md
    title: "Extends: the what-it-proved note of this order (results, recipes, times)"
  - id: evidence
    resource: archive/md-wo/f20261205-2-evidence.tar.gz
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
    resource: kb/md-wo-results-register/f20261205-2.tsv
    title: "The machine-readable register written with this note"
  - id: report
    resource: archive/md-wo/f20261205-2-evidence.tar.gz (orders/f20261205-2/report.md, qa/verdict.json)
    title: "Read from the archive"
---
# f20261205-2 validity, environment and trace: what each result rests on, where it ends, how it was checked

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| Refused sign-in shown | crates/md-portal (htmx setting that swaps 4xx and 5xx pages); logs/red.log | a change to the htmx setting or the page that holds it | the 6 new md-portal lib tests; `cargo test -p md-portal --lib` |
| Redirects are paths | crates/md-portal; crates/md-acceptance/tests/steps/site.rs (expects `/pay/test/<id>`); tmp/scripts/walk_portal.py | any new Redirect that builds an absolute address | `python3 -I tmp/scripts/walk_portal.py <worktree> <out_dir>` (scripts archive); expect 0 non-path Location headers |
| Returning customer to payment | md-portal unit tests and the scenario "Cancelling a test payment" | a change to sign-in landing or payment status handling | `cargo test -p md-portal --lib` plus the acceptance scenario |
| Gate PASS, 113 scenarios | scripts/verify.sh, crates/md-acceptance | any change to the acceptance steps or the gate | `scripts/verify.sh` ends PASS |
| Tests are not decoration | qa_mutate_and_gate.sh in the scripts archive; 3 mutations | change to the tests named RG-042 to RG-044 | `bash tmp/scripts/qa_mutate_and_gate.sh <worktree>` |

## The environment it was shown in
| tool | version recorded in the evidence, with the evidence file | the host today |
|---|---|---|
| rustc and cargo | not recorded (steps/01-build.json keeps the command `cargo build --workspace --locked`, no version) | rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 |
| clippy | clippy 0.1.99 (58cf8f9c35 2026-10-13), gate/<run>/steps/02-clippy.json (tool_version) | clippy 0.1.99 |
| pytest | not recorded (no tool_version or pytest header in the evidence archive) | not measured by the ARB |
| Python | not recorded (no hit in the evidence archive) | 3.13.18 (conda); /usr/bin/python3 3.10.12 |
| node | v22.5.1, gate step json (node_version) | v22.5.1 |
| jq, git, bash | not recorded | jq 1.6, git 2.34.1, bash 5.1.16 |
| Linux, Ubuntu, CPUs, RAM | not recorded | Linux 6.8.0-149-generic, Ubuntu 22.04.5, 40 processors, 125 GB |
| Docker and compose | not recorded (the gate's compose step runs `docker compose config` and keeps only a hash of the output) | Docker client 29.10.1, server 24.0.6; compose v5.8.1 (plugin path) and v2.21.0 (default plugin) |

## Trace
| link | what | where written |
|---|---|---|
| owner's words | The owner reported on 2026-12-05 that the log-in button does nothing and asked that "Continue to payment" be a stub; bar "my mother should be able to use it". Exact words are NOT in feedback.md (it holds F20261205-5 and -6); the existing note gives them as order.md summarised | existing note, What the order was; order.md in the archive |
| rulings, BQ, ARB | no BQ or ARB row names this order (grep). The architect extended the order's files to crates/md-acceptance/tests/steps/site.rs after gate run 1 | existing note, What was tried |
| order and branch | f20261205-2, branch wo/f20261205-2, base c46d211, tip 43084dc | existing note |
| commits | 27ccdf0 (run 1), 8ffd6a8 (clippy fix), 43084dc (final), merge 891800f | existing note |
| tests | 6 new tests red (0 passed; 6 failed; 121 filtered out), 7 added in all; gate run4 PASS 113/113 | logs/red.log; gate/run4 |
| RG rows | RG-042, RG-043, RG-044, all red at c46d211, fixed at 891800f | docs/regression-register.md lines 91 to 93 |

## Where each result ends
| result | covers | explicitly outside, with source |
|---|---|---|
| Refused sign-in shown | wrong password gives 401 with its message | Back and Reload under htmx were reasoned, not run in a browser (QA not_checked) |
| Redirects are paths | the sign-up to payment to set-up flow, 80 and about 150 requests | a request line with a raw quote or less-than sign gets an empty 400 below the application (QA, minor) |
| Returning customer | open payment to payment step; cancelled to /plans | paying twice (became f20261205-3); leaving set-up (became f20261205-4) |
| Gate / mutations | 113 scenarios; 3 mutations | contract change needs a DECISIONS_LOG.md ruling; wording for approval incl. text with R63 and "container" (open items) |

## How independent the check was
| result | check | round |
|---|---|---|
| Refused sign-in | qa: QA checked the deployed build | QA round 1 |
| Redirects are paths | reproduced: builder 80 requests, QA about 150 under three host names | QA round 1 |
| Returning customer | builder only | none |
| Gate PASS | reproduced: builder run4 and QA's gate (83 s) both PASS | QA round 1 |
| Mutations | qa | QA round 1 |

## Load sensitivity
None recorded. No run time of this order has a load figure (existing note, How long it took: Load column all "not recorded"). RG-045 (register) names load as a cause of one false failure in order 26's suite.

## Depends on, and depended on by
- Rests on: integration c46d211.
- Depended on by: f20261205-3 (QA of this order found paying twice) and f20261205-4 (QA of this order found the set-up landing); both are named in the existing note's open items. RG-043 and the path rule are what later redirect work (f20261205-4, arb-h) stands on.

## Routing lessons
- Builder and QA models: not recorded in the files read (qa/verdict.json has no reviewer field). One builder session plus one architect-ordered follow-up; 1 QA round, PASS 9.8.
- Failed gate runs 1 to 3 (not QA rounds): run 1 the acceptance step still expected a full address (the order's file list left out site.rs: specification); run 2 clippy (builder); run 3 a cancelled payment sent to /checkout (builder).
- Failed QA rounds: specification 0, builder 0.

## Handling class of the evidence
By file names alone: no secret-like or customer-like name appears in the evidence archive (checked for token, secret, .env, key, cookie, dockercfg, customer, pem, passw). The scripts archive holds loop-skeleton/src/scripts/gen-secrets.sh, a script name only; it was not opened and must not be run to see what it does. The existing note says tmp/dockercfg held a file named .token_seed; it was not archived and not read; an agent must not look for it. qa-scratch/mut/kb/ in the scripts archive holds copies of kb notes (public project notes, quotable). The copied QA binary was excluded. Standing rule (feedback F20261205-6, the owner: "just make sure you don't copy source code or any artifacts off this server"): quote and copy only within this server.

## When to check again
- Last shown 2026-12-05 at 43084dc (gate run4 23:01 to 23:03Z; QA gate 23:11Z); merged 891800f.
- Check again when: any Redirect changes in md-portal, the htmx settings file changes, or the acceptance step site.rs changes. Re-run the walk and the gate.

## Goal relationship
It serves point 1 (my mother can use it): a refusal is shown and a returning customer goes back to the payment step. It does not touch the other three points.
