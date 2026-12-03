---
type: GovernmentAccessLaw
title: "Algeria: government access to data"
description: "The Constitution requires a judicial warrant for home searches, but the prosecutor counts as a judicial authority; Law 09-04 makes service providers retain traffic data for one year and assist investigators in secret."
jurisdiction: "Algeria"
code: dz
region: MENA
constitutional_home_protection: "yes (Constitution 2020, Art. 48)"
constitutional_communications_secrecy: "yes (Constitution 2020, Art. 47)"
home_search_authority: "mixed: prior written authorisation of the public prosecutor or the investigating judge (Code of Criminal Procedure, Law 25-14, Art. 75)"
home_search_warrantless_exceptions: "written consent of the occupant in a preliminary enquiry (Art. 97); request of the head of the household or calls from inside for the time limits (Art. 78); no fully warrantless home search found in the articles read"
provider_content_authority: "mixed: 'competent judicial authority', in practice the prosecutor or investigating judge (Law 09-04, Arts. 4, 5, 10; Law 25-14, Art. 114)"
provider_metadata_authority: "mixed: authorities in charge of judicial enquiries, including judicial police acting under the Code (Law 09-04, Arts. 5, 10, 11)"
provider_subscriber_data_authority: "mixed: investigators under Law 09-04, Art. 10-11; a prosecutor's requisition to operators for subscriber identification appears in Law 25-14 (Art. 331 as read)"
hosted_service_in_scope: "likely: 'fournisseur de services' covers any entity offering communication through a computer system and any entity processing or storing data for such a service or its users (Law 09-04, Art. 2(d)); search powers reach any computer system in any case (Art. 5)"
interception_authority: "mixed: public prosecutor during enquiry, investigating judge once an investigation is open (Law 25-14, Art. 114); prosecutor general of Algiers for preventive surveillance (Law 09-04, Art. 4)"
interception_capability_duty: "unknown: providers must 'lend assistance' for real-time collection (Law 09-04, Art. 10); a build-capability duty in telecom law was not read"
data_retention_mandate: "yes: 1 year, all 'fournisseurs de services' (Law 09-04, Art. 11)"
intelligence_access_without_court: "yes: preventive surveillance for terrorism and state security is authorised for six months, renewable, by the prosecutor general at the Court of Algiers, not by a sitting judge (Law 09-04, Art. 4)"
gag_order: "yes: providers must keep requisitioned operations confidential under penalty (Law 09-04, Art. 10)"
notice_to_person: "not-required (no notice provision found in Law 09-04 or Law 25-14, Arts. 114-118)"
compelled_decryption: "both (Law 09-04, Art. 5 last paragraph: any person who knows the system or its protection measures may be requisitioned to assist)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: warrantless searches and frequent electronic surveillance (US State Department, 2023 Country Report on Human Rights Practices)"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Algeria_2020?lang=en", "https://www.joradp.dz/FTP/jo-francais/2025/F2025054.pdf", "https://archive.gazettes.africa/archive/dz/2009/dz-government-gazette-dated-2009-08-16-no-47.pdf", "http://web.archive.org/web/2id_/https://rm.coe.int/octocom-legal-profile-algeria/16809e5683", "http://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/algeria/", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: [docs/government_access/dz/dz_loi-25-14-code-procedure-penale_jo-2025-54_fr.pdf, docs/government_access/dz/dz_loi-09-04_jo-2009-47_fr.pdf]
tags: [government-access, dz, mena]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Algeria: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/dz_algeria.md).

## Plain summary

In Algeria the police generally need a prior written authorisation from the public prosecutor or an investigating judge before they search a home, and the Constitution says a search needs a warrant from the "competent judicial authority". A company that stores data for users of a communication service must keep traffic data for one year, must help investigators and must hand over what it keeps, and it must keep the request secret. The authorisation usually comes from a prosecutor, not from an independent court. For terrorism and state security, surveillance can be authorised for six months at a time by one senior prosecutor in Algiers. The biggest caveat is the mandatory one-year retention duty: it conflicts with a service that promises to keep nothing unless the customer asks.

