---
type: Index
title: "Symptom index: the failures Tier 0 has already met, with the known cause, how to confirm it, and what was done"
description: "If you see this message or behaviour, here is what the record established as its cause, the one check that confirms it, what was done and where it is written, and whether it is still open. Ten areas: the gate, the regression suite, daily builds, time-dependent tests, Docker and the host, the gate sandbox, merging and RG numbers, reviews that never end, agents and sessions, the product. Built from records only; nothing here is a formal proof."
tags: [tier-0, symptom-index, troubleshooting, gate, daily-build, escalations, arb, regression-register]
status: draft
generated: { by: claude-sonnet-5-5 (for the ARB), at: 2026-12-07T21:43:16Z }
sources:
  - id: fallback
    resource: ls, grep and sed -n over the files below
    title: "Documented fallback: codegraph hangs on this host (takeover notes section 4) and no graphify graph exists in this clone, so the files were read directly"
  - id: bq
    resource: /mnt/tmp/minedefender-tier0/docs/build-questions.md
    title: "Build question register: BQ-01 to BQ-23, escalations E-01 to E-11, and the night section of 2026-12-07 to 08 (rows are cited by their time)"
  - id: rulings
    resource: /mnt/tmp/minedefender-tier0/tmp/orders/arb-rulings/
    title: "The 12 ARB ruling files of the night of 2026-12-07 (044150Z, 045000Z, 045500Z, 050500Z, 051500Z, 052500Z, 053500Z, 054500Z, 055500Z, 061000Z, 062000Z, 063000Z)"
  - id: takeover
    resource: /mnt/tmp/minedefender-tier0/kb/2026-12-05_082652_takeover-notes-for-the-next-architect.md
    title: "Takeover notes for the next architect, sections 4 (host facts), 7 (queue and flakes) and 9 (lessons)"
  - id: register
    resource: /mnt/tmp/minedefender-tier0/docs/regression-register.md
    title: "Regression register RG-001 to RG-056, the rules for rows, and the accepted residue"
  - id: daily
    resource: /mnt/tmp/minedefender-tier0/tmp/daily/20261207/
    title: "run1 to run3 logs and verdicts, run4-classification.md, run5-classification.md, run6 verdict and pytest-stack.out, whats-new.md"
  - id: handovers
    resource: /mnt/tmp/minedefender-tier0/tmp/handovers/
    title: "executor.md and arb.md (state at about 09:10Z on 2026-12-07)"
  - id: notes
    resource: /opt/git/minedefender-tier0/kb/2026-12-08_*_md-wo-<order>-what-it-proved.md
    title: "The 23 order notes (26c, 26, 26b, f20261205-1, 13, 12, 01, 01b, 02, f20261205-2, f20261205-3, 22, 11, 03, 10, arb-g, arb-w, daily-run5, f20261205-4, merge-arb-b, f20261205-5, arb-b, arb-h): only the sections 'What was tried and did not work' and 'What is still not proven or open'"
  - id: rules
    resource: /mnt/tmp/minedefender-tier0/CLAUDE.md
    title: "Project rules (compose files, no sudo, tmp/, Docker 2.24, ext4 working copy)"
---

# Symptom index

- Search this note for the exact message or behaviour you see; messages are quoted from the record.
- The "known cause" column is what the record established. Where it says "cause not established", nobody found the cause; do not treat it as known.
- Confirm with the one check in the third column before you act. Where two records disagree, both are given.

Short forms: BQ and E are rows of `docs/build-questions.md` (night rows are named by their time, UTC); a ruling is a file in `tmp/orders/arb-rulings/` named by its time (for example 052500Z); RG is a row of `docs/regression-register.md`; "takeover s.N" is a section of the takeover notes; "note <order>" is `kb/2026-12-08_*_md-wo-<order>-what-it-proved.md`.

## The gate (scripts/verify.sh and its history rules)

