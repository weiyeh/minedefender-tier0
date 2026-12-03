---
type: GovernmentAccessLaw
title: "Laos: government access to data"
description: "A home search needs a written order from the public prosecutor or a people's court, with an urgency exception; service providers must keep traffic data at least 90 days and preserve data on a police or prosecutor order."
jurisdiction: "Laos"
code: la
region: Asia-Pacific
constitutional_home_protection: "yes (Constitution as amended 2025, Art. 43: no home search 'without a warrant from the public prosecutor or people's court, except in cases specified by law')"
constitutional_communications_secrecy: "unknown (no correspondence clause found in the English text read)"
home_search_authority: "mixed: public prosecutor or people's court, Law on Criminal Procedure Art. 51 (2004 text)"
home_search_warrantless_exceptions: "'necessary and urgent cases', reported to the public prosecutor within 24 hours (Art. 51, 2004 text)"
provider_content_authority: "mixed: head of the police investigation organisation or public prosecutor, Law on Prevention and Combating Cyber Crime 2015 Arts. 45-46"
provider_metadata_authority: "mixed: head of the police investigation organisation or public prosecutor, same law Arts. 45-46"
provider_subscriber_data_authority: "unknown: no separate rule found"
hosted_service_in_scope: "likely: Arts. 40 and 45 bind 'service providers' and 'sectors having duties of data and information management'; the definition article was not read"
interception_authority: "unknown: not found in the texts read"
interception_capability_duty: "unknown: Law on Telecommunications not read"
data_retention_mandate: "yes: computer traffic data at least 90 days (365 days 'in case of having no connection system'), service providers (Law on Prevention and Combating Cyber Crime 2015 Art. 40(1))"
intelligence_access_without_court: "unknown: no intelligence statute found; ordinary searches already need no court (prosecutor's order suffices)"
gag_order: "unknown: providers may not disclose consumers' data without authorisation (Art. 40(4)); nothing on secrecy of orders read"
notice_to_person: "unknown (building searches are held in the presence of the owner, village head and two witnesses, Art. 52, 2004 text)"
compelled_decryption: "unknown (none found)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: none retrieved today; no Freedom on the Net report covers Laos and no other secondary source was read"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Laos_2025?lang=en", "https://www.wipo.int/wipolex/en/legislation/details/5796", "https://laocert.gov.la/ftp_upload/Cyber_Crime_Law_EnVersion.pdf", "https://dig.watch/resource/laos-law-on-prevention-and-combating-cyber-crime-2015", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, la, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Laos: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/la_laos.md).

## Plain summary

The Lao Constitution says a home may not be searched without a warrant from the public prosecutor or a people's court, except in cases the law specifies. The criminal procedure law repeats this and allows a search without an order in "necessary and urgent cases", reported to the prosecutor within 24 hours. So a prosecutor, not only a judge, can authorise a search. For the hosted copy, the 2015 cybercrime law forbids service providers to delete traffic data before 90 days and lets the head of a police investigation unit or a prosecutor order data to be preserved. That 90-day rule conflicts with a service that keeps nothing unless the customer asks. Much of the law could only be read in old or partial texts, so this note is of low confidence.

## Constitutional protection of the home and of communications

Constitution as amended in 2025, Art. 43 (primary, English text on Constitute Project): Lao citizens have the right to personal safety and dignity "including life, body, reputation, and home. They may not be arbitrarily arrested, detained, or have their homes searched without a warrant from the public prosecutor or people's court, except in cases specified by law." No clause on secrecy of correspondence or on personal data was found by keyword search of that text; this may be a gap in the search rather than in the Constitution.

## Search and seizure in the home

