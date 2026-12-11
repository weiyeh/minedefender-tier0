---
type: Finding Log
title: "Daily runs 5 and 6 (worktree daily-run5): what each result depends on, the state it was shown in, and the chain from run 4's failure to the rulings"
description: "Companion to the daily-run5 note. These results describe the machine's state (a missing .venv, under 5 GB of free disk), so validity here means whether that state still holds. It records the trace through the 04:52 to 05:45 rulings and the handling class of a folder that holds a .env copy."
tags: [tier-0, md-wo, proof, daily-run5, daily-build, infrastructure-failure, unmerged, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:38:07Z }
sources:
  - id: extends
    resource: kb/2026-12-08_001826_md-wo-daily-run5-what-it-proved.md
    title: "Extends: the daily-run5 note; nothing in it is repeated or changed here"
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/daily-run5-scratch-logs.tar.gz
    title: "Listed by name and grepped for version strings (no hit); no file opened"
  - id: scripts
    resource: /opt/git/minedefender-tier0/archive/md-wo/daily-run5-scripts-handovers.tar.gz
    title: "Listed by name only (2 files)"
  - id: ruling
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/20261207T054500Z-daily-run6.md
    title: "Run 6 ruling; also 20261207T045500Z-daily-run4.md and 20261207T050500Z-arb-g-and-run5.md (heads)"
  - id: rules
    resource: /mnt/tmp/minedefender-tier0/docs/build-questions.md
    title: "Night rows 04:52 (run 4 failed) and 04:55 (run 5 allowed once)"
  - id: executor
    resource: /mnt/tmp/minedefender-tier0/tmp/handovers/executor.md
    title: "Lines 8 to 10, 29 and 30 (run 6 result, stale worktrees, owner's list)"
  - id: register
    resource: /mnt/tmp/minedefender-tier0/docs/regression-register.md
    title: "RG-037 and RG-038 (the low-disk guard that fired)"
  - id: effort
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_004500_md-wo-agent-effort-per-order-from-session-records.md
    title: "daily-run5 build row"
---

# Daily runs 5 and 6: validity, environment and trace

Not a formal proof. Codegraph hangs on this host and no graphify graph exists, so this note used ls, grep, tar and reading (the documented fallback). The folder has no branch and no commits; the evidence is run output.

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| run 5 failed only because the worktree had no `.venv` (row 1) | `.venv/` is git-ignored, so `git worktree add` gives none; the 24 FAIL lines end "no /mnt/tmp/md-wo/daily-run5/.venv: run scripts/test-setup.sh"; run 4 gave 550 of 550 at the same commit | a change that stops ignoring `.venv`; the executor's added setup step in tmp/scripts/daily-build.sh | `ls <fresh worktree>/.venv` is absent; `scripts/tests/gate-verdict.sh` in it fails 24 cases with that line |
| with a `.venv` the suite runs every case (row 2) | the copied or built `.venv`; scripts/tests/gate-verdict.sh (550 cases at 0a1f7a1) | a change of the case count (the floor holds 578 on wo/arb-g) | `== 550 passed, 0 failed, 550 cases executed (expected 550)` |
| other suites pass at 0a1f7a1 (row 3) | scripts/tests/contract-check.sh (974), loop-skeleton, session-canary (242 cases); release-identity.sh exits 3 (images missing) | any commit to those suites or their scripts | the daily build's scripts/tests stage |
| offline regression passes (row 4) | tests/regression, scripts/pytest.sh `-m "not stack"` at 0a1f7a1 | any new regression row | `61 passed, 3 deselected`; `RESULT: all 56 regression tests ran and passed` |
| run 6 failed on disk space, not code (row 5) | the loop's low-disk stop (RG-037, RG-038; threshold 5 GB); the executor's figure 3.3 GB (not a measured file) | freeing disk: the same run would then reach the six stack tests, whose result is unknown | `df` on the root disk, then the stack suite |
| supported setup cannot run offline; copy accepted (row 6) | `scripts/test-setup.sh` needing a download (`iniconfig==2.3.1`); `cp -a` of the main `.venv` accepted by the suite's start check (pytest 9.2.0) | network access or a changed pinned list | `PIP_NO_INDEX=1 scripts/test-setup.sh` |
| the stack was never changed (result 7; recipe row 7) | healthz commit ac90511b84c1ef612a10f2faac713f251ca91c16; compose ps with 127.0.0.1 bindings; one customer proxy port 0.0.0.0:20001 (lan exception) | any later `up` | `curl http://127.0.0.1:8000/healthz`; `docker compose ... ps` |

