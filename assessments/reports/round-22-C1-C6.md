<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 22 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 10.0 | 0 | 0 | 0 |
| C6 Release | 8.8 | 0 | 1 | 1 |

C6 is below the 9.8 pass mark.

### C1 to C5: no findings
Revision 23 changed only 11.3 step 7, 11.4, 11.7, 12 rows 49 and 50, and 6.3 (section 31). None of these touch C1 to C5. I re-read sections 4, 6, 7, 8 and 10 and found nothing new against the rubric's "10" text.

I spot-checked these "(checked)" claims against the code, and all of them hold (verified):
- `check_csrf` is at handlers.rs:44. `verify_state` is at handlers.rs:609, `switch_toggle` at :717, `notice_action` at :742.
- `layout(title, user, csrf, body)` is at views.rs:49 and has 30 call sites. `error_page` takes no user (views.rs:101).
- Portal migrations run 1 to 6 (store.rs:162-167), so 7 is the next free number.
- The runner refuses DROP, RENAME, DELETE and TRUNCATE (md-core/src/migrations.rs). It ignores versions newer than the ones it knows, because `apply` iterates only its own list. So "old code ignores migration versions it does not know" (11.2 step 7) is true.
- `Store` holds `Arc<Mutex<Connection>>` (store.rs:406-407), so the cursor proof's premise holds.
- `site.rs:122` sets `no-referrer`.
- `#[cfg(test)]` occurs 42 times in 39 files.
- The compose file has the eight images that 8.4 and 11.3 step 4 name.

### C6 findings

**C6-1 | Major | After a rollback leaves a migration on production, nothing says how the loop gets back to releasing. The one route the design names leads back into the same stop.**

