<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 14 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 10.0 | 0 | 0 | 0 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.8 | 0 | 0 | 1 |
| C13 Customer ease of use | 8.8 | 0 | 1 | 1 |

C13 fails the 9.8 pass mark. Everything else passes.

### C13: findings

**C13-1 | Major | part e | Customer text kept in top-level constants and variables lies in no region of the map, so all three program checks miss it.**

What: the map's regions are functions, types, slots and whole files (D 16.4 "Format"). In site JavaScript, a region is a named function or a const holding a function. A top-level text constant or variable is none of these. A diff that rewrites one touches no region, so all three program checks are skipped:
- `path-tasks` reports nothing, so `TASK` is unconstrained.
- The harder check does not run, and the program's `NEW WORDS` list is never consulted.
- `--ease` is not required at release.

The design says the opposite. 16.4 says the map "classifies every function and every page-text slot". "What remains" says "a region could be classed wrongly, though none can be left out". The checked note says wording is "partly in functions and partly in the text table `SLOTS` ... some wording is hard-coded in `start.rs`". That claim is contradicted by the code, which is a Major by the rubric's definition.

Evidence (verified):
- `content.rs:148` `const FORGOT_BODY` holds the forgot-password page text, which is a sign-in page by D 16.4's address table. The slot entry at `content.rs:192` only names the constant and sits outside it. `SLOTS` starts at line 151.
- The site JS (which D 16.4 covers) keeps its customer messages in top-level `var`s: `box.js:26` `MESSAGES` ("The private service is not answering right now." and others); `fixed.js:23-24` `STARTS_OFF`, `NEVER_SOLD`; `fixed.js:5-17` lists; `render.js:19` `DEVICE_KIND_LABELS`.
- Every site function is declared `function name()`: 92 declarations, none of the `var x = function` form.

Realistic case: a class B "the forgot-password page is confusing" change with `TASK: none` adds "First, write to us at ..." to `FORGOT_BODY`. Only the review session's general question "is `TASK` the task this diff really affects" stands in the way. That is the AI-only defence that round 13's Major was about.

Smallest fix: make top-level `const`/`static` items (Rust) and top-level `var`/`const`/`let` bindings (JS) regions of the map. Or fail closed: a changed line in a covered file that lies in no region counts as touching an `unclassified` region. That brings in the harder check and `--ease`.

**C13-2 | Minor | part e | The owner has no stated way to give the harder approval for a change whose brief was not marked.**

What: `--approve-harder` exists only at batch time (D 7.1 syntax). The batch marks a row only when `TASK` is a first-time task (D 16.4, rule 2). The review check fires whatever `TASK` says. A change that fails review with "makes a first-time task harder" then has three exits (D 6.2):
- `change-retry` takes no harder flag. The owner's approval is unchanged and the `NEW WORDS` part is deterministic, so a retry fails again whenever the reason was a new word.
- `change-reject` closes the items as "Not planned". D 6.4 gives no way to re-propose them.
- `change-supervise` works, but at the cost of a supervised work order.

Safety holds: nothing harder is built without the owner. So by the rubric's definition this is a Minor, not a Major.

Evidence: D 7.1, line 488; D 16.4, lines 1351-1353 and 1449-1457; D 6.2 failed-states row; WO-16b PASS "the same change approved with `--approve-harder` is reviewed on", which names no route after a failure.

Smallest fix: `change-retry <id> --approve-harder`, recorded in the approval file. Alternatively, state that `change-supervise` is the route.

**Part by part (verified against the text unless marked):**
- **a.** Met. D 16.1 defines the reference user, and every customer-facing part and every change is held to it.
- **b.** Met. D 16.3 and D 4.2: one link in the same place on every page, the text box first, the kind optional (stored as `unsure`), one button, full width.
- **c.** Met. The link reads "Feedback (1 new answer)"; every status has a one-line meaning; "nothing more will happen" is covered; the no-email limit is stated with its follow-up.
- **d.** Met. D 16.2 `plain-check` sets a reading-grade limit, a banned-word list, a tone rule and a "say the next step" rule.
- **e.** Not met; see C13-1 and C13-2. The four cases:
  1. **`notice_action` gets a confirmation step, `TASK: none`.**
     - Batch: the row is not marked. The owner sees `TEXT` and `STEPS`.
     - Review: `path-tasks` reports "set up a device, not-first-time", so `TASK` is free. The harder check requires the session's "no added step" and an empty `NEW WORDS` list; the step fails it, giving `review-failed` "makes a first-time task harder".
     - Owner: `--approve-harder` only if given at the batch; afterwards only `change-supervise` (C13-2).
     - Release: `--ease` would be required.
  2. **New helper in `views.rs` called from `layout`.** `map-sync` adds an `unclassified` line. `layout` is `every-page`, so the harder check runs for all seven first-time tasks, and the release needs `--ease`. Handled.
  3. **`DASH-NOTICES-` slot reworded, `TASK: none`.** The region is mixed, so `TASK` is free. The harder check runs for "set up a device". Any new word gives `review-failed`, recoverable as in case 1. `--ease` is required. Handled, with C13-2.
  4. **(mine) `FORGOT_BODY` or `box.js` `MESSAGES` reworded with an added step, `TASK: none`.** The batch shows no mark, the program checks see nothing, and `--ease` is not required. Not handled (C13-1).
  - **The stated residual** (steps and choices are judged by a second AI): I judge it compatible with part e's "10" for changes inside regions. The defences are the program `NEW WORDS` check, the owner seeing the exact `TEXT` and `STEPS` at approval, and `--ease` forcing an explicit owner statement at release for any region that carries a first-time task, plus watched tests and the setup measures. It is not compatible for text outside regions, because there the `--ease` backstop is also missing (C13-1).
