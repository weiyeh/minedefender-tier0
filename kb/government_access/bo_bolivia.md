---
type: GovernmentAccessLaw
title: "Bolivia: government access to data"
description: "The Constitution protects the home and private communications of all forms except as authorised by a court, and private papers in any medium may be seized only on a judge's written order; the procedure code requires a reasoned judicial resolution for home searches and for seizing documents."
jurisdiction: "Bolivia"
code: bo
region: Americas
constitutional_home_protection: "yes (Constitution art. 25.I)"
constitutional_communications_secrecy: "yes (Constitution art. 25.I-IV; privacy art. 21(2))"
home_search_authority: "judge: Código de Procedimiento Penal (Ley 1970) art. 180, with mandatory participation of the prosecutor"
home_search_warrantless_exceptions: "flagrant offence (art. 180, for the night-time ban; warrantless entry in flagrancy not confirmed in the text read)"
provider_content_authority: "judge: Constitution art. 25.II; Código de Procedimiento Penal art. 190"
provider_metadata_authority: "judge: Constitution art. 25.I-II (reading; no metadata-specific provision found)"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: Ley 164 art. 56 binds operators and providers of telecommunications and ICT services; no access-specific provider definition read"
interception_authority: "unknown: the general procedure code read has no interception article; Constitution art. 25.III forbids interception 'by an installation that monitors or centralizes'; special laws on drug and human trafficking not read"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown (none found in Ley 164; its regulations were not read)"
intelligence_access_without_court: "unknown: no intelligence statute was found or read"
gag_order: "unknown"
notice_to_person: "unknown (search order is shown to the occupant with a copy, art. 183)"
compelled_decryption: "unknown (none found)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported (no secondary source on practice was read today)"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Bolivia_2009?lang=en", "https://www.lexivox.org/norms/BO-L-1970.html", "https://www.lexivox.org/norms/BO-L-N164.html", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, bo, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Bolivia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/bo_bolivia.md).

This note is an engineering summary, not legal advice. The Constitution was read in
English on Constitute. The procedure code and the telecommunications law were read in
Spanish on Lexivox, a private legislation database that shows the text as enacted;
later amendments (for example the 2019 procedural reform) may not be reflected.

## Plain summary

Bolivia's Constitution protects the home and private communications "of all forms", and
says private papers held in any medium may be seized only for a criminal investigation
on a judge's written order. The procedure code requires a reasoned judicial resolution,
with the prosecutor present, to search a home, and bans night searches except in
flagrancy. The general code read contains no power to intercept communications, and the
Constitution forbids interception by monitoring installations. The caveats are large:
special laws that are said to allow interception for certain crimes were not read, no
data retention rule could be confirmed either way, and Bolivia is not a party to the
Budapest Convention.

## Constitutional protection of the home and of communications

Primary text (Constitute translation). Art. 21(2): the right to privacy, intimacy,
honour and self-image. Art. 25:

- I: "Every person has the right to the inviolability of his home and to the
  confidentiality of private communications of all forms, except as authorized by a
  court."
- II: correspondence, private papers and private statements "contained in any medium
  are inviolable and may not be seized except in cases determined by law for criminal
  investigation, based on a written order issued by a competent judicial authority".
- III: "No public authority, person or organization may intercept private conversations
  or communications by an installation that monitors or centralized them."
- IV: information and proof obtained in violation "has no legal effect".

Art. 130 provides an action for protection of privacy (not re-read today).

## Search and seizure in the home

Primary text, Código de Procedimiento Penal (Ley 1970), as enacted.

- Art. 180: a search of a dwelling requires a "resolución fundada del juez y la
  participación obligatoria del fiscal". Searches of a home at night (19:00 to 07:00)
  are forbidden, "salvo el caso de delito flagrante".
- Art. 182: the warrant names the judge, the exact place, the authority, the specific
  reason and things sought; it lapses after 96 hours.
