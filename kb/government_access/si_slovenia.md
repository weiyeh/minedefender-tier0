---
type: GovernmentAccessLaw
title: "Slovenia: government access to data"
description: "The Constitution (arts. 36, 37) requires a court order to search a home or lift communications privacy; an investigating judge can order any information society service provider or other lawful data holder to hand over traffic data, while police or a prosecutor can demand subscriber data and a 30-day preservation in writing."
jurisdiction: "Slovenia"
code: si
region: Europe
constitutional_home_protection: "yes (Constitution art. 36)"
constitutional_communications_secrecy: "yes (Constitution art. 37; personal data art. 38; privacy art. 35)"
home_search_authority: "judge: Criminal Procedure Act (ZKP) art. 215(1), investigating judge on the prosecutor's reasoned written proposal"
home_search_warrantless_exceptions: "occupant's wish; call for help; arrest of a person caught in the act; safety of people and property; person to be detained or who fled there (ZKP art. 218(1); Constitution art. 36(5))"
provider_content_authority: "judge: ZKP art. 219.a(2) (search of electronic devices and network-reachable systems, court order or written consent); art. 150 with art. 152 for communications"
provider_metadata_authority: "judge: ZKP art. 149.b(1) (stored traffic data) and art. 149.c(1) (ongoing traffic data), investigating judge on the prosecutor's proposal"
provider_subscriber_data_authority: "mixed: ZKP art. 149.č(1) written request by court, prosecutor or police; investigating judge where the identifier carries a reasonable expectation of privacy (art. 149.č(3))"
hosted_service_in_scope: "yes: ZKP arts. 149.b and 149.e name operators, information society service providers and any third party lawfully holding the data in the course of its business"
interception_authority: "judge: ZKP art. 152(1) (investigating judge); for the intelligence agency the President of the Supreme Court (ZSOVA art. 24(1), secondary reproduction)"
interception_capability_duty: "yes: operators of public communications networks, at their own expense (ZEKom-2 art. 228(1), (6))"
data_retention_mandate: "no (no general retention duty found in ZEKom-2 as consolidated from 19 June 2025; the earlier mandate is reported struck down in 2014, not confirmed today)"
intelligence_access_without_court: "yes: the agency director alone authorises monitoring of international communications systems, which may not target an identifiable connection in Slovenia (ZSOVA art. 21); domestic interception needs the Supreme Court President's order (art. 24)"
gag_order: "yes: the judge sets a non-disclosure period of up to 24 months, extendable twice by 12 months (ZKP arts. 149.b(5), 149.c(5), 149.č(4)); 12 months for preservation requests (art. 149.e(6))"
notice_to_person: "required-after (ZKP art. 154(2): the investigating judge informs the suspect before the material is destroyed or by indictment; may be withheld for weighty reasons)"
compelled_decryption: "individual (ZKP art. 219.a(6): holder or user must give access, encryption keys and passwords; not the suspect, accused or privileged witnesses)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Slovenia_2016?lang=en", "https://pisrs.si/api/datoteke/integracije/461544980", "https://pisrs.si/api/datoteke/integracije/358466648", "https://zakonodaja.com/zakon/zsova/24-clen", "https://zakonodaja.com/zakon/zsova/21-clen"]
saved_text: [docs/government_access/si/si_zkp-criminal-procedure-npb45_sl.pdf, docs/government_access/si/si_zekom-2-npb2_sl.pdf]
tags: [government-access, si, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Slovenia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/si_slovenia.md).

This note is a working summary for engineering planning, not legal advice. The Criminal Procedure Act (ZKP) and the Electronic Communications Act (ZEKom-2) were read in Slovenian in the state register's unofficial consolidated texts (PISRS); translations are ours.

## Plain summary

Slovenia gives strong written protection: the Constitution says a home may not be searched, and the privacy of communications may not be lifted, without a court order. For the copy on our servers, an investigating judge can order us, as an online service provider or simply as a business lawfully holding the data, to hand over traffic data about a suspect's communications. Police or a prosecutor can, without a judge, demand subscriber details in writing and require us to preserve data for 30 days while they seek a court order. The judge can forbid us to tell you for up to 24 months, extendable. At home, police generally need a judge's written order, with narrow exceptions such as a call for help or catching an offender in the act; a search of a device needs your written consent or a court order.

## Constitutional protection of the home and of communications

- Art. 36 (read, English text on Constitute): "Dwellings are inviolable. No one may, without a court order, enter the dwelling or other premises of another person, nor may he search the same, against the will of the resident." The resident may be present, and two witnesses are required. An official may enter without a court order only "where this is absolutely necessary for the direct apprehension of a person who has committed a criminal offence or to protect people or property".
- Art. 37: privacy of correspondence and other means of communication is guaranteed; only a law may provide that "on the basis of a court order" it be suspended for a set time where necessary for criminal proceedings or national security.
- Art. 35 guarantees privacy and personality rights; art. 38 guarantees the protection of personal data.
- The EU layer (Charter arts. 7 and 8) applies: see [EU layer](eu_european-union.md).

