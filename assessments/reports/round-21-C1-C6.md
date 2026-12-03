<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 21 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 10.0 | 0 | 0 | 0 |
| C6 Release | 7.8 | 0 | 2 | 1 |

C6 fails. Both majors come from the round-20 fix. That fix makes the rollback target "the `base_tag` of whatever release `current` names", and `current` is state that the rollback changes itself.

### C1 to C5: still at 10 (I found nothing new)
Revision 22 changes only release and rollback text (D 7.2, 10 items 2c and 8, 11.1, 11.3 step 4, 11.4, section 30). I re-read D 4.1 to 4.4, 6, 7, 8.2, 8.3 and 10. I found no new gap and no conflict with the work orders.

I spot-checked these "(checked)" claims against the code. All are verified:
- `check_csrf` is at handlers.rs:44. `verify_state` is at :609, `switch_toggle` at :717, `notice_action` at :742.
- `layout(title, user, csrf, body)` is at views.rs:49. `error_page` at views.rs:101 takes no user.
- The portal's migrations end at 6 (store.rs:165-167), and nothing defines a 7.
- The `Store` holds `Arc<Mutex<Connection>>` (store.rs:407).
- `#[cfg(test)]` appears 42 times in 39 files, as D 10 item 6 says.
- The migration runner is additive only: it forbids DROP, RENAME, DELETE and TRUNCATE (md-core/src/migrations.rs:75). It applies only the versions the code knows, so it ignores unknown higher versions (`apply`, :124-160).

### C6 findings

**C6-1 | Major | A second rollback in a row runs code that no backward check covered on that data.**
- What the design says:
  - D 11.4: "a second rollback straight after the first goes one release further back". WO-17e PASS tests exactly that ("two rollbacks in a row end with production running the release two back").
  - The design's own safeguard for "data old code cannot read" is the backward check, D 11.2 step 7. It runs only the base release's images on data migrated by the candidate.
- Sequence (verified from the text): promote R1 (base R0), promote R2 (base R1), rollback, rollback.
  - The first rollback goes R2 → R1. This is covered: R2's check ran R1 on data migrated by R2.
  - The second goes R1 → R0. R0 now runs on data migrated by R1 and R2, and written by R2's code. Migrations are never undone; D 12 row 28 itself says a rolled-back release leaves its migration.
  - R1's check covered only R0 on R1's data. No check ever ran R0 on R2's data.
- I searched D 11.4, 12 and 10 item 7. The refusal list in 11.4 (tag is not `current`, a promote is open, no base, base no longer kept) has no data-compatibility condition. The burned-migration stop (row 28) applies only to candidates.
- Additive migrations reduce the risk but do not remove it. New values that R2 writes into existing columns are exactly the "data old code cannot read" case the design names. So the rubric's "Database changes cannot strand a rollback" is not met for a path the design explicitly offers.
- Smallest fix: refuse a rollback whose base was not backward-checked against the data now on production. Concretely: compare `md-deploy status` migrations with those of the release being undone. If production has any migration beyond them (from a later rolled-back release), stop with "needs a person". Otherwise, require the owner's `--unchecked` with the reason stated, or a staging backward check of the base on the latest backup. Add it to the WO-17e PASS list.

**C6-2 | Major | Repeating an interrupted or stopped rollback targets the wrong release.**
- D 11.4: "A rollback undoes the release that `current` names … It points `current` at the base release's directory; `up -d --no-deps` … under maintenance with the same wait". So `current` moves first.
- Re-running a rollback is meant to be safe:
  - D 6.3 says `release resume` covers rollback and "runs the interrupted step again from its start; each step is safe to repeat (11.3)".
  - D 6.3, `rollback-stopped`: "Only `rollback <tag>` again, `rollback <tag> --force` … or `release resume <tag>` is accepted".
- The WO-17b `md-deploy` verb is `rollback`, with no tag. Its target is always "the `base_tag` of the release `current` names" (WO-17b SPEC and PASS).
- Failure case 1: R2 is being rolled back to R1, and the machine crashes during `up` after `current` already points at R1. Re-running the rollback, which is what `release resume` does, now undoes R1 and takes production to R0: two releases back.
- Failure case 2: the same rollback stops on the 5-minute wait after `current` moved (D 12 row 13). Then `rollback R2` and `rollback R2 --force` are refused by D 11.4's own rule ("the tag given is not the release `current` names"). The PASS item "`rollback --force` completes it" in WO-17e cannot pass unless the builder invents an ordering and an idempotency rule.
- Promote got an explicit rule for this (D 11.3 step 4, "already so, if the step is run again"). Rollback has none. WO-17e tests interrupted promote only, and its FILES list `resume` "for promote and close" only, although D 6.3 includes rollback.
- This is a claim contradicted by the design itself, and the fix is a design decision left to the builder.
- Smallest fix: record the tag being undone and its base in the rollback's intent. Pass both to `md-deploy rollback <tag>`. If `current` already names the base of `<tag>` for a release in `rollback-stopped` or with an unfinished rollback, finish `up` and `check` to that base instead of refusing or going further. Do the maintenance wait before moving `current`. Add a WO-17e PASS item: interrupt a rollback after `current` moved, then `release resume` ends on the base, not two back.

