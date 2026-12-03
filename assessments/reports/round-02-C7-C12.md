<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 2 scoring of C7-C12 (design rev 3, work orders rev 2)

C11 is the only criterion in my scope that passes. C7, C8, C9, C10 and C12 fail (pass mark is 9.8).

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 6.6 | 0 | 3 | 2 |
| C8 Security | 5.8 | 0 | 4 | 1 |
| C9 Privacy and nine rules | 7.8 | 0 | 2 | 1 |
| C10 Resilience | 7.6 | 0 | 2 | 2 |
| C11 Measurement | 9.8 | 0 | 0 | 1 |
| C12 Executability | 6.2 | 0 | 3 | 4 |

"D" is the design and "WO" the work orders file. Line numbers are lines of those files.

### C7 Closing the loop
- **C7-1 | Major | Users can be told "Released" when the fix is not live for them.**
  - Status words (D 4.2 l.125-126, 6.3 row 4) give "Released in <tag>" to every linked item.
  - D 11.6 l.660-662 says a device or site fix reaches new customers only, and only the reply text says so. D 9.4 l.539 claims "Released is shown only while the fix is live".
  - The person reporting a device bug almost certainly already has a container, so this is the common case. (verified, design text)
  - Fix: changes that need G1 get a distinct status ("Released for new accounts") or stay `planned` for existing accounts.
- **C7-2 | Major | No approval path for an item linked to an existing change.**
  - D 7.1 l.337-340 makes propose link an item to an existing open or recent change.
  - batch.md's tables (l.324-332) only cover changes in this batch, or items with no change. An item linked to an earlier batch's change has no table, so no draft reply and no approval.
  - If that change is `live`, row 4 shows "Released" at once to someone who reported after the release, which suggests it is not fixed. (verified)
  - Fix: a fourth table "linked to an existing change", with reply and status, approvable. Linking to a live change defaults to a new change or a person.
- **C7-3 | Major | Undecided whether a new batch can be approved while one is open.**
  - "Only one batch is ever between approval and close" (l.367-368, D 10 item 2). WO-15b PASS: "a second open batch is refused".
  - Replies-only answers (N/C/D) and status corrections go "into the next batch" (l.308-310).
  - Not defined: can tomorrow's batch be approved while today's is building or staging, and when does a replies-only batch "close"? Either all replies wait a full build-and-release cycle, or the one-batch rule is broken. The builder must decide. (verified)
  - Fix: split reply approval from change approval, or define a replies-only batch as closing when its replies are sent.
- **C7-4 | Minor | One draft reply covers two moments.** Each linked item has one draft reply (l.328), but it is sent at approval ("Planned") and that same reply counts for the "Released" move at close (l.310-311). Which text is shown when is unclear.
- **C7-5 | Minor | Reopening rules conflict.**
  - "A closed item reopens only through a rollback" (l.313) contradicts class C items being picked later and becoming a change (l.262), i.e. `later` → `planned`.
  - The ops backward rule (l.142) only orders received < planned < released, so moves out of later/answered/declined are unspecified.

### C8 Security
- **C8-1 | Major | n8n will listen on all interfaces.**
  - D 5.2 l.232 sets `N8N_HOST=127.0.0.1`. In installed n8n 1.74.3, `N8N_HOST` is only the URL host name (default 'localhost'). The bind address is `N8N_LISTEN_ADDRESS`, default '0.0.0.0', used by abstract-server.js:144 (verified, `@n8n/config/dist/index.js:55-57,123`).
  - As designed, n8n (which runs commands as the owner) is reachable from the network. This contradicts D 3 "never has an open inbound port".
  - WO-12's `ss` check would catch it, but the design claim is wrong.
  - Fix: `N8N_LISTEN_ADDRESS=127.0.0.1`.
- **C8-2 | Major | The pull key can do more than forward one port.**
  - `restrict,port-forwarding,permitopen=...` (l.492): per `man sshd`, `port-forwarding` re-enables forwarding in general. `permitopen` only limits *local* (-L) TCP forwarding. Remote forwarding (-R) is limited separately by `permitlisten`, which is not set (verified, man sshd).
  - So a leaked pull key can listen on production loopback ports. Example: take 127.0.0.1:8001 while the portal restarts and receive the write token from the next reply call.
  - Unix-socket forwarding (`ssh -L x:/var/run/docker.sock`) is not limited by `permitopen` either (inference, from OpenSSH behaviour). Neither key's login account is named, so it is unclear whether this reaches the Docker socket.
  - Fix: a dedicated unprivileged account per key, plus an sshd_config `Match` block (`AllowTcpForwarding local`, `PermitOpen 127.0.0.1:8001`, `PermitListen none`, `AllowStreamLocalForwarding no`). Test -R and socket forwarding in WO-21.
- **C8-3 | Major | What is deployed is not proven to be what was reviewed.**
  - In the staging machine, AI-written code runs before the image archives are brought out: the step order is build (4), start (5), tests (6, 7), bring out (9) (l.592-604).
  - Hosting runs as root with `/var/run/docker.sock` (verified, docker-compose.yml:296-311,342), so AI-written hosting code controls the machine's Docker. It can alter any image, label, id or test log before export.
  - `release.env` is built from those outputs and then interpreted by `md-deploy` on production. Validation of its values is not specified.
  - Fix: export and hash the archives right after step 4, before any container starts. Then check the hashes on the host and in `md-deploy load`. Validate `release.env` values against a strict format.
