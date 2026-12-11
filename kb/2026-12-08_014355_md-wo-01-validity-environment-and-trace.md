---
type: Finding Log
title: "Order 01: validity, environment and trace of the gate hardening results"
description: "Companion to the what-it-proved note of order 01: dependencies, environment, trace, limits, independence, load sensitivity and routing."
tags: [tier-0, md-wo, proof, wo-01, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:43:55Z }
sources:
  - id: extends
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_001506_md-wo-01-what-it-proved.md
    title: "Extends: the first note of order 01"
  - id: archives
    resource: /opt/git/minedefender-tier0/archive/md-wo/01-evidence.tar.gz
    title: "QA verdicts, gate step files (qa/gate-r*/steps), repro-r4.out, repro-r5.out; file names of the 01 scratch and scripts archives"
  - id: questions
    resource: /mnt/tmp/minedefender-tier0/docs/build-questions.md
    title: "Escalation E-01"
  - id: host
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_010500_build-host-environment-on-2026-12-08.md
    title: "The host today"
---

# Order 01: validity, environment and trace

Not a formal proof. `codegraph` hangs on this host and no graphify graph exists; ls, grep, tar and reading were used (documented fallback). Register: `kb/md-wo-results-register/01.tsv` (14 lines: 9 results, 5 open).

## Valid while
| Result | Depends on | Voided by | Quick check |
|---|---|---|---|
| gate-verdict 163 of 163 | `scripts/verify.sh`, `scripts/tests/gate-verdict.sh` | any change to either script; the suite has grown: 550 cases by order 01b; at order 26c the first note of order 01 says 524 but the 26c register says 539, which also matches 01b's "539 earlier cases" (contradiction between existing notes) | `scripts/tests/gate-verdict.sh` |
| Default gate PASS on a clean tree | `scripts/verify.sh`, git on the path, `ops/gate/test-floor.json` | any later commit; a dirty tree | `scripts/verify.sh` |
| Red demonstration (12 cases wrongly pass) | the old scripts of round 4 (7fbbda8) and round 3 (449b0c7), kept in `01-tmp-scripts.tar.gz` | loss of those scripts | `scripts/tests/gate-verdict.sh <old verify.sh>` |
| Planted attacks (hidden dirt, forged git, floor history, `tmp/verify`) | git behaviour for `.gitignore`, `GIT_DIR` and shallow clones; `verify.sh` fallbacks | a new git major version; a change of the floor rule | `bash tmp/scripts/qa-repro-r4.sh`, `qa-repro-r5.sh` (in the scripts archive) |
| Counts 395 rust, 107 acceptance, 57 site | the repository at `bde41e3` | any new test or scenario (the floor has since moved) | the counts line of the gate verdict |
| Two accepted behaviours (ignored paths not read as dirt; huge `.gitignore` makes the tree dirty) | the QA notes of round 5 | a changed ignore policy | read `.gitignore` handling in `verify.sh` |

## The environment it was shown in
| Tool | Recorded in the evidence | Host today |
|---|---|---|
| clippy | 0.1.99 (58cf8f9c35 2026-10-13), `orders/01/qa/gate-r2/steps/02-clippy.json` and the final `gate/steps` | 0.1.99 |
| node | v22.5.1, `04-site-test.json` of the same runs | v22.5.1 |
| pytest | not recorded (the order has five gate steps; the sixth step came with order 26) | not recorded here |
| Python, bash, jq, git, rustc, cargo, kernel, Docker, cores | not recorded in the files read | Python 3.13.18 and 3.10.12; bash 5.1.16; jq 1.6; git 2.34.1; rustc and cargo 1.99.1; kernel 6.8.0-149-generic; Docker client 29.10.1; 40 processors |

The earlier handover thought node was only in cloned plan text; the gate step files do record it.

