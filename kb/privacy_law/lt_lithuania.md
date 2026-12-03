---
type: PrivacyLaw
title: "Lithuania: Law on Legal Protection of Personal Data"
description: "Comprehensive: GDPR plus the Law on Legal Protection of Personal Data No I-1374 (recast 2018, in force 16 July 2018); regulator State Data Protection Inspectorate (VDAI); national text could not be downloaded."
jurisdiction: "Lithuania"
code: lt
region: Europe
status: comprehensive
law_name: "Asmens duomenu teisines apsaugos istatymas (Law on Legal Protection of Personal Data), No I-1374 of 11 June 1996, recast by Law No XIII-1426 of 30 June 2018"
in_force: "2018-07-16"
regulator: "Valstybine duomenu apsaugos inspekcija (State Data Protection Inspectorate) and, for media, the Office of the Inspector of Journalist Ethics"
gdpr_relation: eu-member
official_source: "https://e-seimas.lrs.lt/portal/legalAct/lt/TAD/TAIS.29193/asr"
saved_text: []
read_depth: not-read
breach_notice_regulator: "72 hours (GDPR Art. 33)"
breach_notice_individuals: "without undue delay where high risk (GDPR Art. 34)"
access_request_deadline: "one month, extendable by two months (GDPR Art. 12(3))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "unknown"
dpo_required: "conditional (GDPR Art. 37)"
registration_required: "no (GDPR has no general registration; national text not read)"
data_localization: "none: no general localisation duty in the GDPR or the national act"
cross_border_rule: "GDPR Chapter V: adequacy decision, appropriate safeguards (SCC/BCR) or Art. 49 derogations"
extraterritorial: yes
max_penalty: "EUR 20,000,000 or 4% of worldwide annual turnover (GDPR Art. 83(5)); national fines for public bodies: unknown (text not read)"
tags: [privacy-law, lt, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Lithuania: Law on Legal Protection of Personal Data

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note covers the national act that supplements the GDPR. It is a working summary for engineering planning, not legal advice. The national text could not be downloaded and was not read.

## Status and authoritative source

Status: comprehensive. The GDPR applies directly. The national act is the Law on Legal Protection of Personal Data, No I-1374, originally of 11 June 1996 and recast with effect from 16 July 2018 by Law No XIII-1426 of 30 June 2018 (dates per the title of a non-official English translation found by web search and general knowledge; not confirmed against the official text).

Authoritative source: the Register of Legal Acts of the Seimas, https://e-seimas.lrs.lt/portal/legalAct/lt/TAD/TAIS.29193/asr (current consolidated version). It was NOT saved: e-seimas.lrs.lt, e-tar.lt and vdai.lrv.lt all answered HTTP 403 with a Cloudflare browser challenge to curl and to WebFetch on 18 November 2026, and no institutional mirror carries the 2018 recast (WIPO Lex holds only the 2008 version). A web search result for the e-seimas editions page lists a consolidated version valid 2025-01-01 to 2026-06-29 and a newer one from 2026-06-30 made by amending Law No XV-904 of 12 May 2026, and an earlier amendment by Law No XIV-2626 of 14 May 2024; these were seen only as search snippets. Regulator: State Data Protection Inspectorate (VDAI), with the Inspector of Journalist Ethics supervising processing for journalistic, academic, artistic and literary purposes (secondary knowledge, not read in the text).

## Who and what the law covers

Not read from the national text. The GDPR's own scope applies (GDPR Art. 2, 3).

The GDPR itself reaches controllers and processors established in the Union and those outside it that offer goods or services to, or monitor, people in the Union (GDPR Art. 3); see the [EU GDPR](eu_european-union.md) note.

## Lawful bases and consent

GDPR Art. 6 and 7 apply. According to secondary sources (law-firm guides, used as finding aids only) the Law restricts processing of the personal identification code, including a ban on using it for direct marketing and on publishing it, and has rules for employment-context processing; the article numbers were not verified.

## Rights of the individual

GDPR Art. 12-22 apply. National restrictions were not read.

## Security and breach notification

GDPR Art. 32-34 apply (72 hours to the VDAI). No national addition was verified.

## Cross-border transfers and data localization

GDPR Chapter V applies. No national localisation rule is known; not verified in the text.

## Retention and deletion

GDPR Art. 5(1)(e) applies. National periods were not read.

## Governance duties (officer, registration, records, impact assessments)

GDPR Art. 30, 35, 37-39 apply. National additions were not read.

## Children and sensitive data

Secondary sources state that the Law sets the age of consent for information society services at 14 (reported as Article 6 of the Law). This was not verified in the official text, so the frontmatter records the age as unknown.

## Penalties and enforcement

GDPR Art. 83 fines apply, imposed by the VDAI. Secondary sources report reduced maximum fines for public authorities and bodies set as a percentage of the annual budget with fixed euro caps (reported as Article 33 of the Law); figures are not given here because the text was not read.

## What MineDefender must build

National requirements (Lithuania):

- Until the national text is read, apply the stricter default digital age of consent of 16 for users in Lithuania, or confirm 14 from the official text before lowering it (GDPR Art. 8(1)).
- Do not use the Lithuanian personal identification code as a customer identifier or for marketing until the national restriction is confirmed (Law I-1374, reported in secondary sources; unverified).

Baseline requirements from the GDPR, which apply in Lithuania unchanged (details in the [EU GDPR](eu_european-union.md) note):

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

- The national text was not downloaded or read; every national statement above is from search snippets or secondary sources and must be verified by a person opening https://e-seimas.lrs.lt/portal/legalAct/lt/TAD/TAIS.29193/asr in a browser.
- The content of the 2024 (XIV-2626) and 2026 (XV-904, effective 2026-06-30) amendments is unknown.
- The cookie and e-marketing rule is in the Law on Electronic Communications; not saved or read.
- An official English translation exists on e-seimas (last seen as amended to 2021 per search results) but could not be fetched.
- GDPR article references in this note were not re-read here; they rely on the separate [EU GDPR](eu_european-union.md) note.
