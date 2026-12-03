<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 10 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.8 | 0 | 0 | 1 |
| C13 Customer ease of use | 9.0 | 0 | 1 | 0 |

Result for my scope: **C13 fails (9.0)**. The other six pass at 9.8 or above.

### C7 Closing the loop: 10.0
No findings. I walked the revision-11 changes again. With `--hosting-down`, close still runs only after `check` (11.3 steps 5 and 8). The "What's new" entry is still built only from approved lines of `staged` changes (7.2). `reach` and `released_new` are unchanged (6.4 rows 4-5, 11.2 step 9). `customer-words` now runs when `live` moves; it does not affect what users are told. (verified in text)

### C8 Security: 10.0
No findings.
- `proxy_image` is a `sha256:` digest that `release.env` validation enforces (7.2). It is copied from the production compose file, which is a protected path (11.1), and production pulls by digest. That is a pinned upstream image and gives the loop no new power. (verified in text)
- The dashboard's call to `verify_state` uses the same customer management API that `dashboard` already calls (`mgmt_get ... v1/notices`, handlers.rs:692-696). It adds no new credential or route. (verified in code)

### C9 Privacy and the nine rules: 10.0
No findings.
- A services-only backup keeps less data, not more, and the report and log say which kind was taken (11.3 step 3).
- `setup_done_at` is in the export (4.2 export row, WO-04b) and reaches the loop only as counts (`/ops/status` `setup`; 9.4 "Privacy by default"). (verified in text)

### C10 Resilience and operation: 9.8
- **C10-1 | Minor |** The design gives two different answers for the changes' state after the automatic rollback inside promote.
  - Evidence: 6.3 says `promote-failed` covers "the deploy failed and rolled back by itself, before close", and then "the set's changes stay `staged`. The owner runs `release promote <tag>` again". 11.4, which 11.3 step 7 invokes, says "Whatever state close had reached, the changes of the release being undone end `rolled-back` (or `supervised`), never `staged`."
  - WO-17e's PASS asks for both at once: "after any rollback no change of that release is left `staged`", and also "a deploy made to fail at `check` rolls back by itself ... `promote-failed`, and a second promote then succeeds". A second promote needs `staged` changes (6.2).
  - A builder can settle it safely from 6.3, so this is Minor.
  - Smallest fix: in 11.4, limit that sentence to "a rollback after close has begun", and in WO-17e PASS change "any rollback" to "any rollback after close began".
- Round-9 finding fixed: an interrupted customer-upgrade run is now an intent-marked step (6.3 last paragraph, 11.6, 12 row 48). (verified)
- Re-walk: every row of section 12 (1-48; the numbering is out of order but complete) has an end state. With `--hosting-down`, steps 2, 3 and 6 are consistent, and a hosting that is still dead fails `check`, which triggers the automatic rollback. The 6.2 and 6.3 tables agree with sections 10, 11 and 12 apart from C10-1. (verified in text)

### C11 Measurement and learning: 10.0
No findings. The four setup measures come from `/ops/status` `setup`, which WO-14 stores daily (13, 16.6). The weekly value and the two-week trend rule are fixed, and WO-18 tests the trend flag. (verified)

### C12 Executability: 9.8
- **C12-1 | Minor |** WO-13 must extend two files that earlier orders own and that no order assigns.
  - (a) `path-tasks` uses "the function bounds from WO-11's `test-regions.py`" (WO-13 FILES; D 16.4 Matching). WO-11 describes that script only as "the parser of D 10 item 6". Neither its SPEC nor its PASS asks for function bounds, and WO-13's FILES does not list `scripts/test-regions.py`.
  - (b) `customer-words` must run "by `loop-install`" (D 16.4; WO-13 FILES). `scripts/loop-install.sh` belongs to WO-12, and no later order lists it. Grep confirms it appears only at WO-12 and in DEFAULTS. Until the first release moves `live`, `customer-words.txt` does not exist, so WO-15a's NEW WORDS check has no list to read.
  - Smallest fix: add `scripts/test-regions.py` (function-bounds output) and `scripts/loop-install.sh` (call `customer-words`) to WO-13's FILES, with one PASS line each.
- Round-9 findings, all fixed (verified):
  - WO-06 now names `verify_state` at handlers.rs:609. It lists private.rs:355, 378 and 387 as "three of the five callers", and the code has exactly five: handlers.rs:636 and 645, private.rs:355, 378 and 387. It says correctly that `verify.rs` is the migration check (verify.rs:1).
  - WO-19's section line and the table both say "none of 14 to 17e".
  - `customer-words` after `live` moves is wired into WO-17d (close) and WO-17e (rollback).
  - WO-17c's FACTS name `path-tasks` and the map, and its PASS uses `path-tasks` on each diff and on `live..main`.
- Dependencies and groups (verified by hand):
  - Every order's dependencies sit in earlier groups. WO-13 (group 3) comes after WO-11 (group 2). WO-14 (group 9), WO-16b, WO-17c and WO-17d, which need WO-13, all come after it.
  - No two orders in a group share a file. The orders that add step files (WO-10, WO-04a, WO-05a, WO-06) are each in a different group. At most one order per group brings up a stack before WO-07.