- Art. 183: the resolution is shown to the occupant, who receives a copy and may be
  present; a record is drawn up.
- Art. 184: anyone holding relevant objects or documents is obliged to present them.
- Art. 187: public offices and commercial premises may be searched without a warrant if
  the owner or person responsible authorises it.
- No article on computers or stored data was found.

## Access to data held by a service provider

- Stored documents and papers: art. 190 of the code: the judge or court orders, "por
  resolución fundamentada bajo pena de nulidad", the seizure of correspondence,
  documents and private or public papers. Art. 191: the judge opens and examines them
  in the prosecutor's presence and returns what is unrelated.
- Because art. 25.II of the Constitution covers private papers "in any medium", a
  customer's records on our servers should be obtainable only on a judge's written
  order. Art. 187 means a data centre operator's consent could admit investigators to
  commercial premises, which is not the same as authority to copy a customer's data.
- Ley 164 (telecommunications and ICT), art. 56: operators of public networks and
  providers of telecommunications and ICT services must guarantee the inviolability and
  secrecy of communications and the protection of users' personal data. An earlier
  article states that private communications are inviolable and secret "salvo en los
  casos determinados por Ley".
- Subscriber data, traffic data and preservation orders: nothing found.

## Interception and real-time collection

No interception article exists in the general procedure code as read, and Constitution
art. 25.III is restrictive. I understand, without having confirmed it today, that later
special laws on drug trafficking and human trafficking allow judicially authorised
interception for those offences. Treat this as unverified.

## Data retention duties

Nothing found in Ley 164. Its regulations (supreme decrees) were not read, so the field
is unknown rather than no.

## Intelligence and national security access

Unknown. Ley 164 art. 111 obliges operators and providers, in cases of danger to state
security, external threat, internal commotion or disaster, to cooperate and put their
networks and services at the disposal of the authorities free of charge. It is drafted
as an emergency power over networks, not as a data access power, and its use in
practice is not known to me.

## Secrecy, notice and transparency

Nothing read on secrecy duties, notice after the fact, or transparency reports.

## Compelled decryption and assistance

Nothing found.

## Cross-border requests

Bolivia does not appear among the states that have ratified the Budapest Convention
(secondary: Wikipedia list as of May 2026). No CLOUD Act agreement (US Department of
Justice page). Foreign requests would go through mutual legal assistance.

## What MineDefender must build

- Intake that requires a judge's written, reasoned order for any customer record
  (Constitution art. 25.II; code art. 190), checked for the 96-hour validity of a search
  warrant where premises are involved (art. 182).
- An instruction to data centre staff not to treat their own consent to enter commercial
  premises (art. 187) as consent to access customer data.
- Per-request audit record; customer notification by default; transparency counters.
- No retention duty was found, so "we keep nothing unless you ask" and deletion only on
  the customer's request stand on the texts read; confirm against the Ley 164
  regulations before deploying.
- A legal review of whether a hosted service is a "proveedor de servicios de
  tecnologías de información y comunicación" needing registration under Ley 164.
- Minimisation, as everywhere: only what is held can be seized.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Bolivia.** The Constitution says private papers in any
medium may be seized only for a criminal investigation and on a judge's written order.
We will generally hand over your records only on such an order, and we will tell you
unless a court forbids it. We could not confirm every special law, so there may be
exceptions for particular crimes.

**Your data in your home in Bolivia.** Your home is protected by the Constitution. A
search generally needs a judge's reasoned order with a prosecutor present, and may not
take place at night unless a crime is being committed. We hold no copy of data kept only
on your own box.

## Open points and uncertainty

- Unverified: amendments to Ley 1970 since enactment, including the 2019 reform, and
  whether warrantless entry in flagrancy is expressly allowed by day.
- Unverified: special laws allowing interception; any intelligence statute; the supreme
  decrees regulating Ley 164, including any retention or registration duty.
- Unverified: Budapest status rests on absence from a secondary list.
- No secondary source on practice was read; "none-reported" means none found today.