- **f.** Met. D 16.5: watched tests before each widening of the audience; `--ease` for first-time, `every-page` and `unclassified` changes and for every supervised release.
- **g.** Met. `setup_done_at` can be implemented from what the handlers receive (verified):
  - `switch_toggle` (`handlers.rs:717`) receives `switch=egress|capture` and `value=on|off` (lines 707-712 and 723-731), so egress is distinguishable from capture.
  - `notice_action` (`handlers.rs:742`) receives the action `enable_egress` or `enable_capture` (line 748).
  - The dashboard runs `verify_state` before it shows notices, so `connected_at` is set before a first switch-on made from a notice.
  - The measures and the two-week trend flag are in D 13 and D 16.6.
- **h.** Met. D 16.7 states the minimums and checks them with a rendered-page test.

### C12: findings

**C12-1 | Minor | Whether `batch-approve` accepts `--approve-harder` on a row it did not mark is unstated.**

What: WO-16b's PASS needs a `TASK: none` change approved with the flag. WO-15b's PASS tests the flag only on marked rows. The WO-15b builder must decide whether to refuse the flag on an unmarked row (a reasonable guard against typos). Refusing it would leave WO-16b's PASS unreachable through `batch-approve`. "Accept and record" is the safe answer, so this is a Minor.

Evidence: WO-15b SPEC and PASS (lines 318-320); WO-16b PASS (line 340); D 16.4 line 1455.

Smallest fix: one sentence in D 7.1 or WO-15b: "`--approve-harder` may name any approved change row; it is recorded."

**Orders walked "in my head":**
- **WO-06:** FACTS hold (verified): `handlers.rs:609`, `:717`, `:742`, `:649-672` (step capped at 4, reveal resets to 1); `verify_state` has five callers, `private.rs:355/378/387` plus `handlers.rs:636/645`; `site.rs:122`; `render.js:359`. The SPEC matches D 4.2. The PASS tests capture-alone and switch-on-before-connection.
- **WO-13b:** FACTS hold (verified): 17 files, 29 slot prefixes, `content.rs:121/132/151/476`, `start.rs:152/270/404/421`. Its region format inherits C13-1.
- **WO-15a, WO-15b, WO-16a, WO-16b, WO-17d:** each SPEC matches its D references. The `map-sync` failure path is in WO-16a's PASS. The harder cases are in WO-16b's PASS. The `--ease` refusal and the `customer-words` regeneration are in WO-17d.
- **WO-04a, WO-05a** (my two extra): FACTS consistent. The router merges at `handlers.rs:1019-1025` (verified). The path-map duty for `feedback.rs` and `ops.rs` falls to the creating orders by section 1.
- **Dependencies:** nothing is used before it is built. 13b comes before 04a in both the table and the parallel groups. 16a, 16b and 17d reach 13b transitively. No parallel group holds two map-editing orders.
- **Size:** WO-06 and WO-13b are large but not clearly beyond one handover; no deduction.
- Cosmetic: WO-06 FILES lists `handlers.rs` twice; no deduction.

### C7, C8, C9, C10, C11: findings
None. Revision 15 changed nothing in C7's paths (D 6.4, 11.3 step 8, 11.4, 11.6).
- **C8:** `map-sync` is a pinned script that parses, does not run, session output. Its protected-path exception is stated (D 8.5).
- **C9:** the four setup fields are in the export and reach the loop only as counts (D 4.2, 9.4).
- **C10:** a `map-sync` failure ends `build-failed` with no second session (D 16.4 lines 1431-1433; D 12 row 8). "Makes a first-time task harder" ends `review-failed`, with the exits of D 6.2. D 6.2 and 6.3 agree with sections 10 to 12.
- **C11:** the setup measures come from `/ops/status` `setup`, stored daily (D 13).

### Round-13 findings confirmed fixed (verified in the text)
- **C10:** the `map-sync` failure outcome is defined (D 16.4; D 12 row 8). Fixed.
- **C12:** "Matching" classes parent-side regions by the parent's map and release sides by `live` and the candidate (D 16.4 lines 1436-1443). Fixed.
- **C13 Major (mixed, `every-page`, `unclassified` regions):** fixed for code inside regions by "The harder check, whatever `TASK` says". A new hole of the same kind remains for text outside regions (C13-1).
- **C13 minor (part g):** fixed. D 4.2 counts egress only, from a notice or the switchboard, after `connected_at`; WO-06's PASS tests it.

### What I could not check
- Whether the hosted switchboard lists connection kinds before any traffic. If it does, a customer who switches egress on before connecting is never counted as set up (inference; the hosting and device code were not read).
- The running behaviour of anything; nothing was run.
- OP_RULES: CodeGraph not used (hangs on this host, per the task). Graphify not used: these were targeted reads of known files, done with grep and Read. Nothing was written.
