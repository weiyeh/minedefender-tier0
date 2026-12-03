---
type: PrivacyLaw
title: "Vietnam: Law on Personal Data Protection (Law No. 91/2025/QH15)"
description: "Comprehensive: Law No. 91/2025/QH15 on Personal Data Protection, passed 26 June 2025, in force since 1 January 2026 with Decree 356/2025/ND-CP (which repealed Decree 13/2023); regulator is the specialised personal data protection agency under the Ministry of Public Security."
jurisdiction: "Vietnam"
code: vn
region: Asia-Pacific
status: comprehensive
law_name: "Luật Bảo vệ dữ liệu cá nhân, Luật số 91/2025/QH15 (Law on Personal Data Protection); Nghị định số 356/2025/NĐ-CP"
in_force: "2026-01-01"
regulator: "Specialised personal data protection agency under the Ministry of Public Security (Bộ Công an)"
gdpr_relation: none
official_source: "https://congbaocdn.chinhphu.vn/CongBaoCP/VanBan/2025/6/45578/57730-1-2025971-97291-2025-qh15.pdf"
saved_text: [docs/privacy_law/vn/vn_pdp-law-91-2025-qh15_vi.pdf, docs/privacy_law/vn/vn_decree-356-2025-nd-cp_vi.pdf]
read_depth: original-language-targeted
breach_notice_regulator: "at the latest 72 hours from discovery, for violations that may harm security, order or the life, health, honour, dignity or property of data subjects (Law Art. 23(1))"
breach_notice_individuals: "none stated generally; notice to the data subject is required for harm from biometric or location data processing (Law Art. 31(4)(b); Decree Art. 29)"
access_request_deadline: "reply within 2 working days and fulfil within 10 days, one extension of up to 10 days (Decree Art. 5(3))"
erasure_right: yes
portability_right: limited
consent_withdrawal: yes
child_consent_age: "not specified in the provisions read; the legal representative acts for children, and from age 7 the child must also consent to publication of private-life information (Law Art. 24(2))"
dpo_required: "yes (Law Art. 33(2); small and start-up enterprises may opt out for 5 years, Law Art. 38(2))"
registration_required: "conditional (impact assessment dossier filed with the agency within 60 days, Law Art. 21(1); certificate needed to run a personal data processing service business, Decree Arts. 21-25)"
data_localization: "conditional: this law does not require local storage but requires a filed cross-border transfer impact dossier; cybersecurity-law storage rules were not examined"
cross_border_rule: "cross-border transfer impact assessment dossier sent to the agency within 60 days of the first transfer; the agency may order a stop on national security grounds (Law Art. 20(2), (5))"
extraterritorial: yes
max_penalty: "5% of previous year's revenue for cross-border transfer violations; 10 times the proceeds for buying or selling personal data; VND 3 billion for other violations (Law Art. 8(3)-(5))"
tags: [privacy-law, vn, asia-pacific, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Vietnam: Law on Personal Data Protection (Law No. 91/2025/QH15)

Back to the [privacy law index](README.md).

This note is a working summary for engineers. It is not legal advice. No official English translation was found; the note was written from the Vietnamese texts published in the Official Gazette (Công báo), and the translations of terms are the author's.

## Status and authoritative source

- Status: comprehensive, not pending. The requester's table is out of date. The National Assembly passed Law No. 91/2025/QH15 on Personal Data Protection on 26 June 2025 (closing line of the saved text); it has been in force since 1 January 2026 (Law Art. 38(1)).
- Implementing decree: Decree No. 356/2025/NĐ-CP of 31 December 2025, in force 1 January 2026 (Decree Art. 42(1)). It expressly ends the validity of Decree 13/2023/NĐ-CP from that date (Decree Art. 42(2)). So the law replaces, and does not sit above, Decree 13.
- Transition: processing already consented to under Decree 13 continues without re-consent, and impact dossiers already accepted remain usable (Law Art. 39).
- Texts saved: both from the Government's Official Gazette distribution host (congbaocdn.chinhphu.vn): the law as printed in Công báo No. 971+972 of 24 July 2025, and the decree as printed in Công báo No. 18 of 18 January 2026. Both are digitally signed gazette PDFs with a good text layer.
- Regulator: the specialised personal data protection agency, a unit of the Ministry of Public Security (Law Art. 33(1)(a); Decree Art. 39(1)), which also runs the National Portal on personal data protection (Decree Art. 39(2)).
- Small and start-up enterprises may choose not to apply the impact assessment and data protection staff rules for 5 years, and household businesses and micro enterprises are exempt from them, unless they run a personal data processing service, process sensitive data directly, or reach 100,000 data subjects (Law Art. 38(2), (3); Decree Art. 41).

## Who and what the law covers

- Applies to Vietnamese agencies, organisations and individuals; foreign ones in Vietnam; and foreign agencies, organisations and individuals "directly participating in or related to" the processing of personal data of Vietnamese citizens and of people of Vietnamese origin living in Vietnam with identity certificates (Law Art. 1(2)).
- Roles: data controller, data processor, "controller and processor" (one entity doing both), and third party (Law Art. 2; duties in Art. 37).
- Personal data is divided into basic and sensitive data; the lists are in the decree (Decree Arts. 3, 4). Basic data includes phone numbers, identifiers, digital account information and any other information tied to or helping identify a specific person (Decree Art. 3).
- Sensitive data expressly includes "data tracking behaviour and activity in the use of telecommunications services, social networks, online media services and other services in cyberspace" and location determined through positioning services (Decree Art. 4(1)(l), (h)). Household connection metadata is therefore very likely sensitive personal data in Vietnam.
- Prohibited acts include processing contrary to law, using another person's data unlawfully, appropriating or deliberately leaking data, and "buying, selling personal data, except where the law provides otherwise" (Law Art. 7(4)-(7)).

## Lawful bases and consent

- Consent is the default basis: it is the data subject's permission to process, unless the law provides otherwise (Law Art. 9(1)); the cases where consent is not needed are listed in Law Art. 19 (not read item by item).
- Consent is valid only if voluntary and given with knowledge of the data types, the purpose, the controller, and the data subject's rights and duties (Law Art. 9(2)).
- It must be expressed clearly and specifically in a form that can be printed or copied in writing, including electronic or verifiable formats (Law Art. 9(3)).
- Principles: consent per purpose; no bundling with a requirement to agree to other purposes; valid until changed; "silence or non-response is not consent" (Law Art. 9(4)).
- Permitted methods: writing, recorded call, text-message syntax, email, website, platform or application with a technical consent mechanism (Decree Art. 6(1)).
- The controller must store the consent and bears the burden of proof in a dispute (Decree Art. 6(2)).
- No default-consent settings and no unclear or misleading choices between agreeing and refusing (Decree Art. 6(3)).
- For sensitive data the data subject must be told that the data is sensitive (Decree Art. 6(4)).

## Rights of the individual

- Rights: to know about processing; to consent, refuse and withdraw consent; to view and correct; to request provision, erasure and restriction and to object; to complain, sue and claim damages; to ask for protective measures (Law Art. 4(1)).
- The controller must have clear processes, procedures and forms for exercising rights and make them known (Decree Art. 5(1)).
- Withdrawal, restriction and objection: reply within 2 working days, carry out within 15 days, 20 days where processors or third parties must stop, one extension of up to 15 days (Decree Art. 5(2)).
- View, correction and provision of data: reply within 2 working days, carry out within 10 days, 15 days where third parties must correct, one extension of up to 10 days (Decree Art. 5(3)).
- Erasure: reply within 2 working days, carry out within 20 days, 30 days where processors or third parties are involved, one extension of up to 20 days (Decree Art. 5(4)).
- Withdrawal and restriction requests must be in writing, including electronic form, and do not affect processing done before the request (Law Art. 10(2), (4)).
- No general data portability right was found; the right to "request provision" of one's data is the nearest equivalent (Law Art. 4(1)(d), Art. 15).
- The data subject also has duties, including to respect others' data and not to obstruct the controller's lawful duties (Law Art. 4(2), (3)).

## Security and breach notification

- The controller must apply appropriate management and technical measures, review and update them, prevent unlawful collection of personal data from its systems, equipment and services, and choose a suitable processor (Law Art. 37(1)(c), (đ), (h)).
- A processor may receive data only after a processing agreement, must process as agreed and apply protective measures (Law Art. 37(2)).
- Encryption and decryption of personal data are regulated (Law Art. 12, not read in detail); cloud processing rules are in Decree Art. 12 (reported by a secondary summary to require encryption at rest and in transit; the article was located but not read).
- Violation notification: a controller, controller-processor or third party that discovers a violation of personal data protection rules that may harm national defence, security, social order, or the life, health, honour, dignity or property of data subjects must notify the agency no later than 72 hours from discovery; a processor must promptly notify the controller (Law Art. 23(1)).
- The controller must make a written record confirming the violation and cooperate with the agency (Law Art. 23(2)).
- Content of the notice: nature of the violation (time, place, act, parties, data types and volume), contact of the data protection staff, possible consequences, and measures taken; filed with the agency or through the National Portal using Form 08 (Decree Art. 28).

## Cross-border transfers and data localization

- Cross-border transfer covers moving data stored in Vietnam to storage abroad, a party in Vietnam sending data to a party abroad, and anyone in Vietnam or abroad using a platform outside Vietnam to process personal data collected in Vietnam (Law Art. 20(1)).
- The transferor must prepare a cross-border transfer impact assessment dossier and send one original to the agency within 60 days from the first transfer (Law Art. 20(2)); it is done once and updated (Law Art. 20(3), Art. 22).
- The agency may inspect up to once a year or on incidents, and may order transfers stopped where the data may be used to harm national defence or security (Law Art. 20(4), (5)).
- Exemptions include a data subject transferring their own personal data across the border, and an employer storing its employees' data on cloud services (Law Art. 20(6)).
- Dossier updates are periodic every 6 months when there are changes, and immediate in listed cases (Law Art. 22(1), (2)).
- Fines for cross-border violations reach 5% of the previous year's revenue (Law Art. 8(4)).

## Retention and deletion

- Erasure or destruction is carried out when the data subject requests it and accepts the risks, when the purpose is completed, when the legal storage period ends, by decision of a competent authority, or by agreement (Law Art. 14(1)). Exceptions follow in Art. 14(2) (not read).
- A transfer agreement must state the processing period and the erasure requirement after the transfer purpose is completed (Decree Art. 7(1)(c)).

## Governance duties (officer, registration, records, impact assessments)

- Data protection staff: every agency and organisation must designate a qualified data protection unit or person, or hire a data protection service provider (Law Art. 33(2)); conditions and tasks are in Decree Arts. 13, 14.
- Processing impact assessment: the controller must prepare and keep a personal data processing impact assessment dossier and send one original to the agency within 60 days from the first day of processing (Law Art. 21(1)); the agency can require it to be completed (Law Art. 21(4)).
- Personal data processing services are a conditional business: the listed services include operating automated systems for controllers, scoring and rating data subjects, collecting personal data online from websites, applications and social networks, analysing and mining personal data, encrypting personal data in transit and storage, and automated processing using big data or artificial intelligence (Decree Art. 21). The provider must be an organisation established under Vietnamese law, with a Vietnamese citizen resident in Vietnam as the professional head, at least 3 qualified staff, suitable infrastructure, and accepted impact dossiers (Decree Art. 22), and must hold a certificate of eligibility (Decree Arts. 24, 25).

## Children and sensitive data

- For children and people lacking capacity the legal representative exercises the data subject's rights; processing a child's data in order to publish or disclose private-life information of a child aged 7 or over needs the consent of both the child and the legal representative (Law Art. 24(2)).
- Processing must stop when that consent is withdrawn or an authority requires it (Law Art. 24(3)).
- Sensitive data is listed in Decree Art. 4(1): racial or ethnic origin, political and religious views, private life and personal or family secrets, health, biometric and genetic data, sex life and orientation, crime data held by law enforcement, location from positioning services, electronic identity credentials and identity card images, bank and financial account and transaction data, online and telecom behaviour tracking data, and other data the law requires to be kept confidential. Organisations processing it must set access-limiting authorisation rules, processing procedures and security measures (Decree Art. 4(2)). Transfers of sensitive data require physical security of storage and transmission devices, encryption and anonymisation measures (Decree Art. 7(2)).
- Location data: no location tracking through radio-frequency identification or other technologies without consent; mobile application platforms must notify users of location data use and give tracking options (Law Art. 31(3)).

## Penalties and enforcement

- Violations lead to administrative sanctions or criminal liability, plus compensation for damage (Law Art. 8(1)).
- Maximum administrative fines for organisations: 10 times the proceeds of the violation for buying or selling personal data; 5% of the previous year's revenue for cross-border transfer violations; VND 3 billion for other violations, which is also the floor where the proceeds-based or revenue-based figure is lower (Law Art. 8(3)-(5)). Individuals face half (Law Art. 8(6)).
- A separate decree on administrative sanctions in cybersecurity and personal data protection was reported as still being drafted in early 2026 (Ministry of Public Security site, via search summary); its status is unknown.

## What MineDefender must build

- Treat "selling personal data" as prohibited unless the transaction fits a lawful "transfer" case; structure any customer-initiated data sale as a consent-based transfer under Law Art. 17(1)(a), which the law says is not buying or selling even when a fee is charged (Law Art. 7(6), Art. 17(2)).
- For every fee-based transfer, build a transparent technical mechanism through which the customer consents precisely and clearly to each individual transfer, knowing the exact purpose and the recipient (Decree Art. 7(3)(a)).
- Limit transferred data types to the stated purpose and forbid recipients from building data stores from transfers for any other purpose (Decree Art. 7(3)(c), (d)).
- Sign a transfer agreement with each recipient before any transfer, covering purpose, data subjects and data types, processing period and erasure, legal basis, protection duties, rights handling and violation cooperation (Decree Art. 7(1), (3)(e)).
- De-identify personal data before it is traded on any data exchange ("sàn dữ liệu") (Decree Art. 7(5)).
- Capture consent per purpose with a verifiable record of who consented, when and to what; never use pre-ticked or default consent; never treat silence as consent (Law Art. 9(3), (4); Decree Art. 6(1), (3)).
- Store consent records and be ready to prove consent (Decree Art. 6(2)).
- Do not make consent to other purposes a condition of the service (Law Art. 9(4)(b)).
- Classify connection and online-activity metadata as sensitive personal data, tell the customer so in the consent screen, and enforce role-based access limits and documented handling procedures for it (Decree Art. 4(1)(l), Art. 4(2), Art. 6(4)).
- Encrypt and physically secure sensitive data during any transfer to a recipient (Decree Art. 7(2)).
- Publish procedures and forms for rights requests and run timers: acknowledge every request within 2 working days; complete access and correction in 10 days, withdrawal, restriction and objection in 15 days, erasure in 20 days, with longer limits when processors or third parties must act (Decree Art. 5(1)-(4)).
- Propagate withdrawal, restriction, correction and erasure to processors and data recipients within the 15 to 30 day limits (Decree Art. 5(2)-(4)).
- Detect violations and notify the agency within 72 hours using Form 08 content, and keep a written incident record (Law Art. 23(1), (2); Decree Art. 28).
- As a processor, notify the controller promptly (Law Art. 23(1)).
- Prepare and file a processing impact assessment dossier within 60 days of starting to process Vietnamese data, and update it every 6 months when things change (Law Art. 21(1), Art. 22(1)).
- If Vietnamese data is stored or processed on infrastructure outside Vietnam, file a cross-border transfer impact dossier within 60 days of the first transfer (Law Art. 20(1)(c), (2)).
- Note that a customer moving their own data abroad is exempt from the cross-border dossier, which supports a design where the customer, not the company, initiates export (Law Art. 20(6)(c)).
- Designate qualified data protection staff or hire a licensed provider (Law Art. 33(2)).
- Check whether the product is a "personal data processing service" (online collection from applications, analysis and mining of personal data, encryption service, automated processing); if so it needs a Vietnamese-established entity and a certificate (Decree Arts. 21, 22, 24).
- Obtain the legal representative's action for children's accounts (Law Art. 24(2)).
- Do not collect or infer location data for tracking without consent (Law Art. 31(3)(a)).
- Prevent unlawful collection of personal data from the company's systems, devices and services, which covers the LocalDefender box (Law Art. 37(1)(h)).
- For behavioural or targeted advertising uses by data buyers, collection by tracking requires consent and an opt-out, a set retention time and deletion when no longer needed (Law Art. 28(8)).

## Open points and uncertainty

- Whether a customer being paid for their own data is lawful turns on Law Art. 7(6) and Art. 17(2) and Decree Art. 7(3). The decree allows fee-based transfers "to provide services to the data subject or to serve the lawful interests of the data subject"; whether a data marketplace fits that wording is not settled by the text and needs Vietnamese counsel.
- Law Art. 19 (processing without consent), Art. 14(2) (erasure exceptions), Art. 12 (encryption), Art. 29 (social networks and online services), Art. 30 (big data, artificial intelligence) and Decree Arts. 9 to 12 were located but not read in full.
- Because online-behaviour tracking data is listed as sensitive (Decree Art. 4(1)(l)), the small-enterprise exemptions in Law Art. 38(2), (3) probably do not apply to MineDefender (they exclude those who directly process sensitive data); this reading should be confirmed.
- Data localization under the cybersecurity legislation (Law on Cybersecurity and Decree 53/2022, and any 2025 to 2026 replacement) was not examined.
- The administrative sanctions decree for this field could not be confirmed as issued.
- All of this was read in Vietnamese by a non-native reader; terms such as "bên kiểm soát và xử lý" are rendered loosely.
