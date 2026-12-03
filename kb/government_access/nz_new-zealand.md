---
type: GovernmentAccessLaw
title: "New Zealand: government access to data"
description: "A statutory (not entrenched) right against unreasonable search; homes and the hosted copy are both reached by a search warrant or production order from a judge or other issuing officer."
jurisdiction: "New Zealand"
code: nz
region: Asia-Pacific
constitutional_home_protection: "limited (New Zealand Bill of Rights Act 1990 s 21: ordinary statute, cannot override other Acts)"
constitutional_communications_secrecy: "limited (NZBORA s 21 covers 'correspondence'; ordinary statute)"
home_search_authority: "judge: Search and Surveillance Act 2012 s 6 (issuing officer = Judge or person authorised by the Attorney-General under s 108, e.g. Justice of the Peace, Registrar)"
home_search_warrantless_exceptions: "consent; risk to life or safety or offence in progress (s 14); loss of evidence for offences punishable by 14 years or more (s 15); other specific statutory powers"
provider_content_authority: "judge: Search and Surveillance Act 2012 ss 71-74 production order (issuing officer) or s 6 search warrant"
provider_metadata_authority: "judge: Search and Surveillance Act 2012 ss 71-74 production order (issuing officer)"
provider_subscriber_data_authority: "judge: Search and Surveillance Act 2012 ss 71-74; voluntary disclosure under the Privacy Act 2020 is also possible (not re-read today)"
hosted_service_in_scope: "yes: production orders and s 130 assistance duties apply to any person; TICSA 'service provider' definition is limited to telecommunications services"
interception_authority: "judge: Search and Surveillance Act 2012 s 53 (surveillance device warrant issued by a Judge)"
interception_capability_duty: "yes: network operators (Telecommunications (Interception Capability and Security) Act 2013 s 9); service providers only a duty to assist (s 24)"
data_retention_mandate: "no (none found in the Search and Surveillance Act 2012 or TICSA 2013; preservation directions last up to 20 days, s 79I)"
intelligence_access_without_court: "unknown: Intelligence and Security Act 2017 could not be opened today"
gag_order: "yes: Search and Surveillance Act 2012 s 79Q (preservation directions); other secrecy rules not confirmed"
notice_to_person: "required-after (Search and Surveillance Act 2012 ss 131-132, deferrable under s 134)"
compelled_decryption: "both (Search and Surveillance Act 2012 ss 130, 178; TICSA 2013 s 24(3)(b)(vi))"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: mixed
sources: ["http://web.archive.org/web/20251009072102/https://legislation.govt.nz/act/public/2012/0024/latest/whole.html", "http://web.archive.org/web/20250404094127/https://legislation.govt.nz/act/public/2013/0091/latest/whole.html", "https://www.constituteproject.org/constitution/New_Zealand_2014?lang=en", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://insight.thomsonreuters.co.nz/legal/posts/new-zealand-joins-budapest-convention-on-cybercrime"]
saved_text: []
tags: [government-access, nz, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# New Zealand: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/nz_new-zealand.md).

## Plain summary

New Zealand has no single written constitution; the right against unreasonable search is in an ordinary Act that courts cannot use to strike down other laws. Police generally need a warrant from a judge or another authorised issuing officer to search a home, and the same kind of officer must approve a production order requiring a company like MineDefender to hand over records. There are warrantless exceptions for emergencies and the most serious crimes. A person searched is generally told, though notice can be deferred. Anyone with knowledge of a system, including the individual and a company that holds access information, can be required to help police get into it. We could not open the intelligence services law today, so that part is not established.

## Constitutional protection of the home and of communications

New Zealand Bill of Rights Act 1990 s 21 (read in the Constitute compilation): "Everyone has the right to be secure against unreasonable search or seizure, whether of the person, property, or correspondence or otherwise." There is no separate privacy or communications-secrecy right. The Act is an ordinary statute; that it cannot override inconsistent legislation (s 4) is stated from general knowledge and was not re-read.

## Search and seizure in the home

Primary text read: Search and Surveillance Act 2012, version as at 1 October 2025 (Internet Archive copy of legislation.govt.nz; the live site refuses scripted access).

- s 6: an issuing officer may issue a search warrant on a constable's application if there are reasonable grounds to suspect an imprisonable offence and to believe the search will find evidential material.
- "Issuing officer" means a Judge or a person authorised under s 108 (the Attorney-General may authorise "any Justice of the Peace, Community Magistrate, Registrar, Deputy Registrar, or other person", but not an enforcement officer).
- Warrantless: s 14 (entry to prevent an offence or respond to risk to life or safety); s 15 (entry and search to avoid loss of evidence of an offence punishable by 14 years or more, or certain terrorism offences).
- Computers: a warrant may authorise a "remote access search" of "a thing such as an Internet data storage facility that does not have a physical address that a person can enter and search" (s 3, s 111).

## Access to data held by a service provider

- Production orders: an enforcement officer who could apply for a search warrant may apply to an issuing officer for a production order against any person for documents (s 71), on reasonable grounds to suspect an offence and to believe the documents are evidential material in that person's possession or control (s 72); the issuing officer makes the order (s 74). The same route covers content, metadata and subscriber records; the Act does not distinguish them.
- Preservation directions (subpart 2A, ss 79A-79Y, inserted on 1 October 2025 by the Budapest Convention and Related Matters Legislation Amendment Act 2025): made by the Commissioner of Police, not a court (s 79F), only where a production order is about to be or has been applied for (s 79E), for up to 20 days (s 79I). Against network operators they reach traffic data and content only "to the extent that the network operator stores the record concerned in the ordinary course of business" (s 79H).
- Scope: a production order lies against "a person", so Tier 0 is covered whether or not it is a telecommunications provider.

## Interception and real-time collection

A surveillance device warrant, which covers interception devices (s 46), "may be issued by a Judge" (s 53); there is an emergency exception of limited duration (s 48). Telecommunications (Interception Capability and Security) Act 2013 (version as at 28 November 2023): network operators must ensure "full interception capability" (s 9), with reduced duties for operators with fewer than 4 000 customers (s 13). A "service provider" (a person providing a telecommunications service to an end-user in New Zealand, not being a network operator, s 3) has no capability duty by default but must assist when shown a warrant (s 24).

## Data retention duties

No general retention mandate was found in the two Acts read. Preservation is case-specific and short (s 79I).

## Intelligence and national security access

Not established. The Intelligence and Security Act 2017 could not be opened (live site and archive copies both failed). From general knowledge, unverified: warrants for the NZSIS and GCSB are issued by a Minister, jointly with a Commissioner of Intelligence Warrants where New Zealanders are targeted, with oversight by the Inspector-General of Intelligence and Security.

## Secrecy, notice and transparency

A person affected by a preservation direction commits an offence by knowingly disclosing that it has been made (s 79Q). No equivalent gag on production orders was located in the passages read. A person exercising a search power must identify themselves and give notice (s 131; s 132 for remote access searches), which may be deferred in certain circumstances (s 134). Nothing read forbids transparency reports.

## Compelled decryption and assistance

- s 130: a person exercising a search power over data may require a "specified person" to provide "access information and other information or assistance that is reasonable and necessary". Specified persons include a user with relevant knowledge and "a person who provides an Internet service or maintains an Internet site and who holds access information". Self-incriminating information is excluded (s 130(2)) but that does not excuse giving access to a device that contains incriminating material (s 130(3)). Failure is an offence (s 178).
- TICSA s 24(3)(b)(vi): a network operator or service provider shown an interception warrant must "decrypt telecommunications where the person has provided the encryption", with exceptions in s 24(4).

## Cross-border requests

New Zealand is listed as a party to the Budapest Convention (secondary: Wikipedia list as of May 2026); the implementing Act received Royal assent on 30 July 2025 (secondary: Thomson Reuters NZ). Sources conflict on the exact date the Convention entered into force for New Zealand. No CLOUD Act agreement was found.

## What MineDefender must build

- Legal-process intake that checks a production order or search warrant was made by an issuing officer (Judge or s 108 appointee) and names documents we hold (ss 71-75).
- A preservation workflow: on a Commissioner's preservation direction, freeze the named records for the stated period (maximum 20 days unless extended by a pending production-order application, s 79I). Freezing is compatible with the owner rule against deletion.
- A secrecy flag and delayed-notice queue for preservation directions (s 79Q).
- A per-request audit record and transparency counters (no prohibition found).
- A documented answer to s 130 demands: what access information the company holds; with customer-held keys the honest answer is "none".
- No data-retention conflict found; no registration duty found for a hosting service that is not a network operator (TICSA registration applies to network operators; not re-read in detail).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in New Zealand.** Police and other enforcement officers generally need a production order or search warrant, approved by a judge or another independent issuing officer, before we must hand over your records. The Police Commissioner can direct us to preserve records for a short period while such an order is sought, and we may be forbidden to tell you about that direction. We can be required to give reasonable help to access data we hold. We hold connection metadata only. The rules for the intelligence agencies are separate and are not described here.

**Your data in your home in New Zealand.** Police generally need a warrant to search your home. They may enter without one in an emergency, or to stop evidence of a very serious crime being lost. You are generally told about a search, although notice can be delayed. You can be required to give access to your own device. We hold no copy of data kept only on your LocalDefender box.

## Open points and uncertainty

- Intelligence and Security Act 2017: not read; frontmatter `unknown`.
- NZBORA s 4 and Privacy Act 2020 voluntary-disclosure exceptions: from general knowledge, unverified today.
- Search and Surveillance Act text is a 9 October 2025 archive snapshot (version as at 1 October 2025); TICSA text is a version as at 28 November 2023. Later amendments not checked.
- Budapest Convention entry-into-force date and Second Additional Protocol status unverified.
- Whether a production order carries its own non-disclosure rule was not confirmed.
