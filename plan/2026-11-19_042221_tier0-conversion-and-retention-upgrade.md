---
type: Plan
title: "Tier 0 upgrade plan: conversion and retention, targeted at 5/5 on every rubric criterion"
description: "Revised plan for the Tier 0 site. Every one of the rubric's 23 criteria has the actions, the evidence and the acceptance test needed to earn 5/5. Supersedes the four-phase plan given in conversation on 2026-11-19."
status: proposed (nothing in it is built; owner decisions listed in section 9)
revision: 3
generated: { by: claude-fable-5-2, at: 2026-11-19T09:22:21Z }
supersedes: plan/2026-11-19_041055_tier0-conversion-and-retention-upgrade.md
rubric: kb/2026-11-19_040537_website-conversion-and-retention-rubric-v1.md
sources:
  - docs/architecture/20261117_054155_tier0_portal_information_architecture.md
  - kb/2026-11-18_000842_tier0-knowledge-map.md
  - kb/2026-11-18_000853_tier0-blockers-before-outside-users.md
  - kb/2026-11-18_000854_tier0-real-payment-path.md
  - kb/2026-11-18_000856_tier0-open-decisions-for-the-owner.md
  - kb/2026-11-18_125443_tier0-customer-owns-controls-and-monetizes-their-data.md
  - kb/privacy_law/findings_cross-country.md
  - kb/2026-11-19_042221_tier0-privacy-terms-ownership-and-law-of-the-land.md
---

# Tier 0 upgrade plan: conversion and retention

The latest revision of this plan is always `plan/tier0-conversion-and-retention-upgrade.md`
(a symlink to the newest dated file). Dated files are not edited after they are written; a
change is a new dated file and a moved symlink.

## 1. What this plan is, and what "10/10" can honestly mean

The rubric gives a criterion 4 or 5 only on **evidence of effectiveness**. A document cannot
supply that. So this plan does two things for every criterion:

1. **Design:** the build work that removes every weakness the rubric names.
2. **Evidence:** the measurement, the threshold decision and the acceptance test that must be
   met with real users before the criterion is claimed at 5/5.

A criterion is "done" only when both are met. Until users exist, the honest score of a
perfectly executed design is 3/5 per criterion (60/100, provisional). Section 8 gives the
stage at which each band becomes reachable. No uplift figures are invented anywhere below;
targets are set from the first measured baseline, not before it.

## 2. Baseline

Scored on 2026-11-19 from the code and the knowledge base, not from a browser or from users.

| Category | Weight | Site today | Revision 1 of the plan | This plan, design complete | This plan, evidence complete |
|---|---:|---:|---:|---:|---:|
| C1 Guest discovery | 10 | 3.6 | 6.0 | 6.0 | 10 |
| C2 Guest return | 10 | 2.6 | 3.4 | 6.0 | 10 |
| C3 Registration and activation | 15 | 4.0 | 9.0 | 9.0 | 15 |
| C4 Registered and free-user retention | 20 | 3.0 | 5.6 | 12.0 | 20 |
| C5 Paid conversion | 15 | 4.0 | 6.0 | 9.0 | 15 |
| C6 Paying retention and expansion | 20 | 5.2 | 8.4 | 12.0 | 20 |
| C7 Measurement, trust, accessibility | 10 | 2.0 | 2.8 | 6.0 | 10 |
| **Total** | **100** | **24.4** | **41.2** | **60.0** | **100** |

Critical failures today (each blocks an Excellent verdict regardless of score): payment is
simulated; no HTTPS; published default secrets; password reset does not work; privacy notice
and terms are placeholders.

## 3. Rules this plan may not break

From the owner's rulings and stated principles. Where a conversion technique conflicts with
one of these, the rule wins and the plan says so.

1. **Metadata only, never interception** (R4, R21). No page may suggest otherwise.
2. **Privacy by default** (R1, R8, R48). Nothing is collected until the customer switches it on.
3. **Tier 0 never sells data and promises no earnings** (R1; decision D3 not adopted).
4. **The customer owns, controls and monetizes their data. Nothing is deleted or altered
   without their request.** Not on a timer, not on cancellation, not on a failed payment, not
   by an administrator. This shapes sections 5.4 and 5.6.
