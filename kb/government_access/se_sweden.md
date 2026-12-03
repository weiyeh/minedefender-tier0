---
type: GovernmentAccessLaw
title: "Sweden: government access to data"
description: "The Instrument of Government protects against house searches and examination of confidential communications but allows limits by ordinary law; a police investigation leader or prosecutor (no judge needed) can order a house search, seizure or preservation of the hosted copy, while secret interception needs a court."
jurisdiction: "Sweden"
code: se
region: Europe
constitutional_home_protection: "limited (Instrument of Government ch. 2 art. 6; may be limited by law under ch. 2 arts. 20-21; no judge requirement)"
constitutional_communications_secrecy: "limited (Instrument of Government ch. 2 art. 6; may be limited by law under ch. 2 arts. 20-21)"
home_search_authority: "mixed: investigation leader, prosecutor or court (Code of Judicial Procedure, rattegangsbalken, RB, ch. 28 s. 4)"
home_search_warrantless_exceptions: "danger in delay: a police officer may search without any order (RB ch. 28 s. 5); the suspect's consent may not be relied on unless the suspect asked for the search (ch. 28 s. 1)"
provider_content_authority: "mixed: seizure, house search or remote search ordered by investigation leader, prosecutor or court (RB ch. 27 s. 1, ch. 28 ss. 4, 10 d); court for secret interception (RB ch. 27 ss. 18, 21)"
provider_metadata_authority: "mixed: court on the prosecutor's application for secret surveillance of electronic communications (RB ch. 27 ss. 19, 21); a prosecutor alone in intelligence work (Act 2012:278 s. 3)"
provider_subscriber_data_authority: "police: on request of police, Security Service, Customs or prosecutor, no court (Electronic Communications Act 2022:482 ch. 9 s. 33 first para. point 2)"
hosted_service_in_scope: "likely: the telecom-specific duties do not cover a hosting service, but anyone holding stored electronic data can be ordered to preserve it (RB ch. 27 s. 16) and is open to seizure and search"
interception_authority: "judge: court on the prosecutor's application; prosecutor interim in urgent cases (RB ch. 27 ss. 21, 21 a)"
interception_capability_duty: "yes: providers of public electronic communications networks and of fixed telephony or mobile communications services (Act 2022:482 ch. 9 s. 29)"
data_retention_mandate: "yes: 6 months telephony and mobile messaging, 2 months location, 10 months internet access; operators subject to notification (Act 2022:482 ch. 9 ss. 19, 22)"
intelligence_access_without_court: "yes: a prosecutor decides metadata collection in police, Security Service and Customs intelligence work (Act 2012:278 s. 3); signals intelligence needs a permit from a special court (Act 2008:717 s. 4 a)"
gag_order: "yes: a preservation order may forbid disclosure (RB ch. 27 s. 16 a); operators have a statutory duty of silence about interception and data requests (Act 2022:482 ch. 9 s. 32)"
notice_to_person: "required-after (RB ch. 27 s. 31: at the latest one month after the investigation closes, with secrecy exceptions in s. 33)"
compelled_decryption: "individual (biometric unlocking only: RB ch. 27 s. 17 f); no password or key duty found"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported (not researched in depth; see open points)"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Sweden_2012?lang=en", "https://www.riksdagen.se/sv/dokument-och-lagar/dokument/svensk-forfattningssamling/rattegangsbalk-1942740_sfs-1942-740/", "https://www.riksdagen.se/sv/dokument-och-lagar/dokument/svensk-forfattningssamling/lag-2022482-om-elektronisk-kommunikation_sfs-2022-482/", "https://www.riksdagen.se/sv/dokument-och-lagar/dokument/svensk-forfattningssamling/lag-2012278-om-inhamtning-av-uppgifter-om_sfs-2012-278/", "https://www.riksdagen.se/sv/dokument-och-lagar/dokument/svensk-forfattningssamling/lag-2008717-om-signalspaning-i_sfs-2008-717/", "https://data.riksdagen.se/dokument/sfs-2020-62.text", "https://data.riksdagen.se/dokument/sfs-2026-1094.text"]
saved_text: [docs/government_access/se/se_rattegangsbalken-1942-740_sv.html, docs/government_access/se/se_lag-elektronisk-kommunikation-2022-482_sv.html]
tags: [government-access, se, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Sweden: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/se_sweden.md).

