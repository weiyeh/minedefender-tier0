<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 9 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.2 | 0 | 0 | 4 |
| C13 Customer ease of use | 8.8 | 0 | 1 | 1 |

Three criteria are below the 9.8 pass mark: C12 and C13 fail; C10 passes exactly at 9.8.

### C7: 10.0
No findings. I walked rollback after close, rollback during `closing`, a rollback after a customer upgrade (D 11.4 lines 990-994, D 11.6 lines 1036-1041), `released_new`, and close ordering (D 11.3 step 8). Each is truthful and nothing is shown before it is live (verified in the text).

### C8: 10.0
No findings. `hosting_down` needs the write token, is audited, and only skips the hosting call when that call fails (D 4.4 line 172; WO-05b PASS). The TLS proxy image is pinned by digest and the only port allowed off loopback (D 11.1 lines 876-879; WO-17b PASS). The setup counts in `/ops/status` are aggregates sent over the read token. (verified)

### C9: 10.0
No findings. The three setup fields are in the export (D 4.2 line 143; WO-04b SPEC) and named in 9.4 "Privacy by default" (line 770) and 16.6. The help question can be skipped and nothing is pre-ticked, which is consistent with rules 2, 6 and 7 of the upgrade plan, section 3 (verified).

### C10: 9.8
- C10-1 | Minor | Nothing defines how "an upgrade run in progress" is cleared if the development machine crashes during a run. While it shows as in progress, promote, supervised candidates and rollback are all refused (D 11.4 line 993; D 11.6 lines 1031-1033). Intent markers and `release resume` cover only "candidate, promote, rollback or close" (D 6.3 lines 380-386), so a crashed run could block rollback with no stated way out. | Fix: make the upgrade run an intent-marked release step that shows "interrupted" and is continued with `release upgrade-customers <tag>`; add a D 12 row.

Also checked:
- Round-8 major (hosting replaced mid-upgrade): fixed by `in_progress` counting, refusal of promote and supervised candidates, and the start-up repair (D 4.7, D 11.6, row 47).
- Round-8 minor (changes left `staged`): fixed, D 11.4 lines 980-981 "never `staged`"; WO-17e PASS tests it.
- `hosting_down` path: I found no way for it to strand production in maintenance. Hosting's stored flag is cleared by rollback's `off` once old hosting answers its check. If hosting stays down, the outcome is D 12 row 13 (stated). (inference)
- D 6.2 and 6.3 agree with D 10, 11 and 12 on every state I traced (verified).

### C11: 10.0
No findings. Every measure in D 13 has a source. The weekly value of a daily-stored measure is defined (lines 1137-1138). D 13, D 16.6 and WO-18 all say "four" ease measures. The weekly note has "changes to the loop itself" as a fixed heading. (verified)

### C12: 9.2
- C12-1 | Minor | WO-06 FILES names `verify.rs (the connection check)`, but `verify.rs` is the migration check (verify.rs:1-20). The connection check is `verify_state` (handlers.rs:609). Three of its five call sites are in `private.rs` (355, 378, 387), which WO-06 does not list. `verify_state` takes only `customer_id`, so recording `setup_done_at` per user likely means editing `private.rs`. The FACTS line names only `/onboarding/verify`. | Fix: FILES `handlers.rs` (`verify_state`) and `private.rs`; correct the annotation.
- C12-2 | Minor | The order table says the WO-19 builder is "builder of none of 14 to 17e" (line 76), but the WO-19 MODEL line says "none of WO-14 to WO-17d" (line 383). The 17d/17e split left the two out of step. | Fix: say 17e in both.
- C12-3 | Minor | `customer-words` must run "whenever `live` moves" (D 16.4; WO-13 FILES), but no order wires it in. `live` moves in `feedback-close` (WO-17d) and `rollback` (WO-17e), and neither cites D 16.4 or calls it. So a QA check against the cited sections would not catch the omission. | Fix: add the call to the WO-17d and WO-17e SPEC/PASS.
- C12-4 | Minor | WO-17c PASS lists changes "whose `TASK` is a first-time task". D 7.2 (line 521) and D 16.5 require listing what touches a mapped path, including supervised releases, which have no `TASK`. WO-17c FACTS also omit `first-time-paths.txt`. | Fix: base the listing on the path map; add a supervised-release case to PASS.
- Cross-reference, not deducted here: C13-1's undefined path-map format and matching rule also lands on WO-13, WO-16b and WO-17d. I deducted it once, under C13. If the owner also counts it as a C12 builder decision, C12 would be 8.2.

