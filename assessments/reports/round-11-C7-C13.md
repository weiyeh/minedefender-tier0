<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 11 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.8 | 0 | 0 | 1 |
| C13 Customer ease of use | 8.6 | 0 | 1 | 2 |

C13 fails the 9.8 pass mark. Everything else passes.

### C7, C8, C9, C11 (no findings)
- C7: I re-walked 6.4 against the new 11.4 text. The user-visible status stays truthful. While a release is `rollback-stopped` its close is not undone, so users keep the status they last had, and production still runs that release until the rollback goes through. One gap: 11.4 does not say whether the close is undone before or after the `up` step. I am not deducting for it because 6.3 keeps the release in maintenance and only the owner can move it on (inference).
- C8: `rollback --force` appears only in 6.3 as an owner choice. Promote's automatic rollback never passes `--force`. No session has a shell; the build session may run only `gate-sandbox` (8.1). The tick never runs a rollback. Verified in the text.
- C9, C11: revision 12 does not change these sections. I found nothing new.

### C10
C10-1 | Minor | 6.2 and 11.4 disagree about whether a `staged` change can go straight to `rolled-back`. | 6.2, row `staged`: the next states are `live`, `withdrawn` or `supervised` only. 11.4 (lines 997-998): "once close has begun, whatever step it had reached, they end `rolled-back` (or `supervised`), never `staged`". Close's first step is "mark the changes `live`" (11.3 step 8). So if close is interrupted before that step and then rolled back, the change moves `staged` → `rolled-back`, and 6.2 does not allow that move. A builder who writes transition checks from the 6.2 table will hit this. | Add to the `staged` row: "`rolled-back` or `supervised`, by `rollback` once close has begun (11.4)".

Checked and true (verified in the text):
- Every row of section 12 has an end state.
- Row 13 says `rollback-stopped` is the one failure with no automatic end.
- 6.3 `rollback-stopped` (which commands it accepts, and that it becomes `promote-failed` or `rolled-back` when the rollback completes) agrees with 11.4 and row 13.
- `promote-failed` with the changes staying `staged` now reads the same in 6.3, 11.4 and the WO-17e PASS.
- A supervised candidate is refused while a set's release is `rollback-stopped` (10 item 8: "not yet live, rejected or rolled-back").

### C12
C12-1 | Minor | WO-15a cannot build the batch mark for `unknown` regions as specified. | D 16.4 "Fail closed": a change with an `unknown` region "is marked in the batch". But `unknown` is defined by "a changed line … in a function or slot the map does not list", and the batch is written before any diff exists. WO-15a's PASS changes this to "a change whose likely files include an `unknown` region", yet the batch holds only file names (D 7.1 table 1, "files likely touched"), and a file is not a region. The builder has to decide what earns the mark, and the owner sees the result. | In 16.4, say the batch marks a change whose likely files include any file covered by the fail-closed rule that has unclassified functions (or drop the batch mark), and keep the binding check at review and release, where the diff exists.

