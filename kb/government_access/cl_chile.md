---
type: GovernmentAccessLaw
title: "Chile: government access to data"
description: "The Constitution protects the home and all private communication; a juez de garantía must authorise home searches, traffic data, content and interception, but the prosecutor may demand subscriber data and IP addresses from any service provider without a judge, in secret."
jurisdiction: "Chile"
code: cl
region: Americas
constitutional_home_protection: "yes (Constitution art. 19 No. 5)"
constitutional_communications_secrecy: "yes (Constitution art. 19 No. 5; private life and personal data art. 19 No. 4)"
home_search_authority: "judge: Código Procesal Penal arts. 9 and 205 (juez de garantía, at the prosecutor's request, when the occupant does not consent)"
home_search_warrantless_exceptions: "express consent of owner or person in charge (art. 205); calls for help or evident signs of a crime in progress or of evidence being destroyed (art. 206)"
provider_content_authority: "judge: Código Procesal Penal arts. 9, 217, 219"
provider_metadata_authority: "judge: Código Procesal Penal art. 218 ter, first paragraph"
provider_subscriber_data_authority: "prosecutor: Código Procesal Penal art. 218 ter (subscriber data and IP addresses, without judicial authorisation)"
hosted_service_in_scope: "yes: art. 218 bis and 218 ter address 'cualquier proveedor de servicios', and 218 ter any provider 'que ofrezca servicios en territorio chileno'"
interception_authority: "judge: Código Procesal Penal art. 222; Ley 19.974 arts. 25-28 for intelligence"
interception_capability_duty: "yes: telecommunications concessionaires and internet service providers must give the necessary facilities (Código Procesal Penal art. 222)"
data_retention_mandate: "yes: IP ranges and connection IP numbers for not less than one year, telecommunications concessionaires and internet service providers (Código Procesal Penal arts. 222 and 218 ter)"
intelligence_access_without_court: "no: Ley 19.974 arts. 25-26 require authorisation by a designated Supreme Court minister"
gag_order: "yes: providers must keep secret preservation requests (art. 218 bis), subscriber-data requests (art. 218 ter), interception (art. 222) and remote-search assistance (art. 225 quinquies)"
notice_to_person: "required-after (Código Procesal Penal art. 224, interception, when the investigation allows)"
compelled_decryption: "provider (Código Procesal Penal art. 225 quinquies: duty to collaborate and assist so seized content can be examined; no explicit key-disclosure rule)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2025 says the risk of surveillance can encourage self-censorship among journalists and cites Derechos Digitales on IMSI catchers"
confidence: medium
read_depth: primary
sources: ["https://www.leychile.cl/Consulta/obtxml?opt=7&idNorma=242302", "https://www.leychile.cl/Consulta/obtxml?opt=7&idNorma=176595", "https://www.leychile.cl/Consulta/obtxml?opt=7&idNorma=230999", "https://www.leychile.cl/Consulta/obtxml?opt=7&idNorma=1177743", "https://freedomhouse.org/country/chile/freedom-net/2025", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, cl, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Chile: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/cl_chile.md).

This note is an engineering summary, not legal advice. Provisions were read in Spanish
in the consolidated texts of the Biblioteca del Congreso Nacional (Ley Chile);
translations are mine.

## Plain summary

In Chile a judge must generally approve before the state can take your stored records or
traffic data from a company, or intercept communications. There is one clear exception:
the public prosecutor may, without a judge, require any service provider to hand over
subscriber details and the IP addresses a subscriber used, and the provider must keep
that request secret. The prosecutor may also order a provider to preserve data for up to
180 days, in secret, while a judge's order is sought. Your home may be searched with
your consent or a judge's authorisation, or without either when police hear calls for
help or see evident signs of a crime. Chile also obliges telecommunications and internet
service providers to keep connection IP records for at least a year; whether a hosting
service counts is not settled.

## Constitutional protection of the home and of communications

Primary text, Constitución Política, art. 19. No. 4: respect for and protection of
private life, and "la protección de sus datos personales". No. 5: "La inviolabilidad del
hogar y de toda forma de comunicación privada. El hogar sólo puede allanarse y las
comunicaciones y documentos privados interceptarse, abrirse o registrarse en los casos y
formas determinados por la ley". The Constitution does not itself name a judge; the
Código Procesal Penal does (art. 9: any step that restricts constitutional rights
"requerirá de autorización judicial previa").

## Search and seizure in the home

Primary text, Código Procesal Penal (Ley 19.696).

- Art. 205: entry and search of a closed place when the owner or person in charge
  expressly consents; if not, the prosecutor asks the judge for authorisation.
- Art. 206: police may enter without consent or order when calls for help or other
  evident signs indicate a crime is being committed inside, or there is an indication
  that objects or documents are being destroyed. They must report to the prosecutor at
  once and leave a copy of the record.
- Art. 207: searches between 06:00 and 22:00, with exceptions.
- Art. 217: objects and documents are seized on a judicial order if not handed over
  voluntarily; a third party holding them may be ordered to deliver them.
- Art. 225 bis to 225 quinquies: on a reasoned request the judge may authorise remote,
  covert access to a device or computer system, for 30 days, extendable to 60, for
  organised-crime type offences.

## Access to data held by a service provider

Primary text, Código Procesal Penal, as amended by Ley 21.459 (2022).

- Preservation. Art. 218 bis: the Ministerio Público may require "cualquier proveedor
  de servicio" to preserve specified data for 90 days, extendable once to 180, until the
  judicial authorisation for delivery is obtained. The company must collaborate and keep
  it secret.
