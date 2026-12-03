---
type: PrivacyLaw
title: "Bhutan: Information, Communications and Media Act 2018 (privacy and data protection chapters)"
description: "No stand-alone data protection law; sectoral privacy and data protection rules for ICT and media providers in the Information, Communications and Media Act of Bhutan 2018, in force since 2018; sector regulator is the Bhutan InfoComm and Media Authority."
jurisdiction: "Bhutan"
code: bt
region: Asia-Pacific
status: sectoral
law_name: "Information, Communications and Media Act of Bhutan 2018 (Chapter 17 on online and offline privacy, Chapter 21 on data protection)"
in_force: "2018-01-08 (s. 2; s. 7 adds a six-month transitional period)"
regulator: "Bhutan InfoComm and Media Authority (BICMA) for the sector; courts for compensation and offences"
gdpr_relation: none
official_source: "https://www.bicma.gov.bt/data/publications/act/BICM_Act_2018_English.pdf"
saved_text: [docs/privacy_law/bt/bt_icm-act-2018_dz-en.pdf]
read_depth: targeted
breach_notice_regulator: "none (no provision found in Chapters 17, 21, 22)"
breach_notice_individuals: "none (no provision found in Chapters 17, 21, 22)"
access_request_deadline: "not specified (the privacy policy must explain how users can review, amend or remove data; s. 338(3))"
erasure_right: limited
portability_right: no
consent_withdrawal: yes
child_consent_age: "not specified (express and verifiable parental consent for 'children'; s. 350)"
dpo_required: "no (no provision found)"
registration_required: "no (no data protection registration; ICT services need a licence, s. 392)"
data_localization: "none: no provision found"
cross_border_rule: "no specific rule; the provider stays responsible and must bind third-party recipients by contract (ss. 342, 343)"
extraterritorial: unclear
max_penalty: "misdemeanour plus court-determined compensation (ss. 387, 391)"
tags: [privacy-law, bt, asia-pacific, sectoral]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Bhutan: Information, Communications and Media Act 2018 (privacy and data protection chapters)

Back to the [privacy law index](README.md).

This note is a working summary for engineering, not legal advice.

## Status and authoritative source

