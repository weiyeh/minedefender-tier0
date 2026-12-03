<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 26 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 9.8 | 0 | 0 | 1 |
| C3 Understanding | 9.8 | 0 | 0 | 1 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 9.8 | 0 | 0 | 1 |
| C6 Release | 9.8 | 0 | 0 | 1 |

All six pass at 9.8, but four of them now carry one minor each, so none has room left. No blocker and no major in my scope.

What I read: the whole of design rev 27 apart from the C13 body of section 16 (16.4 to 16.7) and the round-answer tables in sections 17 to 34; work orders rev 26 in full; the rubric's sections 1 to 3. Against the repo I checked `scripts/smoke.sh`, `scripts/demo.sh`, `docker-compose.local.yml`, `docker/Dockerfile:52` and `contracts/`. CodeGraph was not used (the task forbids it). Graphify was not used because the plan files had to be read word for word. Nothing was written.

### C1 Capture: 10.0
- No findings. Section 35 adds nothing to a public listener (D 35.2: "`/ops/*` on the main listener is still 404"). D 4.2 and 4.5 are unchanged. (verified)
- One corpus case in D 35.5 is an "empty" text. D 4.1 allows 1 to 4000 characters, so the portal can never produce it. As a robustness case for triage that does no harm, so I made no deduction. (inference)

### C2 Delivery: 9.8
- The path to the real portal is complete and enforced by dependencies (verified):
  - WO-17c depends on 17a and 25 (WO §2 line 81).
  - WO-25 depends on 05b, 07, 10, 15b, 16b, 17b and 24, and 24 depends on 14.
  - WO-17c FACTS restate it: "every suite built against a stub has passed against the real components (WO-25)".
  - WO-05a and WO-05b add scenarios on the real routes for `rev` order, a changed row coming back, identity 409, stale `expect_rev`, 410, 422 and `allow_back`. WO-05b adds `--all-operations` to the gate.
  - After WO-25, tier 3 runs again in WO-19 and in any order that changes a contract file.
- Can WO-14's PASS states be set up on a real stack? (inference, from reading the code)
  - Accounts: possible through the public pages with an invite code. `demo.sh:350-353` signs up with `invite_code`, and `docker-compose.local.yml:35` is `invited`.
  - 250 items: needs at least 13 accounts, because of the 20-a-day limit. Tedious but possible.
  - Edited between pages: possible by stopping the client after its first saved page and then editing.
  - Restore with a reused id: possible with `restore.sh`, as WO-25's SPEC says.
  - Only "hang" plainly cannot be set up. WO-25 says such states are listed as "covered by the stub only", and the server side of the cursor is proved by WO-05a. I count that as an openly stated limit, so no deduction.
- **C2-1 | Minor** | D 35.3 says "Session stubs: As WO-13 and WO-16a already define them." WO-13 (WO lines 173-182) defines none; only WO-16a has a stub, and only for build. WO-14's suite triages, with "an alert is logged for a class A fixture", and WO-14 COMMANDS name "about 6 real triage sessions". D 35.6 says suites that need sessions "are not in a tier". So the WO-14 builder must make up a triage stand-in. Otherwise the suite needs real sessions, drops out of tiers 2 and 3, and WO-25 never runs the delivery guarantees against the real portal. The builder can settle it, because WO-14's PASS says WO-25 will point the suite at a local stack. | D 35.3 table row 3; WO-14 PASS, line 292; D 35.6 line 2003 | **Smallest fix:** name who writes the triage and propose session stubs (WO-13 or WO-14), and say that `loop-pull.sh` uses the stub, with `needs: stub`.
- For the C12 reviewer, not deducted here (verified): WO-25 SPEC says seed states are made "the way `scripts/smoke.sh` creates its account". `smoke.sh` creates no portal account; it drives a box through hosting's management API (`smoke.sh:1-20, 70-73`). The sign-up flow is in `demo.sh`.

### C3 Understanding: 9.8
- The triage procedure, schema, `needs-person` path and grouping are unchanged (D 6.1, 7.1; WO-13). The fixtures follow D 9's privacy wording: all invented, `example.com`, the 555 range, and `pii-check` must flag exactly the 10 cases with personal data (WO-24 SPEC). (verified)
- **C3-1 | Minor** | D 35.5 says `cases.jsonl`, with an `expect` field per case (the acceptable classes and forbidden strings), is "Used for: … the weekly check of triage quality (13)". Section 13 has no such check; its only triage measure is "Owner's corrections of triage and briefs | Approval record". No order runs triage over the corpus or compares results with `expect`: WO-24's PASS checks only counts and `pii-check`, and WO-18 builds D 13 as written. The `expect` fields are therefore never used, and the owner would expect a weekly check that does not exist. | D 35.5 line 1971; D 13 line 1260; grep finds no other mention | **Smallest fix:** either add a row to D 13 and a step to WO-18 that runs `regress` triage over the corpus weekly against `expect`, counted in the 100-a-day session limit, or change the column to "triage tests (WO-14 or WO-24)".

