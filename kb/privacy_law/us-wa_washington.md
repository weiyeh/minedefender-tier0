---
type: PrivacyLaw
title: "Washington (US): My Health My Data Act (no comprehensive law)"
description: "No comprehensive consumer privacy law; the My Health My Data Act, chapter 19.373 RCW, in force since 2024-03-31, covers consumer health data for businesses of any size, with a private right of action."
jurisdiction: "Washington (United States)"
code: us-wa
region: Americas
status: sectoral
law_name: "Washington My Health My Data Act, chapter 19.373 RCW (2023 c 191)"
in_force: "2024-03-31"
regulator: "Washington Attorney General; private plaintiffs under the Consumer Protection Act"
gdpr_relation: none
official_source: "https://app.leg.wa.gov/RCW/default.aspx?cite=19.373&full=true"
saved_text: [docs/privacy_law/us-wa/us-wa_mhmda-rcw-19-373_en.html]
read_depth: targeted
breach_notice_regulator: "not in this chapter; separate statute RCW 19.255.010 (not saved, unverified here)"
breach_notice_individuals: "not in this chapter; separate statute RCW 19.255.010 (not saved, unverified here)"
access_request_deadline: "45 days (RCW 19.373.040(1)(g))"
erasure_right: yes
portability_right: no
consent_withdrawal: yes
child_consent_age: "not specified"
dpo_required: "no (no provision in the act)"
registration_required: "no (no provision)"
data_localization: "none: no localization provision in the act"
cross_border_rule: "none: the act does not restrict transfers out of the state or the United States"
extraterritorial: yes
max_penalty: "Consumer Protection Act remedies, chapter 19.86 RCW (RCW 19.373.090); amounts not in this chapter"
tags: [privacy-law, us-wa, americas, sectoral]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Washington (US): My Health My Data Act (no comprehensive law)

Back to the [privacy law index](README.md). Federal law and the overall United States picture are in the [United States note](us_united-states.md); all states are listed in the [state coverage table](us-states_coverage.md). This note is a research summary, not legal advice.

## Status and authoritative source

- Status: sectoral. Washington has no comprehensive consumer privacy law; web searches for 2025 and 2026 enactments found four new state laws (Alabama, Louisiana, Oklahoma, Vermont) and none for Washington.
- The My Health My Data Act is chapter 19.373 RCW, enacted as chapter 191, Laws of 2023. The sale-authorization rule applies 'beginning March 31, 2024' (RCW 19.373.070(1)); small businesses had until 2024-06-30 for other duties (from memory).
- Regulator: the Attorney General, and any injured person through the Consumer Protection Act (RCW 19.373.090).
- Authoritative source: Washington State Legislature, Revised Code of Washington, https://app.leg.wa.gov/RCW/default.aspx?cite=19.373&full=true (downloaded directly, official).
- Read depth: targeted (definitions of consumer, consumer health data, regulated entity, sell; RCW 19.373.040 periods; 19.373.070; 19.373.090).

## Who and what the law covers

- 'Regulated entity' is any legal entity that conducts business in Washington or targets Washington consumers and determines the purpose and means of collecting, processing, sharing or selling consumer health data (RCW 19.373.010(23)). There is no revenue or consumer-count threshold; 'small business' is defined only for a later compliance date (RCW 19.373.010(28)).
- MineDefender is a small company: it IS covered if any data it handles is consumer health data of a Washington resident or of a person whose data is collected in Washington (RCW 19.373.010(7)).
- 'Consumer health data' is personal information linked or reasonably linkable to a consumer that 'identifies the consumer's past, present, or future physical or mental health status' (RCW 19.373.010(8)(a)), including information 'derived or extrapolated from nonhealth information (such as proxy, derivative, inferred, or emergent data by any means, including algorithms or machine learning)' (RCW 19.373.010(8)(b)(xiii)).
- Household network metadata is not health data as such, but domain names of clinics, pharmacies, mental-health or reproductive-health services, and any health inference computed from them, can fall within that definition. This is an inference from the text, not a ruling.
- 'Sell' means exchange of consumer health data 'for monetary or other valuable consideration' (RCW 19.373.010(26)).

