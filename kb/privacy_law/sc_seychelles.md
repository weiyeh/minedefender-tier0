---
type: PrivacyLaw
title: "Seychelles: Data Protection Act 2023"
description: "Comprehensive law: Data Protection Act, 2023 (Act 24 of 2023), assented 19 December 2023 and published 22 December 2023, replacing the never-commenced 2003 Act; regulator is the Information Commission."
jurisdiction: "Seychelles"
code: sc
region: Africa
status: comprehensive
law_name: "Data Protection Act, 2023 (Act 24 of 2023)"
in_force: "2023-12-22"
regulator: "Information Commission"
gdpr_relation: modelled-on-gdpr
official_source: "https://www.gazette.sc/sites/default/files/2023-12/Act%2024%20-%202023%20-%20Data%20Protection%20Act%202023.pdf"
saved_text: [docs/privacy_law/sc/sc_data-protection-act-2023_en.pdf]
read_depth: targeted
breach_notice_regulator: "not later than 72 hours after becoming aware (s.43(1))"
breach_notice_individuals: "promptly, where the breach is likely to affect a significant number of individuals and their rights (s.44(1))"
access_request_deadline: "unknown (s.27 read in part; no period found)"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "18 (s.23(1))"
dpo_required: "conditional (s.45(1))"
registration_required: "no registration section found in the arrangement of sections"
data_localization: "none: transfer rule only (s.47)"
cross_border_rule: "recipient country must ensure a comparable level of protection as assessed by the Commission; extra conditions for special-category data of Seychellois citizens (s.47)"
extraterritorial: unclear
max_penalty: "administrative fines up to SCR 200,000 (s.51(5)-(7)); offences up to 2 years' imprisonment or a level 5 fine (s.50(1))"
tags: [privacy-law, sc, africa, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Seychelles: Data Protection Act 2023

Back to the [privacy law index](README.md).

## Status and authoritative source

- Status: comprehensive. The Data Protection Act, 2023 (Act 24 of 2023) was assented to on 19 December 2023 and published in the Supplement to the Official Gazette of 22 December 2023 (text header and assent page).
- No commencement section was found in the arrangement of sections, so the Act is taken to be in force from publication; this is an inference, see the last section.
- Existing controllers and processors had 18 months from the coming into operation to conform (s.56(1)), which on that reading ended around 22 June 2025; failing to conform is an offence (s.56(2)).
- It repeals the Data Protection Act (Cap 57) (s.55).
- Regulator: the Information Commission (s.5).
- Source: the saved PDF is the gazetted Act from the official gazette site, gazette.sc.

## Who and what the law covers

- Applies to processing by automatic or semi-automatic means, and to non-automatic processing within Seychelles of data in a filing system, by private or public controllers (s.3).
- Does not apply to criminal investigations by relevant authorities, national security matters, or processing by a natural person for a personal activity (s.4).
- The Act gives effect to the right to privacy in Article 20 of the Constitution (long title).

## Lawful bases and consent

- Processing principles and grounds are in s.15; the grounds include the legitimate interests of the controller or a third party (s.15(2)(f)).
- Consent must be "informed, free and explicit" (s.15(3)); systems must be designed so consent can be given in an intelligible, user-friendly way (s.15(4)).
- Layered consent is required when combining data from different sources, letting the person choose categories and purposes (s.15(5)-(6)).
- Consent may be withdrawn at any time (s.15(8)); the controller must be able to give evidence of consent (s.15(9)).

## Rights of the individual

- Rights to access, correction, deletion, blocking, opposition to specific uses, and to "request data controllers to permit usage of their data to a third party" (s.19; s.25).
- Right to be informed (s.26); access including the recipients and a list of recipients that accessed the data in the past 6 months (s.27(1)).
- Correction, with notice to users who accessed the data in the previous 6 months (s.28).
- Deletion: the controller must delete immediately in listed cases, whether or not the person asks (s.29).
- Right to object or restrict (s.30); portability in a structured, machine-readable and interoperable format, and transfer to another controller, with systems designed to enable it (s.31).
- Compensation (s.32).

## Security and breach notification

- Technical, organisational and physical security measures (s.20; s.42); privacy by design (s.35); logging (s.38); systems must be restorable within 72 hours of an interruption (s.42, paragraph (b) of the listed measures).
- Notify the Commission not later than 72 hours after becoming aware of a breach, with reasons if late (s.43(1)).
- Promptly inform data subjects when a breach is likely to affect a significant number of individuals and their rights and freedoms (s.44(1)); the Commission may order it (s.44(4)).

## Cross-border transfers and data localization

- No transfer outside Seychelles unless the recipient country or territory ensures a comparable level of protection, assessed by the Commission against listed factors (s.47(1)-(2)).
- Special-category personal data of Seychellois citizens may be processed across borders only under conditions such as an accountable designated controller in Seychelles, intra-group transfer, informing data subjects of the processing location, or vital interests (s.47(3)).
- The Commission may regulate restrictions on categories of data (s.47(4)).

## Retention and deletion

- Personal data is stored only for the period necessary for the purposes (s.16(1)).
- Deletion is a standing duty of the controller, independent of requests (s.29(4)).

## Governance duties (officer, registration, records, impact assessments)

- Accountability (s.21); records of processing activities (s.37); logging (s.38); impact assessment (s.40); prior consultation with the Commission (s.41).
- A data protection officer is required for large-scale regular and systematic monitoring or large-scale special-category processing (s.45(1)).
- No general registration duty appears in the arrangement of sections.

## Children and sensitive data

- No processing of the personal data of a child below 18 without consent of the parent or legal guardian, verified taking account of available technology (s.23).
- Sensitive data is governed by s.22.

## Penalties and enforcement

- Enforcement notices and corrective powers (s.8); investigations and audits (s.7, s.53).
- Administrative fines up to SCR 200,000 for controller and processor obligations, for breaches of principles, rights and transfer rules, and for non-compliance with orders (s.51(5)-(7)).
- Unlawful disclosure is an offence (s.48); general offence up to 2 years or a level 5 fine (s.50(1)).
- Appeals within 21 working days (s.13).

## What MineDefender must build

- Obtain informed, free and explicit consent through an intelligible, user-friendly interface and keep evidence of it (s.15(3), 15(4), 15(9)).
- Offer layered consent, with per-category and per-purpose choices, whenever data from different sources is combined (s.15(5)).
- Provide consent withdrawal at any time (s.15(8)).
- Support the right to request that data be made usable by a third party, which fits a customer-directed data-sale feature, and log each such instruction (s.19).
- Keep an access log able to list the recipients that accessed a customer's data in the past 6 months, and show it on request (s.27(1)(d), s.38).
- Notify prior recipients of corrections for the preceding 6 months (s.28(4)).
- Delete data proactively when the legal conditions are met, not only on request (s.29(4)); keep data only as long as necessary (s.16(1)).
- Export data in a structured, machine-readable, interoperable format and support controller-to-controller transfer by design (s.31).
- Notify the Information Commission of a breach within 72 hours and inform customers promptly for large breaches (s.43-44).
- Design systems to be restorable within 72 hours after an interruption (s.42).
- Do not transfer data out of Seychelles unless the destination offers comparable protection, and tell customers where their data is processed (s.47(1), 47(3)(c)).
- Require parental consent for anyone under 18 and verify it (s.23).
- Keep records of processing and run a DPIA for systematic monitoring (s.37, s.40); appoint a DPO if monitoring is large scale (s.45).

## Open points and uncertainty

- Commencement: no commencement clause was found, so the in-force date is taken as the publication date; a commencement notice may exist and was not searched for (the web search quota ran out).
- Territorial reach over controllers outside Seychelles is not addressed in s.3 as read.
- Deadlines for answering access and other requests were not found in the parts read; regulations under s.54 may set them and were not collected.
- The cross-reference in s.47(3) to "special categories as specified under section 23" appears in the gazetted text although s.23 concerns minors.
- This note is a technical reading aid, not legal advice.
