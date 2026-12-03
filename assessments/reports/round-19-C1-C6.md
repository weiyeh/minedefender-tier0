<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 19 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 10.0 | 0 | 0 | 0 |
| C6 Release | 8.6 | 0 | 1 | 2 |

C6 is below the 9.8 pass mark, so round 19 fails in my scope. The major is not something the round-18 fix introduced. It is an older gap in how a supervised release is promoted.

### C1 to C4: still hold, no findings
- C1 (verified in code): the login redirect keeps only the path (`handlers.rs:71-72` passes `parts.uri.path()`; `error.rs:116-118`). `check_csrf` is at `handlers.rs:44`. `layout` has no path parameter and 30 call sites (grep count 30). `site.rs:122` sets `no-referrer`. The form wording, limits, errors and acknowledgement are fully specified in D 4.2, 4.5 and 16.3.
- C2 (verified): the store uses one `Arc<Mutex<Connection>>` (`store.rs:407`), which supports the cursor argument in D 4.4. The restore, epoch, uid, deletions log, `/blank` and 409/410 rules are unchanged and consistent.
- C3: the triage schema and its checks (WO-13 SPEC), the `needs-person` path, and grouping (D 6.4, D 7.1 table 3) are unchanged. No finding.
- C4: unchanged (D 7.1, 7.2; `approval-check`; terminal-only scripts). The release-approval side of C6-1 is scored under C6 only, to avoid counting it twice.

### C5: 10.0
- The round-18 minor is fixed (verified in the text). D 11.2 step 10 says "Staging has passed: the set's `reviewed` changes ... become `staged` here". This matches D 6.2, whose `reviewed` row is set by `release candidate`, and the D 11.2 step 8 withdrawal, which acts on `reviewed` changes.
- Rechecked:
  - The set path: the offender becomes `withdrawn` and later changes go back to `approved` (D 10 item 5, D 6.2 `reviewed` row).
  - Add-only tests: verified that `#[cfg(test)]` occurs 42 times in 39 files, broken down as 31+3 `mod ... {`, 2 `pub(crate) mod`, 3 `mod tests;`, and 3 in `store.rs`, matching D 10 item 6 and WO-11 FACTS.
  - Migrations: `sql_sha3` at `md-core/src/migrations.rs:137`, and 7 is the next free portal number (`store.rs:160-168`).
  - The `verify.sh` flags the gate uses (`--no-fail-fast`, `--steps`, `--commit`) do not exist yet. WO-01 SPEC adds them, so this is consistent for a design.
- No new finding.

### C6: 8.6 (1 major, 2 minors)
**C6-1 | Major | A waiting supervised release is not invalidated when a rollback moves `live` back. Rolled-back code can then go live under an approval that did not describe it, and the release's backward check was run against the wrong previous release.** (verified in the text)
- Evidence:
  - D 10 item 2c marks only "every **set** release not yet promoted" `candidate-failed`, "base moved", "so code that was rolled back can never ride back in under an approval that did not name it".
  - D 11.3 step 1 checks only "The set's base".
  - For a supervised release, the only promote guard is containment: D 12 row 33, "a candidate or promote whose branch does not contain `live` is refused". D 12 row 43 covers only "a later set's release".
  - The `--includes-rolled-back` refusal (D 10 item 8) runs at `release candidate` only.
  - WO-17d and WO-17e PASS test only the set case ("promote is refused when the set's base is no longer the current `live`"; "a rollback marks a waiting set release `candidate-failed`").
- Case:
  1. Release R1 (a set) is live.
  2. The owner merges `live` into `main` and builds supervised candidate S, which must contain `live`=R1.
  3. The report and reach use `live..main` = R1..main, so R1's code is not described. The backward check runs R1's images on S's data.
  4. S is `candidate-ready` or `approved` when the owner rolls back R1, so `live` returns to R0.
  5. S still contains R0, so promote is allowed. R1's rolled-back code goes back into production.
  6. `previous` becomes R0 (D 11.3 step 4), but R0 was never backward-checked against S's migrations. "Database changes cannot strand a rollback" is not shown for this case.
- Searched for an existing answer: the "main contains rolled-back release" status line (D 10 item 9) is a display only.
- Smallest fix: in D 10 item 2c say "every release not yet promoted, set or supervised, and not `superseded`". Equivalently, record the `live` commit at candidate time and have `release-approve` and `promote` refuse unless it is still `live`. Add the case to D 12 row 43 and to the WO-17e PASS list.

