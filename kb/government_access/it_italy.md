---
type: GovernmentAccessLaw
title: "Italy: government access to data"
description: "The Constitution protects the home and communications subject to a reasoned act of the judicial authority; a public prosecutor (not only a judge) can order searches and seize data held by a provider, while retained traffic data need a judge and subscriber data only a prosecutor or the police."
jurisdiction: "Italy"
code: it
region: Europe
constitutional_home_protection: "yes (Constitution art. 14)"
constitutional_communications_secrecy: "yes (Constitution art. 15)"
home_search_authority: "prosecutor: Codice di procedura penale (c.p.p.) art. 247(2)-(3) (reasoned decree of the 'judicial authority', which in an investigation is the public prosecutor)"
home_search_warrantless_exceptions: "flagrante delicto or escape; executing an arrest or custody order with urgency (c.p.p. art. 352(1)-(2)); prosecutor validates within 48 hours (art. 352(4)); urgent police measures to secure data (art. 354(2))"
provider_content_authority: "prosecutor: c.p.p. arts. 253, 254-bis (seizure of data held by providers of IT, online or telecommunications services, by decree of the judicial authority)"
provider_metadata_authority: "judge: Codice privacy (d.lgs. 196/2003) art. 132(3) for retained traffic data; prosecutor in urgent cases with validation by the judge (art. 132(3-bis))"
provider_subscriber_data_authority: "mixed: prosecutor, or judicial police on their own initiative or by delegation (Codice privacy art. 132(3-bis.3))"
hosted_service_in_scope: "yes: c.p.p. art. 254-bis covers providers of 'servizi informatici, telematici o di telecomunicazioni' and the preservation orders in Codice privacy art. 132(3-bis.1), (4-ter) cover providers of telephone, IT or online services"
interception_authority: "judge: c.p.p. art. 267(1) (preliminary investigations judge on the prosecutor's request); prosecutor in urgent cases, validated by the judge within 48 hours (art. 267(2))"
interception_capability_duty: "yes: entities authorised to run public electronic communications networks and services (d.lgs. 259/2003 art. 57(1)-(2)); a ministerial decree may extend it to other service or application providers (art. 57(6)(b))"
data_retention_mandate: "yes: 24 months telephone traffic, 12 months internet traffic, 30 days unanswered calls, electronic communications providers (Codice privacy art. 132(1), (1-bis)); 72 months for terrorism and listed serious offences (Legge 167/2017 art. 24)"
intelligence_access_without_court: "yes: preventive interception by the intelligence services is authorised by the Prosecutor General at the Rome Court of Appeal, not by a judge (d.l. 144/2005 arts. 4, 4-bis)"
gag_order: "yes: a provider served with a preservation order must keep it secret for the period set by the authority (Codice privacy art. 132(4-quater))"
notice_to_person: "required-after (c.p.p. arts. 250(1), 253(4): copy of the search or seizure decree is handed over when executed; interception notice rules not read)"
compelled_decryption: "unknown (no provision found in the articles read)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported in the sources opened today (press reports on spyware use could not be verified; see open points)"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Italy_2020?lang=en", "https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:decreto.del.presidente.della.repubblica:1988-09-22;447~art247", "https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:decreto.del.presidente.della.repubblica:1988-09-22;447~art254bis", "https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:decreto.del.presidente.della.repubblica:1988-09-22;447~art267", "https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:decreto.del.presidente.della.repubblica:1988-09-22;447~art352", "https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:decreto.legislativo:2003-08-01;259~art57", "https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:legge:2017-11-20;167~art24", "https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:decreto.legge:2005-07-27;144~art4", "https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:legge:2007-08-03;124~art30"]
saved_text: []
tags: [government-access, it, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Italy: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/it_italy.md).

This is a working summary for engineering and drafting, not legal advice. Articles of the criminal procedure code and other acts were read today, one article at a time, in the consolidated Italian text on Normattiva (the state legislation database). Art. 132 of the privacy code was read in the Garante's coordinated text already saved at `docs/privacy_law/it/`, which shows amendments up to d.lgs. 215 of 30 December 2025. The EU rules that sit on top are in the [EU layer](eu_european-union.md).

