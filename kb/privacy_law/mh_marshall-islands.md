---
type: PrivacyLaw
title: "Marshall Islands: Personal Data Protection Act 2025 (government bodies only)"
description: "Sectoral: the Personal Data Protection Act 2025 (P.L. 2025-43) binds only core national government ministries and agencies, not private companies; administered by the Economic Policy, Planning and Statistics Office; effective date read as about 7 October 2026 but not certain."
jurisdiction: "Marshall Islands"
code: mh
region: Asia-Pacific
status: sectoral
law_name: "Personal Data Protection Act 2025, P.L. 2025-43, codified at 6 MIRC Chapter 4"
in_force: "unknown"
regulator: "Economic Policy, Planning and Statistics Office (competent authority for government bodies only)"
gdpr_relation: none
official_source: "https://rmiparliament.org/cms/images/LEGISLATION/PRINCIPAL/2025/2025-0043/2025-0043_1.pdf"
saved_text: [docs/privacy_law/mh/mh_personal-data-protection-act-2025_en.pdf]
read_depth: full
breach_notice_regulator: "none"
breach_notice_individuals: "none"
access_request_deadline: "none"
erasure_right: no
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified"
dpo_required: "no"
registration_required: "no"
data_localization: "none: no rule found"
cross_border_rule: "none for private companies"
extraterritorial: no
max_penalty: "none: courts may not award compensation against a ministry; remedies are orders such as injunctions (§411)"
tags: [privacy-law, mh, asia-pacific, sectoral]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Marshall Islands: Personal Data Protection Act 2025 (government bodies only)

Back to the [privacy law index](README.md).

This note is a working summary for engineers. It is not legal advice.

## Status and authoritative source

- The Marshall Islands has a statute called the Personal Data Protection Act 2025, source P.L. 2025-43, codified as Title 6, Chapter 4 of the Marshall Islands Revised Code. The saved file is the official codified text from the Nitijela (parliament) legislation site.
- The Act is an act "to promote the protection of personal data of natural persons in the Republic of the Marshall Islands by core Government ministries and agencies" (long title). It does not regulate private companies. It is recorded here as `sectoral`.
- Effective date: the header of the official text says "Commencement: October 7, 2025", but §418 says the chapter "will take effect twelve (12) months after the date of certification". If 7 October 2025 is the certification date, the Act took effect on 7 October 2026. This reading is not confirmed, so `in_force` is recorded as unknown.
- One section is numbered "§103" in a chapter that otherwise runs §401 to §418, and §405(b) refers to "section 106"; these look like numbering slips in the official text.
- A 2024 UNCTAD study (finding aid) recorded that the Marshall Islands "does not have specific data protection laws"; that predates this Act.
- Web search results list two other 2025 laws on PacLII, a Digital Transformation and Identity Verification Act with a section on protection of personal data and a Cybercrimes Act. PacLII blocked scripted access and these were not read.

## Who and what the law covers

- The chapter "applies to core Government ministries and agencies that may collect, use, store, process, disclose, or transfer personal data of natural persons in the Republic" (§103).
- "Core Government ministries and agencies" are national executive branch bodies, not state-owned enterprises (§405(c)).
- A "data controller" or "data processor" is a core government body "or any third party acting on behalf of" one (§405(d)-(e)). A contractor to a ministry is therefore within the definitions.
- Law enforcement, national security, non-personal data and lawfully public information are excluded (§404).
- The Constitution says "all persons shall be free from unreasonable intrusions into their privacy" (Article II, section 13, as quoted in the UNCTAD study; not read in the original).

## Lawful bases and consent

- There are no lawful bases or consent rules for private companies.
- Government bodies must follow six principles: legitimate purpose, data minimization, accuracy, retention, integrity and security, and accountability (§409).

## Rights of the individual

- A natural person residing in the Republic who is injured by improper administration of the chapter may sue the ministry or agency (§410(1)).
- Each ministry must set up a complaints process (§414(1)).
- No access, erasure, portability or consent-withdrawal rights are stated.

## Security and breach notification

- Government bodies must secure personal data "using appropriate technical or organizational measures" and limit staff access (§409(e)).
- There is no breach notification duty.

## Cross-border transfers and data localization

- The Act has no cross-border or localization rule. It covers sharing between ministries under a "safe harbor" (§415).

## Retention and deletion

- Government bodies may keep identifiable data "only as long as necessary" (§409(d)).

## Governance duties (officer, registration, records, impact assessments)

- Ministries must record their implementation actions and complaints each year and report to the competent authority by 1 July (§413).
- The competent authority reports yearly to the Minister for the Nitijela (§412).
- Nothing applies to private companies.

## Children and sensitive data

- "Sensitive personal data" is defined, and includes "financial data" (§405(n)), but no special rule attaches to it in the text.
- Children are not mentioned.

## Penalties and enforcement

- A court may order an injunction, mandamus, correction or deletion of inaccurate information, policy changes, or a public statement (§411(1)).
- "A court may not impose compensatory relief" against a ministry (§411(2)).
- There are no fines.

## What MineDefender must build

- No system requirement arises for a private company selling to households, because the Act applies only to core government ministries and agencies (§103).
- If MineDefender ever processes personal data on behalf of a Marshall Islands ministry, apply the six principles to that data: purpose limits, minimization, accuracy, retention limits, security with access limits, and accountability records (§405(d)-(e), §409).
- As a baseline with no statutory force here, keep the same consent, access, deletion and breach functions built for stricter countries, since the constitutional privacy right exists (Article II, section 13, per the UNCTAD study).

## Open points and uncertainty

- The effective date depends on the certification date, which was not confirmed.
- The Digital Transformation and Identity Verification Act 2025 and the Cybercrimes Act 2025 were not read; they may contain rules that reach private services.
- Telecommunications confidentiality rules, if any, were not checked.
- The official alphabetical list of Acts was checked only for titles beginning with "P".
