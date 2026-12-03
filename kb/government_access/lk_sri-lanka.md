---
type: GovernmentAccessLaw
title: "Sri Lanka: government access to data"
description: "The Constitution has no right to privacy or to an inviolable home; under the Computer Crime Act a Magistrate's warrant is the rule for obtaining provider data and interception, but police may act without a warrant in urgent, confidential cases."
jurisdiction: "Sri Lanka"
code: lk
region: Asia-Pacific
constitutional_home_protection: "no (no article found; privacy appears only as a ground for restricting access to information, Art. 14A(2))"
constitutional_communications_secrecy: "no (no article found)"
home_search_authority: "unknown: Code of Criminal Procedure Act No. 15 of 1979 not read; Computer Crime Act s. 21 lets police search 'in the manner provided for by law'"
home_search_warrantless_exceptions: "unknown for the home; for provider data and interception: urgency plus risk of loss plus need for confidentiality (Computer Crime Act s. 18(2))"
provider_content_authority: "mixed: Magistrate's warrant (Computer Crime Act s. 18(1)); police or expert without warrant in urgent cases (s. 18(2))"
provider_metadata_authority: "mixed: Magistrate's warrant for traffic data (s. 18(1)(i)); police or expert without warrant in urgent cases (s. 18(2))"
provider_subscriber_data_authority: "mixed: Magistrate's warrant for subscriber information (s. 18(1)(i)); police or expert without warrant in urgent cases (s. 18(2))"
hosted_service_in_scope: "yes: 'service provider' includes any entity that processes or stores computer data on behalf of a communications provider or its customers (Computer Crime Act s. 38)"
interception_authority: "mixed: Magistrate's warrant (s. 18(1)(ii)); police or expert without warrant in urgent cases (s. 18(2)); ministerial order under the Telecommunications Act (secondary, Freedom House)"
interception_capability_duty: "unknown: duty to assist an investigation on request (s. 23); no build duty found"
data_retention_mandate: "yes: regulator requirements on mobile operators, call detail records 10 years, NAT records 3 months (secondary: UNODC fiche); none found for hosting services"
intelligence_access_without_court: "yes: interception on the order of a minister (secondary: Freedom House, citing the Telecommunications Act)"
gag_order: "yes: service provider must keep strictly confidential that information was requested, obtained or preserved (Computer Crime Act s. 24(2))"
notice_to_person: "not-required (none found; owner receives a list of seized items, s. 22(1))"
compelled_decryption: "unknown (general duty to make disclosure and assist, Computer Crime Act s. 23; no express key rule found)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: monitoring of calls and social media by police units and possible spyware use (Freedom House, Freedom on the Net 2024, C5)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Sri_Lanka_2015?lang=en", "https://web.archive.org/web/2022/http://documents.gov.lk/files/act/2007/7/24-2007_E.pdf", "https://sherloc.unodc.org/cld/uploads/pdf/El%20Evidence%20Hub/SOUTH_ASIA/eEvidence_Country_Fiche_SRI_LANKA.pdf", "https://freedomhouse.org/country/sri-lanka/freedom-net/2024", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://www.justice.gov/criminal/cloud-act-resources", "https://web.archive.org/web/2024id_/https://www.coe.int/en/web/octopus/-/sri-lanka"]
saved_text: []
tags: [government-access, lk, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Sri Lanka: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/lk_sri-lanka.md).

This note is a working summary for engineering and drafting, not legal advice.

## Plain summary

Sri Lanka's Constitution does not contain a right to privacy, to an inviolable home or to secret correspondence, so protection comes from ordinary statutes. Under the Computer Crime Act a police officer or appointed expert generally needs a Magistrate's warrant to obtain subscriber information, traffic data or other information from a service provider, or to intercept communications. The same Act lets them do all of this without a warrant when the investigation is urgent, evidence may be lost and confidentiality is needed. A provider that receives a request must keep it secret. The rules for searching a home under the general criminal procedure code were not read for this note, which is its biggest gap.

## Constitutional protection of the home and of communications

No article protecting the home, correspondence or privacy was found in the Constitution (Constitute Project text searched). Privacy appears only as a permitted ground for restricting the right of access to information (Art. 14A(2)). Freedom House states likewise that "the constitution does not recognize the right to privacy". The Constitution therefore does not itself require a judge's order for a search.

## Search and seizure in the home

The Code of Criminal Procedure Act No. 15 of 1979 was not read today, so the general rules on search warrants and warrantless searches are not established here. The Computer Crime Act No. 24 of 2007 (official gazette copy read via the Internet Archive) provides:

- A police officer may, in an investigation under the Act, "exercise powers of arrest, search, or seizure of any information accessible within any premises, in the manner provided for by law" (s. 21(1)); no officer may access a computer unless certified by the Inspector General of Police as having the required skill (s. 21(2)).
- Searchers must not hamper the ordinary use of a computer and may seize it only where inspection on the premises is impossible or seizure is essential (s. 20).
- The owner must be given a complete list of items and data seized (s. 22(1)).

## Access to data held by a service provider

