---
type: GovernmentAccessLaw
title: "Suriname: government access to data"
description: "The Constitution lets a dwelling be entered against the occupant's will only on the order of an authority empowered by law; under the Code of Criminal Procedure that authority includes prosecutors and district commissioners as well as the investigating judge, who orders telephone tapping."
jurisdiction: "Suriname"
code: sr
region: Americas
constitutional_home_protection: "limited (Constitution art. 17(2): entry only by order of an authority empowered by law, not necessarily a judge)"
constitutional_communications_secrecy: "limited (Constitution art. 17(3): inviolable 'except in the cases described by law'; privacy art. 17(1))"
home_search_authority: "mixed: investigating judge with leave of the Court of Justice (Wetboek van Strafvordering art. 98); prosecutor in urgent flagrante cases (art. 85); entry on a written order of a public prosecutor or district commissioner (art. 113)"
home_search_warrantless_exceptions: "caught in the act or listed serious offences with urgent necessity: prosecutor, or an assistant prosecutor if the prosecutor cannot be awaited (art. 85); investigating judge without court leave in urgent necessity (art. 98(2))"
provider_content_authority: "unknown: no provision on stored data found in the code text read; general seizure rules apply"
provider_metadata_authority: "judge: Wetboek van Strafvordering art. 89(1)(b), investigating judge may require telephony staff to give information on traffic"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: art. 89 addresses 'een instelling van telefonie'; the telecommunications law binds concession holders and providers of public telecommunications services"
interception_authority: "judge: Wetboek van Strafvordering art. 89 (investigating judge, during the judicial preliminary investigation, listed serious offences)"
interception_capability_duty: "yes: concession holders and providers of public telecommunications services (Wet Telecommunicatievoorzieningen arts. 33, 34, 103)"
data_retention_mandate: "unknown (none found in the telecommunications law read)"
intelligence_access_without_court: "unknown: no intelligence statute found or read"
gag_order: "yes: concession holders must keep data on a tapping order secret (Wet Telecommunicatievoorzieningen art. 35)"
notice_to_person: "unknown (a record of forced entry is given to the occupant in copy, art. 113; nothing read for tapping)"
compelled_decryption: "unknown (none found)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported (no secondary source on practice was read today)"
confidence: low
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Surinam_1992?lang=en", "https://www.dna.sr/media/v3ddvx1i/wetboek_van_strafvordering.pdf", "https://www.dna.sr/media/a3zckuex/wet_telecommunicatievoorzieningen.pdf", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, sr, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Suriname: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/sr_suriname.md).

This note is an engineering summary, not legal advice. Confidence is low because of
currency, not access: the texts were read in Dutch on the National Assembly's site, but
the copy of the Code of Criminal Procedure is consolidated only to 2004 amendments, and
a search today shows later amending laws (2008, 2012) and a pending bill that I did not
read. Translations are mine.

## Plain summary

Suriname's Constitution protects the home and the confidentiality of correspondence and
telephone, but it leaves the details to ordinary law and does not require a judge. Under
the Code of Criminal Procedure as read, a house search to seize things is normally done
by the investigating judge with leave of the Court of Justice, but a prosecutor may
search in urgent cases when someone is caught in the act, and police may enter a home on
the written order of a prosecutor or a district commissioner. Telephone tapping is
ordered by the investigating judge for serious offences. Telecommunications companies
must make their networks tappable. No rule was found on data stored with a hosting
company, and the text read may be out of date.

## Constitutional protection of the home and of communications

Primary text (Constitute translation), art. 17. (1) "Everyone has a right to respect of
his privacy, his family life, his home and his honor and good name." (2) "No dwelling
may be entered against the occupant's will except by order of an authority which has
the power to give that order by virtue of law and subject to the conditions prescribed
by the law." (3) "The confidentiality of correspondence, telephone and telegraph is
inviolable except in the cases described by law." There is no constitutional
requirement of a judicial order and no express data protection right.

## Search and seizure in the home

Primary text, Wetboek van Strafvordering (S.B. 1977 no. 94, consolidated to S.B. 2004
no. 105).

- Art. 98(1): the rechter-commissaris (investigating judge) may carry out a house search
  for seizure "met verlof van het Hof van Justitie". Art. 98(2): in urgent necessity he
  may search without that leave in the suspect's home and the places listed in art. 85.
- Art. 85: on discovery in the act, or for the serious offences of art. 56(3)(b), the
  prosecutor who requests a judicial investigation may, in urgent necessity and pending
  the judge's arrival, search the place of the offence and the suspect's home; if the
  prosecutor cannot be awaited, an assistant prosecutor (hulpofficier) may.
