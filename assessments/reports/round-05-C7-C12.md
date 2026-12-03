<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 5 scoring: C7 to C12 (design rev 6, work orders rev 5)

None of my six criteria reaches the 9.8 pass mark except C11. I found no blockers. Five majors, all evidence-based: two in C7, one in C10, two in C12.

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 7.8 | 0 | 2 | 1 |
| C8 Security | 9.4 | 0 | 0 | 3 |
| C9 Privacy and nine rules | 9.6 | 0 | 0 | 2 |
| C10 Resilience and operation | 8.4 | 0 | 1 | 3 |
| C11 Measurement | 9.8 | 0 | 0 | 1 |
| C12 Executability | 7.2 | 0 | 2 | 4 |

"V" = verified against the text, code or host. "I" = inference.

### C7
- **C7-1 | Major | A `supervised` change has no way out except `staged`, and a failed supervised path sends it to the AI build queue.**
  - Evidence (V): D 6.2's `supervised` row allows only `staged`. The owner cannot defer or reject a supervised change, so its items stay "Planned" for good.
  - D 6.3 `release-reject` acts only on "the set's" `staged` and `reviewed` changes. A `--from-main` release has no set, so a rejected supervised release leaves its changes `staged` with no rule.
  - After a rollback, a supervised change becomes `rolled-back`. `change-retry` then moves it to `approved`, which is the AI build queue (D 6.2 last rows). Its brief names protected paths and was never approved for building.
  - Fix: let a supervised change go `supervised` → `deferred`/`rejected` (owner). Make `withdrawn`/`rolled-back` of a supervised change return to `supervised`, never `approved`. Apply `release-reject` to `--from-main` releases too.
- **C7-2 | Major | `reply_released` is sent at close even when reach is `new-accounts`.** That tells existing-account users a fix is live when it is not for them.
  - Evidence (V): D 6.4 says "reply_released, sent at close". D 11.3 step 8 sends "each linked item its status and reply_released".
  - Reach is only set at candidate time (D 11.2 step 9), after the owner approved the replies in the batch (D 7.1).
  - Every reporter already has an account, so for a device or site fix the reply reaches exactly the users who do not have it yet. The status words are truthful; the approved reply may not be. The rubric's "10" forbids this.
  - Fix: at close, send `reply_released` only when the derived status is `released`. For `released_new`, send only the fixed status. Send `reply_released` with "Now also on existing accounts." at the G1 upgrade.
- **C7-3 | Minor | Table 4 says "the reply for each item" (D 7.1), but D 6.4 and WO-13 require three approved replies per linked item.**
  - This decides whether `change-supervise` → "Planned" (WO-15b PASS) sends a reply or writes a correction (V).
  - Fix: say table 4 carries all three replies.
- **Stories traced (V):**
  - Class D, held → `later` with `reply_not`. Ruled and supervised → "Planned" with `reply_planned`. Released via `--changes` → "Released in tag" with `reply_released`, notes owner-written and hashed. OK apart from C7-1 and C7-3.
  - `change-reject` after "Planned" → row 7 "Not planned" with `reply_not`. OK.
  - Site-image change → `released_new`, then G1 → `released` with the fixed text and a `<tag>-all` entry. OK apart from C7-2.
  - Class C backlog pick → row 8 keeps "Noted for later". Deferred → row 6 `later` with `reply_not`. OK.

### C8
I walked every place AI-written bytes run before release approval (I unless marked V):
- Build worktree: Edit/Write only. Gate-sandbox copies with no git. The `.git` check happens before any git call.
- `claude --help` (V): `--restricted` "ignores user, project and local settings files" and only a person may approve writes to settings, git and tool-configuration files. So a session cannot grant itself Bash by writing `.claude/` files, and cannot rewrite `.git`.
- Gate container: no network, no socket, `verify.sh` read-only, cache copied from the base and discarded.
- No proc-macro crate in the workspace and `build.rs` is protected (V), so no AI code runs during cargo or image builds. Staging archives are saved before any container starts.
- Review session: in an export, read-only, with project settings ignored.

