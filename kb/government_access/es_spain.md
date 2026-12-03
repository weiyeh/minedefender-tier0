---
type: GovernmentAccessLaw
title: "Spain: government access to data"
description: "The Constitution makes the home inviolable and communications secret save by court order; the hosted copy can generally be compelled only by an investigating judge, but police or prosecutors can demand subscriber identity and a 90-day freeze directly."
jurisdiction: "Spain"
code: es
region: Europe
constitutional_home_protection: "yes (Constitution s. 18(2))"
constitutional_communications_secrecy: "yes (Constitution s. 18(3))"
home_search_authority: "judge: Ley de Enjuiciamiento Criminal (LECrim) arts. 545, 550, 558"
home_search_warrantless_exceptions: "consent (Const. s. 18(2), LECrim art. 551); flagrante delicto (Const. s. 18(2)); police of own authority for arrest warrants, flagrancy, hot pursuit, and urgent terrorism cases with immediate report to the judge (LECrim art. 553)"
provider_content_authority: "judge: LECrim arts. 588 bis a, 588 ter a-b, 588 sexies a-c"
provider_metadata_authority: "judge: LECrim art. 588 ter j; Ley 25/2007 arts. 6-7"
provider_subscriber_data_authority: "mixed: prosecutor or judicial police directly for ownership of a number or communication identifier (LECrim art. 588 ter m); judge for identifying the user behind an IP address (art. 588 ter k)"
hosted_service_in_scope: "yes: the duty to cooperate covers telecommunications providers, access providers and information society service providers alike (LECrim art. 588 ter e(1)); a preservation order can be addressed to any natural or legal person (art. 588 octies)"
interception_authority: "judge: LECrim arts. 588 bis a, 588 ter a-d; in urgent terrorism cases the Minister of the Interior or the Secretary of State for Security, confirmed or revoked by the judge within 72 hours (art. 588 ter d(3))"
interception_capability_duty: "yes: operators of public networks, number-based interpersonal communications services and internet access services, at their own cost (Ley 11/2022 art. 58(2)); not hosting services"
data_retention_mandate: "yes: 12 months, operators of publicly available electronic communications services or public networks (Ley 25/2007 arts. 2, 5); still on the books despite the CJEU case law"
intelligence_access_without_court: "no: the intelligence service (CNI) needs prior authorisation from a Supreme Court judge for measures affecting the home or communications (Ley Organica 2/2002, sole article)"
gag_order: "yes: providers asked to assist must keep it secret (LECrim arts. 588 ter e(2), 588 septies b(3), 588 octies)"
notice_to_person: "required-after (LECrim art. 588 ter i(3) for intercepted communications, with exceptions; art. 550 for a home search order)"
compelled_decryption: "provider (LECrim arts. 588 sexies c(5), 588 septies b(2): any person who knows the system, but not the suspect; Ley 11/2022 art. 62(2) on cipher algorithms)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported in the sources opened today (reports of spyware use against politicians could not be opened; see open points)"
confidence: high
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Spain_2011?lang=en", "https://www.boe.es/buscar/pdf/1882/BOE-A-1882-6036-consolidado.pdf", "https://www.boe.es/buscar/pdf/2007/BOE-A-2007-18243-consolidado.pdf", "https://www.boe.es/buscar/pdf/2022/BOE-A-2022-10757-consolidado.pdf", "https://www.boe.es/buscar/pdf/2002/BOE-A-2002-8627-consolidado.pdf", "https://www.boe.es/buscar/pdf/2002/BOE-A-2002-8628-consolidado.pdf", "https://www.boe.es/buscar/pdf/2002/BOE-A-2002-13758-consolidado.pdf", "https://www.boe.es/buscar/doc.php?id=BOE-A-2010-14221"]
saved_text: []
tags: [government-access, es, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Spain: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/es_spain.md).

