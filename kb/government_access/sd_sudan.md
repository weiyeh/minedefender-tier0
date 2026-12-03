---
type: GovernmentAccessLaw
title: "Sudan: government access to data"
description: "Article 55 of the 2019 Constitutional Document protects home and correspondence except in accordance with the law; search warrants come from a prosecution attorney or a magistrate, and the rules for hosted data rest on cybercrime and security laws that could not be read."
jurisdiction: "Sudan"
code: sd
region: Africa
constitutional_home_protection: "limited (Constitutional Document 2019, Art. 55, 'except in accordance with the law'; current constitutional status uncertain)"
constitutional_communications_secrecy: "limited (Constitutional Document 2019, Art. 55; current constitutional status uncertain)"
home_search_authority: "mixed: Criminal Procedure Act 1991 s. 86(1) (Prosecution Attorney or Magistrate for a special search); s. 86(2) (Magistrate for a general search)"
home_search_warrantless_exceptions: "entry to execute an arrest (Criminal Procedure Act 1991 s. 90, heading and opening words read); others not read"
provider_content_authority: "unknown: Law on Combating Cybercrimes 2018 (amended 2020 and reportedly 2025) and telecommunications law not read"
provider_metadata_authority: "unknown: Law on Combating Cybercrimes 2018 (amended 2020 and reportedly 2025) and telecommunications law not read"
provider_subscriber_data_authority: "unknown: Law on Combating Cybercrimes 2018 (amended 2020 and reportedly 2025) and telecommunications law not read"
hosted_service_in_scope: "unclear: no provider definition could be read"
interception_authority: "unknown: cybercrime, telecommunications and security service laws not read"
interception_capability_duty: "unknown: no primary text read"
data_retention_mandate: "unknown (no primary text read)"
intelligence_access_without_court: "unknown: a web search summary quotes a 2020 security-law amendment letting the security service request information or data from anyone; not read in primary text"
gag_order: "unknown: no primary text read"
notice_to_person: "unknown (no primary text read)"
compelled_decryption: "unknown (no primary text read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: US State Department 2023 report says the military government increasingly accessed private communications and personal data arbitrarily and security forces entered homes without authorisation; Freedom House Freedom on the Net 2025 scores surveillance 1 of 6"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Sudan_2019?lang=en", "https://www.icnl.org/wp-content/uploads/Sudan_crimproc.pdf", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/sudan/", "https://freedomhouse.org/country/sudan/freedom-net/2025", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: []
tags: [government-access, sd, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Sudan: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/sd_sudan.md).

## Plain summary

Sudan's 2019 Constitutional Document says no one's home or correspondence may be interfered with except in accordance with the law. Under the Criminal Procedure Act 1991 a search warrant can be issued by a prosecution attorney as well as by a magistrate, so a judge is not always involved. The laws that would govern a demand for data held by a service provider, namely the cybercrime law, the telecommunications law and the security service law, could not be read today. Sudan has been in armed conflict since 2023, and reports describe arbitrary access to communications and entries into homes without authorisation by more than one armed force. No reliable assurance can be given about a hosted copy, and a hosted instance should not be offered.

## Constitutional protection of the home and of communications

Constitutional Document for the Transitional Period 2019, Art. 55 (read in the Constitute Project English text): "No one's privacy may be violated. It is not permissible to interfere in the private or family life of any person in his home or correspondence, except in accordance with the law." No judicial order is required by the text. Whether and in what amended form the Document applies today, after the 2021 military takeover and the conflict that began in 2023, was not established.

## Search and seizure in the home

Criminal Procedure Act 1991 (primary, English text hosted by ICNL; amendments not checked):

- s. 86(1): "The Prosecution Attorney, or the Magistrate, at any time, may of his own accord, or upon the request of the competent body ... issue an order for conducting special search of any place, or person".
- s. 86(2): only a Magistrate may order a "general search" of places or persons for crime detection.
- s. 87: a search warrant for places must be written, state the purpose and place, and be signed and sealed by the Prosecution Attorney or Magistrate.
- s. 95: the search is conducted in the presence of two witnesses, the occupier may attend, and seized items are shown to the suspect.

No provision specific to computers was found in this Act.

## Access to data held by a service provider

Not established from primary text. According to a web search summary of secondary commentary (not opened today), Sudan has a Law on Combating Cybercrimes of 2018, amended in 2020 and reportedly again in October 2025, which among other things prohibits interception or capture of data without permission of the public prosecutor; that description is unverified. Who may order a provider to hand over stored content, traffic data or subscriber data, and whether a hosting service is covered, is unknown. Any law-enforcement exemption in the data protection law is described in the [privacy law note](../privacy_law/sd_sudan.md).

## Interception and real-time collection

Not established from primary text. The secondary description above suggests the public prosecutor, rather than a judge, is the authorising authority for interception under the cybercrime law: unverified.

## Data retention duties

Not established. No retention rule was read, and none could be ruled out.

## Intelligence and national security access

Not established from primary text. A web search summary quotes a 2021 report on a 2020 amendment to the national security law giving the security service "the right to request information, data, documents or things from anyone": unverified. In areas not under government control, written law may not be applied at all.

## Secrecy, notice and transparency

Not established. No rule on provider secrecy, on notice to the affected person or on transparency reporting was read.

## Compelled decryption and assistance

Not established. No rule on key disclosure or on licensing of encryption was read.

## Cross-border requests

Sudan does not appear among the Parties, signatories or invited states on the Council of Europe Budapest Convention page (Internet Archive snapshot of 14 August 2026). No CLOUD Act agreement with the United States was found. Mutual legal assistance rules were not researched.

## What MineDefender must build

- Do not deploy a hosted (Tier 0) instance in Sudan until local counsel has established the provider-access, interception, retention and licensing rules; they could not be confirmed (see Open points).
- Treat the prosecutor as a possible lawful issuer of warrants (Criminal Procedure Act s. 86(1)); do not assume a judge's signature is required.
- If an instance were deployed: a legal-process intake that records who issued each demand, the stated legal basis and the signature, and escalates every demand to counsel.
- A preservation-hold function that freezes a named customer's data without deleting anything, consistent with the rule that we delete only on the customer's explicit request.
- A per-request audit record, transparency counters, customer notification by default and a delayed-notice queue for demands that state a secrecy requirement.
- Keep the hosted copy minimal and steer customers in Sudan to Tier 1.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the cybercrime law as amended, the telecommunications law, the security service law, and the constitutional position in force during the current conflict. Confirmed points are limited to Art. 55 of the 2019 Constitutional Document and ss. 86, 87 and 95 of the Criminal Procedure Act 1991 (a search warrant may be issued by a prosecution attorney or a magistrate).

## Open points and uncertainty

- Cybercrime law 2018 and its 2020 and reported 2025 amendments; Telecommunications and Postal Regulation Act; General Intelligence Service law: not read, known only from a search summary.
- Current validity of the 2019 Constitutional Document: unverified.
- Criminal Procedure Act read in an undated English translation; amendments unchecked.
- One web search was used for Sudan.
- This note is research, not legal advice.
