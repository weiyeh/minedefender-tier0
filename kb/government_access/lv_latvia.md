---
type: GovernmentAccessLaw
title: "Latvia: government access to data"
description: "The Constitution protects private life, home and correspondence; a home search needs an investigating judge, but an investigator or prosecutor can demand information in writing from any company, including the hosted copy, without a judge."
jurisdiction: "Latvia"
code: lv
region: Europe
constitutional_home_protection: "yes (Satversme art. 96)"
constitutional_communications_secrecy: "yes (Satversme art. 96, correspondence)"
home_search_authority: "judge: Criminal Procedure Law s. 180(1) (investigating judge or court)"
home_search_warrantless_exceptions: "emergency: decision of the person directing the proceedings, an investigator needing a prosecutor's consent, reported to the investigating judge by the next working day (s. 180(3), (5)); search of a detained person (s. 180(4))"
provider_content_authority: "mixed: Criminal Procedure Law s. 190 (written request of the person directing the proceedings, no judge); s. 192(2) and s. 219 (investigating judge) for preserved data and covert search of a data system"
provider_metadata_authority: "mixed: s. 192(1) for telecom retained data (investigator with a prosecutor's consent, prosecutor with a higher-ranking prosecutor's consent); s. 190 for other holders"
provider_subscriber_data_authority: "prosecutor: s. 192(1) for electronic communications merchants (investigator with prosecutor's consent); s. 190 for other holders"
hosted_service_in_scope: "yes: ss. 190 and 191 apply to any natural or legal person and any owner, possessor or keeper of an electronic information system; retention and interception-point duties bind electronic communications merchants only"
interception_authority: "judge: Criminal Procedure Law ss. 212, 218, 220 (investigating judge); Operational Activities Law s. 7(4) (Supreme Court justice)"
interception_capability_duty: "yes: electronic communications merchants install and maintain interception points at their own expense on written request of the Director of the Constitution Protection Bureau (Electronic Communications Law s. 19, clause 5)"
data_retention_mandate: "yes: 18 months, electronic communications merchants (Electronic Communications Law s. 99(4))"
intelligence_access_without_court: "yes: retained telecom data for up to 30 days in total on approval of the head of the operational body; longer periods need a district court judge; content measures need a Supreme Court justice (Operational Activities Law ss. 7(4), 9(5))"
gag_order: "yes: electronic communications merchants may not disclose that retained data were requested (Electronic Communications Law s. 99(6)); pre-trial information is disclosed only with permission of the investigator or prosecutor (Criminal Procedure Law s. 396(1))"
notice_to_person: "required-after (Operational Activities Law s. 24.1(1), with wide exceptions in s. 24.1(2); no general notice rule found in the Criminal Procedure Law sections read)"
compelled_decryption: "unknown (Criminal Procedure Law s. 219(3) obliges the person overseeing a system to provide necessary information; no express key-disclosure rule read)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Latvia_2018?lang=en", "https://likumi.lv/ta/en/en/id/107820", "https://likumi.lv/ta/id/107820-kriminalprocesa-likums", "https://likumi.lv/ta/id/334345", "https://likumi.lv/ta/en/en/id/57573", "https://likumi.lv/ta/id/146481", "https://lvportals.lv/dienaskartiba/392338-latvija-atbalsta-vienotu-es-regulejumu-elektronisko-sakaru-datu-saglabasana-2026"]
saved_text: [docs/government_access/lv/lv_criminal-procedure-law_en.html, docs/government_access/lv/lv_operational-activities-law_en.html, docs/government_access/lv/lv_electronic-communications-law-2022_lv.html]
tags: [government-access, lv, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Latvia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/lv_latvia.md).

This is a working summary for engineering planning, not legal advice. Texts were read on likumi.lv, the official legislation site. The Criminal Procedure Law (CPL) was read in the official English translation, which is valid to 31 March 2026 and does not include amendments of 26 February, 16 April, 1 October and 29 October 2026; ss. 180, 191 and 192 were compared with the current Latvian text and match. The Operational Activities Law (OAL) English translation is valid to 8 June 2026 and omits an amendment of 14 May 2026. The Electronic Communications Law of 2022 (ECL) was read in Latvian. EU-level rules are in the [EU layer](eu_european-union.md).

## Plain summary

In Latvia the Constitution protects your private life, home and correspondence. To search a home the authorities generally need a decision of an investigating judge, with an emergency exception that a judge reviews afterwards. A copy of your data on our servers in Latvia is easier to reach: the investigator or prosecutor running a criminal case can demand information from any company in writing, without a judge, and can order us to freeze data for 30 days. Covert access to a system and interception need a judge. The biggest caveat is that Latvia keeps an 18-month data retention duty for telecom companies and lets security bodies obtain up to 30 days of that telecom data on the approval of their own head; neither rule is aimed at a hosting service like ours.

