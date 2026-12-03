---
type: GovernmentAccessLaw
title: "Kazakhstan: government access to data"
description: "The 2026 Constitution protects the dwelling and communications 'in the manner established by law'; an investigating judge sanctions searches and covert measures in criminal cases, while operative-search measures outside a criminal case run on a prosecutor's sanction and operators must give security bodies technical access."
jurisdiction: "Kazakhstan"
code: kz
region: Asia-Pacific
constitutional_home_protection: "yes (Art. 28(1), Constitution of 2026; entry and search only in cases and in the manner established by law)"
constitutional_communications_secrecy: "yes (Art. 21(2), Constitution of 2026; restriction only in cases and in the manner established by law)"
home_search_authority: "judge: investigating judge sanctions the investigator's decision (Criminal Procedure Code Art. 254(1), Art. 220(13))"
home_search_warrantless_exceptions: "consent of adult residents for inspection (CPC Art. 220(13)); exceptional cases of real fear of loss or escape, with later judicial review (CPC Art. 254(3))"
provider_content_authority: "mixed: investigating judge for covert collection from servers and for seizure of legally protected secrets (CPC Art. 234, Art. 245, Art. 254(1)); prosecutor for special operative-search measures (Law on Operative-Search Activity Art. 12(4))"
provider_metadata_authority: "mixed: investigating judge for connection data (CPC Art. 244(2)); prosecutor's sanction for operative-search access (Law on Operative-Search Activity Art. 12(4)); direct technical access for security bodies (Law on Communications Art. 15(1)(3))"
provider_subscriber_data_authority: "executive: operators must give security bodies access to subscriber databases (Law on Communications Art. 15(3))"
hosted_service_in_scope: "unclear: the operator duties bind 'communication operators and (or) owners of communication networks' (Law on Communications Art. 15(1)); a hosting service is reached by ordinary search, seizure and covert collection from servers (CPC Art. 245, Art. 254)"
interception_authority: "mixed: investigating judge in criminal proceedings (CPC Art. 234, Art. 243); prosecutor for operative-search measures (Law on Operative-Search Activity Art. 12(4))"
interception_capability_duty: "yes: communication operators and network owners, at their own expense (Law on Communications Art. 15(1)(1), (4))"
data_retention_mandate: "yes: service information on subscribers, collected and stored in Kazakhstan as the authorised body determines (Law on Communications Art. 15(1)(2)); two years per Freedom House; communication operators"
intelligence_access_without_court: "yes: special operative-search measures on a prosecutor's sanction, and intelligence measures under a procedure agreed with the Prosecutor General (Law on Operative-Search Activity Art. 12(4), (5))"
gag_order: "yes: operators must prevent disclosure of the forms and methods of operative-search actions (Law on Communications Art. 15(1)(1), (3))"
notice_to_person: "required-after (CPC Art. 240(1-1): within six months of the final decision in the case, with exceptions)"
compelled_decryption: "unknown (no provision read)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: SORM deep packet inspection infrastructure and spyware use against opposition figures (Freedom House, Freedom on the Net 2024, C5)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Kazakhstan_2026?lang=en", "https://web.archive.org/web/2025id_/https://adilet.zan.kz/eng/docs/K1400000231", "https://web.archive.org/web/2025id_/https://adilet.zan.kz/eng/docs/Z040000567_", "https://web.archive.org/web/2025id_/https://adilet.zan.kz/eng/docs/Z940004000_", "https://freedomhouse.org/country/kazakhstan/freedom-net/2024", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://web.archive.org/web/2024id_/https://www.coe.int/en/web/octopus/-/kazakhstan"]
saved_text: []
tags: [government-access, kz, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Kazakhstan: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/kz_kazakhstan.md).

This note is a working summary for engineering and drafting, not legal advice.

## Plain summary

Kazakhstan adopted a new Constitution in 2026 that protects the home, private life, personal data and the secrecy of communications, each subject to restriction "in the manner established by law". In a criminal investigation a search of a home and covert measures such as interception or secret copying of data from servers need the sanction of an investigating judge, with an urgent-case exception reviewed by the judge afterwards. Outside a criminal case, security and police bodies can run "special operative-search measures" on a prosecutor's sanction, not a judge's. Licensed communication operators must build in technical access for the security services, store subscriber "service information" inside Kazakhstan and keep the methods secret. Whether a small hosted service counts as a communication operator is unclear, and reports describe surveillance in practice as extensive.

