---
type: PrivacyLaw
title: "Netherlands: GDPR Implementation Act (UAVG)"
description: "Comprehensive: GDPR plus the Uitvoeringswet Algemene verordening gegevensbescherming of 16 May 2018, in force since 25 May 2018 (version in force from 1 September 2026 saved); regulator Autoriteit Persoonsgegevens."
jurisdiction: "Netherlands"
code: nl
region: Europe
status: comprehensive
law_name: "Uitvoeringswet Algemene verordening gegevensbescherming (UAVG), Wet van 16 mei 2018, BWBR0040940"
in_force: "2018-05-25"
regulator: "Autoriteit Persoonsgegevens (AP)"
gdpr_relation: eu-member
official_source: "https://wetten.overheid.nl/BWBR0040940/"
saved_text: [docs/privacy_law/nl/nl_uavg_nl.html]
read_depth: original-language-targeted
breach_notice_regulator: "72 hours (GDPR Art. 33)"
breach_notice_individuals: "without undue delay where high risk (GDPR Art. 34)"
access_request_deadline: "one month, extendable by two months (GDPR Art. 12(3))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "16 (GDPR default; UAVG art. 5 extends the same age to consent outside GDPR Art. 8)"
dpo_required: "conditional (GDPR Art. 37)"
registration_required: "no (no registration in the GDPR or the UAVG)"
data_localization: "none: no general localisation duty in the GDPR or the national act"
cross_border_rule: "GDPR Chapter V: adequacy decision, appropriate safeguards (SCC/BCR) or Art. 49 derogations"
extraterritorial: yes
max_penalty: "EUR 20,000,000 or 4% of worldwide annual turnover (GDPR Art. 83(5); UAVG art. 17 for criminal-data breaches)"
tags: [privacy-law, nl, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Netherlands: GDPR Implementation Act (UAVG)

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note covers the national act that supplements the GDPR. It is a working summary for engineering planning, not legal advice. The saved text was read in the original language only (no official translation saved); the operative parts were located by search and read, not every page.

## Status and authoritative source

Status: comprehensive. The GDPR applies directly; the national act is the GDPR Implementation Act (UAVG), an Act of 16 May 2018 (title in the saved text), which repealed the Wet bescherming persoonsgegevens (art. 51). The saved page is the consolidated text marked 'Geldend van 01-09-2026 t/m heden', consulted on 18 November 2026, so it includes the changes in force on 1 September 2026 (for example art. 2a on small enterprises, art. 23a, 30a, 30b and 47a). The in-force date of 25 May 2018 is from general knowledge; art. 53 leaves commencement to a royal decree.

Authoritative source: wetten.overheid.nl, the official consolidated legislation database of the Dutch government. No official English translation was saved. Regulator: Autoriteit Persoonsgegevens (art. 6).

## Who and what the law covers

The UAVG applies to processing in the context of an establishment of a controller or processor in the Netherlands (art. 4(1)) and to processing of data subjects who are in the Netherlands by a controller or processor not established in the EU, where it relates to offering them goods or services or monitoring their behaviour in the Netherlands (art. 4(2)). The GDPR is applied by extension to processing outside its scope (art. 3).

The GDPR itself reaches controllers and processors established in the Union and those outside it that offer goods or services to, or monitor, people in the Union (GDPR Art. 3); see the [EU GDPR](eu_european-union.md) note.

## Lawful bases and consent

GDPR Art. 6 and 7 apply. Where GDPR Art. 8 does not apply and processing rests on consent, a data subject under 16 needs the consent of the legal representative (art. 5(1)); consent can be withdrawn at any time by the representative and by a data subject aged 12 or over (art. 5(3)). A statutory national identification number (the BSN) may be used only to carry out the law that prescribes it or for purposes laid down by law (art. 46).

## Rights of the individual

GDPR Art. 12-22 apply. For a data subject under 12 the rights are exercised by the legal representative; between 12 and 16 by the data subject and also by the representative (art. 5(4)). A person may petition the court against a private controller's decision on a rights request within six weeks of the answer (art. 35). The ban on solely automated decisions does not apply where the decision, other than one based on profiling, is necessary for a legal obligation or a public-interest task, provided suitable measures are taken; for non-public controllers those measures must include human intervention, the right to express a view and the right to contest (art. 40). Art. 41 allows controllers to set aside rights and duties for the GDPR Art. 23 interests.

## Security and breach notification

GDPR Art. 32-34 apply (72 hours to the AP). GDPR Art. 34 (telling the data subject) does not apply to financial undertakings within the meaning of the Financial Supervision Act (art. 42).

## Cross-border transfers and data localization

GDPR Chapter V applies; the UAVG adds no localisation rule. The AP may bring court proceedings where it considers a transfer to a third country infringes the GDPR (art. 20).

## Retention and deletion

GDPR Art. 5(1)(e) applies; the UAVG sets no general retention period.

## Governance duties (officer, registration, records, impact assessments)

GDPR Art. 30, 35, 37-39 apply. DPOs and others handling data are bound by confidentiality (art. 39). In applying the GDPR the AP must take account of the specific needs of micro, small and medium-sized enterprises (art. 2a).

## Children and sensitive data

The GDPR default age of 16 applies to information society services, and art. 5(1) applies the same age to other consent-based processing. Special categories may be processed only under the specific national exceptions in art. 22-30; biometric data for unique identification only where necessary for authentication or security purposes (art. 29). Criminal-offence data are governed by art. 31-33.

## Penalties and enforcement

The AP imposes the GDPR Art. 83 fines; for breaches of GDPR Art. 10 or UAVG art. 31 the maximum is EUR 20,000,000 or 4% of worldwide annual turnover (art. 17(1)). Public authorities can be fined up to the Art. 83(4)-(6) amounts (art. 18(1)). The AP may also impose an order under administrative coercion (art. 16).

## What MineDefender must build

National requirements (Netherlands):

- Apply a digital age of consent of 16 for users in the Netherlands and require the legal representative's consent below it for every consent-based feature (art. 5(1); GDPR Art. 8(1)).
- Let a data subject aged 12 or over withdraw consent themselves, and let both the child and the legal representative exercise access, deletion and other rights between ages 12 and 16 (art. 5(3)-(4)).
- Do not use the BSN (citizen service number) as an identifier or collect it at all unless a specific law requires it (art. 46).
- If biometric login is offered, restrict it to authentication or security needs and document the necessity (art. 29).
- Where any automated decision with legal effect is made, provide human intervention, a way to express a view and a way to contest (art. 40(3); GDPR Art. 22).

Baseline requirements from the GDPR, which apply in Netherlands unchanged (details in the [EU GDPR](eu_european-union.md) note):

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

- The amending acts behind the 1 September 2026 version (and what exactly changed) were not traced; only the consolidated text was read.
- The commencement date 25 May 2018 comes from general knowledge, not from the saved text.
- The cookie rule is Telecommunicatiewet art. 11.7a; not saved or read.
- Art. 41 (restrictions on rights) and art. 22-30 were skimmed, not read in full.
- GDPR article references in this note were not re-read here; they rely on the separate [EU GDPR](eu_european-union.md) note.
