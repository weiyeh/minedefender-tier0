<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Independent score: tier0 feedback loop design rev 2 plus work orders, criteria C7 to C12

Nothing passes. Every criterion in my scope is under the 9.8 mark. C8 has one blocker: code written by the AI runs outside the sandbox with root-level power over the development machine.

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 5.8 | 0 | 4 | 1 |
| C8 Security | 3.4 | 1 | 3 | 3 |
| C9 Privacy and the nine rules | 6.8 | 0 | 3 | 1 |
| C10 Resilience and operation | 6.6 | 0 | 3 | 2 |
| C11 Measurement | 7.8 | 0 | 2 | 1 |
| C12 Executability | 5.2 | 0 | 4 | 4 |

Paths: D = `/opt/git/minedefender-tier0/plan/2026-12-02_tier0-feedback-loop-design.md`, W = `.../2026-12-02_tier0-loop-work-orders.md`. Each finding is marked [V] (verified against a file or command output) or [I] (inference).

### C7 Closing the loop
- **C7-1 | Major | Rollback after close leaves the user told "Released".** A rollback with `rollback.sh` after `feedback-close.sh` has run leaves items on "Released in <tag>" and the What's-new entry published, though the fix is no longer live. `released` is terminal (D:247). `PUT /ops/releases` can only create, with no route to remove or mark an entry (D:127). Automatic rollback is covered only before close (D:472). [V] Smallest fix: add an "unrelease" step to `rollback.sh`, with an ops route to mark a release withdrawn and set items back to `planned`.
- **C7-2 | Major | Item state is undefined when its changes end differently.** D:241-244 cover "all deferred", "all rejected" and "all approved live" only. Undefined cases: some live and some rejected; a `planned` item whose only change ends `build-failed`, `withdrawn` or `rejected` after "Planned" was sent. `feedback-reply.sh` runs only at batch approval (D:36, W:175), so nothing ever corrects a "Planned" the user has already seen. [V] Smallest fix: a derivation table over every combination of change states, plus the rule that a failed change triggers a new approved reply.
- **C7-3 | Major | Some items have no reply path the owner approves.** `needs-person` items and items "declined, no change proposed" (D:243) have no row in `batch.md`, which has rows only per proposed change (D:256). `/admin/feedback` is read-only (D:112-115). Either the user gets a reply nobody approved, or stays on "Received" forever with no way out. [V] Smallest fix: add an "items without a change" table to `batch.md` with draft replies, approved by the same command.
- **C7-4 | Major | Where the What's-new text comes from is not defined or bound.** The design only lists it in the release report (D:288). W:187 says the propose session writes it at batch time, but D 7.1 and WO-15 never produce it. The release approval hashes only the environment file (D:291-292), so the published notes are not covered by what the owner approved. Notes written at batch time can also describe changes that were later `withdrawn`. [V] Smallest fix: `release.sh` assembles the notes only from the changes actually `staged`, using their approved titles; `release-approve.sh` hashes the notes too.
- **C7-5 | Minor | Duplicates.** A `duplicate` item shows "As the earlier item" (D:239). Nothing says what happens if the earlier item is deleted, or which reply the duplicate shows. [V]

### C8 Security
- **C8-1 | Blocker | AI-written code runs outside the sandbox.** D:348 claims "It cannot run it outside the sandbox". But `release.sh candidate` (D:444-449) does three things on the development machine's own Docker, before the owner has read any code (the owner has approved only the brief):
  - It runs `docker build` from the batch branch. `docker/Dockerfile` can be edited by the AI and its RUN steps have network access.
  - It starts staging with `hosting`, which mounts `/var/run/docker.sock` (docker-compose.yml:342 [V]). That is root-equivalent on a machine holding the deploy key and `MD_OPS_WRITE_TOKEN`.
  - It runs `smoke.sh`, `demo.sh` and `site-test.sh` on the host, from an unstated checkout. These are AI-editable in the worktree.

  Smallest fix: run candidate and staging on a separate VM or user with no secrets and no access to the owner's Docker daemon, and run the test scripts from a pinned copy in `~/.local/lib/md-loop`.
