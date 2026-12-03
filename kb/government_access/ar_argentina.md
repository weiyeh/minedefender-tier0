---
type: GovernmentAccessLaw
title: "Argentina: government access to data"
description: "The Constitution makes the home, letters and private papers inviolable and federal procedure requires a judge's reasoned order for home searches, data seizure, interception and communication records; the 2004 traffic-data retention law was held unconstitutional."
jurisdiction: "Argentina"
code: ar
region: Americas
constitutional_home_protection: "yes (Constitution art. 18)"
constitutional_communications_secrecy: "yes (Constitution art. 18, letters and private papers; art. 19 private actions; art. 43 habeas data)"
home_search_authority: "judge: Código Procesal Penal de la Nación (Ley 23.984) art. 224; Código Procesal Penal Federal (Ley 27.063) arts. 139, 140, 144"
home_search_warrantless_exceptions: "fire, explosion, flood or similar danger; intruders seen entering; hot pursuit of a suspect; cries for help or of a crime in progress; kidnap victim in imminent danger (CPPN art. 227; CPPF art. 142)"
provider_content_authority: "judge: CPPF art. 151 (seizure of data); CPPN arts. 231, 236; Ley 25.520 art. 5"
provider_metadata_authority: "judge: CPPN art. 236 second paragraph; Ley 27.078 art. 5 (prosecutor in kidnapping cases with judicial validation in 24 hours, CPPN art. 236 third paragraph)"
provider_subscriber_data_authority: "unknown: no provision read that sets who may demand subscriber data from a non-telecom service"
hosted_service_in_scope: "likely: CPPF art. 151 reaches any computer system or data storage medium; the telecom duties in Ley 19.798 arts. 45 bis-ter bind 'prestadores de servicios de telecomunicaciones' only"
interception_authority: "judge: Ley 19.798 art. 18; Ley 27.078 art. 5; CPPN art. 236; CPPF art. 150; Ley 25.520 art. 18 for intelligence"
interception_capability_duty: "yes: telecommunications service providers (Ley 19.798 art. 45 bis, text still shown as in force)"
data_retention_mandate: "struck-down (Ley 19.798 art. 45 ter, ten years, added by Ley 25.873; held unconstitutional by the Supreme Court in Halabi, 2009, per Freedom House)"
intelligence_access_without_court: "no: Ley 25.520 arts. 5 and 18 require judicial authorisation for interception; but see DNU 941/2025"
gag_order: "unknown: intelligence interception proceedings are 'reservadas' (Ley 25.520 art. 19); no provider gag provision read"
notice_to_person: "unknown (search order is notified to the occupant, CPPN art. 228; no after-the-fact notice rule read for data)"
compelled_decryption: "unknown (none found)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2024 says security services monitor journalists online and criticises 'cyberpatrolling' rules for lack of oversight; civil society (CELS, per Buenos Aires Times) calls the intelligence decree DNU 941/2025 unconstitutional"
confidence: medium
read_depth: mixed
sources: ["https://servicios.infoleg.gob.ar/infolegInternet/anexos/0-4999/804/norma.htm", "https://servicios.infoleg.gob.ar/infolegInternet/anexos/0-4999/383/texact.htm", "https://servicios.infoleg.gob.ar/infolegInternet/anexos/235000-239999/239340/texact.htm", "https://servicios.infoleg.gob.ar/infolegInternet/anexos/30000-34999/31922/texact.htm", "https://servicios.infoleg.gob.ar/infolegInternet/anexos/70000-74999/70496/texact.htm", "https://servicios.infoleg.gob.ar/infolegInternet/anexos/235000-239999/239771/texact.htm", "https://freedomhouse.org/country/argentina/freedom-net/2024", "https://batimes.com.ar/news/argentina/milei-decree-reshapes-argentinas-intelligence-apparatus-rekindling-overreach-fears.phtml", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, ar, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Argentina: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ar_argentina.md).

This note is an engineering summary, not legal advice. Federal texts were read in
Spanish on Infoleg; translations are mine. Argentina is federal: each province has its
own criminal procedure code, none of which was read.

