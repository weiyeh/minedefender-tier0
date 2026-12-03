---
type: PrivacyLaw
title: "Oregon (US): Consumer Privacy Act"
description: "Comprehensive state privacy law, ORS 646A.570 to 646A.589, in force since 2024-07-01, enforced by the Attorney General; data brokers register under ORS 646A.593."
jurisdiction: "Oregon (United States)"
code: us-or
region: Americas
status: comprehensive
law_name: "Oregon Consumer Privacy Act, ORS 646A.570 to 646A.589 (2023 c.369; amended 2024 c.64, 2025 c.417)"
in_force: "2024-07-01"
regulator: "Oregon Attorney General (Department of Justice)"
gdpr_relation: none
official_source: "https://www.oregonlegislature.gov/bills_laws/ors/ors646A.html"
saved_text: [docs/privacy_law/us-or/us-or_ors-646a_en.html]
read_depth: targeted
breach_notice_regulator: "Attorney General if more than 250 consumers; same 45-day limit (ORS 646A.604)"
breach_notice_individuals: "most expeditious manner, not later than 45 days after discovery (ORS 646A.604(3)(a))"
access_request_deadline: "45 days, one 45-day extension (646A.576(5)(a))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "13 (COPPA, 646A.578(2)(b)); no targeted advertising, profiling or sale under 16 (646A.578(2)(c), (d))"
dpo_required: "no (no provision in the act)"
registration_required: "conditional (data brokers only, ORS 646A.593)"
data_localization: "none: no localization provision in the act"
cross_border_rule: "none: the act does not restrict transfers out of the state or the United States"
extraterritorial: yes
max_penalty: "USD 7,500 per violation (646A.589(4)(a))"
tags: [privacy-law, us-or, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Oregon (US): Consumer Privacy Act

Back to the [privacy law index](README.md). Federal law and the overall United States picture are in the [United States note](us_united-states.md); all states are listed in the [state coverage table](us-states_coverage.md). This note is a research summary, not legal advice.

## Status and authoritative source

- Status: comprehensive. ORS 646A.570 to 646A.589, enacted as 2023 c.369 (Senate Bill 619), amended by 2024 c.64 and 2025 c.417 (history notes in the saved text).
- In force 2024-07-01 (2025-07-01 for nonprofit organizations); these dates are from memory and are not printed in the codified text.
- Regulator: the Attorney General has exclusive enforcement authority (646A.589(7)). No rulemaking power was found.
- Authoritative source: Oregon Legislature, Oregon Revised Statutes chapter 646A, https://www.oregonlegislature.gov/bills_laws/ors/ors646A.html . The copy was saved from an Internet Archive raw capture of that official URL (capture 2026-11-17) because the official host could not be reached from this network; it is marked `source_kind: mirror` in the manifest. The file is the whole chapter 646A; the privacy sections, the data broker section and the breach sections are inside it.
- Read depth: targeted (646A.570 in part, 646A.572(1), 646A.574, 646A.576, 646A.578, 646A.589, first lines of 646A.604).

## Who and what the law covers

- Applies to any person that conducts business in Oregon or provides products or services to Oregon residents and that in a calendar year controls or processes personal data of 100,000 or more consumers (not counting data used only to complete a payment), or of 25,000 or more consumers while deriving 25 percent or more of annual gross revenue from selling personal data (646A.572(1)(a)).
- MineDefender is a small company: it is NOT covered until it reaches 100,000 Oregon consumers, or 25,000 if a quarter of its revenue comes from selling personal data. Note that 'consumers' are counted through devices and households too (646A.570(13)).
- 'Personal data' means data, derived data or any unique identifier 'linked to or … reasonably linkable to a consumer or to a device that identifies, is linked to or is reasonably linkable to one or more consumers in a household' (646A.570(13)(a)). Household network metadata fits this wording directly.
- 'Sale' means exchange of personal data 'for monetary or other valuable consideration' (646A.570(17)(a)); its exclusions were not read.
- Motor vehicle manufacturers are covered regardless of thresholds (646A.572(1)(b)). Public bodies and listed regulated data are excluded (646A.572(2)).
- Network connection metadata that MineDefender records (IP addresses, domain names, device identifiers, timestamps tied to a household account) is 'personal data' under the act's 'linked or reasonably linkable' definition (646A.570(13)); this is an inference from the definition, not a ruling.

## Lawful bases and consent

- The act has no list of lawful bases: processing is allowed by default, subject to notice, purpose limits, opt-out rights and consent for specific cases (646A.578).
- Consent is an affirmative act that clearly communicates freely given, specific, informed and unambiguous assent (646A.570(6)).
- Consent is required for sensitive data (646A.578(2)(b)) and for purposes not reasonably necessary for and compatible with the specified purposes (646A.578(2)(a)).
- The controller must provide a means to revoke consent that is at least as easy as giving it, and must stop processing 'not later than 15 days after receiving the revocation' (646A.578(1)(d)).

## Rights of the individual

- Confirmation and categories of data; at the controller's option a list of specific third parties to which the consumer's data, or any personal data, was disclosed; a copy of all the consumer's personal data (646A.574(1)(a)).
- Correction; deletion, including data obtained from other sources and derived data; opt-out of targeted advertising, sale and significant profiling (646A.574(1)(b)-(d)).
- The copy must be portable and, where technically feasible, readily usable (646A.574(2)).
- Response within 45 days, extendable by 45 days (646A.576(5)(a)); one free request per 12 months (646A.576(5)(c)).
- Opt-out requests must be honored without authentication, unless the controller has a documented good-faith belief of fraud (646A.576(5)(e)).
- Appeals must be decided within 45 days in writing (646A.576(6)(d)).
- The controller must let a consumer or agent 'send a signal' indicating the opt-out from sale or targeted advertising through a platform, technology or mechanism (646A.578(5)(c)); this is the universal opt-out signal duty and covers Global Privacy Control style signals. An agent may also be designated by browser setting or global device setting (646A.576(4)).

## Security and breach notification

- Controllers must apply to personal data the same safeguards that ORS 646A.622 requires for personal information (646A.578(1)(c)).
- Breach: a covered entity must notify consumers 'in the most expeditious manner possible, without unreasonable delay, but not later than 45 days after discovering or receiving notification of the breach' (646A.604(3)(a)); the Attorney General is notified where more than 250 consumers are affected (646A.604). Only the opening subsections were read.

## Cross-border transfers and data localization

- The act contains no rule on transfers outside the state or the United States and no data localization duty; none was found by keyword search of the saved text.
- Disclosure to a processor requires a contract with the controller (646A.581).

## Retention and deletion

- Collection limited to what is adequate, relevant and reasonably necessary for the purposes specified in the notice (646A.578(1)(b)). No fixed retention period.
- Deletion extends to data from other sources and derived data (646A.574(1)(c)); for data from other sources a suppression record or an opt-out from all non-exempt processing is enough (646A.576(7)).

## Governance duties (officer, registration, records, impact assessments)

- No data protection officer. Controllers do not register; a data broker must register with the Department of Consumer and Business Services (ORS 646A.593; details not read).
- Privacy notice must list categories of data including sensitive data, purposes, rights and appeal, categories shared, categories of third parties in enough detail to understand what kind of entity each is, a monitored contact e-mail address, the controller's registered and assumed business names, and any targeted advertising or profiling with the opt-out procedure (646A.578(4)).
- Data protection assessments for processing with heightened risk (646A.586); processor contracts (646A.581).

## Children and sensitive data

- A child is under 13 (646A.570(5)); sensitive data of a known child must be processed under COPPA (646A.578(2)(b)).
- No targeted advertising or significant profiling where the controller knows or willfully disregards that the consumer is under 16 (646A.578(2)(c)).
- A controller may not sell personal data of a consumer under 16, and may not sell personal data that 'accurately identifies within a radius of 1,750 feet a consumer's present or past location, or the present or past location of a device' linked to a consumer (646A.578(2)(d)). These are bans, with no consent exception in the text.
- Sensitive data includes that precise location category (646A.570(18)(a)(C)).

## Penalties and enforcement

- Attorney General only; civil penalty of not more than USD 7,500 per violation, injunction, attorney fees; five-year limitation period (646A.589(4), (5)).
- The general 30-day cure notice applies after 2026-01-01 only to certain public broadcasters, and that provision is repealed on 2026-07-01 (2025 c.417 sections 5 and 6, note under 646A.589). There is no cure period for other controllers today.
- No private right of action (646A.589(7)).

## What MineDefender must build

- A counter of Oregon consumers, households and devices per calendar year and of the revenue share from data sales (646A.572(1)(a), 646A.570(13)).
- A hard block on selling precise location data (1,750 feet) and on selling any data of a household member known to be under 16, whatever the customer selects (646A.578(2)(d)).
- Request handling: full copy of all personal data, correction, deletion including derived data, within 45 days; one free request per 12 months (646A.574, 646A.576(5)).
- Opt-out without login or identity proof, plus detection of opt-out preference signals such as Global Privacy Control (646A.576(5)(e), 646A.578(5)(c)).
- A record of every third party that received a customer's data, so the list of specific third parties can be produced (646A.574(1)(a)(B)).
- Consent revocation that takes effect within 15 days (646A.578(1)(d)).
- Opt-in consent with proof for sensitive data (646A.578(2)(b)).
- A privacy notice with the nine items of 646A.578(4), including a monitored e-mail address and all business names.
- Appeal decisions within 45 days (646A.576(6)(d)).
- Breach detection and a 45-day notification clock; Attorney General notice above 250 consumers (646A.604).
- Data protection assessments for sale and sensitive data (646A.586).

## Open points and uncertainty

- In-force dates are from memory.
- The exclusions from 'sale' in 646A.570(17)(b) were not read, so it is not established whether a customer-directed sale is excluded in Oregon.
- The data broker section (646A.593) was located but not read; MineDefender has a direct relationship with its customers and is probably not a data broker, but buyers may be.
- Whether the saved edition already includes any 2026 session changes was not checked.
