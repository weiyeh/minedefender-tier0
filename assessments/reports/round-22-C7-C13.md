<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 22 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.8 | 0 | 0 | 1 |
| C13 Customer ease of use | 10.0 | 0 | 0 | 0 |

All seven pass (pass mark 9.8). I read the whole design (revision 23, 1800 lines), the whole work-order file (revision 22) and rubric sections 1 to 3.

### C10 Resilience and operation: 9.8

C10-1 | Minor | The general description of the release states says how maintenance is left, and two cases that revision 23 introduced or made reachable contradict it. A builder of the state machine or of `loop-status` meets the conflict, although the specific passages decide it.
- Evidence (verified):
  - D 6.3 line 374-375 says `promote-failed` covers "load or backup failed, or the deploy failed and rolled back by itself, before close; **maintenance is off afterwards**". But the baseline's failed deploy (D 11.3 step 7, line 1041-1044; D 12 row 50) is also `promote-failed`, attempts no rollback, and has "maintenance stays on".
  - D 6.3 line 386-387 offers `release-reject` from `promote-failed`. For the baseline that would leave maintenance on with nothing saying who turns it off.
  - Same pattern: D 6.3 line 381-382 and row 13 say a stopped or failed rollback leaves "Maintenance stays on". The new D 11.4 order runs "maintenance off; then undoes the close". So a rollback that fails in its undo-close sends (production unreachable after `check`) has already turned maintenance off, and "stays on" cannot apply. It still has a defined outcome (`rollback-stopped`, continued by the same command), so this is wording, not an unhandled case.
- Smallest fix:
  - In D 6.3, change the parenthesis to "...; maintenance is off afterwards, except for the baseline (11.3 step 7), where it stays on until a promote succeeds".
  - State that `release-reject` of a baseline in `promote-failed` turns maintenance off, or is refused.
  - In D 6.3 and row 13, say "maintenance stays on, or stays off if the rollback had already turned it off".

Checked and sound (verified from the text):
- Repeated rollback ("Safe to repeat": continues against the recorded base, never one release further). The refusals apply to a NEW rollback only (line 1067).
- `release resume` covers rollback (D 6.3 intent markers, line 401). An owner rollback in progress has no state of its own; it is an intent marker, which `loop-status` shows as "interrupted".
- `rollback-stopped` is reached from a stop or a failure. Its exits are named, and on completion the release becomes `promote-failed` or `rolled-back`.
- Row 49's "needs a person" is a defined outcome: the refusal changes nothing, the owner's two options are named, and WO-18 writes them into the procedure note.
- All D 12 rows 1 to 50 exist and each has an end state. They are out of numeric order, which is cosmetic and not deducted.

### C12 Executability: 9.8

C12-1 | Minor | WO-17b owns the `md-deploy rollback <tag>` verb, which does the `up` for a rollback ("if `current` already names that base, it only finishes `up`"). But its SPEC cites D 11.1 and D 11.3 steps 1, 3, 4, 5, and not D 11.4.
- What is lost: D 11.4 line 1053-1054 has the services that differ come up "**in the reverse order**". That appears only in D 11.4 (grep "reverse": one hit, line 1054). WO-17b's PASS also tests 11.4's refusals ("no base", "base's directory is gone").
- WO-17e cites D 11.4 but cannot fix this: `ops/deploy/md-deploy` is not in its FILES. So a WO-17b builder would bring services back in 11.3 step 4's forward order, and QA, which checks against the cited sections, would not catch it.
- This is the same kind of gap as round 21's C12 finding: a rule with no clear owning order.
- Smallest fix: add "D 11.4 (the rollback verb: base, reverse order, refusals)" to WO-17b's SPEC, and a PASS item that rollback brings services up in reverse order.

Checked and sound (verified):
- WO-17e:
  - FILES: new `rollback.sh`, `release-reject.sh` and `ease-record.sh`; `release.sh` resume; `change-reject.sh` extended.
  - SPEC cites D 6.2, 6.3, 10 item 2c, 11.3 step 7, 11.4, 16.4, 16.5. Every PASS item maps to one of these.
  - The new PASS items are testable with WO-17b's verb ("only finishes `up`"):
    - a second rollback is refused, "needs a person";
    - an interrupted rollback resumed "ends on the recorded base";
    - a failed baseline deploy ends `promote-failed` with maintenance on;
    - `rollback --force` completes a stopped rollback.
