<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 20 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.8 | 0 | 0 | 1 |
| C13 Customer ease of use | 10.0 | 0 | 0 | 0 |

All seven criteria are at or above the 9.8 pass mark. I read the whole design (rev 21, 1750 lines), the whole work-order file (rev 20), rubric sections 1 to 3, and routing policy sections 6 and 7.

### C7: 10.0, no findings
- **Supervised release marked "base moved"** (verified in the text). Before staging passes, its `--changes` stay `supervised` (D 6.2 `supervised` row). After staging passes they are `staged` (D 11.2 step 10). Both states are in row 3 of the D 6.4 derivation, so the items show "Planned". The only way out is `release-reject`, which returns `staged` changes to `supervised` (D 6.3; D 6.2 `staged` row), and the items stay "Planned". Nothing is sent until close, and close comes after `check` (D 11.3 step 8). This is consistent with D 6.2 and 6.4.
- **Rollback while a later release waits.** The waiting release becomes `candidate-failed` and its items stay "Planned". The undone release's items get the fixed text (D 11.4). Verified.

### C8: 10.0, no findings
- Revision 21 adds only a base commit in the release file and a review verdict in the change file. Both are in the loop home, which no session can write (D 8.1). No new privilege, token or path. Verified in the text.

### C9: 10.0, no findings
- The stored review verdict comes from a session that never sees users' words (D 8.1 table; D 9.3 "Build and review transcripts"). The nine-rules table (D 9.4) is unchanged. Verified in the text.

### C10: 9.8, one minor
**C10-1 | Minor | The reach of the new "base moved" rule, and the owner's answer to it, are not exact.**
- What: D 10 item 2c marks "every release not yet promoted, and not `superseded`" as `candidate-failed` "base moved".
  - Read literally, that also covers finished `rejected` releases. Only `superseded` is excluded by name (D 6.3, line 376). A `rejected` release turned back into `candidate-failed` would show as open. It would also block every supervised candidate, because D 10 item 8 refuses one while any set's release is not `live`, `rejected`, `rolled-back` or `superseded`.
  - For a release marked "base moved", D 6.3 (line 372) and D 12 row 32 offer `release resume`, but resume cannot succeed. The base is fixed "at the moment its candidate started" (2c), so `release-approve` will always refuse it. And when every attempt is already done, D 11.2 says nothing about what resume should do.
  - D 10 item 2b names `release-reject` as the answer, but only for a set's release. D 12 row 43 names no command.
- Evidence: D lines 846-853, 361-372, 376, 894-898, 1178.
- Why only a minor: a careful builder would exclude finished releases and would not re-record the base. Approval and promote both check the base (11.3 step 1), so nothing unsafe gets through either way.
- Smallest fix, one sentence in 2c: "'Base moved' applies to releases in `candidate-running`, `candidate-ready`, `candidate-failed`, `approved` or `promote-failed`; `release resume` refuses such a release; the owner's answer is `release-reject`."
- I count this as one finding because one sentence fixes both parts. Scored as two separate findings, C10 would be 9.6. I chose one because both parts concern the reach of the same new rule.
- Also checked (inference, no deduction): live can move while another candidate job is still running. The release is then marked `candidate-failed`, and whatever the job writes later, `release-approve` refuses it because the base check fails. Every other row of D 12 has an end state; row 13 openly ends with the owner deciding, as the design states.

### C11: 10.0, no findings
- The D 13 sources are unchanged. Release and change `history` record the new outcomes (superseded, base moved) as causes. The weekly template has fixed headings and covers changes to the loop itself. Verified in the text.

### C12: 9.8, one minor
**C12-1 | Minor | No order lists `change-reject.sh` or `change-supervise.sh` for their set-aware behaviour.**
- What: D 10 item 2 says `change-reject` and `change-supervise`, run on a change whose review ended `session-failed` and that is still in its set, reset the branch to the commit before it. WO-16b's PASS tests "`change-reject` resets the branch".
- But WO-15b, which creates both scripts, comes before any set exists, and its SPEC does not cite D 10. WO-16a and WO-16b extend only `change-retry.sh`.
- So the builder who must pass WO-16b has to edit a file outside its FILES.
- Evidence: work orders lines 316/318 (WO-15b FILES and SPEC), 326 (WO-16a FILES), 336 (WO-16b FILES), 340 (WO-16b PASS); design lines 830-835.
- Smallest fix: add `scripts/change-reject.sh` and `scripts/change-supervise.sh`, "extended: reset the branch for a change still in its set (D 10 item 2)", to WO-16b's FILES.
- This was probably already present in round 19 (inference); revision 21 did not cause it.

