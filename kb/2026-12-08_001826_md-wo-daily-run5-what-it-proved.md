---
type: Finding Log
title: "Daily runs 5 and 6 at 0a1f7a1 (worktree daily-run5) proved why they failed: a missing test environment, then a nearly full disk, and not the code"
description: "The detached worktree daily-run5 was used for daily runs 5 and 6 of 2026-12-07 at integration commit 0a1f7a1 (feedback order F20261205-4). Run 5 failed because the worktree had no .venv; run 6 passed everything up to the stack suite, then 6 stack tests failed because the disk had under 5 GB free. Neither run changed the stack, which stays at ac90511."
tags: [tier-0, md-wo, proof, daily-run5, daily-build, infrastructure-failure, unmerged]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T20:18:26Z }
sources:
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/daily-run5-scratch-logs.tar.gz
    title: "Small text results of the worktree's tmp/daily (not tarred whole: 846 MB, over the 500 MB limit); this folder has no tmp/orders, so there is no daily-run5-evidence archive"
  - id: register
    resource: docs/regression-register.md
    title: "Rows RG-... that guard what this order fixed (none: a run is an observation, no RG row)"
  - id: classification
    resource: /mnt/tmp/minedefender-tier0/tmp/daily/20261207/run5-classification.md
    title: "Worker's classification of run 5 (read-only, 2026-12-07)"
  - id: ruling
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/20261207T054500Z-daily-run6.md
    title: "ARB ruling allowing run 6 once, with its conditions"
  - id: handover
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/daily-run6/handover.md
    title: "Run 6 handover: STATUS FAILED (pytest-stack, disk under 5 GB); stack restored to ac90511"
---

# Daily runs 5 and 6 at 0a1f7a1 (worktree daily-run5) proved why they failed: a missing test environment, then a nearly full disk, and not the code

## What the order was
- The daily build (script `tmp/scripts/daily-build.sh`, untracked, in the integration checkout) builds, tests and starts the stack at the day's integration commit and tags it if everything passes. Runs 1 and 2 (eb6ad1e, 8286a35) failed on suites needing a loop home; run 3 at ac90511 passed and tagged `daily-20261207`; run 4 at 0a1f7a1 (merge of f20261205-4) did not pass. The ARB allowed one diagnostic rerun (run 5) and then, after its failure, one more (run 6, ruling 054500Z), both in this detached worktree, `/mnt/tmp/md-wo/daily-run5`, at commit `0a1f7a1feb9b236d6c6280fe5444746353d9c59b`.
- Branch: none (detached). Merged: not applicable. QA: not applicable. Its HEAD now is ac90511 (reflog: moved from 0a1f7a1 to ac90511 when run 6 restored the stack).
- Run 5: 2026-12-07 04:54:36Z to 05:21:53Z, FAIL at step "scripts/tests: gate-verdict.sh". Run 6: 05:27:36Z to 06:02:55Z, FAIL at step pytest-stack (tmp/daily/20261207/run6/daily-verdict.json).

## What it proved
These are results of running code and tests on the cases tried, not formal proofs; the column says what kind each is.

