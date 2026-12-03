# Assessment round 17

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 18, work orders revision 17 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.77 / 10** |
| Lowest criterion | 9.0 |
| Criteria at or above 9.8 | 10 of 13 |
| Findings | 0 blockers, 2 majors (one cause) |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 9.0 | After a staging failure traced to one change, the first candidate release was called 'finished' but could still be resumed or rejected, with undefined effects once a newer candidate exists. |
| C6 Release | 9.0 | The same half-finished release would block every later supervised release. |
| C7 Closing the loop | 9.8 | One minor: the published-text mark is not checked again after the candidate. |
| C8 Security | 10.0 | None. |
| C9 Privacy and the nine rules | 10.0 | None. |
| C10 Resilience and operation | 9.8 | One minor: the same 'finished' release, seen as two passages that disagree. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.8 | One minor: nothing said how a program knows which text slot a change alters. |
| C13 Customer ease of use | 9.6 | Two minors: the 'approve harder' flag waived the program's word check for the whole change; the word list would count internal strings such as style names. |

Full reports of the two scorers, unchanged: `reports/round-17-C1-C6.md` and `reports/round-17-C7-C13.md`.
