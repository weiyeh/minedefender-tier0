---
type: GovernmentAccessLaw
title: "Qatar: government access to data"
description: "The Constitution protects privacy, the home and correspondence 'except according to the provisions of law'; under the Cybercrime Law the Public Prosecution orders searches, real-time collection and production of any data, and every service provider must keep user information for a year."
jurisdiction: "Qatar"
code: qa
region: MENA
constitutional_home_protection: "limited (Permanent Constitution Art. 37)"
constitutional_communications_secrecy: "limited (Permanent Constitution Art. 37)"
home_search_authority: "prosecutor: Cybercrime Prevention Law 14/2014 Art. 14 (places relevant to a cybercrime); Criminal Procedure Code 23/2004 not read"
home_search_warrantless_exceptions: "unknown (Criminal Procedure Code not read; flagrante delicto reported by a secondary guide)"
provider_content_authority: "prosecutor: Cybercrime Prevention Law 14/2014 Arts. 17, 18, 21(1)"
provider_metadata_authority: "prosecutor: Cybercrime Prevention Law 14/2014 Arts. 17, 18"
provider_subscriber_data_authority: "prosecutor: Cybercrime Prevention Law 14/2014 Arts. 18, 21(1)"
hosted_service_in_scope: "yes: 'service provider' is any person 'enabling users to communicate through information technology or processing any storing of information' (Art. 1)"
interception_authority: "prosecutor: Cybercrime Prevention Law 14/2014 Art. 17 (order to promptly collect or record data, traffic data or content)"
interception_capability_duty: "yes: service providers must cooperate with and help the competent authority collect and record data and traffic data when ordered (Art. 21(5))"
data_retention_mandate: "yes: user information for one year, all service providers; other data 90 days on request, renewable (Cybercrime Prevention Law 14/2014 Art. 21(3), (4))"
intelligence_access_without_court: "unknown: State Security Service law not read; ordinary criminal access already needs no court"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown (Art. 18 production order covers 'any other thing that would be helpful'; no express key rule found)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported (no source on practice was opened today)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Qatar_2003?lang=en", "https://sherloc.unodc.org/cld/uploads/res/document/the-cybercrime-prevention-law_html/Qatar_Cybercrime_Law_unofficial_translation.pdf", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: [docs/government_access/qa/qa_cybercrime-law-14-2014_en.pdf]
tags: [government-access, qa, mena]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Qatar: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/qa_qatar.md).

## Plain summary

Qatar's Cybercrime Prevention Law treats a company that stores information for users as a "service provider" and puts duties on it. It must keep information about its users for one year, hand over whatever the Public Prosecution orders, and help the authorities collect data. The Public Prosecution, not a judge, issues these orders and the warrants to search places and systems. A hosted copy in Qatar would therefore be subject to compulsory retention of user information, which sits badly with our promise to keep nothing you have not asked us to keep. The general criminal procedure code, which governs ordinary home searches, could not be opened today.

## Constitutional protection of the home and of communications

Permanent Constitution of 2004 (English on Constitute, read). Art. 37: "Human privacy is inviolable. No person can be subjected to any interference in his private matters, or his family's affairs, or his residence, or his correspondence ... except according to the provisions of law, and in the manner stipulated therein." Art. 36: no search except according to law. No judicial order is required by the text. Constitutional amendments approved by referendum in November 2024 were not checked against these articles (unverified).

## Search and seizure in the home

- Cybercrime Prevention Law, Law No. 14 of 2014 (unofficial English translation by a law firm, hosted by UNODC SHERLOC, read). Art. 14: "The public prosecution or any investigation officer authorized thereby may search people, places and other information systems which are relevant to the crime. The search warrant shall be reasoned and specific, and may be renewed multiple times".
- The Criminal Procedure Code, Law No. 23 of 2004, governs searches of homes generally. The official database returned no text to scripted access. A secondary guide says a residential search generally needs Public Prosecution authorisation, with an exception for flagrante delicto (commercial legal guide found by search; not relied on in the frontmatter).

## Access to data held by a service provider

Law 14/2014, read:

