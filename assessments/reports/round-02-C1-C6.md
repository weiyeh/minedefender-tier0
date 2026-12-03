<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

Round 2 strict scoring, criteria C1 to C6. Design rev 3, work orders rev 2.

Op-rules note: I did not use CodeGraph because the task says it hangs on this host. I did not use Graphify because this was a read-only check of named files and running it would write output. I used Read and grep instead. I wrote no files and ran no scripts, cargo or Docker.

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 9.2 | 0 | 0 | 4 |
| C2 Delivery | 7.6 | 0 | 2 | 2 |
| C3 Understanding | 9.8 | 0 | 0 | 1 |
| C4 Owner control | 8.8 | 0 | 1 | 1 |
| C5 Change quality | 7.4 | 0 | 2 | 3 |
| C6 Release | 2.6 | 0 | 7 | 2 |

Only C3 reaches the 9.8 pass mark. Lowest in my scope: C6 at 2.6.

## C1 Capture (9.2)
- C1-1 | Minor | A visitor who is not logged in and follows the error-page link goes /feedback, then /login?next=/feedback, then back. The `Referer` is then the login page, so `page_path` is stored as "/login", not the page that failed. | D 4.2 rows 1-2; error.rs:118 redirects to `/login?next=` (verified) | Carry the original path through login with the `next` value, or store '' when the referrer is /login.
- C1-2 | Minor | When `MD_FEEDBACK_PSEUDONYM_KEY` is not set the routes answer 404, but the layout and error-page links are not said to be hidden. | WO-04a SPEC; WO-04b scenarios | Show the links only when the feature is on.
- C1-3 | Minor | The relayed private-site pages (`/md/{handle}/`) use neither `views::layout` nor a link, and send `Referrer-Policy: no-referrer`. "From any page" does not cover them. | site.rs:122 (verified) | Say these pages are out of scope or how feedback is given from them.
- C1-4 | Minor | If the session expires or the CSRF check fails on POST, the user gets a 403 error page and the text is lost. Not specified. | handlers.rs:44-48 (verified) | Specify: show the form again with the text kept and "please send again".

## C2 Delivery (7.6)
- C2-1 | Major | **Ids can be reused after a restore.** `id` is AUTOINCREMENT, and SQLite keeps its counter inside the database file, so a restore rolls it back. New items then get the ids of items lost in the restore. The client "for each `id` takes the row as returned whatever its `rev`; local triage and change links are kept by `id`", so a new item inherits a lost item's triage, changes and replies. | D 4.1 `id`; D 4.4 Restore (inference from SQLite behaviour, not run) | On a new epoch, match local items by (id, created_at, reporter). On a mismatch, mark the old one `lost-on-restore` and treat the new one as new.
- C2-2 | Major | **Deletions made after the backup come back after a restore.** The restored row returns with its text and the client overwrites the local tombstone. Replies and statuses written after the backup are also lost on production and never sent again, because `feedback-status` re-sends only when the result differs from "what was last sent". | D 4.4 Restore; D 6.3; D 9.3 | Local tombstones win on a new epoch, and the client blanks the row on production again. On a new epoch, also send the last approved status and reply of every item again.
- C2-3 | Minor | The order that defines a "backwards" status covers only received < planned < released. `later`, `declined` and `answered` are unplaced. | D 4.4 POST route | State the full order or the allowed moves.
- C2-4 | Minor | "The cursor is written last" does not say per page or per run, and the tick is killed after 100 s. A per-run cursor on a large re-pull could never advance. | D 5.3; WO-14 SPEC | Write the cursor after each page.

## C3 Understanding (9.8)
- C3-1 | Minor | No program checks that every triaged item given to propose appears in the batch output, so the AI can silently drop one. It is visible only later, through its age in `loop-status`. | D 7.1 (only links are checked) | Add "every input item appears in exactly one table" to the propose check.

## C4 Owner control (8.8)
- C4-1 | Major | **No path when the owner refuses a release.** `staged` leads only to `live`, `batch-park` works only for a batch "not yet staged", and only one batch may be open. If the owner declines a candidate, its changes stay `staged` and the loop is blocked. | D 6.2 table; D 7.1 last paragraph; D 7.2 | Add `release-reject <tag>`: changes go to `withdrawn` or `rejected`, the branch is discarded, and the batch is closed.
- C4-2 | Minor | It is unclear what puts a change into `needs-ruling`. D 6.2 says `batch-approve`, but its syntax has no such option, and D 7.1 lists class D changes as "not approvable". Where the ruling R is recorded is not stated. | D 6.2; D 7.1 | Propose sets it for class D; the ruling is recorded in the approval record.

