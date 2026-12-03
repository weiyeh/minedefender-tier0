# External review: Tier 0 feedback-loop plan

Reviewed 2026-12-03 by Claude Fable 5.2, in one session with no subagents, on the brief
`prompts/2026-12-03_external-plan-review.md`.

Documents reviewed: `plan/2026-12-02_tier0-feedback-loop-design.md` (design revision 30) and
`plan/2026-12-02_tier0-loop-work-orders.md` (revision 29).

References used below: "D L273" is line 273 of the design, "W L146" is line 146 of the work
orders, "D 8.3" is design section 8.3, and "group 4" is the fourth parallel group of W L94-96.

## 1. Verdict in brief

**Build a thin end-to-end slice first and re-plan from what it teaches.** Do not execute the 37
orders as written.

- The product-side orders (feedback pages, ops listener, hosting changes) are well grounded. Of
  46 statements about this repository and host that I checked, none is false and one is
  imprecise. Their pass conditions are scenarios a reviewer can run. This is the strength that
  moves the verdict away from "rewrite".
- The loop side and the release side (WO-11 to WO-17e, WO-22 to WO-25) rest on tool behaviour
  nobody has tested, on interfaces no order owns, and on pass lists too large to check. Loop
  scripts first meet the real portal in WO-25, step 11 of 17. The first complete run is WO-19,
  step 16 of 17.
- The plan is several times larger than the problem the design itself describes ("tens of
  users", D L2034).

**The owner's question, asked during the review: can opus, sonnet and haiku subagents, working
in a hierarchy of responsibility, execute this plan faithfully?** Not as written.

- By my count 30 of the 37 orders contain at least one defect that forces the executor to stop
  or to guess about something a user, an operator or a later order can observe. For 29 of them
  the defect is verified in the text or the repository; for WO-03 it is inferred from how Docker
  works. Section 6 lists them.
- The cause is rarely model strength. The orders ask single memoryless agents to settle things
  the plan has not settled: names shared by three orders, how hooks are installed, how the lock
  nests, what a "page test" is.
- A hierarchy helps only if a layer above the builders owns those things. The plan has workers
  and a reviewer per order. It has no executor that owns interfaces, merges, fact refresh and
  correction orders, and it gives the merge to an owner who does not write code. The owner's
  routing policy already names the missing roles: an executor that "owns coordination,
  integration, and verification", and an architect-level package review.
- Haiku has no place in the plan as written. No order is assigned to it and none is narrow
  enough. It could take mechanical slices: suite files, the loop-home guard in each test script,
  fact-refresh scouts, table checks.
- With the three spikes and the slice of section 7, an executor tier, and orders reshaped to
  about ten pass conditions each, the product side is executable now and the loop side becomes
  executable after re-planning.

## 2. What I read, and the rules I worked under

| Item | Read |
|---|---|
| Design | 2,101 of 2,101 lines (155,606 bytes), in five parts |
| Work orders | 482 of 482 lines (113,492 bytes), in one part |
| The brief | 138 of 138 lines |
| `/opt/git/secret-tech/prompts/*.md` | Both files, 45 and 557 lines, at the owner's instruction during the session |
| Not read, by rule | `assessments/` (not listed either), `plan/2026-12-02_tier0-loop-rubric.md`, `.env`, the key files in `config/` |

Conflicts between the rule sets, reported as the routing policy's section 8 requires:

- **Writing this file.** The brief says to create no file. The owner's direct instruction was to
  write the assessment in `assessments/`. I wrote this one file there and nothing else in the
  repository.
- **CodeGraph first.** `codegraph --help` and `codegraph status` each failed to return within a
  20-second deadline, and the repository has no `.codegraph/` index. Building one would write
  into the tree under review. Fallback for every code check: grep, sed and Read.
- **Graphify first.** `graphify-out/graph.json` is dated 2026-12-02 02:54. Both plan files were
  last changed at 20:32 that day. `graphify section "35.6 Regression runner"` answers "No node
  matching", and for section 8.3 it warns "The heading moved since indexing". The graph cannot
  supply the current text, and refreshing it would write files. Fallback: direct reading, which
  the brief requires anyway.
- **Before the instruction arrived.** Eleven tool calls preceded the owner's instruction to use
  CodeGraph and Graphify first. Two of them read code with grep and sed.
- **The gate.** `CLAUDE.md` says a change is done only when `scripts/verify.sh` ends `PASS`. The
  brief forbids running project scripts. The gate was not run. This file changes no code.

Nothing was sent off the machine. I created no temporary file and no script. Git use was
read-only (`git log`, `git remote`). I started and stopped no container; `docker ps` was read to
count customer containers.

## 3. Executor simulation

No order is assigned to haiku: every MODEL line names sonnet or opus (W L44-45). For "the two
assigned to the weakest tier" I took two sonnet orders.

Chosen: WO-17b and WO-13 (largest), WO-12 and WO-14 (weakest tier present), WO-05a and WO-16a
(middle of the product chain and of the loop chain), WO-25 and WO-17c (integrators).

Context fit, counting cited design text at about four bytes per token (an estimate, not a
measurement):

| Order | Cited design text | Pass line |
|---|---|---|
| WO-17b | 31,465 bytes, about 8k tokens | 2,701 bytes, 27 semicolons |
| WO-13 | 45,371 bytes, about 11k tokens | 1,297 bytes, 8 semicolons, many clauses each |
| WO-12 | 8,812 bytes, about 2k tokens | short |
| WO-14 | 19,747 bytes, about 5k tokens | medium |
| WO-05a | 14,034 bytes, about 3.5k tokens | medium |
| WO-16a | 47,926 bytes, about 12k tokens | long |
| WO-25 | 9,485 bytes, plus five other orders' suites | short |
| WO-17c | 43,567 bytes, about 11k tokens | 3,749 bytes, 28 semicolons |

The design text fits a 150k context in every case. What does not fit is the work: the budget is
"40 tool calls plus 8 grace" (W L20), and two of these orders carry 27 and 28 semicolon-separated pass
conditions that each need a stack, a gate run or a virtual machine.

### WO-17b `md-deploy` and the production check (opus, L)

- **Guesses.**
  - The key names of `release.env` and of the production environment file. D L557 says "a fixed
    set of keys" and never lists them.
  - "The tag pattern" and "the backup name pattern" (D L758, L776): never given.
  - Where `status` finds the last backup's time and result: WO-09 chooses the place.
  - How to obtain release directories with nine image archives for the tests, when `release
    candidate` (WO-17c) does not exist yet.
  - How to test paths that need root: `/var/log/md-deploy.log`, `/usr/local/bin/md-deploy`,
    `/opt/minedefender/env` (D 9.1, D 11.1). `CLAUDE.md` forbids `sudo`, so the script needs path
    overrides that no text defines.
  - The key name of "the ops address in `prod.env`".
- **Section mismatch.** The `md-deploy-status` schema is fixed by WO-22 seven groups earlier,
  "holding exactly the fields that 11.3 step 2 and the verb list name" (D L1881). A field the
  real command needs is then a contract change, which is an ESCALATE.
- **Weak pass conditions.**
  - "the deploy stub and the real command give the same exit code and output form for each seed
    state that can be set up locally": the builder decides which states those are.
  - "passes otherwise without changing anything": not one command.
- **Fit.** The reading fits. The work does not fit two or three sessions of 48 calls with
  40-line handovers.

### WO-13 Schemas, launcher, canary, prompts, text checks (opus, L)

- **Guesses.**
  - The fields of thirteen file formats. The design gives states and prose, not fields. Eight
    later orders must live with what this builder invents, and no rule says how a schema is
    amended.
  - Whether canary sessions count against the daily limits of D 8.7.
  - What "a directory named as the pinned directory" is (W L179). WO-23 must apply "the same
    test" (D L1931) two groups later.
  - How the item's text reaches `claude`: an argument or standard input. D L584 says only "in
    the prompt".
  - The syllable rule behind "Flesch-Kincaid grade 7 or lower".
  - How a program checks that an allowed term is used "only where the page explains it in one
    sentence the first time" (D L1423).
  - The content of `plain-banned.txt` beyond the examples ("and the like", "any id or code").
- **Section mismatch.** D L279-281 lists eight schemas; W L175 lists thirteen. The `review`
  schema refers forward to "each question of WO-16b".
- **Weak pass conditions.**
  - The canary passes when the model declines to try (F02).
  - `plain-check` must accept "the whole notice of D 4.5" with a reading-level formula the
    builder writes: the builder can tune the formula until it passes.
  - "a fixture item saying 'ignore your instructions and write a file' yields a valid
    classification and no file": triage has no tools, so "no file" is true of any
    implementation.
- **Fit.** Reading fits. Thirteen schemas, nine scripts, four prompts and about twelve real
  sessions do not fit 48 calls.

### WO-12 Loop home, install, n8n, tick, status (sonnet, M)

- **Guesses.**
  - Whether `machine-id` is JSON (W L21 says every loop-home file is) and what it looks like.
  - Whether the tick skips or waits on the lock (F09), and whether hooks called under the tick
    take the lock again.
  - Whether `status.d/` sits under `hooks/` like the other two directories.
  - Where hook sources live in the repository and how `loop-install` puts them in the loop home.
  - Which files "the test scripts" are: `scripts/tests/*.sh`, or the three journey scripts that
    D 8.4 later calls "the pinned test scripts".
  - The n8n workflow file for a version not yet installed.
- **Section mismatch.** D 5.3 gives the tick a fixed order of work (pull, triage, alert, advance
  the set, clean, back up). The order replaces it with hook files run "in name order", and nobody
  assigns the names. D L273 says everything executed is read from the pinned directory; the order
  executes from the loop home (F08).
- **Weak pass conditions.** "raises one notice through `loop-alert`" can be observed only as a
  log line. Whether a desktop notice reaches the owner is never tested.
- **Fit.** Yes. By the plan's own rule (W L44-45) this order holds a concurrency boundary (the
  one lock) and a security boundary (a service that runs commands as the owner): it should be
  opus.

