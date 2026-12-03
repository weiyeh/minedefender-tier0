---
type: GovernmentAccessLaw
title: "Thailand: government access to data"
description: "A court warrant protects the dwelling with statutory exceptions; officials can demand traffic and user data from a provider without a court, and every service provider must keep traffic data for at least 90 days."
jurisdiction: "Thailand"
code: th
region: Asia-Pacific
constitutional_home_protection: "yes (2017 Constitution s 33: court order or warrant, 'or where there are other grounds as provided by law')"
constitutional_communications_secrecy: "yes (s 36: court order or warrant, or other grounds prescribed by law; s 32 privacy)"
home_search_authority: "judge: Criminal Procedure Code ss 57-59, 69, 92 (court-issued search warrant)"
home_search_warrantless_exceptions: "Criminal Procedure Code s 92: call for help from inside, flagrant offence, pursuit of an offender, reasonable belief that delay would let evidence be moved or destroyed, arrest of the occupier"
provider_content_authority: "judge: Computer Crime Act B.E. 2550 as amended B.E. 2560, ss 18(4)-(8), 19 (court permission to copy, access, decrypt or seize)"
provider_metadata_authority: "executive: Computer Crime Act s 18(2) (competent official summons traffic data, no court)"
provider_subscriber_data_authority: "executive: Computer Crime Act s 18(3) (competent official orders user data handed over, no court)"
hosted_service_in_scope: "yes: 'service provider' includes a person who stores computer data for the benefit of another person (Computer Crime Act s 3)"
interception_authority: "mixed: court under special laws (Special Case Investigation Act, reported, not read); National Intelligence Act 2019 reported to allow the agency to use 'any means'"
interception_capability_duty: "unknown: none found in the texts read"
data_retention_mandate: "yes: traffic data at least 90 days, up to 2 years on an official's order, all service providers; user data 90 days after service ends (Computer Crime Act s 26)"
intelligence_access_without_court: "yes: reported that the National Intelligence Act B.E. 2562 lets the National Intelligence Agency obtain information by any means, and the Cybersecurity Act allows access without judicial review for critical threats (Freedom House; not read)"
gag_order: "unknown: no secrecy duty on the provider read; officials are barred from disclosing data obtained (Computer Crime Act ss 22-24)"
notice_to_person: "required-after (Computer Crime Act s 19: record of reasons given to the owner or possessor of the computer system before or as soon as possible after court-permitted action); not for s 18(1)-(3) requests"
compelled_decryption: "both (Computer Crime Act s 18(7), with court permission under s 19)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom House FOTN 2024 says monitoring occurs 'with limited, if any, oversight', judges approve requests without serious deliberation, and Pegasus spyware was used on activists"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Thailand_2017?lang=en", "https://sherloc.unodc.org/cld/uploads/res/document/commission-of-computer-related-offences-act-no--2-be-2560-2017_html/Thailand_-_Computer_Crimes_Act_2017.pdf", "https://www.icj.org/wp-content/uploads/2012/12/Thailand-Computer-Crime-Act-2007-eng.pdf", "https://www.icj.org/wp-content/uploads/2012/12/Thailand-Criminal-Procedure-Code-1934-2008-eng.pdf", "https://freedomhouse.org/country/thailand/freedom-net/2024", "https://freedomhouse.org/country/thailand/freedom-net/2025", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, th, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Thailand: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/th_thailand.md).

## Plain summary

Thailand's Constitution says a dwelling may be searched only on a court order or warrant, or on other grounds the law provides, and the criminal procedure code lists those other grounds. For the hosted copy, the Computer Crime Act lets a "competent official" demand traffic data and user data from a service provider without going to court; a court's permission is needed to copy, access, decrypt or seize computer data. The same Act requires every service provider, including one that only stores data for others, to keep traffic data for at least 90 days. That retention duty conflicts with a service that keeps nothing unless the customer asks. Security and intelligence laws are reported to give wider access with little oversight.

## Constitutional protection of the home and of communications

Constitution of 2017 (primary, English text):

- s 32: right to privacy; exploitation of personal information is not permitted except under a law enacted "only to the extent of necessity of public interest".
- s 33: "Entry into a dwelling without the consent of its possessor or a search of a dwelling or private place shall not be permitted, except by an order or a warrant issued by the Court or where there are other grounds as provided by law."
- s 36: liberty of communication; disclosure or interception of communications "shall not be permitted, except by an order or a warrant issued by the Court or where there are other grounds as prescribed by law".

## Search and seizure in the home

Criminal Procedure Code (primary, but read in a poorly scanned bilingual translation current to 2008, so wording is approximate): ss 57-59 as revised in 2004 give the court the power to issue search warrants; s 69 lists the grounds, including to "discover and seize any article which may be used as evidence". Section 92 allows a search of a private place without a warrant in listed cases: a call for help from inside, an offence being committed there, a pursued offender hiding there, reasonable grounds to believe that because of the delay in obtaining a warrant the article "will be transferred or have been destroyed", and the arrest of the occupier. The officer must then give the occupier a record of the search and its grounds and report to a superior. Amendments after 2008 were not checked.

## Access to data held by a service provider

Commission of Computer-Related Offences Act B.E. 2550 (2007) as amended by Act (No. 2) B.E. 2560 (2017) (primary: Office of the Council of State translation on UNODC SHERLOC; 2007 translation on the ICJ site):

