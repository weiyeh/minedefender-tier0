<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 10 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 10.0 | 0 | 0 | 0 |
| C6 Release | 9.6 | 0 | 0 | 2 |

C6 fails the 9.8 pass mark, but only just: two minors and no major. Each minor needs about one sentence to fix (below).

### C1 Capture: 10.0, no findings
- Verified against the code: the login redirect keeps the path only. `handlers.rs:70-72` passes `parts.uri.path()` as `next`, and `error.rs:116-120` builds `/login?next=`. This is why D 4.2 handles `/feedback` as a special case. `check_csrf` is at `handlers.rs:44`.
- D 4.2 and 16.3 still cover everything a 10 needs: the form with no JavaScript, the notice text (4.5), the acknowledgement, the 4000-character and 20-per-day limits, and the empty-text, CSRF, no-session and over-limit errors. No round-11 edit touches capture.

### C2 Delivery: 10.0, no findings
- Verified against the code: the store is one SQLite connection behind a mutex (`store.rs:404-428`), which supports the cursor proof in D 4.4. Migration 7 is the next free number (`store.rs:160-168` lists 1 to 6). The runner's forbidden words are DROP, RENAME, DELETE and TRUNCATE (`md-core/src/migrations.rs:75-90`).
- These all still hold: `rev` is unique and taken in the write's transaction; the client keeps the highest `rev` per id; each page is synced before its cursor is saved; uid and identity checks guard restores; the deletion log and `feedback-blank` repeat deletions; delivery is every 2 minutes with a notice after 30 minutes (D 4.4, 5.3, 12 rows 1-3, 25). Nothing in this revision changes them.

### C3 Understanding: 10.0, no findings
- These are unchanged: the triage schema with a fixed area list and a `confidence` field; low confidence, a schema failure or a personal-data failure gives `needs-person`; grouping happens in propose (table 3, several items linked to one change); program checks run before a batch is shown (D 6.1, 7.1; WO-13 SPEC, WO-15a PASS).

### C4 Owner control: 10.0, no findings
- Approvals are still enforced by scripts and recorded with what was approved: `batch-approve` (requires a terminal, stores hashes, names the fields the owner changed), `approval-check` (hash against the brief on disk), and `release-approve` (hashes of `release.env`, `notes.txt`, `compose/` and the commit). See D 7.1 and 7.2.
- The new `--ease` requirement adds a recorded owner statement (D 16.4 "Release approval", 16.5) and does not weaken anything. Re-proposals of ruled changes go back through a batch.

