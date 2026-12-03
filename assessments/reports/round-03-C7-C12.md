<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 3 scoring: C7 to C12 (design rev 4, work orders rev 3)

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 6.4 | 0 | 3 | 3 |
| C8 Security | 6.2 | 0 | 3 | 4 |
| C9 Privacy and the nine rules | 9.6 | 0 | 0 | 2 |
| C10 Resilience and operation | 7.6 | 0 | 2 | 2 |
| C11 Measurement and learning | 9.8 | 0 | 0 | 1 |
| C12 Executability | 6.2 | 0 | 3 | 4 |

Only C11 reaches the 9.8 pass mark. "D" means the design and "WO" the work orders. "Verified" means I read it in a file or a command output. "Inference" means I reasoned it out and did not run it.

### C7 Closing the loop
- **C7-1 | Major | A change that is rejected or deferred at batch approval leaves its items at "Received" for good.** In D 7.1, table 1 carries only `reply_planned` and `reply_released`, and `--defer`/`--reject` approve no reply. In D 6.4, row 1 ("no approved reply yet → received") wins over rows 6 and 7. Because derived and sent are both `received`, `feedback-status` writes no correction. Row 6 can never be reached, since `deferred` only comes from `proposed`. That makes the WO-15b PASS "each row of the derivation table is reproduced by a fixture" impossible. (verified, text) | Fix: each change row also carries a `reply_declined` or `reply_later` per item, which is approved by `--reject`/`--defer`, or row 1 should exclude items whose changes are all decided.
- **C7-2 | Major | Class D items have no way out.** D 6.1 puts a D item's change in `needs-ruling`. Table 4 rows are "not approvable", so no reply can be approved. In D 6.2, `needs-ruling` can only move to `proposed`, which needs a ruling number. D 6.4 row 2 says "declined or later as the owner chose (D)" only when there is "no linked change", but a D item always has one. An owner who declines to rule has no command, and the user sees "Received" for good. (verified) | Fix: `change-reject` from `needs-ruling`, plus an approvable reply row for D items in table 4.
- **C7-3 | Major | "What's new" is not qualified when the fix reaches new accounts only.** In D 7.2, `notes.txt` is assembled only from the approved lines. D 11.6 qualifies only the items and `report.md`. So `/whats-new` (public) announces a device or site fix that existing customers do not have. That breaks C7's "nothing tells a user something was fixed before it is live". (verified) | Fix: add a suffix to the line of every change with reach `new-accounts`, and update it when reach becomes `all`.
- C7-4 | Minor | Reach is per change, but the content labels exist per image of the whole set (D 6.2 "from the content labels"; D 11.2 builds per-change images only when bisecting). How one change's reach is decided in a set of several is left open. The safe default (every change in the set gets `new-accounts`) should be stated.
- C7-5 | Minor | WO-20 "move the items to released" bypasses D 6.4: a move that is neither at approval nor at close becomes a correction that needs approval, and the order does not say which reply is sent.
- C7-6 | Minor | A class C item "picked in a weekly review" (D 6.1) has no named command (`--item`? how does it get out of the closed `later` state?), and WO-15a's PASS does not test it.

Stories I traced: two items on a change that is rolled back → `planned` with the fixed text, consistent. Site-image change → `released_new`, correct, except for C7-3. Class C picked → C7-6. Rejected after "Planned" → correction, approval, `declined`, consistent; rejected before "Planned" → C7-1.

