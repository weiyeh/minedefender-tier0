---
type: GovernmentAccessLaw
title: "Palau: government access to data"
description: "The Constitution secures person, house, papers and effects against entry, search and seizure and allows warrants only from a justice or judge on probable cause; no provider-access, interception or data-retention statute was found."
jurisdiction: "Palau"
code: pw
region: Asia-Pacific
constitutional_home_protection: "yes (Constitution Art IV ss 4 and 6)"
constitutional_communications_secrecy: "limited (Art IV s 4 covers 'papers and effects'; no specific communications clause)"
home_search_authority: "judge: Constitution Art IV s 6 (justice or judge, probable cause, affidavit); 18 PNC s 303 also lists courts and the Clerk of Courts"
home_search_warrantless_exceptions: "search in connection with arrest (18 PNC s 301); oral order in lieu of a search warrant (18 PNC s 310, heading read)"
provider_content_authority: "judge: no provider-specific statute found; search warrant under 18 PNC ss 303-306"
provider_metadata_authority: "unknown: no specific statute found; search warrant is the route identified"
provider_subscriber_data_authority: "unknown: no specific statute found"
hosted_service_in_scope: "unclear: no provider-specific regime found"
interception_authority: "unknown: no interception statute found in Title 18"
interception_capability_duty: "unknown: Title 15 (Communications) not read"
data_retention_mandate: "unknown (Title 15 not read)"
intelligence_access_without_court: "unknown: no statute located"
gag_order: "unknown: none found"
notice_to_person: "required-after (18 PNC s 307: execution and return with inventory; heading read)"
compelled_decryption: "unknown (none found)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Palau_1992?lang=en", "http://web.archive.org/web/20241227233409/https://paclii.org/pw/legis/consol_act/cpt18228.pdf", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, pw, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Palau: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/pw_palau.md).

## Plain summary

Palau's Constitution gives every person the right to be secure in their person, house, papers and effects against entry, search and seizure, and says a search warrant may only come from a justice or judge, on probable cause and a sworn affidavit. The criminal procedure title of the national code sets out how warrants are applied for and executed, and allows a search without a warrant in connection with an arrest. We found no Palauan law about ordering a company to hand over data, about interception or about data retention, and a secondary source says the criminal procedure code has no rules specific to electronic evidence. For a hosted copy the route we can identify is an ordinary search warrant.

## Constitutional protection of the home and of communications

Constitution (read on Constitute, 1992 text) Art IV s 4: "Every person has the right to be secure in his person, house, papers and effects against entry, search and seizure." Art IV s 6: "A warrant for search and seizure may not issue except from a justice or judge on probable cause supported by an affidavit particularly describing the place, persons, or things to be searched, arrested, or seized." Later constitutional amendments were not checked.

## Search and seizure in the home

Palau National Code Title 18 (Criminal Procedure), chapter 3 (archived PacLII PDF read):

- s 303: officials authorised to issue a search warrant are "any court", "any judge or justice", and "the Clerk of Courts subject to such limitations as the Chief Justice may impose". The constitutional text quoted above speaks only of a justice or judge; how the clerk's statutory authority is reconciled with it was not researched.
- s 305: the applicant appears personally and applies under oath, setting out the grounds.
- s 301: searches and seizures in connection with arrests need no warrant.
- s 310: "Oral order in lieu of search warrant" (heading read; text not examined).

## Access to data held by a service provider

No production-order, preservation or subscriber-data provision was found; a keyword search of Title 18 for "wiretap", "intercept" and "electronic" found nothing relevant. A Council of Europe country summary found by search (secondary) says the criminal procedure code has no rules or powers specific to electronic evidence and that computer offences are in 17 PNC chapter 31. Title 15 (Communications) was not read.

## Interception and real-time collection

Not established.

## Data retention duties

Not established.

## Intelligence and national security access

Not established.

## Secrecy, notice and transparency

No gag provision found. s 307 provides for execution and return with an inventory (heading read).

## Compelled decryption and assistance

No provision found.

## Cross-border requests

Palau does not appear in the list of Budapest Convention parties consulted (secondary: Wikipedia, May 2026). No CLOUD Act agreement was found. The Compact of Free Association with the United States includes law-enforcement cooperation, stated from general knowledge and not read today.

## What MineDefender must build

- Legal-process intake that checks a search warrant was issued on a sworn application by a judge or justice (Constitution Art IV s 6; 18 PNC ss 303, 305), flags any warrant signed only by the Clerk of Courts for legal review, and checks particularity.
- A per-request audit record, customer notification by default (no gag found), transparency counters.
- Before deployment: read Title 15 for licensing or assistance duties on communications providers; no retention conflict is identified so far.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Palau.** The Constitution protects your papers and effects against search and seizure. Police generally need a search warrant, issued by a justice or judge on probable cause, to take your records from us. We found no law that lets the government order us to collect data about you or to keep it. We hold connection metadata only. We could not confirm the communications rules or any intelligence powers, so this description is incomplete.

**Your data in your home in Palau.** The Constitution protects your house against entry, search and seizure, and police generally need a warrant from a justice or judge. A search without a warrant is allowed in connection with an arrest. We hold no copy of data kept only on your LocalDefender box.

## Open points and uncertainty

- Title 15 (Communications), 17 PNC chapter 31, any interception or cybercrime procedure law: not read.
- The date of the Title 18 text in the archive copy and later amendments: not established.
- Constitutional amendments after the 1992 text: not checked.
- Budapest Convention status from a secondary list only.
