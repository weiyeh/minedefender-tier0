---
type: GovernmentAccessLaw
title: "Eritrea: government access to data"
description: "The 1997 Constitution, described by the US State Department as unimplemented, would protect premises and communications; no law on access to hosted data could be established."
jurisdiction: "Eritrea"
code: er
region: Africa
constitutional_home_protection: "limited (Constitution 1997, Art. 18(2), reported as unimplemented)"
constitutional_communications_secrecy: "limited (Constitution 1997, Art. 18(2), reported as unimplemented)"
home_search_authority: "unknown: Art. 18(2)(b) of the 1997 Constitution requires a search warrant on probable cause supported by oath, but the Constitution is reported unimplemented and the criminal procedure code was not read"
home_search_warrantless_exceptions: "unknown"
provider_content_authority: "unknown: no cybercrime, criminal procedure or telecommunications text could be read"
provider_metadata_authority: "unknown: no primary text read"
provider_subscriber_data_authority: "unknown: no primary text read"
hosted_service_in_scope: "unclear: no provider definition could be read"
interception_authority: "unknown: no primary text read"
interception_capability_duty: "unknown: no primary text read"
data_retention_mandate: "unknown (no primary text read)"
intelligence_access_without_court: "unknown: security service legislation not found; monitoring reported"
gag_order: "unknown: no primary text read"
notice_to_person: "unknown (no primary text read)"
compelled_decryption: "unknown (no primary text read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: US State Department 2023 report says the government did not respect privacy rights, authorities entered homes without notice and many citizens believed mobile phones were monitored"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Eritrea_1997?lang=en", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/eritrea/", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: []
tags: [government-access, er, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Eritrea: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/er_eritrea.md).

## Plain summary

Eritrea's 1997 Constitution contains a right to privacy and a warrant requirement, but the US State Department describes that Constitution as unimplemented. We could not find or read any Eritrean law setting out when the authorities may demand data from a service provider, intercept communications or search a home. Reports say that in practice the authorities enter homes without notice and that phone monitoring is widely believed to occur. On that basis no reliable statement can be made about legal protection for a hosted copy, and a hosted instance in Eritrea should not be offered. A customer in Eritrea who keeps data at home should assume that written legal safeguards may not be applied.

## Constitutional protection of the home and of communications

Constitution of 1997, Art. 18 (read in the Constitute Project text): (1) "Every person shall have the right to privacy"; (2)(a) no person's premises shall be "entered into or searched or his communications, correspondence, or other property be interfered with, without reasonable cause"; (2)(b) "No search warrant shall issue, save upon probable cause, supported by oath, and particularly describing the place to be searched". The US State Department's 2023 human rights report refers throughout to "the unimplemented constitution" (secondary). Whether any of Art. 18 can be relied on before a court is therefore doubtful.

## Search and seizure in the home

No criminal procedure text was read. The State Department reports that the law required a warrant before arrest unless a crime was in progress, "but this seldom occurred", and that "without notice, authorities reportedly entered homes" (secondary, 2023 report). Who issues search warrants under the procedure code in force is unverified.

## Access to data held by a service provider

Not established. No cybercrime law, criminal procedure code or telecommunications law of Eritrea could be retrieved and read today, so it is not known who may order a company to hand over stored content, traffic data or subscriber data, nor whether a hosting service falls within any provider definition. Any data protection law exemption is described in the [privacy law note](../privacy_law/er_eritrea.md).

## Interception and real-time collection

Not established from primary text. The State Department reports that "many citizens believed the government monitored cell phones" and that "authorities required permits to use SIM cards" (secondary).

## Data retention duties

Not established. No retention rule was found, and none could be ruled out.

## Intelligence and national security access

Not established from primary text. The State Department reports an extensive informant system and home checks by ruling-party administration offices and militia units (secondary).

## Secrecy, notice and transparency

Not established. No rule on provider secrecy, notice to the affected person or transparency reporting was read.

## Compelled decryption and assistance

Not established. No rule on key disclosure or on licensing of encryption was read.

## Cross-border requests

Eritrea does not appear among the Parties, signatories or invited states on the Council of Europe Budapest Convention page (Internet Archive snapshot of 14 August 2026). No CLOUD Act agreement with the United States was found. Mutual legal assistance rules were not researched.

## What MineDefender must build

- Do not deploy a hosted (Tier 0) instance in Eritrea until local counsel has established the provider-access, interception, retention and licensing rules; none of them could be confirmed (see Open points).
- If an instance were nonetheless deployed: a legal-process intake that records who issued each demand, under what stated legal basis and with what signature, and escalates every demand to counsel because no validity test can be written yet.
- A per-request audit record and transparency counters from the first day.
- Customer notification by default, with a delayed-notice queue in case a demand states a secrecy requirement.
- A preservation-hold function that freezes a named customer's data without deleting anything, consistent with the rule that we delete only on the customer's explicit request.
- Keep the hosted copy minimal and steer customers in Eritrea to Tier 1, since even that protection is, on the reports cited, weak in practice.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the criminal procedure rules on search of a home and their exceptions as actually in force; any law on access to data held by service providers, on interception and on data retention; and the powers of the security services. The only confirmed points are the constitutional text (Art. 18 of a Constitution reported as unimplemented) and the reported practice (entries into homes without notice and suspected phone monitoring, per the US State Department).

## Open points and uncertainty

- Whether the Penal Code and Criminal Procedure Code published in 2015 are in force, and what they say about search, seizure and interception: unverified.
- Any telecommunications law, SIM permit rule or cybercrime law: not found.
- Status of the 1997 Constitution taken from one secondary source.
- No web search was run for Eritrea; the note rests on the constitutional text and one secondary report.
- This note is research, not legal advice.