## Search and seizure in the home

- ZKP art. 214(1) (read): a house search requires reasoned grounds to suspect that a person committed an offence and a likelihood of finding the person, traces or objects. Art. 215(1): it is ordered by the investigating judge by reasoned written order on the prosecutor's reasoned written proposal. The order is handed over before the search and the person may call a lawyer, for whom the search waits up to two hours (art. 215(2)).
- Without a court order (art. 218(1)): police may enter and if necessary search if the occupant wishes it, someone calls for help, to seize an offender caught in the act, for the safety of people and property, or to detain a person there. They must give the occupant a certificate at once and report to the prosecutor (art. 218(2), (5)).
- Electronic devices (art. 219.a, read): a search of an electronic device, "including information systems connected and reachable over the network where data are stored", needs the prior written consent of the holder and known users, or a reasoned written court order on the prosecutor's proposal. In urgent danger to people or property the judge may order it orally, with a written order within 12 hours. Data obtained without order or consent may not be used as evidence (art. 219.a(14)).
- Seizure: whoever holds objects that may be evidence must hand them over on the request of police, prosecutor or court; refusal of a court request can be fined and then punished by up to ten days' detention, except for suspects and privileged persons (art. 220(2)).

## Access to data held by a service provider

- Stored traffic data (art. 149.b(1), read): the investigating judge, on the prosecutor's reasoned proposal, may order "an operator, an information society service provider or a third person who lawfully holds the data in the course of its business" to supply traffic data on the suspect's communications. The data must lawfully exist when the order issues and be no older than six, four or three months depending on the gravity of the offence. In danger to life or health the judge may order it orally, written within 12 hours (art. 149.b(4)). Content cannot be obtained under this article (art. 149.b(6)).
- Ongoing traffic data (art. 149.c): the judge may order an operator or information society service provider to secure and report traffic data for up to one month, renewable to six months.
- Subscriber data (art. 149.č(1)): a court, prosecutor or the police may request in writing subscriber data on the owner or user of a communication means or information society service. The provider may instead send the data, with a copy of the request, to the court, which checks legality (art. 149.č(2)). Where the identifier is not public or carries a reasonable expectation of privacy, the investigating judge must order it (art. 149.č(3)).
- Preservation (art. 149.e): the prosecutor or police may require the holder, user, operator, information society service provider or lawful third-party holder to preserve electronic data until a court order arrives, for up to 30 days, extendable once by 30 days. Without an order in that time the preservation lapses.
- Stored content: obtained by a device search under art. 219.a or seizure under art. 220.
- A hosted service like Tier 0 is squarely within "information society service provider" or "third person lawfully holding the data".

## Interception and real-time collection

- ZKP art. 150(1) (read): monitoring of electronic communications by listening and recording may be ordered for listed serious offences where other measures would not suffice. Art. 152(1): the investigating judge orders it in writing on the prosecutor's written proposal; orally in urgent cases, written within 12 hours (art. 152(2)).
- ZEKom-2 art. 228 (read): an operator must enable lawful interception at a point of the public communications network as soon as it receives the relevant part of the order, must keep an indelible 30-year record of each interception, and must at its own expense provide the equipment and interfaces. This binds operators of public networks and services, not hosting services.

## Data retention duties

No general duty to retain traffic data was found in ZEKom-2 as consolidated from 19 June 2025 (keyword search of the whole text). Art. 149.b itself only reaches data that "lawfully exist" when the order issues. Operators keep limited records for specific purposes, for example malicious-call tracing for three years (art. 223(4)). ZEKom-2 still contains a passing reference to "retained traffic data" in its market-exit rules; its meaning was not resolved. The earlier retention mandate is reported to have been annulled by the Constitutional Court in 2014; the judgment could not be opened today. For the CJEU case law see [EU layer](eu_european-union.md).

## Intelligence and national security access

Slovenian Intelligence and Security Agency Act (ZSOVA), read only in an aggregator's reproduction of the 2006 official consolidated text (currency not confirmed): control of letters and monitoring and recording of telecommunications inside Slovenia is authorised case by case by the President of the Supreme Court on the agency director's proposal, for up to three months, renewable to 24 months (art. 24). Monitoring of international communications systems is authorised by the agency director alone and may not relate to an identifiable connection or user in Slovenia (art. 21). Parliamentary oversight is under a separate act (ZPNOVS, not read).

## Secrecy, notice and transparency