Law on Criminal Procedure (primary, but in the 2004 text endorsed by the National Assembly's Law Committee, on WIPO Lex; the law was revised later and the current text was not obtained):

- Art. 51: "Searches may be conducted only when there is an order in writing from the public prosecutor or the people's court, except in necessary and urgent cases", in which case the search "shall be reported to the public prosecutor within twenty-four hours".
- Art. 52: a building search (houses, offices, hotels) is made "in the presence of the head of village administration, the house owner, and at least two witnesses"; for an enterprise, in the presence of its representative.
- Art. 54: a record of the search is drawn up.
- No article specific to computers was found in the 2004 text.

## Access to data held by a service provider

Law on Prevention and Combating Cyber Crime, No. 61/NA of 15 July 2015 (primary: English version on the Lao CERT site, a scanned document read from page images, Arts. 39-49 only):

- Art. 45: when there is sufficient evidence of a cyber crime, "the head of investigation organization of police or public prosecutor shall issue the ordinance of opening of investigation". In an emergency, the same officials "shall issue an ordinance for protection and storage [of] computer's data and information as well [as] computer traffic data". "Service providers or sectors having duties of data and information management have obligations of protection and storage [of] the prescribed data and information in good condition till the final process of cyber crime case procedure".
- Art. 46: the investigating body coordinates with the post and telecommunication sector "in order to search and trace information and evidence", applying the Law on Criminal Procedure.
- Art. 40(3): service providers may not supply "incorrect data and information to officials and authorities concerned"; Art. 40(4): they may not disclose "data and information of service consumers without any authorizing".

The law does not split content, traffic and subscriber data, and no court is involved at these stages. The definition of "service provider" was not read.

## Interception and real-time collection

No interception provision was found in the pages and texts read. The Law on Telecommunications was not read. Unknown.

## Data retention duties

Law on Prevention and Combating Cyber Crime Art. 40(1) (primary): service providers are prohibited from "deleting computer traffic data before ninety days in case of having connection system and three hundred sixty five days of having no connection system". Art. 40(2): they may not delete "data and information of any user causing damages before ninety days". No court ruling on these duties was found.

## Intelligence and national security access

Nothing found. Art. 48 names the Ministry of Post and Telecommunications as the managing body for cybercrime prevention, coordinating with the Ministries of National Defence and Public Security. No oversight body was identified.

## Secrecy, notice and transparency

Art. 41(3) forbids officials to send or transfer traffic or consumer data except for case procedure. Nothing was found on forbidding a provider to tell a customer, on later notice to the person, or on transparency reports.

## Compelled decryption and assistance

Nothing found in the pages read.

## Cross-border requests

Laos is not among the parties to the Budapest Convention (secondary: Wikipedia list as of May 2026; the Council of Europe profile for Laos refused access). No CLOUD Act agreement. International cooperation provisions of the 2015 law were not read.

## What MineDefender must build

- A decision before deployment: Art. 40(1) forbids a service provider to delete traffic data before 90 days. If Tier 0 is a "service provider", this conflicts with "we keep nothing unless you ask" when a customer asks for deletion sooner, and may mean an instance should not be deployed here. Counsel must read the definition article and the current text.
- An intake check that a preservation or investigation ordinance is issued by the head of a police investigation organisation or a public prosecutor (Art. 45), and that a search order is in writing from a prosecutor or people's court (Law on Criminal Procedure Art. 51), or that urgency was invoked and reported.
- A preservation workflow that keeps the named data "till the final process" of the case (Art. 45).
- A per-request audit record and transparency counters.
- Customer notification only after counsel confirms how Art. 40(4) and any secrecy rule apply; a delayed-notice queue meanwhile.
- A presence procedure for searches at our premises: a company representative should attend (Art. 52).

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing are the current Law on Criminal Procedure (only the 2004 text was read), the definitions and the remaining parts of the 2015 cybercrime law, the Law on Telecommunications, and any rule on interception or on telling customers about requests. What can be said accurately today: the Constitution requires a warrant from the public prosecutor or a people's court to search a home, except in cases the law specifies, and the cybercrime law requires service providers to keep traffic data for at least 90 days and to preserve data when police investigators or a prosecutor order it.

## Open points and uncertainty

- Current Law on Criminal Procedure (revisions after 2004): not obtained.
- 2015 cybercrime law: only Arts. 39-49 read, from a scan; definitions, penalties and international cooperation not read. Ministry decisions of 2017 not read.
- Law on Telecommunications, any interception or intelligence law, Law on Electronic Data Protection in relation to state access: not read.
- Constitutional protection of correspondence: not found, unverified.
- No secondary source on practice was read today.
- Budapest status from a secondary list.
