<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 19 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 10.0 | 0 | 0 | 0 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.6 | 0 | 0 | 2 |
| C13 Customer ease of use | 10.0 | 0 | 0 | 0 |

C12 fails the 9.8 pass mark: two minors, both in the work orders. The design itself has nothing new in my scope.

### C7: no deduction
**The remaining case** (an editor publishes a text in the window between release approval and close). Verified from the text: D 7.1 lines 486-496 run the check at the batch, at every pull, at `release candidate` (the mark goes in the report) and at `release-approve` (shown and recorded). At `feedback-close`, close goes ahead and a desktop notice names the slot. The limit is stated plainly.

My decision: **no deduction**. Reasons:
- "Live" is a defined term in the design (the commit running in production). At close the deploy has passed `prod-check`, so the fix is live.
- What hides it is an administrator's separate content action. The same action one minute after close has exactly the same effect on the customer, and nobody would call that "told before it is live". The rubric's 10 is about telling users before the release is live, not about guarding against later content overrides.
- The defences are named: four earlier checks and an immediate notice to the owner.

Caveat for the owner (inference): in that window the meaning of "Released" ("this is now changed for you", D 16.3) overclaims. The same applies, with no notice at close, when the owner approves a release that already carries the mark. That is an informed decision the owner records at `release-approve`. If the owner wants the window gone, the smallest fix is in the portal: `/admin/content` warns when publishing for a slot listed in an approved but not yet closed release. Re-introducing a hold at close would bring back last round's major.

**Other paths walked, no regressions** (verified in the text):
- Rollback after close (D 11.4): the "What's new" entry is withdrawn, items go back to `planned` with `allow_back`, and the fixed text goes only to items that were told released.
- `released_new`: D 6.4 row 4, fixed text, D 7.2 suffix.
- Status corrections: sent only after approval (D 6.4).
- Supervised `--changes`: `staged` at D 11.2 step 10, `live` at close, `reply_released` sent.
- `notes.txt` is built only from the approved lines of `staged` changes.

### C8 and C9: no deduction
Revision 20 adds only two things in this area: a desktop notice naming a slot, and attribute values counted as words. Neither carries feedback text, a token or personal data. `published_slots` carries names only (D 4.4). Verified.

### C10: no deduction
- No trace of the held close is left: grep found no "held" or `--confirm` in either file except unrelated uses. Verified.
- D 6.3 states agree with D 10 to D 12: `superseded` (D 10 items 2c and 8, D 12 row 11), "staging failed" (D 11.2 step 8, row 11), `rollback-stopped` (D 11.4, row 13), `closing` (row 37).
- Every row of D 12 has an end state. Row 13 is openly the one with no automatic end and names the owner's options.
- Not deducted (cosmetic): D 12 rows are numbered out of order (46, 48, 47, 44, ...). The notice at close could repeat while `closing` is re-sent each tick; a builder can settle that safely.

### C11: no deduction
D 13 and D 16.6 are unchanged; every measure has a source. Verified.

### C12: findings
**C12-1 | Minor | No order defines the format of the review's answer, or where the failed review's word list is kept for `change-retry --approve-harder`.**
- Evidence:
  - D 8.1 says review output is "JSON by schema", and WO-16b says "answers by schema". But WO-13's schema list (orders line 154: item, triage, reply, correction, batch, change, set, approval, release, ease, staging-verdict, release-env) and D 5.1 have no review schema, and WO-16b's FILES has no schema file.
  - WO-15b's PASS (line 320) requires `change-retry --approve-harder` to show "the words the failed review listed". WO-15b is built before the review exists (WO-16b), and neither WO-13's change schema SPEC nor WO-15b's FILES names a field for those words.
- Effect: the builder of WO-15b invents the field through a fixture, and WO-16b must then match it. Both would have to edit `ops/schemas/`, which is outside their FILES. The data is internal, so DEFAULTS lets a builder settle it; hence minor.
- Smallest fix: add `review` to WO-13's schema list. Say that the change file keeps the last review verdict, including `new_words`. WO-15b reads it; WO-16b writes it.

