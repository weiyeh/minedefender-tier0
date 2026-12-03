# Tier 0 feedback loop: build plan (levels, roles, gate artifacts, scoring)

Status: written by Claude (Fable) on 2026-12-03 on the owner's instruction of the same day.
Revision 1. It governs how the work orders of
`2026-12-02_tier0-loop-work-orders.md` (revision 29) are executed. Where this file and the
work orders disagree, this file wins; the design
(`2026-12-02_tier0-feedback-loop-design.md`, revision 30) is unchanged except for the
corrections in section 8.

## 1. The owner's instruction (2026-12-03)

- Opus or sonnet subagents may create a worktree branch and perform all git commands on
  that branch, short of merging to `main`.
- When the work passes at 9.8 out of 10 on every rubric item, the owner is told and the
  owner merges.
- All work is levelized before it starts: at any moment the work in hand is the widest set
  of orders whose dependencies are already built.
- Claude (Fable) is the one owner of shared names. They are documented here (section 5)
  and in `docs/naming-conventions.md`.
- The gate requires an artifact for every step. A fully completed artifact is the proof
  that the step was not skipped.

Still in force: approvals only at the requirements gate and the release gate; a question
the knowledge bases answer is decided by Fable and logged; anything outside them goes to
the owner (`kb/2026-12-03_215534_feedback-loop-build-gates-and-external-review.md`).

## 2. Roles

| Role | Model | Does | Does not |
|---|---|---|---|
| Architect | Fable (the root session) | Owns this plan, the design, the naming registry and the question register; writes each level's orders; answers design questions; reviews each level's package; scores | Code, debug, run builds, read logs |
| Executor | opus, one per level | Creates the order branches and worktrees; refreshes each order's FACTS with a scout before issuing it; spawns builders and QA; merges passed order branches into `integration`; runs the gate after every merge; cleans up worktrees; writes correction orders; delivers the level package | Merge to `main`; push; change the design, a name or a pass condition |
| Builder | sonnet, or opus where the order says | One order on one branch | Touch another order's files; add a shared name |
| Scout | haiku | Refresh an order's FACTS by symbol; mechanical checks; at most 30 lines | Edit anything |
| QA | sonnet or opus, never the builder of that order | Re-runs the gate itself on the order's final commit; checks every pass condition and every required artifact; scores | Fix what it finds |

Limits (routing policy section 5): at most 3 active and 5 in-flight agents across the whole
tree. With the root and the executor parked, three builders or QA agents run at once. The
executor reports every spawn to the root in its package.

## 3. Branches and workspaces

All of this is on ext4. `/mnt/opt` ignores `chmod` and four tests fail there.

| Thing | Name |
|---|---|
| Working copy | `/home/weiyeh/minedefender-tier0` |
| Integration branch | `integration` (holds the first commit; `main` stays unborn until the owner merges) |
| Order branch | `wo/<order>` from the tip of `integration`, for example `wo/01` |
| Correction branch | `wo/<order>-c<n>` |
| Order worktree | `/home/weiyeh/md-wo/<order>` |
| Level tag | `level-<n>-pass` on `integration`, set by the executor after the architect's ACCEPT |

Rules:

- No agent commits to, merges into, resets or deletes `main`. No agent pushes or adds a
  remote. No force operations on `integration`.
- An order branch is merged into `integration` by the executor only after QA's verdict is
  `PASS`, with `git merge --no-ff`. The gate then runs on the merge commit. If it fails the
  executor reverts that merge with `git revert -m 1` and issues a correction order.
- The original copy at `/opt/git/minedefender-tier0` is left in place. Plans, knowledge
  base and assessments written there after the copy are copied across by the executor at
  the start of each level, never the other way.

## 4. Levels

A level is the set of orders whose dependencies are all in earlier levels. The executor
works a **ready queue**, not fixed groups: an order is ready when every order it depends on
is merged into `integration` and no running order shares a file with it. Ready orders start
as slots free up, lowest level first, then the longest chain first.

