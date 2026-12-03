---
type: GovernmentAccessLaw
title: "Slovakia: government access to data"
description: "The Constitution (art. 21) allows a house search only on a judge's written, reasoned order; a judge must order a service provider, including a data-storage service, to produce traffic or content data, while a prosecutor or prosecutor-confirmed police officer can order subscriber and user-identification data and 90-day preservation."
jurisdiction: "Slovakia"
code: sk
region: Europe
constitutional_home_protection: "yes (Constitution art. 21)"
constitutional_communications_secrecy: "yes (Constitution art. 22; privacy and personal data arts. 19(2)-(3), 22(1))"
home_search_authority: "judge: Code of Criminal Procedure (Act 301/2005) § 100(1), presiding judge or judge for preparatory proceedings on the prosecutor's motion"
home_search_warrantless_exceptions: "entry (not search) where the matter cannot be delayed and is necessary to protect life, health, property, rights or public order, or to execute an arrest warrant (§ 103); non-residential premises may be searched without an order in urgent cases with court approval sought within 48 hours (§ 101(2))"
provider_content_authority: "judge: Act 301/2005 § 116a(3)(b) (prosecutor in urgent cases, judge must confirm within 24 hours)"
provider_metadata_authority: "judge: Act 301/2005 § 116a(3)(b) for stored traffic data; § 115a(2) for recording traffic data going forward"
provider_subscriber_data_authority: "prosecutor: Act 301/2005 § 116a(3)(a) (prosecutor, or police officer with the prosecutor's confirmation; presiding judge at trial)"
hosted_service_in_scope: "yes: 'service provider' in Act 301/2005 § 10 includes services enabling 'storage or other processing of computer data by a computer system on behalf of the user'"
interception_authority: "judge: Act 301/2005 § 115(2) (prosecutor in urgent cases, judicial confirmation within 24 hours); outside criminal proceedings Act 166/2003 § 4(1), prior written consent of a judge"
interception_capability_duty: "yes: undertakings providing public networks or publicly available services (Act 452/2021 § 117(15)-(16))"
data_retention_mandate: "no (Act 452/2021 § 111(1): traffic data must not be retained; only targeted retention of data covered by a court consent or order, § 112(2))"
intelligence_access_without_court: "yes: in urgent state-security matters operators must hand over telecom-secrecy data on a written request, with a judge notified within 1 hour and consent required within 24 hours (Act 452/2021 § 117(8)); otherwise a judge's consent is needed (§ 117(7))"
gag_order: "yes: the order may impose secrecy on the provider (Act 301/2005 §§ 91a(3), 116(5), 116a(6)); operator staff must keep cooperation confidential (Act 452/2021 § 117(17))"
notice_to_person: "required-after (Act 301/2005 §§ 115(9), 115a(5), 116a(9): written information within three years of the final end of the case, with exceptions in §§ 115(10), 116a(10))"
compelled_decryption: "both (Act 301/2005 § 91(9): a person holding information on how a system works or how data are protected may be asked or ordered to provide it; Act 452/2021 § 117(16): operators using encryption must supply intercepted information intelligibly)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: ARTICLE 19 statement (seen only as a search-result summary) on alleged Pegasus spyware use by the intelligence service without court approval; not confirmed by the government"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Slovakia_2017?lang=en", "https://static.slov-lex.sk/static/SK/ZZ/2005/301/20260818.html", "https://static.slov-lex.sk/static/SK/ZZ/2021/452/20260818.html", "https://static.slov-lex.sk/static/SK/ZZ/2003/166/20160101.html", "https://static.slov-lex.sk/static/SK/ZZ/2026/168/20260818.html"]
saved_text: [docs/government_access/sk/sk_trestny-poriadok-301-2005_sk.html]
tags: [government-access, sk, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Slovakia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/sk_slovakia.md).

