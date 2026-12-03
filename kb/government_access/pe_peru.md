---
type: GovernmentAccessLaw
title: "Peru: government access to data"
description: "The Constitution requires a judge's warrant to enter a home or to open, seize or intercept private communications, with flagrante delicto as the exception; police may obtain phone location data from telecom operators first and seek a judge's validation afterwards, and operators must retain telecommunications data for three years."
jurisdiction: "Peru"
code: pe
region: Americas
constitutional_home_protection: "yes (Constitution art. 2(9))"
constitutional_communications_secrecy: "yes (Constitution art. 2(10); personal and family privacy in information services art. 2(6))"
home_search_authority: "judge: Constitution art. 2(9); Código Procesal Penal (Decreto Legislativo 957) art. 214, article not read today"
home_search_warrantless_exceptions: "occupant's authorisation; flagrante delicto or very grave danger of its commission; health or grave risk as regulated by law (Constitution art. 2(9))"
provider_content_authority: "judge: Constitution art. 2(10)"
provider_metadata_authority: "mixed: judge for retained telecommunications data (Decreto Legislativo 1182, second final provision); police for location data, with judicial validation afterwards (arts. 3-5)"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: Decreto Legislativo 1182 binds 'concesionarios de servicios públicos de telecomunicaciones' and related public entities; the general seizure rules of the procedure code were not read"
interception_authority: "judge: Constitution art. 2(10); Ley 27697 and Código Procesal Penal art. 230, not read today"
interception_capability_duty: "yes: telecom concessionaires must implement exclusive access mechanisms for the police unit, for location data (Decreto Legislativo 1182, first final provision)"
data_retention_mandate: "yes: 12 months online plus 24 further months, public telecommunications service concessionaires (Decreto Legislativo 1182, second final provision)"
intelligence_access_without_court: "unknown: Decreto Legislativo 1141 could not be read"
gag_order: "yes: concessionaires and participants must keep the location-data process reserved (Decreto Legislativo 1182 art. 7.3)"
notice_to_person: "unknown"
compelled_decryption: "unknown (none found)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: the digital-rights group Hiperderecho has campaigned for repeal of Decreto Legislativo 1182 because police obtain location data before any judge is involved (document titles found by search, not read)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Peru_2021?lang=en", "https://www.leyes.congreso.gob.pe/Documentos/DecretosLegislativos/01182.pdf", "https://www.hiperderecho.org/wp-content/uploads/2015/07/DL_1182.pdf", "https://img.lpderecho.pe/wp-content/uploads/2021/07/Ley-31284-LP.pdf", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, pe, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Peru: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/pe_peru.md).

This note is an engineering summary, not legal advice. Confidence is low: the
Constitution and Decreto Legislativo 1182 were read, but the criminal procedure code and
the intelligence law could not be read today (the Congress archive serves scanned
images; other copies were blocked).

## Plain summary

Peru's Constitution says private communications and documents may be opened, seized or
intercepted only on a judge's warrant, and that nobody may enter a home without the
occupant's permission or a warrant, except when a crime is being committed or is about
to be. That is the rule that protects both the hosted copy and a box in your home. One
statute cuts across it for telecommunications companies: the police may obtain the
location of a phone or similar device at once and ask a judge to validate it afterwards,
and those companies must keep telecommunications data for three years. Whether any of
that reaches a hosting service is unclear. Much of the detailed procedure could not be
checked today.

## Constitutional protection of the home and of communications

Primary text (Constitute translation), art. 2.

- 2(9): "No one may enter a dwelling or conduct any investigation or search without
  authorization from the inhabitant or without a warrant, except in cases of in
  flagrante delicto or serious threat of the perpetration thereof." Exceptions for
  health or serious risk are governed by law.
- 2(10): secrecy and inviolability of private communications and documents.
  "Communications, telecommunications, or any private correspondence may only be opened,
  seized, intercepted, or tapped by the authority of a warrant issued by a judge and
  with all the guarantees provided in the law." Documents obtained in violation "have no
  legal effect".
- 2(6): information services must not supply information affecting personal and family
  privacy. Habeas data is in art. 200 (not re-read today).

## Search and seizure in the home

The Constitution itself sets the rule: warrant or the occupant's authorisation, with
flagrante delicto as the exception. The implementing provisions are in the Código
Procesal Penal (Decreto Legislativo 957), understood to be arts. 214 to 217 for searches
and arts. 218 and following for seizure. I could not read them today, so the standard of
suspicion, the role of the prosecutor, time limits and any rule specific to computers
are unverified.

