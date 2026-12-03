<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 4 scoring of C7 to C12 (design rev 5, work orders rev 4)

All six criteria fail the 9.8 pass mark. C12 is lowest at 7.2 and C8 is next at 7.8. No blockers.

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 7.6 | 0 | 2 | 2 |
| C8 Security | 7.8 | 0 | 2 | 1 |
| C9 Privacy and the nine rules | 9.8 | 0 | 0 | 1 |
| C10 Resilience and operation | 8.4 | 0 | 1 | 3 |
| C11 Measurement and learning | 9.8 | 0 | 0 | 1 |
| C12 Executability | 7.2 | 0 | 2 | 4 |

Tool note: the op rules say to use CodeGraph and Graphify first. I used neither: the task said codegraph hangs on this host, and the plan files are short Markdown. I used Read, grep and sed. I wrote nothing.

### C7 Closing the loop
- **C7-1 | Major | An item whose linked change is back in `proposed` after an owner decision has no status.**
  - This happens to a class C item picked with `--backlog`, before its batch is approved. It also happens to a held class D item after `--ruling` moves its change `needs-ruling` → `proposed`.
  - None of the rows of D 6.4 applies. Row 1 needs "owner has decided nothing". Row 2 needs "no linked change" or `needs-ruling`. Rows 3 to 7 never list `proposed`.
  - D 6.4 also says a closed `later` item reopens "in two cases only": rollback and `--backlog`. The ruled class D path, `later` → `planned`, is a third case.
  - Evidence: D 6.4 table and the reopen bullet; D 6.2 `needs-ruling` row. WO §1 ESCALATE makes "design silent on something a user can observe" a stop, so the builder cannot settle it alone. (verified)
  - Fix: add a row "linked change `proposed` after an owner decision: keep the last sent status", and name ruled class D as a third reopen case.
- **C7-2 | Major | A class D change that needs a protected path, `contracts/`, or a changed test can never close its items.**
  - Class D covers exactly these changes (D 6.1).
  - The loop cannot build them: the brief check refuses protected paths (D 7.1), tree-check refuses them (D 8.2, 8.5), and a changed test is refused too (D 10 item 6).
  - The only route is a supervised release (D 10 item 8). That route carries `--notes` only and no changes. `feedback-close` replies only to items linked to the set's changes (D 11.3 step 8).
  - Result: the user stays at "Noted for later" after the fix is live and never sees the release that answered them. (verified by reading)
  - Fix: let `release candidate --from-main` take ruled changes marked `supervised`, so close sends `reply_released` and the tag.
- **C7-3 | Minor | The design and WO-15b disagree on what happens when a change is rejected after "Planned" was sent.**
  - D 6.4: `reply_not` is "sent when the owner defers, rejects or holds".
  - WO-15b PASS: such a change "writes a correction and sends nothing".
  - Fix: say which applies to `change-reject` after "Planned" was sent.
- **C7-4 | Minor | It is unclear which items move to `released` after the G1 upgrade, and when.**
  - WO-20 says "stopping at the first failure; then set reach to `all`". It does not say reach changes only after every customer is upgraded.
  - It does not say whether items of earlier releases that are still `released_new` move too.
  - It does not say which tag `released` shows: `<tag>` or `<tag>-all` (D 11.6, D 4.2).
- Stories walked:
  - Rejected at approval: `declined` plus approved `reply_not`. OK.
  - Deferred: `later`. OK.
  - Two items on one change rolled back after close: `planned` with the fixed text, entry withdrawn. OK.
  - Site-image change: "Released for new accounts" with the note suffix, later "Now also on existing accounts." (fixed text). OK apart from C7-4.
  - Class C pick: the gap in C7-1.

### C8 Security
- **C8-1 | Major | A build session's mid-work `gate-sandbox` call runs git on the worktree before the `.git` pointer is checked.**
  - D 8.3 step 1 builds the copy list "from git with the flags of 8.2". Those flags only neutralise `core.fsmonitor` and hooks.
  - The `.git` byte check (D 8.2 item 1) runs only in tree-check, after the session ends. D 8.3 only requires "a worktree under the loop home".
  - A session that rewrites `.git` to point at a git directory it wrote controls the config git reads. If the list comes from `git status` or `add`, a `filter.<x>.clean` driver selected by `.gitattributes` would run as the owner on the development machine. That contradicts the layout rule in D 3.
  - Inference: whether the session's Write tool may write `.git`, and which git command is used, are both unchecked. WO-11 PASS tests the edited `.git` only through tree-check.
  - Fix: `gate-sandbox` does the `.git` byte check first and calls git with an explicit `--git-dir`/`--work-tree` taken from the loop's own record.
