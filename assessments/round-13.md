# Assessment round 13

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 14, work orders revision 13 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.78 / 10** |
| Lowest criterion | 8.8 |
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
| C5 Change quality | 9.0 | A renamed, moved or deleted first-time region lost its class at review, because the map was read only from the new commit; one order's pass condition contradicted the design's rule. |
| C6 Release | 9.8 | One minor: re-running a deploy step after an interruption could point the 'previous release' link at the wrong release. |
| C7 Closing the loop | 10.0 | None. |
| C8 Security | 10.0 | None. |
| C9 Privacy and the nine rules | 10.0 | None. |
| C10 Resilience and operation | 9.8 | One minor: no stated outcome when the map-updating script itself fails. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.8 | One minor: the same map-reading rule, seen as a builder's ambiguity. |
| C13 Customer ease of use | 8.8 | For dashboard, every-page and unclassified code the change's stated task was unconstrained, so a change that makes the first switch-on harder could be built without the owner being told. One minor: 'setup done' counted the wrong switch. |

Full reports of the two scorers, unchanged: `reports/round-13-C1-C6.md` and `reports/round-13-C7-C13.md`.
