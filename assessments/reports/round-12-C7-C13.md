<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 12 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 10.0 | 0 | 0 | 0 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 7.8 | 0 | 2 | 1 |
| C13 Customer ease of use | 7.8 | 0 | 2 | 1 |

Result: fail. C12 and C13 are below 9.8. All three majors come from the revision-13 path-map changes, or were found while checking them.

### C7: 10.0
No findings. Re-walked D 6.4, 11.3 step 8, 11.4 and 16.3. The `rolled-back` state now in D 6.2 `staged` feeds D 6.4 row 3 (`planned`), which is consistent (verified, design lines 351, 412). A loop change rejected after a path-map failure gets "Not planned", which is true when it is sent. Its side effect is counted under C13-2, not here.

### C8: 10.0
No findings. The new map `ops/first-time-paths.txt` sits under `ops/`, which is a protected path (D 8.5), so a session cannot edit it. `path-tasks` and `customer-words` only parse an export and run nothing written by an AI (verified, design lines 672, 1359-1410).

### C9: 10.0
No findings. The map and the `path-tasks` output hold no personal data. D 9.3 and 9.4 are unchanged.

### C10: 10.0
No deduction. The round-11 minor is fixed: D 6.2 `staged` now has "by a `rollback` once close has begun (11.4), `rolled-back` or `supervised`", and this matches 6.3 and 11.4 (verified, line 351 against lines 998-1001).
- The new "path map needs an update" outcome does have an end: `review-failed`, then `change-retry` or `change-reject` (6.2, line 353). That end is contradicted by the gate (C12-1), and the retry it suggests cannot work (C13-2). Both are counted once, in those criteria.
- Not deducted: D 16.4 does not say whether `loop-install` refuses to install or only warns when `path-tasks --check` fails. A builder can safely choose "refuse".

### C11: 10.0
No findings. D 13 and 16.6 are unchanged. Every measure still names its source.

### C12: 7.8
- **C12-1 | Major | WO-16b's PASS cannot be reached as the design specifies; the builder must decide which step catches a path-map gap.**
  - Evidence (verified): from revision 13, D 8.3 step 5 makes `gate-official` return `PASS` only if the map's completeness check passes (lines 613-615), and WO-13 builds that as a sixth condition (WO line 152). The check "fails if any [function] has no line in the map" (line 1402).
  - D 10 item 3 requires the phase-2 gate to `PASS`. After two gate failures the change ends `build-failed` (lines 822-826, D 12 row 8). So a change that adds a function to `handlers.rs` or renames `onboarding_page` stops at the gate and never reaches review.
  - Yet D 16.4 "New and renamed code" (lines 1416-1422) and WO-16b's PASS (WO line 328) require that it ends `review-failed` with "path map needs an update: supervised work order". WO-13's PASS also wants `unknown` for such a diff, which then never happens inside the loop.
  - The WO-16a/16b builder must choose: make `change-build` treat a map-only gate failure as a special case, take the check out of the gate, or accept `build-failed`.
  - Smallest fix: say which one. Either the gate failure on the map check alone ends the change directly with that reason and no second session, or `gate-official` reports the map check without failing on it and review decides.
- **C12-2 | Major | The orders that add portal code after WO-13 never update the map.**
  - Evidence (verified): the groups run `{03b,10,13}` before `{04a,...}`. WO-04a, 04b and 04c add `feedback.rs` and its functions, WO-05a and 05b add `ops.rs`, and WO-06 adds handler code (WO lines 183, 193, 203, 223, 233, 263). None of them lists `ops/first-time-paths.txt` in FILES or cites D 16.4.
  - Their gate is `scripts/verify.sh` (WO section 1, COMMANDS), which does not run `path-tasks --check`, so they pass.
  - Afterwards `loop-install` (WO-12 extended by WO-13) and every `gate-official` run fail the completeness check. That breaks WO-14 onward, WO-16b's real-session path and the baseline candidate (D 11.2 step 1).
  - The known-content row "give feedback | `feedback.rs` | every function" (line 1399) cannot be written by WO-13, because the file does not exist yet and a map line for a missing function fails the check.
  - D 16.4 line 1426 says supervised work updates the map "in the same work order", but no order carries this.
  - Smallest fix: one row in WO section 1: "An order that adds, renames or removes a function or slot prefix in the covered files updates `ops/first-time-paths.txt` by the D 16.4 rule, and its PASS includes `path-tasks --check`." Add the map to those orders' FILES. They sit in different groups, so they do not clash.
