<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

Round 3 scoring of C1 to C6: design revision 4 and work orders revision 3. Nothing was written. Per the task, I did not use CodeGraph. I did not use Graphify either: I read the 3 plan files directly and checked specific code lines with grep and Read. About 20 tool calls.

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 9.6 | 0 | 0 | 2 |
| C2 Delivery | 8.6 | 0 | 1 | 2 |
| C3 Understanding | 9.8 | 0 | 0 | 1 |
| C4 Owner control | 9.8 | 0 | 0 | 1 |
| C5 Change quality | 7.6 | 0 | 2 | 2 |
| C6 Release | 7.6 | 0 | 2 | 2 |

Three criteria fail the 9.8 pass mark: C2, C5 and C6. C1 also fails, narrowly, with two minors.

## C1 Capture (9.6)
- **C1-1 | Minor | Coming back from login drops the query string.**
  - Design 4.2 `GET /feedback` says "Not logged in: to login, then back here". The `?src=site` and `?q=hardest` variants depend on the query.
  - Verified: the `CurrentUser` extractor builds `next` from `parts.uri.path()` only (handlers.rs:71-72; error.rs:117-120). The query is lost, so a logged-out arrival stores neither `site` nor `prompt=hardest`.
  - The page path itself is deliberately empty after login (Referer is `/login`). That is specified, so no deduction for it.
  - Fix: carry the query in `next` for `/feedback`, and add a WO-04a/WO-06 PASS case for a logged-out `?src=site`.
- **C1-2 | Minor | No way stated for the layout link and error page to know the feature is on.**
  - 4.2 says the links appear "only when the feature is on". Verified: `layout(title,user,csrf,body)` (views.rs:49) and `error_page(status,code,message)` (views.rs:101) take no state. `AppError::into_response` calls `error_page` with no `AppState` (error.rs:123).
  - A process-wide flag would also break WO-04b's on/off tests running in one test process.
  - Fix: say how the flag reaches them, e.g. a parameter or a task-local.

## C2 Delivery (8.6)
- **C2-1 | Major | Item ids can collide after a restore, and the design gives no local key that survives it.**
  - 4.4 Restore step 2 says ids are reused after a restore and treats the reused row as a new item. But every local copy is keyed by bare id (verified by grep): `items/<id>.json`, `triage/<id>.json`, `replies/<id>.json`, `corrections/<id>.json` (9.3 lines 611-612), and batches, approvals and changes link items by id.
  - The new item overwrites the lost one's files. Worse, `POST /ops/feedback/{id}` carries no epoch or identity. A reply approved for the old item before the next pull (`feedback-reply` runs at approval, not after a pull) can land on another user's item. 4.4's 409 rule ("retries once with the new rev") does not compare `created_at`/`reporter`, so it does not prevent this.
  - WO-14's PASS needs this to work, and WO-13's schemas, built earlier, must choose the key. The builder has to make that decision.
  - Fix: key local items by (epoch-independent) `id`+`created_at`+`reporter`, or a local uuid. Make ops writes carry `epoch` (or `created_at`+`reporter`) and answer 409 on mismatch.
- **C2-2 | Minor | Restore step 4 can be refused.** Step 4 "sends its last approved status and reply again". After a rollback the local status is `planned`, while the restored row may be `released`. Without `allow_back` that resend gets 422 (4.4 POST rule), and no outcome is stated. Fix: restore resends with `allow_back`.
- **C2-3 | Minor | A deletion between the last pull and a production restore is lost, and the design does not say so.** A user who deletes inside that window (up to 2 minutes, never pulled) sees the item come back. This contradicts 9.4 "deletion ... survives a restore". Fix: state the window, or name its handling.

## C3 Understanding (9.8)
- **C3-1 | Minor | The area list has no area for device or site problems.** WO-13 SPEC defines `area` as "one of a fixed list derived from the portal's route table". Device, private-site or email problems have no route. Fix: add `site`, `device`, `other` to the list.

