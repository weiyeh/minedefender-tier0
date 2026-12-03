---
type: GovernmentAccessLaw
title: "Solomon Islands: government access to data"
description: "The Constitution protects the privacy of the home and correspondence subject to exceptions for investigating breaches of the law; a magistrate or justice of the peace issues search warrants; no cybercrime or provider-access statute was found."
jurisdiction: "Solomon Islands"
code: sb
region: Asia-Pacific
constitutional_home_protection: "yes (Constitution s 9)"
constitutional_communications_secrecy: "limited (Constitution s 12(1): freedom from interference with correspondence, as part of freedom of expression)"
home_search_authority: "judge: Criminal Procedure Code (Cap 7) s 101 (Magistrate or justice of the peace)"
home_search_warrantless_exceptions: "unknown (Police Act not read); Constitution s 9(2) permits laws for 'the prevention and investigation of breaches of the law'"
provider_content_authority: "unknown: no production-order statute found; search warrant under Criminal Procedure Code s 101 is the only route identified"
provider_metadata_authority: "unknown: Telecommunications Act 2009 not read"
provider_subscriber_data_authority: "unknown: Telecommunications Act 2009 not read"
hosted_service_in_scope: "unclear: no provider-specific regime found; a s 101 warrant reaches any 'building ... receptacle or place'"
interception_authority: "unknown: no interception-warrant statute found"
interception_capability_duty: "unknown: Telecommunications Act 2009 not read"
data_retention_mandate: "unknown (Telecommunications Act 2009 not read)"
intelligence_access_without_court: "unknown: no statute located"
gag_order: "unknown: none found"
notice_to_person: "unknown (not found)"
compelled_decryption: "unknown (none found)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Solomon_Islands_2018?lang=en", "http://web.archive.org/web/20250129140823/http://www.paclii.org/sb/legis/consol_act/cpc190/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, sb, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Solomon Islands: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/sb_solomon-islands.md).

## Plain summary

The Solomon Islands Constitution protects people from search of their property and entry on their premises without consent, and protects correspondence, but allows laws that override this for purposes such as investigating breaches of the law. Police need a search warrant from a magistrate or justice of the peace to search a home. We found no law specifically about ordering a company to hand over data, about interception warrants or about data retention; secondary sources say there is no dedicated cybercrime statute and that a Bill is being developed. For a hosted copy, the only route we can point to is an ordinary search warrant. Most of this note is "unknown".

## Constitutional protection of the home and of communications

Constitution (read on Constitute, 2018 text) s 9(1): "Except with his own consent, no person shall be subjected to the search of his person or his property or the entry by others on his premises." s 9(2) saves laws made in the interests of defence, public safety, public order, "the prevention and investigation of breaches of the law" and similar purposes, and for entry to prevent or detect criminal offences. s 12(1): freedom of expression includes "freedom from interference with his correspondence", with exceptions including regulating telephony and posts.

## Search and seizure in the home

Criminal Procedure Code (Cap 7; consolidated text, archived PacLII copy) s 101: where it is proved on oath to "a Magistrate or a justice of the peace" that, in fact or on reasonable suspicion, anything connected with an offence or necessary to an investigation is in a building or place, they may issue a search warrant authorising a police officer or other named person to search and seize. A 2019 High Court decision (Xiang Lin Timbers v Attorney General, found by search, not read) is reported as holding that s 101 does not require the warrant to identify an offence. No computer-specific rule was found.

## Access to data held by a service provider

No production-order, preservation or subscriber-data statute was found. Secondary summaries found by search say there is no dedicated cybercrime statute and that a Cybercrime Bill is being drafted (undated press report). The Telecommunications Act 2009 was not read. A hosted Tier 0 instance would be reached by a s 101 search warrant.

## Interception and real-time collection

Not established.

## Data retention duties

Not established.

## Intelligence and national security access

Not established.

## Secrecy, notice and transparency

No provision found.

## Compelled decryption and assistance

No provision found.

## Cross-border requests

Solomon Islands does not appear in the list of Budapest Convention parties consulted (secondary: Wikipedia, May 2026). A Mutual Assistance in Criminal Matters Act 2002 exists (title seen in search results; not read). No CLOUD Act agreement was found.

## What MineDefender must build

- Legal-process intake that checks for a search warrant issued by a Magistrate or justice of the peace (Criminal Procedure Code s 101).
- A per-request audit record, customer notification by default (no gag found), and transparency counters.
- Before deployment: read the Telecommunications Act 2009 for licensing, interception-assistance and retention duties, and track the Cybercrime Bill.
- No retention conflict identified so far.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the Telecommunications Act 2009 (licensing, interception, disclosure of customer information), the Police Act (warrantless powers), any rule on secrecy or notice, and intelligence access. What can be said is limited to this: police generally need a warrant from a magistrate or justice of the peace to search premises in Solomon Islands, including a home.

## Open points and uncertainty

- Provider access, interception, retention, secrecy, decryption and intelligence: all `unknown`.
- Status of the Cybercrime Bill unverified.
- Budapest Convention status from a secondary list only.