- **C12-3 | Minor | WO-13 is clearly larger than one handover.**
  - Evidence (verified): about 25 new or extended files: 12 schemas, the launcher, 4 prompts, 4 lists, the map and 7 scripts.
  - Classifying every region takes about 530 portal functions (I counted 532 with grep) plus the site's JS functions, and with `codegraph` unusable on this host that means reading call sites. Add about 12 real sessions, all against a budget of 40+8 tool calls.
  - The BUDGET handover rule covers this, so it is only a Minor.
  - Smallest fix: split the map and `path-tasks` into WO-13b.

Spot-checked FACTS (all verified true):
- "17 source files besides tests.rs" is right, and "about 500 functions" is reasonable (532 by grep).
- 29 slot prefixes is exact.
- `content.rs:121` is `START = "Start page /"` and `:132` is `NOTICES = "System messages (Plans, Log in, Account)"`. `:476` is `slot_line`.
- `start.rs:195-215` holds the hard-coded `sentence`/`buttons` wording, `:404` is `device_instructions` and `:421` is `setup_page`. `views.rs:49` is `layout` and `:101` is `error_page`.
- `handlers.rs:609` is `verify_state`; its callers are at `handlers.rs:636/645` and `private.rs:355/378/387`. `handlers.rs:44` is `check_csrf`, `error.rs:118` is the `?next=` redirect, `site.rs:122` is `no-referrer`, and handlers.rs 1019-1025 is where the router is merged.

Groups: WO-13's group {03b, 10, 13} has no file clash. WO-13 extends `gate-official.sh` (WO-11) and `loop-install.sh` (WO-12), both from earlier groups. Orders gated before WO-13 use `verify.sh` and are not blocked. The cost of that same fact is C12-2.

### C13: 7.8
Parts:
- **a** (verified): the standard is set out in 16.1.
- **b**: re-confirmed (4.2, 16.3).
- **c**: re-confirmed. The "no email" limit is stated plainly.
- **d**: re-confirmed (16.2, 16.3).
- **e**: findings below.
- **f**: re-confirmed (16.5; every supervised release needs `--ease`).
- **g**: affected by C13-1.
- **h**: re-confirmed (16.7).

Coverage by construction (verified against `grep .route(`):
- The address table covers every first-time page: `/`, `/signup`, `/login`, the forgot page, `/plans`, `/checkout/{plan}`, `/checkout/return`, `/pay/test/...`, `/activate`, `/setup` and `/setup/reveal`, `/onboarding*`, `/my`, `/c/...`, `/feedback` and `/account/feedback`.
- Correctly outside it: `/webhooks/payments` (not a page, and payment is class D anyway), `/learn`, `/logout` and `/md/...` (the private site).
- Every "Known content" name exists in the file named: `plans_page`, `setup_page`, `device_instructions`, `next_step_panel`, `NextStep`, `slot_line_with`, `refreshed_container`, `no_container_redirect` and the rest.
- The residual risk (a region classed wrongly, none left out) is stated, with its defences: reviewer sampling, the owner's list, watched tests and setup measures (lines 1404, 1428-1432).
- A wording change inside an existing slot or function, or a new entry under an existing prefix, still works in the loop (verified by the matching rule, line 1407).

