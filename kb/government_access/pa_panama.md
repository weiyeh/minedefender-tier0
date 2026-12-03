---
type: GovernmentAccessLaw
title: "Panama: government access to data"
description: "Constitution arts. 26 and 29 protect the home and private communications; a guarantees judge authorises home searches and interception, but prosecutors may demand retained telecom data by reasoned resolution subject only to later judicial review."
jurisdiction: "Panama"
code: pa
region: Americas
constitutional_home_protection: "yes (Constitution art. 26)"
constitutional_communications_secrecy: "yes (Constitution art. 29)"
home_search_authority: "judge: Código Procesal Penal (Ley 63 de 2008) arts. 293, 296 (Juez de Garantías on the prosecutor's reasoned request)"
home_search_warrantless_exceptions: "to prevent a crime, answer a call for help, or in flagrante delicto; the prosecutor may order it if evidence may be lost or it follows from an immediately preceding search, with later judicial control (CPP art. 298); written consent of the occupant (art. 293)"
provider_content_authority: "judge: CPP arts. 310-311 (prior judicial authorisation for private documents and interception)"
provider_metadata_authority: "prosecutor: Ley 51 de 2009 art. 12 (reasoned resolution of the Ministerio Público, later judicial review)"
provider_subscriber_data_authority: "prosecutor: Ley 51 de 2009 arts. 11-12"
hosted_service_in_scope: "unclear: Ley 51 names telephony concessionaires, distributors, resellers, internet cafes, infoplazas and 'communication networks that provide or market the service'; a hosting service is not named"
interception_authority: "judge: CPP art. 311 (Juez de Garantías, maximum 20 days, renewable)"
interception_capability_duty: "unknown: no capability duty found in the texts read"
data_retention_mandate: "yes: six months, extendable by six more on judicial request; telecom concessionaires, distributors, resellers, internet cafes and communication networks (Ley 51 de 2009 arts. 1-3, 6)"
intelligence_access_without_court: "unknown: national security council powers were not read"
gag_order: "unknown: retained data is confidential (Ley 51 art. 10); secrecy duty on those who intercept (CPP art. 311)"
notice_to_person: "unknown (CPP art. 314 requires the accused and defender to be summoned to the examination of seized data)"
compelled_decryption: "unknown (none found in the texts read)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Panama_2004?lang=en", "https://docs.panama.justia.com/federales/leyes/63-de-2008-aug-29-2008.pdf", "https://docs.panama.justia.com/federales/leyes/51-de-2009-sep-23-2009.pdf", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: [docs/government_access/pa/pa_ley-51-2009_es.pdf]
tags: [government-access, pa, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Panama: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/pa_panama.md).

## Plain summary

In Panama a guarantees judge must generally authorise a home search and any interception of communications. For data that telecommunications companies must keep about their users, the law is weaker: the public prosecutor can demand it by a reasoned resolution, and a judge reviews it only afterwards. Telecommunications companies and some other network operators must keep user and connection data for six months. It is not clear from the text whether a hosting service like ours counts as one of those operators. The biggest caveat is that the procedure code was read in its 2008 original, so later amendments are not confirmed.

## Constitutional protection of the home and of communications

Art. 26: the domicile is inviolable; no one may enter without the owner's consent "except by warrant of a competent authority and for a specific purpose, or to assist the victims of a crime or disaster"; labour, social security and health officials may make inspections. Art. 29: correspondence and private documents may be searched or seized only "by warrant of a competent authority", and "all private communications are inviolable and may not be intercepted or recorded unless authorized by judicial warrant". Art. 42 on personal data was not re-read today (English text on Constitute, constitution as amended to 2004).

## Search and seizure in the home

Código Procesal Penal, Ley 63 de 2008 (Gaceta Oficial text of 2008 on Justia, read today): the search of an inhabited place is authorised by the Juez de Garantías on the prosecutor's reasoned request, between 06:00 and 22:00 unless the occupant consents or the case is extremely serious and urgent; the occupant may consent in writing (art. 293). The request must identify the place, the purpose and the grounds (art. 296). No authorisation is needed to prevent a crime, answer a call for help or in flagrante delicto, and the prosecutor may order a search where evidence may be lost; these are submitted to later judicial control (art. 298). Seized computers and stored data are examined under the prosecutor's responsibility, with the accused and defender summoned (art. 314).

