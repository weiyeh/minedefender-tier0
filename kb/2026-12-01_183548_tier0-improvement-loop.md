---
type: Decision
title: "Tier 0 improvement loop: how the hosted service gets better every week while outside users are onboarded"
description: "The operating loop for Tier 0: four signals in, one weekly review, one change at a time through a single verification gate, staged deployment, and a measured result. Proposed; the parts not yet built are listed."
tags: [tier-0, improvement-loop, process, measurement, deployment, onboarding]
status: draft
generated: { by: claude-fable-5-2, at: 2026-12-01T14:35:48Z }
sources:
  - id: owner
    resource: conversation 2026-12-01
    title: "Owner: Tier 0 needs a virtuous loop to keep improving the user experience while external users are onboarded"
    author: human:weiyeh
  - id: plan
    resource: plan/tier0-conversion-and-retention-upgrade.md
    title: "Extends: Tier 0 upgrade plan, revision 3 (backlog, rules, measurement definitions)"
  - id: rubric
    resource: kb/2026-11-19_040537_website-conversion-and-retention-rubric-v1.md
    title: "Website conversion and retention rubric v1 (the 23 criteria the loop scores against)"
  - id: blockers
    resource: kb/2026-11-18_000853_tier0-blockers-before-outside-users.md
    title: "Tier 0 blockers before outside users"
  - id: gate
    resource: scripts/verify.sh
    title: "The verification gate (created 2026-12-01)"
---

# Tier 0 improvement loop

Status of this note: **proposed by Claude on 2026-12-01, not yet accepted by the owner.**
Section 6 says which parts exist and which do not.

## 1. The loop in one paragraph

Every week, what users did and said is turned into at most a handful of changes. Each change
is written first as an acceptance scenario, built, passed through one gate, deployed to
staging and then to production, and measured against the number it was meant to move. The
result, including "no effect", is written down. Nothing reaches users that the gate has not
passed, and nothing is called an improvement that has not been measured.

## 2. Signals in

| # | Signal | Source | Exists today |
|---|---|---|---|
| S1 | What users do: sign-up, payment, activation, each meaningful action, drop-off per step | First-party event table and the funnel pages on `/admin` (plan items 7.1, 7.2) | No |
| S2 | What users say: a "What was confusing?" box on every logged-in page and at the end of setup, stored in `portal.db`, listed on `/admin` | New; not in the plan | No |
| S3 | What the owner sees: notes from watching each invited user set up a device | A dated note in `kb/` per onboarding session | Can start now |
| S4 | What breaks: gate verdicts, service errors, container health, failed logins and payments | `tmp/verify/latest.json`, service logs, monitoring (plan item 7.6) | Gate only |

S1 and S2 follow rule 7 of the plan: first-party only, no third-party trackers, no
fingerprinting, no cross-site identifiers. S3 is the only signal available before S1 and S2
are built, and with a handful of invited users it is also the richest one.

## 3. The weekly review

One sitting, one output: a dated note `kb/{date}_{time}_tier0-loop-review-{yyyy}-w{nn}.md`.

1. Read the week's signals. For S1, compare each cohort number with the previous week and
   with the baseline, using the definitions in section 4 of the plan.
2. Write each finding as one line: what was observed, how many users, which rubric criterion
   it bears on.
3. Choose the changes for the coming week. Rank by: critical failure first (plan P0), then
   the largest measured drop-off, then the plan's backlog order.
4. For each chosen change, name the number it should move and the guardrail it must not harm
   (30-day retention, refunds, unsubscribes).
5. Record last week's changes: moved the number, did not, or cannot tell yet.

## 4. One change, end to end

1. **Scenario first.** The behaviour is written as a Gherkin scenario in `features/` before
   any code. A change with no observable behaviour (a refactor) names the existing scenarios
   that must stay green.
2. **Build.** One bounded change on its own branch, by one worker.
3. **Gate.** `scripts/verify.sh` must end `PASS`. The verdict file is the evidence; a claim
   without it does not count.
4. **Independent check** for anything touching consent, the audit chain, payment, sign-up,
   the relays or the hosting controller: a reviewer who did not write it.
5. **Staging.** The same images, a second compose project on the same host, with the smoke
   and demo scripts run against it.
6. **Production.** Promote the image tags that passed staging. Keep the previous tags:
   rollback is starting them again. Customer containers and volumes are never recreated by a
   deployment (rule 4 of the plan: nothing is deleted without the customer's request).
7. **Record.** One line in the release log: date, commit, what changed, which number it
   targets.

## 5. Rules the loop may not break

The nine rules in section 3 of the plan apply to every change. Three matter most here:

- Sign-up stays invite-only until counsel's review (R63, R114).
- Privacy by default: a change that makes the first minutes easier may not do it by
  switching anything on for the customer.
- No deceptive patterns, and every experiment declares its metric and guardrails before it
  starts.

## 6. What exists and what must be built, in order

| Order | Piece | State on 2026-12-01 |
|---|---|---|
| 1 | Verification gate `scripts/verify.sh` | Being created and run today |
| 2 | Localhost-only compose override and generated secrets | Being created today |
| 3 | Commits: the repository has none | Owner's decision; needed before branches, rollback or bisecting work |
| 4 | Public alpha profile: TLS in front of the portal, internal ports unpublished, generated secrets, `invited` sign-up, rate limiting, an encrypted path for the customer's proxy connection | Not built (plan 0.1, 0.2, 0.8) |
| 5 | Backups of the portal, hosting and customer volumes | Not built and not in the plan; required by "nothing is deleted" |
| 6 | Staging project and image tags per commit | Not built |
| 7 | Event table and funnel pages (S1) | Not built (plan 7.1, 7.2) |
| 8 | Feedback box (S2) | Not built |
| 9 | Password reset and outbound email | Not built (plan 0.3, 0.4) |
| 10 | Monitoring and alerts | Not built (plan 7.6) |

Until piece 7 exists the loop runs on S3 and S4 only. That is enough for the first invited
users, and it is the reason to watch every one of them set up.

## 7. Before the first outside user

These are not improvements; they are the floor. From the blockers note and the plan's P0:

- The portal is reachable only over HTTPS; the session cookie is `Secure`.
- The customer's device talks to the hosted proxy with `Proxy-Authorization: Basic`. Over
  plain HTTP that password, and every destination host name, cross the internet in clear
  text. The proxy needs TLS (an HTTPS proxy endpoint) or another encrypted path.
- No dev-default secret is in use; ports 8080, 8081 and 8100 to 8104 are not published.
- Sign-up is `invited`; the hosted plan is comped, so no payment is taken.
- The threat model for the hosting controller, which runs as root with the Docker socket, is
  filed (Q115).
- Counsel has answered whether an invited tester is a customer (Q111, Q117).
- Someone is named to answer users, and a manual path exists for a lost password.

## Goal relationship

A product that promises an attacker cannot get in, and that the customer owns their data,
earns trust only if each release is verified and each claim of improvement is measured. The
loop is that discipline applied weekly. See [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md)
and [Blockers before outside users](2026-11-18_000853_tier0-blockers-before-outside-users.md).