- Bhutan has no general data protection statute that I could find. The closest law is the Information, Communications and Media Act of Bhutan 2018 ("ICM Act"), which repealed the 2006 Act (s. 6) and contains a chapter on protection of online or offline privacy (ss. 336 to 350) and a chapter on data protection (ss. 384 to 386), with related offences (ss. 387, 388, 391).
- The Act came into force on a date in January 2018 stated in s. 2 ("8th Day of the January"), with a six-month transitional clause in s. 7.
- Saved text: the bilingual Dzongkha and English edition published by the sector regulator, `docs/privacy_law/bt/bt_icm-act-2018_dz-en.pdf` (7.6 MB; the text rendering interleaves both languages).
- Status is `sectoral` because the Act applies to "ICT and Media Sectors" and "providers and users of the ICT and Media services and facilities" (s. 5), although ss. 384 to 386 are addressed to "a person".
- The Constitution of Bhutan protects privacy (Article 7; cited from general knowledge, not saved).
- Web search was unavailable for this jurisdiction (the session's search quota ran out), so I could not check for a newer data protection bill or act, nor for the reported National Digital Identity Act 2023; see the last section.

## Who and what the law covers

- "Personal Data" or "Personal information" is data relating to an identifiable person that is in, or likely to come into, the possession of an ICT service or facility provider (Definitions section, item (76)).
- "Sensitive Personal Data or Information" includes passwords and other listed items (Definitions section, item (89)).
- Duties in Chapter 17 fall on every "ICT and Media facility or service provider and vendor" (s. 336).
- The Act applies to offences committed outside Bhutan if a computer system or network located in Bhutan is involved (s. 4). Whether a foreign hosted service is a "provider" under s. 5 is not stated.

## Lawful bases and consent

- Express written permission of the subject is needed to collect, collate or process personal information, unless law permits or requires it (s. 384).
- Collection, use and disclosure must be limited to what a reasonable person would consider appropriate (s. 339).
- Data must be stored and used for the intended purpose only (s. 340).
- Disclosure to affiliates or third parties for purposes other than the transaction requires advance, specific and express authorisation through a clearly worded "opt-in" process (s. 341); disclosure to a third party otherwise requires legal authority or written authorisation (s. 385).

## Rights of the individual

- Information "may be removed or withdrawn upon the request of the users" (s. 340).
- The privacy policy must tell users their options on collection, use and disclosure and how to change them (s. 338(2)), and how to review, amend or remove their information (s. 338(3)).
- Users must be able to opt out of e-mail messages through a simple procedure (s. 347).
- No statutory deadlines, portability or automated-decision rights were found.

## Security and breach notification

- Providers must protect the privacy of personal information they receive (s. 336) and maintain effective controls for the integrity and confidentiality of payment and other personal information (s. 344), and make third parties with access comply (s. 346).
- Negligent failure to maintain reasonable security practices that causes wrongful loss or gain creates liability for compensation set by the Court (s. 387).
- No breach notification duty was found.

## Cross-border transfers and data localization

- No transfer or localisation rule was found. When personal information goes to any third party, the provider remains responsible (s. 342) and must ensure by contract or other means that the recipient complies with the privacy chapter (s. 343).

## Retention and deletion

- Personal information that has become obsolete must be deleted or destroyed, though it may be kept for statistical purposes if it cannot be linked to a person (s. 386 and its proviso).

## Governance duties (officer, registration, records, impact assessments)

- A privacy policy must be easily accessible from the website and any place where personal information is requested or collected (s. 337), with the content listed in s. 338: types and sources of information, purposes, uses, recipients, user options, review and amendment, and use of cookies or spyware and the consequence of refusing them (s. 338(1) to (4)).
- No officer, registration, record-keeping or impact assessment duty was found.

## Children and sensitive data

- Children's personal information may not be collected or disclosed without the express and verifiable consent of parents or guardians (s. 350). The age is not stated in the sections read.
- Communications aimed at children must be age-appropriate (s. 348).

## Penalties and enforcement

- Disclosure of personal data with intent to cause wrongful loss or gain is an offence (s. 388).
- Securing or disclosing data or information without consent or in contravention of the Act is a misdemeanour with compensation to the victim (s. 391).
- Compensation for negligent security (s. 387).

## What MineDefender must build

- Obtain express written (recorded electronic) permission before collecting or processing personal information (s. 384).
- Publish an easily reachable privacy policy with all s. 338 items, including a cookie explanation (ss. 337, 338).
- Limit collection to what is reasonably appropriate for the service and enforce purpose limitation in code (ss. 339, 340).
- Provide a removal or withdrawal function on user request (s. 340).
- Gate every disclosure or sale to a third party behind a separate, clearly worded opt-in recorded in advance (ss. 341, 385).
- Bind data buyers and processors by contract to the privacy chapter and keep responsibility for the data after transfer (ss. 342, 343).
- Maintain integrity and confidentiality controls and reasonable security practices, since negligence leads to compensation (ss. 344, 387).
- Delete personal information once obsolete, or irreversibly de-link it for statistics (s. 386).
- Obtain express and verifiable parental consent before collecting children's data (s. 350).
- Include a working unsubscribe mechanism and return address in every e-mail (s. 347).

## Open points and uncertainty

- Web search was not available when this jurisdiction was researched, so the absence of a newer general data protection law or bill in 2024 to 2026 is not verified. The status rests on the saved Act and prior knowledge.
- A National Digital Identity Act (2023) with data privacy provisions is recalled from memory and was not verified or saved.
- The year in s. 2 is cut across a page break in the text rendering; the commencement is given here as January 2018 with the s. 7 transition.
- The age of a "child" and the scope of "ICT and Media service provider" for a foreign hosted service were not established.
- Penalty levels for a "misdemeanour" are set by the Penal Code of Bhutan, which was not read.
