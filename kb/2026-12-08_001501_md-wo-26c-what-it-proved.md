---
type: Finding Log
title: "Order 26c: a clean run of the regression suite no longer reports a false failure under load, inside a written envelope"
description: "What work order 26c proved about the suite's false failures (load, quoting, long paths), what failed on the way, and what now guards it. Written so the proof need not be repeated."
tags: [tier-0, md-wo, proof, wo-26c, regression-suite, load, false-failure, rg-045, rg-014, envelope]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T20:15:01Z }
sources:
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/26c-evidence.tar.gz
    title: "The order's evidence folder as it stood on 2026-12-08"
  - id: scratch
    resource: /opt/git/minedefender-tier0/archive/md-wo/26c-scratch-logs.tar.gz
    title: "Small text results of the large scratch folders (c3-proof, c4-proof, load, c1/c2 load runs)"
  - id: scripts
    resource: /opt/git/minedefender-tier0/archive/md-wo/26c-tmp-scripts.tar.gz
    title: "The builder's harness scripts (tmp/scripts), including 26c-load.sh"
  - id: register
    resource: docs/regression-register.md
    title: "Rows RG-045 and RG-014 (reworded by this order)"
  - id: questions
    resource: docs/build-questions.md
    title: "Escalation E-09 (the envelope)"
  - id: takeover
    resource: kb/2026-12-05_082652_takeover-notes-for-the-next-architect.md
    title: "Lesson: no test may pass or fail by machine load"
---

# Order 26c: a clean run of the regression suite no longer reports a false failure under load, inside a written envelope

## What the order was
Goal: a clean run of the regression suite never reports a failure that is not a defect. Two causes were known: A, the "same results" cases of `scripts/tests/gate-verdict.sh` failed when other suite runs loaded the machine; B, the "SIGINT during the second regression test" case was timed by the clock. Three small points came with it: F11-3 (starting the wrapper through bash printed a stray line), F3-1 and F3-2 (two steering-file rules from order 26b). No retries were allowed (order.md).
- Branch `wo/26c`, from integration `38ff35fadee7657491836f8546e90889df3abc01`. Final commit `e5570d4a922e62ad7927ceecaa51f0d77457236b`. Merge into integration: `4b34902088290280700df64aff4d0d04d5248cc3`.
- QA: four rounds. Round 1 FAIL (lowest 9.0, B2), round 2 FAIL (9.6, B3), round 3 FAIL (9.0, B2), round 4 PASS, all eight items 10.0 (`orders/26c/qa/verdict-r1..r4.json`).
- The builder ran out of tool budget; the first report was written by a second agent from the evidence (report.md, first lines).

## What it proved

These are results of running code and tests on the cases tried, not formal proofs; the column says what kind each is.

