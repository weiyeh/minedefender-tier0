---
type: GovernmentAccessLaw
title: "Taiwan: government access to data"
description: "A judge signs search warrants and interception warrants; traffic records generally need a court access warrant, with exceptions for listed serious crimes where a prosecutor's approval is enough, and telecom enterprises must keep records."
jurisdiction: "Taiwan"
code: tw
region: Asia-Pacific
constitutional_home_protection: "limited (Constitution Art. 10 freedom of residence, read with Arts. 22 and 23; no express warrant clause)"
constitutional_communications_secrecy: "yes (Constitution Art. 12)"
home_search_authority: "judge: Code of Criminal Procedure Arts. 128, 128-1 (search warrant signed by a judge, on a prosecutor's application)"
home_search_warrantless_exceptions: "incident to arrest (CCP Art. 130); pursuit, arrest or crime in progress inside a dwelling (Art. 131 para. 1); prosecutor's urgent search where evidence may be destroyed within 24 hours, reported to court within 3 days (Art. 131 paras. 2-3); voluntary consent (Art. 131-1)"
provider_content_authority: "judge: CCP Arts. 122, 128 (search of electromagnetic records) and Art. 133-1 (seizure not incident to search needs a judge's ruling, with urgency exception in Art. 133-2)"
provider_metadata_authority: "mixed: court access warrant (Communication Security and Surveillance Act Art. 11-1 paras. 2-3); prosecutor's own authority for listed serious crimes (Art. 11-1 para. 4)"
provider_subscriber_data_authority: "police: CSSA Art. 11-1 para. 1 (prosecutors and judicial police officers, no court)"
hosted_service_in_scope: "unclear: CSSA duties fall on 'telecommunications enterprises and those who set up public telecommunications networks'; a hosting service is reachable by an ordinary search warrant in any case"
interception_authority: "mixed: judge for criminal cases (CSSA Art. 5); head of the national intelligence authority for foreign-force targets, with approval of a dedicated high court judge where the target has a registered address in Taiwan (Art. 7)"
interception_capability_duty: "yes: telecommunications enterprises and operators of public telecommunications networks must have systems with surveillance-assistance functions (CSSA Art. 14 para. 4)"
data_retention_mandate: "yes: duty to keep communication user information, communications records and designated network traffic records, telecommunications enterprises; period set by regulation and not confirmed (CSSA Art. 14-1)"
intelligence_access_without_court: "yes: CSSA Art. 7 warrants are issued by the head of the national intelligence authority; no judge is needed for targets without a registered address in Taiwan"
gag_order: "yes: non-officials who learn secret information through their duties and leak it face up to two years' imprisonment (CSSA Art. 27)"
notice_to_person: "required-after (CSSA Art. 15; CCP Art. 153-7 for tracking measures)"
compelled_decryption: "unknown (no provision found in the texts read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2025 scores Taiwan 3 of 6 on state surveillance (C5); the 2024 CSSA amendment widened access to network traffic records (Taipei Times)"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Taiwan_2005?lang=en", "https://law.moj.gov.tw/LawClass/LawAll.aspx?pcode=C0010001", "https://law.moj.gov.tw/ENG/LawClass/LawAll.aspx?pcode=K0060044", "https://law.moj.gov.tw/LawClass/LawAll.aspx?pcode=K0060044", "https://taipeitimes.com/News/taiwan/archives/2024/07/14/2003820789", "https://freedomhouse.org/country/taiwan/freedom-net/2025"]
saved_text: []
tags: [government-access, tw, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Taiwan: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/tw_taiwan.md).

This note is research, not legal advice. The Code of Criminal Procedure was read in Chinese (version amended 13 May 2026); the Communication Security and Surveillance Act in the Ministry of Justice English translation (amended 31 July 2024).

## Plain summary

In Taiwan a search of a home, and of electronic records, generally needs a warrant signed by a judge. To take records from a hosted copy on our servers, investigators would generally use such a warrant or a judge's seizure ruling. If the law treats us as a telecommunications enterprise, other rules apply as well: traffic records generally need a court "access warrant", but for a long list of serious crimes a prosecutor can obtain them without a court, and basic subscriber details can be obtained by prosecutors and police directly. Telecommunications enterprises must also keep these records. Prosecutors may search without a warrant in defined urgent cases and must report to the court within three days. The person concerned is generally told after surveillance ends.

