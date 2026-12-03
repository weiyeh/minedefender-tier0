# Assessment round 6

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 7, work orders revision 6 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C12 (C13 was added during this round and is scored from round 7) |
| Scorers | Two independent reviewers (C1 to C6, C7 to C12), read-only, with evidence for every deduction |
| **Average** | **9.42 / 10** |
| Lowest criterion | 7.8 |
| Criteria at or above 9.8 | 7 of 12 |
| Findings | 0 blockers, 5 majors |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 8.6 | New unit-test files the loop adds were not themselves protected from later edits. Two minors on the wording of the test-item rule and its count. |
| C6 Release | 9.0 | The 'reaches new accounts only' rule still missed image-build changes and two hosting files. |
| C7 Closing the loop | 7.8 | The reach of a supervised change was undefined; after the customer-upgrade feature exists, close could say 'Released' before customers are upgraded. |
| C8 Security | 9.8 | One minor: the canary proves a session cannot write or run commands outside its place, but not that it cannot read. |
| C9 Privacy and the nine rules | 9.8 | One minor: no line says the owner's approval of a work order covers commits on its branch. |
| C10 Resilience and operation | 8.4 | A set built on a release that is later rolled back would ship the rolled-back code again. Three minors on state-table gaps and rollback during close. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.6 | Two minors: one wrong count in WO-00; two pieces of work assigned to two orders each. |

Full reports of the two scorers, unchanged: `reports/round-06-C1-C6.md` and `reports/round-06-C7-C12.md`.