## Constitutional protection of the home and of communications

- Constitution of 2020, Art. 47 (read in English translation): everyone has the right to protection of private life and to "the confidentiality of his correspondence and private communications in all their forms"; these rights "shall not be infringed except by reasonable order of the judicial authority"; protection of personal data is a fundamental right.
- Art. 48: the State guarantees the inviolability of the domicile; no search except under the law; "A search may only be effectuated by virtue of a warrant issued by the competent judicial authority."
- The Constitution does not say "judge". The Code treats the public prosecutor as a judicial authority able to give the authorisation (see below).

## Search and seizure in the home

- The governing text is the new Code of Criminal Procedure, Law No. 25-14 of 3 August 2025 (Journal Officiel No. 54 of 13 August 2025), read in the French gazette text. It replaces Ordinance 66-155.
- Art. 75: judicial police officers may enter and search a home only "sur autorisation écrite et préalable du procureur de la République ou du juge d'instruction", which they must show before entering. The authorisation must state the offence and the address, on pain of nullity, and the operation runs under the direct control of the magistrate. The same applies in flagrante delicto cases.
- Art. 78: searches may not start before 5 a.m. or after 8 p.m., except at the request of the head of the household, calls from inside, or where the law provides otherwise. For a list of serious offences, which includes "infractions liées aux technologies de l'information et de la communication", terrorism, drugs and corruption, searches may take place at any hour in any dwelling on prior written authorisation of the prosecutor (Art. 76, in the two-column layout as read).
- Art. 97 (preliminary enquiry): searches and seizures need the express, handwritten consent of the occupant; Arts. 75 to 78 also apply.
- Computers: Law No. 09-04 of 5 August 2009, Art. 5, lets judicial authorities and judicial police officers "acting within the Code of Criminal Procedure" access a computer system and stored data "y compris à distance", and extend the search to another system reachable from the first after informing the judicial authority. Art. 6 allows copying instead of seizing hardware; Art. 7 allows blocking access to data.

## Access to data held by a service provider

- Law 09-04, Art. 2(d) (read in the gazette): "fournisseurs de services" are (1) any public or private entity offering its users the ability to communicate by means of a computer or telecommunications system, and (2) "toute autre entité traitant ou stockant des données informatiques pour ce service de communication ou ses utilisateurs". This is not limited to licensed telecom operators.
- Art. 10: providers must assist the authorities in charge of judicial enquiries with real-time collection of content and must make available the data they are bound to retain under Art. 11.
- Stored content on a provider's servers can also be reached by search of the system under Art. 5.
- Law 25-14 contains a provision (Art. 331 as read, in the section on the national economic and financial prosecution pole) allowing the prosecutor to require an operator or electronic communications service provider to give subscriber identification data. A general production-order article for all offences was not located.
- No express expedited preservation order was found; the Council of Europe legal profile of 2020 (secondary) notes the same and relies on the general retention duty.

## Interception and real-time collection

- Law 25-14, Art. 114: for a list of serious offences (including ICT offences), the public prosecutor may authorise interception of telecommunications and audio or image capture, including covert entry into a dwelling at any hour; once a judicial investigation is open the investigating judge authorises. Art. 116: written, up to four months, renewable. Art. 117: any qualified agent of a public or private telecommunications body may be requisitioned for the technical side.
- Law 09-04, Arts. 3-4: electronic surveillance needs written authorisation of the competent judicial authority; allowed for prevention of terrorism and state security offences, threats to systems, enquiries where other means are insufficient, and foreign mutual assistance requests.

## Data retention duties

- Law 09-04, Art. 11: providers "s'engagent à conserver" user identification data, terminal data, technical characteristics with date, time and duration of each communication, data on supplementary services, and data identifying recipients and addresses of sites visited. Period: one year from recording. Failure that obstructs an enquiry is punished with six months to five years of prison and a fine of 50,000 to 500,000 DA; legal persons are fined.
- No court ruling striking this down was found.

