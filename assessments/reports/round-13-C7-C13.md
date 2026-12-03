<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 13 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.8 | 0 | 0 | 1 |
| C13 Customer ease of use | 8.8 | 0 | 1 | 1 |

Overall: C13 fails the 9.8 pass mark. C10 and C12 pass, each with one minor.

### C7: 10.0, no findings
The status derivation (D 6.4), "Released" only while live (6.4 rows 4 and 5, 9.4) and rollback texts (11.4) are unchanged from round 12. I re-read them and found no regression (verified, text).

### C8: 10.0, no findings
- `map-sync` is pinned. It runs after tree-check (D 16.4, 8.5 exception). It only adds `unclassified` lines and removes dead ones, and never changes an existing class. A session gains no write path to the map (verified, text).
- Renaming or removing a first-time function: the change itself is still caught, because the region in the parent counts as touched (WO-16b PASS case). Afterwards the new name is `unclassified`, so it no longer constrains TASK but still needs `--ease` at release. The design states this ("A helper the loop adds is unclassified...").
- Hiding a function from the parser (a macro, a closure) would make `map-sync` drop its line entirely, which contradicts "none can be left out". This is inference only: it is not shown to be possible, and review checks "nothing outside the brief". The effect is on ease-of-use control, not on a C8 property (no action, token or secret). Not deducted.

### C9: 10.0, no findings
The four setup fields are consistent everywhere (verified):
- In the export: D 4.2 export row, WO-04b SPEC.
- In the nine-rules table: 9.4 "four fields ... in the export and are sent to the loop only as counts".
- In `/ops/status`: `setup` holds counts and a median only (4.4), with the WO-05a fixture.
- In 16.6.

The two "question shown" timestamps are not in the export. They are no change from round 12 and not deducted.

### C10: 9.8
- C10-1 | Minor | A `map-sync` failure has no defined outcome. If the parser cannot read what the session wrote, or the script errors, the change has no stated state and nobody knows whether the second build session applies. D 16.4, 8.2, 10 items 3 and 4, and 12 row 8 cover tree-check and gate failures only. | D 16.4 "Keeping it complete"; 12 row 8; WO-16a SPEC and PASS (no case). | Add to 16.4 and row 8: "`map-sync` fails → `build-failed` with the reason, branch reset".
- Unclassified backlog if nobody ever classifies: the regions stay safe (treated as first-time at release, so every release needs `--ease`), and `loop-status` shows the count (WO-18 PASS). The outcome is defined, so not deducted.
- D 6.2 now allows `change-supervise` from the failed states. That agrees with 6.4 row 3 and WO-15b. Row 8 of section 12 is only a summary.

### C11: 10.0, no findings
- Section 13 "Setup finished" now reads "connected and had its first connection switched on". This matches 4.2, 4.4 and 16.6.
- The source for each measure is unchanged.
- The C13-2 problem (below) skews the inputs to one measure; that is scored under C13 part g.

### C12: 9.8
- C12-1 | Minor | 16.4 "Matching" says "The map is read from the commit being examined". Since revision 14, `map-sync` removes a removed or renamed region's line in that same commit. So a region found in the parent has no class in that map.
  - Read literally, every loop change that renames or removes any region, even a `not-first-time` helper, ends `review-failed` with "path map error".
  - WO-16b's rename case passes only by that accident.
  - The intent ("so a removed or renamed region counts as touched") shows the safe reading: classify parent-side regions from the parent's map. A builder could settle it, so Minor, not Major.
  - Evidence: D 16.4 "Matching" and "Keeping it complete"; WO-13b PASS "counts a removed function as touched"; WO-16b PASS rename case.
  - Smallest fix: "a region found in the parent is classed by the parent's map".
- I ran the orders in my head: WO-13, 13b, 04a, 05a, 06, 16a, 16b, 15a and 17d.
  - FILES are real or marked new. ops.rs and feedback.rs are new; section 1 "Path map" adds the map to FILES.
  - Dependencies: every order that needs `path-tasks`, `map-sync` or `customer-words` comes after 13b, directly or transitively (04a lists 13b; 15a, 16a, 16b, 17c, 17d, 17e and 18 get it through 14 → 05b → ... → 04a).
  - Parallel groups: no group has two map-updating orders. {05b, 07} and {06, 08, 14} each have one portal order. No group has two orders adding step files (verified, groups line).
- FACTS spot-checked (verified):

| FACT | Found |
|---|---|
| About 530 functions | 532 matched by grep, excluding tests.rs |
| 21 function names occur twice in one file | 21 |
| 29 slot prefixes | 29 |
| `content.rs:151` | `SLOTS` |
| `content.rs:476` | `slot_line` |
| `content.rs:121` | `START` |
| `content.rs:132` | `NOTICES` |
| `start.rs:152` | `enum NextStep` |
| `next_step_panel` | :270 |
| `device_instructions` | :404 |
| `setup_page` | :421 |
| `handlers.rs:742` | doc line of `notice_action` (function at 743) |
| `verify_state` | :609 |
| Callers of `verify_state` in `private.rs` | 355, 378, 387 |
| Router merges | 1019 to 1025 |
| `layout` | 30 callers |
| `check_csrf` | :44 |
| `error.rs:118` | the `/login?next=` redirect |