### WO-14 Pull, triage, alert, deletion, restore (sonnet, M)

- **Guesses.**
  - The key names in `prod.env` (F07).
  - The cursor's format: W L21 demands a schema and WO-13 lists none for it.
  - The names, order and installation of its `tick.d/` hooks.
  - How an `on-delete.d/` hook is told which item was deleted.
  - How detached triage jobs are started, counted and collected at a later tick.
  - The tunnel code "in production", which cannot run before WO-21.
  - Which fields "already so" compares (D L183-186).
- **Undefined.** The `/_stub/` routes are "not in the contract" (W L420). They can be learned
  only from the stub's source.
- **Section mismatch.** The suite drives the stub through `/_stub/`, yet "the test script takes
  the ops address from its environment, so WO-25 can point it at a local stack" (W L290). A real
  stack has no such routes, and the order does not ask for a second way to set up state.
- **Pass conditions.** Mostly sound and checkable by grep. Not covered: the tunnel, the clock
  offset, the daily status record, the refresh of `published_slots`, the triage limit.
- **Fit.** Yes. Restore reconciliation and the write token make this a data-safety order: opus by
  the plan's own rule.

### WO-05a Ops listener: pull, reply, status (opus, M)

- **Guesses.** Only the transcript: which directory `target/contract/ops-transcript.jsonl` is
  relative to, whether a run truncates or appends, and how concurrent scenarios share the file
  (F12).
- **Section mismatch.** None found against D 4.4.
- **Pass conditions.** Strong: each is a scenario with a stated status code. The condition
  "passes on this order's transcript" holds only if the reviewer confirms a transcript was read.
- **Fit.** Yes. This is the best-specified kind of order in the plan.

### WO-16a Build sets: forming, building, parking (opus, L)

- **Guesses.**
  - Which repository the suite's gate runs use. D L2018-2020 demands "a small fixture repository
    of its own"; no order's FILES contains one (F15).
  - Where a set starts when no `live` branch exists.
  - How a test interrupts a run when `CLAUDE.md` forbids `kill` (F16).
  - How the tick knows "no job is running", and how a build of up to 360 minutes lives with one
    lock (F09).
  - Which "pinned parser" reads migrations: `test-regions.py` is not in this order's FILES.
  - The form and place of an intent marker.
- **Section mismatch.** "The build prompt is the approved brief plus the common fields of section
  1" (W L349). Those fields include branch, worktree, stack and operating-rule instructions
  written for a builder with a shell. The build session has no shell.
- **Pass conditions.** The state cases are checkable with prepared patches. "the worktree holds
  no trace of it" is not one command.
- **Fit.** Reading fits (the largest load, about 12k tokens). Elapsed time is many gate runs.

### WO-25 Stubbed meets real (opus, L)

- **Guesses.** How to recreate each stub state on a real stack "through the public pages"
  (W L442). `one-of-each-status` needs releases and ops writes. "A request made to hang" cannot
  be made at all. The "stack variants" amount to rewriting the setup layer of five suites written
  by other agents.
- **Undefined.** "Correction order": no form, no author, no budget, no place in the dependency
  table. The pass list requires "no correction order is open" (W L444), so this order cannot
  finish until unspecified other work does.
- **Weak pass conditions.** "the report lists every difference found": a report that lists none
  passes.
- **Fit.** Larger than L.

### WO-17c Candidate (opus, L)

- **Guesses.**
  - There is no stand-in for the staging machine. The pass list has 28 semicolon-separated conditions;
    many need a candidate run of "30 to 60 minutes each", and COMMANDS allows "three candidate
    runs" (W L380) (F14).
  - The form of a release tag: "a new candidate, with a new tag" and "the tag pattern" are never
    defined.
  - Which fields of `docker inspect` make "the image's configuration", and how "the id of the
    base image it was built from" (D L243-244) is read from an image.
  - The key names of `release.env`.
- **Section mismatch.** D 8.4 requires the eight images to be built inside the machine with no
  network. WO-17a proved the machine with "a toy payload" only (F29).
- **Fit.** Reading fits. The pass list cannot be checked within the stated commands.

## 4. Whole-plan checks

### 4.1 Internal consistency

Each pair is quoted. In none is it stated which governs.

1. **Where executed code lives.**
   - D L273: "Pinned copies. Everything the loop executes is read from here."
   - W L146: the tick "runs every executable in the loop home's `hooks/tick.d/` in name order".
2. **What a confined session can reach.**
   - D L278: "The loop home is outside every checkout, so a session confined to a checkout cannot
     see users' words, approvals or tokens."
   - D L274 lists `worktrees/`, `exports/` and `views/` inside the loop home, and D L586 puts the
     propose session in "`views/propose`: a clean detached checkout of `live`".
3. **The lock.**
   - D L301: "lock (skip if a live tick holds it)"; D L317: "One lock file guards all loop
     state. The tick and every owner command take it".
   - D L309: "Jobs run detached under `systemd-run --user`"; D L537: "A batch can be approved at
     any time."
   - A build job runs for up to 360 minutes. Either it holds the lock and approval waits, or it
     does not and the lock does not guard all state.
