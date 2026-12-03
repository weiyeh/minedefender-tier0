<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 4 scoring of C1 to C6: design rev. 5 and work orders rev. 4

Result: C1, C2 and C4 pass at 9.8. C3 is just under at 9.6. C5 (7.8) and C6 (8.6) fail with three majors between them. No blockers.

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 9.8 | 0 | 0 | 1 |
| C2 Delivery | 9.8 | 0 | 0 | 1 |
| C3 Understanding | 9.6 | 0 | 0 | 2 |
| C4 Owner control | 9.8 | 0 | 0 | 1 |
| C5 Change quality | 7.8 | 0 | 2 | 1 |
| C6 Release | 8.6 | 0 | 1 | 2 |

All files are under /opt/git/minedefender-tier0/. "D" means the design file, "WO" the work-orders file.

### C1 Capture (9.8)
- **C1-1 | Minor | Hidden form fields are not validated on POST.** D 4.2 takes the page address from a hidden field. D 4.1 says `page_path` is "Path only, at most 200 characters; or the word `site`". But POST /feedback (D 4.2) lists only three refusals: empty text, over 4000 characters, unknown kind. It does not say what happens to a forged or too-long page address, a hidden `prompt` value other than `hardest`, or a very long User-Agent: refuse, truncate or store empty. WO-04a PASS does not cover it either. (verified)
  - Fix: one sentence in D 4.2, for example "page address not matching the rule is stored as `''`; prompt other than `hardest` is stored as `''`; user agent cut to 300 characters".
- Checked and correct (verified):
  - The login redirect keeps only the path. `error.rs:116-119` builds `next` and `auth.rs:125` `safe_next` does no query handling, so making `src` and `q` a special case is justified. WO-06 SPEC and PASS include it.
  - `error_page` calls `layout(..., None, None, ...)` (`views.rs:101-105`). The marker comment plus response layer answers round-3 C1-2.
  - The portal sets no global Referrer-Policy; only `site.rs:122` sets `no-referrer`. So a same-origin Referer path is available for portal pages.

### C2 Delivery (9.8)
- **C2-1 | Minor | How `restore.sh` blanks rows is not stated.** D 4.4 (Restore, last paragraph) and WO-09 SPEC say `restore.sh` "blanks every row listed ... before the portal starts". With the portal stopped, that has to be direct SQL, presumably through the backup image's `sqlite3`. That SQL must reproduce D 4.1's blanking and take a new `rev` from `feedback_meta.next_rev`. Neither the design nor the work order says so, which means a second copy of the deletion rules lives outside the portal.
  - Fix: name the mechanism (sqlite3 in the backup image, same column list as D 4.1, a new rev per row) and add a WO-09 PASS line comparing the result with a portal-made blank.
- Checked (verified):
  - `Store` is one connection behind a mutex (`store.rs:404-408`), so the cursor argument holds as long as `rev` is taken inside the locked sequence.
  - The uid plus the 409 `identity` answer fixes the id collision after a restore.
  - `allow_back` fixes the 422 on restore resend.
  - The deletions log closes the window between the last pull and a production loss; the remaining window, when the volume itself is destroyed, is stated in D 4.4 and D 9.4. I did not deduct for it (inference: it is bounded to deletions that were never pulled).

### C3 Understanding (9.6)
- **C3-1 | Minor | The area list is not fixed.** WO-13 SPEC defines `area` as "one entry per group of the portal's routes, plus `site`, `device`, `email`, `other`". Neither the design nor the order lists the groups, so the builder chooses them. That is safe, but the list is also what D 13 "Did it help" relies on.
  - Fix: list the areas in WO-13.
- **C3-2 | Minor | Nothing says who may set class D.** Class D (D 6.1) includes "a protected path, or needs an existing test changed". Triage cannot see code (D 8.1: no tools, item text only), and D 6.1 says "class is what triage decides". Nothing says propose may raise an item to D. If it does not, a brief naming a protected path just ends "rejected by check" (D 7.1), and nothing says how that item reaches `needs-ruling`.
  - Fix: one line in D 7.1: "propose may change class to D, with a reason; the batch check moves a brief that names a protected path to table 4".