- Traffic data. Art. 218 ter, first paragraph: with prior judicial authorisation, the
  prosecutor may require any service provider to deliver stored information on the
  traffic of calls, correspondence or internet data of its subscribers for the period in
  the order. Traffic data is defined as origin, destination, route, time, date, size and
  duration of a communication or the type of service.
- Subscriber data. Art. 218 ter, second paragraph: "sin autorización judicial", any
  provider offering services in Chilean territory must supply subscriber data and the IP
  addresses used. "Los proveedores de servicios deberán mantener el secreto de esta
  solicitud." Subscriber data means name, identification number, address, telephone and
  email, excluding traffic and content.
- Content. Art. 219: the judge may authorise any communications company to supply copies
  of communications; stored documents fall under arts. 9 and 217.

A hosted service is a "proveedor de servicios" for these articles. The records Tier 0
holds are closest to traffic data, so a judge's authorisation is needed for them.

## Interception and real-time collection

Art. 222: the juez de garantía, at the prosecutor's request, may order interception and
recording where there are well-founded suspicions based on specific facts of an offence
classed as a crimen and the investigation makes it indispensable; 60 days, renewable.
Telecommunications concessionaires and internet service providers "deberán dar
cumplimiento" and provide the necessary facilities; refusal is contempt (desacato), and
staff must keep it secret. Art. 225: results obtained outside the legal conditions may
not be used as evidence.

## Data retention duties

Art. 222: those providers must keep, at the prosecutor's disposal, an updated list of
their authorised IP ranges "y un registro, no inferior a un año, de los números IP de
las conexiones que realicen sus abonados", and must destroy it securely after the
maximum period. Art. 218 ter adds, for telecommunications concessionaires and
"proveedores de internet", one year of connection IP numbers with related traffic data
and customers' addresses. Ley 21.459, second transitional article, makes its art. 18
(the amendments to the Code) start six months after a regulation is published; I did not
confirm that the regulation exists, so the exact wording in force may be the older art.
222 text. No court ruling striking retention down was found.

## Intelligence and national security access

Primary text, Ley 19.974. Art. 24 lists special procedures: interception of
communications, intervention in computer systems and networks, electronic listening in
closed places, and entry and search of closed places without consent. Arts. 25-26:
the head of the service must ask in writing for judicial authorisation, decided by one
of two ministers designated by the full Supreme Court, within 48 hours. Art. 28: decided
without hearing the affected person; 90 days, renewable once. Arts. 36-37: external
control by the Comptroller General, the courts and a special commission of the Chamber
of Deputies, in secret.

## Secrecy, notice and transparency

Secrecy duties on providers are in arts. 218 bis, 218 ter, 222 and 225 quinquies.
Art. 224: the person affected by interception is notified afterwards "en cuanto el
objeto de la investigación lo permitiere". No equivalent notice rule was read for
subscriber or traffic data. Nothing read forbids aggregate transparency reports.

## Compelled decryption and assistance

Art. 225 quinquies: telecommunications, network-access and information-society service
providers, and those responsible for the system, must collaborate with police executing
a remote search and "facilitar la asistencia necesaria" so content can be examined. No
explicit duty to surrender keys and no encryption licensing rule was found.

## Cross-border requests

Chile is listed as having ratified the Budapest Convention (secondary: Wikipedia list as
of May 2026); Second Additional Protocol status not confirmed. No CLOUD Act agreement
(US Department of Justice page). Art. 218 ter reaches providers that offer services in
Chile, wherever established.

## What MineDefender must build

- Intake with two lanes: a judge's resolution for traffic data or stored records (arts.
  9, 217, 218 ter), and a prosecutor's request for subscriber data and IP addresses only
  (art. 218 ter, second paragraph).
- A preservation hold of 90 days, extendable once, that expires if no judicial order
  arrives by day 180 (art. 218 bis).
- A delayed-notice queue: all three request types carry a statutory secrecy duty, so the
  customer cannot be told at the time; release only on legal advice or court permission.
- Per-request audit record and aggregate transparency counters.
- Conflict to flag: if a hosted instance is treated as a "prestador de servicios de
  internet", it must keep connection IP records for at least a year and then destroy
  them (art. 222). That conflicts with "we keep nothing unless you ask", and the
  destruction duty would be a timed deletion of our own access logs. It concerns access
  logs, not the customer's stored records, which stay under the owner rule of deletion
  only on request. Obtain local advice before deploying.
- A named contact able to assist police executing a judicial remote-search order
  (art. 225 quinquies).
- Minimisation: holding no subscriber identity beyond an account email limits what the
  prosecutor can obtain without a judge.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Chile.** We generally hand over your stored records only
when a Chilean judge has authorised it. The public prosecutor may, without a judge,
require your account details and the internet addresses you used, and may order us to
preserve data for up to 180 days. The law requires us to keep these requests secret, so
we may be unable to tell you.

**Your data in your home in Chile.** The Constitution protects your home. Officials
generally need your consent or a judge's authorisation to enter and search. Police may
enter without either if they hear calls for help or see evident signs of a crime or of
evidence being destroyed. A judge may also authorise covert remote access to a device in
serious cases. We hold no copy of data kept only on your own box.

## Open points and uncertainty

- Unverified: whether the regulation required by Ley 21.459, second transitional
  article, has been published, and so whether arts. 218 bis, 218 ter and the amended 222
  are fully in force as printed.
- Unverified: whether a hosting or online service is a "prestador de servicios de
  internet" for the retention duty; the interception regulation (Decreto 142 of 2005)
  was not read.
- Unverified: Ley 21.663 (cybersecurity framework) duties and any 2025-2026 changes to
  Ley 19.974 beyond the consolidated text read.
- Budapest status rests on a secondary list. Freedom House's 2025 edition gives scores
  and an overview only.
