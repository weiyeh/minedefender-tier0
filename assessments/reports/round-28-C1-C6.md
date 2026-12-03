<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 28 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 9.8 | 0 | 0 | 1 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 9.8 | 0 | 0 | 1 |
| C6 Release | 9.8 | 0 | 0 | 1 |

All six pass (9.8 or above). No blocker or major in my scope.

### C1 Capture: 10.0, no findings
D 4.2 (form order, POST errors: empty text, 4001 characters, CSRF, no session, daily limit, acknowledgement), D 4.5 (what is sent, word for word), D 16.3 and WO-04a/04b PASS are unchanged and complete. Verified: `check_csrf` is at `handlers.rs:44`.

### C2 Delivery: 10.0, no findings
D 4.4 cursor paragraph, restore steps 1 to 4, deletions log, D 12 rows 1 to 3, 25 and 39, and the WO-14 PASS (250 items over three pages, an item edited between pages, a crash between file and cursor, the restore fixture) are intact. Verified: one SQLite connection behind a mutex (`store.rs:404-407`).

### C3 Understanding: 9.8
- C3-1 | Minor | WO-24 has to "run `pii-check` over the corpus", and it "must flag the ten personal-data cases and no others". But `pii-check` is defined only as a check of a paraphrase, reply, brief or "What's new" line against an item's text. Run on a lone text, the "3 consecutive words copied from the item" rule has nothing to compare with, or matches every case if the text is compared with itself. The builder has to decide how to call it. | D 9.3 "Personal-data check, by program, on every paraphrase, reply, brief and 'What's new' line, against the item's text"; D 35.5 corpus row; WO-24 SPEC (wo:431); WO-13 PASS uses the two-input form only (wo:179). No other definition exists: I searched both files for `pii-check` (verified). | Say in D 35.5 or WO-24 that the corpus is checked with the email, phone or digit-run and URL rules only (no source text), and that the ten personal-data cases each hold at least one of those.

The round-27 C3 finding is fixed (verified). D 35.5 now says WO-24 checks the corpus counts (WO-24 PASS "the corpus has the counts D 35.5 gives"), and WO-19 runs real triage over it once and reports against `expect` (WO-19 SPEC). No order claims a stub-session triage test over the corpus any more.

### C4 Owner control: 10.0, no findings
I checked the `prod.env` transport question and do not deduct, for these reasons:
- (a) What C4 asks is unaffected. A wrong `MD_DEPLOY_TRANSPORT` line cannot put anything live without the release approval. `release-approve` hashes and the promote refusal still apply (D 7.2). The failure would be a release that does not reach production, not one that goes live unapproved.
- (b) The line is guarded. WO-18 PASS requires the procedure note to say how `prod.env` is written for production (wo:455). WO-21 ends with "WO-19 is repeated against production with the owner's own test account" (wo:481). A pinned loop left on `local` would show up there: the release would never reach production.
- Residual (inference, not deducted): nothing in `deploy-call`, `loop-status` or WO-21's PASS checks the transport against the ops address. With the ops address set to production but the transport left on `local`, close would tell real users "Released" for a deploy to the local project. That is C7's territory ("nothing tells a user something was fixed before it is live"), so I pass it to the C7-C13 reviewer. The smallest guard would be for `loop-status` to print the transport and for `deploy-call local` to refuse when `prod.env`'s ops address is not loopback.

### C5 Change quality: 9.8
- C5-1 | Minor | The test-isolation guard covers the loop home only. The pinned directory has no override, and a required test outcome writes to it. `loop-install` copies to the fixed path `~/.local/lib/md-loop/` (WO-12 SPEC, wo:146). No variable redirects it: I searched both files for `MD_LOOP_LIB` and `local/lib/md-loop` (verified). WO-13b PASS requires a successful run ("`loop-install` leaves a `customer-words.txt` in the loop home", wo:190). If that is shown in `scripts/tests/path-map.sh`, which runs at tier 2 under `regress` on every order from WO-24 on, the test rewrites the real pinned copies. D 8.5 says pinned copies change "only when the owner runs `loop-install` from `live`". D 35.6 ("A test script never touches the real loop home") does not cover this. | wo:146, wo:190; D 35.6 bullet 5 (d:2002-2005); D 8.5 last bullet. | Give `loop-install` a target-directory variable that the test check of D 35.6 also requires to be under `tmp`. Or state that a successful `loop-install` is shown by hand and never in a test script.