Walked in my head: WO-04a, 05a, 05b, 06, 13, 17d, 17e, 18 and 04b.
- Round-8 C12 major is fixed: migration 7 in WO-04a adds the five onboarding columns (line 185), and WO-05a depends on them through 04c.
- The dependency table and parallel groups agree, and WO-17e is correctly serial between 17d and 18. No two orders in a group add steps files.
- FACTS spot-checks, all true (verified):
  - `error.rs:118` `/login?next=`
  - `views.rs:49` layout signature
  - `views.rs:101-105` `error_page` with no user
  - `site.rs:122` no-referrer
  - `handlers.rs:983` `/healthz` fields
  - `store.rs:35` `sessions.created_at`
  - `migrations.rs` forbidden words
  - portal migrations 1-6, so 7 is next
  - `handlers.rs:649-672` step/reveal behaviour
  - `render.js` template near line 359
- The split WO-17d is sized plausibly for one handover.

### C13: 8.8, part by part
- a. Standard: met (D 16.1).
- b. Giving feedback: met (16.3; 4.2).
- c. Hearing back: met. The no-email limit is stated with the owner's ruling (16.3).
- d. Plain words: met. The footer code is now admin-only (4.6), and the 18-word batch limit is in 16.2 and tested in WO-15a. I relied on round 8's notice word counts; the notice text is unchanged.
- e. Changes keep the product easy: Major, C13-1 below.
- f. Watched tests: met as designed (16.5). The owner can release with `not-watched:"reason"`, which is recorded; consistent with earlier rounds, so not deducted.
- g. Measured: Minor, C13-2 below.
- h. Accessible: met (16.7). The existing step-2 check has a no-JS "Refresh" link (views.rs:351).

- C13-1 | Major | The rule behind `ops/first-time-paths.txt` is not defined well enough to build. D 16.4 says only that it "maps source files and routes to first-time tasks" and that a change fails "if the diff touches a mapped path and the brief's `TASK` is not that task". The format, who decides the content beyond examples, and how a diff is matched to a route are all undefined (WO-13 just creates the file). The portal's handlers for sign-in (handlers.rs:312), onboarding (:649) and the dashboard (:682) share one file. `views.rs` holds the layout used by every page (views.rs:49, 30 callers). At file level, any dashboard or account change would touch paths mapped to several first-time tasks. It would then fail review whatever its single `TASK`, including `none`, and would also force the `--ease` statement on nearly every release. Whether matching is per file, per function or per route, and what happens when one file maps to several tasks, is a design decision the WO-13, WO-16b and WO-17d builders would each have to make. | Fix: define the file format (path or `file:function` to task) and the matching unit (changed hunks inside named handler or view functions). Define the rule for multiple tasks (pass if `TASK` is any task mapped to the touched region; `none` fails only for a mapped region). Name WO-13 as the author of the initial map, with its list.
- C13-2 | Minor | `setup_done_at` can only be set where `verify_state` runs. That is onboarding step 2 (handlers.rs:636, 645) and the private device page (private.rs:355, 378, 387), not the dashboard (handlers.rs:682-697), even though the dashboard already reads `v1/notices`. "Next" works without a connection (D 4.2 says so). A user who moves past step 2, connects later and only uses the dashboard is counted as "only clicked through", and is never asked the help question. The definition itself is implementable: `classes > 0` means the hosted box recorded traffic (views.rs:346 "We saw your first connection"). | Fix: say the check also runs on the dashboard (or on the notices read), and set the column inside `verify_state`.

The help question is placed where a real user will see it: the first dashboard view after `setup_done_at`, which follows the onboarding steps (verified, handlers.rs:657-659).

### Round-8 findings confirmed fixed (verified in text)
- C7-1: D 11.4 lines 990-992; D 11.6 lines 1039-1041.
- C9-1: D 4.2 line 143; 9.4 line 770; 16.6.
- C10-1 (major): D 4.7 lines 257-258; D 11.6 lines 1031-1036; row 47.
- C10-2: D 11.4 lines 980-981.
- C11-1: D 13 lines 1137-1140; 16.6; WO-18.
- C12-1 (major): WO-04a line 185; WO-05a FACTS.
- C12, WO-17d PASS: now consistent with D 6.4 and 11.3.
- C12, WO-17d size: split into 17d and 17e.
- C12, `customer-words`: source and location now defined. The trigger is not owned by any order (new C12-3).
- C13-2 (commit in footer): D 4.6 lines 247-248.
- C13-4 (suffix length): D 16.2 line 1286; WO-15a PASS.
- C13-1 (major): `setup_done_at` now means a connection seen, which is implementable. A coverage gap remains (new C13-2, Minor).
- C13-3 (per-release `--ease` trigger): the path map replaces the AI's `TASK`, but the map is underdefined (new C13-1, Major).

### Not checked or inference
- I did not run the stack, so I could not confirm that `classes > 0` cannot occur before the customer's own device connects (inference from views.rs:346).
- WO-20 content beyond the text; the G1 paths are judged as designed.
- `codegraph` was not used (hangs, per your brief) and Graphify was not used: this was a read-only, targeted check of known files with Read, grep and sed. I recorded the fallback as the OP rules require. No files were written.
