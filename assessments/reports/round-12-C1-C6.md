<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 12 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | **7.6 (FAIL)** | 0 | 2 | 2 |
| C6 Release | 9.8 | 0 | 0 | 1 |

D = design rev 13, WO = work orders rev 12.

### C1 to C4: no findings
- C1: D 4.2 rows (form, refusals, the 20-per-day limit, session ended, CSRF, acknowledgement), D 16.3 and D 4.5 are unchanged and complete. Verified in code: `check_csrf` at `handlers.rs:44`; login redirect `/login?next=` at `error.rs:118`; `layout(title, user, csrf, body)` at `views.rs:49` with 30 callers (31 `layout(` occurrences including the definition); `error_page` passes `None` for the user (`views.rs:101-105`).
- C2: the cursor, `rev`, epoch and restore rules of D 4.4 are unchanged. Verified: one connection behind a mutex in `Store` (`store.rs:404-428`).
- C3 and C4: not touched by rev 13. The new `--ease` and `path-tasks` rules add program checks and never replace an approval. The approval hashes (D 7.1, 7.2) still hold.

### C5 findings
**C5-1 | Major | The design gives two different ends for a loop-built change that adds or renames customer code, and WO-16b's PASS cannot be met.** Verified, by text.
- D 8.3 step 5 makes the map completeness check a condition of the official gate's `PASS`. WO-13 builds it as "a sixth condition of `PASS`".
- `path-tasks --check` "fails if any [function] has no line in the map, or if the map names one that does not exist" (D 16.4, Completeness check).
- So a phase-2 diff that adds a helper to `handlers.rs` or `views.rs`, or renames `onboarding_page`, always fails the official gate.
- D 10 item 3 (phase 2: "gate must be `PASS`"), D 10 item 4 (a second session, then the change is marked) and D 12 row 8 then end it `build-failed`. It never reaches `change-review`.
- But D 16.4 "New and renamed code" says such a change "is `review-failed` with the reason 'path map needs an update: supervised work order'". WO-16b PASS requires exactly that state and reason for both fixtures.
- The second build session is also wasted (up to 360 minutes for size L): it cannot edit the map, because `ops/` is protected (D 8.5) and tree-check would refuse it.
- Answer to the caller's question (1): no. Such a change can never pass phase 2. It ends `build-failed` with the gate's reasons, not `review-failed` with the stated reason. The end is defined (the owner retries or rejects), but D 16.4 and WO-16b describe it differently from D 8.3, D 10 items 3 and 4, D 12 row 8 and WO-13. The builder of WO-16a, WO-16b or WO-11/13 must decide which one holds.
- Smallest fix: in D 8.3 step 5, report the map result separately. Let `change-build` end a change whose only failure is the map check at once (no second session) in one named state with the stated reason. Make D 16.4, D 12 and WO-16a/16b PASS name that same state.

**C5-2 | Major | The stated remedy does not work, and no state path leads to it.** Verified, by text.
- D 16.4 says "the owner either has the map updated by supervised work and retries".
- A supervised map update cannot name a function that is not yet in `main`: the same check fails "if the map names one that does not exist", and supervised work passes it at its gate (D 16.4, Release approval).
- `change-retry` then rebuilds from scratch with a new session, which may choose a different name.
- The only real route is to build the change itself as supervised work. D 6.2 allows `supervised` only from `needs-ruling`; from `review-failed` or `build-failed` the only exits are `change-retry` and `change-reject`.
- So the realistic case "a fix that needs a new helper in portal code" has no working path through the loop. Rejecting it sends the users `reply_not` ("Not planned") for a fix that will in fact ship.
- Smallest fix: allow `change-supervise <id>` from the failed states. The supervised work order then adds the code and the map line together, the change is released with `--changes`, and items keep "Planned". Replace the "updated by supervised work and retries" sentence with this.

**C5-3 | Minor | Still open from round 11: no stated outcome when `path-tasks` itself errors in `change-review`.** Verified by search: no "fail closed" or error rule in D 16.4; section 21 cites only "Matching", which answers which copy of the map is read. A builder can settle it safely (treat an error as `review-failed`). Fix: one sentence.

**C5-4 | Minor | The map check does not say whether functions in inline test modules of covered files count.** Verified.
- D 16.4 covers "every `.rs` file in `crates/md-portal/src/` except test files". But `content.rs:979` (`mod unit`), `data.rs:740`, `auth.rs:134`, `hmac.rs:69`, `site.rs:261` and `verify.rs:340` hold `#[cfg(test)]` modules with functions.
- D 10 item 6 lets a change add a new `#[cfg(test)]` item. Whether its functions need map lines decides whether such a change fails the gate.
- Fix: "regions inside test paths (D 10 item 6) are not mapped".

Score: 10 − 2.0 − 0.4 = 7.6.

Answer to the caller's question (2), inference: yes, the check applies to the base commit's run. The base list and cache come from `gate-official` run on the base (WO-11 SPEC), so the check runs there too. The base is `live`, whose tip passed the same check at its candidate (D 11.2 step 1), and only the test list and cache are taken from that run, not its verdict. No deduction.

### C6 findings
**C6-1 | Minor | The design does not say when `current` and `previous` move during promote.** Verified.
- D 11.1 says only that they "are links". D 11.4 rollback "points `current` at the previous release directory". No step of D 11.3 or WO-17b says when promote moves them.
- If `up` does not move them before recreating services, the automatic rollback in D 11.3 step 7 points `current` at a release two back.
- A builder can settle it safely (move both links at the start of `up`). Fix: one line in D 11.3 step 4.

Score: 9.8.

### Round-11 findings
- C6 (`rollback-stopped` bullet): fixed. D 6.3 now reads "becomes `promote-failed` or `rolled-back` as it would have", and the next bullet says a `rolled-back` release "is finished". Verified.
- C5 (which copy of the map; outcome when `path-tasks` errors): half fixed. "The map is read from the commit being examined" (D 16.4 Matching). The error outcome is still missing (C5-3).

### Cross-scope note for the C7 to C13 reviewer (not deducted here)
Verified by grep. WO-04a, 04b, 04c, 05a (new `ops.rs`), 05b and 06 add portal functions after WO-13 has built the map, yet none lists `ops/first-time-paths.txt` in FILES. Their PASS gate is `verify.sh`, which does not run `path-tasks`. So the baseline supervised candidate (D 11.2 step 1, gate on the tip) and `loop-install` would fail the completeness check. This contradicts D 16.4's "the supervised work ... updates the map in the same work order". It matters for C12.

### Spot-checks, all verified
- All 38 named functions in the D 16.4 known-content table exist in the stated files. `NextStep` is an enum (`start.rs:152`), not a function, so the "function name or `slot:<prefix>`" format does not fit it (C13 matter).
- 29 slot prefixes in `content.rs`.
- 17 portal source files besides `tests.rs`.
- About 685 `fn` lines including `tests.rs`, consistent with "about 500" outside it.
- `verify_state` at `handlers.rs:609`; `onboarding_next` at `:649`.

### Not checked
I did not run anything (read-only rules). I did not check the claims of the C7 to C13 sections or the host's `claude`, n8n and KVM facts. `codegraph` was not used because it hangs here; graphify was not used because the files are three known plan files plus targeted greps, so I read them directly.
