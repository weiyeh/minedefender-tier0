# Assessment round 27

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 28, work orders revision 27 (contracts first; 37 orders) |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.89 / 10** |
| Lowest criterion | 9.4 |
| Criteria at or above 9.8 | 12 of 13 |
| Findings | 0 blockers, 0 majors, 7 minors |
| **Result** | **FAIL** (C12 Executability has three minors; the mark allows one) |

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 9.8 | One minor: the fixture corpus named a use (stubbed triage and propose tests) that no order builds. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 9.8 | One minor: a test script run directly, outside the regression runner, was not stopped from writing into the real loop home. |
| C6 Release | 10.0 | None. |
| C7 Closing the loop | 10.0 | None. |
| C8 Security | 10.0 | None. |
| C9 Privacy and the nine rules | 9.8 | One minor: the owner decision for contract changes (G10) did not name the new loop contracts. |
| C10 Resilience and operation | 9.8 | One minor: housekeeping was told to remove regression folders it has no way to find. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.4 | Three minors: where the rehearsal's deploy settings are written; which suites use the session stand-in and where their prepared answers live; the integration order needs 13 accounts but the local stack has 2 invite codes. |
| C13 Customer ease of use | 10.0 | None. |

Full reports of the two scorers, unchanged: `reports/round-27-C1-C6.md` and `reports/round-27-C7-C13.md`.