## Plain summary

In Argentina a judge's reasoned order is generally needed before the state can take your
data from a company that stores it, intercept communications, or obtain communication
records. The home is protected by the Constitution and a search needs a judge's order,
with a short list of emergencies in which police may enter without one. A law that would
have forced telecom companies to keep traffic data for ten years was held
unconstitutional. The biggest caveats are that two federal procedure codes apply in
different parts of the country, provincial rules were not checked, and the intelligence
service's powers were widened by decree at the start of 2026.

## Constitutional protection of the home and of communications

Primary text, Constitución Nacional. Art. 18: "El domicilio es inviolable, como también
la correspondencia epistolar y los papeles privados; y una ley determinará en qué casos y
con qué justificativos podrá procederse a su allanamiento y ocupación." Art. 19 reserves
private actions from the authority of magistrates. Art. 43 provides amparo and habeas
data. The Constitution leaves to statute who authorises a search; the statutes require a
judge.

## Search and seizure in the home

Two federal codes coexist. The older Código Procesal Penal de la Nación (Ley 23.984)
and the newer Código Procesal Penal Federal (Ley 27.063), which is being brought into
force district by district (rollout status not verified today).

- CPPN art. 224: the judge orders the search "por auto fundado" where there is reason to
  presume things linked to the offence are there. Art. 225: inhabited places only between
  sunrise and sunset, unless the occupant consents or the case is extremely grave and
  urgent. Art. 227: police may enter without an order in the five emergencies listed in
  the frontmatter. Art. 228: the order is notified to the occupant.
- CPPF art. 140: a home search is ordered by the judge and "no podrá ser suplido por el
  consentimiento de quien habita el lugar"; daytime unless there is danger in delay.
  Art. 142 repeats the emergency list. Arts. 143-144 set what the prosecutor must show
  and what the order must contain.
- Computers. CPPF art. 151 ("Incautación de datos"): the judge, at a party's request and
  by reasoned order, may order the search of a computer system or data storage medium to
  seize components, copy or preserve data; unrelated components are returned and copies
  destroyed. The CPPN has no equivalent article; seizure runs under art. 231.

## Access to data held by a service provider

- Stored content and records. Ley 25.520 art. 5 (primary): communications and "cualquier
  tipo de información, archivos, registros y/o documentos privados" are inviolable
  throughout Argentina "excepto cuando mediare orden o dispensa judicial". CPPF art. 151
  applies to any system or storage medium, so a hosting company is reachable by a judge's
  order.
- Traffic data. Ley 27.078 (Argentina Digital) art. 5 protects correspondence carried by
  ICT "y de los datos de tráfico asociados"; interception, recording and analysis only at
  the request of a competent judge. CPPN art. 236, second paragraph: the judge may order
  the obtaining of existing records of the accused's communications. In kidnapping cases
  with danger in delay the prosecutor may act, subject to judicial validation within 24
  hours (third paragraph).
- Subscriber data. No rule read today says who may demand it from an online service.
- Preservation orders. None read in the federal codes; the Budapest Convention, to which
  Argentina is a party, requires them (implementation not verified).
- Scope. The telecom-specific duties bind "prestadores de servicios de
  telecomunicaciones" (Ley 19.798 arts. 45 bis-ter). A hosted service is not obviously
  one, but it is within the general judicial powers above.

## Interception and real-time collection

Ley 19.798 art. 18: telecommunications correspondence is inviolable; "su interceptación
solo procederá a requerimiento de juez competente". CPPN art. 236 and CPPF art. 150
require a reasoned judicial order; the CPPF caps it at 30 days, renewable. Ley 19.798
art. 45 bis (added by Ley 25.873) obliges every telecommunications provider to have the
human and technical resources to capture and divert communications for remote
observation, at its own cost. Infoleg still prints arts. 45 bis-quater without a repeal
note, although the Supreme Court ruling below concerned Ley 25.873.

## Data retention duties

