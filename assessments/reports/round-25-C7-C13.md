<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 25 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 10.0 | 0 | 0 | 0 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.8 | 0 | 0 | 1 |
| C13 Customer ease of use | 10.0 | 0 | 0 | 0 |

Every criterion in my scope is at or above the 9.8 pass mark. I read the whole design (rev 26), the whole work-order file (rev 25) and rubric sections 1 to 3.

### C7: no findings
- Re-walked D 6.4, 7.1 (the published-text limit is stated openly), 11.3 step 8 and the undo steps in 11.4. Revision 26 changed nothing that a user is told. "Released" still comes only after `check` and close (verified, D 11.3 steps 5 to 8; WO-17d PASS).

### C8: no findings (the probe on the new `md-deploy maintenance` verb)
- Token (verified): hosting's `/v1/*` routes, including `/v1/capacity`, sit behind the bearer `MD_HOSTING_TOKEN` (`crates/md-hosting/src/http.rs:438-452`, `require_hosting`). So the new verb needs that token, and the portal's `MD_OPS_WRITE_TOKEN` too. The design never says where `md-deploy` gets them.
- Does this widen what a holder of the deploy key can do? No (inference, firm):
  - `md-deploy` is already in the `docker` group (D 9.1), so it can read every container's environment.
  - It already passes production's environment file to compose for `precheck` and `up` (D 11.1, 11.3).
  - `prod-check` already calls hosting's `/v1/capacity` on production, which needs the same token. That predates revision 26.
  - Pausing provisioning is far less power than `up` or `rollback`.
  - The argument class `on|off` is listed in D 9.1. The call is logged in `md-deploy.log` (time, verb, result), so the "audited" part of the 10 holds even though hosting keeps no audit table of its own (verified: the portal audits hosting calls on its side).
- No secret reaches a log: the verb prints only which service answered and hosting's `in_progress`.
- The buildability side of the probe is scored once, under C12-1.

### C9: no findings
- The new verb moves no personal data. `fetch-backup` is still the only verb that lets data leave production, and what leaves is encrypted (D 11.5, 9.1). D 9.3 and 9.4 are unchanged and consistent.

### C10: no findings
Final maintenance flag after each path (verified), consistent across D 6.3, 11.3, 11.4, row 13 and row 50:
- Promote succeeds: off (11.3 step 6).
- Load or precheck fails: the flag was never set (row 40).
- Backup fails, or the wait runs out: off (11.3 steps 2 and 3; row 34).
- Deploy fails, then rolls back by itself: off, through the rollback's last `maintenance off` (6.3, 11.4).
- Baseline fails in steps 4 or 5: stays on until a promote succeeds or the owner runs `release-reject` (6.3, 11.3 step 7, row 50; WO-17e PASS).
- Rollback completes: off.
- Rollback stops: "as the rollback left it: on, unless it had already turned it off and stopped while undoing the close" (6.3). Row 13 points to 6.3, and 11.4 says it stays on when the wait runs out.

Other checks:
- Rows 1 to 50 of D 12 are all present (some out of numeric order), and each has an end state.
- Row 46 is new and matches 11.3 step 2 and 11.4.
- Promote and rollback behave differently when the wait runs out (promote turns maintenance off; rollback stops with it on). The difference is stated deliberately.
- Observation, not deducted: the D 11.7 sentence "The verb which removes only what this rule does not keep, …" is missing its verb. The meaning is still clear.
- Observation, not deducted: WO-17b's PASS tests the case of a missing `md-deploy.log` but not that of a log with no passed `check` for the running release. QA checks against D 11.7, which states both.

### C11: no findings
- D 13, 16.6 and the weekly-review headings are unchanged. Every measure has a source.