- **C8-4 | Major | Build-session files are interpreted with trust before the protected-path check.**
  - Order is build → gate → review (D 10 item 3), and the protected-path check runs only in `change-review` (l.471). So compose files and other worktree content written by the build session are interpreted before that check:
    - (a) gate step 3 runs `docker compose config` on the host, as the owner, with network, on worktree compose files (l.427). That reads any file those files reference (`env_file`, `extends`, `include`; remote includes fetch). Error text goes into the failure log fed back to the build session.
    - (b) gate step 1 runs git on the worktree, whose `.git` pointer file is session-writable. Redirecting it to a planted git directory with `core.fsmonitor` makes `git status` execute it (inference; `--restricted` may block writes to git files, but the design does not rely on or test this).
    - (c) `.claude/` and `CLAUDE.local.md` are not protected paths. The help says `--restricted` ignores settings files; it says nothing about CLAUDE.md or rules files, which the review and next build sessions may load (inference).
  - Fix: run the protected-path check (plus `.git`, `.claude/`, `**/CLAUDE*.md`) in `change-build` before the gate. Run compose config inside the sandbox or on pinned files. Read the commit through the main repository's `worktrees/<name>`.
- **C8-5 | Minor | Write token used without an approval.** WO-14 l.234 has the pull register the loop owner "on first contact", which needs the write token. D 9.1 l.495 says the write token is read only by scripts that run after an owner approval. Fix: `loop-install` or the owner does it once.

### C9 Privacy and nine rules
- **C9-1 | Major | Deletion misses two copies of users' words.**
  - The weekly review output is a "Dated note in `kb/`" (l.47) with the fixed heading "what users said" (l.736). `CLAUDE.md` says "Dated notes in kb/ are immutable", and they are committed.
  - Class C items get a line in `backlog.md` (l.262).
  - Neither appears in the deletion table (D 9.3, l.509-523), so deletion cannot reach them. (verified)
  - Fix: the note holds counts and item ids only, and `backlog.md` is scrubbed by `feedback-scrub`.
- **C9-2 | Major | The claim that production data cannot leave staging is false.**
  - D 8.3 l.451-453 says "Production's data inside this machine cannot leave it", yet image archives and test logs come out.
  - AI-written code there has Docker control (C8-3), and test output against a copy of production data can carry customer data. The logs land unencrypted in the loop home and are not covered by D 9.3.
  - Fix: test logs are scrubbed or held inside the machine and only a verdict comes out; logs get a D 9.3 row and a time limit.
- **C9-3 | Minor | Missing D 9.3 row for the propose view.** `views/propose/input/` holds copies of triage paraphrases (l.337, l.397) and has no row in D 9.3.

The nine rules (verified) raise no new conflict. G10 and G11 name the rulings needed.

### C10 Resilience and operation
- **C10-1 | Major | The loop owner can never be reset.**
  - `PUT /ops/loop-owner` sets it only if empty, otherwise 409 (l.146). WO-12 generates a random `machine-id`.
  - Failure row 22 ("loop home lost, no backup: cursor restarts at 0") therefore cannot work: the new id is refused for ever. A replaced development machine is refused too.
  - Fix: an owner-only reset (e.g. an `md-deploy` verb, or the write route with an explicit `--force`), with the recovery recorded in row 22.
- **C10-2 | Major | No defined state or recovery after a failed or interrupted promote.**
  - In the change-state table, `staged` only moves to `live` (l.276-279). After the automatic rollback in 11.3 step 7 (before close), 11.4 changes states only "if feedback-close had already run" (l.631).
  - So the changes stay `staged`, the batch stays "between approval and close", and no further batch can be approved.
  - Crashes during promote, rollback or close leave an "interrupted" intent. The only recovery named is `change-retry` (l.284), which is defined for failed change states.
  - Fix: a `promote-failed` state, or "staged stays, re-promote allowed", plus a named recovery command per interrupted release step.
- **C10-3 | Minor | Intent rule is too broad.** "Each script writes an intent… nothing continues until change-retry" (l.283-285), read literally, halts pulls after any reboot mid-tick. WO-14's PASS expects a pull to resume by itself.
- **C10-4 | Minor | Candidate has no trigger and no time limit.** `release candidate` has no stated start (the tick starts only build and review jobs, l.243) and no time limit (11.2), unlike every session.

### C11 Measurement
- **C11-1 | Minor | No stated time for the release approval.** "Release approved to live" uses the approval record (l.729), but `release-approve` stores hashes and the commit with no stated time (l.379).

The round-1 source gaps are closed (`active_users_7d`: `sessions.created_at` exists, verified store.rs:35), change `history` exists, and "Did it help" is defined.

