---
type: GovernmentAccessLaw
title: "Croatia: government access to data"
description: "The Constitution reserves home searches to a court, with a police exception for arrests and serious danger; a state attorney can demand stored data and subscriber information from a service provider in writing without a court, while telecom traffic checks and interception need an investigating judge."
jurisdiction: "Croatia"
code: hr
region: Europe
constitutional_home_protection: "yes (Constitution Art. 34)"
constitutional_communications_secrecy: "yes (Constitution Art. 36; personal data Art. 37; private life Art. 35)"
home_search_authority: "judge: Criminal Procedure Act (ZKP) Art. 242(1) (investigating judge on the state attorney's request); Constitution Art. 34"
home_search_warrantless_exceptions: "police to execute an arrest or catch an offender for an offence carrying at least three years, or where a special law lets them enter (ZKP Art. 246(2)); search during a crime-scene inspection within eight hours of discovery (Art. 246(1)); Constitution Art. 34 also names serious danger to life, health or major property"
provider_content_authority: "prosecutor: ZKP Arts. 261(2), 263(1)-(2) (written request of the state attorney; handover on request of state attorney, investigator or police)"
provider_metadata_authority: "judge: ZKP Art. 339.a (investigating judge; state attorney in urgency, reviewed by the judge within 48 hours) for telecom traffic and location checks; stored records at a host fall under Art. 263 (state attorney)"
provider_subscriber_data_authority: "prosecutor: ZKP Art. 263(1)-(2) (subscriber information held by a service provider, written request of the state attorney)"
hosted_service_in_scope: "yes: ZKP Arts. 261 and 263 bind whoever holds the data and any 'service provider'; Art. 339.a and the Electronic Communications Act Arts. 52-53 reach only operators of public communications networks and services"
interception_authority: "judge: ZKP Art. 332(1) (investigating judge; state attorney for 24 hours in urgency, Art. 332(2)); intelligence: Supreme Court judge (Security-Intelligence System Act Art. 36)"
interception_capability_duty: "yes: operators of public communications networks and publicly available electronic communications services, at their own cost (Electronic Communications Act Art. 52(1)); not a hosting service"
data_retention_mandate: "yes: 12 months, operators of public communications networks and publicly available electronic communications services (Electronic Communications Act Art. 53(1), (3)); no court ruling striking it down was found"
intelligence_access_without_court: "yes: traffic data, location and international links are authorised by the agency director alone (Security-Intelligence System Act Art. 38(1)); content needs a Supreme Court judge (Art. 36(1))"
gag_order: "yes: Security-Intelligence System Act Art. 35 for intelligence measures; no express provider secrecy clause found for ZKP Art. 263 requests"
notice_to_person: "not-required (ZKP Art. 335(5): the order may be delivered to the person on request after the measure ends; no duty to notify of an Art. 263 request found)"
compelled_decryption: "both (ZKP Art. 257(1), (3): anyone with access to a computer and telecom providers must enable access and give necessary information, fine or detention, not the accused; Art. 263(2): data in 'readable and comprehensible form'; telecom operators: Electronic Communications Act Art. 52(9))"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported (US State Department 2023 human rights report: no reports that the government failed to respect the prohibitions)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Croatia_2013?lang=en", "https://www.zakon.hr/z/174/Zakon-o-kaznenom-postupku", "https://www.zakon.hr/z/182/Zakon-o-elektroni%C4%8Dkim-komunikacijama", "https://www.zakon.hr/z/744/Zakon-o-sigurnosno-obavje%C5%A1tajnom-sustavu-Republike-Hrvatske", "https://sabor.hr/sites/default/files/uploads/sabor/2025-11-27/183106/PZE_202.pdf", "https://narodne-novine.nn.hr/clanci/medunarodni/2002_07_9_119.html", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/croatia/"]
saved_text: []
tags: [government-access, hr, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Croatia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/hr_croatia.md).