### C12: one minor
- **C12-1 | Minor | WO-17b's new `maintenance <on|off>` verb is not fully specified.**
  - SPEC: it cites only D 11.3 step 2. It does not cite D 4.4's maintenance row, which defines the `hosting_down: true` form. WO-17b's PASS depends on that form: "with hosting stopped reports that and sets the portal's". Without `hosting_down`, the portal answers 502 and leaves its flag unchanged (D 4.4).
  - Dependencies: WO-17b's FACTS and its row in the dependency table do not name WO-05b, which builds that route. Verified: 05b is not among 17b's dependencies, direct or indirect (08←07←05a). It is satisfied only through the parallel-group order {05b, 07} → … → {15b, 17b}.
  - Tokens and address: nothing says where the verb reads `MD_HOSTING_TOKEN` and `MD_OPS_WRITE_TOKEN`, or how it reaches hosting on production. D 11.1's last row and WO-08 name only "the TLS proxy public; ops port on 127.0.0.1:8001". The base file publishes `8104:8104` on all interfaces (verified, `docker-compose.yml` hosting `ports:`), so WO-08's builder must either drop that port or move it to loopback. Nothing says which.
  - Why Minor, not Major: either way of reaching hosting is safe and a builder can settle it without asking. One option is to publish it on `127.0.0.1` (WO-08's `deploy-check` allows loopback). The other is `docker exec` into the hosting container, where `curl` exists (healthcheck, verified). `prod-check` already had the same need. Section 1 DEFAULTS covers details nobody can observe.
  - Smallest fix: in WO-17b, add D 4.4 (maintenance row, `hosting_down`) to SPEC and WO-05b to "Depends on". Add one FACTS line: tokens come from `/opt/minedefender/env`, and hosting is reached at `127.0.0.1:${MD_PORT_HOSTING}`, which WO-08 publishes on loopback (or say `docker exec`).
- Considered and not deducted:
  - WO-16a says "the pinned parser" without listing `scripts/test-regions.py` in its FILES. Where the parsing code lives is a detail DEFAULTS covers ("choose the simplest and report it").
  - Size of WO-16b, WO-17b and WO-17c: each is large, but section 1 says an order that will not fit hands over. This was accepted in earlier rounds and is not clearly beyond one handover.
- "Executed in my head": WO-08, WO-16a, WO-17b, WO-17d, WO-17e, WO-04a, WO-06, WO-10.
  - FILES are either real or marked new.
  - FACTS spot-checked (verified):
    - Portal migration list at `store.rs:160-167`, with `crate::content::MIGRATION_2` and `crate::verify::MIGRATION_6`.
    - Hash is `sha3_256_hex(m.sql)`, `md-core/src/migrations.rs:142`.
    - The constants contain no escape sequences.
    - Hosting, mailbox and layer1 each have a constant list.
    - `parse_sql_file`/OreCart and the audit chain are used only by `md-localdefender` (customer containers), not by production service stores. So WO-16a's FACT holds for every store `md-deploy status` reads.
    - `depends_on` at `docker-compose.yml:345`; `MD_SIGNUP_MODE: open` at line 378.
    - `verify_state` at `handlers.rs:609`, `switch_toggle` at 717, `notice_action` at 742; `private.rs:355`, `:378`, `:387`.
    - The `Store` mutex.
    - Hosting routes at `http.rs:438-452`.
  - WO-04a "router assembled at lines 1019 to 1025": the router function starts at 987 and its `.merge` and `.layer` calls are at 1019-1027. Close enough; not deducted.
  - Dependency table and groups are otherwise consistent: no shared files within a group, and only one steps-adding order per group.

### C13: no findings
- Parts a to h are unchanged since round 24. The maintenance page "Back in a few minutes" is plain words. Revision 26 added nothing that a customer sees.

### Round-24 findings
- C10 (D 11.7: the log missing or truncated): **fixed** (verified, D 11.7 line 1183; WO-17b PASS tests the missing-log case).
- C12 (WO-17e SPEC citations): **fixed** (verified: "D 10 items 2c and 7 to 9 (the `rolled-back/<tag>` ref…; when a rolled-back release stops counting; the `loop-status` flags)").
- C12 (WO-16a, how migrations are read): **fixed** (verified: the FACTS line, and confirmed true against the code as above).

### What I could not check
- Whether the hosting image's `curl` and the production env file's owner and mode allow `md-deploy` to read it. This predates revision 26 (`/opt/minedefender/env` mode 0600, owner unstated). It does not exist on this host.
- No commands were run beyond read-only grep and sed; no stack, cargo or scripts.