### C12 Executability
- **C12-1 | Major | The offline image build is impossible with the current Dockerfile.**
  - D 8.3 says images are built with `docker build --network none`. The Dockerfile needs the network in several places (verified):
    - `apt-get update/install` at l.21-23, 74-76 and 222-223;
    - Pocketbase downloaded from GitHub at l.230;
    - `cargo build --locked` with no vendoring or offline mode, l.41-48 and 66.
  - No order lists `docker/Dockerfile` (a protected path) for this. WO-17a's builder would have to design the offline build (vendoring, a package mirror, prebuilt base images).
- **C12-2 | Major | WO-14 uses a route WO-05b builds, but does not depend on it.** WO-14 registers the loop owner and its PASS needs "a second machine id is refused". That route, `PUT /ops/loop-owner`, is built by WO-05b. WO-14 depends only on 05a and 13 and runs in the same parallel group as 05b (WO l.57, 67-68). (verified)
- **C12-3 | Major | Parallel orders edit the same files.** WO-02 and WO-03 run in parallel group {01,02,03} and both edit `docker-compose.yml` and `contracts/hosting/README.md` (WO-03: "health sections of contracts/*/README.md"; WO l.95, 106). This breaks routing policy §3 rule 4: parallel only when file ownership permits. Fix: put 03 after 02.
- **C12-4 | Minor | WO-17a is still too large for 40+8 tool calls** (inference). It covers base machine build with network, start/reset scripts, all of D 11.2 including offender search with repeated image builds, backward check and migration check, plus a PASS needing several 10-30 minute candidate runs, and now C12-1 on top. The BUDGET handover fallback is the only reason this is not Major.
- **C12-5 | Minor | Cross-order interfaces are missing from FILES.**
  - 15a's `feedback-scrub` "is called by the pull", but `feedback-pull.sh` is WO-14's file and not in 15a's FILES.
  - 15b's status corrections must appear in batches written by `feedback-propose` (15a's file), and no order defines the file format between them.
  - 17a's migration check needs `md-deploy status`, which 17b builds.
- **C12-6 | Minor | Execution-contract fields incomplete.**
  - MODEL gives roles ("worker", "senior"), not models as §7 asks ("Selected model"). D 8.1 l.404 likewise leaves the launcher's `--model` values undecided.
  - WO-13, WO-14 and WO-17b have no per-order COMMANDS. WO-13 runs real `claude` sessions with no stated count or duration.
- **C12-7 | Minor | WO-05a cites the wrong file.** FACT "one listener from `MD_BIND` (checked, lib.rs)": the bind happens in `main.rs:17` (`lib.rs` only reads the config), and FILES omits `main.rs`.

Traced in detail: WO-05a, 13, 15b, 17a, 17b, 14 and 11.
- WO-13: `/usr/bin/claude` 2.1.333 is real; every named flag exists in `--help`; `--tools ""` means none; `--restricted` confines file tools and removes Bash unless named (all verified).
- WO-17a FACTS on `/dev/kvm` are right (`crw-rw----+ root kvm`, owner not in group). `notify-send` exists.
- 17b's PASS list is testable. Its gaps are C10-2 and C8-3, plus how `md-deploy load`/`up` receive files through a forced-command key (unstated; within C8-3's fix).

### Round-1 findings confirmed fixed (verified against text)
- C7:
  - rollback after close withdraws the entry and resets items (11.4);
  - mixed outcomes are now a derivation table with approved corrections;
  - items with no change have table 2;
  - What's-new lines are approved per change, `notes.txt` is hashed at release approval;
  - duplicates link to one change.
- C8:
  - the candidate now runs in a machine with no network (the round-1 blocker; the leftover gaps are C8-3 and C8-4);
  - the gate uses the pinned `verify.sh` and takes no argument;
  - the build session has one allowed command;
  - the propose view holds no `.env` and no raw text;
  - forced commands are on the SSH keys;
  - `md-deploy` calls are logged;
  - n8n hardening is fixed except the listen address.
- C9: batch, approval, transcript and backup copies are handled; the personal-data check on briefs; G10 ruling; user agent opt-in.
- C10: replay via 409/410; loop-home backup (`/mnt/rde-work` is ext4 on sda5, a separate disk from `/` on sdb, verified); `loop-clean`; timeouts; `later` is closed.
- C11: sources and history.
- C12:
  - WO-15/16 order is fixed;
  - `loop-install` is built once (WO-12, extended by WO-11);
  - OP_RULES is given by reference;
  - reasons are given;
  - common COMMANDS with the measured `verify.sh` time;
  - `PARTIAL-PASS` is now consistent;
  - `user_id` is TEXT;
  - WO-04 and WO-17 are split.

Not fixed: round-1 C8 "SSH key options" (new gap, C8-2) and C12 "WO-17 too large" (WO-17a still oversized, C12-4).

### Could not check
- Whether `--restricted` blocks writes to a worktree's `.git` file or loads `.claude/` / CLAUDE.md (no session started).
- OpenSSH Unix-socket forwarding under `port-forwarding` (from source knowledge, not run).
- Whether Compose 2.21 or 5.1.4 fetches remote `include:` during `config`.
- Read-only cargo registry behaviour in the sandbox.
- Newest n8n 1.x defaults (checked the installed 1.74.3 only).