Checks requested:
- **WO-16b split, case by case.** I compared it with D 16.4 "Rule at review" and "What remains" (d:1597-1627), which say whether a diff adds a step or a choice is judged by the review session.
  - Decided by a program (a prepared verdict is valid): login handler, `ONB-` slot, renamed `onboarding_page`, deleted `onboarding_reveal`, `FORGOT_BODY`, `proxy.rs` with `TASK: none`, slot not in `SLOTS:`, new word in `signup_page`, `path-tasks` error, the `--approve-harder` and `change-retry` flows, time-limit `session-failed`.
  - Decided by the session's judgement: does more than its brief; `std::process::exit`; site test empties the harness results; brief understates the steps it adds to sign-up; `notice_action` confirmation step; a file outside the map that adds a step to sign-up. That is six, which matches WO-16b's "about 6 sessions".
  - The "dashboard wording fix passes" case is mainly the program's `not-first-time` allowance, and the two real end-to-end changes cover real `reviewed` verdicts. Not deducted.
- **Prepared verdicts in real operation.** The launcher refuses `MD_SESSION_STUB` from the pinned directory (D 35.3), and WO-13 PASS tests it. Nothing in real operation takes a prepared verdict (verified in text).
- **The loop-home check** (D 35.6) is testable (WO-24 PASS: unset, or set outside a `tmp` folder, gives exit 2, and missing checks become correction orders). It is harmless for `gate-sandbox.sh` and `session-canary.sh`. Both use a loop home anyway: `gate-sandbox` requires a worktree under the loop home (D 8.3), and the canary's `../../machine-id` and the session counts live there. `deploy-check.sh` only has to have the variable set. Orders before WO-24 get the rule through section 1 "Regression", and WO-24 lists any gap as a correction order. Consistent.

The round-27 C5 finding is fixed (verified): every `scripts/tests/<name>.sh` begins with the check (D 35.6), and WO-24 PASS tests it.

### C6 Release: 9.8
- C6-1 | Minor | The new D 35.6 candidate bullet says "Only a supervised candidate can touch those paths (8.5)". That contradicts D 8.5's own exception: `map-sync` adds and removes lines of `ops/first-time-paths.txt`. It also contradicts D 16.4 "Keeping it complete" and WO-16a PASS ("its commit holds one new `unclassified` map line made by `map-sync`", wo:351). So any set's candidate with a change that added or removed a region has a diff that touches `ops/`. By the tier table and WO-17c PASS ("a candidate whose diff from its base touches `scripts/`, `ops/` or `contracts/` runs `regress.sh --tier 2`", wo:381), that candidate runs tier 2 from an export of AI-written code. The behaviour is still defined, and the scripts that run are still unchanged from `live` (inference), so a builder can settle it safely. But the stated premise is false, and D 11.2 step 1 does not mention the regression step at all; only D 6.3, D 35.6 and WO-17c PASS do. | d:2006-2011; d:713-714; d:1576-1582; wo:351; wo:381. | Say "only a supervised candidate can change `scripts/` or `contracts/`; a set's candidate can change only the map lines `map-sync` writes, and the scripts it runs are those of `live`". Or exclude `ops/first-time-paths.txt` from the trigger. Add "then tier 2 (35.6)" to D 11.2 step 1.

Other checks, no deduction:
- The candidate bullet agrees with D 6.3 ("regression failed"; `release resume` runs it again) and with WO-17c PASS (verdict and logs copied, export and run folder removed, not run when no protected path is touched).
- Release hashes (`release.env`, `notes.txt`, `compose/`) do not include the regression verdict, so copying it into the release folder does not disturb approval.

### Round-27 findings in my scope
- C3 (corpus "triage and propose tests with the session stub"): fixed, verified (D 35.5; WO-24 PASS; WO-19 SPEC).
- C5 (scripts run directly were not guarded): fixed, verified (D 35.6 bullet 5; WO-24 PASS; work orders section 1 "Regression").
- C1, C2, C4 and C6 had no round-27 findings. C2 and C4 are confirmed at 10.0. C6 has the new minor above, which the round-28 fix introduced.

### What I could not check
- What the yet-unwritten test scripts will actually run in tier 2 for a set's candidate (C6-1's consequence is inference).
- Whether WO-13b's builder would show `loop-install` success in the test script or by hand (C5-1 is realistic but depends on that choice).
- No scripts, Docker, cargo or codegraph were run, per the task. Graphify was not used: the task named the files to read directly. Repository facts spot-checked and confirmed:
  - `docker-compose.yml:380` invite codes
  - `handlers.rs:609/717/742` (`verify_state`, `switch_toggle`, `notice_action`)
  - `handlers.rs:44` (`check_csrf`)
  - `store.rs:404-407` (single connection behind a mutex)
  - `scripts/tests/` does not exist yet
- File references: design `/opt/git/minedefender-tier0/plan/2026-12-02_tier0-feedback-loop-design.md` (d:), work orders `/opt/git/minedefender-tier0/plan/2026-12-02_tier0-loop-work-orders.md` (wo:), rubric `/opt/git/minedefender-tier0/plan/2026-12-02_tier0-loop-rubric.md`.