| # | Symptom | Known cause | How to confirm | What was done, and where written | Still open? |
|---|---|---|---|---|---|
| G1 | Gate "ended FAIL after 7 s with tree_clean false (no step ran)" (run 20261207T023545Z) | The gate was started by a second executor on an unclean tree; two executors had started at 02:35 UTC | `git status` shows pending files; read `tmp/verify/latest.json` for `tree_clean` | The subagent was stopped; executor -08 reran the gate on a clean tree. Night row 2026-12-07 02:50 | No |
| G2 | The gate fails with "Argument list too long" once the workspace has enough tests | `verify.sh` passed each value to jq as one `--arg`/`--argjson` (18 calls) | `grep -n -e '--arg' scripts/verify.sh` shows none left; RG-050 is red on afb1786 | All moved to files by one helper `jqv` (mode-600 file in a mode-700 `.jqv.XXXXXX` folder). RG-050; note 01b; BQ-19 | A killed gate can leave a `.jqv.*` folder (note 01b); BQ-19 F2 (allow-list by call site) became a small order (ARB-14) |
| G3 | Merge-gate step regression: "two tests for RG-050" and 48 failing gate-verdict cases | Both branches added a row with the same RG number | `grep -n 'RG-050' docs/regression-register.md` on the merge shows two rows | Not a defect of 01b; the other branch's merge step renumbers. Note 01b | No |
| G4 | The gate fails because the register has a numbering gap, or "RG-060 once held, then gone" (the register's history rule) | A number was reserved or moved down: the history rule (`tests/regression/test_gate.py`, test_register_agrees_with_tests) refuses a gap, a row that is gone, and compares numbers only | `git log -p docs/regression-register.md` shows the missing or removed number | See M2 to M4. Note f20261205-3 (046 without 045); night rows 03:25, 03:50, 04:00 | Rule settled: numbers contiguous, only move up |
| G5 | Merge gate of f20261205-4 FAILED "on the floor count (56, should be 55)" (run 20261207T034742Z) | A count in `ops/gate/test-floor.json` was written without measuring | Compare `regression_tests` in the floor file with the number of passing `test_rg_` tests | Fixed in fff8234 and ff24ef3. Note f20261205-4 | No |
| G6 | Gate failed (run 20261207T031615Z, `steps/06-regression.log`): the gate-verdict case "rust tools (order 26b)" counts only names written `"tests::..."` in test_portal.py, and RG-052's list held `landing::tests::c3_...` | The gate script counts only `tests::` names | Read `scripts/tests/gate-verdict.sh` near L1400 and L1491 | The name left RG-052's list; the gate script is outside the order's files. Night row 2026-12-07 night (builder f20261205-4 c3). Same cause in note arb-h (the N1 landing test has no RG row) | Yes: "a gate fix for module tests is for the architect" |
| G7 | A row for a `stack`-marked test fails every gate | The gate's regression step deselects `stack` tests (`reg_args`, verify.sh L122) but wants exactly one result per register row (L160-162) | Add a `stack` row and run the gate; it fails | Ruling 050500Z (arb-g): a fixed row may carry `stack` alone only as half of a pair (gate counts one deselection; the daily stack suite needs exactly one result per stack row) plus a history rule. Night rows 2026-12-07 night and 05:05 | Open: arb-g stack cells not built, QA not run (note arb-g) |
| G8 | 46 "rust tools (order 26b ...)" gate-verdict cases failed at 8b5bc54 (`527 passed, 46 failed, 573 cases executed (expected 573)`) | Two records disagree. Ruling 050500Z expected load and ordered one solo rerun. Note arb-g says the rerun alone also failed: arb-g's own defect, it expected 57 register rows and the step runs 56. Run-5 classification says the "46 under load" belongs to arb-g's tree, not to run 5 | Compare the count of rows expected with the rows the regression step runs | Fixed in 14b4521 and d84544c; bb3e78d left 1 case lacking "; <s> left to the stack" | The first run's load was not recorded and cannot be recovered |
| G9 | Floor "rises" not seen: rows in `test_hosting.py` never raise the floor | `test_floor_does_not_exceed_tests` counted `test_rg_` functions only in test_gate.py, test_loop.py and test_portal.py | Add a `test_rg_` function in test_hosting.py; floor unchanged | Joined to arb-g: one discovery source for every `test_*.py`. Night row 04:15. arb-b's floor of 50 with a reasons entry accepted until arb-g merges | Open until arb-g merges |
| G10 | A caller gets a wrong `PASS`: first by a flag, then an environment variable (score item B2, three rounds) | Specification defect: the order let the caller supply commit and tree state | Read the verdict's `provenance` field | E-01: provenance recorded; flags refused wherever `.git` exists; floor compared with its whole history. RG-001 to RG-024 are the order-01 findings | No (residue listed in the register header) |
| G11 | `PARTIAL-PASS` inside the gate container; `regression` NOT_RUN and not in `ops/gate/required-steps.txt` | Order 11 did not run the regression suite inside the container | Read the container verdict's step list | Night row 04:25: order 11 correction c2 must run it inside; closed table of steps (build, clippy, test, site-test, regression inside; compose-config outside) | Open: c2 not built (note 11) |
| G12 | Gate FAIL reported after a flake; the name of the failing Rust test is lost (order 11 QA round 2, exit 101) | `gate-official` deletes the work folder; the verdict keeps only the exit code | Look for the test name in `qa2/go-tip.json`; it is absent | Carried as an open line "failed once under load at ede9150, test not known". Note 11 | Yes; cause not established |
| G13 | Gate's own build, clippy and test steps use plain `cargo` from PATH | The Rust-tools rule of order 26b is not adopted by the gate itself | `grep -n cargo scripts/verify.sh` | Left to the architect. Note 26b | Yes |

## The regression suite (scripts/pytest.sh)

| # | Symptom | Known cause | How to confirm | What was done, and where written | Still open? |
|---|---|---|---|---|---|
| R1 | Plain `pytest` is refused with one line, or prints a "pass" that is not trusted | Only `scripts/pytest.sh` is a supported start; code run before the suite can replace what it reads | Run `scripts/pytest.sh` instead | E-06, registry revision 42; the register header | The promise is for that start and the gate's step only |
| R2 | `RESULT: FAILED: 1 of 40` naming `test_rg_014` on a clean run | Other suite runs loading the machine; the fixed 60 s, 900 s and then clock limits all failed honest runs | Rerun when the machine is quiet; read the RG-014 row (limit now 3.0 s processor time per executed case) | E-02, RG-014, RG-045; order 26c (round 1 replaced 900 s, which failed 3 of 3 under 32 loops) | Note 26c: cause B reasoned from code, never reproduced |
| R3 | Every product row FAILED: "a file that changes which Rust tools run was found: <path>; remove it or ask" | A `rust-toolchain*` or `.cargo/config*` above the repository, or a link, or one not equal to its committed content | The path in the message | Register header (registry revision 46, order 26b) | By design |
| R4 | Every product row FAILS "this folder is not its own git checkout" | The root git reports is not the suite's own root | `git rev-parse --show-toplevel` | Register header, order 26b | By design |
| R5 | Closing lines `Came back: RG-<nnn>: <What was wrong>` or `Could not be checked: RG-<nnn>: <reason>` | A fixed defect has returned, or its test could not run | Read the line above `RESULT:`; the RG row says what was wrong | Register header | By design |
| R6 | gate-verdict cases fail with "(no <worktree>/.venv: run scripts/test-setup.sh)"; runner "executed 347 cases, expected 550" | `.venv` is untracked (`.gitignore:12`), so a fresh worktree has none | `ls <worktree>/.venv`; run `scripts/test-setup.sh` | Daily run 5; ruling 054500Z; daily-build.sh gained a setup step. Note daily-run5 | Why only 347 of 550 ran is not examined (inference: the missing .venv) |
| R7 | Clean run fails in a deep checkout: a path over 200 bytes (240 for the suite's scratch checkouts) or a path with a space | "A clean run never reports a failure" named no conditions | Path length of the checkout | E-09, registry revisions 50 and 51; note 26c | Unguarded fixture paths of 246 and 259 bytes are not judged |
| R8 | A `stack`-marked test or a test needing cargo cannot be written inside the regression suite (RG-041 could not be written by the builder) | `scripts/pytest.sh` fixes PATH to /usr/bin:/bin, where cargo is absent | `command -v cargo` inside the suite's environment | The architect added RG-041 at merge. Note f20261205-1; takeover s.9 item 5 | No |
| R9 | Four regression tests fail | The working copy is on the NTFS-style mount `/mnt/opt`, where `chmod` is ignored | `stat -c %a` on a key file; `df` of the path | CLAUDE.md rule: keep the working copy on ext4 | No; keep to ext4 |
| R10 | `test_rg_026` guards the 120 s lock wait only by reading the source text | No behavioural test was written | Read the test | Notes 26 and 12 | Yes |

## Daily builds

| # | Symptom | Known cause | How to confirm | What was done, and where written | Still open? |
|---|---|---|---|---|---|
| D1 | Run 1 (eb6ad1e, 2026-12-07): "daily-build: FAIL (failed: scripts/tests: loop-skeleton.sh)"; "loop-skeleton: MD_LOOP_HOME must be set to a folder under tmp/ of a checkout" | The daily script gave the suite no scratch folder of its own | `run1/scripts-tests.log` line 6 | Script fixed; whats-new.md "How the build went" | No |
| D2 | Run 2 (8286a35): failed step `scripts/tests: contract-check.sh`; "contract-check tests: MD_LOOP_HOME is not set; set it to a folder under the tmp/ folder of a git checkout" | Same as D1 for a second suite | `run2/scripts-tests.log` line 2 | Same fix; run 3 (ac90511) passed every check and was tagged `daily-20261207` | No |
| D3 | Run 4 (0a1f7a1): failed before stack-up at `session-canary.sh` case K16-INT, 1 of 242 (line 185, FAIL K16-INT) | Cause not established. Classed PRE-EXISTING: it passed at ac90511 in runs 1 to 3, and `git diff --name-only ac90511 0a1f7a1 | grep '^scripts/'` prints nothing | The two commands in `run4-classification.md` | Ruling 045500Z: one run 5 allowed; K16-INT goes to arb-w ("reproduce deterministically or report cause not established"); on the integrator's known-flaky list. Night row 04:52 | Yes. Note arb-w: candidates (a) a machine stall and (b) a leftover launcher process retaking the lock were not shown |
| D4 | Run 5 (0a1f7a1): `== 323 passed, 24 failed, 347 cases executed (expected 550)` | Infrastructure: no `.venv` in the detached worktree `daily-run5`; all 24 failures say so | `run5-classification.md`; `ls /mnt/tmp/md-wo/daily-run5/.venv` | Ruling 054500Z amended "no run 6" for this case (a changed environment, routing policy s.9). Note daily-run5 | Command line of run 5 not recorded |
| D5 | Run 6 (0a1f7a1): all 550 gate-verdict cases passed, then 6 stack tests failed at step pytest-stack; the loop test shows "The loop stopped: less than 5 GB of disk space is free." | Disk under 5 GB free (3.3 GB, from the executor's note; no measurement file) | `df -h /` | Stack restored to ac90511 with compose services only; no tag `daily-20261207-2`; "No run 7 without the owner". Handover executor.md "DISK FULL (/ 100%, 3.2G free at 09:07Z)" | Yes: whether the 6 tests pass with disk is not shown; the owner frees space |
| D6 | Run 6 first needed `scripts/test-setup.sh` and it needed a download | No network step allowed | Ruling 054500Z condition 1 | `cp -a` of the main `.venv` as the allowed fallback; the suite's own start check accepted it | No |
| D7 | `release-identity.sh` exits 3 in every daily run | Prerequisite images are missing | `release-identity` file of 890 bytes in runs 4 and 5 | Not changed (notes 03, arb-b) | Yes: the suite is not exercised daily |
| D8 | Two executors started at 02:35 UTC | The owner's terminal session -08 and the architect's subagent | Process list / handovers | Subagent stopped; -08 is the executor. Night row 02:50 | No |
| D9 | Daily run asks whether `tmp/proxy-override.yml` stays before `docker-compose.lan.yml` exists | CLAUDE.md names only the lan file as the exception | Night row 02:55 | The override stays until f20261205-5 merged | Settled by the ARB |

## Tests that depend on time, load or a port

| # | Symptom | Known cause | How to confirm | What was done, and where written | Still open? |
|---|---|---|---|---|---|
| T1 | Acceptance scenario "The local anchor is retried once the mailbox is back" (features/device/audit_chain_and_anchor.feature:62): "0 anchor.sent events, expected 1" (merge gate of arb-b at 7a19fc4, run 20261207T045236Z, `steps/03-test.log` L105-126) | Two records. Ruling 051500Z and the takeover notes call it a known timing flake; ruling 063000Z says :62 holds no timed wait: it is a race, proven in arb-w `reproduction.md` sections 1 and 2. It passed 10 of 10 alone at 91dec45. Note arb-b: whether it existed before arb-b is not proven | Run the one scenario at the base 0a1f7a1 up to 30 times (ruling 051500Z step 2); read arb-w `reproduction.md` | Merge reverted (`revert -m 1`, ad6f0fb); arb-w step 2 fixes the race by holding (a marker), red first; if shown on the base, recorded PRE-EXISTING; arb-b and that fix merge together. Night row 05:00 | Yes |
| T2 | Other flaky cases (takeover s.7 item 3): `audit_chain_and_anchor.feature` (several scenarios), a mailbox anchor scenario, `crates/md-mailbox/tests/api.rs` `reauth_stale_signed_at_401`, `crates/md-localdefender/tests/localdefender.rs` `consent_update_is_queued_...`, a 502 `box_unavailable`, a token-rotation grace timeout | Waits on a clock under load (takeover s.4: load average 20 to 360 on 40 cores) | Rerun alone; the flake rule (takeover s.9 item 12) | Flake rule: a failure only in untouched crates, only on those waits, is rerun with the exact tests recorded. Fix: markers instead of waits (arb-w) | Yes; each needs a marker and an RG row |
| T3 | `md-hosting tests::mgmt_passthrough_box_down_is_502_without_identifiers` gets 401 where 502 is expected (crates/md-hosting/src/tests.rs:1362); passed on rerun and in three later gates | Cause not established | Evidence `/mnt/tmp/md-wo/01b/tmp/orders/01b/gate/run-1/` | BQ-20; ARB-09: a new order, opus; step 1 must reproduce the failure or the order stops | Yes |
| T4 | Live-stack acceptance scenario: "mailbox held 5 envelopes, expected 2" (order 26 round 1) | Not stated in the record | Note 26 | One rerun under the flake rule | Cause not established |
| T5 | `pay_once_simultaneous_confirmations_of_two_open_payments_make_one_subscription` failed once in 10 under mutation 5 | Possible flake; never seen failing unmutated | Note f20261205-3 | Not investigated | Yes; cause not established |
| T6 | `loop-skeleton.sh` / gate-verdict cases with clock timers fail under load; SIGINT case ended `exit 130` or failed under load 49 | Fixed-time limits and `timeout` without `--foreground` | `grep` the audit tags in the suites | RG-045; order 26c; E-09 | Residue noted in note 26c |
| T7 | A test that restarts a service on the same port later fails; the in-test mailbox "frees its port on stop and later restarts on it with a sleep-retry" (arb-b QA round 1, F1) | An address that is dead or served again was not held; another scenario's server could take it | Read md-acceptance mailbox start/stop | Ruling in night row 04:30 (ARB-09 rule): the address is held from first bind to the end of the scenario; a placeholder socket with SO_REUSEPORT, no sleep-retry. RG-057/058 (arb-b, not yet merged) | arb-b not merged |
| T8 | Reviewers keep finding more timed waits (arb-b rounds 2 and 3: 16 missed) | A list defined by a search pattern can always be extended (E-11) | Read E-11 | Ruling 044150Z; arb-w step 1 inventory by a closed rule: 782 rows (D 519 / S 176 / C 1 / N 86 / U 0), `forms.txt` six forms (handover executor.md). Rulings 061000Z, 062000Z, 063000Z | Step 2 not started |
| T9 | Which timed waits are defects? | Only S sites (the test passes because time passed) are the defect; D (a deadline on an event) and C (time is under test) stay | Ruling 061000Z closed test: a site is D if the call returns early on an event | Ruling 063000Z settled the 95 undecided rows and six readings; D sites later get one named constant per suite (E-02) | Open (orders not yet named) |
| T10 | K16-INT intermittently fails (see D3) | Cause not established | See D3 | Left unchanged; `session-canary.sh` mkstub :150 matched as an S sleep (C2C-1, pre-existing) | Yes |

## Docker and the stack on this host

| # | Symptom | Known cause | How to confirm | What was done, and where written | Still open? |
|---|---|---|---|---|---|
| K1 | `docker compose` ignores `!override`; ports publish on all interfaces | The default compose is 2.21; `!override` needs 2.24 or later | `docker compose version` | CLAUDE.md; takeover s.4: use `scripts/dc.sh` or `/usr/libexec/docker/cli-plugins/docker-compose` with both files. After `up`, `ps` must show only `127.0.0.1` | No |
| K2 | "error getting credentials" in `gate-official --build-image` (env -i, PATH /usr/bin:/bin) | The Docker Desktop credential helper is not on that PATH | Run the build with that PATH | BQ-23 E2; ARB-12: the image build always uses an anonymous, empty Docker configuration. Takeover s.4: repo-local empty `DOCKER_CONFIG` | No |
| K3 | Docker hangs on a bind mount | Bind mounts of paths under `/mnt/tmp` hang Docker Desktop | Mount a path under `/mnt/tmp` | Takeover s.4: mounts must live under the home folder; blocks order 11 as designed | Yes, a design constraint |
| K4 | `DOCKER_HOST` not found | Docker Desktop: `DOCKER_HOST=unix:///home/<user>/.docker/desktop/docker.sock` | `echo $DOCKER_HOST` | Takeover s.4 | No |
| K5 | `python3` reads YAML differently | Default `python3` is conda 3.13 (PyYAML 6.0.3); `/usr/bin/python3` is 3.10 (PyYAML 5.4.1) | `python3 -c 'import yaml;print(yaml.__version__)'` for both | Takeover s.4; E-05: the contract checker reads every scalar as text | No |
| K6 | `cargo` not found under /usr/bin | `cargo` is `~/.cargo/bin/cargo`, a rustup proxy | `command -v cargo` | Takeover s.4 | No |
| K7 | `codegraph` hangs | Not stated | Run it | Takeover s.4: use grep and read; no graphify graph exists in this clone | Yes |
| K8 | Commands refused: `sudo`, `kill`, `pkill`, `killall` (not even signal 0); writes to `/tmp` | Standing rules | CLAUDE.md | Use `docker compose ... stop|down`, `scripts/run-native.sh stop`, `{project}/tmp/` | No |
| K9 | Three processes still hang (186705, 186503, 147328) | Left by order 11's first session | `ps -p 186705` | Takeover s.4: the owner must end them | Not re-checked here |
| K10 | Volumes at risk | `down -v` or removing a volume destroys the five `minedefender-phase1_*` volumes (created 2026-12-01) with the owner's test accounts | `docker volume ls` | Takeover s.4, CLAUDE.md: never `down -v` | No |
| K11 | Disk full: `/` at 100%, 3.2G free at 09:07Z; all builds held | Many `target/` folders of merged worktrees (about 53 GB: md-wo/22, 01b, f20261205-4, f20261205-5, merge-arb-b) | `df -h /` | Handover arb.md item 1; nothing is deleted without the owner's word | Yes |
| K12 | The stack test adds one `md-customer-*` container per daily run | CLAUDE.md forbids deleting a customer container | Count containers | Night row 03:35: the test reuses one customer `regression-lan-<MD_LAN_HOST, dots as hyphens>` | No |
| K13 | A customer container binds `0.0.0.0:20001->3128` | That is the lan exception (customer proxy ports only) | `docker ps` ports | CLAUDE.md exception, owner 2026-12-07; run5-classification section 4 | By design; the existing container stays on 127.0.0.1:20000 |
| K14 | `README-PHASE1.md` L42-43 and smoke.sh, demo.sh, docker-compose.yml L1 start the base file alone | Pre-existing; against CLAUDE.md | `grep -n docker-compose README-PHASE1.md` | Night row f20261205-5 c1; owner's list item 5 | Yes |
| K15 | `site-test.sh` ends unsuccessfully at setup | `scripts/site-test.sh:155` sets `no_proxy='*'`, so the curl at 236 skips its `-x` proxy; unchanged since a5709f9 | QA diagnosis in `qa/verdict.json` key `site_test` | Escalated as pre-existing (note 02); takeover s.7 item 4 | Yes |

## The gate sandbox (order 11)

| # | Symptom | Known cause | How to confirm | What was done, and where written | Still open? |
|---|---|---|---|---|---|
| S1 | A "build session" allowed one command could still run others (the `claude` program lets through commands it judges read-only; `id` ran) | No flag prevents it | Canary case | BQ-13: the build session gets no command tool; the launcher runs `gate-sandbox` itself after the session, at most three rounds. Note 13 | No |
| S2 | Order 11 step 0 spike FAILED: git 2.39.5 refuses the repository: "dubious ownership" | Suite's fixed environment (GIT_CONFIG_NOSYSTEM=1, GIT_CONFIG_GLOBAL=/dev/null); /src and /src/.git are root-owned while the user is uid 1000 | Spike `c2/spike0.md` | Night row 04:25 and 2026-12-07 night: approach 1 (stat-checked `-c safe.directory=/src`) is provisional; the owner chooses | Yes: owner's choice |
| S3 | ptrace probe `se4` "proved nothing" | It targeted its own process | `se4` was removed | ARB error: an unmeasured fact (night row 04:10); refusal probes now run under the profile and under `seccomp=unconfined` and record the mechanism | No |
| S4 | `ops/gate/seccomp.json` is a deny-list with default allow | Written as a deny-list | BQ-23 E3 | ARB-13: Docker's default seccomp profile, byte for byte, pinned by tag and SHA-256 | Probe table not yet in the registry row (note 11) |
| S5 | `gate-sandbox.yaml` cannot be written: no `needs` value for "docker and the gate image" | The registry's `needs` list lacked it | BQ-23 E1 | Value `docker` added (registry revision 56) | No |
| S6 | Harness refused the builder's `report.md` write (order 11) | A permission check | Handover | Not worked around; text kept in its handover. Night row 2026-12-07 night (11 c2) | Owner's list |
| S7 | A forged `PASS` through a committed file (a `pytest.ini` key, `conftest`, `.pth`, fake `.venv/bin/pytest`) | The gate cannot defend against a person who commits code written to forge its result (E-03) | Register "Accepted residue" | The boundary is written down; the tree check of order 11 guards the protected paths | Residue accepted |

## Merging and regression numbers

| # | Symptom | Known cause | How to confirm | What was done, and where written | Still open? |
|---|---|---|---|---|---|
| M1 | `integration` is red at ad6f0fb ("floor-history rule after a reverted merge") | The merge of arb-b (7a19fc4) failed its gate on `integration` and was reverted with `revert -m 1`; the floor-history rule cannot tell a revert from a lowered floor (md-hosting 79 to 78, no reasons entry) | Run the gate on `integration`; `git log --oneline -3` | Ruling 052500Z: frozen; three approaches for the owner (1 reset to 0a1f7a1 with backup `integration-backup-20261207` and re-apply docs commits, recommended; 2 change the rule; 3 go forward, not possible). Process rule: merge on a branch, gate there, fast-forward; never revert on `integration` | Yes: owner's choice |
| M2 | Two branches that each add their own `reasons` entry in the floor file cannot both be in history | The rule wants every earlier list to be the beginning of the current one | Ruling 052500Z | A gate-lane order after arb-g: a branch adds its entry only in the merge-preparation commit after merging `integration` | Open (handover arb.md, executor.md KNOWN DEFECTS) |
| M3 | RG number clash: f20261205-5 took provisional RG-051, already used on wo/f20261205-4 | Block assignment by the architect (03:25) left gaps | Night rows 03:25 and 03:50 | Contiguous numbers in merge order; a branch takes the next free number on `integration`; numbers only move up; the offline row went RG-051 -> RG-060 -> back to RG-051 | Settled |
| M4 | f20261205-5's renumber RG-060 -> RG-051 "failed the register's history rule (RG-060 once held, then gone)" | A downward renumber looks like a deleted row | `git log -p docs/regression-register.md` | The squash: c1 66e01e6 and c2 5ecb1b4 folded into 3f6f12c on 170c976; backup branch `wo/f20261205-5-backup-c2` kept; "not a precedent for rewriting a branch QA has judged". Night row 04:00 | The backup branch awaits the owner |
| M5 | How does f20261205-4 merge after f20261205-5 holds RG-051 | Rows renumber UP (051..054 -> 052..055) | Night row 04:00 | Normal `--no-ff` merge; a renumber alone needs no new QA round; never squash f20261205-4. Merged at 0a1f7a1 | Settled |
| M6 | arb-b's rows RG-052/053 renumbered RG-057/058 at the merge step | Same rule | Merge commit message of 7a19fc4 | Reverted with the merge | arb-b not merged |
| M7 | Two builders change the same file and collide | Shared files (`scripts/tests/gate-verdict.sh`, `ops/gate/test-floor.json`, the clone's `integration` checkout) are touched by several orders | Takeover s.9 item 8 | One owner of a shared file at a time; sequence the orders | No |
| M8 | Option (a) "compare failure rates over 10 runs each" for a rare flake | Shows nothing (most likely 0 of 10 against 0 of 10) | Ruling 051500Z | Refused: "pre-existing" must be shown on the base revision | No |
| M9 | A merge that failed its gate left a merge commit on the shared branch | Merging directly on `integration` | Note merge-arb-b | Ruling 052500Z process rule | No |

## Reviews that never end (a specification without an end)

| # | Symptom | Known cause | How to confirm | What was done, and where written | Still open? |
|---|---|---|---|---|---|
| E1 | Three QA rounds fail on one order, each on a new way round the same check | The specification never said where its promise ends | Count the failed rounds; read the escalation | Escalations table: write the boundary down; routing policy s.10 | See rows below |
| E2 | E-01 (order 01): B2 failed three rounds on a wrong `PASS` | Caller could supply commit and tree state | See G10 | Provenance recorded, flags refused | No |
| E3 | E-02 (order 26): RG-014 failed first on clock time, then on processor time | A 60 s limit set without measuring (script uses 320 to 400 s) | `RG-014` row | 900 s then 3.0 s per case. Rule: no numeric limit in an order without a cited measurement | No |
| E4 | E-03 (order 26): each round a new committed file forges `regression` PASS (`required-steps.txt`, `xfail`, a printed line, a `pythonpath` key) | The gate's promise had no stated end | Register "Accepted residue" | Registry revision 23: `pytest.ini` keys limited to three, isolated pytest, protected-path list | Residue accepted |
| E5 | E-04 (order 13): the personal-data check misses forms | Dot rule written twice in different words; "sentence" undefined | `pii-check` vectors file | Vectors file owned by the architect is the authority (registry revision 29) | No |
| E6 | E-05 (order 22): `contract-check --lint` lets through wrong contracts (`012` read as ten, an unquoted `on` read as true) | YAML reader guesses types; allow-lists in prose | Run the checker on those forms | Every scalar is text (registry revision 41); lists closed | Boolean schema question open (ARB-11) |
| E7 | E-06 (order 26): the owner's closing line could be made to say everything passed | The architect promised that plain `pytest` in an uncontrolled environment tells the truth | See R1 | One start, `scripts/pytest.sh` (revision 42) | No |
| E8 | E-07 (order 13): each round a new object planted in the loop home (stale folder, link, FIFO at the lock) | Specification never said who can plant objects and when | Read E-07 | Revision 45: check at start and under the lock; swaps by the same user during a run are outside the promise | Minor items open (note 13) |
| E9 | E-08 (order 22): reviewers keep writing new mutations | "Full mutation coverage" had no end | Read E-08 | Revision 49: rule list is the contract; outside it a minor, once | No |
| E10 | E-09 (order 26c): a clean run reports a failure under new conditions | See R7 | See R7 | Revision 50 envelope | No |
| E11 | E-10 (f20261205-3): each round a new payment situation | Case-by-case rulings; paths decided for themselves what "paid" means | RG-046 to RG-049 | One settle function with two outcomes; the table of cases generated from askers and states | No |
| E12 | E-11 (arb-b): "the list is complete" as a pass condition | A search-pattern list can always be extended; the ARB's specification | Ruling 044150Z | Inventory moved to arb-w step 1 by a closed rule | arb-w step 2 open |
| E13 | BQ-21 (f20261205-4 rounds 1 and 2): the landing guard reads source as text and each round finds another disguise | Same root cause as E-03, E-07, E-08 | Read BQ-21 | ARB-01: compiler enforcement (one `landing` module, clippy rule, closed tripwire); F2 (escaped literal "loc\x61tion") is a stated limit | Q9 and the hand-written flag stay stated limits |
| E14 | arb-h: N1 ruling premise false (a count of one row) and "every helper path() calls" with no end | The ARB's assumptions not read from handlers.rs:532 and `local_path` | Rulings 045000Z, 053500Z, 055500Z | Rule beats count; a branch owes a sample only if it can change the route (the path before "?" as a page); per-byte encoder arms owe none. QA PASS at 6c5a233 | Not merged |
| E15 | BQ-22 (order 22 round 9): `schema_rule`'s refusal could be deleted and every case stayed green | No rule row covered it | QA22R9-1 | Outside the rule list: a minor, once; boolean schemas stay refused (ARB-10, ARB-11) | Yes (owner question) |
| E16 | arb-w step 1 completeness | Work list, not a guard | Ruling 062000Z | Closed list of five forms in `forms.txt`; one more round only; no round 3 | Step 1 QA PASS |

## Agents and sessions (context, permissions, messages)

| # | Symptom | Known cause | How to confirm | What was done, and where written | Still open? |
|---|---|---|---|---|---|
| A1 | Executor stopped at its context limit (-08 about 05:05Z; -09 about 05:40Z by the architect's account, 04:39Z by the host clock) | The 150k ceiling; two records give different times | Night rows 05:05 and 04:39 | Next executor started under the ARB's standing ruling | Open: how the ceiling is enforced (handover arb.md item 5) |
| A2 | ARB session "at more than twice the 150k context ceiling" | Not enforced | Handover arb.md | A fresh ARB session starts from that file | Yes |
| A3 | "Both sessions' commits were refused" by the permission checks | CLAUDE.md "commit only when the owner asks" | Night row 2026-12-07 night | Nobody looks for another way; the owner then said "commit them" | No |
| A4 | Subagents hand back early ("waiting on its own work") | They start a background run and return | Takeover s.9 item 7 | Tell it to wait with one waiter; send back with the remaining steps | No |
| A5 | A report says "all passed" when it did not (26b); tests that cannot fail; a reviewer left a worktree on a detached HEAD | Trusting unchecked subagent reports | Takeover s.9 item 6 | Independent QA in its own scratch clone; ask for mutations | No |
| A6 | A builder ran `ls ~/.n8n/` | A folder agents must not look into | Process finding, register header | Recorded without an RG test | No |
| A7 | Executor -08 edited a handover file with unregistered python heredocs | Breach of OP rule 4 | Handover executor.md | Self-corrected and logged | No |
| A8 | Counts and facts written into rulings without reading the code (three assertions, one list row, three samples, the ptrace probe) | The ARB's own known defect | Handover arb.md KNOWN DEFECTS | Standing fix: rule by the rule, let the builder's evidence give the count, state where a promise ends | Yes |
| A9 | A builder stops because a fact in its order is false ("sign-up reads `?invite=`", "cargo reachable from the suite's environment") | Facts were not grepped before the order | Takeover s.9 item 5 | Builders stopped and reported | No |
| A10 | A builder's first-reading session canary: real triage refused "3 words copied" | Stop-word list too short | Note 13 | List lengthened from 163 to 3,014 words | No |
| A11 | Harness refused writing a `report.md`; a QA agent's scripts need a place | Permission check | Night row "2026-12-07 night" (ARB, N3) | QA scripts live in QA's scratch clone, registered in its `tmp/scripts/README.md` | No |
| A12 | Rule contradicted by example (`pii-check` five times) | Rules stated in prose | Takeover s.9 item 4 | Vectors file is the authority | No |

## The product (portal, hosting, payments)

| # | Symptom | Known cause | How to confirm | What was done, and where written | Still open? |
|---|---|---|---|---|---|
| P1 | No new sign-ups once seeded codes were used; the administrator could not issue a code | Missing feature | RG-041 | Fixed (order f20261205-1) | The `/signup?invite=<code>` pre-fill was never built (note f20261205-1) |
| P2 | The Log in button did nothing when the password was wrong | The page discarded the refusal | RG-042 | Fixed | No |
| P3 | Continue to payment and the test payment failed when the address was `127.0.0.1` instead of `localhost` | The host-bound cookie | RG-043; takeover s.9 item 9 | The product navigates by path | No |
| P4 | Signing in again with a payment open did not lead back to it | Missing landing | RG-044 | Fixed | No |
| P5 | Pressing Continue twice and paying both started two subscriptions; Continue led back to a cancelled payment; a payment taken then cancelled vanished; "You already have <plan>" shown wrongly | Each path decided for itself what a "paid" answer means | RG-046 to RG-049; E-10 | One settle function (see E11) | Unique index or "superseded" status rejected (the migration runner refuses DROP/RENAME) |
| P6 | After leaving mid-setup, signing in landed on the device guide | Wrong landing | RG-052; RG-053 to RG-056 | `landing` module, clippy-enforced; headings lose "Step n —" (RG-055, RG-056) | Twenty simultaneous `POST /activate` can still ask hosting twice (BQ-17 b): ARB-04 chose one live container row per customer, a follow-up order |
| P7 | The phone was told an address that never answered | Hosting started with a proxy address customers could not use (the unset pair 0.0.0.0 with localhost, and every other unworkable pair) | RG-051 | Hosting refuses a pair of settings that cannot work (ARB-05); whats-new item 2 | The phone test is not proven (note f20261205-5); portal still on 127.0.0.1:8000 |
| P8 | `/healthz` shows commit "unknown" | The image build passes no commit | Note f20261205-2 | `commit` key added (BQ-12); content-id in `/etc/md/content-id` | `/healthz` now gives the commit to anyone who reaches it (open question) |
| P9 | The JSON array `["on"]` is accepted by the maintenance route | serde reads a sequence in field order | QA10-R2-1 | Not closed | Yes (note 10) |
| P10 | A request line with a raw quote or `<` gets an empty 400 from a server below the application | Not stated | Note f20261205-2 | Minor, outside that order | Yes |
| P11 | Test customer still answers only on the computer; new ones on the network | The existing container cannot be re-bound without recreating it | whats-new item 1 | Stays on 127.0.0.1:20000 by the owner's answer | By design |
| P12 | Owner wants a `prod-` tag for users | R63 and R114 keep sign-up disabled until counsel's review; no TLS, default secrets, sign-up `open` in the dev file | BQ-11 | Raised to the owner | Yes |
| P13 | Portal TLS and the host name | Passkey RP ID must match the certificate name | Night row 2026-12-07 night | `test.minedefender.com`; DNS parked for the owner | Yes |
| P14 | Customer-facing text carries "R63, R114", "409 Conflict", "CSRF" | Below the plain-words bar | Notes f20261205-1 and -2; takeover s.7 item 2 | The 13 texts of `tmp/daily/20261206/whats-new.md` approved by the owner | Some existing refusal pages still use them |

## Patterns behind the symptoms

1. **A specification that does not say where its promise ends.** A reviewer can always find one more way across the line, so each round passes the last case and fails the next. Rows: G10, E1 to E16, T8, T9, R1, R7, S7. The remedy in every case: write the boundary, a closed list or a stated limit, in the first version.
2. **A test that waits for a time instead of an event.** Under load (20 to 360 on 40 cores) the time is too short or too long. Rows: R2, R10, T1 to T10, G12, D3, D5 (the loop test), E3. Remedy: wait for a marker; keep a deadline as a named constant (ruling 061000Z).
3. **A count, limit or fact written without measuring or reading the code.** Rows: G5, G8, G9, E3, A8, A9, S3, E14, D5 (3.3 GB from a note, not measured), M3 (block RG numbers).
4. **Shared state between branches or worktrees.** Rows: G3, G4, G9, M1 to M7, M2 (two reasons entries), R6 (a fresh worktree has no `.venv`).
5. **The environment was not set up or a resource ran out.** Rows: D1, D2, D4, D5, D6, K2, K3, K11, R6, R9, S2.
6. **A guard that reads text, or a rule that cannot tell intent.** Rows: E13, G6, G7, M1 (revert looks like a lowered floor), M4 (a downward renumber looks like a deleted row).
7. **Agent sessions that outrun their context or permissions.** Rows: A1 to A12, G1, D8.

## Goal relationship

The goal is a Tier 0 service that is fixed once and stays fixed; this index lets a new agent recognise a failure the project has already met, so that its cost is paid once. It records only what the files say, and where they say the cause is not established, it says that instead.
