---
type: Finding Log
title: "Order 26b: the regression suite can run named Rust tests of the product under one controlled rule (RG-041 to RG-044)"
description: "What work order 26b proved: a fixture rust_tests that runs product tests in a fixed environment, four product defects guarded by it, and a refusal of anything outside the repository that could steer cargo."
tags: [tier-0, md-wo, proof, wo-26b, regression-suite, rust-tests, rg-041, rg-042, rg-043, rg-044, steering-files]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T20:15:03Z }
sources:
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/26b-evidence.tar.gz
    title: "The order's evidence folder as it stood on 2026-12-08"
  - id: scratch
    resource: /opt/git/minedefender-tier0/archive/md-wo/26b-scratch-logs.tar.gz
    title: "Small text results of c1-scratch and the QA scratch folders"
  - id: scripts
    resource: /opt/git/minedefender-tier0/archive/md-wo/26b-tmp-scripts.tar.gz
    title: "The builder's scripts (tmp/scripts)"
  - id: register
    resource: docs/regression-register.md
    title: "Rows RG-041 to RG-044 and the register's rule 8"
---

# Order 26b: the regression suite can run named Rust tests of the product under one controlled rule (RG-041 to RG-044)

## What the order was
Give the regression suite one controlled way to run named Rust tests of the product: the fixture `rust_tests`, using cargo found by the gate's rule, one cargo run per package per session. Use it for four portal defects (RG-041 to RG-044, feedback F20261205-1 and F20261205-2), add register rows, raise the floor `regression_tests` from 40 to 44, add gate-verdict cases for the wrapper's environment handling and write plain wording for a failure line (order.md).
- Branch `wo/26b` from integration `bc02fbffd7efd4f5b66b0a371c3ca2e9748bde5b`. Final commit `1a9da7f9e87a14cecf9d9297ad7dabbcf08bf250`. Merge: `114df9bb4f4b21c33255ab4d3e5d8c87529f09b2`.
- QA: three rounds. Round 1 FAIL at eadf2ad (lowest 7.0). Round 2 FAIL at 3ae711b (lowest 9.6). Round 3 PASS at 1a9da7f (lowest 9.8): `orders/26b/qa/verdict-r1..r3.json`.
- The promise, as ruled in registry revisions 46 and 48: started directly, `scripts/pytest.sh` gives an honest result whatever the caller exported and whatever files exist outside the repository and outside the user's home configuration; inside the repository only tracked, unmodified files may steer the Rust tools.

## What it proved
These are results of running code and tests on the cases tried, not formal proofs; the column says what kind each is.

| Claim | How it was shown | The numbers | Evidence file in the archive | Kind of evidence |
|---|---|---|---|---|
| RG-041 (invite codes), RG-042 (page answers any status), RG-043 (redirects under any host name), RG-044 (returning customer with a pending payment) are each guarded by a Rust test | each fix was undone in a scratch copy; only its own row failed, the other three passed; green passed 4 | red closing line `FAILED 1 of 44`; green passed 4 | `orders/26b/red.json`, `orders/26b/red-summary.txt`, `orders/26b/red/RG-04n.diff`, `red/RG-04n-red.txt` | red then green |
| The suite runs and ends clean at the final commit | own run and the gate's step 06 | `RESULT: all 44 regression tests ran and passed` | `orders/26b/gate/regression-closing-line.txt`, `orders/26b/c2/suite-run1.txt` (172 s) | test |
| A steering file above the repository (toolchain file, `.cargo/config`, any type, link or folder) makes every product row fail with a plain line and cargo is not called | QA's reproductions of false passes | all four reproductions `FAILED 4 of 44` with the plain line, fake cargo called 0 times; control: `FAILED RG-042 ... Came back` | `orders/26b/c1/qa-f1-reproductions.txt`, `orders/26b/c2/qa-repro.txt` | planted attack |
| A tracked steering file changed under `assume-unchanged` or `skip-worktree`, a committed link to an outside file, and a checkout without its own `.git` are refused | the same, round 2 | `FAILED 4 of 44`, fake called 0 | `orders/26b/c2/qa-repro-fp2-*.out`, `qa-repro-fp3-*.out`, `qa-repro-fp4-*.out` | planted attack |
| The new gate-verdict cases can fail | tests first against the old code | 508 of 516 pass, the 8 new non-control cases red; green 516/516 in 135 s | `orders/26b/c2/red-gate-verdict-tests-first.txt`, `orders/26b/c2/gate-verdict-run1.txt` | red then green |
| An environment name beginning CARGO_ or RUST can no longer steer cargo | a probe case, red by mutation | 506 passed, 1 failed (this case) with the guard removed | `orders/26b/c1/f5-mutation-gate-verdict.txt` | red then green |
| Timings | repeated runs | cold first build of md-portal tests 97 s (117 s at load 65 to 73); warm suite 195 s at load 49 to 60; cold clone, full offline suite 307 s at load 56 to 60 | `orders/26b/cold-build.txt`, `orders/26b/c1/cold-run.txt`, `orders/26b/c1/suite-cold.txt` | measurement |
| Gate PASS at the final commit | `scripts/verify.sh` | PASS, six steps, tree clean, run 20261205T100108Z | `orders/26b/gate/latest.json` | test |

