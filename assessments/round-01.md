# Assessment round 1

| | |
|---|---|
| Date | 2026-12-02 |
| Scored | Design revision 2, work orders revision 1 |
| Rubric | `plan/2026-12-02_tier0-loop-rubric.md`, criteria C1 to C12 |
| Scorers | Two independent reviewers (C1 to C6, C7 to C12), read-only, with evidence for every deduction |
| **Average** | **6.45 / 10** |
| Lowest criterion | 3.4 |
| Criteria at or above 9.8 | 0 of 12 |
| Findings | 2 blockers, 32 majors |
| **Result** | **FAIL** (the pass mark is 9.8 on every criterion, not on the average) |

## Scores

| Criterion | Score | Main findings |
|---|---|---|
| C1 Capture | 8.4 | Daily limit could be bypassed by deleting items; feedback link could not carry the page; notice incomplete. |
| C2 Delivery | 5.8 | BLOCKER: the pull key's SSH options would have refused the tunnel. Restore from backup broke the cursor. |
| C3 Understanding | 7.0 | Triage could not detect duplicates; `needs-person` had no exit; classes for praise and ideas undefined. |
| C4 Owner control | 9.4 | Terminal check overclaimed; `needs-ruling` was a dead end; What's-new text not shown at batch approval. |
| C5 Change quality | 5.6 | No branch base or merge rule; removing a change mid-branch undefined; test-weakening exception; sandbox verdict could never be PASS. |
| C6 Release | 5.6 | Commit baked into every image defeated 'only changed images'; maintenance guard blind to work in progress; burned migrations; backup missed a key file. |
| C7 Closing the loop | 5.8 | Rollback after close left users told 'Released'; items with mixed outcomes had no status; some items had no approved reply path. |
| C8 Security | 3.4 | BLOCKER: AI-written code ran outside the sandbox at candidate time (image build with network, staging with the Docker socket). Build session could edit the gate; propose could read raw feedback and tokens. |
| C9 Privacy and the nine rules | 6.8 | Deletion missed copies (approved batches, logs, backups); briefs could carry personal data; hosting contract changes had no ruling. |
| C10 Resilience and operation | 6.6 | Ops writes not safe to replay; loss of the state folder; Docker disk growth; no timeouts. |
| C11 Measurement and learning | 7.8 | Two measures had no recorded source. |
| C12 Executability | 5.2 | Orders used things built later; no rule for when a batch reaches main; execution-order contract not followed. |

The findings are headlines. The answer to each is mapped in section 15 of the design revision that followed.

Full reports of the two scorers, unchanged: `reports/round-01-C1-C6.md` and `reports/round-01-C7-C12.md`.
