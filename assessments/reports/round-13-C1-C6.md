<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 13 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 9.0 | 0 | 1 | 0 |
| C6 Release | 9.8 | 0 | 0 | 1 |

C5 fails the 9.8 pass mark. C6 passes, but only just.

How I worked: I read the rubric (sections 1-4), all of design revision 14 (lines 1-1568) and all of work orders revision 13 (lines 1-418). I spot-checked the code with grep. I did not use CodeGraph, because the task says it hangs on this host. I did not use Graphify, because the task forbids scanning kb/ and the inputs are known files. I wrote nothing and ran no scripts.

### C1 to C4: no findings
- Revision 14 does not change sections 4.1-4.5, 4.4 (cursor, restore), 6.1, 6.4, 7.1 or 7.2 in any way that affects these criteria. Section 22 lists no C1-C4 items. The round-12 scores still hold.
- One map-sync point in C4: map-sync writes a commit on the set's branch. Design section 1 already says the batch approval is the owner's word for commits on that branch, so nothing new is needed there.
- Code spot-checks, all verified:
  - `check_csrf` is at handlers.rs:44, `verify_state` at :609, `notice_action` at :742.
  - `layout` is at views.rs:49 and `error_page` at :101.
  - error.rs:118 redirects to `/login?next=`.
  - store.rs:407/428 keeps one `Mutex<Connection>`.
  - The portal's migrations are 1-6 (store.rs:162-167), so 7 is the next free number.
  - migrations.rs:75 forbids DROP, RENAME, DELETE and TRUNCATE as whole words.
  - `SLOTS` is at content.rs:151, `slot_line` at :476, and `START` = "Start page /" at :121.
  - start.rs has `NextStep` at :152, `next_step_panel` at :270, `device_instructions` at :404 and `setup_page` at :421.
  - site.rs:122 sets `no-referrer`.
  - The portal has 17 source files besides tests.rs.
  - `#[cfg(test)]` occurs 42 times in 39 files, 3 of them followed by `mod tests;`. md-hosting store.rs:264/297/531 holds the field, initializer and function.

### C5 Change quality: 9.0
**C5-1 | Major | A renamed, moved or deleted first-time region loses its class at review (and at release). The work order's PASS line contradicts the design's own rule.**
- The design's rule (D 16.4 "Matching", lines 1433-1436): "A change touches a region when a changed line of its diff lies inside it, in the commit being examined or in its parent (so a removed or renamed region counts as touched)... **The map is read from the commit being examined.**"
- The new mechanism (D 16.4 "Keeping it complete", lines 1426-1430): before that commit, `map-sync` "removes the line of every region that no longer exists" and adds `unclassified` for new ones. The commit's map therefore never holds the old region's line. The old region's class (for example `set up a device` for `onboarding_page`) is gone at review.
- Rule at review (lines 1437-1441): "`unclassified` regions do not constrain `TASK`". So renaming `onboarding_page` with `TASK: none` touches:
  - one parent region that has no line in the map. The design never says whether that is an error or no class.
  - one new `unclassified` region, which does not constrain TASK.
- Either reading goes wrong:
  - **(a) The lookup fails as "path map error".** Then every loop-built change that removes or renames any region ends `review-failed`, which is the round-12 problem in a new form.
  - **(b) Nothing is found.** Then the program check passes, and a rename, a move to another file, or a plain deletion launders a first-time region past the `TASK` check.
- Contradiction in the work orders: WO-16b PASS (work orders line 340) requires "one that renames `onboarding_page` with `TASK: none` ends `review-failed`, because the removed region counts as touched". The design's stated rule cannot produce that.
- Release level (D 16.4 "Release approval", D 16.5): a rename still triggers `--ease`, through the new `unclassified` region. A pure deletion of a first-time function (for example a step's handler) does not trigger it, if the tip's map is the one used. The design does not say which map the release check uses.
- Residual: not stated. "What remains" (lines 1448-1451) covers new helpers only, not renamed or removed classed regions.
- The answers to your four questions:
  - (c) The rule at review does not see the old class.
  - (d) Yes, a loop-built change can launder a first-time region this way at review. The release check catches a rename but not a deletion.
- Why Major: the design's rule and its own work-order PASS contradict each other, so a builder must make a design decision (which map classifies parent-side regions; whether a missing class is an error).
- Verified: the quoted text. Inference: the behaviour of a literal build.
- Smallest fix: "Regions found in the parent are classed by the parent's map, regions found in the commit by the commit's map; a region keeps every class either gives it." Say the same for release approval (the `live` side by `live`'s map). Add a WO-16b PASS line for a deleted first-time function with `TASK: none`.

Your other questions on the new mechanism, checked with no deduction:
- **(a) Order of operations: consistent and safe.**
  - D 8.2 (line 578): tree-check runs "before committing".
  - D 8.5 (line 679): map-sync runs "after tree-check has passed".
  - D 16.4 (lines 1427-1428): "after tree-check and before the commit".
  - WO-16a SPEC (line 328): "before each commit"; its PASS (line 330) expects one `unclassified` line in the commit.
  - So tree-check never sees map-sync's edit.
  - D 10 item 3 (lines 820, 824) lists "tree-check, commit, gate" without map-sync. It is an omission, not a contradiction: WO-16a states the order explicitly, and in phase 1 map-sync changes nothing, since `features/` and `crates/md-acceptance/` are not covered files. I recorded no deduction (verified text).
- **(b) The session's practice gate.** `gate-sandbox` runs only the container (D 8.3, lines 597-602). The completeness check is a separate condition of `gate-official` step 5 (lines 613-615). So the sandbox neither runs the map check nor gives a session that adds a helper a misleading result (verified text).
- Round-12 findings, now fixed (verified):
  - Two ends for one change: closed. D 16.4 and WO-16b (line 340) now agree that a new helper "is reviewed normally and its new region is `unclassified`", and WO-16a (line 330) expects the gate to pass.
  - No route to supervised work: closed. D 6.2 (line 353) adds `change-supervise` from the failed states, and WO-15b PASS (line 320) tests it.
  - `path-tasks` error minor: closed (D 16.4 lines 1441-1443; WO-16b PASS).
  - Test-module minor: closed (D 16.4 "Format", lines 1376-1377).

### C6 Release: 9.8
**C6-1 | Minor | Re-running promote step 4 after the links have moved corrupts `previous`.**
- D 11.3 opens (lines 947-948) with "Every step can be run again safely, which is what `release resume` relies on", and D 6.3 (line 393) says `release resume` "runs the interrupted step again from its start".
- Step 4 (line 971) begins "first `previous` is pointed at what `current` names and `current` at this release".
- If promote is interrupted after the links moved and before `up` finishes, the re-run sets `previous` to this same release. A later rollback would then return to the release being undone.
- No guard is stated. A grep for `current`/`previous` finds only lines 901, 971 and 994, plus WO-17b.
- WO-17e PASS (line 380) "interrupting promote at each step and running `release resume` ends in the same state as an uninterrupted run" would catch it, and the guard is obvious, so a builder can settle it safely. That makes it Minor, not Major.
- Smallest fix: in step 4, add "unless `current` already names this release". Add the case to WO-17b PASS.
- Round-12 C6 minor (when the links move): fixed. D 11.3 step 4 and WO-17b PASS (line 350) now say when they move (verified).

### Not checked
- Whether `path-tasks`/`map-sync` would actually parse the JavaScript regions in `backend/site/pb_hooks/lib/`. No code exists yet.
- C5-1 sits where C5 and C13e overlap. The other reviewer may also deduct for it under C13; it is one defect.
- No commands were run beyond grep and sed reads. Nothing was written.
