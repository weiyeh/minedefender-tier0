---
type: GovernmentAccessLaw
title: "Luxembourg: government access to data"
description: "The Constitution makes the home and communications inviolable; an investigating judge can search any premises and seize stored data, including the hosted copy, and telecom-specific orders reach operators rather than a hosting service."
jurisdiction: "Luxembourg"
code: lu
region: Europe
constitutional_home_protection: "yes (Constitution art. 21)"
constitutional_communications_secrecy: "yes (Constitution art. 30; data protection art. 31; private life art. 20)"
home_search_authority: "judge: Code de procedure penale arts. 65 and 24-1 (investigating judge); police officer alone only in flagrante (art. 33)"
home_search_warrantless_exceptions: "flagrant crime or offence (arts. 31, 33); express written consent of the occupant in a preliminary enquiry (art. 47)"
provider_content_authority: "judge: CPP arts. 65-66 (search and seizure of stored data by the investigating judge); arts. 88-1 to 88-4 for communications"
provider_metadata_authority: "judge: CPP art. 67-1 (investigating judge, offences punishable by at least one year); art. 24-1(2) on the prosecutor's request without opening a full investigation"
provider_subscriber_data_authority: "mixed: CPP art. 48-27 (prosecutor or investigating judge by reasoned written decision; police with prior oral consent in extreme urgency)"
hosted_service_in_scope: "likely: seizure of stored data (art. 66) and quick preservation (art. 48-25) apply to any holder; arts. 67-1 and 48-27 name telecommunications operators and service providers only"
interception_authority: "judge: CPP arts. 88-1, 88-2 (investigating judge; renewal beyond one month approved by the president of the chambre du conseil of the Court of Appeal)"
interception_capability_duty: "unknown: art. 88-4(1) obliges postal and telecommunications operators to execute orders without delay and keep a register; no build duty was read"
data_retention_mandate: "yes: 6 months, providers of electronic communications services and network operators (loi modifiee du 30 mai 2005, arts. 5 and 9); reform bill 8148 still in committee"
intelligence_access_without_court: "yes: the State Intelligence Service may monitor communications and obtain traffic data on an order of the ministerial Committee with the assent of a commission of three senior judges; the minister alone in urgency (loi du 5 juillet 2016, art. 7)"
gag_order: "yes: anyone who learns of or assists a measure must keep it secret, punished under Code penal art. 458 (CPP arts. 67-1(2), 48-27(2); 2016 act art. 7)"
notice_to_person: "required-after (CPP art. 67-1(3): within 12 months, with exceptions; art. 88-4(6): at the last indictment or closure)"
compelled_decryption: "provider (CPP arts. 66(4) and 88-4(1): any person with special knowledge, except the person under investigation)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: primary
sources: ["https://data.legilux.public.lu/filestore/eli/etat/leg/constitution/1868/10/17/n1/consolide/20260829/fr/pdf/eli-etat-leg-constitution-1868-10-17-n1-consolide-20260829-fr-pdf.pdf", "https://data.legilux.public.lu/filestore/eli/etat/leg/code/procedure_penale/20260607/fr/pdf/eli-etat-leg-code-procedure_penale-20260607-fr-pdf.pdf", "https://data.legilux.public.lu/filestore/eli/etat/leg/loi/2016/07/05/n8/consolide/20250901/fr/pdf/eli-etat-leg-loi-2016-07-05-n8-consolide-20250901-fr-pdf.pdf", "https://data.legilux.public.lu/filestore/eli/etat/leg/loi/2005/05/30/n4/consolide/20201225/fr/pdf/eli-etat-leg-loi-2005-05-30-n4-consolide-20201225-fr-pdf.pdf", "https://data.legilux.public.lu/eli/etat/leg/loi/2014/07/18/n1/jo", "https://www.chd.lu/fr/dossier/8148"]
saved_text: [docs/government_access/lu/lu_constitution-consolidated-2026-08-29_fr.pdf, docs/government_access/lu/lu_code-procedure-penale-consolidated-2026-06-07_fr.pdf, docs/government_access/lu/lu_loi-2016-07-05-sre-consolidated-2025-09-01_fr.pdf]
tags: [government-access, lu, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Luxembourg: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/lu_luxembourg.md).