Checked with no deduction:
- **Common fields against the policy's section 7.** All thirteen fields are present, either per order or in section 1. Budget 40 + 8 calls, 150k context, 40-line handover and 120-line report all match the policy's section 6 (verified).
- **Dependency table against the parallel-groups line.** Every group's members depend only on earlier groups, and no two orders in a group share a file. I checked {03b,10,13}, {13b,17a}, {05b,07}, {06,08,14}, {09,15a} and {15b,17b}. Only WO-06 in {06,08,14} touches `steps/mod.rs` and the path map (verified).
- **FACTS spot-checked against the repository, all true** (verified): `content.rs:121,132,148,151,476`; `store.rs:25,35,195,406`; `handlers.rs:44,609,717,742,983,1019-1025`; `error.rs:118`; `views.rs:49,101-105`; `site.rs:122`; `private.rs:355,378,387`; `proxy.rs:39`; hosting `docker.rs:116`, `tests.rs:1812`, `http.rs:438-452`; `migrations.rs:75-90`; `smoke.sh:31`; `render.js:359`; 42 `#[cfg(test)]` in 39 files at the cited lines; 17 portal source files besides `tests.rs`; 92 site function declarations.
- **WO-13 to WO-18, executed in my head.** Every PASS item uses only what that order and its dependencies build, or a fixture the order names. WO-15b's PASS "approving a second batch while a set is open" and WO-16a's PASS about a review that ended `session-failed` need fixture states; a schema exists for each, so I did not deduct.
- **`new_words`.** WO-13 calls the `review` schema "the session's answer … and `new_words`", while WO-16b stores "the program's `new_words`". Read together, they are consistent: the program fills the field in the stored verdict.
- **WO-17e's `change-reject` refusal.** It is built in WO-15b, whose SPEC cites all of D 6.2, and tested in WO-17e once releases exist. That order is correct.
- **A PASS that is missing.** WO-17d's PASS tests the base refusal but not the "base moved" marking when close moves `live` forward. Only rollback marking is tested (WO-17e). No deduction, because approval and promote refuse a stale base anyway.
- **Size.** WO-16b and WO-17c are large, but long runs go to the background with one waiter, so I did not judge them clearly beyond one handover. No deduction.

### C13: 10.0, no findings
- D 16 has the same text as in round 19 and revision 21 does not touch it. All eight parts a to h have a design, a check by a program or a named person, and a measure: 16.1 to 16.7, 4.2 setup fields, 13. Verified in the text.

### Round-19 findings: both fixed (verified in the text)
- **C12 (format of the review answer; where the failed review's words are kept).** WO-13 FILES now has a `review` schema: one yes or no with a reason per WO-16b question, plus `new_words`. The change file keeps the last verdict, and the release schema has the base commit (line 154, line 156). WO-15b reads `new_words` from the change file, as a fixture until WO-16b writes it (line 320). WO-16b stores the verdict (line 338).
- **C12 (WO-17c PASS tested later orders' behaviour).** `release-reject` on a supervised candidate, "does not change a `superseded` release", and `change-reject` refusing a change named in an open release now sit in WO-17e's PASS (line 380). WO-17c's PASS no longer relies on WO-17d or WO-17e.
- **Revision 21 design changes.** D 10 item 2c (base for every release), the D 6.2 `supervised` row and the D 10 item 8 baseline candidate are present and consistent with D 11.2 step 1, D 11.3 step 1 and D 12 row 43. The one new gap is C10-1.

### What I could not check
- I did not run anything, by your instructions. Facts about the host (KVM, `claude --help`, n8n) are taken from the design's "checked" marks. I did not open `contracts/`, `docker-compose.yml`, `docker/Dockerfile`, the rest of `scripts/`, `backend/site/` beyond one line, or the road and upgrade plans. They mostly bear on C1-C6 and C9; for C9 I relied on the design's own nine-rules table (D 9.4).
