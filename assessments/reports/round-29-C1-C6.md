<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 29 scoring, C1 to C6

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 9.8 | 0 | 0 | 1 |
| C6 Release | 9.8 | 0 | 0 | 1 |

All six pass (9.8 or more). No blocker, no major.

### C1 Capture: 10.0
No findings. D 4.2 is unchanged and complete: the form, the four refusal cases with the text kept, the CSRF and expired-session cases, the 20-a-day limit, "Received" with a link, and the notice of 4.5. "No JavaScript" is in D 16.7. Verified: `check_csrf` is at `handlers.rs:44`.

### C2 Delivery: 10.0
No findings. The D 4.4 cursor proof still rests on one connection behind a mutex. Verified: `store.rs:407` holds `conn: Arc<Mutex<Connection>>`. The rules for restore, epoch, uid and identity, the deletions log and the pending re-sends (D 5.3) are unchanged.

### C3 Understanding: 10.0
No findings.
- The round-28 C3-1 fix is consistent across the documents (verified):
  - D 35.5 says that with no source text only the pattern rules of 9.3 apply, and that only the ten personal-data cases hold such a pattern.
  - WO-13 SPEC says "called with no source text it applies the pattern rules only, D 35.5". Its PASS checks that a lone text flags an email address and a 6-digit run and passes a clean text.
  - WO-24 SPEC requires that `pii-check` flags the ten cases and no others.
- Observation, not a deduction: D 35.5's parenthetical "(an email address, a long run of digits)" leaves out the URL and telephone rules of D 9.3. The same sentence says "the pattern rules of 9.3 apply", so the parenthetical reads as examples. The builder writes both the corpus and the check, and the WO-24 test would show any mismatch at once.

### C4 Owner control: 10.0
No findings. The `deploy-call` loopback rule (D 35.3; WO-17b SPEC and PASS) does not break legitimate use (verified by reading):
- WO-19's local "production" project has its ops port on 127.0.0.1 with a port offset, so the rule accepts it.
- WO-17b, WO-17d, WO-17e and WO-25 all use local projects on loopback.
- WO-21 uses `ssh`, which the rule does not apply to.

Observation, not a deduction: D 5.1 says `prod.env` holds "the address of the production host", while D 35.3 and WO-14 speak of "the ops address in `prod.env`". The rule holds as long as, in production, that field is the host and not the SSH tunnel's local end, which is what WO-14 implies ("in production the script opens the tunnel"). Wording the `prod.env` keys explicitly in WO-14 or WO-18 would close the question.

### C5 Change quality: 9.8
**C5-1 | Minor | The fixture repository that gate-using tier-2 suites must use is built by no order, and no order says how `gate-official` is pointed at it.**
- What the design requires: D 35.6 (design:2018-2020) says "no tier-2 suite builds or runs the product's code. A suite that needs a gate run calls `gate-sandbox` or `gate-official` ... on a small fixture repository of its own."
- What conflicts with it:
  - D 8.3 step 1 (design:641) fixes the source: `gate-official` "Makes an export of the commit with `git archive` from the main repository".
  - No work order names or creates a fixture repository.
- Who meets it: WO-16a's suite `scripts/tests/loop-build.sh` is tier 2, since it uses stub sessions. It makes "many gate runs" (WO-16a COMMANDS). Its PASS needs real gate behaviour on product regions: "a good change passes phase 1 with exactly the new scenario failing and phase 2 with the gate passing", and "a change that adds a helper function to `handlers.rs` passes the gate, and its commit holds one new `unclassified` map line". WO-16b extends the same suite with `onboarding_page`, `signup_page`, `FORGOT_BODY`, `notice_action` and `proxy.rs`.
- Why it slips through: WO-16a's FILES list no fixture repository, and its SPEC does not cite D 35.6. WO-24's sweep for suites that run product code comes before WO-16a in the order, so it cannot catch it.
- Why it is buildable: the rule can be met. A suite's `MD_LOOP_HOME` under `tmp/` holds `worktrees/`, which satisfies `gate-sandbox`'s worktree check. A fixture tree needs only what `verify.sh` runs (`verify.sh:77-81`: a cargo workspace, `backend/site/test/run.js`, a compose file), plus the map and contracts that `gate-official` checks. A builder settles this safely, so it is Minor, not Major.
- Smallest fix: in WO-16a's FILES and SPEC, name the fixture repository (for example, built by the test script under its `tmp/` from files kept in `ops/fixtures/repo/`). In D 8.3 step 1, say that the repository is the main checkout unless a test names another.

