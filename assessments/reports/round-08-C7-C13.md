<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 8 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 9.8 | 0 | 0 | 1 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 9.8 | 0 | 0 | 1 |
| C10 Resilience and operation | 8.8 | 0 | 1 | 1 |
| C11 Measurement and learning | 9.8 | 0 | 0 | 1 |
| C12 Executability | 8.4 | 0 | 1 | 3 |
| C13 Customer ease of use | 8.4 | 0 | 1 | 3 |

Five of seven do not reach the 9.8 pass mark (C10, C12, C13 fail).

### C7 (9.8)
How I worked out the two cases you asked about:
- **Rollback during `closing`** (D 11.4 and 11.3 step 8): sends still pending are cancelled first. Each close step already done is undone. Items go back to `planned` with `allow_back`, so the user sees "Planned". The fixed text "This fix was withdrawn. We are working on it." goes only to items last told `released` or `released_new`. Items whose send was cancelled were never told, so they stay "Planned" and get nothing. The changes become `rolled-back` and `live` moves back. Consistent (verified, text).
- **Supervised site-image fix, through close and later customer upgrade:** `--from-main --changes X`, then the change is `staged`. Its reach is `new-accounts` by 11.2 step 9(a), because the diff is the whole of `live..main`. At close the change is `live` and row 4 of the status table gives `released_new`. The item is shown "Released for new accounts; existing accounts will follow", gets only the fixed text, and no `reply_released`. Once G1 is built and every customer is upgraded, reach becomes `all` and the item moves to `released`, "Released in the <name>". It is sent `reply_released` plus "Now also on existing accounts.", and a `<tag>-all` entry is added (D 6.4, 11.6, WO-20). Consistent (verified, text).
- C7-1 | Minor | A rollback after the customer upgrade (designed in 11.4, second paragraph; D 12 row 45) does not say what happens to the `<tag>-all` "What's new" entry. That entry holds the lines of this release and of earlier releases. Keeping it leaves the rolled-back lines claimed; withdrawing it removes earlier lines that are still true. | D 11.4 "withdraws its 'What's new' entry" (singular); D 11.6 "`<tag>-all` ... with the same approved lines" | Fix: on rollback, withdraw `<tag>-all` and re-publish only the lines of changes that are still `live`.

### C8 (10.0)
No findings. I checked only the new surface: the `setup` field of `/ops/status` sends counts only under the read token; `ease/` records hold no name; `--ease` and `--approve-harder` are owner-terminal flags. I did not re-verify the earlier sshd and claude-flag checks (inference: unchanged since round 7).

### C9 (9.8)
- C9-1 | Minor | Migration 8 adds per-person columns on `onboarding`: the user's own answer `needed_help`, plus `setup_done_at` and the two question timestamps. They are not in the export and are not mentioned in 9.4. 16.6 says "no new tracking of a person is added", yet these are new per-person columns. | D 4.2 export row names only the `feedback` array; `data.rs` does not export onboarding today (verified: grep). | Fix: add `setup_done_at` and `needed_help` to `account.json` and name them in 9.4.

### C10 (8.8)
- C10-1 | **Major** | The customer upgrade run (11.6, once G1 is built) is not protected against hosting being replaced or restarted mid-operation. `in_progress` counts only provisions and site creations (4.7). Hosting's maintenance flag blocks only those. Promote waits only on `in_progress` (11.3 step 2), and every promote recreates hosting because hosting always gets a new tag (11.1). Only a rollback is refused during an upgrade run (11.4). A restart between "stop and rename to `-prev`" and "create the new container" leaves a customer's container stopped, with no recovery at hosting start (startup only reports stuck provisioning rows). This case is not in D 12. | D 4.7; 11.3 step 2; 11.4 last line; 11.6 | Fix: count upgrades in `in_progress` and refuse promote and supervised candidates while an upgrade run is in progress. At hosting start, a `md-customer-<id>-prev` with no container of that name is renamed back and started. Add a row to D 12.
- C10-2 | Minor | A rollback while the release is `closing` but before close's first step ("mark the changes live") leaves the changes `staged`. 11.4 marks them `rolled-back` only "if feedback-close had run, or had begun", and the `staged` row of 6.2 has no exit on rollback. The window is a crash between `check` and `feedback-close`. | D 6.2 `staged` row; 11.4 | Fix: rollback moves `staged` changes to `rolled-back` (or `supervised`) in every case.