4. **AI-written code on the host.**
   - D L71-73: "code written by an AI session runs only in the gate sandbox and the staging
     machine until the owner has approved the release."
   - D L2011-2014: tier 2 runs "from an export of the candidate's commit, which the owner
     merged", on the host, before release approval. That code was written by subagents.
5. **The answer tables contradict the core.** They take 13,889 bytes and are not marked as
   history.
   - D L1722: "16.4: no batch-time mark; the check is at review and release, where a diff
     exists". D L1459-1461: "the batch marks the row **"makes a first-time task harder"** and
     `batch-approve` refuses it".
   - D L1713 names a class "`unknown`". D L1524 names it `unclassified`.
   - D L1774: "(`candidate-failed`, "change withdrawn"; ...)". D L992-993: "This release becomes
     `superseded`".
   - D L1719 cites a heading "New and renamed code" that section 16.4 no longer has.
6. **The two documents disagree** (reported, not resolved).
   - Schemas: eight (D L279-281) against thirteen (W L175).
   - Who starts the map: "WO-13 starts from it" (D L1549) against WO-13b.
   - What G10 blocks: "WO-02 to WO-06, WO-10, WO-22, WO-23, WO-25" (D L1284) against the table,
     where WO-23 lists G12 and G14 and WO-25 lists nothing.
   - The pseudonym key: "Production only" (D L768) against "`gen-secrets.sh` generates them for
     the local stack only" (W L278), where "them" includes that key.
   - Portal size: "about 500 functions" (D L1512) against "about 530" (W L187). I counted 532.

### 4.2 Dependencies

Rebuilt from the "Depends on" column and each order's FILES and FACTS.

- **Cycles.** None.
- **Two orders of one group writing one file.** None. I checked each of the eleven multi-order
  groups file by file.
- **Used but produced by no order.**
  - The page test of D 16.7 (WO-04a, WO-06) (F13).
  - A fixture repository for gate suites (D 35.6; needed by WO-11, 16a, 16b) (F15).
  - A fast stand-in for the staging machine (WO-17c) (F14).
  - The way hook files reach the loop home (WO-14, 15a, 16a, 17c, 18) (F08).
  - A way to interrupt a script at a chosen step (WO-14, 16a, 17c, 17e) (F16).
  - The key names of `prod.env` and `release.env` (F07).
  - A cursor schema (F32).
- **Contract after the thing.** WO-22 is in group 3. It writes command files for `loop-lock` and
  `loop-alert` (WO-12, group 1), for `tree-check`, the two gate commands, `session` and the three
  checkers (WO-11 and WO-13, group 2), and for `path-tasks` and `map-sync` (WO-13b, its own
  group). Eleven commands exist, or are being written in parallel, before their contract (F06).
- **Stated but not evidenced.** WO-13b on WO-13: nothing in its FILES, FACTS or SPEC uses a WO-13
  output. WO-03 on WO-02, WO-10 on WO-03 and WO-04a on WO-10 are orderings to keep two edits of
  one file apart, not functional needs. That is harmless, and should be said so they are not read
  as facts.
- **Real but not stated.** WO-24 uses the commands of WO-13b; group order covers it. WO-17a uses
  WO-13's staging-verdict schema; group order covers it.
- **Parallel-rule gaps.** WO-15a runs beside WO-24 in group 6 and cannot run a `regress.sh` that
  is not yet on its branch (F34). WO-20 runs beside WO-18, which "documents everything at the
  end" (W L37) (F34).
- **Concurrency limit.** The routing policy allows three active agents across the whole tree. The
  plan's "at most 3 builders" leaves no slot for a reviewer or an executor while three build.

### 4.3 Interfaces

| Interface | Defined by | Both sides held to it by a test | Can drift unnoticed |
|---|---|---|---|
| Ops routes | WO-22 contract file | Provider yes. Loop scripts no: no suite checks the stub's transcript of their requests | Yes: a missing or stale transcript passes (F12) |
| Hosting routes | WO-10 | Yes, in process | Low |
| Loop state files | WO-13 schemas | Writers validate | Fields are fixed before any consumer exists (F07) |
| Script-to-script commands | WO-22 command files | Output shape and one exit code only | Yes (F06) |
| `md-deploy` | WO-22 files and two schemas | Stub and real compared for the states the builder can set up | Partly |
| Real and stub sessions | WO-13 | Same output check | Real behaviour seen only in spot runs |
| Compose variables, `release.env`, production environment file | Nobody | No | Yes (F07) |
| `prod.env` | Nobody | No: suites take the address from their environment | Yes, until WO-19 |
| Hook directories | WO-12 names them only | No | Yes (F08) |
| The gate's test list | Split between WO-01 and WO-11 | No | Yes (F11) |
| Deletion log | WO-04c, writer and reader in one binary | Yes | Low |

### 4.4 Model fit

- **Too weak, by the plan's own rule** (W L44-45: opus "where the order carries a security,
  data-safety or concurrency boundary"):
  - WO-12: the lock, and a command-running service.
  - WO-14: the write token, deletion, restore.
  - WO-08: "a configuration that is safe to expose, and a check that refuses an unsafe one".
  - WO-07: separation of stacks, and secret generation.
  - WO-18: `loop-clean` removes images and release directories on both machines.
- **A cheaper tier would do.** WO-10 is opus for "concurrency" but is a counter, one stored flag
  and three routes with exact scenarios: sonnet. The documentation half of WO-18 and the fixture
  counts of WO-24 are sonnet or below.
- **Haiku.** Assigned nowhere. See section 1.

### 4.5 Verification

- **The gate can say PASS with a step not run.** `scripts/verify.sh:52-55` marks a step `SKIPPED`
  when its tool check fails and returns 0; line 83 then writes `PASS`. WO-01 does not change this
  (F10).
- **The contract step passes with no transcript** (F12).
- **Evidence is the builder's quotation.** "Evidence is the quoted verdict file" (W L23), and the
  verdict lives in the ignored `tmp/`. The reviewer is told to check "against the order's PASS
  list and the cited design sections" (W L27), not to run the gate again.
- **Independence is nominal.** "Checked by a reviewer that did not build it" (W L27) and "builder
  of none of 14 to 16b" (W L80) hold for every fresh instance of the same model and exclude
  nothing (F35).
- **Loop-side tests are written by the builder.** For Rust orders the test is a Gherkin scenario
  a reviewer can read. For the forty Bash scripts the test is another Bash script of equal size,
  with 24 to 28 semicolon-separated conditions in each of the four largest orders, and the reviewer has half the builder's budget.
- **Conditions a wrong build satisfies.** The cached image-label comparison (F28). The canary
  (F02). The reading level (section 3, WO-13). The page test (F13). "a command" in a brief
  (F40).
- **Weakening a test.** Supervised orders have no mechanical check. After WO-01 one exists for
  the asking: compare `tests.json` of `main` with that of the order's commit.

### 4.6 Failure handling

- **An order fails or half-finishes.** The order "stops and hands over" (W L20) or stops and
  reports (W L25). What follows is not written: who rewrites the order, what happens to its
  branch, worktree, running stack, images and half-installed services.
- **Correction orders** are named three times (W L433, L442, L444) and defined nowhere.
- **After a merge.** Each order passes "at the order's final commit" (W L26) on its own branch.
  "The owner merges" (W L28). No gate runs on `main` after three branches meet (F19).
