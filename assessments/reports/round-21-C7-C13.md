<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 21 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.8 | 0 | 0 | 1 |
| C13 Customer ease of use | 10.0 | 0 | 0 | 0 |

All seven pass (9.8 or above). Method: I read the whole design (rev 22, 1773 lines), all of work orders rev 21, rubric sections 1 to 3, policy section 7 and the OP rules. codegraph was not used because it hangs on this host, and graphify was not used for two documents I read directly. I made no writes.

### C7 Closing the loop: 10.0, no findings
I traced two rollbacks in a row against D 11.4 and D 6.4 (verified in the text):
- **First rollback (R2):** R2's close steps are undone. Its "What's new" entry is withdrawn. Its items go to `planned` with `allow_back`. The fixed text "This fix was withdrawn. We are working on it." goes only to items that had been told `released` or `released_new`. Its changes become `rolled-back` (`supervised` for supervised ones), which is row 3, so "Planned".
- **Second rollback (R1):** the same happens one release back, because 11.4 rolls back to the `base_tag` of the release `current` names.
- **Item linked to changes in both R1 and R2:** after the first rollback it shows Planned (row 3 comes before row 5). At the second rollback it is sent nothing, because it was last told Planned, not released.

Nothing is left saying "Released" for code that is not running. The approved `reply_released` is sent again only on a later move to `released`.

### C8 Security: 10.0, no findings
Revision 22 added `base_tag`. It is a `release.env` value with a fixed pattern ("a tag, or `none`", D 7.2), validated by `release candidate`, `release-approve`, `release promote` and `md-deploy`. So the base path that `md-deploy rollback` reads cannot be used to escape its directory. Nothing else in revision 22 touches tokens, accounts or sessions. Verified in the text.

### C9 Privacy and the nine rules: 10.0, no findings
Revision 22 changes nothing in the D 9.3 or D 9.4 tables, the export or the notice. The retention claims in the notice ("within 30 days") still match D 11.5 and D 9.3. Verified.

### C10 Resilience and operation: 9.8
- **C10-1 | Minor | The four rollback refusals (new D 11.4) do not say how they apply to a repeated rollback or to the automatic rollback inside a promote.**
  - **Repeat:** D 11.4 points `current` at the base release first, then runs `up` "under maintenance with the same wait". A wait that runs out, or a failed `check`, therefore leaves the release `rollback-stopped` with `current` already naming the base. D 6.3 then accepts only "`rollback <tag>` again, `rollback <tag> --force` or `release resume <tag>`". But refusal 1 of D 11.4 refuses "the tag given is not the release `current` names". The same clash is inside WO-17e's own PASS: "a rollback naming a release that `current` does not name is refused" versus "`rollback --force` completes it". It also undercuts D 6.3's "each step is safe to repeat" for a resumed rollback.
  - **Baseline:** D 11.3 step 7 always rolls back automatically on a failure in step 4 or 5. D 11.4 refuses to roll back the baseline. The outcome of a failed first production deploy is not written down: is it `promote-failed` or `rollback-stopped`, is maintenance on or off, and does production keep running the failed baseline?
  - **Why Minor, not Major:** each part has one safe reading a builder can find. The explicit D 6.3 allow-list wins, and D 11.3 step 7 says `promote-failed`. 11.3 step 4's "already so, if the step is run again" shows the intended idempotence.
  - **Smallest fix:** one sentence in D 11.4: "The refusals apply when a rollback starts. A rollback that is `rollback-stopped` or resumed continues against the base it recorded, whatever `current` now names. In the baseline's promote no rollback is attempted: the release is `promote-failed` with maintenance <on/off>, and production keeps the baseline." Add the matching PASS line to WO-17e.

Checks with no deduction:
- **Release state table rebuilt:** every state has an exit or is terminal. `superseded`, `rejected` and `rolled-back` are terminal. "Base moved" reaches exactly `candidate-running`, `candidate-ready`, `candidate-failed`, `approved` and `promote-failed` (D 10 item 2c). `release-reject` is allowed from exactly the four states those become or already are. Verified.
- **D 12 rows checked against the new D 11.4:** 12, 13 (now says "the base release's directory"), 25, 27, 33, 43, 45, 46. All have end states and are consistent. Row 43 does not repeat that the answer is `release-reject`, but D 10 item 2c says so.
- **The four refusals: what the owner is told and can do.**
  - Wrong tag: told, and runs it with the right tag.
  - Unfinished promote: told to run `release resume`, or wait for the automatic rollback.
  - Baseline: told, nothing changes.
  - Base directory gone: told, nothing changes, production keeps the current release.

  These are defined outcomes. The refusal for a base directory that is gone follows a stated limit: D 11.7 keeps the last 5 releases. It is not an unlisted failure. Inference: it is reachable only after five rollbacks in a row.
