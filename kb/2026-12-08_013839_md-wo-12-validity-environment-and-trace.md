---
type: Finding Log
title: "Order 12: how long its results stay valid, where they were shown, and the chain behind them"
description: "Companion to the what-it-proved note of order 12: dependencies, environment, trace, limits, independence, load sensitivity and routing, so the work need not be doubted or redone."
tags: [tier-0, md-wo, proof, wo-12, validity, environment, traceability]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-08T01:38:39Z }
sources:
  - id: extends
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_001505_md-wo-12-what-it-proved.md
    title: "Extends: the first note of order 12"
  - id: archives
    resource: /opt/git/minedefender-tier0/archive/md-wo/12-evidence.tar.gz
    title: "facts.md, report-round0.md, report-round1.md, report.md, pass.md, qa/verdict*.json, gate files; file names of the other two 12 archives"
  - id: plan
    resource: plan/2026-12-02_tier0-loop-work-orders.md
    title: "WO-12 text; line 77 names G7 for 12"
  - id: register
    resource: docs/regression-register.md
    title: "Rows RG-025 to RG-040"
  - id: host
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_010500_build-host-environment-on-2026-12-08.md
    title: "The host today (not re-measured here)"
---

# Order 12: validity, environment and trace

Not a formal proof. `codegraph` hangs on this host and no graphify graph exists, so this note was made with ls, grep, tar and reading (the documented fallback). No recipe was run. Register: `kb/md-wo-results-register/12.tsv` (13 lines: 8 results, 5 open).

## Valid while
| Result | Depends on | Voided by | Quick check |
|---|---|---|---|
| Red then green | `scripts/loop-{install,tick,status,lock,intent,alert,register}.sh`, `scripts/tests/loop-skeleton.sh` | removal of a case; a change of any loop script | `MD_LOOP_HOME=$PWD/tmp/lsk/home scripts/tests/loop-skeleton.sh` (about 40 s) |
| Service ticks every 2 minutes on loopback | n8n 1.123.103, the systemd user session, `ops/n8n/md-loop-n8n.service`, `ops/n8n/loop.json` | an n8n upgrade; a change of the unit or workflow | `systemctl --user is-active md-loop-n8n.service; ss -ltn \| grep 5678` (touches the real loop home) |
| Time limit | the systemd user session; `RuntimeMaxSec` in the workflow | a systemd change | case `c1` of loop-skeleton.sh |
| Install reads its list in full; empty or duplicate list refused | `scripts/loop-install.sh`, `ops/loop-install.list` | a change of the reader | cases `i-l4`, `i-l5`, `i-l6`; RG-035, RG-036, RG-039 |
| Low-disk notice | `scripts/loop-tick.sh`, `scripts/loop-alert.sh` | a change of the notice rule | cases `l1` to `l5`; RG-027, RG-037 |
| tick.log format | `scripts/loop-tick.sh`, the name registry | a new word or field | cases `t1`, `t2`; RG-028, RG-038 |
| Gate PASS | `scripts/verify.sh` (five steps then; six from order 26 on) | any later commit | `scripts/verify.sh`, then `tmp/verify/latest.json` |

## The environment it was shown in
| Tool | Recorded in the evidence | Host today |
|---|---|---|
| n8n | 1.74.3 before the upgrade, 1.123.103 installed (`orders/12/facts.md` row 14; the journal shows 1.123.103) | not stated in the host note |
| node | v22.5.1 (under nvm), `facts.md` and `steps` of the gate | v22.5.1 |
| systemd | 249, user session `running`, `facts.md` | not stated in the host note |
| clippy | 0.1.99 (58cf8f9c35 2026-10-13), `steps/02-clippy.json` | 0.1.99 |
| pytest | not recorded (the gate had five steps; no regression step) | not stated in the host note |
| Python, bash, rustc, cargo, git, kernel, Docker | not recorded | Python 3.13.18; bash 5.1.16; rustc and cargo 1.99.1; git 2.34.1; Linux 6.8.0-149; Docker client 29.10.1, server 24.0.6 |
| load, processors | not recorded | processors 40 |

The first n8n install took about 8 minutes (`npm-install.log`). The worktree was moved from `/home/weiyeh/md-wo/12` to `/mnt/tmp/md-wo/12` after it; nothing installed holds a worktree path.