## The environment it was shown in
| tool | version recorded in the evidence, with the evidence file | the host today |
|---|---|---|
| Python, pytest | pytest 9.2.0 for the copied `.venv`: tmp/orders/daily-run6/handover.md; Python version not recorded (no version string found in the archive) | Python 3.13.18 conda; 3.10.12 system |
| rustc, cargo, clippy, node | not recorded (the gate was not rerun at 0a1f7a1: "gate not rerun") | 1.99.1; 1.99.1; 0.1.99; v22.5.1 |
| Docker, compose | not recorded; the stack came up through the daily script, compose files docker-compose.yml, docker-compose.lan.yml and tmp/invite-override.yml | client 29.10.1, server 24.0.6; compose v5.8.1 and v2.21.0 (default plugin) |
| git, jq, bash | not recorded | 2.34.1, 1.6, 5.1.16 |
| disk | 3.3 GB free on the root disk at run 6 (executor's note, not a file in the archive) | the root disk is full today (task brief) |
| operating system, hardware, load | not recorded | Linux 6.8.0-149-generic, Ubuntu 22.04.5, 40 processors, 125 GB RAM |

## Trace
| link | where it is written |
|---|---|
| Requirement: build, test and start the stack at the day's integration commit, tag if all passes | the daily build script tmp/scripts/daily-build.sh (untracked) and its registry row; owner's own words: none recorded |
| Rulings | BQ night rows 04:52 (run 4 failed at session-canary K16-INT, 1 of 242) and 04:55 (run 5 once, on the condition that `git diff --stat ac90511 0a1f7a1` touches nothing the canary reads; no run 6 on a second failure); ARB ruling 20261207T045500Z-daily-run4.md; 20261207T050500Z-arb-g-and-run5.md (run 5 starts when the checkout is free, one run only); 20261207T054500Z-daily-run6.md (run 6 once; setup step first; all 550 cases must execute; no run 7 without the owner) |
| Escalations | none |
| Order and folder | detached worktree /mnt/tmp/md-wo/daily-run5 at 0a1f7a1feb9b236d6c6280fe5444746353d9c59b (merge of f20261205-4); now at ac90511 |
| Commits | 0a1f7a1 (tested); ac90511 (stack, tag daily-20261207) |
| Tests | the daily stages; scripts/tests/gate-verdict.sh (550), contract-check (974), session-canary (242), pytest offline (61 passed, 3 deselected), pytest stack (6 failed, 58 passed) |
| RG rows | RG-037 and RG-038 fired as designed; no row added |
| Classification | tmp/daily/20261207/run5-classification.md; tmp/orders/daily-run6/handover.md |

## Where each result ends
| result | covers | explicitly outside |
|---|---|---|
| row 1 | the 24 FAIL lines of run 5 | why run 5 stopped at 347 of 550 cases: not examined; the 203 missing cases are an inference |
| row 5 | the six stack tests failing with the disk under 5 GB | whether they pass with enough disk: not shown; no run 7 without the owner; tag daily-20261207-2 not made |
| rows 2, 3, 4 | commit 0a1f7a1 | the gate itself: not rerun at 0a1f7a1 (merge gate of f20261205-4 passed, run 20261207T041640Z) |
| row 6 | this machine without network | production-grade setup; the ruling allowed the copy only as a fallback |
| row 7 | the stack at ac90511 after restore | any change after 06:02:55Z; the stack was restored by compose services only, never `down -v` |

## How independent the check was
| result | check | round |
|---|---|---|
| rows 1 to 7 | shown by the executor and worker sessions only; the ARB read the classification and ruled; no QA round applies | two worker sessions (one per run) |
| row 2 and 4 | reproduced across runs: run 6 repeats run 5's suites with the same commit | runs 5 and 6 |

## Load sensitivity
None recorded for these runs. The ARB's "46 under load" remark belonged to arb-g's tree, not to run 5 (existing note). The failure here is disk-state sensitive (5 GB guard), not load.

## Depends on, and depended on by
| direction | order | why |
|---|---|---|
| rests on | f20261205-4 | run 4 and these runs test its merge commit 0a1f7a1 |
| rests on | arb-w | K16-INT, the run 4 failure, was handed to it (ruling 045500Z); runs 5 and 6 passed that case |
| rested on by | arb-g | its stack cells wait on "run 5 ended" and on a stack suite that can run |
| rested on by | the owner's list | item 3 "run 7 yes/no" and item 1 "free disk" (executor.md line 30) |

## Routing lessons
Two worker sessions (agent effort: 2 agents, 42 minutes, 59 tool calls; run 6 budget was 35 calls plus 8 grace). No QA round, so no failed QA rounds. Both runs failed for causes outside the product code. Run 5: the supported setup of a fresh worktree was missing from the script (specification of the script, per run5-classification and ruling 054500Z "a changed-environment reason"). Run 6: disk below the loop's own guard (environment). No escalation was raised.

## Handling class of the evidence
daily-run5-scratch-logs (41,672 files, 57 MB) holds daily-build outputs and the contract-check suite's case outputs; names such as `sec-table-token-bad.out` and `c8-nf-token-scan.out` (298 names matched a broad word list) are case outputs of the checker's security table, and were not opened. The narrow credential list matched none. The worktree folder itself, not the archive, holds a 0600 `.env` copy (executor.md line 29: "holds a 0600 .env copy") and a stack with a customer proxy port; never open, copy or print that `.env`, and never delete or recreate any `md-customer-*` container or volume. An agent may quote verdict lines, stage times and counts from the archive; it must not read the worktree's `.env`.

## When to check again
| result | last shown | trigger for a new check |
|---|---|---|
| rows 1, 2 | 2026-12-07 (run 5 04:54:36Z to 05:21:53Z; run 6 05:27:36Z to 06:02:55Z), 0a1f7a1 | a new fresh worktree for any daily run (the setup step must run first) |
| row 5 | 2026-12-07T06:02:55Z | free disk above 5 GB and the owner's yes for a run 7; only then does "the stack suite passes at 0a1f7a1" become shown |
| rows 3, 4 | 2026-12-07 (run 6) | the next daily build at a new integration commit |

## Goal relationship
These runs show the daily build failed for reasons of machine state, not code, so the unproven code (f20261205-4 on the stack) is neither blamed nor cleared. They support the verified loop only as a diagnosis; the daily tag for 0a1f7a1 was never earned.
