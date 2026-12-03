---
type: GovernmentAccessLaw
title: "Cuba: government access to data"
description: "The 2019 Constitution makes the home and communications inviolable save by warrant of a 'competent authority', which need not be a judge; a 2019 decree-law is reported to allow electronic surveillance without prior judicial approval and providers must keep traffic records for at least a year."
jurisdiction: "Cuba"
code: cu
region: Americas
constitutional_home_protection: "limited (Constitution art. 49: entry by warrant of a 'competent authority', not necessarily a judge)"
constitutional_communications_secrecy: "limited (Constitution art. 50: interception by warrant of a 'competent authority')"
home_search_authority: "unknown: Constitution art. 49 'competent authority'; Ley 143/2021 Del Proceso Penal could not be read"
home_search_warrantless_exceptions: "permission of the inhabitants (Constitution art. 49); statutory exceptions unknown"
provider_content_authority: "unknown: not established; no prior judicial approval reported for electronic surveillance (Decree-Law 389 of 2019, per Freedom on the Net 2024)"
provider_metadata_authority: "unknown: not established from primary text"
provider_subscriber_data_authority: "unknown: not established from primary text"
hosted_service_in_scope: "unclear: internet services are provided by the state operator; private hosting is reported to be restricted (Decree-Law 370, per Freedom on the Net 2024)"
interception_authority: "executive: reported, investigators conduct electronic surveillance and 'prior judicial approval is not required' (Decree-Law 389 of 2019, per Freedom on the Net 2024); primary text not read"
interception_capability_duty: "unknown"
data_retention_mandate: "yes: at least one year, internet service providers, addresses of all traffic (Resolution 179/2008, per Freedom on the Net 2024; primary text not read)"
intelligence_access_without_court: "yes: reported, no prior judicial approval for electronic surveillance (Freedom on the Net 2024)"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown (encryption reported to require prior approval: MINCOM Resolution 99/2019, per Freedom on the Net 2024)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: constitutional safeguards for communications are 'frequently breached' and the country 'lacks an independent judicial system' (Freedom House, Freedom on the Net 2024)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Cuba_2019?lang=en", "https://freedomhouse.org/country/cuba/freedom-net/2024", "https://freedomhouse.org/country/cuba/freedom-net/2025", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: []
tags: [government-access, cu, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Cuba: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/cu_cuba.md).

## Plain summary

Cuba's 2019 Constitution says the home and communications are inviolable, but it allows entry and interception on a warrant from a "competent authority" and does not say that this must be a judge. We could not read the criminal procedure law. An independent report states that a 2019 decree-law lets investigators carry out electronic surveillance without prior judicial approval, that internet providers must keep traffic records for at least a year, and that encryption needs official authorisation. The same report says the courts are not independent. Telecommunications are run by a state company. We could not establish any reliable legal protection for a hosted copy in Cuba, and the same doubts apply to data kept at home.

## Constitutional protection of the home and of communications

Constitution of 2019 (English text on Constitute, read today). Art. 48: right to personal and family privacy. Art. 49: "The home is an inviolable space. One may not enter in another dwelling without permission of the inhabitants, except through a warrant issued by a competent authority following the legal formalities and for a motive previously defined by the law." Art. 50: "Correspondence and other forms of communication between persons are inviolable. They may only be intercepted or registered through a warrant issued by a competent authority in the cases and with the formalities established by the law"; material obtained in violation is not evidence. Art. 97 recognises a right of access to one's personal data in public registries. Neither article requires a judge.

## Search and seizure in the home

Not established. Ley 143/2021 Del Proceso Penal (Gaceta Oficial No. 140 Ordinaria of 7 December 2021, per a search-result description) could not be opened on any site today, so who signs a search warrant (instructor, prosecutor or court) is unverified. Freedom on the Net 2024 reports "unjustified searches and equipment confiscation" against journalists and activists, and that Decree-Law 370 art. 71 "authorizes the seizure of work equipment used to connect to the internet" (secondary).

## Access to data held by a service provider

Not established from primary text. The state company ETECSA is the telecommunications provider. Freedom on the Net 2024 reports that MINJUS Resolution 484 lets the Ministry of Justice authorise access to citizen-file records without consent, and that the personal data law (Ley 149/2022, art. 17) allows personal data to be stored without consent for collective security, public order and defence (secondary; for Ley 149 see the privacy law note).

## Interception and real-time collection

Freedom on the Net 2024 (secondary): Decree-Law 389 of 2019, approved by the Council of State, "authorizes investigators to conduct electronic surveillance, including listening to and recording conversations, tracking location, intercepting communications, and accessing ICT systems", and "Prior judicial approval is not required to conduct such surveillance." The decree-law was not read.

## Data retention duties

Freedom on the Net 2024 (secondary): under Resolution 179/2008 internet service providers "must register and retain the addresses of all traffic for at least one year". Not read in primary text; currency unverified.

## Intelligence and national security access

See interception above. No independent oversight body was identified. Freedom on the Net 2024 states that Decree-Law 35 "does not establish procedures for judicial oversight, transparency measures, or appeals processes".

## Secrecy, notice and transparency

Not established.

## Compelled decryption and assistance

Freedom on the Net 2024 (secondary): anonymity and encryption technologies are restricted; under MINCOM Resolution 99/2019 providers "must obtain approval before using encryption to protect transmitted information". No key-disclosure rule was read.

## Cross-border requests

Cuba does not appear on the Council of Europe list of Parties, signatories or invited states to the Budapest Convention (archived list of 14 August 2026). No CLOUD Act agreement exists so far as found. Freedom on the Net 2024 reports that Decree-Law 370 art. 68 makes it illegal for Cubans to host content on platforms that are not mirror copies of locally hosted sites.

## What MineDefender must build

- Do not deploy a Tier 0 instance in Cuba on the present evidence: reported surveillance without judicial approval, a reported one-year traffic retention duty on providers (which conflicts with "we keep nothing unless you ask"), reported prior approval for encryption, state control of telecommunications, and no independent courts.
- If customers in Cuba use LocalDefender, the terms must not promise that a home search needs a judge: the Constitution requires only a "competent authority" (art. 49).
- Before any change of position, counsel must obtain and read Ley 143/2021, Decree-Law 389/2019, Decree-Law 35/2021, Decree-Law 370 and MINCOM Resolutions 99/2019 and 179/2008.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the criminal procedure law on searches, seizures and interception; the decree-laws and ministerial resolutions on surveillance, data retention and encryption, which are known here only from a secondary report; any rule on what a private hosting service may lawfully do in Cuba.

## Open points and uncertainty

- Only the Constitution was read in primary text. Every statement about decree-laws and resolutions comes from Freedom House, Freedom on the Net 2024 (coverage June 2023 to May 2024); the 2025 edition is abridged and adds no detail on these points.
- Unverified: Ley 143/2021 arts. on registro domiciliario and special investigative techniques; whether Decree-Law 389 was absorbed into Ley 143; current force of Resolution 179/2008; any 2025-2026 changes.
