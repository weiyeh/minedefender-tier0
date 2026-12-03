---
type: GovernmentAccessLaw
title: "Vanuatu: government access to data"
description: "The Constitution protects the privacy of the home; the Supreme Court must order content and interception, but the Commissioner of Police can demand subscriber and traffic data from a service provider without a court."
jurisdiction: "Vanuatu"
code: vu
region: Asia-Pacific
constitutional_home_protection: "yes (Constitution Art 5(1)(j), 'privacy of the home and other property', subject to restrictions imposed by law)"
constitutional_communications_secrecy: "no (no provision found)"
home_search_authority: "judge: Criminal Procedure Code [CAP 136] s 55 (judicial officer = judge or magistrate); Cybercrime Act 2021 s 40 (Supreme Court computer warrant)"
home_search_warrantless_exceptions: "unknown (not found in the passages read)"
provider_content_authority: "judge: Cybercrime Act 2021 s 24 (Supreme Court order), s 17 (production order)"
provider_metadata_authority: "police: Cybercrime Act 2021 ss 22-23 (written request of the Commissioner of Police, including real-time access for up to 90 days)"
provider_subscriber_data_authority: "police: Cybercrime Act 2021 s 21 (written request of the Commissioner of Police)"
hosted_service_in_scope: "yes: 'service provider' includes 'any other entity that processes or stores computer data' for a communications service or its users (Cybercrime Act 2021 s 1)"
interception_authority: "judge: Cybercrime Act 2021 ss 28-32 (Supreme Court, on application authorised by the Commissioner)"
interception_capability_duty: "unknown: s 56 imposes assistance duties; no express build duty read"
data_retention_mandate: "unknown (none found in the Cybercrime Act 2021; telecommunications law not read)"
intelligence_access_without_court: "unknown: no intelligence statute located"
gag_order: "yes: Cybercrime Act 2021 ss 15, 56(2)"
notice_to_person: "unknown (no provision found)"
compelled_decryption: "both (Cybercrime Act 2021 s 48: any person with possession, control or knowledge may be directed to assist; s 16 limits its duty to non-suspects)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Vanuatu_2023?lang=en", "http://web.archive.org/web/20250809211111/http://www.paclii.org/vu/legis/num_act/ca2021112/", "http://web.archive.org/web/20250918085728/https://paclii.org/vu/legis/consol_act/cpc190/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, vu, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Vanuatu: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/vu_vanuatu.md).

## Plain summary

Vanuatu's Constitution protects the privacy of the home, subject to restrictions set by law. Police need a warrant from a judge or magistrate to search a home. For a hosted copy the picture is mixed: the Supreme Court must order disclosure of content or interception, but the Commissioner of Police can, by a written request and without any court, require a service provider to hand over subscriber data and traffic data, including live access to traffic data for up to 90 days. Because MineDefender holds connection metadata, the police-only route is the one that matters most. Providers must keep requests confidential. Intelligence powers and telecommunications duties were not established.

## Constitutional protection of the home and of communications

Constitution Art 5(1)(j) (read on Constitute): all persons are entitled to "protection for the privacy of the home and other property and from unjust deprivation of property", among the fundamental rights that Art 5(1) makes "subject to any restrictions imposed by law on non-citizens" and to respect for others and the public interest (qualifier summarised, not quoted in full). There is no communications-secrecy clause and no constitutional warrant requirement.

## Search and seizure in the home

Criminal Procedure Code [CAP 136] (2006 consolidation, archived PacLII copy) s 55: where it is proved on oath to a "judicial officer" (a judge or a magistrate, s 1) that, in fact or on reasonable suspicion, something connected with an offence is in a place, the officer may issue a search warrant; executed between sunrise and sunset unless otherwise authorised (s 56). Computers: Cybercrime Act No. 22 of 2021, Division 6: the Supreme Court grants a "computer warrant" on an application authorised by the Commissioner of Police (ss 38-40), with an urgent procedure (ss 43-44).

## Access to data held by a service provider

