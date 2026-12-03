---
type: GovernmentAccessLaw
title: "Kenya: government access to data"
description: "Article 31 of the Constitution protects home and communications; a court order under the Computer Misuse and Cybercrimes Act is the ordinary route to the hosted copy, with a police preservation notice and intelligence warrants as the main exceptions."
jurisdiction: "Kenya"
code: ke
region: Africa
constitutional_home_protection: "yes (Constitution 2010, Art. 31(a)-(b))"
constitutional_communications_secrecy: "yes (Constitution 2010, Art. 31(d))"
home_search_authority: "judge: Criminal Procedure Code (Cap. 75) s. 118 (court or magistrate, on oath); Computer Misuse and Cybercrimes Act 2018 s. 48"
home_search_warrantless_exceptions: "urgency where delay would imperil the investigation (National Police Service Act 2011 ss. 57, 60); search of place entered by person sought to be arrested (CPC s. 22)"
provider_content_authority: "judge: Computer Misuse and Cybercrimes Act 2018 s. 50(2)(a) (production order), s. 48 (search warrant)"
provider_metadata_authority: "mixed: court order for production (s. 50) and real-time collection (s. 52); police notice without court for preservation and partial disclosure of traffic data (s. 51)"
provider_subscriber_data_authority: "judge: Computer Misuse and Cybercrimes Act 2018 s. 50(2)(b)"
hosted_service_in_scope: "yes: 'service provider' includes any entity that processes or stores computer data on behalf of a communications provider or its users (CMCA s. 2)"
interception_authority: "judge: CMCA s. 53 (court); Prevention of Terrorism Act 2012 s. 36 (Chief Magistrate or High Court); NIS Act 2012 ss. 36, 42 (High Court warrant); s. 36A POTA allows national security organs to intercept under regulations"
interception_capability_duty: "no: CMCA ss. 52-53 compel providers only 'within existing technical capability'; no build duty found in the texts read"
data_retention_mandate: "no (no general traffic-data retention duty found in CMCA or KICA; SIM subscriber registration under KICA s. 27A applies to telecom operators only)"
intelligence_access_without_court: "unknown: NIS Act s. 42 requires a High Court warrant for covert access; POTA s. 36A interception by national security organs depends on regulations not read"
gag_order: "yes: court may order confidentiality (CMCA ss. 52(6), 53(6)); preservation must be kept confidential (s. 51(4)(b))"
notice_to_person: "not-required (no notification duty found in CMCA ss. 48-53; copy of search warrant must be presented, s. 48(4))"
compelled_decryption: "unknown (no express key-disclosure duty found in the CMCA version read; 2025 amendments not read)"
budapest_convention: invited
cloud_act_agreement: no
practice_gap: "reported: Freedom House Freedom on the Net 2025 cites press reports that an operator gave security agencies call and location records without court orders (denied by the operator)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Kenya_2010?lang=en", "https://web.archive.org/web/2025id_/https://new.kenyalaw.org/akn/ke/act/2018/5/eng@2022-12-31", "https://web.archive.org/web/2025id_/https://new.kenyalaw.org/akn/ke/act/1930/11", "https://web.archive.org/web/2025id_/https://new.kenyalaw.org/akn/ke/act/2012/28", "https://web.archive.org/web/2025id_/https://new.kenyalaw.org/akn/ke/act/2012/30", "https://web.archive.org/web/2025id_/https://new.kenyalaw.org/akn/ke/act/1998/2", "https://web.archive.org/web/2025id_/https://new.kenyalaw.org/akn/ke/act/2011/11A", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers", "https://freedomhouse.org/country/kenya/freedom-net/2025"]
saved_text: []
tags: [government-access, ke, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Kenya: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ke_kenya.md).

## Plain summary

