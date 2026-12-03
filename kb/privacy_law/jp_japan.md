---
type: PrivacyLaw
title: "Japan: Act on the Protection of Personal Information (APPI)"
description: "Comprehensive: Act on the Protection of Personal Information (Act No. 57 of 2003), fully in force since 2005-04-01 and heavily amended (2015, 2020, 2021); a further amendment (Act No. 56 of 2026, promulgated 2026-07-17) is not yet in force; regulator is the Personal Information Protection Commission."
jurisdiction: "Japan"
code: jp
region: Asia-Pacific
status: comprehensive
law_name: "Act on the Protection of Personal Information (個人情報の保護に関する法律), Act No. 57 of 2003"
in_force: "2005-04-01"
regulator: "Personal Information Protection Commission (PPC, 個人情報保護委員会)"
gdpr_relation: eu-adequacy
official_source: "https://laws.e-gov.go.jp/law/415AC0000000057"
saved_text: [docs/privacy_law/jp/jp_appi_ja.xml, docs/privacy_law/jp/jp_appi_en.html, docs/privacy_law/jp/jp_appi-amendment-act-56-of-2026_ja.pdf, docs/privacy_law/jp/jp_appi-amendment-2026-ppc-overview_ja.pdf]
read_depth: targeted
breach_notice_regulator: "report to the PPC as prescribed by PPC Order; the day counts are in the PPC Order, not the Act (Art. 26(1))"
breach_notice_individuals: "notify the identifiable person as prescribed by PPC Order, unless notification is difficult and alternative measures are taken (Art. 26(2))"
access_request_deadline: "'without delay', no number of days (Art. 33(2)); a court action may be brought two weeks after a request (Art. 39(1))"
erasure_right: limited
portability_right: limited
consent_withdrawal: no
child_consent_age: "not specified in the Act in force; 16 under the 2026 amendment, not yet in force"
dpo_required: "no (none in the Act)"
registration_required: "conditional (Art. 27(2): notification to the PPC only for opt-out third-party provision)"
data_localization: "none: transfer to a third party abroad needs consent, an equivalent-standards country, or an equivalent-measures system (Art. 28)"
cross_border_rule: "consent to foreign transfer after information on the destination's regime, or PPC-recognised country (EU and UK), or recipient with a system of equivalent measures (Art. 28(1)-(3))"
extraterritorial: yes
max_penalty: "corporate fine up to JPY 100 million (Art. 184(1)(i)); individuals up to 1 year's imprisonment or JPY 1,000,000 (Art. 178); administrative surcharge added by the 2026 amendment, not yet in force"
tags: [privacy-law, jp, asia-pacific, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Japan: Act on the Protection of Personal Information (APPI)

Back to the [privacy law index](README.md).

This note is a working summary for engineering, not legal advice.

## Status and authoritative source

- Status: comprehensive. Act No. 57 of 2003, promulgated 2003-05-30 (promulgation date in the saved e-Gov XML); the obligations on businesses took full effect on 2005-04-01 (date from PPC materials, not from the saved text).
- Major amendments: 2015 (PPC created; full effect 2017-05-30), 2020 (Act No. 44 of 2020, full effect 2022-04-01, stated in the saved PPC overview), 2021 (Act No. 37 of 2021, merged public-sector rules; the saved English translation is of this version).
- 2026 amendment: "Act Partially Amending the Act on the Protection of Personal Information and Other Acts", passed 2026-07-10 (PPC overview), promulgated 2026-07-17 as Act No. 56 of 2026 (amendment entries in the saved e-Gov XML). It comes into force on a date set by Cabinet Order within two years of promulgation, with some provisions earlier (Supplementary Provisions Art. 1 of the amending Act). It is therefore not yet in force for the main rules as of 2026-11-18, and no Cabinet Order date was found.
- Content of the 2026 amendment per the PPC overview: third-party provision without consent where data is used only to create statistical information, including some AI development (new Art. 30-2, 31-3); rules for persons under 16, with consent and notices directed to the legal representative; rules for facial feature data; revised duties for entrusted processors; relaxed duty to notify individuals of low-risk leaks (Art. 26); tighter opt-out provision rules; and an administrative surcharge order equal to the financial benefit from serious violations (new Art. 148-3 to 148-17).
- Authoritative source: e-Gov Laws Search (`laws.e-gov.go.jp`, Digital Agency), saved as XML through its public API. Official English translation: Japanese Law Translation Database (`japaneselawtranslation.go.jp`, Ministry of Justice), saved; it is a reference translation and reflects the text up to Act No. 37 of 2021, so later small changes are not in it. The amending Act and the PPC overview were saved from `ppc.go.jp`.
- The Cabinet Order and the PPC Enforcement Rules, which hold the breach thresholds and deadlines, were not saved.

## Who and what the law covers

- A "business handling personal information" is a person using a personal information database for business, with no small-business exemption in the current text (Art. 16(2)).
- "Personal information" is information about a living individual that can identify the person, including by easy collation with other information, or that contains an individual identification code (Art. 2(1)).
- Separate categories: pseudonymized personal information, anonymized personal information, and "information related to personal information" (such as cookies or device identifiers that are not personal information for the holder) (Art. 2(5)-(7)).
- Extraterritorial: the Act applies to a business abroad that handles personal information of a person in Japan in relation to supplying goods or services to a person in Japan (Art. 171).
- There is no controller and processor distinction; entrusting handling to another is not a third-party provision (Art. 27(5)(i)) and the entrusting business must supervise (Art. 25).

## Lawful bases and consent

- No list of lawful bases for collection. The business must specify the purpose of use as far as possible (Art. 17(1)) and must not handle information beyond that purpose without prior consent (Art. 18(1)).
- The purpose must be notified to the person or made public promptly on acquisition, and stated expressly when collected directly in writing or electronically (Art. 21(1)-(2)).
- No acquisition by deception or wrongful means (Art. 20(1)); no use that may foment unlawful or unjust acts (Art. 19).
- Sensitive personal information may not be acquired without prior consent, with listed exceptions (Art. 20(2)).
- Providing personal data to a third party requires prior consent, with listed exceptions (Art. 27(1)).
- Opt-out provision without consent is possible if the business notifies or publishes specified items and files a notification with the PPC; it is not available for sensitive personal information or data obtained wrongfully or itself obtained by opt-out (Art. 27(2)).
- Where a recipient is expected to acquire "information related to personal information" as personal data, the provider must confirm that the recipient has the person's consent (Art. 31(1)).

## Rights of the individual

- Publication of the business's name and address, purposes, and request procedures (Art. 32(1)).
- Disclosure of retained personal data by electronic record or other method the person requests, without delay (Art. 33(1)-(2)); also disclosure of third-party provision records (Art. 33(5)). This is the nearest thing to portability.
- Correction, addition or deletion where the data is not factual (Art. 34).
- Cessation of use or deletion where data is handled beyond purpose, improperly used or wrongfully acquired (Art. 35(1)-(2)); cessation of third-party provision made in breach of Art. 27 or 28 (Art. 35(3)-(4)); and cessation, deletion or stop of provision where the data is no longer needed, a reportable leak occurred, or the person's rights or legitimate interests are likely to be harmed (Art. 35(5)-(6)).
- A fee may be charged for disclosure (Art. 38).
- A lawsuit on a request may be filed after two weeks from the request reaching the business (Art. 39(1)).
- No general right to withdraw consent and no automated-decision right in the Act.

## Security and breach notification

- Necessary and appropriate security management measures for personal data (Art. 23); supervision of employees (Art. 24) and of entrusted parties (Art. 25).
- Leaks, loss, damage or other security situations of the kinds prescribed by PPC Order as likely to harm individual rights must be reported to the PPC (Art. 26(1)); an entrusted business may instead notify the entrusting business (Art. 26(1) proviso).
- The identifiable person must be notified, unless that is difficult and alternative protective measures are taken (Art. 26(2)).
- The reportable categories and time limits are in the PPC Enforcement Rules, which were not saved. Secondary sources describe a prompt preliminary report (about 3 to 5 days) and a final report within 30 days, or 60 days for malicious attacks; this is unverified here.

## Cross-border transfers and data localization

- Providing personal data to a third party in a foreign country requires prior consent to that foreign provision, unless the country is designated by the PPC as having equivalent standards or the recipient has a system conforming to PPC standards for equivalent measures (Art. 28(1)).
- Before taking consent the business must give information on the foreign country's personal information protection system and the recipient's protective measures (Art. 28(2)).
- Where relying on a recipient's equivalent-measures system, the business must take steps to ensure continued implementation and provide information on request (Art. 28(3)).
- The EU and UK are the designated equivalent countries and Japan holds an EU adequacy decision of 2019-01-23 (general knowledge and PPC publications; not in the saved Act).
- No localization requirement.

## Retention and deletion

- The business must endeavour to keep personal data accurate and to delete it without delay when no longer required (Art. 22). This is an effort duty.
- Records of third-party provision must be made and kept for the period set by PPC Order (Art. 29(1)-(2)); the receiving business must confirm how the provider acquired the data and keep a record (Art. 30).

## Governance duties (officer, registration, records, impact assessments)

- No data protection officer, no general registration and no impact assessment duty in the Act.
- Opt-out provision requires a filing with the PPC, which publishes it (Art. 27(2), (4)).
- Records of each provision to and receipt from third parties are mandatory (Art. 29, 30).
- A complaint-handling system must be maintained on a best-effort basis (Art. 40).

## Children and sensitive data

- "Sensitive personal information" (race, creed, social status, medical history, criminal record, victim status and similar) needs prior consent to acquire and cannot be provided by opt-out (Art. 2(3), Art. 20(2), Art. 27(2)).
- The Act in force sets no age. The 2026 amendment sets under 16 as the threshold at which consent and notices go to the legal representative (PPC overview of Act No. 56 of 2026; not yet in force).

## Penalties and enforcement

- The PPC may require reports and inspect (Art. 146), give guidance (Art. 147), and issue recommendations and orders (Art. 148).
- Violating a PPC order: up to 1 year's imprisonment or a fine up to JPY 1,000,000 (Art. 178); the corporation: up to JPY 100 million (Art. 184(1)(i)).
- Providing or misappropriating a personal information database for illegal profit: individual penalty under Art. 179 and a corporate fine up to JPY 100 million (Art. 179, Art. 184(1)(i)).
- There is no administrative fine in the Act in force. The 2026 amendment adds a surcharge payment order (new Art. 148-3 to 148-17), not yet in force.

## What MineDefender must build

- Specify and publish the purposes of use for connection metadata before or promptly on collection, and state them expressly in the sign-up flow (Art. 17(1), Art. 21(1)-(2)).
- Block any use outside the published purposes unless a new consent is recorded (Art. 18(1)).
- Record prior consent before any customer data is provided to a buyer or any other third party (Art. 27(1)).
- Do not rely on opt-out provision for data sales unless the PPC filing and public notice are in place, and never for sensitive data (Art. 27(2)).
- For buyers or hosting outside Japan, present information about the destination country's data protection regime and the recipient's safeguards, and record a specific consent to foreign provision, unless the destination is PPC-designated or the recipient is contractually bound to equivalent measures (Art. 28(1)-(3)).
- Keep a record of every provision to a third party (date, recipient, items) and retain it for the PPC-prescribed period (Art. 29).
- When supplying device or cookie level data that a buyer could link to a person, confirm and record that the buyer holds the person's consent (Art. 31(1)).
- Provide disclosure of the customer's retained data in an electronic format the customer chooses, without delay, and disclosure of the provision records (Art. 33(1)-(2), (5)).
- Provide correction, deletion, cessation-of-use and stop-provision request handling, and notify the customer of the outcome (Art. 34, Art. 35(1)-(7)).
- Publish the business name, address, purposes and request procedures (Art. 32(1)).
- Implement security management measures and contractual supervision of processors and hosting providers (Art. 23, Art. 25).
- Build breach detection and a workflow to report qualifying incidents to the PPC and notify affected customers (Art. 26(1)-(2)).
- Delete personal data without delay once it is no longer needed (Art. 22).
- Apply these rules to customers in Japan even when the service is operated from abroad (Art. 171).
- Plan for the 2026 amendment: age capture to identify under-16 users and route consent to a legal representative, and surcharge exposure for unlawful provision (Act No. 56 of 2026, new Art. 148-3 onwards; not yet in force).

## Open points and uncertainty

- The commencement date of Act No. 56 of 2026 depends on a Cabinet Order not yet found; the deadline is two years from 2026-07-17.
- Breach reporting thresholds and deadlines sit in the PPC Enforcement Rules, which were not saved or read; the day counts quoted above come from secondary commentary.
- The English translation predates amendments after Act No. 37 of 2021 and is a reference translation; the Japanese text governs.
- The 2005-04-01 full-effect date and the EU adequacy date were not taken from the saved texts.
- Art. 24, 146 and 147 are cited from general knowledge of the Act's structure and the article list in the saved translation; their bodies were not read in detail.
- Whether a customer-initiated sale of their own data is a "provision to a third party" by the company, requiring the Art. 29 record and Art. 27 consent, or a provision by the customer personally, is a legal question not resolved here.
- Sector guidelines for telecommunications (secrecy of communications under the Telecommunications Business Act) may apply to network connection metadata and were not reviewed.
