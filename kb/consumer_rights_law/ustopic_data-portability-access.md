---
type: ConsumerRightsTopic
title: "United States: getting and moving your own data"
description: "Sector laws give a right to an electronic copy of bank and health records and to send it to someone else; the bank rule (CFPB section 1033) is on the books but stayed in court and being rewritten, while the health rules are in force."
jurisdiction: "United States"
code: us
topic: data-portability-access
laws:
  - { name: "Dodd-Frank Act section 1033 (consumer rights to access information)", citation: "12 U.S.C. 5533", in_force: "yes", url: "https://www.law.cornell.edu/uscode/text/12/5533", url_status: opened, source_kind: mirror }
  - { name: "CFPB Personal Financial Data Rights rule", citation: "12 CFR Part 1033; 89 FR 90989 (18 November 2024)", in_force: "partly", url: "https://www.ecfr.gov/current/title-12/chapter-X/part-1033", url_status: opened, source_kind: official }
  - { name: "CFPB Personal Financial Data Rights Reconsideration (advance notice)", citation: "FR Doc. 2025-16139 (22 August 2025)", in_force: "no", url: "https://www.federalregister.gov/documents/2025/08/22/2025-16139/personal-financial-data-rights-reconsideration", url_status: opened, source_kind: official }
  - { name: "CFPB compliance page for the Personal Financial Data Rights rule (court stay notice)", citation: "Forcht Bank, N.A. v. CFPB, No. 5:24-cv-304 (E.D. Ky.)", in_force: "yes", url: "https://www.consumerfinance.gov/compliance/compliance-resources/other-applicable-requirements/personal-financial-data-rights/", url_status: blocked, source_kind: official }
  - { name: "HIPAA right of access", citation: "45 CFR 164.524", in_force: "yes", url: "https://www.ecfr.gov/current/title-45/subtitle-A/subchapter-C/part-164/subpart-E/section-164.524", url_status: opened, source_kind: official }
  - { name: "21st Century Cures Act, information blocking", citation: "42 U.S.C. 300jj-52", in_force: "yes", url: "https://www.law.cornell.edu/uscode/text/42/300jj-52", url_status: opened, source_kind: mirror }
  - { name: "Information Blocking regulations", citation: "45 CFR Part 171", in_force: "yes", url: "https://www.ecfr.gov/current/title-45/subtitle-A/subchapter-D/part-171", url_status: opened, source_kind: official }
  - { name: "Fair Credit Reporting Act, disclosures to consumers", citation: "15 U.S.C. 1681g", in_force: "yes", url: "https://www.law.cornell.edu/uscode/text/15/1681g", url_status: opened, source_kind: mirror }
confidence: medium
tags: [consumer-rights, us, data-portability-access]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# United States: getting and moving your own data

Back to the [consumer-rights law index](README.md) and the [United States note](us_united-states.md).

Research, not legal advice. Unless marked otherwise, each provision was read today at the linked source.

## What the law is

The United States has no general right to data portability. The rights are sectoral:

