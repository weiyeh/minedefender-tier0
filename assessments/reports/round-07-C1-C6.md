<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 7 strict scoring, C1 to C6 (design revision 8, work orders revision 7)

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 9.6 | 0 | 0 | 2 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 9.6 | 0 | 0 | 2 |
| C6 Release | 8.6 | 0 | 1 | 2 |

Pass mark is 9.8. C1 and C5 each have two minors, so they fail. C6 fails on one major.

### C1 Capture
- **C1-1 | Minor | The acknowledgement has two different exact texts.**
  - Evidence: D 4.2 `POST /feedback` row says: On success: "Received. Thank you." and a link to "My feedback". D 16.3 "Being told it arrived" says: "Received. Thank you. We read every message." WO-04a PASS fixes neither. (verified)
  - Fix: use one string in both places and name it in WO-04a PASS.
- **C1-2 | Minor | A forged or unknown `kind` value on POST has no defined handling.** This is new now that kind is optional.
  - Evidence: D 4.2 lists exactly how untrusted posted values are treated (page address, `prompt`, browser type), and kind is not among them. D 4.1 lists the allowed kinds, including `unsure` "when the user chose none". Nothing says whether `kind=foo` is refused or stored as `unsure`. (verified)
  - Fix: add "a kind other than the four is stored as `unsure`" to the 4.2 GET row, plus one PASS case in WO-04a.
- Still holds (verified in the text):
  - No JavaScript is needed, and the form has one box with an optional kind.
  - The 4.5 notice states what is sent.
  - The limits (1 to 4000 characters, 20 a day) and all the error cases (empty, too long, CSRF, no session, daily limit, feature off returns 404) are specified.
  - The new-answer notice is consistent between 4.2, 16.3 and WO-04b.

### C2 Delivery
- No findings. The `rev`, cursor, epoch, restore, deletion log and `expect_rev` logic is unchanged and sound.
- The `unsure` kind and `reply_seen_at` add no delivery path. Under 4.1's rule ("every insert or update" takes a `rev`), the "seen" updates create churn that the highest-rev rule absorbs. A 409 caused by such an update is retried, or kept pending (4.4, 5.3). (inference)
- Checked against the code (verified):
  - one connection behind a mutex: `md-portal/src/store.rs:407`;
  - migrations end at 6, so 7 is the next free number: store.rs:162-167;
  - `sessions`, `subscriptions.activated_at` (store.rs:55) and `onboarding.step`/`updated_at` (store.rs:85-86) exist.

### C3 Understanding
- No findings. Triage is unchanged: a fixed schema checked by `json-check`, and low confidence or a check failure goes to `needs-person`.
- The `unsure` kind is left to triage (D 16.3). The brief check gains the `EASE:` completeness check and `plain-check` (D 7.1, WO-13, WO-15a). Grouping is unchanged (D 6.4, 7.1 table 3).

### C4 Owner control
- No deduction. `--approve-harder` is enforced by `batch-approve` (D 16.4; WO-15b PASS). The `--ease` statement is enforced by `release-approve` and recorded with the approval (D 7.2, 16.5; WO-17d PASS). `approval-check` still compares brief hashes, and release hashes still bind `promote`.
- Noted, not deducted: D 7.1 lists what `approvals/<batch>.json` holds, and an `--approve-harder` override is not named there separately. "Decision per row" reasonably covers it.

### C5 Change quality
- **C5-1 | Minor | Site tests cannot be compared by name, and the file that would fix it is not in any order.**
  - Evidence: gate step 4 (D 8.3; D 10 item 6) needs every passing test, by name, to still pass, and WO-01 requires `tests.json` to name "every site test that ran". But `backend/site/test/harness.js:9-19` records only pass and fail counts and the names of failures, and WO-01 FILES lists only `scripts/verify.sh`. Site tests are discovered from the directory (`run.js:8`), so new files do not break anything. (verified)
  - Fix: add `backend/site/test/harness.js` to WO-01 FILES ("print each passing test's name"), with a PASS case.
- **C5-2 | Minor | Whether tree-check accepts a new `#[cfg(test)]` item in an existing non-test file is not stated.** This includes the `#[cfg(test)] mod x;` line that a new unit-test file under `src/` needs.
  - Evidence: D 10 item 6 says "Inside such an item nothing may differ" and "new unit tests go in new files". WO-11 PASS tests accepting a new test file and appended lines, but not adding the declaring line. The natural reading (accept a new item) is safe. (verified wording)
  - Fix: one sentence ("a new `#[cfg(test)]` item may be added; an existing one may not change"), plus a WO-11 PASS case.
- Noted, not deducted: D 10 item 6 calls the two `store.rs` occurrences "two struct fields". Line 265 is a field declaration, but line 298 is a field in a struct literal (`fail_next: Arc::new(...)`). The trailing-comma rule covers both.