This note is a working summary for engineering planning, not legal advice. The Code of Criminal Procedure (Trestný poriadok, Act 301/2005) was read in Slovak in the Slov-Lex consolidated version in force from 18 August 2026; the Electronic Communications Act (452/2021) and Act 166/2003 likewise. Translations are ours.

## Plain summary

In Slovakia a home may be searched only in criminal proceedings and only on a judge's written, reasoned order. For the copy on our servers, the Code of Criminal Procedure treats a service that stores data on a user's behalf as a "service provider": a judge must order us to produce connection (traffic) data, but a prosecutor, or a police officer whose order the prosecutor confirms, can order account and user-identification data such as IP addresses, and can order us to preserve data for up to 90 days. In urgent cases the prosecutor may act first and a judge must confirm within 24 hours. The order can require us to keep it secret. The person is generally told afterwards, within three years of the case ending, but the law lists broad exceptions.

## Constitutional protection of the home and of communications

- Art. 21 (read, English text on Constitute): "A person's home is inviolable. It may not be entered without the resident's consent." (art. 21(1)). "A house search is admissible only in connection with criminal proceedings and only on the basis of a written, substantiated order of the judge" (art. 21(2)). Other infringements may be permitted by law only where necessary in a democratic society to protect life, health, property, the rights of others or to prevent a serious threat to public order (art. 21(3)).
- Art. 22: privacy of letters, messages and other documents and the protection of personal data are guaranteed; the secrecy of messages conveyed by telephone or similar means is equally guaranteed, with exceptions only as laid down by law.
- Art. 19(2)-(3): protection against unauthorised interference in private and family life and against unauthorised collection or misuse of personal data.
- The EU layer (Charter arts. 7 and 8) applies: see [EU layer](eu_european-union.md).

## Search and seizure in the home

- Act 301/2005 § 99(1) (read): a house search requires reasonable suspicion that a thing important for the proceedings, or a suspect, is in the dwelling. Computer data stored in, or reachable through, a computer system located in the dwelling counts as a thing in the dwelling.
- § 100(1): the presiding judge, or before charge and in preparatory proceedings the judge for preparatory proceedings on the prosecutor's motion, orders the search in a written, reasoned order. If a computer system or data are to be seized or accessed, the order must say so and justify it on the facts. The order is served at the search or within 24 hours of the obstacle ceasing.
- No warrantless house search was found. A police officer may enter (not search) a dwelling only where the matter cannot be delayed and entry is necessary to protect life, health, the state, public order, property or others' rights, or to execute an arrest warrant; only acts that cannot be delayed may then be done (§ 103). Non-residential premises may be searched without an order in urgent cases, with approval sought within 48 hours, failing which the result is unusable as evidence (§ 101(2)).
- A prior request to hand over the thing voluntarily is required (§ 104), and the occupant may be present (§ 105).
- Seizure: a thing not handed over on request may be taken on the order of the presiding judge, the prosecutor, or a police officer with the prosecutor's prior consent (§ 90(1)). For computer data § 91 applies: the prosecutor first calls on the holder to give access or allow a copy (§ 91(1)); access to data on a seized system needs the holder's consent or a judge's order (§ 91(3)-(4)).

## Access to data held by a service provider

- Who is a provider (§ 10, read): a person offering electronic communications services, domain name and IP numbering services, crypto-asset services, or other services enabling users to communicate through a computer system or "storage or other processing of computer data by a computer system on behalf of the user to whom the service is provided". Tier 0 is within this definition.
- Production order (§ 116a, read): where necessary for evidence, the competent authority may order a service provider to produce stored computer data or a copy. For subscriber data and data requested to identify a user (IP addresses, ports and timestamps), the order is issued by the presiding judge, the prosecutor, or a police officer whose order the prosecutor must confirm; in urgent cases the officer acts first and the prosecutor confirms within 24 hours (§ 116a(3)(a)). For traffic data and content data, the judge for preparatory proceedings issues the order on the prosecutor's motion; in urgent cases the prosecutor may issue it and the judge must confirm within 24 hours, otherwise it lapses and the data must be destroyed (§ 116a(3)(b)). Traffic and content orders are limited to listed offences, broadly those with a maximum sentence of at least three years plus named offences. The provider produces the data "if it has such data available" (§ 116a(7)).
- Preservation (§ 116, read): the presiding judge, the prosecutor, or a police officer with the prosecutor's prior consent may order a service provider to preserve stored data intact, remove it, or block access, for at most 90 days per order; a new order is needed to continue. § 91a gives the same power against any person holding data.
- Telecom operators additionally must give state bodies remote, direct and continuous access to subscriber data and, with a judge's consent, telecom-secrecy data (Act 452/2021 § 117(5)-(7)); that applies to undertakings providing public networks or publicly available services, not to hosting.