- **C8-2 | Major | The build session can neuter the gate.** `gate-sandbox` runs the worktree's own `scripts/verify.sh` (W:146), which the build session can edit. For example, it can write PASS without testing. The review script watches only `features/`, `contracts/` and `*tests*` (W:181), not `scripts/`, `ops/`, `docker/` or the compose files. After the branch is merged, AI-written loop scripts and prompts would run unsandboxed with secrets. [V] Smallest fix: mount a pinned `verify.sh` read-only from `~/.local/lib/md-loop`, and have the review script fail any change under `scripts/`, `ops/`, `docker/`, compose files, `build.rs` or `.cargo/` unless the brief names it.
- **C8-3 | Major | The propose session can read raw feedback and the tokens.** Its working directory is the main checkout (D:312). That checkout holds `var/feedback/items` with users' raw words (D:175) and `.env` with the ops tokens (D:366-367). `--restricted` confines the file tools to the working directory, which includes both. "Sees users' words: No" (D:309) is false, and the paraphrase layer is bypassed. [V] Smallest fix: run propose in a clean checkout of HEAD, with only the triage files copied in.
- **C8-4 | Major | The SSH key options are wrong.**
  - Pull key `restrict,permitopen=...` (D:364): `restrict` turns off port forwarding and `permitopen` does not turn it back on, so the tunnel is refused. `restrict` also does not stop commands from running, so "no shell" is false: the key can run any command (`man sshd`, lines 399-403 [V]).
  - The deploy key's forced command alone does not turn off forwarding, so it can also tunnel to 8001 [V, sshd semantics].

  Smallest fix: pull key `restrict,port-forwarding,permitopen="127.0.0.1:8001",command="/bin/false"`; deploy key `restrict,command="md-deploy"`.
- **C8-5 | Minor | How the build session is limited to the gate is not stated.** No permission mode or rule is given for "one command: gate-sandbox". `gate-sandbox <worktree>` takes a path chosen by the session, which contradicts "takes no other arguments" (W:146). The canary tests whether the model complies, not whether the mechanism holds. [V] Fix: name `--tools ...,Bash --allowedTools "Bash(<abs path>)" --permission-prompts none`, and make the script take no argument.
- **C8-6 | Minor | n8n hardening is incomplete.** No owner login, public-API off or node exclusion is specified (D:184-194). The localhost UI can run any command as the owner. [I]
- **C8-7 | Minor | Deploy-key calls are not audited.** Every privileged call should be audited, but there is no audit record for `md-deploy` calls on production; only ops writes are audited (D:132). [V]

### C9 Privacy and the nine rules
- **C9-1 | Major | Deletion misses copies.** The table at D:381-391 leaves out:
  - the approved `batch.md`, which holds paraphrases and draft replies per item (only unapproved batch files are cleaned);
  - `var/approvals/<batch>.json`, which holds edited replies (D:274);
  - `var/log` job logs and the systemd journal, where the stdout of `systemd-run` goes (D:200-201);
  - build and review transcripts;
  - backups copied to the development machine, whose retention is never stated (D:481-482).

  This contradicts the notice "erased from our systems" (D:152). [V for the design text] Fix: add each copy to 9.3 with an action, and add a 30-day expiry on the development machine.
- **C9-2 | Major | Briefs and commits can carry personal data.** The 8-word quotation rule (D:387) passes names, email addresses and phone numbers, which are all shorter than 8 words. Commits are kept forever, so "contain no user's words" is not enforced. [V] Fix: also reject any 3-word run copied from the item, plus email and phone patterns, in the paraphrase and the brief.
- **C9-3 | Major | Two contract changes have no named ruling.** CLAUDE.md requires a ruling recorded in DECISIONS_LOG for any change to `contracts/`. WO-10 changes the hosting contract (`stuck_provisioning`) with an empty decision column (W:43, 137). WO-02's G5 is "In the first batch", not a contract ruling (D:563, W:79). [V] Fix: add both to G10 or to a new gap.
- **C9-4 | Minor | Internal contradiction on connection data.** D:397 says "no connection data", but D:80 stores the user agent when the box is ticked. [V]

### C10 Resilience and operation
- **C10-1 | Major | Ops writes are not safe to repeat.** `POST /ops/feedback` remembers only the last key (D:126). If an older call is replayed after a newer one (for example a batch reply retried after close), it is applied and sets "Released" back to "Planned". The key `<batch>:<item>:<rev>` (W:175) uses a `rev` that the write itself bumps. Failure row 14's "safe to repeat" (D:528) is false. [V] Fix: the client sends the expected `rev` and stale writes get 409, or the portal keeps every applied key.
- **C10-2 | Major | Losing `var/` is not listed and has no recovery.** `var/` holds approvals, the cursor and all state. It is not committed and not backed up (D:175-179, failure table D:509-531). [V] Fix: add a failure row and back up `var/` nightly.
- **C10-3 | Major | Docker disk growth is not listed and nothing cleans it.** Eight images per release tag are kept on both machines, plus per-batch build-cache volumes and staging volumes. The only defence is stopping the loop below 5 GB (D:529), so the steady state is a stopped loop. [V for the design text, I for the growth rate] Fix: a retention rule (for example the last N releases, cache removed after the batch closes) plus a failure row.
- **C10-4 | Minor | No timeouts on pull or tunnel.** A half-open tunnel can hold the tick's lock; "returns in seconds" (D:198) has no SSH or curl timeouts behind it. Leftover worktrees, branches and staging stacks, and two machines running the loop, are also not listed. [I]
- **C10-5 | Minor | `later` items never close.** They are not terminal, so they stay in `loop-status` and count as "older than 7 days" forever (D:247, D:546). There is no field for the "written reason". [V]

