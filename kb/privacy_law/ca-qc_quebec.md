---
type: PrivacyLaw
title: "Quebec (Canada): Private Sector Act as amended by Law 25"
description: "Comprehensive provincial private-sector law: CQLR c. P-39.1 as amended by S.Q. 2021, c. 25 (Law 25), phased in 2022-2024; regulator is the Commission d'accès à l'information; official text could not be downloaded on 2026-11-18."
jurisdiction: "Quebec, Canada"
code: ca-qc
region: Americas
status: comprehensive
law_name: "Act respecting the protection of personal information in the private sector, CQLR c. P-39.1, as amended by the Act to modernize legislative provisions as regards the protection of personal information, S.Q. 2021, c. 25 (Law 25)"
in_force: "1994-01-01; Law 25 amendments phased 2022-09-22, 2023-09-22, 2024-09-22"
regulator: "Commission d'accès à l'information du Québec (CAI)"
gdpr_relation: modelled-on-gdpr
official_source: "https://www.legisquebec.gouv.qc.ca/en/document/cs/P-39.1"
saved_text: []
read_depth: not-read
breach_notice_regulator: "promptly ('with diligence'), where the incident presents a risk of serious injury (s. 3.5, from memory, unverified)"
breach_notice_individuals: "promptly, where there is a risk of serious injury (s. 3.5, from memory, unverified)"
access_request_deadline: "30 days (s. 32, from memory, unverified)"
erasure_right: limited
portability_right: yes
consent_withdrawal: yes
child_consent_age: "14 (s. 4.1, from memory, unverified)"
dpo_required: "yes (s. 3.1, from memory, unverified)"
registration_required: "no"
data_localization: "conditional: a privacy impact assessment and written agreement are required before communicating data outside Quebec (s. 17, from memory, unverified)"
cross_border_rule: "privacy impact assessment showing adequate protection, plus written agreement (s. 17, from memory, unverified)"
extraterritorial: unclear
max_penalty: "penal fine up to CAD 25,000,000 or 4% of worldwide turnover; administrative penalty up to CAD 10,000,000 or 2% (ss. 90.12, 91, from memory, unverified)"
tags: [privacy-law, ca-qc, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Quebec (Canada): Private Sector Act as amended by Law 25

Back to the [privacy law index](README.md). Federal layer: [Canada](ca_canada.md).

## Status and authoritative source

- The official consolidation is on LégisQuébec (English: /en/document/cs/P-39.1; French: /fr/document/lc/P-39.1; PDF: /en/pdf/cs/P-39.1.pdf). On 2026-11-18 every request to www.legisquebec.gouv.qc.ca from this environment returned HTTP 502 (CloudFront could not reach the origin) or 403, on repeated attempts over about 40 minutes. CanLII returned 403 and Publications du Québec did not serve the annual statute. Nothing was saved (`saved: false`).
- IMPORTANT: because the text was not obtained, every section number in this note comes from the author model's prior knowledge of the Act as amended by Law 25 and has NOT been checked against the official text. Treat each citation as a pointer to verify, not as a quotation.
- The CAI site (cai.gouv.qc.ca) was reachable and confirms the topic structure (responsibility of enterprises, confidentiality incidents, consent, retention and destruction, sanctions) but its landing page cites no section numbers.

## Who and what the law covers

- Any person carrying on an enterprise in Quebec who collects, holds, uses or communicates personal information (s. 1, unverified).
- Applies in place of PIPEDA for processing inside Quebec; interprovincial and international flows also engage PIPEDA ([Canada](ca_canada.md)).

## Lawful bases and consent

- Consent must be "manifest, free and informed" and given for specific purposes, requested for each purpose in clear and simple language, separately from other information (s. 14, unverified).
- Express consent for sensitive personal information (s. 12, unverified).
- Collection limited to what is necessary for a serious and legitimate reason determined before collection (ss. 4-5, unverified).
- Technology that can identify, locate or profile a person must be disclosed and its functions must be off by default (s. 8.1, unverified).
- Products or services with privacy settings must default to the highest level of confidentiality (s. 9.1, unverified).

## Rights of the individual

- Access and rectification (ss. 27-28, unverified), with a response within 30 days (s. 32, unverified).
- Portability: computerized personal information collected from the person must be provided in a structured, commonly used technological format, on request also to a designated third party; in force 2024-09-22 (s. 27, unverified).
- Cessation of dissemination, de-indexing or re-indexing (s. 28.1, unverified).
- Information and human-review rights where a decision is based exclusively on automated processing (s. 12.1, unverified).

## Security and breach notification

- Security measures proportionate to sensitivity, purpose, quantity, distribution and medium (s. 10, unverified).
- "Confidentiality incident": take reasonable measures, and if it presents a risk of serious injury, promptly notify the CAI and the persons concerned (s. 3.5, unverified); keep a register of all incidents (s. 3.8, unverified).

## Cross-border transfers and data localization

- Before communicating personal information outside Quebec, conduct a privacy impact assessment covering sensitivity, purposes, safeguards and the legal framework of the destination; transfer only if protection is adequate, under a written agreement (s. 17, unverified).

## Retention and deletion

- When the purposes are achieved, destroy the information or anonymize it for serious and legitimate purposes (s. 23, unverified).

## Governance duties (officer, registration, records, impact assessments)

- The person with the highest authority is by default the "person in charge of the protection of personal information"; the role may be delegated in writing and the title and contact details must be published (s. 3.1, unverified).
- Governance policies and practices, published in summary (s. 3.2, unverified).
- Privacy impact assessment for any project to acquire, develop or overhaul an information system involving personal information (s. 3.3, unverified).
- Biometric databases must be declared to the CAI under the Act to establish a legal framework for information technology (ss. 44-45 of that Act, unverified).

## Children and sensitive data

- Consent for a minor under 14 is given by the holder of parental authority or tutor (s. 4.1, unverified).
- Sensitive information (medical, biometric or otherwise intimate) needs express consent (s. 12, unverified).

## Penalties and enforcement

- Administrative monetary penalties imposed by the CAI: up to CAD 10,000,000 or 2% of worldwide turnover (s. 90.12, unverified).
- Penal fines: CAD 15,000 to CAD 25,000,000 or 4% of worldwide turnover for legal persons (s. 91, unverified).
- Punitive damages of at least CAD 1,000 for intentional or grossly negligent infringement (s. 93.1, unverified).

## What MineDefender must build

- Per-purpose consent screens in plain language, separate from terms of service, with stored proof (s. 14, unverified).
- Express opt-in for any sensitive inference drawn from connection metadata (s. 12, unverified).
- Tracking, location or profiling functions switched off until the customer turns them on (s. 8.1, unverified).
- Most-private settings as the default in the LocalDefender and Tier 0 interfaces (s. 9.1, unverified).
- Export of the customer's data in a structured, commonly used format, also deliverable to a third party the customer names, within 30 days (ss. 27, 32, unverified).
- An incident register plus a serious-injury risk assessment that triggers prompt notice to the CAI and to customers (ss. 3.5, 3.8, unverified).
- A privacy impact assessment before hosting or sending Quebec data outside Quebec, and a written agreement with each recipient, including any data buyer outside Quebec (s. 17, unverified).
- A privacy impact assessment for the system itself before launch or overhaul (s. 3.3, unverified).
- Destruction or anonymization at end of purpose (s. 23, unverified).
- An age gate that requires parental consent under 14 (s. 4.1, unverified).
- Published name and contact of the person in charge, and published governance policy summary (ss. 3.1, 3.2, unverified).
- French-language notices and interfaces for Quebec customers (Charter of the French Language; not a privacy-law citation, unverified).

## Open points and uncertainty

- The whole note is unverified against the official text; re-run the download of https://www.legisquebec.gouv.qc.ca/en/pdf/cs/P-39.1.pdf and check every section number.
- Five leftover files in docs/privacy_law/ca-qc/ are saved HTTP 502 error pages, not the law; they could not be removed by this agent (a safety check blocked the removal) and should be deleted by hand.
- Regulations under Law 25 (confidentiality incidents; anonymization) were not saved.
- This note is a research summary, not legal advice.
