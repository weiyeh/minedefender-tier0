---
type: Finding Log
title: "arb-h: nothing in the portal can switch the redirect lint off or step outside the scanned tree, except a closed list (not merged)"
description: "What order arb-h proved as the follow-up to the redirect guard of f20261205-4: lint exemptions by exact list, pinned configuration, data-dependent landings. QA round 2 PASS at 6c5a233; ready to merge, not merged."
tags: [tier-0, md-wo, proof, arb-h, redirect-guard, clippy, closed-lists, landing, not-merged]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T20:21:17Z }
sources:
  - id: evidence
    resource: /opt/git/minedefender-tier0/archive/md-wo/arb-h-evidence.tar.gz
    title: "The order's evidence folder as it stood on 2026-12-08"
  - id: scratch
    resource: /opt/git/minedefender-tier0/archive/md-wo/arb-h-scratch-logs.tar.gz
    title: "Small text results from QA round 1's clone (61 files); its scripts and plants are also in arb-h-scripts.tar.gz"
  - id: scripts
    resource: /opt/git/minedefender-tier0/archive/md-wo/arb-h-scripts.tar.gz
    title: "The worktree's tmp/scripts (arbh-replay-plants.sh, wait-file.sh, README) and QA round 1's tmp/ (qa1-arbh-plants.sh, qa1 plants.tsv and logs)"
  - id: register
    resource: docs/regression-register.md
    title: "Row RG-057 as written on branch wo/arb-h"
  - id: spec
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-h/spec-arb.md
    title: "The ARB's SPEC for arb-h"
  - id: rulings
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/20261207T055500Z-arb-h-branch-bound.md
    title: "The ARB's rulings on arb-h (also 20261207T045000Z, 20261207T053500Z)"
  - id: questions
    resource: docs/build-questions.md
    title: "Night section: arb-h N1 rows and escalation X1"
---
# arb-h: nothing in the portal can switch the redirect lint off or step outside the scanned tree, except a closed list (not merged)

## What the order was
After QA round 3 of f20261205-4 found disguises its closed lists did not name, the ARB ruled (spec-arb.md): E1 (old lint names behind `allow(renamed_and_removed_lints)`), E2 (a `[lints]` table in Cargo.toml), E3 (a `#[path]` module outside src) and N1 (a hand-written "carries no data" flag) go into this order; F2 (an escaped literal) stays outside as a stated limit. Test code and the test in landing.rs only, no product behaviour change, zero existing assertions changed (order.md). The merge of f20261205-4 did not wait for it.
- Branch wo/arb-h, tip 6c5a233edcefbd12fb3c1015e423a64012f83f4d, on 0a1f7a1feb9b236d6c6280fe5444746353d9c59b (the f20261205-4 merge).
- NOT merged; ready to merge.
- QA: round 1 FAIL at f077159 (one major M1, two minor, one escalation X1; E1 to E3 held); round 2 PASS at 6c5a233 after the ARB answered X1 "no" (ruling 20261207T055500Z), which withdrew M1 (qa2/handover.md).

