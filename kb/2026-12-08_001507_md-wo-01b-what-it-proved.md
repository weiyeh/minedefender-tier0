---
type: Finding Log
title: "Order 01b: the gate no longer fails with 'Argument list too long' when the workspace has many tests (RG-050)"
description: "What work order 01b proved: the gate passed the whole test record to jq as one argument, which Linux refuses at 131072 bytes; the record now goes through a file, and a test stops the pattern coming back."
tags: [tier-0, md-wo, proof, wo-01b, gate, verify-sh, jq, argument-limit, rg-050]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T20:15:07Z }
sources:
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/01b-evidence.tar.gz
    title: "The order's evidence folder as it stood on 2026-12-08"
  - id: scripts
    resource: /opt/git/minedefender-tier0/archive/md-wo/01b-tmp-scripts.tar.gz
    title: "The builder's scripts (tmp/scripts)"
  - id: register
    resource: docs/regression-register.md
    title: "Row RG-050 (renumbered from 051 at merge)"
---

# Order 01b: the gate no longer fails with "Argument list too long" when the workspace has many tests (RG-050)

## What the order was
The gate failed on the feedback order F20261205-4 branch with `/usr/bin/jq: Argument list too long`. The order: find the cause, fix it in `scripts/verify.sh` without changing any verdict, add cases to `scripts/tests/gate-verdict.sh`, a regression row RG-050 with its test in `tests/regression/test_gate.py`, and raise two floor counts. Only those files were authorised (order.md). No push, no remote.
- Branch `wo/01b` from integration `afb1786eaa8588b1270945aa1482c5f26125933e`. Commits: `ef4b4ad0eab085a341b792c6d87cf925ac45cd0f` (cases, red), `4ccd6cde372380b808094e517a71f1f9e4d2bd62` (fix), `91346c7725952870bfe0773167dfc2a5869ed5e6` (RG-050 row, test, floor). Final `f909c6785d595c3acaeac8a6cbcb3fe64e02f216`. Merge: `89204711eddd36c2c16f47c055ae0281143a355c`.
- QA: one round, PASS (B4 9.8, B6 9.8, the rest 10.0): `orders/01b/qa/verdict.json`. QA's two minor findings: the new run-folder name `.jqv.XXXXXX` had no row in `docs/naming-conventions.md`; the bounded list is keyed by expression text, not call site.

## What it proved
These are results of running code and tests on the cases tried, not formal proofs; the column says what kind each is.

