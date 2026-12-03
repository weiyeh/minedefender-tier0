<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 29 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.8 | 0 | 0 | 1 |
| C13 Customer ease of use | 10.0 | 0 | 0 | 0 |

All seven pass the 9.8 mark. Method: I read the whole design (rev 30, 2101 lines), all of work orders rev 29, and the rubric. Graphify was tried first as the OP rules require. It does not index `plan/`, so I fell back to reading the files directly. I did not use codegraph, on your instruction.

### C8: 10.0
**(a) The round-28 major is closed (verified in the text).** D 35.6 (lines 2011-2017) now runs tier 2 only in a `--from-main` candidate, from an export of the commit the owner merged, and "a set's candidate never runs it". The tier row (line 2027) and WO-17c's PASS ("a set's candidate never runs it, shown with a set whose change added a map line through `map-sync`") say the same.

Every place `regress` is called, and on which tree:
- The PASS of orders from WO-24 on: in the builder's worktree `~/md-wo/<order>`.
- WO-24 and WO-25: their own worktrees.
- WO-17c: only a supervised candidate's export of `main`.
- WO-19: the rehearsed commit, after the owner approved the rehearsal's release.

None of these runs code from an unattended session that the owner has not approved. `main` holds only work the owner merged, plus `live` (already approved for release) and `rolled-back/<tag>` (also approved for release earlier). Definition I used: the design's own. Work orders are supervised work given from the owner's session and merged by the owner (opening paragraph of the work orders; D 8.5). The confined sessions are D 8's triage, propose, build and review. This is an inference from those passages; D 3 does not define "AI session" in words.

**(b) "No tier-2 suite builds or runs the product's code ... on a small fixture repository of its own."** The rule is checked by WO-24 only for suites merged by then (WO-11, 13b, 22, 23, 14). Later suites (WO-15a/b, 16a/b, …) are held to it only by section 1's Regression row pointing builders to D 35.6, and by the QA reviewer. WO-16a does not mention a fixture repository.

I find no real contradiction:
- The fixture repository can hold its own `handlers.rs`, `features/` and `crates/md-acceptance/`.
- Its location is a detail no user or operator sees, so it falls under the DEFAULTS row.
- Even if a later suite ignored the rule, its gate runs still go through `gate-official`/`gate-sandbox` in the container.
- Tier-2 trees are owner-merged, so D 3 is not touched either way.

Observation only, no deduction.

**(c)** Loop scripts from an export of owner-merged `main` run on the host in a supervised candidate. This is within the design's rules (inference, as in (a)).

**(d)** `loop-install --target` does not weaken D 8.5. Nothing unattended calls `loop-install`. n8n runs the pinned `loop-tick` only. A `--target` install sits outside the pinned path, so the stub refusals keyed on the pinned directory still hold (verified in the text: WO-12 SPEC and PASS, D 35.3).