The stated residuals (deceptive test output, staging verdict via the hosting socket, AI code reaching production after approval) are named with their defences. I do not deduct for them. The `md-pull` and `md-deploy` sshd options exist in `man sshd`/`sshd_config` (V).
- **C8-1 | Minor | The staging machine's SSH forward has no host address.** QEMU `hostfwd` with no address listens on all interfaces (I, QEMU default). That would be an inbound port on the development machine, against D 3.
  - Fix: `hostfwd=tcp:127.0.0.1:<p>-:22`, and add it to WO-17a PASS.
- **C8-2 | Minor | `precheck` runs `docker compose config` with production's env file (D 11.3 step 1) and does not say `--quiet`.** Without it the rendered secrets go to stdout, back over SSH, into the job log in `log/` (D 5.3). (I)
  - Fix: require `--quiet`; only the exit status returns.
- **C8-3 | Minor | WO-17b gives the deploy account a `restore <backup>` verb.** The design defines no such verb on production, nor which project it restores into. Least power is undefined for a data-destroying verb.
  - Fix: restore into a new project only, or require the owner to run it on the host.

### C9
- **C9-1 | Minor | `feedback_quota` (user_id, day, n) is never pruned and survives deletion (D 4.1).** The notice (D 4.5) says that after deletion only a coded marker is kept.
  - Fix: delete quota rows older than today's UTC date, or reword the notice.
- **C9-2 | Minor | CLAUDE.md says "Commit and push only when the owner asks".** The loop commits on set branches and moves/fast-forwards branches by itself (D 10 items 3, 9). The design never states that batch and release approval are that instruction, and G12 does not list it (V).
  - Fix: one sentence plus a G12 entry.

### C10
- **C10-1 | Major | Row 27 (rollback after close) leaves `main` holding the rolled-back commits.**
  - Evidence (V): close fast-forwards `main` (D 10 item 9). "A rollback ... never touches main" (same item). A `--from-main` release only requires that `main` contain `live` (item 8).
  - So the next supervised release ships the withdrawn code again without its changes being named. This could also be scored under C6.
  - Fix: a rollback after close records the withdrawn commits. `--from-main` refuses unless `main` reverts them, or the owner names them.
- **C10-2 | Minor | A tick that fails every run (bug, missing tool, bad file) raises no notice.** Only "production unreachable" does (row 2), and n8n saves no execution data (D 3, 5.2).
  - Fix: a notice after N consecutive failed ticks.
- **C10-3 | Minor | Running `batch-approve` twice on the same batch is undefined.** It could re-decide terminal rows. "Every step is safe to repeat" (V).
  - Fix: refuse rows already decided.
- **C10-4 | Minor | Item 8 refuses a supervised candidate only while a set's candidate is "running or waiting for approval".** A set release already `approved` but not yet promoted is not covered.
  - After a supervised release moves `live`, that release's promote is refused (D 11.3 step 1). `set-park` (2a) does not cover `staged` changes, and `release-reject` from `approved` is not listed.
  - Fix: refuse while any set release is not `live` or `rejected`.

Round-4 C10 findings are fixed: rows 36, 37, 38 and the `built` row in D 6.2.

### C11
- **C11-1 | Minor | The weekly review is "Owner and AI" (D 2 step 13), but the AI's inputs and limits are not defined.** It is none of the D 8.1 sessions, and WO-18 makes only a template.
  - Fix: the AI receives only `loop-metrics` output and the template.
- All measures have a source. `active_users_7d` is stored daily (D 5.3). Fixed.

