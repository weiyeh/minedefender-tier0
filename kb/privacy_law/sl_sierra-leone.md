---
type: PrivacyLaw
title: "Sierra Leone: no general data protection law (bill pending)"
description: "Pending: no general data protection act is in force; a Data Protection and Right to Access Information Bill 2025 completed national validation on 7 November 2025 and had not been confirmed as passed by Parliament on 2026-11-18."
jurisdiction: "Sierra Leone"
code: sl
region: Africa
status: pending
law_name: "Data Protection and Right to Access Information Bill, 2025 (draft; not enacted)"
in_force: "n/a"
regulator: "none yet (the bill is reported to build on the Right to Access Information Commission)"
gdpr_relation: none
official_source: "https://moice.gov.sl/moice-concludes-final-national-validation-of-the-data-protection-and-right-to-access-information-bill-2025/"
saved_text: []
read_depth: not-read
breach_notice_regulator: "none (no general law)"
breach_notice_individuals: "none (no general law)"
access_request_deadline: "n/a"
erasure_right: no
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified"
dpo_required: "no (no general law)"
registration_required: "no (no general law)"
data_localization: "none: no general rule found"
cross_border_rule: "none in national law; ECOWAS Supplementary Act A/SA.1/01/10 on personal data protection applies at treaty level"
extraterritorial: no
max_penalty: "n/a"
tags: [privacy-law, sl, africa, pending]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Sierra Leone: no general data protection law (bill pending)

Back to the [privacy law index](README.md).

This note is a working summary for engineering purposes and is not legal advice.

## Status and authoritative source

- Status: pending. No general data protection or privacy statute is in force in Sierra Leone as of 2026-11-18, as far as web searches of that day could establish.
- What was found: the Ministry of Information and Civic Education (MoICE) reports nationwide consultations on "Sierra Leone's first data protection law", a pre-legislative session on a draft Data Protection and Right to Access Information Bill, and the conclusion of final national validation of the Data Protection and Right to Access Information Bill 2025 on 7 November 2025 (moice.gov.sl press pages). A further MoICE item reports that Cabinet approved a first National Data Protection Policy and authorised the Ministry to finalise the bill with the Attorney-General and table it in Parliament; its date was not established.
- No record of a first reading, passage or presidential assent was found. A secondary tracker reviewed in May 2026 still described the bill as not enacted. The Parliament site (parliament.gov.sl) presented a self-signed TLS certificate and could not be checked by script.
- No bill text was found on the MoICE pages reached, so nothing was saved (`saved: false`). The title of the bill varies between sources.
- `official_source` in the frontmatter points to the ministry's press page on the bill, not to a law.

## Who and what the law covers

- No general law. The following is background recalled from memory and not verified today: the Constitution of Sierra Leone 1991 protects the privacy of the home and other property (section 22); the Cybersecurity and Crime Act 2021 criminalises unauthorised access to and interception of data and contains procedural rules on data; the Right to Access Information Act 2013 governs access to public-sector information; the telecommunications legislation contains subscriber confidentiality rules.
- Sierra Leone is an ECOWAS member, and the ECOWAS Supplementary Act A/SA.1/01/10 on Personal Data Protection (2010) obliges member States to legislate; a secondary tracker calls it the de facto framework until the bill is enacted. It does not by itself create a national regulator.

## Lawful bases and consent

- None in a general statute. The draft bill's provisions were not read.

## Rights of the individual

- None in a general statute beyond constitutional privacy protection.

## Security and breach notification

- No general breach notification duty. Cybercrime legislation may impose duties on service providers; not verified.

## Cross-border transfers and data localization

- No general rule found.

## Retention and deletion

- No general rule found.

## Governance duties (officer, registration, records, impact assessments)

- None under a general law. If the bill is enacted, registration with a commission is likely, but this is not verified from the text.

## Children and sensitive data

- No general rule found.

## Penalties and enforcement

- None under a general law. Criminal penalties exist under the Cybersecurity and Crime Act 2021 for unlawful access and interception (not verified today).

## What MineDefender must build

- Apply the company's baseline controls (consent capture with proof, access and deletion on request, breach handling, security logging) to customers in Sierra Leone as a matter of policy, because no statute sets specific requirements (no general law; ECOWAS Supplementary Act A/SA.1/01/10 as the regional reference).
- Make sure the LocalDefender box records only the customer's own network metadata and never intercepts third-party communications, to stay clear of the interception offences in the cybercrime legislation (Cybersecurity and Crime Act 2021; section not verified).
- Keep a watch item on the Data Protection and Right to Access Information Bill 2025 and re-run this review when Parliament passes it (bill status per moice.gov.sl, 7 November 2025).
- Keep registration, DPO and transfer-control features configurable per country so that they can be switched on for Sierra Leone when the bill becomes law (bill not yet read).

## Open points and uncertainty

- Whether the bill was tabled or passed between May and November 2026 could not be confirmed either way; the absence of a report is not proof.
- The bill text was not obtained, so its requirements are unknown.
- The sectoral statements above come from memory and were not verified against texts today.
- Frontmatter fields for rights are set to `no` in the sense that no general statute grants them; constitutional or sectoral remedies may exist.