| Claim | How it was shown | The numbers | Evidence file in the archive | Kind of evidence |
|---|---|---|---|---|
| Cause A: pytest's summary line is 10 characters longer from 60 s on, so identical results "differed" | Read the code, then a measured load run; RG-045 applies the comparison's sed program to a 39.50 s and a 60.07 s "17 passed" line | 14 failed cases in 6 runs before; every compared output said "17 passed" | `orders/26c/cause.md`, `orders/26c/load-proof.txt` | red then green |
| The fix holds under load | 6 gate-verdict.sh runs side by side with busy loops, before and after | Before (38ff35f, 32 loops, load max 144.08): 6 of 6 failed. After (f70de81, 8 loops, load max 114.88): 0 of 6. pytest.sh, 8 loops, load max 75.40: 0 of 3 | `orders/26c/load-proof.txt`, `orders/26c/c1/load-proof.txt` | measurement |
| RG-014's fixed 900 s limit was wrong; a limit per executed case is stable | Measured processor seconds per case on quiet and loaded machines | 1.19 to 1.79 s per case (worst/best 1.50); limit 3.0 s per case, margin 1.68; QA's old-limit failures 926.6, 935.0, 930.0 s | `orders/26c/report.md` (round 1), `orders/26c/qa/verdict-r1.json` | measurement |
| Cause B (SIGINT timed by clock) was removed | NOT reproduced (0 of 6 loaded runs); fixed by marker and checked by RG-045's structure test | SIGINT case now waits for a marker; ceiling 600 s with `--foreground` | `orders/26c/cause.md`, `orders/26c/clock-audit.txt` | review only |
| Every clock use in both script suites is tagged and audited | Static audit, held by RG-045 | 23 lines: 6 converted to a marker, 8 hang ceiling only, 3 required time, 6 not a clock | `orders/26c/clock-audit.txt` | test |
| F11-3, F3-1, F3-2 closed | Red first on the unfixed scripts, then green | F11-3 red: exit 1 with `scripts/pytest.sh: line 4: _md_stop: ...`; F3-1 red: exit 0 `PARTIAL 4 of 45`; F3-2 red: CRLF copy not refused | `orders/26c/red.json` | red then green |
| A clean run holds inside a written envelope: checkout path at most 200 bytes, scratch checkouts at most 240, listed characters only | Proof runs per side of the envelope at e5570d4; QA repeated them | E4: 6 of 6 gate-verdict.sh (load max 135), 6 of 6 loop-skeleton.sh (max 52), 3 of 3 pytest.sh with 64 loops (max 113); 201-byte checkout refused with exit 2 | `orders/26c/c4/envelope-proof.txt`, `orders/26c/qa/verdict-r4.json` | measurement |
| Gate PASS at the final commit | `scripts/verify.sh`, six steps | status PASS, tree_clean true, no Rust flake; suite 539 cases, floor 539 | `orders/26c/gate/c4/run1/verdict.json`, `orders/26c/gate/latest.json` (the latter is for f70de81: build 47 s, clippy 101 s, test 168 s, regression 131 s) | test |

## How to reproduce the proof
Before you start: a checkout on a POSIX disk (ext4) with a real path of at most 200 bytes; run `scripts/test-setup.sh` once in the checkout (it makes the `.venv` pytest needs); the Rust tools under the passwd home's `.cargo`; no stack needed; free disk of several GB per scratch clone (the load runs used about 5 GB each); the harness script is in `26c-tmp-scripts.tar.gz` (`scripts/26c-load.sh`). Do not run it on a machine you need.

| Row | Where | Command and folder | What you should see | Time and load | Original output |
|---|---|---|---|---|---|
| Load before/after | branch `wo/26c`; before `38ff35fadee7657491836f8546e90889df3abc01`, after `f70de81d63c7e2f148d1896d3d2c251f43a2094c` | `tmp/scripts/26c-load.sh OUT 32 6 gv 38ff35f` (before) and `... OUT 8 6 gv f70de81` (after), from the worktree root; mode `pytest` for pytest.sh. The exact arguments of the recorded run were not written down; this is the script's documented usage | before `RUNS FAILED: 6 of 6`, each ending `== RESULT FAIL`; after `RUNS FAILED: 0 of 6`, `== RESULT PASS`; pytest `RESULT: all 45 regression tests ran and passed` | 15 s load samples; max 144.08 / 114.88 / 75.40 | `orders/26c/load-proof.txt` |
| RG-014 per case | `a4028411d0197abd7ae45cd939d76be3a2c77091` | `scripts/pytest.sh -m "not stack"` from the root | `RESULT: all 45 regression tests ran and passed`; the test writes `tmp/pytest-scratch/rg014-measure.txt` (1.612 s per case alone; 1.74 to 1.79 under 32 loops) | 855 to 935 s of processor time for 523 cases | `orders/26c/c1/load-proof.txt`, `orders/26c/report.md` |
| Red: RG-045, F11-3, F3-1, F3-2 | red at `ee292a64c7db6f11b58e4963094bcedfc5e5bc9b` (tests only) and `fdea05bdc9e9bfcbd3e9184a8f9300dda32332e0`; green at `f70de81...` | `tmp/scripts/26c-red.sh OUT BASE TESTS FIX` (usage in its header) | the four red lines quoted in the table above | not recorded | `orders/26c/red.json` (its logs were in `tmp/red`, 49 MB, not archived whole) |
| Envelope | `e5570d4a922e62ad7927ceecaa51f0d77457236b` | `nohup setsid tmp/scripts/26c-c4-chain.sh <tests commit 067ef2833415f4c2c5184984d46bf4fd3fd88c99> > tmp/c4-chain.out 2>&1 &` (header of the script); red first: gate-verdict.sh at 067ef28 | red: 3 envelope cases FAIL, `RESULT FAIL`; green: table rows `1 of 1`, `6 of 6`, `3 of 3`; E1b: `... it is 201 bytes long, the limit is 200`, exit 2 | chain 17:40 to 18:21Z on 2026-12-05 | `orders/26c/c4/envelope-proof.txt`; run logs in `26c-scratch-logs.tar.gz` under `c4-proof/` |
| Gate | `e5570d4...` | `scripts/verify.sh` from the root | `status PASS`, six steps PASS, `tree_clean true` | a few minutes | `orders/26c/gate/c4/run1/verdict.json` |
Rows without a full recipe: cause B (never reproduced, so there is no red run), the clock audit count (a static count; read the file), and the exact arguments of the recorded load runs. They are listed again below.

