---
type: PrivacyLaw
title: "Estonia: Isikuandmete kaitse seadus (Personal Data Protection Act)"
description: "Comprehensive: GDPR plus the Personal Data Protection Act passed 12 December 2018 (in force 15 January 2019, current version in force from 1 October 2026), enforced by the Data Protection Inspectorate (Andmekaitse Inspektsioon)."
jurisdiction: "Estonia"
code: ee
region: Europe
status: comprehensive
law_name: "Isikuandmete kaitse seadus (Personal Data Protection Act), RT I, 04.01.2019, 11; consolidated text RT I, 30.06.2026, 52"
in_force: "2019-01-15"
regulator: "Andmekaitse Inspektsioon (Estonian Data Protection Inspectorate)"
gdpr_relation: eu-member
official_source: "https://www.riigiteataja.ee/akt/130062026052"
saved_text: [docs/privacy_law/ee/ee_isikuandmete-kaitse-seadus_et.pdf, docs/privacy_law/ee/ee_personal-data-protection-act_en.pdf]
read_depth: targeted
breach_notice_regulator: "72 hours (GDPR Art. 33; no national change for private controllers)"
breach_notice_individuals: "without undue delay if high risk (GDPR Art. 34)"
access_request_deadline: "one month, extendable by two (GDPR Art. 12(3))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "13 (Act s. 8(1))"
dpo_required: "conditional (GDPR Art. 37)"
registration_required: "no"
data_localization: "none: GDPR Chapter V only"
cross_border_rule: "GDPR Chapter V (adequacy, safeguards, derogations)"
extraterritorial: yes
max_penalty: "misdemeanour fine up to EUR 20 000 000, or for a legal person up to 4 % of total global annual turnover (Act ss. 65-70); non-compliance levy up to the same ceiling (s. 60)"
tags: [privacy-law, ee, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Estonia: Isikuandmete kaitse seadus (Personal Data Protection Act)

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note is a working summary for engineering purposes and is not legal advice.

## Status and authoritative source

- Status: comprehensive. The GDPR applies directly; the Act supplements it and (Chapter 4) transposes Directive (EU) 2016/680 for law enforcement.
- Passed 12 December 2018, published RT I, 04.01.2019, 11, in force 15 January 2019. Amended by acts in force 1 November 2023, 1 January 2025 (two acts), 1 October 2025, 16 March 2026 and 1 October 2026 (amendment table at the head of the saved translation).
- Official source: Riigi Teataja (State Gazette). The web pages are a JavaScript application; the files were taken from the gazette's own public interface (`/public-api/api/v1/akt/<id>/pdf`). Saved: Estonian consolidated text in force from 1 October 2026 (`ee_isikuandmete-kaitse-seadus_et.pdf`, publication mark RT I, 30.06.2026, 52) and the Riigi Teataja English translation of the same version, published 26 October 2026 (`ee_personal-data-protection-act_en.pdf`). Riigi Teataja translations are unofficial and only the Estonian text has legal force.
- Cookie rule: the Estonian transposition of ePrivacy Art. 5(3) sits in the Electronic Communications Act (Elektroonilise side seadus); it was not saved or read.

## Who and what the law covers

- The Act and the GDPR also apply to offence and court proceedings with procedural-law specifics and to constitutional institutions outside their constitutional duties (Act s. 2).
- The Data Protection Inspectorate also has jurisdiction in collective representative actions (Act s. 2^1, heading only read).
- Territorial reach follows GDPR Art. 3.

## Lawful bases and consent

- GDPR Arts. 6-7 apply. National special cases: journalism (s. 4), academic, artistic and literary expression (s. 5), research and official statistics (s. 6), public-interest archiving (s. 7).
- Deceased persons: consent stays valid during life and for 10 years after death (20 years if the person died a minor) unless the person decided otherwise; after death processing needs the consent of a successor, unless those periods have passed or another legal basis applies; any one of several successors may consent (Act s. 9(1)-(3)).
- Data about breached obligations (debts): transmission to third parties for creditworthiness assessment is allowed only if accuracy and legal basis were verified and the transmission is registered; not allowed for special categories, within 30 days of the breach of contract, or more than five years after the end of the breach (Act s. 10(1)-(2)).
- Public places: for audio or visual recordings made in public places for later disclosure, consent is replaced by a duty to notify (Act s. 11).

## Rights of the individual

- GDPR rights apply; no general national restriction for private controllers was found in Chapter 2.
- The Inspectorate must settle a complaint within 30 days, extendable by up to 60 days (Act s. 61(1)-(2)).

## Security and breach notification

- GDPR Arts. 32-34 apply. Sections 43-45 of the Act (security, breach notification) sit in Chapter 4 and bind law-enforcement authorities, not private companies (chapter structure; s. 12 scope not quoted).

## Cross-border transfers and data localization

- No national rule for private controllers; GDPR Chapter V applies. Sections 46-50 are in the law-enforcement chapter.

## Retention and deletion

- No general national retention period for private controllers. Consent validity after death is limited as in s. 9.

## Governance duties (officer, registration, records, impact assessments)

- DPO: GDPR Art. 37 only. No registration; the former register of processors was closed under the transitional provision (Act s. 74, heading only read).

## Children and sensitive data

- A child's consent for information society services is permitted only if the child is "at least 13 years old"; below that the legal representative consents (Act s. 8(1)-(2)).

## Penalties and enforcement

- Estonia enforces through misdemeanour fines set out in the Act, now aligned with GDPR ceilings: violation of controller and processor obligations up to EUR 10 000 000, or for a legal person up to 2 % of total global annual turnover (Act s. 62); violation of processing principles, data subjects' rights, transfer rules, or Inspectorate orders up to EUR 20 000 000, or for a legal person up to 4 % (Act ss. 65, 66, 67, 69).
- Non-compliance levy (coercive payment) for ignoring a precept: up to EUR 20 000 000 or 4 % of global turnover, whichever is higher (Act s. 60).
- An employee who illegally collects, views, uses or gives access to personal data reachable through work duties is punishable by a fine of up to 200 fine units (Act s. 71); other violations up to 200 fine units (s. 72).
- Online political advertising targeting breaches under Regulation (EU) 2024/900 Arts. 18-19: up to EUR 20 000 000 or 4 % (Act s. 71^1, in force 16 March 2026).

## What MineDefender must build

- Everything in the [EU GDPR build list](eu_european-union.md#what-minedefender-must-build) applies.
- Age threshold 13 for Estonian users, with consent of the legal representative below (Act s. 8).
- An account state for deceased customers: keep consent records for 10 years after death (20 for minors), stop consent-based processing after that, and accept a successor's consent or withdrawal with proof of succession (Act s. 9).
- Sold or shared data must never be used to pass on payment-default information unless the verification, timing (30 days to five years) and registration conditions are met; simplest is to exclude such data from sale (Act s. 10).
- Per-user access logging that can attribute any viewing or querying of customer data to an individual staff member, since snooping is an individually punishable misdemeanour (Act s. 71).
- A response path for Inspectorate precepts with tracked deadlines, because the coercive levy can reach the GDPR maximum (Act s. 60).
- Estonian-language notices for consumers (GDPR Art. 12(1)).
- Cookie and device-storage consent as in the EU note (Directive 2002/58/EC Art. 5(3); Estonian transposition not read).

## Open points and uncertainty

- The 2026 amendments (in force 16 March and 1 October 2026) were not analysed beyond what shows in the sections read; the amendment in force 1 October 2026 is listed in the table but its content was not identified.
- Sections 62-70 were read through their penalty lines only; the exact wording of each offence was not read.
- The value of a "fine unit" (understood to be EUR 4, later raised) is not in this Act.
- The Electronic Communications Act was not saved.