This is a working summary for engineering and drafting, not legal advice. The provisions cited were read today in the consolidated Spanish texts published by the Boletin Oficial del Estado (BOE) and, for the Constitution, in the English translation on Constitute. The EU rules that sit on top of the national ones are in the [EU layer](eu_european-union.md).

## Plain summary

In Spain a judge must generally authorise both a search of a home and an order making a company hand over stored data or traffic data. The hosted copy on our servers could therefore be obtained with a reasoned order of an investigating judge, and we would have to comply and keep the request secret. Two things do not need a judge: police or prosecutors can ask us directly who is behind an account or identifier, and they can order us to freeze specific data for up to 90 days (renewable to 180) while they seek the judge's order. Data kept only on a box in the customer's home is protected by the inviolability of the home: entry needs consent, a judge's reasoned order, or a crime in progress. The biggest caveat is that in urgent terrorism cases the police may enter and search, and a minister may order interception, with a judge reviewing only afterwards.

## Constitutional protection of the home and of communications

Constitution, section 18 (primary, English translation): 18(1) guarantees personal and family privacy; 18(2) says "The home is inviolable. No entry or search may be made without the consent of the householder or a legal warrant, except in cases of flagrante delicto"; 18(3) guarantees secrecy of communications "except in the event of a court order"; 18(4) requires the law to restrict data processing to protect privacy. Section 55(1) allows 18(2) and 18(3) to be suspended under a declared state of emergency or siege, and 55(2) allows an organic act to suspend them for specific persons in investigations of armed bands or terrorist groups, with court participation and parliamentary control. EU Charter rights also apply: see the [EU layer](eu_european-union.md).

## Search and seizure in the home

Ley de Enjuiciamiento Criminal (LECrim), consolidated text last modified 9 April 2026 (primary). Nobody may enter a home without consent except as the law provides (art. 545). The investigating judge may order entry and search of a home by reasoned order (auto motivado), notified to the person at once or within 24 hours (art. 550); the order must always state its grounds and name the place (art. 558). Consent is presumed where the person, asked to allow entry, does what is needed without invoking inviolability (art. 551). Police may act on their own authority to arrest under a warrant, on flagrante delicto, in hot pursuit, or "in cases of exceptional or urgent need" for persons suspected of the terrorism offences of art. 384 bis, and may search and seize on that occasion; the judge must be told immediately (art. 553). The search takes place in the presence of the person or a representative (art. 569).

Computers: when a home search is likely to seize computers, phones, mass storage or give access to online repositories, the judge's order must separately justify access to their contents; seizing a device does not by itself authorise reading it (art. 588 sexies a). The same applies to devices seized outside the home (art. 588 sexies b). The judge sets the scope and may allow copies (art. 588 sexies c(1)); the search may be extended to another system lawfully accessible from the first, with the judge's authorisation, or in urgent cases by police or prosecutor with a report within 24 hours and a ruling within 72 hours (art. 588 sexies c(3)). In urgent cases with a legitimate constitutional interest the police may examine a seized device directly, subject to the same 24 and 72 hour review (art. 588 sexies c(4)). A judge may also authorise a covert remote search with installed software for listed serious offences (art. 588 septies a), for one month, extendable to three (art. 588 septies c).

## Access to data held by a service provider

All technological investigation measures need a judicial authorisation that respects speciality, suitability, exceptionality, necessity and proportionality; measures to prevent or discover crimes without an objective basis are not allowed (LECrim art. 588 bis a).