Checked and true:
- WO-13 FILES now lists `scripts/test-regions.py` and `scripts/loop-install.sh` as extensions. Neither WO-03b nor WO-10 (WO-13's parallel group) touches them, and WO-11 and WO-12 come in earlier groups. The round-10 finding is fixed (verified).
- I checked every parallel group's FILES lists against each other. No two orders in a group share a file, and only one order per group adds acceptance steps (WO-10; WO-04a; WO-06) (verified).
- The dependency table matches the parallel groups line for all 30 orders (verified).
- Line references spot-checked and true: `content.rs:151` and `:476`; 29 slot prefixes (12 named plus 17 others); `handlers.rs:44` (CSRF check), `:609` (`verify_state`), `:649-672` (onboarding step); `private.rs:355/378/387`; `views.rs:49` and `:101-105`; `error.rs:118`; `store.rs:25`, `:35`, `:406`; hosting `docker.rs:116` and `tests.rs:1812`; `http.rs:438-452`; compose `depends_on` at 345-355; `render.js` 359-385; `#[cfg(test)]` count 42; `migrations.rs` forbidden words (verified).
- Two small imprecisions, not deducted: `scripts/path-tasks.sh` is not marked "new", though the builder obviously creates it; and "router assembled at 1019-1025" points at the `.merge` lines while the route list starts at line 988.
- WO-13 is large (about 30 files plus about 12 real sessions). It likely needs one handover, which the BUDGET row allows. Not clearly beyond that, so not deducted (inference).

### C13 (part by part)
Parts a, b, c, d, f (process), g and h are unchanged from round 10 and sound. For c, the limit for users who never come back to the portal is stated openly. Part e, and through it part f's trigger for watched tests, carry the findings below.

C13-1 | MAJOR | The path map still misses first-time-task code and wording outside the five covered files, so a change that makes setup harder can pass every program check. | `crates/md-portal/src/start.rs` holds:
- `setup_page` (start.rs:421, the "Set up a device" page);
- `device_instructions` (start.rs:404, the hard-coded per-device steps, shared with onboarding step 1, views.rs:384);
- `next_step_panel` and `NextStep::sentence` and `buttons` (start.rs:195-215, the sign-up → plan → activate → onboarding guidance, shown on `/` and `/plans`, views.rs:157);
- the built-in text of the `varies` slots (`START-HERO-*`, `NEXT-STEP-BODY`), so that wording is not in any `content.rs` slot entry.

start.rs is not in the 16.4 table. It is also not in the fail-closed file list ("handlers.rs, private.rs, views.rs, content.rs or feedback.rs"). A diff that adds a step to `device_instructions` with `TASK: none` therefore gets no task and is not `unknown`. No "makes a first-time task harder" mark, no review-fail by program, and no `--ease` at release (16.5 relies on the same map).

Separately, the `NOTICE-` slots appear on the Log in and Plans pages (content.rs:132, "System messages (Plans, Log in, Account)"; views.rs:156 and :165-181). The design classes every unnamed prefix as `not-first-time` in advance, so rewording a sign-in or pay message escapes the same way.

"What remains" names none of this. The round-10 major is only partly fixed. | Add `start.rs` to the fail-closed file list and map `setup_page` and `device_instructions` to "set up a device". Map `next_step_panel` and `NextStep` to the tasks of their stages, or mark them as shared helpers that count as first-time. Have WO-13 classify every prefix by where its slots are shown, not only the named ones (so `NOTICE-` gets "sign in, pay"). Add a WO-13 PASS line: a diff inside `device_instructions` prints "set up a device".

C13-2 | Minor | The rule for unlisted functions in covered files contradicts WO-13's PASS. | D 16.4 says any changed line in a covered file "in a function … the map does not list at all … gives the task `unknown`", and also says "Shared code such as `layout` and `slot_line` is not in the map". `layout` is at views.rs:49 and `slot_line` at content.rs:476, both in covered files, so by the rule they are `unknown`. WO-13's PASS requires "nothing for a diff inside `layout`". Read literally, every other existing function (`dashboard`, `account`, `admin`, and others) is also `unknown`. The design never tells WO-13 to classify existing non-first-time functions, as it does for prefixes. A builder can settle it by mirroring the prefix rule, but the text conflicts. | "WO-13 lists every other function of the covered files, `layout` and `slot_line` included, as `not-first-time`."

C13-3 | Minor | `START-` is mapped to "set up a device", but it is the landing page. | content.rs:121: `const START: &str = "Start page /"`. All 34 `START-` slots are on `/`, and none is shown on a setup page. A landing-page rewording correctly briefed `TASK: none` would be review-failed by program. The error is conservative, and WO-13's "confirms each prefix" step should catch it, but the design states the mapping as checked. | Drop `START-` from the setup prefixes, or map it as the landing page that leads into sign-up.

Realistic changes probed:
- Rewording an `ONB-` slot: gives "set up a device", and is review-failed if `TASK: none` (WO-16b PASS covers this). Correct.
- Rewording a `DASH-` slot: `not-first-time`. Defensible: the dashboard is "use the switches" under 16.1. `DASH-WAIT` (the page shown while the container is created) is borderline. No deduction.
- A new slot added under `SETUP-` or `ONB-`: matched by prefix. Correct. A new prefix: `unknown` by fail-closed. Correct.
- A new function in `views.rs`: `unknown`. Correct, apart from the C13-2 wording.
- A change in `start.rs`: invisible (C13-1). Wrong outcome possible.
- A change in `shop.rs`: it serves `/localdefender`, `/order`, `/account/order` and `/account/transfer`, none of them first-time tasks under 16.1. No task is the right outcome.
- `render.js` (the private site, "open the private site", not a first-time task): no task. Fine. The device and site reach rule (11.2 step 9) covers its release.
- `refreshed_container` and `no_container_redirect` exist (handlers.rs:558, 573). All 20 mapped handler and view functions exist, and all 12 named prefixes exist (verified).
- "Fail closed" on a renamed function or prefix is buildable through `test-regions.py`'s function bounds (verified in the text).

### Round-10 findings
- C10 minor ("stay staged" vs "never staged"): fixed. 6.3, 11.4 and WO-17e now agree (verified). A new, smaller inconsistency with 6.2 is C10-1.
- C12 minor (WO-13 extending files owned by earlier orders without listing them): fixed (verified).
- C13 major: partly fixed. Slot prefixes are added, a renamed or missing mapped name is now an error, and new functions in the five files become `unknown` (verified). Code and wording in `start.rs`, and `NOTICE-` on the sign-in and pay pages, are still invisible and not listed under "What remains" (C13-1).

### Could not check
I ran no code (read-only task). Whether `test-regions.py` can find slot-entry bounds in `content.rs` (each entry is a single call line, so it looks easy) is inference. I did not open the owner's routing-policy files under `/opt/git/secret-tech/prompts/` beyond what the work orders quote. Section 1 of the work orders cites them by reference, as the policy allows.
