<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 16 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 8.8 | 0 | 1 | 1 |
| C6 Release | 10.0 | 0 | 0 | 0 |

C5 fails the 9.8 pass mark. The other five pass.

### C1 to C4 and C6: no findings (verified against the text, with code spot-checks)
- C1: D 4.2 gives the form, the exact wording of every refusal (empty text, more than 4000 characters, failed CSRF check, ended session, 21st item of the day), the acknowledgement, and works without JavaScript. D 4.5 states what is sent. Unchanged in revision 17.
- C2: `rev` is taken in the same transaction as each write, behind one mutex (D 4.4). Pages are written, synced, then the cursor is saved. Restore handling covers epoch, uid, `/blank` and the deletions log. Outages are covered by D 12 rows 1, 2 and 39. Unchanged.
- C3: the triage schema, `needs-person`, grouping in the batch and the program checks (D 7.1, WO-13) are unchanged and still hold.
- C4: `batch-approve`, `change-retry --approve-harder` and `release-approve` all need a terminal and record what was approved. `approval-check` compares the brief's hash. `--ease` is now required for every release (D 16.4 safeguard 2, D 16.5, WO-17d PASS). That agrees with D 7.2's "where 16.5 requires one", because 16.5 now requires it every time.
- C6: D 11.1 to 11.5 and D 10 item 2c are unchanged and still hold.
- Code spot-checks (verified):
  - `check_csrf` is at handlers.rs:44, `verify_state` at :609, `switch_toggle` at :717, `notice_action` at :742.
  - `/healthz` returns only `version` (:982-984).
  - `SEED_PLANS` is at store.rs:195. The Store holds one connection in `Arc<Mutex<Connection>>` (store.rs:407, :428). `sessions.created_at` is at store.rs:35.
  - The last portal migration is 6 (store.rs:167), so 7 is next.
  - `FORGOT_BODY` is at content.rs:148 and `slot_line` at :476.
  - `layout` is at views.rs:49 and `error_page` at :101.
  - The `/login?next=` redirect is at error.rs:118.
  - The migration runner forbids DROP, RENAME, DELETE and TRUNCATE (migrations.rs:75).
  - `0.0.0.0` is fixed at docker.rs:116.
  - `#[cfg(test)]` occurs 42 times in 39 files.

### C5 findings
**C5-1 | Major | A change being rebuilt after a staging withdrawal has no defined end if the set's release is rejected or `live` moves.**
- When staging fails, the offending change is withdrawn, "every later change returns to `approved` and is rebuilt in order", and "a new candidate starts when the rest are rebuilt" (D 10 item 5; D 11.2 step 8).
- The design never says what state the release is in during that rebuild. None of D 6.3's states fits, and "withdrawal" is not one of the listed `candidate-failed` reasons. It also never says whether the set now "has a candidate" (D 10 item 2b) or has "not reached its candidate".
- If `live` moves in that window (a rollback of the previous release, which nothing forbids), D 10 item 2c marks "every set release not yet promoted `candidate-failed`". D 10 item 2b then says the set "is not parked … the owner runs `release-reject`".
- `release-reject` handles only "the set's `staged` and `reviewed` changes", then removes the branch and worktree and closes the set (D 6.3). Changes that are `approved`, `building` or `built`, or are waiting after a review that ended `session-failed`, get no next state. Their branch is removed under them, possibly while a build job is still running. `set-park`, which would requeue them, is "allowed until the set's candidate starts" (D 10 item 2a), so it cannot be used.
- This is the same kind of gap as round 15's C5 major, on the reject path. WO-17c's PASS ("a new candidate after the rebuild") and WO-17e's PASS (release-reject from `candidate-failed` etc.) do not cover it.
- Whether this case is parked or rejected, and what the old release record becomes, is left to a builder.
- Smallest fix: in D 11.2 step 8, say the release becomes `candidate-failed`, reason "change withdrawn", and that until the new candidate starts the set counts as not having reached its candidate (so D 10 items 2a and 2b apply). Or extend `release-reject` to send every change still in the set to `approved` (or `withdrawn`) and to wait for a running job, as 2a does. Add a WO-17c or WO-17e PASS case for it.