- **With a warrant.** An expert or police officer may, "under the authority of a warrant issued in that behalf by a Magistrate", "obtain any information including subscriber information and traffic data in the possession of any service provider" (s. 18(1)(i)). The wording "any information" covers stored content as well.
- **Without a warrant.** They may exercise the same powers without a warrant if "(a) the investigation needs to be conducted urgently; and (b) there is a likelihood of the evidence being lost, destroyed, modified or rendered inaccessible; and (c) there is a need to maintain confidentiality regarding the investigation" (s. 18(2)). The UNODC country fiche notes that urgency is not defined.
- **Scope.** "Service provider" means a public or private entity which lets its customers communicate by means of a computer system "and any other entity that processes or stores computer data or information on behalf of that entity or its customers" (s. 38). A hosted Tier 0 service is in scope.
- **Preservation.** By written notice the person in control of a computer may be required to preserve information for up to seven days, extendable by a Magistrate to ninety days in aggregate (s. 19).
- **General production.** The UNODC fiche reports that s. 66 of the Code of Criminal Procedure Act ("summons to produce document or other thing") is used for providers that are not licensed telecom operators and that it does not give requisition powers to the police (secondary).
- These powers apply to investigations under the Computer Crime Act. Freedom House reports that the Online Safety Act 2024 requires internet intermediaries to provide personal data about users who violate that Act (secondary; not read).

## Interception and real-time collection

Under a Magistrate's warrant, or without one in the s. 18(2) circumstances, an expert or police officer may "intercept any wire or electronic communication including subscriber information and traffic data, at any stage of such communication" (s. 18(1)(ii)). The Minister may prescribe procedures for retention and interception by regulation (s. 18(4)); no such regulation was found. Freedom House reports that under the Telecommunications Act communications can be intercepted "on the order of a minister or a court, or in connection with a criminal investigation" (secondary; Act not read).

## Data retention duties

The UNODC fiche reports that the Telecommunications Act sets no retention period but that the regulator requires mobile operators to keep NAT records for three months and call detail records for ten years (secondary). No retention duty on hosting services was found. The power in s. 18(4) to prescribe retention by regulation is a watch item.

## Intelligence and national security access

Apart from the ministerial interception order reported by Freedom House, no intelligence statute was read. The Prevention of Terrorism Act and its proposed replacement were not examined. No oversight body was identified.

## Secrecy, notice and transparency

"Every service provider from whom any information has been requested or obtained and any person to whom a written notice has been issued for the preservation of any information shall maintain strict confidentiality in relation to such information and the fact that such information has been requested, obtained or required to be preserved" (s. 24(2)); breach is punishable with a fine up to three hundred thousand rupees or up to two years' imprisonment (s. 24(4)). A provider is not liable for disclosures made for an investigation (s. 24(3)). No duty to notify the person afterwards was found. Whether aggregate transparency reports are compatible with s. 24(2) is unclear.

## Compelled decryption and assistance

"Any person who is required to make any disclosure or to assist in an investigation under this Act, shall comply with such requirement" (s. 23(1)); obstruction or failure to comply is an offence (s. 23(2)). No express rule on keys or passwords was found, but this general duty could be used to demand them from a provider or an individual.

## Cross-border requests

The Council of Europe Octopus country page (2024 Internet Archive copy) gives the Budapest Convention status as: Party. Sri Lanka has ratified the Budapest Convention (UNODC fiche; Wikipedia list). Its status under the Second Additional Protocol was not established. The US Department of Justice page lists no CLOUD Act agreement with Sri Lanka. Foreign requests go through the Mutual Assistance in Criminal Matters Act No. 25 of 2002 as amended in 2018, with a Magistrate taking the evidence (UNODC fiche, secondary).

## What MineDefender must build

- An intake check that asks for the Magistrate's warrant (s. 18(1)) and, where none is produced, a written statement that the three s. 18(2) conditions are met, recording the officer's identity and IGP certification (s. 21(2)).
- A preservation function for a seven-day written notice extendable to ninety days by a Magistrate (s. 19); it freezes data and never deletes.
- A strict confidentiality mode: requests and preservation notices must not be disclosed to the customer "other than with lawful authority" (s. 24(2)), so the default is a delayed-notice queue that releases only on legal clearance.
- A per-request audit record held internally.
- Transparency counters kept internally until counsel confirms publication does not breach s. 24(2).
- No data retention duty was found for a hosting service, so "we keep nothing unless you ask" appears compatible; recheck if regulations are made under s. 18(4).
- No customer keys held by us, since the s. 23 duty to assist reaches whatever we can do.
- Minimisation of the hosted copy, because s. 18(1)(i) reaches "any information" in our possession.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Sri Lanka.** If you choose the hosted copy, your connection records are held by us in Sri Lanka. The police generally need a Magistrate's warrant to obtain your records from us, but the law lets them act without a warrant when they consider the matter urgent, the evidence at risk and secrecy necessary. When we receive such a request the law forbids us to tell you. We check each request and hand over only what it covers.

**Your data in your home in Sri Lanka.** If you keep your records on a LocalDefender box at home, we hold nothing and cannot hand anything over. Sri Lanka's Constitution does not guarantee the privacy of the home; searches are governed by the criminal procedure law, which we have not been able to summarise reliably here. Anyone asked to assist a computer crime investigation is legally required to comply.

## Open points and uncertainty

- Code of Criminal Procedure Act No. 15 of 1979: search warrant and warrantless search rules not read (unverified).
- Sri Lanka Telecommunications Act No. 25 of 1991: interception provisions not read; statement rests on Freedom House.
- Online Safety Act No. 9 of 2024 and any 2025 or 2026 amendment or repeal: not read.
- Prevention of Terrorism Act search and seizure powers: not read.
- Whether the Computer Crime Act has been amended since 2007 was not confirmed.
- Second Additional Protocol status unknown.
