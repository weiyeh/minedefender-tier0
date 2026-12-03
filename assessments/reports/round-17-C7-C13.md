<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 17 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 9.8 | 0 | 0 | 1 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.8 | 0 | 0 | 1 |
| C13 Customer ease of use | 9.6 | 0 | 0 | 2 |

Result: C13 is under the 9.8 pass mark. The other six pass.

### C7 Closing the loop: 9.8
- C7-1 | Minor | The published-text mark is now made at the batch, refreshed at every pull, and made again at `release candidate`. Nothing checks it after the candidate. If someone publishes a text for the slot after the candidate (at approval, at a later promote after `promote-failed`, or at close), the user is still told "Released" and gets a "What's new" line for wording they cannot see, and the owner was never shown the mark. That contradicts the design's own claim that such a text "is still seen by the owner before the fix is announced". The case is realistic because editors, not only the owner, can publish (content.rs:27 "Editors may draft and publish every slot except the legal ones"). | Design 7.1 lines 480-485; 11.3 step 8 (`feedback-close` does not check again); WO-17c PASS (candidate only). Verified. | Smallest fix: have `release-approve` and `feedback-close` read `published_slots` from `/ops/status` again. If a staged change's slot has gained a published text, close holds and asks the owner, or adds the mark to the release record.
- The per-person case raised in round 16 is answered. Slots have variants, including `user:<email>` (content.rs:7-9). The mark now says "may not be seen", and a slot counts as soon as any variant is published. That last point is inference: the design says "slots that have a text published".

### C8 Security: 10.0
I walked through what revision 18 added: the `published_slots` refresh (read token, names only); the repeated check at the candidate; `path-tasks --new-words`, where the pinned parser reads AI-written code as text and never runs it; and `customer-words` reading an export of `live`. None of it gives a token, session or script more power. No findings.

### C9 Privacy: 10.0
Nothing in revision 18 touches personal data. `published_slots` carries names only (4.4). No findings.

### C10 Resilience and operation: 9.8
- C10-1 | Minor | Two passages disagree on what happens to a candidate that failed with "change withdrawn". Design 6.3 lists that reason among the `candidate-failed` reasons and then says, for all of them, "The set stays open. The owner runs `release resume <tag>` to try again, or `release-reject <tag>`". Design 11.2 step 8 says that release "is finished" and that the set rebuilds and starts a new candidate with a new tag. Neither says what `release resume` does on the finished tag (it could start a second candidate beside the new one), or whether `loop-status` keeps listing that tag as open. A builder of WO-17c/17e can settle it safely (refuse resume for this reason, show it as closed). | Design 6.3 lines 367-371; 11.2 step 8 lines 948-953. Verified. | Smallest fix: one sentence in 6.3 saying a "change withdrawn" release is closed, `release resume` refuses it, and `release-reject` on it is how the owner abandons the set being rebuilt.
- Otherwise every failure row of section 12 has an end state. 6.2 and 6.3 agree with sections 10 to 12. The wider `release-reject` deliberately returns changes still being rebuilt to `approved` (6.3 lines 384-388), and WO-17e PASS tests that. `reviewed`→`withdrawn` and the `staged` timing fit 7.2 and 11.2 step 10. Verified.

### C11 Measurement and learning: 10.0
Section 13 and 16.6 are unchanged from round 16. Every measure has a source. No findings.

### C12 Executability: 9.8
- C12-1 | Minor | Nothing defines how a program knows which slot a change's `TEXT` alters. Design 7.1 says programs mark "a change whose `TEXT` alters the built-in text of a slot that has published text". At batch time there is no diff. The brief's `EASE:` part has `TASK`, `STEPS`, `NEW WORDS` and `TEXT`, and `TEXT` holds only the new sentences, not the old ones. Neither the brief nor the batch schema has a slot field (WO-13 SPEC). The WO-15a builder must invent the mechanism, for example a slot field written by the session or text matching against the `SLOTS` defaults. Because the result is only a mark for the owner, marking too much is a safe default. At the candidate a diff exists, so the parser's slot-entry bounds (WO-13b) can be used. | Design 7.1 lines 480-485, 16.4 lines 1367-1371; WO-15a PASS ("carries the stated mark"); WO-13 SPEC; grep found no slot field in either file. Verified. | Smallest fix: add `SLOTS:` (slot names whose text the change alters) to the `EASE:` part. The batch check takes it from the session; at the candidate it is confirmed from the diff's slot entries.
- Orders I worked through step by step:
  - WO-13b: FILES real or marked new. FACTS spot-checked and true: content.rs:121 `START`, :132 `NOTICE`, :148 `FORGOT_BODY`, :151 `SLOTS`, :476 `slot_line`; store.rs:195 `SEED_PLANS`; proxy.rs:39 and :376-381; box.js `MESSAGES`; render.js `DEVICE_KIND_LABELS`; 17 portal files besides tests.rs. `--new-words` appears only in PASS, but the SPEC's "D 16.4 in full" covers it and D 16.4 says the pinned parser finds the strings a diff adds, so the two are consistent.
  - WO-14: the refresh at every pull is in SPEC.
  - WO-15a: the "adds new words" mark is in PASS.
  - WO-15b: the refusal of that row is in PASS.
  - WO-16b: the program's list is in PASS ("ends review-failed by the program's own list"). The SPEC cites the first safeguard.
  - WO-17c: the repeated mark, the "change withdrawn" release and `set-park` are all in PASS.
  - WO-17d: `--ease` on every release; `customer-words` after `live` moves.
  - WO-17e: `release-reject` scope matches 6.3; `customer-words` after a rollback.
  - Order and dependencies are consistent, and nothing is used before it is built.
  - WO-16b and WO-17e are large but fall under the BUDGET handover rule. No deduction (inference).