## Constitutional protection of the home and of communications

- Art. 10: "The people shall have freedom of residence and of change of residence." There is no express inviolability-of-the-home or warrant clause (primary, English on Constitute).
- Art. 12: "The people shall have freedom of privacy of correspondence."
- Art. 22 guarantees other freedoms and rights; Art. 23 allows restriction only by law and where necessary. Privacy and data self-determination are derived from Art. 22 by the Constitutional Court (not read today).

## Search and seizure in the home

- Code of Criminal Procedure (CCP) Art. 122: the person, things, electromagnetic records and dwelling of an accused or suspect may be searched when necessary; those of a third party only with probable cause.
- Art. 128: a search requires a search warrant stating the case, the target, the place or electromagnetic records and the validity period; "the search warrant is signed by a judge". Art. 128-1: the prosecutor applies to the court in writing; judicial police apply with the prosecutor's permission.
- Exceptions: search of the person and immediate surroundings on arrest (Art. 130); entry to a dwelling when arresting or pursuing a person believed to be inside, or where a crime is evidently being committed inside in urgent circumstances (Art. 131 para. 1); a prosecutor's urgent search where there is probable cause that evidence will be forged, altered, destroyed or hidden within 24 hours (Art. 131 para. 2). These must be reported to the court within three days; the court may revoke within five days, and the evidence may then be excluded (Art. 131 paras. 3-4). Voluntary consent, recorded in writing (Art. 131-1).
- Seizure not incident to a search requires a judge's ruling, unless the item is evidence or the rights holder consents (Art. 133-1); urgent seizure is allowed (Art. 133-2 para. 3). An owner, holder or custodian may be ordered to produce a seizable item (Art. 133 para. 3).
- Tracking technology: location tracking, mobile-device identification and non-intrusive surveillance of private spaces are regulated in Arts. 153-1 to 153-8, generally with a court permit and notice to the person afterwards (Art. 153-7).

## Access to data held by a service provider

- Stored records held by any company: search warrant for electromagnetic records (CCP Arts. 122, 128), production order (Art. 133 para. 3) or seizure ruling (Art. 133-1).
- Communication Security and Surveillance Act (CSSA) Art. 3-1 defines "communications records" (numbers, time, length, location), "communications user information" (name, ID number, number and application details) and, since 2024, "network traffic records" (device identifiers, internet address and location, time, traffic volume and packet counts, domain names, application types and protocols).
- Subscriber data: prosecutors and judicial police officers may obtain it where facts show it is necessary and relevant (Art. 11-1 para. 1). No court.
- Communications records and network traffic records: the prosecutor applies in writing to the court for an access warrant; police apply through the prosecutor; in an emergency the application is made within 24 hours afterwards (Art. 11-1 paras. 2, 3, 5).
- Exception: for offences punishable by at least ten years and a long list of others (robbery, fraud, extortion, computer security offences, narcotics, organised crime, money laundering, national security, election offences and more), the records may be obtained on the prosecutor's authority, and the access-warrant paragraphs "shall not apply" (Art. 11-1 para. 4).
- Scope: the duties to keep and to assist fall on "telecommunications enterprises and those who set up public telecommunications networks" (Arts. 14, 14-1). Whether a hosting service is one of these was not established. MineDefender's data is, in substance, network traffic records.

## Interception and real-time collection

- CSSA Art. 5: an interception warrant for offences punishable by at least three years and listed offences, where the content is relevant and other methods are inadequate. The warrant is issued by a court (procedure in Art. 5, not re-read in detail). Art. 6: urgent interception for listed offences, with the court to issue a warrant within 48 hours or the interception stops.
- Art. 14 para. 2: telecommunications and postal enterprises must assist, including by providing facilities and staff. Art. 14 para. 4: their systems "should be equipped with the functions required to provide surveillance assistance", within reasonable technical and economic limits. Fines of NT$500,000 to 5,000,000 (Art. 31).