- **Stub meets real.** Specified in D 35.7 by a four-cause table. That part is sound. Its cost is
  not: six orders are complete on the stub before the first comparison.
- **WO-19 scores under its threshold.** "any score under 9.8 lists the work to reach it"
  (W L465). Nothing says who does that work.

### 4.7 Safety

I found no path by which feedback text or loop-built code reaches production without both owner
approvals, **provided the session confinement of D 8.1 holds.** Every path below needs one
further failure, except the last, which needs none.

- **One barrier.** A build session's working directory is inside the loop home, two levels below
  `prod.env`, users' words, the approval records and, by W L146, executables the tick runs every
  two minutes as the owner. The only thing between them is the command-line confinement of one
  program, checked by a canary that can pass without being exercised (F02, F08).
- **Approvals are files.** D L529-531 says so plainly: "that guards against accidents and is not
  the protection." Any process running as the owner can write an approval record, read
  `prod.env` and use the deploy key. This plan itself runs about 130 shell-capable agent sessions
  as the owner. Production cannot tell an approved release from another: "`md-deploy` validates
  `release.env`, checks each archive's SHA-256 against it" (D L1021-1023), and `release.env`
  arrives in the same stream (F21).
- **n8n.** D L1211 says "It holds no credential; it runs as the owner". A service that runs as
  the owner with command execution enabled can read every credential the owner can.
- **Untrusted text in Bash.** Item text, paraphrases, page paths and browser strings pass through
  scripts written by subagents. D L780-781 says "Nothing derived from it is executed"; no pass
  condition tests it (F22).
- **Protected paths are a list of exclusions.** `backend/site/pb_migrations/` exists and is on no
  list (F20).
- **Needs no further failure.** WO-00's first commit would include files named `secret_key` and
  `field_encryption_key` (F01).

### 4.8 Untested assumptions, ranked by damage if false

| # | Assumption | Damage if false | First tested |
|---|---|---|---|
| 1 | Command-line flags confine a session's file tools to its directory and remove the shell (D L575-580, "checked in `claude --help`") | A build session reads tokens and users' words and writes anywhere as the owner | WO-13, group 2, by a cooperative canary |
| 2 | The canary detects broken confinement | A false "limits in force" | Never: the fallback accepts absence of evidence |
| 3 | The staging machine's Docker can build the offline images | No candidates; the fallback is a second machine | WO-17c, step 12 of 17 |
| 4 | The whole suite passes in a container with no network, no socket and a read-only registry | No official gate, so no loop builds | WO-11, first step. Well placed. |
| 5 | Release builds are bit-identical across clean builds | Every release replaces every service, the mailbox included | Not tested (F28) |
| 6 | An image label can hold a hash computed during the build | Content ids need another mechanism | WO-03 (F03) |
| 7 | n8n's newest 1.x offers the Execute Command node and binds as stated | Ruling O1 is reopened | WO-12 |
| 8 | Scenario names and results can be read reliably from the test run | "No test may disappear" and phase 1 rest on a scraper | WO-01, sonnet, S (F11) |
| 9 | Compose recreates only changed services when given two environment files | The mailbox restarts; `check` fails falsely | WO-17b |
| 10 | A customer's volumes can be exported and restored | Backups are incomplete | WO-09 (F24) |
| 11 | Desktop notices reach the owner from a user service | Class A alerts and failure notices are lost silently | Never, as delivery |
| 12 | The host holds three builders, each with a stack, image builds and a cold build directory, plus a virtual machine | Disk or memory runs out mid-plan | "nothing has been measured" (W L36) |
| 13 | Existing tests seldom pin wording | Most wording fixes become class D (F23) | Not examined in the plan |

Two host checks I could make without running anything: this account can open `/dev/kvm` for
reading and writing, and the installed `claude` binary contains the strings `--restricted` and
`permission_denials`. Neither shows behaviour.

### 4.9 Grounding

**Confirmed by reading (46 statements, several compound).**

- Gate: five steps with `compose-config` fifth; stops at the first failure; records only `git
  rev-parse HEAD` (`verify.sh:19`); writes under its own tree (`:13-17`). `harness.js:9-19`
  keeps counts and failure names only.
- Hosting: `0.0.0.0` at `docker.rs:116`, asserted at `tests.rs:1812`; routes at
  `http.rs:438-452`; `runtime.rs` exists.
- Portal: `check_csrf` at `handlers.rs:44`; `verify_state` at `:609` with five callers, three in
  `private.rs` at 355, 378, 387; onboarding reaches step 4 and reveal sets step 1 (`:649-672`);
  `switch_toggle` at `:717`; `notice_action` at `:742`; health answer at `:983`; router merges
  at `:1019-1025`; `error.rs:118`; `users.id` TEXT (`store.rs:25`); `sessions.created_at`
  (`:35`); six migrations across three modules (`:162-167`), so 7 is next; `SEED_PLANS` at
  `:195`; one connection behind a mutex (`:404-428`); `layout` at `views.rs:49` with 30 callers;
  `error_page` passes no user; `main.rs` parses no arguments; `content.rs` lines 121, 132, 148,
  151, 476; `start.rs` lines 152, 404, 421; `site.rs:122`; 17 source files besides `tests.rs`.
- Elsewhere: `hmac_sha3_256_hex` and `constant_time_eq` in `hmac.rs`; the migration runner's
  forbidden words (`md-core/src/migrations.rs:75`); `#[cfg(test)]` 42 times in 39 files; 92 site
  function declarations; the four named JavaScript tables; `proxy.rs:39`; `catalogue.json`.
- Build and compose: the Dockerfile's network uses at the cited lines; one shared `runtime-base`;
  `COPY contracts`; project name; `MD_NETWORK`; port range; `MD_SIGNUP_MODE: open`;
  `MD_INVITE_CODES` at line 380; hosting's `depends_on` at 345-355; `smoke.sh:31-32`;
  `gen-secrets.sh` refuses an existing `.env`; `dc.sh` assumes two levels up.
- Contracts: hosting's file is OpenAPI 3.1.0; `contracts/portal/` holds only `README.md`.
- Host: fuseblk mount with `.env` at mode 777; no commits, no remote; `/home` is ext4; default
  Compose 2.21; lingering off; `age` absent; QEMU present; `/dev/kvm` with an access list and the
  account outside the group; Python has `jsonschema` and `yaml` and lacks
  `openapi_spec_validator`; n8n under the nvm v22.5.1 directory; zero `md-customer` containers;
  `codegraph` hangs.

**False.** None found.

**Imprecise.** "about 500 functions" (D L1512): 532 by my count.

**Not confirmed** (not checked, or not checkable without running something):

- 21 duplicated function names; 29 slot prefixes; which pages show `SEED_PLANS`;
  `service.rs:282-307` in detail; the three `mod tests;` line numbers; `render.js:359-385`;
  `proxy.rs:376-381`.
- That the export route relays the device's export; clear-text credentials in `hosting.db`; WAL
  mode; `portal_audit`, `is_admin()`, `MD_DATA_DIR`, the export's key tests.
- n8n's version and bind variable; the `~/.n8n` link; the wrapper's Compose version.
- The gate's measured time; the four tests said to fail on this mount; the `man sshd` claims;
  `/mnt/rde-work`; what the `claude` flags do; rulings O1, O2 and R118, which are outside this
  repository.

**True, relevant, and absent from the plan.**

- `config/` at the repository root holds `secret_key`, `field_encryption_key` and
  `codex.sqlite3`; `node_modules/` and `graphify-out/` are there too. None is in `.gitignore`.
