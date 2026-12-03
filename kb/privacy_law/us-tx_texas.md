---
type: PrivacyLaw
title: "Texas (US): Data Privacy and Security Act and data broker law"
description: "Comprehensive state privacy law, Texas Business and Commerce Code Chapter 541, in force since 2024-07-01, enforced by the Attorney General; data brokers register under Chapter 510."
jurisdiction: "Texas (United States)"
code: us-tx
region: Americas
status: comprehensive
law_name: "Texas Data Privacy and Security Act, Tex. Bus. & Com. Code ch. 541 (HB 4, 88th Leg., 2023); data brokers, Tex. Bus. & Com. Code ch. 510 (formerly ch. 509; SB 2105, 2023)"
in_force: "2024-07-01"
regulator: "Attorney General of Texas; Secretary of State (data broker registry)"
gdpr_relation: none
official_source: "https://statutes.capitol.texas.gov/Docs/BC/htm/BC.541.htm"
saved_text: [docs/privacy_law/us-tx/us-tx_tdpsa-bcc-541_en.pdf, docs/privacy_law/us-tx/us-tx_data-broker-bcc-510_en.htm, docs/privacy_law/us-tx/us-tx_scope-act-minors-bcc-509_en.pdf]
read_depth: targeted
breach_notice_regulator: "not in ch. 541; separate statute Tex. Bus. & Com. Code 521.053 (not saved, unverified here)"
breach_notice_individuals: "not in ch. 541; separate statute Tex. Bus. & Com. Code 521.053 (not saved, unverified here)"
access_request_deadline: "45 days, one 45-day extension (541.052)"
erasure_right: yes
portability_right: limited
consent_withdrawal: no
child_consent_age: "13 (COPPA, 541.005); under 18 for digital services under ch. 509"
dpo_required: "no (no provision in the act)"
registration_required: "conditional (data brokers only, 510.005)"
data_localization: "none: no localization provision in the act"
cross_border_rule: "none: the act does not restrict transfers out of the state or the United States"
extraterritorial: yes
max_penalty: "USD 7,500 per violation (541.155); data brokers USD 100 per day up to USD 10,000 per 12 months (510.008)"
tags: [privacy-law, us-tx, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Texas (US): Data Privacy and Security Act and data broker law

Back to the [privacy law index](README.md). Federal law and the overall United States picture are in the [United States note](us_united-states.md); all states are listed in the [state coverage table](us-states_coverage.md). This note is a research summary, not legal advice.

## Status and authoritative source

- Status: comprehensive. Texas Data Privacy and Security Act, Business and Commerce Code Chapter 541, sections 541.001 to 541.205.
- Enacted by HB 4 of the 88th Legislature (2023); in force 2024-07-01, with the browser or device opt-out technology duty from 2025-01-01. These dates are from memory; the saved codified text does not state them. The saved text shows one subsection of 541.104 with a version 'effective on January 01, 2026'.
- Data broker law: Business and Commerce Code Chapter 510, 'redesignated from Business and Commerce Code, Chapter 509 by Acts 2025, 89th Leg., R.S., Ch. 204 (H.B. 1620), Sec. 22.001(3), eff. September 1, 2025' (history lines in the saved text). Chapter 509 is now the minors' digital services law (SCOPE Act), also saved.
- Regulator: the Attorney General has exclusive enforcement authority (541.151); the Secretary of State keeps the data broker registry and may adopt rules for it (510.006, 510.010).
- Authoritative source: Texas Constitution and Statutes, https://statutes.capitol.texas.gov/ . The site could not be reached from this network; the official PDF of Chapter 541 (Internet Archive capture 2025-11-23), the official HTML of Chapter 510 (capture 2025-09-05) and the PDF of Chapter 509 (capture 2025-12-18) were saved as raw captures and are marked `source_kind: mirror`. The Texas Legislature did not hold a regular session in 2026, so later changes are unlikely but were not checked.
- Read depth: targeted. The PDF text layer of Chapter 541 has spacing artefacts ('AA' in place of spaces); section headings and key sentences were read, not every subsection.

## Who and what the law covers

- Applies to a person that conducts business in Texas or produces a product or service consumed by Texas residents, processes or engages in the sale of personal data, and 'is not a small business as defined by the United States Small Business Administration' (541.002(a)). There is no consumer-count or revenue threshold.
- MineDefender is a small company: if it is a small business under the federal SBA size standards for its industry, Chapter 541 does NOT apply to it, except for one rule: a small business 'may not engage in the sale of personal data that is sensitive data without receiving prior consent from the consumer' (541.107).
- Exempt: state agencies, GLBA financial institutions, HIPAA covered entities, nonprofit organizations, institutions of higher education (541.002(b)).
- 'Sale of personal data' means sharing, disclosing or transferring personal data for monetary or other valuable consideration by the controller to a third party (541.001(28)).
- Network connection metadata that MineDefender records (IP addresses, domain names, device identifiers, timestamps tied to a household account) is 'personal data' under the act's 'linked or reasonably linkable' definition (541.001); this is an inference from the definition, not a ruling.

## Lawful bases and consent

- The act has no list of lawful bases: processing is allowed by default, subject to notice, purpose limits, opt-out rights and consent for specific cases (541.101).
- Consent is required to process sensitive data (541.101).
- A controller that sells sensitive data must post 'NOTICE: We may sell your sensitive personal data.' and, for biometric data, 'NOTICE: We may sell your biometric personal data.' (541.102).
- No provision on withdrawing consent was found by keyword search.

## Rights of the individual

- Confirm and access, correct, delete, portable copy, and opt out of targeted advertising, sale and significant profiling (541.051).
- Response not later than the 45th day after receipt, extendable once by 45 days (541.052).
- Appeal process; written decision not later than the 60th day after receipt of the appeal (541.053).
- The controller must offer two or more secure and reliable request methods (541.055(a)).
- A consumer may designate an authorized agent 'using a technology, including a link to an Internet website, an Internet browser setting or extension, or a global setting on an electronic device' to opt out (541.055); this is the Texas universal opt-out signal duty. Its conditions and exceptions were not read in full.

## Security and breach notification

- Reasonable administrative, technical and physical data security practices are a controller duty (541.101).
- Breach notification is in Business and Commerce Code 521.053 (from memory; that statute was not saved or read for this note).
- Data brokers must maintain a comprehensive written information security program (510.007).

## Cross-border transfers and data localization

- The act contains no rule on transfers outside the state or the United States and no data localization duty; none was found by keyword search of the saved text.
- Disclosure to a processor requires a contract with the controller (541.104).

## Retention and deletion

- Collection limited to what is adequate, relevant and reasonably necessary for the disclosed purposes (541.101). No fixed retention period.
- Processors must delete or return personal data when the service is completed unless retention is required by law (541.104).

## Governance duties (officer, registration, records, impact assessments)

- No data protection officer. No registration for controllers.
- Privacy notice (541.102); disclosure of sale and targeted advertising with the opt-out method (541.103); processor contracts (541.104); data protection assessments (541.105).
- Data brokers: a 'business entity that collects, processes, or transfers personal data that the business entity did not collect directly from the individual' (510.001(4)); Chapter 510 applies when more than 50 percent of revenue comes from such data (510.003). They must post a notice (510.004) and register with the Secretary of State for USD 300, renewed yearly (510.005).
- MineDefender collects data directly from its own customers, so it is not a data broker under 510.001(4); companies that buy the data from MineDefender customers may be.

## Children and sensitive data

- A child is under 13; COPPA-compliant parental consent satisfies the chapter (541.001(5), 541.005).
- Sensitive data includes precise geolocation within 1,750 feet (541.001) and needs consent (541.101).
- Chapter 509 (minors' digital services) regulates 'digital service providers' with respect to known minors under 18 (509.001); its duties were not read in detail.

## Penalties and enforcement

- Attorney General only (541.151). 30-day cure period after written notice, with a written statement and supporting documentation (541.154). Permanent.
- Civil penalty up to USD 7,500 per violation and injunction (541.155).
- No private right of action (541.156).
- Data brokers: USD 100 per day of violation of 510.004 or 510.005, capped at USD 10,000 per 12 months (510.008); breach of the security program duty is a deceptive trade practice (510.009).

## What MineDefender must build

- A recorded SBA size determination (NAICS code, employees or receipts) reviewed yearly, because the whole chapter switches on when MineDefender stops being an SBA small business (541.002(a)(3)).
- From day one: prior consent capture, with stored proof, before any sale of sensitive data of a Texas resident, including precise location and inferences about health or religion from traffic (541.107).
- From day one if sensitive data is sold: the literal notice 'NOTICE: We may sell your sensitive personal data.' in the privacy notice location (541.102).
- When covered: request handling for access, correction, deletion, export and opt-out by the 45th day, with two request methods (541.051, 541.052, 541.055).
- When covered: an appeal workflow answering by the 60th day (541.053).
- When covered: detection of browser or device opt-out technology as an authorized-agent opt-out (541.055).
- When covered: documented data protection assessments (541.105) and processor contracts (541.104).
- A buyer onboarding check that asks data buyers for their Texas data broker registration, since buyers receive data they did not collect directly (510.001(4), 510.005).

## Open points and uncertainty

- Effective dates and the breach statute are from memory.
- The saved Chapter 541 capture is from 2025-11-23; changes after that date were not checked.
- Whether a customer-directed sale is a 'sale by the controller' was not resolved; the exclusions in 541.001(28) were not legible enough in the PDF text to quote.
- The second prong of 510.003 (volume of individuals) was not read.
