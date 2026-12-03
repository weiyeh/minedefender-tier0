---
type: PrivacyLaw
title: "Hong Kong: Personal Data (Privacy) Ordinance (Cap. 486)"
description: "Comprehensive: Personal Data (Privacy) Ordinance (Cap. 486), in operation since 1996-12-20, last amended 2021 (doxxing) with the current consolidated version dated 2022-10-01; regulator is the Privacy Commissioner for Personal Data."
jurisdiction: "Hong Kong SAR"
code: hk
region: Asia-Pacific
status: comprehensive
law_name: "Personal Data (Privacy) Ordinance (Cap. 486), Ordinance No. 81 of 1995"
in_force: "1996-12-20"
regulator: "Office of the Privacy Commissioner for Personal Data (PCPD)"
gdpr_relation: none
official_source: "https://www.elegislation.gov.hk/hk/cap486"
saved_text: [docs/privacy_law/hk/hk_pdpo-cap486_en.xml, docs/privacy_law/hk/hk_pdpo-cap486_zh.xml]
read_depth: targeted
breach_notice_regulator: "none (no statutory duty; voluntary notification to the PCPD)"
breach_notice_individuals: "none (no statutory duty)"
access_request_deadline: "40 days (s. 19(1))"
erasure_right: limited
portability_right: no
consent_withdrawal: yes
child_consent_age: "not specified"
dpo_required: "no (none in the Ordinance)"
registration_required: "conditional (s. 14: data user returns only for classes the Commissioner specifies by Gazette notice)"
data_localization: "none: s. 33 on transfers outside Hong Kong is not yet in operation"
cross_border_rule: "s. 33 (white list, written consent, due diligence) is enacted but not in operation; transfers are governed by the general principles (Schedule 1 DPP 1, 3, 4)"
extraterritorial: unclear
max_penalty: "HKD 1,000,000 and 5 years' imprisonment (s. 35K(4)(a), s. 64(3)); enforcement-notice breach: level 5 fine and 2 years (s. 50A(1))"
tags: [privacy-law, hk, asia-pacific, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Hong Kong: Personal Data (Privacy) Ordinance (Cap. 486)

Back to the [privacy law index](README.md).

This note is a working summary for engineering, not legal advice.

## Status and authoritative source

- Status: comprehensive. The Personal Data (Privacy) Ordinance (PDPO, Cap. 486) is the general law. The saved text states the commencement note "[1 August 1996]" beside the long title for the first provisions; the core provisions came into operation on 1996-12-20 according to the PCPD (secondary statement, not in the saved text).
- Main amendments: Ordinance 18 of 2012 (direct marketing, processors, enforcement) and Ordinance 32 of 2021 (doxxing offences and Commissioner's criminal investigation powers), both visible in the amendment notes of the saved text. The current consolidated version is dated 2022-10-01 (metadata of the saved XML).
- No amending Ordinance after 2021 was found. Proposals for mandatory breach notification, a retention-policy duty, administrative fines and direct regulation of processors have been discussed since 2020; news reports in 2026 say the Commissioner plans to consult legislators, and no bill was found (secondary sources only: SCMP, The Standard).
- Authoritative source: Hong Kong e-Legislation (`elegislation.gov.hk`, Department of Justice). The site requires JavaScript, so the text was taken from the Department of Justice's official XML release of current legislation on `data.gov.hk` (file `cap_486_20221001000000_en_c.xml` and its Traditional Chinese counterpart). English and Chinese are both authentic.
- Regulator: the Privacy Commissioner for Personal Data, established by s. 5.
- The Protection of Critical Infrastructures (Computer Systems) Ordinance, reported in force 2026-01-01, is a separate cybersecurity law for designated operators and was not saved.

## Who and what the law covers

- "Personal data" means data relating directly or indirectly to a living individual, from which it is practicable to ascertain the individual's identity directly or indirectly, and in a form in which access or processing is practicable (s. 2(1)).
- A "data user" is a person who, alone or jointly, controls the collection, holding, processing or use of the data (s. 2(1)). This is the controller role.
- A "data processor" processes on behalf of another and not for its own purposes; processors are not directly regulated, and the data user must bind them by contractual or other means (Schedule 1 DPP 2(3) and DPP 4(2)).
- The Ordinance has no express extraterritorial clause; it bites on data users who control data in or from Hong Kong (see the wording of s. 33(1), not in operation). Reach over a foreign company with no Hong Kong presence is uncertain.
- Exemptions are in Part 8, including personal data held for domestic or recreational purposes (s. 52).

## Lawful bases and consent

- There is no list of lawful bases. Collection must be for a lawful purpose directly related to a function of the data user, necessary and not excessive, and by lawful and fair means (Schedule 1 DPP 1(1)-(2)).
- On or before collection the data subject must be told whether supply is obligatory, the purpose of use and the classes of transferees; on or before first use, the rights of access and correction and the contact person (DPP 1(3)).
- Use for a new purpose needs "prescribed consent" (DPP 3(1)), which is express, voluntary and may be withdrawn by written notice (s. 2(3)).
- Direct marketing: the data user must notify and obtain consent before using personal data in direct marketing (s. 35C, s. 35E), and must stop on request at any time (s. 35G).
- Providing personal data to another person for that person's direct marketing requires written notice, including whether the data is provided for gain, the kinds of data, the classes of recipients and marketing subjects, and the data subject's written consent (s. 35J, s. 35K(1)).

## Rights of the individual

- Access: confirmation and a copy within 40 days of the request (s. 18, s. 19(1)); in an intelligible form (DPP 6).
- Correction: within 40 days where the data user is satisfied the data is inaccurate (s. 22, s. 23(1)).
- Fees for access must not be excessive and are allowed only as s. 28 permits (s. 28(1)-(3)).
- No right to erasure on demand. The data user has a duty to erase data no longer required for its purpose (s. 26(1); DPP 2(2)).
- No right to data portability and no automated-decision right were found in the text.
- Opt-out of direct marketing use and of provision to others at any time, free of charge (s. 35G, s. 35L).
- Compensation for damage, including injury to feelings, caused by a contravention (s. 66).

## Security and breach notification

- All practicable steps must be taken to protect personal data against unauthorised or accidental access, processing, erasure, loss or use, having regard to the kind of data, storage location, equipment security, staff integrity and secure transmission (DPP 4(1)).
- Where a processor is used, in or outside Hong Kong, the data user must use contractual or other means to prevent those events (DPP 4(2)).
- No breach notification duty exists in the Ordinance; the PCPD publishes voluntary guidance (guidance not saved).

## Cross-border transfers and data localization

- Section 33 would prohibit transfers outside Hong Kong except to specified places, with written consent, or with due diligence, but it is marked "Not yet in operation" in the saved text (s. 33 heading).
- Until then, transfers are subject to the ordinary principles: the transferee classes must be disclosed (DPP 1(3)(b)(i)(B)), a new purpose needs prescribed consent (DPP 3), and overseas processors must be bound by contract (DPP 2(3), DPP 4(2)).
- No data localization requirement.

## Retention and deletion

- Personal data must not be kept longer than necessary for the purpose for which it is or is to be used (DPP 2(2)).
- All practicable steps must be taken to erase data no longer required, unless erasure is prohibited by law or retention is in the public interest (s. 26(1)).
- Processors must be bound not to keep data longer than necessary (DPP 2(3)).

## Governance duties (officer, registration, records, impact assessments)

- No data protection officer duty and no impact assessment duty in the Ordinance.
- Registration: the Commissioner may specify classes of data users who must file data user returns (s. 14); as far as could be established no class has been specified, so there is no registration in practice (the absence of a notice is taken from secondary commentary).
- Policies and practices must be publicly ascertainable: kinds of data held and main purposes (DPP 5).
- A log book of refused access and correction requests must be kept (s. 27).

## Children and sensitive data

- No age of consent and no special category of sensitive data in the Ordinance.
- A "relevant person" (for a minor, a person with parental responsibility) may give prescribed consent for a new purpose where the minor cannot understand it and it is clearly in the minor's interest (DPP 3(2)).

## Penalties and enforcement

- The Commissioner investigates and may serve an enforcement notice (s. 38, s. 50). Breaching a principle is not itself an offence; breaching an enforcement notice is: level 5 fine and 2 years' imprisonment on first conviction, with daily penalties (s. 50A(1)).
- Providing personal data for direct marketing without the required consent: HKD 1,000,000 and 5 years if for gain; HKD 500,000 and 3 years otherwise (s. 35K(4)).
- Disclosing personal data obtained from a data user without the data user's consent, with intent to gain or cause loss: HKD 1,000,000 and 5 years (s. 64(1), (3)). Doxxing offences are in s. 64(3A)-(3D).
- Other contraventions without reasonable excuse: level 3 fine (s. 64A(1)).
- Civil compensation (s. 66).

## What MineDefender must build

- Show a collection notice at or before sign-up stating whether each item is obligatory, the purposes, and the classes of persons to whom data may be transferred, including data buyers (Schedule 1 DPP 1(3)).
- Tell the customer, before first use, of the access and correction rights and give the name or job title and address of the person handling requests (DPP 1(3)(b)(ii)).
- Collect only connection metadata that is necessary and not excessive for the stated purpose (DPP 1(1)).
- Record express, voluntary consent before using data for any purpose not notified at collection, and honour written withdrawal (DPP 3(1); s. 2(3)).
- For any sale or sharing of customer data to a buyer who will use it for direct marketing, give written notice that the data is provided for gain, the kinds of data, classes of recipients and marketing subjects, provide a free response channel, and store the customer's written consent (s. 35J, s. 35K).
- Provide a control to stop provision to buyers at any time and a process to notify buyers to cease use (s. 35L).
- Answer access requests with a copy in intelligible form within 40 days, and correction requests within 40 days (s. 19(1), s. 23(1); DPP 6).
- Keep a log of refused access and correction requests with reasons (s. 27).
- Enforce retention limits and erase data no longer required for its purpose (s. 26(1); DPP 2(2)).
- Apply security controls proportionate to the data, including secure transmission and access control (DPP 4(1)).
- Put contractual retention and security terms in every processor and hosting agreement, in or outside Hong Kong (DPP 2(3), DPP 4(2)).
- Publish a privacy policy describing the kinds of data held and main purposes (DPP 5).

## Open points and uncertainty

- The 1996-12-20 commencement date comes from PCPD statements, not from the saved text, which shows only "[1 August 1996]" and a commencement by notice (s. 1(2)).
- Whether an amendment bill has been introduced in the Legislative Council after August 2026 was not confirmed from LegCo records; only news and commentary were found.
- Section 33 remains not in operation; if commenced, a transfer mechanism would be needed.
- Whether the direct-marketing "provision for gain" rules (Part 6A) apply when the customer, rather than the company, initiates the sale, and when buyers use data for analytics rather than direct marketing, is a legal question not answered by the text.
- The absence of any s. 14 Gazette notice was not checked in the Gazette itself.
- The 40-day period is counted from receipt; whether calendar or working days is not stated in s. 19 and should be read as calendar days pending advice.