## Trace
| Link | What and where |
|---|---|
| Requirement | WO-12 in `plan/2026-12-02_tier0-loop-work-orders.md` (order.md was not kept); line 77 "G7 for 12" (what G7 says: not read here) |
| Rulings and escalations | none (handover); the order's name additions are in `orders/12/names.md` |
| Order and branch | order 12, branch `wo/12`, merge `f3eb6fe18ecd4006c081a36e1253ab783b0395be` |
| Commits | `bc89648c7297ca5fe63b1d721f787a7255ce4069` (red), `6059061080d92e9a3aa1e081a86fc4214aad8c5d` (round 0), `34f30715aee571b07f4e4b26528ca699272b5622` (round 1), final `48becdfbfd4a354cb83d24f017880890c9aea26f` |
| Tests | `scripts/tests/loop-skeleton.sh` (106 PASS at the end; 118 by order 26c) |
| RG rows | RG-025 to RG-034 (QA round 1, fixed 34f3071), RG-035 to RG-038 (round 2, fixed 48becdf), RG-039 (round 3, fixed 78bedeb), RG-040 (round 3, test stays); `tests/regression/test_loop.py` |

## Where each result ends
| Result | Covers | Explicitly outside |
|---|---|---|
| Ticks | 10 minutes at `6059061`, before the format change | the final tick.log format (two live lines only); the live loop at later commits |
| Time limit | `systemd-run --user` directly | the n8n command path (QA saw only the `RuntimeMaxSec=100` setting in the workflow file) |
| Install | the list as written in `ops/loop-install.list` (9 paths) | the pinned folder of the live loop (reinstalled from a throw-away clone at `48becdf`; whether it still runs that commit: not shown) |
| n8n | version 1.123.103 | its security notes (not fetched); two start-up warnings |
| RG-026 | the first note says source-text reading only | the register row names a test for it; both are given |
| Gate PASS | commit `48becdf` | later commits |

## How independent the check was
| Result | Check |
|---|---|
| Service and loopback | QA round 1 read the live `tick.log` (11 lines to 22:30:11Z) and the builder's hook log; it did not re-observe the 10 minutes (`orders/12/qa/verdict.json`) |
| Time limit, install, tick, alert | QA ran `loop-skeleton.sh` itself (97 PASS in round 2) and a direct `systemd-run` for `c1` |
| Live failure notice | QA read `live-alert.md`; it did not re-run it (`qa/verdict-r2.json`, item f) |
| Final state | QA round 3 PASS: B3 and B7 9.8, other items 10.0 (`qa/verdict-r3.json`) |
| Red then green | builder's runs (`red.out`, `test-run-final.log`) |

## Load sensitivity
None recorded. The gate took 49 s warm and 3 min 34 s at `6059061` (cache state, not load). No result is known to depend on load; no result has its load recorded either.

## Depends on, and depended on by
Rests on the gate (order 01 and its wrapper) and on n8n installed globally. Order 13 reuses the loop home, `loop-lock.sh` and the install list; its revision 45 changes the lock rule. Order 26 fixed RG-039. Order 26c added clock tags to `loop-skeleton.sh`. The live loop home `~/.local/share/md-loop/`, the pinned folder `~/.local/lib/md-loop/` and the user unit are outside the worktree and still in use.

## Routing lessons
Builder and QA both `sonnet (claude-sonnet-5-5)` in `orders/12/report.md` and the QA verdicts. Three QA rounds, two failed. No escalation exists, and no file classifies the causes. The register rows RG-025 to RG-038 describe defects of the built scripts and tests found by QA (for example a dropped last list line); I record the cause as not recorded (specification 0, builder 0 by a row). Tool calls 48, 17 and 7 (about 72); tokens unavailable in all three records.

## Handling class of the evidence
No secret-like name in the three archives. `live-dbus.out` and `live-alert.run.log` record desktop notices on the owner's machine (judged by name; not opened; quote results only). Do not look inside `~/.n8n`: it links to an unmounted disk and was not touched. May quote: results, commits, file names.

## When to check again
Last shown 2026-12-03 at `48becdf` (gate 23:10:41Z to 23:11:30Z; 2026-12-04 03:10 at +04, the clock the first note uses). Check again when n8n, node or systemd changes, when a loop script or the install list changes, and when the live loop is restarted from another commit.

## Goal relationship
This order built the heartbeat of the improvement loop: it wakes every two minutes, takes a lock, runs hooks and says plainly when it cannot. It serves the aim of a loop that runs by itself and tells the owner when it stops.
