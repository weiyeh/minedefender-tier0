<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 20 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 10.0 | 0 | 0 | 0 |
| C6 Release | 8.6 | 0 | 1 | 2 |

C6 fails the pass mark. Its one major is new; the round-19 major is fixed.

Method: I read the whole design (rev 21, 1750 lines), the whole work-order file (rev 20) and rubric sections 1-3. Codegraph was not used (forbidden for this task: it hangs on this host). Graphify was not used because it writes output files and this task was read-only. I used grep and Read instead. Nothing was written.

### C1 to C5: no findings
- C1 (verified in text): D 4.2 covers the form with no JavaScript, the exact notice of 4.5, the acknowledgement, the 20-a-day limit, 4000 characters, the CSRF and session-ended cases, and the 404 when the feature is off. No change since round 19 affects it.
- C2 (verified in text and code): the cursor and `rev` rule, epoch and uid matching, `/blank`, and the deletions log (D 4.4) are intact. The single-mutex connection claim holds (`store.rs:407,428`).
- C3 (verified in text): triage schema (WO-13), `needs-person` on low confidence, schema failure or personal-data failure, and grouping (6.4, 7.1 table 3) are unchanged.
- C4 (verified in text): approvals are hash-bound (7.1 `approval-check`, 7.2). The new base check (10 item 2c, 11.3 step 1) strengthens release approval. WO-17d PASS tests the refusal for a set's release and for a supervised one.
- C5 (verified in text): tests are add-only (10 item 6), the gate compares test lists (8.3), and a failed build has a defined end. The rule that `change-reject` refuses a change named in an open release (6.2) closes the round-19 gap.

### C6 findings
**C6-1 | Major | What a rollback goes back to is defined only for one rollback straight after one promote.**
- Evidence:
  - D 11.4 (line 1042): "Points `current` at the previous release directory".
  - D 11.1 (line 941): "`current` and `previous` are links".
  - D 11.3 step 4 (line 1019) is the only place that sets `previous`.
  - WO-17b gives `md-deploy` a `rollback` verb with no tag.
- What happens (inference from that text):
  - Nothing says what `previous` becomes after a rollback. After rolling back R2, `current` and `previous` both name R1.
  - A second rollback is the caller's case "rollback of a rollback's target" (R1 was itself bad). Done literally, nothing differs, so `up` changes nothing and `check` passes. Yet 11.4 still undoes R1's close, marks its changes `rolled-back` and moves `live` back to R0, while production keeps running R1.
  - That breaks the design's own definition: "`live` ... always points at the commit running in production".
  - The same gap applies after a `promote-failed` automatic rollback (`previous` = `current` = R1).
  - `rollback <tag>` naming a release older than the one `current` names is neither refused nor defined.
  - A rollback while another release is `promoting` with an unfinished intent (crash after step 4 has already repointed `current`) is not refused. Also, 2c's "not yet promoted" would then mark a release that is half on production as `candidate-failed`, and its only exit, `release-reject`, does nothing on production. (inference)
- Not answered elsewhere: I searched every "previous" and "rollback" in both files. 12 row 27 only points back to 11.4. No WO-17b or WO-17e PASS covers two rollbacks in a row. So a builder must decide the rule.
- Smallest fix:
  - The rollback target is the release recorded as the undone release's base (2c), and `md-deploy rollback <target-tag>` repoints both links.
  - `rollback <tag>` is refused unless the tag is the release `current` names, while any release is `promoting` or interrupted, and when the target's directory was removed by `loop-clean` (it keeps 5).
  - Add a WO-17e PASS: two rollbacks in a row end with production on R0 and `live` at R0.

**C6-2 | Minor | The baseline release's "base" is not defined.**
- Evidence:
  - D 10 item 2c: "Every release has a base: the `live` commit at the moment its candidate started"; approval and promote are refused "unless that base is still the current `live`".
  - D 10 item 8: the baseline is "cut before any `live` exists". It lists the test list, diff and migrations, but not the base.
  - WO-17c PASS: "every candidate records its base commit".
- A builder can settle it safely: record base `none`, and accept only while no `live` exists. That also makes a second concurrent baseline candidate "base moved" once the first one closes.
- Fix: one sentence in item 8.