- WO-17d SPEC cites 11.3 step 7 and defers the automatic rollback to WO-17e.
- WO-18 SPEC covers "the two ways out when a second rollback is refused".
- No leftovers: no tag-less `md-deploy rollback`, no "two rollbacks end two back". "There is no `previous` link" (D 11.1, line 946-948) agrees with WO-17b.
- WO-15b, WO-09, WO-06 and WO-08: FILES are real or marked new, and SPEC citations match PASS.
- The dependency table agrees with the parallel groups (09 after 07; 17b after 08 and 09; 17e after 17d; change-reject.sh edited serially by 15b, then 16b, then 17e).
- Spot-checked FACTS (verified in source):
  - `handlers.rs:609` `verify_state`, `:717` `switch_toggle`, `:742` `notice_action`;
  - `private.rs` 355/378/387;
  - `site.rs:122` no-referrer;
  - compose `hosting` `depends_on` 345-355;
  - volumes `mailbox-data`, `hosting-data`, `portal-data`;
  - `store.rs:195` `SEED_PLANS`;
  - `handlers.rs:983` healthz fields;
  - router merges at 1019-1025;
  - `crates/md-acceptance/tests/steps/mod.rs` exists.
- Size: WO-17e is large (about 30 PASS items), but not clearly beyond one handover under the 40+8 budget and handover rule. Not deducted.

### C7 Closing the loop: 10.0 (no findings)

Probed:
- Refused second rollback: nothing changes. Production keeps running the release it was returned to (R1), so its items' "Released in R1" stays true.
- First rolled-back release (R2): its items are `planned` with the fixed text "This fix was withdrawn…" (D 11.4), and its changes are `rolled-back` (row 3, Planned).
- Fix forward: those changes reach "Released" only if `change-supervise` makes them `supervised` and the supervised release names them with `--changes` (D 6.2, D 10 item 8). Otherwise they stay "Planned". This understates and never overclaims.
- "What's new" for R2 is withdrawn.

Observation, not deducted (inference): the "restore the backup taken before the deploy by hand" option leaves the code at R1 (no verb returns code further), so item statuses stay true. If an owner did go further back by hand, outside the loop, nothing would correct R1's items. The design does not offer that path. Passed to the C6 reviewer as a data and rollback question, since restoring a pre-deploy backup loses later customer data.

### C8 Security: 10.0. No findings

Revision 23 adds only `md-deploy rollback <tag>`. It goes through the same tag pattern, the fixed verb list, the log, and "never `down`" (WO-17b).

### C9 Privacy and the nine rules: 10.0. No findings

A hand restore uses `restore.sh`, which sets a new epoch and repeats deletions from the deletion log (D 4.4, WO-09). Nothing new touches the nine rules.

### C11 Measurement and learning: 10.0. No findings

Rollbacks are counted with their cause from the release history (D 13). Revision 23 adds no unsourced measure.

### C13 Customer ease of use: 10.0. No findings

Re-walked parts a to h. Revision 23 adds no customer-facing text: "needs a person" is shown to the owner only. The rollback text is unchanged from earlier revisions. The new baseline maintenance-on case happens before any audience exists.

### Round-21 findings confirmed fixed (verified in the text)

- **C10 (round 21):** fixed.
  - D 11.4 "Safe to repeat" covers a stopped or resumed rollback.
  - "A new rollback is refused" makes the refusals apply only to a new one.
  - D 11.3 step 7 and row 50 define the baseline: no rollback attempted, `promote-failed`, maintenance on, notice.
  - Rows 49 and 50 were added, and D 6.3 lists the "base moved" reason.
- **C12 (round 21):** fixed.
  - WO-17e FILES now names `scripts/change-reject.sh` (extended) and its SPEC cites "D 6.2 (`supervised` row: `change-reject` and an open release)". WO-17e owns the rule.
  - The new C12-1 is the same kind of gap in WO-17b, opened by the rewritten D 11.4.

### Not checked

- I did not run anything (read-only, as ordered).
- I did not re-verify the C8 host claims (sshd, `claude --help`, n8n) or the C13 reading-level figures. They are carried over from earlier rounds.
- I did not open `/opt/git/secret-tech/prompts/`. My judgements of the section-1 fields and sizing rest on the work orders' own statement of the policy.
