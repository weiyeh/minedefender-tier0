<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 9 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 10.0 | 0 | 0 | 0 |
| C6 Release | 8.6 | 0 | 1 | 2 |

**C6 fails the 9.8 pass mark.** C1 to C5 pass.

Method: I read the rubric (sections 1-3), the whole design (rev 10, 1415 lines) and all of the work orders (rev 9). I spot-checked claims against the code with grep and sed. I did not use codegraph, because the task said it hangs on this host. I did not use graphify: the inputs were three known files, and reading them directly was enough. I wrote nothing and ran no scripts, cargo or docker.

### C1 Capture: 10.0
No findings. Re-confirmed after the move of the onboarding columns into migration 7:
- The design's D 4.2 and WO-04a SPEC agree: migration 7 adds the five nullable `onboarding` columns.
- The `onboarding` table is in the portal store (verified: `md-portal/src/store.rs:83-87`). The portal migrations run 1 to 6, so 7 is the next free number (verified: `store.rs:162-167`). `ADD COLUMN` is allowed by the runner (verified: `md-core/src/migrations.rs:75-93`, which forbids only DROP, RENAME, DELETE and TRUNCATE as whole words).
- Other facts verified: `check_csrf` is at `handlers.rs:44`; the login redirect builds `next=` (`error.rs:116-121`); `layout` has 30 callers (31 matches minus the definition at `views.rs:49`); `error_page` is at `views.rs:101`.

The form, the acknowledgement, the limits and every error case are in D 4.2, D 4.5 and D 16.3. Existing customers' private-site pages depend on G1, which is named as an owner decision with a recommendation, so it is not a deduction.

### C2 Delivery: 10.0
No findings. The rev cursor, the "highest rev per id" rule, the item-file sync before each cursor save, and the epoch, uid and identity checks on restore are all in place (D 4.4).
- The single connection behind a mutex is claimed at `store.rs:406-428` (inference: I did not re-open those lines).
- `reply_seen_at` takes no new rev and is never sent, so it creates no extra rows.
- Nothing in this revision touches delivery. The `hosting_down` addition does not affect the feedback routes.

### C3 Understanding: 10.0
No findings. The triage schema is fixed in WO-13 (class, paraphrase of at most 300 characters, a closed list of areas, confidence). Low confidence, a schema failure or a personal-data failure sends the item to `needs-person` (D 9.3, WO-13). Grouping is in D 7.1 table 3 and in WO-15a's PASS ("two items about one problem link to one change"). Unchanged since round 8.