- Stored content and traffic data: "electronic data kept by service providers or persons who facilitate communication", whether under the retention law or on their own initiative for commercial or other reasons, and linked to communication processes, may be handed over only with judicial authorisation (art. 588 ter j(1)); the request must specify the data and the reasons (art. 588 ter j(2)). Ley 25/2007 repeats that retained data are disclosed only with prior judicial authorisation, to authorised agents (judicial police, customs surveillance, CNI), within 7 calendar days unless the order says otherwise (arts. 6, 7).
- Subscriber data: where police hold an IP address used to commit an offence, they ask the investigating judge to require the provider to identify the device and user (art. 588 ter k). But the prosecutor or judicial police may go directly to the provider to learn who holds a telephone number "or any other means of communication", or the reverse, on pain of the offence of disobedience (art. 588 ter m).
- Preservation: the prosecutor or judicial police may require any natural or legal person to preserve specific data in a storage system for up to 90 days, extendable once to 180 days, pending the judge's order; the addressee must cooperate and keep it secret (art. 588 octies).
- Who is covered: the duty to assist reaches "all providers of telecommunications services, of access to a telecommunications network or of information society services", and any person who helps facilitate communications (art. 588 ter e(1)). A hosted service such as Tier 0 is an information society service, so it is within these duties. Whether our records count as data "linked to communication processes" for art. 588 ter j is not settled by the text; either way a judge's order is the route for anything beyond identity data.

## Interception and real-time collection

Interception of telephone and online communications is available only for intentional offences with a maximum penalty of at least three years, organised crime, terrorism (art. 579(1)) or offences committed through information technology (art. 588 ter a). The order may cover content and traffic or associated data (art. 588 ter b(2)). In urgent terrorism cases the Minister of the Interior or the Secretary of State for Security may order it, telling the judge within 24 hours; the judge confirms or revokes within 72 hours (art. 588 ter d(3)). Capability duty: operators of public networks, number-based interpersonal communications services and internet access services must carry out judicially authorised interceptions and adopt the technical measures at their own cost (Ley 11/2022, General de Telecomunicaciones, art. 58(2), primary). That list does not include hosting services.

## Data retention duties

Ley 25/2007 (consolidated, last modified 10 May 2014, primary) obliges operators that provide publicly available electronic communications services or run public networks (art. 2) to keep traffic, location and subscriber-identifying data, never content (art. 1), for twelve months (art. 5(1)). Ley 11/2022 art. 61 still refers to it. The former retention duty on information society providers (Ley 34/2002 art. 12) is marked repealed in the consolidated text. The Spanish general retention scheme remains formally in force although it predates and is hard to square with the CJEU case law described in the [EU layer](eu_european-union.md); a web search today pointed to a pending CJEU challenge, which was not verified. A hosting service that is not an electronic communications operator is outside art. 2.

## Intelligence and national security access

The Centro Nacional de Inteligencia (CNI) must ask the competent Supreme Court judge for authorisation of any measure affecting the inviolability of the home or the secrecy of communications; the judge decides by reasoned decision within 72 hours (24 in urgent cases); measures last up to 24 hours for home entry and three months for interception, renewable; the proceedings are classified secret (Ley Organica 2/2002, sole article, primary). Parliamentary control is exercised by the Congress committee on reserved expenditure (Ley 11/2002 art. 11). No power to obtain protected data without a judge was found in these acts.

## Secrecy, notice and transparency

The request and the proceedings on any technological measure are kept in a separate secret file (LECrim art. 588 bis d). Providers asked to assist must keep the activity secret, and breach may be the offence of disobedience (arts. 588 ter e(2)-(3), 588 septies b(3)-(4), 588 octies). After secrecy is lifted the judge notifies persons who took part in intercepted communications, unless that is impossible, disproportionate or would harm future investigations (art. 588 ter i(3)). No rule was found that forbids aggregate transparency reporting, and none that expressly permits it.

## Compelled decryption and assistance

Investigators may order "any person who knows how the computer system works or the measures applied to protect the data" to supply the necessary information, unless the burden is disproportionate, on pain of disobedience; this does not apply to the suspect or accused, close relatives exempt from testifying, or those bound by professional secrecy (art. 588 sexies c(5); likewise art. 588 septies b(2)). So a provider can be made to help unlock; the suspect cannot. Encryption is free to use, but a duty may be imposed to supply the algorithms or any cipher procedure used to a state body for national security, public security or criminal investigation (Ley 11/2022 art. 62). No licensing or registration of encryption was found.

