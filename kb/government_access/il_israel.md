---
type: GovernmentAccessLaw
title: "Israel: government access to data"
description: "Basic Law: Human Dignity and Liberty protects privacy and the home; a judge issues search warrants, computer-search orders and production orders, while security agencies obtain telecom data and wiretaps on ministerial or internal authority."
jurisdiction: "Israel"
code: il
region: MENA
constitutional_home_protection: "yes (Basic Law: Human Dignity and Liberty s. 7(b), (c); limitation clause s. 8)"
constitutional_communications_secrecy: "yes (Basic Law: Human Dignity and Liberty s. 7(d); limitation clause s. 8)"
home_search_authority: "judge: Criminal Procedure (Arrest and Search) Ordinance [New Version] 1969 s. 23"
home_search_warrantless_exceptions: "felony being or just committed there; occupant or person inside calls for police help; pursuit of a fugitive (s. 25(a)(1)-(4)); until 30 June 2027 also recordings or cameras evidencing serious crime, on officer approval (s. 25(a)(5))"
provider_content_authority: "judge: Arrest and Search Ordinance ss. 23, 23A (computer material), 43 (production summons)"
provider_metadata_authority: "judge: Communications Data Law 2007 s. 3 (Magistrates' Court) for licensed telecom providers, police officer for 24 hours if urgent (s. 4); judge under Ordinance s. 43 for others"
provider_subscriber_data_authority: "mixed: Communications Data Law ss. 3, 4, 6 (bulk identification file on demand of head of police investigations), 9"
hosted_service_in_scope: "unclear: the Communications Data Law and the security duties bind 'authorised providers' under the Communications Law (telecom licensees and registrants); a hosting service that is not one is reached by a judge's order under Ordinance ss. 23A and 43"
interception_authority: "mixed: Wiretap Law 1979 s. 6 (president of a District Court, felonies), s. 7 (Police Commissioner, 48 hours if urgent), s. 4 (minister, state security)"
interception_capability_duty: "yes: authorised telecom providers, on a Prime Minister's directive (Communications Law 1982 s. 13(b)(2))"
data_retention_mandate: "yes: period set in unpublished Prime Minister's rules, authorised telecom providers only (General Security Service Law 2002 s. 11(e)); no general statutory period"
intelligence_access_without_court: "yes: the Israel Security Agency receives telecom data under Prime Minister's rules and uses it on its own head's permit (GSS Law s. 11); security wiretaps on a minister's permit (Wiretap Law s. 4)"
gag_order: "yes: an authorised provider may not reveal a transfer of communications data unless a court orders otherwise, 2 years' imprisonment (Communications Data Law ss. 5, 11(a)); security directives are secret (Communications Law s. 13(d))"
notice_to_person: "not-required (none found in the laws read)"
compelled_decryption: "unknown (no provision found in the laws read; the encryption control order was not read)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: police use of spyware beyond their statutory powers was reported and investigated from 2022; bills to legalise it were pending (Times of Israel, Jerusalem Post, 2024)"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Israel_2013?lang=en", "https://he.wikisource.org/wiki/חוק-יסוד:_כבוד_האדם_וחירותו", "https://he.wikisource.org/wiki/פקודת_סדר_הדין_הפלילי_(מעצר_וחיפוש)", "https://he.wikisource.org/wiki/חוק_סדר_הדין_הפלילי_(סמכויות_אכיפה_–_נתוני_תקשורת)", "https://he.wikisource.org/wiki/חוק_האזנת_סתר", "https://he.wikisource.org/wiki/חוק_שירות_הביטחון_הכללי", "https://he.wikisource.org/wiki/חוק_התקשורת_(בזק_ושידורים)", "https://versa.cardozo.yu.edu/node/548", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://jpost.com/israel-news/politics-and-diplomacy/article-828962"]
saved_text: [docs/government_access/il/il_communications-data-law-2007_he.txt, docs/government_access/il/il_arrest-and-search-ordinance_he.txt, docs/government_access/il/il_wiretap-law-1979_he.txt]
tags: [government-access, il, mena]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Israel: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/il_israel.md).

## Plain summary

