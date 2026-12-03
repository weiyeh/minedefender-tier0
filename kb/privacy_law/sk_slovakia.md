---
type: PrivacyLaw
title: "Slovakia: Act 18/2018 Coll. on Personal Data Protection"
description: "Comprehensive: GDPR plus Act No. 18/2018 Coll. on Personal Data Protection, in force since 25 May 2018 (version effective 18 August 2026 saved); regulator Office for Personal Data Protection of the Slovak Republic."
jurisdiction: "Slovakia"
code: sk
region: Europe
status: comprehensive
law_name: "Zakon c. 18/2018 Z. z. o ochrane osobnych udajov a o zmene a doplneni niektorych zakonov (of 29 November 2017)"
in_force: "2018-05-25"
regulator: "Urad na ochranu osobnych udajov Slovenskej republiky"
gdpr_relation: eu-member
official_source: "https://static.slov-lex.sk/pdf/SK/ZZ/2018/18/ZZ_2018_18_20260818.pdf"
saved_text: [docs/privacy_law/sk/sk_zakon-18-2018_sk.pdf]
read_depth: original-language-targeted
breach_notice_regulator: "72 hours (GDPR Art. 33)"
breach_notice_individuals: "without undue delay where high risk (GDPR Art. 34)"
access_request_deadline: "one month, extendable by two months (GDPR Art. 12(3))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "16"
dpo_required: "conditional (GDPR Art. 37)"
registration_required: "no (no registration in the GDPR or the Act)"
data_localization: "none: no general localisation duty in the GDPR or the national act"
cross_border_rule: "GDPR Chapter V: adequacy decision, appropriate safeguards (SCC/BCR) or Art. 49 derogations"
extraterritorial: yes
max_penalty: "EUR 20,000,000 or 4% of worldwide annual turnover (Act par. 104(2); GDPR Art. 83(5))"
tags: [privacy-law, sk, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Slovakia: Act 18/2018 Coll. on Personal Data Protection

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note covers the national act that supplements the GDPR. It is a working summary for engineering planning, not legal advice. The saved text was read in the original language only (no official translation saved); the operative parts were located by search and read, not every page.

## Status and authoritative source

Status: comprehensive. The GDPR applies directly; the national act is Act No. 18/2018 Coll. of 29 November 2017, promulgated on 30 January 2018 (header of the saved text) and effective on 25 May 2018 (commencement clause, line 'Tento zakon nadobuda ucinnost 25. maja 2018'). The saved file is the consolidated 'time version' effective from 18 August 2026, which Slov-Lex marks as legally binding ('Obsah dokumentu je pravne zavazny'); the previous version ran from 1 July 2024 to 17 August 2026.

Authoritative source: Slov-Lex, the official electronic Collection of Laws (static.slov-lex.sk PDF). Slovak only; no official English translation was found on a reachable official page. Regulator: Office for Personal Data Protection ('urad' throughout the Act).

## Who and what the law covers

The Act has a dual structure. Its second and third parts (which restate GDPR-like rules, including par. 15 and par. 40) and par. 2 and par. 5 do NOT apply to processing covered by the GDPR; the rest of the Act does (par. 3(2)). The third part governs police and justice authorities (par. 3(3)). So for a commercial controller the GDPR itself plus the Act's special-situations, supervision and sanctions parts apply.

The GDPR itself reaches controllers and processors established in the Union and those outside it that offer goods or services to, or monitor, people in the Union (GDPR Art. 3); see the [EU GDPR](eu_european-union.md) note.

## Lawful bases and consent

GDPR Art. 6 and 7 apply. The Act allows processing without consent where necessary for academic, artistic or literary purposes and for informing the public by mass media, unless this violates personality or privacy rights (par. 78(1)-(2)). An employer may disclose or publish an employee's listed work contact details where needed for work duties (par. 78(3)). The generally applicable identifier (birth number) may be used to identify a person only if necessary for the purpose of the processing (par. 78(4)).

## Rights of the individual

GDPR Art. 12-22 apply to GDPR-covered processing; the Act's own rights chapter (par. 19-29) applies to processing outside the GDPR (par. 3(2)).

## Security and breach notification

GDPR Art. 32-34 apply (72 hours to the Office); the Act's par. 40 sets the same 72-hour rule for processing outside the GDPR (par. 40(1)). Controllers and processors must keep confidential the personal data they process, also after processing ends (par. 79(1)), and must bind to confidentiality every natural person who comes into contact with personal data, lasting beyond the end of employment (par. 79(2)).

## Cross-border transfers and data localization

GDPR Chapter V applies; no localisation rule was found in the parts read.

## Retention and deletion

GDPR Art. 5(1)(e) applies; no general national retention period was found in the parts read.

## Governance duties (officer, registration, records, impact assessments)

GDPR Art. 30, 35, 37-39 apply. The confidentiality undertakings of par. 79 must be documented for staff.

## Children and sensitive data

For processing outside the GDPR the Act sets the age of consent for information society services at 16 and requires reasonable efforts to verify the legal representative's consent (par. 15(1)-(2)); for GDPR-covered processing the GDPR default of 16 applies, since Slovakia has not lowered it (GDPR Art. 8(1); par. 3(2)).

## Penalties and enforcement

The Office may fine up to EUR 10,000,000 or 2% of worldwide annual turnover for breaches of the controller and processor obligations listed in par. 104(1), including GDPR Art. 8, 11, 25-39, 42 and 43 and the confidentiality duty of par. 79, and up to EUR 20,000,000 or 4% for breaches of the basic principles including consent (GDPR Art. 5-7, 9) and of data subject rights (GDPR Art. 12-22) (par. 104(2)(a)-(b)). Public authorities are included among those who can be fined (par. 104(1)(a)).

## What MineDefender must build

National requirements (Slovakia):

- Apply a digital age of consent of 16 for users in Slovakia and make reasonable efforts to verify parental consent below it (GDPR Art. 8(1)-(2); Act par. 15 for non-GDPR processing).
- Have every employee and contractor who can see personal data sign a confidentiality undertaking that survives the end of the contract, and keep the signed record (par. 79(2)).
- Do not use the Slovak birth number as a customer identifier unless strictly necessary for the processing purpose (par. 78(4)).
- Treat breach of the confidentiality duty as a fineable event in the incident process (par. 104(1)(a) with par. 79).

Baseline requirements from the GDPR, which apply in Slovakia unchanged (details in the [EU GDPR](eu_european-union.md) note):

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

- What changed in the version effective 18 August 2026 (and which amending act made it) was not traced.
- Par. 78(4)-(11) and the supervision procedure (par. 90-103) were not read in full; the birth-number rule is quoted only as far as read.
- The cookie rule is in the Electronic Communications Act No. 452/2021 Coll.; not saved or read.
- The Act's footnote 1 still cites the older Act 351/2011 on electronic communications; not investigated.
- GDPR article references in this note were not re-read here; they rely on the separate [EU GDPR](eu_european-union.md) note.
