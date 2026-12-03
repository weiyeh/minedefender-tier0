---
type: PrivacyLaw
title: "New York (US): SHIELD Act breach and security law (no comprehensive law)"
description: "No comprehensive consumer privacy law; General Business Law 899-aa (breach notification) and 899-bb (reasonable safeguards) apply to any business holding New York residents' private information; enforced by the Attorney General."
jurisdiction: "New York (United States)"
code: us-ny
region: Americas
status: sectoral
law_name: "Stop Hacks and Improve Electronic Data Security (SHIELD) Act: N.Y. General Business Law 899-aa and 899-bb"
in_force: "2019-10-23 (899-aa amendments) and 2020-03-21 (899-bb); dates from memory"
regulator: "New York Attorney General"
gdpr_relation: none
official_source: "https://www.nysenate.gov/legislation/laws/GBS/899-AA"
saved_text: [docs/privacy_law/us-ny/us-ny_shield-gbl-899-aa_en.html, docs/privacy_law/us-ny/us-ny_shield-gbl-899-bb_en.html]
read_depth: targeted
breach_notice_regulator: "Attorney General, Department of State and State Police when residents are notified (GBL 899-aa(8)(a))"
breach_notice_individuals: "within thirty days after the breach has been discovered (GBL 899-aa(2))"
access_request_deadline: "none (no access right)"
erasure_right: no
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified in these sections"
dpo_required: "no (no provision in the act)"
registration_required: "no (no provision)"
data_localization: "none: no localization provision in the act"
cross_border_rule: "none: the act does not restrict transfers out of the state or the United States"
extraterritorial: yes
max_penalty: "for notification failures, up to twenty dollars per instance subject to a statutory cap (GBL 899-aa(6)); cap not re-read"
tags: [privacy-law, us-ny, americas, sectoral]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# New York (US): SHIELD Act breach and security law (no comprehensive law)

Back to the [privacy law index](README.md). Federal law and the overall United States picture are in the [United States note](us_united-states.md); all states are listed in the [state coverage table](us-states_coverage.md). This note is a research summary, not legal advice.

## Status and authoritative source

- Status: sectoral. New York has no comprehensive consumer privacy law.
- 2025 and 2026 developments found by web search (secondary sources): the New York Health Information Privacy Act of 2025 was vetoed; a revised bill (S9269) was reported to have passed both houses in June 2026, and no source confirming signature or veto was found. Treat New York health-data rules as pending. Laws on AI companion chatbots for minors and connected baby monitors were reported signed on 2026-10-28; they do not concern MineDefender's product.
- The New York Child Data Protection Act (General Business Law article 39-FF) has applied since June 2025 to operators with users known to be under 18 (from memory; not saved).
- Authoritative source: New York State Senate, Consolidated Laws, https://www.nysenate.gov/legislation/laws/GBS/899-AA and https://www.nysenate.gov/legislation/laws/GBS/899-BB . Both copies were saved from Internet Archive raw captures (2026-08-16) because the official host answered HTTP 403 to the download tool; marked `source_kind: mirror`.
- Read depth: targeted (899-aa by keyword; 899-bb definitions and subdivision 2).

## Who and what the law covers

- 899-aa applies to any person or business that owns or licenses computerized data including private information of New York residents; 899-bb to any person or business that owns or licenses such data (GBL 899-aa(2), 899-bb(2)(a)).
- MineDefender is a small company: it IS covered from the first New York customer. A 'small business' (fewer than fifty employees, or under three million dollars gross annual revenue in each of the last three fiscal years, or under five million dollars in year-end total assets) may scale its safeguards to its size and complexity (GBL 899-bb(1)(c), 899-bb(2)(c)).
- 'Private information' is defined in 899-aa(1)(b) by listed data elements (identity numbers, account credentials, biometric data, user name with password); connection metadata alone is unlikely to qualify, account credentials do (definition not read in full).

## Lawful bases and consent

- These sections do not regulate consent or lawful bases.

## Rights of the individual

- No access, deletion or portability rights.

## Security and breach notification

- Breach notice to affected New York residents 'within thirty days after the breach has been discovered' (GBL 899-aa(2)).
- State bodies to notify include the Attorney General, the Department of State and the State Police, and the Department of Financial Services for entities it regulates (GBL 899-aa(8)(a)).
- Reasonable administrative, technical and physical safeguards, including protection against unauthorized access and disposal of private information 'within a reasonable amount of time after it is no longer needed' (GBL 899-bb(2)(b)).

## Cross-border transfers and data localization

- No transfer restriction or data localization rule was found in the saved texts.

## Retention and deletion

- Private information must be disposed of within a reasonable time after it is no longer needed for business purposes (GBL 899-bb(2)(b)).

## Governance duties (officer, registration, records, impact assessments)

- A data security programme with the administrative, technical and physical elements listed in 899-bb(2)(b); a small business may scale it (GBL 899-bb(2)(c)). No officer or registration duty.

## Children and sensitive data

- Not addressed in these sections; see the Child Data Protection Act (not saved).

## Penalties and enforcement

- The Attorney General enforces both sections; 'Nothing in this section shall create a private right of action' (GBL 899-bb(2)(e)).
- Civil penalties for notification failures are set per instance with a cap (GBL 899-aa(6)); amounts were not re-read.

## What MineDefender must build

- Breach detection with a 30-day notification clock for New York residents and a contact list for the three state bodies (GBL 899-aa(2)).
- A written security programme covering the 899-bb(2)(b) elements, scaled as a small business, including a disposal schedule for private information (GBL 899-bb(2)(b), (c)).
- Separation of account credentials from connection metadata, so a metadata incident does not expose 'private information' (GBL 899-aa(1)(b)).

## Open points and uncertainty

- The fate of the 2026 health information privacy bill (S9269) is unverified; the web-search budget for this session ran out before it could be rechecked.
- In-force dates, the notification recipients' subdivision and penalty caps are from memory.
- The saved captures date from August 2026; later amendments were not checked.