## What it proved
These are results of running code and tests on the cases tried, not formal proofs; the column says what kind each is.
| Claim | How it was shown | The numbers | Evidence file (inside the archive, under orders/arb-h/) | kind of evidence |
|---|---|---|---|---|
| E1: an `allow` or `expect` of a lint in md-portal is accepted only at a site on a closed list (file, item, lint, count); an unused list entry also fails | Plants Q7 (old lint names behind `allow(renamed_and_removed_lints)`), an unused entry, and `cfg_attr(all(), expect(disallowed_methods))` | clippy exit 0 but tests exit 101: test `arbh_e1` says "not listed: handlers.rs qa3_q7 ..."; all three red | evidence/replay-c1/plants.tsv, qa2/replay/plants.tsv, qa1/handover.md | planted attack |
| E2: the lint tables in Cargo.toml are pinned by exact text | Plant Q8 (`[lints.clippy] disallowed_methods = "allow"`), and `[workspace.lints]` | tests exit 101 in `c3_clippy_toml_lists_are_exactly_the_closed_lists` | evidence/replay-c1/plants.tsv, qa2/replay/plants.tsv | planted attack |
| E3: a `#[path]` module or `include!` outside the scanned tree is refused | Plant Q10 | tests exit 101 (`arbh_e3`) | same files | planted attack |
| N1: each data-dependent landing on a setup-step page is on a second closed list, with samples; remove one and a test fails | The test in landing.rs; the list emptied on the product code of 552bfe8; each row removed in turn | list empty: red for exactly the two TestPayCancel rows (stored cancel address as the stub writes it, and empty address); list kept: 0/0; each row removed: 101 | evidence/N1-red-on-552bfe8-list-empty.log, evidence/replay-c1/plants.tsv, plants/*.patch | planted attack |
| RG-057 goes red without this work and green with it | The new Python regression test run against the tests of 0a1f7a1, then at the green commit | red: `1 failed in 35.96s`, `RESULT: FAILED: 1 of 57 regression tests failed; 56 did not run`; green `1 passed` | evidence/rg057-red-on-0a1f7a1-tests.log, evidence/rg057-green-tests.log | red then green |
| The crate and workspace are green at the tip | `cargo test -p md-portal`, workspace clippy | 205 passed; clippy `-D warnings` exit 0; floor 205 and 56 | evidence/c1-md-portal-tests-clippy.log, qa2/clone-md-portal-tests.log, qa2/clone-workspace-clippy.log | test |
| The gate passes at the tip | `scripts/verify.sh` | PASS at 6c5a233, run 20261207T052210Z, 05:22:10Z to 05:26:31Z, tree clean, six steps | evidence/gate/verify-c1-verdict.json, evidence/gate/verify-c1-6c5a233.log | test |
| The host-only samples cover every branch of the stub payment helper | QA read `paystub::local_path` and every helper arm by arm | own, empty, absolute, host-only samples cover every arm for both TestPay variants | qa2/handover.md | review only |

## How to reproduce the proof
Before you start: a copy of the repository on a POSIX filesystem (ext4); `scripts/test-setup.sh` once per checkout (evidence/test-setup.log shows it ready); cargo at /home/weiyeh/.cargo/bin/cargo; free disk of about 15 GB (the worktree's target was 13 GB; QA round 2 shared it because only 6.8 GB was free). No stack and no Docker daemon are needed (the gate's compose step runs `scripts/dc.sh config` only). Run from the repository root. The plant script `tmp/scripts/arbh-replay-plants.sh` and QA round 1's `qa1-arbh-plants.sh` are in arb-h-scripts.tar.gz; the plants themselves are in orders/arb-h/plants/*.patch (evidence archive).
| Row | Where | Command, as run | What you should see | Time and load | Original output |
|---|---|---|---|---|---|
| Baseline | Branch wo/arb-h at 6c5a233edcefbd12fb3c1015e423a64012f83f4d, clean tree | `cargo test -p md-portal` and `cargo clippy --workspace --all-targets --locked -- -D warnings` (the form QA used; the clone's exit codes are in qa2/run-verdict.json) | 205 passed; clippy exit 0 | QA round 2's whole replay took 05:29:37Z to 05:33:38Z (4 min) | evidence/c1-md-portal-tests-clippy.log, qa2/run-verdict.json |
| Plants (E1, E2, E3, N1) | The tip, one patch applied at a time: plants/Q7-renamed-lint-name.patch, Q8-cargo-lints-table.patch, Q10-path-attr-outside-src.patch, N1-remove-row-stub-own-address.patch, N1-remove-row-empty-address.patch, c1-path-552bfe8-list-empty.patch, c1-path-552bfe8-list-kept.patch, M2b-on-n1-final.patch, Q9-escaped-location-literal.patch | `tmp/scripts/arbh-replay-plants.sh OUTDIR PRE-PATCH-or-- PATCH...` (per plant: `cargo clippy ... -D warnings`, then `cargo test -p md-portal --lib -- c3_ arbh_`, writes a TSV of exit codes, reverses each plant; `none` as the patch gives the baseline) | baseline 0/0; list-empty tests 101; list-kept 0/0; each row removed 101; M2b 101/101; Q7, Q8, Q10 tests 101; Q9 0/0 (the stated limit) | not recorded | evidence/replay-c1/plants.tsv, qa2/replay/plants.tsv |
| RG-057 red | 0a1f7a1feb9b236d6c6280fe5444746353d9c59b tests.rs with the new Python test; green at 4101c46b08cda6b03c05f355c649a2bb518e60b2 | pytest on the RG-057 test; the exact line was not read | red `1 failed in 35.96s`; green `1 passed` | 35.96 s | evidence/rg057-red-on-0a1f7a1-tests.log |
| Gate | 6c5a233edcefbd12fb3c1015e423a64012f83f4d, clean tree | `scripts/verify.sh` started directly | PASS, six steps; an earlier run 20261207T045043Z failed in regression at the N1 draft | about 4 min 21 s (05:22:10Z to 05:26:31Z) | evidence/gate/ |
| Arm-by-arm reading | QA round 2 at 6c5a233 | reading only | see qa2/handover.md | n/a | qa2/handover.md |
Rows with a full recipe: 6 of the 8 claims (E1, E2, E3, N1, the baseline, the gate). Rows lacking one: 2 (RG-057 red: the command was not recorded, the log shows only `collected 1 item`; the arm-by-arm reading, which is a judgement, not a run).

## How long it took
Run times come from verdict files (start and end), log lines (`finished in`, pytest summary) or the loop helper's `seconds` field; nothing is estimated.
| Recipe row | Run time | Load | Where recorded |
|---|---|---|---|
| Baseline | 14.22 s for `cargo test -p md-portal` (`205 passed ... finished in 14.22s`); QA's clippy time not read | not recorded | evidence/c1-md-portal-tests-clippy.log |
| Plants | 241 s for QA round 2's whole replay (05:29:37Z to 05:33:38Z) | not recorded | qa2/run-verdict.json |
| RG-057 red then green | red 35.96 s, green 23.89 s | not recorded | evidence/rg057-red-on-0a1f7a1-tests.log, evidence/rg057-green-tests.log |
| Gate | 261 s (05:22:10Z to 05:26:31Z) | not recorded | evidence/gate/verify-c1-verdict.json |
| Arm-by-arm reading | not recorded (a reading, not a run) | not recorded | qa2/handover.md |

Effort for the order as a whole:
- Branch: 6 commits on first-parent 0a1f7a1..6c5a233: first 2026-12-07T08:26:22+04:00, last 2026-12-07T09:22:05+04:00 (56 min).
- Sessions: the first builder and correction c1 (order-c1.md); 2 QA rounds (FAIL, PASS).
- Accounting records: 0 found (only the budgets in the orders), so tool calls and tokens are not recorded.

To repeat every recipe in this note once, allow about 576 s (about 9.6 min); 1 of 5 run times were not recorded.

## What was tried and did not work
- The first N1 draft turned red on TestPayCancel itself: an empty cancel address lands on /plans, a setup-step path. Option (b) from the ARB: a second closed list, "data-dependent landings on a setup-step page" (night row 04:40). The executor then showed that the ruling's premise was false (in stub mode TestPayCancel's normal case also lands on /plans, handlers.rs:532), so honest samples give two rows (row 04:47); the ARB corrected the count under its ruling 20261207T053500Z (TestPaySuccess 5 samples, TestPayCancel 4).
- A gate run at 2744078 (20261207T045043Z) failed in the regression step; RG-057 first listed the landing test, but gate-verdict.sh counts only `tests::` names, so RG-057 does not list it (commit f077159).
- QA round 1 FAIL: M1, the helper `paystub::local_path` had a branch (absolute address with nothing after the host) with no sample; fixed in cc45bba. QA round 2 then asked X1: does a per-byte arm of an encoder helper count as a branch of a path? The ARB said no; M1 withdrawn.
- Plants Q7, Q8, Q10 and M2b were added by amendment; Q9 (an escaped literal) is the stated limit F2.

## What is still not proven or open
- NOT merged: the work remains to merge wo/arb-h (6c5a233) into integration with a gate run on the merge; the QA PASS is at 6c5a233. The handover is orders/arb-h/handovers/arb-h.md (the c1 builder) and qa2/handover.md.
- Samples are declared by hand: QA's plant d (a host-only sample given a trailing "/") gives 0/0 and is recorded as the ruling's stated limit, not a finding.
- Q9 (an escaped literal such as "loc\x61tion") still passes clippy and the tripwire.
- The N1 landing test is under no RG row, because gate-verdict.sh counts only `tests::` names.
- The two rows without a full recipe.
- Plants M2b-on-n1-draft and M2b-same-variant-flag-false were not replayed (superseded forms).

## What guards it now
Once merged: RG-057 (`tests/regression/test_portal.py::test_rg_057_the_redirect_lint_could_be_switched_off_or_the_sc...`, in docs/regression-register.md of the branch); the Rust tests `arbh_e1_*`, `arbh_e2_*`, `arbh_e3_*` and the N1 test in crates/md-portal/src/landing.rs; the closed lists in tests. Until it merges, none of this guards integration.

## The folder on disk
| Path | Size | What it is | DELETE or KEEP | Reason |
|---|---|---|---|---|
| /mnt/tmp/md-wo/arb-h | 17G | Worktree of an UNMERGED order | KEEP source | Branch wo/arb-h is ready to merge |
| source, .git link | small | Tracked files and the worktree link | KEEP | Unmerged work |
| tmp/orders | 632K | Evidence, handovers, plants | KEEP | Unmerged; also archived (195 files) |
| tmp/scripts, tmp/verify | small, 2.0M | The replay script and registry; gate runs | KEEP | Needed to rerun the recipes; the gate runs are the evidence for the PASS |
| target | 13G | Rust build output | DELETE | Rebuilt by cargo |
| tmp/qa1-clone | 3.7G (3.5G of it a target folder) | Finished QA round 1 clone | DELETE | Its 61 small result files are archived in arb-h-scratch-logs.tar.gz |
| tmp/qa2-clone | 19M | Finished QA round 2 clone | DELETE | Results are in orders/arb-h/qa2 |
| .venv, tmp/cargo-tmp, tmp/loop-skeleton, tmp/pytest-scratch, tmp/md-*-tests | small, 11M, 4.9M | Test setup and scratch | DELETE | Rebuilt by `scripts/test-setup.sh` |

## Goal relationship
It makes the rule "only the landing module may redirect" hard to switch off by accident or by a quiet configuration change, which protects the customer path that f20261205-4 repaired. It adds only tests, so customers see no change.
