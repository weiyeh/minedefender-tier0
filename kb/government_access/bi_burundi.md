---
type: GovernmentAccessLaw
title: "Burundi: government access to data"
description: "Articles 28 and 43 of the 2018 Constitution protect home, correspondence and communications in the forms specified by law; warrantless searches for listed offences are reported to be lawful, and the laws on hosted data could not be read."
jurisdiction: "Burundi"
code: bi
region: Africa
constitutional_home_protection: "yes (Constitution 2018, Arts. 28 and 43, subject to forms and conditions specified by law)"
constitutional_communications_secrecy: "yes (Constitution 2018, Arts. 28 and 43, subject to forms and conditions specified by law)"
home_search_authority: "unknown: criminal procedure code not read (US State Department: the law requires search warrants)"
home_search_warrantless_exceptions: "reported: warrantless searches where security services suspect terrorism, fraud, trafficking in persons, illegal possession of weapons, drug offences or sexual offences, with advance notice to prosecutors but no approval required (US State Department 2023)"
provider_content_authority: "unknown: criminal procedure, cybercrime and communications texts not read"
provider_metadata_authority: "unknown: criminal procedure, cybercrime and communications texts not read"
provider_subscriber_data_authority: "unknown: criminal procedure, cybercrime and communications texts not read"
hosted_service_in_scope: "unclear: no provider definition could be read"
interception_authority: "unknown: no primary text read"
interception_capability_duty: "unknown: no primary text read"
data_retention_mandate: "unknown (no primary text read)"
intelligence_access_without_court: "unknown: intelligence service (SNR) legislation not read"
gag_order: "unknown: no primary text read"
notice_to_person: "unknown (no primary text read)"
compelled_decryption: "unknown (no primary text read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: US State Department 2023 report says security forces conducted search-and-seizure operations throughout the year without judicial or other appropriate authorisation"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Burundi_2018?lang=en", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/burundi/", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: []
tags: [government-access, bi, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Burundi: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/bi_burundi.md).

## Plain summary

Burundi's Constitution protects the home, correspondence and personal communications, and says searches of homes can be ordered only in the forms and conditions specified by law. We could not read the criminal procedure code or any cybercrime or communications law, so the formal route to a hosted copy is unknown. The US State Department reports that the law itself allows searches without a warrant for a list of suspected offences, with notice to prosecutors but without their approval, and that security forces also carried out searches with no authorisation at all. A hosted instance should not be offered on this state of knowledge. A customer keeping data at home should understand that the warrant requirement has wide reported exceptions.

## Constitutional protection of the home and of communications

Constitution of 2018 (read in the Constitute Project English text): Art. 28, every human being has the right to respect of "their home and their personal communications"; Art. 43, "No one can be subjected to arbitrary interference in their private life, their family, their home, or their correspondence"; "Police searches or police inspections of homes cannot be ordered without following the forms and conditions specified by law"; "The confidentiality of correspondence and communication is guaranteed in respect to the forms and conditions specified by law." The text does not itself require a judge's order.

## Search and seizure in the home

No primary text was read. According to the US State Department's 2023 report (secondary): the law required search warrants, but "provided for warrantless searches when security services suspected acts of terrorism, fraud, trafficking in persons, illegal possession of weapons, trafficking in or consumption of drugs, or 'infractions of a sexual nature'", and "required security services to provide advance notice of warrantless searches to prosecutorial officials but did not require prosecutors' approval". Which authority issues ordinary search warrants (prosecutor or judge) under the criminal procedure code is unverified.

## Access to data held by a service provider

Not established from primary text. No cybercrime law, criminal procedure code or electronic communications law of Burundi could be retrieved today. Who may order a provider to hand over stored content, traffic data or subscriber data is unknown. Any law-enforcement exemption in the data protection law is described in the [privacy law note](../privacy_law/bi_burundi.md).

## Interception and real-time collection

Not established from primary text.

## Data retention duties

Not established. No retention rule was read, and none could be ruled out.

## Intelligence and national security access

Not established from primary text. The State Department report describes searches and roadblocks by police, the national intelligence service (SNR) and members of the ruling party's youth wing acting together, without judicial authorisation (secondary).

## Secrecy, notice and transparency

Not established. No rule on provider secrecy, on notice to the affected person or on transparency reporting was read.

## Compelled decryption and assistance

Not established. No rule on key disclosure or on licensing of encryption was read.

## Cross-border requests

Burundi does not appear among the Parties, signatories or invited states on the Council of Europe Budapest Convention page (Internet Archive snapshot of 14 August 2026). No CLOUD Act agreement with the United States was found. Mutual legal assistance rules were not researched.

## What MineDefender must build

- Do not deploy a hosted (Tier 0) instance in Burundi until local counsel has established the provider-access, interception, retention and licensing rules; they could not be confirmed (see Open points).
- Expect that a demand may arrive without any warrant, given the reported statutory exceptions; the intake must capture the stated offence category and the officer's unit.
- If an instance were deployed: a legal-process intake that records who issued each demand, the stated legal basis and the signature, and escalates every demand to counsel.
- A preservation-hold function that freezes a named customer's data without deleting anything, consistent with the rule that we delete only on the customer's explicit request.
- A per-request audit record, transparency counters, customer notification by default and a delayed-notice queue for demands that state a secrecy requirement.
- Keep the hosted copy minimal and steer customers in Burundi to Tier 1.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the criminal procedure code (who issues warrants; the text of the warrantless-search exceptions), any cybercrime and electronic communications law, and the intelligence service's powers. Confirmed points are limited to Arts. 28 and 43 of the 2018 Constitution and the practice reported by the US State Department.

## Open points and uncertainty

- Code de procédure pénale (2018) and any cybercrime law: not retrieved; the warrantless-search list is from a secondary source.
- Electronic communications law, SIM registration and retention rules: not read.
- Constitution read in English translation only.
- No web search was run for Burundi.
- This note is research, not legal advice.
