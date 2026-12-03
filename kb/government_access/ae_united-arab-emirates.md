---
type: GovernmentAccessLaw
title: "United Arab Emirates: government access to data"
description: "The Constitution protects the home and communications 'as provided in law'; the Public Prosecution, not a judge, issues home search warrants, searches information systems and orders any holder to hand over items, with Attorney General approval for interception."
jurisdiction: "United Arab Emirates"
code: ae
region: MENA
constitutional_home_protection: "limited (Constitution Art. 36)"
constitutional_communications_secrecy: "limited (Constitution Art. 31)"
home_search_authority: "prosecutor: Criminal Procedures Law (Federal Decree-Law 38/2022) Arts. 54, 72"
home_search_warrantless_exceptions: "flagrante delicto with cogent evidence (Art. 54); request for help from inside or serious danger to life or property (Art. 3)"
provider_content_authority: "prosecutor: Criminal Procedures Law Arts. 73(1), 76"
provider_metadata_authority: "prosecutor: Criminal Procedures Law Arts. 73(1), 76"
provider_subscriber_data_authority: "prosecutor: Criminal Procedures Law Art. 76; telecom licence conditions reported but not read"
hosted_service_in_scope: "yes: the production power covers 'any person having possession of any item' (Art. 76) and the search power covers any information system (Art. 73(1)); no provider definition limits it"
interception_authority: "prosecutor: Criminal Procedures Law Art. 73(2), with prior approval of the Attorney General"
interception_capability_duty: "unknown: reported as a licence condition for the incumbent telecom operator (Freedom House 2024); not read in primary text"
data_retention_mandate: "unknown (none in the Criminal Procedures Law or Cybercrime Law read; call-log storage reported as a telecom licence condition)"
intelligence_access_without_court: "unknown: the State Security legislation is not published in the sources reached; ordinary criminal access already needs no court"
gag_order: "yes: disclosing information learned from a search is punishable (Criminal Procedures Law Art. 63); investigations are confidential (Art. 67)"
notice_to_person: "required-after (Art. 77(1), seized correspondence only, unless prejudicial to the investigation)"
compelled_decryption: "unknown (no express duty found; Art. 76 production order backed by the penalty for refusing to testify; using encryption to conceal evidence is an offence, Cybercrime Law Art. 16)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom House, Freedom on the Net 2024, calls state surveillance 'widespread' and says it is unclear whether there is any meaningful legal oversight"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/United_Arab_Emirates_2009?lang=en", "https://legaladviceme.com/legislation/174/uae-federal-decree-law-38-of-2022-promulgating-criminal-procedures-law", "https://assets.adgm.com/download/assets/Federal%2BDecreeLaw%2BNo%2B34%2Bof%2B2021%2BOn%2BCountering%2BRumors%2Band%2BCybercrimes.pdf/7b3c845c864f11ef8ccdca0b2c1f6c13", "https://freedomhouse.org/country/united-arab-emirates/freedom-net/2024", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: [docs/government_access/ae/ae_cybercrime-fdl-34-2021_en.pdf]
tags: [government-access, ae, mena]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# United Arab Emirates: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ae_united-arab-emirates.md).

## Plain summary

In the UAE the Public Prosecution, not a court, decides most questions of access to data. A prosecutor can search any information system and order any person or company holding relevant items to hand them over, so a copy on our servers in the UAE is reachable on a prosecutor's order. Police generally need a written warrant from the Public Prosecution to search a home, except where a crime is caught in the act or someone inside calls for help. Recording conversations needs the Attorney General's approval, again not a judge's. The law does not set out notice to the person in most cases, and independent reports describe surveillance as widespread with little visible oversight.

## Constitutional protection of the home and of communications

Constitution of 1971 (as amended), English text on Constitute, read today.

- Art. 36: "A man's housing is inviolable. A person may not enter another person's house without the permission of those living in that house except in such cases and conditions as may be provided in the law."
- Art. 31: "Freedom of communication by post, telegraph and other means of communication and the secrecy thereof are guaranteed in accordance with the law."
- Neither requires a judicial order. There is no general privacy or data protection article.

## Search and seizure in the home

Criminal Procedures Law, Federal Decree-Law No. 38 of 2022, in force 1 March 2023 (read in an English translation hosted by a private legislation site; the official portal refused scripted access; an amendment by Federal Decree-Law 45/2023 is reported and was not checked).

- Art. 3: officers may enter an inhabited place only in the cases the law specifies, where those inside seek help, or where serious danger to life or property is expected.
- Art. 54(1): a judicial police officer may search the accused's home only on "a written search warrant issued by the Public Prosecution", unless the crime is caught in flagrante delicto and there is cogent evidence that items are concealed there.
- Art. 55: the search is limited to items relating to the crime, but incidental finds are seized.
- Art. 72: the prosecutor may search the accused's home and any place, and another person's residence on "strong indications".
- Art. 73(1): the prosecutor "may search the devices, networks, equipment, media, electronic supports, information systems, computer programs, or any technical means whenever the investigation so requires", personally or through experts. This is the rule specific to computers and it has no further threshold.