This is a working summary for engineering planning, not legal advice. The texts were read in French in the official consolidated versions on Legilux: the Constitution as consolidated on 29 August 2026, the Code de procedure penale (CPP) as consolidated on 7 June 2026, the State Intelligence Service act as consolidated on 1 September 2025 and the 2005 electronic communications privacy act as consolidated on 25 December 2020 (the latest consolidation Legilux lists). EU-level rules are in the [EU layer](eu_european-union.md).

## Plain summary

In Luxembourg the home and private communications are protected by the Constitution, and outside urgent cases a search needs an order of an investigating judge. A copy of your data on our servers in Luxembourg can be seized by an investigating judge as stored data, and a prosecutor or judge can order us to freeze it for up to 90 days first. The orders written specifically for traffic data and subscriber identity are addressed to telecommunications operators and service providers, which we are probably not. Data kept only on a box in your home can be reached by a search of your home: with a judge's order, with your written consent, or by the police alone when a crime has just been committed. The biggest caveat is that the intelligence service works under an executive order checked by three senior judges, not an ordinary court, and people who help carry out these measures must keep them secret.

## Constitutional protection of the home and of communications

- Art. 20: "Toute personne a droit au respect de sa vie privee."
- Art. 21: "Le domicile est inviolable." No home visit may take place except in the cases and in the form laid down by law. The article does not itself require a judge; the CPP does.
- Art. 30: everyone has the right to inviolability of communications; restrictions only in cases provided by law and under the conditions and controls it sets.
- Art. 31: informational self-determination and protection of personal data, processed only for purposes and under conditions set by law.

These are the article numbers of the revised Constitution in force since 1 July 2023 (primary). The Charter and CJEU case law apply on top: see the [EU layer](eu_european-union.md).

## Search and seizure in the home

All primary, CPP:

- Judicial investigation: the investigating judge carries out searches "dans tous les lieux" where useful objects may be found (art. 65(1)) and seizes objects, documents and "donnees stockees, traitees ou transmises" in a computer system (art. 66(1)). Except in flagrante and for state security and terrorism offences, searches may not start before 06:30 or after 24:00 (art. 65(3)).
- Without a full investigation: for any delit the prosecutor may ask the investigating judge to order a search or seizure (art. 24-1(1)).
- Flagrante delicto: a judicial police officer goes to the home and searches and seizes on his or her own authority, at any hour (arts. 31, 33(1)).
- Preliminary enquiry: no search or seizure without the "assentiment expres" of the occupant, given in handwriting (art. 47(1)-(2)).
- Computer data: seizure is by taking the physical medium or by a copy made in the presence of those attending the search (arts. 33(5), 66(3)). The occupant receives a copy of the record (art. 33(6)).

## Access to data held by a service provider

- Stored content and any stored data: there is no separate production order for hosting providers in the provisions read. The route is search and seizure of stored data by the investigating judge under arts. 65-66, which apply to any place and any holder (primary).
- Preservation: the prosecutor or the investigating judge may order "la conservation rapide et immediate" of stored data likely to be lost or altered, for at most 90 days (art. 48-25). It is not limited to telecom operators.
- Traffic and location data: the investigating judge may order the tracing of call data and the location of the origin or destination of telecommunications, for offences punishable by at least one year, by reasoned order valid for one month and renewable, requiring the technical help of "l'operateur de telecommunications et/ou du fournisseur d'un service de telecommunications" (art. 67-1(1)). Refusal is fined EUR 1,250 to 125,000 (art. 67-1(2)).
- Subscriber data: the prosecutor or investigating judge, by reasoned written decision, may identify the subscriber or habitual user of an electronic communications service; in extreme urgency police officers may do so with prior oral consent of the prosecutor or judge, reporting within 24 hours (art. 48-27(1)). Notified telecom undertakings also feed a central subscriber file at the regulator, which prosecutors, investigating judges, authorised police officers and the intelligence service access directly (2005 act art. 10bis(2), (4)).
- Scope for Tier 0: arts. 67-1 and 48-27 are worded for telecommunications operators and service providers, and the 2005 act covers providers of publicly available electronic communications services. A hosted metadata store is not obviously one of these, but it remains reachable through arts. 48-25 and 65-66.

