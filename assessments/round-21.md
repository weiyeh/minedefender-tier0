# Assessment round 21

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 22, work orders revision 21 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.80 / 10** |
| Lowest criterion | 7.8 |
| Criteria at or above 9.8 | 12 of 13 |
| Findings | 0 blockers, 2 majors, 3 minors |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

Twelve criteria pass. Only C6 (release) is below the mark, on the rollback rules.

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 10.0 | None. |
| C6 Release | 7.8 | Two majors from the round 20 fix: a second rollback in a row would run an older release on data it was never checked against; re-running an interrupted or stopped rollback would target the wrong release. One minor: housekeeping did not protect the releases a rollback needs. |
| C7 Closing the loop | 10.0 | None. |
| C8 Security | 10.0 | None. |
| C9 Privacy and the nine rules | 10.0 | None. |
| C10 Resilience and operation | 9.8 | One minor: how the rollback refusals apply to a repeated rollback and to the first release's deploy. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.8 | One minor: one refusal rule had no clear owning work order. |
| C13 Customer ease of use | 10.0 | None. |

Full reports of the two scorers, unchanged: `reports/round-21-C1-C6.md` and `reports/round-21-C7-C13.md`.
