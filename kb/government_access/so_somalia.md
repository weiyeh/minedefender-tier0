---
type: GovernmentAccessLaw
title: "Somalia: government access to data"
description: "Article 19 of the Provisional Constitution forbids entry, search or surveillance of a home without a reasoned order from a judge; the laws on access to hosted data and interception could not be read, and warrantless searches are reported."
jurisdiction: "Somalia"
code: so
region: Africa
constitutional_home_protection: "yes (Provisional Constitution 2012, Art. 19(1): reasoned order from a judge)"
constitutional_communications_secrecy: "unknown (no express clause on secrecy of correspondence found in the text searched; Art. 19 covers surveillance of the home)"
home_search_authority: "judge: Provisional Constitution 2012, Art. 19(1); Criminal Procedure Code not read"
home_search_warrantless_exceptions: "none found in the constitutional text; Criminal Procedure Code not read"
provider_content_authority: "unknown: criminal procedure, communications and cybercrime texts not read"
provider_metadata_authority: "unknown: criminal procedure, communications and cybercrime texts not read"
provider_subscriber_data_authority: "unknown: criminal procedure, communications and cybercrime texts not read"
hosted_service_in_scope: "unclear: no provider definition could be read"
interception_authority: "unknown: National Communications Act 2017 and intelligence agency law not read"
interception_capability_duty: "unknown: no primary text read"
data_retention_mandate: "unknown (no primary text read)"
intelligence_access_without_court: "unknown: National Intelligence and Security Agency law (2023) not read"
gag_order: "unknown: no primary text read"
notice_to_person: "unknown (no primary text read)"
compelled_decryption: "unknown (no primary text read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: US State Department 2023 report says authorities reportedly searched property without warrants"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Somalia_2012?lang=en", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/somalia/", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: []
tags: [government-access, so, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Somalia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/so_somalia.md).

## Plain summary

Somalia's Provisional Constitution gives the home strong written protection: entry, search or surveillance is not allowed without a reasoned order from a judge, and the order must be read to the occupier first. We could not read the criminal procedure code, the communications law or the intelligence agency law, so the rules for demanding a hosted copy from a provider are unknown. Reports say authorities have searched property without warrants. A cybersecurity law was reported passed in January 2026 and a cybercrime bill was reported to be before parliament, so the framework is changing. The federal law may also not be applied uniformly across federal member states and Somaliland.

## Constitutional protection of the home and of communications

Provisional Constitution of 2012, Art. 19 (read in the Constitute Project text): "(1) The home and other dwellings of the person shall be inviolable, and their entry, search or surveillance shall not be allowed without a reasoned order from a judge. (2) Any such order must be read properly to the occupier of the dwelling before entry". A search of the text found no separate clause on the secrecy of correspondence or communications; constitutional amendments adopted since 2012 were not checked.

## Search and seizure in the home

The constitutional rule above is the only primary text read. The Criminal Procedure Code, which would set out who applies for the judge's order and any flagrant-offence or urgency exceptions, was not read. The US State Department reports that, although the private home was inviolable under the Provisional Constitution, "authorities reportedly searched property without warrants" (secondary).

## Access to data held by a service provider

Not established from primary text. The National Communications Act of 2017 and any regulations on lawful interception, SIM registration or record keeping were not retrieved. Who may order a provider to hand over stored content, traffic data or subscriber data is unknown. Any law-enforcement exemption in the data protection law is described in the [privacy law note](../privacy_law/so_somalia.md).

## Interception and real-time collection

Not established from primary text.

## Data retention duties

Not established. No retention rule was read, and none could be ruled out.

## Intelligence and national security access

Not established from primary text. The US State Department reports that a law of March 2023 granted the National Intelligence and Security Agency the ability to detain and interrogate terrorism suspects (secondary); whether it also covers access to data or interception is unverified.

## Secrecy, notice and transparency

Not established. No rule on provider secrecy, on notice to the affected person or on transparency reporting was read.

## Compelled decryption and assistance

Not established. No rule on key disclosure or on licensing of encryption was read.

## Cross-border requests

Somalia does not appear among the Parties, signatories or invited states on the Council of Europe Budapest Convention page (Internet Archive snapshot of 14 August 2026). No CLOUD Act agreement with the United States was found. Mutual legal assistance rules were not researched.

## What MineDefender must build

- Do not deploy a hosted (Tier 0) instance in Somalia until local counsel has established the provider-access, interception, retention and licensing rules; they could not be confirmed (see Open points).
- A home search requires a judge's reasoned order under Art. 19; apply the same expectation to demands on us as a matter of policy, while recognising that no statute confirming it for providers was read.
- If an instance were deployed: a legal-process intake that records who issued each demand, the stated legal basis and the signature, and escalates every demand to counsel.
- A preservation-hold function that freezes a named customer's data without deleting anything, consistent with the rule that we delete only on the customer's explicit request.
- A per-request audit record, transparency counters, customer notification by default and a delayed-notice queue for demands that state a secrecy requirement.
- Keep the hosted copy minimal and steer customers in Somalia to Tier 1.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the Criminal Procedure Code, the National Communications Act 2017 and its regulations, the intelligence agency law, and the cybersecurity and cybercrime measures reported in 2025-2026. The only confirmed point is Art. 19 of the Provisional Constitution (entry, search or surveillance of a home generally requires a reasoned order from a judge), against reports of searches without warrants.

## Open points and uncertainty

- A web search summary reports that parliament approved a cybersecurity law on 26 January 2026 and that a cybercrime bill approved by the cabinet in August 2025 was still under parliamentary review in December 2025: unverified, texts not read.
- National Communications Act 2017; National Intelligence and Security Agency law; Criminal Procedure Code: not read.
- Application of federal law in federal member states and in Somaliland: not researched.
- One web search was used for Somalia.
- This note is research, not legal advice.
