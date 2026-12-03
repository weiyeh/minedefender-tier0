<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 26 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 9.8 | 0 | 0 | 1 |
| C12 Executability | 8.4 | 0 | 1 | 3 |
| C13 Customer ease of use | 10.0 | 0 | 0 | 0 |

Result in my scope: **C12 fails (8.4)**. The others pass. I read the whole design (all 2041 lines), the whole work-orders file, rubric sections 1 to 3, and routing-policy section 7.

### C7: 10.0
No findings. Nothing in section 35 changes statuses, replies, "What's new" or close (D 35 says so). The stubs are test-only. Verified by reading.

### C8: 10.0
No findings. The probes:
- **Served contracts.** `GET /ops/openapi.yaml` needs the read token, on the ops listener only. `GET /v1/openapi.yaml` needs hosting's bearer token. Nothing is added to a public listener (D 35.2). WO-10's PASS checks that a request without the token is refused. Verified in the text.
- **Ops stub.** It listens on 127.0.0.1. The `/_stub/` routes are refused unless the stub is started with `--test-controls`. `loop-install` does not copy `ops/stubs/`. `deploy-call` refuses `stub` when run from the pinned directory, and WO-23's PASS tests that. This is enough: changing prod.env or the transport needs the owner's own environment.
- **`MD_LOOP_HOME`.** Only the owner's shell or `regress` can set it. n8n does not (WO-12), and sessions have no shell (D 8.1). If it is set wrongly, approvals land in a home the loop does not read, so the failure is safe. `regress` refuses to run against the real home, and WO-24's PASS tests that.
- **Docs viewer.** Image pinned by digest, published on loopback only, `contracts/` mounted read-only, never on production. WO-08's `deploy-check` rejects it by name or image, and it waits for G14.
- **Transcripts.** The format has method, path, status, request and response, with no header field, so there is nowhere for a token to go (WO-22 SPEC). No PASS item tests "never a token" directly, but by construction it cannot appear. Not deducted.
- **Injection text in fixtures.** Sessions with Read tools can see the repository, so they can see `cases.jsonl`. That text is written by a supervised builder and gives no more power than any other file in the repository. The defences of D 8.6 apply. Not deducted (inference).

### C9: 10.0
No findings.
- D 35.5 says every fixture is invented, with example.com addresses and 555 phone numbers. WO-24 runs `pii-check` over the corpus and requires exactly the ten personal-data cases to be flagged.
- Nothing new sends customer data anywhere.
- **Swagger UI observation, not deducted.** By default its online-validator badge can make the browser contact validator.swagger.io with the spec's URL. I am going from memory of how Swagger UI works and did not check it on this host. Only a loopback URL would leave, no customer data. The nine rules are about customer data, so this is not a C9 miss. Suggest saying "VALIDATOR_URL=none" in D 35.2 or WO-23.

### C10: 9.8
- **C10-1 | Minor | Cleanup after a regression run is not stated.**
  - What: D 35.6 runs suites under `tmp/regress/<run>/` with their own stub ports, and stops a suite at three times its `minutes`. Nowhere does it say that the stub processes started by a suite that is stopped are stopped too, or when `tmp/regress/` is removed. A stray stub left holding its port makes the next run fail for an unrelated reason. Tier 2 now runs inside `release candidate` (D 11.2, WO-17c), so this is in the unattended path.
  - Evidence: D 35.6 bullets; D 11.7 (removes caches, overlays and logs, not `tmp/regress`); WO-24 PASS ("is stopped and reported").
  - Smallest fix: run each suite in its own process group or `systemd-run` scope and stop the whole group at the limit; remove a passed run's directory; have `loop-clean` remove failed runs after 7 days.

Section 35 adds no loop state without an end state (inference: stubs and regress verdicts are not loop state).

### C11: 9.8
- **C11-1 | Minor | Reference to a measure that does not exist.**
  - What: D 35.5 says the corpus is used for "the weekly check of triage quality (13)". D 13 has no such check. Its nearest row is "Owner's corrections of triage and briefs", whose source is the approval record. Nothing says who runs the corpus weekly, what it costs in sessions, or which heading of the weekly note shows it. WO-18 cites only D 13, so it will not be built.
  - Evidence: D 35.5 row 1; D 13 table; grep finds "triage quality" only in D 35.5.
  - Smallest fix: drop the phrase, or add a D 13 row (source: `regress` on the corpus with real triage; when it runs; counted against the 100-a-day limit).

### C12: 8.4
- **C12-1 | Major | The session stubs the plan relies on are built by no order.**
  - What: D 35.3 says "Session stubs: As WO-13 and WO-16a already define them." WO-13 defines none; the word "stub" does not appear in its text (verified by grep). WO-24's PASS requires scale row 2, "One tick with 1,000 open items and stub sessions" (D 35.6). That needs a triage-session stub inside WO-14's tick and WO-13's launcher. Neither `scripts/session.sh` nor `feedback-triage.sh` is in WO-24's FILES, and WO-16a, which builds a build-session stub, comes later (group 8) and is not a dependency.
  - Why Major: the builder would have to decide how a pinned security-boundary launcher (D 8.1) accepts a stub without the pinned loop becoming redirectable. That is a design decision. D 35.3 promises that no pinned script can reach a stub, but gives no rule for sessions like the one `deploy-call` has. Also WO-25 and WO-19 rerun tier 4.
  - Smallest fix: give WO-13 (or WO-24, with `session.sh` in its FILES) a test-only session stub, selected the way `deploy-call` selects its transport and refused from the pinned directory, and correct D 35.3.