- **Note, not deducted:** D 6.3's list of `candidate-failed` reasons omits "base moved" and says generally "The owner runs `release resume`". D 10 item 2c is specific ("`release resume` refuses"), and WO-17e tests it. Aligning the list would remove a small trap.
- **Note, not deducted (inference):** nothing refuses promoting another release while one is `rollback-stopped`. If the owner chose to fix forward, the stopped release would have no command that is accepted. I did not count this because the path is unlikely (the next release contains the code being rolled back).

### C11 Measurement and learning: 10.0, no findings
The D 13 measures, sources and weekly template are unchanged. Rollbacks are counted with their cause from release `history`. Verified.

### C12 Executability: 9.8
- **C12-1 | Minor | The rule that `change-reject` refuses a change named in an open release has no clear owner.**
  - Evidence: WO-17e PASS includes "`change-reject` refuses a change named in an open release". WO-17e FILES do not list `scripts/change-reject.sh`, and WO-17e SPEC does not cite D 6.2, where the rule is (`supervised` row). WO-15b owns the script and cites D 6.2. But its PASS does not test the refusal, and no release files exist until WO-17c.
  - This is the same pattern as round 20's C12 finding, now for the release-aware rule. It matters only for `supervised` changes: for loop-built changes the D 6.2 state table already refuses `staged`.
  - **Smallest fix:** add `scripts/change-reject.sh` (extended: refuses a change named by an open release, D 6.2) to WO-17e FILES and D 6.2 to its SPEC. Alternatively, add the test to WO-15b with a fixture release file.

What I walked through for each order:
- **WO-17b:** `rollback` returns to `base_tag`, refuses with no base or a missing directory. `status` shows `current` and its `base_tag`. Matches D 11.4.
- **WO-17c:** the base commit and `base_tag` are recorded, `none` for the baseline. The baseline is accepted only while no `live` exists. Matches D 10 item 8.
- **WO-17d:** "base moved" for `candidate-ready`, and a `rejected` release untouched. Matches D 10 item 2c.
- **WO-17e:** two rollbacks in a row, the tag and unfinished-promote refusals, the baseline refusal, and `resume` refusing "base moved". Matches D 11.4 and D 10 item 2c.
- **Also checked:** WO-16b, WO-15b, WO-13, WO-16a, WO-14. No PASS line still relies on a `previous` link (grep: no `previous` in the work orders except ordinary prose).
- **Dependencies and parallel groups:** every group comes after all its dependencies. No two orders in a group edit the same file. The groups respect the path-map, acceptance-step and one-stack rules. Verified by hand.
- **Size:** WO-16b, WO-17c and WO-17e are large, but feasible within one handover (BUDGET plus HANDOVER policy). Not deducted.
- **FACTS spot-checked against the repository, all true (verified):**
  - `handlers.rs:44`, `:609`, `:717`, `:742`, `:983`, and the router at `:1019-1025`
  - `views.rs:49`
  - `content.rs:121`, `:132`, `:148`, `:151`, `:476`
  - `store.rs:25`, `:35`, `:195`
  - `private.rs:355`, `:378`, `:387`
  - `site.rs:122`
  - `error.rs:118`
  - `proxy.rs:39` and `:376-381`
  - `render.js:359`
  - `migrations.rs` FORBIDDEN list (DROP, RENAME, DELETE, TRUNCATE)
  - compose hosting `depends_on` at lines 345-355
  - `smoke.sh:31-32`
  - `#[cfg(test)]`: 42 occurrences in 39 files; `md-core lib.rs:50`, `schemas.rs:257`, portal `lib.rs:46-47`
- **Policy section 7:** the contract fields are all present through section 1.

### C13 Customer ease of use: 10.0, no findings
Parts a to h are unchanged since round 20. The rollback fixed text and "Now also on existing accounts." are not listed in D 16.3, but D 16.2 applies `plain-check` to "every … fixed text", and work orders section 1 "Ease of use" requires it of any order that adds such text. Not deducted.

### Round-20 findings confirmed fixed (verified in the text)
- **C10 (reach of "base moved"):** D 10 item 2c now names the five states and excludes finished ones (`superseded`, `rejected`). `release resume` refuses. The answer is `release-reject` for every release. WO-17d tests a `rejected` release not being touched, and WO-17e tests `superseded` and the `resume` refusal. Fixed. The `candidate-failed` reason list in D 6.3 was not updated (note under C10).
- **C12 (`change-reject.sh` and `change-supervise.sh` set-aware):** both are now in WO-16b FILES with the branch-reset behaviour. Fixed. C12-1 is the same pattern for a different rule.

### Not checked
- `claude --help` flags: not re-run, because no claude session was allowed.
- Host facts: KVM access, n8n version, Compose versions.
- That the planned tests pass: nothing was run.
- Whether `/mnt/opt/...` and `/opt/...` are the same tree: I read via `/opt`.
