# Assessment round 20

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 21, work orders revision 20 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.86 / 10** |
| Lowest criterion | 8.6 |
| Criteria at or above 9.8 | 12 of 13 |
| Findings | 0 blockers, 1 major, 4 minors |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

Twelve criteria pass, the most so far. Only C6 (release) is below the mark.

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 10.0 | None. |
| C6 Release | 8.6 | What a rollback returns to was defined only for one rollback straight after one deploy; a second rollback in a row, or one during an interrupted deploy, was not. Two minors: the first release's 'base'; resuming a release whose base has moved. |
| C7 Closing the loop | 10.0 | None. |
| C8 Security | 10.0 | None. |
| C9 Privacy and the nine rules | 10.0 | None. |
| C10 Resilience and operation | 9.8 | One minor: the exact reach of the new 'base moved' rule and the owner's answer to it. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.8 | One minor: two scripts that a later order must extend were not in that order's file list. |
| C13 Customer ease of use | 10.0 | None. |

Full reports of the two scorers, unchanged: `reports/round-20-C1-C6.md` and `reports/round-20-C7-C13.md`.
