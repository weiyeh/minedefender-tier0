---
type: GovernmentAccessLaw
title: "Mexico: government access to data"
description: "Constitution art. 16 requires a judicial order to search a home and a federal judge's authorisation to intervene private communications; prosecutors obtain provider data through a control judge, with an emergency route in which the prosecutor orders first and the judge ratifies within 48 hours."
jurisdiction: "Mexico"
code: mx
region: Americas
constitutional_home_protection: "yes (Constitution art. 16, paras. 1 and 11)"
constitutional_communications_secrecy: "yes (Constitution art. 16, paras. 12-13 and 17)"
home_search_authority: "judge: Constitution art. 16; Código Nacional de Procedimientos Penales (CNPP) arts. 252, 282-283"
home_search_warrantless_exceptions: "repelling a real, current or imminent aggression endangering life, integrity or liberty; consent of a person entitled to give it, reported to the court within five days (CNPP art. 290)"
provider_content_authority: "judge: federal control judge, CNPP art. 291 (intervention and 'extracción de información', including data in remote platforms)"
provider_metadata_authority: "mixed: control judge on the prosecutor's request (CNPP art. 303); in listed emergencies the prosecutor orders directly and the judge ratifies within 48 hours"
provider_subscriber_data_authority: "mixed: same route as retained data (CNPP art. 303; telecom law art. 183 II a)); intelligence law art. 12 III allows requests to private entities with no judge named"
hosted_service_in_scope: "likely: CNPP art. 303 and the 2025 telecom law art. 182 name 'proveedores de servicios de aplicaciones y contenidos'; the retention duty (art. 183) binds only concessionaires and authorised operators"
interception_authority: "judge: exclusively the federal judiciary (Constitution art. 16; CNPP art. 291; Ley de Seguridad Nacional art. 34; Ley de la Guardia Nacional art. 90)"
interception_capability_duty: "yes: concessionaires, permit holders and 'other holders of the media or systems susceptible to intervention' must have the technical capacity (CNPP art. 301)"
data_retention_mandate: "yes: 24 months (12 online plus 12 archived), telecom concessionaires and authorised operators (Ley en Materia de Telecomunicaciones y Radiodifusión 2025, art. 183 II)"
intelligence_access_without_court: "yes: the security ministry may ask private entities to interconnect or send registry information to the intelligence platform (Ley del Sistema Nacional de Investigación e Inteligencia, art. 12 III); interception itself needs a federal judge"
gag_order: "unknown: secrecy duty on those who take part in an intervention (CNPP art. 302); no general provider gag provision was read"
notice_to_person: "unknown (no after-the-fact notice provision found in the articles read)"
compelled_decryption: "unknown (no key-disclosure provision found in the CNPP or the telecom law; providers must 'collaborate efficiently', CNPP art. 301)"
budapest_convention: invited
cloud_act_agreement: no
practice_gap: "reported: extensive use of Pegasus spyware and 2025 laws widening surveillance 'without adequate safeguards' (Freedom House, Freedom on the Net 2025)"
confidence: medium
read_depth: mixed
sources: ["https://web.archive.org/web/20261117063544id_/https://www.diputados.gob.mx/LeyesBiblio/pdf/CPEUM.pdf", "https://web.archive.org/web/20261110073614id_/https://www.diputados.gob.mx/LeyesBiblio/pdf/CNPP.pdf", "https://web.archive.org/web/20261004051755id_/https://www.diputados.gob.mx/LeyesBiblio/pdf/LMTR.pdf", "https://web.archive.org/web/20261016054901id_/https://www.diputados.gob.mx/LeyesBiblio/pdf/LSN.pdf", "https://web.archive.org/web/20261002130217id_/https://www.diputados.gob.mx/LeyesBiblio/pdf/LGN.pdf", "https://web.archive.org/web/20260918144959id_/https://www.diputados.gob.mx/LeyesBiblio/pdf/LSNIIMSP.pdf", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers", "https://freedomhouse.org/country/mexico/freedom-net/2025", "https://www.eff.org/node/91578?language=es"]
saved_text: [docs/government_access/mx/mx_cnpp_es.pdf, docs/government_access/mx/mx_ley-telecomunicaciones-2025_es.pdf, docs/government_access/mx/mx_ley-sistema-inteligencia-2025_es.pdf]
tags: [government-access, mx, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Mexico: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/mx_mexico.md).

## Plain summary

In Mexico a home may be searched only on a judge's order, and private communications may be intervened only with the authorisation of a federal judge. A prosecutor who wants records held by a provider must generally ask a control judge, but in listed emergencies (danger to life, kidnapping, extortion, organised crime) the prosecutor may order the provider directly and seek the judge's ratification within 48 hours. Telecommunications operators must keep communications metadata for 24 months; that duty does not on its face reach a hosting service like ours. A 2025 intelligence law lets the security ministry ask private bodies to connect their registries to a central intelligence platform, and no judge is named in that provision. The biggest caveat is practice: credible reports describe unlawful spyware use and weak oversight.

## Constitutional protection of the home and of communications

Constitution art. 16 (text with last reform of 7 October 2026, read today): nobody may be disturbed in their person, family, home, papers or possessions except by a written, reasoned order of the competent authority; everyone has the right to protection of personal data; a search order ("orden de cateo") may be issued "only by the judicial authority", at the prosecutor's request, naming the place, persons and objects; "Las comunicaciones privadas son inviolables"; and "exclusivamente la autoridad judicial federal" may authorise the intervention of any private communication, never in electoral, tax, commercial, civil, labour or administrative matters or between a detainee and counsel. Administrative authorities may make home visits only to check health and police regulations and tax books, under the formalities for searches.

## Search and seizure in the home

CNPP (text with last reform of 28 November 2025, read today): acts of investigation that affect constitutional rights, including search orders and intervention of communications, need prior authorisation of the control judge (art. 252). The prosecutor requests the search order, stating the place, persons, objects and supporting indications (art. 282). Entry without a judicial order is justified only to repel a real, current or imminent aggression endangering life, integrity or liberty, or with the consent of a person entitled to give it, which must be reported to the court within five days and ratified (art. 290). Extraction of information from "any device ... including that stored in platforms or remote data centres linked to them" needs judicial authorisation (art. 291, para. 4).

## Access to data held by a service provider

- Stored content and identification data: federal control judge, on the request of the head of the prosecution service or delegate, resolved within six hours (CNPP art. 291) (primary).
- Retained data and real-time geolocation: the prosecutor asks the control judge to require "telecommunications concessionaires, authorised operators or providers of application and content services" to hand over the data (CNPP art. 303) (primary). Exceptionally, when life or physical integrity is in danger or in cases of unlawful deprivation of liberty, kidnapping, extortion or organised crime, the prosecutor "shall order directly" and must inform the control judge within 48 hours for ratification; unratified information cannot be used in the proceedings (art. 303).
- Preservation: the prosecutor may require immediate preservation of data in networks, systems or computer equipment for up to 90 days (art. 303).
- The 2025 telecom law (Ley en Materia de Telecomunicaciones y Radiodifusión, DOF 16 July 2025) art. 182 obliges concessionaires "and, where applicable, authorised operators and providers of application and content services" to comply with every written, reasoned order of the competent authority; art. 183 III requires delivery of retained data within 24 hours (primary).
- The National Guard may request, in writing and under the prosecutor's direction "in the terms of art. 16 of the Constitution", the information held by telecom companies and real-time geolocation for crime prevention (Ley de la Guardia Nacional 2025, art. 9 XXVI) (primary). The provision does not itself name a judge for that request.

Whether a pure hosting service is a "provider of application and content services" is not defined in the articles read; treat it as likely in scope.

## Interception and real-time collection

Only a federal control judge may authorise intervention, for up to six months including extensions (CNPP arts. 291-292). The intelligence centre must obtain judicial authorisation for national security interceptions (Ley de Seguridad Nacional art. 34), and "companies that provide communication services of any type" must give all facilities (art. 46). The National Guard needs judicial authorisation (Ley de la Guardia Nacional art. 90). CNPP art. 301 requires concessionaires, permit holders "and other holders of the media or systems susceptible to intervention" to collaborate and to "have the indispensable technical capacity" to operate an intervention order, under criminal sanction.

## Data retention duties

Telecom law art. 183 II: concessionaires and authorised operators designated by the regulator must keep a record of communications (subscriber name and address, type of communication, origin and destination, date, time and duration, device identifiers, geographic position) for twelve months in systems allowing real-time delivery and a further twelve months in storage (primary). The duty is tied to lines using numbering and does not name hosting providers. The Supreme Court's Second Chamber rejected a challenge to the equivalent mandate in the former 2014 law in 2016 (secondary: EFF, 6 May 2016); no ruling on the 2025 text was found.

## Intelligence and national security access

Interception for national security needs a federal judge (Ley de Seguridad Nacional arts. 34-35, 49). The Ley del Sistema Nacional de Investigación e Inteligencia en Materia de Seguridad Pública (DOF 16 July 2025) art. 12 III empowers the security ministry to ask public bodies "and, where applicable, private entities" to allow interconnection of the intelligence platform to their systems and to send information from any administrative registry, including telephone, financial, health, telecommunications, business and commercial registries; for private persons the interconnection must be "for a determined time and purpose" (primary). No judicial authorisation is mentioned in that paragraph. No independent oversight body was identified in the text read.

## Secrecy, notice and transparency

Those who take part in an intervention owe secrecy about its content (CNPP art. 302). No provision was found requiring notice to the person afterwards, and none forbidding aggregate transparency reports; both are unverified.

## Compelled decryption and assistance

No key-disclosure provision was found in the CNPP or the telecom law. Assistance is framed as a general duty to collaborate (CNPP art. 301; Ley de Seguridad Nacional art. 46; telecom law art. 182).

## Cross-border requests

Mexico is listed by the Council of Europe as invited to accede to the Budapest Convention, not as a Party (archived list of 14 August 2026). No CLOUD Act agreement was found. The security ministry may send requests and sign transnational intelligence cooperation agreements (intelligence law art. 12 IV).

## What MineDefender must build

- Intake check: a demand for hosted records must be a written, reasoned order; for retained-type data it should come from a control judge or, in the art. 303 emergency cases, directly from the head of the prosecution service or delegate, in which case record the 48-hour ratification and ask for it.
- Preservation workflow for prosecutor requests of up to 90 days (CNPP art. 303); this freezes data and never deletes it.
- A 24-hour response path, because retained data must be delivered within 24 hours where the provider is covered (telecom law art. 183 III).
- A separate, escalated path for "interconnection" or bulk registry requests under intelligence law art. 12 III: these are requests ("solicitar"), must state time and purpose, and should go to counsel before any answer.
- Per-request audit record, transparency counters, and customer notification unless a specific order forbids it.
- Retention conflict: the 24-month mandate binds concessionaires and authorised operators, not hosting services on the text read. Confirm with counsel that an instance needs no concession or authorisation; if it did, the mandate would conflict with "we keep nothing unless you ask".
- Capability duty: CNPP art. 301 is broad ("other holders of systems susceptible to intervention"); we hold no communications content, which limits what an intervention order could reach.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Mexico.** If you use our hosted service in Mexico, prosecutors can generally obtain your records from us only through an order of a judge. In urgent cases defined by law, such as danger to a person's life, kidnapping, extortion or organised crime, a senior prosecutor may order us to hand over records at once and must then ask a judge to confirm the order within 48 hours. Security authorities may also ask private companies for registry information under a 2025 intelligence law; we will not answer such a request without checking its legal basis. We will tell you about a demand for your data unless the law or the order forbids it.

**Your data in your home in Mexico.** Records kept on your own device at home are protected by article 16 of the Constitution. The authorities generally need a judge's search order to enter your home and examine your devices. The law allows entry without an order only to stop an attack that endangers someone's life, integrity or liberty, or with the consent of a person entitled to give it. Reports by independent organisations say that unlawful surveillance has occurred in Mexico.

## Open points and uncertainty

- The legislative texts were read from Internet Archive copies of the Chamber of Deputies PDFs (snapshots of September to November 2026) because the official site did not respond today.
- Unverified: whether a hosting service is a "proveedor de servicios de aplicaciones y contenidos" or needs an authorisation under the 2025 telecom law; the definition was not located.
- Unverified: any Supreme Court ruling on arts. 182-183 of the 2025 telecom law or on the 2025 intelligence and National Guard laws; the holding of amparo en revisión 964/2015 on judicial control of access to retained data (secondary description only).
- Not read: Ley Federal contra la Delincuencia Organizada; state-level procedure (the CNPP is national, but state prosecutors and judges apply it); federal criminal code offences on unlawful interception; the mobile user registry rules.
- Notice to the affected person and provider gag rules were not found and are marked unknown.
