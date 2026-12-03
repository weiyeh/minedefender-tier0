---
type: GovernmentAccessLaw
title: "Greece: government access to data"
description: "The Constitution calls the home a sanctuary and requires a member of the judiciary to be present at any home search; stored data can be seized by the investigating authorities, while communications secrecy is lifted by a judicial council for listed crimes and by prosecutors alone for national security."
jurisdiction: "Greece"
code: gr
region: Europe
constitutional_home_protection: "yes (Constitution Art. 9)"
constitutional_communications_secrecy: "yes (Constitution Art. 19; personal data Art. 9A)"
home_search_authority: "mixed: Code of Criminal Procedure (Law 4620/2019) Arts. 253, 256 (the person conducting the investigation, always with a judicial officer present; no separate court warrant found)"
home_search_warrantless_exceptions: "none found to the presence of a judicial officer (Constitution Art. 9(1)); night searches only in listed cases (Art. 256(5)); consent not regulated in the articles read"
provider_content_authority: "mixed: Code of Criminal Procedure Arts. 251, 265 (seizure of digital data by the investigating judge or investigating officers); communications content only under Law 5002/2022 Art. 6(3) (judicial council)"
provider_metadata_authority: "judge: Law 5002/2022 Art. 6(3) (judicial council; prosecutor or investigating judge in extreme urgency, council within 3 days); national security: prosecutors only (Art. 4)"
provider_subscriber_data_authority: "unknown: no provision specific to subscriber data was read"
hosted_service_in_scope: "likely: seizure under Code of Criminal Procedure Art. 265 reaches any computer system or storage medium; Law 3917/2011 binds only providers of public electronic communications services or networks"
interception_authority: "mixed: Law 5002/2022 Art. 6(3) (judicial council for crimes) and Art. 4(2) (two prosecutors for national security)"
interception_capability_duty: "unknown: Law 5002/2022 Art. 8(8) penalises refusal of technical assistance by the entity operating the means of communication; the decree on technical capability was not read"
data_retention_mandate: "yes: 12 months, providers of public electronic communications services or networks, stored in Greece (Law 3917/2011 Arts. 1, 3, 6); no ruling striking it down was found"
intelligence_access_without_court: "yes: for national security the order is made by a prosecutor attached to the service and approved by a second prosecutor, no court (Law 5002/2022 Art. 4(2))"
gag_order: "yes: an employee of the entity who discloses the fact of a lifting faces at least two years' imprisonment (Law 5002/2022 Art. 8(8))"
notice_to_person: "required-after (Law 5002/2022 Art. 4(7): on request, three years after a national security measure ends, if a three-member body agrees; Art. 6(8): for crimes, by ADAE on request with the Supreme Court Prosecutor's agreement)"
compelled_decryption: "unknown (no key-disclosure duty found in the provisions read; not searched exhaustively)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Predator spyware used against journalists, politicians and businesspersons (European Parliament PEGA committee, as cited in the US State Department 2023 human rights report)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Greece_2019?lang=en", "https://www.lawspot.gr/nomothesia/nomos-4620-2019/", "https://www.lawspot.gr/nomothesia/nomos-5002-2022/", "https://www.lawspot.gr/nomothesia/nomos-3917-2011/", "https://fra.europa.eu/en/caselaw-reference/greece-council-state-case-no-4652024", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/greece/"]
saved_text: []
tags: [government-access, gr, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Greece: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/gr_greece.md).