| Claim | How it was shown | The numbers | Evidence file in the archive | Kind of evidence |
|---|---|---|---|---|
| Cause: `write_artifact` gave the step's whole evidence to jq as one argument; Linux refuses one argument of 131072 bytes or more | measured on three commits | 4b34902: 564 tests, 119750 bytes. afb1786: 614 tests, 130085 bytes (987 bytes of room). 02fa270: 620 tests, 131278 bytes (207 over) | `orders/01b/report.md` (Cause), `orders/01b/headroom-measured.txt` | measurement |
| The new cases fail on the old script and pass on the fix | the new suite against afb1786's `verify.sh` | 541 passed, 9 failed of 550, all 9 quoting `Argument list too long` | `orders/01b/red.json`, `orders/01b/gv-base-run.txt`, `orders/01b/gv-fix-run.txt` | red then green |
| Evidence of any size works: 3000 test names (over 128 KiB), and two names of 140008 characters each | gate-verdict cases | record written, 3001 entries, all later steps ran | `orders/01b/final-gate-verdict.txt` | test |
| Normal runs are byte-identical to before; all 539 earlier cases are unchanged and pass | a case compares verdict, tests and step records of a stand-in run with texts recorded from afb1786 (times and names masked) | passes on both scripts; `changed-cases.txt`: none | `orders/01b/report.md` (Byte-identical), `orders/01b/changed-cases.txt` | test |
| The failing branch is cured: the gate's test step passes on a scratch merge of 01b and F20261205-4 | scratch clone, argument logger | test step PASS, 620 tests, record 140482 bytes written, evidence 131278 bytes | `orders/01b/scratch-merge/03-test.json` | measurement |
| No unbounded value reaches `jq` as an argument; the test catches a planted one | static check `RG050_BOUNDED`; QA planted four forms | control `[]`; planted `--argjson x "$big"`, the restored `--argjson ev "${11}"`, a mid-line `--arg` and a continuation line all caught | `orders/01b/qa/plant/plant-result.json` | planted attack |
| The limit itself: jq with a 178101-byte argument fails; the new helper `jqv` does not | QA | `--argjson`: exit 126, Argument list too long; `jqv --jsonv/--textv`: exit 0; largest jq argument 10383 bytes and does not grow with tests | `orders/01b/qa/e2big/result.txt`, `orders/01b/headroom.txt` | measurement |
| RG-050 test red on the old script, green on the fix | scratch clone with afb1786's `verify.sh`; QA repeated | red: `FAILED tests/regression/test_gate.py::test_rg_050_gate_failed_with_argument_list_too_long`; QA: 541 passed 9 failed | `orders/01b/red-rg050.txt`, `orders/01b/qa/red.log` | red then green |
| Gate PASS at the final commit | `scripts/verify.sh`, six steps; gate-verdict | PASS, run 20261206T130205Z; gate-verdict 550 passed, 0 failed (expected 550) | `orders/01b/gate/latest.json`, `orders/01b/final-gate-verdict.txt` | test |

## How to reproduce the proof
Before you start: ext4 checkout; `scripts/test-setup.sh` once (the RG-050 test uses pytest); Rust tools on PATH; no stack; the red runs need a scratch clone (the builder used `tmp/red`) with `scripts/verify.sh` replaced by afb1786's copy (`git show afb1786eaa8588b1270945aa1482c5f26125933e:scripts/verify.sh`). The build cache is large: this worktree's `target` is 9.3 GB.
| Row | Where | Command and folder | What you should see | Time and load | Original output |
|---|---|---|---|---|---|
| Cases red on the base | tests at `ef4b4ad0eab085a341b792c6d87cf925ac45cd0f` with afb1786's `verify.sh` | `scripts/tests/gate-verdict.sh` from the root of a scratch clone (the old `verify.sh` is given as the script under test as in order 01) | `== 541 passed, 9 failed, 550 cases executed (expected 550)`, `== RESULT FAIL` | not recorded | `orders/01b/red.json` |
| Cases green | `f909c6785d595c3acaeac8a6cbcb3fe64e02f216` (branch `wo/01b`) | `scripts/tests/gate-verdict.sh` | `550 passed, 0 failed, 550 executed (expected 550)`, `RESULT PASS` | not recorded here | `orders/01b/final-gate-verdict.txt` |
| RG-050 red | afb1786's `verify.sh` in a scratch clone of f909c67 | `scripts/pytest.sh -m "not stack"` selected to the one test (output shows `collected 57 items / 56 deselected / 1 selected`); the exact command line is not in the file | `FAILED ...test_rg_050_gate_failed_with_argument_list_too_long` | not recorded | `orders/01b/red-rg050.txt` |
| Gate | `f909c67...` | `scripts/verify.sh` from the root on a clean tree | `status PASS`, six steps, `tree_clean true` | not recorded for the PASS run; the first run (20261206T125653Z) failed only the test step on `md-hosting tests::mgmt_passthrough_box_down_is_502_without_identifiers` (401 for 502), a load flake in code 01b does not touch | `orders/01b/gate/run-2/`, `orders/01b/gate/run-1-03-test.log` |
| Scratch merge | merge of `f909c67` with `wo/f20261205-4` (02fa270), scratch commit a70ca9b | `scripts/verify.sh` under the argument logger in a scratch clone | test step PASS, 620 tests | not recorded | `orders/01b/scratch-merge/03-test.json` |
The exact command for the RG-050 red run and the time of each run were not recorded; those two facts are under "not proven".

