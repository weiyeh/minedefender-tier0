---
type: PrivacyLaw
title: "Pakistan: no data protection act (Personal Data Protection Bill pending)"
description: "No general data protection law is enacted; the Personal Data Protection Bill 2023 remains a draft; sectoral rules sit in the Prevention of Electronic Crimes Act 2016; no data protection authority exists."
jurisdiction: "Pakistan"
code: pk
region: Asia-Pacific
status: pending
law_name: "Personal Data Protection Bill, 2023 (draft, not enacted); Prevention of Electronic Crimes Act, 2016 (sectoral)"
in_force: "n/a"
regulator: "none (the Bill would create a National Commission for Personal Data Protection)"
gdpr_relation: none
official_source: "https://moitt.gov.pk/SiteImage/Misc/files/Final%20Draft%20Personal%20Data%20Protection%20Bill%20May%202023.pdf"
saved_text: []
read_depth: not-read
breach_notice_regulator: "none in force"
breach_notice_individuals: "none in force"
access_request_deadline: "none in force"
erasure_right: no
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified"
dpo_required: "no (no law in force)"
registration_required: "no (no law in force)"
data_localization: "unknown: nothing in force under a general law; the draft Bill is reported to restrict export of critical personal data"
cross_border_rule: "unknown: no general rule in force"
extraterritorial: unclear
max_penalty: "unknown (no general law; criminal penalties under the Prevention of Electronic Crimes Act 2016 were not read)"
tags: [privacy-law, pk, asia-pacific, pending]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Pakistan: no data protection act (Personal Data Protection Bill pending)

Back to the [privacy law index](README.md).

This note is a working summary for engineering, not legal advice. No statute text could be saved for this jurisdiction, so nothing below is quoted from a primary text.

## Status and authoritative source

- The requester's table entry ("pending: bill at draft stage") is confirmed. Web search on 18 November 2026 found no enacted Personal Data Protection Act: commentary from March, May, August and September 2026 (Express Tribune, Dawn, Mondaq, DLA Piper's guide updated 17 March 2026) all describe the Personal Data Protection Bill as not enacted.
- The sources disagree on the Bill's exact stage: one says the 2023 Bill was approved by the Federal Cabinet but not passed; another says a version introduced in Parliament was returned to the Ministry of Information Technology and Telecommunication (MoITT); one refers to a National Assembly debate of 14 May 2026 mentioning a "Personal Data Protection Act 2026" without any Act number, assent date or gazette notice. I could not check National Assembly or Senate records.
- UNCTAD's home page, given in the requester's table, is not a source of law. The official home of the draft is MoITT (https://moitt.gov.pk). The draft PDF address recorded above could not be downloaded: moitt.gov.pk presents a TLS certificate chain that curl cannot verify, and I did not disable verification. The address is recalled from earlier use and was not confirmed today.
- Sectoral law in force: the Prevention of Electronic Crimes Act, 2016 (PECA), amended in 2025. Not saved: na.gov.pk, pta.gov.pk and pakistancode.gov.pk did not answer.
- Constitution: Article 14(1) protects the dignity of man and the privacy of home (cited from general knowledge, not saved).
- No data protection authority exists. According to DLA Piper's guide, PECA is enforced by the National Cyber Crime Investigation Agency and the Pakistan Telecommunication Authority (PTA).

## Who and what the law covers

- No general law applies. According to DLA Piper's guide, PECA criminalises unauthorised copying or transmission of data (s. 4) and unauthorised obtaining, sale, possession or use of another person's identity information (s. 16). These section numbers come from that secondary source, not from the Act's text.
- The draft Bill, as described by secondary sources, would cover controllers and processors in Pakistan and foreign entities processing data of persons in Pakistan.

## Lawful bases and consent

- Nothing in force. The draft Bill is consent-centred according to secondary sources.

## Rights of the individual

- Nothing in force under a general law.

## Security and breach notification

- Nothing in force under a general law. Sector regulators (State Bank of Pakistan, PTA) have their own rules, which were not read.

## Cross-border transfers and data localization

- Nothing in force under a general law. Earlier drafts of the Bill were criticised by industry for localisation of "critical personal data" (Arab News report on a tech-coalition letter); the final shape is unknown.

## Retention and deletion

- Nothing in force under a general law.

## Governance duties (officer, registration, records, impact assessments)

- Nothing in force under a general law.

## Children and sensitive data

- Nothing in force under a general law.

## Penalties and enforcement

- PECA carries criminal penalties for the data offences noted above; amounts were not read.

## What MineDefender must build

- Treat the customer's identity information as protected: never obtain, sell, transmit or use it without the person's authorisation (PECA s. 16, as described by DLA Piper's guide; not read in the Act).
- Never copy or transmit a person's data without authorisation (PECA s. 4, same secondary source).
- Keep consent records and a per-purpose consent model so the product can meet the Bill if it is enacted (design assumption, no citation in force).
- Keep storage location configurable per country in case the enacted Act imposes localisation of critical personal data (design assumption, no citation in force).
- Re-check this jurisdiction before launch; the Bill has been close to enactment several times.

## Open points and uncertainty

- No primary text was saved. moitt.gov.pk failed TLS verification; other official hosts did not respond; the session's web search quota ran out before official alternatives could be located.
- The Bill's stage in November 2026 is unverified against parliamentary records.
- PECA section numbers and the 2025 PECA amendment are taken from a law-firm guide.
- The content of the latest Bill draft (transfers, localisation, breach deadlines, penalties) was not read.