- **C8-2 | Major | AI-written code can reach the verdicts the loop trusts.**
  - The per-set build-cache volume (D 8.3 step 2, not read-only) is mounted both into runs a session starts and into `change-build`'s official run. Test code from a mid-work run can plant artifacts with matching fingerprints in `target/`. The official run then reuses them for crates it does not rebuild. So "only change-build's own run counts" does not isolate the official verdict.
  - `verify.sh` writes its verdict under `$ROOT/tmp/verify` (verified: `scripts/verify.sh:13-17`), inside the read-write export where the tests run as the same uid. So `tests.json` and the step-4 test-list comparison rest on output the tested code can rewrite.
  - Same pattern in staging: hosting mounts the Docker socket (verified: `docker-compose.yml:342`), so AI-written hosting code is root in the VM and can rewrite the staging verdict.
  - Fix: no shared cache between session-started and official runs (or a read-only cache for session runs). Write verdicts and test lists outside anything the tested code can write, from the container's own output stream. State the staging-verdict trust limit in D 8.6.
- **C8-3 | Minor | D 9.1 understates what the pull does with the write token.**
  - D 9.1 says the pull uses it "only to repeat a user's own deletion after a restore".
  - D 4.4 Restore step 4 and WO-14 PASS also re-send statuses and replies after a restore.
- Verified on this host:
  - `claude --help` has `--restricted` (removes the tools that run code unless `--tools` names them, ignores settings files), `--tools`, `--strict-mcp-config` and `--max-budget-usd`.
  - The QEMU man page: `restrict=on` isolates the guest from the host and the outside, except explicit forwards.
  - `man sshd_config` has `PermitListen`, `PermitOpen` and `AllowStreamLocalForwarding`.
  - `.gitignore` covers `target/`, `tmp/`, `*.db`, `.env`.
- Checked and found acceptable:
  - Review and propose sessions read only.
  - Staging order: archives are saved before any container starts.
  - `md-deploy` inputs: hash-checked archives, `release.env` validation, tar rules.
  - Compose files are protected paths.
  - `docker compose config` runs on an untouched export with an empty environment.

### C9 Privacy and the nine rules
- **C9-1 | Minor | The approval record may hold reply text.**
  - D 7.1: the approval record holds "what the owner changed (class, area, grouping, brief, reply)".
  - D 9.3: "`approvals/*.json` hold no text" and they are not scrubbed. An edited reply would survive the user's deletion.
  - Fix: record only which fields changed.

### C10 Resilience and operation
- **C10-1 | Major | A failed nightly backup has no defined outcome.**
  - Nightly production backup and `loop-backup` (D 11.5, D 5.3) appear in no D 12 row and raise no notice. A silent failure undoes the 30-day guarantee.
- **C10-2 | Minor | A `feedback-close` failure after a successful deploy has no state.**
  - Example: ops route unreachable. D 6.3 covers `promote-failed` only "before close". This is not a crash, so D 12 row 14 may not apply.
- **C10-3 | Minor | No lock is stated between owner commands and `loop-tick`.**
  - `batch-approve`, `change-retry`, `set-park` and `release-*` can write the same change, set and release files as a tick (D 5.3 lock covers ticks only).
- **C10-4 | Minor | A review whose output fails its schema has no outcome.**
  - D 6.2 `built` lists only a limit stop as `session-failed`.

### C11 Measurement and learning
- **C11-1 | Minor | "Items per active user per week" uses `active_users_7d`, which the loop never stores.**
  - It exists only live in `/ops/status`. WO-14 records the clock offset per pull, not this number, so D 13's "from records the loop already keeps" does not hold for it.

### C12 Executability
- **C12-1 | Major | No order builds the full `loop-status`.**
  - D 6.4 requires it to list every open item, change, set and release with age, interrupted intents, holds, "session limits not in force", over-limit waits and "main needs a merge".
  - WO-12 builds a stub (PASS: "nothing open") with SPEC D 5.1 to 5.3 only.
  - `scripts/loop-status.sh` is in no later order's FILES, and no status hook mechanism exists (verified by grep: it appears only in WO-12 and WO-18 PASS). WO-16a PASS still expects "shown as interrupted".
- **C12-2 | Major | No mechanism or order copies production backups to the development machine.**
  - D 11.5 says backups are "copied to the development machine", and D 8.4 sends "the backup of production's databases" into staging.
  - `md-deploy` (D 9.1, WO-17b) has a fixed verb list and "refuses any other verb", with no verb that sends a backup out. `md-pull` can only forward 127.0.0.1:8001.
  - A new privileged way for data to leave production is left to a builder (WO-21). This also affects C6.
