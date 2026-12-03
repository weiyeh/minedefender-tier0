<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 28 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 9.0 | 0 | 1 | 0 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 10.0 | 0 | 0 | 0 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.8 | 0 | 0 | 1 |
| C13 Customer ease of use | 10.0 | 0 | 0 | 0 |

C8 fails the 9.8 pass mark. C12 passes with one minor. Every other criterion in my scope scores 10.0.

### C7: no findings
The text on statuses, replies and "What's new" is unchanged (D 4.2, 6.4, 7.2, 11.3 step 8, 11.4). A "regression failed" candidate (D 6.3, 35.6) never reaches a user. Verified by reading.

### C8
**C8-1 | Major | The regression run inside a candidate rests on a premise the design itself contradicts. As a result, AI-written code that has not been approved for release can run on the host as the owner, outside the gate container.**
- D 35.6 (lines 2006-2011) says: "Only a supervised candidate can touch those paths (8.5), so the code it runs was merged by the owner." The tier table (line 2016) runs tier 2 for "a candidate whose diff from its base touches `scripts/`, `ops/` or `contracts/`".
- D 8.5 (lines 713-714) makes one exception: `map-sync` may add and remove lines of `ops/first-time-paths.txt` in loop-built commits. D 16.4 "Keeping it complete" (lines 1575-1582) says `change-build` runs it before each commit. WO-16a PASS expects exactly this ("its commit holds one new `unclassified` map line made by `map-sync`").
- So every set's candidate with a change that adds or removes a region touches `ops/`, and the trigger fires. I searched both files for an exclusion of the map file and found none. The trigger is verified from the text.
- Tier 2 then runs "from an export of the candidate's commit". That commit holds unapproved AI-written product code. The run happens on the development machine as the owner, with network access and with the loop home (and `prod.env`, which holds the production write token) readable.
- Nothing confines that run to a container. Nothing stops a tier-2 suite from running the export's code directly. Inference: WO-23's PASS ("the gate with the new step is PASS") and WO-24's runner tests ("Tier 1 calls `verify.sh`") make such suites likely.
- This breaks D 3's "rule the layout enforces" (code written by an AI session runs only in the gate sandbox and the staging machine until the owner approves the release), and the stated defence is false for this case.
- Smallest fix: leave `ops/first-time-paths.txt` out of the tier-2 trigger (or base the trigger on the base commit's scripts). Also state in D 35.6 that no tier-2 suite runs the export's product code outside the gate container, and put that in WO-23 and WO-24's PASS.

Also checked: `prod.env` now carries `MD_DEPLOY_TRANSPORT` and `MD_PROD_PROJECT` (D 5.1). It is still mode 0600 and never passed to a container. The `stub` transport and `MD_SESSION_STUB` are both refused from the pinned directory (D 35.3). That adds no new exposure (verified, text).

### C9: no findings
- The G10 row (D 14, line 1289) now covers "the ops contract file, the served contract routes and the loop's contracts (35.1, 35.2)", and blocks WO-22, WO-23 and WO-25. WO-05a and WO-10 fall under "served contract routes" and the WO-02 to WO-06 / WO-10 range (verified).
- Observation, not deducted: WO-23's row in the order table names G12 and G14 but not G10, and WO-25's row names no decision. The G10 row lists both as blocked. This has no effect, because both depend on WO-22, WO-10 and WO-05b, which already need G10.
- WO-25's extra compose file keeps CLAUDE.md's rule ("Use both files…"): three files is base plus local plus one more. Verified against CLAUDE.md and `tmp/scripts/dc.sh:9`, which places `"$@"` after the two `-f` files.

### C10: no findings
- D 35.6 now: a passed run's folder is removed at once; a failed run's folder stays under git-ignored `tmp/` for whoever ran it; a candidate copies the verdict and logs into the release's folder and removes the export and its run folder. WO-17c, WO-24 PASS match this, and the old `loop-clean` line is gone from WO-18 (verified).
- Leaving a developer's failed runs to them is acceptable as stated: they are in their own worktree's `tmp/` and never in the loop home.
- The verdict and logs sit inside `releases/<tag>/` and so follow D 11.7's rule for release directories.
- Observation, not deducted: D 11.7 does not say what happens to the directories of releases that never went live. This predates round 27 and the regression files add little to it.
- "Regression failed" is not named in D 12 row 32, but D 6.3 defines its outcome (`release resume` or `release-reject`).

### C11: no findings
D 13 and 16.6 are unchanged (verified).

### C12
**C12-1 | Minor | Two orders' SPEC changes `scripts/dc.sh`, but neither lists it in FILES.**
- WO-03b SPEC (work orders line 198): "`${MD_VENDOR_DIR}`, which `scripts/dc.sh` sets by calling `vendor.sh --print`". Its FILES (line 196) has no `scripts/dc.sh`.
- WO-07 SPEC (line 278): "`scripts/dc.sh` sets them all, and the proxy range, from `MD_PORT_OFFSET`". Its FILES (line 276) has no `scripts/dc.sh`.
- The owner's contract (routing policy section 7) says FILES is "Exact relevant files". A builder settles this safely. The two orders are in different groups (4 and 8), so no file is shared inside a group.
- Smallest fix: add `scripts/dc.sh` to both FILES lines.

(b) Schedule:
- Every "Depends on" entry is in an earlier group (checked all 37). No group has more than 3 orders.
- No file is shared inside a group. In particular: {04b, 14, 17a}; {04c, 15a, 24} (WO-24 back-fills suite files only for scripts already merged); {05b, 07, 16a}; {08, 09, 16b}. WO-16a (group 8) and WO-16b (group 9) both touch `loop-build`, `change-retry.sh` and the fixtures, but in different groups.
- Before WO-07, only one order per group brings up a stack. Each group has at most one order that changes customer-facing code, which satisfies the path-map rule.
- Seventeen steps after WO-00: verified.

(c) Orders checked against the text:
- WO-16b: FILES are real (from WO-13, 15b, 16a). It says which cases use stub verdicts and which use real sessions. "Path map error" is in D 16.4 (line 1607).
- WO-22: facts verified on this host: `jsonschema` and `yaml` import; `openapi_spec_validator` is absent; hosting's contract is `openapi: 3.1.0`; `contracts/portal/` holds only `README.md`.
- WO-23: the gate container's Python is marked "to verify first" with a fallback.
- WO-24 and WO-17c: PASS is testable. WO-17c's SPEC list leaves out D 35.6, but its PASS cites D 35.6 inline, so I did not count it.
- WO-25: `MD_INVITE_CODES: alpha-invite-1,alpha-invite-2` is a literal at `docker-compose.yml:380` (verified). Compose merges `environment` mappings by key; the local override already does this for `MD_SIGNUP_MODE` (`docker-compose.local.yml:33-34`, verified). So a third file overrides the value.
- Observation, not deducted: WO-25 does not say how the third file is passed (through `dc.sh -f …`), and 20 codes may be tight if every tier-3 suite signs up new accounts. Both are test-only settings a builder can change without asking.
- None of these orders is clearly beyond one handover.

(d) Loop-home check:
- Section 1 "Regression" points to D 35.6 (lines 2002-2005): "exit 2 unless `MD_LOOP_HOME` is set and names a directory under a folder called `tmp`". That is precise enough for WO-11, 13, 13b, 17a and 22 to write equivalent checks, and every reading refuses the real loop home.
- Correction to the brief: WO-24's PASS does not fix scripts that lack the check. It lists them as correction orders, and WO-25's PASS ("no correction order is open") enforces them.
- Not deducted: the check would also accept a path under `/tmp`.

(e) Effort: 6 S, 12 M, 17 L, 2 XL, 37 orders in all, 6 + 24 + 51 + 8 = 89 sessions. Verified by counting the column.

Observation, not deducted: D 35.3 says `deploy-call` "reads `MD_DEPLOY_TRANSPORT`" and that the pinned loop's value "is a line of `prod.env`". It does not say which script loads `prod.env`, or which wins if both the environment and the file set it. I judged this a detail under DEFAULTS, safe either way.

### C13: no findings
Section 16 (16.1 to 16.7) is unchanged and complete for parts a to h (read in full). One pre-existing slip, not counted: D 16.4 line 1549 says "WO-13 starts from it", but it is WO-13b's job; WO-13b's SPEC carries it correctly.

### Round-27 findings: confirmed fixed (verified in the text)
- C9: the G10 row covers the loop contracts and WO-22, 23 and 25.
- C10: D 35.6 bullets; WO-17c, WO-24 PASS; the `loop-clean` line is gone from WO-18.
- C12 (1): D 5.1 `prod.env` row; WO-18 PASS (procedure note); WO-19 FACTS. The one leftover is noted above as an observation.
- C12 (2): section 1 "Regression"; WO-14 FILES and COMMANDS; WO-15a, WO-16a and WO-16b FILES; WO-16b COMMANDS split stub verdicts from real sessions.
- C12 (3): WO-25's extra compose file with 20 codes, and the fact at line 380 is true.

### What I could not check
- Whether Compose 5.1.4 actually merges a third file the same way. I did not run Compose (not allowed); my claim rests on the documented merge behaviour and the existing local override.
- Which tier-2 suites will run `verify.sh` or product code outside a container. Those scripts do not exist yet, so that part of C8-1 is inference; the trigger itself is verified from the text.
- The policy files beyond sections 7 and 8 of the routing policy.
