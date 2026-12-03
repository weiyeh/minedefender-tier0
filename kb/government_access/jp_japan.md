---
type: GovernmentAccessLaw
title: "Japan: government access to data"
description: "The constitution requires a judge's warrant for every search and seizure and protects secrecy of communications; a judge's warrant is also needed to order a hosting company to hand over stored records, with a possible one-year secrecy order."
jurisdiction: "Japan"
code: jp
region: Asia-Pacific
constitutional_home_protection: "yes (Constitution Art. 35)"
constitutional_communications_secrecy: "yes (Constitution Art. 21 para. 2)"
home_search_authority: "judge: Code of Criminal Procedure Art. 218 para. 1"
home_search_warrantless_exceptions: "search and seizure at the scene of a lawful arrest, including flagrante delicto and emergency arrest (CCP Art. 220)"
provider_content_authority: "judge: CCP Art. 218 para. 1 (seizure, or electromagnetic record provision order, on a judge's warrant)"
provider_metadata_authority: "judge: CCP Art. 218 para. 1; preservation request by prosecutor or police without a judge (CCP Art. 197 para. 3)"
provider_subscriber_data_authority: "mixed: warrant under CCP Art. 218, or a non-compulsory investigative inquiry by police or prosecutor under CCP Art. 197 para. 2"
hosted_service_in_scope: "yes: a provision order may be addressed to any 'person who keeps electromagnetic records' or who has authority to use them (CCP Art. 102-2), not only telecom carriers"
interception_authority: "judge: Act on Communications Interception for Criminal Investigation (Act 137 of 1999) Arts. 3-5, district court judge"
interception_capability_duty: "no: carriers must cooperate with a specific interception, including connecting equipment (Interception Act Art. 12); no standing capability duty found"
data_retention_mandate: "no (none found; only case-specific preservation requests of up to 30 days, 60 in total, CCP Art. 197 paras. 3-4)"
intelligence_access_without_court: "unknown: the 2025 active cyber defence act lets the government obtain communications information with approval of an independent commission, not a court; that part is reported as not yet in force"
gag_order: "yes: up to one year with a judge's permission (CCP Art. 218 para. 3); non-disclosure may be requested for inquiries and preservation requests (CCP Art. 197 para. 5)"
notice_to_person: "required-after (Interception Act Art. 30, for interception only); not-required for provision orders"
compelled_decryption: "both (CCP Art. 111-2: cooperation such as operating the computer may be requested of the person subject to the measure; no separate penalty found)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2025 scores Japan 2 of 6 on state surveillance (C5); no report of routine warrantless home searches found"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Japan_1946?lang=en", "https://laws.e-gov.go.jp/api/1/lawdata/323AC0000000131", "https://laws.e-gov.go.jp/api/1/lawdata/411AC0000000137", "https://laws.e-gov.go.jp/api/1/lawdata/359AC0000000086", "https://www.npa.go.jp/laws/notification/keiji/keiki/20260521kisokukouhu.pdf", "https://scan.netsecurity.ne.jp/article/2026/10/14/56444.html", "https://en.wikipedia.org/api/rest_v1/page/html/Budapest_Convention_on_Cybercrime", "https://freedomhouse.org/country/japan/freedom-net/2025"]
saved_text: []
tags: [government-access, jp, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Japan: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/jp_japan.md).

This note is research, not legal advice.

## Plain summary

Japan's constitution requires a judge's warrant for searches and seizures and protects the secrecy of communications. To make us hand over records from a hosted copy in Japan, investigators need a warrant from a judge; since 2026 that warrant can take the form of an "electromagnetic record provision order" addressed to whoever keeps the data. A judge may also allow investigators to forbid us, for up to a year, from telling anyone about the order. Investigators can ask us to preserve traffic logs for up to 60 days, and can send informal inquiries, without a judge. A home may be searched only on a judge's warrant, except at the scene of a lawful arrest. Japan has no general law forcing providers to keep traffic data.

