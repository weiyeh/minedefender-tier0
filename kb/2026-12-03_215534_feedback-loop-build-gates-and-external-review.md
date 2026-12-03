---
type: Status Note
title: "Feedback-loop build: the owner's approval gates, the knowledge-base decision rule, and the external review of the plan"
description: "On 2026-12-03 the owner set how the Tier 0 feedback loop is to be built: executors work with no owner intervention except approvals at requirements and release gates, questions are gathered for a question gate, and the delegate decides anything the knowledge bases answer. The same day an external-style review advised against executing the 37 work orders as written. This note records both and the re-plan direction proposed."
tags: [tier-0, feedback-loop, approvals, gates, governance, plan-review, work-orders]
status: draft
generated: { by: claude-fable-5-2, at: 2026-12-03T17:55:34Z }
sources:
  - id: owner
    resource: conversation 2026-12-03
    title: "Owner's statements on gates and decisions"
  - id: design
    resource: plan/2026-12-02_tier0-feedback-loop-design.md
    title: "Loop design, revision 30 (section 14 holds decisions G1 to G14)"
  - id: orders
    resource: plan/2026-12-02_tier0-loop-work-orders.md
    title: "Work orders, revision 29 (37 orders)"
  - id: round29
    resource: assessments/round-29.md
    title: "Rubric round 29: 9.94/10, PASS, scored by instances of the authoring model"
  - id: review
    resource: assessments/2026-12-03_external-plan-review_fable-5-2.md
    title: "Review on the brief prompts/2026-12-03_external-plan-review.md; same model family as the author, not a different vendor"
  - id: policy
    resource: /opt/git/secret-tech/prompts/MANDATORY-AI-MODEL-ROUTING-DELEGATION-EXECUTION-POLICY.md
    title: "Routing and delegation policy v2.2 (roles, limits, QA)"
  - id: loop
    resource: kb/2026-12-01_183548_tier0-improvement-loop.md
    title: "Extends: the Tier 0 improvement loop"
  - id: principles
    resource: kb/2026-12-03_215533_owner-key-principles-and-data-sale-privacy-statements.md
    title: "The owner's key principles of the same day"
---

# Feedback-loop build: gates, decision rule and the plan review

## How the owner wants the build run (owner's statements, 2026-12-03)

- Executors following `/opt/git/secret-tech/prompts/*.md` must be able to build a
  self-improving feedback loop "with no intervention", "except for approvals".
- "approvals would only happen at key gates, like requirements approvals and release
  approvals."
- "there should be a gate for questions which are gathered throughout the build process."
- "Given the principles in {project}/kb /opt/git/minedefender/kb etc, you should be able to
  make the right choice already as long as they align with the kb/. For anything that is
  outside of kb/ you can raise it to me directly."

This narrows ruling O2 of the design ("I will need to approve all of the changes in batch
before we start building a change"), which stays in force for changes the running loop
proposes: that batch approval is a requirements approval, and the release approval is a
release approval.

## The gates, as the delegate reads them

| Gate | While building the loop | Once the loop runs |
|---|---|---|
| Requirements approval | One pack before build work starts: requirements, one clean design, the open decisions, standing grants | The batch approval of proposed changes |
| Question gate | A register of every question raised in the build, each with its answer and the knowledge-base source; the owner may overturn any answer | Not yet defined |
| Release approval | One approval before the built loop goes to production | The release approval of a tested candidate |

- A question the knowledge bases answer is decided by the delegate and logged.
- A question outside them, or one where the plan conflicts with them, goes to the owner
  directly; unrelated work continues.
- A failed assumption that changes the approved requirements returns to a requirements
  approval.

## What the review of 2026-12-03 found

The rubric loop passed the plan at 9.94/10 in round 29. A review on a different brief,
unanchored by the rubric, scored ten aspects between 3 and 6 and gave the verdict: "Build a
thin end-to-end slice first and re-plan from what it teaches. Do not execute the 37 orders
as written." The reviewer was the same model family as the author, so it is not the
independent second vendor the brief was written for.

Findings the delegate checked against the files and agrees with:

- No executor owns merging, gating `main`, clean-up or correction orders; merging was left
  to the owner (F19).
- Names, hook layout, the lock's nesting, the fixture repository and a fault switch are
  used by several orders and owned by none (F07, F08, F09, F15, F16).
- Four checks pass when the thing they check is absent: a skipped gate step
  (`scripts/verify.sh` writes `PASS` after `SKIPPED`), a missing contract transcript, a
  canary the model declines, a cached image build (F10, F12, F02, F28).
- Facts cite line numbers that later orders will move, and a false fact is a mandatory stop
  (F04).
- Orders with 27 and 28 pass conditions do not fit a 40-call budget (F14).
- An image label cannot hold a value computed during the build (F03).
- Three builders use the policy's whole limit of three active agents.
- No order is assigned to haiku.

Where the delegate disagrees:

- F01 (key files in `config/`): the files belong to an unrelated program named `codex`
  that was started by mistake in this repository on 2026-12-03, not to the product. The gap
  in `.gitignore` and the copy's file modes are real.
- F21 (approvals signed with a hardware token): out of proportion before a production host
  exists; decide at the release gate.
- Deferring unattended building, and dropping n8n: the first is the goal and the second is
  ruling O1.

## The re-plan direction (proposed by the delegate, not approved)

1. Spikes: session confinement with a strict canary; one real image built offline in the
   staging machine; the gate with no network; how many wording fixes touch a quoted test
   string.
2. Foundations: repository and first commit; a gate that fails closed; one registry of
   shared names and conventions; the fixture repository; the design rewritten as one
   document.
3. A thin slice on real parts: one item of feedback from the portal, through pull and
   triage, to an approved fix deployed to a local production with a backup.
4. Automation, re-planned from what the slice teaches.
5. Rehearsal in a clone, then production.

Roles follow the routing policy: Fable answers design questions and reviews packages, an
opus executor per phase integrates and gates, builders are opus or sonnet, haiku scouts
refresh each order's facts, and QA re-runs the gate itself.

## One conflict with the principles

Decision G11 of the design recommended sending customers' feedback text to a remote AI
provider for triage, with a notice. Architectural Principle 1 forbids a remote LLM API for
any request holding customer context or a derivative, and the owner's principle 6 of
2026-12-03 allows frontier models in the cloud layers only where no LocalDefender data can
leak. Feedback is free text and may hold such data. The delegate's recommendation is now a
local model for triage, with frontier build sessions seeing only a brief that holds no
customer text. The owner has not decided (OQ-04 in
`/opt/git/minedefender/docs/open_questions.md`).

## State on 2026-12-03

Nothing is built, committed or approved. The passed plan files are unchanged. The
requirements pack is not written.
