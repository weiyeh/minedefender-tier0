# Assessment round 5

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 6, work orders revision 5 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C12 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C12), read-only, with evidence for every deduction |
| **Average** | **9.03 / 10** |
| Lowest criterion | 7.2 |
| Criteria at or above 9.8 | 5 of 12 |
| Findings | 0 blockers, 8 majors |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 9.8 | Approval check for supervised changes undefined (minor). |
| C5 Change quality | 8.6 | Inline test rule missed `pub(crate)` test modules. |
| C6 Release | 7.8 | Reach rule missed hosting changes that alter customer containers; production check did not account for every compose service. |
| C7 Closing the loop | 7.8 | Supervised change had no exit and could fall into the AI build queue; 'released' reply sent at close even when the fix reaches new accounts only. |
| C8 Security | 9.4 | Three minors: staging SSH forward address; precheck could print secrets; undefined restore verb. |
| C9 Privacy and the nine rules | 9.6 | Quota rows never pruned; commit rule in CLAUDE.md (minors). |
| C10 Resilience and operation | 8.4 | Rollback after close left main holding rolled-back commits. |
| C11 Measurement and learning | 9.8 | Weekly-review AI inputs undefined (minor). |
| C12 Executability | 7.2 | WO-00 contradicted the code (secrets file, script path); RELEASES.md location undefined. |

The findings are headlines. The answer to each is mapped in section 15 of the design revision that followed.

Full reports of the two scorers, unchanged: `reports/round-05-C1-C6.md` and `reports/round-05-C7-C12.md`.
