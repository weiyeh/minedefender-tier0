# How to resume this work in a new session

Written 2026-12-02. Read this file first; it replaces the conversation that produced it.

## What the owner asked for

1. A rubric for what a working Tier 0 virtuous loop means.
2. Iterate the design until **every rubric criterion scores 9.8 or more** from independent scorers.
3. Only then present the step-by-step plan, detailed enough for executors and coders.
4. Write each iteration's assessment into `assessments/`. In chat, report only the average
   score and PASS or FAIL.

## Where everything is (all under `/opt/git/minedefender-tier0/`)

| File | What it is |
|---|---|
| `plan/2026-12-02_tier0-loop-rubric.md` | The rubric: C1 to C13, deduction rules, table of rounds |
| `plan/2026-12-02_tier0-feedback-loop-design.md` | The design (revision 8; its header says which) |
| `plan/2026-12-02_tier0-loop-work-orders.md` | The work orders (revision 7; its header says which) |
| `plan/tier0-road-to-production.md` | The wider staged plan and inventory |
| `assessments/README.md`, `round-NN.md`, `reports/` | Scores per round and the scorers' full reports |
| `kb/2026-12-02_025251_per-customer-allocation-required-and-built.md` | Owner's per-customer requirements (R117) beside the build |
| `/opt/git/minedefender/docs/architecture/DECISIONS_LOG.md` | Rulings; R117 and R118 added 2026-12-02; open Q119 to Q121 |
| `/opt/git/secret-tech/prompts/` | The owner's standing rules for agents and delegation; follow them |

## State when this was written

- **Round 29 passed** on 2026-12-02: design revision 30 and work orders revision 29, average
  9.94, every criterion at or above 9.8. See `round-29.md`. This is the plan to build
  from. It has 37 orders: the 33 that passed in round 25, plus WO-22 to WO-25 (contract
  files, stubs, served contracts, fixtures, a regression runner, and a step where stubbed
  work meets the real components), with an effort estimate for each order.
- Round 25 passed the earlier plan (design 26, work orders 25). Rounds 26 to 28 failed on
  the way to this one. Rounds 1 to 24 failed.
- The pass is of the design and its work orders, not of a built loop. Nothing of the loop
  is built. Nothing is committed.
- Four minors are carried forward and listed in `round-29.md`.
- The passed plan files must not be edited without re-scoring. If they are changed, say so
  and score the changed criteria again.
- `tmp/scripts/apply-rev27.py` to `apply-rev30.py` are the record of what each of the last
  revisions changed. They have been run; do not run them again.
- The Tier 0 stack was running from `/opt/git/minedefender-tier0` on localhost only (stop
  with `tmp/scripts/dc.sh down`).

## What to do next

1. Present the step-by-step plan to the owner (done in the session that reached the pass;
   it is the work orders file: section 2 gives the order, section 3 each order).
2. Wait for the owner's decisions (below). No work order starts before the owner approves
   it (ruling O2) and the decisions it names.
3. When the owner says go: issue WO-00 first, then the parallel groups in the order of the
   work orders file, each to a builder under the owner's delegation policy, each checked by
   a reviewer that did not build it. Fold the four carried minors of `round-29.md` into their orders when
   those are issued.
4. WO-19 scores the built loop from evidence against the same rubric.
5. In chat, report scoring rounds as three things only: round number, average score, result.

## Decisions waiting on the owner

Design section 14 (G1 to G13), chiefly: move the working copy to ext4; first commit and a
private remote; production host and name; the contract ruling (G10); AI processing of
feedback (G11); the staging virtual machine (G13). Also Q119 to Q121 in the decisions log.

## Things a new session must not get wrong

- `/mnt/opt` is a fuseblk disk: `chmod` is ignored and 4 tests fail there; the gate passes
  on ext4.
- `codegraph` hangs on this host; use graphify and direct reading.
- Never start the stack with the base compose file alone; use `tmp/scripts/dc.sh`.
- Commit, push, delete and publish only on the owner's word.
