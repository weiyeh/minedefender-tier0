---
type: GovernmentAccessLaw
title: "Brazil: government access to data"
description: "The Constitution makes the home inviolable except by daytime court order, flagrante delicto, disaster or rescue; a judge must order disclosure of logs and stored content held by a provider, while police and prosecutors may requisition basic registration data without a judge."
jurisdiction: "Brazil"
code: br
region: Americas
constitutional_home_protection: "yes (Constitution art. 5, XI)"
constitutional_communications_secrecy: "yes (Constitution art. 5, XII; privacy art. 5, X; personal data art. 5, LXXIX)"
home_search_authority: "judge: Constitution art. 5, XI; Código de Processo Penal arts. 240-245"
home_search_warrantless_exceptions: "resident's consent; flagrante delicto; disaster; to give help (Constitution art. 5, XI)"
provider_content_authority: "judge: Lei 12.965/2014 (Marco Civil) art. 7, II-III and art. 10 §2"
provider_metadata_authority: "judge: Lei 12.965/2014 art. 10 §1, art. 13 §5, art. 15 §3, art. 22"
provider_subscriber_data_authority: "mixed: police chief or prosecutor without a judge for name, parentage and address (Lei 12.850/2013 art. 15; CPP art. 13-A); administrative authorities with express legal competence (Lei 12.965/2014 art. 10 §3; Decreto 8.771/2016 art. 11)"
hosted_service_in_scope: "yes: a hosted service is a 'provedor de aplicações de internet' (Lei 12.965/2014 art. 5, VII and art. 15), whether or not it is a telecom licensee"
interception_authority: "judge: Lei 9.296/1996 arts. 1, 3 and 5"
interception_capability_duty: "unknown: Lei 9.296/1996 art. 7 lets police requisition services and technicians from public-service concessionaires; no build duty found for application providers"
data_retention_mandate: "yes: connection logs 1 year (autonomous system administrators), application access logs 6 months (commercial application providers) (Lei 12.965/2014 arts. 13 and 15); call records 5 years (telephone concessionaires, Lei 12.850/2013 art. 17)"
intelligence_access_without_court: "unknown: Lei 9.883/1999 was fetched but its powers were not read closely; no statutory intelligence interception power was found"
gag_order: "yes: providers must keep preservation requests secret (Lei 12.965/2014 art. 13 §4); the judge may impose segredo de justiça (art. 23); interception runs under segredo de justiça (Lei 9.296/1996 arts. 1 and 8)"
notice_to_person: "unknown (no general notification duty found in the texts read)"
compelled_decryption: "unknown (no key-disclosure provision found; STF cases ADI 5527 and ADPF 403 on encrypted messaging reported still pending)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2024 describes a history of improper surveillance and a federal police inquiry into location tracking by the intelligence agency ABIN that 'appeared to lack necessary judicial approval'"
confidence: medium
read_depth: mixed
sources: ["https://www2.camara.leg.br/legin/fed/consti/1988/constituicao-1988-5-outubro-1988-322142-normaatualizada-pl.html", "https://www2.camara.leg.br/legin/fed/lei/2014/lei-12965-23-abril-2014-778630-normaatualizada-pl.html", "https://www2.camara.leg.br/legin/fed/lei/1996/lei-9296-24-julho-1996-349049-normaatualizada-pl.html", "https://www2.camara.leg.br/legin/fed/lei/2013/lei-12850-2-agosto-2013-776714-normaatualizada-pl.html", "https://www2.camara.leg.br/legin/fed/declei/1940-1949/decreto-lei-3689-3-outubro-1941-322206-normaatualizada-pe.html", "https://legis.senado.leg.br/norma/414662/publicacao/15632848", "https://freedomhouse.org/country/brazil/freedom-net/2024", "https://freedomhouse.org/country/brazil/freedom-net/2025", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, br, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Brazil: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/br_brazil.md).

This note is an engineering summary, not legal advice. Provisions were read in the
Portuguese consolidated texts published by the Chamber of Deputies and the Senate; the
Planalto site refused automated access today. Translations are mine.

## Plain summary

In Brazil a company that hosts data may be made to hand over a customer's logs or stored
content only by a judge's order. Police and prosecutors may, without a judge, demand
basic registration data: name, parentage and address. Police may ask a provider to
preserve logs, in secret, while they seek the judge's order. The home is protected by the
Constitution: entry needs the resident's consent or a judge's order carried out by day,
except in flagrante delicto, disaster or to give help. The biggest caveat for the hosted
copy is that Brazilian law obliges a commercial online service to keep its own access
logs (time of use and IP address) for six months, and credible reports describe unlawful
surveillance by state bodies in the past.

## Constitutional protection of the home and of communications

Primary text, Constitution of 1988, art. 5:

