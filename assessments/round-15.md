# Assessment round 15

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 16, work orders revision 15 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.71 / 10** |
| Lowest criterion | 8.0 |
| Criteria at or above 9.8 | 11 of 13 |
| Findings | 0 blockers, 3 majors |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

Rounds 10 to 15 have stayed between 9.46 and 9.86. Eleven criteria are stable at or above 9.8. The two that keep failing, C5 and C13, fail on one mechanism: the map from source code to first-time customer tasks, where each scorer finds a further place the map does not reach.

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 8.8 | Parking a build set that is waiting on a failed review was not handled (a gap opened by the round 14 fix). One minor: the state after a review-only retry was not named. |
| C6 Release | 10.0 | None. |
| C7 Closing the loop | 9.8 | One minor: a wording fix could be announced as released while a text published through the admin content editor still overrides it. |
| C8 Security | 10.0 | None. |
| C9 Privacy and the nine rules | 10.0 | None. |
| C10 Resilience and operation | 9.8 | One minor: the same unnamed state after a retried review. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.8 | One minor: the common rule on the path map did not name the new kinds of region. |
| C13 Customer ease of use | 8.0 | Two majors, both at the edge of the map: first-run words shown by the device itself (its refusal page, its password prompt, the category words in notices) are outside the covered files; and the plan names and summaries shown at sign-up and payment sit in a file the design classed as 'not first-time' as a whole. |

Full reports of the two scorers, unchanged: `reports/round-15-C1-C6.md` and `reports/round-15-C7-C13.md`.