## C5 Change quality (7.4)
- C5-1 | Major | **"main is always the live release" conflicts with how the work orders merge.** Supervised work orders branch from `main` and "the owner merges", and protected-path changes are made that way (D 8.5). Fast-forwarding `main` at close then fails, or unreleased supervised commits ride along. Moving `main` back on rollback can discard them. | D 10 item 1; D 11.3 step 8; D 11.4; WO §1 "Branch" | Keep a `live` branch or tag for the release, separate from `main` for development. Base each batch on `live`, and define how supervised commits enter a release.
- C5-2 | Major | **The program check for weakened tests both misses and over-blocks.** It ignores `ensure!` and `bail!`, which the acceptance steps use for their checks (266 occurrences in crates/md-acceptance/tests, verified). It does not catch an added `#[ignore]` or an early `return`, because those only add lines. And it fails any legitimate edit of a product line containing `.expect(` (348 lines in src, verified), and any `.rs` comment containing "When "/"Then ". | D 10 item 6; WO-16 | Add `ensure!`, `bail!` and `#[ignore]` to the list, and refuse added skip markers. Restrict the check to test code: `tests.rs`, `#[cfg(test)]`, md-acceptance, `.feature`, site test files.
- C5-3 | Minor | That a change begins with an acceptance scenario is checked only by the review model ("is there a scenario"). No program checks that the diff adds or changes a scenario, or that it failed before the code. | D 10; WO-16 SPEC | Add a program check that the diff touches `features/`, or that the change is marked "wording only".
- C5-4 | Minor | The state table lacks two moves the text uses: `reviewed` → `approved` (later changes after a withdrawal) and moves to `approved` from `batch-park`. | D 6.2 vs D 10 item 5 and D 7.1 | Add the rows.
- C5-5 | Minor | The migration check reads the other stores' migrations from `md-deploy status`. WO-17b gives that verb no content, the runtime images have no `sqlite3`, and WO-17a (the check) comes before WO-17b. | D 10 item 7; WO-17b SPEC; WO order table | Specify what `status` outputs and how it reads it, for example through the backup image.

## C6 Release (2.6)
- C6-1 | Major | **Images cannot be built offline as designed.** "`docker build --network none`" cannot succeed with today's Dockerfile: `apt-get` in the builder and runtime-base stages (Dockerfile:20-22, 74-75), `cargo build --locked` fetches crates with no cache mount (:46-49), and the site stage downloads pocketbase from GitHub (:230). No work order changes the Dockerfile for this. WO-03 adds only arguments and labels; WO-17a does not list the Dockerfile. All verified. A stricter reading makes this a Blocker, since no candidate can be built. | D 8.3; D 11.2 step 4 | A work order that makes the Dockerfile build offline: pre-built base stages plus vendored or mounted crates and pocketbase.
- C6-2 | Major | **Staging tests need the internet.** `smoke.sh` step 6 requires HTTP 200 for `http://example.com/` through the proxy (smoke.sh:31, :135-137), and `demo.sh` uses the same target (:69). The staging machine has no outbound network, so every candidate fails steps 6-7 and every change would be "withdrawn". | D 8.3; D 11.2 steps 6-8 | Point `TARGET_URL` at a target inside the staging stack.
- C6-3 | Major | **The production check cannot pass.** `smoke.sh` drives the demo device `localdefender-a` (:8080) with the token `dev-mgmt-token-a-change-me` (smoke.sh:22-29). Production puts the demo devices under a `demo` profile, and `deploy-check` rejects `change-me`. Every promote would fail verify and roll back. It would also change a device's switchboard on production. | D 11.1 row 4; D 11.3 step 5; WO-08 | A separate production check: health plus `/ops/status` tag plus read-only probes.
- C6-4 | Major | **Step 5 contradicts step 4.** Step 4 skips services whose content label is unchanged. Step 5 requires "every service running the release's image". But the build commit is baked into every image (D 4.6; WO-03 PASS), so image ids differ in every release and a skipped service never matches. | D 4.6; D 11.3 steps 4-5 | Verify by content label, or record "kept" services in `release.env`.
- C6-5 | Major | **Hosting can keep handing out old device and site images.** Hosting is recreated only when its own label changes. Its environment variables `MD_LOCALDEFENDER_IMAGE` and `MD_SITE_IMAGE` (compose:313, :328, verified) move to `:${MD_TAG}` (D 11.1), so a device- or site-only fix leaves hosting on the old tag. Even new customers would not get the fix, though D 11.6 says they would. | D 11.1; D 11.3 step 4; D 11.6 | Recreate hosting whenever the localdefender or site label changes, or always.
- C6-6 | Major | **The staging copy of the backup is never made.** Staging receives "the encrypted backup ... with a staging-only key", but backups are encrypted only to the owner's key. Who decrypts and re-encrypts (or adds a second recipient), and where, is not designed, and no work order builds it. It has security consequences, so it is not a detail. | D 8.3; D 9.1 "Staging key"; D 11.5; WO-09 and WO-17a | Specify: production backups have two recipients, or the owner's script re-encrypts; assign it to WO-09.
- C6-7 | Major | **Hosting's maintenance flag is lost when hosting is replaced.** It is held in memory and off at startup (WO-10). After step 4 replaces hosting, site creation through the portal relay runs again. An automatic rollback (reverse order) then replaces hosting during that work. D 12 row 21 says this is "Prevented". | WO-10 SPEC; D 11.3-11.4; D 12 row 21 | `md-deploy` turns hosting maintenance back on after each hosting start, or the flag is persisted.
- C6-8 | Minor | How compose files reach production and are versioned for rollback is unspecified (deferred to WO-21). | D 3; D 11.3 | Ship the compose files with `release.env`.
- C6-9 | Minor | Rolling back the first release has no "previous `release.env`". | D 11.4 | Define the baseline release.