Kenya's Constitution protects the home, possessions and the privacy of communications. To make us hand over a customer's records from a server in Kenya, a police officer generally has to obtain a court order under the Computer Misuse and Cybercrimes Act 2018 (CMCA). The police can, without a court, serve a notice making us preserve traffic data for up to 30 days and disclose enough of it to trace the path of a communication. To search a home, the police generally need a magistrate's search warrant, but the police legislation allows entry without a warrant when delay would endanger the investigation. The biggest caveats are the intelligence and counter-terrorism powers, and credible reports that data has been obtained from operators without court orders.

## Constitutional protection of the home and of communications

Article 31 of the Constitution of Kenya 2010 (read in the Constitute Project text): every person has the right to privacy, including the right not to have "their person, home or property searched", "their possessions seized", information about private affairs "unnecessarily required or revealed", or "the privacy of their communications infringed". The article does not itself require a judge's order; limits must satisfy the general limitation clause, Article 24 (not re-read in detail today). Statutes that limit Article 31 say so expressly (NIS Act s. 36; Prevention of Terrorism Act ss. 35, 36A).

## Search and seizure in the home

Criminal Procedure Code (Cap. 75), s. 118 (primary, Kenya Law text via the Internet Archive): where it is "proved on oath to a court or a magistrate" that something necessary for an investigation is reasonably suspected to be in a place, the court may issue a written search warrant. Applications are ex parte (s. 118A); execution is between sunrise and sunset unless the court allows otherwise (s. 119).

Exceptions (primary): National Police Service Act 2011 s. 57 lets an officer enter and search premises without a warrant where the delay in obtaining one "would be likely to imperil the success of the investigation", and s. 60 allows a warrantless search in special circumstances after recording the grounds in writing.

Computers: CMCA s. 48 (primary) lets a police officer or authorised person apply to court for a warrant to enter premises and access, search and seize stored computer data; a copy of the warrant must be presented to the person against whom it is issued (s. 48(4)).

## Access to data held by a service provider

CMCA s. 2 (primary) defines "service provider" as an entity that gives users the means to communicate by a computer system "and any other entity that processes or stores computer data on behalf of that entity or its users". A hosted Tier 0 instance is within that wording.

- Production order, s. 50 (primary): on application by a police officer or authorised person, the court orders a specified person to submit specified computer data in their possession or control, or a service provider "offering its services in Kenya" to submit subscriber information. Stored metadata held by us is "computer data" reachable under s. 50(2)(a).
- Expedited preservation and partial disclosure of traffic data, s. 51 (primary): a police officer serves a notice directly, with no court, requiring preservation for up to 30 days (extendable by the court) or disclosure of "sufficient traffic data" to identify the providers and path of a communication. The recipient must keep the preservation confidential (s. 51(4)(b)).
- Data protection law exemption: see the [privacy law note](../privacy_law/ke_kenya.md).

## Interception and real-time collection

- CMCA s. 52 (primary): a court may order real-time collection of traffic data, for up to six months, and compel a provider "within its existing technical capability" to collect or assist.
- CMCA s. 53 (primary): the same structure for interception of content data.
- Prevention of Terrorism Act 2012 s. 36 (primary): a police officer of the rank of Chief Inspector or above, with written consent of the Inspector-General or the Director of Public Prosecutions, applies ex parte to a Chief Magistrate or the High Court for an interception order directed at a communications service provider. Section 36A lets "the National Security Organs" intercept communications to detect and disrupt terrorism under procedures prescribed by regulations (regulations not read).
- Kenya Information and Communications Act 1998 s. 31 (primary) makes interception or disclosure by a licensed operator otherwise than in the course of business an offence.

No statutory duty to build interception capability was found in the provisions read.

## Data retention duties

No general duty to retain traffic data was found in the CMCA or in the Kenya Information and Communications Act as read. KICA s. 27A requires telecommunications operators to collect identity details before selling a SIM card; that applies to licensed operators, not to a hosting service. Sector regulations and licence conditions were not read.

## Intelligence and national security access

