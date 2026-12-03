---
type: GovernmentAccessLaw
title: "Nepal: government access to data"
description: "Art. 28 of the Constitution makes privacy of residence, data and correspondence inviolable 'except in circumstances provided by law'; the Privacy Act lets an 'authorized official' order searches and access to communications, and Supreme Court guidelines require a district court's permission for call and internet records."
jurisdiction: "Nepal"
code: np
region: Asia-Pacific
constitutional_home_protection: "yes (Art. 28, except in circumstances provided by law)"
constitutional_communications_secrecy: "yes (Art. 28, except in circumstances provided by law)"
home_search_authority: "mixed: authorized official under law, or on that official's order (Individual Privacy Act 2075 s. 7(2)); details in the National Criminal Procedure Code 2074, not read"
home_search_warrantless_exceptions: "immediate search with a record where the accused may flee or evidence be destroyed (Privacy Act s. 8(2) proviso); disaster or emergency rescue (s. 7(6))"
provider_content_authority: "mixed: order of the authorized official in a criminal investigation (Privacy Act s. 13(3), s. 19(4)); district court permission under Supreme Court guidelines (secondary)"
provider_metadata_authority: "judge: district court permission for call details, location, IP address and internet activity logs (Supreme Court ruling and 2074 guidelines, secondary: Annapurna Express, Kathmandu Post)"
provider_subscriber_data_authority: "judge: district court permission for user details (2074 guidelines s. 7, secondary)"
hosted_service_in_scope: "unclear: no provider definition was read; the Privacy Act powers are framed around the data, not the type of holder"
interception_authority: "mixed: order of the authorized official (Privacy Act s. 19(3), (4)); government power under the Telecommunications Act 2053 s. 19 (secondary)"
interception_capability_duty: "unknown"
data_retention_mandate: "no (none found; UNODC fiche says neither the Privacy Act nor its Regulation sets a retention period)"
intelligence_access_without_court: "unknown: an intelligence bill allowing interception on an official's order was abandoned (Kathmandu Post, August 2026); Telecommunications Act s. 19 not read"
gag_order: "unknown"
notice_to_person: "not-required for provider data (none found); written notice of purpose before a residence search (Privacy Act s. 8(1))"
compelled_decryption: "unknown"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: before the Supreme Court intervened, police obtained call records and SMS data through informal arrangements with telecom companies (Kathmandu Post, 12 August 2026)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Nepal_2016?lang=en", "https://sherloc.unodc.org/cld/uploads/pdf/El%20Evidence%20Hub/SOUTH_ASIA/eEvidence_Country_Fiche_NEPAL.pdf", "https://theannapurnaexpress.com/story/60052", "https://kathmandupost.com/national/2026/08/12/nepal-police-seeks-call-interception-powers-reviving-privacy-and-civil-liberties-concerns", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://web.archive.org/web/2024id_/https://www.coe.int/en/web/octopus/-/nepal"]
saved_text: []
tags: [government-access, np, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Nepal: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/np_nepal.md).

This note is a working summary for engineering and drafting, not legal advice.

## Plain summary

Nepal's Constitution declares privacy of the person, residence, documents, data and correspondence inviolable, except in circumstances provided by law. The Individual Privacy Act allows a residence to be searched, and electronic communications to be obtained or listened to, on the order of an "authorized official" in a criminal investigation, and it does not say that official must be a judge. Separately, the Supreme Court has required police to obtain a district court's permission before getting call records, location, IP addresses or internet activity logs from providers. A person whose home is searched must be given written notice of the purpose, unless immediate search is needed to stop flight or destruction of evidence. No data retention duty was found, and the criminal procedure and telecommunications statutes were not read.

## Constitutional protection of the home and of communications

Art. 28 (Constitute Project text): "Except in circumstances provided by law, privacy in relation to the person, and their residence, property, documents, records, statistics and correspondence, and their reputation are inviolable." The article does not itself require a judge's order.

## Search and seizure in the home

Individual Privacy Act 2075 (2018), English text published by the Nepal Law Commission and already saved under docs/privacy_law/np:

- "Except for searching under the law by the authorized official or in accordance with his or her order", entering or searching a residence is forbidden (s. 7(2)).
- A residence may not be searched merely because its occupant was arrested elsewhere; that needs "a separate order of the authorized official pursuant to law" on reasonable cause (s. 7(4), (5)).
- The person must be given "a written notice setting out the purpose" before entry in a criminal case (s. 8(1)), "provided that if the accused person is likely to flee or escape or evidence is likely to be destroyed if search is not conducted immediately, it may be entered into by maintaining the record of such matter" (s. 8(2) proviso).
- Entry is allowed for disaster management or emergency rescue (s. 7(6)).
- Further rules are left to "the prevailing law" (s. 7(7)), meaning the National Criminal Procedure Code 2074, which was not read. Who counts as the authorized official for a house search is therefore not established here.

