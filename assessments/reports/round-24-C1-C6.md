<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 24 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 10.0 | 0 | 0 | 0 |
| C6 Release | 8.8 | 0 | 1 | 1 |

C6 fails the 9.8 pass mark. The major is new: no earlier round raised it, and the text it rests on has been there since round 8.

### C1 to C5: no findings (they still hold)
- C1 (verified in the text): D 4.2 gives the form without JavaScript, the refusal messages, the session-ended page, the daily limit of 20 and the acknowledgement. D 4.5 states exactly what is sent. D 16.3 covers the one-hand phone layout. Code checks (verified): `check_csrf` at handlers.rs:44; the login redirect to `/login?next=` at error.rs:118; `layout(title, user, csrf, body)` at views.rs:49 with 30 callers; `error_page` at views.rs:101.
- C2 (verified): D 4.4 covers the `rev` cursor, the client keeping the highest `rev` per id, the cursor saved per page after the files are synced, the epoch and uid restore, `/blank` and the deletions log, and the 2-minute tick. The single-connection claim holds: store.rs:404-428 has "one SQLite connection behind a mutex", `Arc<Mutex<Connection>>`.
- C3 (verified in the text): D 8.1 triage has no tools and a schema. WO-13 fixes the schema (class, paraphrase, area list, confidence). Low confidence, a schema failure or a personal-data failure goes to `needs-person`. D 7.1 table 3 and D 6.4 group several items under one change.
- C4 (verified in the text): D 7.1 `batch-approve` records hashes and refuses input that is not a terminal. `approval-check` is called by `change-build` and `release candidate`. D 7.2 `release-approve` hashes `release.env`, `notes.txt`, `compose/` and the commit, and promote refuses on any mismatch.
- C5 (verified in the text and the code): D 10 items 3 to 6 (scenario first, tests add-only, failure ends, conflicts built in sequence). D 8.2 tree-check, D 8.3 gate. The `#[cfg(test)]` count is correct: `grep` gives 42 occurrences in 39 files.

### C6 findings

**C6-1 | Major | A release that breaks the portal cannot be rolled back, and a fix cannot be promoted while the portal is down.**
- Rollback turns maintenance on and reads `in_progress` only through the portal's ops routes. The ops listener is "a second listener" of the portal itself (D 4.4, lines 159-163). D 11.4 (lines 1067-1071): rollback "turns maintenance on and waits as promote does" before it brings the base release up.
- Promote's wait (D 11.3 step 2, lines 1031-1036) handles only "hosting cannot be reached (`in_progress` is `null`, or the maintenance call answers 502)". D 11.4 (line 1090) says "A rollback always goes through when hosting cannot be reached"; nothing covers the portal itself not answering.
- The realistic trigger: the new portal fails to start (a panic or a migration error at startup), so `check` fails (D 11.3 steps 5 and 7) and the automatic rollback starts. Its first call goes to the dead portal: no 200, no 502, no `null`, so the design does not say what happens.
- Either the builder decides (proceed or stop), which is a design decision. Or the rollback stops as row 13, `rollback-stopped`. Then D 6.3 (lines 383-388) accepts only `rollback <tag>`, `rollback --force` (skips only the wait on `in_progress`) and `release resume`, and all three repeat the failing call. So no command goes back, which misses C6's "one command goes back".
- The same gap blocks fixing forward: `release promote` step 2 needs the portal too, and `--hosting-down` covers only hosting (row 46, line 1219).
- WO-17e PASS tests only "a deploy whose new hosting is unhealthy rolls back by itself". It has no case with an unhealthy portal. I searched both files for portal-unreachable wording (`unreachable`, "cannot be reached", "portal down"); the only matches concern hosting, staging or the tunnel.
- Smallest fix:
  - D 11.4 / 11.3: if the portal's ops listener does not answer, rollback goes on. In the automatic case maintenance is already stored as on in `feedback_meta` and `hosting.db` from promote step 2, and nothing can be started through a portal that is down. Rollback then sets maintenance and checks `in_progress` through the base portal once it is up, and logs that it did.
  - Give `--hosting-down` (or a sibling `--portal-down`) the same meaning for promote.
  - Add a WO-17e PASS: "a deploy whose new portal does not start rolls back by itself".

**C6-2 | Minor | "A git tag of the release's name" is unclear.**
- D 4.1 (line 116) defines `name` as the plain name shown to customers, for example "2 December update, 2", as distinct from `tag`. D 10 item 7 (lines 905-906) and WO-17c PASS ("every candidate makes a git tag of the release's name on its commit") say "name".
- A plain name with spaces and commas cannot be a git ref name. Elsewhere the design uses `<tag>` (`rolled-back/<tag>`).
- A builder would settle this safely by using the tag.
- Fix: "a git tag named by the release's tag".

### Re-walk of the release paths (inference from the text unless marked)
- **A set's release.** The order of states, `current` and `live` across candidate, approval, promote and close all hold: `current` moves at `up` step 4; `live` moves at close step 8, after the changes are marked `live`; the branch is removed and the git tag keeps the commit.
- **A supervised release.** Holds. It needs `main` to contain `live`, and it is refused while a set's release is open.
- **The baseline.** Holds: base `none`, no backward check, a failure leaves maintenance on.
- **Automatic rollback inside promote.** Holds (changes stay `staged`, release `promote-failed`), except C6-1.
- **Owner's rollback after close.** Holds: the close steps are undone, the `rolled-back/<tag>` ref is added, `live` moves back. Again except C6-1.
- **After a rollback that left a migration, rolled-back release not in `main`.** The owner merges `rolled-back/<tag>` into `main`. If `main` is also behind `live`, the owner merges `live` too; `loop-status` shows that and `--from-main` requires it. Then `--includes-rolled-back <tag>` passes the migration check, which compares hash per number. The backward check runs against the base, which already ran on the migrated data.
- **The same, rolled-back release already in `main`.** The same path without the first merge.
- **Old code on newer data.** Verified: md-core migrations.rs `apply` iterates only the code's own migrations and records `sql_sha3`, so versions it does not know are ignored, as D 11.2 step 7 claims.

### Round-23 C6 findings: both fixed
- Minor 1 (a rolled-back release never merged into `main`): fixed. D 10 item 7 (release tags, the `rolled-back/<tag>` ref, merge into `main` first). D 11.3 step 8 (the tag keeps the commit). WO-17c PASS (the candidate makes the tag), WO-17e PASS (the rollback adds the ref), WO-18 SPEC (procedure note).
- Minor 2 (the rolled-back record never cleared): fixed. D 10 item 8 ("no longer counts: it is not flagged and need not be named again"); WO-17e PASS ("`loop-status` no longer flags it").
- Residual wording, not deducted: D 10 item 9 still says "main contains rolled-back release <tag>" "while that is so". Item 8's explicit exception and the WO-17e PASS settle it, so no builder is left in doubt.

### Not checked or limits
- Compose's recreate-on-change behaviour, the sshd semantics and the KVM access list: not re-run. They are outside C1-C6 or already marked "to verify".
- I did not open the compose files or `contracts/`. C12 checks the claims about them.
- Op rules: I did not use `codegraph` (it hangs on this host, as the task said) or graphify (the task was a bounded read of named files). I used grep and Read instead. I wrote no files.