5. **Sign-up is invite-only until counsel's review** (R63, R114). Legal text and the lessons
   are unvetted until then.
6. **No deceptive patterns.** No pre-ticked boxes, no hidden cancellation, no false urgency,
   no confirm-shaming. The rubric prohibits them and so does the product's promise.
7. **The site measures itself the way it tells customers to expect:** first-party only, no
   third-party trackers, no fingerprinting, no cross-site identifiers.
8. **Marketing messages follow the per-country consent table** worked out on 2026-11-19
   (opt-in everywhere; suppression applied at send time).
9. **The privacy terms say three things** (owner, 2026-11-19): you own your data; we do
   nothing with it unless you ask; the law of the place where it physically sits applies,
   and each instance states what the government there may do to the hosted copy and to data
   in the home. One counsel-approved variant per jurisdiction; no fallback to another
   country's text. See `kb/2026-11-19_042221_tier0-privacy-terms-ownership-and-law-of-the-land.md`.

## 4. Definitions the measurements depend on

These are fixed before any number is reported (rubric sections 7 and 8).

| Term | Definition |
|---|---|
| Guest | A browser with no session. Counted per day by a first-party counter with no stored identifier, unless the guest has accepted the optional "remember my progress" cookie. |
| Meaningful guest action | Completes the browser-disclosure check, completes a walkthrough step, opens the sample dashboard, uses the host look-up, or finishes a lesson. |
| Registered | Account created and email confirmed. |
| Activated | First connection from the customer's own device is seen **and** the customer has made at least one switch decision. This is the single activation event. |
| Meaningful return | A logged-in session with at least one of: a switch or notice decision, a tracker-view or weekly-summary view, a lesson finished, a device added, a data download. Opening the site alone does not count. |
| Paying | A real payment has settled; refunds and reversals remove the customer from the cohort. |
| Cohort | Keyed by the calendar week of the entry event (first visit day for guests, registration, activation, first payment). Windows: 7 and 30 days for guests and free members; 30 and 90 days and each renewal for paying customers. |
| Analysis unit | The account, never the session. Guests: the day-count, or the optional cookie where accepted. |

## 5. The work, by rubric category

Each item names the criterion it serves. Effort: S (days), M (one to two weeks), L (longer).
Confidence is in the design reasoning, not in a measured effect.

### 5.0 Phase 0: remove the critical failures (blocks everything else)

| # | Work | Serves | Effort | Acceptance test |
|---|---|---|---|---|
| 0.1 | HTTPS on a real domain in front of the portal; `Secure` session cookie; HSTS | C7.3, C1.3 | M | TLS scan passes; no page loads over HTTP |
| 0.2 | Generated production secrets; internal ports unpublished; sign-up `invited` | C7.3 | S | Compose production profile has no published default |
| 0.3 | Outbound email service (owner chooses provider) with SPF, DKIM, DMARC | C3.3, C4.3, C5.3 | M | Password-reset email arrives and works end to end |
| 0.4 | Password reset and email confirmation | C3.1, C3.3 | M | Acceptance feature: reset, expiry, reuse refused, no account enumeration |
| 0.5 | Real payment processor behind the existing `Processor` adapter: test mode first; subscriptions with renewal; signed webhook with replay protection | C5.3, C6.3 | L | Test-mode purchase, renewal, failed renewal and refund all reconcile with the portal's payment rows |
| 0.6 | Prices, billing interval, cancellation and refund terms decided and published | C5.2, C1.3 | owner | Every plan card states price, interval, renewal and refund without "placeholder" |
| 0.7 | Privacy notice and terms approved by counsel | C1.3, C7.3 | owner + counsel | Published through the legal slots, by an administrator |
| 0.10 | Privacy terms in three parts: ownership (fixed text), where the data sits, and what the government there may do. Instance jurisdiction setting; `jurisdiction:<code>` variant for the legal slots; sign-up refused while the instance has no published variant. United States variant first. | C1.3, C7.3 | M + counsel | An instance with no variant for its jurisdiction cannot open sign-up; the US text is approved by counsel |
| 0.11 | Research government access law (search, seizure, compelled disclosure, protection of the home) for each further jurisdiction before its variant is written; the privacy law section does not cover it | C1.3 | L per country | A sourced note per jurisdiction in `kb/privacy_law/` |
| 0.8 | Rate limiting on login, sign-up, reset and the proxy | C7.3 | M | Abuse test is throttled; a normal user is not |
| 0.9 | Browser and real-device review of every page and of device setup on iPhone, Android, Windows, Mac | C7.3, C3.2 | M | Written results per page and device; defects filed |

