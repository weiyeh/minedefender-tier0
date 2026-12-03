---
type: PrivacyLaw
title: "Tonga: Privacy Act 2025"
description: "Comprehensive law (Privacy Act 2025, Act 34 of 2025) passed 6 August 2025 and assented 16 December 2025; it comes into force on a date proclaimed by Cabinet, which could not be confirmed; regulator is the Privacy Commission."
jurisdiction: "Tonga"
code: to
region: Asia-Pacific
status: comprehensive
law_name: "Privacy Act 2025 (Act 34 of 2025)"
in_force: "unknown"
regulator: "Privacy Commission (Privacy Commissioner); the Attorney-General until a Commissioner is appointed, if regulations so provide"
gdpr_relation: modelled-on-gdpr
official_source: "https://ago.gov.to/cms/images/LEGISLATION/PRINCIPAL/2025/2025-0052/PrivacyAct2025_1.pdf"
saved_text: [docs/privacy_law/to/to_privacy-act-2025_en.pdf, docs/privacy_law/to/to_privacy-act-2025_to.pdf]
read_depth: targeted
breach_notice_regulator: "72 hours after becoming aware, where a risk to rights and freedoms is likely; applies only from the second anniversary of commencement (s 37(2), s 37(11))"
breach_notice_individuals: "without undue delay where a high risk is likely; public notice allowed if direct notice is disproportionate (s 37(3))"
access_request_deadline: "'without constraint or unreasonable delay'; no number of days (s 42)"
erasure_right: limited
portability_right: limited
consent_withdrawal: yes
child_consent_age: "18 (s 3, s 29(1))"
dpo_required: "no (s 41 requires policies and a complaints process, not an officer)"
registration_required: "conditional (only if the Minister makes regulations, s 22(1)(a))"
data_localization: "none: transfers allowed on the conditions in s 39"
cross_border_rule: "Commission consent, or adequate protection by law, binding corporate rules, contract clauses, code or certification, or informed consent, contract necessity or approved terms (s 39, s 40)"
extraterritorial: yes
max_penalty: "organisation: up to $30,000 (pa'anga) for a first contravention and $100,000 for a later one; individual: $5,000, then the greater of $30,000 or 3 times the benefit (s 54(4))"
tags: [privacy-law, to, asia-pacific, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Tonga: Privacy Act 2025

Back to the [privacy law index](README.md).

This note is a working summary for engineers. It is not legal advice.

## Status and authoritative source

- The law is the Privacy Act 2025, Act 34 of 2025. It was passed by the Legislative Assembly on 6 August 2025 and assented to by the King on 16 December 2025 (enactment page and end of the saved text).
- "This Act shall come into force on a date proclaimed by Cabinet" (s 1(2)). **No proclamation was found.** The Attorney General's Office "Not in Force" list, checked on 2026-11-18, does not list the Act, and a news report of 6 January 2026 (Tonga Independent, a finding aid) says the 2025 package "has now formally come into force" after assent and gazettal. Neither settles the commencement date, so `in_force` is recorded as unknown.
- The authoritative source is the Attorney General's Office legislation site (`ago.gov.to`). The English text and the official Tongan text were both saved from it.
- The regulator is the Privacy Commission, a body corporate with one Privacy Commissioner (s 7, s 10). Regulations may let the Attorney-General ensure compliance until a Commissioner is appointed (s 69). Whether a Commissioner has been appointed was not verified.
- A separate Personal Health Information Protection Act 2025 and a Civil Registration and Digital Identification Act 2025 appear on the same official list; they were not read.

## Who and what the law covers

- The Act binds the State (s 4).
- It applies to a data controller or data processor that is established in Tonga, that processes in Tonga, or whose processing "relates to the targeted offering of goods or services to the data subject in the Kingdom, or the monitoring of the behaviour of the data subject" in Tonga (s 5(1)).
- Mere transit of data through Tonga is not processing in Tonga (s 5(1)(b)).
- "Personal information" is any information relating to an identified or identifiable individual, including by "location data, an online identifier" (s 3).
- The Act does not apply to information published in a generally available publication or permanently de-identified (s 48(1)).
- It does not apply to processing by individuals "solely for personal, family, household affairs, or recreational purposes", to listed public-authority purposes, or to journalism by a media organisation with published privacy standards (s 49(1)).
- The Minister may exempt controllers or processors by declaration or regulation (s 51).

## Lawful bases and consent

- Processing needs consent that has been given and not withdrawn, or one of the listed necessity grounds: contract, pre-contract steps, vital interests, legal obligation, public authority mandate, public interest task, legitimate interests unless overridden, archiving or research, or compliance with a written law (s 27(1)).
- Consent is a "freely given, specific, informed, and unambiguous indication, whether by a written or oral statement or an affirmative action" (s 3).
- The controller bears the burden of proving consent (s 31(1)).
- Consent is doubtful if a contract is made conditional on processing that the contract does not need (s 31(2)).
- Processing must be for a lawful purpose related to the controller's function, accurate, and limited to "the minimum necessary" (s 32(1)).
- Further processing must be compatible with the original purpose (s 32(3), s 32(5)).
- At collection the controller must tell the data subject thirteen listed matters, including identity, purpose, recipients, direct marketing use, rights, and overseas recipients and their countries (s 33(1)).
- When data is collected from someone other than the data subject, the same information must be given as soon as reasonably practicable, unless the data subject consented to the transfer (s 33(3), s 33(4)(a)).

## Rights of the individual

- Confirmation, source, and a copy of the personal information "in a commonly used electronic format", without unreasonable delay and at no expense unless costs are unreasonable (s 42(a)-(b)).
- Correction, or deletion where correction is not feasible, of inaccurate, out-of-date, incomplete or misleading information (s 42(c)).
- Deletion of information the controller "is not entitled to retain" (s 42(d)).
- A written request to stop direct marketing must be acted on within 30 days (s 43(1)-(2)).
- The right not to be subject to a decision based solely on automated processing, including profiling, with legal or similar significant effects, unless needed for a contract, authorised by law, or consented to (s 44).
- Objection to processing based on public authority mandate or archiving and research grounds, on showing unwarranted substantial damage or distress (s 45(1)).
- Withdrawal of consent at any time, and "it is as easy for the data subject to withdraw as to give consent" (s 46).
- Portability exists only if the Minister makes regulations (s 47(1)).
- A data subject may authorise a representative to decide or receive information (s 6).

## Security and breach notification

- Controllers and processors must implement appropriate and reasonable technical and organisational measures (s 36(1)). These include identifying risks, maintaining safeguards, verifying and updating them (s 36(2)), and may include pseudonymisation, encryption, resilience and restoration processes and periodic risk assessments (s 36(3)).
- A processor must notify the controller that engaged it within 72 hours of becoming aware of a breach (s 37(1)(a)).
- A controller must notify the Commission within 72 hours of becoming aware of a breach that is likely to result in a risk to rights and freedoms (s 37(2)). The period may be extended for law enforcement needs or to determine scope, with reasons given to the Commission (s 37(6)).
- Where a high risk is likely, the controller must tell the data subject "without undue delay in plain and clear language", or make a public communication if direct notice is disproportionate (s 37(3)).
- Controllers and processors must keep a record of all breaches (s 37(8)).
- **The whole breach section "shall not apply until the second anniversary of the commencement date"** (s 37(11)).

## Cross-border transfers and data localization

- A transfer outside Tonga needs the Commission's written consent, or a recipient subject to a law, binding corporate rules, contractual clauses, code of conduct or certification giving adequate protection (s 39(1)).
- Exceptions: informed consent after a warning about the risks, contract necessity, benefit of the data subject where consent is impracticable, a s 51 exemption, or terms approved by the Commissioner (s 39(2)).
- Adequacy means principles "substantially similar" to the Act, assessed on listed factors (s 40(1)-(2)). The Commission may designate countries or standard clauses and may rely on other authorities' adequacy decisions (s 40(3), s 40(6)).
- No localization rule was found.

## Retention and deletion

- Personal information must not be kept longer than necessary for its purpose (s 34(1)).
- When no longer needed it must, within a reasonable time, be returned, destroyed, permanently de-identified or made permanently inaccessible (s 34(2)).
- Exceptions cover historical, archival, statistical or research collection and retention required by law (s 34(3)).

## Governance duties (officer, registration, records, impact assessments)

- Each controller and processor must maintain policies and practices for compliance, a complaints process, staff communication, and must give information about them to any member of the public on request (s 41).
- A controller that engages a processor must take reasonable measures, including a written agreement, and the processor must report new sub-processors (s 35(1)-(2)).
- Registration of controllers or processors, and fees, may be required by regulation (s 22(1)).
- Impact assessments may be required by regulation for high-risk processing (s 38(1)).
- No data protection officer is required.

## Children and sensitive data

- A child is under 18 (s 3). Where consent is relied on, a parent or guardian must consent, and the controller must apply "appropriate mechanisms, including presentation of government approved identification documents, to verify age and consent" (s 29(1)-(2)).
- Sensitive personal information includes biometric data, racial or ethnic origin, political opinions, religious beliefs, health, sexual orientation, "criminal or financial record" and genetic information (s 3).
- Sensitive information needs a s 27 ground plus consent or one of the extra grounds in s 28 (s 28(1)).
- Sensitive information may not be collected for direct marketing without consent (s 32(2)).

## Penalties and enforcement

- Every failure to comply is a contravention (s 52(1)).
- The Commission or the Attorney-General may sue for a pecuniary penalty within 6 years (s 53).
- Maximum penalty for an organisation or public authority: $30,000 for a first contravention and $100,000 for a later one. For an individual: $5,000, then the greater of $30,000 or three times the benefit obtained (s 54(4)). Amounts are in pa'anga.
- The Commission may issue enforcement notices and accept enforceable undertakings (s 55, s 56).
- A data subject who suffers loss or damage may sue the controller or processor; the Commission may bring a representative action (s 57(1)-(2)).
- The Commission may issue information notices, investigate complaints and exercise entry, search and seizure powers (s 58, s 59, s 61).

## What MineDefender must build

- Record the s 27 ground for each processing purpose, and keep proof of consent strong enough to carry the burden of proof (s 27(1), s 31(1)).
- Do not make the service conditional on consent to processing that the service does not need, such as data sale (s 31(2)).
- Show a collection notice with the thirteen s 33(1) matters at setup and sign-up, including whether data goes overseas and to which countries (s 33(1)(l)-(m)).
- When a buyer receives a customer's data, record that the customer consented to that transfer so the buyer's s 33(3) notice duty is covered (s 33(4)(a)).
- Limit collected metadata to the minimum necessary for the stated purpose (s 32(1)(c)).
- Provide a free export of a customer's data in a commonly used electronic format, with the source of the data, without unreasonable delay (s 42(a)-(b)).
- Provide correction and deletion functions (s 42(c)-(d)).
- Make withdrawal of consent as easy as giving it, for example one switch in the same screen (s 46(2)).
- Act on a stop-marketing request within 30 days and confirm in writing (s 43(2)-(3)).
- Provide human review for any solely automated decision with significant effects, or obtain consent to it (s 44).
- Apply risk assessment, encryption or pseudonymisation, restoration and periodic testing, scaled to the sensitivity and volume of data (s 36(2)-(4)).
- Treat any metadata that reveals a "financial record", health, beliefs or sexual life as sensitive and gate it behind consent (s 3, s 28(1)).
- Build a breach register now, and a 72-hour notification clock to the Commission that can be switched on at the second anniversary of commencement (s 37(2), s 37(8), s 37(11)).
- If acting as a processor, notify the engaging controller of a breach within 72 hours (s 37(1)(a)).
- Before sending Tongan customers' data abroad, record the s 39 ground: adequate recipient safeguards, contract necessity, or informed consent after a risk warning (s 39(1)-(2)).
- Run a retention job that destroys, de-identifies or makes inaccessible data that is no longer needed (s 34(2)).
- Require consent of a parent or guardian for users under 18 and verify age, with government-approved identification as one accepted method (s 29(1)-(2)).
- Keep written processor agreements and a list of sub-processors (s 35).
- Publish compliance policies and a complaints channel, and supply them on request (s 41).
- Keep a place in the design for registration with the Commission and for a portability export in a structured, machine-readable format, in case regulations require them (s 22(1)(a), s 47(2)).

## Open points and uncertainty

- The commencement date is not confirmed. No Cabinet proclamation was found in the official gazette listings searched by title. Until it is confirmed, the two-year delay on breach notification cannot be dated.
- Whether a Privacy Commissioner has been appointed, and whether any regulations (registration, portability, impact assessments, exemptions) exist, was not verified.
- Parts II (Commission), VI Division 2 (investigations) and VII were read only in outline.
- The Tongan-language text was saved but not compared with the English.
- Section 32(7) is an incomplete sentence in the official English text.
- The folder number in the official URL (2025-0052) differs from the Act number (34 of 2025); the Act number is taken from the text itself.