**C5-2 | Minor | The batch calls a certain review failure only a "may".**
- D 7.1 marks a row "may make a first-time task harder" when its `NEW WORDS` list is not empty, whatever its `TASK`. `batch-approve` refuses only rows marked "makes …" (D 16.4 rule 2).
- But D 16.4 safeguard 1 makes a non-empty program `NEW WORDS` list fail review in every case: "the program's `NEW WORDS` list for the change must be empty … `review-failed` … unless the owner approved it with `--approve-harder`". So a "may" row approved without the flag is certain to be built and then fail review. The owner can recover with `change-retry --approve-harder`, but that requeues and rebuilds the change (D 6.2).
- WO-16b's PASS says such a change "is reviewed on" after `change-retry --approve-harder`. That reads as if only the review resumes, which disagrees with D 6.2.
- The outcome is defined, so this is wording only.
- Smallest fix: word the mark "will fail review without `--approve-harder`" (or have `batch-approve` refuse it like a "makes" row). In WO-16b say "is requeued, rebuilt and then passes review".

### C5: checked and sound
- (a) State against park and reject:
  - `set-park`, and the automatic park of D 10 item 2b, cover `approved`, `building`, `built`, `reviewed` and a change waiting after a review that ended `session-failed`. All go to `approved` at the head of the queue, and the branch and worktree are removed.
  - `build-failed`, `review-failed`, `withdrawn` and a build that ended `session-failed` have already left the set, with the branch reset (D 10 item 2).
  - Release-reject from a candidate is fine whenever every change is `reviewed` (D 11.2 requires that before a candidate starts). The one hole is the rebuild window in C5-1.
  - Small observation, no deduction: D 6.2's `session-failed` row does not list the D 10 item 2a move to `approved`. D 10 item 2a and the WO-16a PASS state it plainly.
  - Inference, no deduction: an interrupted change's leftover intent marker on park is not mentioned. Removing it is the obvious safe choice, since the worktree is gone.
- (b) `change-retry` across work orders: WO-15b creates it and requeues. WO-16a adds the interrupted-change rebuild in place (D 6.3). WO-16b adds review-only retry, back to `built` (D 6.2 failed-states row, D 10 item 2). FILES, SPEC and PASS agree, except for the WO-16b wording in C5-2.
  - Defined but inconsistent: an interrupted review is rebuilt in full (D 6.3: "for a build or review … built again"), while a review that ended `session-failed` is only reviewed again. Not a deduction.
- (c) Applying the harder check to every change:
  - For a change with no customer text, `TEXT` is empty, so the program's `NEW WORDS` list is empty. This follows from D 16.4 ("every word of `TEXT` that is not in `customer-words.txt`"); it is not stated outright.
  - A class B wording fix that uses only words already shown somewhere on the site passes. WO-16b's PASS has a `dashboard` wording fix with no new word passing, and WO-15a's PASS checks the "may" mark.
  - Truly new words need `--approve-harder`, given at the batch (7.1, any row) or afterwards. This is workable and not an unbuildable trap. The only weakness is the "may" wording in C5-2.

### Round-15 findings
- C5 major (parking a set with a waiting change whose review ended `session-failed`): confirmed fixed (verified). D 10 item 2a now includes that change, D 10 item 2b inherits it ("parked"), and the WO-16a PASS reads "parking a set in that state returns that change to `approved` with the others".
- C5 minor (state after a review-only retry): confirmed fixed (verified). The D 6.2 failed-states row now says "`built`, and the review runs again". The WO-16b FILES and PASS agree.

### What I could not check
- I ran nothing (read-only rules). Behaviour of `claude`, n8n, systemd and KVM was not checked, and those claims carry "(to verify, WO-n)" marks with fallbacks.
- CodeGraph was not used because it hangs on this host (the brief's instruction). Graphify was not used because it writes `graphify-out/`, which a read-only task forbids. I used grep and Read instead.
- The judgement that C5-1 is a realistic case (a rollback during a rebuild after a staging withdrawal) is an inference from D 10 items 2b, 2c and 5 and D 11.2 step 8. The quoted passages are verified.
