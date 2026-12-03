<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 11 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 9.8 | 0 | 0 | 1 |
| C6 Release | 9.8 | 0 | 0 | 1 |

Every criterion in my scope is at or above the 9.8 pass mark. I read the rubric (sections 1 to 3), all of design revision 12 (1495 lines) and all of work orders revision 11 (406 lines). I did not use codegraph or graphify: codegraph hangs on this host (task instruction), and I read the plan files directly. I created, changed and started nothing.

### C1 Capture: 10.0, no findings
- Verified in code: the login redirect keeps the path only. `handlers.rs:71-72` passes `parts.uri.path()` as `next`, and `error.rs:116-120` builds `/login?next=`. So the special case for `src` and `q` in D 4.2 is needed.
- Verified: `check_csrf` is at `handlers.rs:44`; `layout(title, user, csrf, body)` is at `views.rs:49`; `error_page` calls `layout(..., None, None, ...)` (`views.rs:101-105`).
- The form, the limits (4000 characters, 20 a day), every error case, the acknowledgement and the notice of what is sent (D 4.2, 4.5, 16.3) are unchanged since round 10 and complete.

### C2 Delivery: 10.0, no findings
- Verified: the store is one SQLite connection behind a mutex (`md-portal/src/store.rs:404-409`). That makes the claim in D 4.4 hold: a `rev` taken inside the transaction means a higher `rev` is never visible before a lower one.
- Verified: `sessions.created_at` exists (`store.rs:30-36`); next free portal migration is 7 (`store.rs:162-167`); the runner rejects DROP, RENAME, DELETE and TRUNCATE as whole words (`md-core/src/migrations.rs:75-93`).
- Inference: the cursor, the identity check (uid plus `created_at`/`reporter`), the `expect_rev`/409/410 rules for repeated writes, the epoch on restore and the deletion log still close every path. Nothing in this revision touches them.

### C3 Understanding: 10.0, no findings
- The triage schema (class, a paraphrase of at most 300 characters, an area from a fixed list, confidence, draft reply) is checked by `json-check`. A low confidence, a schema failure or a personal-data failure sends the item to `needs-person`. The propose step groups items, and the batch check requires each item in exactly one table. Design 6.4, 7.1 and 9.3 and WO-13 are unchanged.

### C4 Owner control: 10.0, no findings
- `batch-approve` (terminal only, brief hashes, record of what the owner changed), `approval-check`, and `release-approve`/`promote` (hashes of `release.env`, notes and compose files) are unchanged. The new `rollback --force` and `--hosting-down` are owner commands that bring in no new code, so they are not approvals.
- Not deducted (inference): D 2 step 11 suggests `release promote` runs without waiting for a person, but D 6.3 says "the owner runs `release promote`". It is not said who starts the first promote. Either reading is safe because promote refuses without a matching approval.

### C5 Change quality: 9.8
- **C5-1 | Minor | No outcome is stated when `path-tasks` itself errors during `change-review`.**
  - What the design says: D 16.4 "Fail closed" says "`path-tasks` stops with an error if a function or prefix in the map no longer exists". It defines outcomes only for a `TASK` mismatch ("`change-review` fails it before the review session runs") and for `unknown` regions.
  - The case: a loop-built change that renames or removes a mapped function (for example `onboarding_page`) or the last slot of a prefix. The map is a protected path (D 8.5), so the loop cannot update it, and a retry would hit the same error.
  - Evidence: a grep for `path-tasks` and "no longer exists" across both files finds no stated outcome. WO-13 PASS tests only that the script errors ("an error when a mapped function is renamed"). WO-16b does not test this case.
  - It is also unstated which copy of the map is read (the commit under examination, or `live`/pinned). With the `live` copy, the error would also fire on a supervised release that renames a page and updates the map, as D 16.4 requires.
  - Smallest fix: one sentence in D 16.4. A `path-tasks` error ends the change `review-failed` with reason "path map out of date: needs a supervised work order". The map is read from the commit being examined.