## Interception and real-time collection

- Act 301/2005 § 115(1)-(2) (read): interception and recording of telecommunications is ordered by the presiding judge or the judge for preparatory proceedings on the prosecutor's motion, for intentional offences with a maximum sentence of at least three years and listed offences. In urgent cases the prosecutor may issue the order if no entry into a dwelling is involved, and a judge must confirm within 24 hours. An order lasts up to six months, renewable by two months repeatedly. § 115(11) extends this to content data transmitted in real time through a computer system; § 115a covers recording of traffic data, under the same authorisation rule.
- Outside criminal proceedings, Act 166/2003 § 4(1) (read) allows information-technical means only with "the prior written consent of a lawful judge", for at most six months, renewable.
- Capability duty (Act 452/2021 § 117(15)-(16), read): undertakings providing public networks or publicly available services must use technology that allows connection of state-owned interception equipment, keep the interface in Slovakia, and, if they use encryption, supply intercepted information in intelligible form at their own cost.

## Data retention duties

Act 452/2021 § 111(1) (read): traffic data "must not be retained" and must be erased or anonymised once the transmission ends, save for cases in the Act such as billing. § 112(2) obliges an undertaking to retain traffic, location and communicating-party data only where they are covered by a court consent or a court order under the Code of Criminal Procedure (targeted retention). No general retention duty was found. The earlier blanket mandate is reported to have been annulled by the Constitutional Court in 2015; that judgment was not opened today. See [EU layer](eu_european-union.md) for the CJEU case law.

## Intelligence and national security access

"Other state bodies" (defined in Act 452/2021 § 109(9) by reference to special acts, including the Slovak Information Service under Act 46/1993) obtain telecom-secrecy data on a request based on a judge's written consent (§ 117(7)). In urgent matters of defence or state security the data are provided without prior consent; the judge must be told within one hour and, if consent is not given within 24 hours, the data may not be used and must be destroyed (§ 117(8)). The National Council (parliament) supervises this (§ 117(14)). Act 46/1993 itself was not read.

## Secrecy, notice and transparency

- A preservation or production order "may impose a duty to keep secret the measures stated in the order" on the provider or holder (Act 301/2005 §§ 91a(3), 116(5), 116a(6), read). Operator employees must keep confidential any information or cooperation provided under Act 452/2021 (§ 117(17)).
- Notice: after an interception record or produced data are destroyed as irrelevant, or the case ends, the person concerned, if known, is informed in writing, with the court that issued the order and the right to seek review of its lawfulness within two months; the information is given within three years of the final end of the prosecution (§§ 115(9), 115a(5), 116a(9)). It is not given in proceedings for particularly serious or organised crime or terrorism, where a co-offender's case is still open, or where it could defeat the purpose of the proceedings (§§ 115(10), 116a(10)).
- No rule on transparency reports was found.

## Compelled decryption and assistance

Act 301/2005 § 91(9) (read): where access to data requires information on how a storage medium or system works or on "the measures used to protect the computer data", the authority may request it from, or a judge may order, "a person who has such information" to provide it. Whether this can be enforced against an accused was not established. Subscriber data that a provider can be ordered to produce expressly exclude passwords (§ 10, definition of subscriber data). Telecom operators have the decryption duty in Act 452/2021 § 117(16). No licensing of encryption was found.