- Art. 113: an investigating officer who is not a prosecutor may enter a home against
  the occupant's will only with a general or special written order ("last") of a member
  of the public prosecution service, or a special written order of the district
  commissioner. A record must be drawn up within 48 hours and a copy given to the
  occupant. Art. 114: the order is given for a specific case and purpose.
- Art. 87: before seizure in a home the occupant is normally invited to hand the object
  over voluntarily; the suspect may have counsel present.
- No provision on computers or stored data appears in this text.

## Access to data held by a service provider

- Traffic information: art. 89(1)(b): during the judicial preliminary investigation the
  investigating judge may determine that anyone working at "een instelling van
  telefonie" provides the information he wants about traffic in which the suspect is
  presumed to have taken part.
- Financial investigations: art. 86a lets an investigating officer, on the investigating
  judge's written authorisation, order anyone to give documents or data about a
  suspect's assets. It is limited to that purpose.
- Stored content, subscriber data, preservation orders: nothing found. A hosting company
  would fall under the general seizure powers above.
- Wet Telecommunicatievoorzieningen art. 34: concession holders must give the competent
  authorities all information needed to carry out a tapping order. Art. 103 extends
  arts. 33 to 35 to providers of public telecommunications services, and lets the
  Procurator General extend them to non-public networks and services that are in fact
  open to third parties. A hosted records service is not obviously within this.

## Interception and real-time collection

Art. 89(1)(a) of the code: the investigating judge, on his own motion or at the
prosecutor's request, for art. 56(3)(b) offences and where the investigation urgently
requires it, may order that telephone conversations in which the suspect is presumed to
take part be listened to or recorded by an investigating officer. A record is made
within 48 hours, and irrelevant material is destroyed (art. 89(3)-(4)). The text speaks
of telephone conversations only. Wet Telecommunicatievoorzieningen art. 33: every
concession holder must ensure signals carried over its infrastructure "aftapbaar zijn"
before offering it to users; art. 34: duty to cooperate with a special order to tap or
record.

## Data retention duties

None found in the telecommunications law read. Unknown rather than no, since state
decrees under arts. 33 and 34 were not read.

## Intelligence and national security access

Unknown. No statute governing an intelligence or security service was found or read.

## Secrecy, notice and transparency

Wet Telecommunicatievoorzieningen art. 35: concession holders must secure data about a
tapping order against unauthorised knowledge "alsmede geheimhouding te betrachten".
Art. 104 imposes a general confidentiality duty on those involved in carrying out the
law. No rule on notifying the person tapped, and none on transparency reports, was read.

## Compelled decryption and assistance

Nothing found.

## Cross-border requests

Suriname does not appear among states that have ratified the Budapest Convention
(secondary: Wikipedia list as of May 2026). A Council of Europe profile found by search
is summarised as saying Suriname has no national cybercrime strategy; I could not open
it. No CLOUD Act agreement (US Department of Justice page).

## What MineDefender must build

- Intake that records which authority signed: the investigating judge (arts. 89, 98), a
  member of the public prosecution service or a district commissioner (art. 113), and
  that asks for the legal basis in each case, because several non-judicial officers can
  lawfully order entry.
- A request for the 48-hour record of any forced entry to premises we use (art. 113).
- Per-request audit record; customer notification by default; a hold queue where a
  secrecy duty is asserted (the art. 35 duty binds concession holders).
- Transparency counters.
- Local advice, before deploying, on whether a hosted service needs a concession or
  registration under the Wet Telecommunicatievoorzieningen and whether the Procurator
  General could extend the tapping articles to it (art. 103(2)).
- No retention duty found, so "we keep nothing unless you ask" and deletion only on the
  customer's request stand on the texts read.
- Minimisation: with no rule limiting seizure of stored data, the practical protection
  is to hold little.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. The procedure code text read is
consolidated only to 2004 and is known to have been amended since; nothing was found on
data stored with a hosting company; and no intelligence law was found. What can be said
is that Suriname's Constitution protects the home and the confidentiality of
correspondence and telephone subject to ordinary law, and that the law as read allows
prosecutors, not only judges, to order entry to a home in some cases.

## Open points and uncertainty

- Unverified: the current text of the Wetboek van Strafvordering after the 2008 and
  2012 amendments, and a bill reported by Keynews to widen police investigative powers,
  including tapping.
- Unverified: any cybercrime or electronic evidence legislation; any rule on stored
  data, subscriber data or preservation.
- Unverified: state decrees under the Wet Telecommunicatievoorzieningen (S.B. 2004 no.
  151) on tap-ability and information duties; any retention rule.
- Unverified: intelligence and security service powers and oversight.
- No secondary source on practice was read; "none-reported" means none found today.
