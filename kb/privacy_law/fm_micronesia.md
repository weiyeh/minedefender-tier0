---
type: PrivacyLaw
title: "Micronesia (Federated States of): no data protection law (C.B. No. 24-17 pending)"
description: "Pending: no general data protection law is enacted; Congressional Bill 24-17, the FSM Personal Data Protection Act of 2025, is in committee and would bind only core national government departments; telecommunications law has customer confidentiality rules."
jurisdiction: "Micronesia (Federated States of)"
code: fm
region: Asia-Pacific
status: pending
law_name: "None enacted; C.B. No. 24-17, FSM Personal Data Protection Act of 2025 (bill)"
in_force: "n/a"
regulator: "none (the bill would designate a competent authority for government bodies)"
gdpr_relation: none
official_source: "https://www.cfsm.gov.fm/wp-content/uploads/2025/06/CB-24-17.pdf"
saved_text: [docs/privacy_law/fm/fm_cb-24-17-personal-data-protection-bill-2025_en.pdf]
read_depth: targeted
breach_notice_regulator: "none"
breach_notice_individuals: "none"
access_request_deadline: "none"
erasure_right: no
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified"
dpo_required: "no"
registration_required: "no"
data_localization: "none: no rule found"
cross_border_rule: "none"
extraterritorial: no
max_penalty: "n/a"
tags: [privacy-law, fm, asia-pacific, pending]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Micronesia (Federated States of): no data protection law (C.B. No. 24-17 pending)

Back to the [privacy law index](README.md).

This note is a working summary for engineers. It is not legal advice.

## Status and authoritative source

- No general data protection statute is in force. A 2024 UNCTAD study, "Gap Analysis of Cyberlaws in Pacific Small Island Developing States" (finding aid), says the Federated States of Micronesia "lack specific data protection or privacy regulation".
- A bill is pending: C.B. No. 24-17 of the Twenty-Fourth Congress, First Regular Session 2025, "To enact the FSM Personal Data Protection Act of 2025 as chapter 1 entitled 'Data Protection' under title 16" of the FSM Code. The saved file is the bill from the Congress website.
- Committee stage: Standing Committee Report No. 24-30 (2026) shows the Committee on Judiciary and Governmental Operations held hearings in three states and deferred to the Committee on Resources and Development for a recommendation.
- The Congress list of public laws of the 24th Congress, fetched on 2026-11-18, contains no data protection law.
- PacLII could not be searched because it blocks scripted access.

## Who and what the law covers

- Today: the Constitution's Declaration of Rights protects privacy in terms of "their persons, houses, papers, and other possessions" (Article IV, section 5, as quoted in the UNCTAD study).
- Today: Title 21 of the FSM Code, sections 349 and 350, obliges telecommunications providers to keep customer information and communications confidential, and section 349 "prohibits collecting, using, storing or sharing information about a customer for any purpose without the customer's consent" (UNCTAD study; statute not read).
- Today: FSM tort law recognises a tort of invasion of privacy (UNCTAD study).
- Bill: it "applies to core National Government departments and agencies" and leaves the four States free to make their own laws (bill, proposed section 103). It excludes state-owned entities, the Banking Board, the Insurance Board and the Telecommunications Regulatory Authority (proposed section 105(1)(c)). It would not bind private companies.

## Lawful bases and consent

- Today: no general rule; telecommunications providers need customer consent to use customer information (Title 21, section 349, per the UNCTAD study).
- Bill: principles for government bodies only (not read in detail; the bill follows the same model as the Marshall Islands Act).

## Rights of the individual

- Today: none under a data protection statute.
- Bill: judicial remedies against government bodies (long title). The committee report records a concern that the bill offers no financial compensation.

## Security and breach notification

- Today: Title 21, section 349, requires "proper security measures to prevent unauthorized access or use" by telecommunications providers (UNCTAD study). No breach notification duty was found.

## Cross-border transfers and data localization

- No rule was found, today or in the bill.

## Retention and deletion

- No rule was found for private companies.

## Governance duties (officer, registration, records, impact assessments)

- None for private companies.

## Children and sensitive data

- No rule was found.

## Penalties and enforcement

- None under a data protection statute. The committee report notes the bill has no penalties against an agency.

## What MineDefender must build

- No data protection statute imposes system requirements on a private company today.
- If MineDefender is, or acts for, a telecommunications provider in the country, obtain customer consent before collecting, using, storing or sharing customer information, and secure it (Title 21, sections 349 and 350, per the UNCTAD study; confirm against the Code).
- Keep the consent, access, deletion and breach functions built for stricter countries as the default for customers here; this is a design choice, not a legal duty.

## Open points and uncertainty

- Whether MineDefender would count as a telecommunications provider under Title 21 is not known; the statute was not read.
- The bill may pass after this note's date; it would still not reach private companies as drafted.
- State-level laws of Yap, Chuuk, Pohnpei and Kosrae were not checked.
- Only the first sections of the bill were read.
