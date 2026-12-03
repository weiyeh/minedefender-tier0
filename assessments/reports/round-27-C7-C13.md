<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 27 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 9.8 | 0 | 0 | 1 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.4 | 0 | 0 | 3 |
| C13 Customer ease of use | 10.0 | 0 | 0 | 0 |

**Result in my scope: FAIL on C12 (9.4).** There are no blockers and no majors. C12 has three minors with separate causes.

### C7: no findings
Section 35 adds nothing a customer sees. The session stub and the deploy stub cannot reach production: the pinned launcher refuses the stub, and `deploy-call` refuses `stub` from the pinned directory (D 35.3). 6.4, 7.2, 11.3 step 8 and 11.4 are unchanged. (verified, by reading)

### C8: no findings (the probes, answered)
- **Who can set `MD_SESSION_STUB`.** Only someone with the owner's shell or n8n's unit file. The unit file is under `ops/`, a protected path. Triage has no tools, and the build session's Bash runs only `gate-sandbox` with no arguments (D 8.1), so no session can set it. (verified, by reading)
- **The pinned-directory refusal.** It is tested in WO-13 PASS ("launcher copied into a directory named as the pinned directory refuses the variable") and in WO-23 PASS for `deploy-call`.
- **Can a prepared answer count toward a real item?** Only through an unpinned run against the real loop home, which takes the owner's own hand. `regress` refuses the real loop home (D 35.6), and WO-24 PASS tests a suite with `MD_LOOP_HOME` unset. (inference)
- **`prod.env` and D 5.1.** D 5.1 does not list the transport line, but nothing about it is secret: the file is mode 0600 and never passed to a container. I count the incomplete description under C12-1, not here.

### C9
C9-1 | Minor | The ruling for the new contract files is named against G10, but G10's own row does not cover them.
- Evidence: WO-22 lists G10 in its "Owner decision" column. Design D 14's G10 row reads "Contract changes need a ruling: portal (4.1 to 4.6), hosting (4.7), health checks" and blocks "WO-02 to WO-06, WO-10".
- What is not covered: WO-22 writes a new contract family, `contracts/loop/` (commands and schemas). D 35.1 lets later orders add command files, and WO-25 may add examples to `contracts/`.
- Why it matters: `CLAUDE.md` says "A contract change is a design change: it needs a ruling recorded in ... DECISIONS_LOG". An owner who rules G10 as worded may record a ruling that does not cover `contracts/loop/`. (verified: `contracts/` today has no `loop/`.)
- Smallest fix: widen G10's row to "and the loop's contracts (35.1)", and list WO-22, WO-23 and WO-25 under "Blocks".

### C10
C10-1 | Minor | `loop-clean` cannot find the folders it is told to clean.
- Evidence: D 35.6 says runs live "under `tmp/regress/<run>/` of the checkout", that a candidate runs tier 2 "from an export of the candidate's commit", and that "`loop-clean` (11.7) removes the others after 7 days". WO-18 PASS requires that.
- The gap: D 11.7, which defines `loop-clean`, names neither regression folders nor that export. Nothing says when the candidate's regression export is removed (8.3 step 6 covers only `gate-official`'s own exports). `loop-clean` is pinned and knows the loop home, not developers' checkouts or worktrees (`~/md-wo/<order>`).
- Effect: a WO-18 builder must decide where to look, and a failed candidate's export may simply stay. A builder could settle this safely. (verified, by reading)
- Smallest fix: one line in 11.7, "removes `exports/*` older than 7 days, including a candidate's regression export and its `tmp/regress`; folders in developers' checkouts are theirs", and say in 35.6 that the candidate's export is kept until then.

The rest of C10 checks out:
- Process groups and port release are defined and tested (WO-24 PASS).
- "Regression failed" has a defined outcome (6.3; `release resume` runs it again).
- Tier 2 in a candidate runs only for supervised candidates (8.5).
- The D 12 rows are unaffected.

### C11: no findings
D 35.5 now says WO-19 runs real triage once over the corpus and reports the share of answers that fall in `expect`. WO-19's SPEC says the same. D 13 is consistent, and I found no pointer to an undefined measure. (verified)

### C12
C12-1 | Minor | The `local` transport has no stated configuration for the pinned loop.
- Evidence: D 35.3 says "The pinned loop's value is a line of `prod.env` (5.1): `local` for the rehearsal". But D 5.1 still describes `prod.env` as "Production's two ops tokens and the address of the production host".
- WO-17b: "`MD_DEPLOY_TRANSPORT=local` makes `deploy-call` run it directly against the project named by `MD_PROD_PROJECT`". Nothing says where the pinned loop gets `MD_PROD_PROJECT` in WO-19, or which order or step writes these lines for the rehearsal. WO-18's procedure note does not list it.
- A builder could settle it by putting the line in `prod.env`. (verified, by reading)
- Smallest fix: D 5.1's `prod.env` row adds "the deploy transport and, for `local`, `MD_PROD_PROJECT` (35.3)"; WO-18's procedure note covers writing `prod.env` for the rehearsal.

