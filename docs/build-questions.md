# Build question register: Tier 0 feedback loop

Every question raised while the loop is built, with its answer and where the answer comes
from. Kept by the architect (Claude, Fable). Rule set by the owner on 2026-12-03: a
question the knowledge bases answer is decided by the architect and logged here; a question
outside them, or one where the plan conflicts with them, is raised to the owner directly.
The owner may overturn any answer.

Sources: `kb/` is this repository's knowledge base; `MD kb/` is
`/opt/git/minedefender/kb/`; "plan" is `plan/2026-12-03_tier0-loop-build-plan.md`.

## Answered from the knowledge base

| # | Date | Asked by | Question | Answer | Source |
|---|---|---|---|---|---|
| BQ-01 | 2026-12-03 | architect | Where does the working copy live (G2)? | `/mnt/tmp/minedefender-tier0` | `CLAUDE.md`: keep the working copy on ext4 |
| BQ-02 | 2026-12-03 | architect | Which branch holds the first commit, when no agent may commit to `main`? | `integration`; `main` stays unborn until the owner merges | owner's instruction of 2026-12-03 |
| BQ-03 | 2026-12-03 | architect | May a gate step be skipped when its tool is missing? | No. A missing tool is a failure; every step must leave a complete artifact | owner's instruction of 2026-12-03; plan section 6 |
| BQ-04 | 2026-12-03 | architect | Are the two stray `config/` folders part of the product? | No. They were made by an unrelated program started by mistake; they are not copied or committed | `kb/2026-12-03_215534_feedback-loop-build-gates-and-external-review.md` |
| BQ-05 | 2026-12-03 | architect | Where is a value computed during an image build recorded, since it cannot be a label? | In the file `/etc/md/content-id` inside the image | plan section 8, K4 |

## Raised to the owner

| # | Date | Question | Why the knowledge base does not settle it | Blocks |
|---|---|---|---|---|
| BQ-06 | 2026-12-03 | May WO-00 run: stop the stack, copy the repository to ext4, make the first commit on `integration`, restart the stack from the new path? | It stops a running stack and makes the first commit; the permission check asked for the owner's word. On 2026-12-04 the owner said the owner will make the first commit | Everything |
| BQ-10 | 2026-12-04 | Are approvals signed with a hardware key, and is it a fingerprint key (YubiKey Bio series)? The owner raised both and is considering them | Not in the knowledge base for the operator; R78 and R80 cover the customer's fob only | 15b, 17b, 17d (levels 7 to 13) |
| BQ-09 | 2026-12-04 | Does the owner give G10 (one ruling for the loop's contract changes), G12 (image build and stack changes, `age`, `CLAUDE.md` amendments) and G9 (unattended AI sessions)? | They are the owner's decisions in design section 14; `CLAUDE.md` requires a recorded ruling for a contract change | Every order except 01 and 12 |
| BQ-07 | 2026-12-03 | May customers' feedback text go to a remote model for triage (G11, OQ-04)? | The plan conflicts with architectural Principle 1 and the owner's principles 5 and 6 | WO-13 (triage part), WO-14 |
| BQ-08 | 2026-12-03 | May the limit of three active agents be raised, so a level of four orders runs at once with QA beside it? | Routing policy section 5: only the operator may raise it | Nothing; speed only |

## Escalations (three failed QA rounds on one order; routing policy section 10)

| # | Date | Order | Repeated failure | Root cause | Changed strategy |
|---|---|---|---|---|---|
| E-01 | 2026-12-04 | 01 | Score item B2 failed three rounds: each fix left another way for the caller of the gate to obtain a wrong `PASS` (flag, then environment variable) | A defect in the specification, not the builder: the order let the caller supply the commit and tree state, and treated the result like one read from git. The floor rule compared one parent only | The specification is changed: a verdict records its `provenance`; supplied values never produce the repository's evidence file; the flags are refused wherever a `.git` exists. The floor is compared with its whole history. A new opus builder continues from the handover |