This is a working summary for engineering planning, not legal advice. The Swedish statutes were read in Swedish in the Riksdag's consolidated texts (Code of Judicial Procedure as amended up to SFS 2026:1657; Electronic Communications Act up to SFS 2026:1681), by targeted section, not in full.

## Plain summary

In Sweden the hosted copy can be taken by seizure, a search of our premises or a "remote search", and these can be ordered by the police officer leading an investigation or by a prosecutor, without a judge. We can also be ordered to preserve data for up to 90 days and be forbidden to tell anyone. Your home is protected by the constitution, but a house search likewise needs only the decision of the investigation leader or a prosecutor, and a police officer may search without any decision if delay is dangerous. Secret interception and secret collection of traffic data are stricter: they need a court. The duties to store traffic data and to be ready for interception apply to telecom operators, not to a hosting service like ours.

## Constitutional protection of the home and of communications

Instrument of Government (Regeringsformen), English text on Constitute, read today:

- Ch. 2 art. 6: everyone is protected against "body searches, house searches and other such invasions of privacy, against examination of mail or other confidential correspondence, and against eavesdropping and the recording of telephone conversations or other confidential communications", and against significant invasions of privacy involving surveillance or systematic monitoring without consent.
- Ch. 2 art. 20: the art. 6 protections "may be limited in law" to the extent provided in arts. 21 to 24 (purpose and proportionality limits).

The constitution does not require a judge's order for a search. The EU Charter and CJEU case law apply as well: see the [EU layer](eu_european-union.md).

## Search and seizure in the home

Code of Judicial Procedure (rattegangsbalken 1942:740, RB), primary text:

- Ch. 28 s. 1: if there is reason to assume that an offence punishable by imprisonment has been committed, a house search may be made to look for items that can be seized or to establish circumstances of importance. At the home of someone other than the suspect it needs the offence to have been committed there, the suspect to have been arrested there, or "exceptional reason" (synnerlig anledning). The suspect's consent cannot be relied on unless the suspect personally asked for the search.
- Ch. 28 s. 3 a: proportionality.
- Ch. 28 s. 4: the decision is made by "the investigation leader, the prosecutor or the court". If the search is likely to be extensive or cause exceptional inconvenience it "should" not be done without a court order unless delay is dangerous.
- Ch. 28 s. 5: a police officer may search without a decision under s. 4 "if there is danger in delay".
- Ch. 28 s. 6: no search between 21:00 and 06:00 without special reason.
- Ch. 27 s. 1: an item may be seized if it can reasonably be assumed to matter to the investigation; s. 6: a person hit by a seizure made without a court order may ask the court to review it, and the court holds a hearing within four days as a rule.
- Stored data: ch. 28 ss. 10 a to 10 d allow a "remote search" (genomsokning pa distans) for documents stored in an information system outside the device used, decided by the investigation leader, prosecutor or court, or by a police officer if delay is dangerous and the search is not extensive. Ch. 27 s. 17 a allows copying of documents found.

## Access to data held by a service provider

