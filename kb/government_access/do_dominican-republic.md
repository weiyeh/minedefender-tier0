---
type: GovernmentAccessLaw
title: "Dominican Republic: government access to data"
description: "Constitution art. 44 makes the home and communications inviolable save by judicial order; the 2025 Criminal Procedure Code requires a judge's order for home searches, seizure and interception, while a 2007 cybercrime law gives prosecutors preservation and disclosure powers and obliges service providers to keep traffic data for at least 90 days."
jurisdiction: "Dominican Republic"
code: do
region: Americas
constitutional_home_protection: "yes (Constitution art. 44(1))"
constitutional_communications_secrecy: "yes (Constitution art. 44(3))"
home_search_authority: "judge: Código Procesal Penal (Ley 97-25) arts. 184, 186"
home_search_warrantless_exceptions: "to prevent an offence, in answer to a call for help, or in pursuit of a suspect who entered the premises (CPP art. 185); flagrante delicto (Constitution art. 44(1))"
provider_content_authority: "judge: CPP arts. 192, 196; Constitution art. 44(3)"
provider_metadata_authority: "mixed: Ley 53-07 art. 54 lists Ministerio Público powers to order disclosure by service providers 'after complying with' the procedure code; whether a judge is needed for traffic data was not confirmed"
provider_subscriber_data_authority: "mixed: Ley 53-07 art. 54 (Ministerio Público may order service providers to disclose user data); judicial control not confirmed"
hosted_service_in_scope: "likely: Ley 53-07 art. 56 speaks of 'proveedores de servicio' generally and art. 54 of any 'natural or legal person'; the statutory definition was not read"
interception_authority: "judge: CPP art. 196 (90 days, renewable once; successively up to four years for organised crime)"
interception_capability_duty: "unknown: not found in the texts read"
data_retention_mandate: "yes: minimum 90 days, service providers (Ley 53-07 art. 56); the implementing regulation (INDOTEL Res. 086-11) was reportedly struck down by the Constitutional Court"
intelligence_access_without_court: "unknown: intelligence legislation was not read"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown (Ley 53-07 art. 54 powers were read only in summary)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Dominican_Republic_2015?lang=en", "https://drlawyer.com/espanol/leyes/ley-97-25-organica-que-instituye-el-codigo-procesal-penal-de-la-republica-dominicana/", "https://www.wipo.int/wipolex/edocs/lexdocs/laws/es/do/do017es.pdf", "https://eldia.com.do/el-tc-rechaza-disposicion-del-indotel/", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: []
tags: [government-access, do, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Dominican Republic: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/do_dominican-republic.md).

## Plain summary

In the Dominican Republic the Constitution protects the home and all private communications, in any format, and generally requires a judge's order to enter, seize or intercept. A new Criminal Procedure Code (Ley 97-25, promulgated in December 2025) keeps that rule for home searches, seizures and interception. A 2007 law on high-technology crimes gives the public prosecutor additional powers to order the preservation and disclosure of data, and obliges service providers to keep traffic and connection data for at least 90 days. The biggest caveat is that we could not confirm whether a judge must approve a prosecutor's demand for metadata, or whether the 90-day duty reaches a hosting service like ours.

## Constitutional protection of the home and of communications

Art. 44(1): the home and all private premises are inviolable "except in ordered cases, in accordance with the law, by the appropriate judicial authority or in cases of flagrante delicto". Art. 44(3): private correspondence, documents or messages "in physical, digital, electronic, or all other formats" may only be taken, intercepted or searched "by order of an appropriate judicial authority"; the secrecy of communications is inviolable "unless by authorities authorized by a judge or appropriate authority". Art. 44(2) protects personal data (English text on Constitute, 2015 version; a 2024 constitutional revision was not compared).

## Search and seizure in the home

