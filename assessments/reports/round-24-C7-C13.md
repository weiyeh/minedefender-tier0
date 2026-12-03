<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 24 scoring, C7 to C13

C12 fails the 9.8 pass mark this round with two minors. The other six criteria pass, and there is no blocker or major anywhere.

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.6 | 0 | 0 | 2 |
| C13 Customer ease of use | 10.0 | 0 | 0 | 0 |

### C7: no findings
- Close order (D 11.3 step 8) still marks changes `live` before statuses are sent. The new last step (remove the worktree and branch) has no user-facing effect. (verified)
- D 10 item 8's "stops counting" rule only changes a flag and a candidate refusal. Items of rolled-back changes stay "Planned" (6.4 row 3) until a release that names them goes live, through `change-supervise` and `--changes`. Nothing tells a user something is fixed early. (verified from the text)

### C8: no findings
- D 9.1 against WO-17b, verb by verb. All match D 9.1's argument classes, and nothing else is refused. (verified, D 9.1 line 758, WO line 348)
  - Tag: `load`, `precheck`, `up`, `check`, `rollback`.
  - Backup name: `fetch-backup`.
  - The word `services-only`, optional: `backup`.
  - No argument: `status`, `clean`.
- WO-17b PASS tests an unknown verb, `restore`, a malformed backup name, and `clean`/`status` with any argument. It does not test `backup <other word>` or an extra argument after a tag. Its SPEC cites D 9.1, which requires those refusals, so this is no deduction.
- `clean` takes no argument (D 11.7), keeps the running release, its base, images in use, and image tags a kept release names, and logs what it removes. (verified)
- Note, no deduction: D 9.1 says the owner "has `md-deploy` restart the portal" after rotating tokens, but there is no restart verb. `up <current tag>` does it, because Compose recreates a service whose environment changed. (inference) WO-18's procedure note covers it.

### C9: no findings
Revision 25 adds git tags and refs on release commits. Those commits passed the personal-data check (9.3 row "Briefs, commits"). Nothing else changed in scope. (verified)

### C10
C10-1 | Minor | D 11.7 does not say what production's `clean` does when `md-deploy.log` is missing, truncated or rotated, and it is the only source for "went live".
- Evidence: D 11.7 line 1177 ("a release 'went live' if `md-deploy.log` records a passed `check` for it"). No passage mentions log retention or rotation (grep for `rotat` and `md-deploy.log` finds only 9.1:774 and 11.7). WO-17b PASS (line 350) has no case for it.
- Effect: with the log gone, no release counts as live. `clean` then keeps only the running release, its base and images in use, and removes the "last 5" margin. That margin is what a hand restore of an older backup (D 11.4, "restore the backup taken before the deploy by hand") may need.
- Why Minor, not Major: the always-kept set does not depend on the log, so rollback and customer containers are unaffected, and the development machine keeps its own 5 release directories. The harm is bounded and the case is rare.
- Smallest fix: one sentence in 11.7 — if the log is absent or does not record a passed `check` for the running release, `clean` removes nothing and says why; `md-deploy.log` is never rotated, or `clean` reads the rotated copies too. Add one WO-17b PASS case.

Also checked:
- D 6.3 `rollback-stopped` ("Maintenance stays as the rollback left it…") and row 13 ("maintenance as the rollback left it (6.3)") now agree, and WO-17e PASS fits both. (verified)
- Every D 12 row has an end state.
- New steps are safe to repeat: tag and ref creation, branch removal at close.
- Note, no deduction: the 11.7 sentence "The verb which removes only what this rule does not keep, … and logs what it removed." has no main verb, but its meaning is clear.

### C11: no findings
D 13 sources are unchanged, and rollbacks are still counted from release history. (verified)