In Israel the police generally need a judge's warrant to search a home, and a judge's order that expressly allows it before they may go into a computer. A company that holds data can be ordered by a judge to produce it, so a copy on our servers in Israel is reachable through a court. Licensed telecom companies are under a stricter regime: a Magistrates' Court order for traffic, location and subscriber data, a police officer's 24-hour permit in urgent cases, and secret duties towards the security services. Security wiretaps are authorised by a minister, not a court. Whether a hosting service like ours counts as an "authorised provider" under the telecom rules is the main open question.

## Constitutional protection of the home and of communications

Israel has no single constitution. Basic Law: Human Dignity and Liberty (1992), s. 7 (Hebrew text and Constitute English, read): (a) everyone has a right to privacy and intimacy; (b) "There shall be no entry into the private premises of a person who has not consented thereto"; (c) no search of private premises, body or effects; (d) "no violation of the confidentiality of conversation, or of the writings or records of a person". Section 8 allows limitation only by a law befitting the values of the state, for a proper purpose, and to an extent no greater than required. The Basic Law does not itself require a judge; ordinary statutes do. Section 12 lets emergency regulations restrict these rights for a proper purpose and time.

## Search and seizure in the home

Criminal Procedure (Arrest and Search) Ordinance [New Version] 5729-1969 (consolidated Hebrew text, current to a 2026 amendment, read).

- s. 23: a judge may issue a warrant to search any house or place where needed to secure an object for an investigation or trial, or where the judge has grounds to believe it holds stolen goods or an object connected with an offence, or that an offence is being committed against a person there.
- s. 25(a): a police officer may enter and search without a warrant where (1) there are grounds to believe a felony is being committed there or was just committed; (2) the occupier asks for police help; (3) a person there asks for help and an offence is believed in progress; (4) the officer is pursuing a person evading arrest.
- s. 25(a)(5), a temporary provision in force from 20 July 2026 to 30 June 2027: warrantless search for recordings or a camera that may be evidence of a serious crime (10 years or more, extortion, protection money) where delay would defeat the search, on written approval of an officer of chief inspector rank, with reports to the Knesset.
- s. 23A: penetration of computer material is a search and is done "only by order of a judge under section 23 that expressly states the permission to penetrate computer material", with purposes and conditions set so as not to infringe privacy more than necessary.
- s. 24(b): an object not named in the warrant may be seized if an offence concerning it is reasonably suspected, and brought before the judge. s. 32A governs copying of computer material.

## Access to data held by a service provider

- Any holder: s. 43 of the Ordinance: a judge who finds production of an object necessary or desirable for an investigation or trial "may summon any person" believed to hold it to produce it. Stored content on a hosting service is reached through ss. 23A and 43, both judicial.
- Telecom providers: Criminal Procedure (Enforcement Powers: Communications Data) Law 5768-2007 (Hebrew, read). "Communications data" means location, subscriber and traffic data, "excluding the content" of a message (s. 1). s. 3: a Magistrates' Court may, on a written request supported by affidavit from an authorised police officer or other investigating authority (military police, police internal investigations, Securities Authority, Competition Authority, Tax Authority), permit receipt of data from the database of an authorised provider for saving life, detecting, investigating or preventing offences, finding offenders, or forfeiture, if privacy is not infringed more than necessary. s. 4: an authorised officer (chief superintendent or above) may permit it without a court for up to 24 hours where a felony or a life is at stake and there is no time; reported quarterly to the Attorney General. s. 6: the head of police investigations may demand from telephony and internet access providers a file of all subscribers' identification data and antenna maps, kept in a confidential police database (s. 7). s. 9: other investigators may obtain identification data on written request.
- The Supreme Court upheld the Law in HCJ 3809/08 Association for Civil Rights in Israel v. Israel Police (28 May 2012), reading s. 3 as limited to concrete offences and s. 4 as for extreme, urgent cases (English abstract on Versa, read).
- "Authorised provider" is defined by the Communications (Telecommunications and Broadcasting) Law 5742-1982 as a telecom licensee or a person entered in the register. No preservation order was found.

## Interception and real-time collection

Wiretap Law 5739-1979 (Hebrew, read). s. 6: the president of a District Court, or an authorised deputy, may permit a wiretap on a police request for detecting, investigating or preventing felonies, ex parte, for up to three months, renewable. s. 7: the Police Commissioner may permit an urgent wiretap for 48 hours, notifying the Attorney General, who may cancel it. s. 4: for state security, a minister (Prime Minister or Defence Minister) permits wiretaps at the written request of the head of a security authority, three months, renewable, with annual figures to a Knesset committee. Communications Law s. 13(b)(2): the Prime Minister may direct an authorised provider to install equipment, adapt its facilities and give security forces access.