## How long it took
Run time per recipe row (from the evidence only; local clock is UTC+4):
| Row | Run time | Load | Source |
|---|---|---|---|
| Cases red on the base | not recorded | not recorded | |
| Cases green | not recorded | not recorded | `orders/01b/final-gate-verdict.txt` |
| RG-050 red | not recorded | not recorded | `orders/01b/red-rg050.txt` |
| Gate at f909c67 | 335 s (13:02:05Z to 13:07:40Z, run 2) | not recorded | `orders/01b/gate/latest.json` |
| Scratch merge | not recorded | not recorded | |

Effort of the whole order: branch commits from 2026-12-06 08:09:18 to 08:20:58 (+04:00), 11 min 40 s, 4 commits. Builder sessions: 1; QA rounds: 1. Tool calls and tokens: no record gave a number (0 records).

To repeat every recipe in this note once, allow about 6 minutes (335 s); 4 of 5 run times were not recorded.

## What was tried and did not work
- The evidence records no earlier rejected fix for the main defect. 18 calls in `verify.sh` took a value as one `--arg` or `--argjson`; all were moved to files by one helper `jqv` (`--slurpfile` and `--rawfile` from a mode-600 file in a mode-700 `.jqv.XXXXXX` folder).
- `git_dirty_list` passes one `--exclude=<pattern>` per committed ignore pattern; changing it to `--exclude-from` would change git's pattern precedence, so it was left alone (14 patterns today).
- The scratch merge's regression step FAILED with "two tests for RG-050" because both branches added a row with that number; the 48 failing gate-verdict cases came from that clash, not from 01b. The head scratch run at f909c67 passed every step. The merge step of the other branch renumbers its row.
- The chain's first gate run failed on an unrelated load flake and was rerun once, as the rule says.

## What is still not proven or open
- If the gate is killed while jq runs, a `.jqv.*` folder can stay in the run folder.
- An empty `--jsonv` value is exit 5 with a plain message (was exit 2 from jq); every caller only tests success or failure.
- The exact RG-050 red command and the run times are not recorded.
- `--argjson`-style limits elsewhere (other programs started by the gate) were checked by reading only: the gate starts only `scripts/pytest.sh` with fixed arguments.

## What guards it now
- `tests/regression/test_gate.py::test_rg_050_gate_failed_with_argument_list_too_long` (needs the 11 gate-verdict cases and checks `verify.sh` statically against the bounded list).
- `scripts/tests/gate-verdict.sh` (550 cases at this order's end); floor `regression_tests` 50 and `script_cases.gate-verdict` 550 in `ops/gate/test-floor.json`.
- Row RG-050 in `docs/regression-register.md`.

## The folder on disk
Worktree `/mnt/tmp/md-wo/01b`; `tmp/` is 19 MB; the worktree's `target` is 9.3 GB.
| Path | Size | What it is | Verdict | Reason |
|---|---|---|---|---|
| `target` | 9.3 G | Rust build cache of this worktree | DELETE | rebuilt by cargo; no result lives there (not archived by design) |
| `tmp/orders`, `tmp/verify` | 2.8 M, 1.3 M | evidence and gate runs | DELETE | archived in `01b-evidence.tar.gz` |
| `tmp/pytest-scratch`, `tmp/loop-skeleton` | small | scratch of the suite | DELETE | nothing cited |
| `tmp/scripts` | 44 K | builder scripts (the argument logger) | KEEP | how the logger was built; also in `01b-tmp-scripts.tar.gz` |
| `.venv` | 28 M | pytest environment | DELETE | rebuilt by `scripts/test-setup.sh` |

## Goal relationship
This order stopped the gate from failing because the product grew, not because it was broken. It serves the aim of a gate whose red result always means a defect.