All failure rows I checked have an end state. Row 13 ("owner decides") is stated as the one with no automatic end. D 6.2 and 6.3 otherwise agree with sections 10, 11 and 12 (verified, text).

### C11 (9.8)
Each measure has a source; the weekly note has fixed headings; changes to the loop itself are a heading. This criterion was not scored in round 7.
- C11-1 | Minor | The count of ease measures disagrees. D 13 says "the four measures above". D 16.6 says "The three measures at the end of the table", but the last row of that table is "Did it help". WO-18 says "the three ease-of-use measures" and its PASS tests only the setup-completion trend. Also undefined: which daily snapshot (a 7-day window stored daily) is the weekly value. | D 13 line 1113; D 16.6; WO-18 SPEC/PASS | Fix: name the four measures in 16.6 and WO-18; define the weekly value (for example, the snapshot on the review day).

### C12 (8.4)
- C12-1 | **Major** | Something is used before it is built. WO-05a's PASS requires `/ops/status` `setup` counts from a fixture "two finished setup, one answering Yes and one No". The columns `setup_done_at` and `needed_help` come from migration 8, which WO-06 adds, and WO-06 runs after WO-05b, which runs after WO-05a. WO-05a's builder must either take migration 8 or drop a PASS item: a design decision. | WO-05a PASS (line 226); WO-06 FILES "store.rs (migration 8)"; D 4.2 | Fix: move migration 8 and the `setup_done_at` setting into WO-04a or WO-05a, or move the `setup` field to WO-06.
- C12-2 | Minor | WO-17d's PASS contradicts the design three times. It says "Released in <tag>" where D 4.2 says the name, never the tag. It gives the reason "base rolled back" where D 10 item 2c says "base moved". It sends the withdrawal text "only to items that had been told 'Released'" where D 11.4 says `released` or `released_new`. | WO-17d PASS | Fix: copy the design's words.
- C12-3 | Minor | `customer-words` is left open: does it read source strings or rendered pages (many are logged-in pages)? Who runs it, and when "at live"? Where does the regenerated file live, given that `ops/customer-words.txt` is in a protected path (D 8.5) and the propose view is a clean checkout? | D 16.4; WO-13 FILES/PASS | Fix: state the source (strings from an export of `live`), the trigger (at `loop-install` and whenever `live` moves) and a location in the loop home.
- C12-4 | Minor | WO-17d is clearly beyond one handover: 6 scripts, about 30 PASS conditions, and repeated promote and rollback runs against a local production project, within 40+8 tool calls. | WO-17d | Fix: split it into approve/promote/close and rollback/reject/ease.

Running the orders through in my head: WO-04a, 04c, 06, 13, 15a, 16b, 18 and 15b are otherwise buildable. WO-04c is placed correctly in the dependency table and the parallel-groups line. No file clashes within parallel groups (verified, text). Facts I spot-checked are all true: `views.rs:49`, `:101-105`; `handlers.rs:44` and router at 1019-1028; `error.rs:118`; `store.rs:25`, `:405-408`; `MD_DATA_DIR` in `lib.rs`; `site.rs:122`; `docker.rs:116`; `tests.rs:1812`; `http.rs:438-452`; the forbidden-SQL list; `smoke.sh:31-32`; compose `depends_on` 345-355; Dockerfile apt lines; 42 `#[cfg(test)]` in 39 files; next migration 7; `render.js` template at 357-387 (all verified).

### C13 (8.4)
Part by part:
- **a. One standard:** met (16.1, including "sign in").
- **b. Giving feedback:** met (4.2, 16.3).
- **c. Hearing back:** met. The stated limit, that a user who never returns is not told, is not a deduction: the loop sends no email by rule (9.4), and the notice shows on every portal page (inference).
- **d. Plain words:** see C13-2 and C13-4.
- **e. Changes keep the product easy:** see C13-3.
- **f. Checked with real people:** met. `--ease` applies to first-time-task changes and to every supervised release, and WO-18 adds the stage exits. The owner's `not-watched:"reason"` waiver was accepted in round 7; not deducted.
- **g. Measured:** see C13-1.
- **h. Accessible:** met as a design. Today `.btn` is about 41.6 px high (`views.rs:30`), so the page test will force a CSS change; that is a detail a builder settles.