## Constitutional protection of the home and of communications

Constitution of 2026 (Constitute Project text): Art. 28(1): "The right to housing shall be inviolable... Entry into a dwelling, its inspection, or search shall be permitted only in cases and in the manner established by law." Art. 21(1) guarantees "the inviolability of private life, personal and family privacy, and the protection of personal data from unlawful collection, processing, storage, and use, including through the use of digital technologies". Art. 21(2) protects the secrecy of "correspondence, telephone conversations, postal and other communications transmitted by means of communication, including through the use of digital technologies"; "Restriction of this right shall be permitted only in cases and in the manner established by law." The Constitution does not itself name a judge; the Criminal Procedure Code does.

## Search and seizure in the home

Criminal Procedure Code of 2014 (CPC; official English text on the Adilet system, read in a 2025 Internet Archive copy because the live site now requires scripts):

- "Dwelling is inviolable" (Art. 17).
- A residential property may be inspected only with the consent of the adults living there or with the authorisation of an investigating judge (Art. 220(13)).
- Search and seizure are carried out on the investigator's reasoned decision; "The resolution on the conduct of a search, as well as the seizure of documents, items, information contained in them, containing state secrets or other secrets protected by law, must be authorized by the investigating judge" (Art. 254(1)).
- "In exceptional cases, when there is a real fear" that the thing sought may be lost, damaged or used for crime, or the wanted person may escape, search and seizure may be carried out without the judge's sanction under Art. 220(14) (Art. 254(3)).
- Covert collection of information "from computers, servers and other devices" is a distinct covert investigative action (Art. 245).

## Access to data held by a service provider

- **Criminal case, connection data.** Secret obtaining of information about "the date, time and duration of connections between subscribers" is carried out "after the approval of the investigating judge" (CPC Art. 244).
- **Criminal case, stored data.** Covert investigative actions need the sanction of an investigating judge (Art. 234(1)); in urgent cases they may start with notice to the judge within twenty-four hours and later sanction (Art. 235). Open seizure of information protected by law needs the judge's authorisation (Art. 254(1)).
- **Operative-search route.** "Special operational-search measures shall be carried out exclusively with the sanction of the prosecutor" (Law on Operative-Search Activity of 1994, Art. 12(4)).
- **Operators.** Communication operators and network owners must give the operative-search and counterintelligence bodies "access to office information" (service information: subscriber numbers and identities, billing data, device location, network addresses, addresses of internet resources accessed) and access to subscriber databases (Law on Communications of 2004, Art. 15(1)(3), 15(3), and the definition of service information). Receipt of service information is allowed with the subscriber's consent and in the cases set by those laws (Law on Communications, article on secrecy, para. 4).
- **Scope.** A "communication operator" is a person registered in Kazakhstan "providing communication services and (or) operating communication networks". A hosted metadata service is not obviously within this, so the Art. 15 duties may not bind it, but the CPC powers apply to anyone holding data.
- No production order or preservation order in the Budapest sense was found in the texts read.

## Interception and real-time collection

Covert interception of information transmitted over telecommunication networks is a covert investigative action (CPC Art. 243) requiring the investigating judge's sanction (Art. 234), with the urgent procedure of Art. 235. Under the Law on Communications, operators must provide "organizational and technical capabilities of conducting operational-investigative, counterintelligence actions on all communication networks" and ensure, "at the expense of its own or attracted funds", that their equipment supports this under requirements set by the National Security Committee (Art. 15(1)(1), (4)).

## Data retention duties

Operators must "carry out collection and storage of official information in the manner determined by the authorized body. Storage of official information shall be carried out on the territory of the Republic of Kazakhstan" and its transfer abroad is prohibited (Law on Communications Art. 15(1)(2)). Freedom House reports that providers must store user data for two years and give access within 24 hours when approved by a prosecutor (secondary; the implementing rules were not read). No court decision striking this down was found.

