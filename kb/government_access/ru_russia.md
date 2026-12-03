---
type: GovernmentAccessLaw
title: "Russia: government access to data"
description: "The Constitution requires a court order to enter a home or read communications, but a registered hosting provider must give security agencies built-in access to its systems and investigators can seize hosted records on their own decree."
jurisdiction: "Russia"
code: ru
region: Europe
constitutional_home_protection: "limited (Art. 25: court order or cases set by federal law)"
constitutional_communications_secrecy: "yes (Art. 23(2): court order only)"
home_search_authority: "judge: Criminal Procedure Code, Arts. 165 and 182(3)"
home_search_warrantless_exceptions: "urgent cases on the investigator's own decree with notice to judge and prosecutor within 3 days (CPC Art. 165(5)); urgent operational-search entry with court notice in 24 hours and decision in 48 hours (Law 144-FZ Art. 8)"
provider_content_authority: "mixed: investigator's decree for seizure (CPC Arts. 182(2), 183); court for communications content (CPC Art. 186; Law 144-FZ Arts. 8-9)"
provider_metadata_authority: "mixed: court for connection records from a communications organisation (CPC Art. 186.1); direct agency access to retained data (Law 126-FZ Art. 64(1.1); Law 149-FZ Art. 10.1(3.1))"
provider_subscriber_data_authority: "executive: Law 126-FZ Art. 64(1.1); Law 149-FZ Art. 10.1(4.2)(1.1)"
hosted_service_in_scope: "yes: a hosting provider must register and meet agency access requirements (Law 149-FZ Art. 10.2-1); a service that processes user messages is also an 'organiser of information dissemination' (Art. 10.1)"
interception_authority: "judge: CPC Art. 186; Law 144-FZ Arts. 8-9 (urgent start without court for 48 hours)"
interception_capability_duty: "yes: communications operators (Law 126-FZ Art. 64(2)), organisers of information dissemination (Law 149-FZ Art. 10.1(4)) and hosting providers (Art. 10.2-1(3))"
data_retention_mandate: "yes: 3 years for metadata, up to 6 months for content, stored in Russia, communications operators and organisers of information dissemination (Law 126-FZ Art. 64(1); Law 149-FZ Art. 10.1(3))"
intelligence_access_without_court: "yes: agencies receive retained data 'in cases established by federal laws' through installed equipment; urgent measures may start on an agency head's decree (Law 144-FZ Art. 8)"
gag_order: "yes: providers must prevent disclosure of the methods of these measures (Law 149-FZ Art. 10.2-1(3))"
notice_to_person: "not-required (no notification duty found in Law 144-FZ Arts. 8-9; a home search record is handed over under CPC Art. 182(15))"
compelled_decryption: "provider (Law 149-FZ Art. 10.1(4.1))"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2025 scores state surveillance 1 of 6 and provider data collection 0 of 6"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Russia_2014?lang=en", "https://www.consultant.ru/document/cons_doc_LAW_34481/", "https://www.consultant.ru/document/cons_doc_LAW_61798/", "https://www.consultant.ru/document/cons_doc_LAW_43224/", "https://www.consultant.ru/document/cons_doc_LAW_7519/", "https://freedomhouse.org/country/russia/freedom-net/2025", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, ru, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Russia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ru_russia.md).

## Plain summary

On paper a Russian court must approve a search of a home and any reading of private communications. In practice the law gives security agencies a second, much wider route to data held by companies. A hosting provider in Russia must register with the regulator, fit its systems to agency requirements so that agencies can carry out their measures, and keep those measures secret. Services that handle user messages must also store metadata for three years inside Russia and give the security service the means to decode messages. At home, a court order is the rule, but an investigator may search first in urgent cases and tell the judge within three days. The biggest caveat: a hosted copy in Russia should be assumed reachable by the security agencies without the customer or MineDefender ever seeing an order.

## Constitutional protection of the home and of communications

Read in the English text on Constitute (the 2014 consolidation; the 2020 amendments are not in that text, see open points).

- Art. 23(1) protects private life; Art. 23(2) protects "privacy of correspondence, of telephone conversations and of postal, telegraph and other communications", which "may be limited only on the basis of a court order".
- Art. 24(1) forbids collecting or using information about private life without consent.
- Art. 25: "The home shall be inviolable." Entry against the residents' will is allowed only "in those cases provided for by federal laws or on the basis of a court order". The home therefore has a weaker guarantee than communications: a federal law can allow entry without a court.

## Search and seizure in the home

Criminal Procedure Code (CPC, Law 174-FZ), read in Russian on ConsultantPlus.

- A search needs "sufficient data to believe" that relevant items are in a place (Art. 182(1)). An ordinary search rests on the investigator's decree (Art. 182(2)); a search in a home needs a court decision under Art. 165 (Art. 182(3)). The judge decides within 24 hours of the request (Art. 165(2)).
- Urgency: in "exceptional cases" that cannot wait, a home search or seizure may go ahead on the investigator's decree alone; the investigator notifies the judge and the prosecutor within 3 days and the judge then checks legality (Art. 165(5)).
- The occupant or an adult family member takes part, a lawyer may attend, and a copy of the record is handed over (Art. 182(11), (15)).
- Electronic media: Art. 164.1 limits seizure of media in certain business-crime cases, requires a specialist, and lets the investigator copy data during any investigative act (Art. 164.1(2)-(3)).

## Access to data held by a service provider