### C6 Release
- **C6-1 | Major | The reach rule (D 11.2 step 9) still does not list every input of the device image or of a customer container's settings.** For a supervised release the diff is the whole of `live..main`, so these cases occur. Class D explicitly routes `contracts/` changes to supervised work. Items would show "Released" while existing customers' containers lack the fix.
  - Device-image inputs missing from (a):
    - `contracts/`: `docker/Dockerfile:52` copies it, and `md-core/src/schemas.rs` and `orecart.rs` compile contracts I1, I8, I10, I11, I14, I15 and I19 in with `include_str!`.
    - `Cargo.toml` and `Cargo.lock`: `Dockerfile:31`.
  - Container settings missing from (b): settings fixed when a container is created also come from the compose environment of `hosting`.
    - `MD_CUSTOMER_MEMORY_MB`, `MD_CUSTOMER_CPUS` and `MD_SITE_*` are used at `service.rs:197-198,265-266`.
    - `MD_CONTAINER_ENV_EXTRA` is used at `service.rs:256` and listed at `config.rs:60`.
    - (verified)
  - This is the same kind of gap as round-6 C6-1, which was scored Major.
  - Fix: define (a) as "the diff touches any path the image's build stage reads (`Cargo.toml`, `Cargo.lock`, `crates/md-core/`, `crates/md-localdefender/`, `contracts/`, `docker/`, `backend/site/`)". Add to (b) "the `hosting` environment in any compose file". Add one WO-17c PASS case.
- **C6-2 | Minor | D 11.3 step 1 is out of order and contradicts 11.1.**
  - The sentence "`md-deploy` validates `release.env`, checks each archive's SHA-256, loads the images, tags them `MD_TAG`" sits after the `precheck` text, though it belongs to `load`.
  - "Tags them `MD_TAG`" contradicts D 11.1, where each image has its own tag variable and an unchanged image keeps production's existing tag. WO-17b is clear enough to build from.
  - Fix: move the sentence under `load` and say "tags each image as `release.env` names".
- **C6-3 | Minor | `precheck` needs "the installed `deploy-check`" on production, but no order installs it there.**
  - Evidence: D 11.3 step 1 and WO-17b SPEC rely on it. WO-21 installs only "`md-deploy` and `prod-check`", and WO-17b FILES do not include it.
  - Fix: add `deploy-check` to WO-21's install list, and to WO-17b if the rehearsal path needs it.
- Still holds (verified):
  - old code ignores migration versions it does not know (`md-core/src/migrations.rs:122-157`), so the backward-check reasoning holds;
  - the Dockerfile network uses cited in WO-03b match (apt-get at lines 20-23 and 74-76, the pocketbase download at 222-230);
  - `hosting`'s `depends_on` is at compose lines 345-355;
  - `smoke.sh:31-32` already takes `TARGET_URL` and `TARGET_CLASS`;
  - `/healthz` reports only the crate version (`handlers.rs:983`).

### Design and work orders agree
These match between the design and the orders: `--approve-harder` (D 16.4 and WO-15b), `--ease` and `ease-record` (D 16.5 and WO-17d), the `EASE:` part (D 7.1 and 16.4, WO-13 and WO-15a), `unsure` (D 4.1 and WO-04a), the new-answer notice (D 4.2 and WO-04b), and the reach PASS cases (WO-17c). The cited lines in WO-11 FACTS (core `lib.rs:50`, `schemas.rs:257`, portal `lib.rs:46`, hosting `lib.rs:35`, layer1 `lib.rs:25`) are all correct.

### Round-6 findings
Confirmed fixed (verified):
- **C5, `mod x;` files:** D 10 item 6 now covers "any file declared by a `#[cfg(test)] mod <name>;` line", and WO-11 PASS has the case.
- **C5, struct-field end:** the trailing-comma rule is now stated.
- **C5, census:** "42 times in 39 source files" matches grep: 42 occurrences in 39 files, split 34 / 2 / 3 / 3.
- **C6, reach:** `docker/`, `runtime.rs` and `config.rs` are added, with WO-17c PASS cases. The incompleteness remains for other inputs (C6-1 above).
- **Noted then, carried-over image tags:** D 11.7 now keeps every tag a kept release names.
- **Noted then, deploy-check per release:** it now runs in `precheck` (D 11.3 step 1).

### Could not check
- The behaviour of `claude` flags, KVM access, Compose interpolation and the `age` install; these are all marked to verify, with fallbacks.
- Whether the test suite runs offline with a read-only cargo registry; this is to verify in WO-11.

### How I worked
I used no CodeGraph (it hangs on this host, per the task) and no Graphify, because direct reads of the three plan files were enough. Everything was read-only, I wrote no files, and I ran no cargo or scripts.