## Constitutional protection of the home and of communications

- Art. 35: the right "to be secure in their homes, papers and effects against entries, searches and seizures shall not be impaired except upon warrant issued for adequate cause and particularly describing the place to be searched and things to be seized, or except as provided by Article 33"; each search or seizure needs a separate warrant "issued by a competent judicial officer" (primary, English on Constitute).
- Art. 33 is the arrest article; the exception covers arrest of a person caught committing the offence.
- Art. 21 para. 2: "No censorship shall be maintained, nor shall the secrecy of any means of communication be violated."
- No express privacy or data protection article; privacy is derived by the courts from Art. 13 (not checked today).

## Search and seizure in the home

- Code of Criminal Procedure (Act 131 of 1948, CCP) Art. 218 para. 1: prosecutors and judicial police may, where necessary for investigation, seize, search, issue an electromagnetic record provision order or inspect "by a warrant issued by a judge" (primary, Japanese text from e-Gov).
- Exception, CCP Art. 220: when arresting a suspect on a warrant, in flagrante delicto, or by emergency arrest, officers may enter a dwelling to look for the suspect and may search and seize at the place of arrest without a warrant; if an emergency arrest warrant is then refused, seized items must be returned at once.
- Computers: where the thing to be seized is a computer, data held on storage reachable over a network and used by that computer may be copied to it and seized (Art. 218 para. 2). Instead of seizing a medium, officers may copy the data or have the person copy it (Art. 110-2). The occupant must be present at a search of a dwelling (Art. 114).

## Access to data held by a service provider

- Stored content and metadata: a judge's warrant under Art. 218 para. 1. The electromagnetic record provision order (Art. 102-2, applied to investigators by Art. 218) orders a "person who keeps electromagnetic records", or a person with authority to use them, to record or transfer the data onto a medium or send it over a network. It must specify the records and the method. Unjustified refusal is punished by up to one year of imprisonment or a fine of up to 3,000,000 yen, and the company may also be fined (Art. 222-2).
- The order was introduced by the 2025 criminal procedure digitalisation amendment and is reported as in force from 21 May 2026 (National Police Agency notice of that date and secondary reports; the commencement order itself was not read). The e-Gov text retrieved today contains it.
- Scope: the order reaches anyone who keeps the records, so a hosting service is covered. Nothing limits it to licensed carriers.
- Subscriber and other information: investigators may ask public offices and public or private bodies to report on necessary matters (Art. 197 para. 2). This is an inquiry without a warrant and without a stated penalty.
- Preservation: a prosecutor or police officer may ask, in writing, a telecommunications carrier or an operator of equipment that relays communications for many persons not to erase specified traffic records (origin, destination, date and time) for up to 30 days, extendable to 60 in total (Art. 197 paras. 3-4).
- Remedy: the recipient may ask a court to cancel or change a provision order or a secrecy order (Art. 430).
- The Telecommunications Business Act Art. 4 protects the secrecy of communications handled by a telecommunications carrier. Whether MineDefender's hosted service is a "telecommunications business" was not established.

## Interception and real-time collection

- Act on Communications Interception for Criminal Investigation (Act 137 of 1999): interception requires an interception warrant from a district court judge, requested by designated prosecutors or senior police, for listed serious crimes and where other methods would make it extremely difficult to identify offenders (Arts. 3-4). The warrant runs up to 10 days, extendable to 30 in total (Arts. 5, 7).
- Carriers may be asked to connect equipment and give other necessary cooperation and may not refuse without just cause (Art. 12); a carrier representative or local official must attend (Art. 13).
- The government reports the number of warrants to the Diet every year (Art. 36).

## Data retention duties

- No general retention duty was found in the CCP or the Telecommunications Business Act articles read. The only duty is the case-specific preservation request above.

## Intelligence and national security access