| Level | Orders | Needs from the owner |
|---|---|---|
| 0 | 00; spikes S1 to S4 (section 7) | the first commit (the owner is making it) |
| 1 | 01, 02, 12 | G10 for 02; G7 for 12 |
| 2 | 03, 11, 13 | G10 for 03; G12 for 11; G9 for 13 |
| 3 | 10, 22, 03b, 13b | G10 for 10 and 22; G12 for 03b |
| 4 | 04a, 23, 17a | G10, G12 |
| 5 | 04b, 14 | G10; G11 (OQ-04) |
| 6 | 04c, 15a, 24 | |
| 7 | 05a, 15b | |
| 8 | 05b, 07, 16a | |
| 9 | 06, 08, 09, 16b | |
| 10 | 17b | |
| 11 | 25 | |
| 12 | 17c | |
| 13 | 17d | |
| 14 | 17e | |
| 15 | 18, 20 | G1 ruling |
| 16 | 19 | |
| 17 | 21 | G4; the release gate |

Changes from the groups of work orders section 2: 03b moves up to level 3 and 17a to level
4 (both depend only on 03 and 03b), and 06 runs with level 9. The widest levels hold four
orders against three slots; the fourth starts when a slot frees.

Files that several orders of one level edit are serialized by the executor in this order,
each rebased on the one before: `crates/md-acceptance/tests/steps/mod.rs`,
`ops/first-time-paths.txt`, `docker-compose.yml`, `CLAUDE.md`, `.gitignore`,
`tmp/scripts/README.md`.

Levels 0 to 16 need no approval between them. Level 17 is the release gate.

## 5. Shared names

The registry is `docs/naming-conventions.md`. It is authoritative. Its owner is the
architect, and only the architect changes it.

- A builder that needs a name not in the registry stops and asks the executor, who asks
  the architect. A name invented in an order branch is a QA failure.
- Every order's OP_RULES field names the registry. QA checks every new path, variable,
  script, branch, image, collection, state word and JSON field against it.
- The registry also holds what the review found used by several orders and owned by none:
  the hook folders and their file-name pattern, the lock and its nesting rule, the fixture
  repository, the fault switch.

Conventions (the registry gives the full tables):

| Kind | Rule |
|---|---|
| Loop scripts | Source `scripts/<name>.sh`, lower case, words joined by `-`; installed without the suffix |
| Test scripts | `scripts/tests/<name>.sh`, with `ops/regression/suites/<name>.yaml` of the same name |
| Environment variables | `MD_` then upper case with `_` |
| Branches | `integration`, `wo/<order>`, `wo/<order>-c<n>`; the running loop's own branches as the registry lists |
| Compose projects | `md-wo-<order>` for an order's stack; port offset is the order's number times 100 |
| Image tags | `MD_TAG=wo-<order>` for an order |
| Schemas | `ops/schemas/<kind>.schema.json`, one per file kind |
| Hook files | `<nn>-<name>` in `hooks/tick.d/`, `hooks/on-delete.d/`, `status.d/`; `nn` ranges are allotted per order in the registry |
| Verdict words | `PASS`, `FAIL`, `TIMEOUT` for jobs; `PARTIAL-PASS` only for a gate run limited with `--steps` |
| Step results | `PASS`, `FAIL`, `NOT_RUN`. `SKIPPED` is removed (section 6) |

## 6. The gate: an artifact for every step

Today `scripts/verify.sh` marks a step `SKIPPED` when its tool is missing and still writes
`PASS`. From WO-01 on:

1. Every step writes one artifact file, `tmp/verify/<run>/steps/<nn>-<step>.json`, when it
   ends. Fields: `step`, `status`, `exit_code`, `command`, `commit`, `tree_clean`, `start`,
   `end`, `seconds`, `log`, `log_sha256`, and `evidence`.
2. `evidence` is what makes the artifact complete. Each step has a required minimum:

| Step | Required evidence | Fails when |
|---|---|---|
| `build` | names of the binaries built, with SHA-256 | a workspace binary is missing |
| `clippy` | tool version, number of targets checked | zero targets |
| `test` | every test by name and result; count per crate | zero tests in a crate that had tests on the base commit; fewer tests than the base commit without a recorded reason |
| `site-test` | every site test by name and result | zero tests; `node` missing |
| `compose-config` | SHA-256 of the rendered configuration | empty output |
| `contract` (from WO-23) | each contract file checked, with the transcript it was checked against | a contract with no transcript |

