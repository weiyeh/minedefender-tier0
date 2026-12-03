---
type: PrivacyLaw
title: "Papua New Guinea: no data protection law yet (Data Governance and Data Protection Bill 2026)"
description: "Pending: no general data protection law is enacted; a fifth-draft Data Governance and Data Protection Bill 2026 was put to public consultation in August 2026; the bill would make NICTA the interim National Data Authority."
jurisdiction: "Papua New Guinea"
code: pg
region: Asia-Pacific
status: pending
law_name: "None enacted; draft Data Governance and Data Protection Bill 2026 (proposed fifth version)"
in_force: "n/a"
regulator: "none today; the bill would deem the National Information and Communications Technology Authority (NICTA) to be the National Data Authority"
gdpr_relation: none
official_source: "https://www.ict.gov.pg/Draft%20Bill/DGDP%20Act%202026%20Fifth%20Draft_PublicConsultation.pdf"
saved_text: [docs/privacy_law/pg/pg_data-governance-data-protection-bill-2026-draft5_en.pdf]
read_depth: targeted
breach_notice_regulator: "none (bill: without undue delay and where feasible within 72 hours, cl 72(1))"
breach_notice_individuals: "none (bill: cl 73, not read in detail)"
access_request_deadline: "none (bill: 30 days, cl 63(2))"
erasure_right: no
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified (bill: 13, cl 61(1))"
dpo_required: "no (bill: conditional Data Governance Officer, cl 50(1))"
registration_required: "no"
data_localization: "none today: the bill would require notice of offshore storage and bar offshore storage of raw biometric data (cl 83(2), cl 60(4))"
cross_border_rule: "none today (bill: adequacy, authorised safeguards, express consent or contract necessity, cl 81(1))"
extraterritorial: unclear
max_penalty: "n/a (bill: up to K1,000,000 for a body corporate, cl 60(7))"
tags: [privacy-law, pg, asia-pacific, pending]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Papua New Guinea: no data protection law yet (Data Governance and Data Protection Bill 2026)

Back to the [privacy law index](README.md).

This note is a working summary for engineers. It is not legal advice. The frontmatter describes the law in force today, which has no general data protection rules. Bill clauses are shown in brackets and are not law.

## Status and authoritative source

- No general data protection statute is in force. A 2024 UNCTAD study, "Gap Analysis of Cyberlaws in Pacific Small Island Developing States", says "Papua New Guinea does not have any specific data protection laws" (finding aid).
- The Department of Information and Communications Technology published a "Proposed Draft 5th Version" of the Data Governance and Data Protection Bill 2026 for public consultation, announced on 6 August 2026. The saved file is that draft from `ict.gov.pg`.
- A PwC newsletter of September 2026 (finding aid) says the minister asked for the digital bills to be expedited to Parliament. No source found shows the bill was tabled or passed by 18 November 2026.
- The bill would come into operation by notice in the National Gazette (enacting words and cl 2 of the draft).
- The PacLII legislation database for Papua New Guinea could not be searched because it blocks scripted access.

## Who and what the law covers

- Today: the Constitution, s 49, gives "the right to reasonable privacy in respect of his private and family life, his communications with other persons and his personal papers and effects" (quoted in the UNCTAD study).
- Today: the National Information and Communications Technology Act 2009, s 267, makes it an offence for a person supplying an ICT service to intercept, use, disclose or record communications without consent (UNCTAD study; statute not read).
- Bill: it would apply to anyone carrying on an activity in Papua New Guinea, to controllers and processors established there wherever processing happens, and to processing "relating to the offering of goods or services to persons in Papua New Guinea" (cl 7(2)). It would bind the State (cl 8).

## Lawful bases and consent

- Today: no general rule.
- Bill: lawful bases are in cl 57 and consent in cl 58 (located, not read in detail). When consent is withdrawn the controller must stop processing within 14 days (cl 58(4)).

## Rights of the individual

