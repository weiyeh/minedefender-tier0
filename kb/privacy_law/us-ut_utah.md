---
type: PrivacyLaw
title: "Utah (US): Consumer Privacy Act"
description: "Comprehensive but business-friendly state privacy law, Utah Code Title 13 Chapter 61, in force since 2023-12-31, enforced by the Attorney General on referral from the Division of Consumer Protection."
jurisdiction: "Utah (United States)"
code: us-ut
region: Americas
status: comprehensive
law_name: "Utah Consumer Privacy Act, Utah Code 13-61-101 to 13-61-404 (Part 5, 13-61-501 to 13-61-504, from 2027-01-01)"
in_force: "2023-12-31"
regulator: "Utah Attorney General; Division of Consumer Protection (complaints and investigation)"
gdpr_relation: none
official_source: "https://le.utah.gov/xcode/Title13/Chapter61/13-61.html"
saved_text: [docs/privacy_law/us-ut/us-ut_ucpa-13-61_en.pdf]
read_depth: targeted
breach_notice_regulator: "not in this act; separate statute Utah Code 13-44-202 (not saved, unverified here)"
breach_notice_individuals: "not in this act; separate statute Utah Code 13-44-202 (not saved, unverified here)"
access_request_deadline: "45 days, one 45-day extension (13-61-203)"
erasure_right: limited
portability_right: limited
consent_withdrawal: no
child_consent_age: "13 (COPPA, 13-61-302(3)(b))"
dpo_required: "no (no provision in the act)"
registration_required: "no (no provision)"
data_localization: "none: no localization provision in the act"
cross_border_rule: "none: the act does not restrict transfers out of the state or the United States"
extraterritorial: yes
max_penalty: "actual damages to the consumer plus up to USD 7,500 per violation (13-61-402(3)(d))"
tags: [privacy-law, us-ut, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Utah (US): Consumer Privacy Act

Back to the [privacy law index](README.md). Federal law and the overall United States picture are in the [United States note](us_united-states.md); all states are listed in the [state coverage table](us-states_coverage.md). This note is a research summary, not legal advice.

## Status and authoritative source

- Status: comprehensive. Utah Code Title 13, Chapter 61, Parts 1 to 4; the saved chapter text is headed 'Effective 12/31/2023'.
- Amendments visible in the saved text: Chapter 468 of the 2025 General Session (13-61-201, adding a correction right) and Chapter 193 of the 2026 General Session, which changes 13-61-101 and 13-61-102 and adds Part 5 on motor vehicle manufacturers, all effective 2027-01-01.
- Regulator: the Attorney General has exclusive enforcement authority and acts on referral from the Division of Consumer Protection (13-61-401, 13-61-402). No rulemaking.
- Authoritative source: Utah State Legislature, https://le.utah.gov/xcode/Title13/Chapter61/13-61.html; the chapter PDF (C13-61_2022050420231231.pdf) was saved. The copy was saved from an Internet Archive raw capture of that official URL (capture 2026-10-08) because the official host could not be reached from this network; it is marked `source_kind: mirror` in the manifest.
- Read depth: targeted (13-61-102, 13-61-201, 13-61-203, 13-61-302, 13-61-305, 13-61-402, 13-61-501, 13-61-502).

## Who and what the law covers

- Applies to a controller or processor that conducts business in Utah or targets Utah residents, AND has annual revenue of USD 25,000,000 or more, AND either controls or processes personal data of 100,000 or more consumers in a calendar year or derives over 50 percent of gross revenue from the sale of personal data while handling data of 25,000 or more consumers (13-61-102(1)).
- MineDefender is a small company: it is NOT covered while annual revenue is under USD 25 million, whatever the number of Utah customers.
- From 2027-01-01 the chapter also applies to motor vehicle manufacturers that collect personal data through a vehicle data collection system (13-61-102(1)(b), Part 5); not relevant to MineDefender.
- 'Sale' means exchange of personal data for monetary consideration by a controller to a third party (13-61-101); an exclusion mentions a 'product or service requested by the consumer' (13-61-101).
- Network connection metadata that MineDefender records (IP addresses, domain names, device identifiers, timestamps tied to a household account) is 'personal data' under the act's 'linked or reasonably linkable' definition (13-61-101); this is an inference from the definition, not a ruling.

## Lawful bases and consent

- The act has no list of lawful bases: processing is allowed by default, subject to notice, purpose limits, opt-out rights and consent for specific cases (13-61-302).
- Sensitive data collected from a consumer may be processed after 'first presenting the consumer with clear notice and an opportunity to opt out'; opt-in consent is not required for adults (13-61-302(3)(a)).
- No provision on withdrawing consent was found.

## Rights of the individual

- Confirm and access; delete personal data the consumer provided to the controller; portable copy of data the consumer provided; correct inaccuracies; opt out of targeted advertising and of sale (13-61-201). There is no opt-out of profiling.
- Response within 45 days, extendable once by 45 days (13-61-203(2)).
- No appeal procedure was found by keyword search of the chapter.
- No duty to honor a universal opt-out signal was found.

## Security and breach notification

- Reasonable administrative, technical and physical security practices to protect confidentiality and integrity and reduce foreseeable risk, appropriate to the business size and the volume and nature of the data (13-61-302(2)).
- Breach notification is in the separate Protection of Personal Information Act, Utah Code 13-44-202 (from memory; that statute was not saved or read for this note).

## Cross-border transfers and data localization

- The act contains no rule on transfers outside the state or the United States and no data localization duty; none was found by keyword search of the saved text.
- Disclosure to a processor requires a contract with the controller (13-61-301).

## Retention and deletion

- No data minimisation or retention-period rule was found in 13-61-302; deletion is on request and limited to data the consumer provided (13-61-201(2)).

## Governance duties (officer, registration, records, impact assessments)

- No data protection officer, no registration, and no data protection assessment duty was found.
- Privacy notice: categories of data, purposes, how to exercise rights, categories shared with third parties, categories of third parties (13-61-302(1)(a)); sale or targeted advertising requires clear and conspicuous disclosure of how to opt out (13-61-302(1)(b)).
- Processors act on controller instructions under contract (13-61-301).

## Children and sensitive data

- Data of a known child (under 13) must be processed in accordance with COPPA (13-61-302(3)(b)).
- Sensitive data needs notice and an opt-out opportunity, not opt-in (13-61-302(3)(a)).

## Penalties and enforcement

- 30-day cure period: the Attorney General may not sue if the violation is cured within 30 days of written notice and a written statement is given (13-61-402(3)). Permanent.
- Otherwise actual damages to the consumer and up to USD 7,500 per violation (13-61-402(3)(d)).
- No private right of action (13-61-305).

## What MineDefender must build

- A revenue and Utah-consumer counter; nothing in this chapter binds MineDefender before USD 25 million annual revenue (13-61-102(1)).
- If covered: access, deletion, correction, portable export and opt-out handling within 45 days (13-61-201, 13-61-203).
- If covered: a clear notice and opt-out screen before processing sensitive data (13-61-302(3)(a)).
- If covered: a privacy notice with the five listed items and a conspicuous opt-out method for sale (13-61-302(1)).
- Reasonable security practices sized to the data volume (13-61-302(2)).

## Open points and uncertainty

- The breach statute citation is from memory.
- The saved PDF is the chapter-level file; it contains both current and 2027-01-01 versions of 13-61-101 and 13-61-102, which were distinguished by their 'Effective' headers.
- The full list of exclusions from 'sale' was not read.
