<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 18 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 9.0 | 0 | 1 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.0 | 0 | 1 | 0 |
| C13 Customer ease of use | 9.6 | 0 | 0 | 2 |

Three of my seven criteria fail the 9.8 pass mark: C7, C12 and C13. C7-1, C10-1 and C12-1 come from one under-defined sentence in D 7.1, and one fix closes all three. I count that cause in more than one criterion, as round 17 did for C5 and C6. If you rule that out, C12 would be 9.8 and C10 10.0, and C7 would still fail.

### C7 Closing the loop
C7-1 | Major | The new "close holds" step is only half defined. Builders would produce different customer-visible results, or would have to stop and ask. | Evidence (verified):
- (a) The held "What's new" line has no defined way to reach the page. D 7.1 (lines 490-493) only says close "leaves its line out of 'What's new' ... and finishes for them when the owner runs `feedback-close <tag> --confirm`". It never says whether the line is published at `--confirm`. If it is, D 4.4 (line 170) blocks it: `PUT /ops/releases/{tag}` with "Same tag, different body: 409". No second entry name (like the `<tag>-all` entry of D 11.6) and no heading is defined.
- (b) The hold contradicts the close order. D 11.3 step 8 (line 1023) says "mark the changes `live`" first, then sends "the status and text that section 6.4 now gives". With the change `live`, D 6.4 row 5 gives `released`, not "Planned". Nothing says the held change stays `staged` or is exempt.
- (c) The meaning of `--confirm` is undefined. It could be the owner's override, or a re-check that refuses while the published text still exists.
- (d) It is undefined whether `--confirm` is safe to repeat.

Under work orders section 1 ESCALATE ("the design is silent on something a user or operator can observe") this forces a stop. Showing "Planned" during the hold is truthful: it tells less than the truth, which C7 allows, and nothing else contradicts it. | Smallest fix: one paragraph in D 7.1 or 11.3 step 8:
- the held change stays `staged` and is skipped by "mark live";
- `--confirm` is the owner's word whatever the slot shows, and is safe to repeat;
- at `--confirm` the change goes `live`, its items get `reply_released`, and its line goes out as entry `<tag>-<n>` with a fixed, plain-checked heading, or is stated to stay out.

No other C7 issue. The withdrawal, rollback and `released_new` paths are unchanged and sound (verified: D 11.4 lines 1039-1045, D 6.4).

### C8 Security
No findings (verified):
- `published_slots` carries names only (D 4.4, line 174).
- `SLOTS:` is a brief field, so the brief check of D 7.1 covers it.
- `--confirm` is an owner command under the one lock. No session can write the loop home (D 8).

### C9 Privacy and the nine rules
No findings (verified): revision 19 adds only slot names. They are not personal data, and the D 9.3 table is unaffected.

### C10 Resilience and operation
The D 6.3 state table I built (verified):

| State | Event | Next state |
|---|---|---|
| `candidate-running` | candidate finishes | `candidate-ready` |
| `candidate-running` | candidate fails | `candidate-failed` |
| `candidate-running` | staging failure traced to one change (11.2 step 8) | `superseded` |
| `candidate-failed` | `release resume` | `candidate-running` |
| `candidate-failed` | `release-reject` | `rejected` |
| `candidate-ready` | `release-approve` | `approved` |
| `candidate-ready` | `release-reject` | `rejected` |
| `candidate-ready` | `live` moves | `candidate-failed` ("base moved") |
| `approved` | `release promote` | `promoting` |
| `approved` | `release-reject` | `rejected` |
| `approved` | `live` moves | `candidate-failed` ("base moved") |
| `promoting` | load, precheck, wait or backup fails, or automatic rollback | `promote-failed` |
| `promoting` | automatic rollback stops | `rollback-stopped` |
| `promoting` | deploy verified | `closing` |
| `closing` | close done | `live` |
| `closing` | rollback | `rolled-back` or `rollback-stopped` (pending sends cancelled) |
| `live` | rollback | `rolled-back` or `rollback-stopped` |
| `rollback-stopped` | `rollback`, `rollback --force` or `release resume` completes | `promote-failed` or `rolled-back` |
| `promote-failed` | `release promote` again | `promoting` |
| `promote-failed` | `release-reject` | `rejected` |
| `superseded`, `rejected`, `rolled-back` | none | Terminal. `superseded` cannot be resumed or rejected and is untouched when `live` moves. |

`superseded` is consistent across D 6.3, 10 items 2c and 8, 11.2 step 8, WO-13, WO-17c and WO-17e (verified). Every D 12 row has an end state. Row 13 is openly "the one failure with no automatic end".

C10-1 | Minor | The release's state during a held close is not defined, and `loop-status` does not show the pending `--confirm`. If it stays `closing`, D 6.3 resends close steps "at each tick until done". D 10 item 8 also refuses supervised candidates while a set's release is not `live`, and the set's worktree removal (last close step) may wait. So a held close could silently block later work. If it is `live`, nothing lists the open owner action. | D 6.3 lines 361-366; D 7.1 lines 490-493; D 10 item 8 (line 892) | Smallest fix: D 6.3 says the release goes `live` with the held change recorded as "held for --confirm", and `loop-status` lists it. Or it stays `closing` with that reason, and item 8 and set closing state what applies.

