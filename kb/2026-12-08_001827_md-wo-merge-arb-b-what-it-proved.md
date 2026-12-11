---
type: Finding Log
title: "The abandoned merge of arb-b (merge-arb-b) proved that a merge gate fails on one flaky scenario and on the floor-history rule, and why reverting on integration did not heal it"
description: "The merge of wo/arb-b into integration (commit 7a19fc4) failed its merge gate at step test on audit_chain_and_anchor.feature:62 and also on the floor 'reasons only grows' rule. The merge was reverted on integration (ad6f0fb), which left integration red; the ARB parked the repair for the owner."
tags: [tier-0, md-wo, proof, merge-arb-b, merge-gate, flaky-test, floor-history, abandoned]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T20:18:27Z }
sources:
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/merge-arb-b-evidence.tar.gz
    title: "The merge worktree's tmp/merge and tmp/verify as they stood on 2026-12-08 (this folder has no tmp/orders; 15 files, 28 KB)"
  - id: register
    resource: docs/regression-register.md
    title: "Rows RG-052/053 of branch wo/arb-b, renumbered RG-057/058 by the merge step; they are not on integration after the revert"
  - id: ruling-merge
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/20261207T051500Z-arb-b-merge.md
    title: "ARB ruling 05:15Z: the merge gate failed on :62; read the code first, then a rerun or wait for arb-w"
  - id: ruling-red
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/20261207T052500Z-integration-red.md
    title: "ARB ruling 05:25Z: integration is red after the merge and its revert; parked for the owner, three approaches"
  - id: arbw
    resource: /opt/git/minedefender-tier0/archive/md-wo/arb-w-evidence.tar.gz
    title: "arb-w step 1: reproduction.md shows the cause of the scenario's failure"
---

# The abandoned merge of arb-b (merge-arb-b) proved that a merge gate fails on one flaky scenario and on the floor-history rule, and why reverting on integration did not heal it

## What the order was
- The folder `/mnt/tmp/md-wo/merge-arb-b` is the worktree in which the executor ran the merge gate for branch `wo/arb-b` (tip `2852495eea424cc60e2290fb14d141b57c0099ad`, "QA round 4 PASS at 2852495") merged onto integration `0a1f7a1feb9b236d6c6280fe5444746353d9c59b`. The merge commit was `7a19fc45d0f846226709c4e7f1583c99001bb4f7` ("Merge wo/arb-b: a test address meant to be dead, or served on again, is held from first bind to the end of the scenario"; the merge step renumbered the branch's rows RG-052/053 to RG-057/058).
- Result: merge gate FAIL, run 20261207T045236Z (04:52:36Z to 04:55:57Z). Merge: **abandoned and reverted on integration** by `ad6f0fb3f05a327e31d119cb14b03e2f3376ef8d` ("Revert the arb-b merge 7a19fc4: its merge gate failed (run 20261207T045236Z, step test)"). The worktree's HEAD is now 0a1f7a1, detached, tree clean. No QA rounds belong to this folder; arb-b's own rounds are in its own evidence.

## What it proved
These are results of running code and tests on the cases tried, not formal proofs; the column says what kind each is.

| claim | how it was shown | the numbers | kind of evidence | evidence file (in the archive) |
|---|---|---|---|---|
| The merged tree failed the gate at step `test` on one scenario | `scripts/verify.sh` on the merge commit | build PASS 50 s; clippy PASS 51 s; test FAIL exit 101 after 83 s; site-test, compose-config, regression NOT_RUN; 124 scenarios (123 passed, 1 failed), 1037 steps (1036 passed, 1 failed) | test | verify/20261207T045236Z/verdict.json, steps/03-test.log lines 1212-1218, merge/verify.out |
| The failing step is `features/device/audit_chain_and_anchor.feature:62:5` "And the audit chain contains 1 event of type "anchor.sent"" (scenario "The local anchor is retried once the mailbox is back"), matched at crates/md-acceptance/tests/steps/audit.rs:70 | the cucumber output | "Step panicked. Captured output: the audit chain contains 0 events of type anchor.sent, expected 1"; the step before it ("within 5 seconds the mailbox holds 1 envelope ...") passed | test | verify/20261207T045236Z/steps/03-test.log lines 114-124 |
| The same verdict also carried a second refusal that no rerun of the scenario would remove | the gate's artifact check | incomplete artifact: "reasons is not an extension of the reasons in d664313: reasons only grows, every earlier list must be a prefix of the current one" (the floor-history rule: two branches that each add their own entry to the floor's `reasons` cannot both be on one line of history) | test | verify/20261207T045236Z/verdict.json (incomplete_artifacts), merge/verify.out |
| The scenario's failure is a race in the test steps, not in arb-b's code | reproduced in another worktree with an injected delay | with a 1500 ms delay before `append_audit`: :36-39 3 of 3 failed, :55-62 3 of 3 failed, message identical to the gate's; without it 0 of 3 each; the device feature uses the fake mailbox, so arb-b's changed files (hosted.rs, services.rs, tests/localdefender.rs) are not executed by it | measurement | arb-w-evidence.tar.gz: orders/arb-w/reproduction.md, runs/anchor-repro/verdict.txt, inputs/merge-gate-7a19fc4-03-test.log |
| Reverting the merge on integration leaves integration red | ARB reading of the gate rules | the revert lowered a floor (md-hosting 79 to 78) with no reasons entry; and no single `reasons` list extends both the f20261205-4 entry and the arb-b entry | review only | /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/20261207T052500Z-integration-red.md (not in the archive) |

