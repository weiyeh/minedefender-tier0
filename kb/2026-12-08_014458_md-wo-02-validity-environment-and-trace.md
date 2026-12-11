---
type: Finding Log
title: "Order 02: validity, environment and trace of the configurable proxy bind address"
description: "Companion to the what-it-proved note of order 02: dependencies, environment, trace, limits, independence, load sensitivity and routing."
tags: [tier-0, md-wo, proof, wo-02, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:44:58Z }
sources:
  - id: extends
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_001508_md-wo-02-what-it-proved.md
    title: "Extends: the first note of order 02"
  - id: archives
    resource: /opt/git/minedefender-tier0/archive/md-wo/02-evidence.tar.gz
    title: "QA verdicts r1 and r3, qa/gate-r2 and gate-r3 step files, facts.md, site-test.result; file names of the 02 scratch archive (customer and demo files were not opened)"
  - id: questions
    resource: /mnt/tmp/minedefender-tier0/docs/build-questions.md
    title: "BQ-09 (line 33); no escalation row for this order"
  - id: plan
    resource: /opt/git/minedefender-tier0/plan/2026-12-02_tier0-loop-work-orders.md
    title: "Row WO-02 (line 53) and the gate list (lines 77 and 78)"
  - id: host
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_010500_build-host-environment-on-2026-12-08.md
    title: "The host today"
---

# Order 02: validity, environment and trace

Not a formal proof. `codegraph` hangs on this host and no graphify graph exists; ls, grep, tar and reading were used (documented fallback). Register: `kb/md-wo-results-register/02.tsv` (15 lines: 9 results, 6 open).

## Valid while
| Result | Depends on | Voided by | Quick check |
|---|---|---|---|
| Setting validated and reaches the port binding; production path uses it | `crates/md-hosting` (`config.rs`, `docker.rs`, `main.rs`), the two named unit tests | a rewrite of config parsing or of `create_body`; removal of `.with_proxy_bind_ip` | `cargo test -p md-hosting --lib` |
| Invalid value stops the service with exit 1 | `crates/md-hosting/tests/startup.rs`, `cfg.validate()` in `main.rs` | removing the call (the red run showed exit 124) | the startup test |
| Trimming of padded numeric settings kept | `env_parse` and `parse_cpus` as at ebfadb4 | any new edit of the shared helpers | `padded_numeric_settings_are_still_read_after_trimming` |
| Acceptance scenario for the bind address | `features/`, `md-acceptance` | a renamed or removed scenario | `cargo test -p md-acceptance --test acceptance -- --name 'proxy ports bind to the configured'` |
| Customer proxy port on loopback, then purged | `MD_PROXY_BIND_IP=127.0.0.1` in the local override; Docker; hosting's own provisioning route | a change of the compose files; a host with several interfaces (not tested) | the live script `c1/customer-ps.sh` (not run here) |
| Stack runs from the ext4 copy with its volumes | five `minedefender-phase1_*` volumes created 2026-12-01T15:28:30Z | any recreate or delete of those volumes | `docker ps` and `docker volume ls` through `scripts/dc.sh` |
| Gate PASS 20261204T171734Z | `scripts/verify.sh` (five steps at that time) | any later commit | `scripts/verify.sh` |

