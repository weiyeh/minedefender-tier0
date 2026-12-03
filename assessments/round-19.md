# Assessment round 19

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 20, work orders revision 19 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.86 / 10** |
| Lowest criterion | 8.6 |
| Criteria at or above 9.8 | 11 of 13 |
| Findings | 0 blockers, 1 major, 4 minors |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

Eleven criteria scored 10.0, including customer ease of use for the first time.

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 10.0 | None. |
| C6 Release | 8.6 | A waiting supervised release was not invalidated when a rollback moved the live release back, so rolled-back code could return under an approval that did not describe it. Two minors: the state of a supervised release's changes during its candidate; the first (baseline) release has no live release to compare with. |
| C7 Closing the loop | 10.0 | None. |
| C8 Security | 10.0 | None. |
| C9 Privacy and the nine rules | 10.0 | None. |
| C10 Resilience and operation | 10.0 | None. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.6 | Two minors, both in the work orders: no order defined the format of the review's answer or where its word list is kept; one order's pass list tested behaviour that a later order builds. |
| C13 Customer ease of use | 10.0 | None. |

Full reports of the two scorers, unchanged: `reports/round-19-C1-C6.md` and `reports/round-19-C7-C13.md`.