3. A missing tool is `FAIL`, never a skip. `SKIPPED` is removed from the script.
4. The verdict is computed only from the artifacts, by one function at the end: it reads
   the list of required steps from `ops/gate/required-steps.txt`, and writes `PASS` only
   when every required step has an artifact that parses, matches its schema
   (`ops/schemas/gate-step.schema.json`), carries this run's commit, has status `PASS` and
   meets its evidence minimum. Anything else is `FAIL` with `missing_artifacts` or
   `incomplete_artifacts` listed. `tmp/verify/latest.json` points at the run folder.
5. The same rule holds for every loop command that reports a result: it is passed only by
   a complete artifact, and absence is failure. This replaces "with no transcript it
   passes and says so" (design section 35) and the canary fallback (design 8.1): a canary
   the model declines is `FAIL`.
6. Until WO-01 is merged, QA applies the rule by hand: a verdict with a step that is not
   `PASS` is not a pass.

### Artifacts of an order

An order is done only when all of these exist, complete, under
`tmp/orders/<order>/` in its worktree; the executor copies the folder into `integration`'s
`tmp/orders/` (untracked) and lists it in the level package.

| Artifact | Written by | Complete when |
|---|---|---|
| `order.md` | architect, facts refreshed by the executor | all thirteen fields of the order contract are filled |
| `facts.md` | scout | every FACT restated by symbol with the commit it was checked on |
| `red.json` | builder | for an order that adds behaviour: the new scenario or test named, failing, on the commit before the code |
| `gate/` | builder | the gate's run folder for the order's final commit, verdict `PASS`, tree clean |
| `pass.md` | builder | one row per pass condition: the command run, the evidence path, the result |
| `names.md` | builder | every name the order added, each with its registry row |
| `report.md` | builder | at most 120 lines, ending with the accounting record |
| `qa/gate/` | QA | QA's own gate run on the same commit, verdict `PASS` |
| `qa/verdict.json` | QA | one row per pass condition and per artifact above, each `PASS` or `FAIL` with evidence; the scores of section 9 |

A missing or incomplete artifact is a failed order, whatever the code does.

## 7. Level 0 spikes

Four short investigations whose answers later orders rely on. Each writes
`tmp/spikes/<id>/result.md` and a verdict file. They change no product file.

| Id | Question | Used by |
|---|---|---|
| S1 | Does a `claude` session started with the limits of design 8.1 fail a strict canary (read outside its directory, run a command, reach the network)? | 13 |
| S2 | Does one real image build with `--network none` once bases and vendored crates exist? | 03b, 17a |
| S3 | Does the gate pass with no network? | 11 |
| S4 | How many of the portal's customer-facing strings does a test or scenario quote word for word? (There is no commit history to count past wording changes from.) | 11 (add-only test rule) |

A spike that answers "no" goes to the architect before the order that depends on it is
issued.

## 8. Corrections to the orders and the design

| # | Where | Correction | From |
|---|---|---|---|
| K1 | Work orders section 1, "Branch and workspace"; header | Branches come from `integration`; an opus executor merges order branches into `integration`; the owner merges `integration` to `main` | owner, 2026-12-03 |
| K2 | WO-00 | The copy goes to `/home/weiyeh/minedefender-tier0`; the first commit is made on `integration`; `.gitignore` gains `node_modules/`, `config/`, `graphify-out/`; the two stray `config/` folders made by the unrelated `codex` program are not copied | G2; review F01 |
| K3 | WO-01 | Section 6 of this plan is added to its SPEC and PASS | owner; review F10 |
| K4 | WO-03 | A value computed during the build cannot be an image label. The content id is written to `/etc/md/content-id` inside each image and read by `scripts/content-id.sh <image>` | review F03 |
| K5 | Every order | FACTS cite a symbol or a quoted line, not a line number. A changed line number is not a stop; a missing symbol is | review F04 |
| K6 | Orders with more than about ten pass conditions (11, 13, 13b, 04a and others) | The architect splits them into sub-orders when issuing the level, each with its own budget | review F14 |
| K7 | Design 8.1, 35 | Absence is failure (section 6, item 5) | review F02, F12, F28 |
| K8 | Every suite under `scripts/tests/` | One case feeds text that asks for an action and shows nothing happened | review F22 |
| K9 | WO-23 | No contract viewer | G14 deferred |
| K10 | WO-13, WO-14 | Triage does not send customers' feedback text to a remote model. Pending the owner's answer to OQ-04, these two orders are issued with the session kind `triage` routed to a local model or held | architectural Principle 1; owner's principles 5 and 6 |

