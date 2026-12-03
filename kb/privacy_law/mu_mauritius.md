---
type: PrivacyLaw
title: "Mauritius: Data Protection Act 2017"
description: "Comprehensive law: Data Protection Act 2017 (Act No. 20 of 2017), in operation since 15 January 2018; regulator is the Data Protection Office headed by the Data Protection Commissioner."
jurisdiction: "Mauritius"
code: mu
region: Africa
status: comprehensive
law_name: "Data Protection Act 2017 (Act No. 20 of 2017)"
in_force: "2018-01-15"
regulator: "Data Protection Office (Data Protection Commissioner)"
gdpr_relation: modelled-on-gdpr
official_source: "https://mauritiusassembly.govmu.org/mauritiusassembly/wp-content/uploads/2023/03/act2017.pdf"
saved_text: [docs/privacy_law/mu/mu_data-protection-act-2017_en.pdf]
read_depth: targeted
breach_notice_regulator: "without undue delay and, where feasible, not later than 72 hours (s.25(1))"
breach_notice_individuals: "without undue delay where a high risk is likely; not required if data was rendered unintelligible (s.26)"
access_request_deadline: "one month, extendable by one further month (s.37(5))"
erasure_right: yes
portability_right: no
consent_withdrawal: yes
child_consent_age: "16 (s.30)"
dpo_required: "yes: every controller designates an officer responsible for data protection compliance (s.22(2)(e))"
registration_required: "yes (s.14)"
data_localization: "none"
cross_border_rule: "proof of appropriate safeguards to the Commissioner, explicit consent after being informed of risks, or necessity grounds (s.36)"
extraterritorial: yes
max_penalty: "fine up to MUR 200,000 and imprisonment up to 5 years (s.43(1))"
tags: [privacy-law, mu, africa, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Mauritius: Data Protection Act 2017

Back to the [privacy law index](README.md).

## Status and authoritative source

- Status: comprehensive. The Data Protection Act 2017 (Act No. 20 of 2017) was passed by the National Assembly on 8 December 2017 and assented to on 22 December 2017 (text, enacting pages). It comes into operation on a date fixed by Proclamation (s.58); that date was 15 January 2018 (from the agent's background knowledge, not from the saved file).
- It repealed the Data Protection Act 2004 (s.56).
- Regulator: the Data Protection Office, headed by the Data Protection Commissioner (s.4-5).
- Source: the saved PDF is the Act as published by the National Assembly of Mauritius. The Data Protection Office site (dataprotection.govmu.org) returned HTTP 503 for its document files, including a file named `Documents/2026/regulations.pdf` linked from its home page.

## Who and what the law covers

- Automated processing and manual processing in a filing system (s.3(3)); binds the State (s.3(1)).
- Not applicable to purely personal or household activity (s.3(4)(b)).
- Applies to a controller or processor established in Mauritius, or not established there but using equipment in Mauritius for processing other than transit (s.3(5)); the latter must nominate a representative established in Mauritius (s.3(6)).
- Ordinary residents and those operating through an office, branch or agency are treated as established (s.3(7)).

## Lawful bases and consent

- Lawful processing requires consent or necessity for contract, legal obligation, vital interests, public interest or official authority, legitimate interests of the controller or a third party, or historical, statistical or scientific research (s.28(1)).
- Unlawful processing is an offence: up to MUR 100,000 and 5 years (s.28(2)).
- Conditions for consent: the controller bears the burden of proof, consent may be withdrawn, and conditioning a service on unnecessary consent is weighed against validity (s.24).
- Collection notice content, including storage period and intended transfers abroad (s.23).

## Rights of the individual

- Access: confirmation and a copy, free of charge, with a written reply within one month, extendable by a further month (s.37(1), 37(5)); refusals reasoned within one month (s.37(6)).
- Automated individual decision making, including profiling (s.38).
- Rectification without undue delay, erasure and restriction (s.39).
- Right to object (s.40); exercise of rights (s.41).
- No data portability section appears in the arrangement of sections.

## Security and breach notification

- Security of processing (s.31) and prior security check (s.32).
- Breach: notify the Commissioner without undue delay and where feasible within 72 hours, giving reasons for delay (s.25(1)); a processor notifies the controller without undue delay (s.25(2)).
- Communicate to data subjects without undue delay when a high risk is likely; exception where the data was rendered unintelligible, for example by encryption (s.26).

## Cross-border transfers and data localization

- Transfer to another country where the controller has given the Commissioner proof of appropriate safeguards; or explicit consent after information about the risks; or necessity (contract, public interest, legal claims, vital interests, limited compelling legitimate interests); or from a public register (s.36(1)).
- The Commissioner may demand proof and may prohibit, suspend or condition transfers (s.36(4)).
- No localization rule in the Act.

## Retention and deletion

- Storage limitation is among the principles (s.21); the collection notice must state the storage period (s.23(2)(h)).
- Duty to destroy personal data when the purpose has lapsed (s.27).

## Governance duties (officer, registration, records, impact assessments)

- No person may act as controller or processor unless registered with the Commissioner (s.14); application content includes destination countries and security measures (s.15); changes notified within 14 days (s.17); renewal (s.18).
- Controllers must be able to demonstrate compliance, keep a record of processing operations, perform impact assessments, and designate an officer responsible for data protection compliance (s.22, s.33, s.34).
- Prior authorisation or consultation with the Commissioner for high-risk processing (s.35).

## Children and sensitive data

- No processing of the personal data of a child below 16 unless a parent or guardian consents; the controller must make reasonable efforts to verify (s.30).
- Special categories of personal data are governed by s.29.

## Penalties and enforcement

- Enforcement notices (s.9), entry and search (s.11), compliance audits (s.46).
- Unlawful disclosure and offering to sell unlawfully obtained personal data are offences; an advertisement that personal data is for sale counts as an offer to sell (s.42).
- General penalty: fine up to MUR 200,000 and imprisonment up to 5 years (s.43(1)). There is no turnover-based administrative fine in the Act.
- Appeals to the ICT Appeal Tribunal within 21 days (s.51).

## What MineDefender must build

- Register as controller (and processor) with the Data Protection Office before processing, declaring purposes, recipients, destination countries and safeguards, and notify changes within 14 days (s.14, s.15, s.17).
- Nominate a representative established in Mauritius if not established there, because the home box is equipment used in Mauritius (s.3(5)(b), s.3(6)).
- Designate an officer responsible for data protection compliance (s.22(2)(e)).
- Keep a record of processing operations and be able to demonstrate compliance (s.22(2)(b), s.33).
- Record consent so it can be proved and provide withdrawal (s.24).
- Provide the collection notice with storage period and transfer information (s.23).
- Answer access requests with a copy free of charge within one month (s.37).
- Provide rectification, erasure, restriction and objection workflows (s.39-40).
- Provide human review safeguards for automated decisions (s.38).
- Detect breaches and notify the Commissioner within 72 hours; notify customers where high risk (s.25-26).
- Encrypt data so that breached data is unintelligible (s.26(3)(a), s.31).
- File proof of appropriate safeguards with the Commissioner, or collect explicit risk-informed consent, before storing or sending data outside Mauritius (s.36(1)).
- Obtain and verify parental consent for under-16s (s.30).
- Delete data when the purpose lapses (s.27).
- Ensure any marketplace listing of customer data is based on lawfully obtained data and purpose-compatible disclosure, since offering unlawfully disclosed data for sale is an offence (s.42).
- Run a DPIA before large-scale monitoring and consult the Commissioner if high risk remains (s.34-35).

## Open points and uncertainty

- The commencement date (15 January 2018) comes from background knowledge and was not confirmed in a saved source.
- Amendments after 2017 and the 2026 regulations file on the Data Protection Office site could not be downloaded (HTTP 503); the note reflects the Act as passed.
- Mauritius has had a pending application for EU adequacy and is party to Council of Europe Convention 108+; neither was checked for this note.
- This note is a technical reading aid, not legal advice.
