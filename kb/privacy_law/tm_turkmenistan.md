---
type: PrivacyLaw
title: "Turkmenistan: Law on Information about Private Life and its Protection (No. 519-V)"
description: "Comprehensive law enacted 20 March 2017 and in force since 1 July 2017; no dedicated regulator (General Prosecutor's Office and courts); the official text could not be saved."
jurisdiction: "Turkmenistan"
code: tm
region: Asia-Pacific
status: comprehensive
law_name: "Law of Turkmenistan No. 519-V of 20 March 2017 'On Information about Private Life and its Protection'"
in_force: "2017-07-01 (per DLA Piper's guide)"
regulator: "none dedicated (General Prosecutor's Office; courts), per DLA Piper's guide"
gdpr_relation: none
official_source: "https://minjust.gov.tm/hukuk/merkezi"
saved_text: []
read_depth: not-read
breach_notice_regulator: "none (per DLA Piper's guide)"
breach_notice_individuals: "none (per DLA Piper's guide; data must be blocked within one working day when a breach risk arises)"
access_request_deadline: "unknown"
erasure_right: unknown
portability_right: unknown
consent_withdrawal: yes
child_consent_age: "unknown"
dpo_required: "no (per DLA Piper's guide)"
registration_required: "no (per DLA Piper's guide)"
data_localization: "conditional: personal data transferred abroad must also be stored in Turkmenistan (per DLA Piper's guide; article not verified)"
cross_border_rule: "consent of the data subject; no transfer abroad to a third party under a processing contract (per DLA Piper's guide; article not verified)"
extraterritorial: unclear
max_penalty: "unknown"
tags: [privacy-law, tm, asia-pacific, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Turkmenistan: Law on Information about Private Life and its Protection (No. 519-V)

Back to the [privacy law index](README.md).

This note is a working summary for engineering, not legal advice. The law's text was NOT saved or read; statements below name their secondary source.

## Status and authoritative source

- Per DLA Piper's guide (last modified 23 December 2022, with its own warning that it may be out of date), the only law on personal data is Law No. 519-V "On Information about Private Life and its Protection", enacted 20 March 2017, in force 1 July 2017.
- Authoritative source: the Ministry of Justice legal information centre (https://minjust.gov.tm/hukuk/merkezi). The page I reached there was a service index, not the law; the session's web search quota ran out before the law's address or a mirror could be found. Nothing was saved.
- Amendments from 2023 to 2026 could not be checked.

## Who and what the law covers

- Per DLA Piper's guide, Article 1 defines "personal data" and "biometric data"; the law applies to "operators" collecting and processing personal data.

## Lawful bases and consent

- Per DLA Piper's guide, consent may be written, electronic or given by another secured means, and must state the subject's identity details, the operator's name and address, the purpose, the list of data, the processing actions, the term of consent and the withdrawal procedure.
- Consent is not required for investigatory activity, statistics, or protection of life, health or constitutional rights (same source).

## Rights of the individual

- Withdrawal of consent exists, since the consent form must describe the withdrawal procedure (per DLA Piper's guide). Other rights and deadlines were not established.

## Security and breach notification

- Per DLA Piper's guide, Article 23 requires legal, organisational and technical measures, including preventing and promptly detecting unauthorised access.
- No notification duty; the operator must block personal data within one working day where there is a risk that a breach occurred (same source).

## Cross-border transfers and data localization

- Per DLA Piper's guide: cross-border transfer needs the subject's consent; data transferred abroad must also be stored in Turkmenistan; operators may not transfer personal data abroad to a third party under a processing contract; data used for statistics or science must be de-personalised.

## Retention and deletion

- Not established.

## Governance duties (officer, registration, records, impact assessments)

- Per DLA Piper's guide, no registration of databases and no data protection officer is required.

## Children and sensitive data

- Per DLA Piper's guide, collecting certain categories (nationality, religious and political views, medical conditions) is prohibited unless an exception applies.

## Penalties and enforcement

- Per DLA Piper's guide, enforcement is by the General Prosecutor's Office and by private action in court. Amounts were not established.

## What MineDefender must build

- Use a consent record containing the subject's identity details, operator name and address, purpose, data list, processing actions, term and withdrawal procedure (per DLA Piper's guide; article not verified).
- Keep a copy of the data stored in Turkmenistan whenever it is also transferred abroad, which for a hosted service means in-country storage (per DLA Piper's guide; article not verified).
- Collect consent specifically covering cross-border transfer (per DLA Piper's guide; article not verified).
- Do not place processing of Turkmen users' data with a foreign third-party processor without legal review, given the reported ban (per DLA Piper's guide; article not verified).
- Implement a block-within-one-working-day control for suspected breaches (per DLA Piper's guide; article not verified).
- Detect unauthorised access promptly through monitoring (Art. 23 per DLA Piper's guide; not verified).
- Do not collect prohibited categories such as religious or political views or medical conditions (per DLA Piper's guide; article not verified).

## Open points and uncertainty

- No primary text was saved or read; all rules are second-hand from one law-firm guide last reviewed in 2022.
- Whether a home device that keeps data locally and a foreign hosted tier can lawfully serve users in Turkmenistan depends on the localisation and third-party transfer rules, which need the actual text.
- Rights, deadlines, retention, penalties and any amendments are unknown.
