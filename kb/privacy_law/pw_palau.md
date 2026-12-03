---
type: PrivacyLaw
title: "Palau: Privacy Act for government agencies only"
description: "Sectoral: Palau has no general data protection law for private companies; a Privacy Act in Title 6 of the Palau National Code governs personal information held by government agencies, according to a 2024 UNCTAD study; the text could not be located or read."
jurisdiction: "Palau"
code: pw
region: Asia-Pacific
status: sectoral
law_name: "Privacy Act, Palau National Code Annotated, Title 6, Chapter 2 (6 PNCA sections 205 to 206 cited); enacting public law and date unknown"
in_force: "unknown"
regulator: "none identified"
gdpr_relation: none
official_source: "https://web.archive.org/web/20241025033052/http://www.paclii.org/pw/legis/consol_act/alt6244.pdf"
saved_text: []
read_depth: not-read
breach_notice_regulator: "none found"
breach_notice_individuals: "none found"
access_request_deadline: "unknown"
erasure_right: no
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified"
dpo_required: "no"
registration_required: "no"
data_localization: "none: no rule found"
cross_border_rule: "none found"
extraterritorial: no
max_penalty: "unknown"
tags: [privacy-law, pw, asia-pacific, sectoral]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Palau: Privacy Act for government agencies only

Back to the [privacy law index](README.md).

This note is a working summary for engineers. It is not legal advice. No Palau statute was read; every statement comes from the secondary source named in it.

## Status and authoritative source

- A 2024 UNCTAD study, "Gap Analysis of Cyberlaws in Pacific Small Island Developing States" (finding aid), says: "Palau has a Privacy Act (Title 6, Chapter 2 of the Palau National Code Annotated) that governs Government agencies." It cites 6 PNCA sections 205 to 206.
- No general data protection law covering private companies was found. Status is recorded as `sectoral`.
- Searched on 2026-11-18: web search for a Palau data protection or privacy law or bill in 2025 and 2026; the UNCTAD study; the government site `palaugov.pw` (its public laws page and site search show no Privacy Act text); PacLII, which blocked scripted access. The UNCTAD study itself notes that Palau's online legal resources "seem incomplete".
- A legal-tracker website says the Privacy Act dates from about 2019 and covers public and private entities. That site rates its own confidence as low, and the UNCTAD study contradicts it on scope. The UNCTAD description is preferred.
- News reports (Island Times and Pacific Islands News Association, finding aids) say the Senate passed a Cybersecurity Act, Senate Bill 12-9, in October 2025, which would require agencies to safeguard personal data with civil fines up to US$10,000 per violation. Whether it became law was not confirmed.
- No law text was saved, because no official copy could be reached.

## Who and what the law covers

- The Privacy Act governs government agencies that maintain personal information (UNCTAD study).
- The Constitution does not expressly protect data privacy; Article IV, section 4, protects against "entry, search and seizure" (UNCTAD study).
- Banks that permit computer access must give customers a privacy policy statement and an opt-out from sharing credit eligibility information (Title 26 PNC, Chapter 10, section 10.101(c), per the UNCTAD study).

## Lawful bases and consent

- For government agencies, information obtained for one purpose must not be used for another unless it is publicly available, the individual consents, or another listed exception applies (Privacy Act, per the UNCTAD study).
- No rule for private companies was found.

## Rights of the individual

- No rights against private companies were found.

## Security and breach notification

- Agencies must protect personal information "from loss, unauthorized access, modification, disclosure or other misuse" (6 PNCA sections 205 to 206, per the UNCTAD study).
- No breach notification duty was found.

## Cross-border transfers and data localization

- No rule was found.

## Retention and deletion

- "Agencies cannot retain personal information longer than necessary for its lawful use" (Privacy Act, per the UNCTAD study).

## Governance duties (officer, registration, records, impact assessments)

- None found for private companies.

## Children and sensitive data

- No rule was found.

## Penalties and enforcement

- Section 4413 of the Penal Code addresses violation of privacy (UNCTAD study; not read).
- Penalties under the Privacy Act are not known.

## What MineDefender must build

- No data protection statute was found that imposes system requirements on a private company selling to households.
- If MineDefender ever handles personal information for a Palau government agency, apply purpose limits, security and retention limits to that data (Privacy Act, 6 PNCA sections 205 to 206, per the UNCTAD study; confirm against the text).
- Keep the consent, access, deletion and breach functions built for stricter countries as the default; this is a design choice, not a statutory duty.

## Open points and uncertainty

- The Privacy Act's text, enacting law, date and exact scope were not verified. If it does cover private entities, as one low-confidence source says, this note understates the duties.
- The fate of the Cybersecurity Act (Senate Bill 12-9) is not known.
- The Digital Residency Act and its data rules were not checked.
