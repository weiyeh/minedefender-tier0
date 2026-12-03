---
type: GovernmentAccessLaw
title: "Australia: government access to data"
description: "No constitutional privacy right; homes are protected by statute and common law (magistrate's warrant), and a hosted copy can be reached by search warrant, assistance orders and Assistance and Access notices."
jurisdiction: "Australia"
code: au
region: Asia-Pacific
constitutional_home_protection: "no (Commonwealth Constitution has no bill of rights; protection is statutory and common law)"
constitutional_communications_secrecy: "no (statutory only: Telecommunications (Interception and Access) Act 1979 ss 7, 108)"
home_search_authority: "judge: Crimes Act 1914 (Cth) s 3E (issuing officer = magistrate, or justice of the peace/court officer authorised under State law)"
home_search_warrantless_exceptions: "consent; terrorism emergency entry (Crimes Act s 3UEA); conveyances in serious and urgent cases (s 3T); State and Territory police laws add their own"
provider_content_authority: "judge: TIA Act s 116 stored communications warrant (issuing authority appointed under s 6DB) for carriers; Crimes Act s 3E search warrant for other holders"
provider_metadata_authority: "police: TIA Act ss 178-180 (authorised officer of the agency, no court) for carriers and carriage service providers; Crimes Act s 3E warrant for other holders"
provider_subscriber_data_authority: "police: TIA Act s 178 (authorised officer of an enforcement agency) for carriers and carriage service providers"
hosted_service_in_scope: "likely: not a carrier for TIA Act access or retention, but a 'designated communications provider' under Telecommunications Act 1997 s 317C item 4 (electronic service with end-users in Australia) and reachable by ordinary search warrant"
interception_authority: "mixed: eligible Judge or nominated ART member for agencies (TIA Act s 46); Attorney-General for ASIO (s 9)"
interception_capability_duty: "yes: carriers and carriage service providers (TIA Act ss 190-191)"
data_retention_mandate: "yes: 2 years, carriers and internet service providers with infrastructure in Australia (TIA Act ss 187A, 187C); not hosting services"
intelligence_access_without_court: "yes: ASIO warrants are issued by the Attorney-General (TIA Act s 9; ASIO Act 1979 s 25A) and ASIO data authorisations are internal (TIA Act s 175)"
gag_order: "yes: TIA Act s 181B; Telecommunications Act 1997 s 317ZF; Crimes Act s 3ZQT"
notice_to_person: "not-required (no general duty found; occupier present at a search is shown the warrant; delayed notification search warrants under Crimes Act Part IAAA)"
compelled_decryption: "both (Crimes Act 1914 s 3LA; Surveillance Devices Act 2004 s 64A; ASIO Act s 34AAD; Telecommunications Act 1997 Part 15)"
budapest_convention: party
cloud_act_agreement: yes
practice_gap: "none-reported"
confidence: high
read_depth: mixed
sources: ["https://www.legislation.gov.au/C2004A02124/latest/text", "https://www.legislation.gov.au/C1914A00012/latest/text", "https://www.legislation.gov.au/C2004A05145/latest/text", "https://www.legislation.gov.au/C2004A01387/latest/text", "https://www.legislation.gov.au/C2004A02123/latest/text", "https://www.constituteproject.org/constitution/Australia_1985?lang=en", "https://senatorciccone.com.au/committee-to-review-international-production-order-scheme-for-sharing-electronic-information/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, au, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Australia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/au_australia.md).

## Plain summary

Australia has no constitutional right to privacy; every protection described here is an ordinary Act of Parliament that Parliament can change. To search a home, federal police generally need a warrant from a magistrate. To get a hosted copy from a company like MineDefender they would generally also need a search warrant, but Australia has unusually broad add-on powers: a magistrate can order a person who knows a system to help unlock it, and agencies can serve "technical assistance" notices on almost any online service without a court. The intelligence service (ASIO) works under warrants issued by a minister, not a judge. Requests are usually secret and nobody is required to tell the customer. The two-year metadata retention law applies to carriers and internet service providers, not to a hosting service like ours.

## Constitutional protection of the home and of communications

The Commonwealth Constitution contains no bill of rights and no provision on privacy, the home or correspondence (text read on Constitute; the only search hit for "privacy" is the website footer). Protection comes from statute and the common law of trespass. This note covers Commonwealth law; each State and Territory has its own police powers and surveillance devices legislation, not reviewed here.

## Search and seizure in the home

Primary text read: Crimes Act 1914 (Cth), compilation No. 167 of 27 August 2026.

- s 3E(1): an "issuing officer" may issue a warrant to search premises if satisfied by information on oath that there are reasonable grounds for suspecting evidential material is or will within 72 hours be there. "Issuing officer" (defined in the Part IAA interpretation section) is a magistrate, or a justice of the peace or court employee authorised under State or Territory law.
- s 3L: the executing officer may operate electronic equipment at the premises to access data, "including data not held at the premises", and copy it.
- Warrantless: s 3UEA (entry to prevent a thing being used in a terrorism offence where there is a serious and imminent threat to life, health or safety); s 3T (conveyances, serious and urgent circumstances).
- Part IAAA: delayed notification search warrants allow a covert search with the occupier told later (ss 3ZZBA-3ZZDC).

## Access to data held by a service provider

Primary text read: Telecommunications (Interception and Access) Act 1979 ("TIA Act"), compilation No. 134 of 27 August 2026.

- Stored content held by a "carrier" (defined in s 5(1) to include carriage service providers): a stored communications warrant from an "issuing authority" (judges, magistrates and certain tribunal members appointed by the Attorney-General, s 6DB) on reasonable grounds and a privacy/gravity balance (s 116). Preservation notices: s 107H.
- Metadata and subscriber data held by carriers: no court. An "authorised officer of an enforcement agency" may authorise disclosure of existing information if "reasonably necessary for the enforcement of the criminal law" (s 178); prospective data for offences punishable by 3 years or more (s 180). Content is excluded (s 172). ASIO self-authorises (s 175).
- These mechanisms work by lifting the secrecy duties in Telecommunications Act 1997 ss 276-278, which bind carriers and carriage service providers. A hosting service that is not a carriage service provider is outside them. For such a service the route is an ordinary s 3E search warrant executed on the company, or (for the AFP, limited subject matter) a notice to produce from a Federal Circuit and Family Court judge (Crimes Act s 3ZQO).
- Telecommunications Act 1997 Part 15 (compilation No. 118 of 27 October 2026): a "designated communications provider" includes anyone who "provides an electronic service that has one or more end-users in Australia" (s 317C item 4; "service includes a website", s 317D). Tier 0 is in scope. The notices cannot replace a warrant (s 317ZH).

## Interception and real-time collection

Agencies: an eligible Judge or nominated Administrative Review Tribunal member issues telecommunications service warrants for serious offences (TIA Act s 46). ASIO: the Attorney-General (s 9). Carriers and carriage service providers must have interception capability (ss 190-191). Covert remote access: computer access warrants (Surveillance Devices Act 2004 s 27A, issued under s 27C by an eligible Judge or nominated ART member), and, since the Surveillance Legislation Amendment (Identify and Disrupt) Act 2021, data disruption warrants (s 27KA), network activity warrants (s 27KK) and account takeover warrants issued by a magistrate (Crimes Act s 3ZZUN).

## Data retention duties

TIA Act s 187A: a provider must keep the s 187AA data set for the s 187C period (2 years; subscriber data until 2 years after account closure). It applies only to a service that carries communications and is operated by a carrier or an internet service provider, or declared by the Minister, where the operator has infrastructure in Australia (s 187A(3)). Content and web browsing history are excluded (s 187A(4)). No court has struck it down. On the text, a hosting service that is neither carrier nor ISP is not covered.

## Intelligence and national security access

ASIO obtains interception warrants (TIA Act s 9) and computer access warrants (ASIO Act 1979 s 25A) from the Attorney-General, and metadata by internal authorisation (TIA Act s 175). Oversight by the Inspector-General of Intelligence and Security and the Parliamentary Joint Committee on Intelligence and Security is stated from general knowledge and was not re-read today.

## Secrecy, notice and transparency

Disclosing the existence of a TIA Act data authorisation is an offence (s 181B). Disclosing assistance request/notice information is an offence (Telecommunications Act s 317ZF), but a provider may publish the total number of notices and requests received over a period of at least 6 months (s 317ZF(13)). A s 3ZQO notice may forbid disclosure (s 3ZQT). No general duty to notify the data subject was found.

## Compelled decryption and assistance

- Crimes Act s 3LA: a magistrate may order a suspect, owner, employee, user or system administrator to give "any information or assistance that is reasonable and necessary" to access data on a computer found under a warrant; non-compliance is an offence (5 years; more for serious offences). Parallel orders: Surveillance Devices Act s 64A; ASIO Act s 34AAD (made by the Attorney-General).
- Telecommunications Act Part 15 (Assistance and Access Act 2018): voluntary technical assistance requests (s 317G); compulsory technical assistance notices from the head of ASIO or an interception agency (s 317L); technical capability notices from the Attorney-General with the Communications Minister's approval (ss 317T, 317TAAA). None may require a "systemic weakness" or a new decryption capability (s 317ZG).

## Cross-border requests

Australia is a party to the Budapest Convention (secondary: Wikipedia list as of May 2026; Council of Europe site not reachable). TIA Act Schedule 1 lets Australian agencies issue international production orders to foreign "prescribed communications providers", a class that includes storage/back-up service providers, and Part 13 of the Schedule (cll 167-169) exempts compliance with incoming orders under a designated international agreement from the Australian prohibitions. The Australia-US CLOUD Act agreement is the designated agreement; it entered into force on 31 January 2024 (secondary: Parliamentary Joint Committee media release).

## What MineDefender must build

- Legal-process intake that checks the instrument type and signer: s 3E warrant (magistrate/JP), s 3LA order (magistrate), s 3ZQO notice (FCFCOA judge), technical assistance notice (agency chief, s 317L), technical capability notice (Attorney-General, s 317T).
- A check that any Part 15 notice does not demand what needs a warrant (s 317ZH) or a systemic weakness (s 317ZG), with a route to legal advice.
- A per-request audit record held under restricted access, because disclosure of notice information is an offence (s 317ZF; TIA Act s 181B).
- A delayed-notice queue: notify the customer only where no secrecy provision applies.
- Transparency counters in the form the Act allows: totals over periods of at least 6 months (s 317ZF(13)).
- Confirmation, before deploying, that the instance is not a carriage service or internet access service; if it were, s 187A would require 2 years of retention, in conflict with "we keep nothing unless you ask".
- Minimisation helps: we can only be compelled to assist with data and protections we hold or applied (s 317E), so customer-held keys reduce what can be demanded.
- Named staff briefed that a s 3LA order can be addressed to an employee or system administrator personally.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Australia.** Australia's constitution does not protect privacy; the protections are ordinary laws. Police generally need a warrant from a magistrate to take your records from us. Australian law also lets a magistrate order our staff to help unlock data, and lets security and police agencies require technical help from online services without going to a court, although they may not use that power in place of a warrant. The security service acts under warrants from a government minister, not a judge. We may be forbidden to tell you about a request, and the law does not require anyone to tell you afterwards. We hold connection metadata only, and we publish the totals the law lets us publish.

**Your data in your home in Australia.** Police generally need a warrant from a magistrate to search your home and the devices in it. There are exceptions, including your consent and certain terrorism emergencies, and some warrants allow a secret search with notice given later. A magistrate can order you to give access to your own device, and refusing is a crime. We hold no copy of data kept only on your LocalDefender box.

## Open points and uncertainty

- State and Territory search, surveillance-device and assistance laws were not reviewed.
- Second Additional Protocol to the Budapest Convention: signature or ratification by Australia unverified.
- Oversight bodies (IGIS, PJCIS, Commonwealth Ombudsman inspections) stated from general knowledge, not re-read today.
- Whether any 2025-2026 electronic surveillance reform Bill has passed: the compilations read are dated August to October 2026 and still show the structure above; no separate check of pending Bills.
- The CLOUD Act agreement text itself was not read; in-force date is from a secondary source.