Código Procesal Penal, Ley 97-25 (text read on a law-library site; promulgated 7 December 2025 according to a search-result summary of a Diario Libre report, not opened; it repeals Ley 76-02 and Ley 10-15, art. 469): a private premises "can only be searched, at the request of the Public Ministry, by a search order issued by reasoned judicial resolution" (art. 184). A search without judicial authorisation is allowed "to prevent the commission of an offence, in answer to a call for help or when pursuing a suspect who entered" the premises (art. 185). The order names the judge, the place, the executing authority and the precise reason (art. 186). Seizure orders are issued by the judge (art. 192); a person holding relevant objects or documents must hand them over on request, failing which they are seized (art. 190).

## Access to data held by a service provider

- Content and private documents: judicial order (Constitution art. 44(3); CPP arts. 192, 195-196).
- Ley 53-07 on high-technology crimes (WIPO Lex copy, read through an automated extract today): art. 54 gives the Ministerio Público, after complying with the procedure code, powers including to order "a natural or legal person to preserve and maintain the integrity of an information system" for up to 90 days, renewable; to order delivery of information; to order service providers to disclose user data; and real-time interception under the procedure code. Art. 53 requires authorities to act quickly to preserve data.
- We did not read art. 54 in full and cannot say which of its powers need a prior judicial order.

## Interception and real-time collection

CPP art. 196: judicial authorisation is required for "the interception, capture, tracking and recording of communications, text messages, data, images or sounds transmitted through public or private telecommunications networks". The measure is exceptional, lasts 90 days, is renewable once, and in organised crime cases may be renewed successively up to four years. No capability duty on providers was found.

## Data retention duties

Ley 53-07 art. 56: service providers must keep traffic, connection and access data "for a minimum period of ninety (90) days", with details left to an INDOTEL regulation. That regulation (Resolución 086-11) was declared unconstitutional by the Constitutional Court for violating the secrecy of communications, according to El Día (secondary; the judgment was not read, and its effect on art. 56 itself is unverified).

## Intelligence and national security access

Not established. A 2024 intelligence law is known to exist but was not read; its status is unverified.

## Secrecy, notice and transparency

No provider gag rule, notice duty or transparency rule was found in the articles read.

## Compelled decryption and assistance

Not established; Ley 53-07 art. 54 was read only in summary.

## Cross-border requests

The Dominican Republic is a Party to the Budapest Convention (Council of Europe list, archived 14 August 2026). No CLOUD Act agreement was found.

## What MineDefender must build

- Intake check: a search, seizure or interception demand must be a reasoned judicial resolution (CPP arts. 184, 192, 196); a Ministerio Público order under Ley 53-07 art. 54 goes to counsel to confirm whether a judge's order must accompany it.
- A preservation workflow for prosecutor orders of up to 90 days, renewable (Ley 53-07 art. 54); preservation never deletes.
- Retention conflict: Ley 53-07 art. 56 requires "service providers" to keep traffic and connection data for at least 90 days. If it applies to a hosting instance, it conflicts with "we keep nothing unless you ask" and must be resolved with counsel before deployment.
- Per-request audit record, transparency counters and customer notification unless an order forbids it.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in the Dominican Republic.** If you use our hosted service in the Dominican Republic, the Constitution generally requires a judge's order before the authorities can take or intercept your private documents and communications. The public prosecutor also has powers under the law on high-technology crimes to order us to preserve data and to disclose information about users. We will check the legal basis of every demand and tell you about it unless we are forbidden to.

**Your data in your home in the Dominican Republic.** Your home is inviolable under the Constitution. The authorities generally need a judge's search order to enter it. The law allows entry without an order to prevent an offence, to answer a call for help, when pursuing a suspect who has gone inside, or when someone is caught in the act.

## Open points and uncertainty

- Ley 97-25 was read on a private law-library site, not the Gaceta Oficial; its date of entry into force by district rests on a press report.
- Ley 53-07 was read through an automated extract of the WIPO Lex PDF; the wording of art. 54, the definition of "service provider", and whether Ley 53-07 was amended or partly repealed by the 2025 Penal Code (Ley 74-25) are unverified.
- Unverified: the Constitutional Court judgment on Resolución 086-11; intelligence legislation; the 2024 constitutional text; gag and notice rules.