## How to reproduce the proof
Before you start: a checkout on ext4; `scripts/test-setup.sh` once; the passwd home must hold `.cargo/bin/rustup` and `.rustup/toolchains` (the wrapper refuses to run without them); no `rust-toolchain*` or `.cargo/config*` in any folder above the checkout except the home's own `.cargo/config`; no stack needed; a cold build needs about 2 GB of `target`.
| Row | Where | Command and folder | What you should see | Time and load | Original output |
|---|---|---|---|---|---|
| Four rows red then green | red at `bc02fbffd7efd4f5b66b0a371c3ca2e9748bde5b` plus each `red/RG-04n.diff` applied in a scratch copy; green at `eadf2ad2a5022672930b8e45aaf70f28ca9d9f8d` (or later) | `scripts/pytest.sh -m "not stack"` in the scratch copy; the mutations are quoted in report.md "Rows" (route removed, `swap:false`, stub checkout url, `home_for` never finds the row) | red `RESULT: FAILED 1 of 44`; green `all 44 ... passed` | not recorded per run | `orders/26b/red/`, `orders/26b/red-summary.txt` |
| Suite, cold | `3ae711b232e16468167c94dee719599a4a49ffd5`, fresh clone, no `target/` | `scripts/pytest.sh -m "not stack"` from the root | `RESULT: all 44 regression tests ran and passed` | 307 s, load 56 to 60 | `orders/26b/c1/cold-run.txt` |
| gate-verdict | `1a9da7f9e87a14cecf9d9297ad7dabbcf08bf250` | `scripts/tests/gate-verdict.sh` from the root | 516 of 516 | 135 s (run at 3ae711b-era code: `fec7aab3043b087e86d87174fd9544524cd7d1da` holds the tests-first red) | `orders/26b/c2/gate-verdict-run1.txt` |
| Steering-file attacks | `1a9da7f...` | the QA script `qa26b-r1-cases.sh` and its round 2 sibling; where they live is not recorded in the evidence read, only their outputs | `FAILED 4 of 44`, fake called 0 | not recorded | `orders/26b/c2/qa-repro.txt` |
| Gate | `1a9da7f...` | `scripts/verify.sh` from the root | PASS, six steps | 294 s (round 1 gate; round 2 time not read) | `orders/26b/gate/latest.json` |
Row 4 has outputs but no recorded command location; it is repeated under "not proven".

## How long it took
Run time per recipe row (from the evidence only; local clock is UTC+4):
| Row | Run time | Load | Source |
|---|---|---|---|
| Four rows red then green | not recorded per run | not recorded | `orders/26b/red-summary.txt` |
| Suite, cold | 307 s | 56 to 60 | `orders/26b/c1/cold-run.txt` |
| gate-verdict | 135 s | not recorded | `orders/26b/c2/gate-verdict-run1.txt` |
| Steering-file attacks | not recorded | not recorded | |
| Gate at 1a9da7f | 302 s (10:01:08Z to 10:06:10Z) | not recorded | `orders/26b/gate/verdict.json` |