### C5 Change quality: 10.0, no findings
- The new program check on `TASK` (D 16.4 "Rule") runs in `change-review` before the review session. WO-16b's PASS tests it ("touches the login handler while its `TASK` says `none`" ends `review-failed`).
- Verified against the code: every function named in the D 16.4 map exists, in the files the map gives. This covers `signup_form`/`signup`/`login_form`/`login`/`checkout_*`/`activate_*`/`setup*`/`onboarding*` in `handlers.rs`, `verify_state` at `handlers.rs:609`, the `*_page` functions in `views.rs`, and `my`/`private_home`/`private_reveal`/`private_check`/`private_page` in `private.rs` (`private_page` is in `private.rs:232`, which the map's "and `private.rs`" covers). The `verify_state` calls at `private.rs:355, 378, 387` are confirmed.
- Verified count: `#[cfg(test)]` occurs 42 times in 39 files, as D 10 item 6 says.
- The scenario-first phases, add-only tests, gate step 4, the defined end of a failed build, and serial building in sets are unchanged (D 10 items 3-6).

### C6 Release: 9.6 (2 minors)

**C6-1 | Minor | The services-only backup is not reachable through `md-deploy` as WO-17b specifies it.**
- Evidence: D 11.3 step 3 says "Under `--hosting-down` the backup covers the service volumes only". WO-09 builds `backup.sh --services-only`, and WO-17d's PASS expects promote to take "a services-only backup that the report and log name as such".
- Every promote step runs through `md-deploy` (D 11.3 opening line). D 9.1 says it "accepts only its fixed verbs with a tag matching the tag pattern". WO-17b's verb list contains only plain `backup`, its PASS has no case for the services-only form, and WO-17d's FILES do not include `ops/deploy/md-deploy`.
- WO-17b's SPEC does cite D 11.3 step 3, so a builder would notice the gap and could close it safely by choosing the argument form. That makes it a minor, not a major.
- Fix: in WO-17b's verbs, write `backup [services-only]`, and add a PASS case that `backup services-only` runs `backup.sh --services-only` and is logged as that kind. This is a design-to-work-order consistency point and overlaps C12; the C12 reviewer should not count it again.

**C6-2 | Minor | D 6.3 contradicts the round-9 rollback fix and row 13 when the automatic rollback inside a promote stops or fails.**
- Evidence: D 6.3 says "`promote-failed` (load or backup failed, or the deploy failed and rolled back by itself, before close; maintenance is always off afterwards)". D 11.3 step 7 makes every automatic rollback end in `promote-failed`.
- But D 11.4 now says "If hosting can be reached and `in_progress` stays above 0 for 5 minutes, the rollback stops as row 13 of section 12: maintenance stays on", and row 13 ("Rollback fails") also leaves maintenance on.
- So when promote's own rollback fails its `check` (realistic) or its wait runs out (unlikely), the release state and the maintenance outcome contradict each other. The design also does not say whether `release promote <tag>` may then be run again from `promote-failed`, or whether the rollback's intent marker is left for `release resume`.
- A WO-17e builder meets this: two of its PASS lines ("rolls back by itself, leaves maintenance off" and "wait runs out leaves maintenance on") meet in this case. Row 13 already says "the owner decides", so the choice is safe, which keeps it minor.
- Fix: one sentence in D 6.3, for example: "except when the rollback itself stops or fails (row 13): maintenance stays on, the release shows as 'rollback stopped' in `loop-status`, and only `rollback` or `release resume` is accepted for it".

Not deducted (inference): after a rollback stops as row 13, the owner has no loop command to turn maintenance off or to force the rollback past a stuck `in_progress` count. A buggy hosting that never lowers its counter is one of the cases where a rollback is wanted. Row 13 hands this to the owner on the host, and WO-18's procedure note covers "the recovery for each row of D 12 that needs the owner". Earlier rounds accepted the same answer for row 13, so I did not deduct. The owner may still want a `rollback --ignore-in-progress` option.

Other C6 points re-checked, with no finding:
- `proxy_image`: the source is stated (copied from the production compose file, which WO-21 writes) and it is in the fixed keys of D 7.2. Tested in WO-17c and WO-17b PASS.
- Up order and "Never `down`"; customer containers are not in compose (verified: `docker-compose.yml` comments; hosting creates `md-customer-<id>` through the Docker socket).
- The export route relays the box's export (verified: `md-hosting/src/http.rs:404-411, 445`).
- The intent-marked customer upgrade (D 6.3, 11.6, row 48) and the "base moved" rule (D 10 items 2b, 2c).
- The hosting-down promote path: the stored hosting flag, and `prod-check` requiring `/v1/capacity` to answer, so a hosting that is still broken rolls back.

### Round-9 findings
- C6 Major (backup could not pass under `--hosting-down`): fixed in the design. D 11.3 step 3 defines the services-only backup, WO-09 builds `--services-only` and tests that a plain run fails with hosting stopped, and WO-17d tests the promote path. One remaining gap is C6-1 above (the `md-deploy` verb).
- C6 minor (`proxy_image` had no source and was missing from the fixed keys): fixed (D 7.2, 11.1; WO-17c and WO-17b PASS).
- C6 minor (no outcome when the rollback's wait times out with hosting reachable): fixed in D 11.4 and WO-17e PASS. The fix produced C6-2.

### What I could not check
- I ran nothing. `codegraph` was not used (it hangs on this host); I used Grep and Read instead. Graphify was not used because it writes `graphify-out/`, and this task is read-only.
- I did not check Compose's pull behaviour for a proxy image given by digest, n8n or `claude` flags, KVM access, or whether hosting starts with customers whose containers are absent. The design marks these as to-verify with fallbacks, or they are outside C1-C6.
- Every code citation above I read in the source myself; points marked "inference" come from reading the design only.