Ley 19.798 art. 45 ter required telecommunications providers to keep subscriber data and
traffic records for ten years. Secondary (Freedom on the Net 2024, citing "Halabi,
Ernesto c/ PEN"): in 2009 the Supreme Court upheld a ruling that this legislation
violated privacy rights. The judgment itself was not read today. No retention duty on
hosting or online services was found.

## Intelligence and national security access

Ley 25.520 art. 18 (primary): when intelligence activity needs interception or capture
of private communications, the intelligence secretariat "deberá solicitar la pertinente
autorización judicial", in writing and naming the numbers or addresses. Art. 19: a
federal criminal judge decides and the proceedings are reserved; art. 20: unused
material is destroyed. The law was amended by Decreto 614/2024 and by Decreto 941/2025
(Boletín Oficial 2 January 2026), whose art. 2 bis makes all intelligence activity
"encubierto" and whose amended art. 4 allows compulsory powers for counter-intelligence.
Reported (Buenos Aires Times and other press, via search today): the decree lets agents
apprehend people and civil society groups asked Congress to reject it; its
parliamentary fate was not established. Oversight is by a bicameral congressional
commission (secondary).

## Secrecy, notice and transparency

No provision was read that forbids a provider to tell its customer about a criminal
court order, and none that requires the state to notify the person afterwards.
Intelligence interception files are reserved (Ley 25.520 art. 19). Nothing read forbids
transparency reports.

## Compelled decryption and assistance

No key-disclosure duty and no encryption licensing rule was found. Art. 18 of the
Constitution protects against compelled self-incrimination.

## Cross-border requests

Argentina is listed as having ratified the Budapest Convention (secondary: Wikipedia
list as of May 2026; the accession law, Ley 27.411, was not read). Second Additional
Protocol status not confirmed. No CLOUD Act agreement (US Department of Justice page
lists the United Kingdom and Australia only).

## What MineDefender must build

- Intake that requires a written, reasoned order signed by a judge before releasing any
  stored record or metadata (Ley 25.520 art. 5; CPPF art. 151; Ley 27.078 art. 5).
- A narrow exception path for a prosecutor's order in kidnapping cases, which must be
  validated by a judge within 24 hours; record whether validation arrived (CPPN art. 236).
- A check of which code and which court issued the order, since federal and provincial
  rules differ (provincial codes not reviewed).
- Per-request audit record; customer notification by default, with a hold queue where
  the court orders secrecy (no statutory gag was found, so a hold needs the order itself).
- Transparency counters.
- No retention duty applies to us on the texts read, so "we keep nothing unless you ask"
  can stand; never deleting except on the customer's request is not contradicted.
- No interception interface: the capability duty binds telecommunications providers
  (Ley 19.798 art. 45 bis). Confirm we do not need a telecom licence for a hosted service.
- Minimisation helps: a judge can order only what the system holds (CPPF art. 151).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Argentina.** We generally hand over your records only on a
written, reasoned order from an Argentine judge. In kidnapping cases a prosecutor may
order communication records urgently, and a judge must confirm it within 24 hours. We
will tell you about a request unless a court forbids it. We are not aware of a law that
makes us keep your data for the government.

**Your data in your home in Argentina.** The Constitution makes your home and private
papers inviolable. Officials generally need a judge's order to enter and to search or
copy a device. Police may enter without one only in emergencies such as fire, a cry for
help, or pursuit of a suspect. Rules in your province may differ in detail. We hold no
copy of data kept only on your own box.

## Open points and uncertainty

- Unverified: the Halabi judgment text and whether arts. 45 bis-quater of Ley 19.798 and
  Decreto 1563/2004 have any remaining effect.
- Unverified: which districts apply the CPPF today; provincial procedure codes.
- Unverified: congressional treatment of Decreto 941/2025 and its full text beyond the
  amended articles read in Ley 25.520.
- Unverified: who may demand subscriber data; preservation orders; Ley 27.411 and any
  reservations; Second Additional Protocol status.
- Not read: the rules of the judicial interception office (DAJuDeCO) under the Supreme
  Court; Ministry of Security Resolution 428/2024 on cyberpatrolling.