| claim | how it was shown | the numbers | kind of evidence | evidence file (in the archive) |
|---|---|---|---|---|
| Run 5 failed for one reason: the worktree had no `.venv` | the gate-verdict suite output read line by line, compared with run 4 at the same commit | `== 323 passed, 24 failed, 347 cases executed (expected 550)`; all 24 FAIL lines end "(no /mnt/tmp/md-wo/daily-run5/.venv: run scripts/test-setup.sh)"; run 4 gave `550 passed, 0 failed, 550 cases executed (expected 550)`; `.venv/` is git-ignored so a fresh worktree lacks it | review only | daily/20261207/run5/suite-gate-verdict.sh.out, run5/daily-verdict.json; main checkout tmp/daily/20261207/run5-classification.md |
| With a `.venv` in place the same suite executes every case | run 6, same commit | `== 550 passed, 0 failed, 550 cases executed (expected 550)`, `== RESULT PASS` (so the 203 cases that run 5 did not execute were most likely lost to the missing `.venv`; run 5's own file says the reason was not examined) | test | daily/20261207/suite-gate-verdict.sh.out (run 6 copy), run6 files in the main checkout |
| The other suites pass at 0a1f7a1 | run 5 and run 6 | contract-check 974 of 974; loop-skeleton ALL PASS; session-canary 242 cases, 0 failed; release-identity exits 3 ("prerequisite images are missing"), not a failure of the product | test | daily/20261207/scripts-tests.log, suite-*.out |
| The offline regression tests pass at 0a1f7a1 | run 6 pytest offline | `61 passed, 3 deselected in 203.29s`; `RESULT: all 56 regression tests ran and passed` | test | daily/20261207/pytest-offline.out, pytest-offline.xml |
| Run 6 failed on disk space, not on the code | the stack suite output and the executor's note | pytest-stack: `6 failed, 58 passed in 157.66s`; `RESULT: FAILED: 3 of 56 regression tests failed; 3 other checks failed`; the six: test_rg_014_gate_verdict_suite_too_slow, test_gate_verdict_suite_passes, test_script_cases_not_fewer, test_rg_037_low_disk_notice_needs_last_log_line, test_rg_038_tick_log_fields_unregistered, test_loop_skeleton_suite_passes; the loop-skeleton cases failed with "The loop stopped: less than 5 GB of disk space is free"; the executor recorded 3.3 GB free | measurement | daily/20261207/pytest-stack.out (run 6 copy in the main checkout run6/), whats-new line 5 (main checkout tmp/daily/20261207/whats-new.md) |
| The supported setup cannot run offline; the fallback environment copy was accepted | `scripts/test-setup.sh` with PIP_NO_INDEX=1, then `cp -a` of the main `.venv` | "No matching distribution iniconfig==2.3.1"; the copy gave `pytest 9.2.0` and collect-only OK (61 of 64) | measurement | /mnt/tmp/minedefender-tier0/tmp/orders/daily-run6/handover.md |
| The stack was never changed by either run | health check and compose listing | healthz commit ac90511b84c1ef612a10f2faac713f251ca91c16; phase1 services bind 127.0.0.1 only (one customer proxy port 0.0.0.0:20001 is the lan exception) | measurement | run5-classification.md section 4; daily/20261207/compose-ps.txt |

## How to reproduce the proof
Before you start: the failures depend on the machine's state, so they are reproduced by recreating that state, not by a command alone. A detached worktree of the main repository at `0a1f7a1feb9b236d6c6280fe5444746353d9c59b` on ext4; for run 5 no `.venv` (as made by `git worktree add`); for run 6 a `.venv` made by `scripts/test-setup.sh` (or a `cp -a` of the main one) and under 5 GB free on the root disk (3.3 GB at the time). Docker reached as the takeover notes describe; the untracked script `tmp/scripts/daily-build.sh` and `tmp/invite-override.yml` from the integration checkout (not in the archive: they are untracked there; see the executor's tmp/scripts). Do not run it on the live stack folder.

| rows | where | command | what you should see | time | original output |
|---|---|---|---|---|---|
| 1 | the worktree without `.venv` | the daily build as recorded in tmp/daily/20261207/job.txt for run 5 (the command line itself is not recorded there; the entry names the commit, the worktree, "gate not rerun (verdict.json PASS ... copied)", deadline 90 min) | step "scripts/tests: gate-verdict.sh" FAIL, 24 lines "no .../.venv" | run 5 lasted 27 min 17 s | run5/suite-gate-verdict.sh.out |
| 2, 3, 4, 5 | the worktree with `.venv`, from `/mnt/tmp/md-wo/daily-run5` | `timeout 5400 tmp/scripts/daily-build.sh 20261207 tmp/invite-override.yml docker-compose.lan.yml` with `MD_DAILY_NO_TAG=1` (from the run 6 handover) | suites as above, `daily-build: FAIL (failed: pytest-stack)` on a disk under 5 GB; on a disk over 5 GB the stack suite is expected to pass but was not shown | run 6 lasted 35 min 19 s; stages 05:27:36 contract-check, 05:33:56 gate-verdict, 05:35:39 loop-skeleton, 05:54:09 pytest offline, 05:57:33 image build, 05:58:46 stack up, 06:00:17 stack pytest | run6-stdout.log, daily-build.log |
| 6 | main checkout | `scripts/test-setup.sh` with `PIP_NO_INDEX=1` | the "No matching distribution" line | seconds | daily-run6 handover |
| 7 | main checkout | `curl http://127.0.0.1:8000/healthz`; `docker compose ... ps` | commit ac90511 | seconds | run5-classification.md |

