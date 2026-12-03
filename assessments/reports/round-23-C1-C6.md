<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 23 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 10.0 | 0 | 0 | 0 |
| C6 Release | 9.6 | 0 | 0 | 2 |

C6 fails the 9.8 pass mark by one minor. Both minors come from the same gap: the design never says what happens, after a rollback, to the rolled-back release's commits or to the record of them. One small text fix (below) closes both.

### C1 to C5: no findings
- C1 (verified in code): the login redirect keeps the path only. `handlers.rs:71-72` passes `parts.uri.path()`, and `error.rs:116-121` with `auth.rs:125` builds `/login?next=<path>`. So the special case for `src`/`q` in D 4.2 is needed and is specified. Also confirmed: `check_csrf` is at `handlers.rs:44`; `layout(title, user, csrf, body)` is at `views.rs:49` with 30 callers; `error_page` takes no user (`views.rs:101`); `Referrer-Policy: no-referrer` is set at `site.rs:122`. The form, the acknowledgement, the limits (4000 characters, 20 a day) and every error case are specified in D 4.2. Nothing needs JavaScript.
- C2 (verified): `Store` holds one connection behind a mutex (`store.rs:407`, `:428`), so the cursor argument in D 4.4 holds. The restore and epoch handling, the deletions log and `/blank` have not changed since round 22 and still hold.
- C3: the triage schema, the `needs-person` route and the grouping (D 6.4, D 7.1 table 3, WO-13, WO-15a) are unchanged and still hold.
- C4: no new owner command bypasses an approval. `--includes-rolled-back` is a flag on the owner-run `release candidate --from-main`, and that candidate still needs `release-approve` with its hash check (D 7.2, 10 item 2c).
- C5: unchanged. WO-16a's PASS adds "no set is formed while production has a migration that `live` lacks", which is consistent with D 10 item 7.

### C6 findings

**C6-1 | Minor | No step for the owner when the rolled-back release was never merged into `main`**
- What: in case (a2), R2 added migration N, was rolled back, and the owner had not yet merged R2 into `main`. Then `main` lacks N. D 10 item 7 says the next release must come "from `main` that still contains that migration unchanged". "Still" assumes `main` already has N, which is only true in case (a1). Nothing tells the owner to merge R2's commit into `main` first. Item 8 ("has fixed or reverted its behaviour on `main` while keeping its migrations") assumes the same.
- Nothing guarantees R2's commit stays reachable:
  - D 10 item 9 says only that a rollback "records the commits of the release it undid".
  - At close, only the worktree is removed (D 11.3 step 8, D 11.7). What happens to `set/<n>` after close is never stated.
  - Every other way a set ends removes its branch: parking (10 item 2a), `release-reject` (6.3), an empty set (10 item 2).
  - So a builder could delete the branch at close. After the rollback, R2 would then be reachable only through `live`'s reflog, which git expires (inference: git defaults). The exact SQL cannot be rebuilt from production, because the `migrations` table stores only the hash (verified: `md-core/src/migrations.rs:131-155`).
- Why Minor and not Major (judgement call, inference): the required end state is stated and checked by program (burned-migration check; `--includes-rolled-back`; WO-17c PASS). The commit hash is recorded. Nothing in the text removes the branch at close. And the only route consistent with item 7's "named with `--includes-rolled-back`" is to merge R2's commit. So the WO-18 builder can write the step safely. This case is likely, though: a rollback usually comes before the owner merges, because "main is behind live" until they do (10 item 9).
- Smallest fix:
  - The rollback keeps a ref to the undone release's commit (for example `rolled-back/<tag>`).
  - D 10 item 7: "if `main` lacks it, the owner first merges that ref into `main`".
  - D 11.3 step 8 / D 11.7: say whether a closed set's branch is kept.

