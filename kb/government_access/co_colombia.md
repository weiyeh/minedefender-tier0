---
type: GovernmentAccessLaw
title: "Colombia: government access to data"
description: "The Constitution requires a written judicial order to search a home or intercept communications, but the procedure code lets the prosecutor order searches, interception and data recovery with review by a judge afterwards; intelligence bodies may demand communication history from telecom operators without a court."
jurisdiction: "Colombia"
code: co
region: Americas
constitutional_home_protection: "yes (Constitution art. 28; art. 250 lets the Fiscalía carry out searches subject to later judicial control)"
constitutional_communications_secrecy: "yes (Constitution art. 15)"
home_search_authority: "prosecutor: Ley 906 de 2004 (Código de Procedimiento Penal) arts. 219-222, with judicial review afterwards (art. 237)"
home_search_warrantless_exceptions: "flagrancy (art. 229); express consent, no reasonable expectation of privacy (open field, plain view, abandoned), emergencies such as fire, explosion, flood or imminent risk to a minor (art. 230)"
provider_content_authority: "prosecutor: Ley 906 de 2004 art. 236 (recovery of information, including servers), with judicial review within 24 hours of the police report (art. 237)"
provider_metadata_authority: "mixed: prosecutor with later judicial review (Ley 906 de 2004 arts. 236, 244); intelligence bodies on written request to telecom operators (Ley 1621 de 2013 art. 44)"
provider_subscriber_data_authority: "mixed: prosecutor (Ley 906 de 2004 art. 244, confidential databases); intelligence directors for telecom operators (Ley 1621 de 2013 art. 44)"
hosted_service_in_scope: "likely: art. 236 reaches 'servidores' and any physical or virtual storage; Ley 1621 art. 44 and Decreto 1704 de 2012 bind telecommunications operators and network and service providers only"
interception_authority: "prosecutor: Ley 906 de 2004 art. 235, with judicial review afterwards (art. 237) and prior judicial control of extensions"
interception_capability_duty: "yes: telecommunications operators (Ley 1621 de 2013 art. 44 parágrafo 1; Decreto 1704 de 2012 art. 2 per Freedom House)"
data_retention_mandate: "yes: subscriber data for five years, telecommunications network and service providers (Decreto 1704 de 2012, per Freedom House; decree text not read)"
intelligence_access_without_court: "yes: spectrum monitoring is declared not to be interception (Ley 1621 de 2013 art. 17) and operators must supply communication history, subscriber identifiers and cell location on request (art. 44)"
gag_order: "yes: persons taking part in interception must keep it reserved (Ley 906 de 2004 art. 235); information under Ley 1621 art. 44 is reserved"
notice_to_person: "unknown (after charges, the accused is summoned to the legality hearing, art. 237 parágrafo; no general notice rule read)"
compelled_decryption: "unknown (none found)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2024 describes extralegal surveillance of journalists, activists and opposition leaders by intelligence, army and police as 'an ongoing scandal', and an Inter-American Court finding that the spectrum-monitoring power is overly vague"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Colombia_2015?lang=es", "http://www.secretariasenado.gov.co/senado/basedoc/ley_0906_2004_pr005.html", "http://www.secretariasenado.gov.co/senado/basedoc/ley_1621_2013.html", "http://www.secretariasenado.gov.co/senado/basedoc/ley_1621_2013_pr001.html", "https://freedomhouse.org/country/colombia/freedom-net/2024", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, co, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Colombia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/co_colombia.md).

This note is an engineering summary, not legal advice. The Constitution was read on
Constitute and the statutes in Spanish on the Senate secretariat's site; translations
are mine. The government's own legislation sites failed TLS verification today.

## Plain summary

In Colombia the public prosecutor, not a judge, signs the order to search a home, to
intercept communications, or to recover data from devices and servers. A judge then
reviews what was done, usually within a day or so. So the hosted copy can be taken on a
prosecutor's written order, and a judge checks it afterwards. Your home is protected by
the Constitution, but the same prosecutor-first system applies, and police may enter
without any order in flagrancy, emergencies or with your consent. Intelligence services
have a separate channel to telecommunications operators that needs no court. Credible
reports describe repeated illegal surveillance by state bodies.

## Constitutional protection of the home and of communications

Primary text (Constitute). Art. 15: the right to personal and family privacy and to
know, update and rectify data held about oneself; "La correspondencia y demás formas de
comunicación privada son inviolables. Sólo pueden ser interceptadas o registradas
mediante orden judicial, en los casos y con las formalidades que establezca la ley."
Art. 28: no one's home may be searched except "en virtud de mandamiento escrito de
autoridad judicial competente". Art. 250 directs the Fiscalía General to carry out
"registros, allanamientos, incautaciones e interceptaciones", which is why a
prosecutor's order counts; the rest of that clause, on judicial control, was not
captured in today's extract.

## Search and seizure in the home

Primary text, Ley 906 de 2004.

- Art. 219: the prosecutor directing the investigation "podrá ordenar el registro y
  allanamiento" of a building, carried out by judicial police.
- Arts. 220-221: only on reasonably founded grounds, backed at least by a police
  report, sworn statement or physical evidence.
- Art. 222: the order must specify the places; indiscriminate orders are forbidden.
- Art. 229: in flagrancy the judicial police may search the suspect's premises.
- Art. 230: no written order is needed with express and free consent, where there is no
  reasonable expectation of privacy, or in emergencies; the prosecutor must then submit
  the search to later judicial control.
