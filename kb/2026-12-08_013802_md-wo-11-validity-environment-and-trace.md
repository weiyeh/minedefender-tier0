---
type: Finding Log
title: "Order 11 (gate sandbox): what each result depends on, the tools it was shown with, and the chain from requirement to test (not merged)"
description: "Companion to the order 11 note. It records the dependencies and voiding changes, the tool versions in the evidence (including the gate image and git 2.39.5), the trace through ARB-12, ARB-13, ARB-17 and BQ-23, and what must happen before the unmerged results count."
tags: [tier-0, md-wo, proof, order-11, gate-sandbox, unmerged, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:38:02Z }
sources:
  - id: extends
    resource: kb/2026-12-08_001821_md-wo-11-what-it-proved.md
    title: "Extends: the order 11 note; nothing in it is repeated or changed here"
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/11-evidence.tar.gz
    title: "Read: orders/11/facts.md, facts-s3.md, c1/gate/steps/*.json, c1/gate/verdict.json, c2/spike0-git-ownership.log, qa/verdict.json, qa2/verdict.json, image-build*.log (grep only)"
  - id: scratch
    resource: /opt/git/minedefender-tier0/archive/md-wo/11-scratch-logs.tar.gz
    title: "Listed by name and grepped for version strings only"
  - id: rules
    resource: /mnt/tmp/minedefender-tier0/docs/build-questions.md
    title: "BQ-23; night rows 04:10, 04:25, QA round 2, c2 step 0"
  - id: arbq
    resource: /mnt/tmp/minedefender-tier0/docs/arb-questions.md
    title: "ARB-12, ARB-13, ARB-17"
  - id: order
    resource: /mnt/tmp/md-wo/11/tmp/orders/11/order.md
    title: "Order text; MODEL line not read here, ARB-12 names order 11 as opus"
  - id: naming
    resource: /mnt/tmp/minedefender-tier0/docs/naming-conventions.md
    title: "Revisions 56, 57, 58"
  - id: register
    resource: /mnt/tmp/minedefender-tier0/docs/regression-register.md
    title: "Integration holds RG-001 to RG-056; RG-051 to RG-055 of this order exist only on wo/11"
---

# Order 11 (gate sandbox): validity, environment and trace