## Interception and real-time collection

The investigating judge may order surveillance of telecommunications and post, audio and video capture in places and vehicles, and "captation de donnees informatiques" by a technical device (art. 88-1). It is exceptional, needs a specially reasoned decision, an offence punishable by at least two years for telecommunications surveillance (a closed list of serious offences for the other two), specific suspicion and failure of ordinary means (art. 88-2(1)-(2)). It lapses after one month, is renewable month by month up to one year with approval of the president of the chambre du conseil of the Court of Appeal (art. 88-2(4)). The judge may authorise covert entry into a home to install the device, or its transmission over a network (art. 88-3). Orders are notified to postal and telecommunications operators, who execute them without delay and keep a special register (art. 88-4(1)). All primary.

## Data retention duties

Arts. 5(1)(a) and 9 of the loi modifiee du 30 mai 2005 oblige every "fournisseur de services ou operateur" to keep traffic and location data for six months from the communication, for offences punishable by at least one year, and then erase or anonymise them (primary, consolidation of 25 December 2020). This is a general retention rule of the kind the CJEU has held incompatible with EU law (see the [EU layer](eu_european-union.md)). The replacement bill, projet de loi 8148 "relative a la retention des donnees a caractere personnel", is shown by the Chamber of Deputies as still "en commission" on 19 November 2026 (primary, parliamentary dossier page). The duty is on electronic communications providers, not on a hosting service.

## Intelligence and national security access

Loi du 5 juillet 2016 on the Service de renseignement de l'Etat (SRE), primary:

- Art. 7(1): the SRE may be authorised to monitor telecommunications and post, for three months, renewable.
- Art. 7(2): the SRE may obtain traffic data and locate communications, covering up to six months before or after the order, with the technical help of the telecommunications operator or service provider.
- Art. 7(4): these measures are ordered by the ministerial Committee on the written request of the SRE director, after the assent of a "commission speciale" composed of the presidents of the Cour superieure de justice, the Cour administrative and the Luxembourg district court. In urgency the minister may order them alone and must seize the Committee and the commission at once.
- Art. 10: direct access to listed state registers. Arts. 23-24: a parliamentary control committee, informed every six months of surveillance measures.

## Secrecy, notice and transparency

- Secrecy: any person who by function learns of a traffic-data, subscriber-data or SRE measure, or assists it, must keep it secret, on pain of Code penal art. 458 (CPP arts. 67-1(2), 48-27(2); 2016 act art. 7(1)-(2)).
- Notice: the person whose means of telecommunication was traced is informed during the investigation and at the latest within 12 months of the order; the limit does not apply to organised crime, terrorism and certain drug cases (art. 67-1(3), art. 24-1(2)). A person under technical surveillance who is not charged is informed by the investigating judge at the last indictment or at closure (art. 88-4(6)). No notice rule for SRE measures was found in the articles read.
- Transparency reports: no provision permitting or forbidding aggregate reporting was found.

## Compelled decryption and assistance

The investigating judge may, by reasoned order, require any person "hormis la personne visee par l'instruction" who has special knowledge of the system or of its protection or encryption to give access to the seized system and data and to make protected or encrypted data intelligible; that person must assist (art. 66(4); the same for data capture, art. 88-4(1)). The suspect is therefore excluded; an operator of a hosted service is not. No registration or licensing of encryption was found in the texts read.

