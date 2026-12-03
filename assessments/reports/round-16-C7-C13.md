<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 16 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 9.8 | 0 | 0 | 1 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 10.0 | 0 | 0 | 0 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 10.0 | 0 | 0 | 0 |
| C13 Customer ease of use | 9.4 | 0 | 0 | 3 |

C13 is below the 9.8 pass mark because of three minors. None of them is a major.

### C7 Closing the loop (9.8)
C7-1 | Minor | The "page shows a published text" mark is made only when the batch is proposed. Nothing checks it again at the candidate, at release approval or at close. A text published through `/admin/content` after batch approval can still hide a wording fix that close announces as "Released". | Verified: `published` appears only in D 4.4 (line 174), D 7.1 (lines 469-479) and WO-05a/14/15a. D 7.2 (lines 526-545) and D 11.3 step 8 (lines 1005-1007) do not use it. WO-14 keeps "the latest `published_slots` list" taken from the daily stored `/ops/status`, so it can be up to a day old. Verified in `content.rs:7-10`: a slot can also be "published" for one person only (variant `user:<email>`), so the mark's words "the change will not be seen" can be wrong. | Smallest fix: `release candidate` takes fresh `published_slots` and lists any staged change whose `TEXT` slot now has published text in `report.md`, so the owner sees it at `release-approve`. Have the pull keep the list on every pull, not daily.
Why Minor and not Major: since round 15 the main case is handled at approval. What is left needs a deliberate edit by the owner's own team in that window, and the code fix is live; it is only hidden. That is narrower than the round-15 minor.

### C8 Security (10.0)
No findings. `published_slots` sends slot names only ("never the text", D 4.4), on the read token, and variant names (which can hold an email) are not sent. Inference: nothing in revision 17 widens a token, a session or a path.

### C9 Privacy (10.0)
No findings. The new status field holds no personal data. D 9.3 and 9.4 are unchanged and consistent.

### C10 Resilience and operation (10.0)
No findings. Round-15 C10-1 is fixed (verified). D 6.2 line 353 says a change whose review ended `session-failed` and is still in its set goes back to `built` and only the review runs again. D 10 item 2 (lines 812-817), item 2a (lines 820-822) and WO-16b FILES and PASS say the same. Every row of D 12 has an end state; row 13 is openly the one that waits for the owner. I checked the round-15 fix (requeue after a failed review) and the D 16.4 "path map error" outcome; both end in a defined state.

### C11 Measurement and learning (10.0)
No findings. D 13 and D 16.6 are unchanged; every measure has a source.

### C12 Executability (10.0)
No findings. I walked through WO-13b, WO-15a, WO-16a, WO-16b, WO-17c, WO-17d, WO-05a and WO-14.
- Facts checked against the code (verified):
  - `store.rs:194-199` holds `SEED_PLANS` with the plan names and summaries.
  - `proxy.rs:39` is the password-prompt name `Basic realm="MineDefender"`.
  - `proxy.rs:377-380` is the refusal page text.
  - `crates/md-localdefender/assets/catalogue.json` exists and holds the category words.
  - `box.js:26` has `var MESSAGES`.
  - `steps/mod.rs` exists.
  - The site files named in the orders exist.
- The common "Path map" rule now names constants, statics and top-level JavaScript bindings (WO line 30). Round-15 C12-1 is fixed.
- No leftovers of the old rule:
  - WO-17d PASS: "every release is refused approval without `--ease`".
  - WO-16b PASS: a change in a file the map does not cover that adds a step to sign-up ends `review-failed`.
  - WO-13b PASS: `path-tasks` prints nothing for a file the map does not cover, which matches D 16.4.
- Nothing is used before it is built: WO-17d writes watched-test records by hand until `ease-record` exists (WO-17e), and WO-15a gets `customer-words` through its chain of dependencies back to WO-13b.
- Not deducted:
  - WO-13b (classing about 530 functions) and WO-16b (two real end-to-end changes) are heavy for 40 tool calls but not clearly beyond one handover. Earlier rounds accepted them.
  - WO-16b SPEC names the program's NEW WORDS check at review only through D 16.4. Its PASS (the reworded `FORGOT_BODY` case) pins it down.

### C13 Customer ease of use (9.4)
Parts a, b, c, d, g and h are re-confirmed (D 16.1, 16.3, 4.2, 16.2, 13 with 16.6, 16.7). I found nothing new there.

**Part e. Is there a remaining major? No (inference).**
- Every loop-built change faces all of these:
  - the program's NEW WORDS list, computed on `TEXT`;
  - the review session's question, for each first-time task, with a reason;
  - the review session's question "is the customer text in the diff exactly `TEXT`".
