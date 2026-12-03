---
type: GovernmentAccessLaw
title: "Micronesia: government access to data"
description: "The Constitution forbids unreasonable search, seizure or invasion of privacy and requires probable cause for warrants; search warrants come from a court, judge or clerk; no provider-access, interception or cybercrime statute was found."
jurisdiction: "Federated States of Micronesia"
code: fm
region: Asia-Pacific
constitutional_home_protection: "yes (Constitution Art IV s 5)"
constitutional_communications_secrecy: "limited (Art IV s 5 covers 'papers, and other possessions' and 'invasion of privacy'; no specific communications clause)"
home_search_authority: "judge: FSM Code Title 12 s 303 (any court, any judge, or the clerk of courts within limits set by the Chief Justice)"
home_search_warrantless_exceptions: "search incident to arrest of the person and premises they control (12 FSMC s 301); oral order of a municipal court judge in place of a warrant (s 310)"
provider_content_authority: "judge: no provider-specific statute found; search warrant under 12 FSMC ss 303-306 on probable cause"
provider_metadata_authority: "unknown: no specific statute found; search warrant is the route identified"
provider_subscriber_data_authority: "unknown: no specific statute found"
hosted_service_in_scope: "unclear: no provider-specific regime found; a search warrant reaches property at any place in the district"
interception_authority: "unknown: no interception statute found"
interception_capability_duty: "unknown: telecommunications law (Title 21) not read"
data_retention_mandate: "unknown (telecommunications law not read)"
intelligence_access_without_court: "unknown: no statute located"
gag_order: "unknown: none found"
notice_to_person: "required-after (12 FSMC s 307: execution and return with inventory; heading read, text not quoted)"
compelled_decryption: "unknown (none found; Constitution Art IV s 7 bars compelled self-incriminating evidence)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Micronesia_1990?lang=en", "https://fsmlaw.org/fsm/code/title12/T12_Ch03.htm", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, fm, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Micronesia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/fm_micronesia.md).

## Plain summary

The Constitution of the Federated States of Micronesia, modelled on the United States Fourth Amendment, forbids unreasonable search, seizure or invasion of privacy and says a warrant needs probable cause and a specific description. National law lets a court, a judge or a clerk of courts issue a search warrant; police may search without one when making an arrest. We found no national law about ordering a company to hand over data, about interception or about data retention, so for a hosted copy the route we can identify is an ordinary search warrant. The four states (Chuuk, Kosrae, Pohnpei, Yap) have their own codes, which we did not read.

## Constitutional protection of the home and of communications

Constitution Art IV s 5 (read on Constitute): "The right of the people to be secure in their persons, houses, papers, and other possessions against unreasonable search, seizure, or invasion of privacy may not be violated. A warrant may not issue except on probable cause, supported by affidavit particularly describing the place to be searched and the persons or things to be seized." Art IV s 7: a person may not be compelled to give evidence that may be used against him in a criminal case.

## Search and seizure in the home

FSM Code Title 12, chapter 3 (read on fsmlaw.org, the Legal Information System of the FSM):

- s 303: a search warrant may be issued by "any court", "any judge", "the clerk of courts for a district subject to such limitations as the Chief Justice ... may impose", or another person authorised in writing (a Trust Territory holdover referring to the High Commissioner).
- s 305: the applicant must appear personally and apply under oath, setting out the grounds.
- s 301: on arrest, the person arrested and "the premises where the arrest is made, so far as the premises are controlled by the person arrested" may be searched without a warrant.
- s 310: a municipal court judge may issue "an oral order in place of a search warrant" if the public interest requires.
- Case annotations on the same page (Ludwig v. FSM, 2 FSM Intrm. 27 (App. 1985)): no search is reasonable unless justified by probable cause. A secondary summary found by search reports FSM Supreme Court rulings that warrants for electronic data must be particularly specific, with applications under Rule 41 of the Rules of Criminal Procedure (not read).

## Access to data held by a service provider

No production-order, preservation or subscriber-data statute was found. A search warrant under chapter 3 is the route identified. FSM Code Title 21 (telecommunications) was not read.

## Interception and real-time collection

Not established.

## Data retention duties

Not established.

## Intelligence and national security access

Not established.

## Secrecy, notice and transparency

No gag provision found. s 307 requires a return with inventory after execution and s 312 allows a motion for return of property and to suppress evidence (headings read).

## Compelled decryption and assistance

No statute found. Art IV s 7 limits compelling a person to give self-incriminating evidence.

## Cross-border requests

The FSM does not appear in the list of Budapest Convention parties consulted (secondary: Wikipedia, May 2026). No CLOUD Act agreement was found. The Compact of Free Association with the United States includes law-enforcement cooperation arrangements, stated from general knowledge and not read today.

## What MineDefender must build

- Legal-process intake that checks a search warrant was issued by a court, judge or clerk of courts on a sworn application (12 FSMC ss 303, 305), and that it describes the things sought with particularity (Art IV s 5).
- A check on which government is acting: national or one of the four states, each with its own code.
- A per-request audit record, customer notification by default (no gag found), transparency counters.
- Before deployment: read Title 21 and the telecommunications regulator's licensing rules; no retention conflict is identified so far.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in the Federated States of Micronesia.** The Constitution protects you against unreasonable search, seizure and invasion of privacy. Police generally need a search warrant, issued on probable cause by a court, a judge or a clerk of courts, to take your records from us. We found no law that lets the government order us to collect data about you or to keep it. We hold connection metadata only. We could not confirm the telecommunications rules, state laws or any intelligence powers, so this description is incomplete.

**Your data in your home in the Federated States of Micronesia.** Police generally need a search warrant issued on probable cause to search your home. They may search without one when they arrest you there, and a municipal court judge may give an oral order in place of a warrant. You cannot be compelled to give evidence against yourself. We hold no copy of data kept only on your LocalDefender box.

## Open points and uncertainty

- State codes and state constitutions (Chuuk, Kosrae, Pohnpei, Yap): not read.
- Title 21 (telecommunications), Rules of Criminal Procedure Rule 41, any cybercrime or interception legislation: not read or not found.
- The currency date of the fsmlaw.org code text was not established.
- Budapest Convention status from a secondary list only.
