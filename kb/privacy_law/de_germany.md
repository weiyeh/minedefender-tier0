---
type: PrivacyLaw
title: "Germany: Federal Data Protection Act (BDSG) and TDDDG"
description: "Comprehensive: GDPR plus the Bundesdatenschutzgesetz of 30 June 2017 (in force 25 May 2018, last amended July 2026) and the TDDDG cookie rule; private bodies are supervised by the 16 Land authorities, the BfDI covers federal bodies and telecoms."
jurisdiction: "Germany"
code: de
region: Europe
status: comprehensive
law_name: "Bundesdatenschutzgesetz (BDSG) of 30 June 2017, BGBl. I S. 2097, last amended by Article 3 of the Act of 3 July 2026 (BGBl. 2026 I Nr. 199); Telekommunikation-Digitale-Dienste-Datenschutz-Gesetz (TDDDG) of 23 June 2021, BGBl. I S. 1982"
in_force: "2018-05-25"
regulator: "Land data protection authorities for private bodies (BDSG s. 40); Bundesbeauftragte fuer den Datenschutz und die Informationsfreiheit (BfDI) for federal bodies and telecommunications"
gdpr_relation: eu-member
official_source: "https://www.gesetze-im-internet.de/bdsg_2018/"
saved_text: [docs/privacy_law/de/de_bdsg_de.html, docs/privacy_law/de/de_bdsg_en.html, docs/privacy_law/de/de_tdddg_de.html]
read_depth: targeted
breach_notice_regulator: "72 hours (GDPR Art. 33; no national change for private bodies)"
breach_notice_individuals: "without undue delay if high risk (GDPR Art. 34); notification may not be used against the notifier in criminal or fine proceedings without consent (BDSG s. 42(4), s. 43(4))"
access_request_deadline: "one month, extendable by two (GDPR Art. 12(3)); national exceptions in BDSG s. 34"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "16 (GDPR Art. 8(1) default; the BDSG sets no lower age)"
dpo_required: "conditional: GDPR Art. 37 plus at least 20 persons constantly engaged in automated processing, or any processing needing a DPIA, or commercial processing for transfer or market research (BDSG s. 38(1))"
registration_required: "no"
data_localization: "none: GDPR Chapter V only"
cross_border_rule: "GDPR Chapter V (adequacy, safeguards, derogations)"
extraterritorial: yes
max_penalty: "GDPR Art. 83 fines (EUR 20 000 000 or 4 %); imprisonment up to three years for commercial unauthorised transfer of non-public data of many people (BDSG s. 42(1)); up to EUR 300 000 for cookie-rule breaches (TDDDG s. 28(1) no. 13, (2))"
tags: [privacy-law, de, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Germany: Federal Data Protection Act (BDSG) and TDDDG

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note is a working summary for engineering purposes and is not legal advice.

## Status and authoritative source

- Status: comprehensive. The GDPR applies directly; the BDSG supplements it and also transposes Directive (EU) 2016/680 in its Part 3 (ss. 45-84).
- BDSG: signed 30 June 2017, in force 25 May 2018. The official database copy saved on 2026-11-18 states it was last amended by Article 3 of the Act of 3 July 2026 (BGBl. 2026 I Nr. 199), with the status line "Zuletzt geaendert durch Art. 3 G v. 12.5.2026 I Nr. 139" and a remark that the July 2026 change is shown in the text but not yet finally processed. What the 2026 amending acts changed was not established.
- Official source: `https://www.gesetze-im-internet.de/bdsg_2018/` (Federal Ministry of Justice and Federal Office of Justice database). Saved: German full text `de_bdsg_de.html`; official English translation `de_bdsg_en.html` by the Language Service of the Federal Ministry of the Interior, which only reflects amendments up to the Act of 23 June 2021 and is therefore out of date for anything changed since.
- TDDDG (formerly TTDSG, renamed in 2024): saved in German as `de_tdddg_de.html`; the saved copy states it was last amended by Article 3 of the Act of 10 March 2026 (BGBl. 2026 I Nr. 64). No official English translation was found on the same site.
- Each of the 16 Laender also has its own data protection act for its public bodies; these are not relevant to a private company and were not saved.

## Who and what the law covers

- Private bodies: automated processing and filing systems, except purely personal or domestic activity by natural persons (BDSG s. 1(1), second sentence).
- Territorial reach for private bodies: processing in Germany; processing in the context of a German establishment; or a controller or processor with no establishment in the EU/EEA that falls within the scope of the GDPR (BDSG s. 1(4)).
- Other federal data protection rules take precedence over the BDSG (s. 1(2)); the TDDDG is such a rule for terminal equipment and telecommunications.

## Lawful bases and consent

- GDPR Arts. 6-7 apply. The BDSG adds grounds for private bodies to process for another purpose: to prevent threats to state or public security or prosecute crimes, or to establish, exercise or defend civil claims, unless the data subject's interests override (BDSG s. 24(1)).
- Special categories may be processed by private bodies for social security, preventive medicine and public health purposes, with "appropriate and specific measures" listed in the Act such as pseudonymisation, encryption, access logging and staff awareness (BDSG s. 22(1) no. 1, (2)).
- Employee data: processing for employment purposes and conditions for employee consent (BDSG s. 26). The first sentence of s. 26(1) was held incompatible with the GDPR in effect by the Court of Justice in C-34/21 (secondary knowledge, not from the saved text).
- Terminal equipment: storing information in, or accessing information already stored in, the end user's terminal equipment is only permitted with consent based on clear and comprehensive information, the consent to follow the GDPR standard (TDDDG s. 25(1)). No consent is needed where the sole purpose is transmitting a message over a public telecommunications network, or where it is strictly necessary to provide a digital service explicitly requested by the user (TDDDG s. 25(2)). The rule covers any terminal equipment, not only browsers.
- Recognised consent-management services are provided for (TDDDG s. 26).

## Rights of the individual

- GDPR rights apply, with national limits:
- Information duty on further processing may be skipped in listed cases, for instance where it would interfere with legal claims; reasons must be recorded in writing and information published generally instead (BDSG s. 32(1)-(2), s. 33(1) no. 2, (2)).
- Access may be refused where data are kept only because of statutory retention duties or only for data-protection monitoring or backup purposes, giving access would need disproportionate effort, and technical measures make other use impossible; the refusal reasons must be documented and told to the person (BDSG s. 34(1) no. 2, (2)).
- Erasure is replaced by restriction where erasure of non-automated data is impossible or disproportionate, and where erasure would conflict with statutory or contractual retention periods (BDSG s. 35(1), (3)).
- Automated decisions: an additional exception only for insurance contracts (BDSG s. 37).
- Scoring and credit reports: probability values about future behaviour used to decide on contracts must be based on a scientifically recognised method and must not rely solely on address data (BDSG s. 31(1)). The Court of Justice ruled on SCHUFA scoring in C-634/21 (secondary knowledge).

## Security and breach notification

- GDPR Arts. 32-34 apply unchanged for private bodies.
- A breach notification or communication may be used in criminal proceedings or fine proceedings against the notifying person only with that person's consent (BDSG s. 42(4), s. 43(4)).

## Cross-border transfers and data localization

- No national localisation rule in the BDSG for private bodies; GDPR Chapter V applies. (Part 3, ss. 78-81, on third-country transfers binds only law-enforcement authorities.)

## Retention and deletion

- No general national retention period in the BDSG. Where statutory or contractual retention periods block erasure, processing must be restricted instead (BDSG s. 35(3)).
- Commercial and tax retention periods (Commercial Code, Fiscal Code) apply to invoices and business letters; these were not read here.

## Governance duties (officer, registration, records, impact assessments)

- DPO: mandatory, beyond GDPR Art. 37, where as a rule at least 20 persons are constantly engaged in automated processing of personal data; and regardless of headcount where processing requires a DPIA under GDPR Art. 35 or personal data are processed commercially for the purpose of transfer, anonymised transfer, or market or opinion research (BDSG s. 38(1); confirmed in the current German text).
- A mandatory DPO has protection against dismissal and a confidentiality duty (BDSG s. 38(2) with s. 6(4), (5), (6)).
- Supervision: the Land authority where the company or its German establishment sits; with several establishments, the main-establishment rule is applied by analogy (BDSG s. 40(1)-(2)). Authorities may enter premises and access systems (s. 40(5)).
- No registration duty.

## Children and sensitive data

- No national digital consent age; the GDPR default of 16 applies (GDPR Art. 8(1)).
- Special categories: see BDSG s. 22 above.

## Penalties and enforcement

- GDPR Art. 83 fines are imposed under the Administrative Offences Act procedure; the regional court decides where a fine exceeds EUR 100 000 (BDSG s. 41(1)).
- Crime: deliberately and without authorisation transferring or making accessible, for commercial purposes, non-public personal data of a large number of people: up to three years or a fine (BDSG s. 42(1)). Unauthorised processing or fraudulent acquisition for payment or to enrich or harm: up to two years or a fine (s. 42(2)). Prosecuted only on complaint (s. 42(3)).
- National fine up to EUR 50 000 for consumer-credit information failures (BDSG s. 43(1)-(2)).
- Cookie rule: storing or accessing information contrary to TDDDG s. 25(1) is an administrative offence with a fine up to EUR 300 000 (TDDDG s. 28(1) no. 13, (2)).
- Data subjects may sue the controller or processor in the German court of their habitual residence (BDSG s. 44).

## What MineDefender must build

- Everything in the [EU GDPR build list](eu_european-union.md#what-minedefender-must-build) applies.
- Appoint and publish a DPO for Germany once a DPIA is required for the product or once personal data are processed commercially for the purpose of transfer (the data-sale feature), whatever the headcount (BDSG s. 38(1), second sentence).
- Treat any agent, app or script that writes to or reads from a customer's device (including the box's management app and any browser component) as needing prior opt-in consent unless strictly necessary for the service the user explicitly requested; keep an inventory that classifies each stored or read item as necessary or consent-based (TDDDG s. 25(1)-(2)).
- Log each refusal or limitation of an access, information or erasure request with its legal ground and reasons, since documentation is a statutory condition of the exception (BDSG s. 34(2), s. 32(2), s. 33(2)).
- Where backups or statutory archives cannot be erased, implement technical blocks that make any other use impossible and mark the records as restricted (BDSG s. 34(1) no. 2, s. 35(1), (3)).
- Sale of data in bulk without valid authorisation is a crime, so the sale pipeline must hard-block any export lacking a recorded valid consent for each person in the data set (BDSG s. 42(1)).
- If any score or probability value about customers is ever produced for contract decisions, document the scientific method and exclude address-only scoring (BDSG s. 31(1)).
- Breach routing table must hold the competent Land authority for the German establishment or, absent one, the authorities of the Laender where customers live (BDSG s. 40(1)-(2); GDPR Art. 55).
- German-language privacy notice and consent text for German consumers: GDPR Art. 12(1) intelligibility; no explicit language rule was found in the BDSG.

## Open points and uncertainty

- The content of the 2026 amendments (Acts of 12 May 2026 and 3 July 2026) was not identified; the sections relied on here (ss. 1, 22, 24, 31-38, 40-44) were checked against the current German text only for s. 1, s. 38 and the section headings, the rest was read in the 2021-state English translation.
- Whether the box's own collection of household traffic metadata engages the telecommunications secrecy rules of the TDDDG (ss. 3 ff.) was not analysed.
- Which Land authority is competent for a company with no German establishment is not settled by the BDSG text.
- Statements marked "secondary knowledge" about Court of Justice cases come from memory, not the saved files.
