<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 18 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 9.8 | 0 | 0 | 1 |
| C6 Release | 8.8 | 0 | 1 | 1 |

C6 fails the 9.8 pass mark. C5 passes with one minor.

### C1 to C4: no findings
- Revision 19 changed only D 6.3, D 10 items 2c and 8, and D 11.2 step 8 (D 27). None of these touch capture, delivery, triage or the approval gates. `superseded` never reaches promote, and a new candidate gets a new tag and needs a new `release-approve`, so C4 holds (verified).
- I spot-checked these "(checked)" claims against the code, and all were verified:
  - handlers.rs:44 `check_csrf`, :609 `verify_state`, :717 `switch_toggle`, :742 `notice_action` with `enable_egress`.
  - The portal store has migrations 1 to 6 (store.rs:161-168), so 7 is the next free number.
  - md-core/src/migrations.rs:75 forbids DROP, RENAME, DELETE and TRUNCATE in migration SQL.
  - store.rs:407 has the one `Arc<Mutex<Connection>>`.
  - `sessions.created_at` (store.rs:512) and `subscriptions.activated_at` (store.rs:55) exist.
  - views.rs:49 `layout(title, user, csrf, body)` and views.rs:101 `error_page`, both without a state argument.
  - `#[cfg(test)]` occurs 42 times in 39 files, 3 of them in md-hosting/src/store.rs.

### Release state table I built (D 6.3, with 10, 11.2 to 11.4, 12)
| State | Exits |
|---|---|
| candidate-running | → candidate-ready; candidate-failed (reasons in 6.3); superseded (11.2 step 8); base moved → candidate-failed (2c); interrupted → `release resume` |
| candidate-ready | `release-approve` → approved; `release-reject` → rejected; base moved → candidate-failed |
| candidate-failed | `release resume` → candidate-running; `release-reject` → rejected |
| approved | `release promote` → promoting; `release-reject`; base moved → candidate-failed |
| promoting | → closing; → promote-failed (11.3 steps 1 to 3, 7); auto rollback stops → rollback-stopped; interrupted → `release resume` |
| closing | → live (tick re-sends); `rollback` → rolled-back or rollback-stopped |
| live | `rollback` → rolled-back or rollback-stopped |
| promote-failed | `release promote` again; `release-reject` |
| rollback-stopped | `rollback`, `rollback --force`, `release resume` → promote-failed or rolled-back |
| superseded, rejected, rolled-back | terminal |

- Every non-terminal state has an exit (verified from the text).
- D 10 item 8 counts every state except live, rejected, rolled-back and superseded, so the round-17 deadlock is gone.
- 2c leaves superseded unchanged. WO-17c and WO-17e PASS test the superseded refusals.

Change states (D 6.2 against D 10):
- The exits agree with items 2, 2a, 4 and 5.
- After supersession, the changes before the offender stay `reviewed` in the set.
- The offender is `withdrawn` and leaves the set.
- The later changes go back to `approved` and are rebuilt.
- The 11.2 trigger ("every change reviewed or left") then fires a new candidate with a new tag.
- If no change is left, the set closes at the next tick (10 item 2).
- `set-park` and 2b apply until the new candidate starts.

(d) `release-reject` on the set's later candidate is defined (verified): its `staged` and `reviewed` changes become `withdrawn` and the set closes. The earlier offender is already `withdrawn` and outside the set, so it is not touched.

### C5 findings
- **C5-1 | Minor** | It is never said at which step of `release candidate` a set's changes move from `reviewed` to `staged`.
  - Evidence: D 6.2 row `reviewed` says "`staged`, `withdrawn` … by `release candidate`". D 11.2 steps 1 to 10 never set `staged`. D 7.2 builds `notes.txt` (step 10) from changes "that are `staged`". D 6.3 `release-reject` handles "`staged` and `reviewed`" changes of a `candidate-failed` release.
  - Why it matters: if a builder sets `staged` when the candidate starts, the changes are already `staged` at step 8 when the release becomes `superseded`. They then have no exit (`staged` leaves only by promote, `release-reject` or rollback). The set also never meets the 11.2 trigger again, so it stalls.
  - Why only minor: the 6.2 edges `reviewed`→`withdrawn` and `reviewed`→`approved` at the candidate imply the safe answer (after step 8), so a builder can settle it without asking.
  - Smallest fix: in 11.2 step 9 or 10, say "the set's `reviewed` changes become `staged` here, after staging has passed."