### C13 Customer ease of use: 9.6
By part:
- a: reference user defined (16.1). OK.
- b: giving feedback (4.2, 16.3). OK.
- c: hearing back; the no-email limit is stated openly (16.3). OK.
- d: every customer-facing text the loop emits is held to 16.2. That includes the fixed texts of 4.4 and 11.4, through the work orders' section 1 ease-of-use rule. The two batch marks are shown to the owner, not customers, so they are correctly outside 16.2. OK.
- e: two minors, below.
- f: watched tests and `--ease` on every release, with the residual stated in 16.5. OK.
- g: measures (13, 16.6). OK.
- h: accessibility (16.7). OK.

In part e, the safeguards, the `EASE:` rules, the map bullets and "What remains" are otherwise consistent with each other. `--ease` is required for every release in safeguard 2, in the "Release approval" bullet, in 16.5 and in WO-17d. 7.1 and 16.4 agree on the marks and the refusals. I found no undefined terms beyond the two below.
- C13-1 | Minor | `--approve-harder` waives the program's check for the whole change, including words the owner never saw. Safeguard 1 says the diff-derived list is there "so a word the build session added without the brief saying so is caught by program too". The same sentence says the change fails "unless the owner approved it with `--approve-harder`", and that flag approves the whole change. Since 7.1 now requires the flag on every row with any new word, every such change has the program's diff check fully waived. Extra words the build adds beyond the approved `TEXT` are then caught only by the review session's "exactly the brief's `TEXT`" question. "What remains" ("new words are found by program ... in the covered files' diff") overstates this. This is round 16's residual again, now for the changes the flag covers. The review session is named, so rubric part e is still met, which is why this is Minor. | Design 16.4 lines 1393-1400, 1520-1523; 7.1 lines 506-510. Verified. | Smallest fix: under `--approve-harder`, the program still fails the change if the words it finds in the diff are not all among the approved brief's `NEW WORDS`. Or state the waiver in "What remains".
- C13-2 | Minor | The program's word list counts internal strings, not just words customers see. `NEW WORDS` is defined as "any word shown to customers", but the program builds it, and now `--new-words` at review too, from all "text strings" in the covered files. "Text string" and "word" are never defined for WO-13b. Covered code puts markup and class names in string literals: for example render.js:149 `"<p class=\"muted\">"`, and maud attribute values in the portal. So a change that adds a new CSS class, log text or SQL identifier in a covered file is `review-failed` "makes a first-time task harder". That costs a `change-retry --approve-harder` and a full rebuild, and the false alarms train the owner to wave the flag through. The builder can settle this by failing closed, which is why it is Minor. | Design 16.4 lines 1370, 1380-1385, 1395-1397; WO-13b SPEC and PASS; render.js:149, 151, 324. Verified. | Smallest fix: define the tokens. Suggested: alphabetic words in literals that reach page text, excluding HTML tag and attribute names and strings passed to log or SQL calls. Or state the false-positive cost and let the owner accept at review without a rebuild.

### Round-16 findings
- C7 (batch-only mark; one-person publish): mostly fixed and verified. The list is refreshed at every pull (7.1; WO-14 SPEC). The candidate checks again and the report repeats the mark (7.1; WO-17c PASS). "May not be seen" covers a text published for one person or variant. What remains is the window after the candidate (C7-1).
- C13 e (diff words caught only by the review session): fixed by program for changes without `--approve-harder`. It is waived for changes with the flag (C13-1).
- C13 e (which files `customer-words` reads): fixed and verified. It reads the files the map covers, from an export of `live` (16.4; WO-13b SPEC).
- C13 e (a non-first-time row with new words is not refused): fixed and verified. The "adds new words" mark is refused without the flag (7.1; WO-15a and WO-15b PASS).
- C10 / 6.3 "change withdrawn" and the wider `release-reject`: present and consistent with 11.2 and WO-17c/17e, apart from C10-1.

### What I could not check
- I could not test whether the portal's maud templates hold every class name as a separate string literal. That is inference from how maud works; the render.js lines are verified.
- I did not read docker-compose, the Dockerfile, md-hosting or the acceptance steps again for revision 18. Revision 18 changed nothing those facts rest on, and round 16 checked them.
- I did not use codegraph (it hangs on this host, as the task says) or graphify, because the task named the exact files and is read-only. I used Read and grep instead. Nothing was written anywhere.