## How to reproduce the proof
Before you start: a clean detached worktree of the main repository at `0a1f7a1feb9b236d6c6280fe5444746353d9c59b` on ext4; `scripts/test-setup.sh` once per checkout; Docker is not needed (the failing step is `cargo test`); the machine was loaded by other agents (load not recorded for this run); about 10 GB free for `target/`.

| rows | where | command | what you should see | time | original output |
|---|---|---|---|---|---|
| 1, 2, 3 | worktree at 0a1f7a1, then `git merge wo/arb-b` giving a commit with the tree of `7a19fc45d0f846226709c4e7f1583c99001bb4f7` (the exact merge command is not recorded; the commit itself, reachable in the main repository, is the reproducible state: check it out detached) | `scripts/verify.sh`, started directly, in that worktree (merge/verify.out first line: `verify.sh start 2026-12-07T04:52:36Z commit=7a19fc45... steps=build,clippy,test,site-test,compose-config,regression`) | the flake is intermittent: it failed once here and did not fail in 3 control runs of arb-w, so a rerun may pass at the test step; the floor-history refusal should appear in the verdict's `incomplete_artifacts` on every run | 3 min 21 s | merge/verify.out, verify/20261207T045236Z/ |
| 4 | a scratch copy of wo/arb-w's tip with one test-only delay | `tmp/scripts/arb-w-anchor-repro.sh` (in arb-w-scripts-handovers.tar.gz) | control 0 of 3 failed, inject 3 of 3 failed, both scenarios | 05:01:40Z to 05:03:46Z | arb-w runs/anchor-repro/verdict.txt |
| 5 | main repository, `integration` at `ad6f0fb3f05a327e31d119cb14b03e2f3376ef8d` | `scripts/verify.sh` | not run for this note: red expected from the floor history | n/a | the ARB ruling above; not rerun |

Rows 1 to 3 have no deterministic recipe for the scenario failure: the only deterministic one is the injected delay of row 4. The merge command was not recorded.

## How long it took
Duration of the run, from the evidence only (2026-12-07, Z; load not recorded):
| run | duration | source |
|---|---|---|
| merge gate `scripts/verify.sh` at 7a19fc4 (04:52:36 to 04:55:57) | 3 min 21 s: build 50 s, clippy 51 s, test failed after 83 s, the other three steps not run | verdict.json, merge/verify.out |
| the injected-delay reproduction (arb-w) | 2 min 6 s (05:01:40 to 05:03:46) | arb-w runs/anchor-repro/verdict.txt |
| gate on integration after the revert | not recorded (not run) | |

Effort: the merge commit 7a19fc4 was made at 2026-12-07T08:48:03+04:00 and reverted by ad6f0fb at 08:56:55+04:00 (8 min 52 s later); the gate began 4 min 33 s after the merge commit. No builder session or QA round belongs to this folder (it is the executor's merge worktree); no accounting record.

To repeat every recipe in this note once, allow about 5 min 27 s; 1 of 3 run times was not recorded.

## What was tried and did not work
- Merging directly on `integration`: the failed gate left a merge commit on the shared branch; the executor reverted it (ad6f0fb), but the floor-history rule cannot tell a revert from a lowered floor, so integration stayed red (ARB 05:25Z). The ARB did not authorise a reset overnight: it rewrites the shared record in order to get past the gate.
- The executor's option (a): compare the failure rate of the scenario at the base and at the merge (ten runs each). The ARB refused it: two rates of a rare flake from ten runs each show nothing (most likely 0 of 10 against 0 of 10); "pre-existing" must be shown on the base revision.
- The ARB's steps: (1) read the code to decide whether the scenario's path was changed by arb-b (done by arb-w: it is not, inputs/path-check.md was corrected); (2) only if on the path, run the scenario up to 30 times at the base.

## What is still not proven or open
- Integration is red; the reset needs the owner's word. The ARB's three approaches: (1) reset `integration` to 0a1f7a1 with a backup branch `integration-backup-20261207` and re-apply the documentation commits as one commit (recommended); (2) keep the history and change the floor rule (also needs to accept a revert); (3) go forward with a new reasons entry (impossible as the rule stands). The defect underneath: two branches that each add a reasons entry can never both be merged.
- Process rule in force: a merge never reaches `integration` before its gate has passed; merge on a merge branch in a merge worktree, gate there, then fast-forward; an abandoned merge stays on its branch and is never reverted on `integration`.
- arb-b has not merged: it waits for the arb-w order that fixes the :62 step, to be merged together.
- That a rerun of this exact merge would pass the scenario is not shown.
- Row 5 (integration is red after the revert) is a reading of the ARB, not a run, and is not reproduced here. Full recipes: 4 of 5 rows; lacking: 1.

## What guards it now
The merge-process rule above (not yet code). The floor-history rule is what refused this merge and the revert; the :62 race has no guard until arb-w step 2.

## The folder on disk
| path | size | what it is | DELETE or KEEP | reason |
|---|---|---|---|---|
| /mnt/tmp/md-wo/merge-arb-b (source, .git link) | small | abandoned merge worktree, HEAD 0a1f7a1 | DELETE | the merge commit 7a19fc4 stays in the repository; the branch wo/arb-b holds the work |
| merge-arb-b/target | 8.7 GB | compiled output of the merge gate | DELETE | rebuildable |
| merge-arb-b/tmp/merge, tmp/verify | 12 KB, 228 KB | gate output and verdict | DELETE | in merge-arb-b-evidence.tar.gz (28 KB, 15 files) |
| merge-arb-b/tmp/acceptance | 4 KB | empty | DELETE | nothing in it |

## Goal relationship
A merge that is gated before it reaches the shared branch keeps the line the daily build uses green; this folder is the case that showed the cost of gating after the merge. It proved the cause of the flake and the floor rule's defect, not that arb-b is ready.