### C6 Release: 9.8
- **C6-1 | Minor | One sentence in the new `rollback-stopped` bullet (D 6.3, lines 373-378) is in the wrong place.**
  - It ends: "when the rollback then completes, the release becomes `promote-failed` or `rolled-back` as it would have. The owner runs `release promote <tag>` again (the approval still holds while the hashes match) or `release-reject <tag>`."
  - Read literally, a release that ends `rolled-back` could be promoted again on its old approval. The state line of D 6.3 has no `rolled-back` → `promoting` move, and `release-reject` is not allowed from `rolled-back` (D 6.3, line 379). So the sentence only makes sense for `promote-failed`.
  - A builder writing the state guards in WO-17e meets this sentence.
  - Smallest fix: "If it becomes `promote-failed`, the owner runs `release promote <tag>` again ... or `release-reject <tag>`; if `rolled-back`, 11.4 applies."
- Not deducted (checked, inference): D 11.3 step 7 and row 12 still say "the release is `promote-failed`" without a qualifier. D 6.3 now names the automatic case explicitly ("a rollback, automatic or started by the owner, that itself stopped or failed"), and D 11.4 and row 13 agree, so the specific rule governs.
- Not deducted (inference): if the previous release itself cannot pass `check`, `rollback-stopped` accepts only three commands. Row 13 points the owner to the backup on production; restoring it by hand with `restore.sh` and then running `rollback` again is a working exit. So that case is handled.
- Checked in the repository:
  - The services match the eight images, and hosting's `depends_on` on `localdefender-a` and `site-image` is at `docker-compose.yml:345-355` (WO-08 has a fallback).
  - The Dockerfile's network use is at lines 21-22, 48, 66, 74-75 and 222-234.
  - Old code ignores migrations it does not know: `migrations.rs:144` checks only its own list. This supports D 11.2 step 7.
  - `/v1/capacity` exists (`md-hosting/src/http.rs:444`), and hosting has its own migration list (`md-hosting/src/store.rs:60`).

### Consistency between the design and the work orders (my scope)
- The `md-deploy` verbs in WO-17b (`load`, `precheck`, `backup [services-only]`, `up`, `check`, `status`, `rollback`, `fetch-backup`) cover D 11.3 to 11.5.
- WO-09 builds `backup.sh --services-only`, and WO-17d PASS checks that a `--hosting-down` promote takes the services-only backup.
- WO-17e PASS covers `rollback-stopped`, `rollback --force`, and the changes staying `staged` after the automatic rollback inside a promote.
- WO-17d marks its dependence on WO-17e's `rollback` and says its tests stop at `promote-failed` until then.
- Every owner command named in D 6.2, 6.3 and 11.6 is built by some work order (`change-supervise`, `set-park`, `release-reject`, `release upgrade-customers`, `ease-record`, `feedback-hold`).

### Round-10 findings
- C6 (services-only backup not reachable through `md-deploy`): **fixed, verified.** WO-17b's verb list now has `backup [services-only]`, and its PASS has "`backup services-only` runs `backup.sh --services-only` and is logged as that kind".
- C6 (D 6.3 contradicting D 11.4 and row 13 when the automatic rollback stops): **fixed, verified.** D 6.3's `promote-failed` is now limited to a rollback that completed ("maintenance is off afterwards"). The new `rollback-stopped` (maintenance stays on) matches D 11.4 ("the release is `rollback-stopped` (6.3)") and row 13. The change states after a rollback (D 11.4, lines 995-998) agree with WO-17e PASS.
- The fix introduced C6-1 above (wording only).
- I re-confirmed that C1 to C4 still hold after the new `rollback-stopped` state, `--force`, `backup services-only` and the extended first-time-task map. C5-1 comes from the new fail-closed rule.

### Not checked
- Claims outside C1 to C6: the slot prefixes and names in `content.rs`, the `verify_state` callers in `private.rs`, the `claude` CLI flags, n8n.
- Facts on the host that need commands I may not run: KVM access, Compose behaviour, `age`.
- I ran no cargo, scripts or containers.
