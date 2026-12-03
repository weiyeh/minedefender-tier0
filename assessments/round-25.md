# Assessment round 25

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 26, work orders revision 25 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C13 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C13), read-only, with evidence for every deduction |
| **Average** | **9.97 / 10** |
| Lowest criterion | 9.8 |
| Criteria at or above 9.8 | 13 of 13 |
| Findings | 0 blockers, 0 majors, 2 minors |
| **Result** | **PASS** (every criterion is at or above 9.8) |

This is a pass of the **design and its work orders**, as the rubric's section 1 defines: independent reviewers, reading them against the repository and this host, found nothing that would stop the loop from working and nothing left for a builder to decide beyond two small details. It is not evidence that a built loop works; that is scored again, from evidence, by work order WO-19.

## Scores

| Criterion | Score | Findings |
|---|---|---|
| C1 Capture | 10.0 | None. |
| C2 Delivery | 10.0 | None. |
| C3 Understanding | 10.0 | None. |
| C4 Owner control | 10.0 | None. |
| C5 Change quality | 10.0 | None. |
| C6 Release | 9.8 | One minor: when the portal could not be reached as maintenance was switched on, the portal that starts next runs briefly with its own flag off while hosting's is on. Nothing can be started and nothing is lost; a customer may see a generic error page instead of 'Back in a few minutes'. |
| C7 Closing the loop | 10.0 | None. |
| C8 Security | 10.0 | None. |
| C9 Privacy and the nine rules | 10.0 | None. |
| C10 Resilience and operation | 10.0 | None. |
| C11 Measurement and learning | 10.0 | None. |
| C12 Executability | 9.8 | One minor: the new maintenance command in WO-17b should also cite design 4.4, name WO-05b as a dependency, and say where it reads its two tokens and how it reaches hosting. |
| C13 Customer ease of use | 10.0 | None. |

## The two minors carried forward

The passed revisions are left exactly as scored. These two are to be folded into the orders they belong to when those orders are issued:

1. **C6-1** (for WO-17d and WO-17e): after the portal service has been brought up, in promote step 4 and in a rollback, run `md-deploy maintenance on` again before `check`, so the portal's own flag is on.
2. **C12-1** (for WO-17b): add design 4.4 (the maintenance row, `hosting_down`) to its SPEC; add WO-05b and WO-10 to its dependencies; add a FACTS line saying the two tokens come from `/opt/minedefender/env` and how hosting is reached on production (publish its port on loopback in the production file, WO-08, or `docker exec`).

Full reports of the two scorers, unchanged: `reports/round-25-C1-C6.md` and `reports/round-25-C7-C13.md`.