## Intelligence and national security access

- Law 09-04, Art. 4(a) and third paragraph: for preventing terrorist or subversive acts and offences against state security, the authorisation is given to officers of the national body created by Art. 13 by the prosecutor general at the Court of Algiers, for six months, renewable.
- The US State Department reports that the law requires providers to cooperate with the Defence Ministry and that a ministry unit carries out preventive surveillance. The decrees organising the national body were not read today.

## Secrecy, notice and transparency

- Law 09-04, Art. 10, second paragraph: providers must keep confidential the operations they carry out on requisition and related information, under the penalties for breach of secrecy of the investigation.
- No duty to notify the person afterwards was found in the provisions read. No rule on transparency reports was found; aggregate reporting is not expressly addressed.

## Compelled decryption and assistance

- Law 09-04, Art. 5, last paragraph: the searching authorities may requisition "toute personne connaissant le fonctionnement du système informatique en question ou les mesures appliquées pour protéger les données" to assist and give all necessary information.
- Rules on authorisation of encryption products were not confirmed today (unverified).

## Cross-border requests

- Algeria is not listed as a party, signatory or invited state to the Budapest Convention on the Council of Europe list (archived snapshot of 14 August 2026).
- Law 09-04, Art. 5: data stored abroad is obtained through the foreign authorities under international agreements and reciprocity. Arts. 16-18: mutual assistance for electronic evidence; a request is refused if it would harm national sovereignty or public order.
- No CLOUD Act executive agreement with the United States: none is listed for this country on the US Department of Justice CLOUD Act resources page (opened 2026-11-19).

## What MineDefender must build

- Legal-process intake that checks for a written authorisation or requisition from the public prosecutor or an investigating judge, naming the offence (Law 25-14, Arts. 75, 114, 116; Law 09-04, Art. 4).
- A decision record on whether the instance is a "fournisseur de services" under Law 09-04, Art. 2(d); if it is, Art. 11 imposes one-year retention of traffic and identification data. This conflicts with "we keep nothing unless you ask" and must be resolved by local counsel before any deployment in Algeria; it may mean no instance should be deployed there.
- The owner rule (delete only on the customer's request) and the one-year minimum can collide when a customer asks for deletion inside the year; this needs a documented legal position (Art. 11).
- A sealed per-request audit record and a delayed-notice queue, because customer notification is barred by the confidentiality duty (Law 09-04, Art. 10).
- Transparency counters kept internally; publish only after counsel confirms that aggregate figures do not breach Art. 10.
- A procedure for requisitions to explain the system or its protection measures (Law 09-04, Art. 5); holding only metadata and no customer keys limits what can be produced.
- Refer foreign requests to mutual assistance channels (Law 09-04, Arts. 16-18).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Algeria.** Algerian law lets the public prosecutor or an investigating judge order us in writing to give investigators the connection records we hold for you, and lets authorised officers search our systems. The law generally obliges service providers to keep connection data for one year and to keep such requests secret, so we may be unable to tell you. For terrorism and state security matters, surveillance can be authorised by a senior prosecutor without a court hearing.

**Your data in your home in Algeria.** To search your home and the devices in it, the police generally need a prior written authorisation from the public prosecutor or an investigating judge, or your written consent. Searches generally take place between 5 a.m. and 8 p.m., but for some serious offences they can take place at any hour. Independent reports say searches without authorisation have occurred.

## Open points and uncertainty

- Unverified: whether Law 09-04 has been amended since 2009, and the current decrees on the national ICT crime body.
- Unverified: telecom law duties on operators to maintain interception capability (Law 18-04 was not read); encryption authorisation rules.
- The article numbers 76 and 331 were read from a two-column gazette text where columns interleave; check against a clean copy.
- Whether Art. 11 retention applies to a hosted metadata store that is not itself a communication service is a legal question not settled by the text.
- This note is research, not legal advice.