- WO-13b size: about 260 of the 532 functions fall into whole-file `*` files. About 270 remain to classify, plus 3 scripts, a parser extension and 2 script extensions. That is tight for 40+8 calls, but not clearly beyond one handover. Not deducted (inference).
- Design 16.4 says "about 500" functions while WO-13b says "about 530". Trivial, not deducted.

### C13: 8.8 (score part by part)
- a: 16.1 reference user; met.
- b: 16.3; met.
- c: new-answer link; the no-email limit is stated.
- d: 16.2 `plain-check`; met.
- f: 16.5 `--ease` with the owner's statement; unchanged.
- h: 16.7; met.

**C13-1 | Major | part e.** For mixed-class regions (first-time task plus `not-first-time`), `every-page` regions and `unclassified` regions, TASK is unconstrained. The "makes a first-time task harder" mark and `--approve-harder` only fire when the brief's TASK is a first-time task. So a change that makes the first switch-on harder can be built with no program flag and no explicit owner decision that it is harder.
- Evidence:
  - D 16.4 "Rule at review": "unless every such region also carries `not-first-time`, in which case `TASK` may be anything".
  - D 16.4 rule: the mark applies only "If the task is a first-time task".
  - WO-16b PASS: "one inside `dashboard` with `TASK: none` ... pass the program check".
  - D 16.4 claims "The loop cannot make sign-up or setup harder by accident".
  - The "What remains" list covers misclassification, `unclassified` and STEPS miscounts, but not this.
- The three cases you asked about:

| Case | Program check at review | Harder mark / `--approve-harder` | `--ease` at release |
|---|---|---|---|
| (1) Confirmation step added in `notice_action`, `TASK: none` | Passes | Not reachable | Required; only the review AI's "is TASK right" stands in between |
| (2) Helper in `views.rs` called from `signup_page` | TASK must be "sign up" | Reachable through STEPS or program NEW WORDS | Required |
| (2) Same helper called from `layout` instead | No constraint | Not reachable | Required |
| (3) Rewording a `DASH-NOTICES-` slot with `TASK: none` | Passes | Not reachable (NEW WORDS is computed but not acted on) | Required |

  In case 3, `plain-check` on TEXT still applies.
- The 10 for part e ("cannot be built without the owner deciding so explicitly") is not met for the dashboard, notices and every-page regions. The owner approves the brief and gives `--ease`, but is never told a step was added. The gap is narrow, and it is not stated.
- Smallest fix: when a diff touches a mixed or `every-page` region, the review also counts STEPS and choices for each first-time task that region carries. Any addition fails the change unless it was approved with `--approve-harder`. Or at minimum, list this residual and its defences under "What remains".

**C13-2 | Minor | part g.** "Switches a connection on from a notice" is not quite "a device that works", and the code shows two problems (verified):
- `notice_action` accepts `enable_egress` and `enable_capture`. Capture alone tunnels nothing (contracts/I1 README:40-41: egress on means the connection is tunnelled). So an Enable capture click would set `setup_done_at` for a device that cannot browse.
- The dashboard's switchboard (`switch_toggle`, `/app/switch/{class}`, views.rs:526-540) can also turn egress on. A first switch-on made there never sets `setup_done_at`, so the measure undercounts.
- A builder can settle this safely. Smallest fix: "the first time, after `connected_at`, that egress is switched on, from a notice (`enable_egress`) or the switchboard".

Is "Setup finished" now a device that can browse? Mostly yes; the two exceptions above.

### Round-12 findings
- C12 Major (WO-16b PASS unreachable): fixed by `map-sync` (D 16.4; WO-16a PASS: a helper gives one `unclassified` line). Verified, text.
- C12 Major (orders after the map never update it): fixed by section 1 "Path map", WO-04a FILES and WO-13b FACTS. Verified.
- C12 Minor (WO-13 size): fixed by the split into WO-13 and WO-13b.
- C13 Major 1 (`/app` classed `not-first-time`; `setup_done_at`):
  - Class: fixed; the dashboard and `notice_action` are now "set up a device, not-first-time".
  - `setup_done_at`: fixed, now after `connected_at`, apart from C13-2.
  - New: the mixed class lets TASK escape the harder mark (C13-1).
- C13 Major 2 (helpers could not be built): fixed by `unclassified` and `map-sync`.
- C13 Minor (callees, same-name functions, JavaScript regions): fixed in 16.4 "Format" and the rule.

### Not checked
- Whether the pinned parser can bound every Rust and JavaScript construct. C8 note and C13 "none can be left out" are inference.
- The real tool-call cost of WO-13b.
- mgmt runtime behaviour.
- C7 and C11 beyond the passages named above.
- No code was run.
- Overlapping slot prefixes (`slot:DASH-` against `slot:DASH-NOTICES-`) have no stated precedence. With the design's known content this makes no observable difference, so not deducted.