**C6-2 | Minor | The state of a supervised release's `--changes` during its candidate is described three ways, and nothing guards them in that window.** (verified in the text)
- Evidence: D 11.2 step 10 now sets them `staged` only after staging passes. But:
  - D 6.2 `supervised` row: "`staged`, when `release candidate --from-main --changes <ids>` includes it", which reads as at the start of the candidate.
  - D 11.2 step 8: "(its changes return to `supervised`)".
  - WO-17c PASS: "its changes are `supervised` again".
  - Yet they never left `supervised`. D 6.3 `release-reject` "returns its `staged` changes", so on a staging failure it changes nothing. That is harmless but contradicts the wording.
- The real gap: D 6.2 allows `change-reject` from `supervised` at any time. A change named in a running supervised candidate, or in one that is `candidate-failed` before `release resume`, can be rejected, and step 10 would then make a terminal `rejected` change `staged`. `approval-check` runs only at step 1.
- Why Minor: a builder could settle it safely by refusing `change-reject`/`change-supervise` for a change named in an open release.
- Fix: one sentence in D 6.2 (`supervised` row: "stays `supervised` while its candidate runs; `change-reject` refuses a change named in an open release"). Reword step 8 and the WO-17c line to say the changes "stay" `supervised`.

**C6-3 | Minor | The baseline release has no `live` to check against.** (verified in the text)
- Evidence:
  - D 10 item 8 and D 11.2 step 1: "`main` must contain `live`".
  - WO-17c PASS: "`--from-main` refuses when `main` does not contain `live`" and also "the baseline candidate skips the backward check".
  - Yet nothing says how `live` exists before the first release. Only `loop-install --bootstrap` covers this (WO-12 SPEC line 125). The design and the other work orders never mention bootstrap.
  - The same gap affects the gate's test-list base "(`live`)" (D 8.3 step 4), the reach and `path-tasks` diff `live..main` (D 11.2 step 9, D 16.4), and the migration check against `/ops/status` while no production host exists (D 11.2 step 2; step 5 handles only the data).
- Why Minor: the safe default is obvious (no base: empty tree, no comparison, no applied migrations).
- Fix: one line in D 10 item 8 saying the baseline candidate is cut with no `live`, with these three defaults, and that close creates `live`.

Rechecked and sound:
- Supervised path, other failure points (verified in the text):
  - Approval check, gate, migration and staging-machine failures each end `candidate-failed` with a reason, and the owner runs `release resume` or `release-reject` (D 6.3).
  - The staging or backward check failing now has an exit: `candidate-failed`, "staging failed", then reject, correct `main`, and a new candidate (D 11.2 step 8, D 6.3, D 12 row 11, WO-17c).
  - Release approval: `release-reject` from `candidate-ready` or `approved`.
  - Promote: `promote-failed`, changes stay `staged`, the owner promotes again or rejects.
  - Rollback before close: still `staged`. Rollback after close: back to `supervised` (D 11.4, D 6.2).
- Baseline: the backward check is skipped and a rollback is refused. D 11.2 step 7, D 11.4 and WO-17c/e are consistent.
- Set path:
  - Each failure point has a state and an exit. `superseded` is terminal and history-only.
  - A set candidate that ends `candidate-failed` blocks a supervised candidate until the owner rejects it, which is an explicit exit.
  - A supervised release refused while a set release is open now includes `superseded` in both D 10 item 8 and WO-17c.
- Spot-checks of "(checked)" claims, all verified:
  - The Dockerfile uses `apt-get` and builds `cargo` with the network (lines 21, 74, 48).
  - pocketbase is downloaded from GitHub with a sha256 check (line 230).
  - Every image is `:phase1`, and `MD_NETWORK` is `minedefender-phase1_default` (compose line 317).
  - Customer containers are not compose services: they appear in comments only (lines 14-24).

### Round-18 findings
- C5 minor (when changes move from `reviewed` to `staged`): fixed (D 11.2 step 10). Verified.
- C6 major (a supervised candidate that fails staging had no outcome): fixed (D 11.2 step 8, 6.3, 12 row 11, WO-17c). Verified. The fix left the wording gap in C6-2.
- C6 minor (WO-17c omitted `superseded`): fixed. WO-17c PASS now reads "not yet `live`, `rejected`, `rolled-back` or `superseded`". Verified.

### What I could not check
- No code was run (read-only; no cargo or scripts).
- I did not check KVM access, the n8n version or the `claude --help` flags on this host. They are outside C1-C6 or marked "(to verify)" with fallbacks.
- I did not verify the hosting export route (D 11.5, to verify WO-09 with a fallback) or `sessions.created_at`.
- I did not use CodeGraph, because the task said it hangs on this host, or Graphify, because the evidence needed was exact text and line numbers in three plan files and a few source files. I used grep and Read instead, as the operating rules' fallback policy requires. Nothing was written.