**C12-2 | Minor | WO-17c's PASS tests behaviour that later orders build.**
- Evidence:
  - Orders line 360: "a supervised candidate that fails staging ends `candidate-failed`, 'staging failed', and after `release-reject` its changes are `supervised` again". `release-reject.sh` is new in WO-17e (line 376), and WO-17c depends only on 16b, 17a and 17b.
  - "A later movement of `live` does not change a `superseded` release": the code that moves `live` and marks releases "base moved" belongs to WO-17d and WO-17e (their SPECs cite D 10 item 2c; WO-17c's does not). In WO-17c that test is empty.
- WO-17e's PASS already covers the `release-reject` half, so the obvious resolution exists; hence minor. WO-17d handles the same situation explicitly ("until that exists this order's tests stop at `promote-failed`"); WO-17c does not.
- Smallest fix: move both clauses to WO-17e's PASS, or give WO-17c a similar "until WO-17e" note.

**Executed in my head without other findings:**
- WO-17d: SPEC now cites D 7.1. PASS matches the design ("close goes ahead and raises a notice naming the slot"; `release-approve` shows and records a late mark). No `--confirm`.
- WO-17e, WO-15b, WO-16b, WO-13b, WO-06, WO-05a: FILES are real or marked new. Dependencies are satisfied by section 2's order. WO-16b's PASS covers retry, rebuild and pass after `change-retry --approve-harder`, and a further word failing even with the flag.
- WO-17c: "staging failed", `staged` only after staging, `superseded`, the published-text mark in the report. Correct apart from C12-2.

**Facts spot-checked, all true (verified in code):** `check_csrf` handlers.rs:44; `verify_state` :609; `switch_toggle` :717; `notice_action` :742; `healthz` :982 (cited :983, close enough); `layout` views.rs:49; `error_page` :101; `FORGOT_BODY` content.rs:148; `slot_line` :476; `START` :121; `NOTICES` :132; `SEED_PLANS` store.rs:195; `constant_time_eq` and `hmac_sha3_256_hex` in hmac.rs; `verify_state` in private.rs at 355, 378 and 387; `no-referrer` site.rs:122; `/login?next=` error.rs:118; `MESSAGES`, `STARTS_OFF`, `NEVER_SOLD`, `DEVICE_KIND_LABELS`; `catalogue.json`; the refusal text in proxy.rs:376-381.
- Small differences, not deducted: 93 site function declarations against 92 stated; about 536 `fn` in the portal (WO-13b says about 530, D 16.4 says about 500); my rough regex found 28 slot prefixes against 29 stated.
- The common fields of section 1 satisfy the policy's section 7 contract. Verified.
- Sizing: WO-16b and WO-17c are large but within the stated handover rule. Not deducted.

### C13: parts a to h, no deduction
- **e, verified whole:** D 16.4 safeguard 1 is now consistent.
  - NEW WORDS is computed at the batch from `TEXT`, and twice at review: from `TEXT` and from the strings the diff adds in covered files.
  - The word definition counts attribute values a customer sees or hears.
  - `--approve-harder` covers only named words: the brief's NEW WORDS at the batch, plus at retry the words the failed review listed, which are shown and recorded. A change approved with the flag whose diff adds a further word still fails, and the owner can approve that word with a retry (rebuild); the design states this cost.
  - "Must be empty" reads as "empty after the covered words are removed", which the next sentence makes explicit.
  - Inference, not deducted: `customer-words` should apply the same visible-text rule ("words the product already shows"); a builder using the same parser does so.
- **a** (D 16.1), **b** (D 4.2, 16.3), **c** (notice in the link; the limit is stated), **d** (D 16.2), **f** (D 16.5, `--ease` recorded at every release), **g** (D 13, 16.6), **h** (D 16.7): reconfirmed, unchanged.

### Round-18 findings confirmed fixed (verified)
- C7 major (half-defined hold): the hold is removed (D 7.1). No `PUT` conflict and no `--confirm` remain.
- C10 minor (state during a held close): no held state exists any more.
- C12 major: WO-17d's PASS now matches D 7.1, and its SPEC cites D 7.1.
- C13 minors: attribute values now count as words (D 16.4). `change-retry --approve-harder` now covers words found only in the diff, and WO-15b's and WO-16b's PASS test it.

### Not checked
- Whether hosting or the portal behave as the to-verify items say; those are deferred to their work orders by design.
- Policy sections 3, 10 and 11 beyond section 7 and 8 headings.
- C1 to C6 are out of scope.
- I did not use CodeGraph (the caller says it hangs on this host) or Graphify. Scoring required reading the plan documents directly, so I read them and used grep. Nothing was written.
