<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 14 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 8.6 | 0 | 1 | 2 |
| C6 Release | 10.0 | 0 | 0 | 0 |

C5 fails the 9.8 pass mark. C1 to C4 and C6 pass.

### C1 to C4: no findings
I re-read D 4.2, 4.4 (cursor, restore, deletions log), 6.4, 7.1, 7.2 and the matching orders (WO-04a/b/c, 05a/b, 14, 15a/b). Nothing has regressed since round 13. The one new owner-facing rule (`--approve-harder` at review) only makes things stricter. It does not weaken any approval, so it costs nothing under C4. Its gap is scored under C5 (C5-2). (verified by reading)

### C5 findings
**C5-1 | Major | A review that ends `session-failed` cannot be retried "review only" if the change has already left the set.**
- D 6.2, `built` row (line 349) says: "`session-failed` (review stopped by a limit, or its output failed the schema; a retry runs the review only)".
- D 10 item 2 (lines 796-799) says: "A change leaves the set when it ends `build-failed`, `review-failed`, `session-failed` or `withdrawn`: the branch is reset to the commit before it, and the set goes on with the next change without waiting for the owner. A change the owner then retries joins the end of the queue, for a later set."
- After that reset, the change's commits are on no branch. A later set starts from the current `live`. There is nothing in place to review, and the old gate verdict was taken on another base.
- WO-16b PASS asks for both: "a review stopped by its time limit ends `session-failed` and a retry runs the review only". The builder therefore has to choose: either keep the set waiting, like an interrupted change (against item 2), or rebuild on retry (against D 6.2 and the PASS). That is a design decision left to a builder.
- It is a realistic case: the review has a 30-minute limit and a schema check. I searched "review only", "session-failed", "leaves the set" and "joins the end". No other passage settles it.
- Smallest fix: one sentence in D 10 item 2, for example: "A review `session-failed` does not leave the set: the branch keeps the change and the set waits, as for an interrupted change, until `change-retry` runs the review again, or `change-reject`/`change-supervise`, which reset the branch." Or else drop "review only" from D 6.2 and from WO-16b.
- Status: verified (the text conflict). That the case is realistic is my inference.

**C5-2 | Minor | `--approve-harder` on a `TASK: none` change: when it can be given, and what happens after the harder check fails one.**
- At batch time the mark "makes a first-time task harder" depends on `TASK` (D 16.4, lines 1351-1353). The review check applies "whatever `TASK` says" (lines 1449-1457).
- Nothing says `batch-approve` accepts `--approve-harder` on a row that is not marked. The D 7.1 syntax (line 488) allows any id, so it is acceptable as written. WO-16b PASS needs it: "the same change approved with `--approve-harder` is reviewed on". WO-15b PASS tests only marked rows.
- The batch does not warn the owner when a `TASK: none` brief has a non-empty `NEW WORDS` list. So in practice the owner meets this check only as a `review-failed`.
- After that failure there is a defined end: D 6.2 allows retry, reject or supervise. That is why this is not a Major.
  - Retry is useless when the cause is `NEW WORDS`. That list comes from the fixed brief, so the change fails again.
  - Reject tells the user "Not planned" about a fix the owner wanted.
  - Only `change-supervise` gives the owner a way to accept the harder change.
- A builder can settle this safely: accept the flag on any approved row and record it in the "decision per row".
- Smallest fix: in D 7.1 and 16.4, say that `--approve-harder` may name any approved change and is recorded in the approval record. Add that the batch shows "may make a first-time task harder" on any row whose `NEW WORDS` is non-empty, whatever `TASK` says.
- Status: verified (text). Inference: no passage gives a re-approval route other than supervise.

**C5-3 | Minor | The diff given to the review session includes the map lines that `map-sync` added.**
- `map-sync` edits `ops/first-time-paths.txt`, a protected path, before the commit (D 8.5 line 680; D 16.4 lines 1427-1431).
- The review session gets "the brief and the diff" (D 8.1). WO-16b asks it "is anything outside the brief touched". A brief may not name a protected path (D 7.1), so a faithful session can fail every change that adds a helper.
- WO-16b PASS still expects such a change to be "reviewed normally".
- A builder can settle it safely: leave the map file out of the session's diff, or tell the prompt that those lines are the loop's own.
- Smallest fix: one clause in D 16.4 "Keeping it complete" or in WO-16b SPEC.
- Status: verified (text).

C5 score: 10 - 1.0 - 0.2 - 0.2 = 8.6.