This is research, not legal advice. The EU layer (Charter Arts. 7 and 8, the Court of Justice's data retention case law, the e-Evidence Regulation (EU) 2023/1543) is described in [the European Union note](eu_european-union.md) and applies in Croatia. Croatian statutes were read in Croatian in the consolidated texts of the private database zakon.hr (updated 8 November 2026), not in the official gazette; translations are ours.

## Plain summary

In Croatia only a court may order a search of your home, but the police may search without a warrant when that is needed to carry out an arrest or catch an offender, or in serious danger. If your records sit on our servers in Croatia, a state attorney (public prosecutor) can demand them from us in writing, without a court, and we must hand them over in readable form. A judge is needed for wiretaps and for traffic checks at telecom operators, but we are not a telecom operator. No rule was found that makes the authorities tell you afterwards. The biggest caveat is that the hosted copy can be reached by a prosecutor's letter, and people with access to a system can be fined or briefly detained for refusing to open it.

## Constitutional protection of the home and of communications

Constitution, English text read today:

- Art. 34: "Homes shall be inviolable. Only a court may order the search of a home or other premises, issuing a warrant with the statement of reasons". The tenant may be present with two witnesses. The police may enter and search without a warrant or consent "if this is indispensable to enforce an arrest warrant or to apprehend the offender, or to prevent serious danger to life and health of people or major property".
- Art. 36: "Freedom and privacy of correspondence and all other forms of communication shall be guaranteed and inviolable"; restrictions only by law for state security or criminal proceedings.
- Art. 35 (personal and family life); Art. 37 (safety and secrecy of personal data).

## Search and seizure in the home

Criminal Procedure Act (Zakon o kaznenom postupku, ZKP; consolidated to NN 13/26, in force from 14 February 2026):

- Art. 240(2): a search is made when it is probable that the offender, objects or traces are in the place.
- Art. 242(1)-(3): ordered by the investigating judge in a written reasoned warrant on the state attorney's request; decided within four hours; execution must start within three days.
- Art. 246(2)-(3): the police may search a home without a warrant where a special law lets them enter, or where indispensable to execute an arrest or catch the perpetrator of an offence carrying at least three years; in the perpetrator's home they may then also look for evidence, with two witnesses. Art. 246(1): search without a warrant during a crime-scene inspection within eight hours of discovery.
- Art. 257(1)-(3): a search of movables includes computers, connected devices and data carriers. The person who uses or has access to the computer, and a telecommunications provider, must enable access and "give the necessary information"; refusal without good reason is punished under Art. 259(1) (fine up to EUR 6,630, then detention up to one month). This does not apply to the accused.

## Access to data held by a service provider

- **Handover duty**: whoever holds objects useful as evidence must hand them over on request of the state attorney, an investigator or the police (Art. 261(2)); not the accused or exempt witnesses (Art. 261(4)).
- **Stored data and subscriber information**: Art. 261 extends to "data stored in computers", data carriers and "subscriber information held by a service provider" (Art. 263(1)). On the state attorney's written request they must be handed over "in complete, original, readable and comprehensible form" within the deadline set; refusal is punished under Art. 259(1) (Art. 263(2)).
- **Preservation**: the investigating judge may order protection and safekeeping of computer data for up to six months (Art. 263(4)).
- **Telecom traffic and location checks**: the police, on an investigating judge's order, through the Operational-Technical Centre, from "operators of public communication services", for listed offences or offences carrying more than five years; the state attorney may order in urgency and the judge rules on legality within 48 hours; data obtained without a judge's order are inadmissible (Art. 339.a(1), (4)-(6), (9)).
- Tier 0 is a holder of data and a "service provider" for Arts. 261 and 263. It is not an operator under Art. 339.a.

## Interception and real-time collection

Special evidentiary actions (surveillance of communications, interception and recording of computer data, entry to premises) are ordered by the investigating judge on the state attorney's reasoned request for listed offences; in urgency the state attorney may order for 24 hours, but not where a home or a computer in a home must be entered (Art. 332(1)-(3)); three months, renewable (Art. 335(3)). Operators of public networks and services must provide and maintain "at their own cost" the secret-surveillance function and links to the Operational-Technical Centre (Electronic Communications Act, NN 76/22 as amended to 45/26, Art. 52(1)).

## Data retention duties

Operators of public communications networks and publicly available electronic communications services must retain traffic data for criminal investigation and national security purposes for twelve months; retaining content is forbidden (Electronic Communications Act Arts. 53(1), (3), 54(3)). No Croatian court ruling against this was found in one search; its compatibility with the case law in [the European Union note](eu_european-union.md) is open. It is not addressed to a hosting service.

## Intelligence and national security access

Security-Intelligence System Act (NN 79/06, 105/06): surveillance of communication content, post and premises needs a written reasoned order of a Supreme Court judge, for up to four months; in urgency the agency director may start and the judge decides within 24 hours (Arts. 36(1)-(2), 37(1)). Surveillance of traffic data, user location and international links is approved by the agency director alone, reported monthly to the Office of the National Security Council (Art. 38). Oversight: Parliament, the President, the Government, that Office and a Council for Civilian Oversight of the agencies (Arts. 2(3), 110(1)).

## Secrecy, notice and transparency

- Anyone who learns of intelligence measures must keep them secret (Security-Intelligence System Act Art. 35).
- No express clause forbidding a provider to tell a customer about an Art. 263 request was found; secrecy of the investigation may still apply (not traced).
- After a special evidentiary action ends, the order "may" be delivered to the person on request (Art. 335(5)). No general notification duty was found.
- No rule on transparency reports was found.

## Compelled decryption and assistance

Arts. 257 and 263(2) together oblige persons with access, and providers, to open systems and deliver data readable and comprehensible; the accused is exempt. Telecom operators must, on request, prevent users' use of encryption programs or enable removal of encryption (Electronic Communications Act Art. 52(9)); this is addressed to operators, not hosts. No licensing of encryption was found.

## Cross-border requests

Croatia is bound by the e-Evidence Regulation and the European Investigation Order; see [the European Union note](eu_european-union.md). The Government's final bill for an Act on cross-border obtaining of electronic evidence (parliament paper PZE 202, read) implements both EU instruments and names the regulator HAKOM as central authority and register of designated establishments; a search summary says Parliament adopted it on 5 December 2025; the gazette text was not found. Croatia ratified the Convention on Cybercrime by an Act in NN-International Treaties 9/2002 (title read). No CLOUD Act agreement was found.

## What MineDefender must build

- An intake check for a written request signed by a state attorney (Art. 263(2)) or a handover request from police or an investigator (Art. 261(2)), with the deadline recorded.
- A preservation function for a judge's safekeeping order of up to six months, without deletion (Art. 263(4)).
- Store the hosted copy encrypted under a key only the customer holds: Art. 263(2) asks for data in readable form, and staff with access can be fined or detained (Arts. 257(3), 259(1)), so we must not hold a usable key.
- A per-request audit record and transparency counters; customer notification by default, since no gag clause was found for Art. 263, after legal review of investigation secrecy.
- No retention or interception-capability duty applies to a host (Electronic Communications Act Arts. 52(1), 53(1)), so there is no conflict with keeping nothing unless the customer asks.
- Registration of a designated establishment with HAKOM once the implementing act is confirmed.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Croatia.** If you use the hosted copy, a Croatian state attorney can require us in writing to hand over your stored connection records and your account details for a criminal case. This generally does not need a court. A judge can order us to preserve your records for up to six months. The law does not oblige the authorities to tell you afterwards; we will tell you ourselves where the law allows. Authorities of other EU countries can also send us orders directly under EU rules.

**Your data in your home in Croatia.** If you use LocalDefender, your records are on the box in your home and we hold no copy. Under the Croatian Constitution your home is inviolable and generally only a court may order a search. The police may search without a warrant when that is indispensable to carry out an arrest or catch an offender, or to prevent serious danger. During a search, people who have access to a computer, other than the accused, can be required to open it.

## Open points and uncertainty

- The statutes were read on zakon.hr, a private consolidation; the official gazette versions were not compared.
- Unverified: whether the e-evidence Act was promulgated and under which gazette number; Second Additional Protocol status; the Council of Europe table could not be opened (HTTP 403).
- Unverified: any Constitutional Court ruling on Art. 53 retention; whether providers are bound to secrecy about Art. 263 requests; whether Art. 257 is applied to a remote host.
- Not opened: the Police Duties and Powers Act (the "special law" in Art. 246(2)); the oversight chapter of the intelligence Act; consent searches.
- Only one practice source was opened (US State Department, 2023).