Not a formal proof. The order is NOT merged. Codegraph hangs on this host and no graphify graph exists, so this note used ls, grep, tar and reading (the documented fallback).

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| official gate passes a good commit (row 1) | scripts/gate-official.sh, scripts/gate-sandbox.sh, scripts/tree-check.sh; image `minedefender/md-gate:local` (bookworm-slim base, image-build2.log); Docker server 24.0.6 | any change of those scripts or of the image; a different Docker; c2 (it changes the container's verdict table) | `MD_LOOP_HOME=<dir> scripts/gate-official.sh --base <commit> <commit>` gives status PASS |
| disabled test through Cargo.toml fails (row 2) | tree-check.sh test-list step; case go4 in scripts/tests/gate-sandbox.sh | change of the test-list step | `scripts/tests/gate-sandbox.sh` (go4) |
| network, /home, docker socket unreachable; edited verify.sh not run (row 3) | scripts/tests/gate-sandbox.sh cases gs1 to gs7, go1 to go3; container options in gate-sandbox.sh | change of container flags | `MD_LOOP_HOME=<dir> scripts/tests/gate-sandbox.sh` ends `42 passed, 0 failed` (at bdc5700) |
| probe by mechanism (row 4) | ops/gate/seccomp.json and ops/gate/seccomp.source (Docker v24.0.6 profile, 12751 bytes, ARB-17); c1/probe-mechanism.md | a different Docker or a different profile file | `scripts/tests/gate-sandbox.sh --probes` ends `46 passed, 0 failed` |
| refuses without profile; no outside process (row 5) | cases se7, se8; the container's own process namespace | change of the profile check | same `--probes` run |
| tree-check refuses pytest names (row 6) | scripts/tree-check.sh lists; registry's gate-protected list; RG-054 | any new gate-protected path | `scripts/tests/gate-sandbox.sh --no-docker` ends `40 passed, 0 failed` |
| verify stage accepts only a full PASS (row 7) | cases vp0 to vp13; RG-055 | c2 (the closed verdict table replaces this predicate) | same `--no-docker` run; `scripts/pytest.sh -k "rg_051 or rg_052 or rg_053 or rg_054 or rg_055"` |
| RG-051 to RG-053 red then green (row 8) | tests at 6313993 (red) and 1387908 (green) | renumbering at merge (rows are provisional) | `scripts/pytest.sh` on the three tests |
| verify.sh passes at both states (row 9) | scripts/verify.sh; tree clean | any new commit | `scripts/verify.sh`; read tmp/verify/latest.json |

## The environment it was shown in
| tool | version recorded in the evidence, with the evidence file | the host today |
|---|---|---|
| rustc | 1.99.1; node v22.5.1; image `rust:1.99.1-bookworm` (pulled): orders/11/facts.md. Cache record `rustc 1.99.1 (58cf8f9c3 2026-10-13)` in 11-scratch-logs lh/sandbox-cache/cur/.rustc_info.json | 1.99.1 (58cf8f9c3 2026-10-13) |
| cargo | not recorded | 1.99.1 |
| clippy | 0.1.99 (58cf8f9c35 2026-10-13): orders/11/c1/gate/steps/02-clippy.json | 0.1.99 |
| Python, pytest | Python 3.13.18: c1/pytest-green.log and red-pytest.log; pytest 9.2.0: c1/gate/steps/06-regression.json | Python 3.13.18 conda, 3.10.12 system |
| git | 2.39.5 inside the gate image: c2/spike0-git-ownership.log (host git not recorded) | 2.34.1 on the host |
| Docker | server 24.0.6 (Docker Desktop): facts-s3.md; Docker Desktop cannot bind-mount /mnt/tmp, seccomp default "unconfined": facts.md. Client not recorded | client 29.10.1, server 24.0.6 |
| compose | not recorded | v5.8.1 and v2.21.0 (default plugin) |
| operating system, hardware | not recorded; load 10 to 13 only for QA's failed official run (qa2/verdict.json) | Linux 6.8.0-149-generic, Ubuntu 22.04.5, 40 processors, 125 GB RAM |

## Trace
| link | where it is written |
|---|---|
| Requirement: the gate runs the tested commit in a container with no network, no /home, no Docker socket, Docker's default seccomp profile byte for byte | plan/2026-12-02_tier0-loop-work-orders.md "WO-11" via tmp/orders/11/order.md |
| Owner's words | ARB-13: the owner chose option (a), Docker's standard filter, pinned, "recommended" (docs/arb-questions.md); ARB-17: the one download is covered by that choice |
| Rulings | ARB-12 (build image with an empty Docker configuration); BQ-23 E1, E2, E3; night row 04:10 (se4 withdrawn, ARB's own error, label `md.gate=sandbox`); row 04:25 (regression inside the container is a defect of order 11, c2); row "QA round 2" (F5 to F7 go to c2); row "c2 step 0" (approach 1 provisional, owner chooses); registry revisions 56, 57, 58 |
| Order and branch | order 11; `wo/11`, base ebfadb4, tip 0e506dc |
| Commits | bdc5700 (sessions 1 to 4), a3b0285 (red state), 22f5709 (c1 code), ede9150 (round 2), 3e91166 (QA's tip), 6313993 and 1387908 (RG-051 to RG-053 red and green), 0e506dc |
| Tests | scripts/tests/gate-sandbox.sh (42, 46, 40 cases by mode); `scripts/pytest.sh -k "rg_051 ... rg_055"` |
| RG rows | RG-051 to RG-055 on wo/11 only (provisional; integration already holds RG-051 to RG-056 from other orders, renumbered at merge) |

## Where each result ends
| result | covers | explicitly outside |
|---|---|---|
| rows 1 to 3 | the gate image and scripts at bdc5700 | the regression step inside the container: NOT_RUN there (O1); the ARB ruled it a defect, c2 |
| row 4 | seccomp and capability refusals of six probes | ptrace of another process: withdrawn from ARB-13's pass list as an unmeasured fact (night row 04:10) |
| rows 6, 7 | tree-check lists and the verify-stage predicate | `verdict_accepts` closed table, F6 and F7 cases, pytest in the image: c2 not built |
| row 9 | verify.sh at bdc5700 and ede9150 | the official gate at the tip: it failed once under load (qa2/go-tip.json) |
| whole order | offline and Docker cases above | git inside the container: spike FAILED (dubious ownership), the owner picks among three approaches; registry row of ops/gate/seccomp.json lacks the probe table (O2; revisions 57, 58 hold the architect's part) |

## How independent the check was
| result | check | round |
|---|---|---|
| row 1 | reproduced: builder runs (go-base, go3-run1, go3-run2) and QA's official run at 3e91166 (one FAIL under load, two later passes alone) | QA round 2 |
| rows 3, 6 | QA reran the cases without Docker | QA round 1 (qa/cases-nodocker.verdict.json) |
| row 4 | confirmed by QA probes | QA round 2 (qa2/probes.verdict.json) |
| row 9 | reproduced: QA ran verify.sh (qa/verify-qa1.verdict.json, qa2/verify-qa2.verdict.json) | rounds 1 and 2 |
| rows 2, 5, 7, 8 | shown by the builder only | none; both QA rounds failed |

## Load sensitivity
- The official gate's `test` step failed once at ede9150 (3e91166) while QA's probe suite ran in parallel, host load 10 to 13 (qa2/verdict.json); the failing test is not identified (work folder deleted on exit, verdict keeps only exit 101). It passed twice alone. Row 1 (the official gate) is therefore load-sensitive in the evidence; the direct `scripts/verify.sh` runs of row 9 passed in both QA rounds and show no load failure.
- Other rows: load not recorded.

## Depends on, and depended on by
| direction | order | why |
|---|---|---|
| rests on | 01 | verify.sh, the step schema and the verdict fields the gate reads |
| rests on | 26 | the regression step and tests/regression layout that RG-051 to RG-055 join |
| rested on by | arb-g | gate lane: arb-g is ordered "after 11" |
| rested on by | order 11 c2 itself | waits for arb-g ("11 c2 after arb-g", BQ night row) |
| rested on by | the official gate for every later merge | until c2 lands "the official gate refuses" (night row 04:25) |

## Routing lessons
Builder opus (ARB-12 names "order 11's (opus)"), reviewer claude-opus-5-5 (qa/verdict.json, qa2/verdict.json). 6 builder sessions, 2 QA rounds, both FAIL; a third failed round goes to the ARB (night row QA round 2). Agent effort: build 2 agents, 81 minutes; QA 4 agents, 52 minutes (agent-effort note).
| round | cause | cited by |
|---|---|---|
| 1 | mixed. F1 (ptrace pass line) was the ARB's own error in the specification; F2, F3 (tree-check list, loose predicate) builder | night row 04:10 ("the ARB's error: an unmeasured fact"); verdict F1 to F4 |
| 1, follow-on | specification gap: nothing said the regression suite must run inside | night row 04:25 ("a defect of order 11") |
| 2 | builder: F5 report.md incomplete, F6 a test overwrote evidence, F7 empty verdict accepted | night row "QA round 2" |

## Handling class of the evidence
11-evidence (290 files) holds gate verdicts, probe logs and case logs. 11-scratch-logs (18,348 files, 50 MB) holds copies of a cloned repository and a cargo sandbox cache. By file names only: no .env, key, pem or customer file name; names such as `lib-cookie.json`, `config.json` and `ustopic_tracking-cookies.md` come from cargo build output and crate documentation, and none was opened. An agent may quote verdict lines, hashes and file names; it should treat the scratch-logs archive as bulk and never open cookie, config or credential-like names.

## When to check again
| result | last shown | trigger for a new check |
|---|---|---|
| rows 1 to 9 | 2026-12-07 (bdc5700 03:20Z to ede9150 04:15Z); tip 0e506dc not gated | any change of the gate scripts, the image, ops/gate/seccomp.json or Docker; merge of c2 |
| whole order | not merged | c2 built (regression inside, git approach chosen by the owner, F5 to F7), a third QA round PASS, merge gate PASS, RG rows renumbered; until then results count only as branch results |

## Goal relationship
The order makes the official gate run the tested commit in a locked-down container, so a pass cannot be earned by code that reaches the network or the home folder. It supports the verified loop only once c2 closes the regression-step gap.