- X: intimacy, private life, honour and image are inviolable.
- XI: "a casa é asilo inviolável do indivíduo"; no one may enter without the resident's
  consent, except in flagrante delicto or disaster, or to give help, or, during the day,
  by judicial determination.
- XII: secrecy of correspondence and of telegraphic, data and telephone communications is
  inviolable, except, "in the latter case", by court order in the situations and manner
  the law sets, for criminal investigation or criminal procedure.
- LXXIX (added by Constitutional Amendment 115 of 2022): the right to protection of
  personal data, including in digital media.
- LXXII: habeas data.

## Search and seizure in the home

Primary text, Código de Processo Penal (Decreto-Lei 3.689/1941). Art. 240 §1 allows a
home search when "fundadas razões" justify it. Art. 241 requires a warrant (mandado)
unless the authority carries out the search in person; read with art. 5, XI of the
Constitution, only a judge can order entry against the resident's will. Art. 243 requires
the warrant to identify the house and the resident and to state the reason and purpose.
Art. 245 requires searches by day unless the resident consents to night, and the warrant
must be shown and read. Exceptions come from the Constitution: consent, flagrante
delicto, disaster, rescue. No article specific to computers was found in the CPP; devices
are seized as things under art. 240, and access to their contents is treated by courts as
needing a judicial order (case law not read today, see open points).

## Access to data held by a service provider

Primary text, Lei 12.965/2014 (Marco Civil da Internet):

- Scope. Art. 5, VII defines "aplicações de internet" as any set of functionalities
  reachable through a terminal connected to the internet. A hosted service like Tier 0 is
  an application provider. Art. 11 applies Brazilian law whenever collection, storage or
  processing happens in Brazil, and to foreign companies offering service to the
  Brazilian public (§2).
- Logs. Art. 10 §1: the provider is obliged to disclose connection logs and application
  access logs, alone or linked to personal data, only "mediante ordem judicial". Arts. 13
  §5 and 15 §3 repeat that disclosure must be preceded by judicial authorisation. Art. 22
  lets an interested party ask the judge in civil or criminal proceedings, showing
  well-founded indications of an unlawful act, a reasoned justification of usefulness and
  the period concerned.
- Stored content. Art. 7, III: stored private communications are inviolable and secret
  "salvo por ordem judicial"; art. 10 §2 says the same for content.
- Subscriber data. Art. 10 §3 leaves open access to registration data (personal
  qualification, parentage, address) by administrative authorities with legal competence.
  Decreto 8.771/2016 art. 11 requires them to state the legal basis and reasons, bars
  generic collective requests (§3), and says a provider that does not collect such data
  "deverá informar tal fato" and is released from supplying it (§1). Lei 12.850/2013
  art. 15 gives the police chief and the prosecutor access, without judicial
  authorisation, "apenas" to name, parentage and address held by, among others,
  "provedores de internet". CPP art. 13-A gives the same power for listed crimes
  (kidnapping, trafficking in persons), with a 24-hour deadline.
- Preservation. Arts. 13 §2 and 15 §2: police, an administrative authority or the
  prosecutor may ask any provider to preserve logs; they then have 60 days to file for
  the judicial order (art. 13 §3).
- Penalties. Lei 12.850/2013 art. 21: refusing or omitting data requisitioned by judge,
  prosecutor or police chief is a crime (6 months to 2 years). Marco Civil art. 12 allows
  fines up to 10 percent of the group's revenue in Brazil.

MineDefender's customer records are personal data stored by an application provider; the
texts read point to a judicial order for anything beyond registration data.

## Interception and real-time collection

Primary text, Lei 9.296/1996. Art. 1: interception of telephone communications and of
the flow of communications in computer and telematic systems depends on an order of the
competent judge, under segredo de justiça. Art. 2 excludes it where there are no
reasonable indications of authorship, where proof is available by other means, or for
offences punished at most by detention. Art. 5: 15 days, renewable. Art. 7: police may
requisition services and specialised technicians from public-service concessionaires.
Art. 10: interception without judicial authorisation is a crime (2 to 4 years). CPP
art. 13-B allows, with judicial authorisation, requisition of location signals from
telecommunications or telematics companies in trafficking cases.

## Data retention duties

Primary text, Marco Civil:

- Art. 13: the autonomous system administrator providing connection must keep connection
  logs for 1 year. This binds access providers, not us.
- Art. 14: connection providers may not keep application access logs.
- Art. 15: an application provider that is a legal entity acting "de forma organizada,
  profissionalmente e com fins econômicos" must keep application access logs for 6
  months. Art. 5, VIII defines these as date and time of use of the application from a
  given IP address. This binds a commercial Tier 0 instance.
- Art. 15 §1: a judge may order other application providers to keep logs for specific
  facts and a set period.
- Decreto 8.771/2016 art. 13 §2: providers must retain the least possible personal data
  and logs, to be deleted when the purpose is reached or the legal period ends.