### 5.1 C1 Guest discovery and first-session conversion (10 points)

| # | Work | Serves | Effort | Acceptance test |
|---|---|---|---|---|
| 1.1 | Rewrite the start page in outcomes: what you will see, in how many minutes, at what price. Remove "container" and every internal ruling tag. One primary action per screen. | C1.1 | S | Five-second test with five outside readers: each can say what it is and what to do next |
| 1.2 | The mission line and the warrant argument on the start and About pages, in counsel-approved wording | C1.1, C1.3 | S (after counsel) | Published through slots |
| 1.3 | Interactive sample dashboard at `/demo`: a week of example connections, the switchboard, the tracker's view. Clearly labelled as example data. No account needed. | C1.2 | M | A guest reaches the tracker's view in two clicks from the start page |
| 1.4 | Walkthrough: the existing browser-disclosure panel becomes three steps (what this page learned, what your connections would add, how the switches work), ending at sign-up or the waitlist | C1.2 | M | Completion is counted as a meaningful guest action |
| 1.5 | Trust block on the start page: what is recorded and what is not (fixed text), where it is stored, price, "cancel any time; your data stays yours until you ask us to remove it" | C1.3 | S | Fixed statements are code, not editable slots |
| 1.6 | Security page: how metadata-only works, what the audit chain proves, what Tier 0 cannot protect against | C1.3 | S | Linked from footer and checkout |
| 1.7 | Performance budget: pages render without script; largest page under a stated weight | C1.2, C7.3 | S | Measured on a mid-range phone on a slow connection |

**5/5 evidence:** landing-to-meaningful-action rate and guest-to-registration rate measured
for at least four consecutive weekly cohorts, with the copy and walkthrough each shown to
beat their predecessor in a controlled test (5.7).

### 5.2 C2 Guest return and re-engagement (10 points)

| # | Work | Serves | Effort | Acceptance test |
|---|---|---|---|---|
| 2.1 | Host look-up at `/lookup`: a guest types a host name and sees which kind of connection it is and what contacting it reveals, from the existing connection-class catalogue. The portal fetches nothing from the named host. | C2.1 | M | Works with no account; unknown hosts answer honestly |
| 2.2 | Browser-disclosure check becomes repeatable: "check again", with a plain explanation of what changed since last time when the guest has accepted the progress cookie | C2.1 | S | No identifier stored without that acceptance |
| 2.3 | Lessons expanded to the applicable ones from the twelve-lesson programme, in the five-part structure (enhancement E5), each with a stable address | C2.1, C2.2 | M (after counsel) | Every lesson has "what it does not mean" |
| 2.4 | A dated "what is new" page and feed: new lessons, newly classified kinds of connection, product changes. Real updates only. | C2.2 | S | Each entry is dated; nothing is manufactured to look new |
| 2.5 | Optional progress cookie: resumes the walkthrough and lessons. Off unless accepted; one click to forget. | C2.3 | S | Without it, nothing persists |
| 2.6 | Waitlist with double opt-in while sign-up is invite-only: one email when an invitation is available, nothing else | C2.3, C3.1 | S (needs 0.3) | Consent record kept; unsubscribe works at once |
| 2.7 | Search visibility: titles, descriptions, a sitemap, readable addresses for lessons and look-ups | C2.3 | S | Pages validate; sitemap lists every public page |

**5/5 evidence:** 7- and 30-day meaningful guest return measured by cohort, and
returning-guest-to-registration conversion reported separately from first-visit conversion.

### 5.3 C3 Guest-to-registered conversion and activation (15 points)