### C12
Orders traced in my head: WO-00, 07, 11, 12, 15b, 17b, 17c, 17d, 14 and 16a.
- Dependency table against the parallel groups: consistent. No shared files within a group.
- Stack-up rule: holds. Port offsets differ by at least 200 within each group.
- FACTS spot-checked and true (V): `docker.rs:116`, `tests.rs:1812`, `migrations.rs:75-90`, `store.rs:25/35/404-428`, `handlers.rs:44/983`, `error.rs:118`, `site.rs:122`, `verify.sh:13-19/77-81`, `smoke.sh:31-32`, compose `:345-355`, Dockerfile apt/cargo/pocketbase lines, `constant_time_eq`/`hmac_sha3_256_hex` in `hmac.rs`, `steps/mod.rs` `pub mod` lines.
- No order is clearly beyond one handover.
- **C12-1 | Major | WO-00's instructions contradict the code.** It copies the repository including `.env`, which exists (V, mode 777 on fuseblk), then runs `scripts/gen-secrets.sh`. That script refuses when `.env` exists (`gen-secrets.sh:3,7-9`).
  - The compose project name is fixed (`docker-compose.yml:36`), so the new path reuses the same volumes. The builder must choose between regenerating secrets over existing data and keeping the old file.
  - Also, `dc.sh` finds the repository root as `$(dirname $0)/../..`, which breaks after the move to `scripts/`.
  - Fix: keep `.env`, `chmod 600`, drop the gen-secrets step, and fix the `cd` in `dc.sh`.
- **C12-2 | Major | `RELEASES.md` is a new repository file (WO-17d FILES), appended by `feedback-close` after deploy (D 11.3 step 8).**
  - Committing it would move `live` off the production commit (D 10 item 1). Not committing it leaves a dirty tree, which `loop-install` refuses (WO-12). Either way it touches "commit only on the owner's word".
  - Nothing says where it lives or who commits it. That is a design decision left to the builder.
  - Fix: keep it in the loop home, or have the candidate commit it.
- **C12-3 | Minor | WO-17c FACTS name `gate-sandbox` for the candidate.** D 8.3 and D 11.2 step 1 require `gate-official`.
- **C12-4 | Minor | No schema exists for `replies/` or pending sends.** WO-13's list and D 5.1 omit it, but DEFAULTS requires one. WO-14 resends replies (restore step 4) before WO-15b creates them.
- **C12-5 | Minor | `change-retry` is built in WO-15b, but rebuilding in place needs WO-16a's sets.** WO-16a's FILES omit `scripts/change-retry.sh`.
- **C12-6 | Minor | Close "fast-forwards main" (D 10 item 9) without saying how.** It is unclear how to do so without changing the owner's checked-out working tree.

### Round-4 findings confirmed fixed (V, by text)
- **C7:** row 8 and the reopen cases; `supervised` and `--changes`; `reply_not` with `change-reject`; G1 move in D 11.6.
- **C8:** `gate-sandbox` runs no git; the cache is copied from the base and discarded; the verdict is written outside the export; the hosting-socket residual is stated in 8.6; the write-token statement is corrected in 9.1.
- **C9:** the approval record holds field names only.
- **C10:** all four.
- **C11:** `active_users_7d` is stored.
- **C12:** `status.d` and the Status rule; `fetch-backup`; port variables; `dc.sh` moved (but see C12-1); the propose hook in WO-15a; `gate-official` for scripts.

### Not checked
- I did not start a session, VM or container, so these are unchecked:
  - whether QEMU's default `hostfwd` binds all interfaces here;
  - whether `--restricted` refuses settings writes in `dontAsk` mode in practice;
  - Claude Code's matching of an exact Bash rule against environment-variable prefixes and redirections;
  - whether `COMPOSE_PROJECT_NAME` interpolates;
  - the git behaviour of a nested `.git` inside a worktree.
- I did not read `contracts/` or the nine-rules file in full; I relied on D 9.4 and CLAUDE.md for them.
- `codegraph` and `graphify` were not used: `codegraph` hangs on this host (as instructed), and the task names exact files, so I read them directly.