### C12
C12-1 | Minor | WO-17e's SPEC does not cite D 10 items 7, 8 or 9, but its PASS relies on all three.
- PASS line 380: "a rollback adds the ref `rolled-back/<tag>`" is stated only in D 10 item 7; D 11.4 does not mention the ref. "…no longer flags it" is item 8 plus the `loop-status` message of item 9.
- SPEC (line 378) cites D 6.2, 6.3, 10 item 2c, 11.3 step 7, 11.4, 16.4, 16.5 only. FACTS do not cover it either.
- The PASS line names the ref, so it is buildable. But the builder is not pointed at why the ref exists (the owner merges it into `main`) or at the stop-counting rule.
- This is the same type of gap as round 23's WO-16a finding.
- Smallest fix: add "D 10 items 7 to 9" to WO-17e SPEC.

C12-2 | Minor | WO-16a must write `scripts/migration-check.sh`, but nothing says how it gets a commit's migrations per store and their SHA3 hashes.
- FACTS (line 327) cover only the production side (`/ops/status`, `md-deploy status`), and its test fixtures cover "both sources", meaning the two production sources.
- In the code, migrations are Rust string constants. A portal list mixes three modules: `store.rs:162-167` uses `MIGRATION_1/3/4/5`, `crate::content::MIGRATION_2` and `crate::verify::MIGRATION_6`. The hash is SHA3-256 of the exact string (`md-core/src/migrations.rs`). (verified)
- So a naive grep gives wrong hashes and false "burned migration" stops. Running the branch's code on the host to read them would break D 3's rule, which applies to the AI-written branch that WO-17c checks.
- A builder can settle this safely (the pinned parser of WO-11, or a sandbox run), so Minor.
- Smallest fix: add to WO-16a FACTS where the per-store lists live (the files above) and how the commit side is read (for example, the pinned parser over an export; never by running branch code on the host).

Checked and fine:
- Dependency table and groups line agree: 17b (needs 08, 09) is in `{15b, 17b}`, which comes before 16a. No group pairs orders sharing a file or path map, or two orders adding steps files. (verified)
- `migration-check.sh` is in WO-16a FILES and named in WO-17c FACTS.
- WO-16a's dependency on 17b is added and its SPEC cites D 10 items 1 to 7.
- WO-17c PASS "makes a git tag" matches D 10 item 7. "Release's name" is loose wording: D 4.1 `name` is the plain name with spaces. But that name is assigned by the portal only at close (WO-05b), so the tag is the only possible reading. Noted, no deduction.
- WO-17b `clean` PASS now includes the log rule and the kept-tag case.
- Common fields match the 13 fields of policy section 7, with OP_RULES by reference as section 8 allows.
- FACTS spot-checked: `handlers.rs:609/717/742`, `site.rs:122`, `store.rs:35`, and `verify_state`'s five callers (three in `private.rs` at 355, 378, 387). (verified)
- Sizing: WO-17c and WO-17e are large, but the BUDGET row requires a handover. Not clearly beyond that, so no deduction.

### C13: no findings
Revision 25 adds no customer-facing text. Sections 16.1 to 16.7 are unchanged, and all eight parts a to h still have a design, a check and a measure. (verified)

### Round-23 findings
- C8 (verb arguments): fixed in D 9.1:758 and WO-17b PASS. (verified)
- C10 (row 13 vs 6.3): fixed. (verified)
- C12 minor 1 (WO-16a): fixed — SPEC items 1 to 7, FACTS sources, the new script, the 17b dependency and the groups line. (verified) It opens the new C12-2 above.
- C12 minor 2 (went live / kept tags): fixed in D 11.7 and WO-17b PASS. (verified) It opens the new C10-1 above.

### What I could not check
- Whether production will rotate `/var/log/md-deploy.log`: there is no host yet, and WO-21 is not written.
- Whether WO-17c and WO-17e really fit 40+8 tool calls: judged from the text only.
- I did not read sections 17 to 28 of the design in full; I read 1 to 16 and 29 to 33.
- I did not run any code; this was a read-only review.
