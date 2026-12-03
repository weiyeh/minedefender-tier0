---
type: GovernmentAccessLaw
title: "Malawi: government access to data"
description: "Section 21 of the Constitution protects home and communications; a court issues search warrants, and only the High Court may order a hosting or other intermediary provider to hand over identification data or a licensee to disclose subscriber information."
jurisdiction: "Malawi"
code: mw
region: Africa
constitutional_home_protection: "yes (Constitution 1994, s 21(1)(a)-(b), limited under s 44)"
constitutional_communications_secrecy: "yes (Constitution 1994, s 21(1)(c))"
home_search_authority: "judge: court (High Court or subordinate court), Criminal Procedure and Evidence Code ss 113-113A; Electronic Transactions and Cyber Security Act 2016 s 83"
home_search_warrantless_exceptions: "search for a person to be arrested (CPEC s 21); search of arrested persons (s 24); vehicles (s 25); others not confirmed"
provider_content_authority: "judge: court search warrant, Electronic Transactions and Cyber Security Act s 83 and s 70(1)(c)"
provider_metadata_authority: "judge: High Court for identification data held by intermediary service providers, ETCSA s 29(2); otherwise court search warrant"
provider_subscriber_data_authority: "judge: High Court order on an inter partes hearing, or another written law, Communications Act 2016 s 54"
hosted_service_in_scope: "yes: 'intermediary service provider' expressly includes providers of storage and hosting (ETCSA s 2)"
interception_authority: "unknown: no lawful-interception procedure found; interception without lawful authority is an offence (Communications Act s 176)"
interception_capability_duty: "unknown: none found in the Acts read"
data_retention_mandate: "yes: identification data of content contributors, period left to regulations, intermediary service providers (ETCSA s 29(1), (3))"
intelligence_access_without_court: "unknown: intelligence legislation not read"
gag_order: "unknown: none found in the Acts read"
notice_to_person: "unknown (none found)"
compelled_decryption: "provider (ETCSA s 70(1)(c)(viii): reasonable technical assistance to a cyber inspector acting under warrant; encryption providers must register and declare source code, ss 52, 67)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2025 notes concerns over a surveillance system procured by the regulator before the 2025 elections"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Malawi_2017?lang=en", "https://commons.laws.africa/akn/mw/act/2016/33/eng.pdf", "https://commons.laws.africa/akn/mw/act/2016/34/eng.pdf", "https://commons.laws.africa/akn/mw/act/1967/36/eng.pdf", "https://freedomhouse.org/country/malawi/freedom-net/2025", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, mw, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Malawi: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/mw_malawi.md).

## Plain summary

Malawi's Constitution protects the home, private possessions and private communications. On the statutes read, the hosted copy is reached through the courts: a court issues the search warrant under which a cyber inspector may enter premises or access an information system, and the High Court may require a hosting provider to hand over data identifying who created content. A hosting provider must keep that identification data. A home search needs a court warrant, with exceptions connected to arrest. No statute setting a procedure for lawful interception was found, which leaves the rules for interception and intelligence access uncertain. This note is research, not legal advice.

## Constitutional protection of the home and of communications

Constitution, s 21(1) (Constitute Project text, read today): every person has "the right to personal privacy, which shall include the right not to be subject to (a) searches of his or her person, home or property; (b) the seizure of private possessions; or (c) interference with private communications, including mail and all forms of telecommunications". The section does not mention a judge. Limitations must be "prescribed by law", "reasonable, recognized by international human rights standards and necessary in an open and democratic society" (s 44(1)).

## Search and seizure in the home

Criminal Procedure and Evidence Code, Chapter 8:01 (Laws.Africa copy, text as at 31 December 2014, read today): a police officer applies ex parte, with written information, and answers the court's questions on oath (s 113); "a court may issue a warrant authorizing a police officer to enter and search any premises" if satisfied there are reasonable grounds to believe an offence has been committed and material of substantial value is there (s 113A). "Court" means the High Court and any subordinate court (s 2). A warrant authorises one entry (s 113(4)). Without a search warrant, an officer with authority to arrest may enter a place to find the person (s 21), and arrested persons may be searched (s 24).

Computers: under the Electronic Transactions and Cyber Security Act 2016 (Chapter 74:02; Laws.Africa copy as at 31 December 2017, read today) "a court may, on application by a cyber inspector, issue a search warrant" (s 83(1)), including where "information relevant to an investigation is accessible from within the area of jurisdiction of the court" (s 83(2)(b)(iii)).

## Access to data held by a service provider