## Constitutional protection of the home and of communications

Satversme art. 96: "Everyone has the right to inviolability of his or her private life, home and correspondence" (primary, English text on Constitute). The article does not itself require a judge; art. 116 allows restrictions by law (art. 116 not re-read today). There is no separate personal data article. The Charter applies through the [EU layer](eu_european-union.md).

## Search and seizure in the home

CPL, primary:

- s. 179(1): a search is the search "by force" of premises where there are reasonable grounds to believe the object sought is there.
- s. 180(1): "A search shall be conducted with a decision of an investigating judge or a court decision", on a proposal of the person directing the proceedings.
- s. 180(3): in emergency cases where delay risks destruction or concealment of what is sought, or escape, the search is done on a decision of the person directing the proceedings; an investigator needs a prosecutor's consent.
- s. 180(5): the investigating judge must be informed not later than the next working day and reviews legality; evidence from an illegal search is inadmissible.
- s. 186-187: "removal" of a known object or document from a known holder needs only a decision of the person directing the proceedings.
- s. 219: covert search of a data system, see below.

## Access to data held by a service provider

- Any holder, any information (s. 190(1)): the person directing the proceedings may request "from natural or legal persons, in writing, objects, documents and information", "including in the form of electronic information and document that is processed, stored or transmitted using electronic information systems". No judge is involved. If it is not supplied in time, a removal or search follows (s. 190(2)). This is the main Tier 0 route.
- Preservation (s. 191): the person directing the proceedings may order "the owner, possessor or keeper of an electronic information system", expressly including but not limited to electronic communications merchants, to store specified data unchanged and inaccessible to other users, for up to 30 days; an investigating judge may extend by up to 30 days.
- Disclosure of preserved data (s. 192(2)): on a decision of an investigating judge or with the data subject's consent.
- Telecom retained data, including traffic and subscriber data (s. 192(1)): an investigator with the consent of a prosecutor, or a prosecutor with the consent of a higher-ranking prosecutor, may require an electronic communications merchant to disclose data retained under the ECL. No judge. At trial, the court (s. 192(3)).
- Covert search of a system (s. 219(1), (3)): on a decision of an investigating judge; the person who oversees the system must provide necessary information, keep the data intact and unavailable to other users, and is notified of the duty not to disclose an investigative secret.
- Scope: an "electronic communications merchant" is a merchant entitled to provide a public electronic communications network and service (ECL s. 1, clause 12). Tier 0 is not one, but it is a "keeper of an electronic information system" under ss. 190-191 and 219.

## Interception and real-time collection

- Special investigative actions need a decision of an investigating judge (s. 212(1)); in emergencies they may start with a prosecutor's consent and the judge's decision by the next working day (s. 212(4)).
- Control of means of communication (s. 218) and interception of transmitted data (s. 220): on a decision of an investigating judge.
- Capability: a merchant must, on the written request of the Director of the Constitution Protection Bureau, install, maintain and upgrade at its own expense an "interception point", handed free of charge to operational bodies (ECL s. 19, clause 5; definition s. 1, clause 43).

## Data retention duties

ECL s. 99(4): the electronic communications merchant keeps "saglabajamie dati" (data to be retained) for 18 months and hands them on request to pre-trial investigation bodies, operational bodies, state security institutions, the prosecution and courts (s. 99(1)). The categories are in ss. 100-101 (number-based interpersonal communications and internet access). After the period the data are erased, with listed exceptions (s. 99(8)). This is general retention of the kind the CJEU has ruled on; see the [EU layer](eu_european-union.md). No Latvian court ruling striking it down was found; LV portals (official state portal) reported in July 2026 that Latvia supports an EU-wide retention framework. The duty does not bind a hosting service.

## Intelligence and national security access

OAL, primary (English translation):

- s. 7(4): monitoring of correspondence, acquisition of stored information by technical means, wiretapping and covert entry are done only "with the approval of the Chief Justice of the Supreme Court or a Justice of the Supreme Court specially authorised", for up to three months, renewable.
- s. 7(5): in urgent cases involving serious crime or real danger they may begin with a prosecutor's approval; a judge's approval must follow on the next working day and within 72 hours.
- s. 9(5): acquisition of retained data from electronic communications merchants is done "with the approval of the head (chief) of the institution" or an authorised official; where the data requested for one person exceed 30 days in total, a specially authorised district court judge must approve.
- s. 35: oversight by the Prosecutor General and specially authorised prosecutors.

## Secrecy, notice and transparency