## Data retention duties

No general statutory retention period was found. General Security Service Law 5762-2002 s. 11(e): the Prime Minister sets, in rules, how long authorised providers keep the categories of data the Agency needs. The rules are not published. The duty binds authorised telecom providers.

## Intelligence and national security access

GSS Law s. 11(b)-(d): the Prime Minister may rule that categories of information in authorised providers' databases, including communications data but not conversation content, must be transferred to the Israel Security Agency; use requires a permit from the head of the Agency, valid up to six months; reports go quarterly to the Prime Minister and Attorney General and annually to the Knesset committee for the Agency. No court is involved. Oversight is ministerial, the Attorney General and a Knesset subcommittee.

## Secrecy, notice and transparency

Communications Data Law s. 5: an authorised provider or its employee "shall not disclose to the subscriber or to any other person" a transfer of communications data, unless a court decides otherwise; penalty two years (s. 11(a)). Communications Law s. 13(d): information about a Prime Minister's directive is privileged. No duty to notify the person afterwards was found. For an order under s. 43 of the Ordinance no statutory gag was found; a court may impose one.

## Compelled decryption and assistance

No key-disclosure provision was found in the laws read. Communications Law s. 13(b)(2) compels technical assistance from authorised providers. Israel regulates dealing in encryption under a 1974 control order (not read).

## Cross-border requests

Israel is a party to the Budapest Convention (secondary: Wikipedia list of parties; accession in 2016). Its status under the Second Additional Protocol was not established. No CLOUD Act agreement (secondary). Foreign requests otherwise run under the International Legal Assistance Law 1998 (not read).

## What MineDefender must build

- Intake check: for our records, a judge's summons or warrant (Ordinance ss. 23, 23A, 43); verify the court and that a computer-material order says so expressly (s. 23A(b)).
- Determine before deployment whether the instance is an "authorised provider" (licence or registration under the Communications Law). If it is, add: Magistrates' Court orders under s. 3, written 24-hour officer permits under s. 4 (verify rank, expiry), bulk subscriber-file demands (s. 6), a statutory gag (s. 5), and possible secret security directives and retention rules (Communications Law s. 13; GSS Law s. 11).
- Retention conflict, flagged: only if we are an authorised provider could unpublished retention rules under GSS Law s. 11(e) apply; that would conflict with keeping nothing unless asked. Structure the service so it is not a telecom service.
- Per-request audit record; delayed-notice queue for requests covered by s. 5 or by a court's secrecy order; notify the customer otherwise.
- Transparency counters by legal basis; nothing read forbids aggregate reporting for a non-telecom host.
- Minimise the hosted copy: metadata only, so "content" orders yield nothing.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Israel.** If you choose a hosted copy, it sits on servers in Israel. The police and other investigating authorities generally need an order from a judge to make us produce it or to search our systems. Israel's security services have wider powers over licensed telecom companies, exercised without a court; we do not believe we are such a company, but this has not been confirmed. Where a court or the law forbids it, we will not be able to tell you about a request; otherwise we will.

**Your data in your home in Israel.** If you keep your data only on the box in your home, we hold nothing and cannot hand anything over. The police generally need a judge's warrant to search your home, and a warrant that expressly covers computers to examine the box. They may enter without a warrant in limited cases, such as a serious crime in progress, a call for help from inside, or the pursuit of a fugitive, and until mid-2027 in some urgent cases involving recordings of serious crime.

## Open points and uncertainty

- Whether a hosting service must register as an authorised provider under the Communications Law was not determined (unverified).
- The Prime Minister's rules under GSS Law s. 11 and directives under Communications Law s. 13 are secret.
- The encryption control order, the Computers Law 1995, the International Legal Assistance Law and military orders applying in the occupied territories were not read.
- Bills on police spyware and on the security agency's powers were pending in 2024 to 2026; final passage was not confirmed (one search).
- Statutes were read in the consolidated Hebrew text on Hebrew Wikisource, which tracks the official gazette but is not itself official.
- This note is research, not legal advice.