- Round-3 C3-1 (no area for device or site problems) is fixed: `site` and `device` are in WO-13.

### C4 Owner control (9.8)
- **C4-1 | Minor | The release approval record has no named location.** D 7.2 says `release-approve` "records the time and the SHA-256 of ..." but not where. D 7.1 names `approvals/<batch>.json` for batches only.
  - Fix: `approvals/release-<tag>.json`, using the approval schema.
- Round-3 C4-1 is fixed: D 7.1 now says `batch-approve` "first runs the same program checks again on everything as edited, and refuses a row that fails", and WO-15b PASS includes the URL case.

### C5 Change quality (7.8)
- **C5-1 | Major | The inline-test rule freezes ordinary code, and its "(checked)" claim is wrong.** D 10 item 6 treats "in any other `.rs` file, everything from its first `#[cfg(test)]` line to the end of the file" as a test path, and tree-check says "nothing from the first `#[cfg(test)]` line onward may differ at all". The design says this was checked: "39 source files have inline test modules". The count of 39 is right, but several are not inline modules (verified):
  - `md-portal/src/lib.rs:46` is `#[cfg(test)] mod tests;`. That freezes 318 of its 364 lines, including the configuration and listener code that WO-05a itself edits.
  - `md-hosting/src/lib.rs:35` freezes 156 of 191 lines.
  - `md-layer1/src/lib.rs:25` freezes 142 of 167 lines.
  - `md-hosting/src/store.rs:264` is a `#[cfg(test)]` struct field; that freezes 308 of 572 lines of store logic.

  The effect: ordinary, bounded product changes in these files end `build-failed`, or must be raised as class D. The rule is wrong about the code.
  - Fix: the protected region starts at the first `#[cfg(test)]` that is directly followed by `mod <name> {`. A `#[cfg(test)] mod x;` declaration line and a `#[cfg(test)]` attribute on an item are protected as single lines only. Add a WO-11 PASS case using `md-portal/src/lib.rs`.
- **C5-2 | Major | A set in which every change fails never closes.** D 11.2 starts a candidate only when "every change ... is `reviewed` or has left the set, **and at least one is `reviewed`**". A set closes only through `release-reject` (D 6.3), close (D 11.3 step 8) or a park (D 10 2a/2b). D 10 item 2 says failed changes leave the set and the set goes on. If all of them fail, the set stays open and no candidate starts. Because only one set may be open at a time (D 10 item 2), every later approved change waits indefinitely. The owner could run `set-park` as a workaround, but the design never says to. (verified by grep: no other closing rule exists)
  - Fix: "a set with no change left closes at the next tick (branch and worktree removed)". Add it to WO-16a PASS.
- **C5-3 | Minor | The phase-1 gate stops at the first failure.** Phase 1 (D 10 item 3) expects exactly the new scenarios to fail and every base test to pass. The gate command in D 8.3 step 2, `verify.sh --steps build,clippy,test,site-test`, has no `--no-fail-fast`. `verify.sh:79` runs `cargo test --workspace --locked`, which stops at the first failing test binary, and `site-test` would not run. The test list (WO-01: tests "that ran") would then be incomplete and step 4 would fail. Read literally, every phase 1 ends `build-failed`.
  - Fix: add `--no-fail-fast` to the D 8.3 command.
- Round-3 findings:
  - Fixed: tests weakened through `Cargo.toml` (now a protected path, plus gate step 4 and a WO-11 PASS fixture).
  - Fixed: set membership after failure, park or retry (D 10 items 2 and 2a).
  - Fixed: phase-1 check (D 10 item 3).
  - Fixed: review timeout state (D 6.2 `built` → `session-failed`, retry runs the review only).
  - Fixed: tests weakened by purely added lines (append-only at the end of a file).
  - C5-1 above is a new problem that the add-only fix introduced.