**C6-3 | Minor | `release resume` on a release marked "base moved" is undefined.**
- Evidence:
  - D 6.3 offers resume for every `candidate-failed` reason: "The owner runs `release resume <tag>` to try again, or `release-reject <tag>`".
  - D 11.2 says resume continues with the next attempt. Step 1, which records the base, is not re-run.
  - D 10 item 2b names only `release-reject` for this case.
- If resume is allowed, it spends staging attempts on a release that approval will always refuse. No harm follows, but a builder meets the question.
- Fix: "`release resume` refuses a release whose reason is 'base moved'", plus one PASS line in WO-17e.

### C6 points the caller asked me to press (verified in text unless marked)
- (a) Exits after `live` moves:
  - A set's release closes, a supervised release closes, or a release is rolled back: each waiting release (a set's, a supervised one, or one already `approved`) becomes `candidate-failed` "base moved", and `release-reject` is allowed from that state (6.3).
  - A set that has not reached its candidate, including one rebuilding after a `superseded` release (11.2 step 8), is parked automatically (2b).
  - A supervised release's `staged` changes go back to `supervised`. A set's changes become `withdrawn` or `approved`, then `change-retry`.
  - Whether `promote-failed` counts as "not yet promoted" is unclear, but either way 11.3 step 1 refuses the promote and `release-reject` is allowed: no dead end.
  - The one dead end is the chained rollback (C6-1).
- (b) Mid-promote: the one lock (5.3) prevents concurrency. `live` moves only at close (11.3 step 8). An automatic rollback before close does not move `live` (11.4). Only the interrupted-promote case is open, included in C6-1 (inference).
- (c) Baseline: item 8 covers the test list, diff, migrations and the creation of `live`. Gate cache: no base, so it starts empty, which a builder settles safely. `loop-install --bootstrap` takes `main` (WO-12). `customer-words` reads "an export of `live`" (16.4, WO-13b) with no bootstrap rule; that belongs to C12/C13, so I did not score it. The base is C6-2.
- (d) Items 2b, 2c, 8 and 9 read together: no contradiction found. 12 row 33 ("branch does not contain `live`") is weaker than 2c but consistent with it.

### Round-19 findings
- C6 major (rollback could let rolled-back code go live under an old approval): fixed. 10 item 2c covers every release, 11.2 step 1 records the base, 11.3 step 1 refuses, 12 row 43, WO-17c/17d/17e PASS.
- Minor (supervised `--changes` state described three ways): fixed. 6.2 `supervised` row, 10 item 8 and 11.2 step 10 now agree; WO-17c "staged only after staging has passed".
- Minor (`change-reject` on a change in an open release): fixed. 6.2 row and WO-17e PASS.
- Minor (baseline): mostly fixed (10 item 8, WO-17c PASS). What remains is C6-2.

### Code claims spot-checked (all verified)
- `docker.rs:116` and `tests.rs:1812` have `0.0.0.0`.
- The migration runner rejects DROP, RENAME, DELETE and TRUNCATE (`migrations.rs:75-90`). It ignores applied versions it does not know (`apply`, lines 124-160), which supports the backward-check claim in 11.2 step 7.
- `check_csrf` is at `handlers.rs:44`; `verify_state` at :609, `switch_toggle` at :717, `notice_action` at :742.
- `layout` is at `views.rs:49`, `error_page` at :101, and the `/login?next=` redirect at `error.rs:118`.
- Portal migration 6 is the last (`store.rs:167`); `SEED_PLANS` is at `store.rs:195`.
- `smoke.sh:31-32` has `TARGET_URL`. The Dockerfile's `apt-get`, `cargo` and pocketbase download lines are as cited. Compose `depends_on` is at 345-355, with the `:phase1` tags.

### Not checked
- The host claims (n8n version, KVM access list, `claude --help` flags).
- How the first release on the real production host (WO-21) will be rolled back, since that host starts with no `previous` link. WO-21 is explicitly deferred, so I made no deduction.
- That forward movement of `live` marks a waiting release "base moved" is in the WO-17d SPEC (D 10 item 2c) but has no PASS line. That is for the C12 reviewer.