| # | Work | Serves | Effort | Acceptance test |
|---|---|---|---|---|
| 3.1 | Passkey sign-up and login, with email-and-password kept as the alternative. Email and one secret only; invite code pre-filled from the invitation link. | C3.1 | M | Sign-up completes in under a minute on a phone |
| 3.2 | Inline validation, correct keyboard types, errors that keep what was typed | C3.1, C3.3 | S | Form survives every error path with fields intact |
| 3.3 | Activation happens automatically after payment, with a progress page; the separate "activate" click goes | C3.2 | S | Paid to container-ready with no extra action |
| 3.4 | One-tap device setup: iPhone and Mac configuration profile, a QR code, a proxy auto-config address, a copy button per field | C3.2 | L | Tried on real devices (0.9); steps counted per device before and after |
| 3.5 | **First-run choice screen** so the internet keeps working: the customer picks "let my browsing through, record nothing", "let it through and record it", or "decide each kind myself". No option is pre-selected. (Owner decision 9.2.) | C3.2 | M | With either of the first two, the first website loads immediately; the choice is in the audit chain as the customer's own |
| 3.6 | The verify step refreshes itself and announces the first connection | C3.2 | S | No manual refresh needed |
| 3.7 | One signed-in home. `/app`, `/my` and `/c/<handle>` redirect to it; header links that only redirect are hidden. | C3.2 | M | One address answers "where do I go" |
| 3.8 | What the guest did carries over: audience choice, plan choice, lessons finished and walkthrough answers attach to the new account when the progress cookie was accepted | C3.3 | S | Verified by an acceptance scenario |
| 3.9 | Interrupted sign-up, payment or setup resumes at the same step from any device | C3.3 | S | Next-step panel covers every state |

**5/5 evidence:** registration completion, abandonment by step, activation rate and time from
registration to activation measured per cohort; activation shown to predict 30-day
meaningful retention.

### 5.4 C4 Registered and free-user retention (20 points)

The site has no free product today: an account without a plan can do nothing. This category
cannot score without one. (Owner decision 9.1.)

| # | Work | Serves | Effort | Acceptance test |
|---|---|---|---|---|
| 4.1 | **Free member state**, needing no container: lesson progress, saved look-ups, saved disclosure checks, the sample dashboard, a monthly privacy briefing | C4.1 | M | A member with no plan has a home page with something to do |
| 4.2 | Optional time-limited trial of the hosted plan. At the end the customer chooses; if they do not pay, collection and the proxy stop, **and the data stays until they ask for it to be removed or download it** (rule 4). | C4.1, C5.1 | M (owner decision 9.3) | End-of-trial path deletes nothing |
| 4.3 | Persistent, personal state: where they left off, their devices by name, preferences, lesson progress | C4.2 | S | Returning member resumes in one click |
| 4.4 | Lifecycle messages, each sent only with the matching consent: confirm email, welcome, one "finish setup" reminder, the briefing. A preference centre with one switch per kind and a one-step unsubscribe. | C4.3 | M (needs 0.3) | Suppression checked at send time; consent record holds time, wording and source |
| 4.5 | In-product next action on the home page, one at a time, dismissible | C4.3 | S | Never more than one prompt |
| 4.6 | Cohort retention report on the admin page: 7- and 30-day meaningful return by registration week and by activation week; dormancy (no meaningful return in 30 days) and reactivation | C4.4 | M | Report reproduces from raw events by a second query |
| 4.7 | Dormant-member message: one, consented, with a real reason to return (a new lesson, a new kind of connection classified) | C4.3, C4.4 | S | Sent once; reactivation measured |

**5/5 evidence:** at least eight weekly cohorts with 30-day windows closed; retention stable
or improving; each lifecycle message tested against not sending it, with unsubscribe and
complaint rates as guardrails.

### 5.5 C5 Registered-to-paying conversion (15 points)

