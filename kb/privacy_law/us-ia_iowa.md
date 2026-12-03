---
type: PrivacyLaw
title: "Iowa: Consumer Data Protection Act"
description: "Comprehensive (narrow): Iowa consumer data protection law (Iowa Code chapter 715D), in force since 2025-01-01; enforced exclusively by the Iowa Attorney General."
jurisdiction: "United States - Iowa"
code: us-ia
region: Americas
status: comprehensive
law_name: "Iowa Code chapter 715D, Consumer Data Protections (2023 Iowa Acts chapter 17, Senate File 262)"
in_force: "2025-01-01"
regulator: "Iowa Attorney General"
gdpr_relation: none
official_source: "https://www.legis.iowa.gov/docs/code/715D.pdf"
saved_text: [docs/privacy_law/us-ia/us-ia_icdpa-ch715d_en.pdf]
read_depth: targeted
breach_notice_regulator: "not in chapter 715D; separate breach statute Iowa Code chapter 715C (not saved)"
breach_notice_individuals: "not in chapter 715D; separate breach statute Iowa Code chapter 715C (not saved)"
access_request_deadline: "90 days, extendable once by 45 days (Iowa Code 715D.3(2)(a))"
erasure_right: limited
portability_right: limited
consent_withdrawal: no
child_consent_age: "13 (sensitive data of a known child processed in accordance with COPPA, Iowa Code 715D.4(2))"
dpo_required: "no"
registration_required: "no"
data_localization: "none: no localisation rule"
cross_border_rule: "No transfer restriction"
extraterritorial: yes
max_penalty: "$7,500 per violation (Iowa Code 715D.8)"
tags: [privacy-law, us-ia, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Iowa: Consumer Data Protection Act

Back to the [privacy law index](README.md). Federal statutes that apply alongside are in the [United States federal note](us_united-states.md).

This note is a research summary of statute text. It is not legal advice.

## Status and authoritative source

- **Status: comprehensive**, and among the least demanding of the state laws. Chapter 715D was enacted by 2023 Iowa Acts chapter 17 and took effect 2025-01-01. The effective date is carried in section 10 of the act (cited after each section as "2023 Acts, ch 17, ... 10") and is not spelled out in the code text; the date is from general knowledge of the act.
- **Text saved:** the Iowa Legislature's official chapter PDF, Iowa Code 2026 edition (generated 2025-12-09 according to its page header). Every section shows only the 2023 act in its history line, so no later amendment appears.

## Who and what the law covers

- A person conducting business in Iowa or producing products or services targeted to Iowa residents that during a calendar year "controls or processes personal data of at least one hundred thousand consumers", or "controls or processes personal data of at least twenty-five thousand consumers and derives over fifty percent of gross revenue from the sale of personal data" (Iowa Code 715D.2(1)).
- **Would MineDefender be covered?** Not as a small company: it needs 25,000 Iowa consumers plus more than half of revenue from data sales, or 100,000 Iowa consumers.
- "Sale of personal data" means "the exchange of personal data for monetary consideration by the controller to a third party" and excludes disclosure to a third party "for purposes of providing a product or service requested by the consumer or a parent of a child" (Iowa Code 715D.1(25)).
- Exemptions are listed in Iowa Code 715D.2.

## Lawful bases and consent

- No general consent requirement.
- **Sensitive data: notice and opt-out, not consent.** A controller "shall not process sensitive data collected from a consumer for a nonexempt purpose without the consumer having been presented with clear notice and an opportunity to opt out of such processing" (Iowa Code 715D.4(2)).
- No discrimination for exercising rights (Iowa Code 715D.4).

## Rights of the individual

- Confirm processing and access; delete "personal data provided by the consumer"; obtain a copy of data the consumer previously provided in a portable format where technically practicable; opt out of the sale of personal data (Iowa Code 715D.3(1)).
- **No right to correct** appears in the list of rights.
- Response within 90 days, extendable once by 45 days; appeal answered within 60 days (Iowa Code 715D.3(2), (3)).
- A controller that sells personal data or engages in targeted advertising must disclose that and the manner in which a consumer may opt out of such activity (Iowa Code 715D.4(6)).
- **No universal opt-out signal duty** appears in the chapter.

## Security and breach notification

- "Reasonable administrative, technical, and physical data security practices" appropriate to the volume and nature of the data (Iowa Code 715D.4(1)).
- Breach notification is in Iowa Code chapter 715C, not saved.

## Cross-border transfers and data localization

- No transfer restriction and no localisation rule. Federal export limits apply: see the [United States federal note](us_united-states.md).

## Retention and deletion

- No retention limit in the chapter.
- Deletion on request is limited to data the consumer provided (Iowa Code 715D.3(1)(b)).

## Governance duties (officer, registration, records, impact assessments)

- **Privacy notice** listing categories processed, purposes, how to exercise rights and appeal, categories shared with third parties and categories of those third parties (Iowa Code 715D.4(5)).
- **Processor contracts** (Iowa Code 715D.5).
- **No data protection assessment duty** appears in the chapter.
- No registration and no data protection officer.

## Children and sensitive data

- "Sensitive data" includes "the personal data collected from a known child" (Iowa Code 715D.1(26)(c)).
- A known child's parent or guardian may invoke rights for the child (Iowa Code 715D.3(1)).
- Sensitive data of a known child must be processed in accordance with COPPA (Iowa Code 715D.4(2)).

## Penalties and enforcement

- The Attorney General has exclusive enforcement authority and may seek up to $7,500 per violation (Iowa Code 715D.8).
- **Cure period.** The Attorney General must give 90 days' written notice; no action if the violation is cured within that period and a written statement of cure is provided (Iowa Code 715D.8(2)). No expiry of the cure right appears.
- **No private right of action** (Iowa Code 715D.8).
- Local law is preempted (Iowa Code 715D.9). No rulemaking provision was found.

## What MineDefender must build

- Count Iowa consumers per calendar year and the share of gross revenue from data sales, and flag 25,000 and 100,000 (Iowa Code 715D.2(1)).
- Answer access, deletion and copy requests within 90 days (the 45-day standard built for other states satisfies this) and appeals within 60 days (Iowa Code 715D.3(2), (3)).
- Offer an opt-out of sale and disclose conspicuously that data is sold and how to opt out (Iowa Code 715D.3(1)(d), 715D.4(6)).
- Give clear notice and an opt-out before processing sensitive data (Iowa Code 715D.4(2)).
- Publish a privacy notice with categories, purposes, third-party categories and the appeal route (Iowa Code 715D.4(5)).
- Maintain reasonable security practices (Iowa Code 715D.4(1)).

## Open points and uncertainty

- **Effective date** 2025-01-01 is not printed in the saved code text.
- The exemptions and limitations sections (715D.2, 715D.7) and the full sensitive data and "targeted advertising" definitions were not read in detail.
- Like Indiana, the "sale" definition has no "consumer directs" exclusion; only the "product or service requested by the consumer" exclusion is available.
- Breach statute chapter 715C was not saved.