- Any holder of data: RB ch. 27 s. 16: "anyone who holds a certain stored item of data in electronic form" that may matter to an investigation can be ordered to preserve it for up to 90 days, extendable once by up to 90 days. S. 16 a: the investigation leader or a prosecutor decides; the order may state that the holder must not reveal it; the holder may ask the court to review it. This applies to a hosting service.
- Handing over: we found no general production order in RB ch. 27 or 28 for a non-telecom provider. Stored data are obtained by seizure, house search at the provider (third-party test in ch. 28 s. 1) or remote search, decided as above.
- Telecom operators, subscriber data: Electronic Communications Act (2022:482) ch. 9 s. 33 first para. point 2: a provider of an electronic communications network or service "that is not a number-independent interpersonal communications service" must on request give subscription data concerning criminal activity or suspected crime to the Economic Crime Authority, the Police, the Security Service, Customs, the Prosecution Authority or another crime-fighting authority. No court is involved.
- Telecom operators, traffic and location data: "secret surveillance of electronic communications" (RB ch. 27 s. 19), decided by the court on the prosecutor's application (s. 21), for offences with a minimum of six months' imprisonment and listed others (s. 19 a).
- Scope: ch. 9 ss. 19, 29, 31 and 33 of the 2022 Act address providers of electronic communications networks and services (and for retention, those subject to notification under ch. 2 s. 1). A service that stores a customer's connection metadata is not such a provider on the text read, so Tier 0 is reached through the general rules.

## Interception and real-time collection

- RB ch. 27 s. 18: secret interception of electronic communications (content); s. 21: decided by the court on the prosecutor's application, for at most one month at a time; s. 21 a: the prosecutor may give interim permission if delay would seriously harm the investigation and must report it to the court at once.
- RB ch. 27 s. 26: public representatives (offentliga ombud) protect individuals' privacy interests in these court matters.
- Act (2020:62) on secret data interception: reading data in an information system covertly by technical means; s. 14: decided by the court on the prosecutor's application; s. 24: operators subject to notification must assist on request.
- Capability: Act 2022:482 ch. 9 s. 29: a public communications network, fixed telephony and mobile communications services must be run so that interception and surveillance decisions "can be executed" and so that execution is not revealed.

## Data retention duties

Act 2022:482 ch. 9 s. 19: operators subject to notification must store data needed to trace and identify the source, destination, date, time, duration, type, equipment and mobile location of communications, for telephony, mobile messaging and internet access. S. 22: six months for telephony and mobile messaging, two months for location data, ten months for internet access. When the period ends the operator must erase the data at once. The duty does not reach a hosting service. A government draft to extend retention and interception-readiness to number-independent messaging services was reported as delayed in 2026 (Realtid, search result; not enacted in the text read). On the CJEU case law (including Tele2 Sverige) see the [EU layer](eu_european-union.md).

## Intelligence and national security access

- Act (2012:278): the Police, the Security Service and Customs may in intelligence work secretly collect data about messages, equipment in an area and location (s. 1), to prevent or detect listed serious crime (s. 2). S. 3: a prosecutor decides, not a court. S. 5: the Security and Integrity Protection Board at the Authority for Security and Integrity Protection is notified within a month after the matter ends.
- Act (2008:717) on signals intelligence: the signals intelligence authority may collect signals in electronic form (s. 1), not between a sender and receiver who are both in Sweden (s. 2 a), with a permit from the Defence Intelligence Court (s. 4 a; renamed the Intelligence Court from 1 January 2027). Act 2022:482 ch. 9 s. 30: operators owning cables that cross the border must transfer the signals to collaboration points.

## Secrecy, notice and transparency

- Gag: RB ch. 27 s. 16 a (preservation order); Act 2022:482 ch. 9 s. 32: the operator's duty of silence covers matters concerning interception, surveillance, signals intelligence, collection under Act 2012:278, subscriber-data requests and preservation orders.
- Notice: RB ch. 27 s. 31: a person who is or was a suspect must be told of secret interception or surveillance "as soon as it can be done without harm to the investigation", at the latest one month after the preliminary investigation closed; s. 33 defers or removes this where secrecy applies. Ch. 27 s. 11 and ch. 28 s. 10 g: notice of a seizure or remote search made in the person's absence.
- We found no rule on provider transparency reports.