- Seizure from a company: a seizure of specified items follows the search rules (Art. 183(2)), so it rests on the investigator's decree. A court decision is needed only for items holding state or other secrets protected by federal law and for bank information (Art. 183(3)). Whether a hosted copy of a customer's connection metadata counts as a protected secret is not settled by the text read.
- Connection records: getting "information on connections between subscribers and/or subscriber devices" from an organisation providing communications services needs a court decision, for up to six months, including ongoing weekly delivery (Art. 186.1(1), (3), (4)).
- Hosting providers: Law 149-FZ Art. 10.2-1 obliges a hosting provider to notify the regulator (part 1), to meet requirements set with the agencies for its computing capacity so that agencies can carry out their measures "in cases established by federal laws" (part 3), and to identify customers before serving them (part 5). Only providers in the state register may operate (part 11). Tier 0 in Russia is squarely a hosting-type service and may also be an "organiser of information dissemination" (Art. 10.1(1)) if it processes user messages.
- Subscriber data: operators must give agencies information about users and services (Law 126-FZ Art. 64(1.1)).

## Interception and real-time collection

- Criminal cases: recording of conversations needs a court decision, for medium-gravity and more serious crimes, up to 6 months (CPC Art. 186(1), (5)).
- Operational-search measures that limit communications secrecy or the home need a court decision (Law 144-FZ Art. 8). In urgent cases, or where there is a threat to state, military, economic, information or ecological security, they may start on a reasoned decree of an agency head, with notice to the court within 24 hours and a court decision within 48 hours (Art. 8). A judge's authorisation lasts up to six months (Art. 9).
- Capability duty: operators must meet network requirements for these measures (Law 126-FZ Art. 64(2)); the same applies to organisers of information dissemination (Law 149-FZ Art. 10.1(4)) and hosting providers (Art. 10.2-1(3)).

## Data retention duties

Communications operators must store in Russia the facts of messages for three years and the content for up to six months (Law 126-FZ Art. 64(1)). Organisers of information dissemination have the same duty and must also keep information about users (Law 149-FZ Art. 10.1(3)). No retention period for hosting providers as such appears in Art. 10.2-1 itself; secondary rules may add one (unverified).

## Intelligence and national security access

Retained data and user information must be provided to bodies conducting operational-search activity or ensuring security "in cases established by federal laws" (Law 126-FZ Art. 64(1.1); Law 149-FZ Art. 10.1(3.1)). The access equipment is operated by the agencies themselves, so the provider normally sees no order. The oversight written into the law is the court authorisation in Law 144-FZ Arts. 8-9; no independent oversight body was identified.

## Secrecy, notice and transparency

Hosting providers and organisers must "take measures to prevent disclosure of the organisational and tactical methods" of the measures (Law 149-FZ Arts. 10.1(4), 10.2-1(3)). No duty to notify the person afterwards was found in the provisions read. Nothing read permits transparency reporting on such access.

## Compelled decryption and assistance

An organiser of information dissemination that uses or offers additional encoding of messages must give the federal security body "the information necessary for decoding" them (Law 149-FZ Art. 10.1(4.1)). No equivalent duty on an individual was found in the provisions read. Licensing of encryption activity exists in Russian law but was not read today (unverified).

## Cross-border requests

Russia is not a party to the Budapest Convention (secondary: Wikipedia list of parties) and has no CLOUD Act agreement with the United States. Retained data must be stored on Russian territory (Law 126-FZ Art. 64(1); Law 149-FZ Art. 10.1(3)). The personal data localisation rule in Law 152-FZ is covered in the privacy law note.

## What MineDefender must build

- Decide first whether to deploy at all: registration as a hosting provider and agency access to our computing capacity are conditions of operating (Law 149-FZ Art. 10.2-1(1), (3), (11)), and they conflict with the promise that the customer controls the hosted copy.
- If Tier 0 processes user messages, the three-year metadata retention in Russia (Art. 10.1(3)) would conflict with "we keep nothing unless you ask"; flag as a deployment blocker.
- Customer identification before service (Art. 10.2-1(5)) must be supported.
- An intake check for criminal-procedure requests: investigator's decree for seizure (CPC Art. 183), court decision for connection records (Art. 186.1); record each in a per-request audit log.
- A delayed-notice queue with no automatic release, because disclosure of agency measures is forbidden (Art. 10.2-1(3)); transparency counters limited to what may lawfully be published.
- No key escrow design: if we hold decoding information we can be made to hand it over (Art. 10.1(4.1)). Minimising the hosted copy and steering customers to Tier 1 reduces what exists to be taken.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Russia.** If your data is stored on our servers in Russia, Russian law requires hosting providers to register with the state and to fit their systems so that security agencies can carry out their measures. Investigators can seize records from us on their own decree, and a court order is generally required only for certain protected categories and for communications. We may be forbidden to tell you that access has taken place. You should assume that the authorities can reach a copy stored with us in Russia.

**Your data in your home in Russia.** If you keep your data only on your own device at home, the authorities generally need a court order to search your home. In urgent cases an investigator may search first and inform the judge within three days. You are generally entitled to be present and to receive a copy of the search record.

## Open points and uncertainty

- The constitutional text read is the 2014 consolidation; the 2020 amendments were not read today (unverified whether Arts. 23-25 were touched; they are in the chapter that cannot be amended by the ordinary route).
- Government decrees and orders setting the detailed access requirements for hosting providers, any retention period for them, and the FSB Law (40-FZ) were not read.
- A future amendment to Law 126-FZ Art. 64(2) takes effect on 1 March 2027 (Law 210-FZ of 26 June 2026, noted on ConsultantPlus); its content was not read.
- European Court of Human Rights judgments on Russian interception and decryption duties were not re-read today (unverified); Russia is no longer a party to the European Convention.
- Budapest Convention status comes from a secondary list; the Council of Europe treaty office page refused automated access.
- Freedom House's 2025 page gave scores without the narrative; no detailed practice report was read.