### C6 Release (8.6)
- **C6-1 | Major | Fixes to the base image or image settings never reach unchanged services.** D 4.6 defines `md.content` as the SHA-256 of "that service's binary and static files". D 11.1 row 2 updates a service's tag "only when that image's content label changed". So the following leave the label unchanged and the old image stays in production:
  - a runtime-base rebuild, for example an OS security update through `build-bases.sh`;
  - a Dockerfile change to `ENV`, `USER`, `HEALTHCHECK` or `ENTRYPOINT` (per-service stages at `docker/Dockerfile:90-247`, verified).

  A real fix is silently not deployed. Separately (inference), staging tests the newly built image for those services while production keeps the old one.
  - Fix: compute the label over the binary, the static files, the runtime-base image id, and the final stage's image config (`docker inspect .Config` minus `MD_BUILD_COMMIT`). Add a WO-03 PASS case: a `HEALTHCHECK` change alters that service's label.
- **C6-2 | Minor | The backward check does not say which compose files to use.** D 8.4 sends in "the previous release's image archives" but not the previous release's compose files. D 11.2 step 7 says only "start the previous release's images". A real rollback (D 11.4) uses the previous release's `compose/`. If a supervised release changed compose, running old images under the new compose tests something other than a rollback.
  - Fix: also send in `releases/<previous>/compose/` and run step 7 with it.
- **C6-3 | Minor | No step for a release that needs a new production variable.** D 11.1 says the production file has "secrets required, no defaults" from `/opt/minedefender/env`. When a supervised release needs a new variable, nothing says who adds it or when. The `up` step fails, the deploy rolls back by itself, and the release ends `promote-failed`. That is safe, but there is no pre-check and no procedure. WO-18 covers only token rotation.
  - Fix: have `md-deploy` run the `docker compose config` check with the production env file before maintenance goes on. The WO-18 procedure note should cover new variables.
- Round-3 findings:
  - Fixed: settings-only changes to services that keep their tag (D 11.3 step 4: Compose recreates on a configuration change; `prod-check` compares the config hash).
  - Fixed: the candidate could undo a supervised release (D 10 2b, D 11.2 step 1, D 11.3 step 1).
  - Partly fixed: backward-check inputs and the baseline case. The archives and the baseline skip are added; the compose source is still missing (C6-2).
  - Fixed: backup image outside the release flow (now the ninth archive in `release.env`).
  - Partly fixed: production env file outside the release flow (path defined; no new-variable step, C6-3).
- Checked (verified): old code ignores migration versions it does not know and refuses a changed hash (`md-core/src/migrations.rs:140-158`), so D 11.2 step 7 and the "burned migration" check are sound. Compose has `name: minedefender-phase1` (`docker-compose.yml:36`), so running `up` from a release directory keeps the same project and volumes. The demo devices and `site-image` are left out of the up order, consistent with WO-08's `demo` profile (inference for `site-image`).

### Design versus work orders (my scope)
- Dependencies and parallel groups are consistent. I checked every group against "Depends on", and no two orders in a group edit the same file.
- Every script the design names for C1 to C6 has a building work order: `set-park`/`change-build` (WO-16a), `change-retry` (WO-15b, with the rebuild in WO-16a), `release resume` (WO-17c), `release-reject` (WO-17d), `staging-shell` (WO-17a), `prod-check` (WO-17b), `restore.sh` deletions log (WO-09), `feedback-deletions.log` (WO-04a).
- Spot-checked "(checked)" claims, all verified: `check_csrf` at `handlers.rs:44`; `layout` at `views.rs:49`; `error_page` at `views.rs:101-105`; migration-runner keywords at `migrations.rs:75`; `users.id` TEXT at `store.rs:25`; `sessions.created_at` at `store.rs:35`; `hmac_sha3_256_hex` and `constant_time_eq` in `hmac.rs`; 39 files with `#[cfg(test)]` (count right, description wrong, C5-1).

### Not checked, or out of my scope
- Not checked: hosting's `in_progress` and export claims (WO-10, WO-09 to-verify items), KVM, n8n, the `claude` flags, `site.rs` beyond line 122, and whether every HTML page goes through `layout` (30 or more callers, not enumerated).
- For the C7 reviewer, as an inference: the design gives no retry when sending replies fails. D 7.1 says replies are "sent at once", and D 5.3 has no tick step that resends replies left unsent while production was unreachable.
- Fallback note: the op rules say use CodeGraph and Graphify first. This task forbids codegraph (it hangs on this host), so I used grep, sed and Read. Nothing was written, and no cargo, script or Docker command was run.
