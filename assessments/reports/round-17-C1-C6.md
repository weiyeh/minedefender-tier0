<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 17 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 9.0 | 0 | 1 | 0 |
| C6 Release | 9.0 | 0 | 1 | 0 |

Result: C5 and C6 fail the 9.8 pass mark. Both majors come from one undefined term that the round-16 fix introduced: a `candidate-failed` release that "is finished". One sentence fixes both (below).

### C1 to C4: no findings (verified against the text and code)
- C1 (D 4.2, 16.3): the form, refusals, CSRF and no-session cases, the 20-a-day limit, the acknowledgement and the notice are all unchanged since round 16. Code claims checked: `check_csrf` handlers.rs:44; `layout` views.rs:49; `error_page` views.rs:101; `/login?next=` error.rs:118; `no-referrer` site.rs:122.
- C2 (D 4.4): cursor, `rev`, epoch, restore and deletion log are unchanged. Checked: one connection is `Arc<Mutex<Connection>>` (store.rs:407-428); the migration runner forbids DROP/RENAME/DELETE/TRUNCATE (migrations.rs:75); the portal's last migration is 6 (store.rs:167), so 7 is next.
- C3: unchanged. Triage schema, `json-check`, `needs-person` and grouping are in WO-13 and WO-15a.
- C4 (D 7.1, 7.2): the new rule that a row with new words is refused without `--approve-harder` is enforced by `batch-approve`, a script. WO-15a and WO-15b PASS test both the mark and the refusal. `change-retry --approve-harder` is recorded and refuses piped input (WO-15b).

### C5 findings
**C5-1 | Major | The round-16 fix leaves the first release (R1) half-alive: the owner is told to act on a release the design calls finished, and the actions are not defined once a newer candidate exists.**
- D 11.2 step 8 says R1 "becomes `candidate-failed`, reason 'change withdrawn', and is finished".
- D 6.3 (lines 367-371) lists "change withdrawn" among the `candidate-failed` reasons and then says, for every reason: "The set stays open. The owner runs `release resume <tag>` to try again, or `release-reject <tag>`."
- D 6.3 (line 382) allows `release-reject` from `candidate-failed` with no exception. WO-17e PASS tests it the same way ("works from `candidate-failed`, ...").
- "Finished" is defined only for `rolled-back` (D 6.3 line 381).

Walk-through (the design text describes this sequence; the outcomes are inference from it):
1. Set formed; changes 1 to n reviewed; candidate 1 (R1) runs.
2. Staging fails and is traced to change 2. Change 2 becomes `withdrawn`; changes 3 to n go back to `approved` and are rebuilt.
3. While they are rebuilt, `release-reject R1` is a designed path: 6.3's "being rebuilt after a withdrawal" clause covers exactly this window. It abandons the set.
4. After candidate 2 (R2) has started, nothing says whether R1 can still be resumed or rejected:
   - `release-reject R1` would turn "the set's `staged` and `reviewed` changes" (now R2's) to `withdrawn` and close the set. That destroys R2 under an old tag.
   - `release resume R1` would rerun a superseded attempt on a branch that was reset.
5. Also undefined: what `loop-status` shows for R1 during and after the rebuild (D 6.4 lists "every open ... release"; is R1 open?), and whether a later rollback rewrites R1's reason to "base moved" (D 10 item 2c, "every set release not yet promoted"), which per item 2b tells the owner to run `release-reject`.

A builder has to decide all of these, and the owner can see each choice. Hence Major.
- Case (c), checked: if the offender is the only change, the set has no change left and closes at the next tick (D 10 item 2). R1 is left on its own, with the same open questions. If the offender is the last change, R2 starts at once, and nothing else goes wrong except R1.
- Case (b), the tick during the rebuild: defined. The set goes on rebuilding (11.2 step 8), and the tick's start condition (11.2, first paragraph) fires once every change is `reviewed` or has left the set.
- Smallest fix, one sentence in D 6.3 that also clears C6-1: "A `candidate-failed` release with reason 'change withdrawn' is finished. `release resume` and `release-reject` refuse it. The owner acts on the set through `set-park` or on the next candidate. A later rollback does not change its reason. `loop-status` shows it once as history, not as open, and section 10 item 8 does not count it."
- Then add to WO-17e PASS: resume and reject of such a release are refused. Add to WO-17c PASS: a supervised candidate is accepted after one.

### C6 findings
**C6-1 | Major | D 10 item 8 refuses supervised releases forever after any staging withdrawal.**
- Evidence: D 10 item 8: "It is refused while any set's release exists that is not yet `live`, `rejected` or `rolled-back`." WO-17c PASS tests the same rule.
- R1 from 11.2 step 8 stays `candidate-failed` and "is finished", so it never reaches any of those three states. Every later supervised candidate is therefore refused, including the loop's own work orders and every protected-path fix (D 8.5).
- The owner's only way out is `release-reject R1`. Nowhere is the owner told to do that. If done while the set is still rebuilding, or while R2 waits, it closes the set and withdraws R2's changes (C5-1).
- This happens after every staging failure traced to one change. The design does not answer it anywhere: I searched "finished", "not yet `live`" and "candidate-failed"; only `rolled-back` is called finished, and D 12 row 11 just points to 11.2 step 8.
- Smallest fix: the C5-1 sentence, or add "or `candidate-failed` 'change withdrawn'" to item 8's list, plus the WO-17c PASS case.
- Rest of C6 confirmed:
  - Eight images match compose (`image:` lines 62-370); the backup image is the ninth archive.
  - The Dockerfile's network use matches 11.1: `apt-get` at lines 21 and 74, the pocketbase download at 222-233.
  - The backward check and the burned-migration check protect rollback.
  - `up` never runs `down`, and customer containers are not touched.
  - G1 is an owner decision, named with what depends on it and a recommendation, so it is not a deduction.

### Round-16 findings
- C5 major (a set's release during a rebuild had no defined end): **partly fixed.** The set's side is now defined: 11.2 step 8, 6.3's reject clause, items 2a and 2b, WO-17c and WO-17e. The release's own end is not; it is replaced by C5-1 and C6-1 above.
- C5 minor ("may" make harder when new words are present): **fixed** in D 7.1 lines 506-510 ("refuses such a row without the flag"). WO-15a and WO-15b PASS match.
- C5 minor (WO-16b "is reviewed on"): **fixed.** WO-16b now reads "requeued, rebuilt and then passes it", which agrees with D 10 item 2 ("joins the end of the queue").

### Method and limits
- Read in full: rubric sections 1-3, design revision 18 (all 1683 lines) and work orders revision 17 (all 417 lines).
- Code spot-checks (verified): handlers.rs:44, 609, 717, 742; store.rs:195 `SEED_PLANS`; `#[cfg(test)]` occurs 42 times in 39 files; smoke.sh:31 `TARGET_URL`. The work orders' `/healthz` at handlers.rs:983 is the function body; the function starts at 982, which is harmless.
- Not checked: host facts (KVM, n8n, `claude --help`, sshd). They are outside C1-C6 or marked "(to verify, WO-n)" with fallbacks.
- Operating rules: CodeGraph was not used because the task says it hangs on this host. Graphify was not used because this was a direct reading of three named plan files and the task was read-only. Nothing was created, edited or written, including in tmp/.
