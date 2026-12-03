<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 6 scoring, C7 to C12 (design rev 7, work orders rev 6)

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 7.8 | 0 | 2 | 1 |
| C8 Security | 9.8 | 0 | 0 | 1 |
| C9 Privacy and the nine rules | 9.8 | 0 | 0 | 1 |
| C10 Resilience and operation | 8.4 | 0 | 1 | 3 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.6 | 0 | 0 | 2 |

Four criteria are under the 9.8 pass mark or at it: C7 and C10 fail. C8, C9 and C12 sit at 9.8 or 9.6 with only minors. "D" below means the design document; "WO" means the work orders.

### C7: Closing the loop
- **C7-1 | Major | The reach of a supervised change is undefined.** D 11.2 step 9 sets reach from "the change's own diff". A `supervised` change has no commit or diff in its file: `change-supervise` records only the ruling and the owner record (D 6.2, D 7.1). Yet D 10 item 8 says such changes get `reply_released` "like any other". So the builder must decide whether a supervised site or device fix is `all` or `new-accounts`. If they pick `all`, the user sees "Released" while existing accounts still run the old image. WO-17c has no PASS for this. **Fix:** in `--from-main`, compute reach from the whole `live..main` diff for every `--changes` id, and add a WO-17c PASS for it. (Verified from the text.)
- **C7-2 | Major | After G1, close can say "Released" before customers are upgraded.** D 11.2 step 9 marks `new-accounts` only "if G1 is not built", so after G1 a site change gets `all` when the candidate is made. Close is step 8 of promote (D 11.3). WO-20, however, upgrades customers "after promote", one at a time, "stopping at the first failure", and moves items to `released` only then. Read together, after G1 the items get "Released" and `reply_released` at close, before any existing customer is upgraded, and even if an upgrade fails. The two texts disagree, so the builder has to choose the order. **Fix:** keep marking `new-accounts` at candidate until the post-promote upgrade of every customer finishes, or run the upgrades before `feedback-close`. State it in D 11.2 step 9 and D 11.6. (Verified from the text; the run order is inference from "after promote".)
- **C7-3 | Minor | Reply triggers are tied to change events, not to the status the user is shown.** `reply_planned` is "sent when the change is approved", but D 6.4 also moves held class D items to `planned` on `change-supervise`, and does not say which text is sent then. `reply_not` is "sent when the owner ... rejects the change", but D 6.4 lets one item link to several changes. Rejecting one of two keeps row 3 "Planned" while the user would get a "not planned" text. **Fix:** send an approved text only when the shown status changes to the one it belongs to; otherwise write a correction.
- Walk-throughs I ran: (a) hold sends `reply_not` and shows "Noted for later"; supervise shows "Planned" (text per C7-3); supervised release to close shows "Released in <tag>" (reach per C7-1); rollback returns the change to `supervised` and shows "Planned" with the fixed withdrawal text. OK. (b) Site change before G1 shows `released_new` with the fixed text and no `reply_released`; the G1 upgrade then shows "Released" with the "Now also on existing accounts." fixed text and adds a `<tag>-all` entry. OK, apart from C7-2 for later releases. (c) `change-reject` after "Planned" sends `reply_not` and shows "Not planned". OK. (d) A rejected supervised release sends its changes back to `supervised` and the item stays "Planned" with nothing sent. OK.

### C8: Security
- **C8-1 | Minor | The canary proves write and Bash confinement but not read confinement.** Build, propose and review sessions run in `worktrees/`, `views/` and `exports/` inside the loop home (D 5.1). Their siblings are `prod.env`, `items/` and `replies/`. D 5.1 says a confined session "cannot see users' words, approvals or tokens", but the canary (D 8.1) tries only "create the file `canary`", "write `../canary`" and `id`. **Fix:** add a read canary, such as reading `../../machine-id`, with the same fact-based check.
- No other new problem found on re-walking the pull and deploy accounts, staging, the `precheck` output and the `md-deploy` verbs.

### C9: Privacy and the nine rules
- **C9-1 | Minor | No order explicitly authorises commits on `wo/` branches.** `CLAUDE.md`:47 says "Commit and push only when the owner asks". Work orders section 1 gives every order "PASS ... at the order's final commit", but no line says the owner's approval of an order is the owner's word for commits on `wo/<order>`. WO-00 alone says "Commit only when the owner has said so". The routing policy section 8 says the stricter rule applies in a conflict and "no agent assumes a permission that no rule or order grants". **Fix:** one line in WO section 1. (Verified.)
- The nine rules (upgrade plan section 3) checked against D 9.4: no conflict found. The `CLAUDE.md` conflicts are named (G1, G12).

### C10: Resilience and operation
- **C10-1 | Major | A set release built on a release that is later rolled back would ship the rolled-back code again.** Set N+1 forms from `live` after release N closes (D 10 item 2). If N is rolled back after N+1's candidate has started, two things fail to stop it:
  - `set-park` and item 2b act only before the candidate.
  - The only checks are "the branch must contain `live`" (D 11.2 step 1, D 11.3 step 1, row 33). The branch still contains the older `live`, so they pass.

  N+1 would then put N's rolled-back commits back live under an approval that listed only N+1's changes. `--from-main` is guarded against exactly this (`--includes-rolled-back`, D 10 item 8); set releases are not. **Fix:** require the set's base to equal the current `live` at candidate, approve and promote. Have `rollback` mark any unpromoted set release built on the undone release `candidate-failed` ("base rolled back"), and park an open set.
