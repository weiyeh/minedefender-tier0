<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 27 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 9.8 | 0 | 0 | 1 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 9.8 | 0 | 0 | 1 |
| C6 Release | 10.0 | 0 | 0 | 0 |

Every criterion in my scope passes (9.8 or higher). None has a blocker or a major.

### C1 Capture: 10.0
No findings. D 4.2 and D 4.5 have not changed in any way that matters to capture. The new sections (35 to 37) do not touch the form.

### C2 Delivery: 10.0
No findings.
- The round-26 C2-1 issue is fixed (verified). D 35.3 now has a session-stub row: the stub is part of the launcher, built by WO-13. WO-13's FILES lists `scripts/session.sh` "with the session stub of D 35.3", and its PASS tests it: each kind returns its prepared answer without starting `claude`, and a broken prepared answer gives `needs-person`. WO-14's COMMANDS has the pull suite use the session stub with `needs: stub`. That keeps the suite in tier 2 and lets WO-25 run it again against the real routes.
- Cursor, restore and identity rules are unchanged (D 4.4). No new issue in scope.
- For C12, not deducted here: WO-14's COMMANDS says the answers in `ops/fixtures/sessions/loop-pull/` are "(in this order's FILES)", but WO-14's FILES line does not list them (verified, work orders lines 287 and 289). A builder can settle this safely. It is a delivery issue only through executability.

### C3 Understanding: 9.8
C3-1 | Minor | The use D 35.5 gives the corpus is still partly unassigned. D 35.5 says `ops/fixtures/feedback/cases.jsonl` is "Used for: Triage and propose tests with the session stub", but no order builds such a test.
- Evidence (verified):
  - Design line 1974.
  - WO-24, which writes the corpus, depends on WO-14, so the triage suite exists before the corpus does.
  - WO-15a's propose test is in the same parallel group as WO-24 and uses "fixture triage files", not the corpus.
  - No order's FILES, SPEC or PASS names a corpus-driven stub test. A grep for `cases.jsonl` and "corpus" in the work orders finds only WO-24's own rows.
  - With a stub the answers are prepared anyway, so it is unclear what such a test would prove.
- Who meets it: the WO-24 builder, whose SPEC cites D 35.5.
- Smallest fix: name the suite and its order (for example, WO-24 adds a `loop-corpus` suite that runs the triage hook over the corpus with stub answers and checks the plumbing and `pii-check`), or cut the cell to "WO-19: real triage, scored against `expect`".

The round-26 C3-1 issue is fixed (verified). The undefined "weekly check of triage quality" is gone. D 13 has no such measure. `expect` is now used in WO-19's SPEC ("report how many answers fall in each case's `expect`").

### C4 Owner control: 10.0
No findings. I checked the session stub against the approval boundary:
- **Who can set `MD_SESSION_STUB`.** Only the environment of whoever starts the launcher (inference from D 5.2, D 8.1 and D 8.5):
  - n8n's unit file is `ops/n8n/...`, a protected path that the owner installs.
  - Build sessions have Bash for exactly one command line, the pinned `gate-sandbox` with no arguments.
  - Triage has no tools. Feedback text is data only (D 9.2).
  - An AI-written change cannot touch `scripts/` or `ops/`, because tree-check step 3 refuses it before commit.
  - So nothing a loop run produces can set the variable.
- **The refusal.** Even if the variable were set, the pinned launcher refuses it (D 35.3). WO-13's PASS tests this: "the launcher copied into a directory named as the pinned directory refuses the variable". The `deploy-call` refusal is tested the same way in WO-23.
- **The approvals still hold even if a stub answer slipped in.** `approval-check` compares hashes against owner-recorded approvals (D 7.1). `batch-approve` and `release-approve` are owner terminal commands, and the stub does not touch them. Release approval still gates `live`.
- **Residual.** D 35.3 does not say exactly how "runs from the pinned directory" is tested (it says only "same test as deploy-call"). A builder can settle that safely, and nothing sets the variable in real operation anyway, so I make no deduction.

### C5 Change quality: 9.8
C5-1 | Minor | Stub answers and prepared verdicts are kept out of the real loop home only when a suite runs under `regress`. Nothing guards a test script that is run directly.
- Evidence (verified):
  - D 35.6 lines 1988-1991: "unset means the loop home of 5.1 … `regress` always sets it and refuses to run a suite against the real loop home".
  - D 35.3: the launcher refuses the stub only "when it runs from the pinned directory". `deploy-call` refuses `stub` the same way and is the only stub guard; its value otherwise comes from `prod.env`.
  - WO-14, WO-15b and WO-16a run "the test script" directly. WO-14 and WO-15a are built before or alongside WO-24 (`regress`).
  - The real loop home exists from WO-12 on, and the pinned tick runs on it every 2 minutes.
