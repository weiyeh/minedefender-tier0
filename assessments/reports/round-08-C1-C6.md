<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 8 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 9.8 | 0 | 0 | 1 |
| C6 Release | 8.8 | 0 | 1 | 1 |

C6 fails the 9.8 pass mark. C1 to C5 pass.

### C1 Capture: no findings
- Verified: the acknowledgement now has one exact text, "Received. Thank you. We read every message.", in both D 4.2 (`POST /feedback` row, line 138) and D 16.3 (line 1274). D 2 step 1 ("page says 'Received'") is a summary, not a competing text.
- Verified: a forged kind is stored as `unsure` (D 4.2 line 137: "a kind other than the four is stored as `unsure`"). WO-04a PASS tests it ("no kind chosen, and a forged kind, are stored as `unsure`").
- Checked against code (verified): `check_csrf` is at handlers.rs:44. The login redirect keeps the path only (error.rs:112-122 builds `/login?next=`), which supports the special case D 4.2 describes.
- Every error case is specified: empty text, more than 4000 characters, CSRF failure, no session, the 21st item, and the feature switched off.

### C2 Delivery: no findings (re-confirmed)
- Verified: `Store` holds `Arc<Mutex<Connection>>` (portal store.rs:407). So taking `rev` and committing are serialised, and the proof that the cursor loses nothing (D 4.4) holds. Further support: rows come back in ascending `rev`, the client keeps the highest `rev` per id, and the cursor is saved after each page.
- Restore is handled through the epoch, the uid and `identity` 409s. The deletion log is replayed. `reply_seen_at` correctly takes no `rev`. Writes are safe to repeat (409 with the current row, 410 treated as done). Replies that could not be sent stay pending.

### C3 Understanding: no findings (re-confirmed)
- The triage schema is fixed in WO-13: a class, a paraphrase of at most 300 characters, an area from a closed list of 15, a confidence, and a draft reply. `json-check` and `pii-check` validate it. Low confidence, a schema failure or a personal-data failure sends the item to `needs-person`.
- Grouping is done by propose and checked by program (D 7.1: "every input item ... appears in exactly one table"; links must point to a change in an allowed state).
- Running triage at all depends on G11, which is an owner decision. It is named, with what depends on it and a recommendation, so it is not a deduction.

### C4 Owner control: no findings (re-confirmed)
- `batch-approve` records a hash per approved brief, and `approval-check` is called by `change-build` and `release candidate`. `release-approve` records the hashes of `release.env`, `notes.txt` and `compose/`, and `promote` refuses on any mismatch.
- Sessions cannot write in the loop home. Their working directories are the worktree, the view or an export, and the canary reads `../../machine-id`.
- What the owner sees is specified: the four tables of `batch.md` and `report.md`. Supervised changes go through `change-supervise` records.

### C5 Change quality: 1 minor
- **C5-1 | Minor | Shared test state can be altered by an added test file, and nothing checks for it.** All site test files run in one process and share the harness's `results` object and `assert`. `run.js:8-15` loads every `*.test.js` in sorted order and then prints `results` (verified). A new file such as `zz.test.js` is allowed by tree-check, because new test files may be added. It could empty `results.failures` and zero `results.failed`, or replace `assert` methods, so failing or weakened tests are reported as passing. Gate step 4 ("must still exist and pass") cannot see this.
  - Evidence: D 8.6 already admits that deceptive tests are possible and relies on review. But the review's named checks (D 8.6; WO-16b SPEC) cover only exiting the process, writing outside the temporary directory and printing harness-shaped lines, not altering shared harness or assertion state.
  - Why minor: the design acknowledges the risk class, and the fix is a detail a builder could add safely.
  - Smallest fix: add "alters the test harness, a shared assertion module or a global used by other tests" to the review's named checks (D 8.6, WO-16b), and add a WO-16b PASS fixture for it.
- Observation, not deducted: D 10 item 6 says "new unit tests go in new files" right after allowing a new inline `#[cfg(test)]` item. The rule itself is explicit, so a builder is not blocked. WO-11's PASS could also list acceptance of a new inline `#[cfg(test)] mod t {}` item.
- Checked (verified):
  - 42 occurrences of `#[cfg(test)]` in 39 files.
  - `harness.js:9-19` records counts and failure names only. WO-01 now owns the change that prints each passing test's name (FILES and PASS: `tests.json` lists every site test by name).
  - `verify.sh:19` uses `git rev-parse HEAD`, and `:77-81` are the five steps.

