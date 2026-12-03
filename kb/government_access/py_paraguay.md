---
type: GovernmentAccessLaw
title: "Paraguay: government access to data"
description: "The Constitution allows private premises to be entered and records or communications to be examined or seized only by judicial order, with flagrante delicto and emergencies as exceptions for entry; the e-commerce law is reported to make internet and data hosting providers store connection and traffic data for six months."
jurisdiction: "Paraguay"
code: py
region: Americas
constitutional_home_protection: "yes (Constitution art. 34)"
constitutional_communications_secrecy: "yes (Constitution art. 36; intimacy art. 33)"
home_search_authority: "judge: Código Procesal Penal (Ley 1286/98) art. 187"
home_search_warrantless_exceptions: "flagrante delicto, preventing its imminent commission, avoiding harm to person or property (Constitution art. 34); strangers seen entering with evident signs of crime, hot pursuit, voices announcing a crime or asking for help (CPP art. 188)"
provider_content_authority: "judge: Constitution art. 36; Código Procesal Penal arts. 198-200"
provider_metadata_authority: "judge: Constitution art. 36 ('records, regardless of the technique used')"
provider_subscriber_data_authority: "mixed: judge or prosecutor may require reports from any person or entity (Código Procesal Penal art. 228); limits under Constitution art. 36 not tested"
hosted_service_in_scope: "yes: Ley 4868/2013 is reported to name 'Proveedores del Servicio de Alojamiento de datos' (EFF); CPP arts. 193 and 228 bind anyone holding documents"
interception_authority: "judge: Código Procesal Penal art. 200"
interception_capability_duty: "unknown"
data_retention_mandate: "yes: six months of connection and traffic data, internet and hosting providers (Ley 4868/2013 art. 10, per EFF and TEDIC; statute text not read)"
intelligence_access_without_court: "unknown: Ley 5241/2014 not read"
gag_order: "unknown"
notice_to_person: "unknown (interception recordings are shown to the accused and defence before destruction, CPP art. 200)"
compelled_decryption: "unknown (none found)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported (no secondary source on practice was read today)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Paraguay_2011?lang=en", "https://www.bacn.gov.py/leyes-paraguayas/203/ley-n-1286-codigo-procesal-penal", "https://www.eff.org/deeplinks/2014/12/ley-de-retencion-de-datos-de-trafico-en-paraguay-la-pieza-clave-del-sistema-de", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, py, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Paraguay: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/py_paraguay.md).

This note is an engineering summary, not legal advice. The Constitution was read in
English on Constitute and the procedure code in Spanish on the Congress library site
(BACN); the e-commerce law's PDF could not be downloaded and is described from EFF.

## Plain summary

Paraguay's Constitution is strict on paper: records, correspondence and communications
of any kind may be examined, copied, intercepted or seized only by judicial order, and
private premises may be entered only with one, except in flagrante delicto or to prevent
harm. The procedure code repeats this: a judge's written, reasoned order for a search of
a home, and a judge's order to intercept communications. The important caveat for a
hosted service is a retention rule. The e-commerce law is reported to require internet
providers and data hosting providers to store connection and traffic data for six
months. That may apply to us and should be checked before deploying.

## Constitutional protection of the home and of communications

Primary text (Constitute translation). Art. 33: personal and family intimacy and
private life are inviolable. Art. 34: "Any private premise is inviolable. It may only be
[entered] or closed with a judicial order in accordance with the law", exceptionally
also "in the case of flagrante delicto or to prevent its imminent perpetration, or to
avoid damage to the person or to the property". Art. 36: records "regardless of the
technique used", correspondence, and "telephonic, telegraphic, cable graphic or any
other kind of communication ... may not be examined, reproduced, intercepted, or seized
except by a judicial order for cases specifically specified in the law", and only when
indispensable. Evidence obtained otherwise has no validity.

## Search and seizure in the home

Primary text, Código Procesal Penal (Ley 1286/98).

- Art. 187: a search of a private enclosure, dwelling or commercial, "requerirá siempre
  orden de allanamiento escrita y fundada del juez o tribunal".
