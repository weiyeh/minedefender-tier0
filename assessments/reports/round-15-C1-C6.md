<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 15 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 8.8 | 0 | 1 | 1 |
| C6 Release | 10.0 | 0 | 0 | 0 |

C5 fails the 9.8 pass mark. The other five criteria pass.

Method: I read rubric sections 1 to 4, the whole design (revision 16, lines 1 to 1625) and the whole work orders file (revision 15, lines 1 to 417). I did not use CodeGraph or Graphify: the task forbids codegraph on this host, and the plan files were small enough to read directly with Read, grep and sed. Nothing was written.

### C1, C2, C3, C4, C6: no findings (verified)
- C1: the rules in D 4.2 and 16.3 are unchanged. I checked these against the code: `check_csrf` at handlers.rs:44; login redirect `/login?next=` at error.rs:118; `layout` at views.rs:49 and `error_page` at views.rs:101 (no user); `Referrer-Policy: no-referrer` at site.rs:122.
- C2: the cursor and restore rules in D 4.4 are unchanged. Checked: one `Arc<Mutex<Connection>>` in store.rs (around line 407); migrations 1 to 6 at store.rs:162-167, so 7 is the next free number.
- C3: D 7.1 checks and the WO-13 triage schema are unchanged.
- C4: the new `change-retry --approve-harder` is run in the owner's terminal, refuses piped input (WO-15b PASS) and is "recorded the same way" (D 7.1). Its brief is unchanged, so `approval-check`, which compares the brief's hash, still holds. Batch and release approvals are still enforced by scripts.
- C6: D 11 is unchanged. Checked: hosting `depends_on` at docker-compose.yml:345-355; `apt-get` at Dockerfile:21-22, 74-75 and 222-223, and `cargo build --locked` at Dockerfile:48 and 66; the forbidden migration words at migrations.rs:75-90. G1 is named as an owner decision with a recommendation, so no deduction.
- Other spot checks, all true: `verify_state` handlers.rs:609, `switch_toggle` :717, `notice_action` :742, `FORGOT_BODY` content.rs:148, `SLOTS` :151, `slot_line` :476, `NextStep`/`next_step_panel`/`device_instructions`/`setup_page` at start.rs:152/270/404/421, 17 portal source files besides tests.rs, `#[cfg(test)]` 42 times in 39 files.

### C5 findings
**C5-1 | Major | Parking a set that is waiting on a failed review is not handled.** This gap was introduced by the round-14 fix.
- The new rule: a change whose review ended `session-failed` keeps its commits on the branch, and the set waits until `change-retry` "runs the review again and nothing else" (D 10 item 2, lines 808-813).
- But `set-park` (D 10 item 2a, lines 814-817) moves only changes "in `approved`, `building`, `built` or `reviewed`" back to `approved`, and it removes the set's branch and worktree. The automatic park when `live` moves (D 10 item 2b, lines 818-822) does the same.
- So after a park, the waiting change stays `session-failed` and its commits are gone. Its stated retry, the review only, then has nothing to review.
- This case is realistic. A stuck set is exactly when the design tells the owner to park for a class A item (D 7.1 lines 516-518). A supervised release does not block on a set with no candidate (D 10 item 8), so it auto-parks the waiting set at the next tick.
- I searched the design for "session-failed", "set-park" and "change-retry" (13 hits). No passage says what happens here, and neither WO-16a nor WO-16b PASS tests it. A builder has to choose between requeueing the change at park and leaving it for the owner, which is a design decision.
- Smallest fix: add "`session-failed` after review" to the 2a list ("return to `approved` at the head of the queue"), which 2b then inherits. Add a WO-16a PASS item: parking a set that waits on a failed review returns that change to `approved`.

**C5-2 | Minor | The state after a review-only retry is not named.**
- D 6.2's failed-states row (line 353) says `change-retry` moves every `session-failed` change to `approved`. In D 6.2, `approved` is followed by `building` "when the change's turn comes in a build set" (line 347).
- The `built` row (line 349) and D 10 item 2 say a retry after a failed review "runs the review only". That needs the change to go back to `built`.
- WO-15b PASS says "`change-retry` and `change-reject` move a failed change as D 6.2 says", while WO-16b PASS says the review is run again "and nothing else". The `built` row's note lets a builder settle this safely, so it is Minor.
- Smallest fix: in the line-353 row, add "(after a failed review that is still in its set: back to `built`)".

### Your press-on points
- (a) While a set waits on a failed review:
  - `loop-tick` has no step to advance (D 5.3; D 6.3 "nothing in that set continues"). The candidate does not start, because D 11.2 needs every change `reviewed` or out of the set. Answered (verified).
  - A class A approval joins the queue (D 7.1). Answered.
  - `set-park` and a supervised release are not answered: see C5-1.
- (b) After `review-failed` with "makes a first-time task harder", the sequence is consistent across D 6.2, D 7.1, D 10 item 2, D 16.4, WO-15b PASS ("records the approval, and requeues the change") and WO-16b PASS:
  - the change leaves the set and the branch is reset;
  - `change-retry --approve-harder` returns it to `approved`, at the end of the queue;
  - it is rebuilt in a later set;
  - its review then passes the harder check because of the recorded approval;
  - `approval-check` still holds, because the brief's hash is unchanged.
  - WO-16b's wording "is reviewed on" is loose but not wrong, so not deducted.
  - Inference: the rebuilt diff may differ from the one that failed. The approval covers the change, not one diff, and the release `--ease` statement still applies. That is acceptable.
- (c) Each failed state should have one behaviour for branch and set:
  - `build-failed`, `review-failed`, build-time `session-failed` and `withdrawn`: one each (leave the set, branch reset).
  - `rolled-back`: one, set by D 11.4.
  - `session-failed` after a review: two (D 6.2 line 353 against D 10 item 2), and none after a park: C5-1 and C5-2.
- (d) WO-16a PASS ("keeps its commits... the set waits") and WO-16b PASS (retry runs the review only; `change-reject` resets the branch; map lines left out of the review's diff) match D 10 and D 16.4. Neither tests the park case.

### Round-14 findings, confirmed fixed (verified in the text)
- C5 Major (review-only retry): fixed by D 10 item 2 and WO-16a/16b PASS. The fix opened C5-1.
- Minor (`--approve-harder` scope, and what happens after the harder check fails): fixed by D 7.1 lines 496-501, WO-15a PASS (the "may make" mark) and WO-15b PASS.
- Minor (map lines in the review's diff): fixed by D 16.4 lines 1446-1447 and WO-16b PASS. "No line escapes" (lines 1451-1454) adds no new problem in C5. Inference: lines between items, such as `use` imports, count as `unclassified`, so many releases will need `--ease`. That is strict but stated.

### Outside my scope, for the C12 reviewer (inference)
WO-16b's PASS needs `change-retry` to run the review only, but `scripts/change-retry.sh` is not in WO-16b's FILES. WO-16a extends that script only to rebuild an interrupted change in place.

### Not checked
- Claims that need a run: the n8n bind address, `claude --help` flags, KVM access, Compose versions.
- C7 to C13.
- The design's "about 500 functions" against WO-13b's "about 530": I did not count.
