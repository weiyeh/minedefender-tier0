---
type: PrivacyLaw
title: "Cambodia: no general law yet (Draft Law on Personal Data Protection)"
description: "Pending: no enacted general data protection law; the Ministry of Post and Telecommunications held a validation workshop on a Draft Law on Personal Data Protection on 5 August 2026 (draft version dated 31 July 2026); sectoral rules apply meanwhile."
jurisdiction: "Cambodia"
code: kh
region: Asia-Pacific
status: pending
law_name: "Draft Law on Personal Data Protection (ministry draft, version dated 31 July 2026); not enacted"
in_force: "n/a"
regulator: "none yet; the draft names the Ministry of Post and Telecommunications (draft Art. 4)"
gdpr_relation: none
official_source: "https://mptc.gov.kh/en/2026/08/ministry-of-post-and-telecommunications-holds-validation-workshop-on-the-draft-law-on-personal-data-protection/"
saved_text: [docs/privacy_law/kh/kh_draft-law-personal-data-protection-2026-07-31_en.pdf, docs/privacy_law/kh/kh_draft-law-personal-data-protection-2026-07-31_km.pdf]
read_depth: targeted
breach_notice_regulator: "none in force (draft: within 72 hours of becoming aware, draft Art. 28)"
breach_notice_individuals: "none in force (draft: immediately where high risk, draft Art. 29)"
access_request_deadline: "none in force (draft leaves details to later rules, draft Art. 24)"
erasure_right: no
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified"
dpo_required: "no (draft: yes for types set by ministerial Prakas, draft Art. 25)"
registration_required: "no (none in force)"
data_localization: "none: no general rule in force"
cross_border_rule: "no general rule in force (draft: recipient must give equivalent or higher protection, draft Art. 31)"
extraterritorial: unclear
max_penalty: "unknown (no general law; draft leaves administrative fine amounts to a Prakas, draft Art. 45)"
tags: [privacy-law, kh, asia-pacific, pending]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Cambodia: no general law yet (Draft Law on Personal Data Protection)

Back to the [privacy law index](README.md).

This note is a working summary for engineers. It is not legal advice.

## Status and authoritative source

- Status: pending. No general personal data protection law has been enacted. The frontmatter rights fields are set to "no" because nothing is in force; the draft would change them.
- What was verified: the Ministry of Post and Telecommunications (mptc.gov.kh) reported on its own site that it held a "Validation Workshop on the Draft Law on Personal Data Protection" in Phnom Penh on 5 August 2026 to review and gather feedback on the draft. A web search on 18 November 2026 found no sign that the draft had gone to the Council of Ministers or the National Assembly; the most recent item found was that workshop.
- Bill text saved: the ministry draft, "Version dated 31 July 2026", in an English "Unofficial translation" and in Khmer. They were downloaded from Open Development Cambodia (an NGO data portal) because the ministry page offers no file; treat them as a mirror copy of a draft, not as law. The draft has 57 articles. Its closing lines still have blanks for the National Assembly approval date.
- The draft says it "shall be implemented 2 (two) years following its entry into force" (draft Art. 57), so even after passage there would be a two-year lead time.
- Sectoral rules in force (from memory and secondary sources, not saved or read for this note): the Constitution's protection of privacy of residence and correspondence (Article 40); the Law on Electronic Commerce of 2019, which requires persons holding personal information in electronic form to take reasonable security measures (Article 32); the Law on Telecommunications of 2015; criminal code offences on breach of correspondence and recording; and a 2021 sub-decree on personal identification data. DLA Piper's guide (a finding aid) stated in February 2026 that the law had not been enacted.

## Who and what the law covers

- In force: nothing general. The e-commerce rule covers electronically stored personal information of customers (from memory, see above).
- Draft: applies to controllers and processors located in Cambodia, and to those outside Cambodia supplying goods or services to, or monitoring, data subjects residing in Cambodia (draft Art. 2). It would not apply to public authorities acting within their jurisdiction or to natural persons acting only for personal or household activities (draft Art. 2).

## Lawful bases and consent

- Draft only: a legal basis is required (draft Art. 10), with consent, contract, legal obligation, protection of life, public interest and legitimate interests set out in draft Arts. 11 to 16.
- Draft consent must be "freely given, specific, informed, clear, and capable of being demonstrated as evidence", preceded by a written or electronic notice stating the purpose, the right to withdraw and its consequences, and the contact of the data protection officer; the controller bears the burden of proof (draft Art. 11).

## Rights of the individual

- In force: no statutory data subject rights of general application were identified.
- Draft: information; access, rectification, erasure and updating; consent, withdrawal and objection; portability, information about transfers and human intervention in automated decision-making; complaint and remedies (draft Art. 22).

## Security and breach notification

- In force: the e-commerce security duty (from memory; Law on Electronic Commerce Art. 32).
- Draft: security of processing (draft Art. 27); notify the ministry immediately and no later than 72 hours after becoming aware of a breach that may pose a risk, with reasons if late (draft Art. 28); notify data subjects immediately where the breach may pose a high risk, unless the data was protected by measures such as encryption (draft Art. 29).

## Cross-border transfers and data localization

- In force: no general restriction identified.
- Draft: the controller must ensure the foreign recipient provides protection equivalent to or higher than the law, remains accountable, and the ministry may suspend or prohibit transfers posing serious risk (draft Art. 31).

## Retention and deletion

- In force: none of general application identified.
- Draft: principles of processing are in draft Art. 7 (not read in detail).

## Governance duties (officer, registration, records, impact assessments)

- Draft only: appoint a qualified personal data protection officer and notify the ministry within 30 working days, for the types of controllers and processors to be set by Prakas (draft Art. 25); personal data impact assessment (draft Art. 19); controller-processor contract (draft Art. 20); internal regulations (draft Art. 34).

## Children and sensitive data

- Draft only: consent for data subjects with restricted legal capacity (draft Art. 17) and sensitive personal data (draft Art. 18); neither article was read in detail.

## Penalties and enforcement

- Draft only: administrative penalties are warnings, fines, restriction or revocation of authorisation, with the offences and amounts left to a ministerial Prakas (draft Art. 45); criminal penalties in draft Arts. 46 onward (not read in detail). Personal data inspectors with powers are foreseen (draft Arts. 36 to 39).

## What MineDefender must build

- Nothing is mandated today by a general data protection law; apply reasonable security to customer data held electronically, as the e-commerce law requires (Law on Electronic Commerce Art. 32, from memory, unverified).
- Design so that the draft's requirements can be switched on without rework: provable, purpose-specific consent with a withdrawal path (draft Art. 11).
- Plan for a 72-hour breach notice to the ministry and immediate notice to customers for high-risk breaches (draft Arts. 28, 29).
- Plan for access, rectification, erasure, portability and human review of automated decisions (draft Art. 22).
- Plan for a named data protection officer notified to the ministry (draft Art. 25).
- Plan for documenting equivalent protection before sending Cambodian data abroad (draft Art. 31).
- Track the draft: the two-year implementation delay starts only at entry into force (draft Art. 57).

## Open points and uncertainty

- Whether the draft has advanced beyond the August 2026 workshop is unknown; no National Assembly record was found.
- The saved draft is an unofficial translation hosted by a non-government portal; the final law may differ substantially.
- All statements about laws currently in force (constitution, e-commerce law, telecommunications law, criminal code, sub-decree) are from memory or secondary sources and were not checked against official texts.
- Extraterritorial reach today is unclear because there is no general statute.