## Cross-border requests

- Budapest Convention: approved by the loi du 18 juillet 2014 (title read on Legilux), which also inserted the stored-data and preservation rules into the CPP. Luxembourg is treated here as a party; the Council of Europe treaty table could not be opened today (HTTP 403).
- Second Additional Protocol (CETS 224): status for Luxembourg not verified.
- No bilateral executive agreement with the United States under the CLOUD Act was found; EU-level talks are covered in the [EU layer](eu_european-union.md).
- e-Evidence Regulation (EU) 2023/1543: applies directly; see the [EU layer](eu_european-union.md). No Luxembourg implementing act was found on Legilux by title search.

## What MineDefender must build

- Legal-process intake that accepts a seizure of stored data only on an order of an investigating judge, or a flagrante record by a judicial police officer (CPP arts. 65, 66, 33).
- A preservation function that freezes a named customer's hosted copy for up to 90 days on the order of a prosecutor or investigating judge, without deleting anything afterwards on our own initiative (art. 48-25).
- A check that rejects traffic-data and subscriber orders not signed as arts. 67-1 and 48-27 require, and records the urgency route (police, prior oral consent, 24-hour report) separately.
- A per-request audit record: authority, article relied on, date, data handed over.
- A secrecy flag on each request and a delayed-notice queue, because staff who assist must keep the measure secret (arts. 67-1(2), 48-27(2); Code penal art. 458); customer notification only once the secrecy has ended or counsel confirms it does not apply.
- A procedure for decryption or access orders addressed to our staff (arts. 66(4), 88-4(1)); holding no customer keys limits what we can be made to explain.
- No retention conflict found: the six-month duty in the 2005 act binds electronic communications providers, so it does not force a hosting service to keep data the customer has not asked us to keep. Recheck if bill 8148 passes.
- Transparency counters by legal basis; publish only aggregate figures and have counsel confirm that this is compatible with the secrecy duties.
- Minimising the hosted copy reduces exposure: what we do not hold cannot be seized under arts. 65-66.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Luxembourg.** If you use the hosted copy, your connection records are stored on our servers in Luxembourg. An investigating judge can order them searched for and seized, and a prosecutor or judge can order us to keep them unchanged for up to 90 days. The State Intelligence Service can obtain communications data under an order of a government committee approved by three senior judges, or of the minister alone in an emergency. People who help carry out some of these measures are bound to secrecy, so we may be unable to tell you about a request, or able to tell you only later. We hold connection metadata only, never the content of your communications, and we hand over only what a valid order requires.

**Your data in your home in Luxembourg.** If you use LocalDefender, the records are in your home and we hold nothing. The Constitution says the home is inviolable. The authorities generally need an order of an investigating judge to search it, or your written consent. The exception is a crime that is being or has just been committed, where a police officer may search without a judge's order. A judge can also order a person who knows how a seized system is protected to help open it, but not the person under investigation.

## Open points and uncertainty

- Budapest Convention ratification and entry-into-force dates, and the Second Additional Protocol status, could not be confirmed on the Council of Europe site today (HTTP 403): unverified beyond the approval act.
- Whether a hosted metadata service counts as a "fournisseur d'un service de telecommunications" under CPP arts. 67-1 and 48-27 is not settled by the text: unverified.
- Any duty on operators to build interception capability (the 2021 electronic communications act and its regulations) was not read: unknown.
- Whether arts. 5 and 9 of the 2005 act are still applied in practice after the CJEU case law, and the final content of bill 8148, were not established.
- Police Act administrative powers, customs and tax search powers and the rules on notaries, lawyers and journalists were not read.
- No Luxembourg act implementing the e-Evidence Regulation or Directive (EU) 2023/1544 was located: unverified.
- Practice: no secondary report on departures from the written law was consulted for Luxembourg.