- Art. 237: within 24 hours of receiving the police report the prosecutor appears
  before the juez de control de garantías, who rules on validity.
- Computers. Art. 236: where the prosecutor has reasonably founded grounds to infer
  that the suspect is transmitting or handling data over telecommunications networks,
  he orders the judicial police to retain or recover the information, terminals,
  devices "o servidores" and any physical or virtual storage. The search rules apply by
  analogy, and equipment is returned once the information is captured.

## Access to data held by a service provider

There is no separate production-order regime in the texts read. A hosting company is
reached through art. 236 (servers and virtual storage) and art. 244: a selective search
of databases involving confidential information about the suspect needs the prior
authorisation of the prosecutor, applies the search rules, and is reviewed by the
control judge within 36 hours of completion. Content, metadata and subscriber data are
not distinguished: all follow the prosecutor's order plus later judicial review. No
preservation-order provision was read (Colombia is a Budapest party, implementation not
verified). Telecom-specific duties bind "operadores de servicios de telecomunicaciones"
(Ley 1621 art. 44) and, per Freedom House, network and service providers under Decreto
1704 de 2012; a hosted service like Tier 0 is not obviously either.

## Interception and real-time collection

Art. 235: "El fiscal podrá ordenar" interception of communications on any network, in
writing and with reasons, for up to six months. An extension must go to the control
judge beforehand. Those taking part must keep it reserved; the defence lawyer's
communications may never be intercepted. The art. 237 hearing applies. Ley 1621 art. 44
parágrafo 1 makes telecommunications operators report network changes affecting
interception and make interception equipment available. Secondary (Freedom on the Net
2024): Decreto 1704 de 2012 art. 2 requires providers to create access points for
capturing traffic, usable with the Attorney General's authorisation.

## Data retention duties

Secondary (Freedom on the Net 2024): service providers must retain subscriber data for
five years for criminal investigation and intelligence purposes, under Decreto 1704 de
2012. The decree was not read today. Ley 1621 art. 44 (primary) limits intelligence
requests for communication history to a period of five years, which presupposes that
operators hold it. No retention duty on hosting or online services was found.

## Intelligence and national security access

Primary text, Ley Estatutaria 1621 de 2013. Art. 17: intelligence activity includes
monitoring of the electromagnetic spectrum, and "El monitoreo no constituye
interceptación de comunicaciones"; interception of private conversations and data
communications must follow art. 15 of the Constitution and the procedure code, within
judicial proceedings only. Art. 44: operators must supply, on written request from an
agency director in an authorised operation, subscribers' communication history,
technical identification data and cell location. No court is involved. Art. 18 and
following set internal inspectors and a congressional follow-up commission.

## Secrecy, notice and transparency

Reserve duties are in art. 235 of the Code and art. 44 of Ley 1621. No rule was read
that requires telling the person afterwards, other than summoning an already-charged
person to the legality hearing (art. 237 parágrafo). Nothing read forbids aggregate
transparency reports.

## Compelled decryption and assistance

No key-disclosure or encryption-licensing provision was found in the texts read.

## Cross-border requests

Colombia is listed as having ratified the Budapest Convention (secondary: Wikipedia list
as of May 2026); Second Additional Protocol status not confirmed. No CLOUD Act agreement
(US Department of Justice page).

## What MineDefender must build

- Intake that accepts a written, reasoned order signed by the investigating prosecutor
  (arts. 236, 244) and records the case reference, since no judge signs beforehand.
- A follow-up step: ask for, and file, the outcome of the legality hearing held after
  execution (art. 237), and challenge handovers that were never legalised.
- Refusal path for intelligence requests: Ley 1621 art. 44 binds telecommunications
  operators; confirm with counsel that a hosted service is outside it before deploying.
- Per-request audit record; customer notification where no reserve applies, with a
  hold queue for orders under reserve (art. 235).
- Transparency counters split by prosecutor orders and intelligence requests.
- No retention duty was found for us, so "we keep nothing unless you ask" and deletion
  only on the customer's request both stand on the texts read; confirm that Decreto 1704
  does not reach hosted services.
- Minimisation matters more here than elsewhere, because the first check on a demand is
  the prosecutor's own judgment.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Colombia.** In Colombia a public prosecutor can order us
to hand over data without first asking a judge. A judge generally reviews the measure
afterwards. We will check that any order is written, reasoned and signed by the
prosecutor in charge, and we will tell you unless the law requires us to keep it
confidential.

**Your data in your home in Colombia.** The Constitution protects your home, but a
prosecutor may order a search and seizure of devices, with a judge reviewing it
afterwards. Police may enter without an order if they catch a crime in progress, in an
emergency, or with your free consent. We hold no copy of data kept only on your own box.

## Open points and uncertainty

- Unverified: the text of Decreto 1704 de 2012 (now in Decreto 1078 de 2015), who it
  binds and the five-year period; taken from Freedom House.
- Unverified: the full wording of Constitution art. 250 on judicial control within 36
  hours, and Constitutional Court rulings conditioning arts. 235, 236 and 244.
- Unverified: whether a hosted service is a telecommunications "operador" or
  "proveedor" under Ley 1341 de 2009; preservation orders; notice to the person.
- Not read: the Police Code (Ley 1801 de 2016) entry powers; any 2025-2026 intelligence
  reform.
