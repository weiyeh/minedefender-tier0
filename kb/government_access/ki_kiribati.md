---
type: GovernmentAccessLaw
title: "Kiribati: government access to data"
description: "The Constitution protects the privacy of the home and correspondence subject to broad exceptions; a court orders production and interception under the Cybercrime Act 2021, but police alone can order preservation for up to 100 days and partial disclosure of traffic data."
jurisdiction: "Kiribati"
code: ki
region: Asia-Pacific
constitutional_home_protection: "yes (Constitution s 9)"
constitutional_communications_secrecy: "limited (Constitution s 12: freedom from interference with correspondence, as part of freedom of expression)"
home_search_authority: "judge: Criminal Procedure Code s 101 (magistrate or justice of the peace); Cybercrime Act 2021 s 22 (Court)"
home_search_warrantless_exceptions: "unknown (not found in the passages read); Constitution s 9(2) permits laws for preventing or detecting criminal offences"
provider_content_authority: "judge: Cybercrime Act 2021 s 24 (Court production order), s 28"
provider_metadata_authority: "mixed: Court for production (s 24) and real-time collection (s 27); police written notice for partial disclosure of traffic data (s 26) and preservation (s 25)"
provider_subscriber_data_authority: "judge: Cybercrime Act 2021 s 24"
hosted_service_in_scope: "likely: s 24 applies to 'a person or service provider' in possession or control of computer data; the definition of service provider was not located in the scanned text"
interception_authority: "judge: Cybercrime Act 2021 s 28 (Court warrant)"
interception_capability_duty: "no: providers assist 'within its existing technical capability' (Cybercrime Act 2021 ss 27-28)"
data_retention_mandate: "unknown (none in the Cybercrime Act 2021; Communications Act not read)"
intelligence_access_without_court: "unknown: no statute located"
gag_order: "unknown (no confidentiality provision located in the procedural part read)"
notice_to_person: "unknown (seizure list to the occupier and the DPP, s 22(2))"
compelled_decryption: "provider (Cybercrime Act 2021 s 23: a person 'who is not a suspect' must assist and give 'intelligible output')"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Kiribati_2018?lang=en", "http://web.archive.org/web/20251116145526/http://www.paclii.org/ki/legis/num_act/ca2021112.pdf", "http://web.archive.org/web/20260714131143/https://www.paclii.org/ki/legis/consol_act/cpc190/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, ki, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Kiribati: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ki_kiribati.md).

## Plain summary

Kiribati's Constitution protects the privacy of the home and freedom from interference with correspondence, but allows laws that override this for purposes such as public order and detecting crime. Police need a warrant from a magistrate or justice of the peace to search a home. A court must order a company like MineDefender to produce data or to help collect traffic data or content in real time. Police can, without a court, order data to be preserved for 60 days (extendable to 100) and order disclosure of enough traffic data to trace a communication's path. Intelligence powers, telecommunications duties and any secrecy rule were not established.

## Constitutional protection of the home and of communications

Constitution s 9(1) (read on Constitute): "Except with his own consent, no person shall be subjected to the search of his person or his property or the entry by others on his premises." s 9(2) saves laws made in the interests of defence, public safety, public order and similar purposes, and "for the purpose of authorising the entry upon any premises for the purpose of preventing or detecting criminal offences", unless shown not to be reasonably justifiable in a democratic society. s 12(1) includes "freedom from interference with his correspondence" within freedom of expression, with similar exceptions.

## Search and seizure in the home

Criminal Procedure Code s 101 (consolidated text, archived PacLII copy): where it is proved on oath to "a magistrate or a justice of the peace" that, in fact or on reasonable suspicion, something connected with an offence is in a place, they may issue a search warrant. Cybercrime Act 2021 (No. 10 of 2021; scanned PDF, OCR text read) s 22: a Court may issue a warrant to enter, search and seize computer systems and data, extendable to other systems in Kiribati lawfully accessible from the first (s 22(4)); a list of items seized goes to the Director of Public Prosecutions and the occupier (s 22(2)).

## Access to data held by a service provider

- s 24 production order: a Court, on a police application, may order "that person or service provider to provide that specified computer data or subscriber information".
- s 25 expedited preservation: a police officer may by written notice order a person or service provider to preserve computer data, "content data and traffic data" for up to 60 days; "A police officer may extend the notice to a period not exceeding 100 days". Non-compliance: up to 2 years or $3,000.
- s 26 partial disclosure of traffic data: a police officer "may order on a written notice the disclosure of sufficient traffic data" to identify the service providers and path of a communication. No court.

## Interception and real-time collection

s 27: a Court may issue a warrant authorising police to collect traffic data in real time and to compel a service provider, "within its existing technical capability", to do so or assist. s 28: the same for content data. s 29 makes the powers subject to constitutional safeguards and international human rights obligations.

## Data retention duties

None in the Cybercrime Act. The Communications Act was not read.

## Intelligence and national security access

Not established.

## Secrecy, notice and transparency

No confidentiality or gag provision was located in Part IV. No notice-to-person rule beyond the seizure list.

## Compelled decryption and assistance

s 23: a person "who is not a suspect of a crime" but in possession or control of a system under search must permit and assist access, copying and "an intelligible output"; refusal is an offence (up to $3,000 or 2 years).

## Cross-border requests

Kiribati is listed as a party to the Budapest Convention (secondary: Wikipedia list as of May 2026). Part V of the Act covers cooperation with foreign governments, including preservation at foreign request (s 32). No CLOUD Act agreement was found.

## What MineDefender must build

- Legal-process intake with two lanes: Court orders and warrants (ss 22, 24, 27, 28) and police written notices (ss 25, 26).
- A preservation hold of 60 days, extendable by police to 100 (s 25); freeze, never delete.
- A disclosure path for s 26 police notices limited to what the section allows: traffic data sufficient to identify providers and path.
- A per-request audit record; customer notification by default, since no gag provision was found, subject to legal review of each instrument.
- Transparency counters.
- No capability-building duty: assistance is "within its existing technical capability" (ss 27-28).
- Before deployment: read the Communications Act for licensing and retention.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Kiribati.** Police generally need a court order before we must hand over your records or help collect data about your connections. Police can, by written notice and without a court, require us to preserve data for up to 100 days and to disclose enough traffic data to trace the path of a communication. We hold connection metadata only. We could not confirm the rules on secrecy, telecommunications licensing or intelligence access, so this description is incomplete.

**Your data in your home in Kiribati.** The Constitution protects the privacy of your home, but allows laws for detecting crime to override it. Police generally need a warrant from a magistrate or justice of the peace to search your home. A person who is not a suspect can be required to help police access a searched computer. We hold no copy of data kept only on your LocalDefender box.

## Open points and uncertainty

- The Cybercrime Act was read from OCR of a scanned PDF; minor wording errors are possible, and the definitions section was not fully legible.
- Commencement of the Act and later amendments not confirmed.
- Warrantless powers, Communications Act, intelligence, secrecy rules: not established.
- Budapest Convention status from a secondary list only.