## Access to data held by a service provider

- Art. 76: "The Prosecutor may order that any person having possession of any item required to be seized or reviewed submit the same"; disobedience carries the penalty for refusing to testify. Together with Art. 73(1) this covers stored content, traffic data and subscriber data alike, held by anyone. The law does not grade the categories and requires no judge.
- The Cybercrime Law (Federal Decree-Law No. 34 of 2021, English text read) defines "service provider" as any person "providing users with IT-based access to the information network", but uses the term for content blocking and takedown orders (Arts. 62 to 64, 66), not for data production. It contains no production, preservation or retention regime. Art. 18 punishes anyone managing a website, account or information system who conceals or tampers with digital evidence.
- No preservation order was found.
- The free zones (DIFC, ADGM) have their own civil and data protection law but federal criminal law and procedure apply there (not verified in a primary text today).

## Interception and real-time collection

Art. 73(2) Criminal Procedures Law: "Subject to prior approval of the Attorney General, the Prosecutor may monitor and record the conversations, including wired and wireless communications." No offence threshold or maximum duration appears in the article as read. Freedom House reports that the incumbent operator's licence requires it to store call logs and to have equipment giving the regulator access for "public interest, safety, and national security" (secondary; licence not read).

## Data retention duties

No statutory retention mandate was found in the two laws read. A licence-based duty on telecom operators is reported (above). Whether any such duty reaches a hosting service is not established.

## Intelligence and national security access

The State Security apparatus operates under federal legislation that was not available in the sources reached. Cybercrime Law Art. 66(2) lets the Attorney General order blocking of websites that threaten national security. No oversight body was identified. Treat intelligence access as unconstrained by any published judicial control.

## Secrecy, notice and transparency

- Art. 63 Criminal Procedures Law: anyone who learns information through a search and discloses it to an unauthorised person is punished as for disclosure of secrets. Art. 67 makes investigation procedures confidential.
- Art. 77(1): seized correspondence addressed to the accused is communicated to him or copied "as soon as practically possible, unless the same is prejudicial to the progress of the investigation". No general notice duty for data taken from a provider.
- No rule permitting or forbidding transparency reports was found.

## Compelled decryption and assistance

No express key-disclosure provision was found. Art. 76 (hand over on order) and Art. 73(1) (experts may be assigned to search systems) are the levers. Cybercrime Law Art. 16 makes it an offence to use encryption with intent to conceal evidence of a crime under that law; Art. 64 says a contractual or legal duty to a third party is no defence to disobeying an order under that law.

## Cross-border requests

Not a party to the Budapest Convention (secondary: Wikipedia list of parties as of May 2026). No CLOUD Act agreement (secondary). The Cybercrime Law applies to acts outside the UAE in listed cases, including crimes affecting state security (extraterritoriality article near the end of the Law, read). Foreign requests go through mutual legal assistance (Federal Law 39/2006, not read).

## What MineDefender must build

- Intake check: a written order of the Public Prosecution (Arts. 54, 72, 73, 76); for interception, evidence of Attorney General approval (Art. 73(2)). No court order will be offered and none can be insisted on.
- Assume all categories we hold (connection metadata, account data) can be demanded on the same order (Arts. 73(1), 76).
- Per-request audit record kept confidential (Arts. 63, 67).
- Delayed-notice queue as the default: treat every request as confidential until the prosecution confirms otherwise; never promise notice.
- Never alter or remove data after a request arrives except as ordered (Cybercrime Law Art. 18); this does not conflict with deletion on a customer's earlier request, but a deletion request arriving after an order must be held and logged.
- Before deploying, establish whether hosting needs a TDRA licence or registration and whether any licence carries retention or lawful-access equipment duties (unverified); a retention condition would conflict with keeping nothing unless asked.
- Minimise the hosted copy: there is no statutory ceiling on a prosecutor's demand.
- Transparency counters: keep internally; publish only after local advice.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in the United Arab Emirates.** If you choose a hosted copy, it sits on servers in the UAE. A public prosecutor can order us to hand over what we hold about you, and can have our systems searched, without a judge's approval. We will generally not be allowed to tell you while an investigation is under way. We hold connection records only, never the content of your traffic, and we will tell you about a request where the law lets us.

**Your data in your home in the United Arab Emirates.** If you keep your data only on the box in your home, we hold nothing and cannot hand anything over. The police generally need a written warrant from the Public Prosecution to search your home. They may enter without one if a crime is discovered in the act and there is strong evidence, if someone inside asks for help, or if there is serious danger to life or property.

## Open points and uncertainty

- The Criminal Procedures Law was read in an unofficial English translation; the official text and the 2023 amendment were not compared (unverified).
- Telecommunications Law (Federal Decree-Law 3/2003), TDRA licences, the State Security law and Federal Law 39/2006 on judicial cooperation were not read (unverified).
- Any 2024 to 2026 amendment to the Cybercrime Law (one is reported as Federal Law 5/2024) was not checked.
- Licensing position of a pure hosting service is not established.
- Budapest and CLOUD Act status rest on secondary sources.
- This note is research, not legal advice.
