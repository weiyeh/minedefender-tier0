---
type: PrivacyLaw
title: "Nevada (US): online privacy notice and sale opt-out law and consumer health data law (no comprehensive law)"
description: "No comprehensive consumer privacy law; NRS chapter 603A requires a privacy notice and a do-not-sell channel for website operators, regulates data brokers and consumer health data (SB 370), and sets breach rules; enforced by the Attorney General."
jurisdiction: "Nevada (United States)"
code: us-nv
region: Americas
status: sectoral
law_name: "Nevada Revised Statutes chapter 603A: NRS 603A.300 to 603A.360 (internet privacy and sale opt-out), NRS 603A.400 to 603A.550 (consumer health data, SB 370 of 2023), NRS 603A.010 to 603A.290 (security and breach)"
in_force: "2019-10-01 (sale opt-out, from memory); 2024-03-31 (consumer health data, from memory)"
regulator: "Nevada Attorney General"
gdpr_relation: none
official_source: "https://www.leg.state.nv.us/nrs/nrs-603a.html"
saved_text: [docs/privacy_law/us-nv/us-nv_nrs-603a_en.html]
read_depth: targeted
breach_notice_regulator: "none found in NRS 603A.220 by keyword (not read in full)"
breach_notice_individuals: "most expedient time possible and without unreasonable delay (NRS 603A.220; from memory, not read in full)"
access_request_deadline: "60 days for a do-not-sell request, one 30-day extension (NRS 603A.345(4))"
erasure_right: limited
portability_right: no
consent_withdrawal: yes
child_consent_age: "not specified"
dpo_required: "no (no provision in the act)"
registration_required: "no (no provision)"
data_localization: "none: no localization provision in the act"
cross_border_rule: "none: the act does not restrict transfers out of the state or the United States"
extraterritorial: yes
max_penalty: "USD 5,000 per violation (NRS 603A.360)"
tags: [privacy-law, us-nv, americas, sectoral]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Nevada (US): online privacy notice and sale opt-out law and consumer health data law (no comprehensive law)

Back to the [privacy law index](README.md). Federal law and the overall United States picture are in the [United States note](us_united-states.md); all states are listed in the [state coverage table](us-states_coverage.md). This note is a research summary, not legal advice.

## Status and authoritative source

- Status: sectoral. Nevada has no comprehensive consumer privacy law.
- The saved chapter is marked '[Rev. 4/15/2026 3:35:03 PM--2025]', the 2025 codification.
- Authoritative source: Nevada Legislature, https://www.leg.state.nv.us/nrs/nrs-603a.html . The copy was saved from an Internet Archive raw capture of that official URL (capture 2026-11-17) because the official host could not be reached from this network; it is marked `source_kind: mirror` in the manifest. The official host answered HTTP 403 to the download tool.
- Regulator: the Attorney General (NRS 603A.360, 603A.550).
- Read depth: targeted (NRS 603A.320 to 603A.360; headings of 603A.400 to 603A.550; 603A.515 and 603A.540 by keyword).

## Who and what the law covers

- 'Operator': a person who owns or operates an internet website or online service for commercial purposes, collects and maintains covered information from Nevada consumers, and has a sufficient nexus with Nevada (NRS 603A.330(1)). No size threshold for the do-not-sell duty.
- MineDefender is a small company: it IS an operator once Nevada residents use its website or hosted service.
- 'Covered information' includes name, address, e-mail, telephone number, 'an identifier that allows a specific person to be contacted either physically or online', and any other information collected online and kept in combination with an identifier (NRS 603A.320).
- 'Sale' means 'the exchange of covered information for monetary consideration by an operator or data broker to another person' (NRS 603A.333(1)); it excludes disclosure to a person 'with whom the consumer has a direct relationship for the purposes of providing a product or service requested by the consumer' and disclosures 'consistent with the reasonable expectations of a consumer considering the context' (NRS 603A.333(2)).
- 'Data broker': a person whose primary business is purchasing covered information about consumers with whom it has no direct relationship (NRS 603A.323).
- Consumer health data rules apply to a 'regulated entity' (NRS 603A.465, 603A.490); these definitions were not read.

## Lawful bases and consent

- Sale of covered information is opt-out: the consumer may at any time direct the operator not to sell (NRS 603A.345(2)).
- Consumer health data: collection and sharing are prohibited without consent, with listed exceptions (NRS 603A.500), and sale without authorization is prohibited (NRS 603A.535); details not read.

## Rights of the individual

- Each operator must establish a 'designated request address' for verified do-not-sell requests and must not sell after receiving one (NRS 603A.345(1), (3)).
- The operator must respond within 60 days, extendable by not more than 30 days (NRS 603A.345(4)); data brokers have the same duty (NRS 603A.346).
- Consumer health data: rights on request, appeal, and deletion 'not later than 30 days after authenticating a request' (NRS 603A.505 to 603A.520, 603A.515).

## Security and breach notification

- Data collectors must implement reasonable security measures (NRS 603A.210) and disclose breaches (NRS 603A.220); a violation is a deceptive trade practice (NRS 603A.260). These sections were not read in detail.

## Cross-border transfers and data localization

- No transfer restriction or data localization rule was found in the saved texts.

## Retention and deletion

- Business records containing personal information must be destroyed when no longer needed (NRS 603A.200; heading only read).

## Governance duties (officer, registration, records, impact assessments)

- A notice must identify categories of covered information collected and categories of third parties it is shared with, describe any review-and-correction process, how changes are notified, whether third parties track users across sites, and its effective date (NRS 603A.340(1)).
- The notice duty does not apply to an operator located in Nevada whose revenue comes mainly from other sources and whose site has fewer than 20,000 unique visitors a year (NRS 603A.340(2)).

## Children and sensitive data

- It is prohibited to implement a geofence within 1,750 feet of a facility that provides in-person health care services for listed purposes (NRS 603A.540).
- No child-specific rule was found in the passages read.

## Penalties and enforcement

- The Attorney General may seek an injunction or a civil penalty not to exceed USD 5,000 per violation (NRS 603A.360).
- An operator or data broker that has not previously failed to comply may remedy a first failure within 30 days of being informed (NRS 603A.347 to 603A.349).
- No private right of action against an operator (NRS 603A.360(4)); none for the consumer health data provisions (NRS 603A.550).

## What MineDefender must build

- A designated request address (e-mail, toll-free number or web form) for Nevada do-not-sell requests, with identity verification and a 60-day response clock (NRS 603A.345).
- A per-customer do-not-sell flag that the marketplace checks before every sale for monetary consideration (NRS 603A.345(3)).
- A sale record showing that each disclosure went to a buyer the customer chose, to rely on the 'product or service requested by the consumer' exclusion; note that the exclusion also asks for a direct relationship between consumer and recipient (NRS 603A.333(2)(b)).
- A privacy notice with the five items of NRS 603A.340(1).
- Health-destination tagging and exclusion as in the Washington note, because Nevada has a parallel consumer health data law (NRS 603A.430, 603A.500, 603A.535).
- No geofencing near health facilities (NRS 603A.540).

## Open points and uncertainty

- In-force dates are from memory.
- The consumer health data definitions and the breach section were not read; the frontmatter breach fields are provisional.
- Whether household connection metadata is 'covered information' depends on it being kept 'in combination with an identifier'; a customer account makes that likely.
