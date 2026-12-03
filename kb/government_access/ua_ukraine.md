---
type: GovernmentAccessLaw
title: "Ukraine: government access to data"
description: "An investigating judge's ruling protects the home and data held by companies, but under martial law a head of a prosecutor's office may act in the judge's place where the judge cannot."
jurisdiction: "Ukraine"
code: ua
region: Europe
constitutional_home_protection: "yes (Art. 30)"
constitutional_communications_secrecy: "yes (Art. 31)"
home_search_authority: "judge: Criminal Procedure Code, Arts. 233(1), 234(2)"
home_search_warrantless_exceptions: "consent; urgent cases of saving life or property or hot pursuit, with an immediate application to the investigating judge afterwards (CPC Art. 233(1), (3)); martial law substitute authority (Art. 615)"
provider_content_authority: "judge: CPC Arts. 159, 162, 164 (temporary access), Art. 264 (covert access to information systems)"
provider_metadata_authority: "mixed: investigating judge for temporary access (CPC Arts. 162(1)(7), 164); 'decision of a prosecutor, court, investigating judge' (Law on Electronic Communications, Art. 121(1))"
provider_subscriber_data_authority: "mixed: Law on Electronic Communications, Art. 121(1); CPC Art. 162(1)(7)"
hosted_service_in_scope: "likely: temporary access applies to any person holding things, documents or computer systems (CPC Art. 159); the telecom-specific duties apply only to providers of electronic communications services (Law on Electronic Communications, Art. 2)"
interception_authority: "judge: CPC Arts. 246(3), 263, 264 (urgent start before the ruling under Art. 250)"
interception_capability_duty: "yes: providers of electronic communications services or networks must allow connection of the single interception system (Law on Electronic Communications, Art. 121(2)-(3))"
data_retention_mandate: "yes: records of services provided, for the limitation period set by law, providers of electronic communications services (Law on Electronic Communications, Art. 105)"
intelligence_access_without_court: "unknown: security service and counter-intelligence laws were not read"
gag_order: "yes: the fact and methods of covert measures may not be disclosed (CPC Art. 254(1))"
notice_to_person: "required-after (CPC Art. 253: written notice within twelve months of the end of the measure)"
compelled_decryption: "no (CPC Art. 236(6): officers may overcome logical protection if the person refuses; no duty to disclose found)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2025 scores state surveillance 3 of 6 and provider data collection 3 of 6; martial law has been in force since 2022"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Ukraine_2019?lang=en", "https://zakon.cc/law/document/read/4651-17", "https://zakon.cc/law/document/read/1089-20", "https://freedomhouse.org/country/ukraine/freedom-net/2025", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, ua, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Ukraine: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ua_ukraine.md).

## Plain summary

In Ukraine an investigating judge must generally approve a search of a home and any order making a company give investigators access to records it holds. Records about a person's communications and personal data in a database are treated as protected secrets, which raises the bar for access. Covert collection from networks and computer systems also needs a judge, and the person must be told afterwards, within twelve months. In urgent cases investigators may enter a home first and go to the judge straight afterwards. The biggest caveat is martial law: while it lasts, where a judge objectively cannot act, the head of a prosecutor's office may exercise the judge's powers.

## Constitutional protection of the home and of communications

Read in the English text on Constitute (as amended to 2019).

- Art. 30 guarantees inviolability of the dwelling; entry, examination or search is allowed only "pursuant to a substantiated court decision", except in urgent cases of saving life and property or direct pursuit of a suspect, where the law may set another procedure.
- Art. 31 guarantees privacy of mail, telephone conversations, telegraph and other correspondence; exceptions "shall be established only by a court".
- Art. 32 forbids collecting, storing or using confidential information about a person without consent, except as set by law.

## Search and seizure in the home

Criminal Procedure Code (CPC, Law 4651-VI). The official parliament site refused connections today; the text was read in Ukrainian on an unofficial mirror (zakon.cc) showing the version of 28 March 2024.

- No one may enter a home except with the voluntary consent of the possessor or on a ruling of an investigating judge (Art. 233(1)).
- Urgency: an investigator or prosecutor may enter before a ruling only in urgent cases of saving life or property or directly pursuing a suspect, and must then apply to the investigating judge without delay (Art. 233(3)).
- A search is carried out on an investigating judge's ruling, requested by the prosecutor or by the investigator with the prosecutor's agreement (Art. 234(2)-(3)).
- Computers: during a search officers may overcome logical protection systems if the person present refuses to remove them; if they find access to computer systems not named in the ruling but likely to hold relevant information, they may search and record the data on the spot (Art. 236(6)).