## Cross-border requests

- Budapest Convention: Slovakia is a party according to secondary sources; the Council of Europe treaty table could not be opened today (HTTP 403). Second Additional Protocol status not confirmed.
- No CLOUD Act executive agreement with the United States was found.
- e-Evidence: Act 168/2026, in force 18 August 2026, amended the Code of Criminal Procedure (including §§ 91, 116a) and cites Regulation (EU) 2023/1543; Act 329/2025 covers administrative measures on gathering electronic evidence (title read, text not read). See [EU layer](eu_european-union.md).

## What MineDefender must build

- An intake check that classifies the data demanded: traffic or content data require an order of a judge, or a prosecutor's urgent order with judicial confirmation within 24 hours (§ 116a(3)(b)); subscriber and user-identification data require a prosecutor's order or a police order confirmed by the prosecutor (§ 116a(3)(a)).
- A confirmation tracker for urgent orders: record the 24-hour deadline and ask for the confirming decision, since unconfirmed orders lapse (§ 116a(3)).
- A response limited to data we actually hold (§ 116a(7)); since the hosted copy is traffic-type metadata, most demands for it need a judge.
- A preservation hold of up to 90 days per order (§§ 91a(2), 116(3)) that blocks deletion even on customer request and releases on a cancellation order or expiry; nothing is deleted by the hold itself.
- A legal review step for orders to remove data or block access (§ 116(1)(b)-(c)), because removal conflicts with the owner rule that we delete only on the customer's request; such an order must go to counsel, not be automated.
- A secrecy flag per order (§ 116a(6)) driving a delayed-notice queue; customer notification by default where no secrecy duty is imposed.
- A per-request audit record: issuing authority, confirming authority, offence, data categories, deadline, date produced.
- No retention build: the law forbids general retention by operators (Act 452/2021 § 111(1)), so there is no conflict with "we keep nothing unless you ask".
- No interception interface, provided the instance is not an undertaking providing public networks or publicly available electronic communications services (Act 452/2021 § 117(15)).
- A process for § 91(9) requests about protection measures; keys we do not hold cannot be supplied.
- Transparency counters by order type, excluding orders under a secrecy duty until it ends.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Slovakia.** We hold only your connection metadata, never the content of your traffic. Slovak law generally requires a judge's order before we must hand over connection data; in urgent cases a prosecutor can order it and a judge must confirm within 24 hours. A prosecutor, or the police with a prosecutor's confirmation, can order your account details and data identifying you, and can order us to preserve data for up to 90 days. An order may require us to keep it secret; where it does not, we will tell you. The authorities generally must inform the person concerned after the case ends, but the law allows them not to in serious or ongoing cases.

**Your data in your home in Slovakia.** If you use LocalDefender, we hold nothing and cannot hand anything over. The Constitution allows a search of your home only in criminal proceedings and only on a judge's written, reasoned order, which must say so if computers or data are to be taken or accessed. Police may enter without an order only in urgent cases, for example to protect life or property, and may then do only what cannot wait. Access to data on a seized device generally needs your consent or a judge's order.

## Open points and uncertainty

- Unverified: the 2015 Constitutional Court judgment on data retention; the note relies on the current text of Act 452/2021 §§ 111-112.
- Unverified: Budapest Convention ratification date and Second Additional Protocol status (coe.int returned 403).
- Not read: Act 46/1993 on the Slovak Information Service, the Police Force Act 171/1993, Act 329/2025, the offence list in § 116a(4), and § 89a.
- The exact paragraph numbers of the definitions in § 10 (service provider, subscriber data, traffic data) were not pinned down in the plain-text rendering.
- Whether § 91(9) can compel a suspect to reveal a password was not established.
- Practice: the ARTICLE 19 statement on alleged Pegasus use was seen only in a search-result summary; the page itself returned 403 and was not opened.
- A further version of the Code is scheduled for 1 January 2028; not reviewed.