**The four points you asked me to press:**
- **(a) Per-side map rule: unambiguous.** Walked through with `onboarding_page`, which is in `views.rs` (verified) and listed only as "set up a device" (D 16.4, line 1415):
  - Rename: the parent side gets "set up a device" from the parent's map. The new name gets `unclassified` from the commit's map after `map-sync`. `path-tasks` reports both. With `TASK: none` the rule at review fails it (no `not-first-time` on the region), so `review-failed`. The harder check also runs, and `unclassified` counts for every first-time task.
  - Move to another file: the same result. The map is keyed by file and name, so the old line goes and a new `unclassified` line comes.
  - Split into two functions: the original keeps its class in both maps (`map-sync` never changes a class). The new helper is `unclassified`. The result is the same as for a rename.
  - Deletion: only the parent side exists, with "set up a device", so `review-failed`.
  - A release classes the `live` side by `live`'s map, so a pure deletion is caught there too (line 1442).
- **(b) WO-16b PASS cases.** Each is consistent with D 16.4:
  - Rename and delete with `TASK: none`: `review-failed`. `onboarding_reveal` is a handler at `handlers.rs:667` (verified).
  - `notice_action` (`handlers.rs:742`, `enable_egress` at `:748`, verified): the region carries `not-first-time`, so the rule at review passes it. The harder check then fails it, as the PASS says.
  - Wording fix in `dashboard` (`:682`) and a change in `account_page` (`views.rs:713`): both pass.
  - Reachability: "the same change approved with `--approve-harder`" depends on C5-2. The PASS phrase "is reviewed on" is acceptable, because the other review questions can still fail the change.
- **(c) `--approve-harder` when `TASK: none`.** The owner can give it, since the syntax does not forbid it, but has no reason to at batch time. After the failure the path is retry, reject or supervise, which is defined but heavy. That is a Minor (C5-2), not a Major, because the ending is defined and supervise keeps the items "Planned".
- **(d) Order of checks and what happens to the branch.**
  - The order is defined: `path-tasks` runs first ("path map error", then the `TASK` rule), then the session, then the harder check, which needs the session's answer.
  - On `review-failed` the branch is reset to the commit before the change (D 10 items 2 and 4).
  - The design does not say whether the session still runs after a program-check failure. Nobody can observe the difference except in cost, so a builder can settle it safely. No deduction.
  - The branch on a review `session-failed` is C5-1.

### C6: no findings
- D 11.3 step 4 guard (lines 971-973) matches WO-17b PASS ("running `up` again for the same release leaves both links as they are").
- I traced auto-rollback followed by a second promote, and an interrupted `up` followed by `rollback`. Both leave `previous` and `current` correct.
- G1 is an owner decision, named with what it blocks and a recommendation (D 14), so it is not a deduction.

### Spot-checks of "(checked)" claims (all verified)
- `handlers.rs`: `check_csrf` at :44, `verify_state` at :609, `switch_toggle` at :717, `notice_action` at :742.
- `views.rs:49` `layout`; `error.rs:118` `/login?next=`; `docker.rs:116` and `tests.rs:1812` both `0.0.0.0`.
- `#[cfg(test)]`: 42 occurrences in 39 files.
- `smoke.sh:31-32` `TARGET_URL`/`TARGET_CLASS`; compose `hosting` `depends_on` at 345-355; `name: minedefender-phase1`.
- Dockerfile network use: `apt-get` in the builder and runtime-base stages, `cargo build --locked`, and the pocketbase download at 222-230.
- Minor discrepancies, no deduction: WO-13b says "17 source files besides `tests.rs`". `ls` shows 18 entries including `tests.rs`, so 17 non-test files: consistent. `START-` slots are at `content.rs:152` and after, near the cited `:121` constant. The portal also has `paystub.rs`, `shop.rs`, `site.rs` and `verify.rs`, which are not in the "known content" list. WO-13b classifies them by the rule, so that is fine.

### Round-13 findings
- **C5 Major (renamed, moved or deleted region lost its class): fixed.** The per-side map rule is in D 16.4 "Matching". WO-16b and WO-13b PASS ("gives it the class it had in the parent's map") match it, and the release side is covered.
- **`map-sync` failure: fixed.** It ends `build-failed` with no second session (D 16.4; D 12 row 8; WO-16a PASS).
- **C6 minor (`previous` re-pointed on a re-run): fixed** in D 11.3 step 4 and WO-17b PASS.

### What I could not check
- Nothing was run: no cargo, no scripts, no `path-tasks` (it does not exist yet).
- I did not run `claude --help` or check n8n, which are outside C1 to C6.
- C5-1 may also bear on C10, the other reviewer's scope. I scored it once, here.