### C4 Owner control: 10.0
No findings. `batch-approve` checks that its input is a terminal, re-runs the program checks, and records hashes. `approval-check` compares hashes (D 7.1). `release-approve` hashes `release.env`, `notes.txt`, `compose/` and the commit, and promote refuses on any mismatch (D 7.2).
- The new `--hosting-down` flag skips no approval check: promote still refuses without a matching approval (WO-17d PASS).
- Promote is run by the owner. No `tick.d` hook starts it (WO-17d FILES, versus WO-17c's hook), which agrees with "the owner started it with `--hosting-down`" in D 11.3. Inference, from the files list.

### C5 Change quality: 10.0
No findings.
- `#[cfg(test)]` occurs 42 times in 39 files (verified with grep, matching D 10 item 6).
- Site tests are discovered by name pattern (verified: `backend/site/test/run.js:8`), so a new test file needs no edit to the runner.
- Acceptance features are discovered from the features directory (`acceptance.rs:49`). Appending `pub mod x;` after the helper function at the end of `steps/mod.rs` is valid Rust, and appending at the end is allowed by the add-only rule.

### C6 Release: 8.6

**C6-1 | Major | Promote with `--hosting-down` cannot pass its own backup step when any customer exists, so the round-8 fix is incomplete for promote.**
- Evidence: D 11.3 step 3 says "`backup`. On failure: maintenance off, `promote-failed`."
- D 11.5 says "Customer volumes go through hosting's export route" and backups run "Nightly … and before every deploy". That route is hosting's own HTTP route (verified: `md-hosting/src/http.rs:445`, `/v1/customers/{id}/export`), so it cannot answer while hosting is down.
- D 11.3 step 2 states that `--hosting-down` exists "for releasing a fix to a hosting service that is down". WO-17d's PASS requires "with `--hosting-down` it goes on", and its test fixture has "one provisioned customer". The builder would hit exactly this.
- Neither the design nor WO-09 says whether a pre-deploy backup that cannot reach hosting fails, or succeeds without customer volumes. That is a data-safety decision left to a builder.
- Rollback is not affected: D 11.4 takes no backup.
- Smallest fix:
  - State in D 11.3 step 3 and D 11.5 that under `--hosting-down` the pre-deploy backup covers the service volumes only. Customer containers are not touched by `up`, so the last nightly backup stands for them.
  - The report and the deploy log should say so.
  - Add this to WO-09's SPEC and to WO-17d's PASS.

**C6-2 | Minor | `proxy_image` has no stated source.**
- Evidence: D 7.2 lists the fixed keys of `release.env` ("tag, 40-character commit, one image tag per image, `sha256:` ids, … the backup image tag") without `proxy_image`. D 11.1 adds it ("records it by digest under `proxy_image`, or `none`"), and WO-17b's PASS uses `proxy_image=none`.
- No step says where `release candidate` gets the digest from, or how production gets an image that is not among the nine archives.
- A builder can settle this safely: read the digest from the production compose file, which is a protected path, and let production pull by digest. WO-21 is explicitly deferred.
- Smallest fix: add `proxy_image` and its pattern to D 7.2, and one sentence giving the digest's source.

**C6-3 | Minor | Rollback has no stated outcome when the wait times out while hosting is reachable.**
- Evidence: D 11.4 says rollback runs "under maintenance with the same wait". For promote, the wait's timeout means "maintenance off, `promote-failed`" (D 11.3 step 2). For rollback the timeout outcome is not stated. "Always goes through" covers only an unreachable hosting.
- Reading it as row 13 ("Rollback fails: maintenance stays on … owner decides") is safe, but the text does not say so, and the WO-17e builder must code that branch.
- Smallest fix: add to D 11.4: "If `in_progress` stays above 0 for 5 minutes: as row 13."

### Notes for the C7-C13 reviewer (not deducted here; inference)
- WO-19's MODEL line says "a builder of none of WO-14 to WO-17d", while the table in WO section 2 says "none of 14 to 17e". After the split, the builder of 17e is not excluded.
- WO-17d's SPEC cites the whole of D 11.3, including step 7 (automatic rollback). The rollback script is built by WO-17e, and 17d's PASS does not test step 7. This is consistent only if 17d is understood to leave step 7 to 17e, and the orders do not say so.

### Round-8 findings
- C5 minor (shared test state): **fixed.** D 8.6 names "the test harness, a shared assertion module or anything global that other tests use". WO-16b's review questions list it, and WO-16b's PASS includes a site test that "empties the shared results of the harness". `results` is exported by `harness.js:9,25`, so that fixture is realistic (verified).
- C6 major (promote and rollback while hosting is unreachable):
  - **Fixed for rollback:** D 11.4 and D 4.4 `hosting_down`, D 12 row 46, WO-05b and WO-17e PASS.
  - **Partly fixed for promote:** see C6-1 (the backup step).
- C6 minor (TLS proxy outside the release procedure): **fixed** in D 11.1, D 11.3 steps 4 and 5, and WO-17b PASS. A residual detail remains as C6-2.

### Not checked
- Live behaviour of hosting, n8n, KVM or Docker (no execution allowed).
- `store.rs:406-428` (the mutex) and `handlers.rs:983`.
- The Dockerfile line numbers and compose `depends_on` lines, which are in C12's scope.
- Whether hosting's export is consistent while running; the design marks this as to verify in WO-09.
