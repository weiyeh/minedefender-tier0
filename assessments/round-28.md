# Assessment round 28

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 29, work orders revision 28 (contracts first; 37 orders) |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.86 / 10** |
| Lowest criterion | 9.0 |
| Criteria at or above 9.8 | 12 of 13 |
| Findings | 0 blockers, 1 major, 4 minors |
| **Result** | **FAIL** (C8 Security is below 9.8) |

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 9.8 | One minor: how the personal-data check is run over the fixture corpus, where there is no source text to compare with. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 9.8 | One minor: tests were kept out of the real loop home but not out of the real pinned-scripts directory. |
| C6 Release | 9.8 | One minor: the same cause as C8, as it affects the candidate's steps. |
| C7 Closing the loop | 10.0 | None. |
| C8 Security | 9.0 | One major: the regression run inside a candidate could be triggered by a loop-built set (through the one map file such sets may change), running AI-written code on the host outside the sandbox. The design's stated reason why this could not happen was wrong. |
| C9 Privacy and the nine rules | 10.0 | None. |
| C10 Resilience and operation | 10.0 | None. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.8 | One minor: two orders change `scripts/dc.sh` without listing it in their files. |
| C13 Customer ease of use | 10.0 | None. |

Full reports of the two scorers, unchanged: `reports/round-28-C1-C6.md` and `reports/round-28-C7-C13.md`.