## C4 Owner control (9.8)
- **C4-1 | Minor | Owner edits are not re-checked.** 7.1: "The owner may edit briefs and replies, then runs batch-approve". Nothing says whether `batch-approve` re-runs the brief and personal-data checks on edited text, or whether a row "rejected by check" can be approved after an edit. WO-15b PASS has no case for it. Fix: `batch-approve` re-runs `brief-check`/`pii-check` and refuses a failing row.

## C5 Change quality (7.6)
- **C5-1 | Major | Tests can still be weakened past the program checks** (round-2 C5-2 only partly fixed).
  - 10 item 6 only forbids removed or modified lines plus five tokens. A purely added line still disables an existing test: `return;` at the top of a test body, `#[cfg(any())]` or `#[should_panic]` above a test fn, or a Gherkin tag other than `@skip`/`@wip`.
  - 8.5 protects only "`Cargo.toml` dependency sections". `[lib] test = false` or `autotests = false` in any crate's Cargo.toml (not under a test path) is allowed and drops whole suites. verify.sh:79 runs plain `cargo test --workspace`, which then passes with fewer tests.
  - Fix: protect all of every `Cargo.toml`. Make the gate compare test and scenario lists (`cargo test -- --list`, cucumber scenario count) against the base commit and fail when any test that ran and passed before is missing or no longer passes.
- **C5-2 | Major | What a set holds after a failure or a park is undefined.**
  - 11.2 starts the candidate when every change "is `reviewed` or has left the set". "Left the set" is defined nowhere (grep: line 706 only).
  - Undefined: whether `build-failed`/`review-failed`/`session-failed` changes have left; whether the next change builds while one waits for the owner (10 item 4); where a `change-retry`'d change goes (same set, after later changes, or the next queue); and what `set-park` (7.1, allowed "not yet staged") does to a running build session and to `building`/`built`/failed changes. 6.2 only gives `reviewed`→`approved` on park.
  - Each choice is visible to the operator, so the builder would be deciding design.
  - Fix: one paragraph defining set membership, and the moves on park and retry.
- **C5-3 | Minor | The phase-1 check is under-specified.** 10 item 3 requires "the `test` step to fail in the new scenario". It does not require the phase-1 diff to stay inside test paths, nor say how a failure is tied to the new scenario. verify.sh:78 runs `clippy --all-targets` first, so a compile error also "fails". Fix: phase-1 diff limited to `features/` and `crates/md-acceptance/`; build and clippy must pass; the failing tests must be exactly the new scenarios.
- **C5-4 | Minor | A review-session timeout has no state in the 6.2 table.** 8.7 says any session stopped by a limit ends `session-failed`, but 6.2 allows `session-failed` only from `building`. Fix: add `built`→`session-failed`, and say that a retry reruns review only.

## C6 Release (7.6)
- **C6-1 | Major | Compose changes to `keep` services are never deployed.**
  - 11.3 step 4: services other than hosting and the portal are `replace` "only when their content label differs". A compose-level change to mailbox, layer1, inference-sim or payments-sim (environment, healthcheck, volumes, limits), with the binary unchanged, is never applied.
  - `prod-check` (step 5) checks only the content label for `keep` services, so it passes.
  - This is the path by which supervised protected-path changes reach production (10 item 8).
  - Fix: `replace` when the content label OR that service's rendered `docker compose config` differs from `current`; check that in `prod-check`.
- **C6-2 | Major | A set's candidate can undo a supervised release.**
  - The set branch starts from `live` when the set is formed (10 item 2). Only `--from-main` must contain `live` (10 item 8). 11.2 step 1 has no ancestry check.
  - If the owner makes a supervised release while a set is open, the set's later release goes live without those changes. Only a migration is caught ("burned migration"). Close then moves `live` to a commit that does not contain the old `live`.
  - Fix: `release candidate` refuses unless the branch contains `live`; otherwise park and rebuild the set from the new `live`. Alternatively, forbid `--from-main` while a set is open.