## Access to data held by a service provider

- The instrument is "temporary access to things and documents": the holder must let the party examine, copy and, if ordered, take them; for computer systems it is done by copying the information (Art. 159(1)). It is granted by a ruling of an investigating judge or court (Art. 164(1)).
- Protected secrets include information held by telecommunications operators and providers about communications, the subscriber and the services provided (Art. 162(1)(7)), and personal data held in a controller's database (Art. 162(1)(8)). Tier 0 connection metadata would fall at least under item 8.
- The Law on Electronic Communications (Law 1089-IX, mirror version of 1 January 2024) says access to information about a consumer and the facts of services provided is given "exclusively on the basis of a decision of a prosecutor, court, investigating judge" in the cases set by law (Art. 121(1); the prosecutor was added by Law 2137-IX of 15 March 2022).
- Scope: that law applies to a "provider of electronic communications services" (Art. 2, item 87). A hosted metadata store is probably not one, so Tier 0 would be reached by the general temporary-access rule rather than the telecom duties.

## Interception and real-time collection

Covert collection from electronic communications networks is an interference with private communication carried out without the users' knowledge (Art. 263(1)) and needs an investigating judge's ruling (Arts. 246(3), 263(2)). Covert access to electronic information systems also needs a ruling, except for information to which access is not restricted (Art. 264(1)-(2)). In exceptional urgent cases the measure may begin before the ruling and must stop at once if the judge refuses (Art. 250). Providers must allow the single system of technical means used by all authorised bodies to be connected to their networks (Law on Electronic Communications, Art. 121(2)-(3)).

## Data retention duties

Providers of electronic communications services must keep records of services provided for the limitation period set by law (Law on Electronic Communications, Art. 105). No retention duty on hosting or online services was found.

## Intelligence and national security access

Not established. The laws on the Security Service, counter-intelligence and operational-search activity were not read today. Under martial law, where the investigating judge objectively cannot exercise the powers in Arts. 163, 164, 233, 234, 245-248 and 250, the head of the relevant prosecutor's office exercises them by reasoned decision (Art. 615(1)(2)).

## Secrecy, notice and transparency

Information about the fact and methods of covert measures may not be disclosed by those who learn of it (Art. 254(1)). Persons whose constitutional rights were limited must be notified in writing by the prosecutor, within twelve months of the end of the measure (Art. 253). No rule on transparency reports was found.

## Compelled decryption and assistance

No duty to hand over keys or passwords was found. Officers may break protection themselves (Art. 236(6)), and persons who know how a system works "may" inform the investigator (same article).

## Cross-border requests

Ukraine is a party to the Budapest Convention (secondary: Wikipedia list of parties). Its status under the Second Additional Protocol was not confirmed. No CLOUD Act agreement was found.

## What MineDefender must build

- Legal-process intake that requires an investigating judge's or court's ruling naming us and describing the records (CPC Art. 164(1)), and that records, during martial law, any prosecutor's decision made under Art. 615 with its stated justification.
- Disclosure limited to copies of the records named (Art. 159(1)); we hold metadata only.
- A per-request audit record and transparency counters.
- Customer notification by default for temporary-access rulings, with a delayed-notice queue for covert measures, whose existence may not be disclosed (Art. 254(1)).
- No interception interface or retention store is required unless we become a provider of electronic communications services (Law on Electronic Communications, Arts. 105, 121); confirm with local counsel before launch.
- Hold no customer keys.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Ukraine.** If your data is stored on our servers in Ukraine, the authorities generally need a ruling from an investigating judge before we must give them access to your records. While martial law is in force, a head of a prosecutor's office may make that decision where a judge cannot. We will tell you about a request when the law allows it; for covert measures the law forbids disclosure, and the prosecutor must generally notify you later.

**Your data in your home in Ukraine.** If you keep your data only on your own device at home, the authorities generally need an investigating judge's ruling or your consent to enter and search. In urgent cases, to save life or property or when chasing a suspect, they may enter first and must then go to the judge without delay.

## Open points and uncertainty

- The code texts are from an unofficial mirror dated March 2024 (CPC) and January 2024 (electronic communications); amendments since then, and the current wording of Art. 615, were not checked (unverified).
- Security Service, counter-intelligence, intelligence and operational-search laws: not read.
- Second Additional Protocol status and Budapest details: secondary only.
- Freedom House's 2025 page gave scores without narrative.