Lei 12.850/2013 art. 17 obliges fixed and mobile telephone concessionaires to keep call
origin and destination records for 5 years. No court ruling striking these down was
found.

## Intelligence and national security access

Lei 9.883/1999 creates the Brazilian Intelligence System and the agency ABIN. I fetched
it but did not establish its powers article by article; no provision giving ABIN a power
to intercept or to compel providers was found in the texts read, and Lei 9.296/1996
confines interception to criminal investigation by judicial order. Marked unknown.

## Secrecy, notice and transparency

A provider must keep a preservation request secret (Marco Civil art. 13 §4, applied to
application providers by art. 15 §2). The judge may order segredo de justiça over log
requests (art. 23). Interception is conducted in separate, sealed files (Lei 9.296/1996
art. 8). No general duty to notify the person afterwards was found. Decreto 8.771/2016
art. 12 obliges federal bodies to publish yearly statistics on registration-data
requests; nothing read forbids a provider publishing aggregate counts.

## Compelled decryption and assistance

No provision obliging a provider or a person to hand over keys was found, and none on
licensing of encryption. Reported, secondary (AASP and Conjur, via search today): the
Supreme Court cases ADI 5527 and ADPF 403, on whether messaging services can be blocked
or forced to break encryption, had two rapporteur votes against such duties in 2020 and
were described as still pending in May 2025.

## Cross-border requests

Brazil is listed as having ratified the Budapest Convention (secondary: Wikipedia list,
"as of May 2026"; the Council of Europe table answered 403). Its status under the Second
Additional Protocol was not confirmed. The US Department of Justice CLOUD Act page lists
agreements with the United Kingdom and Australia only. Marco Civil art. 11 §2 claims
jurisdiction over foreign providers serving the Brazilian public.

## What MineDefender must build

- Legal-process intake that accepts logs or stored records only against a judge's order
  and checks it states the period covered (Marco Civil arts. 10 §1, 15 §3, 22).
- A separate lane for registration-data requisitions from a police chief or prosecutor,
  limited to name, parentage and address, with the requester's legal basis recorded
  (Lei 12.850/2013 art. 15; Decreto 8.771/2016 art. 11).
- The reply "we do not collect this" where we hold no registration data, which releases
  us (Decreto 8.771/2016 art. 11 §1); minimising what the hosted copy holds therefore
  directly reduces what can be demanded.
- A preservation-hold function: freeze named logs on request, keep the request secret,
  release the hold if no judicial order arrives (Marco Civil art. 13 §§2-4, art. 15 §2).
- A delayed-notice queue: customer notification is held while secrecy applies and
  released when the court lifts it (arts. 13 §4 and 23).
- Conflict to flag: a commercial instance in Brazil must keep its own application access
  logs (time and IP of use) for 6 months (art. 15). This conflicts with "we keep nothing
  unless you ask" for server access logs, though not for the customer's network records.
  The owner should decide whether that is acceptable before deploying there.
- Second point to flag: Decreto 8.771/2016 art. 13 §2 expects logs and personal data to
  be deleted once their purpose ends. Customer records kept at the customer's request
  have a continuing purpose, so the owner rule (delete only on the customer's request)
  can stand, but counsel should confirm it for the mandatory access logs.
- Access controls on stored logs: individual accountability, two-factor authentication,
  an inventory of every access, encryption (Decreto 8.771/2016 art. 13).
- A per-request audit record and transparency counters (nothing read forbids them).
- No interception interface is required of us by the texts read (Lei 9.296/1996 art. 7
  addresses public-service concessionaires).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Brazil.** We generally hand over your records only when a
Brazilian judge orders it. Police and prosecutors may require basic registration details
(name, parentage, address) without a judge, and we will say so if we do not hold them.
Authorities may ask us to preserve data, and the law requires us to keep such a request
secret, so we may not be able to tell you at the time. Brazilian law also requires us to
keep a log of when and from which internet address our service was used, for six months.

**Your data in your home in Brazil.** Your home is protected by the Constitution.
Officials generally need your consent or a judge's order, carried out by day, to enter
and seize a device. The exceptions are a crime being committed at that moment, a
disaster, or giving help. We hold no copy of data kept only on your own box and cannot
hand it over.

## Open points and uncertainty

- Unverified: the Supreme Court decision in ADC 51 on direct requests to foreign
  providers under Marco Civil art. 11 (recollection only, not confirmed today).
- Unverified: current status of ADI 5527 and ADPF 403 after May 2025.
- Unverified: case law requiring a judicial order to read seized phones and computers.
- Unverified: ABIN's powers and the congressional oversight commission under Lei
  9.883/1999; Anatel resolutions on telecom metadata retention (mentioned by Freedom
  House, not read).
- Budapest Convention status rests on a secondary list; Second Additional Protocol
  status unknown.
- Whether storing a customer's own network metadata counts as "registros" or as stored
  private content was not settled; both need a judicial order on the texts read.
