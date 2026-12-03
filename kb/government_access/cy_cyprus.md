---
type: GovernmentAccessLaw
title: "Cyprus: government access to data"
description: "The Constitution requires a reasoned judicial warrant to search a dwelling, with narrow exceptions; a police investigator can order any person to produce a document without a judge, while telecom data, stored communications and interception need a court order sought or approved by the Attorney-General."
jurisdiction: "Cyprus"
code: cy
region: Europe
constitutional_home_protection: "yes (Constitution Art. 16)"
constitutional_communications_secrecy: "yes (Constitution Art. 17; private life Art. 15)"
home_search_authority: "judge: Criminal Procedure Law, Cap. 155, ss. 27-28; Constitution Art. 16(2)"
home_search_warrantless_exceptions: "express consent of the occupant; rescue of victims of violence or disaster (Constitution Art. 16(2)); statute also lets police enter where an offence punishable by more than two years is being, about to be or was recently committed, or help is requested (Cap. 155 s. 25(1)(b))"
provider_content_authority: "mixed: Cap. 155 s. 6 (investigator's written order to produce a document, no judge); recorded content of a private communication only by court warrant on the Attorney-General's application (Law 92(I)/1996 ss. 21-23)"
provider_metadata_authority: "judge: Law 183(I)/2007 s. 4 (court order, application approved by the Attorney-General; abduction cases first on the Attorney-General's written approval, court order within 48 hours); telecom providers only"
provider_subscriber_data_authority: "mixed: Cap. 155 s. 6 for a non-telecom holder; court order under Constitution Art. 17(2) and Law 183(I)/2007 s. 4 for electronic communications subscriber data"
hosted_service_in_scope: "likely: Cap. 155 s. 6 reaches any person holding a document and s. 27 any place; Laws 92(I)/1996 s. 5A and 183(I)/2007 bind only electronic communications providers"
interception_authority: "judge: Law 92(I)/1996 ss. 6, 8 (President of a District Court or Senior District Judge, on the Attorney-General's ex parte application)"
interception_capability_duty: "yes: electronic communications providers as defined in the electronic communications law (Law 92(I)/1996 s. 5A); not a hosting service"
data_retention_mandate: "yes: 6 months, providers of public electronic communications services or networks (Law 183(I)/2007 ss. 3, 13); Supreme Court held retention under it contrary to EU law in 2021 without annulling it (FRA summary)"
intelligence_access_without_court: "no: the intelligence service (KYP) needs the same court warrant on the Attorney-General's application (Law 92(I)/1996 ss. 6, 8); the KYP Law itself was not read"
gag_order: "yes: applications and warrants are sealed (Law 92(I)/1996 s. 14); providers must keep interception confidential (s. 5A(2))"
notice_to_person: "required-after (Law 92(I)/1996 s. 17: by the Attorney-General within 90 or 30 days; court may postpone or, for the interests of the Republic, dispense)"
compelled_decryption: "provider (Law 92(I)/1996 s. 5A(1) proviso: an electronic communications provider that encrypts must deliver in decoded form; nothing found for a hosting service or an individual)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: alleged unlawful monitoring of and spyware against an investigative journalist, not effectively investigated (US State Department, 2023 human rights report)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Cyprus_2013?lang=en", "http://www.cylaw.org/nomoi/enop/non-ind/0_155/full.html", "http://www.cylaw.org/nomoi/enop/non-ind/1996_1_92/full.html", "http://www.cylaw.org/nomoi/enop/non-ind/2007_1_183/full.html", "https://fra.europa.eu/en/caselaw-reference/cyprus-supreme-court-civil-applications-concerning-telephone-data-no-9718-12718", "https://fra.europa.eu/en/node/49395", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/cyprus/"]
saved_text: []
tags: [government-access, cy, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Cyprus: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/cy_cyprus.md).

