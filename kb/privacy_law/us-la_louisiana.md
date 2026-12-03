---
type: PrivacyLaw
title: "Louisiana (US): Data Privacy Act"
description: "Comprehensive state privacy law enacted in 2026 (Act 502, R.S. 51:1780.1 to 1780.5), not yet in force: effective 2027-01-01, enforced by the Attorney General."
jurisdiction: "Louisiana (United States)"
code: us-la
region: Americas
status: comprehensive
law_name: "Louisiana Data Privacy Act, Act No. 502 of the 2026 Regular Session (Senate Bill 386), La. R.S. 51:1780.1 to 51:1780.5"
in_force: "not yet: 2027-01-01"
regulator: "Louisiana Attorney General"
gdpr_relation: none
official_source: "https://www.legis.la.gov/Legis/ViewDocument.aspx?d=1480202"
saved_text: [docs/privacy_law/us-la/us-la_ldpa-sb386-enrolled_en.pdf]
read_depth: targeted
breach_notice_regulator: "not in this act; separate statute La. R.S. 51:3074 (not saved, unverified here)"
breach_notice_individuals: "not in this act; separate statute La. R.S. 51:3074 (not saved, unverified here)"
access_request_deadline: "45 days, one 45-day extension (R.S. 51:1780.3)"
erasure_right: yes
portability_right: yes
consent_withdrawal: no
child_consent_age: "13 (R.S. 51:1780.1(5))"
dpo_required: "no (no provision in the act)"
registration_required: "no (no provision)"
data_localization: "none: no localization provision in the act"
cross_border_rule: "none: the act does not restrict transfers out of the state or the United States"
extraterritorial: yes
max_penalty: "not stated in the chapter; violations are unfair trade practices under R.S. 51:1401 et seq. (R.S. 51:1780.5(C))"
tags: [privacy-law, us-la, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Louisiana (US): Data Privacy Act

Back to the [privacy law index](README.md). Federal law and the overall United States picture are in the [United States note](us_united-states.md); all states are listed in the [state coverage table](us-states_coverage.md). This note is a research summary, not legal advice.

## Status and authoritative source

- Status: comprehensive, enacted, not yet in force. Enrolled Senate Bill 386 of the 2026 Regular Session adds Chapter 20-B to Title 51, R.S. 51:1780.1 to 1780.5; 'This Act shall become effective on January 1, 2027' (section 2).
- The legislature's bill page, as returned by web search, lists it as signed by the Governor on 29 May 2026 as Act 502; the enrolled PDF itself does not show the act number.
- Regulator: the Attorney General (R.S. 51:1780.5(A)).
- Authoritative source: Louisiana State Legislature, enrolled bill, https://www.legis.la.gov/Legis/ViewDocument.aspx?d=1480202 . The copy was saved from an Internet Archive raw capture of that official URL (capture 2026-11-17) because the official host could not be reached from this network; it is marked `source_kind: mirror` in the manifest.
- Read depth: targeted (1780.2(A), 1780.3 periods, 1780.4 structure, 1780.5).

## Who and what the law covers

- Applies only to a person or entity that does business in Louisiana and meets one of three tests: annual gross revenues over USD 25 million; annually buys, receives, sells or shares for commercial purposes 'the personal information of seventy-five thousand or more consumers, households, or devices'; or derives 50 percent or more of annual revenues from selling consumers' personal information (R.S. 51:1780.2(A)).
- MineDefender is a small company: it will NOT be covered unless it handles data of 75,000 Louisiana consumers, households or devices, or earns half its revenue from selling personal information. Devices count, so a few devices per home add up faster than customers.
- Nonprofit organizations and other listed entities are exempt (R.S. 51:1780.2).
- 'Sale of personal data' is exchange 'for monetary or other valuable consideration by the controller to a third party', excluding disclosure for 'providing a product or service requested by the consumer' (R.S. 51:1780.1(28)).
- Network connection metadata that MineDefender records (IP addresses, domain names, device identifiers, timestamps tied to a household account) is 'personal data' under the act's 'linked or reasonably linkable' definition (R.S. 51:1780.1); this is an inference from the definition, not a ruling.

## Lawful bases and consent

- The act has no list of lawful bases: processing is allowed by default, subject to notice, purpose limits, opt-out rights and consent for specific cases (R.S. 51:1780.4(A)).
- Consent is required to process sensitive data; known-child data is handled under COPPA (R.S. 51:1780.4(A)).
- No consent revocation rule was found by keyword search.

## Rights of the individual

- Confirm and access, correct, delete, portable copy, opt out of targeted advertising, sale and certain profiling (R.S. 51:1780.3).
- Response within forty-five days, extendable by forty-five days (R.S. 51:1780.3).
- Two or more secure and reliable request methods; an authorized agent may be designated through 'a link to a website, an internet browser setting or extension, or a global setting' (R.S. 51:1780.3), the Texas-style universal opt-out wording.
- The appeal deadline was not captured.

## Security and breach notification

- Reasonable data security practices are a controller duty (R.S. 51:1780.4(A)).
- Breach notification is in the Database Security Breach Notification Law, La. R.S. 51:3074 (from memory; that statute was not saved or read for this note).

## Cross-border transfers and data localization

- The act contains no rule on transfers outside the state or the United States and no data localization duty; none was found by keyword search of the saved text.
- Disclosure to a processor requires a contract with the controller (R.S. 51:1780.4(D)).

## Retention and deletion

- Collection limited to what is adequate, relevant and reasonably necessary (R.S. 51:1780.4(A)). No fixed retention period.

## Governance duties (officer, registration, records, impact assessments)

- No data protection officer, no registration.
- Privacy notice (R.S. 51:1780.4(B)); disclosure of sale and targeted advertising (R.S. 51:1780.4(C)); processor contracts (R.S. 51:1780.4(D)); data protection assessments (R.S. 51:1780.4(E)).

## Children and sensitive data

- A child is younger than thirteen (R.S. 51:1780.1(5)).
- Sensitive data includes precise geolocation (R.S. 51:1780.1).

## Penalties and enforcement

- A violation is an unfair and deceptive trade practice under R.S. 51:1401 et seq., 'excluding private rights of action' (R.S. 51:1780.5(C)); penalty amounts are in that law and were not read.
- A 30-day cure notice applies only 'beginning January 1, 2027, and ending July 31, 2027' (R.S. 51:1780.5(D)).
- No private right of action (R.S. 51:1780.5(C)).

## What MineDefender must build

- Nothing before 2027-01-01; from then a counter of Louisiana consumers, households AND devices, and of revenue share from selling personal information (R.S. 51:1780.2(A)).
- If covered: request handling in forty-five days with two request methods and browser or device opt-out handling (R.S. 51:1780.3).
- If covered: sensitive-data consent with proof, privacy notice, assessments (R.S. 51:1780.4(A), (B), (E)).
- A per-sale record of the customer's request, to rely on the 'product or service requested by the consumer' exclusion (R.S. 51:1780.1(28)).

## Open points and uncertainty

- The act uses both 'personal information' (thresholds) and 'personal data' (duties); secondary sources note that 'personal information' is undefined.
- Act number and signing date come from the legislature's bill page as reported by web search, not from the saved file.
- Appeal deadline, penalty amounts and the breach statute are not verified.
