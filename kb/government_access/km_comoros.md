---
type: GovernmentAccessLaw
title: "Comoros: government access to data"
description: "Articles 26 and 27 of the 2018 Constitution make the domicile inviolable and guarantee confidentiality of correspondence and telecommunications except as provided by law; the implementing laws on access to hosted data could not be read."
jurisdiction: "Comoros"
code: km
region: Africa
constitutional_home_protection: "yes (Constitution 2018, Art. 26, except in the cases provided for by law)"
constitutional_communications_secrecy: "yes (Constitution 2018, Art. 27, except in the cases provided for by law)"
home_search_authority: "unknown: criminal procedure code not read"
home_search_warrantless_exceptions: "unknown"
provider_content_authority: "unknown: no cybercrime, criminal procedure or telecommunications text could be read"
provider_metadata_authority: "unknown: no primary text read"
provider_subscriber_data_authority: "unknown: no primary text read"
hosted_service_in_scope: "unclear: no provider definition could be read"
interception_authority: "unknown: no primary text read"
interception_capability_duty: "unknown: no primary text read"
data_retention_mandate: "unknown (no primary text read)"
intelligence_access_without_court: "unknown: no intelligence legislation read; monitoring of online communications suspected, per US State Department"
gag_order: "unknown: no primary text read"
notice_to_person: "unknown (no primary text read)"
compelled_decryption: "unknown (no primary text read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: US State Department 2023 report says the government generally respected the prohibitions, but commentators widely suspected monitoring of private online communications without legal authority"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Comoros_2018?lang=en", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/comoros/", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: []
tags: [government-access, km, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Comoros: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/km_comoros.md).

## Plain summary

The Constitution of the Comoros says the home is inviolable and that correspondence and telecommunications are confidential, in both cases except where the law provides otherwise. We could not retrieve the laws that define those exceptions: the criminal procedure code, any cybercrime law and the communications law were not read. The US State Department reports that the government generally respected the prohibition on arbitrary interference with privacy, while local commentators suspected monitoring of online communications without legal authority. Until the procedural laws are read, we cannot say who may compel a hosted copy or what a search of a home requires. A hosted instance should not be offered on the present state of knowledge.

## Constitutional protection of the home and of communications

Constitution of 2018 (read in the Constitute Project English text): Art. 26, "The domicile is inviolable, except in the cases provided for by law"; Art. 27, "The confidentiality of correspondence and of telecommunications is guaranteed, except in the cases provided for by law." The text does not itself require a judge's order. Later constitutional amendments were not checked.

## Search and seizure in the home

No primary text was read. The criminal procedure code's rules on house searches, on who authorises them and on any flagrant-offence exception were not found today and are unverified.

## Access to data held by a service provider

Not established. No cybercrime law, criminal procedure code or telecommunications law of Comoros could be retrieved and read today, so it is not known who may order a company to hand over stored content, traffic data or subscriber data, nor whether a hosting service falls within any provider definition. Any data protection law exemption is described in the [privacy law note](../privacy_law/km_comoros.md).

## Interception and real-time collection

Not established from primary text. The State Department reports that "local commentators widely suspected the government monitored private online communications without appropriate legal authority" (secondary).

## Data retention duties

Not established. No retention rule was found, and none could be ruled out.

## Intelligence and national security access

Not established from primary text.

## Secrecy, notice and transparency

Not established. No rule on provider secrecy, notice to the affected person or transparency reporting was read.

## Compelled decryption and assistance

Not established. No rule on key disclosure or on licensing of encryption was read.

## Cross-border requests

Comoros does not appear among the Parties, signatories or invited states on the Council of Europe Budapest Convention page (Internet Archive snapshot of 14 August 2026). No CLOUD Act agreement with the United States was found. Mutual legal assistance rules were not researched.

## What MineDefender must build

- Do not deploy a hosted (Tier 0) instance in Comoros until local counsel has established the provider-access, interception, retention and licensing rules; none of them could be confirmed (see Open points).
- If an instance were nonetheless deployed: a legal-process intake that records who issued each demand, under what stated legal basis and with what signature, and escalates every demand to counsel because no validity test can be written yet.
- A per-request audit record and transparency counters from the first day.
- Customer notification by default, with a delayed-notice queue in case a demand states a secrecy requirement.
- A preservation-hold function that freezes a named customer's data without deleting anything, consistent with the rule that we delete only on the customer's explicit request.
- Keep the hosted copy minimal and steer customers in Comoros to Tier 1, since the constitutional protection of the domicile is the only safeguard confirmed in primary text.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the criminal procedure rules on search of a home and their exceptions as actually in force; any law on access to data held by service providers, on interception and on data retention; and the powers of the security services. The only confirmed points are the constitutional text (Arts. 26 and 27 of the 2018 Constitution) and the reported practice (general respect, with suspected online monitoring, per the US State Department).

## Open points and uncertainty

- Code de procédure pénale, any cybercrime or cybersecurity law, and the electronic communications law: not retrieved; all provider-access fields are unknown.
- Whether a cybercrime law has been adopted in recent years: unverified.
- Constitution read in English translation only.
- No web search was run for Comoros; the note rests on the constitutional text and one secondary report.
- This note is research, not legal advice.
