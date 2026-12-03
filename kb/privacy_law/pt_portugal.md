---
type: PrivacyLaw
title: "Portugal: Lei 58/2019 (GDPR execution law)"
description: "Comprehensive: GDPR plus Lei n. 58/2019 of 8 August 2019, in force since 9 August 2019; regulator Comissao Nacional de Protecao de Dados (CNPD)."
jurisdiction: "Portugal"
code: pt
region: Europe
status: comprehensive
law_name: "Lei n. 58/2019, de 8 de agosto (assegura a execucao, na ordem juridica nacional, do Regulamento (UE) 2016/679), Diario da Republica, 1. serie, n. 151"
in_force: "2019-08-09"
regulator: "Comissao Nacional de Protecao de Dados (CNPD)"
gdpr_relation: eu-member
official_source: "https://files.diariodarepublica.pt/1s/2019/08/15100/0000300040.pdf"
saved_text: [docs/privacy_law/pt/pt_lei-58-2019_pt.pdf]
read_depth: original-language-targeted
breach_notice_regulator: "72 hours (GDPR Art. 33)"
breach_notice_individuals: "without undue delay where high risk (GDPR Art. 34)"
access_request_deadline: "one month, extendable by two months (GDPR Art. 12(3))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "13"
dpo_required: "conditional (GDPR Art. 37; Lei 58/2019 art. 12 for public entities)"
registration_required: "no (no registration in the GDPR or the Lei)"
data_localization: "none: no general localisation duty in the GDPR or the national act"
cross_border_rule: "GDPR Chapter V: adequacy decision, appropriate safeguards (SCC/BCR) or Art. 49 derogations"
extraterritorial: yes
max_penalty: "EUR 20,000,000 or 4% of worldwide annual turnover (Lei 58/2019 art. 37(2)(a)); imprisonment up to one year, doubled for special-category data (art. 46)"
tags: [privacy-law, pt, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Portugal: Lei 58/2019 (GDPR execution law)

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note covers the national act that supplements the GDPR. It is a working summary for engineering planning, not legal advice. The saved text was read in the original language only (no official translation saved); the operative parts were located by search and read, not every page.

## Status and authoritative source

Status: comprehensive. The GDPR applies directly; the national act is Lei n. 58/2019 of 8 August 2019, published in Diario da Republica, 1st series, No 151 of 8 August 2019 and in force the day after publication (art. 68(1)), that is 9 August 2019. The saved file is the original gazette publication (pages 3-40), which also contains the amendments the Lei made to the CNPD's organic law (Lei 43/2004).

Authoritative source: Diario da Republica (official gazette), PDF from files.diariodarepublica.pt. The consolidated view on diariodarepublica.pt is a JavaScript application that curl cannot read, so later amendments, if any, were not checked there. Portuguese only. Regulator: CNPD, the national supervisory authority for the GDPR (art. 3).

## Who and what the law covers

The Lei applies to processing carried out in national territory regardless of the public or private nature of the controller or processor (art. 2(1)), and to processing outside national territory when carried out in the context of an establishment in Portugal or when it affects data subjects in Portugal under GDPR Art. 3(2) (art. 2(2)(a)-(b)).

The GDPR itself reaches controllers and processors established in the Union and those outside it that offer goods or services to, or monitor, people in the Union (GDPR Art. 3); see the [EU GDPR](eu_european-union.md) note.

## Lawful bases and consent

GDPR Art. 6 and 7 apply. Employers process workers' data within the limits of the Labour Code and the specific rules of art. 28. Video surveillance for protection of persons and property is subject to the conditions of art. 19.

## Rights of the individual

GDPR Art. 12-22 apply. The right to portability covers only data supplied by the data subject, and portability should take place in an open format whenever possible (art. 18(1)-(2)). Information and access rights cannot be exercised where the law imposes a duty of secrecy on the controller that is opposable to the data subject (art. 20(1)). Personal data of deceased persons are protected when they are special-category data or relate to private life, image or communications data, and the access, rectification and erasure rights are exercised by the person the deceased designated or, failing that, by heirs (art. 17(1)-(2); paragraph 2 read in part and completed from general knowledge).

## Security and breach notification

GDPR Art. 32-34 apply (72 hours to the CNPD). For health and genetic data, access follows the need-to-know principle (art. 29(1)).

## Cross-border transfers and data localization

GDPR Chapter V applies. Transfers by public entities exercising public powers in fulfilment of legal obligations are treated as being in the public interest for the purposes of GDPR Art. 49(4) (art. 22). No localisation rule.

## Retention and deletion

The retention period is the one fixed by law or regulation or, failing that, what is necessary for the purpose (art. 21(1)). Where the end of necessity cannot be determined in advance (archiving, research, statistics) retention is lawful with adequate technical and organisational measures (art. 21(2)). Data needed to prove compliance with contractual or other obligations may be kept until the corresponding limitation period expires (art. 21(3)).

## Governance duties (officer, registration, records, impact assessments)

GDPR Art. 30, 35, 37-39 apply. Public entities must designate a DPO (art. 12(1)).

## Children and sensitive data

Children's data may be processed on the child's own consent for the direct offer of information society services once the child has completed 13 years of age (art. 16(1)). Health and genetic data: need-to-know access and the further rules of art. 29.

## Penalties and enforcement

Very serious administrative offences (for example processing without a lawful basis, breach of consent rules, breach of Art. 9) are fined EUR 5,000 to 20,000,000 or 4% of worldwide annual turnover for large enterprises, EUR 2,000 to 2,000,000 or 4% for SMEs and EUR 1,000 to 500,000 for natural persons (art. 37(1)-(2)). Serious offences (for example breach of GDPR Art. 8, 25, 28, 30, 32) are fined EUR 2,500 to 10,000,000 or 2%, EUR 1,000 to 1,000,000 or 2%, and EUR 500 to 250,000 respectively (art. 38(1)-(2)). The CNPD also weighs the offender's economic situation, turnover and the continued nature of the offence (art. 39(1)). Using data in a way incompatible with the purpose of collection is a crime punished with up to one year's imprisonment or a fine of up to 120 days, doubled for GDPR Art. 9 and 10 data (art. 46(1)-(2)); further crimes follow in art. 47-51.

## What MineDefender must build

National requirements (Portugal):

- Set the digital age of consent to 13 for users in Portugal and collect parental consent below it (art. 16(1)).
- Provide the portability export in an open format, covering the data the customer supplied (art. 18(1)-(2)).
- Define a retention schedule per data category, defaulting to 'necessary for the purpose', and keep proof-of-compliance data (consent records, contract evidence) until the relevant limitation period ends (art. 21(1), (3)).
- Let a customer designate who may exercise access, rectification and erasure rights after death, and accept heirs otherwise (art. 17(2)).
- Enforce purpose binding technically (purpose tags on data and on each sale or sharing consent), because use incompatible with the collection purpose is a crime (art. 46(1)).

Baseline requirements from the GDPR, which apply in Portugal unchanged (details in the [EU GDPR](eu_european-union.md) note):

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

- Only the original 2019 gazette text was saved; whether Lei 58/2019 has been amended since was not verified.
- From general knowledge (not from the saved text): the CNPD announced in 2019 (Deliberacao 2019/494) that it would disapply several provisions of this Lei as incompatible with the GDPR, reportedly including parts of art. 2, 20, 23, 28, 37-39 and 61-62. This affects how the fine bands and the secrecy exception are applied and needs legal review.
- The cookie rule is Lei 41/2004 (art. 5); not saved or read.
- Articles 23-27 (public sector, freedom of expression, access to documents) and 47-51 were not read in detail.
- GDPR article references in this note were not re-read here; they rely on the separate [EU GDPR](eu_european-union.md) note.