**C6-2 | Minor | The "rolled-back" record never clears**
- What: D 10 item 8 refuses a supervised release "when `main` contains the commits of a release that was rolled back, unless the owner names that release". D 10 item 9 has `loop-status` show "main contains rolled-back release <tag>" "while that is so". D 12 row 42: `main` is "flagged while it contains the rolled-back commits".
- The problem: the required next release (D 10 item 7) puts R2's commits into `live` and `main` for good. Read literally, every later supervised release must name R2 again, and `loop-status` flags it forever. No passage clears the record once a release that named it has gone live (searched: "rolled-back", "includes-rolled-back", "while that is so"). The case is real: every later work order of the loop and every protected-path change is a supervised release.
- Why Minor: implementing it literally is safe, only noisy. The obvious reading ("only commits not already in `live` count") is one a builder could adopt, but the text does not say so.
- Smallest fix, one clause in item 8: "a rolled-back release no longer counts once a release that named it with `--includes-rolled-back` has gone live."

C6 score: 10 − 0.2 − 0.2 = **9.6**.

### C6: walk-through of the questions you asked
- **(a1) R2 already merged into `main` before the rollback.** The owner fixes R2's behaviour on `main` and keeps N, then runs `release candidate --from-main --includes-rolled-back R2`.
  - Step 1 passes: `main` contains `live` (R1).
  - The migration check passes: N is present with the same hash.
  - The backward check runs R1 on data that already has N. Fine: the runner ignores versions it does not know (verified: `apply` iterates only the code's own list, `migrations.rs:141-158`).
  - Changing N's SQL instead would make the runner fail with `HistoryRewritten` (verified, `migrations.rs:147`). So "a correction is a new migration" is required by the code, not only a preference.
  - Stated and workable, apart from C6-2.
- **(a2) R2 not merged.** See C6-1.
- **(b) A set open when the rollback happens.** If it has no candidate yet, it is parked (10 item 2b) and not formed again while N is missing from `live` (item 7; WO-16a PASS). If it has a candidate, the candidate becomes `candidate-failed`, "base moved" (2c). The owner must `release-reject` it before `--from-main` is accepted (item 8). Owners can work this out from the refusal. Consistent; no deduction.
- **(c) `md-deploy clean`.** Bounded and consistent: it keeps the running release, its base, the last 5 releases that went live, every image tag a kept release names, and any image a container uses, and it logs what it removes (D 11.7). This matches the 11.4 refusal clause ("needs files removed by hand") and the WO-17b verb list and PASS.
- **(d) The two D 6.3 wording fixes.** Both are present.
  - The `promote-failed` baseline exception matches 11.3 step 7, 12 row 50, and WO-17e PASS ("`release-reject` of a baseline in `promote-failed` turns maintenance off").
  - The `rollback-stopped` sentence ("on, unless the rollback had already turned it off and stopped while undoing the close") matches the step order in 11.4.
  - Not deducted: D 12 row 13 still says "maintenance stays on" without the exception. Both texts lead to the same implementation (a stopped rollback leaves the flag alone), and row 13 refers to 6.3.
- **Rubric words for a 10.** One command each for candidate, promote and rollback: met. No customer data lost: met (backup before every deploy, never `down`, volumes kept). Existing containers: G1 is named as an owner decision with what depends on it and a recommendation, so no deduction. Database changes cannot strand a rollback: met by the backward check, "one step back", and the burned-migration rule, apart from the two gaps above.

### Round-22 findings
- C6 major (the way forward after a rollback that left a migration): **fixed in substance** (verified in text).
  - Fixed and consistent across D 10 items 7 and 8, D 12 row 28, WO-16a, WO-17c, WO-18: the permanent-migration rule, no new set until `live` carries N, the `loop-status` message, approved changes waiting in the queue, and "keeping its migrations".
  - What remains is the two minors above, and C6-1 only bites when R2 was not merged.
- C6 minor (D 6.3 `promote-failed` and maintenance): **fixed** (verified).
- C1 to C5 at 10.0: **re-confirmed**.

### What I could not check
- No code was run (read-only task). Git's reflog and prune timings are git defaults, not observed in this repository, which has no commits (inference).
- Not re-verified this round: the hosting export route, `hosting.db` storing credentials in clear text, and the 42 `#[cfg(test)]` sites (all relied on as checked in earlier rounds).
- Operating rules: I did not use CodeGraph (your brief forbids it; it hangs on this host) or Graphify (the task was reading two named documents and source files). I used direct reads and grep instead, and wrote nothing.