### C10: 9.8
- **C10-1 | Minor | The loopback guard on `deploy-call local` depends on an undefined field.**
  - What: it is unclear which `prod.env` address the guard checks. D 5.1 (line 275) says `prod.env` holds "the address of the production host". D 35.3 (lines 1938-1942) speaks of "the ops address in `prod.env`" and says "Loop scripts reach the ops routes at the address in `prod.env`". WO-14 SPEC (line 288) says "The ops address and tokens come from `prod.env` … in production the script opens the tunnel".
  - Why it matters: if a builder stores the URL the scripts call, then in production that is the tunnel's local end. That is a loopback address (`md-pull` forwards locally to 127.0.0.1:8001, D 9.1), so the guard passes for real production. It would then fail to stop exactly what 35.3 claims it stops. Under 5.1's reading (the host's address) the guard works.
  - Legitimate cases: the guard blocks none. A rehearsal on 127.0.0.1 with a port offset passes; production uses `ssh`.
  - Why Minor: it is a wording problem behind a safety net, which a builder could settle safely. I counted it under C10 only. C7 scored 10 without this guard in round 28, so its "10" is not separately missed.
  - Smallest fix: in 5.1 and 35.3 state that for `ssh` the field is the production host's address, never the tunnel's local end; the script picks that end and does not store it. The guard checks that field. WO-14 and WO-18 use the same name.

### C12: 9.8
- **C12-1 | Minor | Where tier-2 run folders go when a candidate runs from an export.**
  - What: D 35.6 runs a supervised candidate's tier 2 "from an export" (line 2013). Run folders go "under `tmp/regress/<run>/` of the checkout" (line 1993). Every test script exits 2 unless `MD_LOOP_HOME` is under "the `tmp/` folder of a git checkout or worktree" (lines 2006-2007).
  - The problem: a `git archive` export is neither a checkout nor a worktree, and exports live in the loop home's `exports/` (5.1). The design never says the run folder goes under the main repository's `tmp/`.
  - WO-17c's PASS has no positive case (a supervised candidate whose tier 2 passes and goes on to staging). So an implementation that always fails would still meet WO-17c's PASS list. It would surface only at WO-19, when the baseline candidate (whole tree as diff, so it touches `scripts/`) fails "regression failed".
  - A builder can settle it safely, so Minor.
  - Smallest fix: one sentence in 35.6 ("from an export, the run folder is under the main repository's `tmp/regress/`"), plus that positive PASS case in WO-17c.

Re-checked, no other findings (verified against the work-order text):
- **Schedule:** every dependency sits in an earlier group, and no group has more than 3 orders.
- **No shared files within a group:** I traced each file that several orders change across the groups: `scripts/dc.sh`, `verify.sh`, `gate-official.sh`, `loop-install.sh`, the change-* scripts, `deploy-call.sh`, `steps/mod.rs`, `contracts/portal/README.md`, the compose files, portal `tests.rs`/`handlers.rs`, `first-time-paths.txt`, the prompts and `ops/gate/Dockerfile`. None appears twice in one group. Only one order per group brings up a stack before WO-07.
- **Effort:** 6 S, 12 M, 17 L, 2 XL = 37 orders and 89 sessions; 17 steps after WO-00. All correct.
- **`scripts/dc.sh`:** WO-00 moves `tmp/scripts/dc.sh` to `scripts/dc.sh` and fixes its root line. Verified: today it has `cd "$(dirname "$0")/../.."`, and only `tmp/scripts/dc.sh` exists.
- **Read through as a builder (FILES, FACTS, SPEC, PASS):**
  - WO-12: `--target` is consistent.
  - WO-13: `pii-check` with no source text is consistent across SPEC and PASS.
  - WO-13b: `--target` and the loop home under `tmp/` are consistent.
  - WO-24: the SPEC check and the correction orders are consistent.
  - WO-17c: consistent apart from C12-1.

### C7, C9, C11, C13: 10.0
- C7: no change beyond 35.3, which is handled under C10.
- C9: fixtures are all invented; tier 2 uses its own loop homes; no new copy of user text.
- C11: section 13 is unchanged.
- C13: section 16 is unchanged.

### Observations, no deduction
- After a crash in the middle of tier 2, the export and run folder are left behind, and `loop-clean` (11.7) does not name `exports/`. This is the same pattern as `gate-official` and was accepted in round 27.
- WO-16a's "many gate runs" will likely push tier 2 past its 30-minute target. It is a target, not a limit, and each suite has its own 3× time limit.
- D 35.5 lists the pattern rules as "(an email address, a long run of digits)", while 9.3 also has a telephone number and URL. This is C3 territory.
- The tier table says "(below)" for text that is actually above it.

### Round-28 findings
- **C8 major: fixed (verified).** D 35.6 lines 2011-2022, tier row line 2027, WO-17c PASS, WO-24 SPEC (line 431).
- **C12 minor: fixed (verified).** WO-03b FILES (line 196) and WO-07 FILES (line 276) list `scripts/dc.sh`; WO-00 creates it (line 115).

### Not checked
I ran nothing, under the read-only rules. So I did not check whether `scripts/dc.sh` works once moved, any Compose or Docker behaviour, the `claude` flags, KVM, or whether a small fixture repository can pass the full pinned `verify.sh` step list. I believe it can, but that is an inference.
