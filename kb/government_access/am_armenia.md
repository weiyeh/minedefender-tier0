---
type: GovernmentAccessLaw
title: "Armenia: government access to data"
description: "Only a court can authorise a home search, a digital search or seizure of digital data, but an investigator with a prosecutor's confirmation can demand subscriber details and internet connection records."
jurisdiction: "Armenia"
code: am
region: Europe
constitutional_home_protection: "yes (Art. 32)"
constitutional_communications_secrecy: "yes (Art. 33)"
home_search_authority: "judge: Criminal Procedure Code of 2021, Arts. 26(6), 209(4)(1)"
home_search_warrantless_exceptions: "none found for search or seizure at home ('solely by a court decision', Art. 26(6)); other procedural actions at home with the person's consent; incident-scene examination"
provider_content_authority: "judge: CPC Art. 209(4)(3) and (6) (digital search; seizure of digital data in electronic devices or media)"
provider_metadata_authority: "prosecutor: CPC Art. 232(3) (investigator's request confirmed by the supervising prosecutor: location data, internet connection place, time, duration, IP address)"
provider_subscriber_data_authority: "prosecutor: CPC Art. 232(3)(1) and (3)"
hosted_service_in_scope: "yes: a request for information binds 'legal persons, or any organization possessing information' (CPC Art. 232(1)-(2)); court-ordered digital seizure applies to any holder"
interception_authority: "judge: CPC Arts. 242(2), 249, 291(1)(2)"
interception_capability_duty: "yes: telecommunications organisations must provide technical systems and conditions on request (CPC Art. 249(4))"
data_retention_mandate: "unknown (Law on Electronic Communications not read)"
intelligence_access_without_court: "unknown: Constitution Art. 33(3) allows an exception to the court requirement for state security tied to the special status of those communicating; the operational-intelligence law was not read"
gag_order: "unknown: not established"
notice_to_person: "unknown"
compelled_decryption: "no (not found in the provisions read)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2025 scores state surveillance 2 of 6 and provider data collection 5 of 6"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Armenia_2020?lang=en", "https://web.archive.org/web/2025id_/https://rm.coe.int/criminal-procedure-code-of-armenia-of-2021-in-english/1680af313b", "https://freedomhouse.org/country/armenia/freedom-net/2025", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, am, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Armenia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/am_armenia.md).

## Plain summary

In Armenia only a court can authorise a search or seizure in a home, a search of digital devices, or the seizure of digital data. Secret monitoring of telephone and internet communications also needs a court decision. A lower bar applies to basic records: an investigator, with the supervising prosecutor's confirmation, can require an organisation to give subscriber details, location data and internet connection records such as IP addresses and connection times. Ordinary written requests for information from an investigator are binding on companies, with exceptions for legally protected secrets. The biggest caveat is that connection metadata, which is what the hosted copy contains, sits close to the category a prosecutor can reach without a court.

## Constitutional protection of the home and of communications

Read in the English text on Constitute (Constitution as amended in 2015, 2020 consolidation).

- Art. 32: "A home may be searched only by court decision in the cases and the manner stipulated by law."
- Art. 33: freedom and confidentiality of communication; it "may be restricted only by court decision, except when it is necessary for protecting state security and is conditioned by the special status, stipulated by law, of those communicating".
- Art. 34: protection of personal data.

## Search and seizure in the home

Criminal Procedure Code adopted 30 June 2021, in force 1 July 2022, read in the Council of Europe's non-official English translation of February 2022 (retrieved from the Internet Archive copy of the Council of Europe file). Later amendments were not checked.

