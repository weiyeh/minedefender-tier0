---
type: PrivacyLaw
title: "Alabama (US): Personal Data Protection Act"
description: "Comprehensive state privacy law enacted in 2026 (House Bill 351), not yet in force: effective 2027-05-01, enforced by the Attorney General."
jurisdiction: "Alabama (United States)"
code: us-al
region: Americas
status: comprehensive
law_name: "Alabama Personal Data Protection Act, House Bill 351 (2026 Regular Session), enrolled; act number and code sections not verified"
in_force: "not yet: 2027-05-01"
regulator: "Alabama Attorney General"
gdpr_relation: none
official_source: "https://alison.legislature.state.al.us/files/pdf/SearchableInstruments/2026RS/HB351-enr.pdf"
saved_text: [docs/privacy_law/us-al/us-al_apdpa-hb351-enr_en.pdf]
read_depth: targeted
breach_notice_regulator: "not in this act; separate statute Ala. Code 8-38-5 (not saved, unverified here)"
breach_notice_individuals: "not in this act; separate statute Ala. Code 8-38-5 (not saved, unverified here)"
access_request_deadline: "45 days (HB 351 sec. 5)"
erasure_right: yes
portability_right: limited
consent_withdrawal: yes
child_consent_age: "13 (COPPA, HB 351 sec. 7(b)(2)); consent for targeted advertising or sale at 13 to 15 (sec. 7(b)(4))"
dpo_required: "no (no provision in the act)"
registration_required: "no (no provision)"
data_localization: "none: no localization provision in the act"
cross_border_rule: "none: the act does not restrict transfers out of the state or the United States"
extraterritorial: yes
max_penalty: "USD 15,000 per violation (HB 351 sec. 11(b)(2))"
tags: [privacy-law, us-al, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Alabama (US): Personal Data Protection Act

Back to the [privacy law index](README.md). Federal law and the overall United States picture are in the [United States note](us_united-states.md); all states are listed in the [state coverage table](us-states_coverage.md). This note is a research summary, not legal advice.

## Status and authoritative source

- Status: comprehensive, enacted, not yet in force. Enrolled House Bill 351 of the 2026 Regular Session, the 'Alabama Personal Data Protection Act' (section 1); 'This act shall become effective on May 1, 2027' (section 12).
- Law-firm reports found by web search give the Governor's signature as 16 or 17 April 2026 (secondary sources disagree); the act number and Code of Alabama placement were not found.
- Regulator: the Attorney General (section 11).
- Authoritative source: Alabama Legislature (ALISON), enrolled bill, https://alison.legislature.state.al.us/files/pdf/SearchableInstruments/2026RS/HB351-enr.pdf (downloaded directly, official).
- Read depth: targeted (sections 3, 4, 5, 6, 7, 11, 12).

## Who and what the law covers

- Applies to persons that conduct business in Alabama or target its residents and that either control or process personal data of more than 25,000 consumers (not counting payment-only data), or derive more than 25 percent of gross revenue from the sale of personal data 'regardless of the number of consumers' (section 3).
- Exempt: 'A business … with fewer than 500 employees, provided the business does not engage in the sale of personal data', and nonprofit entities with fewer than 100 employees that do not sell personal data (section 4(a)(7), (8)).
- MineDefender is a small company: with fewer than 500 employees it will be exempt as long as it does not itself 'engage in the sale of personal data'. If MineDefender's marketplace counts as MineDefender selling, the exemption is lost and the second threshold (25 percent of revenue from sales, any number of consumers) could apply.
- 'Sale' covers exchange for monetary consideration or for other valuable consideration; the exclusions include a disclosure where 'the consumer directs the controller to disclose the personal data or intentionally uses the controller to interact with a third party' (section 2).
- Network connection metadata that MineDefender records (IP addresses, domain names, device identifiers, timestamps tied to a household account) is 'personal data' under the act's 'linked or reasonably linkable' definition (HB 351 sec. 2); this is an inference from the definition, not a ruling.

## Lawful bases and consent

- The act has no list of lawful bases: processing is allowed by default, subject to notice, purpose limits, opt-out rights and consent for specific cases (HB 351 sec. 7).
- Consent is required to process sensitive data of a consumer other than a known child (section 7(b)(2)).
- Revocation must be as easy as giving consent, with processing to stop no later than 45 days (section 7(a)(3)).

## Rights of the individual

- Confirm and access, correct, delete, portable copy of data the consumer provided, opt out of targeted advertising, sale and 'profiling in furtherance of solely automated significant decisions' (section 5(a)).
- The controller responds within 45 days of receipt (section 5).
- A clear and conspicuous website link to an opt-out page, or up-to-date contact information for opt-out requests, is required (section 6(b)).
- Section 6(c) says the controller 'shall comply with the consumer's opt-out preference signal' where it conflicts with a controller-specific setting; whether the act requires controllers to recognise such signals in the first place was not established (secondary sources say there is no mandate).
- No appeal procedure was found by keyword search.

## Security and breach notification

- Reasonable administrative, technical and physical data security practices appropriate to the volume and nature of the data (section 7(a)(2)).
- Breach notification is in the Alabama Data Breach Notification Act, Ala. Code 8-38-5 (from memory; that statute was not saved or read for this note).

## Cross-border transfers and data localization

- The act contains no rule on transfers outside the state or the United States and no data localization duty; none was found by keyword search of the saved text.
- Disclosure to a processor requires a contract with the controller (HB 351 sec. 8).

## Retention and deletion

- Processing must stay within purposes reasonably necessary to or compatible with those disclosed (section 7(b)(1)). No fixed retention period.

## Governance duties (officer, registration, records, impact assessments)

- No data protection officer, no registration.
- No data protection assessment duty was found by keyword search.
- Processor duties and contracts (section 8).

## Children and sensitive data

- A child is under 13 (section 2(4)); known-child data is processed under COPPA (section 7(b)(2)).
- No targeted advertising or sale without consent where the controller has actual knowledge that the consumer is 13 to 15 (section 7(b)(4)).
- Sensitive data includes precise geolocation within 1,750 feet (section 2(14)).

## Penalties and enforcement

- The Attorney General must first issue a notice of violation; if the controller corrects it within 45 days and gives a written statement, no action may be brought (section 11(b)). Permanent.
- Otherwise injunction and a civil penalty of not more than USD 15,000 per violation (section 11(b)(2)).
- No clause creating a private right of action was found; none stating its absence was found either.

## What MineDefender must build

- Nothing before 2027-05-01.
- A per-sale record that the customer directed each disclosure to a named buyer, because the under-500-employee exemption depends on MineDefender not engaging in the sale of personal data (section 4(a)(7), section 2).
- A revenue-share monitor: more than 25 percent of gross revenue from sales of personal data triggers the act at any size (section 3(2)).
- If covered: request handling in 45 days (section 5), opt-out link (section 6(b)), sensitive-data consent with proof and revocation (section 7), teen consent for sale (section 7(b)(4)).

## Open points and uncertainty

- Signing date, act number and codification are not verified.
- The opt-out preference signal duty is ambiguous in the passages read.
- The breach statute is from memory.
