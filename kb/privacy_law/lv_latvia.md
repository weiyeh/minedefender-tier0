---
type: PrivacyLaw
title: "Latvia: Personal Data Processing Law"
description: "Comprehensive: GDPR plus the Personal Data Processing Law of 21 June 2018, in force since 5 July 2018; regulator Data State Inspectorate (Datu valsts inspekcija)."
jurisdiction: "Latvia"
code: lv
region: Europe
status: comprehensive
law_name: "Fizisko personu datu apstrādes likums (Personal Data Processing Law) of 21 June 2018, as amended 23 May 2019 and 6 May 2021"
in_force: "2018-07-05"
regulator: "Datu valsts inspekcija (Data State Inspectorate)"
gdpr_relation: eu-member
official_source: "https://likumi.lv/ta/id/300099-fizisko-personu-datu-apstrades-likums"
saved_text: [docs/privacy_law/lv/lv_personal-data-processing-law_lv.html, docs/privacy_law/lv/lv_personal-data-processing-law_en.html]
read_depth: targeted
breach_notice_regulator: "72 hours (GDPR Art. 33)"
breach_notice_individuals: "without undue delay where high risk (GDPR Art. 34)"
access_request_deadline: "one month, extendable by two months (GDPR Art. 12(3))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "13"
dpo_required: "conditional (GDPR Art. 37; Law Sections 17-20 on qualification and the public DPO list)"
registration_required: "no (controllers are not registered; DPOs may be entered in a list, Section 18)"
data_localization: "none: no general localisation duty in the GDPR or the national act"
cross_border_rule: "GDPR Chapter V: adequacy decision, appropriate safeguards (SCC/BCR) or Art. 49 derogations"
extraterritorial: yes
max_penalty: "EUR 20,000,000 or 4% of worldwide annual turnover (GDPR Art. 83(5)); officials of public bodies: up to 200 fine units (Section 38)"
tags: [privacy-law, lv, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Latvia: Personal Data Processing Law

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note covers the national act that supplements the GDPR. It is a working summary for engineering planning, not legal advice. The operative parts of the saved text were read in English (official or authority translation) with spot checks against the original.

## Status and authoritative source

Status: comprehensive. The GDPR applies directly; the national act is the Personal Data Processing Law, adopted by the Saeima on 21 June 2018 and proclaimed on 4 July 2018 (closing formula of the saved text), in force the day after proclamation (final sentence of the Transitional Provisions), that is 5 July 2018. It repealed the Personal Data Protection Law of 2000 (Transitional Provisions, point 1). Likumi.lv shows the version in force since 4 June 2021 as the current one on 18 November 2026 (version selector in the saved page), after amendments of 23 May 2019 and 6 May 2021.

Authoritative source: likumi.lv, the official legislation database of Latvijas Vestnesis (official publisher). Saved: the Latvian text and the English translation by the State Language Centre published on the same site (https://likumi.lv/ta/en/en/id/300099-personal-data-processing-law). Regulator: Data State Inspectorate (Section 3).

## Who and what the law covers

The Law supplements the GDPR and does not redefine its scope (Section 2, purpose clause, heading read). Natural persons' dash-cam recording in road traffic and video surveillance for personal or household purposes are outside the Law and the GDPR, but large-scale surveillance of public space is not household use (Section 36(1)-(2)).

The GDPR itself reaches controllers and processors established in the Union and those outside it that offer goods or services to, or monitor, people in the Union (GDPR Art. 3); see the [EU GDPR](eu_european-union.md) note.

## Lawful bases and consent

Processing is permitted on any ground in GDPR Art. 6(1) (Section 25(1)); special-category data on a ground in GDPR Art. 9(2) or where external laws provide for it (Section 25(2)). Processing for another purpose is allowed only if not prohibited and a GDPR ground exists or the purposes are compatible (Section 25(3)).

## Rights of the individual

GDPR rights apply, subject to restrictions in other laws (Section 26(1)). Access does not extend to information whose disclosure is prohibited under national security, public safety, criminal law, tax, anti-money-laundering or financial supervision rules (Section 27(1)). The data subject may obtain information about recipients to whom data were disclosed over the last two years (Section 27(3)). A civil claim for breach of the GDPR must be brought within five years (Section 26(2)).

## Security and breach notification

GDPR Art. 32-34 apply. Where a controller is obliged to keep system audit trails (records of access, input, amendment, erasure and sending of data), they are stored for not longer than one year after the entry unless laws or the nature of the processing require otherwise (Section 37(1)-(2)). The controller need not keep audit trails solely to answer data subject requests and may decline Art. 15 information that was only in audit trails it no longer holds (Section 37(3)-(4)).

## Cross-border transfers and data localization

GDPR Chapter V governs transfers; the Law adds no localisation rule and no extra transfer condition (no such section in the saved text).

## Retention and deletion

Storage limitation follows GDPR Art. 5(1)(e) (applied through Section 25(3)). The only fixed period in the Law is the one-year ceiling for audit trails (Section 37(2)).

## Governance duties (officer, registration, records, impact assessments)

DPO designation follows GDPR Art. 37. The Inspectorate keeps a public list of data protection officers and runs a qualification examination for inclusion in it (Sections 18-19); requirements for a DPO are in Section 17. Video-surveillance notices must state at least the controller's name and contact details, the purpose, and where the rest of the Art. 13 information can be found (Section 36(3)).

## Children and sensitive data

A child's consent to information society services is valid from the age of 13; below 13 the consent of a parent or legal guardian is required (Section 33). Special-category data: see Section 25(2).

## Penalties and enforcement

The Inspectorate applies the GDPR Art. 83 fines. Section 38 adds administrative liability of officials of public-law legal persons: a warning or a fine of up to 200 fine units for illegal activities with personal data or for failing the controller's or processor's obligations (Section 38(1)-(2)); the Inspectorate conducts these proceedings (Section 39).

## What MineDefender must build

National requirements (Latvia):

- Set the digital age of consent to 13 for users in Latvia and collect parental or guardian consent below it (Section 33).
- Keep a log of every recipient to whom a customer's data is disclosed (including buyers) for at least two years so recipient information can be given on request (Section 27(3)).
- Give system audit trails (access, input, change, erasure, sending) a default retention of at most one year unless another law or the nature of the processing justifies longer (Section 37(2)).
- Plan for civil claims up to five years after an infringement when deciding how long to keep evidence of consent and processing (Section 26(2)).
- If cameras are ever used, put the controller's name, contact details and purpose on the sign with a pointer to the full notice (Section 36(3)).

Baseline requirements from the GDPR, which apply in Latvia unchanged (details in the [EU GDPR](eu_european-union.md) note):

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

- The value of a 'fine unit' is set outside this Law and was not checked.
- The national cookie and electronic-marketing rule sits in the Electronic Communications Law and the Law on Information Society Services; neither was saved or read.
- Likumi.lv marks the 4 June 2021 consolidation as current; no later amendment was found, but pending bills were not searched in the Saeima database.
- GDPR article references in this note were not re-read here; they rely on the separate [EU GDPR](eu_european-union.md) note.
