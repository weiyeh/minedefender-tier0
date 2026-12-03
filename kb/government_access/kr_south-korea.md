---
type: GovernmentAccessLaw
title: "South Korea: government access to data"
description: "The constitution requires a judge's warrant to search a home; a judge's warrant or court permission is needed for stored data and traffic data, but subscriber data may be requested from telecommunications business operators without a court."
jurisdiction: "South Korea"
code: kr
region: Asia-Pacific
constitutional_home_protection: "yes (Constitution Art. 16)"
constitutional_communications_secrecy: "yes (Constitution Art. 18; privacy Art. 17)"
home_search_authority: "judge: Criminal Procedure Act Art. 215 para. 2 (district court judge, on a prosecutor's request made at the police's application); Constitution Arts. 12(3), 16"
home_search_warrantless_exceptions: "search for the suspect and search at the scene on arrest or detention (CPA Art. 216); urgent seizure within 24 hours of an emergency arrest with a warrant sought within 48 hours (Art. 217); items voluntarily produced or abandoned (Art. 218)"
provider_content_authority: "judge: CPA Art. 215 para. 2 with Arts. 106(3), 219 (seizure and search warrant for stored information)"
provider_metadata_authority: "judge: Protection of Communications Secrets Act Art. 13 para. 4 (permission of the district court; urgent requests with permission afterwards)"
provider_subscriber_data_authority: "mixed: Telecommunications Business Act Art. 83 para. 3 (written request by a court, prosecutor, head of an investigative agency or intelligence agency; the operator 'may comply'; no court order)"
hosted_service_in_scope: "likely: the preservation request reaches every 'information and communications service provider' (CPA Art. 215-2); traffic-data and retention rules apply to 'telecommunications business operators' under the Telecommunications Business Act, and whether Tier 0 is one is unclear"
interception_authority: "mixed: court permission for criminal cases (PCSA Arts. 5-6); senior judge of a high court for national security where a party is a Korean national, the President's written approval for foreign and hostile targets (Art. 7)"
interception_capability_duty: "unknown: operators must cooperate with interception and traffic-data requests (PCSA Art. 15-2); a standing build duty was not confirmed"
data_retention_mandate: "yes: 12 months for call and base-station data (6 months for fixed-line), 3 months for internet log records and access-location data, telecommunications business operators (PCSA Enforcement Decree Art. 41 para. 2)"
intelligence_access_without_court: "yes: for communications of foreign or hostile entities the President's approval replaces a court (PCSA Art. 7 para. 1 item 2); intelligence agencies may also request subscriber data (TBA Art. 83 para. 3)"
gag_order: "yes: PCSA Art. 11 (interception), Art. 13-5 (traffic data), CPA Art. 215-2 para. 8 (preservation)"
notice_to_person: "required-after (CPA Art. 106 para. 4; PCSA Arts. 9-2, 9-3, 13-3; TBA Art. 83-2, within 30 days, deferrable)"
compelled_decryption: "unknown (no provision found in the texts read)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2025 scores South Korea 2 of 6 on state surveillance (C5); the Constitutional Court held the former subscriber-data rule incompatible with the constitution in 2022"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Republic_of_Korea_1987?lang=en", "https://www.law.go.kr/LSW/lsInfoR.do?lsiSeq=290189&efYd=20261002&chrClsCd=010202&urlMode=lsInfoR&viewCls=lsInfoR&ancYnChk=0", "https://www.law.go.kr/LSW/lsInfoR.do?lsiSeq=290003&efYd=20261002&chrClsCd=010202&urlMode=lsInfoR&viewCls=lsInfoR&ancYnChk=0", "https://www.law.go.kr/LSW/lsInfoR.do?lsiSeq=290505&efYd=20261002&chrClsCd=010202&urlMode=lsInfoR&viewCls=lsInfoR&ancYnChk=0", "https://www.law.go.kr/LSW/lsInfoR.do?lsiSeq=285185&efYd=20261001&chrClsCd=010202&urlMode=lsInfoR&viewCls=lsInfoR&ancYnChk=0", "https://en.wikipedia.org/api/rest_v1/page/html/Budapest_Convention_on_Cybercrime", "https://freedomhouse.org/country/south-korea/freedom-net/2025"]
saved_text: []
tags: [government-access, kr, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# South Korea: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/kr_south-korea.md).

This note is research, not legal advice. Statutes were read in Korean on law.go.kr in the versions in force from 1 or 2 October 2026, after the 2026 reorganisation of the prosecution service.

## Plain summary

In South Korea a home may generally be searched only on a warrant issued by a judge. To take stored records from a hosted copy on our servers, investigators generally need a judge's search and seizure warrant, and to get traffic data from a telecommunications business operator they need a court's permission. Basic subscriber details are different: investigators and intelligence agencies may ask an operator for them in writing without a court, and the operator may comply. Investigators can also require an online service provider to preserve data for up to 60 days and to keep that secret. The law generally requires the authorities to tell the person afterwards. Telecommunications business operators must keep traffic records for 3 to 12 months; whether that duty would apply to our hosted service is not settled.

## Constitutional protection of the home and of communications

- Art. 16: "All citizens shall be free from intrusion into their place of residence. In case of search or seizure in a residence, a warrant issued by a judge upon request of a prosecutor shall be presented" (primary, English on Constitute).
- Art. 12(1): no person shall be searched or seized except as provided by law. Art. 12(3), which requires a judge's warrant and allows an after-the-fact warrant for flagrante delicto and certain urgent cases, was not re-read today.
- Art. 17: "The privacy of no citizen shall be infringed." Art. 18: "The privacy of correspondence of no citizen shall be infringed."

## Search and seizure in the home

- Criminal Procedure Act (CPA) Art. 215 para. 2: a judicial police officer may seize, search or inspect on a warrant issued by a district court judge at the request of a prosecutor, where there are circumstances to suspect the person and only for things related to the case (primary). Para. 1, the prosecutor's own power, was deleted on 4 August 2026.
- Exceptions: on arrest or detention, search for the suspect in a dwelling and search and seizure at the scene (Art. 216); for a person under emergency arrest, urgent seizure within 24 hours, with a warrant requested within 48 hours and return of the items if it is refused (Art. 217); items left behind or voluntarily produced (Art. 218).
- Stored data: where the target is a storage medium, the information must be taken by printing or copying within a defined scope, and the medium itself may be seized only if that is impossible or clearly inadequate (Art. 106 para. 3, applied to police by Art. 219). The data subject must be told without delay (Art. 106 para. 4).
- The occupant must be present at a search of a dwelling (Art. 123 para. 2).

## Access to data held by a service provider

- Stored content: a search and seizure warrant under CPA Art. 215 para. 2 and Art. 106 para. 3. This applies to any holder, including a hosting company.
- Preservation (new, inserted 30 December 2025): on the police's application a prosecutor may ask an "information and communications service provider" (as defined in the Network Act Art. 2(1)(3)) in writing to preserve case-related electronic information for up to 60 days, for offences punishable by three years or more, where a warrant or traffic-data request is planned and there is urgency. Police may ask directly in an emergency and must obtain the prosecutor's approval at once. An extension needs court permission. The provider must act immediately and report back, and must release the data if no warrant follows (CPA Art. 215-2 paras. 1-7).
- Traffic data ("communication confirmation data": dates and times, numbers, usage, internet log records, base-station and access-location data, PCSA Art. 2 item 11): investigators may request it from a telecommunications business operator under the Telecommunications Business Act, with written permission of the competent district court; in an emergency permission is obtained afterwards and the data destroyed if it is refused (PCSA Art. 13 paras. 1, 4, 5). Real-time tracking and base-station dumps need a showing that other means are inadequate (Art. 13 para. 2).
- Subscriber data ("communications user information": name, resident registration number, address, telephone number, ID, subscription dates): a court, prosecutor, head of an investigative agency or intelligence agency may request it in writing, and the operator "may comply" (TBA Art. 83 paras. 3-4). No court order is involved. Operators must keep a register, report twice a year to the Minister of Science and ICT, and run a dedicated unit (Art. 83 paras. 5-8).
- Operators must cooperate with interception and traffic-data requests (PCSA Art. 15-2).

## Interception and real-time collection

- Protection of Communications Secrets Act (PCSA) Art. 5: only for listed serious crimes and where other means are inadequate. Art. 6: permission of the court, requested through a prosecutor; up to two months, extendable, with a total cap of one year, or three years for listed security offences.
- National security, Art. 7: where a party is a Korean national, permission of the senior judge of a high court; for hostile states, foreign bodies and persons suspected of anti-state activity, written approval of the President. Up to four months, renewable.
- Emergency interception may start first, with a court application made without delay (Art. 8).

## Data retention duties

- PCSA Enforcement Decree Art. 41 para. 2: telecommunications business operators must keep communication confirmation data for at least 12 months (items a to d and f of Art. 2 item 11; 6 months for local and long-distance telephony) and at least 3 months for internet log records and access-location tracking data (items e and g) (primary).
- No decision striking this down was found.

## Intelligence and national security access

- PCSA Art. 7 para. 1 item 2 (President's approval, no court) and Art. 13-4 (traffic data for national security, with Arts. 7 to 9 applied).
- TBA Art. 83 para. 3 lets heads of intelligence agencies request subscriber data to prevent harm to national security.
- The oversight arrangements for the National Intelligence Service were not researched.

## Secrecy, notice and transparency

- Secrecy: staff of communications bodies involved in interception may not disclose it (PCSA Art. 11 para. 2), extended to traffic-data requests by Art. 13-5. Providers and their staff may not disclose a preservation request (CPA Art. 215-2 para. 8).
- Notice by the authorities: seizure of stored information, without delay (CPA Art. 106 para. 4); seizure of completed telecommunications and traffic-data acquisition, within 30 days of the charging or non-charging decision (PCSA Arts. 9-3, 13-3); subscriber data, within 30 days of receipt, deferrable on listed grounds such as national security or risk to evidence (TBA Art. 83-2).
- The statutory twice-yearly reporting on subscriber-data requests (TBA Art. 83 para. 6) shows that aggregate counts are compiled; nothing found forbids a provider's own transparency report.

## Compelled decryption and assistance

- No duty to hand over keys or passwords was found in the CPA, PCSA or TBA articles read. Art. 12(2) of the Constitution protects against compelled self-incriminating testimony.

## Cross-border requests

- South Korea is listed as having ratified the Budapest Convention (secondary: Wikipedia list as of May 2026; coe.int returned 403; date and Second Additional Protocol status not confirmed).
- No CLOUD Act executive agreement was found.

## What MineDefender must build

- Intake that accepts stored records only against a district court judge's search and seizure warrant (CPA Art. 215 para. 2) and limits output to the scope stated (Art. 106 para. 3).
- A preservation function for 60-day holds, with immediate confirmation to the requester, release when no warrant follows, and a secrecy flag (CPA Art. 215-2 paras. 5, 7, 8).
- If the service is a telecommunications business operator: a check for court permission on traffic-data requests (PCSA Art. 13 para. 4), a register and twice-yearly report for subscriber-data requests, and a dedicated unit (TBA Art. 83 paras. 5-8).
- A written policy on subscriber-data requests, since compliance is optional ("may comply", TBA Art. 83 para. 3).
- Retention conflict: if the service is a telecommunications business operator, the 3-month minimum for internet log records (Enforcement Decree Art. 41 para. 2) conflicts with "we keep nothing unless you ask". Counsel must settle the classification before an instance is deployed.
- A per-request audit record and transparency counters; customer notification except where a secrecy rule applies, with a held-notice queue.
- Minimisation works for stored content: only what we hold can be seized.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in South Korea.** If your records are stored on our servers in South Korea, investigators generally need a warrant from a judge to take them. They may first require us to preserve specific data for up to 60 days, and we are not allowed to disclose that. If the law treats us as a telecommunications business operator, a court's permission is generally needed for traffic records, but basic account details can be requested without a court; we would then decide whether to comply. The authorities are generally required to notify you afterwards, though they may delay that notice.

**Your data in your home in South Korea.** The constitution protects your home from intrusion and requires a warrant issued by a judge for a search or seizure there. Exceptions exist when a person is being arrested and in urgent cases after an emergency arrest, where a judge's warrant must be sought within 48 hours. If your data is kept only on a device in your home, we hold nothing and cannot be asked to hand it over.

## Open points and uncertainty

- Unverified: whether a hosted metadata service is a "telecommunications business operator" (for example a value-added operator) under the Telecommunications Business Act; this decides the retention, traffic-data and subscriber-data rules.
- Unverified: Budapest accession date and Second Additional Protocol status; absence of a CLOUD Act agreement.
- Unverified: Constitution Art. 12(3) wording; the deadline for the court application after emergency interception (PCSA Art. 8).
- The 2026 prosecution reorganisation changed who requests warrants; the texts read are those in force on 2 October 2026, and transitional rules were not studied.
- Interception-capability duties in subordinate rules, National Intelligence Service oversight and the Counter-Terrorism Act were not researched.
- Freedom House page yielded scores only; the 2022 Constitutional Court decision is taken from the annotation in the statute text (TBA Art. 83), not from the judgment.