### C11 Measurement and learning
No findings (verified). `superseded` is history; withdrawals are still counted from change history (D 13).

### C12 Executability
C12-1 | Major (same cause as C7-1) | WO-17d's acceptance line "finishes for them on `feedback-close <tag> --confirm`" cannot be built or tested without a design decision. The order's SPEC cites D 6.3, 6.4, 7.2, 10, 11.3, 16.4 and 16.5, but not D 7.1, which is the only place the hold and the `release-approve` re-check are described. | Work orders line 368 (SPEC), line 370 (PASS) | Smallest fix: the C7-1 paragraph, plus "D 7.1 (the published-text check at approval and close)" in WO-17d's SPEC.

Orders I walked through:
- **WO-13 (schemas, launcher, canary):** the batch schema carries `SLOTS:` and the release schema `superseded`. FILES are new; FACTS are as in round 17.
- **WO-13b (first-time-task map):** I spot-checked its FACTS and they are true (verified): `content.rs:121` START, `:132` NOTICES, `:148` FORGOT_BODY, `:151` SLOTS, `:476` slot_line; `store.rs:195` SEED_PLANS; `handlers.rs:609`, `:717`, `:742`; `proxy.rs:39` and `:376-381`; 17 portal files besides `tests.rs`; MESSAGES, STARTS_OFF, NEVER_SOLD and DEVICE_KIND_LABELS in box.js, fixed.js and render.js. My rough count of site functions was 93 against the stated 92; my pattern probably also caught a nested function, so this is not a deduction. `path-tasks --slots` and `--new-words` match D 16.4.
- **WO-15a (propose and checks):** `SLOTS:` missing fails; the published-text mark is tested.
- **WO-16b (review):** the `SLOTS:` mismatch is tested in one direction only, which is enough as an example. It is a large order, as in earlier rounds; I make no deduction.
- **WO-17c (candidate):** `superseded`, `set-park` during rebuild and the supervised candidate are tested.
- **WO-17e (rollback, reject, resume):** `superseded` refusals are tested.
- **WO-17d (approval, promote, close):** see C12-1.
- **WO-06 (What's new, setup question):** line facts `handlers.rs:609`, `:717`, `:742` are true.

Nothing is used before it is built. Dependencies are explicit.

### C13 Customer ease of use
Parts a, b, c, d, f, g and h re-confirmed, no change since round 17 (verified): D 16.1, 16.3 and 4.2, 16.2, 16.5, 13 and 16.6, 16.7.

Part (e): `SLOTS:` is consistent across D 7.1, D 16.4, WO-13, WO-13b, WO-15a and WO-16b (verified). The word definition can be implemented for maud: attribute literals follow `=`, page text is body literals, and the portal uses maud 0.27 (verified, `Cargo.toml:36`). For JavaScript string concatenation it can be implemented conservatively, with the false positives the design accepts.

C13-1 | Minor | The definition leaves out attribute values. That drops text customers do see or hear: `placeholder`, button `value`, `alt`, `title`, `aria-label`, `hx-confirm`. This contradicts the stated aim "rather than miss a word". Covered files hold such text (verified):
- `shop.rs:616` `placeholder="XXXX-XXXX-XXXX"`, `:701` `placeholder="tracking reference (optional)"`;
- `render.js:313` `hx-confirm="Remove this device from your list?"`;
- `render.js:231`, `:369` `aria-label`.

So a word a build session adds there without the brief saying so escapes the program list; only the review session would catch it. | D 16.4 lines 1413-1417 | Smallest fix: count the values of `placeholder`, `title`, `alt`, `aria-label`, `hx-confirm` and submit-button `value` as text.

C13-2 | Minor | "The owner must approve it once" has no way to happen. `--approve-harder` "covers the words listed in the approved brief and no others". That list is computed by program from `TEXT`. A false positive found only in the diff (a new slot key, route or JSON-key literal) can never be on it, so `change-retry --approve-harder` rebuilds and fails again. In practice the only exits are reject or supervise. The system stays safe, because the change is never built, but the stated cost is wrong. | D 16.4 lines 1409-1417; D 7.1 lines 519-521 | Smallest fix: let `change-retry <id> --approve-harder` show the words the failed review listed and record the owner's approval of exactly those. Or state that such a change goes to supervised work.

### Round-17 findings
- **C7, published-text mark:** the check now runs at approval and at close (D 7.1). Fixed, but the fix introduced C7-1.
- **C10, "change withdrawn":** fixed. D 6.3 and 11.2 step 8 agree on `superseded`, which is terminal and refused by `release resume` and `release-reject`.
- **C12, no slot field:** fixed by `SLOTS:` and `path-tasks --slots`.
- **C13, approve-harder scope:** fixed (only the brief's words).
- **C13, "word" undefined:** defined now, but the definition introduced C13-1 and C13-2.

### What I could not check
- I did not open the owner's routing policy sections 3, 7 and 8. I relied on the common fields in work orders section 1, unchanged since round 17.
- I did not run any parser, cargo or script (read-only task).
- That the false-positive rate of the word definition is acceptable is inference. So is the realism of C7-1: the window runs from release approval to close, and in it the owner must publish a text for that slot.
- `codegraph` and `graphify` were not used: `codegraph` hangs on this host, as the task says, and this was a document read plus a few targeted reads of code and greps.