- s 3: "service provider" means a person who gives others access to the Internet or the ability to communicate through a computer system, and "a person who stores computer data for the benefit of another person". A hosted metadata service is within the second limb.
- s 18(1)-(3): where there is reasonable cause to believe an offence under the Act has occurred, the competent official may require documents and data from persons concerned, summon "computer traffic data" from providers, and order a service provider "to hand over ... data concerning users, which are required to be retained under section 26 or which are in possession or in custody of the service provider, or to retain the such data". No court is required. The recipient must comply within 7 days, or the period set by the official of 7 to 15 days.
- s 18 second paragraph: police inquiry officials investigating offences under other laws may ask the competent official to use these powers.
- ss 18(4)-(8), 19: copying computer data, ordering handover of data or equipment, accessing a computer system, decryption and seizure require a motion to the court and its order of permission; the official reports to the court within 48 hours of starting.
- s 27 (2007 text): refusing an order under s 18 is punishable by fine.

## Interception and real-time collection

The Computer Crime Act powers are for stored data. Freedom House reports that a 2012 cabinet decision allowed interception of internet communications without a court order in certain cases, and that the Royal Decree on Measures for Protection and Suppression of Technology Crimes B.E. 2566 (2023) lets telecommunication companies give user data to police (secondary: FOTN 2024, C6). The Special Case Investigation Act and narcotics laws, which contain court-authorised interception powers, were not read.

## Data retention duties

Computer Crime Act s 26 as amended in 2017 (primary): "A service provider must retain computer traffic data for a period of not less than ninety days as from the date on which such data enter a computer system"; the competent official may order retention "exceeding ninety days but not exceeding two years" in an individual case. Under the 2007 text of s 26 the provider must also keep user data needed to identify the user until at least 90 days after the service ends, and failure carries a fine of up to 500,000 baht. A ministerial notification specifies which providers keep what; it was not read. No court ruling striking down s 26 was found.

## Intelligence and national security access

Not read in primary text. Freedom House reports that the National Intelligence Act of 2019 lets the National Intelligence Agency obtain information affecting "national security" and, if it is not provided, "use any means, including electronic, telecommunication devices or other technologies"; and that under the Cybersecurity Act officials can access computer systems and copy data for "critical level threats" without notifying affected persons (secondary: FOTN 2024, C5-C6). No independent oversight body was identified.

## Secrecy, notice and transparency

Section 19 requires the official, before acting on a court's permission, to give the owner or possessor of the computer system a copy of the record of reasons, or as soon as possible if absent. For us as possessor that is notice to the provider, not to the customer. No provision was read that forbids a provider from telling its customer about a s 18 request. Sections 22-24 bar officials from disclosing data they obtain. Freedom House notes that large platforms publish government request figures for Thailand.

## Compelled decryption and assistance

s 18(7): the competent official may decrypt "computer data of any person or ... [order] persons concerned in the encryption of computer data to undertake decryption thereof or co-operate", with court permission under s 19. This reaches both a provider and an individual.

## Cross-border requests

Thailand is not among the parties to the Budapest Convention (secondary: Wikipedia list as of May 2026; the Council of Europe country page refused access). No CLOUD Act agreement. Mutual assistance law was not read.

## What MineDefender must build

- A decision before deployment: Computer Crime Act s 26 obliges a service provider to retain traffic data for at least 90 days and user-identifying data. This conflicts with "we keep nothing unless you ask" and may mean an instance should not be deployed here, unless counsel confirms the ministerial notification leaves Tier 0 outside the retention classes.
- An intake check with two tracks: s 18(1)-(3) requests signed by a competent official appointed under the Act (no court order needed) for traffic and user data; s 18(4)-(8) actions only with the court's permission order (s 19).
- A 7-day response clock, extendable to the period the official sets, up to 15 days (s 18).
- A preservation workflow for individual orders to retain up to 2 years (s 26).
- A decryption-order procedure: we can only decrypt what we hold keys for (s 18(7)).
- A per-request audit record and transparency counters by track.
- Customer notification by default, since no gag was found; counsel to confirm, with a delayed-notice queue.
- Since nearly all Tier 0 data is traffic or user data, most of it is reachable without a court; minimising the hosted copy is limited by the s 26 minimum.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Thailand.** Thai law lets an authorised official require us to hand over connection (traffic) data and information identifying our users without a court order, where the official has reasonable cause to believe a computer-related offence has occurred. A court's permission is needed before officials copy other computer data, access our systems, require decryption or seize equipment. Thai law also requires service providers to keep traffic data for at least 90 days. We check and record every request and will generally tell you unless the law prevents it.

**Your data in your home in Thailand.** The Constitution protects your dwelling and your communications. A search of your home generally requires a warrant issued by a court. The law allows a search without a warrant in listed situations, such as an offence in progress or a reasonable belief that evidence would be moved or destroyed before a warrant could be obtained. With a court's permission, officials may also require you to decrypt data.

## Open points and uncertainty

- The ministerial notification under s 26 defining which providers must retain which data: not read; decisive for the deployment question.
- Criminal Procedure Code read from a degraded scan current to 2008; later amendments unverified.
- Cybersecurity Act B.E. 2562, National Intelligence Act B.E. 2562, Special Case Investigation Act, the 2023 Royal Decree on technology crime and its 2025 amendment: secondary only or not read.
- Whether any rule forbids notifying the customer of a s 18 request: not established.
- Budapest status from a secondary list.