## Plain summary

In Italy the Constitution requires a reasoned act of the "judicial authority" before a home is searched or communications are restricted, but during an investigation that authority is usually the public prosecutor, who is a magistrate and not a judge. A prosecutor's reasoned decree can therefore order the seizure of data we hold on our servers. Phone and internet traffic logs kept by telecom providers under the retention law need a judge's authorisation; identity data about a customer can be obtained by the prosecutor or the police directly. A box in the customer's home can generally be searched only under a prosecutor's reasoned decree, of which the customer gets a copy. The main caveats are that police may search without a decree when a crime is in progress or in urgent arrest cases, with the prosecutor validating afterwards, and that Italy has some of the longest telecom data retention periods in the EU.

## Constitutional protection of the home and of communications

Constitution (English translation on Constitute, primary). Art. 14: the home is inviolable; inspections, searches and seizures are admissible only in the cases and manner laid down by law in accordance with the guarantees for personal liberty, that is (art. 13) by reasoned order of the judicial authority; checks for public health and safety or for economic and tax purposes are governed by special laws. Art. 15: freedom and confidentiality of correspondence and of every other form of communication is inviolable; limitations "may only be imposed by judicial decision stating the reasons and in accordance with the guarantees provided by the law". There is no express data protection article in the text read. EU Charter rights apply: see the [EU layer](eu_european-union.md).

## Search and seizure in the home

Codice di procedura penale (c.p.p.), primary. A local search is ordered where there is well-founded reason to believe that things relating to the offence are in a given place (art. 247(1)). A search of a computer or online system, "even if protected by security measures", is ordered where there is well-founded reason to believe that data or traces relating to the offence are in it, using technical measures that preserve the original data and prevent alteration (art. 247(1-bis)). The search is ordered by reasoned decree, and the judicial authority may act in person or delegate judicial police officers (art. 247(2)-(3)). A copy of the decree is handed to the suspect, if present, and to whoever has the place at their disposal, with notice of the right to be assisted by a trusted person (art. 250(1)). A search of a dwelling may not start before 07:00 or after 20:00 unless the judicial authority orders otherwise in writing in urgent cases (art. 251). Things found are seized (art. 252); seizure itself is ordered by reasoned decree and a copy is given to the person concerned, if present (art. 253(1), (4)).

Without a decree: in flagrante delicto or on an escape, judicial police officers search a person or place where they have well-founded reason to believe that things or traces that could be erased or dispersed are there (art. 352(1)), and may likewise search computer systems, even protected ones (art. 352(1-bis)); the same applies when executing a custody order or arresting a suspect for listed serious offences if special urgency prevents a timely decree (art. 352(2)). The record goes to the prosecutor within 48 hours and the prosecutor decides on validation within the next 48 hours; the person may challenge it before a judge (art. 352(4), (4-bis)). Police may also take urgent measures to preserve data and copy it where possible (art. 354(2)).

## Access to data held by a service provider

- Stored data, including content: when the judicial authority orders seizure "at providers of IT, online or telecommunications services, of the data they hold, including traffic or location data", it may direct that the data be acquired by copy, and the provider is ordered to preserve the originals (c.p.p. art. 254-bis). The wording is not limited to licensed telecom operators, so a hosting service such as Tier 0 is covered. The authority is the prosecutor during the investigation (art. 253).
- Retained traffic data: within the retention period, where there are sufficient indications of an offence punishable by life or by a maximum of at least three years (or serious telephone threats or harassment), the data are acquired with prior authorisation given by the judge by reasoned decree, on the prosecutor's request (Codice privacy art. 132(3)). In urgent cases the prosecutor orders acquisition and informs the judge within 48 hours; the judge decides on validation within a further 48 hours (art. 132(3-bis)). Data obtained in breach cannot be used (art. 132(3-quater)).
- Subscriber data (identity, address, billing, service type, registration data, but not passwords) are outside that judicial procedure: the prosecutor, or the judicial police on their own initiative or by delegation, obtains them (art. 132(3-bis.2), (3-bis.3), inserted by d.lgs. 215/2025).
- Preservation: the prosecutor may order providers of telephone, IT or online services to preserve traffic data for up to 90 days, extendable to six months in total (art. 132(3-bis.1)). The Minister of the Interior, delegated heads of the specialist police units and the intelligence bodies may issue similar orders, also at the request of foreign investigating authorities; the prosecutor must be informed within 48 hours and validates (art. 132(4-ter), (4-quinquies)).
- Providers must set up internal procedures to answer lawful access requests (art. 132-bis).

