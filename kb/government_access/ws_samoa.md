---
type: GovernmentAccessLaw
title: "Samoa: government access to data"
description: "The Constitution has no clause on the home, search or privacy; a Judge or Registrar issues search warrants, and a Judge issues surveillance warrants for interception, with telecom licensees bound to assist."
jurisdiction: "Samoa"
code: ws
region: Asia-Pacific
constitutional_home_protection: "no (no provision on search, the home or privacy found in the Constitution)"
constitutional_communications_secrecy: "no (no provision found)"
home_search_authority: "judge: Criminal Procedure Act 2016 s 33 (Judge or Registrar)"
home_search_warrantless_exceptions: "invitation by a resident to help a person in danger; 'circumstances of seriousness and urgency' (Police Powers Act 2007 s 28); entry to arrest (s 29)"
provider_content_authority: "judge: Criminal Procedure Act 2016 s 33 search and seize warrant (Judge or Registrar); no provider-specific production order found"
provider_metadata_authority: "unknown: no specific statute found (Telecommunications Act 2005 not read); s 33 warrant is the route identified"
provider_subscriber_data_authority: "unknown: Telecommunications Act 2005 not read"
hosted_service_in_scope: "unclear: no provider-specific production regime found; the interception-assistance duty binds Telecommunications Act 2005 licensees only (Police Powers Act 2007 s 11)"
interception_authority: "judge: Police Powers Act 2007 ss 3-4 (surveillance warrant from a Judge; emergency permit s 7)"
interception_capability_duty: "unknown: licensees must assist (Police Powers Act 2007 s 11); no build duty read"
data_retention_mandate: "unknown (Telecommunications Act 2005 not read)"
intelligence_access_without_court: "unknown: no statute located"
gag_order: "unknown: no general gag found; Police Powers Act 2007 s 10 prohibits disclosing lawfully intercepted communications"
notice_to_person: "unknown (not found)"
compelled_decryption: "unknown (none found in the passages read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Samoa_2025?lang=en", "http://web.archive.org/web/20250128011452/http://www.paclii.org/ws/legis/consol_act/cpa2016188/", "http://web.archive.org/web/20250130131012/http://www.paclii.org/ws/legis/consol_act_2020/ppa2007165/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, ws, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Samoa: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ws_samoa.md).

## Plain summary

Samoa's Constitution does not contain a right to privacy or a rule about searching homes; the protection is in ordinary Acts. Police generally need a search warrant from a Judge or court Registrar, but may enter premises without one in serious and urgent circumstances. Interception of private communications needs a surveillance warrant from a Judge, and licensed telecommunications operators must assist. We found no law that specifically lets police order a hosting company to produce data, so the route we can identify for a hosted copy is the ordinary search warrant. We did not read the Telecommunications Act or the computer-crime part of the Crimes Act, so retention, licensing and decryption duties are unknown.

## Constitutional protection of the home and of communications

The Constitution (read on Constitute, text as amended to 2025) was searched for "privacy", "search", "home", "premises", "seizure" and "communications": no fundamental-rights article on any of them was found. Part II covers life, liberty, fair trial, religion, expression, assembly, movement and property. Protection therefore rests on statute and common law.

## Search and seizure in the home

- Criminal Procedure Act 2016 s 33(2) (2018 consolidation, archived PacLII copy): "A Judge or Registrar may issue a search and seize warrant, or a restraining order" if satisfied on oath that there is reasonable ground for believing that a place holds anything connected with an offence punishable by imprisonment.
- Police Powers Act 2007 (2020 consolidation, archived PacLII copy) s 28: a police officer may enter premises when invited by a resident to help a person in danger, "under a warrant", or "in circumstances of seriousness and urgency". s 29: entry to arrest. ss 32-35: what a search warrant authorises, including bringing equipment to examine things found. No computer-specific rule was noted.

## Access to data held by a service provider

No production-order, preservation or subscriber-data provision was found in the two Acts read. A s 33 warrant extends to any "building ... receptacle, premises, or place", which would include a data centre. The Telecommunications Act 2005 and the Crimes Act 2013 computer provisions were not read (archive copy of the latter failed to load).

## Interception and real-time collection

Police Powers Act 2007 s 3: application "to a Judge" for a surveillance warrant to "intercept a private communication by means of an interception device" or to observe by optical device. s 4: the Judge must find it in the best interests of the administration of justice and that there are reasonable grounds for suspecting a "serious offence" and that evidence will be obtained. Warrants last up to 90 days (s 5(6)) and are renewable (s 6). s 7: a Judge may grant an oral emergency permit. s 11: it is a condition of every Telecommunications Act 2005 licence that the licensee assist police executing the warrant. s 12: the Commissioner reports annually to the Legislative Assembly.

## Data retention duties

Not established.

## Intelligence and national security access

Not established.

## Secrecy, notice and transparency

s 10 of the Police Powers Act prohibits disclosure of lawfully intercepted communications by those who intercept or assist. No general gag on search warrants and no notice rule was found.

## Compelled decryption and assistance

None found in the passages read.

## Cross-border requests

Samoa does not appear in the list of Budapest Convention parties consulted (secondary: Wikipedia, May 2026). A Mutual Assistance in Criminal Matters Act 2007 exists (title seen in search results; not read). No CLOUD Act agreement was found.

## What MineDefender must build

- Legal-process intake that checks for a search and seize warrant from a Judge or Registrar (Criminal Procedure Act 2016 s 33) or a surveillance warrant from a Judge (Police Powers Act 2007 ss 3-5).
- A procedure for warrantless entry claimed under s 28(c): record the officer, the stated urgency and what was taken.
- A per-request audit record, customer notification by default (no general gag found), transparency counters.
- Before deployment: confirm whether a hosting service needs a Telecommunications Act 2005 licence; if it did, the s 11 assistance condition would apply. Read that Act for retention duties.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Samoa.** Samoa's Constitution does not protect privacy; the protections are ordinary laws. Police generally need a search warrant from a Judge or court Registrar to take your records from us, although the law lets police enter premises without a warrant in serious and urgent circumstances. We hold connection metadata only. We have not been able to confirm the telecommunications rules or any intelligence powers, so this description is incomplete.

**Your data in your home in Samoa.** Police generally need a search warrant from a Judge or Registrar to search your home. They may enter without one in serious and urgent circumstances, to make an arrest, or when a resident invites them in to help someone in danger. Listening in on private communications needs a Judge's surveillance warrant. We hold no copy of data kept only on your LocalDefender box.

## Open points and uncertainty

- Telecommunications Act 2005, Crimes Act 2013 (computer offences and any procedural powers), intelligence law: not read.
- Whether amendments to the Police Powers Act after the 2020 consolidation (a 2020 amending Act exists) changed the provisions quoted: not checked.
- Budapest Convention status from a secondary list only.