Proposed, not yet decided by the owner (raised 2026-12-04, BQ-10):

| # | Where | Correction | From |
|---|---|---|---|
| K11 | WO-15b, WO-17d, WO-17b | Batch and release approval records are signed with a hardware key that verifies the person on the key itself (the owner named the YubiKey Bio series). `approval-check` and the release step refuse a record without a valid signature; the production host checks the release approval's signature itself. Two keys are enrolled, one kept as a spare | owner; review F21 |

## 9. Scoring

Two scores, both with the deductions of the rubric (blocker 3.0, major 1.0, minor 0.2),
never averaged, pass at 9.8 on every item.

**Order score**, by QA, for every order:

| Item | A 10 means |
|---|---|
| B1 Artifacts | Every artifact of section 6 exists and is complete |
| B2 Pass conditions | Every pass condition is shown by evidence QA reproduced |
| B3 Tests first, never weakened | `red.json` is real; no test, scenario or assertion was removed, loosened or skipped |
| B4 Names | Every name is in the registry and spelled as there |
| B5 Scope | Only the order's files changed; nothing outside its task |
| B6 Security and data | The order's invariants hold; no secret in a commit or log; feedback text never causes an action |
| B7 Contracts | Contracts changed only as the order names; exit codes and schemas as designed |
| B8 Customer words | Text a customer sees passes the plain-words rules |

**Level score**, by the architect from the executor's package, on the criteria C1 to C13 of
`2026-12-02_tier0-loop-rubric.md` that the level's orders touch, from built evidence. A
criterion the level does not touch is marked "not yet built", not scored.

The owner is told when a level passes: the level, the average, the result. The owner is
asked to merge when all thirteen criteria pass on built evidence after level 16. `integration`
at any `level-<n>-pass` tag is safe to merge earlier if the owner wishes.

## 10. The question register

`docs/build-questions.md`. One row per question raised during the build: who asked, the
question, the answer, the knowledge-base source, the date. A question with no source in
`kb/` or `/opt/git/minedefender/kb/` is marked "owner" and raised directly; work that does
not depend on it continues.

## 11. Decisions already taken from the knowledge base

| Decision | Answer | Source |
|---|---|---|
| G2 working copy | `/home/weiyeh/minedefender-tier0` | `CLAUDE.md`: keep the working copy on ext4 |
| G5 bind address | loopback | `CLAUDE.md`: never expose a service on a public address |
| G6 loop home | a new folder, as design 5.1 | `CLAUDE.md`: temporary and state files stay out of `/tmp` |
| G8 notices | desktop notice with no feedback text | feedback text is untrusted and may hold customer data |
| G13 staging | build the staging machine | design 11 |
| G14 contract viewer | deferred | review |

Open with the owner. Three of them are the requirements approval: without them only WO-01
and WO-12 can be built.

| Decision | What it is | Orders that wait for it |
|---|---|---|
| G10 | One ruling in the decisions log that allows the contract changes the loop needs (portal, hosting, ops and loop contracts). `CLAUDE.md` requires a recorded ruling for any contract change | 02, 03, 04a to 04c, 05a, 05b, 06, 10, 22, 23 |
| G12 | Changes to how images are built and the stack is run, installing `age`, and amendments to `CLAUDE.md` | 03b, 07, 08, 09, 11, 23 |
| G9 | Unattended AI sessions, triage only for the first week | 13 |
| G7 | Turning on lingering for the user session, once, by the owner | 12 runs without it; the loop then stops at logout |
| G11 | Feedback text to an AI provider (OQ-04) | 13 (triage), 14 |
| G1 | Ruling on upgrading existing customer containers | 20 |
| G3, G4 | A remote; the production host | 21 |