- Art. 1: service provider means "any natural or legal person enabling users to communicate through information technology or processing any storing of information". "User information" covers the type of service, technical requirements and service period, and identity-type data held by the provider.
- Art. 18: "The Public prosecution may order any relevant person to present it with any relevant devices, tools, equipment, electronic data or information, traffic data, content information or any other thing that would be helpful in uncovering the truth."
- Art. 21(1): a service provider must present "all the data and information necessary to uncover the truth where so is ordered by the public prosecution".
- Art. 20: professional confidentiality is no excuse, save professional obligations provided by law.
- All three categories (content, traffic, user information) follow the same rule: a prosecutor's order.
- Preservation, Art. 21(4): providers keep data, traffic data and content "on a temporary and urgent basis" for 90 days, renewable, on request of the competent body or the investigating authorities.

## Interception and real-time collection

Art. 17: the Public Prosecution "may issue an order to promptly collect or record any electronic information or data, any traffic data or any content information as long as it deems so necessary for the investigations." Art. 21(5): providers must cooperate and help collect and record data and traffic data "if so is ordered by judicial authorities". Telephone interception under the Criminal Procedure Code was not read.

## Data retention duties

Art. 21(3): a service provider shall "keep user information for a year". Art. 22(3) separately requires state bodies to keep information technology data and user data for at least 120 days. Existing providers were given six months to comply (promulgation Art. 2). No court ruling on these duties was found.

## Intelligence and national security access

Not established. The "competent authority" under the Law is a unit of the Ministry of Interior (Art. 1). The State Security Service law and the Law on Protection of Society were not read.

## Secrecy, notice and transparency

No rule on secrecy of orders, notice to the user or transparency reports was found in the Law. Art. 28 requires confidentiality of foreign assistance requests where the requesting state asks for it.

## Compelled decryption and assistance

No express decryption rule. Arts. 18 and 21(5) (produce anything helpful; cooperate and help) could be used to demand access assistance.

## Cross-border requests

Not a party to the Budapest Convention (secondary: Wikipedia). No CLOUD Act agreement (secondary). Arts. 23 to 30 and following of Law 14/2014 provide mutual legal assistance through the Public Prosecutor, on treaty or reciprocity, with dual criminality; evidence collected abroad is admissible (Art. 16). A 2025 amendment (Law 11/2025) added an Art. 8 bis on privacy offences (secondary: law-firm note found by search).

## What MineDefender must build

- Retention conflict, flagged: Art. 21(3) obliges a hosted instance to keep user information for one year. If "user information" covers our account and service records, we could not honour a deletion request for them inside that year. Confirm the scope with local counsel before deploying; this may be a reason not to deploy in Qatar. Connection metadata itself appears to fall under the 90-day on-request rule (Art. 21(4)), not the standing duty.
- Intake check: a reasoned, specific order or warrant of the Public Prosecution (Arts. 14, 17, 18, 21(1)); record the officer authorised to execute it.
- A preservation function for 90-day holds, renewable (Art. 21(4)); deletion requests for held data are queued and logged.
- Capability to assist in collecting and recording data when ordered (Art. 21(5)); document what is technically possible so nothing bespoke is built.
- Per-request audit record; delayed-notice queue as default because the Law is silent on notice.
- Check whether the Ministry of Interior requires registration of service providers under the implementing decisions (promulgation Arts. 2, 3).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Qatar.** If you choose a hosted copy in Qatar, the law treats us as a service provider. We must keep information about you as a user of the service for one year, and we must hand over any data we hold when the Public Prosecution orders it; a judge's approval is generally not required. The authorities can also ask us to preserve data for 90 days at a time and to help collect it. The law does not say whether we may tell you, so we may be unable to.

**Your data in your home in Qatar.** If you keep your data only on the box in your home, we hold nothing and cannot hand anything over. In a cybercrime investigation the Public Prosecution can issue a reasoned and specific warrant to search places and computer systems. The general rules for searching homes are in the Criminal Procedure Code, which we were not able to read; treat this paragraph as incomplete.

## Open points and uncertainty

- Criminal Procedure Code 23/2004 (home search, telephone interception, notice) was not read; the home-search fields rest on the Cybercrime Law alone (unverified beyond that).
- The Cybercrime Law was read in a 2014 unofficial translation; later amendments other than the reported 2025 one were not checked.
- Telecommunications Law 34/2006, State Security Service Law 5/2003 and implementing decisions of the Minister of Interior were not read.
- The Qatar Financial Centre has its own data protection rules but not its own criminal procedure (not verified today).
- This note is research, not legal advice.