This is research, not legal advice. The EU layer (Charter Arts. 7 and 8, the Court of Justice's data retention case law, the e-Evidence Regulation (EU) 2023/1543) is described in [the European Union note](eu_european-union.md) and applies in Greece.

## Plain summary

In Greece your home is protected by the Constitution: a search may only be made as the law provides and always with a member of the judiciary present. The texts we read do not require a separate court warrant. If your records sit on our servers in Greece, the investigating judge or officers running a criminal investigation can seize stored digital data. The secrecy of communications can be lifted by a panel of judges for a list of crimes, or in great urgency by a prosecutor first. For national security, two prosecutors decide and no court is involved, and you could ask to be told only three years after the measure ends. The biggest caveat is practice: an official European Parliament inquiry reported the use of spyware against journalists and politicians in Greece.

## Constitutional protection of the home and of communications

Constitution of 1975, English text on Constitute (as revised to 2019), read today:

- Art. 9(1): "Every person's home is a sanctuary. The private and family life of the individual is inviolable. No home search shall be made, except when and as specified by law and always in the presence of representatives of the judicial power."
- Art. 19(1): secrecy of letters and all other correspondence or communication "shall be absolutely inviolable"; the law specifies the guarantees under which "the judicial authority shall not be bound by this secrecy for reasons of national security or for the purpose of investigating especially serious crimes". Art. 19(2): an independent authority safeguards this secrecy (the Hellenic Authority for Communication Security and Privacy, ADAE). Art. 19(3): evidence obtained in violation of Arts. 9, 9A and 19 may not be used.
- Art. 9A: protection of personal data, ensured by an independent authority.

## Search and seizure in the home

Code of Criminal Procedure (Law 4620/2019), Greek text on Lawspot, read; whether the copy includes every later amendment is unverified:

- Art. 253: where an investigation for a felony or misdemeanour is under way, a search is carried out, "if it concerns a home always in the presence of representatives of the judicial power", when it can reasonably be supposed that the offence can be established or the offenders found only or more easily by it.
- Art. 256(2): if the search is done by an investigating officer who is not a judicial officer, a judicial officer must be present. Art. 256(5): night searches of a home only by a prosecutor, investigating judge or magistrate, to arrest a wanted person, in flagrante delicto, or for gambling or prostitution premises.
- Art. 243(1): searches and seizures (Arts. 253, 256, 265) may also be done in a preliminary inquiry.
- Art. 265(1): seizure of digital data may cover a computer system or storage medium to which the investigator has physical access, and a remote system or medium "interconnected" with it. The same clause says data "stored and accessible through cloud computing systems and services (cloud services) are not considered stored on a remote computer system" interconnected with the system the authorities physically access. On our reading, a search of a home does not by this clause extend to a cloud-hosted copy; this reading is ours. Art. 265(2)-(4): seizure by removing the device or copying, with integrity verification and a special report.

## Access to data held by a service provider

- **Stored records held by any company, including a hosting service**: the investigating judge and investigating officers must "conduct searches, seize evidence" (Art. 251(1)), and seizure of digital data under Art. 265 is not limited to the suspect's systems. No court order is required by the articles read. Tier 0 is likely in scope as the holder of a computer system. Art. 263 (duty to hand over documents on the investigator's order) is addressed to public servants and the professionals listed in Art. 212, not to companies generally.
- **Communications content and "external elements" (traffic and location data)**: only by lifting of secrecy under Law 5002/2022 (read on Lawspot). For the felonies and misdemeanours listed in Art. 6(1)-(2), the competent judicial council decides within 48 hours on the prosecutor's proposal; "in extremely urgent circumstances" the prosecutor or investigating judge may order it and must bring it before the council within three days, failing which it lapses (Art. 6(3)). Duration two months, renewable (Art. 8(4)).
- Whether Tier 0's stored records would be treated as a "communication" under Law 5002/2022 was not established; they are records a customer stores, so ordinary seizure is the more likely route.
- **Subscriber data**: no specific provision was read.

## Interception and real-time collection

Interception is the same lifting of secrecy: a judicial council for crimes (Law 5002/2022 Art. 6(3); Code of Criminal Procedure Art. 254(1)(d), (3)), prosecutors for national security (Art. 4). An extract of the order is delivered to the head of the legal entity operating the means of communication (Art. 8(1)); its competent employee faces at least six months' imprisonment for not giving information and "technical or service assistance" (Art. 8(8)). The decree setting providers' technical obligations was not read.

## Data retention duties

Law 3917/2011 (read on Lawspot): providers of publicly available electronic communications services or of a public communications network must retain traffic, location and subscriber-identification data (Arts. 1, 3, 5), stored on media physically within Greece, for 12 months from the communication (Art. 6); retaining content is forbidden (Art. 3(3)); access follows the secrecy-lifting procedure (Art. 4). This is the transposition of the annulled Directive 2006/24/EC. No Greek ruling striking it down and no repeal was found today; its compatibility with the case law in [the European Union note](eu_european-union.md) is doubtful. It is not addressed to a hosting service.

## Intelligence and national security access

Law 5002/2022 Art. 4: only the National Intelligence Service (EYP) or the police counter-terrorism directorate may ask; the request goes to the prosecutor attached to that service, who decides within 24 hours, and the order is submitted for approval to a second prosecutor of senior rank (Art. 4(1)-(2)). No court is involved. "National security" is defined broadly, including "national defence, foreign policy, energy security and cybersecurity" (Art. 3(a)). Requests about political persons have added conditions (Art. 4(3)). ADAE receives the orders (Art. 8(2)) and its president informs Parliament's president, party leaders and the Minister of Justice (Art. 8(6)).

