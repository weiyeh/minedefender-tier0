<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 25 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 10.0 | 0 | 0 | 0 |
| C6 Release | 9.8 | 0 | 0 | 1 |

All six criteria reach the 9.8 pass mark. I read the whole design (rev 26), the rubric (sections 1 to 3), work orders section 1 and WO-05b, 08, 10, 17b, 17d and 17e, and checked claims against the code.

### C1 to C5: no findings
- The sections behind these criteria (4.1 to 4.5, 6, 7, 8, 10) are not touched by the rev 26 answers (section 34 lists only C6, C10 and C12). No new conflict with the maintenance changes. (inference, from section 34 and from reading the text; I had no earlier revision to diff against)
- I spot-checked these "(checked)" claims and they hold (verified):
  - `check_csrf` is at handlers.rs:44; `verify_state` :609; `onboarding_next` :649; `switch_toggle` :717; `notice_action` :742.
  - `layout` (views.rs:49) has 30 callers (31 matches minus the definition). `error_page` takes no state (views.rs:101).
  - Portal migrations run 1 to 6 (store.rs:162-167), so 7 is the next free number.
  - The store is one SQLite connection behind a mutex (`Arc<Mutex<Connection>>`, store.rs:407), as D 4.4 "cursor" relies on.
  - The migration runner rejects DROP, DELETE, RENAME and TRUNCATE (md-core migrations.rs:75). The design names only two of these words; that is true and does not matter.
  - The runner loops over the migrations it knows and ignores unknown applied versions (migrations.rs:124-152). This supports the backward-check premise in 11.2 step 7.
  - `#[cfg(test)]` appears 42 times in 39 files.
  - `Referrer-Policy: no-referrer` is set in site.rs:122. `sessions.created_at` and `subscriptions.activated_at` exist. The portal binds one listener (main.rs:17).

### C6 findings

**C6-1 | Minor | When the portal could not be reached at `maintenance on`, the portal that later starts runs with its own maintenance flag off, while hosting's flag is on.**

Two cases (D 11.3 step 2, D 11.4):
- An owner-started rollback of a release whose new portal is down. The flag in `feedback_meta` was never set, because the portal did not answer. The rollback brings services up in reverse order, so the base portal starts first, with the flag still off, before `check` and the final `maintenance off`.
- A `--hosting-down` promote while the portal is down. At step 4 the new portal starts with the flag off.

In both windows `/signup` and `/activate` are open. `/activate` reaches hosting and gets 503 `maintenance`. Today the portal maps only `at_capacity` and `no_ports` to its "full" page (handlers.rs:536-542); any other error, including `maintenance`, becomes a generic error page (`Err(e) => return Err(e.into())`, :542).

Why this is a minor and not a major:
- Nothing is started, because hosting refuses.
- The container row is written only after provisioning succeeds (:544), so nothing is stored and the customer can simply try again.
- Row 22 (hosting replaced mid-operation) still holds.
- So no data is lost and nothing is stranded. What is missing is the defined experience: D 4.4 promises "Back in a few minutes".

Note: when the base portal starts with an older flag value, the final `md-deploy maintenance off` still resolves it consistently, because `off` sets both stores to off.

Smallest fix: after the portal service has been brought up (in promote step 4 and in the rollback), run `md-deploy maintenance on` again. It is safe to repeat. Then run `check`. Alternatively, state the window as a limit. (verified in code; window length is inference)

### Press points (a) to (e)
**(a) Two writers of the maintenance flag.** `md-deploy` tells hosting directly, then the portal; the portal's route tells hosting again, and repeating is harmless.
- Both up: both stores are set on, then off.
- Portal down at `on`: only `hosting.db` is set. A stopped promote's `off` clears it. Only the C6-1 window is undefined.
- Hosting down: the portal flag is set through `hosting_down: true` (WO-17b PASS requires this), and `off` clears it the same way. `hosting.db` keeps its earlier value.
- Both down: nothing changes. A rollback goes through anyway. `check` requires both services up before the final `off` clears both stores.

No contradiction, apart from C6-1. (verified in text)

Wording observation, not deducted: D 4.4 says the `hosting_down` form happens "in a rollback or in a promote ... with `--hosting-down`". It also happens in a plain promote that then stops: `md-deploy` takes only `on` or `off` (D 9.1) and cannot know the context. WO-17b's PASS fixes the behaviour, and the end state is the same either way.

**(b) Other callers of `POST /ops/maintenance`.** Only `md-deploy` on production. 11.3 step 2 and 11.4 name `md-deploy maintenance on/off`.
- The plain "maintenance off" lines (11.3 steps 3 and 6, baseline `release-reject`) do not name a mechanism. Read with step 2 they plainly mean the same verb.
- The D 9.1 write-token row ("maintenance") is consistent: `md-deploy` uses production's own copy of the token from `/opt/minedefender/env`. (verified in text)

**(c) A release that breaks both services, or the database so that neither portal starts.** The rollback's `check` fails, giving row 13 (`rollback-stopped`, the owner decides) and the hand restore of the pre-deploy backup (11.4). This is a stated limit already accepted in earlier rounds. Not a deduction.

**(d) `prod-check` with the portal down.** It needs `/ops/status`, `GET /` and so on, so it fails, which triggers the automatic rollback (11.3 step 7). Consistent.

**(e) PASS lines.**
- WO-17b: `maintenance on` with the portal stopped, and with hosting stopped.
- WO-17d: promote stops when either service is unreachable; `--hosting-down` goes on with a services-only backup.
- WO-17e: new hosting unhealthy, and new portal not starting, each roll back and log what was unreachable.

All match the design. None tests the C6-1 window, or `off` with one service down.

Cross-scope notes for the C7 to C13 reviewer (not deducted here):
- WO-17b's FACTS line does not list WO-05b (`hosting_down` body) or WO-10 (`/v1/maintenance`), although its `maintenance` verb calls both. Its "Depends on" column (08, 09) does not reach 05b either; only the parallel-group order puts 05b first. (C12)
- WO-08 does not say explicitly that hosting is published on `127.0.0.1:8104` in the production file. D 11.3 step 2 ("its loopback address") and the local override (docker-compose.local.yml:30) imply it.
- Under `--hosting-down` with only the portal down, the backup is still services-only. That is defined, though the reason the design gives ("hosting, which is down") is not true in that case.

### Round-24 findings
- C6 MAJOR (a release that breaks the portal): **fixed** (verified in text). Answered in D 11.3 step 2, 11.4, 4.4 maintenance row, 9.1 `on`/`off`, row 46, and WO-17b/17d/17e. One residual minor is the new C6-1.
- C6 minor (tag of the release's plain name): **fixed** (verified). D 10 item 7 now says "named by the release's tag (not its plain name)"; WO-17c PASS matches.
- C1 to C5 at 10.0: re-confirmed (verified by reading and spot checks above).

### What I could not check
- Rev 25 against rev 26: there is no git history and no earlier copy, so I read rev 26 as a whole.
- Hosting's route authentication and whether `md-deploy` can read `MD_HOSTING_TOKEN`: inference from compose (`MD_HOSTING_TOKEN`, docker-compose.yml:306) and the D 11.1 environment file.
- Nothing was run; read-only throughout. Op-rules fallback: CodeGraph was not used because the task says it hangs on this host; Graphify was not used for these plain-text plan documents, which were read directly. No files were written.
