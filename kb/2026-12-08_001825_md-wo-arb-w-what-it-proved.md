---
type: Finding Log
title: "Order arb-w step 1 (timed waits) proved: 545 timed-wait sites are inventoried by a closed rule, one flake is reproduced to its cause, one is not"
description: "arb-w step 1 produced a regenerable inventory of every timed wait in test and harness code (782 rows) and tried to reproduce three flakes: the audit-chain anchor race reproduces deterministically, the K16-INT timing case stays 'cause not established'. Step 2 (replace the waits) is not started and the branch is not merged."
tags: [tier-0, md-wo, proof, arb-w, timed-waits, flaky-tests, unmerged]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T20:18:25Z }
sources:
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/arb-w-evidence.tar.gz
    title: "The order's evidence folder as it stood on 2026-12-08"
  - id: register
    resource: docs/regression-register.md
    title: "Rows RG-... that guard what this order fixed (none yet: step 1 changed no tracked file and made no RG row)"
  - id: scripts
    resource: /opt/git/minedefender-tier0/archive/md-wo/arb-w-scripts-handovers.tar.gz
    title: "tmp/scripts (arb-w-timed-wait-inventory.py, arb-w-anchor-repro.sh, arb-w-k16-timing.sh, QA probes) and the handover"
  - id: rulings
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/20261207T061000Z-arb-w-scope.md
    title: "ARB rulings 044150Z (closed rule), 061000Z (S/D/C split, 735 rows cannot all be 'replace'), 062000Z (five forms), 063000Z (undecided classes)"
---

# Order arb-w step 1 (timed waits) proved: 545 timed-wait sites are inventoried by a closed rule, one flake is reproduced to its cause, one is not

## What the order was
- Requirement (tmp/orders/arb-w/order.md): every timed wait in test and harness code is replaced by a marker or moved to class C (the test varies the time) with a reason QA accepts. Step 1 only: list them by the ARB's closed rule and reproduce the audit_chain/anchor flakes deterministically, or report "cause not established" and leave them unchanged.
- Branch `wo/arb-w`, tip `2852495eea424cc60e2290fb14d141b57c0099ad` (arb-b's own tip; step 1 changed no tracked file, tree clean). Not merged. A timed wait is a use of a time primitive (sleep, timeout, interval, recv_timeout, wait_timeout, a loop comparing a clock; in shell sleep, timeout, `flock -w`, `read -t`, curl time options; in Python time.sleep, `timeout=`) or a helper that reaches one, found to a fixed point.
- QA: round 1 FAIL (4 majors, 1 minor, 2 readings for the ARB: primitives missed, helpers never scanned, qa-step1/findings.tsv); round 2 FAIL (2 majors in form 3, 1 minor new form, qa-step1-r2/findings.tsv); narrow check of correction c2 PASS (qa-step1-c2check/handover.md, one pre-existing minor C2C-1).

## What it proved
These are results of running code and tests on the cases tried, not formal proofs; the column says what kind each is.

| claim | how it was shown | the numbers | kind of evidence | evidence file (in the archive) |
|---|---|---|---|---|
| The inventory is complete under the ARB's rule and regenerable | a generator reads the scope, applies the closed primitive list and forms; QA's own probes and a byte-identical rerun | 782 rows: 545 in scope + 86 name-only (class N) + 151 step lines in features/; 224 helpers; class S 176, D 519, C 1, undecided 0, N 86; forms 1: 139, 2: 5, 3: 484, 4: 32, 5: 10, 6: 1; PX-only 68; the second run was byte-identical in 5 files and 2 logs; QA's rerun about 25 s, 5 outputs identical | measurement | orders/arb-w/inventory.md, inventory.tsv, forms.txt, primitives.txt, undecided.tsv, runs/inventory-c2/, qa-step1-r2/gen.log |
| Form 3 (callers of helpers) has no miss | enclosing-function check over all callers | 29 functions with uncovered callers, all 29 hold only N rows; 0 real | measurement | orders/arb-w/runs/inventory-c2/enclosing-check.txt |
| The anchor flake (audit_chain_and_anchor.feature:62 and :39) is a check-then-act race in the test steps, reproduced deterministically | a scratch copy with one test-only delay before `append_audit`; three runs each with and without | control (switch unset): :36-39 0 of 3 failed, :55-62 0 of 3 failed; inject 1500 ms: both 3 of 3 failed with "the audit chain contains 0 events of type anchor.sent, expected 1"; load 9.9 to 16.3 | measurement | orders/arb-w/runs/anchor-repro/verdict.txt, results.tsv, injection.diff; reproduction.md section 1 and 2 |
| That race is not on arb-b's changed path (it exists unchanged at the base) | read from the code: the device feature uses the fake mailbox, `set_down(true/false)`, no port | `git diff --stat ac90511 2852495 -- crates/md-acceptance crates/md-localdefender` touches only hosted.rs, services.rs, tests/localdefender.rs; world.rs, steps/ and md-localdefender/src untouched. This corrects inputs/path-check.md ("ON THE CHANGED PATH") | review only | orders/arb-w/reproduction.md; inputs/path-check.md |
| K16-INT (session-canary.sh) cause is NOT established | the next-launcher time was logged per run, with and without a lock-wait split | 10 of 10 pass at load 14 to 22, times 1491 to 2523 ms; 20 of 20 pass at natural load 3 to 5, times 1523 to 1928 ms; 40 launchers took the loop lock in 1 to 2 ms; run 4's 24153 ms is about 15 times normal; total 30 of 30 interrupts pass | measurement | orders/arb-w/runs/k16-timing/verdict.txt, runs/k16-locktime/verdict.txt, reproduction.md section 3 and 3a |
| The c2 inventory meets the rules of the ARB's later rulings | QA narrow check read c2's changes | items 1 to 4 PASS: 16 form-3 lines are rows; conftest.py:297 is form 6; collision rows N; 39 vanished c1 rows explained | review only | orders/arb-w/qa-step1-c2check/handover.md, findings.tsv |

## How to reproduce the proof
Before you start: a clean checkout of `wo/arb-w` at `2852495eea424cc60e2290fb14d141b57c0099ad`, ext4, `python3` available (the generator is run `python3 -I`); no Docker, no stack. The anchor reproduction needs a Rust build of a scratch copy (89 s in the run) and about 3.4 GB for `target/`. Load was the machine's own (other agents' gates were running); a quiet machine will give different load figures but the anchor result should not change (the delay is injected, not load-driven).

