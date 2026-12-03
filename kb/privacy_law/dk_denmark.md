---
type: PrivacyLaw
title: "Denmark: Databeskyttelsesloven (Data Protection Act)"
description: "Comprehensive: GDPR plus Act No. 502 of 23 May 2018 (consolidated as LBK nr 289 of 8 March 2024, in force 25 May 2018), enforced by Datatilsynet; fines are imposed through the courts; cookie rule in BEK nr 1148 of 9 December 2011."
jurisdiction: "Denmark"
code: dk
region: Europe
status: comprehensive
law_name: "Lov om supplerende bestemmelser til forordning om beskyttelse af fysiske personer i forbindelse med behandling af personoplysninger og om fri udveksling af saadanne oplysninger (databeskyttelsesloven), lov nr. 502 af 23. maj 2018, jf. lovbekendtgoerelse nr. 289 af 8. marts 2024"
in_force: "2018-05-25"
regulator: "Datatilsynet (Danish Data Protection Agency); courts for court-related processing"
gdpr_relation: eu-member
official_source: "https://www.retsinformation.dk/eli/lta/2024/289"
saved_text: [docs/privacy_law/dk/dk_databeskyttelsesloven-lbk-289-2024_da.xml, docs/privacy_law/dk/dk_data-protection-act_en.pdf, docs/privacy_law/dk/dk_cookiebekendtgorelsen-bek-1148-2011_da.xml]
read_depth: original-language-targeted
breach_notice_regulator: "72 hours (GDPR Art. 33; no national change)"
breach_notice_individuals: "without undue delay if high risk (GDPR Art. 34); may be set aside for overriding private or public interests (Act s. 22(1)-(2))"
access_request_deadline: "one month, extendable by two (GDPR Art. 12(3)); exceptions in Act s. 22"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "15 (Act s. 6(2)-(3), current consolidated text; the 2018 English translation still says 13)"
dpo_required: "conditional (GDPR Art. 37)"
registration_required: "conditional: Datatilsynet authorisation in specific cases under Act s. 26 (not read in detail)"
data_localization: "conditional: the Minister of Justice may order that personal data in specified IT systems kept for the public administration be stored only in Denmark (Act s. 3(9)); none for private-sector data"
cross_border_rule: "GDPR Chapter V (adequacy, safeguards, derogations)"
extraterritorial: yes
max_penalty: "fine (set by courts within GDPR Art. 83 ceilings) or imprisonment up to 6 months (Act s. 41(1)-(2)); companies criminally liable (s. 41(6))"
tags: [privacy-law, dk, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Denmark: Databeskyttelsesloven (Data Protection Act)

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note is a working summary for engineering purposes and is not legal advice.

## Status and authoritative source

- Status: comprehensive. The GDPR applies directly; the Act supplements it (Act s. 1).
- Act No. 502 of 23 May 2018, in force 25 May 2018. The current consolidation is lovbekendtgoerelse nr. 289 of 8 March 2024, which states that it includes the changes made by Acts No. 1783 and No. 1784 of 28 December 2023. The official database marks it "Valid" on 2026-11-18. Whether a later amending act exists that is not yet consolidated was not checked.
- Official source: Retsinformation (`retsinformation.dk`), the state legal database. The web page is a JavaScript application, so the official XML rendering at the same ELI address with `/xml` was saved: `dk_databeskyttelsesloven-lbk-289-2024_da.xml` (it carries the GDPR itself as an annex, which is why it is large).
- English: `dk_data-protection-act_en.pdf`, a translation made for the Ministry of Justice and published by Datatilsynet. It is the original 2018 text, states that only the Danish version is legally valid, and is out of date on at least the child consent age and section 13.
- Cookie rule: `dk_cookiebekendtgorelsen-bek-1148-2011_da.xml`, the Cookie Order (BEK nr 1148 of 9 December 2011), marked "Valid".
- No official English translation of the current consolidated text was found.

## Who and what the law covers

- Applies to processing carried out for a controller or processor established in Denmark, whether or not the processing takes place in the EU (Act s. 4(1)). For controllers outside the EU the GDPR's own Art. 3(2) applies.
- The Act and the GDPR apply to data about deceased persons for 10 years after death (Act s. 2(5)).
- The Act and the GDPR do not apply where that would conflict with freedom of expression and information (Act s. 3(1)).

## Lawful bases and consent

- GDPR Arts. 6-7 apply (Act s. 6(1), not quoted).
- Sensitive data may be processed where GDPR Art. 9(2)(a), (c), (d), (e) or (f) is met (Act s. 7(1)); employment-law obligations (s. 7(2)).
- Criminal-offence data: restricted for public authorities (Act s. 8(1)-(2)); the rules for private bodies are in the later subsections of s. 8 and in practice require explicit consent or a clearly overriding legitimate interest (from memory of s. 8(3); not re-read).
- National identification number (CPR number): private bodies may process it only in listed cases such as legal requirement or consent (Act s. 11(2), list not read in full).
- Direct marketing: before a company discloses data about a consumer to another company for direct marketing, or uses the data on another company's behalf for that purpose, it must check in the CPR register whether the consumer has opted out of marketing approaches (Act s. 13).
- Cookie Order: no natural or legal person may store information, or gain access to information already stored, in an end user's terminal equipment, or let a third party do so, unless the end user consents after receiving comprehensive information (BEK 1148/2011 s. 3(1)). Terminal equipment is any product enabling communication that is intended to be connected directly or indirectly to a public network termination point (s. 2(1) no. 1), which covers a home network box.

## Rights of the individual

- GDPR rights apply. The information duties (GDPR Art. 13(1)-(3), Art. 14(1)-(4)), the right of access (Art. 15) and breach communication (Art. 34) do not apply where the person's interest should yield to decisive private interests, including the person's own, or to decisive public interests such as state security, defence and public security (Act s. 22(1)-(2)).

## Security and breach notification

- GDPR Arts. 32-34 apply. Communication to individuals may be omitted under Act s. 22 as above.

## Cross-border transfers and data localization

- GDPR Chapter V applies. The only localisation power concerns specified IT systems kept for the public administration, which may be required to be stored wholly or partly only in Denmark (Act s. 3(9)); this matters only if MineDefender ever hosts public-sector systems.

## Retention and deletion

- No general national retention period in the Act. Data may be transferred to archives under archive legislation (Act s. 14).

## Governance duties (officer, registration, records, impact assessments)

- DPO: GDPR Art. 37 only.
- Datatilsynet may demand information and has access to premises without a court order (Act s. 29(1)-(2), referred to in s. 41(2) nos. 6-7).
- Certain processing needs prior authorisation from Datatilsynet (Act s. 26; breach of s. 26(1) and (5) is punishable under s. 41(2) no. 1). The cases were not read; they are understood to concern warning registers, credit information and similar (secondary knowledge).

## Children and sensitive data

- Consent for information society services offered directly to children is valid if the child is at least 15; below 15 parental consent or authorisation is needed (Act s. 6(2)-(3)). The age was raised from 13 by the December 2023 amendments (inferred from comparing the 2018 translation with the 2024 consolidation).

## Penalties and enforcement

- Denmark does not use administrative fines: infringements are punished by "fine or imprisonment up to 6 months" through the criminal justice system (Act s. 41(1)-(2)); GDPR Art. 83(2) criteria must be followed (s. 41(3)); legal persons are liable under the Criminal Code chapter 5 (s. 41(6)).
- Section 41(1) covers GDPR Arts. 5-7, 8, 9, 11, 12-22, 25-39, 42-49; section 41(2) covers the national rules including s. 13 and failure to comply with Datatilsynet orders.
- Datatilsynet may offer a fixed-penalty notice (boedeforelaeg) settling the case without trial where the offender admits guilt and accepts the fine (Act s. 42(1)). Otherwise Datatilsynet reports to the police and the courts decide.

## What MineDefender must build

- Everything in the [EU GDPR build list](eu_european-union.md#what-minedefender-must-build) applies.
- Age threshold 15 for Danish users, with parental consent below (Act s. 6(2)-(3)).
- Prior consent with full information before the box, app or web client stores or reads anything on end-user terminal equipment that is not strictly necessary; the Danish definition of terminal equipment is broad (BEK 1148/2011 s. 3(1), s. 2(1) no. 1).
- Before any disclosure of a Danish consumer's data to another company for direct marketing (a likely use by data buyers), a check of the CPR marketing opt-out register, or a contractual and technical bar on buyers using sold data for direct marketing (Act s. 13).
- Do not collect or store CPR numbers unless one of the s. 11(2) grounds is met; block the field by default (Act s. 11(2)).
- Keep rights-request and data records available for people who have died for 10 years, and accept requests concerning deceased persons' data in that period (Act s. 2(5)).
- Because infringements are criminal matters, keep evidence-grade compliance records (consent proofs, logs, DPIA) that can be produced in police or court proceedings (Act s. 41; GDPR Art. 5(2)).
- Danish-language notices for Danish consumers (GDPR Art. 12(1)).

## Open points and uncertainty

- Read from the Danish text; the English translation is the 2018 version and differs from current law.
- Act s. 8(3)-(5), s. 11(2), s. 12 (employment) and s. 26 were not read in detail.
- Whether any act after December 2023 has amended the Act was not searched; the database shows LBK 289/2024 as valid.
- The exemption list of the Cookie Order (s. 4) and its sanctions were not read.