### C4 Owner control: 10.0
- Nothing in section 35 gets around an approval (inference, from reading the design):
  - `MD_LOOP_HOME`: only the owner's environment or `regress` can set it. Sessions have no shell, and the build session's only command is `gate-sandbox` with no arguments (D 8.1). The approval records are inside whichever loop home is used, and `approval-check` still compares hashes.
  - `MD_DEPLOY_TRANSPORT=stub`: a stub "deploy" puts nothing live, and approvals are checked before the transport is used. `deploy-call` refuses `stub` from the pinned directory; tested in WO-23 PASS ("copied into a directory named as the pinned directory refuses `stub`").
  - `/_stub/` routes: refused unless the stub was started with `--test-controls` (WO-23 SPEC). `ops/stubs/` is not copied by `loop-install`.
  - The docs viewer is loopback only, decision G14 is named with a recommendation, and `deploy-check` refuses it in production (WO-08 SPEC).
  - `regress` refuses the real loop home; tested in WO-24 PASS (listing unchanged with `MD_LOOP_HOME` unset).
- Remark, not a deduction: the design does not say what `deploy-call` does when `MD_DEPLOY_TRANSPORT` is unset. That changes where a call goes, not whether an approval is needed.

### C5 Change quality: 9.8
- Changes that need a contract go to supervised work (verified):
  - Class D covers `contracts/` and protected paths (D 6.1).
  - A brief that names a protected path goes to table 4 (D 7.1).
  - Tree-check refuses those paths (D 8.2 item 3; D 8.5).
  - The way out is `change-supervise` (D 6.2).
- Faked coverage through the transcript is covered by D 8.6. The review must fail test code that "writes outside its temporary directory", and `target/contract/` is outside it. Existing step files are add-only, and gate step 4 still needs every earlier test to pass, so the contract step only adds a check. (inference)
- "A failed suite is never run again by itself" fits D 10 item 4: `regress` is not on the build path, and D 10's retry is a new build session, not a re-run. (verified)
- **C5-1 | Minor** | D 35.4 adds a sixth gate step, `contract`. D 35.6's tier 1 says it runs for "every change the loop builds (8.3)". But D 8.3 still has `gate-official` run `verify.sh … --steps build,clippy,test,site-test`, says "This gate runs the same five steps as `scripts/verify.sh`", and lists the conditions for `PASS` without `contract`. WO-23's FILES do not include `scripts/gate-official.sh`, yet its PASS says "the gate container runs the step". So as written, the official gate for loop-built changes leaves out the contract check, and the WO-23 builder must edit a file outside FILES. Adding the step is the safe choice. | D 8.3 lines 656, 666, 647-649; D 35.4 line 1951; D 35.6 line 1998; WO-23 FILES and PASS, lines 420-424 | **Smallest fix:** in D 8.3 add `contract` to the `--steps` list and to the `PASS` conditions; add `scripts/gate-official.sh` to WO-23 FILES, with a PASS line showing that an official run fails on a broken transcript.

### C6 Release: 9.8
- **C6-1 | Minor** | Tier 2 inside a candidate is not part of D 11.2's steps or D 6.3's reasons. D 35.6 says it runs for "a candidate whose diff from its base touches those paths (11.2)", but 11.2 has no such step: grep finds no "regress" before section 35. WO-17c PASS says the candidate "ends `candidate-failed` if its status is not `PASS`", yet D 6.3 says `candidate-failed` "always records a reason:" from a closed list that lacks this one. Left to the builder:
  - the reason text;
  - where the run sits (before staging, or inside an attempt with its 120-minute limit);
  - whether `release resume` re-runs it;
  - which tree's suites run (an export of the candidate commit, or the checkout).

  All are low-risk and can be settled by analogy with "gate on the tip". It only ever happens for supervised candidates, since a set's diff cannot touch protected paths. I put it in C6 because it concerns candidate steps and states, not change quality. | D 35.6 line 1999; D 11.2 steps 1-10; D 6.3 lines 368-373; WO-17c PASS (last clause) | **Smallest fix:** add to 11.2 step 1 "then `regress --tier 2` on an export of the candidate commit when its diff touches `scripts/`, `ops/` or `contracts/`", and add the reason "regression failed (tier 2)" to 6.3's list, with `release resume` allowed.
- `deploy-call` and the promote and rollback orders are consistent (verified):
  - WO-17b SPEC owns the `local` transport.
  - WO-17d and WO-17e test "against a local 'production' project", and their FACTS cite `md-deploy` from WO-17b.
  - Exit codes 0 to 3 (D 35.1) do not conflict with 11.3: maintenance results are read from the JSON.
- For C12, not deducted here: WO-17b's FILES line does not list `scripts/deploy-call.sh`, while its SPEC says "`scripts/deploy-call.sh` is in this order's FILES".

### Round-25 C6 minor: fixed (verified)
- D 11.3 step 2 (lines 1034-1037): "Promote runs it once more after `up` (step 4) and before `check`, and a rollback does the same once it has brought the base release up … repeating it changes nothing."
- WO-17d PASS (line 393): a run with the portal stopped at step 2 under `--hosting-down`, where the new portal's flag is on before `check`.
- WO-17e PASS (line 403): the same check for a rollback.
- D 11.4's own ordered sentence (line 1075) does not repeat the second `maintenance on`, but 11.3 step 2 names the rollback explicitly. I treat that as defined once and used elsewhere, so no deduction.

### What I could not check
- Whether the gate container has `jsonschema` and `yaml`. WO-23 marks this "to verify first" and gives a fallback (add the Debian packages). On the host, `python3` imports both, `jsonschema` 4.26.0. (verified on the host only)
- Whether the invite code `alpha-invite-1` can be used for 13 or more sign-ups on a local stack. Not checked; I did not read the portal's invite code. It affects only how tedious WO-25's 250-item seed is.
- Nothing was run (no cargo, no scripts, no Docker), as instructed.