| rows | where | command, from the repository root | what you should see | time | original output |
|---|---|---|---|---|---|
| 1, 2 | 2852495 | `python3 -I tmp/scripts/arb-w-timed-wait-inventory.py tmp/orders/arb-w tmp/orders/arb-w/c-sites.txt` (header of inventory.md; the script is in arb-w-scripts-handovers.tar.gz) | the five files regenerate byte-identical; header line "Counts: 782 rows (545 in scope, 151 step lines in features/); 224 helpers; class S 176, D 519, C 1, undecided 0 ... N 86" | about 25 s (QA's rerun) | inventory.md header, runs/inventory-c2/ |
| 3 | 2852495 | `tmp/scripts/arb-w-anchor-repro.sh` (it exports HEAD to tmp/scratch/repro-src, applies runs/anchor-repro/injection.diff, builds, runs each scenario 3 times with the switch unset and with `MD_REPRO_ANCHOR_SENT_DELAY_MS=1500`) | `control|...: 0 of 3 failed` twice; `inject|...: 3 of 3 failed` twice | build 05:01:40Z to 05:03:09Z, runs to 05:03:46Z | runs/anchor-repro/verdict.txt |
| 3 (failure at the real merge gate) | 7a19fc4 (abandoned merge) | the merge gate log shows :61 passed and :62 "contains 0 events of type anchor.sent, expected 1" | the same message | n/a | inputs/merge-gate-7a19fc4-03-test.log lines 119 to 123 |
| 4 | 2852495 | read services.rs, world.rs, mailbox.rs, audit.rs, audit_anchor.rs at the cited lines; `git diff --stat ac90511 2852495 -- crates/md-acceptance crates/md-localdefender` | only hosted.rs, services.rs, tests/localdefender.rs changed | minutes | reproduction.md |
| 5 | 2852495 | `tmp/scripts/arb-w-k16-timing.sh` with `--only K16-INT`, `K16N=5` (run 1 of the first builder was a setup error of the copy; run 2 valid) and, in the continuation, `LOCKTIME=1 K16N=10` (a scratch copy of scripts/ whose loop-lock.sh logs the flock wait) | `PASS` 10 of 10; `PASS` 20 of 20; timings as in the table | 05:05:03Z to 05:06:28Z; 05:27:51Z to 05:30:20Z | runs/k16-timing/verdict.txt, runs/k16-locktime/verdict.txt |

Rows 4 and 6 were judged by reading, not by a run; a rerun cannot confirm them.

## How long it took
Run times of the commands in the recipe rows, from the evidence only (2026-12-07, Z):
| command | run time | load | source |
|---|---|---|---|
| the inventory generator | about 25 s (QA's rerun; the builder's own run time is not recorded) | not recorded | qa-step1-r2/gen.log |
| `arb-w-anchor-repro.sh` | 2 min 6 s (05:01:40 to 05:03:46; the build alone 1 min 29 s) | 14.47 at start, 16.31 at end | runs/anchor-repro/verdict.txt |
| the merge gate's test step that showed the failure | 83 s | not recorded | merge-arb-b verify.out (see the merge-arb-b note) |
| reading the code and `git diff --stat` | not recorded | | |
| `arb-w-k16-timing.sh`, K16N=5 | 1 min 25 s (05:05:03 to 05:06:28) | 14.05 at start, 18.07 at end | runs/k16-timing/verdict.txt |
| same with LOCKTIME=1, K16N=10 | 2 min 29 s (05:27:51 to 05:30:20) | 4.70 at start, 4.80 at end | runs/k16-locktime/verdict.txt |

Effort of the order: the branch holds no commit of its own (tip 2852495 is arb-b's tip; arb-b's own commits since 0a1f7a1 run from 2026-12-07T07:37:14+04:00 to 08:16:06+04:00, 38 min 52 s, for context only). 4 builder orders (the first, step 1 c1, step 1 continuation, step 1 c2) and 3 QA rounds (step 1, round 2, c2 narrow check). Accounting records: 0 gave a tool-call or token number.

To repeat every recipe in this note once, allow about 7 min 48 s; 1 of 6 run times was not recorded.

## What was tried and did not work
- arb-b's search-pattern approach to timed waits failed in rounds 2 and 3 (16 missed waits); the ARB refused a c3 and ruled the closed rule instead (ruling 044150Z).
- Step 1 round 1 missed: the `timeout` program used from Rust (startup.rs:14,36), Python `time.sleep` in shell heredocs (gate-verdict.sh:1141,1191), callers of helpers named `new`/`drop` (hosted.rs:222) and the `bg:`/`fg:` dispatch of about 25 section helpers (gate-verdict.sh:1868,1869). Round 2 missed nested shell functions (gate-verdict.sh:230-234, 248-256) and the awk program `mkbig` (a quote carried across five lines, :1696, :1702). c2 fixed these (quote state across lines, function stack, form 6 `conftest.py:297`).
- K16-INT: injecting a delay was not tried, because it would only restate the 15 s bound; arranging load was not tried because other agents' gates share the machine.
- The first reading of which scenario is "the mailbox anchor scenario" was a choice by the builder (rule B): :36-39 was taken as the second one; features/layer1/anchor_sink.feature was not examined.

## What is still not proven or open
- Step 2 is not started: replace each S site in a scenario with a recorded failure by a marker, the first being the anchor step at :62 (await the `anchor.sent` event with the step's own bound), then one crate or suite per order. Handover: orders/arb-w/handovers/arb-w.md (STATUS COMPLETE for c2; NEXT ACTION was the narrow check, which then passed). arb-b merges together with the arb-w order covering :62.
- K16-INT: candidates (a) a machine stall and (b) a leftover process of the interrupted launcher retaking the lock were not shown; keep the lock-wait split in the case's failure message in step 2.
- C2C-1 (minor, pre-existing): `session-canary.sh` mkstub :150 has a mode word matched as an S sleep, so gate-verdict.sh :1696 and :1702 rest on it; a step-2 row.
- Row 2 (form 3 check: the script `arb-w-qa2-enclosing.py` is named in the handover but its command is not quoted) and row 6 (QA's narrow check, a reading with a probe) have no complete recipe: reported, not reproducible. Full recipes: 4 of 6 rows; lacking: 2.
- The inventory's class D sites (519) are mechanical conversions for later orders; none has been changed.
- The counts above are the c2 inventory at 2852495; they will move when the branch is rebased on integration (which now lacks arb-b).

## What guards it now
None yet. The inventory is evidence and a generator, not a guard; no test would turn red if a new timed wait were added.

## The folder on disk
| path | size | what it is | DELETE or KEEP | reason |
|---|---|---|---|---|
| /mnt/tmp/md-wo/arb-w source, .git link | small | worktree of unmerged wo/arb-w | KEEP | step 2 builds here |
| arb-w/tmp/orders | 9.8 MB | inventory, reproductions, QA rounds, inputs, handover | KEEP | unmerged; also archived |
| arb-w/tmp/scripts | 132 KB | the generator and probes (registered) | KEEP | step 2 reruns the generator |
| arb-w/target | 3.4 GB | compiled output of the anchor reproduction builds | DELETE | rebuildable |
| arb-w/tmp/scratch (repro-src 18 MB, k16-home-* , k16tree, qa-notin*) | 19 MB | scratch copies of the reproductions and QA lists | DELETE | results are in runs/ and qa-step1*/ ; the injection is in runs/anchor-repro/injection.diff |

## Goal relationship
A test that waits for a fixed time passes or fails with machine load; replacing such waits with markers makes the gate's verdict repeatable, which the aim of a trusted loop needs. Step 1 shows where the waits are and one proven cause, and changes nothing yet.