- Identification data: an "intermediary service provider" must "maintain and preserve the data that permits the identification of any person who contributed to the creation" of content, and "the High Court may require from the intermediary service provider communication of the data" (ETCSA s 29(1)-(2)). The definition covers "provision of access to communications networks, storage, hosting or transmission of information" (s 2), so Tier 0 is in scope as a hosting provider.
- Stored data generally: a cyber inspector acting "under the authority of a search warrant issued by a court" may enter premises or access any information system, search it, take copies and "use or cause to be used any information system or part thereof to search any data contained in or available to" it (s 70(1)(c)).
- Subscriber information: "Subject to any written law or an order issued by the High Court on an inter partes hearing, a communications service licensee shall not disclose subscriber information" (Communications Act 2016 s 54(1); Laws.Africa copy as at 31 December 2017). This binds licensees only.
- No separate production or expedited preservation order was found in the texts read.

## Interception and real-time collection

Interception "without lawful authority under this Act or any other written law" is an offence (Communications Act s 176(2)), as is a licensee intercepting "other than in the course of its duty" (s 176(1)). No provision was found that sets out who may authorise interception or that requires providers to build interception capability. This gap is itself a risk: the lawfulness of any interception request would have to be tested against s 21 of the Constitution.

## Data retention duties

Intermediary service providers must keep contributor identification data, with the period left to regulations by the Authority (ETCSA s 29(1), (3)); the regulations were not found. Electronic communications licensees must register SIM cards and record subscriber identity (Communications Act s 92). A hosted service that stores only a customer's own connection metadata would still be an intermediary service provider; what "identification data" means for such a service is for counsel.

## Intelligence and national security access

Not established. No intelligence service statute was read today.

## Secrecy, notice and transparency

No provision was found forbidding a provider to tell the customer about a warrant or High Court order, and none requiring notice. The High Court order for subscriber information is made "on an inter partes hearing" (Communications Act s 54), which implies the licensee is heard.

## Compelled decryption and assistance

A cyber inspector acting under a court warrant may require any person in control of a computer or information system "to provide the cyber inspector with such reasonable, technical and other assistance as the cyber inspector may require" (ETCSA s 70(1)(c)(viii)); refusing to cooperate is an offence (s 70(2)). Encryption is regulated: "A person shall not provide cryptograph services or products in Malawi without registration" (s 52(1)), and a provider of encryption services "shall declare to the Authority the technical characteristics of the encryption means as well as the source code of the software used" (s 67(1)).

## Cross-border requests

Malawi is listed among the non-European states that have ratified the Budapest Convention (Wikipedia list as of May 2026; coe.int refused access, so the accession date is not confirmed). No CLOUD Act agreement is listed by the US Department of Justice. A court may issue a warrant where relevant information is merely accessible from within its jurisdiction (ETCSA s 83(2)(b)(iii)).

## What MineDefender must build

- Intake check: a search warrant must be issued by a court on the application of a police officer or cyber inspector (CPEC s 113A; ETCSA s 83); demands for identification data must come from the High Court (ETCSA s 29(2)).
- Registration question: because the product encrypts customer data, counsel must decide whether MineDefender "provides cryptograph services or products" and must register and declare source code (ETCSA ss 52, 67). Flag: a source-code declaration duty may be a reason not to deploy an instance.
- Retention conflict: ETCSA s 29(1) requires intermediary service providers to preserve contributor identification data; assess whether account records already satisfy it without adding any timed retention or deletion.
- Per-request audit record; customer notification by default, since no statutory gag was found, subject to any term in the court order; transparency counters.
- Technical-assistance procedure limited to what we hold (s 70(1)(c)(viii)); hold no customer keys.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Malawi.** We hold only connection metadata and your account details. Authorities generally need a court warrant to search our systems, and an order of the High Court to make us hand over data that identifies you. The law requires hosting providers to keep data identifying who created content on their service. We found no rule that forbids us to tell you about a request, and we will tell you unless a court order prevents it.

**Your data in your home in Malawi.** We hold nothing from your LocalDefender. The Constitution protects your home and private communications, and police generally need a warrant from a court to search your home. Exceptions exist, for example when police enter to make an arrest.

## Open points and uncertainty

- Lawful interception procedure and intelligence access: no statute found; unverified whether one exists.
- Texts read are consolidations dated 2014 and 2017; amendments since then (including any made with the Data Protection Act 2024) not checked.
- Regulations under ETCSA s 29(3) and Police Act search powers not read.
- Budapest party status from a secondary source.
