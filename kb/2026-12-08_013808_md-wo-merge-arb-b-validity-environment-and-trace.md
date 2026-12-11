---
type: Finding Log
title: "The abandoned merge of arb-b (merge-arb-b): what each result depends on, the state it was shown in, and the chain from the failed merge gate to the ARB's rulings"
description: "Companion to the merge-arb-b note. It records the dependencies and voiding changes of the merge gate failure and of the floor-history result, the few tool versions in the verdict, the trace through the 05:15Z and 05:25Z rulings, and what the owner must decide before integration is green again."
tags: [tier-0, md-wo, proof, merge-arb-b, merge-gate, flaky-test, floor-history, abandoned, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:38:08Z }
sources:
  - id: extends
    resource: kb/2026-12-08_001827_md-wo-merge-arb-b-what-it-proved.md
    title: "Extends: the merge-arb-b note; nothing in it is repeated or changed here"
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/merge-arb-b-evidence.tar.gz
    title: "Read: verify/20261207T045236Z/steps/02-clippy.json, 03-test.json, 05-compose-config.json (evidence blocks); names of the rest"
  - id: gate
    resource: /opt/git/minedefender-tier0/archive/md-wo/merge-arb-b-gate-20261207T045236Z.tar.gz
    title: "Listed by name only"
  - id: ruling-merge
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/20261207T051500Z-arb-b-merge.md
    title: "Head read (steps 1 and 2)"
  - id: ruling-red
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/20261207T052500Z-integration-red.md
    title: "Head read (parked for the owner; process rule)"
  - id: rules
    resource: /mnt/tmp/minedefender-tier0/docs/build-questions.md
    title: "Night row 05:00 (merge gate failed, reverted); escalation E-11"
  - id: executor
    resource: /mnt/tmp/minedefender-tier0/tmp/handovers/executor.md
    title: "Lines 5, 29 and 30 (integration frozen and red; stale worktree; owner's list)"
  - id: takeover
    resource: /mnt/tmp/minedefender-tier0/kb/2026-12-05_082652_takeover-notes-for-the-next-architect.md
    title: "Section 7 item 3 and section 12 (known flakes and the flake rule)"
  - id: effort
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_004500_md-wo-agent-effort-per-order-from-session-records.md
    title: "merge-arb-b row (one agent, likely an executor)"
---

# The abandoned merge of arb-b: validity, environment and trace

Not a formal proof. Codegraph hangs on this host and no graphify graph exists, so this note used ls, grep, tar and reading (the documented fallback).

## Valid while
| result | depends on | voided by | quick check |
|---|---|---|---|
| merged tree failed the gate at step `test` (row 1) | commit 7a19fc45d0f846226709c4e7f1583c99001bb4f7 (reachable in the main repository); `cargo test --workspace --locked` (command recorded in steps/03-test.json); verify/20261207T045236Z/verdict.json | nothing voids a past failure; whether a rerun fails again is open (intermittent) | `git checkout --detach 7a19fc4` in a clean worktree and `scripts/verify.sh`; the floor refusal appears every time, the scenario failure may not |
| failing step is audit_chain_and_anchor.feature:62:5 (row 2) | crates/md-acceptance/tests/steps/audit.rs:70; steps/03-test.log lines 114 to 124 | a change of the step or of the scenario | read steps/03-test.log in the archive |
| second refusal: reasons must extend d664313's list (row 3) | ops/gate/test-floor.json history; the gate's artifact check in scripts/verify.sh; verdict.json `incomplete_artifacts` | a change of the floor-history rule (ARB approach 2) or of the floor entries | `scripts/verify.sh` on a tree whose floor `reasons` do not extend d664313 |
| flake is a race in the test steps, not arb-b's code (row 4) | arb-w's tmp/scripts/arb-w-anchor-repro.sh and injection.diff; `git diff --stat ac90511 2852495 -- crates/md-acceptance crates/md-localdefender` | a change of those crates or of the steps | `tmp/scripts/arb-w-anchor-repro.sh`: control 0 of 3, inject 3 of 3 |
| reverting leaves integration red (row 5) | ARB's reading: the revert lowered md-hosting's floor 79 to 78 with no reasons entry, and no single `reasons` list extends both the f20261205-4 and the arb-b entries | the owner's choice of approach 1, 2 or 3; any new commit on integration | `scripts/verify.sh` on integration at ad6f0fb (not run for the existing note) |

## The environment it was shown in
| tool | version recorded in the evidence, with the evidence file | the host today |
|---|---|---|
| clippy | 0.1.99 (58cf8f9c35 2026-10-13): verify/20261207T045236Z/steps/02-clippy.json | 0.1.99 |
| node, pytest | not recorded: site-test and regression were NOT_RUN (05-compose-config.json evidence is `{}`) | v22.5.1; not measured by the ARB |
| rustc, cargo | not recorded | 1.99.1 and 1.99.1 |
| Python, git, jq, bash | not recorded | 3.13.18 conda and 3.10.12 system; 2.34.1; 1.6; 5.1.16 |
| Docker, compose | not needed for the failing step | client 29.10.1, server 24.0.6; compose v5.8.1 and v2.21.0 |
| operating system, hardware, load | not recorded ("machine loaded by other agents", load not recorded) | Linux 6.8.0-149-generic, Ubuntu 22.04.5, 40 processors, 125 GB RAM |

