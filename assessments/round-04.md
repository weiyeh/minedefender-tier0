# Assessment round 4

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 5, work orders revision 4 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C12 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C12), read-only, with evidence for every deduction |
| **Average** | **8.83 / 10** |
| Lowest criterion | 7.2 |
| Criteria at or above 9.8 | 5 of 12 |
| Findings | 0 blockers, 10 majors |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 9.8 | Hidden form fields not validated (minor). |
| C2 Delivery | 9.8 | How restore blanks rows not stated (minor). |
| C3 Understanding | 9.6 | Area list not fixed; who may set class D (minors). |
| C4 Owner control | 9.8 | Release approval record had no location (minor). |
| C5 Change quality | 7.8 | Inline-test rule froze ordinary code and its 'checked' claim was wrong; a set in which every change fails never closed. |
| C6 Release | 8.6 | Base-image and image-setting fixes never reached unchanged services. |
| C7 Closing the loop | 7.6 | Item whose change is re-proposed had no status; a class D change needing a protected path could never close its items. |
| C8 Security | 7.8 | A session's practice gate ran git on the worktree before the pointer check; tested code could reach the verdicts. |
| C9 Privacy and the nine rules | 9.8 | Approval record could hold reply text (minor). |
| C10 Resilience and operation | 8.4 | A failed nightly backup had no outcome. |
| C11 Measurement and learning | 9.8 | Active-user count never stored (minor). |
| C12 Executability | 7.2 | No order built the full status command; no mechanism to copy production backups out. |

The findings are headlines. The answer to each is mapped in section 15 of the design revision that followed.

Full reports of the two scorers, unchanged: `reports/round-04-C1-C6.md` and `reports/round-04-C7-C12.md`.
