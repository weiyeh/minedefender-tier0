---
type: PrivacyLaw
title: "China: Personal Information Protection Law (PIPL), Data Security Law, Cybersecurity Law"
description: "Comprehensive: PIPL in force since 2021-11-01, alongside the Data Security Law (2021-09-01) and the Cybersecurity Law (2017-06-01, amended with effect 2026-01-01); lead regulator is the Cyberspace Administration of China."
jurisdiction: "China"
code: cn
region: Asia-Pacific
status: comprehensive
law_name: "Personal Information Protection Law of the People's Republic of China (adopted 2021-08-20, Presidential Order No. 91); Data Security Law (2021-06-10); Cybersecurity Law (2016-11-07, amended by NPCSC Decision of 2025-10-28)"
in_force: "2021-11-01"
regulator: "Cyberspace Administration of China (CAC, national cyberspace department) coordinating; sector ministries and public security organs also enforce"
gdpr_relation: none
official_source: "http://www.npc.gov.cn/npc/c2/c30834/202108/t20210820_313088.html"
saved_text: [docs/privacy_law/cn/cn_pipl_zh.html, docs/privacy_law/cn/cn_pipl_en_p1.html, docs/privacy_law/cn/cn_pipl_en_p2.html, docs/privacy_law/cn/cn_pipl_en_p3.html, docs/privacy_law/cn/cn_dsl_zh.html, docs/privacy_law/cn/cn_dsl_en_p1.html, docs/privacy_law/cn/cn_dsl_en_p2.html, docs/privacy_law/cn/cn_csl-2025-amendment-decision_zh.html, docs/privacy_law/cn/cn_csl-2025-consolidated_zh.html, docs/privacy_law/cn/cn_cross-border-data-flow-provisions-2024_zh.html, docs/privacy_law/cn/cn_network-data-security-regulations-2024_zh.html, docs/privacy_law/cn/cn_pi-export-certification-measures-2025_zh.html]
read_depth: targeted
breach_notice_regulator: "immediately; no hour figure in the PIPL itself (PIPL Art. 57); incident reporting 'as prescribed' (CSL Art. 27 as renumbered 2025)"
breach_notice_individuals: "immediately, unless measures taken effectively avoid harm; the regulator may still order notification (PIPL Art. 57)"
access_request_deadline: "'in a timely manner', no number of days (PIPL Art. 45)"
erasure_right: yes
portability_right: limited
consent_withdrawal: yes
child_consent_age: "14 (guardian consent below 14; PIPL Art. 31)"
dpo_required: "conditional (PIPL Art. 52: processors above a CAC-set volume; Art. 53: overseas processors must appoint a representative in China)"
registration_required: "conditional (no general registration; standard-contract filing, security-assessment application and representative reporting: PIPL Art. 38, 53; Cross-border Provisions Art. 7-8)"
data_localization: "conditional: critical information infrastructure operators and processors above CAC thresholds must store personal information in China (PIPL Art. 40; CSL Art. 39)"
cross_border_rule: "one of: CAC security assessment, certification, or CAC standard contract, plus notice and separate consent; volume-based exemptions (PIPL Art. 38-39; Cross-border Provisions 2024 Art. 3-8)"
extraterritorial: yes
max_penalty: "RMB 50 million or 5% of the previous year's turnover, plus business suspension and licence revocation (PIPL Art. 66)"
tags: [privacy-law, cn, asia-pacific, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# China: Personal Information Protection Law (PIPL), Data Security Law, Cybersecurity Law

Back to the [privacy law index](README.md).

This note is a working summary for engineering, not legal advice.

## Status and authoritative source

- Status: comprehensive. Three statutes apply together.
- Personal Information Protection Law (PIPL): adopted 2021-08-20, in force 2021-11-01 (PIPL Art. 74). No amendment to the PIPL was found as of 2026-11-18. Official text: National People's Congress site, `npc.gov.cn` (saved, Chinese). Official English translation published on the NPC English site (saved in three pages).
- Data Security Law (DSL): adopted 2021-06-10, in force 2021-09-01 (DSL Art. 55). Saved in Chinese (npc.gov.cn) and in the NPC English translation (two pages).
- Cybersecurity Law (CSL): adopted 2016-11-07, in force 2017-06-01; amended by the NPC Standing Committee Decision of 2025-10-28, in force 2026-01-01 (text of the Decision, last paragraph). The Decision renumbers the articles: for example the old Art. 21 (graded protection) is now Art. 23, the old Art. 37 (localization) is now Art. 39, and the old Art. 41-44 (personal information) are now Art. 43-46. Saved: the Decision from npc.gov.cn, and a consolidated text as republished by the National Administration of State Secrets Protection (`gjbmj.gov.cn`), which is a government republication, not the promulgating body's own page. No official English translation of the amended CSL was found.
- Cross-border measures saved: Provisions on Promoting and Regulating Cross-border Data Flows (CAC Order No. 16, 2024-03-22, in force on publication; State Council Gazette copy); Network Data Security Management Regulations (State Council Order No. 790, in force 2025-01-01; Gazette copy); Measures for Certification of Personal Information Export (CAC and SAMR, in force 2026-01-01, Art. 19; CAC site).
- Not saved (exist, and are still in force where not overridden): Measures for Security Assessment of Data Exports (CAC Order No. 11, 2022) and Measures on the Standard Contract for Export of Personal Information (CAC Order No. 13, 2023). The 2024 Provisions prevail over both where they differ (Cross-border Provisions Art. 13, per the saved text).
- Regulator: the national cyberspace department (CAC) coordinates; State Council departments and local counterparts act within their remit (PIPL Art. 60).

## Who and what the law covers

- Processing of personal information of natural persons inside China (PIPL Art. 3 para. 1).
- Extraterritorial: processing outside China of personal information of people in China, where the purpose is to provide products or services to them, to analyse or assess their behaviour, or in other cases set by law (PIPL Art. 3 para. 2).
- "Personal information" is any information relating to an identified or identifiable natural person recorded electronically or otherwise, excluding anonymised information (PIPL Art. 4). Network connection metadata tied to a household or account falls inside this definition on its wording.
- A "personal information processor" is the party that independently decides the purposes and means of processing (PIPL Art. 73), roughly the GDPR controller. An entrusted party processes on the processor's behalf under contract (PIPL Art. 21).
- Household exemption: a natural person processing for personal or household affairs is outside the law (PIPL Art. 72). This helps the customer, not the company operating the service.
- The CSL applies to building, operating, maintaining and using networks in China (CSL Art. 2); the DSL applies to data processing in China and to processing abroad that harms China's national security or public interest (DSL Art. 2).

## Lawful bases and consent

- Seven bases: consent; necessity for a contract with the individual or for HR management; statutory duties; public-health emergencies or protecting life, health and property; news reporting in the public interest; reasonable processing of information already lawfully disclosed; other cases in laws and administrative regulations (PIPL Art. 13). There is no "legitimate interests" basis.
- Consent must be voluntary, explicit and fully informed; a change of purpose, method or data category needs fresh consent (PIPL Art. 14).
- Withdrawal must be offered in a convenient way and does not affect earlier processing (PIPL Art. 15). Service may not be refused for withholding or withdrawing consent unless the processing is necessary for the service (PIPL Art. 16).
- Notice before processing: processor name and contact, purposes and methods, categories, retention period, how to exercise rights (PIPL Art. 17).
- Separate consent is required to provide personal information to another processor (PIPL Art. 23), to disclose it publicly (PIPL Art. 25), to process sensitive personal information (PIPL Art. 29) and to send it abroad (PIPL Art. 39).
- Consent-based processing rules are detailed further in the Network Data Security Management Regulations Art. 21-22.

## Rights of the individual

- To know, decide, restrict and refuse processing (PIPL Art. 44).
- Access and copy, to be provided "in a timely manner" (PIPL Art. 45 para. 1-2).
- Portability: transfer to a processor designated by the individual where conditions set by the CAC are met (PIPL Art. 45 para. 3); the conditions are in the Network Data Security Management Regulations Art. 25.
- Correction and supplementation (PIPL Art. 46).
- Deletion in five cases, including purpose achieved, service ended or retention expired, and consent withdrawn (PIPL Art. 47).
- Explanation of processing rules (PIPL Art. 48); rights of close relatives over a deceased person's data (PIPL Art. 49).
- Automated decision-making: transparency and fairness, no unreasonable differential pricing, an easy opt-out from personalised marketing, and a right to an explanation and to refuse decisions made solely by automated means that have a major impact (PIPL Art. 24).
- The processor must run a mechanism to receive and handle requests and give reasons for refusal; the individual may sue on refusal (PIPL Art. 50).

## Security and breach notification

- Required measures: internal management rules, classified management of personal information, encryption and de-identification, access permissions and staff training, an incident response plan (PIPL Art. 51).
- Regular compliance audits (PIPL Art. 54).
- Breach: on actual or possible leak, tampering or loss, take remedial measures immediately and notify the authorities and the individuals; the notice lists categories, causes, possible harm, remedial measures and contact details (PIPL Art. 57). Individuals need not be notified if the measures effectively avoid harm, unless the authority orders it (PIPL Art. 57).
- Network operators must follow the graded cybersecurity protection scheme, keep network logs for at least six months, and classify, back up and encrypt important data (CSL Art. 23 as renumbered).
- Network operators must have an incident response plan and report incidents to the competent department as prescribed (CSL Art. 27; Network Data Security Management Regulations Art. 11).
- Data processors must run a whole-lifecycle data security management system (DSL Art. 27).

## Cross-border transfers and data localization

- A transfer abroad needs one of: a CAC security assessment, certification by a specialised institution, or the CAC standard contract with the overseas recipient (PIPL Art. 38).
- The individual must be told the recipient's name and contact, purposes, methods, categories and how to exercise rights against the recipient, and must give separate consent (PIPL Art. 39).
- A personal information protection impact assessment is required before any transfer abroad (PIPL Art. 55(4)).
- Localization: critical information infrastructure operators, and processors handling personal information above CAC thresholds, must store it in China and pass a security assessment before export (PIPL Art. 40; CSL Art. 39).
- Thresholds (Cross-border Provisions 2024): a security assessment is required for critical information infrastructure operators, for important data, and for exports of personal information of 1,000,000 or more people, or sensitive personal information of 10,000 or more people, counted from 1 January of the year (Art. 7); a standard contract or certification is required for 100,000 to under 1,000,000 people (non-sensitive) or under 10,000 people (sensitive) (Art. 8); exemptions include transfers necessary for a contract with the individual and exports of non-sensitive personal information of fewer than 100,000 people in the year by a non-CII operator (Art. 5).
- Personal information stored in China may not be handed to foreign judicial or law-enforcement bodies without approval of the Chinese authorities (PIPL Art. 41; DSL Art. 36).
- Certification route details are in the Measures for Certification of Personal Information Export, in force 2026-01-01 (Art. 19 of those Measures).

## Retention and deletion

- Retention must be the minimum time necessary for the purpose, unless a law or administrative regulation says otherwise (PIPL Art. 19).
- The processor must delete on its own initiative when a deletion ground arises; if a statutory retention period is still running or deletion is technically difficult, processing must stop except for storage and necessary security measures (PIPL Art. 47).
- Network logs: at least six months (CSL Art. 23(3)). This is a floor that pulls against minimisation.
- On account cancellation the data must be deleted or anonymised (Network Data Security Management Regulations Art. 24).

## Governance duties (officer, registration, records, impact assessments)

- A person in charge of personal information protection is required once processing reaches a CAC-set volume; the name and contact are published and reported to the authority (PIPL Art. 52). The PIPL does not state the number.
- An overseas processor caught by Art. 3 para. 2 must set up a body or appoint a representative in China and report it (PIPL Art. 53; reporting channel in Network Data Security Management Regulations Art. 26).
- Impact assessment in advance, with records, for sensitive personal information, automated decision-making, entrusting or providing data to others, publication, and transfers abroad (PIPL Art. 55); content of the assessment in Art. 56, which also sets a three-year retention for the report and processing records.
- Processors of personal information of 10 million or more people take on the duties of important-data processors (Network Data Security Management Regulations Art. 28, 30).
- Large platforms have extra duties including an independent supervisory body and periodic social responsibility reports (PIPL Art. 58).
- No general registration of processing.

## Children and sensitive data

- Personal information of minors under 14 is sensitive personal information (PIPL Art. 28).
- Guardian consent and special processing rules are required for under-14s (PIPL Art. 31).
- Sensitive personal information covers biometrics, religious belief, specific identity, medical health, financial accounts, whereabouts and under-14 data; it may be processed only for a specific purpose with sufficient necessity and strict protection (PIPL Art. 28), with separate consent (PIPL Art. 29) and an extra notice of necessity and impact (PIPL Art. 30).

## Penalties and enforcement

- Ordinary violations: correction order, warning, confiscation of illegal gains, suspension of the offending application; on refusal to correct, a fine up to RMB 1 million and RMB 10,000 to 100,000 for responsible individuals (PIPL Art. 66 para. 1).
- Grave violations: fine up to RMB 50 million or 5% of the previous year's turnover, business suspension, licence revocation, fines of RMB 100,000 to 1 million on responsible individuals and a ban from senior roles (PIPL Art. 66 para. 2).
- Civil liability with a reversed burden: the processor is liable unless it proves it was not at fault (PIPL Art. 69); public-interest suits by procuratorates and consumer bodies (PIPL Art. 70).
- CSL fines for failing security duties: RMB 10,000 to 50,000, rising to RMB 50,000 to 500,000 on refusal or harm (CSL Art. 61 as amended); the 2025 amendment adds mitigation by reference to the Administrative Penalty Law (CSL Art. 73).
- DSL fines for failing data security duties start at RMB 50,000 to 500,000 (DSL Art. 45).

## What MineDefender must build

- Record an explicit, informed consent event (who, when, what notice text, what purposes) before any collection of connection metadata from a user in China, since consent or contract necessity is needed and there is no legitimate-interests basis (PIPL Art. 13, 14).
- Show a pre-collection notice stating processor identity and contact, purposes, methods, data categories, retention period and how to exercise rights, in clear Chinese (PIPL Art. 17).
- Capture a separate, individually recorded consent for each of: sharing data with any buyer or other processor, naming the recipient, purpose and categories (PIPL Art. 23); any export outside China (PIPL Art. 39); any sensitive category (PIPL Art. 29).
- Treat the customer's "sell my data" action as a provision to another processor: present the buyer's name and contact, purpose and categories and store the separate consent, and bind the buyer to the stated scope (PIPL Art. 23).
- Provide a withdrawal control as easy as the grant, and stop processing and delete on withdrawal (PIPL Art. 15, 47(3)).
- Do not make the service conditional on consent to processing that the service does not need (PIPL Art. 16).
- Provide in-product access and copy of the customer's data, served promptly (PIPL Art. 45).
- Provide an export in a form that can be transferred to another processor the customer designates (PIPL Art. 45 para. 3; Network Data Security Management Regulations Art. 25).
- Provide correction and deletion functions, and an intake and tracking mechanism for requests that records the reason for any refusal (PIPL Art. 46, 47, 50).
- Implement a retention schedule per data category with automatic deletion at expiry, and a "storage only" locked state where deletion is legally or technically blocked (PIPL Art. 19, 47).
- Keep network logs for at least six months on any network operated in China (CSL Art. 23(3)).
- Encrypt or de-identify personal information, enforce role-based access, and keep an incident response plan (PIPL Art. 51).
- Build breach detection that can trigger immediate notification to the authority and to affected customers with categories, cause, harm, remedial steps and contact (PIPL Art. 57).
- Keep hosted data of customers in China on infrastructure in China unless a transfer mechanism is in place, and count exported individuals per calendar year against the 100,000 and 1,000,000 thresholds (PIPL Art. 38, 40; Cross-border Provisions Art. 5, 7, 8).
- Run and store a personal information protection impact assessment before sharing with buyers, exporting, or using automated decisions, and keep it for three years (PIPL Art. 55, 56).
- If any pricing or offer is made by automated decision, provide an opt-out from personalisation and an explanation channel (PIPL Art. 24).
- Add an age gate: accounts of under-14s need guardian consent and are sensitive data (PIPL Art. 28, 31).
- If the company serves China from abroad, appoint and report a representative in China (PIPL Art. 53).
- Do not respond to a foreign authority's request for data stored in China without Chinese approval (PIPL Art. 41; DSL Art. 36).
- Schedule regular compliance audits and keep their results (PIPL Art. 54).

## Open points and uncertainty

- The hour-level incident reporting clock is not in the three statutes. A CAC measure on national cybersecurity incident reporting (reported in secondary sources as in force from 2025-11-01, with short hour-level deadlines) was not located on an official site and not saved; the deadline must be confirmed before launch.
- The volume at which a protection officer is mandatory (PIPL Art. 52) is set by CAC rules; commentary cites 1,000,000 individuals under the 2025 compliance audit measures, which I did not save or verify.
- The consolidated amended CSL is a government republication (gjbmj.gov.cn); the national law database (flk.npc.gov.cn) requires JavaScript and could not be downloaded by script. Article numbers above follow that republication and the Decision.
- CAC Orders No. 11 (2022) and No. 13 (2023) were not saved; the standard-contract clauses themselves were not read.
- Whether household network metadata would ever be classed as "important data" depends on sector and regional catalogues not reviewed here (DSL Art. 21).
- The English PIPL and DSL texts are NPC translations; the Chinese text governs.
- Hong Kong and Macau have separate regimes; see [Hong Kong](hk_hong-kong.md) and [Macau](mo_macau.md).