### C8 Security
- **C8-1 | Major | Code run by the gate can change the worktree after tree-check, and the host then reads it.** D 8.3 step 2 mounts "the worktree read-write" and runs AI-written tests, including the phase 1 scenario steps. Step 3 then runs `docker compose config` on the host "after tree-check item 3 has passed (so the compose files are the base commit's)". That premise is false: tree-check ran before the container, not after. Later, git commands, the review session (which loads the root `CLAUDE.md`) and the next build session all read files that the tests may have rewritten (`.git`, compose files, `CLAUDE.md`). (verified, text; the effect is inference) | Fix: mount the worktree read-only with `tmp/` and target on volumes, or run tree-check again after the container exits and before step 3 and every later step.
- **C8-2 | Major | Tree-check cannot see files git ignores.** `.gitignore` lists `.env`, `tmp/`, `target/` and `*.db` (verified). Tree-check uses git's list of changes, so a build session can write `<worktree>/.env` unseen. `docker compose config` in step 3 reads the project `.env`, where `COMPOSE_FILE` can point at YAML the AI wrote. "Reset to the previous commit" does not remove ignored files. | Fix: tree-check also runs `git status --ignored` and refuses anything outside an allow list. Run compose config on a `git archive` of the commit, outside the worktree.
- **C8-3 | Major | Production ops tokens share the local stack's `.env`.** D 5.1 puts "the two ops tokens" in `.env` in the main checkout. WO-07 has the local override pass `MD_OPS_*` from that same `.env` into the local portal, and `gen-secrets.sh` writes that file (verified: it refuses to overwrite, so the "rotate with `gen-secrets.sh`" in D 9.1 cannot work as stated). The result: production's write token sits in local containers, which `docker inspect` and hosting (Docker socket) can read; or else the two sets of tokens collide. Which file holds production's tokens is left to a builder. | Fix: a separate file in the loop home, mode 0600, for the production tokens; local tokens stay in `.env`.
- C8-4 | Minor | "Outbound traffic disabled" for the staging VM names no mechanism. Once AI code runs it is root in the guest through the Docker socket, so a firewall inside the guest is not enough. Name QEMU `restrict=on` and have WO-17a PASS test that host loopback (10.0.2.2 to n8n and port 8001) is unreachable.
- C8-5 | Minor | `md-deploy restore <backup>`: the argument has no pattern (WO-17b checks only the tag), and extracting the tar stream (paths, links) is unspecified.
- C8-6 | Minor | `prod-check` (D 11.3 step 5) does not check published ports, and no Compose version (2.24 or later, per `CLAUDE.md`) is required on production. An old Compose would publish every port without any check failing.
- C8-7 | Minor | D 9.1 says the write token is used "only after an owner approval or by the owner". D 4.4 restore step 3 calls `/blank` without supervision. Harmless, but the statement is false.

What I verified on the host: `claude --help` (2.1.333) has `--restricted`, `--tools ""`, `--strict-mcp-config`, `dontAsk`, `--json-schema`, `--max-budget-usd` and `--no-session-persistence`. `man sshd_config`/`man sshd` confirm `AllowTcpForwarding local`, `PermitListen none`, `AllowStreamLocalForwarding no`, and `restrict`/`port-forwarding`/`permitopen`. `N8N_LISTEN_ADDRESS` is in the installed `@n8n/config`.

Paths I walked:
- `gate-sandbox` started by the build session itself: step 1 checks `.git` and the git flags; step 3 is skipped. This is fine on its own; the gaps are C8-1 and C8-2.
- Staging order "build, save, hash, copy out, then start containers": holds. Build-time code does run before the hash, but BuildKit isolates it (inference).
- `release.env` and the archive hashes are validated in four places. Fine.

### C9 Privacy and the nine rules
- C9-1 | Minor | `CLAUDE.md` says "done only when `scripts/verify.sh` ends PASS". The loop's gate runs `verify.sh --steps` (PARTIAL-PASS, per WO-01) plus a separate compose step. In substance it is the same, but the conflict is neither named nor ruled.
- C9-2 | Minor | A blanked row keeps `reporter`, an HMAC of the user id that production can recompute while the account exists, together with `created_at` (D 4.1). The notice in D 4.5 says "Deleted feedback is erased from our systems". Name this for counsel or reword the notice.

### C10 Resilience and operation
- **C10-1 | Major | `candidate-failed` has no exit except a timeout.** Unhandled: a burned migration ("needs a person", then what?), an `approval-check` or tip-gate failure, the VM failing to start, and a flaky tip where no single commit fails in step 8. The set stays open and blocks all building (one set at a time). `set-park` sends the same changes back to `approved` and they are rebuilt, and in D 6.2 `approved` cannot be rejected. | Fix: `candidate-failed` → `release-reject` (or `set-park`), plus `change-reject` from `approved`.
- **C10-2 | Major | A supervised `--from-main` release while a loop set is open, or ready as a candidate, is undefined.** The set's branch started from the old `live` (D 10 item 2), and promote checks only the approval hashes (D 7.2). Promoting it silently reverts the supervised release. Only the migration check would catch it, and only when that release added a migration. | Fix: the candidate records `live`; promote refuses if `live` has moved, and the set is rebased or rebuilt.
- C10-3 | Minor | Promote steps 1 (`load`) and 3 (`backup`) have no stated failure outcome, and after step 3 fails, maintenance is still on.
- C10-4 | Minor | D 6.3 sends an interrupted build to `change-retry`, but D 6.2 allows `change-retry` only from the failure states, not from `building`. Cleaning the worktree on retry is not stated.

### C11 Measurement and learning
- C11-1 | Minor | D 12 row 29 says "nothing compares the two clocks", but D 13 "Submit to triaged" and "Class A: submit to alert" subtract the dev machine's clock from production's `created_at`. Also noted, not deducted: the target "approved to staged under 1 h for size S" cannot be met when the candidate alone takes 30 to 60 minutes.

