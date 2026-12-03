---
type: PrivacyLaw
title: "Laos: Law on Electronic Data Protection (No. 25/NA, 2017)"
description: "Comprehensive in form but limited: Law on Electronic Data Protection No. 25/NA of 12 May 2017 covers electronic data across sectors, with a 2018 implementing instruction; overseen by the Ministry of Technology and Communications; no dedicated personal data protection law was found enacted."
jurisdiction: "Laos"
code: la
region: Asia-Pacific
status: comprehensive
law_name: "Law on Electronic Data Protection No. 25/NA, dated 12 May 2017"
in_force: "unknown"
regulator: "Ministry of Technology and Communications (MTC)"
gdpr_relation: none
official_source: "https://laoofficialgazette.gov.la/index.php?r=site/display&id=1216"
saved_text: [docs/privacy_law/la/la_law-electronic-data-protection-25-na-2017_lo.pdf, docs/privacy_law/la/la_instruction-2126-mtc-2018-electronic-data-protection_lo.pdf]
read_depth: not-read
breach_notice_regulator: "none (per DLA Piper guide; article unknown)"
breach_notice_individuals: "none (per DLA Piper guide; article unknown)"
access_request_deadline: "unknown"
erasure_right: limited
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified"
dpo_required: "conditional (staff for sensitive data, per DLA Piper guide; article unknown)"
registration_required: "unknown"
data_localization: "none: none reported; not verified in the text"
cross_border_rule: "consent of the data owner, no conflict with Lao law, and assurance the recipient can protect the data (per DLA Piper guide; article unknown)"
extraterritorial: unclear
max_penalty: "unknown"
tags: [privacy-law, la, asia-pacific, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Laos: Law on Electronic Data Protection (No. 25/NA, 2017)

Back to the [privacy law index](README.md).

This note is a working summary for engineers. It is not legal advice. The official text is a scanned Lao-language PDF with no text layer and no official English translation was found, so the law itself was NOT read. Every statement about its content below comes from a secondary source, the DLA Piper "Data Protection Laws of the World" page for Laos (last modified 27 March 2026), used as a finding aid, and carries no verified article number unless stated.

## Status and authoritative source

- Status: recorded as comprehensive because the law is general and cross-sector, but it is narrower than a modern data protection act: it covers data in electronic form, has no independent regulator, and (per the secondary source) no breach notification duty.
- Verified on the Lao Official Gazette site (laoofficialgazette.gov.la, Ministry of Justice): the entry "Law on Electronic Data Protection" (ກົດໝາຍ ວ່າດ້ວຍການປົກປ້ອງຂໍ້ມູນເອເລັກໂຕຣນິກ), type: law, issued by the National Assembly, responsible agency: Ministry of Technology and Communications, document date 12 May 2017, published in the gazette 5 October 2017. The saved PDF (17 scanned pages) opens with Presidential Decree No. 117 of 23 June 2017 promulgating the law (first page viewed as an image).
- Also saved from the gazette: the ministry's Instruction on the Implementation of the Law on Electronic Data Protection, dated 8 August 2018, gazetted 17 August 2018 (6 scanned pages).
- The date of entry into force was not established (it depends on a clause in the unread text).
- New law: a web search on 18 November 2026 found a "draft law on personal data protection" listed on Open Development Mekong with no date and no evidence of adoption, and no sign that the National Assembly passed a personal data protection law in 2025 or 2026. The DLA Piper page does not mention a new or draft law.
- Regulator: the Ministry of Technology and Communications (per the gazette entry; DLA Piper adds that LaoCERT receives incident reports).

## Who and what the law covers

- Per DLA Piper: the law protects electronic data of individuals, legal entities and organisations (it cites "Article 3, Section 12" for the personal data definition) and classes data as general, sensitive (also translated "specific") and prohibited; sensitive data is covered by Article 10 and examples are in the 2018 Instruction (Section 3).
- Scope outside Laos is not addressed by the sources found.

## Lawful bases and consent

- Per DLA Piper: consent of the data owner is required to collect any data, general or sensitive, and the owner must approve access, use and disclosure of sensitive data. How consent must be obtained is not described.
- Per DLA Piper: at collection the owner must be told the data administrator's identity, the purpose, the data types and their rights.

## Rights of the individual

- Per DLA Piper: a right to amend data, a right to stop transfers to third parties, and a right to deletion on request or when the purpose expires. A general right of access is not stated there.

## Security and breach notification

- Per DLA Piper: data administrators must designate a team or employee for sensitive data, keep safeguards and backups, run an annual risk assessment, protect system access and resolve adverse events promptly.
- Per DLA Piper: there is no mandatory breach notification in this law; reporting (to LaoCERT) is voluntary. A 2020 Bank of the Lao PDR decree imposes notification duties on financial service providers only.

## Cross-border transfers and data localization

- Per DLA Piper: sending data out of Laos requires the owner's consent and must not contravene Lao law; the sender should ensure the recipient can protect the data and encrypt important financial and accounting records. No localization rule is reported.

## Retention and deletion

- Per DLA Piper: deletion when the collection purpose expires or on the owner's request. No fixed periods reported.

## Governance duties (officer, registration, records, impact assessments)

- Per DLA Piper: designated staff for sensitive data and an annual risk assessment. No registration duty reported.

## Children and sensitive data

- No rule on children reported. "Sensitive" (or "specific") data is a category of the law (Article 10 per DLA Piper) needing the owner's approval for access, use and disclosure.

## Penalties and enforcement

- The law's own penalties are not described in the sources found. Per DLA Piper, the Penal Code of 2017 punishes disclosure of another person's private confidential information causing damage with 3 to 6 months' imprisonment and a fine of LAK 3 to 10 million; enforcement bodies are the ministry, the economic police and the courts.
- Other instruments named by DLA Piper: Law on Cyber Crime (2015), Law on Electronic Transactions (2022), and a 2020 decision on protection of consumers using telecommunications and internet services. None was obtained.

## What MineDefender must build

- Obtain and record the customer's consent before collecting any connection data, and separate approval before any access, use or disclosure of sensitive data (Law on Electronic Data Protection, per DLA Piper; sensitive data Article 10; other article numbers not verified).
- Tell the customer at collection who the administrator is, the purpose, the data types and their rights (per DLA Piper; article not verified).
- Provide correction, deletion on request and at purpose expiry, and a way to stop transfers to third parties (per DLA Piper; article not verified).
- Obtain the customer's consent before sending their data out of Laos and document the recipient's ability to protect it (per DLA Piper; article not verified).
- Keep backups, access controls and an annual risk assessment record (per DLA Piper; article not verified).
- Have the Lao text and the 2018 Instruction translated before launch in Laos; nothing in this list has been checked against the statute.

## Open points and uncertainty

- The statute and instruction are saved but unread (scanned Lao); a certified translation is needed. All content statements are second-hand.
- Entry-into-force date, penalties in the law itself, extraterritorial reach and any registration duty are unknown.
- Whether a dedicated personal data protection law or a cybersecurity law has been adopted since mid-2025 could not be confirmed either way; the search budget ran out before a second check.
- Classifying this jurisdiction as "comprehensive" rather than "sectoral" is a judgment call; the owner may prefer to treat Laos as weakly regulated.