## Secrecy, notice and transparency

- An employee of the entity who "discloses the fact of the lifting of secrecy" is punished with at least two years' imprisonment (Art. 8(8)).
- National security: the person may be told, on request to ADAE, only after three years from the end of the measure and if a three-member body (two prosecutors and the ADAE president) decides that the purpose is not endangered (Art. 4(7)).
- Crimes: after the measure ends ADAE notifies the person on request within 60 days, with the agreement of the Supreme Court Prosecutor and if the purpose is not endangered (Art. 6(8)).
- The Council of State (decision 465/2024, 5 April 2024, per the EU Fundamental Rights Agency summary) held the earlier complete ban on notification (Law 4790/2021 Art. 87) contrary to Constitution Art. 19(1), EU law and the ECHR; it did not rule on Law 5002/2022.
- No notice rule for an ordinary seizure from a third party and no rule on transparency reports was found.

## Compelled decryption and assistance

The assistance duty in Law 5002/2022 Art. 8(8) is not expressed as a duty to decrypt. No key-disclosure duty on a provider or an individual was found in the provisions read; this was not searched exhaustively. Law 5002/2022 Arts. 12-13 concern a ban on trading spyware and state procurement of it (titles read only).

## Cross-border requests

Greece is bound by the e-Evidence Regulation and the European Investigation Order Directive; see [the European Union note](eu_european-union.md). Greece is stated to be a party to the Budapest Convention on the basis of a search summary of a Council document; the Council of Europe table could not be opened and the ratifying law was not read. No CLOUD Act agreement was found.

## What MineDefender must build

- An intake check that distinguishes (a) a seizure of digital data by an investigating judge or officer (Code of Criminal Procedure Arts. 251, 265), recording who conducts it and the special report, (b) a judicial council decision or urgent prosecutor order lifting secrecy (Law 5002/2022 Art. 6(3)), with a follow-up that the council confirmed an urgent order, and (c) a national security order signed by two prosecutors (Art. 4(2)).
- A strict no-disclosure rule for any lifting of secrecy: no customer notice and restricted staff access, because disclosure is a crime (Art. 8(8)); notification is for ADAE and the three-member body (Arts. 4(7), 6(8)).
- A per-request audit record and aggregate transparency counters, published only after counsel confirms that counts do not breach Art. 8(8).
- No retention duty applies to a hosting service (Law 3917/2011 Art. 1), so there is no conflict with "we keep nothing unless you ask".
- Hold the hosted copy encrypted under a customer-held key where possible; no decryption duty on us was found, so this limits what a seizure yields.
- Handling of European Production and Preservation Orders as set out in the EU note.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Greece.** If you use the hosted copy, the judge or officers conducting a criminal investigation in Greece can seize your stored connection records from our systems. Lifting the secrecy of communications generally needs a decision of a panel of judges for a list of crimes; in great urgency a prosecutor can order it first, and for national security prosecutors decide without a court. We can be forbidden by criminal law to tell you. You may ask the communications secrecy authority (ADAE) afterwards whether a measure was taken, but an answer can be refused or delayed for years. Authorities of other EU countries can also send us orders directly under EU rules.

**Your data in your home in Greece.** If you use LocalDefender, your records are on the box in your home and we hold no copy. The Greek Constitution calls your home a sanctuary: a search may be made only as the law provides and always in the presence of a member of the judiciary. During a search the authorities may seize or copy data on devices they find.

## Open points and uncertainty

- The Lawspot copies were not checked against the Government Gazette; amendments to the Code of Criminal Procedure or Law 5002/2022 after publication may be missing. Art. 254(1)(d) in the copy still refers to Law 2225/1994, which suggests it is not fully consolidated.
- Unverified: who formally orders a home search in a preliminary inquiry (prosecutor's order) and whether consent searches are recognised.
- Unverified: subscriber-data access rules; the decree on providers' interception capability; whether Law 3917/2011 is still applied and for how long data are in fact kept.
- Our reading of the cloud sentence in Art. 265(1)(c) is uncertain.
- Not read: the EYP statute (Law 3649/2008), ADAE's statute (Law 3115/2003), the cybercrime law ratifying the Budapest Convention, the Council of State decision itself, the PEGA report itself (taken from the US State Department's account).
- Unverified: Budapest Convention and Second Additional Protocol status from the Council of Europe table (HTTP 403); national implementation of the e-Evidence package.
- Statutes were read in Greek; translations here are ours.