| # | Work | Serves | Effort | Acceptance test |
|---|---|---|---|---|
| 5.1 | Upgrade offers appear where the limit is met: free member asks about their own traffic (hosted plan); a hosted customer sees a coverage gap such as a device the proxy cannot cover (LocalDefender, enhancement E4). No earnings claims. | C5.1 | M | Each offer names the limit that triggered it |
| 5.2 | Plans page: comparison table of what each plan sees and does not see, real prices, interval, renewal, cancellation and refund terms, billing questions answered | C5.2 | S (needs 0.6) | No hidden condition; every limitation stated |
| 5.3 | Checkout: one confirmation screen, then the processor's hosted page; wallet payments where the processor offers them; clear errors with a way back; confirmation page and emailed receipt | C5.3 | M (needs 0.5) | Mobile purchase completes; declined card recovers without re-entering the plan |
| 5.4 | Failed-payment recovery: notice in the product and by email, a retry schedule, an update-card page. While unpaid, the proxy and collection pause; **nothing is deleted** (rule 4). | C5.3, C6.3 | M | Lapsed account's data is intact and downloadable |
| 5.5 | Payment rows reconcile with funnel counts daily | C5.3, C7.1 | S | Mismatch raises an admin alert |

**5/5 evidence:** registered-to-paid, trial-to-paid, checkout completion and payment success
measured per cohort and reconciled to processor records; pricing page and offer timing each
tested.

### 5.6 C6 Paying-customer retention and expansion (20 points)

| # | Work | Serves | Effort | Acceptance test |
|---|---|---|---|---|
| 6.1 | Weekly summary on the home page and, with consent, by email: kinds of connection seen, what you allowed and refused, what a tracker would have learned, what changed since last week | C6.1 | M | Built from the customer's own records; states what is not covered |
| 6.2 | Dashboard summary line and sections in order of use; lessons shown in context beside the data they explain | C6.1 | M | Summary answers "what happened" without scrolling |
| 6.3 | Scheduled audit-chain verification with a visible result and a notice on failure (enhancement E6) | C6.1, C7.3 | M | A tampered chain produces a customer notice |
| 6.4 | Device health: per-device "last seen", and a notice when a set-up device goes quiet | C6.1 | M | Needs per-device credentials; owner decision 9.6 |
| 6.5 | Paying-cohort report: 30- and 90-day meaningful retention, renewal rate, churn, refunds, by plan and by acquisition week; lifetime value once prices exist | C6.2 | M | Reconciles with payment rows |
| 6.6 | Billing self-service: receipts, update card, change plan, cancel in two clicks from the account page. Cancelling stops billing and collection. The customer is then offered, not forced, to download or remove their data. | C6.3 | M (needs 0.5) | Cancel path has no obstacle and deletes nothing unasked |
| 6.7 | Optional one-question cancellation reason, skippable | C6.2 | S | Reasons reported with churn |
| 6.8 | Support: a help centre written from real setup failures, a contact form with a stated response time, and someone who answers | C6.3 | M + owner | Test message answered within the stated time |
| 6.9 | Migration status the customer can follow end to end (enhancement E8) | C6.4 | M | Each step audited |
| 6.10 | Voluntary referral: a personal invitation link. Any reward is disclosed; nothing is sent on the customer's behalf. | C6.4 | S (owner decision 9.5) | No contact import |
| 6.11 | Coming back: a lapsed or cancelled customer signs in and resumes with their data as they left it; one consented message when something material changes | C6.4 | S | Reactivation measured |

**5/5 evidence:** renewal cohorts through at least three renewal cycles; churn with reasons;
expansion (hosted to LocalDefender) and referral conversion measured; contribution margin per
customer known from the measured resource budget (enhancement E9).

### 5.7 C7 Measurement, trust, accessibility and experimentation (10 points)