## Access to data held by a service provider

- Stored content and documents: a judge's warrant, by direct effect of Constitution art.
  2(10). The code's production and seizure articles were not read.
- Retained telecommunications data: Decreto Legislativo 1182, second complementary final
  provision (primary, gazette text): data stored up to twelve months is delivered online
  and in real time "después de recibida la autorización judicial"; older data within
  seven days of the judicial authorisation.
- Location data: arts. 3 to 5. The investigating police unit asks the specialised police
  unit, which sends the request to the "concesionarios de los servicios públicos de
  telecomunicaciones". They must answer at once, 24 hours a day (art. 4.3). The police
  report to the prosecutor within 24 hours, the prosecutor asks the judge for validation
  within 24 hours, and the judge decides within 24 hours in reserved proceedings; a
  refusal ends the measure (art. 5). Ley 31284 of 2021 (primary) widened art. 2 beyond
  flagrancy to preliminary investigations of listed offences and set a 24-hour deadline
  for operators.
- Art. 6: the decree is limited to location data and expressly excludes interception.
- Subscriber data and preservation orders: nothing read.

The decree addresses telecom concessionaires. A hosted service like Tier 0 is not one on
its face, and the records it holds are a customer's own network metadata rather than an
operator's traffic data.

## Interception and real-time collection

Constitution art. 2(10) requires a judge's warrant. The statutes understood to govern it
(Ley 27697 and art. 230 of the procedure code) were not read today.

## Data retention duties

Decreto Legislativo 1182, second final provision: public telecommunications service
concessionaires and related public entities "deben conservar los datos derivados de las
telecomunicaciones" for the first twelve months in systems allowing online, real-time
delivery, and then for 24 further months in electronic storage. A search today turned up
pending bills to change these periods and an OSIPTEL report referring to them; I found
no ruling striking the duty down. No retention duty on hosting or online services was
found.

## Intelligence and national security access

Unknown. Decreto Legislativo 1141 (national intelligence system) could not be read.

## Secrecy, notice and transparency

Art. 7.3 of Decreto Legislativo 1182: concessionaires and everyone taking part in access
to location data "están obligados a guardar reserva", under administrative, civil and
criminal liability. No notice rule and no rule on transparency reports was read.

## Compelled decryption and assistance

Nothing found.

## Cross-border requests

Peru is listed as having ratified the Budapest Convention (secondary: Wikipedia list as
of May 2026); Second Additional Protocol status not confirmed. No CLOUD Act agreement
(US Department of Justice page).

## What MineDefender must build

- Intake that requires a judge's warrant for any stored record or communication-related
  data (Constitution art. 2(10)).
- A written position, confirmed by local counsel, that a hosted instance is not a
  "concesionario de servicios públicos de telecomunicaciones", so that the police
  location channel and the three-year retention duty of Decreto Legislativo 1182 do not
  apply. If they did apply, retention would conflict with "we keep nothing unless you
  ask" and the owner should not deploy there without advice.
- Per-request audit record; a delayed-notice queue for requests under reserve (art. 7.3
  by analogy; the general rule is unverified).
- Transparency counters.
- Minimisation: with no telecom-style identifiers or location data in the hosted copy,
  the fast police channel has nothing to ask for.
- Nothing found conflicts with deleting only on the customer's explicit request.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing are the criminal
procedure code provisions on searches, seizure of data and interception, the
intelligence law, and confirmation that a hosting service is outside Decreto Legislativo
1182. What can be said today is only the constitutional rule: a judge's warrant is
generally required to seize private documents or communications or to enter a home,
except when a crime is being committed.

## Open points and uncertainty

- Unverified: Código Procesal Penal arts. 214-217 (search), 218-225 (seizure), 226-231
  (correspondence and interception) and any article on stored data.
- Unverified: Ley 27697; Ley 30096 (cybercrime) procedural provisions; Decreto
  Legislativo 1141 and any intelligence access without a court.
- Unverified: amendments to Decreto Legislativo 1182 after Ley 31284; a congressional
  press item found by search says Congress later insisted on a further amendment, date
  unknown.
- Unverified: the practice claim; Hiperderecho's documents were found, not read.
- Budapest status rests on a secondary list.