- Procedural actions at a person's home "may be performed only by a court decision or upon the consent of that person. In any event, the search, seizure and examination not considered as an incident scene examination at home, may be conducted solely by a court decision" (Art. 26(6)).
- The court alone may authorise: search and seizure in the house; digital search; seizure of mail and correspondence; seizure of documents containing medical, notary, banking or related secrecy; and "seizure of the digital data contained in the electronic devices or media" (Art. 209(4)). The court examines the motion under Arts. 291-293.
- The owner or a representative may be present and is given a copy of the search decision on request (Art. 234(2)-(3)).
- Digital search means looking for digital data in electronic devices or media; relevant data are taken by copying to another medium while ensuring integrity (Art. 236(1)-(2)).

## Access to data held by a service provider

- Request for information: a written application by the investigator to state bodies, "legal persons, or any organization possessing information". It is binding, except where the information is a secret protected by law, concerns a journalist's source, or where documents or objects (as opposed to information) are requested (Art. 232(1)-(2)).
- With the supervising prosecutor's confirmation the investigator may request: telephone numbers and subscribers' personal details; data needed to locate communicating persons; and "the place, time and duration of connecting and disconnecting to the Internet, the personal data of user and subscriber", the IP address and related identifiers (Art. 232(3)). No court is involved.
- Digital data held in devices or media: seizure solely on a court decision (Art. 209(4)(6)); seizure is the taking of digital data located in a known place or held by a specific person (Art. 239(1)).
- Information containing medical, notary, banking and related secrecy may be collected only by a court decision (Art. 26(5)).
- For Tier 0: account and connection-log information could be sought by a prosecutor-confirmed request; copying the customer's stored dataset is a seizure of digital data and needs a court.

## Interception and real-time collection

Undercover investigative actions are performed on the investigator's instruction "based on a Court decision", only for grave and particularly grave crimes and bribery (Art. 242(2)-(3)). Monitoring of digital, including telephone, communications covers content and, for telephony, call records; for internet communication, content and calls (Art. 249(1)-(2)). Telecommunications organisations must, on request, "provide technical systems and to create other conditions necessary" (Art. 249(4)).

## Data retention duties

Not established: the Law on Electronic Communications was not read.

## Intelligence and national security access

Not established beyond the constitutional exception in Art. 33(3). The Law on Operational-Intelligence Activity was not read.

## Secrecy, notice and transparency

Not established in the provisions read.

## Compelled decryption and assistance

No key or password disclosure duty was found in the provisions read.

## Cross-border requests

Armenia is a party to the Budapest Convention (secondary: Wikipedia list of parties). A web search summary of a Council of Europe document lists Armenia among signatories of the Second Additional Protocol as of July 2026 (unverified at source). No CLOUD Act agreement was found.

## What MineDefender must build

- Intake with two tracks: (a) investigator's information request, checking for the supervising prosecutor's confirmation when subscriber, location or internet connection data are asked for (Art. 232(3)); (b) court decision for any copy of a customer's stored data (Arts. 26(6), 209(4)(6)).
- Refusal path where a bare request asks for documents or data that require a court (Art. 232(2)(3)).
- Keep hosting-level logs to the minimum needed, because connection place, time, duration and IP address are reachable without a court (Art. 232(3)(3)).
- Per-request audit record, transparency counters, customer notification by default and a delayed-notice queue pending confirmation of secrecy rules.
- Hold no customer keys.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Armenia.** If your data is stored on our servers in Armenia, the authorities generally need a court decision to seize or copy it. An investigator, with a prosecutor's confirmation and without a court, can require us to provide account details and internet connection records such as IP addresses and connection times. We will tell you about a request unless the law forbids it.

**Your data in your home in Armenia.** If you keep your data only on your own device at home, a search or seizure in your home, and any search of your digital devices, can generally be carried out only on a court decision. You are entitled to be present and to receive a copy of the search decision on request.

## Open points and uncertainty

- The code was read in a February 2022 translation; amendments since then are unverified.
- Laws on electronic communications (retention), operational-intelligence activity and the National Security Service: not read.
- Notice to the person after covert measures, provider secrecy and transparency rules: unknown.
- Second Additional Protocol status: secondary summary only.
- Freedom House's 2025 page gave scores without narrative.
