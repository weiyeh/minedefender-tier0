---
type: GovernmentAccessLaw
title: "Egypt: government access to data"
description: "The Constitution requires a reasoned judicial order to search a home or monitor communications, but the Cybercrime Law makes every service provider keep user and traffic data for 180 days, hand it over on an investigator's order and give national security agencies technical access."
jurisdiction: "Egypt"
code: eg
region: MENA
constitutional_home_protection: "yes (Constitution 2014, as amended 2019, Art. 58)"
constitutional_communications_secrecy: "yes (Constitution Art. 57)"
home_search_authority: "mixed: Constitution Art. 58 (reasoned judicial warrant); Criminal Procedures Code, Law 174/2025, Arts. 47, 76 (reasoned order of the Public Prosecution), 79 (Summary Judge for third parties); the 1950 Code still applied on the reported facts and was not read"
home_search_warrantless_exceptions: "danger or a call for help (Constitution Art. 58); distress or danger from fire, flooding or similar (Law 174/2025 Art. 48)"
provider_content_authority: "mixed: Cybercrime Law 175/2018 Art. 6 (investigating authority, i.e. normally the Public Prosecution, reasoned order); Art. 2(First)(2) (reasoned order of a competent judicial body)"
provider_metadata_authority: "prosecutor: Cybercrime Law 175/2018 Art. 6(3) (connection traffic), appeal to the criminal court"
provider_subscriber_data_authority: "prosecutor: Cybercrime Law 175/2018 Art. 6(3) (data of the users of the service)"
hosted_service_in_scope: "yes: 'service provider' is any person providing users with information and communication technology services, 'including whoever processes or stores information' (Cybercrime Law Art. 1)"
interception_authority: "judge: Constitution Art. 57; Law 174/2025 Art. 80 (Public Prosecution after authorisation of the Summary Judge, 30 days renewable); senior prosecutors alone for state-security felonies (Art. 117)"
interception_capability_duty: "yes: all service providers must provide national security agencies 'all technical capabilities' on request (Cybercrime Law Art. 2(Third))"
data_retention_mandate: "yes: 180 days, all service providers (Cybercrime Law 175/2018 Art. 2(First)(1))"
intelligence_access_without_court: "yes: national security agencies may require technical capabilities from providers on request (Cybercrime Law Art. 2(Third)); no order is mentioned"
gag_order: "unknown: providers must keep stored data confidential (Art. 2(First)(2)-(3)); no express rule on telling the customer about an order was found"
notice_to_person: "required-after (Law 174/2025 Art. 86, seized letters and telegrams only, unless the investigation requires otherwise)"
compelled_decryption: "unknown (Telecommunications Law 10/2003 Art. 64 reported to require approval for encryption equipment; not read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom House, Freedom on the Net 2024, says surveillance operations lack transparency and state agencies can request stored data without a judicial order, an apparent violation of Art. 57"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Egypt_2019?lang=en", "https://eg.andersen.com/wp-content/uploads/2026/02/Law-No.-174-of-2025.pdf", "https://cyrilla.org/api/files/172987460404501zagvd0cjoy.pdf", "https://freedomhouse.org/country/egypt/freedom-net/2024", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: [docs/government_access/eg/eg_cybercrime-law-175-2018_en.pdf, docs/government_access/eg/eg_criminal-procedures-code-law-174-2025_en.pdf]
tags: [government-access, eg, mena]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Egypt: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/eg_egypt.md).

## Plain summary

Egypt's Constitution says a home may be searched, and communications monitored, only on a reasoned judicial order. The statutes are less protective for data held by a company. Any service provider, expressly including one that only stores information, must keep user, traffic and device data for 180 days, must hand data over when the investigating authority orders it, and must give national security agencies the technical means they ask for. A hosted copy in Egypt would therefore be subject to compulsory retention, which conflicts with our promise to keep nothing you have not asked us to keep. Independent reports say surveillance in practice goes beyond the written safeguards.