## Trace
| link | where it is written |
|---|---|
| Requirement: merge `wo/arb-b` (QA round 4 PASS at 2852495) into integration through the gate; plan rule: revert a merge whose gate fails | build plan routing and merge sections (plan/2026-12-03_tier0-loop-build-plan.md, as cited in BQ row 05:00 "executor (plan: revert on a failed merge gate)"); owner's own words: none recorded |
| Rulings | BQ night row 05:00; ARB 20261207T051500Z-arb-b-merge.md (reverting was right; options (a) and (c) refused; step 1 read the code, step 2 up to 30 runs at the base only if on the path); ARB 20261207T052500Z-integration-red.md (integration frozen and red, parked for the owner; process rule: merge on a merge branch, gate there, then fast-forward; never revert on integration) |
| Escalations | E-11 (arb-b rounds 2 and 3; context for why arb-b waits for arb-w) |
| Order and branch | none of its own; merge worktree /mnt/tmp/md-wo/merge-arb-b; branch `wo/arb-b` tip 2852495eea424cc60e2290fb14d141b57c0099ad merged onto 0a1f7a1 |
| Commits | 0a1f7a1 (integration before), 7a19fc4 (merge), ad6f0fb (revert, 8 min 52 s later), d664313 (the floor `reasons` prefix named by the gate) |
| Tests | cucumber scenario "The local anchor is retried once the mailbox is back" (124 scenarios, 1 failed; 1037 steps, 1 failed); the gate's floor-history check |
| RG rows | the merge step renumbered arb-b's rows RG-052 and RG-053 to RG-057 and RG-058; the revert removed them; arb-g also claims RG-057 (provisional), so a later merge must renumber |

## Where each result ends
| result | covers | explicitly outside |
|---|---|---|
| rows 1, 2 | one gate run of one merge commit | that a rerun would pass the scenario: not shown; that arb-b's code is flawed: row 4 says it is not on the path |
| row 3 | the artifact check at 7a19fc4 | whether the rule should accept a revert or two branches each adding a reasons entry: the defect underneath, three approaches parked for the owner |
| row 4 | the two audit scenarios with the injected delay | "pre-existing" at the base by 30 runs: not done because the path check found it off the changed path |
| row 5 | a reading by the ARB | the gate was not run on integration after the revert |

## How independent the check was
| result | check | round |
|---|---|---|
| rows 1, 2, 3 | one run by the executor; the merge gate's own log | no QA round belongs to this folder |
| row 4 | reproduced by a different order (arb-w) in another worktree, three runs per cell, plus the same message at the real gate | arb-w builder |
| row 5 | review only: ARB's reading, no run | ruling 052500Z |

## Load sensitivity
Known-sensitive in the takeover notes: the audit-chain scenarios are listed as timing flakes that fail the gate's `test` step "under load" (section 7 item 3), and the flake rule (section 12) reruns them if only untouched crates changed. The load at this run was not recorded. Arb-w's repro shows the same failure from an injected delay alone, at load 14 to 16. The floor-history refusal (row 3) is not load-related.

## Depends on, and depended on by
| direction | order | why |
|---|---|---|
| rests on | arb-b | the merged branch and its QA PASS at 2852495 |
| rests on | f20261205-4 | integration at 0a1f7a1 is its merge; its floor entry and arb-b's cannot both extend one `reasons` list |
| rested on by | arb-w | its repro evidence includes this gate log; "arb-b merges together with the arb-w order covering :62" |
| rested on by | arb-g | the night rule that arb-b's floor of 50 is accepted until arb-g merges |
| rested on by | every later merge | integration is red and frozen until the owner picks approach 1, 2 or 3 |

## Routing lessons
No builder or QA agent belongs to this folder; one agent, likely the executor (agent effort: 43 minutes, 181 tool calls). The cause of the failure: the scenario is a flake in test steps that arb-b did not change (row 4), so not the builder; the stuck state afterwards comes from the specification of the merge procedure (revert on a failed merge gate, with a floor rule that cannot tell a revert from a lowered floor), which the ARB replaced by the process rule in ruling 052500Z. Specification 1, builder 0. arb-b's own rounds are in its folder (E-11, specification).

## Handling class of the evidence
merge-arb-b-evidence (20 files, 28 KB) and the gate archive (14 files) hold gate step logs and verdicts of a cargo test run; one file name matched a broad word list and was not opened; the narrow credential list matched none. The worktree /mnt/tmp/md-wo/merge-arb-b is a clean detached checkout at 0a1f7a1. An agent may quote verdict lines, step times and counts; nothing here is customer data.

## When to check again
| result | last shown | trigger for a new check |
|---|---|---|
| rows 1 to 3 | 2026-12-07 (gate 04:52:36Z to 04:55:57Z, 7a19fc4) | a re-merge of arb-b with arb-w's :62 fix; any change of the floor-history rule |
| row 4 | 2026-12-07 (repro 05:01:40Z to 05:03:46Z) | arb-w step 2 changes the steps at :62 |
| row 5 | 2026-12-07 05:25Z (ruling, no run) | the owner's decision; then `scripts/verify.sh` on integration must end PASS before any merge counts |

## Goal relationship
This folder records why a merge was refused and why the revert hurt more than it helped, so later merges follow the merge-branch rule. It supports the verified loop by exposing a defect in the floor-history rule, and integration stays red until the owner decides.