- **C6-3 | Minor | Inputs for the backward check are missing.** 11.2 step 7 needs the previous release's images inside staging, but 8.4's "In go" list omits them. Nothing says what step 7 does for the baseline candidate, which has no previous release. Fix: add them to "In go"; skip step 7 for the baseline, with a line in the report.
- **C6-4 | Minor | Two production prerequisites are outside the release flow.**
  - The backup image (WO-03b target, used by `md-deploy backup`/`status` on production) is not among the eight archives, `release.env` keys or `staging-fetch`'s fixed list.
  - Nothing says where production's secrets `.env` comes from when compose runs from `releases/<tag>/compose/`. Compose reads `.env` from that directory. (The project name is safe: docker-compose.yml:36 has `name: minedefender-phase1`, verified.)
  - WO-21 is an explicit placeholder, so Minor. Fix: name both in WO-21's host preparation and in `md-deploy up` (`--env-file`).

## Round-2 findings: status
- **Confirmed fixed (verified in text, plus code where noted):**
  - C1-2, C1-3, C1-4. C2-2, C2-4 (single connection behind a mutex verified, store.rs:407-428). C3-1. C4-1, C4-2. C5-1. C5-5 (WO-17b `status` verb).
  - C6-1 (Dockerfile network uses at lines 21, 48, 66, 74, 222-230 verified; base images and vendoring address them).
  - C6-2 (`TARGET_URL` exists in smoke.sh:31 and demo.sh:69, verified; in-stack target to verify in WO-07, with a stated fallback).
  - C6-3, C6-4, C6-5, C6-6, C6-7, C6-8, C6-9.
- **Partly fixed:**
  - C1-1: the path is now deliberately empty after login; new query loss, C1-1 above.
  - C2-1: matching fixed; local key collision remains, C2-1 above.
  - C2-3: one gap remains, C2-2 above.
  - C5-2: `#[ignore]` added; insertion and Cargo.toml routes remain, C5-1 above.
  - C5-3: C5-3 above.
  - C5-4: more moves added, still incomplete; C5-2 and C5-4 above.
- **"(checked)" claims spot-checked and true:**
  - Old code ignores unknown migration versions; whole-word DROP/RENAME/DELETE/TRUNCATE rejected (md-core migrations.rs:75-95, 140-160).
  - Next portal migration is 7 (store.rs:160-168). `users.id` is TEXT (store.rs:25). `sessions.created_at` exists.
  - `check_csrf` at handlers.rs:44. Listener bound at main.rs:17. `hmac_sha3_256_hex` / `constant_time_eq` in hmac.rs. `Referrer-Policy` no-referrer at site.rs:122.
  - `/v1/capacity` route (hosting http.rs:444). `ensure_site` exists (service.rs:506). `layout` has about 30 callers.

## For the C7-C12 reviewer (inference; not scored here)
- WO-10 FILES omit `contracts/hosting/openapi.yaml`, which lists routes and the error enum at line 520. It would need `/v1/maintenance`, the new capacity fields and the `maintenance` code.
- No work order lists `crates/md-acceptance/tests/steps/*` (verified layout: hosting.rs, portal.rs, mod.rs), though every new scenario needs step definitions. WO-04a and WO-10 are in the same parallel group and would both edit them.
- `notes.txt` and "What's new" for a `--from-main` release are undefined (C7).
- `lost-on-restore` items keep the user's text locally after the user can no longer see or delete it (C9).
- The 180-minute candidate limit is shorter than the per-change bisection of 11.2 step 8 (WO-17c expects 30 to 60 minutes per run). `release resume` would hit the same limit again (C10).

## Not checked
- Live host facts (n8n, `claude --help`, KVM access) and `contracts/portal/README.md` contents.
- Whether the staging VM's Docker has BuildKit for `TARGETARCH`.
- Nothing was run (no cargo, scripts or Docker), per the task rules.
