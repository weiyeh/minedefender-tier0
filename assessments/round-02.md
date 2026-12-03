# Assessment round 2

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 3, work orders revision 2 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C12 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C12), read-only, with evidence for every deduction |
| **Average** | **7.43 / 10** |
| Lowest criterion | 2.6 |
| Criteria at or above 9.8 | 2 of 12 |
| Findings | 0 blockers, 26 majors |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 9.2 | Page path lost through login; links shown when feature off; private-site pages not covered. |
| C2 Delivery | 7.6 | Ids reused after a restore; deletions resurrected after a restore. |
| C3 Understanding | 9.8 | No check that every input item appears in the batch (minor). |
| C4 Owner control | 8.8 | No path when the owner refuses a release. |
| C5 Change quality | 7.4 | 'main is always live' conflicted with supervised work; test-weakening check missed cases and over-blocked product code. |
| C6 Release | 2.6 | Images could not be built offline with today's Dockerfile; staging tests needed the internet; production check could not pass; staging backup key undesigned; hosting maintenance flag lost on restart. |
| C7 Closing the loop | 6.6 | 'Released' shown when a fix reaches new accounts only; no approval path for an item linked to an existing change; undecided whether batches can overlap. |
| C8 Security | 5.8 | n8n would have listened on all interfaces; pull key could remote-forward; deployed images not proven to be the reviewed build; build-session files read before the protected-path check. |
| C9 Privacy and the nine rules | 7.8 | Weekly note and backlog held users' words beyond deletion; false claim that production data cannot leave staging. |
| C10 Resilience and operation | 7.6 | Loop owner could never be reset; no state after a failed promote. |
| C11 Measurement and learning | 9.8 | Release approval time not recorded (minor). |
| C12 Executability | 6.2 | Offline image build unowned; WO-14 depended on a parallel order; parallel orders edited the same files. |

The findings are headlines. The answer to each is mapped in section 15 of the design revision that followed.

Full reports of the two scorers, unchanged: `reports/round-02-C1-C6.md` and `reports/round-02-C7-C12.md`.