## Constitutional protection of the home and of communications

Constitution of 2014 as amended in 2019 (English on Constitute, read).

- Art. 57: private life is inviolable. Correspondence, calls and other communications "may only be confiscated, examined or monitored by causal judicial order, for a limited period of time, and in cases specified by the law".
- Art. 58: "Homes are inviolable. Except in cases of danger, or if a call for help is made, they may not be entered, searched, monitored or wiretapped except by causal judicial warrant specifying the place, time and purpose thereof." Those inside must be notified and shown the warrant.
- In Egypt the Public Prosecution is part of the judiciary, so "judicial order" is read to include a prosecutor's order. This weakens the guarantee.

## Search and seizure in the home

A new Criminal Procedures Code, Law No. 174 of 2025, repeals the 1950 Code (promulgation Art. 4). It was to enter into force on 1 October 2026 (promulgation Art. 6); a one-year postponement to 1 October 2027 was approved by Parliament according to press reports found by search, which could not be opened or confirmed in the Official Gazette. Treat the 1950 Code (Law 150/1950) as probably still applying; it was not read today. The new Code (English translation by a law firm, read):

- Art. 47 repeats the constitutional rule: no entry, search or monitoring of dwellings "except pursuant to a reasoned judicial order specifying the place, time, and purpose".
- Art. 48: officers may enter in cases of distress or danger from fire, flooding or similar.
- Art. 76: search of a dwelling is an investigative act done "only pursuant to a reasoned order issued by a member of the Public Prosecution" on an accusation against a resident of a felony or misdemeanour.
- Art. 79: searching a person or dwelling other than the accused's needs strong indications and prior authorisation of the Summary Judge.
- No article specific to searching computers in the home was found; the Cybercrime Law fills the gap (below).

## Access to data held by a service provider

Law No. 175 of 2018 on Anti-Cyber and Information Technology Crimes (unofficial English translation hosted by CYRILLA, read).

- Definition: a service provider is "any physical or legal person providing Users with information and communication technology services, including whoever processes or stores information by itself or on behalf thereof". A hosting service is inside it.
- Art. 2(First)(2): stored data may not be disclosed "without a substantiated order of a competent judicial body".
- Art. 6: the investigating authority may issue a reasoned order to a law enforcement officer, for up to 30 days renewable once, to (1) seize, collect or track data and information systems wherever they are; (2) search and access computer programs, databases and devices; (3) order the service provider "to submit the data or information related to an information system or a technical device under the control of or stored by the Service Provider, as well as the data of the users of its service and the connection traffic". The order may be appealed to the criminal court.
- Art. 32: a provider that refuses faces at least six months' imprisonment and a fine.
- General power, new Code Art. 85: a prosecutor may order any person holding an item to produce it.
- The law does not distinguish content, traffic and subscriber data for authorisation purposes.

## Interception and real-time collection

New Code Art. 80: the Public Prosecution, "after obtaining authorization from the Summary Judge", may order seizure of correspondence and monitoring of wired and wireless communications, private social media content, e-mail and messages on any device, and recording in private places, for felonies and misdemeanours punishable by more than three months, for 30 days, renewable. Art. 117: for state-security felonies, prosecutors of the rank of Chief Prosecutor or higher issue such orders themselves. Cybercrime Law Art. 2(Third): providers must, on the request of national security agencies, "provide all technical capabilities that permit such agencies to exercise its competences"; breach is punished by imprisonment (Art. 33).

## Data retention duties

Cybercrime Law Art. 2(First)(1): service providers must "preserve and store the Information System Registry" for 180 days, covering (A) data identifying the user, (B) data on the content of the information system where under the provider's control, (C) traffic data, (D) data on communication terminals, (E) anything else the regulator's board decides. Fine of EGP 5 to 10 million, doubled on repetition, and possible loss of licence (Art. 33). No court ruling striking this down was found.