## The environment it was shown in
| Tool | Recorded in the evidence | Host today |
|---|---|---|
| clippy | 0.1.99 (58cf8f9c35 2026-10-13), `orders/02/qa/gate-r3/steps/02-clippy.json` | 0.1.99 |
| node | v22.5.1, `qa/gate-r3/steps/04-site-test.json` (the gate's site step, which passed) | v22.5.1 |
| pytest | not recorded (five-step gate; no sixth step yet) | not recorded here |
| Docker, Compose | versions not recorded; the wrapper `scripts/dc.sh` was used to build and start | Docker client 29.10.1, server 24.0.6; usable Compose v5.8.1 behind `dc.sh`; default `docker compose` v2.21.0-desktop.1, which ignores `!override` |
| rustc, cargo, Python, bash, git, jq, kernel, cores | not recorded in the files read | rustc and cargo 1.99.1; Python 3.13.18 and 3.10.12; bash 5.1.16; git 2.34.1; jq 1.6; kernel 6.8.0-149-generic; 40 processors |

## Trace
| Link | What and where |
|---|---|
| Requirement | `order.md` (not in the archive; quoted in the first note): configurable `MD_PROXY_BIND_IP` (default `0.0.0.0`), the wrapper `scripts/dc.sh`, the stack moved to the ext4 copy. Plan row WO-02, sonnet, size S, depends on 00, gates G5 and G10 (`plan/2026-12-02_tier0-loop-work-orders.md` line 53) |
| Rulings | BQ-09, answered 2026-12-04: "I approve G10, G12 and G9." (`docs/build-questions.md` line 33). The G10 ruling was still to be entered in `DECISIONS_LOG.md` by the owner before a merge to `main` that changes a contract. No escalation row for order 02 |
| Order and branch | order 02, branch `wo/02` from `ebfadb4693f631c8bd621475b38ad857b7d0da15`; merge `41cb648e62a41eff70470e552264786388c851f1` |
| Commits | round 0 `dbe5ebc7982496de3299407dfd055f4a397db4b2`, round 1 `2056759ef1c98649664102c3bae8a63691c9078e`, final `2a66f2449960f1cffd97f9fbac79113e78dc329e` |
| Tests | two unit tests in `crates/md-hosting`, `startup.rs`, the trim test, one acceptance scenario; md-hosting library 59 tests |
| RG rows | none (checked in `docs/regression-register.md` by the first note's list) |

## Where each result ends
| Result | Covers | Explicitly outside |
|---|---|---|
| Loopback binding | one customer container, on the local stack | a host with several interfaces and a non-loopback address (not tested) |
| Default kept | `0.0.0.0` stays the default on purpose | the base compose file alone still publishes on all interfaces; only the local override sets `127.0.0.1` (this is the project's standing warning) |
| Demo | `scripts/demo.sh` 39 PASS in round 1 | not rerun at the final commit: no unused invite code (only `alpha-invite-1` and `-2`, both used) |
| `scripts/site-test.sh` | not made to pass by this order: exit 1 after 55 s (`site-test.result`); QA's diagnosis: line 155 sets `no_proxy='*'`, so the curl at line 236 skips its `-x` proxy | the gate's own site step (`node backend/site/test/run.js`) is a different thing and passed |
| `scripts/dc.sh` | used to build and start the stack | no test of its own |

## How independent the check was
| Result | Check |
|---|---|
| Final state | QA round 3 PASS, lowest 9.8 (B1 and B6), QA claude-opus-5-5, who "did not review rounds 1 or 2" (`orders/02/qa/verdict-r3.json`) |
| Trimming defect | found by QA in round 2 (FAIL 9.0); QA round 3 compared `env_parse` and `parse_cpus` with ebfadb4 (`qa-scratch-r3`) |
| Red and green runs | the builder's own logs (`c1/`, `c2/`); QA ran mutations (`mutation-r3.log`) |
| Live container | the builder's `customer-ps.log`; QA kept its own `qa/customer-ps-r2.log` |

## Load sensitivity
No load figure is recorded. One long time is on record: the hosting build took 560 s once in round 0. The first `red-runs.sh` hung at the startup test (no time limit) and was stopped with the harness's TaskStop; `timeout 10` was added. No flaky test is recorded for this order.

## Depends on, and depended on by
Rests on order 00 (ext4 working copy) and order 01 (the gate). Every later order that starts the stack uses `scripts/dc.sh` and the local override. The project rule "never start the stack with the base compose file alone" is the same finding that this order's default leaves open.

## Routing lessons
Plan row: sonnet; QA: opus. Three QA rounds, two failed. Round 1 (lowest 8.6): facts without commits, `pass.md` rows without commands, port condition not repeated by a script, a padded value accepted, test not through the production path; all builder work. Round 2 (9.0): the builder's replace removed trimming from `env_parse` and `parse_cpus` too. No escalation: specification 0, builder 2. The builder's demo attempts also failed through its own wrong tokens and a used invite code.

## Handling class of the evidence
Do not open, quote results only: `customer-ps.log`, `customers-before.txt` (customer-like), `demo-run1-default-tokens.out`, `demo-run2-invite-used.out` (token-like names). In the order folder on disk and left out of the scratch archive on purpose: `tmp/dockercfg`, `tmp/invite-override.yml`, `tmp/demo/migration-key-*.txt`, `cookies.txt`, `bundle-*.json` (possible credentials or demo customers' data, never opened). `facts.md` item 10 notes that `.env` of the old directory holds secrets and that the worktree had none. Customers' containers and volumes are not to be deleted or recreated.

## When to check again
Last shown 2026-12-04 at `2a66f2449960f1cffd97f9fbac79113e78dc329e` (gate 20261204T171734Z, 92 s). Check again when Docker or Compose changes, the compose files change, `config.rs` or `docker.rs` change, a second network interface is added, or sign-up or exposure is changed.

## Goal relationship
This order lets the local stack publish customer proxy ports on loopback only. It serves the loop's need to run the stack safely on the build host before anything is exposed.
