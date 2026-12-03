---
type: GovernmentAccessLaw
title: "Andorra: government access to data"
description: "Constitution Art. 15 requires a warrant for entry into a dwelling and a reasoned court order to lift communications privacy, with a flagrante delicto exception; the judge (batlle) authorises searches without consent and interception."
jurisdiction: "Andorra"
code: ad
region: Europe
constitutional_home_protection: "yes (Constitution Art. 15)"
constitutional_communications_secrecy: "yes (Constitution Art. 15)"
home_search_authority: "judge: batlle's written authorisation where the occupant does not consent (Code of Criminal Procedure Art. 26, 2006 consolidated text)"
home_search_warrantless_exceptions: "prior signed consent of the occupant after being told of the right to refuse; flagrante delicto or a pursued offender taking refuge (Constitution Art. 15; Code of Criminal Procedure Art. 26)"
provider_content_authority: "unknown: no provision on production of stored data was read; communications privacy may be lifted only by reasoned court order (Constitution Art. 15)"
provider_metadata_authority: "unknown"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: no provider-specific provision was read"
interception_authority: "judge: batlle, for major offences (Code of Criminal Procedure Art. 87 para. 2, 2006 consolidated text)"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown"
intelligence_access_without_court: "unknown: no intelligence statute was found; the constitution requires a reasoned court order for communications"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported (not checked beyond the statutes)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Andorra_1993?lang=en", "https://www.consellgeneral.ad/fitxers/documents/lleis-1989-2002/text-refos-codi-procediment-penal.pdf", "https://www.consellgeneral.ad/fitxers/documents/lleis-2014/llei-17-2014", "https://codamail.com/articles/privacy-law-directory/international/iceland.html", "https://eucrim.eu/documentation/ratifications/second-additional-protocol-to-the-convention-on-cybercrime-on-enhanced-co-operation-and-disclosure-of-electronic-evidence/"]
saved_text: []
tags: [government-access, ad, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Andorra: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ad_andorra.md).

This note is research, not legal advice. The Constitution was read in English on Constitute. The Code of Criminal Procedure (Codi de procediment penal) was read in Catalan in the consolidated text published in the official bulletin on 22 February 2006, hosted by the parliament (Consell General). A later consolidation (2008) and later amendments (including Law 17/2014, skimmed, and a 2022 reform) exist; the articles quoted below were not checked against the current text. Translations are the author's own.

## Plain summary

Andorra's constitution is unusually specific: nobody may enter a dwelling against the owner's will or without a warrant, except when a crime is being committed, and the privacy of communications may be lifted only by a reasoned court order. Under the criminal procedure code the police need the occupant's signed consent or a judge's written authorisation to search a home, and a judge orders any interception. We could not find the rules on how the authorities obtain data from a hosting company, on data retention, or on secrecy and notice. Until those are established, treat the position for hosted data as unknown.

## Constitutional protection of the home and of communications

- Art. 14: "The right to privacy, honour and reputation shall be guaranteed."
- Art. 15: "Inviolability of the dwelling shall be guaranteed. No one shall enter a dwelling or any other premises against the will of the owner or without a warrant, except in case of flagrant delicto. The privacy of communication shall also be guaranteed, except upon a reasoned court order."
(Primary, English translation.)

## Search and seizure in the home

The police may carry out necessary searches "with the prior signed consent of the person occupying the place and always with the obligation to notify that person beforehand of the right to refuse". "In case of refusal or absence of the person concerned, the police need the written authorisation of the batlle", which must specify the dwellings or premises and give reasons. The police may enter where an offender who is being pursued hides there or is caught in the act (Code of Criminal Procedure Art. 26, primary, 2006 text). No rule specific to computers was found in the 2006 text.

## Access to data held by a service provider

Not established. No production-order, preservation-order or provider-definition provision was read. Because Art. 15 of the Constitution requires a reasoned court order to lift the privacy of communication, a demand for communications data should come from a batlle; whether connection metadata held by a host counts as "communication" is not settled here.

## Interception and real-time collection

The police may intercept "telephone, telegraph, postal or other communications" only "with prior judicial authorisation" (Art. 26 point 4). For major offences the batlle may order interception at any stage of the investigation by a reasoned decision notified immediately to the public prosecutor, entered in a chronological register (Art. 87 para. 2, primary, 2006 text). No capability duty on providers was read.

## Data retention duties

Not established. No electronic communications law was read.

## Intelligence and national security access

Not established. No intelligence-service statute was found.

## Secrecy, notice and transparency

Not established.

## Compelled decryption and assistance

Not established.

## Cross-border requests

- Budapest Convention: party (secondary: CodaMail directory citing the Council of Europe Treaty Office chart, July 2026). Second Additional Protocol: signed 20 May 2022, no ratification listed (secondary: eucrim).
- CLOUD Act: no agreement found.
- Andorra is neither an EU nor an EEA member; the e-Evidence Regulation does not apply.

## What MineDefender must build

- Intake check: accept only a reasoned written decision of a batlle or court for any customer data (Constitution Art. 15; Code of Criminal Procedure Arts. 26, 87).
- Audit record per request and transparency counters.
- A delayed-notice queue that holds customer notification until counsel confirms it is permitted, since secrecy rules were not established.
- Do not deploy an Andorran instance before local counsel confirms the current Code of Criminal Procedure provisions on stored data and whether any retention or assistance duty applies to a hosting service.
- Hold no customer keys.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the current text of the Code of Criminal Procedure on seizure and production of stored data, any electronic communications or data retention law, and the rules on secrecy and notification. The constitutional position for the home (a warrant or the owner's consent, except in flagrante delicto) is clear and can be stated once the rest is confirmed.

## Open points and uncertainty

- Unverified: currency of Arts. 26 and 87 (2006 consolidation); everything about provider access, retention, intelligence, secrecy, notice and decryption.
- The government's legal portal and the official bulletin (bopa.ad) were not searched; one WebSearch was used.
- Budapest status rests on secondary sources because the Council of Europe site returned 403.