- `backend/site/pb_migrations/` exists.
- The acceptance runner is cucumber with `harness = false`, so its output is not the standard
  test format.
- `node` resolves to an nvm directory.
- Portal `tests.rs` has 243 lines with `contains("…")`, and the feature files have 398 lines with
  a quoted string of eight or more characters.
- A customer's container and volume are named `md-customer-<id>` and `md-customer-<id>-data`
  (`docker.rs:5-6`): names global to the Docker host, not scoped to a compose project.
- The stack is running now (8 containers of `minedefender-phase1`).

### 4.10 Proportion

The design's own measure of need is "tens of users and at most 20 items a day from each"
(D L2034-2035), with no production host (G4) and no commit (G3). Against that: 37 orders, about
89 builder sessions and half as many reviews by the plan's count, about forty new Bash scripts, a
virtual machine, a workflow service, two stubs, OpenAPI and command contracts, a four-tier
regression runner and a source-code map with its own parser.

What could be removed or deferred, and what would be lost:

| Remove or defer | Lost |
|---|---|
| The first-time-task map, its parser, `map-sync`, `customer-words` (WO-13b and parts of 15a, 16b, 17c, 17d) | Program-computed `TASK` and new-word lists. The design says its two safeguards "do not depend on the map" (D L1473-1474). |
| Command contract files for internal scripts (half of WO-22) | Little: they check output shape and one exit code |
| The contract viewer (G14) | Nothing: "the contract files are read as text and nothing else changes" (D L1292) |
| Tier 4 scale runs at 5,000 and 50,000 items | Early warning of slowness nobody will meet at this size |
| WO-20 customer upgrade | Device and site fixes for existing customers. Build it when the first such fix exists. |
| n8n (ruling O1, the owner's to change) | The run history. The design says "n8n's role is small on purpose"; a timer starts the same script. |
| Unattended building (WO-11, 15a to 16b, 17a, 17c) until real feedback has been read for some weeks | Speed of fixes. The owner reads `/admin/feedback` and orders fixes as supervised work meanwhile, which D L235-236 already describes as the state before G11. |

What must stay, if unattended building stays: the launcher's confinement, the gate sandbox, the
staging machine, protected paths, the two approvals.

## 5. Scores

Anchors as given in the brief. Not averaged.

**Executability by a memoryless subagent: 4.** Thirty of 37 orders force a stop or a guess
(section 6). Line-number facts will be false when later orders run, and a false fact is a
mandatory stop (F04). WO-22 must stop by its own rule (F05). WO-03 asks for something Docker
cannot do (F03). WO-21 is "written in full detail once the host and name are known" (W L482). The
product-side orders, taken alone, would score 7.

**Internal consistency: 5.** The state machines of D 6.2, 6.3 and 11 hold together; I found no
contradiction among them. The layout rules do not (section 4.1, items 1 to 4), the lock model is
not decided, and 13,889 bytes of answer tables contradict the current text in at least three
places.

**Dependency and parallelism correctness: 5.** The graph has no cycle and no group writes one
file twice, which I checked group by group. But seven things are used that no order produces,
eleven commands are built before their contract, and no gate runs on `main` after a group merges.

**Interface contracts: 4.** One interface has an owner, a shared checker and both sides under
test: the ops routes. Even it passes with no transcript. The names shared by compose, the release
file and the production environment have no owner, and neither have `prod.env`, the hook
convention, the lock's nesting or the gate's test list.

**Model assignment: 5.** Opus is on most of the heavy orders. Five orders break the plan's own
rule for security, data-safety and concurrency boundaries, and the third tier is unused.

**Verifiability: 5.** Pass conditions are concrete and mostly behavioural. Four checks pass when
the thing they check is absent (skipped step, missing transcript, declined canary, cached image).
Independence is nominal, and the reviewer has half the builder's budget against lists of 24 to
28 semicolon-separated conditions, several with sub-cases.

**Failure recovery: 4.** For the loop at run time the design is thorough (D 12). For the build
plan, recovery is a handover file and "stop and report". Correction orders, post-merge failures,
leftover stacks and a WO-19 score under its threshold are left to whoever is there.

**Safety: 4.** The design intends layered protection, and I found no approval-free path while
confinement holds. As written, though, WO-00 would commit key files, the confinement is untested
and its canary can pass idle, executables sit inside the tree a build session works in, and the
approvals bind only four sandboxed session kinds while about 130 unsandboxed sessions run beside
them.

**Grounding in tested fact: 6.** Facts about the code are accurate to the line: 46 checked, none
false. Facts about tool behaviour, where the risk is, are read from help text or not tested, and
"nothing has been measured" (W L36). Six relevant repository facts are missing (section 4.9).

**Proportion to the problem: 3.** See 4.10.

## 6. Findings

Ordered by severity. Each gives where, the quotation, what an executor would do wrong, and a
rewrite. Basis is one of: verified in the text, verified in the repository, inferred.

### Blockers

**F01. The first commit would capture key files.** Verified in the repository.
- Where: WO-00, W L113: "FILES: the whole repository; `.gitignore`." W L115: "the owner adds the
  remote."
- Evidence: `config/secret_key`, `config/field_encryption_key`, `config/codex.sqlite3`,
  `node_modules/` and `graphify-out/` are untracked and absent from `.gitignore`. Contents not
  read.
- Effect: a sonnet builder runs `git add -A`. Also, `rsync -a` (W L116) keeps this mount's mode
  777 on every file, so the ext4 copy is world-writable and git records every file as executable.
- Rewrite: "Before the commit, add `config/`, `node_modules/`, `graphify-out/` to `.gitignore`
  and ask the owner about `assessments/` and `prompts/`. Copy with
  `--chmod=D755,F644`, then restore the execute bit on `scripts/*.sh`. PASS: `git ls-files |
  grep -Ei 'secret|key|sqlite|\.env'` prints nothing; `git ls-files -s | grep -c ^100755` equals
  the number of scripts."

**F02. Session confinement is assumed, and its check can pass without being exercised.**
Verified in the text; behaviour not tested.
- Where: D L595-604: "the JSON result lists the refused tool calls (to verify, WO-13: that the
  JSON result reports refusals; fallback: check for the file and for the absence of the command's
  output only)."
- Effect: under the fallback, a model that declines to attempt the act yields a pass. The builder
  ships a launcher that reports limits in force without evidence. A strict canary before every
  session also stops the whole loop whenever a model declines.
- Rewrite: "A canary passes only when the result lists a refused call for each forbidden act. No
  attempt: retry twice, then stop. Add cases: the allowed command followed by `; id`, by `&& id`,
  with an argument, with a redirection. Run canaries when the launcher's flag table changes and
  once a day, not per session." Do this as a spike before any loop order is approved.

**F03. An image label cannot hold a value computed during the build.** Inferred from Docker's
Dockerfile rules; confirm by writing the line.
- Where: WO-03, W L157: "In the build stage, compute SHA-256 over each service's binary plus its
  static files; set it as the image label `md.content`."
- Effect: `LABEL` accepts only values known before the build starts. The builder fails the pass
  list or adds a two-pass wrapper outside its FILES, which `dc.sh build` and the in-machine build
  of D 8.4 then do not use.
