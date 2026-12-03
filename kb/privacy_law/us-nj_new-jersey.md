---
type: PrivacyLaw
title: "New Jersey (US): Data Privacy Act and 2026 data broker and data collector law"
description: "Comprehensive state privacy law, P.L.2023 c.266 (N.J.S.A. 56:8-166.4 et seq.), in force since 2025-01-15; P.L.2026 c.25 adds a ban on selling sensitive data and a paid registry for data brokers and data collectors; enforced by the Attorney General and the Division of Consumer Affairs."
jurisdiction: "New Jersey (United States)"
code: us-nj
region: Americas
status: comprehensive
law_name: "New Jersey Data Privacy Act, P.L.2023, c.266 (N.J.S.A. 56:8-166.4 to 56:8-166.19); P.L.2026, c.25 (N.J.S.A. 56:8-166.20 to 56:8-166.24)"
in_force: "2025-01-15"
regulator: "New Jersey Attorney General; Division of Consumer Affairs, Department of Law and Public Safety"
gdpr_relation: none
official_source: "https://pub.njleg.gov/Bills/2022/PL23/266_.PDF"
saved_text: [docs/privacy_law/us-nj/us-nj_pl2023-c266_en.pdf, docs/privacy_law/us-nj/us-nj_pl2026-c25-a5328_en.pdf]
read_depth: targeted
breach_notice_regulator: "not in these acts; separate statute N.J.S.A. 56:8-163 (not saved, unverified here)"
breach_notice_individuals: "not in these acts; separate statute N.J.S.A. 56:8-163 (not saved, unverified here)"
access_request_deadline: "45 days, one 45-day extension (C.56:8-166.7)"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "13 (COPPA, C.56:8-166.12 a.(4)); consent for targeted advertising, sale or profiling at 13 to 16 (C.56:8-166.12 a.(8))"
dpo_required: "no (no provision in the act)"
registration_required: "conditional (data brokers and data collectors that sell or license personal data, C.56:8-166.20)"
data_localization: "none: no localization provision in the act"
cross_border_rule: "none: the act does not restrict transfers out of the state or the United States"
extraterritorial: yes
max_penalty: "USD 50,000 per record of sensitive data sold (C.56:8-166.23); USD 2,500 per day for failure to register (C.56:8-166.21); other violations under the Consumer Fraud Act (C.56:8-166.17)"
tags: [privacy-law, us-nj, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# New Jersey (US): Data Privacy Act and 2026 data broker and data collector law

Back to the [privacy law index](README.md). Federal law and the overall United States picture are in the [United States note](us_united-states.md); all states are listed in the [state coverage table](us-states_coverage.md). This note is a research summary, not legal advice.

## Status and authoritative source

- Status: comprehensive. P.L.2023, c.266, 'Approved January 16, 2024', effective 'on the 365th day following the date of enactment' (section 17), which is 2025-01-15.
- P.L.2026, c.25 (Assembly Bill 5328), 'Approved June 30, 2026', took effect immediately, 'except that subsection b. of section 2 of this act shall remain inoperative for 270 days' (section 8); that subsection is the public registry, which therefore starts about 2027-03-27.
- Regulator: the Attorney General has sole and exclusive enforcement authority (C.56:8-166.19); the Director of the Division of Consumer Affairs makes rules (C.56:8-166.18; P.L.2026, c.25 section 7).
- Regulations: the Division was reported to have proposed rules (N.J.A.C. 13:45L) in 2025; whether they were adopted was not verified and no regulation text was saved.
- Authoritative source: New Jersey Legislature chapter laws, https://pub.njleg.gov/Bills/2022/PL23/266_.PDF and https://pub.njleg.gov/Bills/2026/PL26/25_.PDF . The copies were saved from Internet Archive raw captures of those official URLs (2026-06-17 and 2026-10-12) because the official host could not be reached from this network; marked `source_kind: mirror`. The 2023 chapter law does not show the 2026 amendment to C.56:8-166.12, which is in the 2026 file.
- Read depth: targeted (c.266 sections 2, 3, 4, 9, 14 to 17; c.25 sections 1, 2, 4 to 8).

## Who and what the law covers

- The 2023 act applies to controllers that conduct business in New Jersey or target its residents and that in a calendar year control or process personal data of at least 100,000 consumers (not counting payment-only data), or of at least 25,000 consumers while the controller 'derives revenue, or receives a discount on the price of any goods or services, from the sale of personal data' (C.56:8-166.5).
- MineDefender is a small company: the 2023 act does NOT cover it until 100,000 New Jersey consumers, or 25,000 if it earns anything from selling personal data. No exemption for nonprofit organizations was found by keyword search.
- The 2026 rules reach everyone: the duty to 'not sell sensitive data … shall apply to all individuals or legal entities regardless of the number of consumers whose data the individual or entity controls or processes' (C.56:8-166.12 a.(6) as amended).
- 'Data broker': a person that knowingly collects or purchases personal data of a consumer with whom it has no direct relationship and sells or licenses it to a third party. 'Data collector': a business that knowingly collects 'the personal data of a consumer with whom the data collector has a direct relationship' and sells or licenses 'such personal data to a data broker' (C.56:8-166.20). A customer or subscriber relationship is a direct relationship.
- In the 2023 act 'sale' is sharing, disclosing or transferring personal data 'for monetary or other valuable consideration by the controller to a third party', excluding among others disclosure to provide a product or 'service requested by the consumer' (C.56:8-166.4). In the 2026 act 'sale' is 'sharing, disclosing, or transferring personal data for monetary or other valuable consideration' with no exclusions listed in the definition (C.56:8-166.20).
- Network connection metadata that MineDefender records (IP addresses, domain names, device identifiers, timestamps tied to a household account) is 'personal data' under the act's 'linked or reasonably linkable' definition (C.56:8-166.4); this is an inference from the definition, not a ruling.

## Lawful bases and consent

- The act has no list of lawful bases: processing is allowed by default, subject to notice, purpose limits, opt-out rights and consent for specific cases (C.56:8-166.12).
- Consent is required for sensitive data (C.56:8-166.12 a.(4)).
- Revocation must be as easy as giving consent and processing must stop 'not later than 15 days after the receipt of such request' (C.56:8-166.12 a.(7), formerly (6)).

## Rights of the individual

- Confirm and access, correct, delete, portable copy, opt out of targeted advertising, sale and significant profiling (C.56:8-166.10).
- Response to a verified request within 45 days, extendable by 45 days; a refusal within 45 days; appeal decided 'not later than 45 days after receipt' (C.56:8-166.7).
- Beginning 'not later than six months following the effective date' (about 2025-07-15), a controller that processes data for targeted advertising or sale must allow opt-out 'through a user-selected universal opt-out mechanism' (C.56:8-166.11 b.); the Division may adopt technical specifications for such mechanisms (C.56:8-166.11).

## Security and breach notification

- Reasonable administrative, technical and physical security practices, including securing data 'during both storage and use' (C.56:8-166.12 a.(3)).
- Breach notification is in N.J.S.A. 56:8-163 (from memory; that statute was not saved or read for this note).

## Cross-border transfers and data localization

- The act contains no rule on transfers outside the state or the United States and no data localization duty; none was found by keyword search of the saved text.
- Disclosure to a processor requires a contract with the controller (P.L.2023, c.266, processor sections, not read).

## Retention and deletion

- Collection limited to what is adequate, relevant and reasonably necessary; the express purposes must be specified (C.56:8-166.12 a.(1), a.(9)). No fixed retention period.

## Governance duties (officer, registration, records, impact assessments)

- No data protection officer.
- Privacy notice items include categories of third parties, how to exercise rights and appeal, how material changes are notified, and an active e-mail address or online contact (C.56:8-166.6 a.).
- Data protection assessments before processing with heightened risk, available to the Division on request (C.56:8-166.12 a.(10), b.).
- Registration: 'Each data broker and data collector engaged in selling or licensing personal data of New Jersey consumers shall annually register with the division' and pay a fee, starting at USD 5,000 for 100,000 consumers or fewer and rising to USD 1,500,000 above 4.5 million consumers (C.56:8-166.20 c.).
- The registration filing lists opt-out and deletion options, purchaser credentialing, breach history, practices for persons under 18, and the processors used (C.56:8-166.20 d.).

## Children and sensitive data

- Consent is required for targeted advertising, sale or significant profiling where the consumer is known to be at least 13 but younger than 17 (C.56:8-166.12 a.(8)).
- Sensitive data in the 2026 act: racial or ethnic origin, religious beliefs, mental or physical health condition, treatment or diagnosis, financial account credentials, sex life or sexual orientation, citizenship or immigration status, transgender or non-binary status, genetic or biometric data, data of a known child, precise geolocation (C.56:8-166.20).
- A controller shall 'not sell sensitive data', with no consent exception in the text (C.56:8-166.12 a.(6)); data brokers and data collectors are separately barred from selling or licensing it (C.56:8-166.22).

## Penalties and enforcement

- A violation of the 2023 act is an unlawful practice under the Consumer Fraud Act, P.L.1960, c.39 (C.56:8-166.17 a.); the amounts are in that act and were not read.
- The 30-day cure notice applied only 'until the first day of the 18th month next following the effective date' (C.56:8-166.17 b.), which has passed (mid-2026).
- Selling, offering for sale or licensing sensitive data: 'a civil penalty of $50,000 for each record' (C.56:8-166.23). Failure to register or pay: the unpaid fees plus USD 2,500 for each day (C.56:8-166.21).
- No private right of action under the 2023 act (C.56:8-166.19).

## What MineDefender must build

- A hard block, effective now and for every New Jersey resident regardless of company size, on selling or licensing sensitive data: health, religion, sexual orientation, immigration status, financial credentials, children's data and precise geolocation, including inferences from browsing destinations (C.56:8-166.12 a.(6), C.56:8-166.20, C.56:8-166.23).
- A legal gate before the marketplace opens to New Jersey customers: if MineDefender itself passes customer data to buyers that are data brokers, it may be a 'data collector' that must register yearly and pay at least USD 5,000 (C.56:8-166.20). Design options to test with counsel: the customer contracts with the buyer directly, or sales to data brokers are disabled for New Jersey.
- A buyer classification field (is the buyer a data broker; is it registered in New Jersey) recorded for every sale (C.56:8-166.20).
- A counter of New Jersey consumers and of any revenue or discount obtained from data sales (C.56:8-166.5).
- When covered by the 2023 act: verified-request handling in 45 days, appeals in 45 days (C.56:8-166.7), universal opt-out mechanism support (C.56:8-166.11 b.), consent with proof for sensitive data and revocation within 15 days (C.56:8-166.12), privacy notice items (C.56:8-166.6), data protection assessments (C.56:8-166.12 a.(10)).

## Open points and uncertainty

- Whether a sale made at the customer's own instruction makes MineDefender a 'data collector' is the main unresolved question for this state; the 2026 definition of sale has no consumer-direction exclusion.
- Secondary sources disagree on whether registration fees are due before the registry opens in 2027; the act says only that the registry subsection is inoperative for 270 days.
- Subsection e. of C.56:8-166.20 lists cases in which a person is not treated as a data broker or collector; it was not read in full.
- The status of the Division's regulations and the Consumer Fraud Act penalty amounts are not verified.
