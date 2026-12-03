---
type: PrivacyLaw
title: "Singapore: Personal Data Protection Act 2012"
description: "Comprehensive: Personal Data Protection Act 2012 (2020 Rev Ed), main duties in force since 2 July 2014, breach notification since 1 February 2021, enforced by the Personal Data Protection Commission."
jurisdiction: "Singapore"
code: sg
region: Asia-Pacific
status: comprehensive
law_name: "Personal Data Protection Act 2012 (Act 26 of 2012, 2020 Revised Edition)"
in_force: "2014-07-02"
regulator: "Personal Data Protection Commission (PDPC), a function of the Info-communications Media Development Authority"
gdpr_relation: none
official_source: "https://sso.agc.gov.sg/Act/PDPA2012"
saved_text: [docs/privacy_law/sg/sg_pdpa-2012_en.pdf, docs/privacy_law/sg/sg_pdp-regulations-2021_en.pdf, docs/privacy_law/sg/sg_pdp-notification-of-data-breaches-regs-2021_en.pdf]
read_depth: targeted
breach_notice_regulator: "as soon as practicable, no later than 3 calendar days after assessing the breach as notifiable (s 26D(1))"
breach_notice_individuals: "on or after notifying the Commission, each individual affected by a significant-harm breach, with exceptions (s 26D(2), (5)-(7))"
access_request_deadline: "as soon as reasonably possible; if not within 30 days, tell the applicant in writing within those 30 days when the response will come (s 21(1); PDP Regulations 2021 reg 5)"
erasure_right: no
portability_right: limited
consent_withdrawal: yes
child_consent_age: "not specified"
dpo_required: "yes (s 11(3), (5))"
registration_required: "no (the Act has no registration duty)"
data_localization: "none: transfers allowed if comparable protection is ensured"
cross_border_rule: "recipient must be bound by legally enforceable obligations (law, contract, binding corporate rules, certification) giving comparable protection, or the individual consents after being informed (s 26; PDP Regulations 2021 regs 10-12)"
extraterritorial: yes
max_penalty: "10% of annual turnover in Singapore where that turnover exceeds S$10 million, otherwise S$1 million (s 48J(3))"
tags: [privacy-law, sg, asia-pacific, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Singapore: Personal Data Protection Act 2012

Back to the [privacy law index](README.md).

This note is a working summary for engineers. It is not legal advice.

## Status and authoritative source

- Status: comprehensive. The Personal Data Protection Act 2012 (Act 26 of 2012) is in force. The consolidated text saved here is the official "informal consolidation" of the 2020 Revised Edition from Singapore Statutes Online (Attorney-General's Chambers), marked "version in force from 16/10/2026".
- Dates: the consent duty applies to collection, use and disclosure "on or after 2 July 2014" (s 13). The breach notification part applies to breaches on or after 1 February 2021 (s 26C(1)). The higher turnover-based penalty cap came in on 1 October 2022 (annotation to s 48J(3)).
- Amendments listed in the legislative history at the end of the saved text: Act 40 of 2020 (the main reform), Act 25 of 2021, Act 19 of 2025 (Statutes (Miscellaneous Amendments) Act 2025, with effect from 5 December 2025) and Act 2 of 2026 (Public Sector (Governance) (Amendment) Act 2026, with effect from 16 October 2026). The last two touch only a schedule item and Part 9B definitions as far as the annotations show.
- Subsidiary legislation saved: Personal Data Protection Regulations 2021 (S 63/2021) and Personal Data Protection (Notification of Data Breaches) Regulations 2021 (S 64/2021).
- Regulator: the Personal Data Protection Commission; the Info-communications Media Development Authority is designated as the Commission (s 5).
- Source: https://sso.agc.gov.sg/Act/PDPA2012 (official legislation database).

## Who and what the law covers

- "Personal data" is data, whether true or not, about an individual who can be identified from that data alone or together with other information the organisation has or is likely to have access to (s 2(1)). Connection metadata tied to a customer account falls inside this.
- "Organisation" includes any individual, company or body "whether or not formed or recognised under the law of Singapore" or "resident, or having an office or a place of business, in Singapore" (s 2(1)). That is the basis for treating the Act as reaching foreign companies that collect data in Singapore.
- Not covered: individuals acting in a personal or domestic capacity, employees acting in the course of employment, and public agencies (s 4(1)).
- A data intermediary (processor) working under a written contract carries only the protection and retention duties (ss 24, 25) and the duty to tell its principal about a breach (s 26C(3)(a)); the principal stays fully responsible (s 4(2), (3)).
- Business contact information is outside Parts 3 to 6A (s 4(5)). Data about people dead more than 10 years and records over 100 years old are outside the Act (s 4(4)).
- Other written law prevails over Parts 3 to 6B where inconsistent (s 4(6)(b)).

## Lawful bases and consent

- Default rule: no collection, use or disclosure without consent or deemed consent, unless the Act or other written law authorises it (s 13).
- Consent is valid only if the individual was first told the purposes (s 14(1), s 20(1)).
- Consent may not be made a condition of a product or service beyond what is reasonable to provide it, and may not be obtained by false, misleading or deceptive means; such consent is invalid (s 14(2), (3)).
- Deemed consent exists where the individual voluntarily provides data for a purpose (s 15(1)), where disclosure is reasonably necessary for a contract (s 15(3) onward), and by notification with an opt-out period after a prior adverse-effect assessment (s 15A; Regulations reg 14).
- Collection, use and disclosure without consent is allowed in the cases in the First and Second Schedules (s 17), including vital interests, public interest, legitimate interests subject to an assessment, business asset transactions and business improvement purposes.
- Purposes must be ones a reasonable person would consider appropriate (s 18).
- Withdrawal: the individual may withdraw consent at any time on reasonable notice; the organisation must tell the individual the likely consequences, must not prohibit withdrawal, and must stop and make its intermediaries and agents stop (s 16).

## Rights of the individual

- Access: on request the organisation must provide, as soon as reasonably possible, the personal data it holds and information about how it has or may have been used or disclosed within the year before the request (s 21(1)). Exceptions are in the Fifth Schedule (s 21(2)) and access must be refused where it could threaten another person's safety or reveal another individual's personal data, among other cases (s 21(3)).
- Timing: if the organisation cannot respond within 30 days of the request, it must within that time tell the applicant in writing when it will respond (Regulations reg 5).
- Requests must be in writing with enough detail to identify the applicant and the data (Regulations reg 3). A fee may be charged for access (Regulations reg 7).
- Correction: an individual may ask for an error or omission to be corrected; unless there are reasonable grounds not to, the organisation corrects as soon as practicable and sends the corrected data to every organisation it disclosed the data to within the previous year (s 22).
- Preservation: when an access request is refused, the organisation must keep a copy of the data for a prescribed period (s 22A; Regulations reg 8).
- There is no general right to erasure. The nearest duty is the retention limit in s 25.
- Data portability: the 2020 amendment introduced a data porting right (the text refers to "a data porting request under section 26H" in s 48H(1) and to Part 6B in s 4 and s 48J), but the body of Part 6B is not present in the consolidated text in force, so treat it as not yet operative.
- Private right of action for loss or damage directly caused by a contravention (s 48O).

## Security and breach notification

- Security: the organisation must make "reasonable security arrangements" to prevent unauthorised access, collection, use, disclosure, copying, modification or disposal, and loss of any storage medium or device (s 24).
- A breach is notifiable if it results in or is likely to result in significant harm to an affected individual, or is of significant scale (s 26B(1)). Significant scale is 500 or more affected individuals (Breach Regulations reg 4). Significant harm is deemed where the breach involves a name or identification number plus listed data classes, or account credentials (Breach Regulations reg 3 and Schedule).
- A breach confined to within the organisation is not notifiable (s 26B(4)).
- On reason to believe a breach occurred the organisation must assess it in a reasonable and expeditious manner (s 26C(2)). A data intermediary must notify its principal without undue delay (s 26C(3)(a)).
- Notify the Commission as soon as practicable and no later than 3 calendar days after assessing the breach to be notifiable (s 26D(1)); content of the notice is prescribed (Breach Regulations reg 5).
- Notify each affected individual for significant-harm breaches (s 26D(2)), unless remedial action or prior technological measures (for example encryption) make significant harm unlikely (s 26D(5)), or an enforcement agency or the Commission says not to (s 26D(6)).

## Cross-border transfers and data localization

- No localization requirement. Personal data may be transferred outside Singapore only in accordance with prescribed requirements that ensure a standard of protection comparable to the Act (s 26(1)).
- The transferring organisation must take appropriate steps to ensure the recipient is bound by legally enforceable obligations providing comparable protection (Regulations regs 10(1), 11): law, contract, binding corporate rules or another legally binding instrument. Recipients holding specified certifications are taken to meet this (Regulations reg 12).
- Consent of the individual after being given a reasonable summary of the destination's protection is another route (Regulations reg 10).
- The Commission may exempt an organisation on application (s 26(2)).

## Retention and deletion

- The organisation must stop retaining documents containing personal data, or remove the means of associating them with individuals, as soon as the purpose is no longer served and retention is no longer needed for legal or business purposes (s 25). No fixed period is set.

## Governance duties (officer, registration, records, impact assessments)

- Designate at least one individual responsible for compliance and publish business contact information for at least one such person (s 11(3), (5)).
- Develop and implement policies and practices, a complaints process, staff communication, and make information on them available on request (s 12).
- No registration with the regulator is required by the Act.
- Assessments are required before relying on deemed consent by notification (s 15A; Regulations reg 14) and on the legitimate interests exception (First Schedule Part 3; Regulations reg 15).
- Accuracy: reasonable effort to keep data accurate and complete if it is used to make a decision affecting the individual or disclosed to another organisation (s 23).

## Children and sensitive data

- The Act sets no consent age and has no separate category of sensitive data. Regulations may provide for how minors and others who lack capacity exercise rights (s 65, regulation-making power).
- Certain data classes matter for breach notification because they deem significant harm (Breach Regulations reg 3 and Schedule).
- The Commission's advisory guidelines (issued under s 49) treat minors' data in more detail; those guidelines were not saved or read for this note.

## Penalties and enforcement

- Financial penalty for intentional or negligent contravention of Parts 3 to 6B: up to 10% of annual turnover in Singapore where turnover in Singapore exceeds S$10 million, otherwise up to S$1 million (s 48J(1), (3)).
- Directions to stop collection, destroy data or comply (s 48I); voluntary undertakings (s 48L).
- Criminal offences for individuals: unauthorised disclosure of personal data (s 48D), improper use (s 48E), unauthorised re-identification of anonymised information (s 48F); and for obstructing the Commission or evading access requests (s 51).
- Appeals go to the Data Protection Appeal Panel and then the High Court (ss 48P to 48R).
- Part 9 (Do Not Call Registry) and Part 9A (dictionary attacks and address-harvesting) regulate marketing messages to Singapore telephone numbers (ss 36 to 48B).

## What MineDefender must build

- Record, per customer and per purpose, the notice shown and the consent given before any collection, use or disclosure of connection metadata (s 13, s 14(1), s 20(1)).
- Keep consent to selling or sharing data separate from consent needed to run the service, because consent beyond what is reasonable to provide the service cannot be a condition of service (s 14(2)(a)).
- Provide a withdrawal control that works at any time, shows the consequences before confirming, and propagates a stop instruction to every processor and buyer-side agent (s 16(1), (2), (4)).
- Provide an access export of the customer's personal data plus a log of how it was used and to whom it was disclosed in the previous 12 months, so a disclosure log with at least one year of history is required (s 21(1)).
- Track each access request with a 30-day timer and send a written time estimate before it expires if the export is not ready (Regulations reg 5).
- Provide correction, and push corrected data to every organisation that received the data in the previous year (s 22(2)).
- Keep a preserved copy of data covered by a refused access request for the prescribed period (s 22A; Regulations reg 8).
- Implement reasonable security arrangements covering access control, copying, modification, disposal and loss of storage media, including the LocalDefender box itself where the company controls the data on it (s 24).
- Apply a retention schedule that deletes or de-identifies data when the purpose ends and no legal or business need remains (s 25).
- Build breach triage that decides notifiability quickly (500 or more individuals, or deemed significant-harm data) and starts a 3-calendar-day clock to notify the PDPC from the moment of that assessment (ss 26B, 26C(2), 26D(1); Breach Regulations regs 3, 4).
- Build individual breach notification, and note that strong encryption applied before the breach can remove the duty to notify individuals (s 26D(2), (5)(b)).
- If acting as a data intermediary for another organisation, notify that organisation of any breach without undue delay (s 26C(3)(a)).
- Before sending Singapore data to a hosting region or buyer abroad, put contractual or equivalent binding obligations in place and keep them on file, or capture informed transfer consent (s 26(1); Regulations regs 10, 11).
- Publish contact details of the designated data protection officer and a complaints process (s 11(5), s 12(b), (d)).
- When a customer sells data to a buyer, the buyer organisation's collection is itself subject to the Act, so pass purpose information to buyers and require them to state their purpose (s 20(2), s 15(2)).
- Do not re-identify anonymised data sets and contractually forbid buyers from doing so (s 48F).
- Check the Do Not Call Registry before any marketing call or text to a Singapore number (s 43).

## Open points and uncertainty

- Data portability (Part 6B, sections 26F to 26J) appears enacted by Act 40 of 2020 but not commenced; the consolidated text in force has cross-references to it but not the provisions themselves. Check SSO's "uncommenced" view before relying on this.
- The content of the 2025 and 2026 amendments was inferred from annotations only ("Deleted by Act 19 of 2025" in a schedule item; "Act 2 of 2026" in Part 9B definitions); the amending Acts were not read.
- Whether MineDefender is an organisation with full duties or a data intermediary depends on the product design and contracts (s 4(2)); a customer handling their own household data is exempt (s 4(1)(a)) but the company is not.
- The Fifth and Sixth Schedule exceptions and the First and Second Schedule consent exceptions were located but not read line by line.
- PDPC advisory guidelines (children's data, NRIC numbers, AI systems) are not law but shape enforcement; not saved.