- Telecom gag: the merchant has no right to disclose that retained data were requested or handed over, or about whom (ECL s. 99(6)).
- Criminal proceedings: information acquired in pre-trial proceedings is divulged only with the permission of the investigator or prosecutor, who warns the person in writing of criminal liability (CPL s. 396(1)); a system keeper is told of the duty of non-disclosure (s. 219(3)).
- Notice: after an operational proceeding ends, the body informs the person against whom a special-method measure was used (OAL s. 24.1(1)), unless one of seven broad grounds applies, such as harm to national security or to criminal proceedings (s. 24.1(2)). No equivalent notice rule was found in the CPL sections read; s. 231 lets participants ask a judge for access to unattached materials.
- Transparency reports: no provision found.

## Compelled decryption and assistance

CPL s. 219(3) requires the person overseeing a system to "provide the necessary information" and preserve the data; s. 190 requires any person to supply requested information. No provision expressly compelling disclosure of keys or passwords, and no encryption licensing rule, was found in the texts read.

## Cross-border requests

- Budapest Convention: the Saeima's law accepting the Convention and its first Additional Protocol is listed as in force on likumi.lv (primary, title and status read). Latvia is treated as a party; the deposit date was not confirmed.
- Second Additional Protocol (CETS 224): reported by Council of Europe pages (via search summary) as signed by Latvia on 12 December 2024; no ratification found. Unverified.
- CPL s. 219(2.1): data stored outside any state's jurisdiction but reachable through the system named in the judge's decision may be accessed without a new decision.
- No bilateral CLOUD Act agreement was found. e-Evidence Regulation (EU) 2023/1543: see the [EU layer](eu_european-union.md); national implementing provisions were not checked.

## What MineDefender must build

- Legal-process intake with two tiers: a written request from the investigator or prosecutor directing a named criminal case is enough for production under CPL s. 190; disclosure of data frozen under s. 191 needs an investigating judge's decision or the customer's consent (s. 192(2)).
- A preservation function that freezes a named customer's hosted copy unchanged for 30 days, extendable by 30 on a judge's decision, and never deletes on our own initiative (s. 191).
- A per-request audit record: case number, requesting official, section relied on, deadline, what was handed over.
- A non-disclosure flag and delayed-notice queue: we may tell the customer only with the permission of the investigator or prosecutor while pre-trial proceedings run (s. 396(1), s. 219(3)).
- A procedure for staff asked to assist a covert system search (s. 219(3)), limited to what the judge's decision covers.
- No retention conflict found: the 18-month duty in ECL s. 99 binds electronic communications merchants. Tier 0 must not register or operate as one in Latvia, or the duty and the interception-point duty (s. 19, clause 5) would apply and conflict with keeping only what the customer asks.
- Transparency counters by legal basis; have counsel confirm aggregate publication is compatible with s. 396.
- Minimising the hosted copy matters more here than elsewhere, because s. 190 lets a non-judicial official demand whatever we hold.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Latvia.** If you use the hosted copy, your connection records are stored on our servers in Latvia. The investigator or prosecutor in charge of a criminal case can require us in writing to hand over information we hold; Latvian law does not require a judge for that request. They can also order us to keep your data unchanged for up to 30 days. Covert access to our systems requires a decision of an investigating judge. While an investigation is running we may be forbidden to tell you about a request. We hold connection metadata only, never the content of your communications, and we hand over only what a valid request requires.

**Your data in your home in Latvia.** If you use LocalDefender, the records are in your home and we hold nothing. The Constitution protects the inviolability of your home. A search generally needs a decision of an investigating judge. In an emergency the official in charge may search first, with a prosecutor's consent where required, and a judge must be informed by the next working day and checks whether the search was lawful. Officials may also ask you in writing to hand over information.

## Open points and uncertainty

- CPL amendments of 26 February, 16 April, 1 October and 29 October 2026 are not in the English text read; only ss. 180, 191 and 192 were checked against the current Latvian text. Sections 190, 212, 218-220 and 396: currency unverified.
- OAL amendment of 14 May 2026 not read.
- Whether "removal" (ss. 186-187) or a written request (s. 190) may be used inside a home without a judge was not analysed.
- The laws on the state security institutions (Constitution Protection Bureau, State Security Service, Defence Intelligence and Security Service) and the Cabinet rules on requesting retained data (ECL s. 99(5)) were not read.
- Budapest Convention deposit date and Second Additional Protocol status: unverified (Council of Europe site returned HTTP 403).
- Compelled decryption: nothing express found; not confirmed absent.
- Practice: no secondary report on departures from the written law was consulted. The Constitutional Court case 2024-01-01 (a reference to the CJEU, listed by the EU Fundamental Rights Agency) was seen in search results only and not read.
