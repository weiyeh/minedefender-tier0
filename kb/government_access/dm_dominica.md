---
type: GovernmentAccessLaw
title: "Dominica: government access to data"
description: "The Constitution protects premises against search without lawful authority and the Telecommunications Act requires a court order to intercept messages or disclose subscriber information; no cybercrime procedure law in force was found."
jurisdiction: "Dominica"
code: dm
region: Americas
constitutional_home_protection: "yes (Constitution s. 7)"
constitutional_communications_secrecy: "yes (Constitution s. 10(1), freedom from interference with correspondence)"
home_search_authority: "unknown: search warrant statute not read today"
home_search_warrantless_exceptions: "consent (Constitution s. 7(1)); others unknown"
provider_content_authority: "judge: Telecommunications Act 2000 s. 61 (court order, public telecommunications networks); hosting providers unknown"
provider_metadata_authority: "unknown: no provision found; search warrant law not read"
provider_subscriber_data_authority: "judge: Telecommunications Act 2000 s. 62 (court order, telecommunications providers)"
hosted_service_in_scope: "unclear: ss. 61-62 concern public telecommunications networks and telecommunications providers; no cybercrime procedure law in force was found"
interception_authority: "judge: Telecommunications Act 2000 s. 61 (court order under that Act or any other enactment)"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown (none found in the Act read)"
intelligence_access_without_court: "unknown"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported (US State Department 2023 human rights report)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Dominica_2014?lang=en", "https://www.dominica.gov.dm/laws/2000/act8-2000.pdf", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/dominica/", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention"]
saved_text: [docs/government_access/dm/dm_telecommunications-act-2000_en.pdf]
tags: [government-access, dm, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Dominica: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/dm_dominica.md).

## Plain summary

Dominica's Constitution protects a person's premises and property from search without consent, except under laws made for listed public purposes. The Telecommunications Act 2000 makes messages on public telecommunications networks and subscribers' personal information confidential, to be intercepted or disclosed only with consent or a court order. Beyond that, we found little: an Electronic Crimes Bill of 2013 is reported never to have come into force, and we found no interception statute and no specific law on production or preservation of stored data. This means that access to a hosted copy would most likely proceed by ordinary search warrant, under provisions we could not read today. Until the search warrant law is read, this note is not a sufficient basis for privacy terms.

## Constitutional protection of the home and of communications

Section 7(1): "Except with his own consent, a person shall not be subjected to the search of his person or his property or the entry by others on his premises." Section 7(2) saves laws reasonably required in the interest of defence, public safety, public order and similar purposes, or to protect the rights of others, unless shown not to be reasonably justifiable in a democratic society. Section 10(1) protects freedom of expression including "freedom from interference with his correspondence" (primary, read). No judge's warrant is named in the Constitution.

## Search and seizure in the home

Not established. The Magistrate's Code of Procedure Act, Chap. 4:20, and the Criminal Law and Procedure Act, Chap. 12:01, are published on the government website only as large scanned files that could not be downloaded or converted to text today. Who issues search warrants and on what standard is unverified.

## Access to data held by a service provider

Telecommunications Act 2000 (Act 8 of 2000), read on the government website:
- s. 61: "Any message transmitted over a public telecommunications network, shall be confidential and shall not be intercepted or interrupted without the consent of the sender, or without a court order made under this Act or any other enactment."
- s. 62: "Any personal information relating to a subscriber shall be confidential and shall not be disclosed by any telecommunications provider without the consent of the subscriber or court order under this Act or any other enactment."

These bind telecommunications providers. Nothing was found that defines a hosting or online service as a provider with disclosure duties. An Electronic Crimes Bill (2013) is reported as "not yet in force" (Council of Europe Octopus profile, seen only as a search-result summary; not opened). An Electronic Evidence Act 2010 exists and is reported to deal with admissibility of electronic records rather than investigative powers (secondary, not read).

## Interception and real-time collection

Section 61 of the Telecommunications Act requires a court order. Section 64 creates an offence of unlawful interception and disclosure (heading read). No dedicated interception statute, procedure for obtaining the court order, or provider capability duty was found.

## Data retention duties

None found in the Telecommunications Act as read. Not confirmed against regulations or licence conditions.

## Intelligence and national security access

Unknown. Nothing was found or read.

## Secrecy, notice and transparency

Unknown. No provision on secrecy of orders or on notice to the affected person was found.

## Compelled decryption and assistance

Unknown. No provision found.

## Cross-border requests

Dominica is not among states listed as having ratified the Budapest Convention (Wikipedia, as of May 2026; Council of Europe table unreachable). No CLOUD Act agreement (US Department of Justice page, read).

## What MineDefender must build

- Before any deployment: obtain and read the search warrant provisions (Magistrate's Code of Procedure Act; Criminal Law and Procedure Act) and confirm whether any electronic crimes or interception law has been enacted since 2013.
- Intake check, provisional: require a court order or a judicially issued warrant before disclosing anything, consistent with Telecommunications Act ss. 61-62 and Constitution s. 7.
- Per-request audit record.
- Default to notifying the customer unless counsel identifies a legal bar, since no secrecy duty was found; keep a delayed-notice queue in case an order itself imposes one.
- Hold no customer keys and minimise the hosted copy; no decryption or retention duty was found, but neither was their absence confirmed.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the search warrant provisions that would govern access to a hosted copy and to a home, confirmation of whether any electronic crimes or interception statute is in force, and any rule on secrecy of orders.

## Open points and uncertainty

- Search warrant law not read: unverified.
- Status of the Electronic Crimes Bill 2013 rests on an undated secondary summary; a search for enactments in 2024-2026 found nothing, which is not proof that none exists.
- The Telecommunications Act 2000 may have been replaced or amended by later electronic communications legislation; currency unverified.
- Budapest Convention invitation status unverified.
- This note is research, not legal advice.