## Compelled decryption and assistance

RB ch. 27 s. 17 f: a person who can open an information system by biometric authentication must cooperate when told by a police officer; if the person refuses, the officer may carry out the authentication. We found no duty to disclose a password or key and no licensing of encryption.

## Cross-border requests

- Budapest Convention: party. Sweden deposited its ratification on 28 April 2021 (Council of Europe news item, seen as a search result only; the site blocks direct reading). Second Additional Protocol: signed 12 May 2022 according to a WIPO listing in the same search; ratification not confirmed.
- e-Evidence: Sweden adopted Act (2026:1094) supplementing Regulation (EU) 2023/1543 (ch. 2 s. 1: a prosecutor issues European Production Orders; orders for traffic or content data must be approved by a court) and Act (2026:966) on designated establishments and legal representatives. See the [EU layer](eu_european-union.md).
- No US CLOUD Act executive agreement with Sweden was found.

## What MineDefender must build

- An intake check that records who decided: investigation leader, prosecutor or court, since all three can validly order search, seizure and remote search (RB ch. 28 ss. 4, 10 d).
- A preservation hold for up to 90 plus 90 days that freezes named data without deleting anything, with a "do not disclose" flag (RB ch. 27 ss. 16, 16 a); this fits the owner rule that we never delete on a timer.
- A process to ask the court to review a preservation order or seizure (RB ch. 27 ss. 6, 16 a).
- A per-request audit record and a delayed-notice queue: tell the customer only when no non-disclosure condition applies.
- Physical and logical readiness for a search of the server location or a remote search by authentication (RB ch. 28 s. 10 b), with an export limited to the named account.
- Confirmation that the instance is not an electronic communications service subject to notification, so that the retention duty (Act 2022:482 ch. 9 ss. 19, 22) and the interception-readiness duty (s. 29) do not apply. If they applied, the erase-at-expiry rule in s. 22 would conflict with the owner rule on deletion and the retention duty with "we keep nothing unless you ask".
- A watch on the proposal to extend retention to other services (reported 2026, not enacted).
- An intake for European Production and Preservation Orders (Act 2026:1094; Act 2026:966).
- Transparency counters; no prohibition found for non-telecom providers (unverified).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Sweden.** If you use the hosted copy, your connection records are stored by us in Sweden. In a criminal investigation the police officer or prosecutor leading it can order a search of our systems or seize the records, and can order us to preserve them for up to 90 days at a time; a court order is generally not required for this. Such an order may forbid us to tell you. We check each demand, hand over only what it covers, and keep a record. We may ask a court to review a preservation order or seizure.

**Your data in your home in Sweden.** If you use LocalDefender, we hold nothing and cannot hand anything over. The Swedish constitution protects you against house searches, but the law allows a search of a home when an offence punishable by imprisonment is suspected, on the decision of the investigation leader, a prosecutor or a court. A police officer may search without such a decision if delay would be dangerous. You can be required to unlock a device with your fingerprint or face.

## Open points and uncertainty

- Unverified: whether a general production order against non-telecom providers exists elsewhere in Swedish law; none was found in RB ch. 27 and 28.
- Unverified: the exact rule on who decides a seizure outside a search (RB ch. 27 s. 4 was read only in its opening words).
- Unverified: Second Additional Protocol ratification; the Council of Europe treaty table could not be opened.
- Unverified: practice. The ECtHR Grand Chamber judgment Centrum for rattvisa v. Sweden (2021) on bulk signals intelligence is known to us from memory only and was not checked today; no Freedom on the Net or similar report was read.
- Not read: the Act on preventive coercive measures, the Police Act, the oversight statute for signals intelligence, the full offence lists.
- Section 33 of ch. 9 of Act 2022:482 changes wording on 20 November 2026 (consumer-credit references only, per the diff of the two versions read).
- The status of the hosted copy under the 2022 Act is our reading of the text, not a regulator's ruling.