| # | Work | Serves | Effort | Acceptance test |
|---|---|---|---|---|
| 7.1 | First-party event table: guest actions (counted without identifiers), registration, confirmation, payment, activation, each meaningful action, renewal, cancellation. Bots filtered; duplicates removed; missing data flagged. | C7.1 | M | Every number in sections 5.1 to 5.6 reproduces from this table |
| 7.2 | Funnel and cohort pages on `/admin`, with the definitions of section 4 printed beside each number | C7.1 | M | Sessions, accounts and payments never mixed in one ratio |
| 7.3 | Guest-to-account link only through the accepted progress cookie; disclosed in the privacy notice | C7.1 | S | No link exists without acceptance |
| 7.4 | Experiments on the existing content-variant system: random, sticky assignment per account or per accepted cookie; one primary metric and named guardrails (30-day retention, refunds, unsubscribes) declared before the start; a written result for every test, including failures | C7.2 | M | An A/A test shows no difference |
| 7.5 | Accessibility to WCAG 2.2 AA: audit, then fix; keyboard and screen-reader passes of sign-up, payment, setup, switches, cancel. The removal prompt gets a proper focus trap. | C7.3 | M | Audit report with zero blocking defects |
| 7.6 | Monitoring and alerting: uptime, error rates, payment and email failures, container health; a public status page | C7.3 | M | A forced failure pages someone |
| 7.7 | A written "no deceptive patterns" checklist applied to every change | C7.3 | S | Checklist in the review template |
| 7.8 | The threat model that should precede exposing the hosting controller (Q115) | C7.3 | owner + L | Filed before the alpha |

**5/5 evidence:** an independent recount of the funnel matches; at least three completed
experiments with guardrails; accessibility audit passed; monitoring shown to catch a real
fault.

## 6. Every criterion: the exact route to 5/5

| ID | Criterion | Weight | Design work | Evidence that earns 5/5 |
|---|---|---:|---|---|
| C1.1 | Value proposition | 4 | 1.1, 1.2 | Comprehension test passed; copy tested against predecessor |
| C1.2 | Path to first useful experience | 4 | 1.3, 1.4, 1.7 | Guest first-meaningful-action rate measured over four cohorts |
| C1.3 | Credibility | 2 | 0.6, 0.7, 0.10, 0.11, 1.5, 1.6 | Counsel-approved text live; no placeholder anywhere |
| C2.1 | Repeatable guest utility | 4 | 2.1, 2.2, 2.3 | Repeat use of look-up and check measured |
| C2.2 | Freshness | 3 | 2.3, 2.4 | Dated updates published on a kept schedule for a quarter |
| C2.3 | Return paths | 3 | 2.5, 2.6, 2.7 | 7- and 30-day meaningful guest return reported |
| C3.1 | Registration simplicity | 5 | 0.4, 3.1, 3.2 | Completion and abandonment by step measured |
| C3.2 | Post-signup value | 6 | 3.3 to 3.7 | Activation rate and time to activation per cohort |
| C3.3 | Continuity and recovery | 4 | 0.4, 3.2, 3.8, 3.9 | Recovery and resume paths pass acceptance tests and are used |
| C4.1 | Recurring utility | 7 | 4.1, 4.2 | Free-member meaningful return sustained over eight cohorts |
| C4.2 | Persistent experience | 4 | 4.3 | Resume used; preferences respected |
| C4.3 | Lifecycle engagement | 4 | 4.4, 4.5, 4.7 | Each message beats no message, guardrails clean |
| C4.4 | Retention effectiveness | 5 | 4.6 | Cohort report independently reproduced |
| C5.1 | Upgrade relevance | 5 | 5.1, 4.2 | Offer acceptance measured by trigger |
| C5.2 | Pricing communication | 5 | 0.6, 5.2 | Low refund and billing-complaint rate, measured |
| C5.3 | Checkout completion | 5 | 0.5, 5.3, 5.4, 5.5 | Checkout completion and payment success reconciled |
| C6.1 | Continuing paid value | 7 | 6.1 to 6.4 | Paid meaningful retention at 30 and 90 days |
| C6.2 | Long-term retention | 5 | 6.5, 6.7 | Three renewal cycles of cohort data with reasons |
| C6.3 | Billing and support | 4 | 6.6, 6.8, 5.4 | Support response time and billing error rate measured |
| C6.4 | Expansion and referral | 4 | 6.9, 6.10, 6.11 | Upgrade, referral and reactivation conversion measured |
| C7.1 | Instrumentation | 4 | 7.1, 7.2, 7.3, 5.5 | Independent recount matches |
| C7.2 | Experimentation | 2 | 7.4 | Three completed tests with written results |
| C7.3 | Trust and accessibility | 4 | 0.1, 0.2, 0.8, 0.9, 0.10, 7.5 to 7.8 | Audit passed, monitoring proven, threat model filed |

## 7. Prioritised backlog

