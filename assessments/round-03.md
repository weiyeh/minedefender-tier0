# Assessment round 3

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 4, work orders revision 3 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C12 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C12), read-only, with evidence for every deduction |
| **Average** | **8.23 / 10** |
| Lowest criterion | 6.2 |
| Criteria at or above 9.8 | 3 of 12 |
| Findings | 0 blockers, 16 majors |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 9.6 | Login redirect dropped the query; no way for the layout to know the feature is on (minors). |
| C2 Delivery | 8.6 | Local files keyed by bare id collide after a restore; a reply could land on another user's item. |
| C3 Understanding | 9.8 | Area list had no entry for device or site problems (minor). |
| C4 Owner control | 9.8 | Owner's edits not re-checked at approval (minor). |
| C5 Change quality | 7.6 | Tests could be weakened by added lines or Cargo.toml settings; set membership after failure or park undefined. |
| C6 Release | 7.6 | Settings-only changes never deployed; a set's candidate could undo a supervised release. |
| C7 Closing the loop | 6.4 | A change rejected at approval left items at 'Received' for good; class D items had no way out; What's-new not qualified for new-accounts-only fixes. |
| C8 Security | 6.2 | Gate code could change the worktree after the tree check; tree check blind to git-ignored files; production tokens shared the local stack's file. |
| C9 Privacy and the nine rules | 9.6 | CLAUDE.md gate wording; blanked row keeps a marker (minors). |
| C10 Resilience and operation | 7.6 | `candidate-failed` had no exit; supervised release while a set is open undefined. |
| C11 Measurement and learning | 9.8 | Clocks compared despite saying otherwise (minor). |
| C12 Executability | 6.2 | WO-14 ran beside WO-07 but needed it; parallel builders shared one checkout and Docker project; compose build broken after the offline build. |

The findings are headlines. The answer to each is mapped in section 15 of the design revision that followed.

Full reports of the two scorers, unchanged: `reports/round-03-C1-C6.md` and `reports/round-03-C7-C12.md`.