## Trace
| Link | What and where |
|---|---|
| Requirement | `order.md` was not kept in the evidence folder; the content is taken from `report.md`, `report-round3.md` and the QA verdicts (first note). Plan row WO-01 "Gate hardening", model sonnet, size S, depends on 00 (`plan/2026-12-02_tier0-loop-work-orders.md` line 51) |
| Rulings | E-01 (`docs/build-questions.md`, 2026-12-04): score item B2 failed three rounds; root cause "a defect in the specification, not the builder"; a new opus builder continued from the handover |
| Order and branch | order 01, branch `wo/01`; merge `b2a7e97bf8c620a11262d45717f0bd74ff18f0d7` |
| Commits | round 1 `2f8534ac99d36a47c564357e2074ac2690a0d5ba`, round 2 `366398a5456f207bd02b025c38cc23e251f06615`, round 3 `449b0c7f88234b3de97f481e0b2e86af47349753`, round 4 `7fbbda89e77df9f3d94b55f559e62c93a786e51b`, final `bde41e3c555ecb26ec6a1bfdf1ba37eca063ea9b` |
| Tests | `gate-verdict.sh` 163 cases at the end; `test_rg_001` to `test_rg_024` came later (order 26 back-filled them) |
| RG rows | RG-001 to RG-024, one per QA finding: round 1 RG-001..011, round 2 RG-012..016, round 3 RG-017..021, round 4 RG-022..024 |

## Where each result ends
| Result | Covers | Explicitly outside |
|---|---|---|
| No false PASS from a dirty tree | untracked folders with their own `.gitignore`, at the root and below | committed ignores other than `target/` and `tmp/` (`.codegraph/`, `*.db`, `.env`, `node_modules/`, `config/`, `graphify-out/`), which are not read as dirt |
| Forged git environment | `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, ceiling dirs, PATH without git | a caller who supplies values where no `.git` exists (provenance then says so; E-01) |
| Floor needs a reason | lowering, copied old reason, shallow clone, merged side branch | the residue list of `report-round3.md`, not copied into the first note |
| Gate-verdict run time | 32.89 s, over the order's 30 s wish | cases were kept on purpose; the RG-014 time test was later reworded by 26c |

## How independent the check was
| Result | Check |
|---|---|
| Final state | QA round 5 PASS, all eight items 10.0 (`orders/01/qa/verdict-r5.json`); QA model sonnet (claude-sonnet-5-5) in rounds 1, 3, 4 and 5 |
| Planted attacks | QA wrote and ran them (rounds 4 and 5); the builder did not close the findings of rounds 1 to 4 before QA found them |
| Gate-verdict count and red runs | the builder's own outputs (`gate-verdict.out`, `red-r5.out`); QA ran its own gate-verdict at round 3 (86 cases, 25 s) |

## Load sensitivity
No load figure is recorded for any run of this order. Times that differ: gate-verdict took 49 s in round 1 (finding RG-015), 25 s in QA round 3 with 86 cases, 32.89 s at 163 cases; default gate 61 s and 58 s. Whether load explains any of this is not recorded. The result of one section running ten gates in parallel is the stated cause of the 32.89 s.

## Depends on, and depended on by
Rests on order 00 (ext4 checkout and first commit). Every later order rests on this gate: 26 added the sixth step, 26c reworded RG-014, 01b fixed the jq argument limit in `verify.sh`, 12 and 02 passed through it. `ops/gate/test-floor.json` history is part of the result.

## Routing lessons
Plan row: sonnet. QA: sonnet. Five QA rounds, four failed. E-01 classes the repeated B2 failure (three rounds) as specification; the fourth failed round is not classified by a ruling (round 4 findings RG-022 to RG-024 were gaps found in the builder's code). Specification 3 by the text of E-01, builder not classified for the remaining one. After E-01 an opus builder continued. Lesson from E-01: a gate that accepts caller-supplied commit or tree state needs the specification to say where provenance comes from.

## Handling class of the evidence
`01-tmp-scripts` holds `scripts/nonode/*` stand-in programs named `docker-credential-desktop`, `pass` and `gnome-keyring` (names only; not opened). `01-evidence` holds `repro5/clone/kb/*`, copies of the law notes (not secret). The 7.8 G `tmp/qa-work` folder was not archived. Quote results and commits only; nothing here is private.

## When to check again
Last shown 2026-12-04 at `bde41e3c555ecb26ec6a1bfdf1ba37eca063ea9b` (default gate 00:35:45Z to 00:36:46Z). Check again when `verify.sh`, git or the floor rule changes, when clippy or node changes, and after any change of the `.gitignore` handling.

## Goal relationship
This order made the gate the one trustworthy answer to "is this change safe?". It serves the loop's need for a build gate that cannot give itself a false pass.