- Consequence (inference): a test script that does not set `MD_LOOP_HOME` would write fixture items, stubbed review verdicts or stub-built commits into the real loop state. It would also read the real `prod.env` (real ops address, real `MD_DEPLOY_TRANSPORT`).
- Why Minor and not Major: a builder writing a test script meets this choice and would naturally pick a temporary home. Real changes keep their own ids, and release approval still gates production.
- Smallest fix: one rule in D 35.6 or work-order section 1. Either every test script refuses to run unless `MD_LOOP_HOME` is set and lies under `tmp/`, or the launcher and `deploy-call` also refuse a stub when the loop home is the default one.

You asked about the contract step in the official gate. I make no deduction:
- **Can it run inside the container?** Yes (verified and inference). The container holds only the export, the pinned `verify.sh` and the cargo cache (D 8.3), so the step must use the export's `scripts/contract-check.py` and `contracts/`.
  - For a loop-built change those paths are protected (D 8.5), and tree-check step 3 refuses them before commit (D 8.2). So the checker and contracts are byte-identical to `live`'s.
  - For supervised candidates they are owner-merged.
  - Python 3 with `jsonschema` and `yaml` is present on this host (verified: the import printed "ok").
  - For the gate image, WO-23 has a "to verify first" with a workable fallback: install the two Debian packages in `ops/gate/Dockerfile`.
- **Transcript versus "Files the tested code writes are not read".** Read in context, that sentence is about `gate-official` building its verdict outside the export from exit status and output. The contract step reads the transcript inside the container, and its result reaches `gate-official` through the exit status, so the two are consistent.
- **What could still defeat the step.** AI-written test or product code could, while running, overwrite the transcript or the export's `contract-check.py`, because the export is mounted read-write. That falls under the limit D 8.6 states openly: "A test written to deceive … could report a pass it did not earn. The loop does not claim to prevent this by isolation". Review is asked to fail any test that writes outside its temporary directory.
- **Optional hardening, not required to pass:** mount the pinned checker read-only, the same way `verify.sh` is mounted.

Gate step list (verified): `verify.sh` defines `STEP_NAMES=(build clippy test site-test compose-config)` (`scripts/verify.sh:21`). D 8.3 runs the four sandbox steps plus `contract` in the container, and compose separately (step 3). The PASS conditions name the contract step, and line 666 says "its five, and the contract step once WO-23 has added it". WO-23's FILES now include `scripts/gate-official.sh` and `scripts/verify.sh`, and its PASS has "an official gate run includes the step and is `FAIL` on a transcript whose answer breaks its schema". The round-26 C5-1 issue is fixed.

### C6 Release: 10.0
No findings.
- The round-26 C6-1 issue is fixed (verified). D 35.6's last bullet says where tier 2 runs in a candidate: straight after the gate on the tip, before anything goes to staging, from an export of the candidate's commit, and only when the diff touches `scripts/`, `ops/` or `contracts/`. That only happens in a supervised candidate.
- D 6.3 has the reason "regression failed (35.6; `release resume` runs it again)".
- D 35.6 handles process groups and cleanup.
- WO-17c's PASS tests running it, the reason, resume, and that it does not run when no such path is touched.
- D 11.2's numbered steps were not edited, but D 35.6 names the position precisely ("straight after the gate on the tip", which is step 1, and "before anything is sent to the staging machine", which is step 3). WO-17c's PASS carries it, so a builder makes no decision.
- Which job and time limit cover the pre-staging part is not stated beyond the per-suite limit of three times its `minutes` and the "time limit" reason. A builder can settle this and no one can observe the choice, so no deduction.

### Round-26 findings confirmed fixed (all verified in the text)
- C2: session stub defined in D 35.3, WO-13 FILES/SPEC/PASS, WO-14 COMMANDS.
- C3: D 35.5 now points to WO-19's real triage over `expect`; the weekly check is gone. A smaller leftover is recorded as C3-1.
- C5: D 8.3 step list and PASS conditions; WO-23 FILES/SPEC/PASS.
- C6: D 35.6 bullet, D 6.3 reason, WO-17c PASS.

### Could not check
- Whether the gate image (`ops/gate/Dockerfile`, not written yet) will carry Python and the two modules. Covered by WO-23's "to verify first" and its fallback.
- n8n's environment passing to child processes (inference; it does not matter, given the pinned refusal).
- Method: CodeGraph was not used because it hangs on this host (as the op rules require me to record). Graphify was not used because it writes files and this task was read-only. I used Read, grep and sed instead. Nothing was created, edited or run beyond reads and one Python import check.