## Round-1 findings: confirmed fixed (verified against design text and code)
- **C1:** daily limit no longer resets on deletion (`feedback_quota`); link via `Referer`, and portal pages set no Referrer-Policy (only site.rs does); notice, refused-form behaviour and `q=hardest` specified; `user_id` is TEXT (store.rs:25). All fixed.
- **C2:** SSH key options correct (`man sshd`: `restrict` disables forwarding, does not block commands). 410 handled and replays refused. The restore cursor is now reset by the epoch, but new problems C2-1 and C2-2.
- **C3:** duplicates are grouped at propose; `needs-person` has an exit; class scheme (N, C) defined. All fixed.
- **C4:** the tty claim is now worded as a guard; `needs-ruling` has an exit; the "What's new" line is shown at batch approval. All fixed.
- **C5:**
  - Changes removed mid-branch: fixed, except gaps in the state table (C5-4).
  - Test-weakening exception removed, but the program check has gaps (C5-2).
  - Sandbox PASS rule and commit/tree_clean read outside the sandbox: fixed. `compose-config` is verify.sh's fifth step (verify.sh:21, :81).
  - Migration rule: fixed. The runner skips unknown recorded versions and refuses a changed hash (migrations.rs:141-147).
  - Branch base: only partly fixed (C5-1).
- **C6:**
  - Content label replaces "images that changed", but brings new problems C6-4 and C6-5.
  - Hosting's `in_progress` counter added; new problem C6-7.
  - Burned migration: fixed.
  - `layer1_keys.json` lives in `mailbox-data` (compose:107, :419): fixed.
  - Staging is now a separate machine; new problems C6-1, C6-2 and C6-6.
  - Deploy order covers the 6 compose services, and the 8 images match the Dockerfile's 7 targets plus site: fixed.
  - `live` → `rolled-back` is now in the state table: fixed.

## Spot checks and limits
- **Verified true:** `check_csrf` at handlers.rs:44; `layout(title, user, csrf, body)` and `error_page` passing `None`; one `Mutex<Connection>` in `Store` (store.rs:406-428); migration 6 is the last in the portal store; hosting routes at http.rs:438-452; site creation runs through portal → hosting `site_relay` → `ensure_site`.
- **For the C7-C12 reviewer:** `sessions.created_at` exists (store.rs:35), so the `active_users_7d` item resolves without its fallback.
- **Not checked:** the `claude --help` flags, KVM access, n8n, whether `permitopen` forwarding works with a forced command and no `-N` (a builder will see this at once), and the hosting provision claims in service.rs:282-307 beyond the routes.
- **Inferences (not run):** C2-1 (SQLite counter rolls back on restore), C6-5 (hosting keeps the old tag), C6-7 (rollback window).