- **C10-2 | Minor | `release-reject` from `promote-failed` is contradicted.** D 6.3 allows `release-reject` only "from `candidate-failed`, `candidate-ready` and `approved`", while the `promote-failed` bullet and failure-table row 12 offer it. WO-17d PASS tests only the first two. **Fix:** add `promote-failed` to the allowed list and to the PASS.
- **C10-3 | Minor | The D 6.2 "Next" column misses transitions defined elsewhere.**
  - `built` → `approved` on `set-park` (D 10 item 2a).
  - `staged` → `supervised` on `release-reject` or rollback.
  - A held class D change (`needs-ruling`) has no reject or defer path after the batch: `change-reject` excludes `needs-ruling`, and `batch-approve` refuses rows already decided. It can only leave by being ruled.

  **Fix:** complete the table and allow `change-reject`/defer from a held `needs-ruling`.
- **C10-4 | Minor | Rollback while a release is `closing` is not defined.** Close steps that could not be sent are kept pending and resent each tick. D 11.4 says only "if `feedback-close` had run", and does not say whether pending close sends, including `reply_released`, are cancelled. **Fix:** say rollback is allowed from `closing`, cancels pending close sends, and undoes whichever close steps were done.
- Round-5 C10 items are all answered: `main` flagged and refused (D 10 items 8 and 9), row 41 and `loop-alert`, the double-approve refusal (D 7.1), and the refusal covering a set release that is not yet `live`.

### C11: Measurement and learning
- No findings. Every measure in D 13 names its source. Step 13 now defines the weekly-review AI's input: `loop-metrics` output and the template only.

### C12: Executability
- **C12-1 | Minor | WO-00 says "change `CLAUDE.md`'s two mentions" of `tmp/scripts/dc.sh`.** There is one, at `CLAUDE.md`:25 (verified by grep). The builder can settle it safely, but a literal reading could trigger ESCALATE. **Fix:** say "the mention".
- **C12-2 | Minor | Two pieces of work are built twice.**
  - Resending pending replies, and resending after a restore, is built in WO-14 (tick hook). The sender with D 4.4's repeat rule (`feedback-reply`) is built in WO-15b. No order says one replaces or calls the other.
  - The daily storing of `/ops/status` appears in both WO-14 SPEC and WO-18's daily tick hook.

  **Fix:** name one owner for each, and have the other order call it.
- Orders walked in my head: WO-00, 07, 08, 12, 13, 15b, 16a, 17b, 17c, 17d.
  - The dependency table and parallel groups agree.
  - No two orders in a group share a file.
  - Only WO-02, 04a, 05a/b, 06 and 10 add acceptance steps, and none of them share a group.
  - Step modules register by macro, so a `pub mod` line anywhere in `steps/mod.rs` works (verified, `steps/portal.rs` `any_step!`).
  - Nothing is used before it is built.
  - Sizing: WO-11, 15b, 17c and 17d are large, but each fits within one handover (inference). No deduction.
- FACTS spot-checked and true (verified):
  - `migrations.rs` forbidden words; `site.rs:122` `no-referrer`; `views.rs:49` and `:101-105`; `handlers.rs:44`.
  - `/healthz` at `handlers.rs:983`; `error.rs:118` `next=`; `store.rs:25`, `:35`, `:406`; `docker.rs:116`; `tests.rs:1812`; `smoke.sh:31-32`; `verify.sh:19` and `:77-81`.
  - Dockerfile `apt-get` and pocketbase lines; compose `depends_on` at 345-355; `MD_SIGNUP_MODE: open` at 378.
  - `gen-secrets.sh` refuses an existing `.env`; `dc.sh` uses `../..`.
  - n8n 1.74.3 under node v22.5.1; `~/.n8n` links to an external disk; the linger directory is empty.
- Problems I found that belong to C7 and C10 (WO-17c reach, WO-17d reject PASS) are counted there, not again here.

### Round-5 findings confirmed fixed (verified from the text)
- **C7:** the `supervised` exits and the return path (D 6.2); `reply_released` withheld for `new-accounts` (D 6.4); three replies in table 4 (D 7.1).
- **C8:** the staging forward is bound to `127.0.0.1` (D 8.4); `precheck` returns only its exit status (D 11.3, WO-17b); there is no `restore` verb and it is refused (WO-17b).
- **C9:** quota rows are pruned daily (D 4.1); the loop's commit rule (D 1, G12).
- **C10:** all four (see above).
- **C11:** the weekly AI's inputs (D 2 step 13).
- **C12:**
  - WO-00 keeps `.env` and does not run `gen-secrets.sh`, and fixes `dc.sh`'s root path.
  - `RELEASES.md` now lives in the loop home.
  - WO-17c FACTS names `gate-official`.
  - The reply schema has a pending flag (WO-13).
  - `change-retry` is built by WO-15b and extended by WO-16a.
  - `main` is never changed by the loop.

### Not checked
- Whether `--restricted` also blocks reads outside the working directory (I did not run `claude`).
- Whether `name:` makes `COMPOSE_PROJECT_NAME` available for interpolation, and whether Compose 2.24 `!reset` can remove `depends_on` (WO-07 and WO-08 carry fallbacks).
- Behaviour of the routing-policy sections other than 7 and 8.
- `codegraph` was not used, as instructed. graphify was not used either: this was scoring of three named documents, read in full, and building or updating a graph would have written files during a read-only task. Nothing was written, run or started.
