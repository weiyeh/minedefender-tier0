---
type: PrivacyLaw
title: "Uganda: Data Protection and Privacy Act 2019"
description: "Comprehensive law: Data Protection and Privacy Act, 2019 (Act 9 of 2019), in force since 2019, with 2021 Regulations; regulator is the Personal Data Protection Office under NITA-U."
jurisdiction: "Uganda"
code: ug
region: Africa
status: comprehensive
law_name: "Data Protection and Privacy Act, 2019 (Act No. 9 of 2019); Data Protection and Privacy Regulations, 2021 (S.I. No. 21 of 2021)"
in_force: "2019-05-03"
regulator: "Personal Data Protection Office (PDPO), within the National Information Technology Authority-Uganda (NITA-U)"
gdpr_relation: none
official_source: "https://bills.parliament.ug/attachments/Data%20Protection%20and%20Privacy%20Act%202019.pdf"
saved_text: [docs/privacy_law/ug/ug_data-protection-privacy-act-2019_en.pdf]
read_depth: targeted
breach_notice_regulator: "immediately (s.23(1))"
breach_notice_individuals: "only if and as the Authority determines; by registered mail, email, website notice or mass media (s.23(2)-(3))"
access_request_deadline: "promptly and in any event within 30 days (s.24(9))"
erasure_right: yes
portability_right: no
consent_withdrawal: unknown
child_consent_age: "not specified in the Act; parent or guardian consent for a 'child' (s.8)"
dpo_required: "yes for institutions (s.6)"
registration_required: "yes (s.29)"
data_localization: "none: storage abroad allowed if the destination has equivalent protection or the data subject consented (s.19)"
cross_border_rule: "adequate measures at least equivalent to the Act, or consent of the data subject (s.19)"
extraterritorial: yes
max_penalty: "individuals: 245 currency points (UGX 4.9 million) and/or 10 years (s.37); corporations: additional fine up to 2% of annual gross turnover (s.38(2))"
tags: [privacy-law, ug, africa, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Uganda: Data Protection and Privacy Act 2019

Back to the [privacy law index](README.md).

## Status and authoritative source

- Status: comprehensive. The Data Protection and Privacy Act, 2019 is enacted and in force. According to the ULII index (reported through a web search, secondary) it was assented to on 25 February 2019 and commenced on publication in the Uganda Gazette on 3 May 2019; law-firm notes give other dates (see the last section).
- The Data Protection and Privacy Regulations, 2021 (S.I. 21 of 2021) were gazetted on 12 March 2021 (secondary sources; text not saved).
- Regulator: "Authority" in the Act means the National Information Technology Authority-Uganda (s.2); the Personal Data Protection Office is established within it (s.4).
- Source: the saved file is the signed (assented) copy held by the Parliament of Uganda library, downloaded from bills.parliament.ug. It is a scan with machine-recognised text, so the `.txt` has recognition errors (for example "PRMCY" for "PRIVACY"); section numbers were cross-checked against the arrangement of sections.
- The regulator's site (pdpo.go.ug) is a JavaScript application with no direct document links; ULII (mirror) returned HTTP 403 to scripts.

## Who and what the law covers

- Applies to any person, institution or public body collecting, processing, holding or using personal data within Uganda, and to those outside Uganda who do so with personal data "relating to Ugandan citizens" (s.1).
- Uses the roles data collector, data controller and data processor (s.2, s.23).
- Principles of data protection are in s.3.

## Lawful bases and consent

- General rule: no collection or processing without the prior consent of the data subject (s.7(1)).
- Exceptions: authorised or required by law; public duty; national security; crime prevention; performance of a contract with the data subject; medical purposes; legal obligation (s.7(2)). There is no "legitimate interests" basis.
- Where the data subject objects, processing must stop unless it rests on an s.7(2) ground (s.7(3)).
- Information to be given before collection (s.13); collection for a specific, explicit purpose (s.12); minimality (s.14); compatible further processing only (s.17).

## Rights of the individual

- Access: confirmation and a copy, promptly and in any event within 30 days (s.24).
- Correction, deletion and destruction of inaccurate, excessive, out-of-date or unlawfully obtained data, or data the controller may no longer retain (s.16).
- Right to prevent processing: the controller answers within 14 days (s.25); right to stop direct marketing, answer within 14 days (s.26).
- Automated decisions: on written notice the controller must ensure significant decisions are not based solely on automated processing; reconsideration requests within 21 days and a reply within 21 days (s.27).
- Rectification, blocking, erasure and destruction can be ordered by the Authority (s.28).
- No data portability right was found in the Act.

## Security and breach notification

- Appropriate, reasonable technical and organisational security measures (s.20); processor security by contract (s.21).
- On belief that data was accessed or acquired by an unauthorised person, the collector, processor or controller must "immediately" notify the Authority, with the remedial action taken (s.23(1)).
- The Authority decides whether data subjects must be told and how: registered mail, email, prominent website notice or mass media (s.23(2)-(3)).

## Cross-border transfers and data localization

- A controller or processor based in Uganda that processes or stores personal data outside Uganda must ensure the destination has adequate measures "at least equivalent to the protection provided for by this Act", or that the data subject has consented (s.19).
- No localization requirement in the Act.

## Retention and deletion

- No retention longer than necessary for the purpose, unless required or authorised by law, necessary for a related lawful purpose, required by contract, or consented to (s.18(1)).
- Records must be destroyed or de-identified when retention is no longer authorised (s.18, later subsections; not read line by line).

## Governance duties (officer, registration, records, impact assessments)

- The head of an institution must designate a data protection officer (s.6).
- Every person, institution or public body collecting or processing personal data is to be registered in the data protection register kept by the Authority (s.29); the register is public (s.30).
- The Act itself contains no impact-assessment duty; the 2021 Regulations were not read.

## Children and sensitive data

- A child's data may be collected or processed only with prior consent of a parent, guardian or other person with authority, or to comply with the law, or for research or statistics (s.8).
- Special personal data (religious or philosophical beliefs, political opinion, sexual life, financial information, health status or medical records) is prohibited except in listed cases (s.9).

## Penalties and enforcement

- Complaints and investigations by the Authority (s.31-32); appeal to the Minister within 30 days (s.34).
- Unlawful obtaining or disclosure: up to 240 currency points and/or 10 years (s.35); unlawful destruction or alteration (s.36).
- "A person shall not sell or offer for sale personal data of any person": up to 245 currency points and/or 10 years (s.37).
- A corporation may additionally be fined up to 2% of annual gross turnover (s.38(2)). One currency point is UGX 20,000 (Schedule).

## What MineDefender must build

- Obtain and log prior consent before collecting any Ugandan customer's network metadata, since contract and consent are the only practical bases and there is no legitimate-interest ground (s.7).
- Stop processing on objection unless a statutory ground applies (s.7(3)).
- Keep the data-sale feature disabled for Uganda pending legal clearance: selling or offering for sale "personal data of any person" is a criminal offence with no stated exception (s.37).
- Give the pre-collection notice required by s.13 at onboarding (s.13).
- Answer access requests with a copy within 30 days, after verifying identity (s.24(1), s.24(9)).
- Provide correction and deletion on request and notify recipients where data was disclosed (s.16, s.28(4)).
- Answer objections to processing and to direct marketing within 14 days (s.25-26).
- Give a human reconsideration path for significant automated decisions, with 21-day clocks (s.27).
- Delete or de-identify data when the purpose is exhausted (s.18).
- Alert the Authority immediately on a suspected breach and be able to notify customers by email or website notice when directed (s.23).
- Store Ugandan data abroad only in a country with equivalent protection or with the customer's recorded consent to foreign storage (s.19).
- Obtain parent or guardian consent before processing a child's data (s.8).
- Treat financial information and health data found in or inferred from traffic metadata as special personal data and avoid inferring it (s.9).
- Designate a data protection officer and register with the PDPO (s.6, s.29).

## Open points and uncertainty

- The Data Protection and Privacy Regulations, 2021 could not be downloaded from an official or mirror host (pdpo.go.ug has no static links; ulii.org returned 403). They reportedly add registration renewal, impact assessments, a consent-withdrawal rule, portability-like provisions and breach-report content; none of that is verified here.
- Commencement date: ULII (secondary) gives 3 May 2019; PwC and other firm notes give 1 March 2019. Not settled from the saved text.
- Whether s.37 forbids a data subject from selling their own data, or a controller from selling with consent, is not answered by the text read.
- The Act does not define the age of a child in the sections read; Ugandan law generally uses 18 (not verified).
- Any amendments after 2019 were not found but were not exhaustively checked.
- This note is a technical reading aid, not legal advice.