- Every release faces the owner's `--ease` statement. The report lists the tasks the release touches, and also files outside the map (WO-17c).
- I found no realistic loop-built change that reaches production with none of a program flag, a review question naming the task, and an owner statement.
- The only route left is "the review session answers wrongly". D 16.4 "What remains" states this openly and names the defences behind it (watched tests, setup measures).
- Part e's own words give the text check to "the review", so the rubric accepts a review as the checker.
- A stricter reader could argue that "cannot be built without the owner deciding so explicitly" rules out relying on an AI judgement. I do not deduct, because the residual is stated with its defences and the owner signs every release.

C13-1 | Minor (part e) | "What remains" says "only new words are found by program". The program only compares the brief's `TEXT` with `customer-words.txt`. A word the build session puts in the diff that is not in `TEXT` is caught only by the review session's "exactly `TEXT`" question. So the residual is understated for new words. | D 16.4 lines 1371-1376 (NEW WORDS comes from `TEXT`), lines 1377-1380 (diff-to-`TEXT` is an AI question), lines 1508-1509. | Smallest fix: have `change-review` pull the added customer strings out of the diff and run the same NEW WORDS comparison on them, or say plainly in "What remains" that this is AI-only.

C13-2 | Minor (part e) | Which files `customer-words` reads is undefined: "the text strings in the source files of the customer pages". The builder must choose whether the site's JavaScript, the device's `proxy.rs` and `catalogue.json`, and `SEED_PLANS` count. Choosing narrowly only causes false "new word" marks, so it is safe. | D 16.4 lines 1372-1374; WO-13b SPEC and PASS give no file list. | Smallest fix: "the files the map covers (D 16.4, What it covers)".

C13-3 | Minor (part e) | A row whose NEW WORDS list is not empty but whose `TASK` is not a first-time task is marked only "may make a first-time task harder", and `batch-approve` does not refuse it. Safeguard 1 then fails that change at review every time unless the owner used `--approve-harder`. The loop spends a whole build first, and the failure reason ("makes a first-time task harder") is wrong for a change to a task that is not first-time. | D 7.1 lines 500-503; D 16.4 lines 1367-1369 (refusal only for first-time tasks) against lines 1384-1388 (NEW WORDS must be empty for every change); WO-15b PASS refuses only rows marked "makes…"; WO-16b PASS (`FORGOT_BODY` with `TASK: none` ends `review-failed`). | Smallest fix: `batch-approve` refuses any row with a non-empty NEW WORDS list unless `--approve-harder` is given, and the mark is worded the same.

**Part f.**
- Every release needs `--ease`, and the documents agree: D 16.4 lines 1389-1390 and 1503, D 16.5 lines 1533-1537, WO-17c report, WO-17d PASS.
- D 7.2 line 544 still says "where 16.5 requires one". Since 16.5 requires it for every release, this is leftover wording, not a contradiction. Not deducted; worth tidying.
- The owner may release with `not-watched:"<reason>"` instead of a watched test. That is an explicit, recorded owner decision, accepted in earlier rounds. Not deducted.

**Device words (verified).** The design says (line 1401) the device's words during first setup are in `proxy.rs` and `catalogue.json`; the code agrees.
- Lessons (`lessons.json`) are shown on `/app` (`handlers.rs:694`, `views.rs:604`). By D 16.4's address table that is not first-time.
- The notice button labels are mapped in the portal (`views.rs:514`); a device action string the portal does not know would show raw (`state.rs:108`).
- Both are outside the map and covered only by the two universal safeguards, as "What remains" states.

### Round-15 findings confirmed fixed
- C7: partly. Handled at batch time (D 4.4, D 7.1). What is left is C7-1 above (verified).
- C10: fixed (verified, D 6.2 line 353, WO-16b).
- C12: fixed (verified, WO line 30).
- C13 major (device files not in the map): fixed. `proxy.rs` and `catalogue.json` are whole-file "set up a device" lines, and the two safeguards now cover every file (verified, D 16.4 lines 1381-1405, 1455).
- C13 major (`store.rs` classed as a whole): fixed. `const:SEED_PLANS` is classed "sign up, pay", and a whole-file `not-first-time` line now needs WO-13b's check (verified, lines 1438-1442, 1453; WO-13b PASS).

### What I could not check
- I did not run any script, so `path-tasks`, `customer-words` and the review behaviour are judged from the text only.
- I did not count the portal's functions again (500 vs 530 is cosmetic).
- I did not check whether WO-13b fits 40 tool calls in practice.
- CodeGraph was not used (it hangs on this host). Graphify was not used: these are a few named plan files and code lines, which I read directly with grep and Read.
- Nothing was written.