## Access to data held by a service provider

- Private documents and correspondence: prior judicial authorisation (CPP art. 310).
- Retained user and traffic data: Ley 51 de 2009 art. 11 obliges the covered companies to supply the Ministerio Público or the judicial authority with the data in their systems needed to investigate crimes. Art. 12: the data "requested by the Public Ministry ... shall be requested ... by reasoned resolution, based on the principle of proportionality and exceptionality, which shall be subject to the later control or review of the judicial authority" (primary, 2009 gazette text).
- Covered entities (art. 1): mobile, fixed and trunk telephony concessionaires, distributors, authorised agents and resellers, internet cafes, infoplazas "and communication networks that provide and/or market the service in or from the Republic of Panama". Hosting is not named.

## Interception and real-time collection

CPP art. 311: interception or recording of communications, "cyber communications", satellite tracking and electronic surveillance requires authorisation of the Juez de Garantías on the prosecutor's request, is exceptional, and may not exceed twenty days unless extended. Those who intercept owe secrecy. No statutory duty on providers to build interception capability was found.

## Data retention duties

Ley 51 de 2009 arts. 2-3 and 6: covered companies must keep data identifying the user and the origin, destination, date, time, duration and type of communications, device identifiers and cell location; for internet access, the user's name and address, date and time of connection and IP address. The duty ends six months after the data was generated, extendable by six months on judicial request for specific data. Art. 7: retention never extends to content.

## Intelligence and national security access

Not established; the instruments governing the national security council were not read.

## Secrecy, notice and transparency

Retained data is confidential (Ley 51 art. 10). No provider gag rule, notice duty or transparency-report rule was found beyond the accused's right to attend the examination of seized data (CPP art. 314).

## Compelled decryption and assistance

None found. Covered companies must designate specialised staff to handle written requests (Ley 51 art. 14).

## Cross-border requests

Panama is a Party to the Budapest Convention (Council of Europe list, archived 14 August 2026). No CLOUD Act agreement was found.

## What MineDefender must build

- Intake check with two valid forms: an order of a Juez de Garantías (CPP arts. 310-311), or, if we are a covered company, a written reasoned resolution of the Ministerio Público (Ley 51 art. 12); record the later judicial review.
- Decide with counsel whether an instance in Panama is a "communication network that provides the service" under Ley 51 art. 1. If it is, the six-month retention duty conflicts with "we keep nothing unless you ask" and argues against deploying there; if it is not, no retention duty was found.
- Per-request audit record, transparency counters, and customer notification where no secrecy applies.
- A designated contact for written requests (Ley 51 art. 14) if covered.
- Holding only connection metadata limits what can be demanded, but that metadata is exactly what prosecutors can reach without a prior judge under Ley 51.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Panama.** If you use our hosted service in Panama, the authorities generally need a judge's authorisation to obtain private documents or to intercept communications. For user and connection data held by telecommunications companies, the public prosecutor may demand it by a written, reasoned resolution that a judge reviews afterwards; this rule may apply to us. We will check every demand and tell you about it where the law allows.

**Your data in your home in Panama.** Your home is inviolable under the Constitution. The authorities generally need a judge's authorisation to search it. The law allows entry without one to prevent a crime, to answer a call for help, when someone is caught in the act, or on a prosecutor's order where evidence may be lost, with a judge reviewing afterwards.

## Open points and uncertainty

- The procedure code was read as published in 2008; amendments since then are unverified (the judiciary's 2020 consolidated copy returned 403).
- Unverified: whether Ley 51 de 2009 is still in force unamended; whether hosting providers are covered; national security council powers; cybercrime legislation implementing the Budapest Convention; reports of unlawful wiretapping by state bodies (not opened today).
