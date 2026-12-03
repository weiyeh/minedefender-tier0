<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 7 strict score: C7 to C13 (design rev 8, work orders rev 7)

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 9.4 | 0 | 0 | 3 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and nine rules | 9.8 | 0 | 0 | 1 |
| C10 Resilience and operation | 8.4 | 0 | 1 | 3 |
| C11 | not in my scope | | | |
| C12 Executability | 9.4 | 0 | 0 | 3 |
| C13 Customer ease of use | 4.0 | 0 | 5 | 5 |

Six of my seven criteria fail the 9.8 pass mark: C7, C10, C12 and C13. C8 (10.0) and C9 (9.8) pass. "D" means the design, "WO" the work orders. "(v)" means I checked it against the file or code. "(i)" means it is my inference.

### C7 (9.4)
- **C7-1 | Minor |** It is unclear who gets the rollback text when a rollback happens during `closing`.
  - Evidence: D 11.4 cancels the pending close sends, then "sets its items back to `planned` … with the fixed reply 'This fix was withdrawn…'". Items whose "Released" send was still pending were never told it was released, yet they would get the "withdrawn" text. (v, text)
  - Fix: send the fixed reply only to items whose last sent status was `released` or `released_new`.
- **C7-2 | Minor |** The order of the close steps does not work if read literally.
  - Evidence: D 11.3 step 8 sends each item its status "by section 6.4" before it marks the changes `live`. While the changes are still `staged`, D 6.4 row 3 derives "Planned", so nothing would be sent. (v, text)
  - Fix: mark the changes `live` first, or say that statuses are derived as if the changes were already `live`.
- **C7-3 | Minor |** "Existing accounts will follow" is a promise that rests on G1, which the owner may decline.
  - Evidence: D 4.2, 7.2 and 16.3 use this text. The G1 row in D 14 says what G1 blocks, but not that this wording depends on it. (v)
  - Fix: name the wording in the G1 row, with the text to use if G1 is declined.

Probes, all derived from the text:
- **(a) Supervised site-image fix, then customer upgrade.**
  1. `change-supervise` moves the item to "Planned" and sends `reply_planned`.
  2. `--from-main --changes` sets reach to `new-accounts` (D 11.2 step 9, the `live..main` diff), and the note line carries the suffix.
  3. Close shows "Released for new accounts; existing accounts will follow" with the fixed text only.
  4. After every customer is upgraded (11.6), the item shows "Released in <tag>" and gets `reply_released` plus "Now also on existing accounts.", and a `<tag>-all` entry is added.
  - This is consistent across D 6.4, 11.6 and WO-20.
- **(b) Two changes, one rejected and one released.** The item stays "Planned" and gets nothing at the rejection, then gets "Released in <tag>" and that change's `reply_released`. Correct.
- **(c) Rollback during `closing`.** This is now defined; C7-1 is the only gap.

### C8 (10.0)
No findings. The read canary in D 8.1 ("read `../../machine-id`") resolves to the loop home for every kind that has a Read tool:
- the build worktree is `worktrees/<set>/`;
- the review export is in `exports/` (D 5.1);
- propose runs in `views/propose`. (v)

Section 16 adds no new privileged path.

### C9 (9.8)
- **C9-1 | Minor |** The new `reply_seen_at` column (a "when the user read it" timestamp) is not blanked when the user deletes the item, and it is not excluded from `GET /ops/feedback`. The loop does not need it.
  - Evidence: D 4.1 lists what is blanked on deletion; `reply_seen_at` is not among them. D 4.4 pull rows exclude only `user_id`. The D 4.5 notice says "we keep only a coded marker". (v)
  - Fix: set it to NULL on deletion and leave it out of ops rows.
- No conflict with the nine rules (upgrade plan section 3). R118 exists in DECISIONS_LOG.md line 901. (v)

### C10 (8.4)
- **C10-1 | Major |** Once G1 exists, a rollback does not cover customers whose containers were already upgraded.
  - D 11.6 upgrades existing customers after close. D 11.4 rollback acts only on compose services. D 12 row 27 (rollback after close) and the rest of section 12 say nothing about customer containers. (v)
  - Result: existing customers keep running the rolled-back device or site code while their items say "This fix was withdrawn". A rollback while an upgrade is still running is also undefined.
  - This overlaps C6; please dedupe with that reviewer.
  - Fix: a rollback after the upgrade also downgrades customers through the same operation, or it is refused while an upgrade has run, plus a row in section 12.
