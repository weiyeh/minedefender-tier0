---
type: PrivacyLaw
title: "Kazakhstan: Law on Personal Data and Their Protection (No. 94-V)"
description: "Comprehensive law of 21 May 2013, substantially amended in 2026; regulated by the ministry responsible for digital development; the official text could not be saved, so this note rests on secondary sources."
jurisdiction: "Kazakhstan"
code: kz
region: Asia-Pacific
status: comprehensive
law_name: "Law of the Republic of Kazakhstan No. 94-V of 21 May 2013 'On Personal Data and Their Protection'"
in_force: "2013-11-25 (recalled, not verified against the text)"
regulator: "authorised body for personal data protection: the ministry responsible for digital development (named by DLA Piper as the Ministry of Digital Development, Innovations and Aerospace Industry)"
gdpr_relation: none
official_source: "https://adilet.zan.kz/rus/docs/Z1300000094"
saved_text: []
read_depth: not-read
breach_notice_regulator: "one business day from detection (per DLA Piper's guide; article not verified)"
breach_notice_individuals: "unknown"
access_request_deadline: "unknown"
erasure_right: unknown
portability_right: unknown
consent_withdrawal: yes
child_consent_age: "unknown"
dpo_required: "yes (legal entities must appoint a responsible person, per DLA Piper's guide; article not verified)"
registration_required: "conditional (2026 amendments: register of persons collecting or processing data; large controllers notify start and end of processing, per Baker McKenzie; articles not verified)"
data_localization: "strict: personal data must be stored in databases located in Kazakhstan (per DLA Piper's guide; recalled as Art. 12; not verified)"
cross_border_rule: "to states ensuring adequate protection; otherwise consent, treaty or listed exceptions (per DLA Piper's guide; recalled as Art. 16; not verified)"
extraterritorial: unclear
max_penalty: "unknown (Code of Administrative Offences and Criminal Code; not read)"
tags: [privacy-law, kz, asia-pacific, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Kazakhstan: Law on Personal Data and Their Protection (No. 94-V)

Back to the [privacy law index](README.md).

This note is a working summary for engineering, not legal advice. The law's text was NOT saved or read; every statement below names its secondary source and carries no verified article number.

## Status and authoritative source

- The governing law is Law No. 94-V of 21 May 2013 "On Personal Data and Their Protection" (confirmed by DLA Piper's guide, last modified 13 February 2026, and by Baker McKenzie, Morgan Lewis, EY and Roedl notes of July and August 2026 found by search).
- 2026 amendments, per Baker McKenzie: an amending law "On Amendments and Additions to Certain Legislative Acts of the Republic of Kazakhstan on Digitalization, Personal Data Protection, Road Traffic, and the Regulation of Advanced Technologies in Transport" was signed on 24 June 2026; most personal data provisions took effect on 25 August 2026; revised Rules for the Implementation of Personal Data Protection Measures took effect on 12 July 2026. Morgan Lewis reports a changed definition of personal data effective 11 July 2026, which EY links to a separate January 2026 law (No. 256-VIII). The number of the June 2026 law is given inconsistently by the sources (one says No. 326-VIII).
- Authoritative source: the Adilet legal information system of the Ministry of Justice, https://adilet.zan.kz/rus/docs/Z1300000094 (Russian) and https://adilet.zan.kz/eng/docs/Z1300000094 (English translation). The site was rebuilt as a JavaScript application (build stamp 17 November 2026) and returns only an empty shell to curl; I did not call its internal interfaces. Another official host, zan.gov.kz, presented a self-signed certificate. Nothing was saved.
- A person can open the Adilet address in a browser and use the print or download function there.

## Who and what the law covers

- Per DLA Piper's guide, the law covers "owners" and "operators" of personal data bases and third parties; related rules sit in the Law on Informatisation, the Law on Communication, the Labour Code and the Law on Online Platforms and Online Advertising.
- Per Baker McKenzie, since 25 August 2026 controllers are classed by number of unique data subjects: small (up to 10,000), medium (10,000 to 500,000) and large (500,000 or more), and processing restricted-access data raises the class by one level.
- Territorial reach over foreign providers was not established.

## Lawful bases and consent

- Per DLA Piper's guide, consent must be given in writing, through a state or non-state consent service, or by another method that confirms receipt, and must state the operator's name and identification number, the subject's name, the consent period, third-party and cross-border transfer details, public dissemination details and the list of data collected.
- Exceptions to consent exist for state functions and similar cases (recalled; not verified).

## Rights of the individual

- Recalled, not verified: the subject may know of and access her data, demand correction, blocking and destruction, withdraw consent, and seek compensation. Per Baker McKenzie, the 2026 rules require that data can be blocked on the subject's request.
- Deadlines were not established.

## Security and breach notification

- Per DLA Piper's guide, security incidents involving illegal access to personal data must be reported to the authorised body within one business day of detection.
- Per Baker McKenzie, a Personal Data Security Breach Register is being created, and the revised Rules require integrity controls, encrypted transmission and storage, user authentication, timely security updates, database event logs, and biometric authentication for databases holding more than 100,000 restricted-access records.

## Cross-border transfers and data localization

- Per DLA Piper's guide, personal data must be stored in databases located in Kazakhstan. This is the long-standing localisation rule (recalled as Art. 12 of the law).
- Per DLA Piper's guide, cross-border transfer is allowed to countries ensuring adequate protection; otherwise it needs consent, an international treaty, or a listed exception.
- An AmCham Kazakhstan issue brief of May 2026 on data localisation exists (found by search, not read), which suggests the rule was under debate in 2026.

## Retention and deletion

- Recalled, not verified: data is kept no longer than the purpose requires and is destroyed when the purpose is achieved or consent expires or is withdrawn.

## Governance duties (officer, registration, records, impact assessments)

- Per DLA Piper's guide, legal entities that own or operate a personal data base must appoint a person responsible for organising processing; and owners and operators must record consent validity, third-party transfer, cross-border transfer and public dissemination.
- Per Baker McKenzie, a register of entities collecting or processing personal data is being created and large controllers must notify the authority when they start and stop processing.

## Children and sensitive data

- Not established. Per Baker McKenzie, the 2026 amendments list "personal data identifiers" (full name, individual identification number, facial images, facial biometric templates).

## Penalties and enforcement

- Per DLA Piper's guide, administrative and criminal liability apply and the ministry can penalise violators, with prosecutors supervising. Per Roedl, the 2026 package increased administrative liability. Amounts were not established.

## What MineDefender must build

- Store personal data of users in Kazakhstan in a database physically located in Kazakhstan (localisation rule per DLA Piper's guide; article not verified).
- Capture consent in a form that confirms receipt, containing the operator identity, consent period, third-party transfer, cross-border transfer and data list (per DLA Piper's guide; article not verified).
- Record per user the consent validity period and whether data goes to third parties or abroad (per DLA Piper's guide; article not verified).
- Build an incident process that reports illegal access to the authorised body within one business day (per DLA Piper's guide; article not verified).
- Count unique data subjects to know the controller class (10,000 and 500,000 thresholds) and prepare the start-of-processing notification for the large class (per Baker McKenzie; article not verified).
- Implement encryption in transit and at rest, authentication, patching and database event logs to the standard of the revised Rules (per Baker McKenzie; rule numbers not verified).
- Provide a per-user blocking function (per Baker McKenzie; article not verified).
- Appoint a responsible person for personal data (per DLA Piper's guide; article not verified).
- Before any sale to a foreign buyer, check adequacy of the destination or collect consent to the cross-border transfer (per DLA Piper's guide; article not verified).

## Open points and uncertainty

- The law text was not saved or read: the official database requires JavaScript, and the session's web search quota ran out before a mirror could be located. All article numbers are therefore missing and every rule above is second-hand.
- The in-force date (25 November 2013) and article numbers 12 and 16 are from memory.
- The current name of the ministry acting as authorised body may have changed in 2025 or 2026.
- Whether the 2026 amendments altered localisation or transfers is not known.
- This note should be redone from the Adilet text before any reliance.