## Access to data held by a service provider

- Letters, emails and electronic dialogue may be provided "with the consent of the concerned person or by the order of the authorized official in the course of the investigation of any criminal offence" (Privacy Act s. 13(3)).
- Information held in electronic means may not be obtained without authority (s. 19(2)), but may be listened to or recorded "with the consent of the concerned person or order of the authorized official" (s. 19(4)).
- For communications records, press analyses report that the Supreme Court held it unlawful to obtain call or SMS details without legal authorisation, and that the Supreme Court's Guidelines Relating to Access to Justice (Procedure) 2074 require the investigating officer to apply to the district court, which may permit access to "location, SMS, CDRs, user details, SIM user and location, call-wise location, IP address and internet activity logs"; the district judge's decision is final (ss. 4, 7, 11 of the guidelines, as described by the Annapurna Express; not read).
- The Annapurna Express also cites s. 18 of the Organized Crime (Prevention) Act 2070 as letting investigators obtain communication data (secondary).
- No production or preservation order procedure was found. The UNODC fiche records that information on preservation was "not officially provided".

## Interception and real-time collection

No one may listen to or record a conversation held through electronic means "except for the consent given by the concerned person or order issued, under law, by authorized official" (Privacy Act s. 19(3)). The Telecommunications Act 2053 s. 19 is reported to empower the government to tap telephones or obtain call details when necessary under the law (Annapurna Express; not read). The Kathmandu Post reported on 12 August 2026 that the police were seeking explicit interception powers and that an earlier intelligence bill, whose s. 15 would have let an intelligence chief order interception, was abandoned.

## Data retention duties

None found. The UNODC fiche states that the Privacy Act and Privacy Regulation provide neither a procedure nor a duration for retention of data. Telecom licence conditions were not examined.

## Intelligence and national security access

Not established. No intelligence statute granting data access was read; the abandoned bill is noted above.

## Secrecy, notice and transparency

No gag provision was found. The only notice rule found is the written notice before a residence search (Privacy Act s. 8(1)). The UNODC fiche records no information on whether providers notify data subjects.

## Compelled decryption and assistance

Not established. The Electronic Transactions Act 2063 was not read.

## Cross-border requests

The Council of Europe Octopus country page (2024 Internet Archive copy) gives the Budapest Convention status as: NA (not a party). Nepal is not listed as a party to the Budapest Convention (Wikipedia list; Council of Europe table unreachable). No CLOUD Act agreement is listed by the US Department of Justice. The UNODC fiche states that no law specifically prohibits or allows foreign authorities to send requests directly to providers in Nepal.

## What MineDefender must build

- An intake check that asks for the district court's permission for any request for connection records, IP addresses or activity logs, since this is exactly the category the Supreme Court guidelines cover (secondary), and that records the identity and legal basis of any "authorized official" order under Privacy Act s. 13(3) or s. 19(4).
- Escalation to local counsel for orders not backed by a court, because the Act does not define the authorized official in the text read.
- A per-request audit record.
- Customer notification by default: no secrecy rule was found, so notice appears permitted, subject to counsel's confirmation.
- Transparency counters; no prohibition was found.
- No retention duty was found, so "we keep nothing unless you ask" appears compatible.
- No customer keys held by us and a minimal hosted copy.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Nepal.** If you choose the hosted copy, your connection records are held by us in Nepal. Under Supreme Court guidelines, investigators generally need a district court's permission to obtain records such as connection logs and IP addresses from a provider. The privacy law also allows electronic information to be obtained on the order of an authorized official in a criminal investigation. We check each demand, hand over only what it covers, and tell you where the law allows.

**Your data in your home in Nepal.** If you keep your records on a LocalDefender box at home, we hold nothing and cannot hand anything over. Your home may be searched only by, or on the order of, an authorized official under the law, and you must generally be given written notice of the purpose first. If officers believe a suspect may flee or evidence may be destroyed, the law allows an immediate search with a written record.

## Open points and uncertainty

- National Criminal Procedure Code 2074: search provisions and the identity of the authorizing official were not read.
- Telecommunications Act 2053 s. 19, the Electronic Transactions Act 2063 and the Organized Crime (Prevention) Act 2070 s. 18 were not read.
- The Supreme Court ruling and the 2074 guidelines are described from press sources only.
- Any information technology or cyber security legislation enacted in 2025 or 2026 was not checked.
- Gag, decryption and interception-capability rules are unknown.
