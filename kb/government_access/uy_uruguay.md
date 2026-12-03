---
type: GovernmentAccessLaw
title: "Uruguay: government access to data"
description: "The Constitution allows entry to a home by day only on a judge's written order and never by night without consent; a judge must authorise home searches, seizure of electronic correspondence and interception, while documents can be demanded by the prosecutor subject to the court's ruling."
jurisdiction: "Uruguay"
code: uy
region: Americas
constitutional_home_protection: "yes (Constitution art. 11)"
constitutional_communications_secrecy: "yes (Constitution art. 28)"
home_search_authority: "judge: Código del Proceso Penal (Ley 19.293) art. 195.1, at the prosecutor's request"
home_search_warrantless_exceptions: "by night only with express consent of the head of household (art. 195.3); a police report of domestic violence counts as authorisation for 48 hours (art. 195.5)"
provider_content_authority: "judge: Código del Proceso Penal arts. 205-207 (electronic correspondence); prosecutor for documents, with the court deciding if the holder objects (art. 203)"
provider_metadata_authority: "unknown: no provision on traffic data read; arts. 203 and 208 are the nearest"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "likely: arts. 203 and 207 bind 'quien tenga en su poder' the documents or correspondence, whoever that is"
interception_authority: "judge: Código del Proceso Penal art. 208; Ley 19.696 art. 20 for intelligence"
interception_capability_duty: "unknown (rules on the 'El Guardián' interception system not found)"
data_retention_mandate: "unknown (none found in the texts read)"
intelligence_access_without_court: "no: Ley 19.696 art. 20 requires authorisation by the specialised organised-crime criminal courts for special procedures"
gag_order: "unknown: interception is decided in 'trámite reservado' (art. 208.1) and intelligence authorisations are reserved (Ley 19.696 art. 20); no provider gag read"
notice_to_person: "unknown (search order is notified to the occupant, art. 196.1; nothing read for data)"
compelled_decryption: "unknown (none found)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported (no secondary source on practice was read today)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Uruguay_2004?lang=en", "https://www.impo.com.uy/bases/codigo-proceso-penal-2017/19293-2014", "https://www.impo.com.uy/bases/leyes/19696-2018", "https://www.impo.com.uy/bases/leyes/20327-2024", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, uy, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Uruguay: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/uy_uruguay.md).

This note is an engineering summary, not legal advice. The Constitution was read in
English on Constitute and the statutes in Spanish on IMPO, the official legislation
database; translations are mine.

## Plain summary

Uruguay gives the home strong protection: nobody may enter at night without the
householder's consent, and by day only with a judge's written order. A judge must also
authorise the interception of communications and the seizure of email. A company holding
documents can be required by the prosecutor to hand them over, and if it objects the
court decides. No law was found that makes a hosting service keep data for the state.
The main caveat is that the texts read do not say clearly how stored metadata held by a
hosting company is obtained, and the rules for the state interception system were not
found.

## Constitutional protection of the home and of communications

Primary text (Constitute translation). Art. 11: "The sanctity of the home is inviolable.
No one may enter it by night without the consent of its master, and by day only at the
express order of a competent judge, in writing, and in cases determined by law." Art.
28: private papers and correspondence "whether epistolary, telegraphic, or of any other
nature, are inviolable", and may be searched, examined or intercepted only under laws
enacted for reasons of public interest. Art. 72 preserves unenumerated rights, which is
the usual basis for privacy and data protection.

## Search and seizure in the home

Primary text, Código del Proceso Penal (Ley 19.293).

- Art. 195.1: search of a dwelling "solamente podrá realizarse por orden del juez,
  expedida a solicitud del fiscal", between sunrise and sunset.
- Art. 195.3: at night only with the express consent of the head of household, reported
  at once to prosecutor and judge.
- Art. 195.5: a police complaint of domestic violence is treated as express
  authorisation to search the dwelling for the following 48 hours.
- Art. 196: the order is notified to the occupant, who is invited to be present; a
  record is drawn up and a copy left.
- No article specific to computers or stored data was found in the sections read.

## Access to data held by a service provider