- **C13-1 | Major | The first switch-on that every new device needs happens on `/app`, which the design classes `not-first-time`. "A device that works" is also measured before the device works.**
  - Evidence (verified in code):
    - Onboarding step 3 only explains the switches, says every switch starts off, and ends with the button "Go to the dashboard" (`views.rs` onboarding_page, about lines 396-408).
    - The connection is allowed only after "Enable egress" on a dashboard notice (`views.rs:514`, `/app/notices/{id}/{action}` at `handlers.rs:1007`). `HELP_BODY` (`content.rs`): "Nothing loads after I set the proxy. That is expected the first time… Open your dashboard… choose 'Enable egress'."
    - In the design, 16.1 lists "use the switches" as not first-time, the table has no `/app`, and WO-13's PASS requires `dashboard` to be `not-first-time`. So a loop change that adds a step or a word to the first enable gets no "makes a first-time task harder" mark and needs no `--ease`. The 10 for part e forbids that.
    - Inference from the `ONB-2-WAITING` text ("the box will notice the connection class and refuse it… until you switch it on"): `setup_done_at`, defined as "that is a device that works" (line 145), is set on a connection that was refused. So the measures of part g count setups that do not browse yet.
  - Smallest fix: add the first enable on `/app` (`notice_action`, the notice part of `dashboard`, and the `DASH-NOTICES-` wording) to "set up a device". Then either set `setup_done_at` at the first allowed connection, or reword its meaning and the measure.
- **C13-2 | Major | The loop cannot build a change that adds or renames a customer-facing function. The design does not say so; it offers a remedy that cannot work.**
  - Evidence (verified in design text): line 1420 says "the owner either has the map updated by supervised work and retries". But a map line for a function that does not exist yet fails the check ("or if the map names one that does not exist", line 1403). The added function exists only in the loop's change, so no supervised map update can come first, and a retried change fails again.
  - A failed change can only go back to `approved` or to `rejected` (line 353). `supervised` is reachable only from `needs-ruling` (line 345). So in practice the change is rejected, and its items are sent "Not planned" even when the owner then does the work under supervision.
  - It is realistic: adding a small helper function is ordinary in a class B layout change, and WO-16b uses exactly this as a fixture.
  - Smallest fix: state the limit plainly ("the loop builds changes inside existing functions and slot prefixes only; anything else is supervised"). Allow `review-failed`/`build-failed` → `supervised` by `change-supervise` for this one reason, so the items stay "Planned". Tell the build prompt not to add functions in the covered files.
- **C13-3 | Minor | The classification rule leaves three details to the WO-13 builder, each safe to settle.**
  - Whether helpers called by a page's handler count as "handles" the page: `store.rs` has 62 functions, `adapters.rs` 105, `auth.rs` 15.
  - How two functions with the same name in one file are told apart, given that the map format is "file, function name": 21 such names, e.g. `adapters.rs` `create_checkout_session` and `provision` appear twice (verified).
  - What counts as a "function" in the site's JS (`render.js`, `handlers.js`) for the parser that is otherwise built for Rust.
  - Smallest fix: one sentence each. Suggested: callees count; one line per name carries the union of classes; JS functions are top-level named functions and `const` arrow functions.

### Round-11 findings confirmed fixed (verified in text)
- C10 minor (`staged` → `rolled-back`): fixed, line 351.
- C12 minor (WO-15a batch mark for `unknown`): fixed. There is no batch-time mark (D 21 C12-1), and WO-15a's PASS marks only by `TASK`/`STEPS`/new words.
- C13 major (`start.rs`, `NOTICE-` and other code outside the map): fixed by the completeness rule. Everything is now classified (lines 1360-1406), with `start.rs` and `NOTICE-` named.
- C13 minor (`layout` versus "unlisted = unknown"): fixed. `every-page` is a class and WO-13's PASS expects it for `layout`.
- C13 minor (`START-`): fixed. It is classed with sign up, and `content.rs:121` confirms it is the start page.

### Not checked
- I ran nothing (read-only, per the task). I did not run the `claude` flags, `path-tasks` or the gate.
- I did not read `render.js`, `md-hosting`, the acceptance steps, `contracts/`, the routing policy or the conversion plan in full for this round. C8/C9 rest on unchanged text that earlier rounds verified.
- `codegraph` was not used because it hangs on this host (OP_RULES fallback recorded). I used Graphify-free direct reads because the inputs were a few named files.
- Function counts are by regex (`fn` at line start), so they are approximate.