| Priority | Items | Why |
|---|---|---|
| P0 | 0.1 to 0.11, 7.8 | Critical failures: nobody outside staff can safely use the site until these are done |
| P1 | 7.1, 7.2, 3.3 to 3.7, 1.1, 1.3, 1.5, 4.6, 6.6, 5.4, 5.5 | Measurement first, then the setup cliff, then honest billing |
| P2 | 4.1, 4.4, 2.1, 2.6, 5.1 to 5.3, 6.1, 6.2, 6.5, 6.8, 7.4, 7.5, 7.6 | Free value, lifecycle, paid value, experiments, accessibility |
| P3 | 1.2, 1.4, 1.6, 1.7, 2.2 to 2.5, 2.7, 3.1, 3.2, 3.8, 3.9, 4.2, 4.3, 4.5, 4.7, 6.3, 6.4, 6.7, 6.9 to 6.11, 7.3, 7.7 | Depth, expansion and polish |

Order of execution: P0, then 7.1 and 7.2 so that everything after is measured from a
baseline, then the rest of P1, P2, P3.

## 8. When each score becomes reachable

| Stage | What exists | Honest ceiling |
|---|---|---|
| A. Today | Dev stack, simulated payment | 24.4, Critical |
| B. Phase 0 and P1 built | Safe to expose; measured funnel; setup fixed | About 50, provisional; critical failures cleared |
| C. All design work built | Everything in section 5 | 60, provisional (3/5 everywhere) |
| D. Staff dogfood and invited alpha (R114) | First real cohorts; first experiments | Up to 4/5 on guest, registration and activation criteria |
| E. Customers after counsel's review | Renewal cycles, churn, referrals | 5/5 becomes possible on C4, C5, C6 as the evidence in section 6 closes |

Stage E depends on counsel (R62, R63) and on at least three billing cycles, so the retention
criteria cannot reach 5/5 sooner than about a quarter after the first paying customers.

## 9. Decisions only the owner can make

| # | Decision | Recommendation | What it unblocks |
|---|---|---|---|
| 9.1 | A free member state (4.1) | Yes: it costs no container and is the only way C4 can score | C4.1, C2 |
| 9.2 | First-run choice screen instead of class-by-class default deny (3.5) | Yes, with no option pre-selected, so the default stays "nothing" and the choice is the customer's | C3.2 |
| 9.3 | A time-limited trial of the hosted plan (4.2) | Decide after the container cost is measured (E9) | C4.1, C5.1 |
| 9.4 | Prices, interval, refund terms, processor (0.5, 0.6) | Needed before anything in C5 or C6 | C5, C6 |
| 9.5 | A referral reward, or invitations only (6.10) | Invitations only at first | C6.4 |
| 9.6 | Per-device credentials for device health (6.4) | Changes the proxy credential model; needs a ruling | C6.1 |
| 9.7 | Email provider: a new outside service holding customer addresses (0.3) | Required; choose one with a data-processing agreement | C3.3, C4.3 |
| 9.8 | Who answers support, and in what time (6.8) | Required before the alpha | C6.3 |
| 9.9 | Counsel's review of notice, terms, lessons, mission wording, and whether an alpha tester is a customer (Q111) | Start now; it gates stages D and E | C1.3, C2.2 |
| 9.11 | The stated exception in "we do nothing unless you ask": a lawful demand for the hosted copy | State it in the ownership sentence itself, so the promise stays true | C1.3 |
| 9.10 | Which countries to open first | Start with one, the United States, the only jurisdiction with a drafted variant; the privacy-law section shows consent, storage and data-sale rules differ sharply | C7.3 |

## 10. What this plan does not establish

- No page has been seen in a browser and no device setup has been tried on a device; item
  0.9 exists because of that.
- The comparison with high-converting sites rests on general knowledge of their onboarding,
  not on fresh review or on their measured conversion figures.
- Effort letters are estimates made without a team size.
- Whether a free tier and a trial are affordable is unknown until the per-customer resource
  budget is measured.
- The knowledge base's kernel and build-host notes and most of the marketplace notes were
  read at index level only; nothing in them is expected to change this plan, but that was
  not checked note by note.
- This is not legal advice; every consent, billing and notice item needs counsel.
