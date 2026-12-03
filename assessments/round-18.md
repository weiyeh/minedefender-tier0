# Assessment round 18

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 19, work orders revision 18 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.69 / 10** |
| Lowest criterion | 8.8 |
| Criteria at or above 9.8 | 9 of 13 |
| Findings | 0 blockers, 3 majors (two share one cause) |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

Two of the three majors were introduced by revision 19's own fix for a minor (a hold at close for a late-published text). Revision 20 removes that mechanism in favour of a simpler one.

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 9.8 | One minor: the step at which a set's changes become 'staged' was not stated. |
| C6 Release | 8.8 | A supervised candidate that fails staging had no defined outcome: the rule written for a set's candidate does not fit it. One minor: one pass line contradicted the design. |
| C7 Closing the loop | 9.0 | The 'hold at close' step added in revision 19 was only half defined (how the held line reaches 'What's new', what the confirm command means). |
| C8 Security | 10.0 | None. |
| C9 Privacy and the nine rules | 10.0 | None. |
| C10 Resilience and operation | 9.8 | One minor: the release's state during a held close. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.0 | The same half-defined hold made one order's pass condition unbuildable. |
| C13 Customer ease of use | 9.6 | Two minors: the definition of a 'word' left out text in attributes that customers see or hear; a false alarm found only in the diff had no way to be approved. |

Full reports of the two scorers, unchanged: `reports/round-18-C1-C6.md` and `reports/round-18-C7-C13.md`.