- The Act on Prevention of Damage from Unauthorised Acts against Important Computers ("active cyber defence", enacted 16 May 2025) allows the government to obtain communications information from carriers by agreement, or without consent on approval of an independent Cyber Communications Information Supervision Commission. Reported position: parts in force 1 October 2026; the communications-information part expected in autumn 2027 (ScanNetSecurity and other secondary sources; the act itself was not read today).
- No other power to obtain stored customer records without a judge was found.

## Secrecy, notice and transparency

- With a judge's permission, investigators may order the recipient of a provision order, for up to one year, not to disclose without good reason that the order was received or what was provided (Art. 218 para. 3); it must be cancelled when no longer needed (Art. 218 para. 7); breach carries the Art. 222-2 penalty.
- For inquiries and preservation requests, investigators may ask that the matter not be disclosed (Art. 197 para. 5); no penalty is attached in the text read.
- Interception: parties to recorded communications must be notified in writing afterwards (Interception Act Art. 30).
- No notice to the data subject is required for a provision order. Nothing found forbids aggregate transparency reporting.

## Compelled decryption and assistance

- Where the object is a storage medium, the executing officer may ask the person subject to the measure to operate the computer or give other necessary cooperation (Art. 111-2). No penalty for refusing this request was found; a provision order, by contrast, is backed by Art. 222-2.
- No encryption licensing or key-registration rule was found (not exhaustively searched).

## Cross-border requests

- Japan is a party to the Budapest Convention (secondary: Wikipedia list as of May 2026; coe.int returned 403). Its status under the Second Additional Protocol was not confirmed today.
- No CLOUD Act executive agreement with the United States was found.
- Art. 218 para. 2 lets investigators copy remotely stored data reachable from a seized computer; whether that extends to servers abroad is a matter of case law not read today.

## What MineDefender must build

- Intake that accepts a compulsory demand only with a judge's warrant naming the records and the method of provision (CCP Art. 218 para. 1, Art. 102-2).
- A separate lane for Art. 197 para. 2 inquiries, marked as non-compulsory, with a documented decision on each.
- A preservation function that freezes specified records for 30 to 60 days without deleting anything else (Art. 197 paras. 3-4); this does not conflict with the owner rule, because it only prevents deletion.
- A secrecy flag per request with an expiry date of at most one year, and a delayed-notice queue that releases the customer notice when the order lapses or is cancelled (Art. 218 paras. 3, 7).
- A per-request audit record and a route to challenge an order in court (Art. 430).
- Transparency counters for warrants, inquiries, preservation requests and secrecy orders.
- No retention build is needed: no retention mandate was found, so "we keep nothing unless you ask" is compatible.
- A check with counsel on whether the service must notify or register under the Telecommunications Business Act.
- Minimisation works: only records we actually keep can be ordered.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Japan.** If your records are stored on our servers in Japan, investigators generally need a warrant from a judge to make us hand them over. A judge may also allow them to forbid us from telling you about the order for up to one year; when that period ends or the order is cancelled, we will tell you. Investigators may also ask us, without a judge, to preserve specific logs for up to 60 days or to answer an inquiry; an inquiry of that kind is not backed by a warrant.

**Your data in your home in Japan.** The constitution protects your home against entry, search and seizure unless a judge has issued a warrant that describes the place and the things to be seized. The main exception is a search at the scene of a lawful arrest. If your data is kept only on a device in your home, we hold nothing and cannot be ordered to hand it over.

## Open points and uncertainty

- Unverified: the exact commencement date of the electromagnetic record provision order (reported 21 May 2026); the cabinet order was not read.
- Unverified: the active cyber defence act text, its commencement dates and its reach to non-carrier hosting services.
- Unverified: Budapest Second Additional Protocol status; absence of a CLOUD Act agreement.
- Unverified: whether administrative guidelines require a warrant before a carrier discloses traffic data in answer to an Art. 197 para. 2 inquiry.
- Unverified: the deadline for the Interception Act Art. 30 notice.
- Whether the hosted service is a telecommunications business under the Telecommunications Business Act was not analysed.
- Freedom House page yielded scores only; the narrative was not read.