- Documents. Art. 203: public and private documents may be subject to compulsory
  exhibition or seizure; whoever holds them must show or deliver them at once to the
  prosecutor, "salvo que invoque causa legítima para no hacerlo", in which case the
  court decides. Art. 204: a copy of the record is left with the person or office.
- Electronic correspondence. Art. 205.1: the Ministerio Público asks the competent
  court for interception, seizure and opening of any correspondence, "correo electrónico
  o similar". Art. 207: whoever holds it must deliver it to the prosecutor unless a
  legitimate cause is invoked.
- Traffic data, subscriber data, preservation orders: no provision read. Uruguay is
  listed as a Budapest party, and a Council of Europe news item found by search reports
  work on reforming the Code for electronic evidence; I did not read it.

For Tier 0, the cautious reading is that the prosecutor may demand stored records under
art. 203, that we may object and take the matter to the judge, and that constitutional
art. 28 supports insisting on judicial authorisation for communication-related records.

## Interception and real-time collection

Art. 208.1: the prosecutor may ask the judge for interception and recording of
telephone, radio "o de otras formas de comunicación". The court decides at once in
reserved proceedings; the resolution must be reasoned and weigh necessity and
proportionality, on pain of nullity. Art. 208.4 (as amended by Ley 20.212 of 2023): the
order names the person and line and sets the duration, extendable from six months up to
two years for complex or organised-crime investigations. Art. 208.5: unused material is
destroyed. Lawyer-client communications are excluded (arts. 205.2, 208.3).

## Data retention duties

None found in the texts read. Ley 20.327 (2024) on cybercrime, as shown on IMPO, adds
offences to the Penal Code and measures for financial institutions; it contains no
retention duty on providers.

## Intelligence and national security access

Primary text, Ley 19.696 art. 20: any information-gathering operation by a body of the
state intelligence system using special procedures that may affect liberty and privacy
"deberá ser autorizada por el Poder Judicial"; the specialised organised-crime criminal
courts are competent and the proceedings are reserved. The listed procedures include
interception of telephone, computer and radio communications and correspondence. Arts.
25-26 create a bicameral parliamentary commission to control the system.

## Secrecy, notice and transparency

Interception is decided in reserved proceedings; no explicit duty of silence on a
provider and no after-the-fact notice rule was read. Nothing read forbids transparency
reports.

## Compelled decryption and assistance

Nothing found on keys, passwords or licensing of encryption.

## Cross-border requests

Listed as having ratified the Budapest Convention (secondary: Wikipedia list as of May
2026; a Council of Europe fact sheet surfaced by search also names Uruguay as a Party).
Second Additional Protocol status not confirmed. No CLOUD Act agreement (US Department
of Justice page).

## What MineDefender must build

- Intake that distinguishes a judge's order (arts. 205, 208) from a prosecutor's demand
  for documents (art. 203), and a documented route to raise "causa legítima" and have
  the court decide before handing over customer records.
- Per-request audit record, keeping the copy of the seizure record that art. 204.2
  entitles us to.
- Customer notification by default; a hold queue only where the court states that the
  matter is reserved (art. 208.1).
- Transparency counters.
- No retention duty found, so "we keep nothing unless you ask" and deletion only on the
  customer's request stand on the texts read.
- No interception interface for a hosted service on the texts read; confirm against the
  unread rules for telecommunications operators.
- Minimisation reduces exposure, since art. 203 reaches only what we hold.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Uruguay.** A Uruguayan judge can authorise the seizure of
stored communications, and a prosecutor can require us to hand over documents we hold.
Where the law lets us, we will ask a court to decide before handing over your records,
and we will generally tell you about a request unless a court has made it confidential.

**Your data in your home in Uruguay.** The Constitution says no one may enter your home
at night without your consent, and by day only on a judge's written order. A report of
domestic violence to the police is treated by law as permission to enter for 48 hours.
We hold no copy of data kept only on your own box.

## Open points and uncertainty

- Unverified: how traffic and subscriber data are obtained; any telecom regulation on
  interception capability or retention (the "El Guardián" system); no result found.
- Unverified: date and law of accession to the Budapest Convention; reform of the Code
  for electronic evidence.
- Unverified: Ley 18.494 (surveillance techniques), fetched but not usefully parsed.
- No secondary source on practice was read; "none-reported" means none was found today,
  not that none exists.