- **C12-2 | Minor | The contract step never reaches the loop's own gate.**
  - What: D 35.6 tier 1 says the contract step runs for "every change the loop builds (8.3)". But D 8.3 still runs `verify.sh --steps build,clippy,test,site-test` and says "the same five steps". WO-23 adds the step to `verify.sh` only; `scripts/gate-official.sh` is in no order's FILES for this.
  - Evidence: D 8.3, design lines 656 and 666; D 35.6 tier table; WO-23 FILES.
  - Smallest fix: add `gate-official.sh` to WO-23's FILES and `contract` to D 8.3's step list.
- **C12-3 | Minor | Commands built before WO-22 are never held to their command files.**
  - What: `loop-lock` and `loop-alert` (WO-12), `tree-check`, `gate-sandbox` and `gate-official` (WO-11), `session`, `json-check`, `pii-check` and `plain-check` (WO-13), and `path-tasks` and `map-sync` (WO-13b) all get command files in WO-22, with D 35.1's uniform exit codes (busy = 3, wrong usage = 2). None of those orders cites D 35.1. Section 1's rules apply only "where a contract file exists", and WO-13b is built in the same group as WO-22. No order checks one real output or one wrong usage of these commands, or retrofits their exit codes. A mismatch would surface only when a later consumer's test fails, and then as an escalation.
  - Smallest fix: WO-24, which already back-fills suite files, runs `contract-check --command` and one wrong usage on every command already merged, with a correction order for any mismatch.
- **C12-4 | Minor | The group-3 note rests on a false premise.**
  - What: the note says WO-13b waits for WO-10 to merge "so the map it builds includes WO-10's regions". WO-10 edits only `crates/md-hosting/` files, and D 16.4 "What it covers" does not include md-hosting. The sequence is workable but pointless, and a WO-13b builder will look for regions that do not exist. WO-10 is not a path-map order, so no exception is needed at all.
  - Smallest fix: delete the note.

C12 checks that passed:
- **Schedule (a), rebuilt from the "Depends on" column.** Every order's dependencies are in earlier groups. No group has more than 3 orders. No two orders of a group share a file: I checked `verify.sh` (01 in G1, 23 in G4, 05b in G8), `ops/gate/Dockerfile` (11, 23), `docker/Dockerfile` (03, 03b), the compose files, `deploy-call.sh` (23 in G4, 17b in G10, named in 17b's SPEC), `steps/mod.rs` (10, 04a, 05a, 06 in four different groups), md-portal `tests.rs` (one per group), and `change-retry.sh` (15b, 16a, 16b in different groups). Only one stack per group before WO-07 (02 in G1, 03b in G4). Path-map orders 04a, 04b, 04c, 05a, 05b and 06 are in different groups.
- **Hidden dependencies.** WO-14, 15a, 15b, 16a and 16b no longer use a local stack. WO-17c's dependency on 25 brings in 16b, 17b, 15b, 24, 05b and 07. WO-05b names `verify.sh` in its PASS as "then in its FILES", which is explicit enough. WO-17a uses the staging command files from WO-22 without declaring the dependency; the schedule covers it (G3 before G5). Not deducted.
- **The four new orders (b).**
  - Facts verified on the host: `contracts/hosting/openapi.yaml` is `openapi: 3.1.0`; `contracts/portal/` holds only README.md; `docker/Dockerfile:52` copies `contracts`; `python3 -c "import jsonschema, yaml"` prints ok.
  - Sizing: WO-22 at M (8 to 9 routes, about 30 command files, 4 schemas, a checker) is plausible at about 2 sessions, so not deducted.
- **Effort (c).** The definition is stated as an estimate with its basis. Totals verified by counting: 6 S, 12 M, 17 L, 2 XL = 37 orders and 89 sessions; 17 groups after WO-00.
- **Common fields (d).** The 13 fields of policy section 7 are all present.

### C13: 10.0
No findings. Section 16 is unchanged and section 35 adds no customer-facing text.

### Round-25 minor (C12, WO-17b maintenance verb): fixed
Verified in the text:
- WO-17b's SPEC cites D 4.4 (the maintenance row and `hosting_down`).
- It depends on 05b, 08, 09, 10 and 23.
- Its FACTS say the verb reads `MD_HOSTING_TOKEN` and `MD_OPS_WRITE_TOKEN` from `/opt/minedefender/env` and reaches hosting on the port that WO-08's production file publishes on 127.0.0.1.
- WO-08's SPEC and D 11.1's last row both say hosting's port is on 127.0.0.1.

One loose end, not deducted: `deploy-call`'s behaviour when `MD_DEPLOY_TRANSPORT` is unset, and where the pinned loop gets `ssh` from, are not stated. The safe default (refuse) is obvious.

### Not checked
- Swagger UI's real default network behaviour: nothing run.
- Whether the gate image has Python with `jsonschema` and `yaml`: WO-23 verifies that first and has a fallback.
- Nothing executed apart from one Python import check, per the operating rules.
