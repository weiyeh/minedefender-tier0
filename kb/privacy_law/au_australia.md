---
type: PrivacyLaw
title: "Australia: Privacy Act 1988"
description: "Comprehensive federal law (Privacy Act 1988 with the Australian Privacy Principles), in force since 1989 and heavily amended in December 2024; regulator is the Office of the Australian Information Commissioner; most businesses with turnover of A$3 million or less are exempt."
jurisdiction: "Australia"
code: au
region: Asia-Pacific
status: comprehensive
law_name: "Privacy Act 1988 (Cth), No. 119, 1988, as amended by the Privacy and Other Legislation Amendment Act 2024 (No. 128, 2024)"
in_force: "1989-01-01"
regulator: "Office of the Australian Information Commissioner (OAIC)"
gdpr_relation: none
official_source: "https://www.legislation.gov.au/C2004A03712/latest/text"
saved_text: [docs/privacy_law/au/au_privacy-act-1988_en.pdf]
read_depth: targeted
breach_notice_regulator: "as soon as practicable after reasonable grounds to believe; assessment of a suspected breach within 30 days (s 26WK(2), s 26WH(2))"
breach_notice_individuals: "as soon as practicable after the statement is prepared, to each affected or at-risk individual, or by publication (s 26WL(2)-(3))"
access_request_deadline: "organisations: 'within a reasonable period'; agencies: 30 days (APP 12.4)"
erasure_right: limited
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified"
dpo_required: "no (APP 1.2 requires practices, procedures and systems, not a named officer)"
registration_required: "no"
data_localization: "none: no general localization rule in the Privacy Act"
cross_border_rule: "accountability: take reasonable steps so the overseas recipient does not breach the APPs, or rely on substantially similar law, or informed consent (APP 8.1, 8.2)"
extraterritorial: yes
max_penalty: "body corporate: greatest of A$50,000,000, 3 times the benefit, or 30% of adjusted turnover in the breach period (s 13G(3))"
tags: [privacy-law, au, asia-pacific, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Australia: Privacy Act 1988

Back to the [privacy law index](README.md).

This note is a working summary for engineers. It is not legal advice.

## Status and authoritative source

- The law is the Privacy Act 1988 (Commonwealth), No. 119 of 1988. The saved file is the official compilation No. 104, showing the law as in force on 4 June 2026, registered 17 June 2026 (cover page of the saved PDF).
- The authoritative source is the Federal Register of Legislation, series C2004A03712. The saved PDF came from `https://www.legislation.gov.au/C2004A03712/2026-06-04/2026-06-04/text/original/pdf`.
- The main recent amendment is the Privacy and Other Legislation Amendment Act 2024 (No. 128, 2024), assented to on 10 December 2024. Most of its Schedule 1 started on 11 December 2024, the statutory tort in Schedule 2 started on 10 June 2025, and Schedule 1 items 87 to 89 start on 10 December 2026 (endnote 3 of the compilation).
- The compilation does not show amendments that have not started (page "About this compilation"). Items 87 to 89 are therefore not in the saved text. From the agent's memory, not checked against the amending Act, they add Australian Privacy Principle (APP) 1.7 to 1.9 on telling people about automated decisions.
- The regulator is the Information Commissioner, whose office is the Office of the Australian Information Commissioner (OAIC).
- A second round of reform is at draft stage only. Law-firm summaries (finding aids, not checked against an official text) say the government released an exposure draft of a "Privacy Amendment (Personal Data Protection) Bill 2026" in August 2026, took submissions until 18 September 2026, and that the draft keeps the small business exemption. Nothing found shows the bill was introduced to Parliament.
- State and territory privacy laws, in one paragraph as instructed: from the agent's memory and not verified in this task, New South Wales (Privacy and Personal Information Protection Act 1998), Victoria (Privacy and Data Protection Act 2014), Queensland (Information Privacy Act 2009), Tasmania (Personal Information Protection Act 2004), the Northern Territory (Information Act 2002), the Australian Capital Territory (Information Privacy Act 2014) and Western Australia (Privacy and Responsible Information Sharing Act 2024) have privacy statutes, and South Australia relies on an administrative instruction. These laws bind state and territory public bodies and their contractors, not private companies in general, so they matter to MineDefender only if it sells to a state agency. None of these texts was saved or read.

## Who and what the law covers

- The Act binds "APP entities", which are Commonwealth agencies and "organisations" (s 6(1), s 6C).
- **Small business exemption.** A "small business operator" is not an organisation and so is outside the APPs (s 6C). A business is small if its annual turnover for the previous financial year is A$3,000,000 or less (s 6D(1)).
- The exemption is lost, whatever the turnover, if the operator provides a health service and holds health information, "discloses personal information about another individual to anyone else for a benefit, service or advantage", "provides a benefit, service or advantage to collect personal information about another individual from anyone else", is a contracted service provider for a Commonwealth contract, or is a credit reporting body (s 6D(4)(b)-(f)).
- Trading in personal information does not remove the exemption if it is done with the consent of the individual concerned or as required or authorised by legislation (s 6D(7), s 6D(8)).
- A body corporate related to a larger body corporate is not a small business operator (s 6D(9)).
- A small business operator is treated as an organisation for some activities, for example when it is a reporting entity under anti-money-laundering law (s 6E(1A)). It may also opt in (s 6EA).
- "Personal information" is information or an opinion about an identified or reasonably identifiable individual (s 6(1)). Connection metadata tied to a household or device should be assumed to be personal information.
- The Act applies outside Australia to an organisation or small business operator with an "Australian link", which includes any organisation that "carries on business in Australia" (s 5B(1A), s 5B(3)).
- Acts done for personal, family or household affairs are outside the Act (s 16).

## Lawful bases and consent

- There is no list of lawful bases. An organisation may collect personal information only if it is "reasonably necessary for one or more of the entity's functions or activities" (APP 3.2).
- Sensitive information needs the individual's consent and reasonable necessity, unless an exception applies (APP 3.3, APP 3.4).
- "Consent means express consent or implied consent" (s 6(1)).
- At or before collection the entity must take reasonable steps to tell the individual the matters in APP 5 (APP 5).
- Information collected for one purpose may be used or disclosed for another only with consent or under a listed exception (APP 6).
- Personal information must not be used for direct marketing unless an exception applies, and the organisation must provide "a simple means" to opt out (APP 7.1, APP 7.2(c), APP 7.3).

## Rights of the individual

- Access: an entity must give access on request (APP 12.1). An organisation must respond "within a reasonable period" and give access in the manner requested if reasonable and practicable (APP 12.4). Grounds for refusal are listed in APP 12.3.
- Correction: the entity must take reasonable steps to correct information that is inaccurate, out of date, incomplete, irrelevant or misleading, and on request tell other APP entities it disclosed the information to (APP 13.1, APP 13.2).
- Anonymity: individuals must have the option of not identifying themselves or of using a pseudonym, where practicable (APP 2).
- There is no general right to erasure, no data portability right and no express right to withdraw consent in the saved text. Deletion arises only through the destroy-or-de-identify duty (APP 11.2).
- A separate statutory tort lets an individual sue for a serious invasion of privacy that was intentional or reckless, by intrusion on seclusion or misuse of information, without proof of damage (Schedule 2, cl 7(1)-(2)).

## Security and breach notification

- An entity must take reasonable steps to protect personal information from misuse, interference and loss, and from unauthorised access, modification or disclosure (APP 11.1). The steps "include technical and organisational measures" (APP 11.3).
- An "eligible data breach" is unauthorised access, disclosure or loss that a reasonable person would conclude is likely to result in serious harm to an individual (s 26WE(2)).
- If the entity only suspects such a breach, it must carry out a reasonable and expeditious assessment and take all reasonable steps to finish it within 30 days (s 26WH(2)).
- Once it has reasonable grounds to believe there was an eligible data breach, it must prepare a statement and give it to the Commissioner "as soon as practicable" (s 26WK(2)). The statement must set out the entity's identity, a description of the breach, the kinds of information and recommended steps for individuals (s 26WK(3)).
- It must then notify each affected individual, or each individual at risk, or publish the statement on its website and publicise it, as soon as practicable (s 26WL(2)-(3)).

## Cross-border transfers and data localization

- Before disclosing personal information to an overseas recipient, the entity must take reasonable steps to ensure the recipient does not breach the APPs (APP 8.1). The entity remains accountable for the recipient's acts (note to APP 8.1, citing s 16C).
- APP 8.1 does not apply if the entity reasonably believes the recipient is subject to a substantially similar law or binding scheme that the individual can enforce, or if the individual consents after being expressly told that APP 8.1 will not apply (APP 8.2(a), APP 8.2(b)).
- The privacy policy must say whether information is likely to go overseas and, if practicable, to which countries (APP 1.4(f)-(g)).
- No general data localization rule was found in the Act.

## Retention and deletion

- When an entity no longer needs personal information for any permitted purpose, and no law requires it to be kept, it must take reasonable steps to destroy or de-identify it (APP 11.2).
- The Act sets no fixed retention periods.

## Governance duties (officer, registration, records, impact assessments)

- An entity must implement practices, procedures and systems that ensure compliance and let it handle inquiries and complaints (APP 1.2).
- It must have a clearly expressed, up-to-date privacy policy with the contents listed in APP 1.4, available free of charge (APP 1.3, APP 1.4, APP 1.5).
- No registration with the regulator and no data protection officer are required for organisations in the saved text.
- No general duty for private organisations to do privacy impact assessments was found in the parts read.

## Children and sensitive data

- The Act sets no age of consent for children.
- The Commissioner must develop a Children's Online Privacy Code, which binds social media services, relevant electronic services and designated internet services likely to be accessed by children, and other entities the code names (s 26GC(1), s 26GC(5)).
- Sensitive information is defined in s 6(1) and needs consent for collection (APP 3.3). It cannot be used for direct marketing without consent (APP 7.4, not read in detail).

## Penalties and enforcement

- Serious interference with privacy: for a body corporate, up to the greatest of A$50,000,000, three times the benefit obtained, or 30% of adjusted turnover in the breach turnover period (s 13G(3)). For other persons, up to A$2,500,000 (s 13G(2)).
- Any interference with privacy: up to 2,000 penalty units (s 13H(3)).
- Listed administrative failures, such as having no privacy policy or no simple opt-out from direct marketing, can be dealt with by infringement or compliance notices (s 13K(1)).
- The Commissioner may make determinations on complaints (s 52) and seek injunctions (s 80W). These sections were located but not read in detail.
- Damages under the statutory tort are capped by reference to a figure of A$478,550 (Schedule 2, cl 11, located but not read in full).

## What MineDefender must build

- Keep a record of annual turnover per financial year and treat the company as bound by the APPs from the moment turnover passes A$3,000,000 or any s 6D(4) trigger applies (s 6D(1), s 6D(4)).
- Treat the data-sale feature as a trigger for full APP coverage unless every individual whose information is sold has consented, and store that consent as evidence (s 6D(4)(c)-(d), s 6D(7)-(8)).
- Capture consent from every household member whose connection metadata is included in a sale, not only from the account holder, because the exemption carve-out refers to "the other individual" (s 6D(7)(a)).
- Publish a privacy policy covering the kinds of information held, how it is collected, the purposes, access and correction, complaints, and overseas recipients and their countries (APP 1.3, APP 1.4).
- Show a collection notice at or before the first capture of metadata, on the box setup screen and the Tier 0 sign-up page (APP 5).
- Collect only the metadata fields that are reasonably necessary for the service the customer chose (APP 3.2).
- Tag every record with its collection purpose and block use for any other purpose without consent or a listed exception (APP 6).
- Provide a one-step opt-out from marketing messages and honour it (APP 7.2(c), APP 7.3(c)).
- Provide an export of all personal information held about a requester, in the format they ask for where practicable, within a reasonable period, with 30 days as the internal target (APP 12.1, APP 12.4).
- Provide a correction workflow that also notifies downstream recipients on request (APP 13.1, APP 13.2).
- Encrypt stored and transmitted metadata, restrict access, and log access, as technical and organisational measures (APP 11.1, APP 11.3).
- Run a deletion or de-identification job when data is no longer needed, including on account closure (APP 11.2).
- Build breach detection with a clock that forces an assessment to finish within 30 days of first suspicion (s 26WH(2)).
- Keep a breach statement template with the four required contents, and a channel to send it to the OAIC and to every affected customer as soon as practicable (s 26WK(3), s 26WL(2)).
- Keep an inventory of overseas processors and buyers, with a contract clause binding each to the APPs, or a recorded informed consent per transfer (APP 8.1, APP 8.2(b)).
- Let a customer use the service under a pseudonym where practicable (APP 2).
- Avoid intentional or reckless misuse of a customer's information, since a customer can sue directly without proving damage (Schedule 2, cl 7).
- Plan a disclosure in the privacy policy of any automated decision that significantly affects a customer, in case the rule starting on 10 December 2026 applies (endnote 3; content of items 87 to 89 from memory).

## Open points and uncertainty

- The content of Schedule 1 items 87 to 89 of the 2024 amending Act (automated decision transparency, from 10 December 2026) was not read, because the saved compilation leaves out amendments that have not started.
- The assent and commencement dates of the original 1988 Act were not checked in the saved text; "1989-01-01" is from the agent's memory.
- Whether the Children's Online Privacy Code has been registered, and whether it would name a product like MineDefender, was not checked.
- The 2026 exposure draft was seen only through law-firm summaries. A bill may be introduced after this note's date and could change breach deadlines or the exemption.
- Whether MineDefender "carries on business in Australia" under s 5B(3) depends on facts not known here.
- The state and territory paragraph is from memory and was not verified.
- The APP 12 answer "reasonable period" has no number in the Act; 30 days is the agency rule, used here only as a target.