National Intelligence Service Act 2012 (primary): s. 36 limits Article 31 for persons under investigation by the Service, and requires the Service to obtain a warrant first. Under s. 42 the Director-General issues a written authorisation for a covert operation which "may be served on any person so required to assist the Service" and may authorise obtaining any record, entering any place and monitoring communication; for those acts it must be "accompanied by a warrant from the High Court" and is valid for 180 days. Oversight bodies were not researched in the primary text.

## Secrecy, notice and transparency

The court may require the provider to keep a real-time collection or interception order confidential (CMCA ss. 52(6), 53(6)); non-compliance by a corporation carries a fine of up to ten million shillings (ss. 52(7), 53(7)). No duty to notify the affected person afterwards was found. No rule on transparency reports was found either way; aggregate counts that do not reveal a confidential order appear permissible, which is an inference, not a statutory statement.

## Compelled decryption and assistance

No express duty to hand over passwords or decryption keys was found in the version of the CMCA read (consolidated to 31 December 2022). Provider assistance is limited to "existing technical capability" (ss. 52-53). Whether the Computer Misuse and Cybercrimes (Amendment) Act 2025 changed this was not confirmed.

## Cross-border requests

Kenya is listed by the Council of Europe as a state "invited to accede" to the Budapest Convention, not yet a Party (Council of Europe parties and observers page, Internet Archive snapshot of 14 August 2026). CMCA Part V (ss. 57-65, headings read) provides for mutual assistance, expedited preservation for foreign states and a point of contact; s. 62 covers trans-border access with consent or to public data. No CLOUD Act agreement with the United States was found.

## What MineDefender must build

- A legal-process intake that accepts only: a court production order under CMCA s. 50, a court warrant under s. 48 or CPC s. 118, a court order under ss. 52-53, a police preservation notice under s. 51, or an NIS authorisation accompanied by a High Court warrant (NIS Act s. 42(3)(d)); anything else is refused and escalated.
- A preservation hold function that freezes a named customer's hosted metadata for 30 days without deleting or disclosing more than "sufficient traffic data" (s. 51); this is compatible with the owner rule because it stops deletion rather than causing it.
- A per-request audit record: issuing court, officer, section relied on, data produced, confidentiality terms.
- Customer notification by default, with a delayed-notice queue for orders carrying a confidentiality direction (ss. 51(4)(b), 52(6), 53(6)).
- Transparency counters by legal basis.
- No retention conflict found: nothing read obliges a hosting service to keep traffic data, so "we keep nothing unless you ask" stands.
- No interception build is required; our duty is capped at existing capability (ss. 52-53). Minimising the hosted copy directly reduces what a s. 50 order can reach.
- Registration as a data controller or processor with the data protection regulator is a separate matter; see the privacy law note.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Kenya.** We hold only connection metadata, never content. Kenyan authorities can generally obtain it from us only with a court order under the Computer Misuse and Cybercrimes Act. There are exceptions: the police may, without a court, require us to preserve traffic data for up to 30 days and to disclose enough of it to trace a communication, and the intelligence service may act under a High Court warrant. A court may forbid us to tell you about an order; where it does not, we will tell you.

**Your data in your home in Kenya.** If you use LocalDefender we hold nothing. The Constitution protects your home and your communications. The police generally need a magistrate's search warrant to enter and search your home, but the law lets them search without one in urgent cases where delay would endanger an investigation.

## Open points and uncertainty

- The Computer Misuse and Cybercrimes (Amendment) Act 2025 was not read. Web search summaries (news outlets, not opened) say the High Court suspended parts of it in October 2025 and on 2 July 2026 held sections 6(1)(ja) and 27(1)(b) unconstitutional; whether it altered ss. 48-53 is unverified.
- Search summaries also mention a pending Supreme Court challenge to the 2018 Act's interception powers: unverified.
- Regulations under Prevention of Terrorism Act s. 36A, and sector retention rules in licence conditions: not read.
- Article 24 limitation test and intelligence oversight bodies: not re-read today.
- Budapest status rests on a Council of Europe page snapshot dated 14 August 2026.
- This note is research, not legal advice.