## Lawful bases and consent

- Collection and sharing of consumer health data need the consumer's consent or must be necessary to provide a product or service the consumer requested (RCW 19.373.030).
- Selling requires a separate 'valid authorization' signed by the consumer: a plain-language document naming the data, the seller and the purchaser, stating that goods or services may not be conditioned on signing, that it can be revoked at any time, that the data may be redisclosed, and expiring 'one year from when the consumer signs' (RCW 19.373.070(1), (2)).
- A copy of the signed authorization goes to the consumer, and 'the seller and purchaser … must retain a copy of all valid authorizations for sale of consumer health data for six years' (RCW 19.373.070(4), (5)).

## Rights of the individual

- Right to confirm collection, sharing or sale and to access the data with a list of third parties; to withdraw consent; to have the data deleted (RCW 19.373.040(1)).
- Requests are answered 'without undue delay, but in all cases within 45 days', and appeals within 45 days (RCW 19.373.040(1)(g), (h)).

## Security and breach notification

- Access to consumer health data must be restricted to those who need it, and security practices must meet a reasonable standard of care (RCW 19.373.050).
- Breach notification is in RCW 19.255.010 (from memory; that statute was not saved or read for this note).

## Cross-border transfers and data localization

- No transfer restriction or data localization rule was found in the saved texts.

## Retention and deletion

- No fixed retention period. On a deletion request the entity must also notify affiliates, processors and third parties (RCW 19.373.040).
- Sale authorizations are kept six years (RCW 19.373.070(5)).

## Governance duties (officer, registration, records, impact assessments)

- A separate consumer health data privacy policy must be published and linked from the homepage (RCW 19.373.020).
- Processors act only under a binding contract (RCW 19.373.060).
- No data protection officer, registration or impact assessment duty was found.

## Children and sensitive data

- No age rule specific to this chapter was found.
- It is unlawful to implement a geofence around an entity that provides in-person health care services in order to identify, track, collect data from or message consumers; a geofence is a virtual boundary of 2,000 feet or less (RCW 19.373.080, 19.373.010(14)).

## Penalties and enforcement

- A violation is an unfair or deceptive act under the Consumer Protection Act, chapter 19.86 RCW (RCW 19.373.090). That act allows private lawsuits, which makes this the only state privacy statute in this batch with a broad private right of action.
- No cure period was found.

## What MineDefender must build

- A classifier that flags health-related destinations (clinics, pharmacies, health apps, reproductive and mental-health services) in a household's traffic, so those records are tagged as potential consumer health data (RCW 19.373.010(8)).
- A default rule that tagged records of Washington households are excluded from any sale and from any health inference, unless the features below are built (RCW 19.373.030, 19.373.070).
- If health-tagged data is ever sold: a per-buyer, per-dataset signed authorization with the statutory contents, a one-year expiry timer, revocation at any time, a copy delivered to the customer and six-year archiving by both MineDefender and the buyer (RCW 19.373.070).
- A separate consumer health data privacy policy page linked from the homepage (RCW 19.373.020).
- Access, consent-withdrawal and deletion handling within 45 days, with deletion notices pushed to processors and buyers (RCW 19.373.040).
- No geofencing features around health facilities (RCW 19.373.080).
- Role-based access control for health-tagged records (RCW 19.373.050).

## Open points and uncertainty

- Whether raw connection metadata is 'consumer health data' before any inference is drawn is unsettled; the definition turns on whether the data 'identifies' health status.
- Sections 19.373.020, 030, 050, 060 and 100 were not read line by line.
- No search was possible after the session's web-search budget ran out, so a late-2026 Washington enactment cannot be fully excluded; the October 2026 tracker consulted listed none.