## Cross-border requests

Spain ratified the Budapest Convention; it entered into force for Spain on 1 October 2010 (instrument of ratification, BOE-A-2010-14221, primary). The Council of Europe treaty table for the Second Additional Protocol could not be opened today (HTTP 403), so Spain's status under it is unverified. There is no CLOUD Act agreement with Spain; EU-level talks with the United States began in 2019 and were described as stalled in 2026 (Lawfare and Atlantic Council, secondary, via search). The e-Evidence Regulation (EU) 2023/1543 lets authorities of other member states address production and preservation orders to a provider's establishment or representative in Spain: see the [EU layer](eu_european-union.md).

## What MineDefender must build

- A legal-process intake that checks who signed: a reasoned order of an investigating judge for stored records or traffic data (LECrim arts. 588 bis a, 588 ter j); a prosecutor's or judicial police request suffices only for identity of an account or identifier (art. 588 ter m) and for preservation (art. 588 octies).
- A preservation hold that freezes named records for 90 days, renewable once to 180, without deleting or disclosing anything (art. 588 octies); this is compatible with the owner rule that we never delete on our own initiative.
- A response path able to meet a 7-day default deadline for judge-ordered disclosure (Ley 25/2007 art. 7(3), by analogy for our service).
- A per-request audit record: authority, legal basis, scope, what was produced, dates.
- A secrecy flag and delayed-notice queue: we may not tell the customer while the measure is secret (arts. 588 bis d, 588 ter e(2), 588 octies); notify when the court lifts secrecy or permits it.
- Transparency counters by request type and outcome; nothing found forbids publishing aggregates.
- No retention conflict: the 12-month mandate binds electronic communications operators only (Ley 25/2007 art. 2), so "we keep nothing unless you ask" stands, provided the hosted service does not itself become a public communications service.
- No interception capability to build (Ley 11/2022 art. 58(2) list), but be ready to give technical help to read data we hold (LECrim art. 588 sexies c(5)) and to disclose cipher procedures if lawfully required (Ley 11/2022 art. 62).
- Minimise: with only connection metadata held, and customer-held keys where possible, what a judge can obtain from us is limited to what we can actually read.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Spain.** If you use our hosted service in Spain, we hold a copy of your connection records. Spanish law generally requires a reasoned order from a judge before we can be made to hand those records over. Police or prosecutors can, without a judge, require us to say who an account belongs to and to freeze specific records for up to 180 days while they ask a judge. If we receive such a demand we must comply and we are legally forbidden to tell you while the investigation is secret; we will tell you once the law allows.

**Your data in your home in Spain.** Records kept only on your LocalDefender box are in your home, which the Spanish Constitution declares inviolable. The authorities generally need your consent or a judge's reasoned order to enter and search, and a judge must separately justify reading the contents of a seized device. There are exceptions: a crime in progress, and urgent terrorism cases in which police may act first and a judge reviews afterwards. We hold nothing in this case and cannot hand anything over.

## Open points and uncertainty

- Second Additional Protocol to the Budapest Convention: Spain's signature or ratification status not verified (Council of Europe pages returned 403).
- Whether a pending CJEU case or a legislative reform will change Ley 25/2007 was indicated only by search snippets (Law and Trends, undated); unverified.
- Royal Decree 424/2005 (interception regulations) and the Ley Organica that implements Constitution s. 55(2) were not read.
- Reports of Pegasus spyware use against Catalan politicians and members of the government (European Parliament PEGA inquiry, 2023) are recalled but the documents could not be opened today; treated as unverified, hence no practice gap is asserted.
- Whether Tier 0 records are "linked to communication processes" under art. 588 ter j, or would instead be sought as ordinary documents, needs Spanish counsel.
- Spain's national implementation of the e-Evidence Regulation and Directive (EU) 2023/1544 was not checked.
