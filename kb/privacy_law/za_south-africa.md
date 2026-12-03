---
type: PrivacyLaw
title: "South Africa: POPIA"
description: "Comprehensive law: Protection of Personal Information Act 4 of 2013, operative since 1 July 2020 (enforceable from 1 July 2021), regulations amended 17 April 2025, enforced by the Information Regulator."
jurisdiction: "South Africa"
code: za
region: Africa
status: comprehensive
law_name: "Protection of Personal Information Act 4 of 2013 (POPIA); Regulations relating to the Protection of Personal Information, 2018 (GN R1383) as amended by GN 6126 of 17 April 2025"
in_force: "2020-07-01"
regulator: "Information Regulator (South Africa)"
gdpr_relation: none
official_source: "https://www.justice.gov.za/legislation/acts/2013-004.pdf"
saved_text: [docs/privacy_law/za/za_popia-act-4-2013-consolidated_en.pdf, docs/privacy_law/za/za_popia-act-4-2013-gazette-37067_en.pdf, docs/privacy_law/za/za_popia-regulations-2018-gn-r1383_en.pdf, docs/privacy_law/za/za_popia-regulations-amended-2025_en.pdf, docs/privacy_law/za/za_popia-regulations-amendment-notice-gn6126-2025_en.pdf]
read_depth: targeted
breach_notice_regulator: "as soon as reasonably possible after discovery (s 22(1)-(2))"
breach_notice_individuals: "as soon as reasonably possible, in writing, unless identity cannot be established; delay only if a public body or the Regulator says notice would impede a criminal investigation (s 22(1)-(4))"
access_request_deadline: "within a reasonable time (s 23(1)(b)(i)); procedure follows PAIA ss 18 and 53 (s 25)"
erasure_right: yes
portability_right: no
consent_withdrawal: yes
child_consent_age: "18 (consent of a competent person required below 18; s 1, s 35(1)(a))"
dpo_required: "yes (Information Officer, ss 55-56)"
registration_required: "conditional (Information Officer must be registered with the Regulator, s 55(2); prior authorisation for listed processing, ss 57-58)"
data_localization: "none: no general residency rule; transfers abroad are conditional (s 72)"
cross_border_rule: "Recipient bound by adequate law, binding corporate rules or binding agreement, or consent, or contract necessity, or benefit of the data subject (s 72(1)); prior authorisation for special or children's information sent to a non-adequate country (s 57(1)(d))"
extraterritorial: yes
max_penalty: "administrative fine up to R10 million (s 109(2)(c)); criminal fine or imprisonment up to 10 years (s 107(a))"
tags: [privacy-law, za, africa, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# South Africa: POPIA

Back to the [privacy law index](README.md).

This note is a working summary for engineering, not legal advice.

## Status and authoritative source

- Status: comprehensive. The Protection of Personal Information Act 4 of 2013 was assented to on 19 November 2013 and published in Government Gazette 37067 on 26 November 2013 (heading of the saved consolidated text and of the gazette copy).
- Commencement: the consolidated text records "Date of commencement: 1 July 2020 (unless otherwise indicated)"; section 114(1) gives responsible parties one year from commencement to conform, so enforcement effectively began on 1 July 2021. Some subsections carry later dates, for example section 114(4) on 30 June 2021 (commencement note in the text).
- Regulations: the Regulations relating to the Protection of Personal Information, 2018 (GN R1383, Government Gazette 42110, 14 December 2018) were amended by the Information Regulator by Government Notice 6126 in Government Gazette 52523 of 17 April 2025, "for implementation with immediate effect" (notice, para 1). The notice refers to the Regulator's site for the amended text, which is the file saved here.
- Regulator: the Information Regulator, established by section 39.
- Authoritative source: the Department of Justice copy at https://www.justice.gov.za/legislation/acts/2013-004.pdf (consolidated) and the gazette copy on www.gov.za. Both are saved. The requester's hint (POPIA) is correct; the law-firm and vendor URLs in the table were replaced.

## Who and what the law covers

- Applies to processing of personal information entered in a record by automated means, or by non-automated means when part of a filing system (s 3(1)(a)).
- Territorial reach: a responsible party domiciled in South Africa, or one not domiciled there that "makes use of automated or non-automated means in the Republic", unless those means only forward information through the Republic (s 3(1)(b)). A LocalDefender box located in a South African home is very likely such a "means" (our reading).
- Data subjects include juristic persons, not only natural persons (definition of "data subject" and "person", s 1; s 72(1)(a)(i) refers to juristic persons).
- Roles: "responsible party" (controller) and "operator" (processor) (s 1; ss 20-21).
- Exclusions include purely personal or household activity and information de-identified so that it cannot be re-identified (s 6(1)(a)-(b)).
- POPIA overrides materially inconsistent legislation, but more extensive protections in other laws prevail (s 3(2)).

## Lawful bases and consent

- Processing is lawful only on one of: consent of the data subject (or a competent person for a child), necessity for a contract with the data subject, legal obligation, protecting a legitimate interest of the data subject, public-law duty, or the legitimate interests of the responsible party or a third party (s 11(1)).
- Consent is "any voluntary, specific and informed expression of will" (s 1). The responsible party bears the burden of proving consent (s 11(2)(a)).
- Consent can be withdrawn at any time, without affecting earlier processing (s 11(2)(b)).
- The data subject may object on reasonable grounds to processing based on the interest grounds, and may object at any time to direct marketing; the responsible party must then stop (s 11(3)-(4)). The 2025 amended regulation 2 requires the objection to be possible free of charge, by hand, fax, post, email, SMS or WhatsApp, on a form substantially similar to Form 1.
- Collection must be for a specific, explicitly defined lawful purpose (s 13), directly from the data subject subject to exceptions (s 12), with the notice in section 18 (identity, purpose, whether supply is mandatory, recipients, cross-border transfer, rights).
- Further processing must be compatible with the collection purpose (s 15).
- Direct marketing by electronic communication requires consent unless the person is an existing customer under the conditions in section 69(3); consent may be asked only once (s 69(2)). Under the 2025 amended regulation 6, an opt-out "shall not constitute consent as referred to in section 69(2)".

## Rights of the individual

- To be notified of collection and of a security compromise (s 5(a); ss 18, 22).
- Access: confirmation, free of charge, whether information is held, and the record or a description of it including third-party recipients, within a reasonable time, at a prescribed fee if any, in a reasonable manner and understandable form (s 23(1)). The manner of access follows sections 18 and 53 of the Promotion of Access to Information Act (s 25).
- Correction or deletion of inaccurate, irrelevant, excessive, out-of-date, incomplete, misleading or unlawfully obtained information, and destruction of records no longer authorised to be kept (s 24(1)); the responsible party must act "as soon as reasonably practicable" and notify the outcome (s 24(2)-(4)). The 2025 amended regulation 3 requires this to be free of charge using Form 2.
- Objection (s 11(3)), and not to be subject to a decision with legal or substantial effect based solely on automated processing intended to profile, with exceptions for contracts and codes that give the subject a chance to make representations (s 71).
- Complaint to the Regulator (s 74) and civil action for damages, in which intent or negligence need not be proved (s 99).
- There is no general data portability right; "transmit the personal data into another automated processing system" appears only as a ground for restricting processing (s 14(6)(d)).

## Security and breach notification

- The responsible party must secure integrity and confidentiality with "appropriate, reasonable technical and organisational measures", identify foreseeable risks, maintain and verify safeguards and update them (s 19).
- Operators process only with the responsible party's knowledge or authorisation, under a written contract requiring the section 19 measures, and must notify the responsible party immediately of a suspected compromise (ss 20-21).
- Breach: where there are reasonable grounds to believe personal information "has been accessed or acquired by any unauthorised person", notify the Regulator and the data subject "as soon as reasonably possible after the discovery of the compromise" (s 22(1)-(2)). No fixed number of hours is set.
- Notice to data subjects must be in writing by mail, email, prominent website notice, news media or as directed, with the consequences, measures taken, recommended steps and, if known, the identity of the intruder (s 22(4)-(5)).

## Cross-border transfers and data localization

- No localization requirement was found in the Act.
- A responsible party in the Republic may transfer personal information to a third party abroad only if the recipient is bound by a law, binding corporate rules or a binding agreement giving substantially similar protection including onward-transfer limits; or the data subject consents; or the transfer is necessary for a contract with or in the interest of the data subject; or it benefits the data subject and consent is impracticable (s 72(1)).
- Prior authorisation from the Regulator is needed to transfer special personal information or children's information to a country without adequate protection (s 57(1)(d)).

## Retention and deletion

- Records must not be kept longer than necessary for the purpose, unless required by law, needed for lawful functions, required by contract, or the data subject consents (s 14(1)).
- Records must be destroyed, deleted or de-identified "as soon as reasonably practicable" after authorisation to retain ends, in a way that prevents reconstruction (s 14(4)-(5)).
- Processing must be restricted, not deleted, in the cases in section 14(6) (accuracy contested, kept for proof, subject opposes deletion, portability request).

## Governance duties (officer, registration, records, impact assessments)

- Every body has an Information Officer whose duties include encouraging compliance and working with the Regulator; officers take up duties only after registration with the Regulator (s 55(1)-(2)); deputies may be designated (s 56).
- Regulation 4 (as amended in 2025) lists the officer's duties, including a compliance framework that is "continually improved" and a personal information impact assessment (regulation 4(1), 2018 text as amended).
- Documentation of all processing operations must be maintained as referred to in PAIA sections 14 or 51 (s 17).
- Prior authorisation before processing unique identifiers for a new purpose with the aim of linking them with other parties' information, criminal-behaviour information for third parties, credit reporting, or the transfers in section 57(1)(d) (ss 57-58).
- No general registration of controllers.

## Children and sensitive data

- "Child" is a natural person under 18 not legally competent to act without assistance (s 1). Processing children's information is prohibited (s 34) unless a competent person consents or another section 35(1) ground applies.
- Special personal information (religion, race, trade union membership, political persuasion, health, sex life, biometrics, criminal behaviour) is prohibited (s 26) unless consent or another section 27 ground applies.

## Penalties and enforcement

- Enforcement notices by the Regulator (s 95); failure to comply is an offence (s 103).
- Criminal: for the offences listed in section 107(a), a fine or imprisonment up to 10 years or both; for others, a fine or up to 12 months (s 107).
- Administrative fine by infringement notice: up to R10 million (s 109(2)(c)). The 2025 regulations add a rule on paying administrative fines in instalments (new regulation on administrative fines, item 8 of the amending instrument).
- Civil damages (s 99).

## What MineDefender must build

- Record a voluntary, specific, informed consent event per purpose with timestamp and wording shown, because the burden of proof is on us (s 1 "consent", s 11(2)(a)).
- Provide one-step consent withdrawal that stops future processing (s 11(2)(b)).
- Provide a free objection channel (email, SMS or WhatsApp acceptable) mirroring Form 1, and stop processing on objection (s 11(3)-(4); amended regulation 2).
- Show a collection notice covering identity and address, purpose, mandatory or voluntary, consequences, recipients, cross-border transfer and rights before collection (s 18(1)).
- Tag every stored data set with its collection purpose and block incompatible further use (ss 13, 15).
- Offer access: free confirmation plus an export in an understandable form listing all third-party recipients, answered within a reasonable time (s 23(1)).
- Offer correction and deletion requests mirroring Form 2, free of charge, and report the action taken back to the customer (s 24; amended regulation 3).
- Implement retention schedules with deletion or irreversible de-identification when the purpose ends, and a "restricted" state for contested records (s 14(1), (4)-(6)).
- Detect unauthorised access and run a notification workflow to the Information Regulator and affected customers as soon as reasonably possible, with the content in section 22(5) (s 22).
- Keep risk assessment, safeguard verification and update evidence for security measures (s 19(2)).
- Put written operator contracts in place with every sub-processor requiring section 19 safeguards and immediate breach reporting (ss 20-21).
- Before any data leaves South Africa (including to Tier 0 hosting abroad), ensure a binding agreement with substantially similar protection or obtain the customer's consent to the transfer (s 72(1)).
- Treat a customer-initiated data sale as processing that needs the customer's consent for that specific purpose and recipient, and seek prior authorisation if unique identifiers would be linked with another party's information for a new purpose (s 11(1)(a), s 57(1)(a)).
- Use opt-in, never opt-out, for electronic direct marketing, ask only once, and include an unsubscribe address in every message (s 69(1)-(4); amended regulation 6).
- Do not make solely automated profiling decisions with legal or substantial effect without a representation mechanism (s 71).
- Block accounts for under-18s unless a competent person's consent is captured (ss 34-35).
- Designate and register an Information Officer and keep processing documentation (s 55(2), s 17).
- Remember that business customers (juristic persons) are data subjects too (s 1).

## Open points and uncertainty

- The 30-day response period usually quoted for access requests comes from PAIA, which was not saved or read here; POPIA itself says only "within a reasonable time" (s 23(1)(b)(i)).
- The 2025 instrument is headed "Regulations ... 2021" internally while amending the 2018 regulations; no official consolidated regulations text was found, so the 2018 and 2025 files must be read together.
- Secondary sources report that the Regulator requires breach reports through its eServices portal since 2025; not verified against a primary text.
- Whether a foreign company with no South African establishment but a device in a customer's home "makes use of means in the Republic" is our reading of section 3(1)(b), not a settled point.
- The commencement date of the 2018 regulations (reported as 1 July 2021, with some regulations earlier) was not checked in a gazette.
