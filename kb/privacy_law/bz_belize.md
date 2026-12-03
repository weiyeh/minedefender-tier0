---
type: PrivacyLaw
title: "Belize: Data Protection Act, 2021"
description: "Comprehensive on paper: Data Protection Act, 2021 (No. 45 of 2021), assented 2021-11-29 and gazetted 2021-11-30, but no commencement order was found, so it appears not to be in force; the Data Protection Commissioner is not known to be appointed."
jurisdiction: "Belize"
code: bz
region: Americas
status: comprehensive
law_name: "Data Protection Act, 2021 (Act No. 45 of 2021)"
in_force: "not yet: commencement by ministerial order under s. 97; no order found as of 2026-11-18"
regulator: "Data Protection Commissioner (s. 68); not known to be appointed"
gdpr_relation: modelled-on-gdpr
official_source: "https://agm.gov.bz/uploads/laws/63977162f1707_Act_No-45-of-2021-Data-Protection-Act.pdf"
saved_text: [docs/privacy_law/bz/bz_data-protection-act-2021_en.pdf]
read_depth: targeted
breach_notice_regulator: "without undue delay and, where feasible, not later than 72 hours (s. 61(1))"
breach_notice_individuals: "without undue delay and, where feasible, not later than 'seventy hours' as printed (s. 62(1))"
access_request_deadline: "one month (s. 22(6))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "13 (s. 9(1)(b)); 'child' defined as under 16 (s. 2)"
dpo_required: "conditional (s. 65(1))"
registration_required: "no"
data_localization: "none: transfers conditioned on adequacy or safeguards"
cross_border_rule: "adequate level of protection and appropriate safeguards, binding corporate rules or derogations (ss. 23-27)"
extraterritorial: yes
max_penalty: "fine of BZD 500,000 or three years' imprisonment or both (s. 5(7))"
tags: [privacy-law, bz, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Belize: Data Protection Act, 2021

Back to the [privacy law index](README.md).

## Status and authoritative source

- Enacted: Act No. 45 of 2021, "I assent, 29th November 2021 (Gazetted 30th November, 2021)" (title page of the saved text).
- Not shown to be in force: "This Act comes into force on a day to be appointed by the Minister by Order published in the Gazette" and different days may be set for different provisions (s. 97(1)-(2)). The Attorney General's Ministry law portal (agm.gov.bz) lists Statutory Instruments by year; its 2021 to 2026 lists were checked on 2026-11-18 and contain commencement orders for other Acts but none for the Data Protection Act. The same portal lists no amending Act. Vendor pages that give an effective date of 30 November 2021 appear to confuse gazetting with commencement.
- Source saved: the Attorney General's Ministry copy (official). The National Assembly site (nationalassembly.gov.bz) was serving an expired certificate and an account-suspended page on 2026-11-18.

## Who and what the law covers

- Processing in the context of the activities of a controller or processor established in Belize (s. 3(1)(a)), and processing of data subjects in Belize by a controller or processor not established there where it relates to offering them goods or services (s. 3(1)(b)).
- Exemption for domestic purposes (s. 42); many other exemptions in ss. 29-50.

## Lawful bases and consent

- Data protection principles (s. 4) and controller duty to comply (s. 5).
- Lawfulness conditions including consent (s. 7), conditions for consent (s. 8).
- Withdrawal of consent is a ground for erasure (s. 13(2)(b)).

## Rights of the individual

- Access (s. 11), rectification (s. 12), erasure (s. 13), restriction (s. 14), portability (s. 16), objection to processing likely to cause damage or distress (s. 17), objection to direct marketing (s. 18), protection against solely automated decisions including profiling (s. 19).
- Controller must act "without undue delay and in any event within one month of receipt of the request" (s. 22(6)).

## Security and breach notification

- Security of processing (s. 60).
- Notify the Commissioner "without undue delay and, where feasible, not later than seventy two hours after having become aware" unless the breach is unlikely to result in a risk (s. 61(1)); processors notify controllers without undue delay (s. 61(3)).
- Notify data subjects without undue delay; the printed text says "not later than seventy hours" (s. 62(1)), which looks like a drafting slip for seventy-two.

## Cross-border transfers and data localization

- Transferor must ensure an adequate level of protection and appropriate safeguards with enforceable rights and effective remedies (s. 23(1)); adequacy factors (s. 24), safeguards (s. 25), binding corporate rules (s. 26), derogations (s. 27).

## Retention and deletion

- Erasure when data is no longer necessary for its purpose (s. 13(2)(a)); storage limitation is among the principles (s. 4).

## Governance duties (officer, registration, records, impact assessments)

- Data protection by design and by default (s. 55); processor contracts (s. 56); records of processing (s. 58); impact assessment (s. 63); prior consultation (s. 64).
- Data privacy officer required for public bodies and where core activities require regular and systematic monitoring of data subjects on a large scale or similar (s. 65(1)).
- A non-established controller's representative is contemplated in the information duties (s. 20, reference to "a representative for the purposes of this Act").

## Children and sensitive data

- "Child" means a person under 16 (s. 2). Processing a child's data is lawful only with consent given or authorised by a parent or guardian, or by the child "where the child is over the age of thirteen" (s. 9(1)).
- Sensitive personal data has its own conditions (s. 10).

## Penalties and enforcement

- Failing to comply with the s. 5(1) duty is an offence: fine of BZD 500,000 or imprisonment for three years or both (s. 5(7)).
- Other offences carry fines of BZD 5,000 to BZD 20,000 (various sections).
- Enforcement notices (s. 74), information notices (s. 77), Data Protection Tribunal (s. 88), compensation (s. 91).

## What MineDefender must build

- Nothing is enforceable until a commencement order issues (s. 97), but the design targets below match the Act and a GDPR-grade build.
- Consent capture meeting the conditions for consent, with withdrawal that triggers erasure where no other ground exists (ss. 8, 13(2)(b)).
- Access, rectification, erasure, restriction and portable export of the customer's data within one month (ss. 11-16, 22(6)).
- Opt-out of direct marketing and a control over automated decisions and profiling (ss. 18-19).
- Breach workflow with a 72-hour regulator clock and prompt notice to customers (ss. 61-62).
- Records of processing, impact assessment for monitoring-type processing, and privacy by default (ss. 55, 58, 63).
- A data privacy officer, since network-metadata monitoring is the core activity (s. 65(1)).
- Transfer safeguards for hosting outside Belize and for any buyer outside Belize (ss. 23-27).
- Age handling: parental authorisation for children 13 and under (s. 9(1)).

## Open points and uncertainty

- Commencement: absence of an order in the portal's lists is strong but not conclusive evidence; the Gazette itself was not searched.
- The section carrying the BZD 500,000 penalty was identified from context as s. 5(7); confirm when relying on it.
- This note is a research summary, not legal advice.