### C6 findings
- **C6-1 | Major** | A supervised (`--from-main`) candidate, including the baseline, that fails staging (11.2 step 6 or 7) has no defined outcome.
  - Evidence: D 11.2 step 8 applies to every failure in 6 or 7. It says "repeat 4 to 7 at each change's commit … withdraw it (section 10 item 5). This release becomes `superseded`; the set goes on rebuilding."
  - For a supervised release none of this can be done:
    - There is no set.
    - The `--changes` are change records without commits of their own.
    - Item 5 "resets the branch", but D 10 items 8 and 9 say "the loop never changes `main`".
  - The `candidate-failed` reasons in 6.3 have no "staging failed", and D 12 row 11 gives only "Offender found and withdrawn".
  - Read literally, the path gives a `superseded` supervised release whose `--changes` stay `staged` for ever. Nothing can change them: `release-reject` refuses a superseded release and nothing later changes it. They also cannot be named in a new `--from-main --changes`, which takes only `supervised` changes.
  - Why it is realistic: the baseline release, every loop work order and every protected-path change go through this path (D 8.5, 10 item 8).
  - The common ESCALATE rule in work orders section 1 ("design is silent on something … an operator can observe") would stop the WO-17c builder.
  - Smallest fix:
    - 11.2 step 8 applies to a set's release only.
    - A supervised candidate that fails step 6 or 7 ends `candidate-failed` with the reason "staging failed" (added to the 6.3 list and to D 12 row 11). The owner then runs `release-reject` (its changes return to `supervised`), fixes `main` and starts a new candidate.
    - Add one PASS line to WO-17c.
- **C6-2 | Minor** | The WO-17c PASS list contradicts itself and D 10 item 8.
  - Evidence: one PASS line says "a supervised candidate is accepted while a `superseded` release exists". Later in the same list: "it is refused while a set's release is not yet `live`, `rejected` or `rolled-back`". A superseded release is none of those three.
  - D 10 item 8 includes `superseded`, so a builder can settle it safely.
  - Smallest fix: add "or `superseded`" to the WO-17c line.

Observations I did not deduct:
- D 10 item 2c "every set release not yet promoted" could literally include `rejected` releases. WO-17e PASS ("a waiting set release") and D 12 row 43 ("waiting") settle the meaning.
- D 6.3 and WO-17e still mention changes "still being rebuilt" or "still in the set" when a release is rejected. Since `superseded` exists, I found no path where a rejectable release coexists with a rebuild. The clause is a harmless no-op that can be tested by fixture.
- The format of a release tag is not defined in either document (only "the tag pattern"); this belongs to C12.

### Round-17 findings
- **C5 round-17 major: fixed (verified).** The release is now `superseded`, which D 6.3 defines as follows:
  - `release resume` and `release-reject` refuse it.
  - Nothing later changes it, not even a movement of `live`; 2c excludes it.
  - `loop-status` shows it as history.
  - The owner acts on the set with `set-park` or on its next candidate.
  - Matching PASS lines: WO-13 schema, WO-17c ("leaves this release `superseded`", `set-park` accepted during the rebuild, unchanged by a movement of `live`), WO-17e ("refuse a `superseded` release").
- **C6 round-17 major: fixed (verified).** D 10 item 8 now lists `superseded` among the states that do not block a supervised release. The only leftover is the stale WO-17c wording (C6-2).
- **New problem:** C6-1 is a gap in step 8, which the fix rewrote and which still does not exclude supervised releases. Before revision 19 the same path ended `candidate-failed`, which at least had exits. It is now a dead state, so the fix has made this case worse.

### What I could not check
- Anything that needs execution: KVM, QEMU `restrict=on`, n8n and the `claude` flags. These are left to their "(to verify)" work orders, each with a stated fallback.
- I did not use CodeGraph (it hangs on this host, as the brief says) or Graphify (the task asked for a direct read-only reading). I used grep and read instead.
- I wrote no files.