- The judge's order sets a period during which the operator, provider or third-party holder "may not disclose to its user, subscriber or third persons" that it has supplied or will supply data: at most 24 months after the month in which execution ended, extendable twice by 12 months, and the judge may shorten or lift it (arts. 149.b(5), 149.c(5), 149.č(4), read). After expiry, access to the information can no longer be restricted for those persons.
- A preservation request may not be disclosed to the person concerned for 12 months (art. 149.e(6)).
- Notice (art. 154(2), read): if no prosecution follows within two years the material is destroyed under the investigating judge's supervision, and before destruction the judge informs the suspect and, where not disproportionately difficult, other persons whose data were processed; the judge may withhold access where life or health would be endangered or for other weighty reasons.
- No rule on transparency reports was found.

## Compelled decryption and assistance

ZKP art. 219.a(6) (read): the holder or user of an electronic device "must enable access to the device, provide encryption keys or passwords and explanations on the use of the device" needed for the search. Refusal can be punished by fine and detention under art. 220(2), "unless the person is a suspect, accused" or a privileged witness. A provider served as device holder could therefore be required to assist. No licensing of encryption was found.

## Cross-border requests

- Budapest Convention: Slovenia is a party according to secondary sources; the Council of Europe treaty table could not be opened today (HTTP 403). Second Additional Protocol status not confirmed.
- No CLOUD Act executive agreement with the United States was found.
- The e-Evidence Regulation (EU) 2023/1543 applies from 18 August 2026: see [EU layer](eu_european-union.md). A law-firm survey found by search lists Slovenia among states notified by the Commission over transposition of the companion Directive; the Slovenian implementing act was not found.

## What MineDefender must build

- An intake check that routes by instrument: investigating judge's written order for traffic data (ZKP arts. 149.b, 149.c); written request from police or prosecutor for subscriber data only (art. 149.č(1)); written preservation request (art. 149.e(3)).
- A refusal path for traffic data demanded without a judge's order, and use of the art. 149.č(2) option to send disputed subscriber-data responses to the court instead of the police.
- An oral-order path: accept a judge's oral order in emergencies and require the written order within 12 hours (art. 149.b(4)).
- A preservation hold for 30 days, extendable once, released automatically if no court order arrives (art. 149.e(1)); a hold blocks deletion even on customer request and never deletes anything itself.
- A per-order non-disclosure timer storing the judge's deadline (up to 24 months plus two 12-month extensions) and a delayed-notice queue that notifies the customer when it expires (arts. 149.b(5), 149.e(6)).
- A per-request audit record: court, case number, legal basis, data categories, period, date delivered.
- No retention build: no general retention duty was found, so "we keep nothing unless you ask" does not conflict; note that art. 149.b reaches only data that exist, so minimising the hosted copy reduces what can be ordered.
- No interception interface: ZEKom-2 art. 228 binds operators of public communications networks; confirm that the instance is not a notified operator.
- A process for art. 219.a(6) demands for access, keys or passwords where our servers are searched; keys we do not hold cannot be supplied, which favours customer-held keys.
- Transparency counters by instrument, published only after any non-disclosure period has run.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Slovenia.** We hold only your connection metadata, never the content of your traffic. A Slovenian investigating judge can order us to hand over that metadata in a criminal investigation, and the police or a prosecutor can require your account details in writing and ask us to preserve data for up to 30 days while they seek a court order. The judge can forbid us to tell you for up to 24 months, and this can be extended; when the ban ends we will tell you. Slovenian law generally requires the court to inform the person concerned afterwards, but a judge may withhold this in some cases.

**Your data in your home in Slovenia.** If you use LocalDefender, we hold nothing and cannot hand anything over. The Constitution says your home may not be searched against your will without a court order, and a search of your device generally needs your written consent or a court order. The police may enter without an order only in narrow cases, such as a call for help, catching an offender in the act, or protecting people and property. If you are not the suspect, you can be required to give access to a device, including passwords; a suspect cannot be punished for refusing.

## Open points and uncertainty

- Unverified: the 2014 Constitutional Court judgment annulling data retention (us-rs.si returned 403); the note relies only on the absence of a retention duty in the current ZEKom-2 text.
- ZSOVA was read only in a private aggregator's copy of the 2006 consolidated text; later amendments and arts. 24.a and 24.b (other covert measures) were not read.
- Unverified: Budapest Convention ratification date and Second Additional Protocol status; the Slovenian act implementing the e-Evidence package.
- The Police Tasks and Powers Act (ZNPPol) and the list of offences in ZKP art. 149.a(4) and art. 150(2) were not read.
- The consolidated ZKP text (No 45) states it applies from 27 November 2025 to 31 December 2026, so an amendment takes effect on 1 January 2027; its content was not checked.
- PISRS consolidated texts are unofficial working aids; the Official Gazette site could not be reached.
