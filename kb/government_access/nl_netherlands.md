---
type: GovernmentAccessLaw
title: "Netherlands: government access to data"
description: "A home search needs an examining judge (or a prosecutor with that judge's authorisation), but a public prosecutor alone can demand stored data and traffic data from a provider, and an investigating officer alone can demand identity data; the general data retention law has been inoperative since 2015."
jurisdiction: "Netherlands"
code: nl
region: Europe
constitutional_home_protection: "limited (Grondwet art. 12: entry without consent only in cases and by persons designated by or under statute; no constitutional requirement of a judge)"
constitutional_communications_secrecy: "yes (Grondwet art. 13: restriction with authorisation of a court, or for national security by those designated by statute)"
home_search_authority: "judge: Wetboek van Strafvordering (Sv) art. 110 (examining judge); prosecutor in urgent cases with the examining judge's reasoned authorisation (Sv art. 97)"
home_search_warrantless_exceptions: "consent of the occupant (Sv arts. 96c(1), 97(1)); entry (not search) on a written authorisation under the Algemene wet op het binnentreden art. 2(1), and without it to prevent serious and immediate danger to persons or goods (art. 2(3))"
provider_content_authority: "mixed: prosecutor for stored data generally (Sv art. 126nd); prosecutor with prior written authorisation of the examining judge for stored communications content held by a communications provider (Sv art. 126ng(2), (4))"
provider_metadata_authority: "prosecutor: Sv art. 126n (user and traffic data from any provider of a communication service)"
provider_subscriber_data_authority: "police: Sv art. 126na(1) (name, address, number, type of service) and art. 126nc (identifying data), by an investigating officer"
hosted_service_in_scope: "yes: Sv art. 138g defines a provider of a communication service to include whoever processes or stores data for such a service or its users, and art. 126nd reaches anyone with access to stored data"
interception_authority: "mixed: prosecutor's order with prior written authorisation of the examining judge (Sv art. 126m(1), (5))"
interception_capability_duty: "yes: providers of public telecommunications networks and services must be interceptable (Telecommunicatiewet art. 13.1); not hosting services"
data_retention_mandate: "struck-down (Telecommunicatiewet art. 13.2a is still in the consolidated text but was declared inoperative by the Hague District Court on 11 March 2015)"
intelligence_access_without_court: "yes: the intelligence services act on ministerial permission; a review board (TIB) must approve interception and orders to storage providers, but traffic and subscriber data orders need only the minister or head of service (Wiv 2017 arts. 32, 36, 47, 54-56)"
gag_order: "yes: the addressee of a demand must keep it secret in the interest of the investigation (Sv art. 126bb(5); Wiv 2017 art. 135)"
notice_to_person: "required-after (Sv art. 126bb(1), as soon as the investigation allows; not for subscriber or identifying data demands, art. 126bb(4))"
compelled_decryption: "provider (Sv arts. 125k, 126m(6)-(7): whoever knows the protection or encryption, but not the suspect; Wiv 2017 art. 57)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported in the sources opened today"
confidence: high
read_depth: primary
sources: ["https://wetten.overheid.nl/BWBR0001840/2023-02-22", "https://wetten.overheid.nl/BWBR0001903/", "https://wetten.overheid.nl/BWBR0009950/2026-08-15", "https://wetten.overheid.nl/BWBR0039896/2026-01-01", "https://wetten.overheid.nl/BWBR0006763/2010-07-01", "https://wetten.overheid.nl/BWBV0001839/2007-03-01"]
saved_text: []
tags: [government-access, nl, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Netherlands: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/nl_netherlands.md).

This is a working summary for engineering and drafting, not legal advice. The provisions cited were read today in Dutch in the consolidated texts on wetten.overheid.nl (Code of Criminal Procedure in the version in force from 1 July 2026). The EU rules that sit on top are in the [EU layer](eu_european-union.md).

## Plain summary

In the Netherlands most demands for data held by a company do not need a judge. A public prosecutor can order us to hand over stored records and traffic data when a serious offence is suspected, and an ordinary investigating officer can demand name and address data. A judge's prior authorisation is needed for the content of stored communications and for interception. Searching a home is better protected: it generally needs an examining judge, or a prosecutor acting urgently with that judge's authorisation. The intelligence services work under ministerial permission checked by an independent review board rather than a court, and they have a specific power to order companies that store data for others to hand it over. The biggest caveat for the hosted copy is that a prosecutor's demand is enough, and we must keep it secret.

## Constitutional protection of the home and of communications

Grondwet (primary, text in force since 22 February 2023). Art. 10: everyone has the right to respect for private life, subject to restrictions by or under statute, and statute must regulate the recording and disclosure of personal data. Art. 12: entering a home without the occupant's consent is allowed only in the cases laid down by or under statute and by those designated; prior identification and notice of purpose are required, and the occupant receives a written report as soon as possible, which may be postponed for national security or criminal procedure. The Constitution does not itself require a judge. Art. 13: everyone has the right to respect for the secrecy of letters and telecommunications; restriction is possible in cases laid down by statute "with the authorisation of the court or, in the interest of national security, by or with the authorisation of those designated by statute". EU Charter rights apply: see the [EU layer](eu_european-union.md).