- Today: none under a data protection statute.
- Bill: rights to be informed, access within 30 days, rectification within 14 days, erasure within 30 days, restriction, portability, objection, a prohibition on automated decisions affecting rights, human review, and compensation (cl 62 to cl 71).

## Security and breach notification

- Today: no general breach notification duty was found.
- Bill: a controller must notify the Authority "without undue delay and, where feasible, within 72 hours of becoming aware" (cl 72(1)). Notification to data subjects is in cl 73 and processor duties in cl 74 (not read in detail).
- Bill: biometric data "must be encrypted at the point of collection" (cl 60(3)).

## Cross-border transfers and data localization

- Today: no general rule.
- Bill: a transfer abroad needs an adequacy finding by the Authority, authorised safeguards such as prescribed standard contractual clauses, express consent after a risk warning, or contract necessity (cl 81(1)). Onward transfers must meet the same test (cl 81(4)).
- Bill: a controller that stores or processes personal data outside Papua New Guinea "must notify the Authority of the location" and ensure consistent protection (cl 83(2)).
- Bill: government agencies must keep restricted data and citizens' personal data in the country unless authorised (cl 83(1)). Raw biometric data and root cryptographic keys may never be stored or processed offshore (cl 60(4), cl 82(4)).

## Retention and deletion

- Today: no general rule.
- Bill: lifecycle stages cover archiving and destruction (cl 44, cl 45, not read in detail).

## Governance duties (officer, registration, records, impact assessments)

- Today: none.
- Bill: a Data Governance Officer for agencies, for large-scale processors of sensitive data, and for large-scale systematic monitoring or AI systems that materially affect individuals (cl 50(1)). Records of processing (cl 51), "transaction-level access and disclosure logs" (cl 52), and impact assessments (cl 53) are also provided for.

## Children and sensitive data

- Today: no general rule.
- Bill: parental consent under 13 and the child's own consent from 13 (cl 61(1)). The privacy notice must be age-appropriate and available in Tok Pisin where the child is in Papua New Guinea (cl 61(2)). Profiling or behavioural advertising aimed at children is banned (cl 61(3)). Data collected from a child without consent must be deleted within 7 days (cl 61(4)).
- Bill: sensitive personal data and biometric data have their own clauses (cl 59, cl 60).

## Penalties and enforcement

- Today: none under a data protection statute.
- Bill: fines vary by clause; the highest seen is K1,000,000 for a body corporate and K100,000 or 5 years for a natural person, for biometric data offences (cl 60(7)). Unlawful cross-border transfer carries up to K300,000 for a body corporate (cl 81(5)).

## What MineDefender must build

Nothing is required by a data protection statute today. The items below prepare for the bill and are marked as such.

- Keep customer communications confidential, since interception or disclosure by an ICT service supplier is already an offence (National Information and Communications Technology Act 2009, s 267, per the UNCTAD study).
- Bill: make the breach workflow able to report to the Authority within 72 hours (cl 72(1)).
- Bill: support access within 30 days, rectification within 14 days and erasure within 30 days (cl 63(2), cl 64(2), cl 65(2)).
- Bill: stop processing within 14 days of a consent withdrawal (cl 58(4)).
- Bill: keep transaction-level logs of access and disclosure (cl 52).
- Bill: keep a register of every hosting location outside Papua New Guinea, ready to notify the Authority (cl 83(2)).
- Bill: obtain express consent after a risk warning before a customer's data is sold to a foreign buyer (cl 81(1)(c)).
- Bill: add an age gate at 13, a Tok Pisin privacy notice for children, and a 7-day deletion job for data collected from a child without consent (cl 61).
- Bill: never collect raw biometric data, which could not be stored offshore at all (cl 60(4)).

## Open points and uncertainty

- Whether the bill has been tabled, amended or passed since August 2026 is not known. Clause numbers will change.
- Only selected clauses of the 39-page draft were read.
- The constitutional and telecommunications provisions are quoted from the UNCTAD study, not from the statutes.
- Whether existing law reaches a foreign company is unclear.