Whether our connection records are "traffic data" under art. 132 (which sits in the title on electronic communications services) or ordinary data seizable by a prosecutor under art. 254-bis is not settled by the text; the safer assumption is that a prosecutor's decree suffices.

## Interception and real-time collection

Interception of the data flow of computer or online systems is allowed for the offences listed in art. 266 and for offences committed with information technology (c.p.p. art. 266-bis). The prosecutor asks the preliminary investigations judge, who authorises by reasoned decree where there are serious indications of an offence and interception is absolutely indispensable (art. 267(1)). In urgent cases the prosecutor orders it and tells the judge within 24 hours; the judge decides within 48 hours, failing which the results cannot be used (art. 267(2)). Operations last 15 days, renewable by the judge, generally up to 45 days in total (art. 267(3)). Capability duty: entities authorised to run public electronic communications networks and services must perform the services required by interception requests, and information requests from judicial authorities and national security agencies (Codice delle comunicazioni elettroniche, d.lgs. 259/2003, art. 57(1)-(2)); a ministerial decree identifies the obliged entities "also among service providers whose infrastructure allows access to the network or the distribution of content" and those who provide electronic communications services or applications over others' networks (art. 57(6)(b)).

## Data retention duties

Telephone traffic data are kept by the provider for 24 months and internet traffic data, never content, for 12 months, for the detection and prosecution of crime; unanswered calls for 30 days (Codice privacy art. 132(1), (1-bis)). For terrorism and the serious offences of c.p.p. arts. 51(3-quater) and 407(2)(a), the period is 72 months, "in derogation" from art. 132 (Legge 167/2017 art. 24, primary; art. 132(5-bis) preserves it). No judgment striking these rules down was found today; their compatibility with the CJEU case law in the [EU layer](eu_european-union.md) is contested in the literature. The duty binds providers of electronic communications; a hosting service that is not one is outside it.

## Intelligence and national security access

The President of the Council of Ministers may delegate the directors of the intelligence services (AISE, AISI) to request authorisation for preventive interception, including online and in private premises; authorisation is requested from the Prosecutor General at the Court of Appeal of Rome (d.l. 144/2005 art. 4(1)-(2)), given by reasoned decree for up to 40 days, renewable by 20 days, with records deposited and destroyed under that prosecutor's control (art. 4-bis). This is a magistrate but not a court. The services may also seek cooperation from public bodies and public-utility providers (Legge 124/2007 art. 13). Oversight: the parliamentary committee COPASIR, five deputies and five senators (Legge 124/2007 art. 30).

## Secrecy, notice and transparency

A provider served with a preservation order under art. 132(4-ter) must comply without delay and keep the order secret for the period indicated, on pain of the penalty for disclosure of official secrets (Codice privacy art. 132(4-quater)). The person searched receives a copy of the decree when it is executed (c.p.p. arts. 250(1), 253(4)). The rules on investigative secrecy (c.p.p. art. 329) and on notice after interception (art. 268) were not read today. No rule on transparency reports was found.

## Compelled decryption and assistance

No provision compelling a provider or an individual to hand over keys or passwords was found in the articles read. Searches may be carried out on systems "even if protected by security measures" (c.p.p. arts. 247(1-bis), 352(1-bis)), which authorises the authorities to overcome protection themselves. Unverified beyond that.