## How long it took
Duration of each run, from the evidence only (2026-12-07, Z; load not recorded):
| run or stage | duration | source |
|---|---|---|
| run 5 (04:54:36 to 05:21:53) | 27 min 17 s | run5/daily-verdict.json |
| run 6 (05:27:36 to 06:02:55) | 35 min 19 s | daily-verdict.json |
| run 6, contract-check suite | 6 min 20 s (05:27:36 to 05:33:56) | run6-stdout.log |
| gate-verdict suite | 1 min 43 s (to 05:35:39) | same |
| loop-skeleton / release-identity | 27 s / 2 s | same |
| session-canary suite | 18 min 1 s (05:36:08 to 05:54:09) | same |
| pytest offline (the log says 203.29 s) | 3 min 24 s (05:54:09 to 05:57:33) | same, pytest-offline.out |
| image build / stack up | 1 min 13 s / 1 min 31 s | same |
| pytest with stack (the log says 157.66 s) | 2 min 38 s (06:00:17 to 06:02:55) | same, pytest-stack.out |
| `test-setup.sh` offline, and the health check | not recorded | |

Effort: no commits (a detached worktree). Two runs by two worker sessions (one closing run 5, one running run 6); no QA rounds. Accounting records: 0 gave a tool-call or token number in the handovers read (the run 6 order sets a budget of 35 calls plus 8 grace, which is not a count).

To repeat every recipe in this note once, allow about 1 h 2 min 36 s (both runs); 2 of 4 run times were not recorded.

## What was tried and did not work
- Run 5: no `.venv` in a fresh worktree (an environment the script did not set up); the ARB's note "46 under load" referred to arb-g's own tree (573 cases), not to run 5, which has only four "rust tools" cases and each is a `.venv` miss.
- Run 6: `test-setup.sh` needed a download; the `cp -a` of the main `.venv` was the fallback the ruling allowed and the suite's own start check accepted it. The script gained a setup step before `scripts/tests`.
- Run 6 then started the stack and failed on disk space; the stack was restored to ac90511 with compose services only (restore-build.out, restore-up.out), never `down -v`, never a customer container.

## What is still not proven or open
- Whether run 6's six stack tests pass with enough disk is not shown. The ruling says no run 7 without the owner; the stack stays at ac90511 and the tag `daily-20261207-2` was not made.
- Why run 5 stopped at 347 of 550 cases was not examined; run 6's 550 of 550 suggests the missing `.venv`, but it is an inference.
- The exact command line of run 5 is not recorded, so row 1 has no complete recipe (the failure is explained by the evidence but cannot be rerun from it). Full recipes: 6 of 7 rows; lacking: 1.
- The disk figure 3.3 GB comes from the executor's note, not from a measurement file in the archive.

## What guards it now
Run 6's rule that fewer than all 550 gate-verdict cases executed is a failure of the run, and the ruling that a fresh worktree is set up before anything runs in it (a step added to the untracked daily script; noted in its registry row). The loop's own low-disk stop (RG-037, RG-038 tests) fired as designed.

## The folder on disk
| path | size | what it is | DELETE or KEEP | reason |
|---|---|---|---|---|
| /mnt/tmp/md-wo/daily-run5 (source, .git link) | small | detached worktree, HEAD ac90511 | KEEP | a run 7 needs the owner's word and would reuse it; holds a 0600 copy of .env (not read, not archived; path /mnt/tmp/md-wo/daily-run5/.env) |
| daily-run5/target | 2.6 GB | compiled output | DELETE | rebuildable |
| daily-run5/.venv | 28 MB | copied test environment | KEEP | needed for run 7 |
| daily-run5/tmp/daily | 846 MB | run files; 423 MB is `run5/` (run 5 files moved here by run 6) and 423 MB is `contract-check/home` (a loop home) | DELETE | the small text results are in the scratch-logs archive (57 MB, 41,672 files) and the originals in /mnt/tmp/minedefender-tier0/tmp/daily/20261207/run5 and run6 |
| daily-run5/tmp/dockercfg, loop-skeleton, pytest-scratch, regression-lan-scratch, invite-override.yml, scripts | about 17 MB | run scratch | DELETE | dockercfg may hold credentials (not archived); the rest is regenerated |

## Goal relationship
A daily build that fails for a known infrastructure reason, and says so, keeps the stack on the last good commit and does not hide a real regression behind noise. These two runs proved the failures were environmental; they did not prove the F20261205-4 commit on the stack.
