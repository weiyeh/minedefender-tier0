# Assessment round 29

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 30, work orders revision 29 (contracts first, stubs, served contracts, fixtures, regression runner, effort estimates; 37 orders) |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.94 / 10** |
| Lowest criterion | 9.8 |
| Criteria at or above 9.8 | 13 of 13 |
| Findings | 0 blockers, 0 majors, 4 minors |
| **Result** | **PASS** (every criterion is at or above 9.8) |

This is a pass of the **design and its work orders**, not of a built loop. Nothing of the loop is built. The built loop is scored again from evidence by WO-19. This revision replaces the one passed in round 25 as the plan to build from.

## Scores

| Criterion | Score | Findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 9.8 | One minor: the small fixture repository that gate-using test suites must use is named by no order. |
| C6 Release | 9.8 | One minor: the candidate's regression run from an export cannot satisfy the loop-home check as worded (an export is not a git checkout). |
| C7 Closing the loop | 10.0 | None. |
| C8 Security | 10.0 | None. The round-28 major is closed. |
| C9 Privacy and the nine rules | 10.0 | None. |
| C10 Resilience and operation | 9.8 | One minor: which address in `prod.env` the local-deploy guard checks is not pinned down. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.8 | One minor: the same export question as C6, plus a missing positive test case in WO-17c. |
| C13 Customer ease of use | 10.0 | None. |

## The four minors carried forward

The passed revisions are left exactly as scored. These are folded into the orders they belong to when those orders are issued:

1. **C5-1** (WO-16a, WO-16b): name the fixture repository the `loop-build` suite's gate runs use (for example built by the test script under its `tmp/` from files kept in `ops/fixtures/repo/`), cite D 35.6 in WO-16a's SPEC, and say in D 8.3 step 1 that the repository is the main checkout unless a test names another.
2. **C6-1 and C12-1** (WO-17c, WO-24): a supervised candidate's regression run from an export puts its run folder under the main repository's `tmp/regress/`, and the loop-home check accepts that; align WO-24's wording of the check; add a positive case to WO-17c's PASS (a supervised candidate whose tier 2 passes goes on to staging).
3. **C10-1** (D 5.1, D 35.3, WO-14, WO-18): `prod.env` holds the production host's address, never the tunnel's local end; the local-deploy guard checks that field.

Small wording notes the scorers did not deduct for are in their reports.

Full reports of the two scorers, unchanged: `reports/round-29-C1-C6.md` and `reports/round-29-C7-C13.md`.
