# Assessment round 12

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 13, work orders revision 12 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.46 / 10** |
| Lowest criterion | 7.6 |
| Criteria at or above 9.8 | 10 of 13 |
| Findings | 0 blockers, 6 majors (several are the same problem seen from three criteria) |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

This round is lower than round 11. The revision that answered round 11's one major (making the first-time-task map complete and checking it at the gate) introduced a contradiction that three criteria each counted.

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 7.6 | Regression caused by revision 13: with the map's completeness made a gate condition, a change that adds or renames a function could never pass, the design described its end two different ways, and the remedy offered could not work. Two minors. |
| C6 Release | 9.8 | One minor: when the 'current' and 'previous' release links move during a deploy was not stated. |
| C7 Closing the loop | 10.0 | None. |
| C8 Security | 10.0 | None. |
| C9 Privacy and the nine rules | 10.0 | None. |
| C10 Resilience and operation | 10.0 | None. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 7.8 | The same gate contradiction made one order's pass conditions unreachable; the orders that add portal code after the map is built never update it. One minor: one order is larger than one handover. |
| C13 Customer ease of use | 7.8 | The first 'switch on' that every new device needs happens on the dashboard, which was classed as not a first-time task, and 'setup done' was recorded before the device can browse; the loop could not build a change that adds a function and the design did not say so. One minor. |

Full reports of the two scorers, unchanged: `reports/round-12-C1-C6.md` and `reports/round-12-C7-C13.md`.