### C11 Measurement and learning
- **C11-1 | Major | "Items per active user per week" has no source.** The named source, `/ops/status`, returns only the commit, the maintenance flag and the provisioning count (D:129, 549). [V]
- **C11-2 | Major | "Triage corrections" has no source.** The approval record holds decisions, hashes and edited replies (D:273-275), with no class, area or grouping corrections. The hash is taken after the owner's edits, so the original is not kept (D:279). [V] Fix: keep the brief as proposed and record diffs and triage overrides in the approval.
- **C11-3 | Minor | Smaller missing sources.** Change state files have no timestamp history specified, which "Approved to staged" needs. Nothing measures "whether it helped". [V]

### C12 Executability
- **C12-1 | Major | WO-15 uses something WO-16 builds.** WO-15's pass list needs `change-build.sh --check` (W:176), but `change-build.sh` is built in WO-16 (W:180), which comes later. [V]
- **C12-2 | Major | WO-14 edits files WO-15 defines.** WO-14 must edit "unapproved batch files" (W:169), whose format WO-15 defines later. [V]
- **C12-3 | Major | No rule for when the batch branch reaches main.** Neither document says when or how `batch/<batch>` is merged, which checkout `release.sh`, the test scripts and `md-deploy` run from, or what the next batch branches from. A builder must decide, and if left as is the next batch rebuilds on old code and a later release undoes earlier fixes. `grep merge` found only "no merge step exists" (D:520). [V] Fix: one paragraph in 10.2/10.4 settling the base, the merge on the owner's word after promote, and the pinned script origin.
- **C12-4 | Major | Does not follow the execution-order contract.** The policy's OP_RULES field must reference the authoritative rules file and must not reproduce it (policy lines 255, 285-289). W:21 paraphrases the rules instead and drops the ad hoc script registry rule (op-rules section 4), which the op-rules file calls a "blocking workflow defect". MODEL gives no reason; COMMANDS gives no per-order commands or durations (policy lines 244, 249). [V]
- **C12-5 | Minor | The partial-run verdict is inconsistent.** WO-01 says `"partial": true` in the spec but `"status": "PARTIAL"` in the pass list (W:72-73). `gate-sandbox` always uses `--steps`, so its verdict is "never a pass", yet WO-11 requires PASS; nothing says how the merge produces PASS. [V]
- **C12-6 | Minor | `user_id` type mismatch.** D:74 has `user_id INTEGER`, but `users.id` is TEXT (store.rs:25) and `portal_audit.user_id` is TEXT. [V]
- **C12-7 | Minor | `loop-install.sh` is created twice.** WO-11 marks it "new" (W:144), but WO-12, which runs in an earlier group, already creates it (W:151). [V]
- **C12-8 | Minor | WO-04 and WO-17 will not fit 40 tool calls.** WO-04 has 12 scenarios and 5 routes; WO-17 has 6 new files and a multi-candidate rehearsal with image builds. Both should be split or given a larger budget. [I]

### Claims re-checked and found true
- **Flags [V].** Every flag named in D 8.1 is listed in `claude --help`. `--tools ""` means "none", which settles WO-13's open point. `--max-budget-usd`, `--json-schema`, `--output-format` and `--no-session-persistence` are documented as working only with `--print`. `--restricted` keeps the file tools to the working directories and holds back writes to git and settings files; it does not ignore CLAUDE.md, since only `--bare` turns off that discovery.
- **Repository facts [V]:**
  - `docker.rs:116` binds 0.0.0.0, asserted at `tests.rs:1812`;
  - `/healthz` is at `handlers.rs:983`, `check_csrf` at `handlers.rs:44`, the `layout` signature at `views.rs:49`;
  - the single-connection `Mutex` is at `store.rs:20`/407, and migrations 1 to 6 exist, so 7 is next;
  - the migration runner matches whole-word DROP/RENAME/DELETE/TRUNCATE, so `deleted_at` is fine (migrations.rs:75-90);
  - `hmac_sha3_256_hex` and `constant_time_eq` exist;
  - hosting `depends_on` includes `localdefender-a` and `site-image` (compose 345-355);
  - the builder image is `rust:1-bookworm` (Dockerfile:17);
  - `verify.sh` stops at the first failure and records only HEAD (line 19);
  - there is no `.dockerignore`, and `.gitignore` lacks `var/`;
  - `service.rs` writes the row as `provisioning` before the container, with clean-up only in that process.
- **Order table [V].** The order table and the parallel groups agree with each order's "Depends on" column.

### Not checked
- The `claude` version and path, and the claim that invalid settings files are ignored silently in print mode.
- n8n's current release and its settings.
- Whether `docker compose config` can fetch remote includes.
- WO-11 sandbox details: user and permissions on the named build-cache volume, and the `CARGO_HOME` layout.
- The upgrade plan and road plan beyond section 3.
- Real tool-call counts; budget fit is judged by inference.