## Data retention duties

- CSSA Art. 14-1: telecommunications enterprises and operators of public telecommunications networks "have the obligation to keep and assist in obtaining" communication user information and communications records, and network traffic records as designated; designated operators must have systems able to keep and retrieve network traffic records. The retention period is left to regulations, which were not read.
- No court ruling striking this down was found.

## Intelligence and national security access

- CSSA Art. 7: to collect intelligence on foreign forces or hostile foreign forces, the head of the national intelligence authority may issue the interception warrant. Where the target has a registered permanent address in Taiwan, a dedicated high court judge must approve, except in an emergency, when approval is sought afterwards and the measure stops if not granted within 48 hours.
- Statistics on Art. 7 surveillance are reported to the Legislative Yuan but not published online (Art. 16-1).

## Secrecy, notice and transparency

- Art. 27: non-officials who learn secret information through their duties, or hold information obtained by surveillance, and leak it without good cause face up to two years' imprisonment or a fine. This covers provider staff.
- Art. 15: when surveillance ends, the enforcement agency reports to the court, which notifies the person, unless notice would interfere with the purpose; the position is reviewed every three months.
- Art. 16-1: annual statistics on interception and on Art. 11-1 access are published online. Nothing found forbids a provider's aggregate transparency report.
- The search warrant procedure is not public (CCP Art. 128 para. 4).

## Compelled decryption and assistance

- No duty to hand over keys or passwords was found in the CCP or CSSA texts searched. No encryption licensing rule was found (not exhaustively searched).

## Cross-border requests

- Taiwan is not a party to the Budapest Convention (it does not appear in the list of ratifying states, Wikipedia as of May 2026) and no CLOUD Act agreement was found.
- Rules on mutual legal assistance and on disclosure to foreign authorities were not researched.

## What MineDefender must build

- Intake that accepts stored records only against a judge-signed search warrant or a judge's seizure ruling (CCP Arts. 128, 133-1), and that records any urgent prosecutor search so the three-day court report can be checked (Art. 131 para. 3).
- A classification decision with counsel: if Tier 0 is a telecommunications enterprise or public network operator, CSSA Art. 14-1 imposes a duty to keep exactly the kind of records we hold, and Art. 14 para. 4 a surveillance-capability duty. That would conflict with "we keep nothing unless you ask" and may mean we should not deploy there under that classification.
- For Art. 11-1 requests: check for a court access warrant, or record the listed offence relied on under para. 4.
- Confidentiality handling for surveillance-related requests (Art. 27), with a held-notice queue.
- A per-request audit record and transparency counters.
- Minimisation works for search warrants: only what we hold can be seized.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Taiwan.** If your records are stored on our servers in Taiwan, investigators generally need a warrant signed by a judge to search for and take them. In defined urgent cases a prosecutor may act first and must report to the court within three days. If the law treats us as a telecommunications enterprise, prosecutors may obtain traffic records without a court for a list of serious crimes, and we may be required to keep such records. We may be prohibited from telling you about surveillance-related requests.

**Your data in your home in Taiwan.** A search of your home generally requires a warrant signed by a judge. The exceptions are an arrest or pursuit, a crime in progress, a prosecutor's urgent search to stop evidence being destroyed, and your own voluntary consent, which you may refuse. If your data is kept only on a device in your home, we hold nothing and cannot be asked to hand it over.

## Open points and uncertainty

- Unverified: whether a hosting or online service is a "telecommunications enterprise" under the Telecommunications Management Act, and the retention periods in the regulations under CSSA Art. 14-1.
- Unverified: the content of the 13 May 2026 CCP amendment; the current Chinese text was read but the change itself was not identified.
- Unverified: absence of a CLOUD Act agreement; Budapest status rests on a secondary list.
- CSSA Art. 5 procedure and time limits, the National Security and intelligence statutes, and oversight bodies were not read.
- Constitutional Court interpretations on privacy and on communications surveillance were not read.
- Freedom House page yielded scores only.