Checked, no finding:
- No path remains by which code written by an AI session runs on the host outside the gate container or the staging machine (inference from reading, walked in full):
  - D 3's rule concerns the loop's unattended sessions (D 8). Work orders are "supervised work orders given from the owner's session ... not built by the loop" (work orders lines 8-10), so tiers 1 to 4 run by builders on `wo/` branches fall outside that rule.
  - Tier 1 for a change, phase 1 and phase 2 alike, runs only inside the gate container.
  - The review reads an export with read-only tools.
  - `map-sync`, `path-tasks` and the migration parser (WO-16a FACTS) only parse; they execute nothing.
  - The supervised candidate's tier 2 runs from an owner-merged `main`. That contains `live` (released code) and supervised commits only.
  - WO-25's tier 3 builds a stack from a supervised worktree.
  - WO-19's local production runs code only after the owner's release approval, which is inside D 3's "until the owner has approved the release".
- Round-28 C5-1 is fixed:
  - WO-12 SPEC adds `--target <dir>`, and its PASS checks the pinned directory's listing is unchanged.
  - WO-13b's PASS uses `--target` with a loop home under `tmp/`.
  - D 35.6 requires the target to be under the same `tmp/`.

### C6 Release: 9.8
**C6-1 | Minor | The candidate's tier-2 run from an export cannot pass the loop-home check every test script must make.**
- The check: D 35.6 (design:2005-2007) says every `scripts/tests/<name>.sh` "stops with exit 2 unless `MD_LOOP_HOME` is set and names a directory under the `tmp/` folder of a git checkout or worktree".
- The run it blocks: the supervised candidate runs tier 2 "from an export of the candidate's commit" (D 35.6, design:2013-2014) and "removes that export with its run folder", so the run folder sits inside the export. D 1 defines an export as made by `git archive`, which has no `.git`, and D 5.1 puts exports in the loop home's `exports/`, which is not a git checkout.
- Effect: implemented as worded, every suite exits 2, and WO-17c's PASS ("runs `regress.sh --tier 2` ... from an export ... ends `candidate-failed` ... if its status is not `PASS`") always fails. WO-24's PASS words the same check more loosely ("set outside a `tmp` folder"), so the documents also disagree on the check itself.
- Why it is Minor: a builder can settle it safely, for example by placing the candidate's export under the main checkout's `tmp/`, which is a git checkout and is ignored by git.
- Smallest fix: in D 35.6, say where the candidate's export is made (under the checkout's `tmp/`), or that the check also accepts a `tmp/` folder inside an export made by the pinned script. Align WO-24's PASS wording with whichever is chosen.

Checked, no finding:
- The supervised candidate with tier 2 has consistent states and reasons (verified):
  - D 6.3 lists "regression failed" (35.6), and says `release resume` runs it again.
  - `release-reject` from `candidate-failed` returns the changes to `supervised` (D 6.3; WO-17e PASS).
  - WO-17c's PASS covers running it, failing it, resuming it, copying the verdict and logs, removing the export, not running it when the diff misses those paths, and never running it for a set's candidate, shown with a map line written by `map-sync`.
- D 11.2's text still does not name the step. D 35.6 defines it as "an added step of 11.2: straight after the gate on the tip and before anything is sent to the staging machine". That is defined once and used elsewhere, so it is not a deduction.
- Trivial, not a deduction: the tier table's row 2 says "(below)" for text that is above it.

### Round-28 findings confirmed fixed (verified in the text)
- **C3**: D 35.5, WO-13 SPEC and PASS, and WO-24 SPEC now define and test the no-source form of `pii-check`.
- **C5**: WO-12's `--target`, WO-13b's PASS and D 35.6 keep tests out of the real pinned directory.
- **C6**: D 35.6 no longer claims "only a supervised candidate can touch those paths". It acknowledges the `map-sync` exception and limits tier 2 to supervised candidates, with the step placed and its failure reason in D 6.3. WO-17c's PASS tests a set with a `map-sync` line.

### Not checked
- Nothing was run (read-only task).
- Claims about the host (KVM, `claude --help` flags, n8n) were not re-checked. Three code facts were re-checked: the store mutex, `check_csrf` and `MD_INVITE_CODES` at `docker-compose.yml:380`.
- Sections 16 and 17-34 of the design were read only where C1-C6 depend on them.
- Fallback note: per the task, `codegraph` was not used because it hangs on this host, and `graphify` was not used because the task was read-only. Grep and read were used instead.