## Cross-border requests

Italy ratified the Budapest Convention by Legge 48 of 18 March 2008 (cited in the Garante's coordinated privacy code, primary for the existence of the ratification act; the Council of Europe table could not be opened). Second Additional Protocol status: unverified. There is no CLOUD Act agreement; EU-level talks with the United States were described as stalled in 2026 (secondary, via search). Art. 132(4-ter) lets preservation be ordered at the request of foreign investigating authorities. Italy's implementing measures for the e-Evidence Regulation appear to include d.lgs. 215/2025 (seen only as an amending reference in art. 132); see the [EU layer](eu_european-union.md).

## What MineDefender must build

- Legal-process intake that accepts, for stored records, a reasoned decree of the public prosecutor or a judge (c.p.p. arts. 253, 254-bis); for anything framed as retained traffic data, a judge's authorisation or a prosecutor's urgent decree later validated (Codice privacy art. 132(3), (3-bis)); for subscriber identity, a request from the prosecutor or judicial police (art. 132(3-bis.3)).
- Ability to deliver a verified copy of the data and to keep the originals intact (c.p.p. art. 254-bis).
- A preservation hold of 90 days, extendable to six months, including the option of making the data unavailable to us or third parties as ordered (art. 132(3-bis.1), (4-ter)); this fits the owner rule of never deleting on our own initiative.
- Written internal procedures for answering access requests (art. 132-bis) and a per-request audit record.
- A secrecy flag and delayed-notice queue for preservation orders (art. 132(4-quater)); notify the customer when the stated period ends or the authority permits.
- Transparency counters; no rule found either way.
- No retention conflict as long as we are not an electronic communications provider (art. 132(1)); confirm with Italian counsel that the hosted service is not treated as one, because the 12 to 72 month duties would conflict with "we keep nothing unless you ask".
- Watch the art. 57(6)(b) decree: it can name application providers as bound to interception services.
- Minimise what the hosted copy holds: a prosecutor can seize whatever we hold and can read.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Italy.** If you use our hosted service in Italy, we hold a copy of your connection records. Italian law lets a public prosecutor, by a written decree giving reasons, order us to hand over data we hold; a judge's authorisation is generally required only for traffic logs that telecom providers must keep. Prosecutors and police can ask us who an account belongs to without a judge, and can order us to freeze records for up to six months. We may be required to keep such an order secret for a time; we will tell you when we are allowed to.

**Your data in your home in Italy.** Records kept only on your LocalDefender box are in your home, which the Italian Constitution declares inviolable. The authorities generally need a prosecutor's or judge's written decree giving reasons to search it, and must give you a copy. Police may search without a decree when a crime is being committed or in urgent arrest cases, and a prosecutor must then validate the search within days. We hold nothing in this case and cannot hand anything over.

## Open points and uncertainty

- Art. 226 of the implementing provisions of the c.p.p. (police preventive interception) and c.p.p. arts. 266, 268, 329 were not read; d.l. 144/2005 arts. 4 and 4-bis were.
- A bill adding an art. 254-ter c.p.p. (judge's authorisation for seizing smartphones and their data) passed the Senate in April 2024 and was reported still pending in the Chamber (Senate bill record and Altalex, via search snippets); Normattiva shows no art. 254-ter today. If enacted it would change the authority for device and data seizure from prosecutor to judge.
- The content of d.lgs. 215/2025 and of the 2026 decrees implementing the e-Evidence package was not read.
- Budapest Convention deposit date and Second Additional Protocol status unverified (Council of Europe site returned 403).
- Compelled decryption: no rule found, not positively excluded.
- Reports of spyware use against journalists and activists (2025) and the COPASIR inquiry are recalled but could not be opened today; unverified.
- Whether Tier 0 could be designated under d.lgs. 259/2003 art. 57(6)(b) depends on a ministerial decree not read.