## Search and seizure in the home

Wetboek van Strafvordering (Sv), primary. The examining judge (rechter-commissaris), on the prosecutor's application, may search any place for seizure (art. 110). The prosecutor may search any place except a home without the occupant's consent (art. 96c(1)). In case of flagrante delicto or suspicion of an offence listed in art. 67(1), in urgent necessity and if the examining judge cannot be awaited, the prosecutor may search a home without consent, but needs the reasoned authorisation of the examining judge (art. 97(1)-(2)); an assistant prosecutor may do so on the same condition (art. 97(3)). Merely entering a home without consent requires a written authorisation (Algemene wet op het binnentreden art. 2(1)), except where immediate entry is needed to prevent serious and immediate danger to persons or goods (art. 2(3)).

Computers: those entitled to search may search a place to record data stored on a data carrier there (art. 125i), and from that place may examine a computer system located elsewhere, as far as the people who normally work or stay there have lawful access to it (art. 125j). Covert remote access: the prosecutor may order an investigating officer to penetrate a computer system used by the suspect, for serious offences (art. 126nba); the requirement of the examining judge's authorisation for this was not read today.

## Access to data held by a service provider

- Stored data in general: for an art. 67(1) offence the prosecutor may demand "certain stored or recorded data" from anyone reasonably presumed to have access to them; not from the suspect, and not sensitive categories such as religion, health or political opinion; in writing, or orally in urgent cases with written confirmation within three days (art. 126nd(1)-(4)). For lesser offences the examining judge's written authorisation is needed (art. 126nd(6)). This is the provision most likely to be used for the hosted copy.
- Traffic data: the prosecutor may demand data about a user of a communication service and that user's traffic, past or future (up to three months), from "any provider of a communication service" (art. 126n(1)-(3)).
- Subscriber data: an investigating officer may demand name, address, postcode, place of residence, number and type of service of a user (art. 126na(1)), and identifying data from anyone who processes data other than for personal use (art. 126nc(1)).
- Content of communications stored with a provider and not intended for or originating from it: the prosecutor needs the prior written authorisation of the examining judge and a serious offence (art. 126ng(2), (4)).
- Preservation: the prosecutor may order anyone with access to data that are particularly vulnerable to loss or change to preserve them for up to 90 days, renewable once (art. 126ni(1), (5)).
- Who is covered: a provider of a communication service is anyone who professionally offers users the ability to communicate by means of a computer system "or processes or stores data for such a service or the users of that service" (art. 138g). A hosting service is within that wording, and art. 126nd applies to any holder of data in any event.

## Interception and real-time collection

The prosecutor may order the recording of non-public communication that takes place using a communications provider, for an art. 67(1) offence that seriously breaches legal order and where the investigation urgently requires it (art. 126m(1)); the order may be given only after written authorisation by the examining judge (art. 126m(5)). Capability duty: providers of public telecommunications networks and services may offer them only if they are interceptable (Telecommunicatiewet art. 13.1(1)) and must cooperate with interception orders under the Sv and permissions under the intelligence act (art. 13.2), and answer traffic and subscriber data demands without delay (art. 13.4). Other providers are "given the opportunity to cooperate" (Sv art. 126m(4)); no build duty on hosting services was found.

## Data retention duties

Telecommunicatiewet art. 13.2a, which obliges providers of public telecommunications networks or services to retain listed traffic and location data, is still printed in the consolidated text. The retention act was declared inoperative by the interim relief judge of the Hague District Court on 11 March 2015 after the CJEU annulled the Data Retention Directive (secondary: Dutch press and parliamentary records found by search; the judgment page could not be opened), and a replacement bill of 2016 did not become law as far as could be established. There is therefore no retention duty in practice, and none ever applied to hosting services. See the [EU layer](eu_european-union.md).

## Intelligence and national security access

Wet op de inlichtingen- en veiligheidsdiensten 2017 (Wiv 2017, primary). The AIVD and MIVD may intercept any conversation, telecommunication or data transfer, including by breaking encryption, with the permission of the minister concerned (art. 47(1)-(2)). The Toetsingscommissie Inzet Bevoegdheden (TIB) reviews the lawfulness of that permission; its opinion is binding, the power may not be used before it approves, and a refused permission lapses (arts. 32(2), 36(2)-(3)). The services may order a communications provider to hand over stored telecommunications, and may order "a person or body that professionally provides storage of data processed by third parties via computer systems" to hand over that data, with ministerial permission reviewed by the TIB (art. 54(1)(a)-(b), (2); art. 32(2)). Traffic data orders need only the permission of the minister or, on the minister's behalf, the head of the service (art. 55(1)-(2)), and subscriber data orders are a general power (art. 56); neither is in the TIB list. After-the-fact oversight is by the Commissie van Toezicht (CTIVD, art. 97). No court is involved in any of these.

