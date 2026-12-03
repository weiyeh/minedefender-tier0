---
type: PrivacyLaw
title: "Malta: Data Protection Act (Cap. 586)"
description: "Comprehensive: GDPR plus the Data Protection Act, Cap. 586 (Act XX of 2018), in force since 28 May 2018; regulator Information and Data Protection Commissioner (IDPC)."
jurisdiction: "Malta"
code: mt
region: Europe
status: comprehensive
law_name: "Data Protection Act, Chapter 586 of the Laws of Malta (Act XX of 2018, as amended by Act XII of 2021 and Legal Notice 212 of 2023)"
in_force: "2018-05-28"
regulator: "Information and Data Protection Commissioner (IDPC)"
gdpr_relation: eu-member
official_source: "https://legislation.mt/eli/cap/586/eng/pdf"
saved_text: [docs/privacy_law/mt/mt_data-protection-act-cap586_en.pdf, docs/privacy_law/mt/mt_sl586-11-child-consent-iss_en.pdf, docs/privacy_law/mt/mt_sl586-01-electronic-communications-sector_en.pdf]
read_depth: targeted
breach_notice_regulator: "72 hours (GDPR Art. 33)"
breach_notice_individuals: "without undue delay where high risk (GDPR Art. 34)"
access_request_deadline: "one month, extendable by two months (GDPR Art. 12(3))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "13"
dpo_required: "conditional (GDPR Art. 37)"
registration_required: "no (no registration in the GDPR or the Act)"
data_localization: "none: no general localisation duty in the GDPR or the national act"
cross_border_rule: "GDPR Chapter V: adequacy decision, appropriate safeguards (SCC/BCR) or Art. 49 derogations"
extraterritorial: yes
max_penalty: "EUR 20,000,000 or 4% of worldwide annual turnover (GDPR Art. 83(5)); public authorities capped at EUR 50,000 plus EUR 50 per day (Act art. 21)"
tags: [privacy-law, mt, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Malta: Data Protection Act (Cap. 586)

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note covers the national act that supplements the GDPR. It is a working summary for engineering planning, not legal advice. The operative parts of the saved text were read in English (official or authority translation) with spot checks against the original.

## Status and authoritative source

Status: comprehensive. The GDPR applies directly; the national act is the Data Protection Act, Chapter 586, enacted as Act XX of 2018 and dated 28 May 2018, as amended by Act XII of 2021 and Legal Notice 212 of 2023 (header of the saved text). It repealed and replaced the former Data Protection Act, Cap. 440 (long title; art. 34). Its purpose is to implement and further specify the GDPR (art. 2).

Authoritative source: legislation.mt, the official Laws of Malta database, English version (English and Maltese are both official languages). Also saved from the same site: Subsidiary Legislation 586.11 (child's consent for information society services, Legal Notice 179 of 2018) and S.L. 586.01 (Processing of Personal Data (Electronic Communications Sector) Regulations, which carry the cookie rule). Regulator: Information and Data Protection Commissioner (art. 11).

## Who and what the law covers

The Act applies to processing wholly or partly by automated means and to manual filing systems, except activities outside Union law (art. 4(1)). Territorial reach follows establishment in Malta and, for controllers outside the Union, the offering of goods or services to or monitoring of data subjects in Malta (art. 4, remaining sub-articles, read in part).

The GDPR itself reaches controllers and processors established in the Union and those outside it that offer goods or services to, or monitor, people in the Union (GDPR Art. 3); see the [EU GDPR](eu_european-union.md) note.

## Lawful bases and consent

GDPR Art. 6 and 7 apply. An identity document may be processed only when clearly justified by the purpose and by the importance of secure identification or another valid legal reason, and the national identity number only under appropriate safeguards (art. 8). Storing information on, or gaining access to information stored in, a subscriber's or user's terminal equipment requires consent after clear and comprehensive information (S.L. 586.01 reg. 5(1)).

## Rights of the individual

GDPR Art. 12-22 apply. Controllers may derogate from Art. 15, 16, 18 and 21 for scientific or historical research or official statistics where the rights would make the purpose impossible or seriously impair it (art. 6(1)). The Minister may restrict controller obligations by regulations under GDPR Art. 23 (art. 5). A data subject may sue the controller or processor in the First Hall of the Civil Court for an effective remedy and for damages, including moral damages (art. 30(1)-(3)), within twelve months of becoming aware of the contravention (art. 30(4)).

## Security and breach notification

GDPR Art. 32-34 apply (72 hours to the Commissioner); the Act adds no separate breach rule for ordinary controllers. S.L. 586.01 has its own security and breach provisions for electronic communications providers (not read in detail).

## Cross-border transfers and data localization

GDPR Chapter V applies. In the absence of an adequacy decision the Minister may, by regulations, limit the transfer of specific categories of personal data to a third country for important reasons of public interest (art. 10); no such regulation was looked for.

## Retention and deletion

GDPR Art. 5(1)(e) applies; the Act sets no general retention period. S.L. 586.01 Part II (regs. 18-22) obliges communications service providers to retain listed traffic and location data, which does not bind ordinary controllers.

## Governance duties (officer, registration, records, impact assessments)

GDPR Art. 30, 35, 37-39 apply. A controller must consult and obtain prior authorisation from the Commissioner before processing, in the public interest, genetic, biometric or health data for statistical or research purposes or special categories for managing social care services (art. 7).

## Children and sensitive data

Processing a child's personal data in relation to information society services is lawful on the child's own consent where the child is thirteen years of age (S.L. 586.11 reg. 4, made under the power in art. 33 of the Act). Genetic, biometric and health data in the public interest: prior authorisation under art. 7.

## Penalties and enforcement

The Commissioner imposes GDPR Art. 83 fines, recoverable as a civil debt and subject to appeal to the Information and Data Protection Appeals Tribunal (art. 20, 24, 26). Fines on a public authority or body are capped at EUR 25,000 per violation plus EUR 25 per day for Art. 83(4) infringements and EUR 50,000 plus EUR 50 per day for Art. 83(5)-(6) infringements (art. 21). Knowingly giving the Commissioner false information or not complying with a lawful request in an investigation is an offence punishable with a fine of EUR 1,250 to 50,000 or six months' imprisonment or both (art. 22).

## What MineDefender must build

National requirements (Malta):

- Set the digital age of consent to 13 for users in Malta and collect parental consent below it (S.L. 586.11 reg. 4).
- Obtain prior consent before the LocalDefender box or any app stores or reads information on a user's terminal equipment, unless an exemption in the regulations applies (S.L. 586.01 reg. 5).
- Do not collect copies of identity documents or the national identity number unless secure identification genuinely requires it, and protect them with additional safeguards (art. 8).
- Keep evidence of lawful processing for at least twelve months after any event a customer could complain about, to defend civil actions for damages including moral damages (art. 30(3)-(4)).
- Answer every request made by the Commissioner in an investigation truthfully and on time, since failure is a criminal offence (art. 22).

Baseline requirements from the GDPR, which apply in Malta unchanged (details in the [EU GDPR](eu_european-union.md) note):

- Record one lawful basis per processing purpose, and where the basis is consent keep a timestamped proof of exactly what was agreed (GDPR Art. 6(1), 7(1)).
- Make withdrawal of consent as easy as giving it, effective for all future processing (GDPR Art. 7(3)).
- Answer access, rectification, erasure, restriction, objection and portability requests within one month, extendable by two further months with notice (GDPR Art. 12(3), 15-21).
- Provide a structured, commonly used, machine-readable export of the data the customer provided, and direct transmission to another controller where technically feasible (GDPR Art. 20).
- Erase on request or when the purpose ends, and pass the erasure or correction on to every recipient of the data, including data buyers (GDPR Art. 17, 19).
- Detect, log and assess personal data breaches so the regulator can be notified within 72 hours and affected individuals without undue delay where the risk is high (GDPR Art. 33, 34).
- Apply encryption, pseudonymisation, access control, resilience and regular testing proportionate to the risk, with data protection by design and by default (GDPR Art. 25, 32).
- Keep a record of processing activities and run a data protection impact assessment before large-scale or systematic monitoring of network metadata (GDPR Art. 30, 35).
- Send personal data outside the EEA only under an adequacy decision, standard contractual clauses or another Chapter V mechanism, and bind every processor by contract (GDPR Art. 28, 44-49).
- For the customer's sale of their own data, treat each buyer and purpose as a separate, explicit, revocable consent and never make it a condition of the service; the GDPR has no dedicated 'data sale' or broker opt-out rule, so consent, purpose limitation and the right to object govern it (GDPR Art. 5(1)(b), 6(1)(a), 7(4), 21).
- If the company has no EU establishment, appoint a representative in the Union (GDPR Art. 27).

## Open points and uncertainty

- Article 4 (territorial scope) and S.L. 586.01 were read only in part.
- Whether any ministerial regulation under art. 10 currently limits transfers of specific data categories was not checked.
- The exact commencement notice for Act XX of 2018 was not read; 28 May 2018 is the date printed on the Act.
- GDPR article references in this note were not re-read here; they rely on the separate [EU GDPR](eu_european-union.md) note.
