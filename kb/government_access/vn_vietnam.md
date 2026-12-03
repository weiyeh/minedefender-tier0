---
type: GovernmentAccessLaw
title: "Vietnam: government access to data"
description: "The Constitution protects the home and correspondence but no judge is involved: procuracy-approved warrants search homes, and the Ministry of Public Security can demand user information from any online service within 24 hours."
jurisdiction: "Vietnam"
code: vn
region: Asia-Pacific
constitutional_home_protection: "yes (2013 Constitution Art. 22(2)-(3); searches 'provided by the statute')"
constitutional_communications_secrecy: "yes (Art. 21(2)-(3))"
home_search_authority: "prosecutor: Criminal Procedure Code 2015 Art. 193(1) (investigators' warrants need prior procuracy approval)"
home_search_warrantless_exceptions: "emergency warrants by listed officers with notice to the procuracy within 24 hours (Art. 193(2)); night search in emergencies (Art. 195(1))"
provider_content_authority: "police: Law on Cybersecurity 116/2025/QH15 Art. 25(2)(a) (request of the Ministry of Public Security cybersecurity force); procedural authorities under Criminal Procedure Code Arts. 107, 196"
provider_metadata_authority: "police: Law on Cybersecurity 116/2025/QH15 Art. 25(2)(a), (b), (d)"
provider_subscriber_data_authority: "police: Law on Cybersecurity 116/2025/QH15 Art. 25(2)(a)"
hosted_service_in_scope: "yes: Art. 25(2) binds domestic and foreign enterprises providing services on telecommunications networks, the Internet and value-added services in cyberspace in Vietnam"
interception_authority: "prosecutor: Criminal Procedure Code 2015 Art. 225 (head of provincial investigation authority, approved by head of procuracy)"
interception_capability_duty: "unknown: Law 116/2025 Art. 24(2)(b) obliges operators of national cyberspace infrastructure to carry out technical measures on request; Telecommunications Law not read"
data_retention_mandate: "yes: period set by Government decree, all online service providers (Law 116/2025/QH15 Art. 25(2)(b), (2)(d), (3))"
intelligence_access_without_court: "yes: the Ministry of Public Security cybersecurity force obtains user information on its own written request, with no court or procuracy step (Law 116/2025 Art. 25(2)(a))"
gag_order: "unknown: special investigative measures are confidential (Criminal Procedure Code Art. 225(4)); no rule on telling the customer read"
notice_to_person: "unknown (search requires presence of the occupant, Art. 195; nothing found for provider requests)"
compelled_decryption: "unknown (no key-disclosure article read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom House FOTN 2024 says the legal framework lets authorities infringe privacy 'with relative ease' and providers must aid monitoring"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Socialist_Republic_of_Vietnam_2013?lang=en", "https://www.wipo.int/wipolex/en/legislation/details/21477", "https://vanban.bocongan.gov.vn/co-so-du-lieu-van-ban/luat-an-ninh-mang-1768902649?tab=attributes", "https://bocongan.gov.vn/media/bca-media/library-20260120164149-a12235e2-54a5-45b3-81cf-0728d0aec545-4-luat-an-ninh-mang-so-116-2025.pdf", "https://congbaocdn.chinhphu.vn/180507251028987904/2026/9/4/470339-1787824085_v1_1788483945_signed.pdf", "https://xaydungchinhsach.chinhphu.vn/nhung-noi-dung-moi-trong-luat-an-ninh-mang-so-116-2025-qh15-119260629145615168.htm", "https://freedomhouse.org/country/vietnam/freedom-net/2024", "https://freedomhouse.org/country/vietnam/freedom-net/2025", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, vn, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Vietnam: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/vn_vietnam.md).

## Plain summary

Vietnam's Constitution protects the home and the secrecy of correspondence, but leaves the detail to statute and no judge authorises a search. Homes are searched on warrants issued by investigators and approved by the procuracy (the prosecution service). For the hosted copy, the new Law on Cybersecurity (in force since 1 July 2026) requires any online service operating in Vietnam to give user information to the Ministry of Public Security within 24 hours of a request, or 3 hours in an emergency, with no court involved. The same law requires services to keep user data, including IP addresses and system logs, for a period the Government sets, and to store it in Vietnam. This retention duty conflicts with a service that keeps nothing unless the customer asks.

## Constitutional protection of the home and of communications

2013 Constitution (primary, English text; later amendments not checked):

- Art. 21(1)-(3): inviolability of personal privacy; "Every one enjoys the secrecy of correspondence, telephone, and telegrams, and other forms of exchange of personal information"; no one may open, control or confiscate them contrary to statute.
- Art. 22(2)-(3): "Everyone is entitled to the inviolability of his domicile. No one is allowed to enter the domicile of another person without his consent"; "Domiciliary searches shall be provided by the statute."

No judicial order is required by the Constitution.

## Search and seizure in the home

Criminal Procedure Code No. 101/2015/QH13 (primary: English translation on WIPO Lex; amendments after 2015 not checked):

- Art. 192: a search of a residence is permissible where there are justifications showing instruments, documents, property or "electronic data" related to the case.
- Art. 193(1): warrants are issued by the persons listed in Art. 113(1) (heads of investigation authorities, procuracies, courts); warrants issued by investigation authorities "must be approved by The procuracy prior to the enforcement".
- Art. 193(2): in emergencies other listed officers may issue the warrant and must notify the procuracy in writing within 24 hours after the search.
- Art. 195: the occupant or an adult co-resident, a local authority representative and witnesses must be present; no search at night "except for emergency circumstances".
- Arts. 107, 196: electronic media are seized or, where seizure is not viable, the data is copied; "relevant authorities and entities shall be requested to store and preserve" copied data.

## Access to data held by a service provider