## Secrecy, notice and transparency

Anyone to whom a demand under arts. 126n, 126na, 126nc to 126ni is addressed "observes secrecy in the interest of the investigation about everything known to him concerning the demand" (Sv art. 126bb(5)). The prosecutor notifies the person concerned in writing as soon as the interest of the investigation allows (art. 126bb(1)), but not for subscriber and identifying data demands (art. 126bb(4)). Under the Wiv 2017 everyone involved in its execution is bound to secrecy (art. 135), and the minister examines five years after certain powers ended, and yearly after that, whether the person can be told (art. 59(1)). No rule on aggregate transparency reports was found; the secrecy duty is worded broadly, so publication of counts should be checked with Dutch counsel.

## Compelled decryption and assistance

Where a search for data takes place, whoever can reasonably be presumed to know how a computer system is protected, or how encrypted data found in it are encrypted, may be ordered to give access or provide that knowledge; the order "is not given to the suspect" (Sv art. 125k(1)-(3)). The same applies to intercepted communications (art. 126m(6)-(7)). The intelligence services may order anyone who knows the encryption to cooperate, with ministerial permission (Wiv 2017 art. 57). So a provider that holds keys can be compelled; the suspect cannot. No licensing of encryption was found.

## Cross-border requests

The Budapest Convention is in the Dutch treaty collection as in force for the Netherlands from 1 March 2007 (wetten.overheid.nl BWBV0001839, primary). The Second Additional Protocol is listed in the same collection, but its status for the Netherlands could not be opened today: unverified. No CLOUD Act agreement; EU-level talks with the United States were described as stalled in 2026 (secondary, via search). Art. 126nba(2)(b) contemplates remote access to data not stored in the Netherlands. A bill numbered 36942, described as an implementing act, was reported pending in parliament in 2026; whether it implements the e-Evidence Regulation was not confirmed. See the [EU layer](eu_european-union.md).

## What MineDefender must build

- Legal-process intake that distinguishes: a written demand of a public prosecutor for stored records or traffic data (Sv arts. 126nd, 126n); an investigating officer's demand for name and address data only (arts. 126na, 126nc); and the examining judge's written authorisation for stored communications content or for lesser offences (arts. 126ng(4), 126nd(6)).
- Handling of oral urgent demands: act, then require the written confirmation due within three days (arts. 126nd(4), 126ni(3)).
- A refusal rule for sensitive-category data demanded under art. 126nd(2).
- A preservation hold of 90 days, renewable once, without deletion or disclosure (art. 126ni), consistent with the owner rule.
- A secrecy flag on every request (art. 126bb(5); Wiv 2017 art. 135) and a delayed-notice queue; customer notification only when the prosecutor has notified or permits it.
- A separate intake for intelligence orders: check for ministerial permission and, for storage-provider orders, TIB approval (Wiv 2017 arts. 54, 36).
- Per-request audit record and transparency counters, published only after legal review of the secrecy duty.
- No retention conflict: no operative retention duty, so "we keep nothing unless you ask" stands.
- No interception capability to build (Telecommunicatiewet art. 13.1 binds public telecom providers), but be ready for decryption-assistance orders if we hold keys (Sv art. 125k), which favours customer-held keys and minimal hosted data.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in the Netherlands.** If you use our hosted service in the Netherlands, we hold a copy of your connection records. Dutch law lets a public prosecutor order us to hand over stored records when a serious offence is suspected, generally without a judge; a police investigator can demand your name and address details. A judge's authorisation is generally required only for the content of communications, which we do not hold. The intelligence services can also order us to hand over stored data with a minister's permission checked by an independent review board. We are legally required to keep such demands secret, so we can tell you only if and when the authorities allow it.

**Your data in your home in the Netherlands.** Records kept only on your LocalDefender box are in your home. Searching a home without your consent generally requires an examining judge, or a prosecutor acting urgently with that judge's authorisation. Officials may enter without that authorisation to prevent serious and immediate danger. You cannot, as a suspect, be ordered to hand over your passwords. We hold nothing in this case and cannot hand anything over.

## Open points and uncertainty

- The 2015 judgment declaring the retention act inoperative (ECLI:NL:RBDHA:2015:2498) was not opened; the statement rests on search results (NOS, Tweede Kamer bill page).
- Second Additional Protocol status, and whether bill 36942 implements the e-Evidence Regulation: unverified.
- Sv art. 126nba (police hacking) authorisation paragraphs, art. 67(1) offence list and the Algemene wet op het binnentreden art. 3 (who issues entry authorisations) were not read.
- A new Code of Criminal Procedure has been adopted and is expected to replace the current one in a few years (recollection, not verified today); article numbers will change.
- The temporary act on intelligence investigations into states with offensive cyber programmes, and any pending revision of the Wiv 2017 (the consolidated text flags changes from 1 March 2027), were not read.
- Whether aggregate transparency reporting is compatible with Sv art. 126bb(5) needs Dutch counsel.
- No practice-gap source (Freedom House or similar) was opened for the Netherlands.
