---
type: GovernmentAccessLaw
title: "Marshall Islands: government access to data"
description: "The Constitution forbids unreasonable search and seizure, requires warrants on probable cause, gives extra protection to third-party premises and guarantees privacy; the statutory search-warrant procedure and any cybercrime procedure could not be read."
jurisdiction: "Marshall Islands"
code: mh
region: Asia-Pacific
constitutional_home_protection: "yes (Constitution Art II s 3)"
constitutional_communications_secrecy: "limited (Art II s 3 covers 'papers and effects'; Art II s 13 protects against unreasonable intrusions into privacy)"
home_search_authority: "judge: Constitution Art II s 3(1) (warrant on probable cause, oath or affirmation); issuing official not identified, Criminal Procedure Act ss 125-135 repealed by P.L. 2005-33"
home_search_warrantless_exceptions: "search incident to arrest (Criminal Procedure Act, 32 MIRC Ch 1, s 123); Constitution Art II s 3(2) deems a warrantless search unreasonable if there was adequate time to obtain a warrant"
provider_content_authority: "unknown: Constitution Art II s 3(4) requires a prior subpoena and hearing, or a warrant with a finding of risk, for third-party premises; statute not found"
provider_metadata_authority: "unknown: no statute read"
provider_subscriber_data_authority: "unknown: no statute read"
hosted_service_in_scope: "unclear: a Cybercrimes Act 2025 appears in PacLII's listing but could not be opened"
interception_authority: "unknown"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown"
intelligence_access_without_court: "unknown: no statute located"
gag_order: "unknown"
notice_to_person: "unknown (no statute read; Constitution Art II s 3(4): prior notice and adversary hearing for third-party premises unless the issuing officer finds undue risk)"
compelled_decryption: "unknown"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Marshall_Islands_1995?lang=en", "http://web.archive.org/web/20250128105042/http://www.paclii.org/mh/legis/consol_act/cpa188/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, mh, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Marshall Islands: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/mh_marshall-islands.md).

## Plain summary

The Marshall Islands Constitution has some of the strongest search protections in the region. It forbids unreasonable searches, requires warrants on probable cause, treats a warrantless search as unreasonable if there was time to get a warrant, and bars the use of unlawfully obtained evidence. It also has a rule that matters for a hosted copy: premises belonging to someone other than the suspect may generally be searched only after that person has had the chance to answer a subpoena at a hearing, unless the officer issuing a warrant finds that notice would risk the evidence being lost. Below the Constitution we could establish very little. The statutory warrant procedure was repealed from the Act we read in 2005, and a Cybercrimes Act 2025 appears to exist but could not be opened.

## Constitutional protection of the home and of communications

Constitution Art II (read on Constitute, text to 1995):

- s 3(1): "The right of the people to be secure in their persons, houses, papers and effects, against unreasonable searches and seizures, shall not be violated, and no warrants shall issue, but upon probable cause, supported by oath or affirmation, and particularly describing the place to be searched, and the persons or things to be seized."
- s 3(2): "A search or seizure shall be deemed unreasonable as a matter of law if no warrant has been obtained despite adequate time to obtain one."
- s 3(4): a search of premises not belonging to or occupied by the suspect is unreasonable unless that person "has been given a prior opportunity, in an adversary hearing, to challenge or comply with a subpoena", or the officer issuing a warrant "has reasonably determined that such prior notice and hearing would create an undue risk" that the things sought would be removed.
- s 3(5): "Evidence obtained through an unreasonable search cannot be used to support a criminal conviction."
- s 13: "All persons shall be free from unreasonable interference in personal choices that do not injure others and from unreasonable intrusions into their privacy."

Constitutional amendments after 1995 were not checked.

## Search and seizure in the home

Criminal Procedure Act, 32 MIRC Ch 1 (Marshall Islands Revised Code 2014, archived PacLII copy): s 123 allows the person and "the premises where the arrest is made, so far as the premises are controlled by the person arrested" to be searched on arrest without a warrant; s 124 covers forcing entry to arrest. Sections 125-135, where the search-warrant procedure used to be, are marked "Reserved [Repealed by P.L. 2005-33]". Where that procedure now sits (probably court rules) was not found, so the issuing official is not identified here.

## Access to data held by a service provider

Not established in statute. On the constitutional text, MineDefender's servers would be "premises not belonging to or occupied by" the suspect, so Art II s 3(4) would generally require a subpoena with a prior adversary hearing, or a warrant with a specific finding of risk. A document titled as a Cybercrimes Act 2025 with a Public Law number appears in PacLII's Marshall Islands sessional legislation (seen as a search result URL only); another secondary source says a Cybercrime Bill remained unenacted as of May 2026. The conflict is unresolved.

## Interception and real-time collection

Not established.

## Data retention duties

Not established.

## Intelligence and national security access

Not established.

## Secrecy, notice and transparency

No statute found. Art II s 3(4) builds prior notice to the holder of third-party premises into the constitutional default.

## Compelled decryption and assistance

Not established.

## Cross-border requests

The Marshall Islands does not appear in the list of Budapest Convention parties consulted (secondary: Wikipedia, May 2026). No CLOUD Act agreement was found. The Compact of Free Association with the United States includes law-enforcement cooperation, stated from general knowledge and not read today.

## What MineDefender must build

- Legal-process intake that, for any demand on the hosted copy, checks for either a subpoena with an opportunity to be heard or a warrant recording the Art II s 3(4) risk finding, and records which.
- A standing instruction to appear and be heard when subpoenaed, since the Constitution gives the holder that opportunity.
- A per-request audit record, customer notification by default unless an order forbids it, transparency counters.
- Before deployment: obtain and read the Cybercrimes Act 2025 (if enacted), the current search-warrant rules and the telecommunications law; retention or assistance duties are unknown.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the current search-warrant procedure, the text and status of the Cybercrimes Act 2025, the telecommunications law, and any rules on interception, retention, secrecy and intelligence access. What can be said is limited to the Constitution: it forbids unreasonable searches of homes and papers, generally requires a warrant on probable cause, and generally gives a third party holding someone else's records the chance to be heard on a subpoena before its premises are searched.

## Open points and uncertainty

- Everything below the Constitution on provider access, interception, retention, secrecy, decryption and intelligence: `unknown`.
- Status and content of the Cybercrimes Act 2025: unverified.
- Replacement for repealed ss 125-135 of the Criminal Procedure Act: not found.
- Budapest Convention status from a secondary list only.