Law on Cybersecurity No. 116/2025/QH15, adopted 10 December 2025, effective 1 July 2026 (primary: scanned official copy on the Ministry of Public Security site, Art. 25 read from page images). Art. 25(2) applies to domestic and foreign enterprises "providing services on telecommunications networks, the Internet and value-added services in cyberspace in Vietnam". They must:

- (a) verify information when a user registers an account, and provide user information to the specialised cybersecurity force of the Ministry of Public Security no later than 24 hours from a request made in writing, by email, telephone or another verified form, for verifying, investigating and handling cybersecurity violations; in an emergency threatening national security or human life, within 3 hours;
- (b) block or delete violating content within 24 hours of a request (6 hours in an emergency) and keep system logs for investigation for the period set by law.

"User information" is not split into content, traffic and subscriber data. Decree 330/2026/ND-CP (primary: Official Gazette No. 498 of 4 September 2026), Art. 30(1)(a), fines an enterprise VND 25 to 50 million for failing to provide user information within 24 hours of a written request "without legitimate reason".

## Interception and real-time collection

Criminal Procedure Code Arts. 223-225 (primary): "special methods" (secret recording, "secret phone tapping", "secret collection of electronic data") may be used after charges are filed for national security, drug, corruption, terrorism and money-laundering offences and other organised extremely serious crimes. The head of the provincial investigation authority decides; the decision "must be approved by the head of the equivalent Procuracy" before execution (Art. 225(3)). No court is involved.

## Data retention duties

Law 116/2025/QH15 Art. 25 (primary):

- (2)(d): providers must store users' personal information and user-generated data, "including account name, time of service use, service fee payment information, access IP address and other related data", for the period set by law after the user stops using the service.
- (3): enterprises that collect, exploit, analyse or process personal information, data on users' relationships or data created by users in Vietnam must store that data in Vietnam for the period set by the Government; foreign enterprises covered must open a branch or representative office in Vietnam.
- (4): the Government details paragraphs 2 and 3.

Decree 330/2026/ND-CP Art. 33(1)(c) fines failure to keep system logs for the time required by Art. 25(2)(b). The implementing decree fixing the periods was not found today. Freedom House reports that under the previous law Decree 53/2022 required at least 24 months (secondary: FOTN 2024, C6). No court ruling against retention was found.

## Intelligence and national security access

The Art. 25(2)(a) power belongs to the Ministry of Public Security itself and needs no procuracy or court step. Art. 24(2)(b) obliges those operating national cyberspace infrastructure and international gateways to "carry out necessary technical and professional measures" for state bodies on request. The Law on National Security and oversight arrangements were not read.

## Secrecy, notice and transparency

Criminal Procedure Code Art. 225(4) requires those deciding and carrying out special methods to "maintain confidentiality". No rule was read that forbids a provider to tell a customer about an Art. 25 request, and none that requires the person to be told afterwards. Whether transparency reporting is allowed is not established.

## Compelled decryption and assistance

No key-disclosure provision was read. Art. 26(2)(c) of Law 116/2025 refers to using cryptography to secure data; the cryptography licensing regime was not read.

## Cross-border requests

Vietnam is not among the parties to the Budapest Convention (secondary: Wikipedia list as of May 2026). The Government's explainer says the 2025 law was aligned with the United Nations Convention against Cybercrime (the "Hanoi Convention"). No CLOUD Act agreement. Art. 25(2)-(3) applies to foreign enterprises serving users in Vietnam and requires local storage.

## What MineDefender must build

- A decision before deployment: Law 116/2025 Art. 25(2)(d) and (3) require keeping account names, usage times, IP addresses and logs for a Government-set period, in Vietnam. This conflicts with "we keep nothing unless you ask" and may mean an instance should not be deployed here.
- If deployed: a 24-hour (3-hour emergency) response process for Ministry of Public Security requests (Art. 25(2)(a)), since the administrative fine applies after 24 hours (Decree 330/2026 Art. 30(1)(a)).
- An intake check that the request comes from the specialised cybersecurity force of the Ministry of Public Security and is in writing or another verified form; no court document will exist.
- Account identity verification at registration (Art. 25(2)(a)).
- System-log retention for the legally required period (Art. 25(2)(b)); the owner rule against timed deletion is not in conflict with a minimum period.
- A per-request audit record; transparency counters; customer notification only after counsel confirms it is lawful, with a delayed-notice queue.
- For a search or seizure at our premises: check for a warrant approved by the procuracy (Criminal Procedure Code Art. 193(1)).
- Local presence: a foreign operator within Art. 25(3) must open a branch or representative office.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Vietnam.** Vietnamese law requires online services to give information about their users to the Ministry of Public Security within 24 hours of a request, and within 3 hours in an emergency. No court approves these requests. The law also requires services to keep certain user data, such as account name, times of use and IP address, for a period set by the Government and to store it in Vietnam. We cannot promise that we will be allowed to tell you about a request.

**Your data in your home in Vietnam.** The Constitution protects your home and the secrecy of your correspondence. A search of your home generally requires a written warrant from an investigating authority that the procuracy has approved, and you or an adult member of your household should be present. In emergencies a search may go ahead first and be reported to the procuracy within 24 hours. No judge is involved in authorising the search.

## Open points and uncertainty

- The Government decree detailing Art. 25 (retention periods, which providers must localise data) was not found: unverified. Decree 53/2022 may have been replaced.
- Only Arts. 18-19 and 23-26 of Law 116/2025 were read (scanned pages); other articles on inspection of information systems were not.
- Criminal Procedure Code read in the 2015 English translation; amendments since then are unverified.
- Telecommunications Law 2023, Law on Data 2024, Law on National Security, cryptography rules: not read.
- Constitution read in the 2013 text; 2025 amendments not checked for Arts. 21-22.
