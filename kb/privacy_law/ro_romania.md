---
type: PrivacyLaw
title: "Romania: Law 190/2018 implementing the GDPR"
description: "Comprehensive: GDPR plus Law no. 190/2018 of 18 July 2018 on implementing measures, in force since 31 July 2018; regulator National Supervisory Authority for Personal Data Processing (ANSPDCP)."
jurisdiction: "Romania"
code: ro
region: Europe
status: comprehensive
law_name: "Legea nr. 190 din 18 iulie 2018 privind masuri de punere in aplicare a Regulamentului (UE) 2016/679, Monitorul Oficial nr. 651 din 26 iulie 2018"
in_force: "2018-07-31"
regulator: "Autoritatea Nationala de Supraveghere a Prelucrarii Datelor cu Caracter Personal (ANSPDCP)"
gdpr_relation: eu-member
official_source: "https://www.dataprotection.ro/servlet/ViewDocument?id=1520"
saved_text: [docs/privacy_law/ro/ro_legea-190-2018_ro.pdf, docs/privacy_law/ro/ro_legea-190-2018_en.pdf]
read_depth: targeted
breach_notice_regulator: "72 hours (GDPR Art. 33)"
breach_notice_individuals: "without undue delay where high risk (GDPR Art. 34)"
access_request_deadline: "one month, extendable by two months (GDPR Art. 12(3))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "16 (GDPR default; the Law sets no other age)"
dpo_required: "conditional (GDPR Art. 37, Law art. 10); also required when the national identification number is processed on legitimate interest (art. 4(2)(b))"
registration_required: "no (no registration in the GDPR or the Law)"
data_localization: "none: no general localisation duty in the GDPR or the national act"
cross_border_rule: "GDPR Chapter V: adequacy decision, appropriate safeguards (SCC/BCR) or Art. 49 derogations"
extraterritorial: yes
max_penalty: "EUR 20,000,000 or 4% of worldwide annual turnover (GDPR Art. 83(5), via art. 12 and Law 102/2005 art. 14); public authorities capped at RON 200,000 (art. 14(6))"
tags: [privacy-law, ro, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Romania: Law 190/2018 implementing the GDPR

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note covers the national act that supplements the GDPR. It is a working summary for engineering planning, not legal advice. The operative parts of the saved text were read in English (official or authority translation) with spot checks against the original.

## Status and authoritative source

Status: comprehensive. The GDPR applies directly; the national act is Law no. 190 of 18 July 2018 on implementing measures for the GDPR, which entered into force five days after publication in the Official Gazette (art. 16). Publication in Monitorul Oficial no. 651 of 26 July 2018 and the resulting date of 31 July 2018 are from secondary sources and general knowledge. The regulator's organisation is governed by Law no. 102/2005, amended by art. 15 of this Law.

Authoritative source: the regulator's own site (dataprotection.ro), which publishes the Romanian text and an English translation as PDFs; both are saved. The official legislation portal legislatie.just.ro (https://legislatie.just.ro/Public/DetaliiDocument/203151) dropped every connection from this machine (HTTP/2 protocol error), so the saved Romanian copy is the authority's, not the portal's consolidated form. Regulator: ANSPDCP.

## Who and what the law covers

The Law lays down national measures implementing in particular GDPR Art. 6(2), 9(4), 37-39, 42, 43, 83(7), 85 and 87-89 (art. 1). It does not restate the GDPR's territorial scope.

The GDPR itself reaches controllers and processors established in the Union and those outside it that offer goods or services to, or monitor, people in the Union (GDPR Art. 3); see the [EU GDPR](eu_european-union.md) note.

## Lawful bases and consent

GDPR Art. 6 and 7 apply. Processing a national identification number, including collecting or disclosing documents that contain it, must rest on a GDPR Art. 6(1) basis (art. 4(1)); if the basis is legitimate interest the controller must put in place data-minimisation and security measures, designate a DPO, set retention and erasure deadlines and train staff regularly (art. 4(2)(a)-(d)). Electronic monitoring or video surveillance of employees on legitimate interest is allowed only if the interest is duly justified, employees are fully informed, the union or staff representatives were consulted, less intrusive means proved ineffective, and retention does not exceed 30 days save justified cases (art. 5).

## Rights of the individual

GDPR Art. 12-22 apply. Derogations exist for journalistic, academic, artistic or literary purposes (art. 7) and for research, statistics and archiving (art. 8).

## Security and breach notification

GDPR Art. 32-34 apply (72 hours to ANSPDCP). The Law adds no separate breach rule.

## Cross-border transfers and data localization

GDPR Chapter V applies; the Law adds no localisation rule (none in the saved text).

## Retention and deletion

GDPR Art. 5(1)(e) applies. Specific national limits: employee monitoring data no more than 30 days (art. 5(e)); retention and erasure deadlines must be set when the national identification number is processed on legitimate interest (art. 4(2)(c)).

## Governance duties (officer, registration, records, impact assessments)

DPO designation and tasks follow GDPR Art. 37-39 (art. 10). Certification bodies are accredited under art. 11.

## Children and sensitive data

The Law has no provision on the age of a child's consent, so the GDPR default of 16 applies (GDPR Art. 8(1)). Processing genetic, biometric or health data for automated decision-making or profiling is permitted only with the data subject's explicit consent or under explicit legal provisions with appropriate safeguards (art. 3(1)); health data processed for public health may not be further processed for other purposes by third entities (art. 3(2)).

## Penalties and enforcement

ANSPDCP applies reprimands and fines; fines follow GDPR Art. 83 (art. 12; Law 102/2005 art. 14 as amended by art. 15). Public authorities and bodies first receive a reprimand with a remedial plan (art. 13(1)); if the plan is not carried out they can be fined RON 10,000 to 100,000 for Art. 83(4)-type breaches and breaches of art. 3-9 of the Law (art. 14(2)-(4)) and RON 10,000 to 200,000 for Art. 83(5)-type breaches or for ignoring an ANSPDCP decision (art. 14(5)-(8)).

## What MineDefender must build

National requirements (Romania):

- Apply the GDPR default digital age of consent of 16 for users in Romania (GDPR Art. 8(1)).
- Do not collect the Romanian personal numeric code (CNP) or copies of identity documents on a legitimate-interest basis unless a DPO is designated, retention and erasure deadlines are set, minimisation and security measures are in place and staff are trained (art. 4(2)).
- Require explicit consent before any genetic, biometric or health data is used for profiling or automated decisions, including by data buyers (art. 3(1)).
- If staff activity is electronically monitored, inform employees, consult their representatives, document why less intrusive means fail and delete the monitoring data within 30 days (art. 5).

Baseline requirements from the GDPR, which apply in Romania unchanged (details in the [EU GDPR](eu_european-union.md) note):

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

- The publication reference (Monitorul Oficial 651 of 26 July 2018) and the in-force date are not printed in the saved PDFs and come from secondary sources.
- Whether Law 190/2018 has been amended since 2018 could not be checked because legislatie.just.ro was unreachable; one search result said no amendment was found, which is not authoritative.
- The cookie and e-marketing rule is Law 506/2004; not saved or read.
- The English text is the authority's translation; the Romanian text prevails.
- GDPR article references in this note were not re-read here; they rely on the separate [EU GDPR](eu_european-union.md) note.