### C12 Executability
- **C12-1 | Major | WO-14 runs alongside WO-07 but needs what WO-07 builds.** WO-14 needs "a local stack with the ops port". The compose pass-through of `MD_OPS_*` and the publishing of `127.0.0.1:8001` are built by WO-07, which is in the same group {05b, 07, 14}, and the dependency is not listed (WO table row WO-14: "05a, 13").
- **C12-2 | Major | Parallel builders share one checkout and one Docker runtime.** Section 1 says "Branch `wo/<order>` from `main`" with no worktree per builder. In {05b, 07, 14} and in {09, 15b}, two orders each bring up stacks with the fixed project `minedefender-phase1` (verified, compose line 36), the same ports and the `:phase1` tags. Section 3 of the routing policy allows parallel work only when ownership permits. | Fix: one worktree per order, and a project name and port offset per order.
- **C12-3 | Major | After WO-03b, no order makes `docker compose build` work.** Compose builds every service with `build: context: . target:` (verified). After WO-03b the Dockerfile needs base-tag arguments and a named vendor context. No order owns adding these to compose, and adding them conflicts with D 11.1 "with no variables set, the rendered configuration must be the same as today". Every later order that brings up a stack depends on this.
- C12-4 | Minor | The FACTS field is missing in WO-05b, 14, 15a, 15b, 17b, 17c, 17d, 18 and 19, and WO-19 also has no FILES, although section 1 says every order gives FACTS.
- C12-5 | Minor | WO-06 cites `backend/site/pb_public/` as "the page template". It holds only `assets/`. The template is `backend/site/pb_hooks/lib/render.js:359-385` (verified).
- C12-6 | Minor | The WO-03b PASS "labels equal those of an online build of the same commit" is ambiguous (which Dockerfile? vendored or not?). Built against the registry instead of the vendored copy, the binaries embed different source paths, so the labels would differ (inference).
- C12-7 | Minor | Oversized orders: WO-16 (about 8 real sessions of up to 1 h each, 11 PASS items), WO-17c and WO-05a are beyond 40 calls. Each can be split at its handover.

Not deducted: WO-16 says "about 30 files" have `#[cfg(test)]`; 39 do, and `store.rs` has 3 of them. That is covered by its "(to verify)" note and fallback. The dependency table omits WO-13 for WO-17a, but the group order covers it.

FACTS I spot-checked and found true: Dockerfile lines 21-22, 74-75, 222-230 and 48/66; `main.rs:16` bind and `lib.rs:211` config; `handlers.rs:983` and `:44`; `error.rs:118`; `store.rs:25`, `:35` and `:406`; `views.rs:49` and `:101`; `site.rs:122`; `migrations.rs:75`; hosting `docker.rs:116`, `tests.rs:1812` and `http.rs:438-452`; `verify.sh:19` and `:77-81`; `smoke.sh:31-32`; `hmac.rs` helpers.

Orders I executed in my head: 03b, 05a, 13, 16, 17b, 17c, 17d, 06, 14. What each order's SPEC references in the design is unambiguous, apart from the findings above.

### Round-2 findings: what is fixed
- **C7:** "Released" for new accounts only, the approval path for linked items, batches while a set is open, two replies, and the reopening conflict: all fixed (verified D 4.2, 6.2, 6.4, 7.1). New problems: C7-1 to C7-3.
- **C8:**
  - The n8n bind address, the pull key's forwards, `release.env` validation, the build-save-hash order and the `loop-register` write-token path are fixed (verified).
  - The build-session files are only partly fixed: the `.git` file, the git flags and the protected paths are handled, but C8-1 and C8-2 are new holes.
- **C9:** the kb note, `backlog.md`, test logs and the propose view's input are all fixed (verified D 9.3, 8.4).
- **C10:** the loop owner `--force`, `promote-failed`/resume, the narrower intent rule and the candidate's trigger and time limit are all fixed.
- **C11:** the time of release approval is now recorded. Fixed.
- **C12:**
  - Fixed: the offline build is owned by WO-03b; WO-14 now depends on WO-05a; groups share no files; WO-17a is split; MODEL and COMMANDS are concrete; the listener file is right.
  - Not fixed in full: cross-order interfaces (C12-1, C12-3); parallel builders now share a checkout and Docker instead (C12-2).

### What I could not check
- Whether Compose acts on `COMPOSE_FILE` and a remote `include` during `config`, and so how much harm C8-2 can do. Inference only.
- Whether `--restricted` stops `CLAUDE.md` from loading. The design itself assumes it loads.
- Whether `Bash(<exact path>)` matches exactly. That is left to WO-13's canary.
- Whether builds are reproducible, which matters for C12-6.

I ran nothing beyond read-only commands, started no session and wrote nothing.