Evidence (verified by reading the text; the runner's behaviour verified in code):
- A rollback after close leaves the undone release's migration applied. D 12 row 28 says: "A rolled-back release left a migration on production | Candidate stops: 'burned migration'".
- Every later set starts from `live`, which is the base, and that branch lacks the migration. So every set's candidate stops at 11.2 step 2 with "burned migration <n> in <store>: needs a person" (D 10 item 7).
- Nothing stops `loop-tick` from forming and building further sets in the meantime (D 7.1 "Approval never waits"; D 10 item 2). AI build hours are spent on sets that cannot release, and each one ends `candidate-failed` and needs a `release-reject`.
- Nothing in the design says what the person does. I searched for "burned", "fix forward", "includes-rolled-back" and "migration". The only fix-forward text is in 11.4 "One step back, and no further" and row 49, and both are about a refused second rollback, not about row 28.
- The one route the design does offer works against the owner. D 10 item 8 lets a supervised release carry a rolled-back release when the owner names it with `--includes-rolled-back`, "which says the owner has fixed or reverted it on `main`". If the owner reverts it, the migration file goes too, and the candidate stops again with "burned migration".
- The runner also rules out reusing the number: a different migration under the same version hits `HistoryRewritten` (migrations.rs, `apply`). So the only working way forward is a supervised release that keeps the burned migration byte-identical, with any fix in a new migration. Or the owner restores the pre-deploy backup by hand, which loses data written since.
- WO-18 must document "the recovery for each row of D 12 that needs the owner". For row 28 its builder would have to invent the recovery, which is a design decision left to a builder.
- This matters for C6's "10": a database change strands the loop's own "one command produces a candidate" until a person acts, and that person's action is undefined.

Your walk, on this point: promote R2, roll back R2 to R1, then promote R3 with base R1.
- R3 cannot be a loop set's release, because of the burned migration. It can only be a supervised release from `main` that keeps R2's migration with the same hash.
- If R3 is built that way, its backward check runs R1 on a copy of production that already holds R2's and R3's migrations.
- The last rollback, R3 back to R1, is then allowed. R3 was promoted, not returned to; the refusal applies only to a release that production was returned to by a rollback. That rollback is covered by the backward check (inference from 11.2 step 7 and 11.4).
- So the walk works once the path is known. The gap is that the design never states the path.

Smallest fix, in D 10 item 7 or row 28:
- After a rollback that left a migration, the next release must be a supervised release from `main` that keeps that migration unchanged (same number and SQL; corrections go in a new migration), with `--includes-rolled-back <tag>`.
- In item 8, "reverted" must keep the migration.
- `loop-tick` forms no new set while production has a migration that `live` lacks. That condition shows in `loop-status`.
- Add a WO-17c PASS case for each of these, and add the recovery to WO-18's procedure note.

**C6-2 | Minor | D 6.3 says `promote-failed` always ends with maintenance off, but the baseline case leaves it on.**

Evidence (verified):
- D 6.3 line 374: "`promote-failed` (load or backup failed, or the deploy failed and rolled back by itself, before close; maintenance is off afterwards)".
- D 11.3 step 7, row 50 and the WO-17e PASS all say a failed baseline deploy is `promote-failed` with "maintenance stays on" and no rollback.
- 11.3 step 7 settles it, so a builder can resolve it safely. But a state-machine builder reading 6.3 would meet the contradiction.

Fix: add to the 6.3 parenthetical "or the baseline's deploy failed (no rollback; maintenance stays on, 11.3 step 7)".

Score: 10 - 1.0 - 0.2 = 8.8.

### Your checkpoints (a) to (e)
- **(a) Is "one command goes back" met?** Yes, for the release that was just promoted, which is exactly the case its backward check covers. A further rollback is refused rather than attempted, with the owner's two ways out named (11.4, row 49, WO-18 SPEC). By the brief's own rule, a limit stated openly with what the owner does about it is not a deduction. "Cannot strand a rollback" is met for the rollback itself. The forward path is C6-1. (Verified in text.)
- **(b) The R2/R3 walk:** see C6-1.
- **(c) Interrupted and stopped rollbacks: consistent.**
  - 11.4 records the tag and base first. "Safe to repeat" continues against the recorded base. The new-rollback refusals apply only to new rollbacks.
  - 6.3 `rollback-stopped` accepts only `rollback <tag>`, `--force` or `release resume`.
  - WO-17b `md-deploy rollback <tag>` accepts a tag whose base `current` already names, and then only finishes `up`.
  - The WO-17e PASS covers an interrupted rollback continued by `resume`, and a stopped one completed by `--force`. (Verified.)
- **(d) Failed baseline deploy with maintenance on:** the exit is defined. The owner promotes again, or rejects and cuts a new baseline (allowed while no `live` exists), and step 6 then turns maintenance off. Only the wording in C6-2 is off.
- **(e) D 11.7 against 11.4's last refusal: consistent.** 11.7 always keeps the running release, its base and their images, and every image tag a kept release names. So the refusal "base's directory and images no longer kept" can only come from files removed by hand, as 11.4 says. (Verified.)

### For the C7 to C13 reviewer (outside my scope, not scored)
- D 11.7 says `loop-clean` keeps and removes release directories and images "on both machines", and "never one a `md-customer-*` container runs", which applies on production.
- But `md-deploy` has no cleanup verb. WO-17b lists load, precheck, backup, up, check, status, rollback and fetch-backup, and says it "refuses any other verb".
- So nothing defined can remove anything on production. Either production's images and directories grow without limit, or the WO-18 builder has to add a deleting verb to the production deploy account. That is a security decision for C8, C10 or C12.
- It does not harm rollback: nothing is deleted, so nothing rollback needs goes missing.

### Round-21 findings
- **C6 Major, second rollback onto unchecked data: fixed.** See 11.4 "One step back, and no further", the refusal list, row 49, the WO-17e PASS and WO-18. (Verified.)
- **C6 Major, repeated rollback targeting the wrong release: fixed.** Intent is recorded before `current` moves, "Safe to repeat" applies, the WO-17b verb takes a tag and allows a repeat, and 6.3 agrees. (Verified.)
- **C6 minor, housekeeping not protecting what rollback needs: fixed in 11.7 and the WO-18 PASS.** (Verified.) The new problem on production is noted above.

### What I could not check
- I ran nothing (no cargo, no scripts), so behaviour at runtime is unverified.
- C1 to C5 were re-read for changes in this revision, not re-audited line by line.
- Per the brief, I did not use codegraph (it hangs) or graphify; I used Read and grep.
