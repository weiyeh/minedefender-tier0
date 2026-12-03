# Assessment round 8

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 9, work orders revision 8 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.51 / 10** |
| Lowest criterion | 8.4 |
| Criteria at or above 9.8 | 9 of 13 |
| Findings | 0 blockers, 4 majors |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 9.8 | One minor: a new test file could alter shared test state; the review's named checks did not list it. |
| C6 Release | 8.8 | Deploy and rollback could not proceed while the hosting service is unreachable, including when a release breaks hosting. One minor on the TLS proxy. |
| C7 Closing the loop | 9.8 | One minor: what happens to the 'now also on existing accounts' entry after a rollback. |
| C8 Security | 10.0 | None. |
| C9 Privacy and the nine rules | 9.8 | One minor: two new per-person setup fields were not in the customer's data export. |
| C10 Resilience and operation | 8.8 | The future customer-upgrade run was not protected against hosting being restarted mid-operation. One minor. |
| C11 Measurement and learning | 9.8 | One minor: the count of ease-of-use measures disagreed between sections. |
| C12 Executability | 8.4 | One order needed database columns that a later order adds. Three minors, including one order too large. |
| C13 Customer ease of use | 8.4 | 'Setup finished' measured clicking through the pages, not a device that actually connected. Three minors. |

Full reports of the two scorers, unchanged: `reports/round-08-C1-C6.md` and `reports/round-08-C7-C13.md`.