**C6-3 | Minor | Housekeeping does not protect the releases a rollback needs.**
- D 11.7: "Keeps the release directories of the last 5 releases". It does not say how "last" is ordered, or that `current` and its `base_tag` are always kept.
- Releases that are loaded but never go live (promote-failed, then rejected) also create directories on production. Enough of them could age out `current`'s own base, and in an extreme case `current` itself.
- D 11.4 does define the outcome (the rollback is refused), so this is not unhandled. But a builder meets the ambiguity, and a safe choice exists.
- Fix: "always keep `current`, its `base_tag`, and their images, plus the last 5".

### C6: how the requested sequences end (verified from the text unless marked inference)
- **(a1) Promote R1, promote R2, rollback, rollback.**
  - After the first rollback: `current`=R1 and `live`=R1's commit. R2 is `rolled-back` and its changes are `rolled-back`. Items that had been told released go to "Planned" with the fixed text.
  - After the second: `current`=R0, `live`=R0. R1 ends the same way. Items already "Planned" are sent nothing again.
  - The second rollback's data compatibility is unchecked (C6-1).
- **(a2) Promote R2 fails at check.** The automatic rollback goes to R1 and `current`=R1. `live` never moved, so no "base moved". R2 is `promote-failed`, its changes stay `staged`, and no customer status changes. Promoting R2 again is allowed because its base R1 is still `live`. R2's applied migrations match by hash, and R2's own check covered R1 on that data.
- **(a3) Rolling back R2 while R3's candidate exists (base R2).**
  - `live` goes back to R1, and R3 becomes `candidate-failed`, "base moved". `release resume` refuses it, and `release-reject` returns its changes.
  - If R3 were promoting, the rollback is refused.
  - If R3's candidate job is still running, approval is refused anyway because its base is not `live` (inference: the job may still write `candidate-ready`, but nothing lets that release be approved).
- **(a4) The base's directory has been cleaned.** The rollback is refused with the reason (D 11.4; WO-17b PASS). This is defined, but see C6-3.
- **(b) A superseded candidate, then a new candidate of the same set.** Each candidate records `base_tag` at its own step 1 (D 11.2 step 1; 10 item 2c). A superseded candidate is never loaded and is untouched by "base moved". The new candidate gets its own base. Consistent.
- **(c) The baseline.**
  - Its base is `none`, and it is accepted only while no `live` exists (D 10 item 8; D 7.2). Rolling it back is refused.
  - A failed baseline promote (automatic rollback refused) still ends `promote-failed` with maintenance off, by D 11.3 step 7 and D 6.3. A builder can settle that safely, so no deduction.
- **(d) `md-deploy rollback` inputs.** The verb has no tag (WO-17b). Its PASS list ("returns to the `base_tag` … refuses when that release has no base or the base's directory is gone") agrees with D 11.4. WO-17e's PASS list agrees with D 11.4 too, except for repeating a rollback (C6-2).

C6 = 10 − 1.0 − 1.0 − 0.2 = **7.8**.

### Round-20 findings
All three are fixed in the text (verified):
- **The major.** The `previous` link is gone (D 11.1). Each release records `base_tag` (D 7.2). A second rollback is defined (D 11.4). A rollback naming an older release, and one during an unfinished promote, are refused (D 11.4; WO-17e PASS).
- **Minor: the baseline's base.** It is `none` (D 10 item 8; WO-17c PASS).
- **Minor: resume on "base moved".** The states it reaches are listed, `release resume` refuses it, and the answer is `release-reject` (D 10 item 2c; WO-17e PASS).

The fix introduced C6-1 and C6-2. C6-2 also touches "every step is safe to repeat", which falls under C10, so the C7 to C13 reviewer may want to look at it.

### What I could not check
- I could not check whether old binaries tolerate the realistic new-value cases in existing columns. That would need code that does not exist yet, so C6-1 is judged on the design's own stated safeguard.
- I did not run anything: no cargo, scripts or Docker, per the task rules.
- I used no CodeGraph (it hangs on this host) and no Graphify. I read the plan files directly and used grep and Read on crates/ instead.