C12-2 | Minor | The orders do not say consistently which suites use the session stub, or where their prepared answers live.
- WO-14 COMMANDS says `ops/fixtures/sessions/loop-pull/` is "in this order's FILES", but WO-14's FILES line does not list it.
- WO-15a and WO-16a use prepared answers (D 35.5 "Triage and propose tests with the session stub"; WO-16a "stub that applies a prepared patch"), but neither FILES lists its `ops/fixtures/sessions/<suite>/` directory.
- WO-16b is silent on stub or real review sessions. Several of its PASS cases test the review session's judgement: a new test calling `std::process::exit`, a site test emptying the harness, a brief that understates the steps it adds. A prepared verdict (the D 35.3 "review" kind) would make those cases prove nothing. Real sessions go beyond its COMMANDS ("two real changes end to end"). The builder has to choose.
- (verified, by reading)
- Smallest fix: add the fixture directories to WO-14, WO-15a and WO-16a FILES. In WO-16b, state that program-decided cases use stub verdicts, judgement cases run real review sessions, and give their count.

C12-3 | Minor | WO-25 needs 13 accounts, but the stack it starts can create only 2.
- Evidence: WO-25 says "250 items need at least 13 accounts", signed up "the way `scripts/demo.sh` signs up". But invite codes are single-use (`handlers.rs:266-279`: "unknown or already used"). The local stack seeds a fixed `MD_INVITE_CODES: alpha-invite-1,alpha-invite-2` (`docker-compose.yml:380`, a literal value, not a variable), and the local override keeps sign-up `invited` (`docker-compose.local.yml:35`).
- WO-25's FILES has no compose or override file, so the builder must find and decide how to supply 11 more codes. (verified)
- Smallest fix: WO-25 SPEC: "its project sets `MD_INVITE_CODES` to 13 or more codes through an override under `tmp/`".

Checks that passed (verified unless marked):
- **(a) The session stub is now buildable.** WO-13 FILES, SPEC (cites D 35.3) and PASS cover the kinds, how an answer is chosen (hash or `default.json`), the output check, the count, and the pinned refusal.
- **WO-16a's text and the new stub row agree.**
- **The pinned-directory test** is not spelled out as a mechanism. D 35.3 points the launcher (group 2) at `deploy-call` (group 4), which does not exist yet, but "runs from the pinned directory" plus the defined pinned path is enough for both builders to build it alike. I record this as an observation, not a deduction.
- **(b) Schedule.** Every dependency is in an earlier group, no group has more than 3 orders, and no two orders in a group edit the same file. That holds for WO-13 (`session.sh`), WO-14 and WO-24 (separate fixture directories), WO-23 editing `gate-official.sh` (WO-11 group 2, WO-13b group 3, WO-23 group 4), and WO-17b editing `deploy-call.sh` (group 10).
- **WO-24's check of commands already built.** WO-13b is not reached through WO-24's "Depends on" chain (24 → 14, 23 → 13, 01, 11, 12, 22). WO-13b is in group 3, so the groups line still orders it first. Not a deduction.
- **(c) WO-22, 23, 24, 25, 13 and 14.** FILES are real or marked new, SPEC cites what PASS relies on, and PASS is testable.
- **Facts checked on the host:** `jsonschema` and `yaml` are present and `openapi_spec_validator` is absent; hosting's contract is `openapi: 3.1.0`; `COPY contracts` is at `Dockerfile:52`; `demo.sh` signs up with an invite code; 13 = ceil(250/20).
- **Sizes:** WO-13 is L; WO-24 at M is borderline but not clearly beyond.
- **(d) Effort totals.** 6 S, 12 M, 17 L, 2 XL = 37 orders and 6+24+51+8 = 89 sessions; 17 groups after WO-00. Both correct.

### C13: no findings
Section 35 adds no customer-facing text. Parts a to h are unchanged from round 26 (16.1 to 16.7 re-read).

### Round-26 findings
- **C10 minor:** fixed. D 35.6 now covers process groups, removal of a passed run's folder, and tier 2's place in a candidate; WO-24 and WO-17c PASS test them. The new gap is C10-1.
- **C11 minor:** fixed (D 35.5, WO-19).
- **C12 major (session stubs built by no order):** fixed. D 35.3 has the session-stub row, and WO-13 FILES, SPEC and PASS build it.
- **C12 minor (contract step never reached the official gate):** fixed. D 8.3 step 5 includes the contract step, and WO-23 FILES has `gate-official.sh` with a PASS that requires an official run to include the step.
- **C12 minor (early commands not held to exit codes):** fixed. Section 1 "Contracts and stubs" applies the exit codes from the first order, and WO-24 PASS checks the commands already merged.
- **C12 minor (group-3 note):** fixed; the note is deleted.

### Not checked
- I did not run any script, cargo or the stack.
- I did not read sections 15 to 34 (only 32 to 34 in part) or the delegation-policy files.
- I did not test any real `claude` flag behaviour.