### C6 Release: 1 major, 1 minor
- **C6-1 | Major | Promote and rollback cannot work while hosting is unreachable, which includes a release that breaks hosting.**
  - Evidence:
    - D 4.4: `POST /ops/maintenance` calls hosting first, and "if that call fails the answer is 502 and the portal's flag is not changed".
    - D 4.4 `/ops/status`: `in_progress` is "`null` if hosting is unreachable".
    - D 11.3 step 2: "Maintenance on. Wait until `/ops/status` shows `in_progress` 0, at most 5 minutes; otherwise ... `promote-failed`".
    - D 11.4: rollback runs "under maintenance with the same wait".
  - The consequence: if the new hosting image fails its health check at step 5, the automatic rollback of step 7 has to set maintenance on and wait for `in_progress` 0. Hosting is the broken service, so the call returns 502, `in_progress` stays `null`, and the rollback cannot proceed. The design then gives only D 12 row 13 ("owner decides"). The same applies to the owner's `rollback` after a post-check hosting crash, and to promoting a fix for a hosting that is down. This defeats "one command goes back" in the most likely case where it is needed.
  - Why major: nowhere does the design say how `null` or a 502 is treated, so a builder would have to decide.
  - Smallest fix: state that rollback, and promote when the owner gives an explicit flag, proceed when hosting is unreachable. In that case the portal sets only its own flag (nothing can be in progress in a hosting that is down), `null` counts as 0 for rollback, and this is logged. Add a WO-17d PASS case: a deploy whose new hosting is unhealthy rolls back by itself.
- **C6-2 | Minor | The TLS proxy service is outside the release procedure.**
  - Evidence: WO-08: "The TLS proxy service is WO-21; the file reserves its name and ports". D 11.3 step 4's `up` order lists six services and not the proxy. `release.env` has a fixed key set and "nine archives", with no proxy image. D 11.3 step 5 `prod-check` requires that "every service runs the image tag `release.env` names". Applied literally on production, this check would fail on the proxy, and a change to the proxy's settings would never be applied by promote.
  - Why minor, not major: WO-21 is explicitly to be "written in full detail once the host and name are known", and no current order's builder meets this. A stricter reading could call it major.
  - Smallest fix: in D 11.1, 11.3 and `prod-check`, say how the proxy is treated, for example as a pinned upstream image recorded by digest in `release.env`, brought up last, and checked for health only.
- Re-checked (verified):
  - The device image reads only md-core, md-localdefender (including `assets/`), `contracts/` (included through md-core with `include_str!`), `Cargo.*` and `docker/`. The site image reads only `backend/site/` and `docker/` (Dockerfile:31-66, 118-120, 216-240; md-localdefender's only path dependency is md-core). There is no `.cargo/` directory.
  - Container settings: `mailbox_admin.rs` supplies a one-time setup code at creation. Existing customers are past setup, so its absence from list (b) is harmless (inference).

### Round-7 findings confirmed fixed
- C1 (two acknowledgement texts; forged `kind`): fixed (verified, D 4.2 and 16.3; WO-04a PASS).
- C5 (site tests by name; owner of the harness change): fixed. WO-01 FILES and PASS cover it.
- C5 (new `#[cfg(test)]` item in an existing file): fixed. D 10 item 6 says it "may be added".
- C6 major (reach inputs): fixed. D 11.2 step 9 lists `Cargo.toml`, `Cargo.lock`, `contracts/` and the `hosting` environment in compose. WO-17c PASS tests the `contracts/` case and the compose case.
- C6 minors: fixed.
  - D 11.3 step 1 is now in order and says "tags each one as `release.env` names".
  - `deploy-check` is installed by WO-17b ("installed beside them") and by WO-21.

### Could not check, and method notes
- Not checked: Compose's behaviour when `load` retags a tag that already exists. Inference: D 11.3 says "Already loaded: nothing to do", and WO-17b PASS requires the mailbox container id to stay the same, so a builder can settle this safely. Not deducted.
- Not checked: whether cucumber-rs lets a new steps file shadow an existing step.
- OP rules: CodeGraph was not used because it hangs on this host, as the task says. Graphify was not used because this was a direct read of named files. Fallback: Read, grep and sed. No files were written, nothing was run beyond read-only commands, and kb/ was not scanned. About 12 tool calls.
