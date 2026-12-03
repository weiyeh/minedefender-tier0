---
type: PrivacyLaw
title: "Namibia: no data protection law yet (Data Protection Bill pending)"
description: "Pending: Namibia has no enacted general data protection law as of November 2026; a Data Protection Bill is reported to have cleared the Cabinet Committee on Legislation but no enactment or confirmed tabling was found; only the constitutional privacy right and sector rules apply."
jurisdiction: "Namibia"
code: na
region: Africa
status: pending
law_name: "Data Protection Bill (draft, not enacted); Namibian Constitution, Article 13"
in_force: "n/a"
regulator: "none yet (the Communications Regulatory Authority of Namibia regulates communications)"
gdpr_relation: none
official_source: "https://laws.parliament.na/Bill-register"
saved_text: [docs/privacy_law/na/na_constitution-annotated-lac-mirror_en.pdf]
read_depth: targeted
breach_notice_regulator: "none (no enacted law)"
breach_notice_individuals: "none (no enacted law)"
access_request_deadline: "none (no enacted law)"
erasure_right: no
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified"
dpo_required: "no (no enacted law)"
registration_required: "no (no enacted law)"
data_localization: "none: no enacted rule found"
cross_border_rule: "none enacted"
extraterritorial: unclear
max_penalty: "none (no enacted data protection law)"
tags: [privacy-law, na, africa, pending]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Namibia: no data protection law yet (Data Protection Bill pending)

Back to the [privacy law index](README.md).

This note is a working summary for engineering, not legal advice.

## Status and authoritative source

- Status: pending. No enacted general data protection law was found.
- What was searched: web searches on 18 November 2026 for the Bill's status (two queries), the National Assembly site (bills page and its content index), the ICT ministry site (unreachable from this environment), the communications regulator's site, and the Legal Assistance Centre's bills directory.
- What the searches returned (all secondary, press and trackers): a Namibian newspaper report from August 2025 that the Government planned to table the Bill in September 2025; a January 2026 news report that the Bill had completed stakeholder consultations and was ready for re-submission to the Cabinet Committee on Legislation; a later 2026 report that the Committee had approved it and that it had gone to the Ministry of Justice and Labour Relations for review; and a 2026 business guide expecting promulgation by the end of 2026. One web tracker claims the Bill was tabled in the National Assembly in late October 2025; that claim conflicts with the January 2026 report and was not confirmed.
- The National Assembly site lists no Data Protection Bill among its published bills, but that site's bill list appears not to have been updated since early 2025, so this is weak evidence.
- No official text of the Bill was obtained, so its content is not described here.
- Saved: an annotated consolidation of the Namibian Constitution from the Legal Assistance Centre (a non-governmental mirror), for Article 13.

## Who and what the law covers

- Constitution, Article 13(1): "No persons shall be subject to interference with the privacy of their homes, correspondence or communications save as in accordance with law and as is necessary in a democratic society" for listed interests. This binds the State and, through Article 5 and the courts, can be invoked against others; it creates no detailed duties for a company.
- Sector rules exist in the Communications Act 8 of 2009 (administered by the Communications Regulatory Authority of Namibia) and in financial sector laws (prior knowledge; texts not retrieved or read).

## Lawful bases and consent

- No statutory lawful-basis or consent scheme is in force. Contract and common-law privacy (the actio iniuriarum, prior knowledge) are the practical constraints.

## Rights of the individual

- No statutory access, correction, erasure or portability rights are in force.
- Constitutional privacy right (Article 13) enforceable through the courts (Article 25, heading seen in the saved text).

## Security and breach notification

- No general security or breach notification duty is in force.
- A Cybercrime Bill was also in preparation in 2026 according to search results (a policy institute briefing and news reports); not enacted as far as found.

## Cross-border transfers and data localization

- No enacted rule found.

## Retention and deletion

- No enacted rule found.

## Governance duties (officer, registration, records, impact assessments)

- None in force.

## Children and sensitive data

- No enacted data protection rule. Article 15 of the Constitution covers children's rights generally (heading seen in the saved text).

## Penalties and enforcement

- None under data protection law. Civil claims for invasion of privacy remain possible (prior knowledge).

## What MineDefender must build

- No Namibia-specific statutory build requirement exists today; apply the product's baseline (consent records, access and deletion, breach process) so that communications privacy under Article 13 of the Constitution is respected (Constitution art 13(1)).
- Keep the customer's network metadata confidential and disclose it only on the customer's instruction or a lawful demand, since correspondence and communications privacy is the protected interest (Constitution art 13(1)).
- Track the Data Protection Bill: once enacted it is expected to add a supervisory authority and controller duties, and the design should be able to switch on registration, breach notification and transfer controls for Namibia without re-architecture (no citation; forward-looking, based on secondary reports only).

## Open points and uncertainty

- Whether the Data Protection Bill has been tabled, passed or signed between the last dated report found and 18 November 2026 is unknown; the session's web search budget ran out before a final check could be made.
- The Bill's text and therefore its deadlines, age thresholds, localization and penalty rules are unknown here.
- The ICT ministry site could not be reached, so the official draft could not be saved.
- Statements about the Communications Act, financial sector rules and common-law privacy are from prior knowledge and were not checked against texts.
- The saved Constitution is a non-governmental annotated copy; only Article 13 was read.
