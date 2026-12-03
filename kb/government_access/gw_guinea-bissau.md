---
type: GovernmentAccessLaw
title: "Guinea-Bissau: government access to data"
description: "The Constitution, which required a judicial authority's order to enter a home without consent, was suspended by the November 2025 coup; the Code of Criminal Procedure could not be read and no cybercrime or provider-disclosure law was found."
jurisdiction: "Guinea-Bissau"
code: gw
region: Africa
constitutional_home_protection: "unknown (Constitution, Art. 48, suspended since the coup of 26 November 2025; a transitional charter says fundamental rights remain, not read)"
constitutional_communications_secrecy: "unknown (Constitution, Art. 48, suspended)"
home_search_authority: "unknown: Code de Processo Penal (Decreto-Lei 5/93) not read; under the suspended Constitution, the competent judicial authority (Art. 48(2))"
home_search_warrantless_exceptions: "consent (Constitution Art. 48(2), suspended); others unknown"
provider_content_authority: "unknown"
provider_metadata_authority: "unknown"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: no cybercrime or electronic evidence statute found"
interception_authority: "unknown"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown"
intelligence_access_without_court: "unknown"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: constitution suspended and the Superior Council of the Judiciary dissolved in December 2025 (International IDEA Democracy Tracker); before the coup no failures to respect privacy protections were reported (US State Department 2023)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Guinea_Bissau_1996?lang=en", "https://www.idea.int/democracytracker/report/guinea-bissau/december-2025", "http://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/guinea-bissau/", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, gw, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Guinea-Bissau: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/gw_guinea-bissau.md).

## Plain summary

Guinea-Bissau's Constitution said that the home and private communications are inviolable and that entry into a home without consent can be ordered only by the competent judicial authority. That Constitution was suspended after the military coup of 26 November 2025, and a transitional charter now applies; we could not read the charter. We also could not read the Code of Criminal Procedure, and we found no law on cybercrime, on electronic evidence, or on the duties of service providers. The judiciary's governing council was dissolved by the military authorities in December 2025. No statement to customers about the hosted copy or the home can be supported at present.

## Constitutional protection of the home and of communications

- Constitution of 1984 as amended to 1996 (English translation on Constitute), Art. 48(1): "The State recognizes the citizens' right to the inviolability of the home, correspondence and other means of private communication, except in cases expressly provided for in the law in relation to criminal proceedings." Art. 48(2): "Entrance into a domicile without consent can only be ordered by the competent judicial authority in the cases and in the manner prescribed by law."
- The same text nullifies evidence obtained by "wrongful interference with privacy, residence, in correspondence or telecommunications".
- International IDEA's Democracy Tracker (December 2025) reports a coup on 26 November 2025, that "the constitution remains suspended", and that a transitional charter providing for a one-year transition was adopted on 4 December 2025. A press report returned by web search says the charter states that fundamental rights remain intact; the charter was not read. Whether the transition has ended by today was not verified.

## Search and seizure in the home

- The Code de Processo Penal, approved by Decreto-Lei 5/93 of 13 October 1993 according to a web search summary, was not read. Under the suspended Constitution the competent judicial authority orders entry without consent.

## Access to data held by a service provider

- Not established. No cybercrime or electronic evidence statute was found. A draft electronic transactions law of 2025 is saved under docs/privacy_law/gw/ and was not examined for this note because it is a draft.

## Interception and real-time collection

- Not established.

## Data retention duties

- Not established.

## Intelligence and national security access

- Not established.

## Secrecy, notice and transparency

- Not established.

## Compelled decryption and assistance

- Not established.

## Cross-border requests

- Guinea-Bissau is not listed as party, signatory or invited state on the Council of Europe Budapest Convention list (archived snapshot of 14 August 2026).
- No CLOUD Act executive agreement with the United States: none is listed for this country on the US Department of Justice CLOUD Act resources page (opened 2026-11-19).

## What MineDefender must build

- Nothing can be specified from law that was not read. Before any deployment, commission local counsel to read the transitional charter or any restored constitution, the Code de Processo Penal, the telecommunications law, and any cybercrime text adopted since.
- Generic controls to have ready regardless: a legal-process intake that records the authority and the document shown; a sealed audit record per request; a delayed-notice queue; internal transparency counters; minimal data and no customer keys on the hosted copy.
- Given the suspension of the constitution and the dissolution of the judicial council reported in December 2025, treat judicial safeguards as uncertain in practice.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the constitutional instrument now in force, the Code of Criminal Procedure (searches, seizure, interception), and any rule on disclosure, retention or secrecy for service providers.

## Open points and uncertainty

- Unverified: all statutory points; the content and current status of the transitional charter; whether constitutional order has been restored by 2026-11-19.
- The US State Department's 2023 statement that there were no reports of failures to respect privacy protections predates the coup.
- This note is research, not legal advice.