Effort of the whole order: branch commits from 2026-12-05 10:28:00 to 13:51:40 (+04:00), 3 h 24 min, 6 commits. Builder sessions: 3 (round 0 and two correction rounds); QA rounds: 3. Tool calls: four numbers (builder round 0: about 41; QA round 1: 36, round 2: about 46, round 3: about 30) sum to about 153; the correction rounds' own calls were not recorded. Tokens: no number (the builder gave a context size of about 110k, which is not tokens used).

To repeat every recipe in this note once, allow about 12 minutes (744 s); 2 of 5 run times were not recorded.

## What was tried and did not work
- Round 1 (QA FAIL, lowest 7.0): the first design trusted `<home>/.cargo/bin/cargo` found by `getent passwd`, but did not refuse steering files; QA made 4 false passes. F3: a 291 s ceiling was reachable under load; replaced by 3600 s. The fix added a refusal of steering files in every ancestor folder, cargo from `rustup which` run directly with `RUSTC`, `RUSTDOC`, and a clean PATH.
- Round 1 also: Cargo 1.99.1 refuses an empty runner in every form, so runners rest on the refusal (facts 12).
- Round 2 (lowest 9.6): an empty `MD_CARGO` needed its own sentence; F2-4(a) was stopped as the order said: stand-in checkouts must live under the worktree, so a shorter walk was not allowed. The wrapper now also drops `LD_*` and `GCONV_PATH` (hygiene, not a defence).
- Escalation in report.md: the gate itself still runs plain `cargo` from PATH for build, clippy and test; whether it should adopt the same rule was left to the architect.
- Gate runs: run 1 of round 1 failed only at `audit_chain_and_anchor.feature:62` (known flake); the existing SIGINT case failed once under load 49 (fixed in order 26c).

## What is still not proven or open
- A library loaded by `LD_PRELOAD` from a file the user owns is not closed; the header says so.
- pytest trims the `FAILED <node>` line to the terminal width, so at 80 columns only the node id shows; the plain `RG-nnn` line is the first line of the failure text.
- "Failed at / passes at" dates: the daily commit the owner used could not be pinned (d83344f already contains 891800f).
- The QA attack scripts' location is not recorded.
- The gate's own build, clippy and test steps use the PATH cargo.

## What guards it now
- `tests/regression/test_portal.py` (4 tests, RG-041 to RG-044), the fixture `rust_tests` in `tests/regression/conftest.py`, floor `regression_tests` 44 (later raised).
- `scripts/tests/gate-verdict.sh`: sections 14 to 17 ("rust tools (order 26b ...)" cases): 516 cases at the end of this order.
- RG-041..044 in `docs/regression-register.md`, rule 8 of the register.
- Order 26c's envelope guard must keep these cases passing from a path with a space.

## The folder on disk
Worktree `/mnt/tmp/md-wo/26b`; `tmp/` is 2.0 GB.
| Path | Size | What it is | Verdict | Reason |
|---|---|---|---|---|
| `tmp/orders`, `tmp/verify` | 640 K, 1.6 M | evidence and gate runs | DELETE | archived in `26b-evidence.tar.gz` |
| `tmp/c1-scratch` (`qa` 1.8 G, `mut` 206 M, `cfgprobe`) | 2.0 G | QA and mutation clones | DELETE | the results (`c1/qa-f1-reproductions.txt`, `f5-mutation-gate-verdict.txt`) are in the evidence archive |
| `tmp/qa-scratch-r1..r3`, `pytest-scratch`, `loop-skeleton` | under 3 M | QA logs and scratch | DELETE | text archived in `26b-scratch-logs.tar.gz` |
| `tmp/scripts` | 92 K | builder scripts | KEEP | the only record of the commands; also in `26b-tmp-scripts.tar.gz` |
| `.venv` | 28 M | pytest environment | DELETE | rebuilt by `scripts/test-setup.sh` |

## Goal relationship
This order lets the suite check the product's own behaviour (sign-up, pages, payment steps) and not only the gate and loop scripts. It serves the aim that a fixed customer-facing defect stays fixed.
