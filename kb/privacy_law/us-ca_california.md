---
type: PrivacyLaw
title: "California: CCPA/CPRA, Delete Act, CalOPPA"
description: "Comprehensive: California Consumer Privacy Act of 2018 as amended by the CPRA (Civ. Code 1798.100-1798.199.100), in force since 2020-01-01 (CPRA amendments 2023-01-01), with the Delete Act data broker registry; enforced by the California Privacy Protection Agency and the Attorney General."
jurisdiction: "United States - California"
code: us-ca
region: Americas
status: comprehensive
law_name: "California Consumer Privacy Act of 2018 as amended by the California Privacy Rights Act of 2020 (Cal. Civ. Code 1798.100 et seq.); CCPA Regulations (11 CCR 7000 et seq.); Delete Act / data broker registration (Cal. Civ. Code 1798.99.80-1798.99.89; 11 CCR 7600 et seq.); CalOPPA (Bus. & Prof. Code 22575-22579); breach statute (Civ. Code 1798.82)"
in_force: "2020-01-01"
regulator: "California Privacy Protection Agency (CPPA, now branded CalPrivacy) and the California Attorney General"
gdpr_relation: none
official_source: "https://cppa.ca.gov/regulations/ (agency copies of statute and regulations); https://leginfo.legislature.ca.gov (official code, blocks scripted download)"
saved_text: [docs/privacy_law/us-ca/us-ca_ccpa-statute-eff-20260101_en.pdf, docs/privacy_law/us-ca/us-ca_cppa-regulations-11ccr7000-eff-20260101_en.pdf, docs/privacy_law/us-ca/us-ca_delete-act-statute-eff-20260101_en.pdf, docs/privacy_law/us-ca/us-ca_data-broker-drop-regulations_en.pdf, docs/privacy_law/us-ca/us-ca_ccpa-cpi-thresholds_en.html]
read_depth: targeted
breach_notice_regulator: "Attorney General when more than 500 California residents are notified (Civ. Code 1798.82(f)); text not saved, deadline unverified"
breach_notice_individuals: "most expedient time possible and without unreasonable delay (Civ. Code 1798.82(a)); text not saved, a 2025 amendment adding a 30-day limit is unverified"
access_request_deadline: "45 days, extendable once by 45 days (Civ. Code 1798.130(a)(2))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "16 for sale or sharing (opt-in by the consumer aged 13-15, by the parent under 13) (Civ. Code 1798.120(c))"
dpo_required: "no"
registration_required: "conditional: data brokers register annually by 31 January and pay a fee (Civ. Code 1798.99.82(a); 11 CCR 7600)"
data_localization: "none: no localisation rule"
cross_border_rule: "No transfer restriction in the CCPA; data brokers must disclose in registration whether they sold or shared data to a foreign actor (Civ. Code 1798.99.82)"
extraterritorial: yes
max_penalty: "$2,663 per violation, $7,988 per intentional violation or violation involving a consumer under 16 (Civ. Code 1798.155(a), 1798.199.90(a), as CPI-adjusted from 2025-01-01); Delete Act $200 per day and $200 per deletion request per day (Civ. Code 1798.99.82, 1798.99.86)"
tags: [privacy-law, us-ca, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# California: CCPA/CPRA, Delete Act, CalOPPA

Back to the [privacy law index](README.md). Federal statutes that apply alongside are in the [United States federal note](us_united-states.md).

This note is a research summary of statute text. It is not legal advice.

## Status and authoritative source

- **Status: comprehensive.** The California Consumer Privacy Act of 2018 took effect 2020-01-01; Proposition 24 (CPRA) amended it with effect from 2023-01-01 and created the California Privacy Protection Agency.
- **Text saved.** The agency's own consolidated copies, each labelled "effective 01/01/2026": the CCPA statute ("AB 137, AB 566 update"), the CCPA regulations (11 CCR 7000 et seq.), the Delete Act statute ("SB 361 update") and the data broker and DROP regulations (11 CCR 7600 et seq.). The agency's page of CPI-adjusted dollar amounts was saved as HTML.
- **Not saved.** The Legislature's code site (leginfo.legislature.ca.gov) answers scripted requests with a Cloudflare challenge (HTTP 403). CalOPPA (Bus. & Prof. Code 22575-22579) and the breach statute (Civ. Code 1798.82, with 1798.81.5) could therefore not be downloaded. Statements about those two laws below are from general knowledge, are marked as such, and must be checked against the official text at the URLs in the manifest.
- **2025-2026 changes found.** Regulations on cybersecurity audits, risk assessments and automated decision-making technology (ADMT), approved September 2025, are in the saved regulations text. AB 566 added Civ. Code 1798.136 (browser opt-out signal), operative 2027-01-01 (Civ. Code 1798.136(f)). The DROP deletion platform is live and data brokers must use it from 2026-08-01 (Civ. Code 1798.99.86(c)). The agency's site lists a further proposed rulemaking, "Data Broker Updates and DROP Audit Regulations", with comments open 2026-11-13 to 2027-01-06; it is not in effect.

## Who and what the law covers

- **"Business"** means a for-profit entity doing business in California that meets one or more of: annual gross revenue above $25,000,000 (adjusted to $26,625,000 from 2025-01-01); alone or in combination, annually buys, sells or shares the personal information of 100,000 or more consumers or households; or derives 50 percent or more of annual revenue from selling or sharing consumers' personal information (Civ. Code 1798.140(d)(1); CPPA CPI adjustment page).
- **Would MineDefender be covered?** A small company under $26.6 million revenue and under 100,000 California consumers or households is not a "business" on the first two tests. The third test is the risk: if half or more of MineDefender's revenue comes from commissions on sales of customers' personal information, it may be a "business" at any size. This turns on whether those transactions are "selling" by MineDefender; see the open points.
- **"Personal information"** includes information that "could reasonably be linked, directly or indirectly, with a particular consumer or household", and expressly lists "Internet or other electronic network activity information" (Civ. Code 1798.140(v)(1)(F)). Household-level network metadata is personal information.
- **"Household"** is a group of consumers who cohabitate at the same address and share a device or service (Civ. Code 1798.140(q)).
- **"Sell"** covers disclosing personal information to a third party "for monetary or other valuable consideration"; it excludes the case where "a consumer uses or directs the business to intentionally" disclose personal information or interact with a third party (Civ. Code 1798.140(ad)).
- **"Share"** means disclosure for cross-context behavioral advertising, with the same consumer-direction exclusion (Civ. Code 1798.140(ah)).
- **Delete Act "data broker"**: "a business that knowingly collects and sells to third parties the personal information of a consumer with whom the business does not have a direct relationship" (Civ. Code 1798.99.80(c)). The regulations add that collecting information directly is not enough: "the consumer must intend to interact with the business", and a business is a data broker "as to personal information it sells about the consumer that it collected outside of a 'first party' interaction" (11 CCR 7601(d)). Other household members and guests whose traffic the box records have not chosen to interact with MineDefender.
- **CalOPPA** (not saved; from general knowledge): applies to any operator of a commercial website or online service that collects personally identifiable information from California residents, with no size threshold, so it applies to MineDefender from the first California customer.

## Lawful bases and consent

- The CCPA is an opt-out law for adults. Collection and use must be "reasonably necessary and proportionate" to the disclosed purposes (Civ. Code 1798.100(c); 11 CCR 7002).
- **Notice at collection** must state categories, purposes, whether information is sold or shared, and the retention period for each category (Civ. Code 1798.100(a); 11 CCR 7012).
- **"Consent"** means a "freely given, specific, informed, and unambiguous indication" of wishes; acceptance of general terms, or agreement obtained through dark patterns, is not consent (Civ. Code 1798.140(h); 11 CCR 7004).
- **Paying consumers for data is expressly allowed**: "A business may offer financial incentives, including payments to consumers as compensation, for the collection of personal information, the sale or sharing of personal information, or the retention of personal information" (Civ. Code 1798.125(b)(1)). Entry requires prior opt-in consent that describes the material terms and can be revoked at any time (Civ. Code 1798.125(b)(3)); a Notice of Financial Incentive and a good-faith valuation of the data are required (11 CCR 7016, 7081); the practice must not be "unjust, unreasonable, coercive, or usurious" (Civ. Code 1798.125(b)(4)).
- After a consumer refuses or opts out, the business must wait at least 12 months before asking again (Civ. Code 1798.135(c)(4)).

## Rights of the individual

- Delete (Civ. Code 1798.105), correct (1798.106), know and access specific pieces (1798.110), know what is sold or shared and to whom (1798.115), opt out of sale or sharing (1798.120), limit use and disclosure of sensitive personal information (1798.121), no retaliation (1798.125(a)).
- Response within 45 days, extendable once by 45 days with notice (Civ. Code 1798.130(a)(2)). Access must be delivered in a portable, readily usable format that lets the consumer transmit it to another entity (Civ. Code 1798.130(a)(3)(B)(iii)).
- Opt-out and limit requests must be honoured as soon as feasibly possible and no later than 15 business days (11 CCR 7026, 7027).
- A business that sells or shares must offer a "Do Not Sell or Share My Personal Information" link, or instead honour opt-out preference signals in a frictionless manner (Civ. Code 1798.135(a), (b)).
- **Opt-out preference signal (Global Privacy Control).** A business must treat a qualifying signal as a valid request to opt out of sale and sharing for that browser or device and any linked consumer profile (11 CCR 7025). From 2027-01-01 every browser must be able to send such a signal (Civ. Code 1798.136(a), (f)).
- Requests can be made through an authorized agent (11 CCR 7063), and identity verification rules apply (11 CCR 7060-7062).
- ADMT: pre-use notice, opt-out and access rights for automated decision-making used for significant decisions, with compliance required by 2027-01-01 for existing uses (11 CCR 7200 et seq., 7220-7222).

## Security and breach notification

- A business must "implement reasonable security procedures and practices appropriate to the nature of the personal information" (Civ. Code 1798.100(e)).
- **Private right of action for breaches.** A consumer whose "nonencrypted and nonredacted personal information" is stolen because of a failure to maintain reasonable security may sue for $107 to $799 per consumer per incident (CPI-adjusted) or actual damages (Civ. Code 1798.150(a)(1); CPPA CPI adjustment page). A 30-day cure notice applies to statutory damages claims (Civ. Code 1798.150(b)).
- **Cybersecurity audits** are required of businesses whose processing presents significant risk, defined by the 50 percent revenue test or by processing personal information of 250,000 or more consumers or households or sensitive personal information of 50,000 or more consumers above the revenue threshold, with first reports due from 2028-04-01 depending on revenue (11 CCR 7120, 7121).
- **Breach statute (Civ. Code 1798.82; not saved, from general knowledge, unverified).** Any person or business that owns or licenses computerized data including defined "personal information" of California residents must notify affected residents of a breach of unencrypted data in the most expedient time possible and without unreasonable delay, in a prescribed format, and must send a sample notice to the Attorney General when more than 500 residents are notified. A 2025 amendment (SB 446) is reported to set a 30-calendar-day outer limit for consumer notice and 15 days for the Attorney General copy from 2026-01-01; this was not verified against the official text. The statute has no size threshold. Its "personal information" definition is a list (name plus identifiers such as Social Security number, financial account, medical, biometric, or a username or email with password), so account credentials are covered while bare connection metadata generally is not.

## Cross-border transfers and data localization

- The CCPA has no cross-border transfer rule and no localisation duty.
- A registered data broker must state whether it has "shared or sold consumers' data to a foreign actor", meaning a foreign adversary country's government or an entity based there, in the preceding year (Civ. Code 1798.99.82).
- Federal export limits apply: see the [United States federal note](us_united-states.md).

## Retention and deletion

- A business "shall not retain a consumer's personal information or sensitive personal information for each disclosed purpose for which the personal information was collected for longer than is reasonably necessary for that disclosed purpose", and must disclose the retention period or criteria at collection (Civ. Code 1798.100(a)(3)).
- Deletion requests must be passed on to service providers, contractors and third parties to whom the information was sold or shared, unless impossible or disproportionate (Civ. Code 1798.105(c)).
- **DROP (Delete Request and Opt-out Platform).** From 2026-08-01 each data broker must access the platform at least once every 45 days, delete the personal information of every consumer who has made a request within 45 days, and keep deleting newly collected data about that consumer (Civ. Code 1798.99.86(c)). From 2028-01-01, and every three years, a data broker must undergo an independent audit (Civ. Code 1798.99.86(e)).

## Governance duties (officer, registration, records, impact assessments)

- **Data broker registration.** On or before 31 January following each year in which a business met the data broker definition, it must register with the agency, pay the fee and provide detailed disclosures (Civ. Code 1798.99.82(a)). The fee is $6,000 plus a payment processing charge (11 CCR 7600(a)). Failure to register costs $200 per day; failure to delete costs $200 per deletion request per day (Civ. Code 1798.99.82, 1798.99.86).
- **Contracts.** A business that sells or shares personal information, or discloses it to a service provider or contractor, must have a contract limiting use to specified purposes and granting audit and remediation rights (Civ. Code 1798.100(d); 11 CCR 7051, 7053).
- **Risk assessments** are required before processing that presents significant risk; "Selling or sharing personal information" is the first listed trigger (11 CCR 7150(b)(1)). Assessments for activities already under way must be completed by 2027-12-31 and summary information submitted to the agency by 2028-04-01 (11 CCR 7155, 7157).
- **Record-keeping** of consumer requests for 24 months and staff training (11 CCR 7100, 7101).
- **Privacy policy** updated at least every 12 months (Civ. Code 1798.130(a)(5); 11 CCR 7011).
- **CalOPPA (not saved; from general knowledge).** A conspicuously posted privacy policy naming the categories collected, the third parties with whom data is shared, how the operator responds to "Do Not Track" signals, and its effective date.
- No data protection officer requirement.

## Children and sensitive data

- No sale or sharing of the personal information of a consumer the business has actual knowledge is under 16 without opt-in: by the consumer aged 13 to 15, by a parent or guardian under 13; willful disregard of age counts as actual knowledge (Civ. Code 1798.120(c), (d); 11 CCR 7070-7072).
- "Sensitive personal information" includes government identifiers, account log-in with password, precise geolocation, racial or ethnic origin, religious beliefs, union membership, contents of mail, email and text messages unless the business is the intended recipient, genetic, biometric, health, sex life and sexual orientation data (Civ. Code 1798.140(ae)). Connection metadata is not listed as such, but inferences drawn from it about health, religion or sexual orientation would be.
- The consumer may limit use of sensitive personal information to what is necessary to provide the service (Civ. Code 1798.121).

## Penalties and enforcement

- Administrative fines by the agency and civil penalties sought by the Attorney General: up to $2,663 per violation and $7,988 per intentional violation or violation involving a consumer under 16, as adjusted from 2025-01-01 (Civ. Code 1798.155(a), 1798.199.90(a); CPPA CPI adjustment page). Amounts are re-adjusted every odd-numbered year (Civ. Code 1798.199.95(d)), so a 2027 adjustment should be expected.
- **Cure period.** There is no mandatory cure period for agency or Attorney General enforcement; the 30-day cure applies only to private statutory damages claims (Civ. Code 1798.150(b)).
- **Private right of action** only for data breaches (Civ. Code 1798.150(a)); none for other CCPA violations (Civ. Code 1798.150(c)).
- The agency may audit businesses and investigate sworn complaints (11 CCR 7300-7304).

## What MineDefender must build

- Post a privacy policy from the first California customer that lists data categories, third parties and Do Not Track handling, with an effective date (Bus. & Prof. Code 22575; not saved, from general knowledge).
- Count California consumers and households, revenue, and the share of revenue attributable to data sales every year, and alert when any "business" threshold is approached (Civ. Code 1798.140(d)(1)).
- Show a notice at or before collection stating categories, purposes, sale or sharing, and a retention period per category (Civ. Code 1798.100(a); 11 CCR 7012).
- Implement request handling for access, deletion, correction and "know what was sold and to whom", with a 45-day clock, one 45-day extension, identity verification and authorized-agent support (Civ. Code 1798.105, 1798.106, 1798.110, 1798.115, 1798.130(a)(2); 11 CCR 7060-7063).
- Export a customer's data in a portable, machine-readable format (Civ. Code 1798.130(a)(3)(B)(iii)).
- Record, per sale, that the customer directed MineDefender to disclose that data to that named buyer, because a disclosure the consumer "uses or directs the business to intentionally" make is excluded from "sell" (Civ. Code 1798.140(ad)(2)(A)).
- Treat the data marketplace as a financial incentive programme: opt-in consent with material terms, a Notice of Financial Incentive, a documented method for valuing the data, and withdrawal at any time (Civ. Code 1798.125(b); 11 CCR 7016, 7081).
- Detect the Global Privacy Control header on web properties and apply it as an opt-out of sale and sharing for that browser, device and any known account (11 CCR 7025; Civ. Code 1798.135(b)).
- Stop any sale or sharing within 15 business days of an opt-out and notify the buyers concerned (11 CCR 7026).
- Do not re-prompt a customer who declined to join the data-sale programme, or who opted out of sale, for at least 12 months (Civ. Code 1798.125(b)(3), 1798.135(c)(4)).
- Exclude from any sale the data of household members under 16 unless the required opt-in exists, which in practice means per-device exclusion controls and an age attestation by the account holder (Civ. Code 1798.120(c), (d)).
- Exclude or separately consent the traffic of non-account-holders (other residents, guests), since selling data collected outside a first-party interaction can make the seller a data broker (Civ. Code 1798.99.80(c); 11 CCR 7601(d)).
- If the data broker definition is met in any year, register by 31 January, pay the fee, and from 2026-08-01 poll DROP at least every 45 days and delete matched consumers' data within 45 days (Civ. Code 1798.99.82(a), 1798.99.86(c); 11 CCR 7600).
- Sign contracts with every data buyer limiting use to stated purposes and requiring CCPA-level protection, and with every processor as a service provider (Civ. Code 1798.100(d); 11 CCR 7051, 7053).
- Propagate deletion requests to buyers and processors (Civ. Code 1798.105(c)).
- Enforce a retention schedule per data category and delete on expiry (Civ. Code 1798.100(a)(3)).
- Encrypt stored personal information and credentials, since the private right of action attaches only to "nonencrypted and nonredacted" data (Civ. Code 1798.150(a)(1)).
- Run a breach process able to notify California residents and, above 500 residents, the Attorney General, within the statutory time (Civ. Code 1798.82; not saved, deadline unverified).
- Write a risk assessment before starting to sell or share personal information, if MineDefender is a "business" (11 CCR 7150(b)(1), 7152).
- Keep a 24-month log of consumer requests and responses (11 CCR 7101).

## Open points and uncertainty

- **CalOPPA and Civ. Code 1798.82 were not downloaded** (official site blocks scripts). Everything said about them is from general knowledge; the 30-day breach deadline attributed to SB 446 (2025) is unverified.
- **Is MineDefender the seller?** If the customer sells and MineDefender merely transmits at the customer's direction, Civ. Code 1798.140(ad)(2)(A) suggests no "sale" by MineDefender, which also keeps it away from the 50 percent revenue test and the data broker definition. If MineDefender takes title to or aggregates the data and resells it, all three apply. The statute does not address a commission-based marketplace; this needs counsel.
- **Non-account-holders.** The exclusion for consumer-directed disclosure covers the consumer who gives the direction. Whether an account holder can direct disclosure of other household members' data is not addressed; the CCPA's "household" concept and 11 CCR 7601(d) point toward caution.
- **Dollar amounts** are the 2025 adjustment; the next adjustment is due 2027-01-01.
- **California Invasion of Privacy Act** (Penal Code 631, 638.51) carries private rights of action and has been used against tracking technology; it was not saved or analysed here and is relevant to a device that records routing and addressing information.
- **Read depth.** The CCPA statute and regulations were read by targeted search, not in full; subdivision letters for definitions were checked against the saved text for (d), (h), (q), (v), (ad), (ae), (ah) only.
- **Proposed DROP audit regulations** (comment period to 2027-01-06) may change data broker duties.
