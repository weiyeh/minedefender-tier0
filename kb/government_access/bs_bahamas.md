---
type: GovernmentAccessLaw
title: "Bahamas: government access to data"
description: "The Constitution protects premises against search without lawful authority; computers are searched under a Criminal Procedure Code warrant, and interception is governed by a 2018 Act whose text could not be read today."
jurisdiction: "Bahamas"
code: bs
region: Americas
constitutional_home_protection: "yes (Constitution Art. 21)"
constitutional_communications_secrecy: "yes (Constitution Art. 23(1), freedom from interference with correspondence)"
home_search_authority: "judge: Criminal Procedure Code Ch. 91 s. 70 warrant, as referred to in Computer Misuse Act Ch. 107A ss. 15-16 (s. 70 itself not read)"
home_search_warrantless_exceptions: "consent (Constitution Art. 21(1)); others unknown"
provider_content_authority: "unknown: Interception of Communications Act 2018 not read; stored data reachable by a s. 70 warrant (Computer Misuse Act s. 15(2))"
provider_metadata_authority: "unknown: Interception of Communications Act 2018 not read"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: a search warrant reaches any computer; provider definitions in the 2018 Act not read"
interception_authority: "unknown: reported as a judge on the Attorney-General's ex parte application (Interception of Communications Act 2018 s. 5), text not read"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown"
intelligence_access_without_court: "unknown"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "both (Computer Misuse Act Ch. 107A s. 16(1)(c), any person holding decryption information, with the Attorney-General's consent under s. 16(3))"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported: no credible secondary report was read today (State Department country page could not be opened)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Bahamas_1973?lang=en", "https://sherloc.unodc.org/cld/uploads/res/document/bah/Computer_Misuse_Act.pdf", "https://courts.bs/wp-content/uploads/2022/05/Ruling_-Alana-Major-v-Family-Guardian-Insurance-Admissibility-.pdf", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention"]
saved_text: [docs/government_access/bs/bs_computer-misuse-act_en.pdf]
tags: [government-access, bs, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Bahamas: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/bs_bahamas.md).

## Plain summary

The Bahamian Constitution protects a person's premises and property from search without consent, except under laws made for listed public purposes. Police search computers and data under a warrant issued under the Criminal Procedure Code, and with that warrant and the Attorney-General's consent they can demand decryption information. Interception of communications is governed by the Interception of Communications Act 2018, which replaced the Listening Devices Act 1972. The biggest caveat is that the official legislation website refused our requests today, so we could not read the 2018 Act: who may order a provider to hand over data, and whether the provider may tell the customer, are not established. Reports say a judge authorises interception on the Attorney-General's application. Until the Act is read, this note is not a sufficient basis for privacy terms.

## Constitutional protection of the home and of communications

Article 21(1): "Except with his consent, no person shall be subjected to the search of his person or his property or the entry by others on his premises." Article 21(2) saves laws reasonably required in the interests of defence, public safety, public order and similar purposes, or to protect the rights of others, unless shown not to be reasonably justifiable in a democratic society. Article 23(1) protects freedom of expression including freedom from interference with correspondence (primary, read on Constitute). No judge's warrant is named. The Supreme Court has noted that the Privy Council in Newbold v Commissioner of Police [2014] UKPC 12 pressed for reform of interception law to match the constitutional guarantees of privacy and freedom from interference with communications (Major v Family Guardian Insurance, ruling, para. 8, read).

## Search and seizure in the home

Computer Misuse Act, Ch. 107A (consolidation LRO 1/2006, read on UNODC SHERLOC):
- s. 15(2): a power of seizure under "a warrant issued under section 70 of the Criminal Procedure Code" includes power to require information held in a computer and accessible from the premises "to be produced in a form in which it can be taken away and in which it is legible".
- s. 15(3): the magistrate before whom seized computers are brought may order copies and return of the items within 72 hours, and the officer must tell the owner of the right to apply.
- s. 16(1): under such a warrant a police officer or authorised person may access, inspect and search any computer and require assistance from the person using or in charge of it.

Section 70 of the Criminal Procedure Code itself (who issues, on what standard) was not read.

## Access to data held by a service provider

Not established. A s. 70 warrant can reach data on any computer, including a hosting provider's (Computer Misuse Act ss. 15-16). Whether the Interception of Communications Act 2018 contains communications data or disclosure orders against providers, and who authorises them, could not be read.

## Interception and real-time collection

The Interception of Communications Act 2018 "governs the interception of communications and the use of listening devices" for purposes "including national security and the investigation of criminal offences"; Part V (ss. 26-34) regulates listening devices, with authorisations given by court order under s. 29 (Supreme Court ruling in Major v Family Guardian, paras. 7-10, read). News and practitioner summaries seen only in search results report that an interception warrant is granted by a judge on an ex parte application by the Attorney-General at the request of an authorised officer (secondary, not opened).

## Data retention duties

Unknown. No text read.

## Intelligence and national security access

Unknown. National security is a stated purpose of the 2018 Act (ruling cited above); the procedure was not read.

## Secrecy, notice and transparency

Unknown for provider orders. After a search, the owner must be told of the right to apply for copies and return of seized computers (Computer Misuse Act s. 15(3)).

## Compelled decryption and assistance

Computer Misuse Act s. 16(1)(c): the officer is "entitled to require any person in possession of decryption information to grant him access to such decryption information necessary to decrypt data"; this power and the search powers in s. 16(1)(a)(ii)-(iii) "shall not be exercised except with the consent of the Attorney-General" (s. 16(3)). Refusal is punishable by up to BSD 10,000 or three years (s. 16(4)).

## Cross-border requests

The Bahamas is not among states listed as having ratified the Budapest Convention (Wikipedia, as of May 2026; Council of Europe table unreachable). No CLOUD Act agreement (US Department of Justice page, read).

## What MineDefender must build

- Before any deployment: obtain and read the Interception of Communications Act 2018 and the Criminal Procedure Code s. 70; the intake rules cannot be written without them.
- Intake check for search warrants: issued under Criminal Procedure Code s. 70; decryption or data-search demands additionally need the Attorney-General's consent (Computer Misuse Act s. 16(3)).
- Ability to produce connection metadata in a legible, removable form (s. 15(2)).
- Per-request audit record and a delayed-notice queue as a precaution, since secrecy duties are unknown.
- Hold no customer keys, so s. 16(1)(c) cannot be used to obtain them from us.
- Retention and interception-capability duties are unknown: flag as a blocker for deployment until resolved.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the text of the Interception of Communications Act 2018 (who may order a provider to disclose data or assist interception, secrecy duties), section 70 of the Criminal Procedure Code (who issues search warrants and on what standard), and any data retention rule.

## Open points and uncertainty

- laws.bahamas.gov.bs returned HTTP 403 to every request today; the 2018 Act and the Criminal Procedure Code are unverified.
- The Computer Misuse Act text read is the 2006 consolidation; later amendments, and a Computer Misuse Bill dated 2025 that appeared in search results, were not read: unverified.
- The US State Department 2023 country page for The Bahamas could not be opened, so no practice report was read.
- Budapest Convention invitation status unverified.
- This note is research, not legal advice.