- Art. 188: exceptions listed in the frontmatter.
- Art. 189: the warrant names the judge, the exact place, the authority designated, the
  precise reason and things sought; it lasts two weeks unless stated otherwise.
- Art. 193: whoever holds relevant objects or documents must present and deliver them
  when required, under the coercive measures applicable to a reluctant witness; if not
  delivered, seizure is ordered.
- No article specific to computers or stored data was found in the sections read.

## Access to data held by a service provider

- Records and stored communications: judicial order (Constitution art. 36; CPP art. 198
  for interception or seizure of correspondence "de cualquier otra clase").
- Art. 228: "El juez y el Ministerio Público podrán requerir informes a cualquier
  persona o entidad pública o privada." This is the route by which a prosecutor may ask
  a company for information without a judge; for records covered by art. 36 of the
  Constitution a judicial order should be insisted on.
- Preservation orders: none read. Paraguay is listed as a Budapest party.

## Interception and real-time collection

Art. 200: the judge may order, by reasoned resolution on pain of nullity, the
intervention of the accused's communications "cualquiera sea el medio técnico
utilizado". The result goes only to the judge who ordered it; unrelated recordings are
destroyed after the prosecutor, the accused and the defence have had access. "La
intervención de comunicaciones será excepcional."

## Data retention duties

Secondary (EFF, December 2014, quoting the statute): art. 10 of Ley 4868/2013 on
electronic commerce requires providers to "almacenar los datos de conexión y tráfico
generados por las comunicaciones establecidas durante la prestación de un servicio" for
six months, in order to help locate the terminal equipment used, and says data hosting
providers may not use stored data for other purposes. A search summary of TEDIC material
adds that the duty covers internet access providers and hosting providers. The same EFF
article reports a 2002 regulator (Conatel) resolution making telephone operators keep
call records for six months, and that a separate data retention bill was rejected by
Congress. The statute text was not read today.

## Intelligence and national security access

Unknown. Ley 5241/2014 creating the national intelligence system was not read.

## Secrecy, notice and transparency

No provider secrecy duty or notice rule was read, apart from art. 200 giving the accused
access to intercepted material before destruction. Nothing read forbids transparency
reports.

## Compelled decryption and assistance

Nothing found.

## Cross-border requests

Listed as having ratified the Budapest Convention (secondary: Wikipedia list as of May
2026); Second Additional Protocol status not confirmed. No CLOUD Act agreement (US
Department of Justice page).

## What MineDefender must build

- Intake that requires a judge's reasoned order for customer records or communications
  data (Constitution art. 36; CPP arts. 198, 200), and treats a prosecutor's request for
  a report under art. 228 as limited to information outside art. 36.
- Conflict to flag: if Ley 4868/2013 art. 10 binds a hosting provider as reported, an
  instance in Paraguay must store connection and traffic data for six months. That
  conflicts with "we keep nothing unless you ask". Have local counsel read the article
  and its regulation before deploying; do not deploy on the assumption that it does not
  apply.
- Per-request audit record; customer notification by default; transparency counters.
- Nothing read requires deletion on a timer, so deletion only on the customer's request
  is not contradicted.
- Minimisation still matters: art. 193 reaches only what we hold.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Paraguay.** The Constitution generally requires a judge's
order before your records or communications can be examined or seized, and we will ask
for one. A prosecutor may ask us for information in an investigation. Paraguayan law may
also require us to keep connection and traffic data about use of our service for six
months; we are confirming whether this applies to us.

**Your data in your home in Paraguay.** Officials generally need a judge's written,
reasoned order to enter and search your home. They may enter without one when a crime is
being committed or is about to be, in pursuit of a suspect, or when someone inside calls
for help. We hold no copy of data kept only on your own box.

## Open points and uncertainty

- Unverified: the text of Ley 4868/2013 art. 10 and its regulation, and whether it is
  still in force unchanged.
- Unverified: Ley 5241/2014 (intelligence), Ley 642/95 (telecommunications) and Conatel
  rules on interception and retention.
- Unverified: any procedure code amendments on digital evidence after Budapest
  accession; notice and secrecy rules.
- No secondary source on practice was read; "none-reported" means none found today.
