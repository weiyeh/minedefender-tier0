# Assessment round 14

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 15, work orders revision 14 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.78 / 10** |
| Lowest criterion | 8.6 |
| Criteria at or above 9.8 | 11 of 13 |
| Findings | 0 blockers, 2 majors |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 8.6 | A review that stops on a time limit could not be retried 'review only' once its change had left the build set. Two minors: no stated way to approve 'harder' for a change the batch had not marked; the review's diff included the map lines the loop itself adds. |
| C6 Release | 10.0 | None. |
| C7 Closing the loop | 10.0 | None. |
| C8 Security | 10.0 | None. |
| C9 Privacy and the nine rules | 10.0 | None. |
| C10 Resilience and operation | 10.0 | None. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.8 | One minor: whether the 'approve harder' flag is accepted on a row the batch did not mark. |
| C13 Customer ease of use | 8.8 | Customer text kept in top-level constants and variables (the forgot-password text; the private site's messages) lay in no region of the map, so the program checks missed it. One minor: the same 'approve harder' route. |

Full reports of the two scorers, unchanged: `reports/round-14-C1-C6.md` and `reports/round-14-C7-C13.md`.