## Intelligence and national security access

"Exceptionally for obtaining intelligence information in order to ensure security of the Republic", special operative-search measures may be carried out "in accordance with the procedure agreed with the General Prosecutor" (Law on Operative-Search Activity Art. 12(5)). Oversight is prosecutorial supervision; actions may be appealed to a higher body, a prosecutor or a court (same Law, article on appeals). The Law on Counterintelligence Activity was not read.

## Secrecy, notice and transparency

Operators must "take measures for prevention of disclosure of forms and methods" of operative-search actions (Law on Communications Art. 15(1)(1), (3)). A person subjected to a covert investigative action "must be notified by the pretrial investigation body without being informed of the results... within six months of the final decision in the criminal case", with exceptions (CPC Art. 240(1-1)). No notice rule was found for operative-search measures outside a criminal case. Freedom House reports that one operator said it was not allowed to publicise government requests (secondary).

## Compelled decryption and assistance

No key-disclosure provision was read. Freedom House reports that a state root certificate introduced in 2016 and tested in 2019 enabled the National Security Committee to decrypt traffic, and that browser vendors blocked it (secondary). Encryption licensing was not examined.

## Cross-border requests

The Council of Europe Octopus country page (2024 Internet Archive copy) gives the Budapest Convention status as: Invited to accede (as of the 2024 copy). Kazakhstan was invited to accede to the Budapest Convention in April 2023 and is reported to have deposited its accession on 14 October 2026, with entry into force on 1 January 2027 (news reports found by search; Wikipedia lists it as a party; the Council of Europe table could not be opened). No CLOUD Act agreement is listed by the US Department of Justice. Service information must be stored in Kazakhstan and not transferred abroad (Law on Communications Art. 15(1)(2)).

## What MineDefender must build

- A determination by local counsel, before deployment, whether the hosted service is a "communication operator" or network owner; if it is, Art. 15 requires self-funded interception capability, storage of service information and non-disclosure, which conflicts with "we keep nothing unless you ask" and likely rules out a hosted instance.
- An intake check for the investigating judge's sanction on a search, seizure or covert action (CPC Art. 234, Art. 254(1)) or the prosecutor's sanction on a special operative-search measure (Law on Operative-Search Activity Art. 12(4)), and for the Art. 235 and Art. 254(3) urgent routes, recording when the later judicial sanction arrives.
- A per-request audit record.
- Customer notification by default for open seizures, and a delayed-notice queue for covert and operative-search measures, where disclosure of methods is forbidden (Law on Communications Art. 15) and the state gives notice later (CPC Art. 240(1-1)).
- Transparency counters kept internally until counsel confirms publication is lawful.
- Data stored in Kazakhstan if any of it is "service information" (Art. 15(1)(2)).
- No customer keys held by us; a minimal hosted copy, since seizure reaches whatever is on the server.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Kazakhstan.** If you choose the hosted copy, your connection records are held by us in Kazakhstan. In a criminal investigation, the authorities generally need the approval of an investigating judge to seize protected information from us or to collect it covertly, although in urgent cases they may act first and seek approval within a day. Outside a criminal case, police and security bodies can use special investigative measures with a prosecutor's approval instead of a judge's. We may be forbidden to tell you about such measures. We check each demand and hand over only what it covers.

**Your data in your home in Kazakhstan.** If you keep your records on a LocalDefender box at home, we hold nothing and cannot hand anything over. The Constitution protects your home, and a search generally requires an investigating judge's approval or your consent. In exceptional urgent cases the law allows a search first with judicial review afterwards.

## Open points and uncertainty

- The CPC, Law on Communications and Law on Operative-Search Activity were read in 2025 archive copies; amendments since then, and any changes made to align them with the 2026 Constitution, are unverified.
- CPC Art. 220(14), which sets the urgent-search procedure, was not read directly.
- The Law on Counterintelligence Activity, the Law on National Security Bodies and the retention rules of the authorised body were not read.
- The two-year retention period rests on Freedom House.
- Budapest accession date and entry into force rest on news reports; Second Additional Protocol status unknown.
- Compelled decryption and encryption licensing not established.