Cybercrime Act 2021 (commenced 22 September 2021 per PacLII, secondary); "Court means the Supreme Court" (s 1):

- s 17 production: the Court may order a person in control of a system to produce specified data.
- s 18 preservation order: by the Court, on the Commissioner's application.
- s 21 subscriber data: "The Commissioner may, in writing, request a service provider to disclose subscriber data" for law enforcement purposes; the provider "must comply".
- s 22 historical traffic data: same mechanism.
- s 23 real-time traffic data: the Commissioner may request access for up to 90 days, after satisfying himself that the public interest "substantially outweighs the right to privacy".
- s 24 content data: only by Court order.
- Failure to comply with a lawful police request is an offence (s 56(4), fine up to VT 2,000,000).

"Service provider" includes any entity that "processes or stores computer data" for a communications service or its users, so Tier 0 is in scope.

## Interception and real-time collection

Interception warrants are granted by the Supreme Court on reasonable grounds relating to a "specified offence", where the interception "is justified by the social harm of the suspected offence" (s 30); urgent warrants under s 32. The warrant is served on the service provider (s 33). Real-time traffic data needs no court (s 23).

## Data retention duties

None found in the Cybercrime Act. The telecommunications legislation was not read.

## Intelligence and national security access

Not established.

## Secrecy, notice and transparency

A provider that discloses a Court order stipulating confidentiality commits an offence (s 15). A provider receiving any request under the Act "must maintain the confidentiality of any procedures and information relating to the request" (s 56(2)). No notice-to-person rule was found.

## Compelled decryption and assistance

s 48: a police officer executing a computer warrant may direct a person "in possession or control of, or with knowledge of" a system to help access it and obtain "an intelligible output". s 16 puts a general duty to assist, at the person's own cost, on a person "who is not a suspect". s 56 requires providers to give reasonably necessary assistance.

## Cross-border requests

Vanuatu is listed as a party to the Budapest Convention (secondary: Wikipedia list as of May 2026). Part 5 covers mutual assistance, and s 26 allows disclosure to foreign law enforcement agencies; ss 21-23 requests can be made to enforce a foreign serious offence. No CLOUD Act agreement was found.

## What MineDefender must build

- Legal-process intake with two lanes: Supreme Court orders and warrants (ss 17, 18, 24, 30, 40), and written requests signed by the Commissioner of Police (ss 21-23). A request signed by a lower-ranking officer does not match the text read.
- A realistic disclosure statement: what we hold is metadata, and ss 21-23 let the Commissioner demand exactly that without a court.
- A confidentiality flag on every request (s 56(2)) and a delayed-notice queue; customer notification appears to be barred while confidentiality applies.
- A per-request audit record; transparency counters published only in aggregate after legal review of s 56(2).
- A preservation hold on a Court preservation order (s 18); freeze, never delete.
- Minimisation matters here more than elsewhere: the less metadata the hosted copy keeps, the less a police-only request can reach.
- Before deployment: read the Telecommunications, Radiocommunications and Broadcasting Regulation Act for licensing and retention duties.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Vanuatu.** The Commissioner of Police can require us, by a written request and without a court order, to hand over subscriber details and connection (traffic) data, and to give live access to traffic data for up to 90 days. A Supreme Court order is needed for the content of communications, which we do not hold. The law requires us to keep such requests confidential, so we will generally be unable to tell you. If this matters to you, keep your data on a LocalDefender box instead.

**Your data in your home in Vanuatu.** The Constitution protects the privacy of your home. Police generally need a warrant from a judge or magistrate to search it, and a Supreme Court computer warrant to search your devices under the Cybercrime Act. A person with knowledge of a searched system can be directed to help police access it. We hold no copy of data kept only on your LocalDefender box.

## Open points and uncertainty

- Warrantless search powers, telecommunications licensing and retention, intelligence access: not read.
- Cybercrime Act text is the as-made 2021 version; later amendments not checked.
- Interaction with the Data Protection and Privacy Act 2024 (see the privacy law note) not analysed.
- Budapest Convention status from a secondary list only.