- **Bank and card data.** [Section 1033 of the Dodd-Frank Act, 12 U.S.C. 5533](https://www.law.cornell.edu/uscode/text/12/5533), and the CFPB's [Personal Financial Data Rights rule, 12 CFR Part 1033](https://www.ecfr.gov/current/title-12/chapter-X/part-1033), often called the open banking rule.
- **Health records held by providers and plans.** The [HIPAA right of access, 45 CFR 164.524](https://www.ecfr.gov/current/title-45/subtitle-A/subchapter-C/part-164/subpart-E/section-164.524).
- **Health records in electronic systems.** The information blocking ban in the [21st Century Cures Act, 42 U.S.C. 300jj-52](https://www.law.cornell.edu/uscode/text/42/300jj-52), with [45 CFR Part 171](https://www.ecfr.gov/current/title-45/subtitle-A/subchapter-D/part-171).
- **Credit files.** The right to see one's file under the [Fair Credit Reporting Act, 15 U.S.C. 1681g](https://www.law.cornell.edu/uscode/text/15/1681g); see the [credit reporting note](ustopic_credit-reporting-data-brokers.md).
- **Everything else.** Access and portability rights in state comprehensive privacy laws, described in the [state privacy notes](../privacy_law/us-states_coverage.md) and not repeated here.

## Who it protects and who must comply

Section 1033 binds a "covered person" (a provider of a consumer financial product or service) and protects the consumer who obtained the product (12 U.S.C. 5533(a)). The rule narrows this to a "data provider" that holds a Regulation E account (checking, savings, prepaid), a Regulation Z credit card, or that facilitates payments from them, which brings in digital wallets and payment apps (12 CFR 1033.111(b), (c)). Small depository institutions are excluded (12 CFR 1033.111(d), threshold not re-read).

The HIPAA access right binds covered entities (providers, plans); see the [health data note](ustopic_health-biometric-financial.md). The information blocking ban binds three kinds of "actor": health care providers, developers of certified health information technology, and health information networks or exchanges (42 U.S.C. 300jj-52(a)(1); 45 CFR 171.103(b)).

## What rights it gives a person

**Financial data (statute, in force).** A covered person "shall make available to a consumer, upon request, information in the control or possession of the covered person concerning the consumer financial product or service that the consumer obtained", "including information relating to any transaction, series of transactions, or to the account including costs, charges and usage data", and "in an electronic form usable by consumers" (12 U.S.C. 5533(a)). The statute applies "subject to rules prescribed by the Bureau".

**Financial data (rule, stayed).** The 2024 rule would add:

- a defined set of "covered data": transaction history, balance, payment-initiation details, terms and conditions, upcoming bills and basic account verification details (12 CFR 1033.211);
- access for the consumer and for an "authorized third party" through a developer interface, with no fees: a data provider "must not impose any fees or charges on a consumer or an authorized third party" (12 CFR 1033.301(c));
- limits on the third party: it may collect, use and keep the data only as "reasonably necessary to provide the consumer's requested product or service", and "targeted advertising", "cross-selling" and "the sale of covered data" are not such purposes (12 CFR 1033.421(a));
- an authorisation that lasts at most one year unless renewed, and a right to revoke (12 CFR 1033.421(b), (h)).

**Health records (HIPAA, in force).** The covered entity must act on an access request "no later than 30 days after receipt", with one 30-day extension (45 CFR 164.524(b)(2)). If the records are electronic and the person asks for an electronic copy, it must be provided in the form requested if readily producible (164.524(c)(2)(ii)). The person may direct the entity "to transmit the copy of protected health information directly to another person designated by the individual" by a signed written request (164.524(c)(3)(ii)). The fee must be "reasonable, cost-based" and limited to labour for copying, supplies and postage (164.524(c)(4)).

**Health records (Cures Act, in force).** Information blocking is a practice that "is likely to interfere with access, exchange, or use of electronic health information" unless required by law or covered by an exception (45 CFR 171.103(a)). In practice this is why patient portals and health apps can pull records through standard interfaces. The exceptions include preventing harm, privacy, security, infeasibility, fees and licensing (45 CFR 171.201 to 171.303).

## How a person uses those rights

- **Health**: ask the provider's records office or use its patient portal; say that the request is under 45 CFR 164.524, name the format, and if wanted name the person or app to receive it. Complaints about refusal or delay go to the HHS Office for Civil Rights; information blocking complaints go to the HHS health IT office's portal (address not checked today).
- **Bank**: today, use the download and export tools the institution offers, or a budgeting or payment app that connects through the bank's interface. A written request citing 12 U.S.C. 5533 is possible, but without an operative rule there is no deadline or format to point to.

## Limits and common misunderstandings

- **The open banking rule is not in effect.** Its text remains in the Code of Federal Regulations and still shows a first compliance date of 1 April 2026 (12 CFR 1033.121(b)(1)), but the CFPB states that the compliance dates were stayed by the court in Forcht Bank v. CFPB as of 29 October 2025 ([CFPB compliance page](https://www.consumerfinance.gov/compliance/compliance-resources/other-applicable-requirements/personal-financial-data-rights/), as quoted in a search result; the page refused automated requests today).
- **The statute has exceptions.** No access to "confidential commercial information, including an algorithm used to derive credit scores", to fraud-prevention data, to information required to be kept confidential, or to information the institution "cannot retrieve in the ordinary course of its business" (12 U.S.C. 5533(b)).
- **Information blocking is not a personal right to sue.** It is enforced by federal agencies.
- **Outside banks and health, there is no federal portability right.** A social network, retailer or device maker owes a copy only where a state privacy law says so.

## Enforcement and remedies

- Section 1033 and its rule: the CFPB and banking regulators; no private right of action was found in the section.
- HIPAA access: HHS Office for Civil Rights civil penalties; State attorneys general ([42 U.S.C. 1320d-5](https://www.law.cornell.edu/uscode/text/42/1320d-5)).
- Information blocking: for developers, networks and exchanges, civil monetary penalties that "may not exceed $1,000,000 per violation"; for providers, referral "to the appropriate agency to be subject to appropriate disincentives" (42 U.S.C. 300jj-52(b)(2)), set out in 45 CFR 171.1001.

## Recent changes (2024 to 2026)

- **18 November 2024**: the CFPB's final rule was published (89 FR 90989, as cited in the eCFR).
- **22 August 2025**: the CFPB published an [advance notice, "Personal Financial Data Rights Reconsideration"](https://www.federalregister.gov/documents/2025/08/22/2025-16139/personal-financial-data-rights-reconsideration), on four issues: who may act as a consumer's "representative", fees, data security and data privacy (page opened; read in summary only).
- **October 2025**: the court stayed the compliance dates (see above).
- **August 2026**: the CFPB was reported to have sent a new proposed rule to the White House regulatory office, and reports say it would allow data providers to charge fees after a number of free requests. No proposed rule was found in the Federal Register in a keyword search today. Unverified.

## State laws that go further

- State comprehensive privacy laws give residents a right to obtain their personal data in a portable, readily usable format from businesses of any sector above the law's thresholds. California is the fullest example; see the [California note](../privacy_law/us-ca_california.md) and the [state coverage note](../privacy_law/us-states_coverage.md).
- Washington's My Health My Data Act adds a right to a list of every third party with whom consumer health data was shared or sold ([RCW 19.373.040](https://app.leg.wa.gov/RCW/default.aspx?cite=19.373&full=true)).

## What it means for MineDefender

- **Section 1033 and Part 1033** do not bind the hosted service or the home box as a data provider: MineDefender holds no Regulation E account or Regulation Z card (12 CFR 1033.111).
- **If MineDefender ever received bank data as an authorised third party**, the rule as written would forbid selling it or using it for advertising (12 CFR 1033.421(a)(2)); do not build a marketplace feature on bank-sourced data.
- **State privacy portability** binds the hosted service where thresholds are met: build an export of each customer's records in a documented, machine-readable format, with identity verification and the state deadline (for California, see the California note).
- **Home box**: data that stays on the box is already in the customer's hands; provide a local export in an open format so that the customer never depends on the hosted service to read their own records.
- **Marketplace**: any customer-directed transfer should use the same documented export format, with a record of the customer's instruction; describe it as moving data at the customer's direction, never as a source of income.

## Lesson drafts for the Tier 0 website

**Lesson 1: Your medical record, in the format you choose** (counsel review pending)
- Current reality: A doctor, hospital or health plan must give you a copy of your record within 30 days of your request, electronically if they keep it electronically and you ask.
- The difference: You can also tell them in writing to send the copy straight to another person or service you name.
- What it means for you: Ask in writing, name the format, and keep the date. A cost-based fee is allowed.
- What it does not mean: It does not apply to health apps or companies outside the health system, and 30 days is the legal limit, not a promise of same-day access.
- Teaching note: Cite 45 CFR 164.524. Mention that blocking electronic access is separately prohibited for health IT companies.

**Lesson 2: Open banking in the United States is unfinished** (counsel review pending)
- Current reality: A 2010 law says your bank must make your account information available to you in electronic form. The detailed rule that would let you share it with other services, free of charge and with limits on what they do with it, is paused by a court and being rewritten.
- The difference: The right exists in the statute; the practical rules do not yet apply.
- What it means for you: You can use the export tools your bank offers today. Rules on sharing with apps may change.
- What it does not mean: It does not mean your bank may refuse you your own statements, and it does not mean apps that connect to your bank are bound by the paused rule's limits.
- Teaching note: Date-stamp. Re-check the CFPB's page before each publication.

## Open points and uncertainty

- The current state of Forcht Bank v. CFPB and of the CFPB's new proposal was not confirmed from a court or agency document; the CFPB's site refused automated requests.
- The August 2025 advance notice was opened but read only in summary.