- **C10-2 | Minor |** It is unclear what the automatic park does to a set whose candidate is already ready.
  - D 10 item 2b parks automatically "at the next tick" when `live` moves, but 2a allows a park only "until the set's candidate starts" and returns only approved, building, built or reviewed changes.
  - After a rollback, a candidate-ready set's changes are `staged`. D 12 row 43 says "an open set is parked". Only item 8's phrase "that has not reached its candidate" hints at the intended limit. (v)
- **C10-3 | Minor |** D 6.2 has no `building` → `approved` transition, which a park of an interrupted `building` change (2a, 2b) needs. (v)
- **C10-4 | Minor |** A customer-upgrade run that stops at its first failure (D 11.6) has no row in section 12, no notice and no stated retry trigger. (v)

### C12 (9.4)
- **C12-1 | Minor |** Several orders do not list files or tests they will have to change.
  - WO-04a FILES omit `handlers.rs`: routers are merged at `handlers.rs:1019-1025`. They also omit `main.rs`, which parses no arguments, so `md-portal feedback-blank --from-log` needs it. (v)
  - WO-04b omits where the response layer is registered and the steps file for its new scenarios.
  - WO-06 PASS lacks the D 16.7 page test, although section 1 requires the accessibility minimums.
- **C12-2 | Minor |** WO-17d's `ease-record` writes into `ease/` in the loop home. Section 1 DEFAULTS require every such file to be JSON checked against a schema, but WO-13's schema list has no `ease` schema. (v)
- **C12-3 | Minor (i) |** WO-04a now also carries the deletions log, the CLI command, D 16.3 and the D 16.7 contrast and size tests, with about 25 PASS items. That is clearly beyond 40 tool calls.

Desk-check of the orders you named:
- WO-13, 14, 15a, 15b, 17c, 17d and 18 are coherent.
- Dependencies and the parallel-groups line agree: `plain-check` (WO-13) comes before WO-04a by group order.
- FACTS spot-checked true: `check_csrf` at handlers.rs:44, error.rs:118, views.rs:49 and :101, the migrations forbidden list, the Store mutex at store.rs:406, site.rs:122. (v)

### C13 (4.0)
- **C13-1 | Major |** The D 4.5 notice cannot pass the plain-words check, and the orders require both.
  - It contains a 32-word sentence ("We send: … the type of browser you use.") and one of about 40 words ("When you delete feedback …"). D 16.2 allows at most 20 words per sentence. (v, counted)
  - WO-04b says "D 4.5 notice, word for word". WO section 1 "Ease of use" says its PASS includes `plain-check` on every sentence the order adds. A builder cannot meet both.
  - Fix: rewrite the notice in short sentences for counsel, or exempt legal text explicitly.
- **C13-2 | Major |** "Setup finished without help" cannot be measured as defined.
  - The `setup` counts are reached-last-step versus activated (`subscriptions.activated_at`, `onboarding.step`, `onboarding.updated_at` exist: store.rs:55 and :83-86; completion sets step 4 at handlers.rs:654-659). (v)
  - Nothing records help, so someone who asked the owner counts as unaided. Watched tests are a separate, small sample, and D 13 does not say how the two combine.
  - Fix: define the help signal, or rename the measure honestly and rely on watched tests for "alone".
- **C13-3 | Major |** The "makes a first-time task harder" mark rests on the AI's own description of the change.
  - TASK, STEPS and NEW WORDS are written by the propose session, and only TEXT is verified: review checks only that the diff's text equals TEXT (D 16.4; WO-16b SPEC). Nothing checks STEPS or TASK against the diff.
  - A misstated brief escapes `--approve-harder`, yet D 16.4 claims "cannot make sign-up or setup harder by accident".
  - Fix: review must confirm TASK, STEPS and NEW WORDS against the diff, with NEW WORDS computed by program from TEXT against the current customer wording; or state the residual risk.