This is research, not legal advice. It covers the area under the effective control of the Republic of Cyprus. The EU layer (Charter Arts. 7 and 8, the Court of Justice's data retention case law, the e-Evidence Regulation (EU) 2023/1543) is described in [the European Union note](eu_european-union.md) and applies in Cyprus.

## Plain summary

In Cyprus a search of your home generally needs a reasoned warrant from a judge. The law also lets police enter without a warrant in some situations, for example when a more serious offence is being or has just been committed there, or when someone inside asks for help. If your records sit on our servers in Cyprus, a police investigator can order us in writing to produce a document, and a judge can issue a search warrant for our premises. Intercepting communications, reading stored communications and obtaining telecom data all need a court order that the Attorney-General must seek or approve. Cyprus still tells telecom operators to keep traffic data for six months even though its Supreme Court found that retention unlawful under EU law; that duty does not apply to a hosting service like ours. The biggest caveat is that the production power needs no judge, and we could not confirm how it is applied to electronic records.

## Constitutional protection of the home and of communications

Constitution of 1960, English text on Constitute (as amended to 2013), read today:

- Art. 16(1): "Every person's dwelling house is inviolable." Art. 16(2): no entry or search "except when and as provided by law and on a judicial warrant duly reasoned or when the entry is made with the express consent of its occupant or for the purpose of rescuing the victims of any offence of violence or of any disaster".
- Art. 17(1): right to respect for, and secrecy of, correspondence and other communication. Art. 17(2): interference only as permitted by law, among others following a court order on the application of the Attorney-General, in the interests of the security of the Republic or for listed serious offences; and following a court order, for offences carrying five years or more, for access to electronic communication traffic and location data and data identifying the subscriber or user.
- Art. 15: respect for private and family life, with a list of permitted grounds of interference.

## Search and seizure in the home

Criminal Procedure Law, Cap. 155 (consolidated Greek text on CyLaw, read):

- s. 27: a judge who is satisfied "by written sworn statement" that there is reasonable cause to believe that a place holds anything connected with an offence, or that will provide evidence of one, may issue a search warrant authorising search and seizure. s. 28(1): the warrant bears the judge's signature, date and time and the judge's certificate of being reasonably satisfied that it is needed.
- s. 25(1)(b): a police officer may enter and search any place without a warrant if there is reason to believe that an offence punishable with more than two years' imprisonment is about to be, is being or has recently been committed there, if the occupier asks for police help, or if someone there asks for help and an offence appears to be in progress. How this sits with the narrower list in Constitution Art. 16(2) for dwellings was not researched.
- No rule specific to computers or stored data was found in Cap. 155.

## Access to data held by a service provider

- **Any holder, including a hosting service** (Cap. 155 s. 6): during an investigation the investigator may issue a written order requiring the person who has a document to produce it; refusal without reasonable cause is an offence punishable with up to three years' imprisonment. No judge is involved. Whether "document" covers electronic records, and whether the police use s. 6 or a s. 27 warrant against hosting providers, is unverified. On the wording, Tier 0 is likely in scope.
- **Recorded content of a private communication** (Law 92(I)/1996 ss. 21-23): access, inspection and taking need a court warrant issued on the Attorney-General's ex parte application.
- **Telecom traffic, location and subscriber data** (Law 183(I)/2007 s. 4): a police investigator must first obtain a court order, on a written application approved by the Attorney-General and supported by affidavit, for a "serious criminal offence" (a felony or an offence carrying five years or more). In an abduction the investigator may obtain data by letter with the Attorney-General's prior written approval and must obtain the court order within 48 hours. The provider must then hand over the data without delay (s. 5). "Service provider" means a provider of publicly available electronic communications services or a public communications network (s. 2), so Tier 0 is not covered.

## Interception and real-time collection

Law 92(I)/1996 on the Protection of the Secrecy of Private Communications (consolidated to Law 13(I)/2020, read): the Attorney-General, on the written request of the Chief of Police, the Commander of the intelligence service (KYP) or an investigator, applies ex parte to the court (s. 6); a "Judge" here is the President of a District Court or a Senior District Judge (s. 2); the warrant requires reasonable suspicion of an offence or of danger to the security of the Republic (s. 8(1)). Every provider must maintain suitable infrastructure or software for interception and give the Chief of Police and the KYP Commander the necessary facilities (s. 5A(1)); "provider" is defined by reference to the electronic communications law (s. 2). A hosting service is not such a provider.

## Data retention duties

Law 183(I)/2007 (read): each service provider must retain the listed traffic, location and identification data (ss. 3, 6-11) for six months (s. 13); retaining content is forbidden (s. 12); the data are destroyed at the end of the period (s. 14(2)(d)); the data protection commissioner supervises (s. 15). According to the EU Fundamental Rights Agency's case summary, the plenary Supreme Court held on 27 October 2021 (Civil Applications 97/2018 and others, "Hadjioannou") that retention under these provisions infringes Directive 2002/58/EC but did not annul the law; and on 30 July 2025 (Civil Application 78/2025) the Supreme Court upheld a court order giving police access to the identity behind an IP address, distinguishing Hadjioannou. The judgments themselves were not opened. The text on CyLaw is unchanged. None of this is addressed to a hosting service.

## Intelligence and national security access

The intelligence service obtains interception through the same court warrant on the Attorney-General's application (Law 92(I)/1996 ss. 6, 8). A three-member committee reviews the application of the Law and may inspect the premises, equipment and records of the KYP and the police on its own initiative or on complaint (s. 17A). The KYP Law was not read.

## Secrecy, notice and transparency

- Applications and warrants are sealed by the judge and disclosed only on the court's directions (Law 92(I)/1996 s. 14); providers and their staff must keep confidential anything learned in carrying out a warrant (s. 5A(2)).
- The Attorney-General must notify the affected person, if known and in the Republic, within 90 days of an interception warrant or 30 days of the execution of a stored-content warrant; the court may postpone this on listed public-interest grounds and may order no notification where the interception served the interests of the Republic (s. 17(1), (3), (3A)).
- No notice rule was found for a production order under Cap. 155 s. 6, and no rule on transparency reports.

## Compelled decryption and assistance

A provider that uses coding, compression or encryption must deliver what an interception warrant asks for "in decoded form" together with the original (Law 92(I)/1996 s. 5A(1), proviso). This binds electronic communications providers. No duty on a hosting service or on an individual to disclose keys or passwords was found in the laws read.

## Cross-border requests

Cyprus is bound by the e-Evidence Regulation and the European Investigation Order Directive; see [the European Union note](eu_european-union.md). A foreign request for interception is handled by the Attorney-General applying to the court (Law 92(I)/1996 s. 8A). Cyprus is stated to be a party to the Budapest Convention on the basis of a search summary of a Council document and of a Council of Europe country page that could not be opened. No CLOUD Act agreement was found.

## What MineDefender must build

- An intake check that distinguishes (a) an investigator's written production order under Cap. 155 s. 6, (b) a judge's search warrant with signature, date, time and certificate (ss. 27-28), and (c) a court warrant or order showing the Attorney-General's application or approval (Law 92(I)/1996 ss. 21-23; Law 183(I)/2007 s. 4); route (a) to counsel before answering, given the three-year penalty for unjustified refusal and the open question on electronic records.
- A secrecy flag and delayed-notice queue for sealed warrants (Law 92(I)/1996 s. 14); notification is the Attorney-General's task (s. 17).
- A per-request audit record and aggregate transparency counters.
- No retention duty and no interception-infrastructure duty applies to a hosting service (Law 183(I)/2007 s. 2; Law 92(I)/1996 ss. 2, 5A), so there is no conflict with "we keep nothing unless you ask".
- Hold the hosted copy encrypted under a customer-held key where possible: the decoding duty in s. 5A is on telecom providers, so this limits what we can hand over.
- Handling of European Production and Preservation Orders as set out in the EU note.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Cyprus.** If you use the hosted copy, a police investigator in Cyprus can order us in writing to produce records relevant to a criminal investigation, and a judge can issue a warrant to search for and seize them. Orders to intercept communications or to obtain telecom data need a court and the Attorney-General, and are addressed to telecom operators, which we are not. We may be required to keep a court warrant confidential. We are not required to keep your data for any minimum time. Authorities of other EU countries can also send us orders directly under EU rules.

**Your data in your home in Cyprus.** If you use LocalDefender, your records are on the box in your home and we hold no copy. Under the Constitution your home is inviolable, and a search generally needs a reasoned warrant from a judge. The exceptions are your consent, rescue, and certain cases the law allows the police to enter without a warrant, such as an offence in progress.

## Open points and uncertainty

- CyLaw's consolidated texts show Law 92(I)/1996 amended to 13(I)/2020 and Law 183(I)/2007 to 99(I)/2008; whether later amendments exist is unverified (a search found none).
- The Constitute text may not show the latest wording of Art. 17; the official Greek text was not compared.
- The 2021 and 2025 Supreme Court decisions are taken from Fundamental Rights Agency summaries, not the judgments.
- Unverified: whether Cap. 155 s. 6 is used for electronic records held by hosting providers; any statutory rule on searching computers.
- Not read: the KYP Law (referred to in Law 92(I)/1996 s. 17A), the Police Law, any law ratifying the Budapest Convention, the electronic communications law's provider definitions.
- Unverified: Budapest Convention and Second Additional Protocol status from the Council of Europe table (HTTP 403); national implementation of the e-Evidence package.
- Statutes were read in Greek; translations here are ours.