- FACTS spot-checked, all true: `layout` has 30 callers; the migration runner's forbidden words (migrations.rs:75); migration 6 is the latest (store.rs:167); the login redirect (error.rs:116-119); the router lines (handlers.rs:1017-1026); `no-referrer` (site.rs:122); `is_admin` (store.rs:220); the onboarding step logic (handlers.rs:649-672); the compose volumes and smoke.sh `TARGET_URL`.
- Not deducted: WO-09's FACTS name three service volumes, while compose also has `localdefender-a-data` and `localdefender-box-data`. Those belong to the demo devices, which production does not run, and WO-09's SPEC lists every volume first. WO-13 is large, but it fits within the budget's handover mechanism.

### C13 Customer ease of use: 9.0 (part by part)
- a (one standard): 16.1. Pass.
- b (giving feedback): 4.2 and 16.3, covered by acceptance scenarios and watched tests. Pass.
- c (hearing back): the "Feedback (1 new answer)" notice. Users who never return are not told; 16.3 states this limit openly. Pass.
- d (plain words): `plain-check` (16.2), applied to the notice, status words and fixed texts. Pass.
- **e (changes keep it easy): Major, see C13-1.**
- f (watched tests): 16.5, with release approval requiring `--ease` and the stage exits added by WO-18. Pass.
- g (measured): 13 and 16.6. Pass.
- h (accessible): 16.7. Pass.

- **C13-1 | Major |** The path map (D 16.4) cannot see the first-time-task text and logic outside the named functions, yet the design claims "a program also decides `TASK`, independently of both sessions".
  - Evidence (verified in code): all 30 function names in the map table exist, at handlers.rs:198-682, views.rs:188-656 and private.rs:232-387. However, the wording of the first-time pages lives in `crates/md-portal/src/content.rs` in `pub const SLOTS` (content.rs:151). That is not a function. Examples: `SIGNUP-TITLE` (:193), `ONB-TITLE` (:206), `ONB-2-WAITING` (:210, the "Nothing seen yet ... default deny, R8" text), `SETUP-INTRO`.
  - The views read that text through `slot_line` (42 uses in views.rs, 10 in private.rs). The map format "task, file, function, or `*`" cannot address one slot. `*` on content.rs would map every page's text to one task.
  - So a wording fix to onboarding or sign-up text touches no mapped region. Under the rule, it "may have any `TASK`, including `none`". The "makes a first-time task harder" mark then depends only on the session's `TASK`, and release approval does not require `--ease`.
  - The design also does not say what happens when a loop-built change adds a new handler or helper for a first-time task, or renames a mapped function. The map is protected and only supervised work updates it (16.4 last bullet), so a stale entry silently matches nothing. The same applies to helpers that mapped handlers call, such as `refreshed_container` and `no_container_redirect`.
  - Searching the design and the work orders for `content.rs`, "slot" and "SLOTS" finds nothing, and none of this is listed under "What remains". This is the commonest loop change: class B, confusing wording.
  - Smallest fix:
    - Add a second matching unit for content.rs (slot-name prefixes per task, for example `SIGNUP-`, `ONB-`, `SETUP-`, with a line format such as `task, content.rs, slot:<prefix>`).
    - Make `path-tasks` fail closed: an error when a mapped function no longer exists, and an unmapped new function in handlers.rs, private.rs or views.rs treated as "task unknown", which requires `--ease`.
    - Or state this residual openly in "What remains", together with the defences it relies on.
- `setup_done_at` on the dashboard: implementable (verified). `dashboard` (handlers.rs:682) has `state` and the customer id, and already calls the same management API. `verify_state` is `pub(crate)` and returns `{reachable, classes}`. "Sees a connection" is `classes > 0`, which matches the existing UI text "We saw your first connection" (views.rs:346-347). Not deducted; a builder can settle it.
- Other cases I probed: changes inside `dashboard` or `account_page` are not first-time tasks under 16.1, so leaving them unmapped is correct. `layout` is excluded explicitly. A new feedback page falls under `feedback.rs` `*`, which covers it.

### Round-9 findings in my scope
Confirmed fixed (verified in text): C10 (customer-upgrade run is now intent-marked); C12 (WO-06 FILES, WO-19 MODEL, `customer-words` after `live` moves, WO-17c PASS and FACTS); C13 minor (dashboard runs the connection check, so `setup_done_at` can be set there). The C13 major is fixed in part: the format, the first content, the release-approval use and the rule are now buildable, but the map's coverage is the new Major C13-1.

### What I could not check
- No code was run (read-only): `test-regions.py` does not exist yet, so its function-bound parsing is untested.
- I did not verify the Compose and `md-deploy` behaviour of pulling the proxy by digest on a real host.
- `codegraph` was not used because it hangs on this host; per OP RULES I used grep and Read instead.
- Graphify was not used for the plan documents, which were read directly; they are short enough to read whole.