- **C12-3 | Minor | The port offset is unspecified.**
  - Common fields and WO-14 FACTS assume compose ports are offset per stack. WO-07 SPEC publishes the ops port on fixed `127.0.0.1:8001` and gives the offset only to the three scripts.
  - Compose interpolation has no arithmetic, so the mechanism (per-port variables) must be chosen by the builder.
- **C12-4 | Minor | `tmp/scripts/dc.sh` is git-ignored, but the orders depend on it.**
  - It is ignored (`tmp/` in `.gitignore`, verified), so it is absent from every `~/md-wo/<order>` worktree.
  - WO-03b changes it (sets `MD_VENDOR_DIR`) without listing it in FILES. Every order says "Compose only through `tmp/scripts/dc.sh`".
- **C12-5 | Minor | Nothing runs propose from the 07:00 schedule.**
  - n8n runs `loop-tick --propose` (WO-12), but no order wires that flag to `feedback-propose`. WO-15a has no tick hook, and WO-12's hooks take no arguments.
- **C12-6 | Minor | How non-session callers invoke `gate-sandbox` is unspecified.**
  - It takes no arguments, so how it tells `change-build`'s call from a session's (D 8.3 step 1) is undefined.
  - The `--from-main` candidate's "gate on the branch tip" (D 11.2 step 1) has no worktree under the loop home, which `gate-sandbox` requires.
- Dependency table and parallel groups: walked every order.
  - Every dependency lands in an earlier group.
  - No two orders in a group share a file.
  - Only one stack-raising order per group before WO-07.
  - Orders that add acceptance-step files are never in the same group.
- FACTS spot-checked and true (verified):
  - Dockerfile network lines 21-22, 74-75, 222-230, 42-48, 66.
  - `handlers.rs:983` and `:44`; `error.rs:118`; `store.rs:25`, `:35`, `:406`.
  - `views.rs:49` and `:101-105`; `site.rs:122`; `migrations.rs:75-90`.
  - `docker.rs:116`; `tests.rs:1812`; `http.rs:438`.
  - `smoke.sh:31-32`; compose lines 317, 321 and 345.
  - `render.js` `indexPage` at about lines 358-384 (the citation says 359-385).
- The device image includes only `md-localdefender` (plus its assets) and `md-core`, so the reach rule in D 11.2 step 9 is complete (verified).
- Sizing: WO-11 and WO-17c are large but not clearly beyond one handover. No deduction.

### Round-3 findings confirmed fixed
- **C7, all six:**
  - Rejected or deferred changes now reach `declined` or `later`.
  - Class D has `--hold`, `--defer` and `--reject`.
  - Notes for new-accounts-only fixes carry their suffix.
  - Reach is defined in 11.2 step 9.
  - WO-20 now uses fixed texts.
  - Picking a class C item now has a command, `--backlog`.
  - The new gaps came in with these fixes (C7-1, C7-2).
- **C8:**
  - Worktree interpretation now goes through exports.
  - Ignored files are now checked.
  - Production tokens are kept apart from `.env`.
  - The staging network is named (`restrict=on`).
  - `md-deploy` tar extraction and backup names are specified.
  - `prod-check` checks published ports, and `md-deploy` checks the Compose version before every `up`.
  - The write-token statement is still partly inaccurate (C8-3).
- **C9:** the `CLAUDE.md` gate wording is fixed (WO-11, G12). The notice now says a coded marker is kept.
- **C10:** candidate-failed now has an exit (`release resume`, `release-reject`). A supervised release while a set is open parks the set (2b, 8). Load or backup failure ends in `promote-failed` (row 34). An interrupted build or review is retried with `change-retry`.
- **C11:** clocks are now compared by an offset measured at each pull (row 29).
- **C12:**
  - WO-14 now comes after WO-07.
  - Each builder has its own worktree and compose project.
  - WO-03b now makes `dc.sh build` work.
  - Missing FACTS are covered by the common rule.
  - The site template is correct (`render.js`).
  - WO-03b PASS is clarified.

### Not checked
- Whether Claude Code's Write tool may overwrite a worktree's `.git` file in `dontAsk` mode, and which git command the copy list will use (C8-1 is inference on both).
- Whether git runs clean filters in the exact command chosen.
- Section 3 (nine rules) of the upgrade plan was only skimmed.
- No session, VM, Docker command or script was run.
