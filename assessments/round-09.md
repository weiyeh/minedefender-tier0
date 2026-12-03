# Assessment round 9

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 10, work orders revision 9 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.72 / 10** |
| Lowest criterion | 8.6 |
| Criteria at or above 9.8 | 10 of 13 |
| Findings | 0 blockers, 2 majors |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 10.0 | None. |
| C6 Release | 8.6 | A deploy made while hosting is down could not pass its own backup step when customers exist. Two minors. |
| C7 Closing the loop | 10.0 | None. |
| C8 Security | 10.0 | None. |
| C9 Privacy and the nine rules | 10.0 | None. |
| C10 Resilience and operation | 9.8 | One minor: how an interrupted customer-upgrade run is cleared. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.2 | Four minors: wrong files named in one order; two lines out of step after an order was split; one script's trigger not wired into any order; one listing based on the wrong field. |
| C13 Customer ease of use | 8.8 | The map from source code to first-time tasks was not defined well enough to build. One minor: the 'device connected' check did not run on the dashboard. |

Full reports of the two scorers, unchanged: `reports/round-09-C1-C6.md` and `reports/round-09-C7-C13.md`.