## How long it took
Run time per recipe row (from the evidence only; local clock is UTC+4):
| Row | Run time | Load | Source |
|---|---|---|---|
| Load before/after | 750 s for the three batches, derived: 18 + 15 + 17 load samples at the 15 s interval of `load.txt` | load max 144.08, 114.88, 75.40 | `orders/26c/load-proof.txt` |
| RG-014 per case | not recorded for `scripts/pytest.sh`; its processor time was 649.9 s on a quiet machine, and one gate-verdict.sh run had 214 s of clock time at 32 busy loops | quiet / 32 loops | `orders/26c/report.md` (round 1) |
| Red demonstrations | not recorded (only the SIGINT mutants: 31 to 36 s each) | not recorded | `orders/26c/report.md` (round 2) |
| Envelope | 2460 s (chain 17:40 to 18:21Z) | 3 to 135 | `orders/26c/c4/envelope-proof.txt` |
| Gate at e5570d4 | 205 s (18:18:08Z to 18:21:33Z) | not recorded | `orders/26c/gate/c4/run1/verdict.json` |

Effort of the whole order: branch commits from 2026-12-05 15:27:33 to 21:38:35 (+04:00), 6 h 11 min, 17 commits (`git log` of the range from the merge's first parent to `e5570d4`). Builder sessions: 5 (round 0 and four correction rounds); QA rounds: 4. Tool calls: three numbers (QA round 1: 31, round 2: about 29, round 3: about 47) sum to about 107; QA round 4 gave "the run chain plus 14 calls" with no total; the builder's own calls were not recorded (`order.md` gives only the budgets 40 + 8 and 26 + 6). Tokens: no record gave a number (0 of 4 records).

To repeat every recipe in this note once, allow about 57 minutes (3415 s); 2 of 5 run times were not recorded.

## What was tried and did not work
- Round 1, F1: the fixed 900 s processor limit failed 3 of 3 under 32 loops (926.6, 935.0, 930.0 s). Replaced by 3.0 s per executed case, measured first (architect's ruling).
- Round 1: a first draft of the new test crashed with FileNotFoundError on a fresh clone (folder missing); fixed in a402841. The SIGINT case also ended `exit 130` because `timeout` without `--foreground` signalled pytest twice.
- Round 2, F2-1..F2-4: RG-045 did not read the value of loop-skeleton e2's 60 s ceiling; a group-wide SIGINT case was added; the measured range was restated.
- Round 3 (E-09): a path with a space broke 16 rust-tools cases. The builder then fixed classes (one quoting helper, a path guard, a check that every planted object exists). Its own 240-byte limit was found false: scratch checkouts sit up to 36 bytes deeper than the checkout, so a clean run failed from a checkout over 204 bytes.
- Round 4 (registry revision 51): limit 200 bytes for a checkout, 240 for the suite's own scratch checkouts, recognised by their place.
- The escalation row E-09 records why: "a clean run never reports a failure" named no conditions, so each round proved the conditions tried and the next found another.

## What is still not proven or open
- Cause B was reasoned from the code and an earlier probe, never reproduced.
- Load proofs use different loads before (32 loops) and after (8 loops); a clean result under one load is not proof for every load (report.md).
- From a checkout over about 170 bytes no 200-byte path fits under its `tmp/`, so the 200-byte case runs in a fallback form there (report.md, round 4).
- Longer unguarded fixture paths (246 and 259 bytes) exist where no guarded script starts; they are not judged.
- The exact load-harness arguments of the recorded runs were not saved.

## What guards it now
- RG-045 (`tests/regression/test_gate.py::test_rg_045_clean_run_failed_under_load`): static, needs no load; fails on an untagged clock line, a lowered tagged minimum, an untagged elapsed-time comparison, a SIGINT case without marker, `--foreground` or a 600 s ceiling.
- RG-014 (reworded): fails above 3.0 s of processor time per executed case, or if the case-count line is missing or below the floor.
- `scripts/tests/gate-verdict.sh`: 539 cases (section_envelope, F11-3, F3-1, F3-2 cases); floor `script_cases.gate-verdict` 539 in `ops/gate/test-floor.json`.
- Mutations proving the guards bite: `orders/26c/c3/rg045-red.txt`, `orders/26c/c2/sigint-group-red.txt`.

## The folder on disk
Worktree `/mnt/tmp/md-wo/26c`; `tmp/` is 64 GB.
| Path | Size | What it is | Verdict | Reason |
|---|---|---|---|---|
| `tmp/orders`, `tmp/verify` | 3.0 M, 468 K | the order's evidence and gate runs | DELETE | archived whole in `26c-evidence.tar.gz` |
| `tmp/c3-proof`, `tmp/c3-proof2` | 22 G, 2.1 G | envelope proof clones and run logs (round 3) | DELETE | logs in `26c-scratch-logs.tar.gz`; table in `c3/envelope-proof.txt` |
| `tmp/c4-proof` | 20 G | envelope proof clones (round 4); `summary.txt`, `scratch.txt` | DELETE | results in the scratch archive and `c4/envelope-proof.txt` |
| `tmp/load` | 5.3 G | before/after clones for `load-proof.txt` | DELETE | its logs are archived |
| `tmp/c2-loadP`, `c1-proof-pytest`, `c1-proof2-pytest` | 4.9 G each | pytest.sh load runs of rounds 1 and 2 | DELETE | `c1.log`..`c3.log`, `load.txt` archived |
| `tmp/c1-measure` | 272 M | RG-014 measurements | DELETE | `measure.txt` and logs archived |
| `tmp/c2-loadS`, `c2-loadG`, `c1-proof-gv`, `c1-proof2-gv`, `red`, `c3-red`, `c1-red` | 164 M to 17 M | skeleton, gate-verdict and red clones | DELETE | text results archived; red.json quotes them |
| `tmp/scripts` | 124 K | harness (`26c-load.sh`, `26c-red.sh`, chains) | KEEP | the commands to rerun the proof; also in `26c-tmp-scripts.tar.gz` |
| `.venv` | 28 M | pytest environment | DELETE | rebuilt by `scripts/test-setup.sh` |
| rest of the worktree | 17 M | branch `wo/26c`, merged | DELETE | merged into integration |

## Goal relationship
This order lets the owner trust the single front-door check (`scripts/pytest.sh`) on a busy machine, so a red result means a defect and not load. It serves the loop's rule that no test may pass or fail by machine load.