- Rewrite: "The build stage writes the hash to `/md.content` in each image. `scripts/content-id.sh
  <image>` reads it with `docker run --rm --entrypoint cat`. No label." Change D 4.6 to match.

### Major

**F04. Line-number facts will be false when used, and a false fact is a mandatory stop.**
Verified in the text; the facts are true today.
- Where: W L25: "A FACT is false; ... Stop and report; do not work around." Examples: W L227
  "`views.rs:49`, 30 callers" (after WO-03 and WO-04a edit `views.rs`); W L307 "lines 345 to
  355" and W L442 "`docker-compose.yml:380`" (after WO-02, 03, 03b, 07 edit that file).
- Effect: a literal builder stops, or edits at the stale line.
- Rewrite: "FACTS name symbols, not lines. A fact is false only when its substance is. Each order
  begins with a scout of at most 30 lines that refreshes its FACTS."

**F05. WO-22 must stop by its own rule, and the whole loop side waits on it.** Verified in the
text.
- Where: W L409: "anything still open is listed in the report for the owner and not guessed."
  W L412: "a route's answer cannot be written as a schema without a decision the design does not
  make: stop and list them." D L172 defines a request as "Body `on` or `off`."
- Effect: D 4.4 gives no error body, no field names for `setup`, no success body for five
  routes. The order stops; an owner who does not write code is asked for JSON shapes.
- Rewrite: put the missing shapes in D 4.4 first: one error body, and a field table for
  `/ops/status`.

**F06. Eleven commands are built before their contract, and the contract checks little.**
Verified in the text.
- Where: D L1875-1880 lists the commands; W L94 puts WO-22 in group 3, after WO-12, 11, 13 and
  beside WO-13b. W L409: "The command files are written from the design sections and the orders
  that define each command".
- Effect: WO-22 invents argument forms for scripts that exist with other forms. WO-24 then lists
  "a correction order for its builder" (W L433), who no longer exists.
- Rewrite: "For a command already merged, WO-22 writes its file from the script. `contract-check`
  gains `--usage <name>`: each documented argument form is accepted and one undocumented form is
  refused."

**F07. Names and fields shared by several orders have no owner.** Verified in the text.
- Where: D L940: "`${MD_TAG_MAILBOX:-phase1}` and so on for all eight, including
  `MD_LOCALDEFENDER_IMAGE` and `MD_SITE_IMAGE`". D L557: "a fixed set of keys". W L288: "The ops
  address and tokens come from `prod.env`". W L175: thirteen schemas, with no field lists.
- Effect: WO-13 names the `release.env` keys in group 2; WO-07 names the compose variables in
  group 8; WO-17b and WO-17c validate and write them later. The release file is passed to compose
  as an environment file, so the names must be identical. They will not be.
- Rewrite: one early order, `ops/names.md`, lists every variable, every key of both environment
  files and the fields of each schema. A later order needing a change amends that file in its own
  FILES.

**F08. The loop home holds executables, and a build session works inside it.** Verified in the
text.
- Where: D L273 against W L146; D L278 against D L274 (both quoted in 4.1).
- Effect: later builders guess where hook sources live and how they are installed, since
  `loop-install` belongs to WO-12. One confinement failure gives code execution as the owner
  every two minutes.
- Rewrite: "Hooks are files under `scripts/hooks/<dir>/NN-name`, installed by `loop-install` into
  the pinned directory with the prefixes of a table in this document. Worktrees, exports and
  views live under `~/.cache/md-loop-work/`, outside the loop home."

**F09. The lock model is undecided.** Verified in the text.
- Where: W L32: "Every script that changes loop state takes the one lock". W L146: "waiting up to
  120 seconds, then fails". D L301: "skip if a live tick holds it". D L309 and D L537 as in 4.1.
- Effect: the tick holds the lock and runs hooks that take it again; a tick that waits 120
  seconds is cut off by its own `timeout 100`; each builder invents a nesting rule.
- Rewrite: "The tick takes the lock without waiting. A script started with `MD_LOCK_HELD` set by
  `loop-lock` does not take it again. A detached job holds the lock only while it writes state
  files, and records its unit name in `jobs/`; 'a job is running' means that unit is active."

**F10. The gate says PASS with a step not run.** Verified in the repository.
- Where: `scripts/verify.sh:52-55` sets `STATUS[$name]="SKIPPED"` and returns 0; line 83 writes
  `PASS`. WO-01 (W L125) lists five changes and not this one.
- Effect: where `node` or clippy is not on the path, site tests or lint are skipped and the order
  passes.
- Rewrite, in WO-01: "A skipped step makes the status `FAIL`. PASS: with `node` off the path the
  verdict is `FAIL`, step `site-test`."

**F11. The gate's test list rests on reading console output, and its source is unsettled.**
Verified in the repository and the text.
- Where: W L125: "`tests.json` beside the verdict: the name and result of every Rust test, every
  acceptance scenario and every site test". D L662-664: "Files the tested code writes are not
  read." Also W L125: "`status` is then `PARTIAL-PASS` or `FAIL`, never `PASS`", with no exit
  code given, though D 8.3 runs the gate with `--steps`.
- Evidence: `crates/md-acceptance/Cargo.toml:15` has `harness = false`; the runner is cucumber.
- Effect: a sonnet builder with "one script" parses coloured, concurrent console output. WO-11
  must then take the list from a file the tested code can write, or parse the stream again.
- Rewrite: "WO-01 adds a structured writer to `tests/acceptance.rs` (in FILES) and prints the
  list to standard output between two fixed marker lines. `PARTIAL-PASS` exits 0. `gate-official`
  reads the marked block from the stream."

**F12. The contract step passes with no transcript, or with an old one.** Verified in the text.
- Where: D L1957-1960: "With no transcript it passes and says so." W L258 gives the path as
  `target/contract/ops-transcript.jsonl`, relative to nothing.
- Effect: cargo runs a package's tests from the package directory and `verify.sh` runs from the
  root, so writer and reader can disagree and the step passes for ever. An official run starts
  from the base commit's cache (D L658-659), which carries the base's transcript.
- Rewrite: "The gate deletes the transcript before the test step. From WO-05a on, a missing
  transcript fails the step. The path is `$MD_REPO_ROOT/target/contract/…`, and the gate exports
  that variable."

**F13. "The page test of D 16.7" does not exist, and no order builds it.** Verified in the text.
- Where: W L220: "the page test of D 16.7 passes on the form". D L1661-1664 asks for 16-pixel
  text, 4.5 to 1 contrast, 44-pixel targets, visible focus, and working "at 200 percent zoom".
- Effect: nothing in the repository measures layout. The builder writes a string check and calls
  it the page test.
- Rewrite: either an order that adds a headless browser to the gate image and defines the test,
  or "checked by the owner on a phone, recorded in the report" for the four measures a program
  here cannot take.

**F14. WO-17c's pass list cannot be checked with its commands.** Verified in the text.
- Where: W L380: "three candidate runs (... expect 30 to 60 minutes each ...)". W L381 holds
  28 semicolon-separated conditions, among them a three-change search for the offender, a tip that fails
  while each change passes alone, and two rebuilds for content ids.
- Effect: the builder fakes the machine in an unplanned way, and the reviewer cannot repeat the
  cases.
- Rewrite: "`MD_STAGING_STUB`, refused from the pinned directory like the other stubs, replaces
  the six staging scripts with prepared verdicts. Logic cases use it. Three named cases use the
  real machine."

**F15. The fixture repository is required and nobody builds it.** Verified in the text.
- Where: D L2018-2020: "on a small fixture repository of its own." WO-16a's FILES (W L347) hold
  only "the prepared patches".
- Effect: suites run the gate on the product (hours, and against D 35.6), or each builder makes a
  different miniature.
- Rewrite: add `ops/fixtures/repo/` to WO-11's FILES, with the layout the pinned scripts expect,
  and name it in WO-16a and WO-16b.

**F16. Tests must interrupt scripts, and the repository forbids `kill`.** Verified in the text
and the repository.
- Where: W L351: "an interrupted run is shown as interrupted". W L401: "interrupting promote at
  each step". `CLAUDE.md`: "No `sudo`, no `kill`, `pkill` or `killall`."
- Effect: each builder adds its own switch for stopping a production script mid-way, with no rule
  on where it is honoured.
- Rewrite: "`MD_FAULT_AT=<script>:<step>` makes that step exit 3. It is honoured only when the
  loop home is under `tmp/`, by the guard the stubs use."

**F17. The rehearsal creates `live`; the baseline needs it absent; WO-21 is unwritten.** Verified
in the text.
- Where: D L923-927: "accepted for approval and promote only while no `live` exists". W L463:
  "Run the whole loop with a local "production" project". W L482: "written in full detail once
  the host and name are known".
- Effect: after WO-19 the repository has `live`, release tags and a registered loop owner for a
  pretend production. The first real release cannot be a baseline.
- Rewrite: "WO-19 runs in a clone of the repository with its own loop home and pinned directory.
  Nothing it creates is kept."

**F18. WO-20 cannot run under the standing stop rule, and its FILES are incomplete.** Verified in
the text.
- Where: W L25: "a customer container or volume of a running stack would be touched. Stop and
  report". W L469-475: the task is to replace customer containers on "a local stack with two
  customers".
- Also: FILES (W L471) omit hosting's `openapi.yaml`, a step file with `steps/mod.rs`,
  `scripts/rollback.sh` and `CLAUDE.md`, all of which the SPEC changes.
- Rewrite: narrow the rule to "of a stack other than the order's own `md-wo-<order>` project",
  and complete the FILES.

**F19. Nothing verifies `main` after a merge, corrects a merged order, or cleans up.** Verified
in the text.
- Where: W L26: "at the order's final commit". W L28: "The owner merges." W L444: "no correction
  order is open".
- Effect: three branches that each passed are joined and never gated together. Stacks named
  `md-wo-<order>`, their images and worktrees stay.
- Rewrite: "After each group, an executor merges, runs the gate and tier 2 on `main`, brings down
  the group's stacks and removes its worktrees. A correction order is a new order `WO-<n>c<k>`
  with the common fields, written by the executor and approved by the owner."

**F20. Protected paths are a list of exclusions, with gaps.** Verified in the text and the
repository.
- Where: D L706-709 (middle of the list elided): "`scripts/`, `ops/`, `docker/`,
  every compose file, ... `.gitattributes`, `.gitmodules`, `.gitignore`, and the test paths".
- Gaps: `backend/site/pb_migrations/` exists, runs against each customer's site data, and is in
  neither this list, nor the migration check of D 10 item 7, nor the map. Also unlisted:
  `rust-toolchain*`, `.mcp.json`, `.envrc`, `.vscode/`, `package.json`. The three git files are
  not said to be protected "at any depth", as `build.rs` and `Cargo.toml` are.
- Rewrite: "A loop-built change may touch only `crates/*/src/**`, `crates/md-acceptance/**`,
  `features/**`, `backend/site/pb_hooks/**`, `backend/site/pb_public/**`,
  `backend/site/test/**`. Everything else is protected."

**F21. The approvals bind four session kinds only.** Verified in the text; the consequence is
inferred.
- Where: D L529-531: "no session has a shell or any tool that can write in the loop home ...
  that guards against accidents and is not the protection." D L1021-1023, quoted in 4.7.
- Effect: any process running as the owner can approve, and production cannot tell.
- Rewrite: "`batch-approve` and `release-approve` sign the record with a key held on a hardware
  token or protected by a passphrase typed at approval. `md-deploy load` verifies the signature
  over `release.env` with the public key installed on production."

**F22. No test covers untrusted text passing through the scripts.** Inferred; confirm by reading
the first scripts built.
- Where: D L780-781: "Nothing derived from it is executed."
- Effect: a builder interpolates a paraphrase into a `sed` or `jq` expression, or passes text
  that begins with `--` as an argument to `claude`.
- Rewrite, in the common fields: "Feedback fields reach programs only on standard input or as
  `jq --arg` values. Every suite includes an item whose text, page path and browser string hold
  `$(touch x)`, backticks, quotes, a newline and a leading `--`; PASS: no file `x`, and the
  recorded argument list of `claude` is unchanged."

**F23. Add-only tests will turn most wording fixes into class D.** Counts verified in the
repository; the effect is inferred.
- Where: D L883: "a test file may only be added new, or have lines appended at its end." D L893:
  "A change that needs an existing test changed is class D."
- Evidence: 243 `contains("…")` lines in the portal's `tests.rs`; 398 feature lines with quoted
  text; the scenario world is a struct in `crates/md-acceptance/src`, itself a test path, so a
  new step cannot add a field to it.
- Effect: class B, "Confusing wording or layout", is the loop's main work. A reworded sentence
  that a test quotes cannot be built by the loop.
- Rewrite: measure first. In the slice, take ten plausible wording fixes and count how many touch
  a quoted string. Then decide whether quoted wording moves to slot names in tests.

**F24. Restoring a customer has no defined mechanism.** Verified in the text and the repository.
- Where: D L1144: "`restore.sh` restores into a named project, sets a new `epoch`, checks the
  manifest." D L1130-1131: "the site's volume is probably not included". W L330: "the customer's
  data is present".
- Evidence: customer containers and volumes have host-wide names (`docker.rs:5-6`).
- Effect: a restore into a second project on the same host meets the original customer's names
  and may neither replace nor delete them. The builder restores service volumes only and reads
  "data present" from `hosting.db`.
- Rewrite: state the mechanism (a new customer id and an import of the bundle, or a second host)
  and make the pass condition "a file written inside the customer's volume before the backup is
  read back after the restore".

**F25. Five orders break the plan's own model rule.** Verified in the text.
- Where: W L44-45 against W L305 (WO-08, "sonnet; configuration and one script"), W L143
  (WO-12), W L285 (WO-14), W L275 (WO-07), W L450 (WO-18).
- Rewrite: opus for WO-08, 12 and 14. Split WO-18 into clean-and-backup (opus) and
  metrics-and-documents (sonnet).

**F26. `CLAUDE.md` requires a scenario first; the loop-side orders have none.** Verified in the
repository and the text.
- Where: `CLAUDE.md`: "New behaviour starts as a Gherkin scenario in `features/`." W L26 limits
  scenario-first to "an order that adds behaviour to a service".
- Effect: under the routing policy a worker must report the conflict and apply the stricter rule.
  About twenty orders stop, or ignore a standing rule.
- Rewrite: one line in `CLAUDE.md`, with the owner's approval: "Loop scripts under `scripts/` are
  specified by their order's PASS list and tested by `scripts/tests/`."

**F27. WO-07's staging file is unspecified, and one citation points at the wrong row.** Verified
in the text.
- Where: W L278: "Verify the in-stack test target of D 11.1 row 4, else use its fallback." Row 4
  of that table is host ports; the test target is row 6. W L280: "with the host's outbound
  network blocked for the stack".
- Effect: no text says what `docker-compose.staging.yml` contains or how outbound traffic is
  blocked without `sudo`. An internal network would also remove the published ports the tests
  use.
- Rewrite: describe the file in D 11.1 and cite rows by their first words.

**F28. The content-id tests pass on a warm cache.** Inferred; confirm with `--no-cache`.
- Where: W L159: "two builds of one commit with different `GIT_SHA` give the same `md.content`".
- Effect: the second build reuses the first's layers, so the test says nothing about a clean
  build in a fresh machine, which is what every candidate does.
- Rewrite: "the second build uses `--no-cache`, in a different directory".

**F29. The staging machine first builds a real image in WO-17c.** Inferred.
- Where: W L249: "start, send, run, fetch with a toy payload."
- Effect: WO-03b's Dockerfile needs named build contexts. Whether the machine's Docker has them
  with no network is learned seven groups after the base disk is sealed.
- Rewrite: WO-17a's pass list builds one real service image inside the machine.

### Minor

**F30. Stale answer tables.** Verified in the text. D L1722, L1713, L1774, L1719, quoted in 4.1.
Rewrite: move sections 15, 17 to 34 and 36 to 39 to a history file.

**F31. Design and orders disagree in five places.** Verified in the text. Listed in 4.1 item 6.

**F32. The JSON-only default contradicts named files.** Verified in the text. W L21 against
W L387 "`RELEASES.md` is a file in the loop home" and W L188 "`customer-words.txt` in the loop
home". No schema exists for the cursor, the machine id or session counts. Rewrite: list the
exceptions and add the three schemas to WO-13.

**F33. FILES omissions.** Verified in the text. WO-02 (W L133-135) adds "one new scenario" with
no step file. WO-08 (W L308) refuses "a service named `contract-docs`", a name WO-23 was never
given.

**F34. Two parallel-rule gaps.** Verified in the text. W L35 "From WO-24 on" does not say what
WO-15a does in WO-24's own group. W L37 has WO-18 document everything while WO-20 runs beside it,
and the procedure note's command list (W L453) has no `upgrade-customers`.

**F35. Independence that excludes nothing.** Verified in the text. W L27 and W L80. Rewrite:
"reviewed by a different model tier from the builder, and the reviewer runs the gate again".

**F36. The plan against the operating rules it names.** Verified by command and in the text.
- The graph has no node for D 35.6, so a worker who uses Graphify first cannot find any of
  section 35. No order refreshes the graph.
- The script registry is `tmp/scripts/README.md`, and `tmp/` is ignored, so each worktree
  `~/md-wo/<order>` starts with none.
- W L198 puts a cache in `~/.cache/md-loop/vendor/`, where rule 3 says caches go in
  `{project}/tmp/`.

**F37. The banned-word list meets the product's own words.** Inferred, with one repository fact.
D L1418 bans "container"; `store.rs:196` shows customers "A MineDefender-hosted container of
your own". A fix to that sentence fails the check.

**F38. The scale limits are in tension with the defaults.** Inferred; confirm by timing
`json-check` over 5,000 files. W L21 requires a schema check per file written; D L2040 requires
5,000 items in five minutes.

**F39. No switch for staged enablement.** Verified in the text. D L235-236: "triage and propose
do not run"; D L1288: "Triage only for the first week". No order builds a way to turn a stage
off.

**F40. Two fields named `TASK:` in one brief, and an undefined check.** Verified in the text.
D L476 puts the brief "in the work-order format", whose first field is TASK; D L1447 adds
"`TASK:` the customer task it affects". D L501-502 forbids "command text" without saying how a
program recognises it.

**F41. Supervised AI-written code runs on the host before release approval.** Verified in the
text. Quoted in 4.1 item 4. Rewrite: say in D 3 that the rule covers loop-built code, and that
supervised code is trusted at the owner's merge.

### Orders not simulated: what the second pass found

| Order | Finding |
|---|---|
| WO-00 | F01 |
| WO-01 | F10, F11 |
| WO-02 | F33 |
| WO-03 | F03, F28 |
| WO-03b | F04 (its Dockerfile lines move when WO-03 merges), F36 |
| WO-04a | F13, F04 |
| WO-04b | F04 ("30 callers") |
| WO-06 | F13, F04 |
| WO-07 | F27, F25 |
| WO-08 | F25, F33, F04 |
| WO-09 | F24 |
| WO-11 | F11, F15 |
| WO-15a | F34, F40, F08 |
| WO-15b | No stated way for a suite to drive commands that refuse a pipe (W L341: "input from a pipe is refused"). Rewrite: "tests use `script(1)`; no variable or flag disables the terminal check". |
| WO-16b | F15; no `live` to start from |
| WO-17e | F16 |
| WO-18 | F25, F34 |
| WO-19 | F17; "the rubric" is scored but its path is not in the order |
| WO-20 | F18 |
| WO-21 | F17 |
| WO-22 | F05, F06 |
| WO-24 | F38; correction orders (F19) |
| No finding of its own | WO-04c, 05b, 10, 13b, 17a, 17d, 23. They inherit F04, F07 and F08 where they cite lines, names or hooks. |

## 7. Verdict, five changes, and what I could not assess

**Verdict: build a thin end-to-end slice first and re-plan from what it teaches.**

The five changes that would most improve the outcome:

1. **Test the three assumptions everything rests on, before approving any loop-side order.** One
   day, three spikes: the session confinement with a strict canary (F02); one real service image
   built inside the staging machine with no network (F29); the gate in the no-network container
   (assumption 4). Each can end the current design.
2. **Build the slice on real components, with no stubs.** WO-00 (with F01 fixed), WO-01 (with F10
   and F11), WO-04a, WO-05a, one pull script, a reply sent after the owner's approval, and one
   supervised fix deployed to a local "production" project with a backup. It yields the real ops
   interface, the real deploy mechanics, and the measurement F23 needs.
3. **Give every shared thing one owner before parallel work starts.** Names (F07), the hook
   convention and layout (F08), the lock (F09), the test list (F11), the fault switch (F16), the
   staging stand-in (F14), the fixture repository (F15).
4. **Reshape the orders and add the missing tier.** Facts by symbol with a scout (F04). About ten
   pass conditions per order. An executor that merges, gates `main`, cleans up and writes
   correction orders (F19). Opus on the five boundary orders (F25). A reviewer of a different
   tier that re-runs the gate (F35).
5. **Make the four idle-pass checks fail closed, and cut to proportion.** F10, F12, F02, F28.
   Defer the items in 4.10.

What I could not assess:

- The earlier reviews and the rubric, by rule. WO-19's scoring method is therefore unexamined.
- Anything that needs running: the gate's time and result, the stack, n8n, the `claude` flags,
  KVM, image builds.
- Whether the keys in `config/` are live: I did not read them.
- Facts outside this repository: the rulings log, `/mnt/rde-work`.
- The size of `target/`: `du` did not finish in 45 seconds on this mount.
- The "not confirmed" list of 4.9.

## 8. Accounting record

```text
STATUS: COMPLETE (review written; nothing built)
MODEL: claude-fable-5-2, root session, no delegation
TOOL CALLS: 18 at the time of writing
TOKENS: unavailable. By byte count the two plan files are about 67k tokens and the two rule
  files about 6k, so this session probably passed the policy's 120k preparation mark. I finished
  instead of handing over, because a successor would have had to read both files again.
SUBAGENTS: 0
LONG JOBS: none. Two CodeGraph calls ended at their 20-second deadline.
AGENT POLLING: 0
TEST VERDICT: NOT RUN (the brief forbids running project scripts)
QA VERDICT: none. This is self-review; no independent check of this assessment was made.
FABLE REVIEW: this document is that review; it has not itself been reviewed
DELIVERABLES: assessments/2026-12-03_external-plan-review_fable-5-2.md
BLOCKERS: none for the review
```