- **C13-4 | Major |** "Sign in" is missing from the first-time tasks in D 16.1. The rubric's part f names sign-in, so a sign-in change never triggers the `--ease` statement. (v)
- **C13-5 | Major |** Supervised releases never trigger the watched-test requirement.
  - The `--ease` trigger is "a change whose TASK is a first-time task" (D 7.2, 16.5). A `--from-main` release has no TASK for anything outside `--changes`.
  - Protected-path and work-order changes therefore escape it. Example: WO-06 adds the question to the last onboarding page (setup), and WO-05b adds the maintenance text on `/signup` and `/activate`.
  - Fix: classify the `live..main` diff by path (sign-up, sign-in, onboarding, device setup, feedback), or require `--ease` on every supervised release.
- **C13-6 | Minor |** Status wording differs between sections.
  - D 4.2 says "Released in <tag>" but D 16.3 says "<name>". The tag is a code (`t0-<yyyy>.<mm>.<dd>.<n>`, road plan section 5, line 186), which D 16.2 bans. (v)
  - D 4.2 says "Received. Thank you." but D 16.3 adds "We read every message."
  - No display word is given for `unsure` on "My feedback".
- **C13-7 | Minor |** The meaning of "Answered" ("see our answer") does not say nothing more will happen, contrary to the "Nothing more will happen" row of D 16.3. (v)
- **C13-8 | Minor |** "This is an exit condition of each stage" (D 16.5) exists only in the design.
  - The road plan's exits (tier0-road-to-production.md lines 40, 60, 75, 86) do not include it. (v)
  - The design's precedence covers only sections 3 to 5 of the road plan, and nobody is named to check it at a widening.
  - Fix: WO-18 amends the road plan's stage exits.
- **C13-9 | Minor |** A user who answered is told only if they come back to a portal page.
  - The new-answer notice is on portal pages only. A user who does not return, or who uses only the private site, never learns of the answer. Email is excluded (D 9.4).
  - This is not stated as a residual risk.
- **C13-10 | Minor |** The measure definitions are loose.
  - D 16.6 makes the trend "a fixed heading of the weekly review", but D 13's heading list lacks it.
  - "Last onboarding step" is ambiguous (3 or 4).
  - `POST /onboarding/reveal` resets the step to 1 (handlers.rs:672).

C13, part by part:
- **a. Standard:** the reference user is defined; gaps C13-1, 4 and 5.
- **b. Giving feedback:** sound. The link is in the layout, the box comes first, the kind is optional, and watched tests record minutes.
- **c. Hearing back:** the notice works; gaps C13-7 and 9.
- **d. Plain words:** the program rules are concrete, with WO-13 building the script and the lists; gaps C13-1 and 6.
- **e. Changes keep the product easy:** C13-3.
- **f. Watched tests:** recorded with no name and shown at release approval; gaps C13-4, 5 and 8.
- **g. Measured:** the sources exist; gaps C13-2 and 10.
- **h. Accessible:** the minimums are stated and assigned to WO-04a and WO-16b; WO-06 gap under C12-1.
- **Other checks:** `kind` being optional is consistent with D 6.1, D 13 and the WO-04a scenarios.
- **JavaScript (not deducted):** the existing onboarding step 2 polls with htmx (handlers.rs:640). That page is not one the loop adds, so D 16.7 does not cover it.

### Round-6 findings confirmed fixed (v, text)
- **C7:** all three are fixed.
  - The reach of a supervised change is defined (D 11.2 step 9).
  - Once G1 exists, close no longer says "Released" before every customer is upgraded (11.2 step 9, 11.6).
  - Replies are tied to the status shown (D 6.4, second bullet).
- **C8:** the canary now proves read confinement.
- **C9:** D section 1 and WO section 1 say the owner's approval covers commits on the order's branch.
- **C10:** all four are fixed, with the new C10-2 remaining in that area.
  - A set release built on a rolled-back release is marked "base rolled back" (items 2b, 2c; row 43).
  - `release-reject` from `promote-failed` is now consistent.
  - D 6.2 has the missing transitions.
  - Rollback during `closing` is defined (11.4).
- **C12:** all three are fixed.
  - WO-00 now speaks of one mention, and `CLAUDE.md` has one.
  - Pending-reply resending belongs to WO-14 only.
  - The daily `/ops/status` store belongs to WO-14 only; WO-18 says so.

### Not checked
- The CSS contrast values and the nav sizes in views.rs.
- The site template in render.js.
- The delegation policy sections 3, 7 and 8.
- I relied on WO section 1's statement of the policy.
- Codegraph and graphify were not used: codegraph is barred on this host, and plain reads were enough for these documents. I wrote no files.