Notice in D 4.5, counted by me: 6, 17, 13, 9, 13, 5, 14, 7, 13, 17, 12, 10 and 7 words. All 13 sentences are within the 20-word limit. No listed banned term appears. My estimated Flesch-Kincaid grade is about 4.6 (143 words, about 193 syllables), so it passes (verified count; grade is my estimate).

Other loop texts that pass 16.2 as written: the form prompt, the acknowledgement, all seven statuses and their meanings, "This fix was withdrawn...", "Now also on existing accounts.", "Back in a few minutes", the limit message (11 words), "Your session has ended...", "Please send again", the help question and the "hardest" heading. The form's refusal lines are not fixed in the design, but section 1 requires them to pass `plain-check`. Texts that cannot pass: see C13-2 and C13-4.

On `handlers.rs`: `onboarding_next` sets step `min(step+1, 4)` and `onboarding_reveal` sets it back to 1 (handlers.rs:654-656, 672). The "never reset" claim for `setup_done_at` is therefore right (verified), but see C13-1.

- C13-1 | **Major** | `setup_done_at` measures clicking through the onboarding pages, not a device that works. "Next" and "Go to the dashboard" are always offered. The step-2 check (`verify_state`) is shown but not required (handlers.rs:649-663, views.rs:406-408, verified). A user whose device never connected counts as "Setup finished", and the fastest "minutes to setup" go to those who skipped. The claim "completing setup sets step 4" (D 4.2) is contradicted for the task "set up a device". The road plan's stage-1 exit, "completed setup on their own device", needs the stronger signal. | D 4.2, 13, 16.6 | Fix: set `setup_done_at` the first time `verify_state` reports a connection (classes > 0), and keep click-through as a separate count. Also say which page holds the help question: step 3, or the dashboard after it.
- C13-2 | Minor | D 4.6 puts the first 12 characters of the commit in the footer of every page, including every page the loop adds. 16.2 bans "any id or code", and rubric part d says every word. A builder of WO-03 meets a conflict between the two. | D 4.6; D 16.2 | Fix: show it to administrators only, or exempt it explicitly.
- C13-3 | Minor | 16.4 "What remains" says the watched tests of 16.5 catch a misjudged `TASK`. But the per-release `--ease` trigger in 16.5 depends on that same AI-written `TASK`. Only the stage-exit tests and the measures are independent. | D 16.4, 16.5 | Fix: have a program list of paths and routes, mapped to first-time tasks, also trigger the "makes a first-time task harder" mark and `--ease`.
- C13-4 | Minor | The 7-word suffix "(new accounts now; existing accounts will follow)" is added at candidate time, after the 25-word line check at batch time. A 19 to 25-word line then breaks the limit, and the design does not say what happens to it. | D 7.2; 16.2 | Fix: check lines against 25 minus the suffix, or exclude the suffix from the count.

### Round-7 findings: confirmed fixed (verified, text)
- **C7, all three:** 11.4 (rollback during `closing`); 11.3 step 8 order; G1 row.
- **C9:** `reply_seen_at` blanked on deletion and excluded from ops rows (4.1; WO-04a and WO-05a PASS).
- **C10:**
  - rollback after upgrade (11.4, row 45);
  - a set with a candidate is not parked (10 item 2b);
  - `building` → `approved` on park (6.2);
  - stopped upgrade run (11.6, row 44).
- **C12:** WO-04c split off; `ease` schema (WO-13); files and tests added.
- **C13, all majors:**
  - the notice is within 20 words a sentence;
  - help question and `needed_help`;
  - NEW WORDS computed by program, with the residual stated;
  - "sign in" added to first-time tasks;
  - supervised releases need `--ease`.
- **C13, minors:**
  - status words match between 4.2 and 16.3 and use the name;
  - "Answered" says nothing more is planned;
  - stage exit added in WO-18;
  - the never-returning user stated as a limit;
  - reveal resets the step (handled).
- **Partly fixed:** "Released in <tag>" survives in WO-17d (C12-2); the measure definitions are still loose (C11-1).

### What I could not check
- I did not re-run the round-7 C8 checks against the host (sshd, `claude --help`).
- I did not read section 3 of the conversion plan line by line; the nine rules were taken from D 9.4.
- The Flesch-Kincaid grade is my manual estimate.
- Not run, as instructed: cargo, scripts, `codegraph` (hangs). I read the named files directly instead of using graphify, because literal scoring needs the exact text.