## Intelligence and national security access

The Cybercrime Law defines the national security entities as the Presidency of the Republic, the Ministry of Defence, the Ministry of Interior, the General Intelligence Service and the Administrative Control Authority (Art. 1, read). Art. 2(Third) gives them technical access on request. No independent oversight body was found. The Anti-Terrorism Law (94/2015) is reported to add monitoring powers (secondary: Freedom House; not read).

## Secrecy, notice and transparency

No express gag on providers was found, but investigations are confidential under general law and the provider must keep stored data confidential. New Code Art. 86: seized letters and telegrams are delivered or copied to the accused or addressee "at the earliest opportunity, unless the interests of the investigation require otherwise". No notice rule for provider data. Nothing was found on transparency reports.

## Compelled decryption and assistance

The technical-capabilities duty (Art. 2(Third)) is broad enough to cover assistance with access. Telecommunications Regulation Law No. 10 of 2003 Art. 64 is reported to forbid encryption equipment without written consent of the regulator and security agencies (secondary: Freedom House; not read).

## Cross-border requests

Not a party to the Budapest Convention (secondary: Wikipedia). No CLOUD Act agreement (secondary). Cybercrime Law Art. 3 applies the Law to offences committed abroad by non-Egyptians in listed cases; Art. 4 provides for cooperation with foreign counterparts under treaties or reciprocity. The Personal Data Protection Law restricts transfers abroad; see the privacy law note.

## What MineDefender must build

- Retention conflict, flagged: Art. 2(First)(1) would oblige a hosted instance in Egypt to keep identification, traffic and terminal data for 180 days whether or not the customer wants it kept, and would forbid honouring a deletion request inside that period. This conflicts with "we keep nothing unless you ask" and with deletion on request. It is a strong reason not to deploy an instance in Egypt.
- If deployed anyway: a retention store with a 180-day legal floor that is disclosed to the customer, separate from customer-controlled data.
- Intake check: a reasoned written order of the investigating authority naming the Cybercrime Law Art. 6, or a judge's authorisation for monitoring (new Code Art. 80); record signatory and rank (Art. 117).
- A channel for demands from national security agencies for technical capabilities (Art. 2(Third)); refusal is a crime. Decide in advance what capability exists so that nothing bespoke is built.
- Per-request audit record; appeal route to the criminal court noted on each record (Art. 6).
- Customer notification only after local advice in each case; delayed-notice queue as default.
- Licensing: establish whether the regulator requires a licence for hosting (Art. 33 refers to revoking "the license").

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Egypt.** If you choose a hosted copy in Egypt, Egyptian law requires us, like every service provider, to keep data identifying you, your connection traffic data and device data for 180 days, even if you ask us to delete them sooner. The investigating authorities can order us to hand over what we hold, and the national security agencies can require technical access. The Constitution requires a reasoned judicial order for access to communications, but in practice a prosecutor's order is generally treated as enough. We may not be able to tell you.

**Your data in your home in Egypt.** If you keep your data only on the box in your home, we hold nothing and cannot hand anything over. The Constitution says your home may be entered or searched only on a reasoned judicial order that states the place, time and purpose, and you must be shown it, except in cases of danger or a call for help. That order is generally issued by the Public Prosecution.

## Open points and uncertainty

- Which Criminal Procedure Code is in force today: the postponement of Law 174/2025 to 1 October 2027 is taken from press reports returned by a search; the amending law was not seen (unverified). The 1950 Code's Arts. 45, 91, 95 and 206 were not read.
- The Cybercrime Law was read in an unofficial translation; its executive regulations (Prime Minister's Decree 1699/2020) were not read.
- Telecommunications Law 10/2003, Anti-Terrorism Law 94/2015 and the definition of the licence regime for hosting were not read (unverified).
- Budapest and CLOUD Act status rest on secondary sources.
- This note is research, not legal advice.
