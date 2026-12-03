---
type: GovernmentAccessLaw
title: "North Korea: government access to data"
description: "The constitution guarantees the home and correspondence and requires a 'legal warrant' for a home search, but no procedural or communications law could be read and credible reports describe pervasive surveillance with no independent courts."
jurisdiction: "North Korea"
code: kp
region: Asia-Pacific
constitutional_home_protection: "limited (Constitution Art. 79: no home search 'without a legal warrant'; issuing authority not stated)"
constitutional_communications_secrecy: "limited (Constitution Art. 79: privacy of correspondence guaranteed; no enforcement mechanism identified)"
home_search_authority: "unknown: Criminal Procedure Law not read"
home_search_warrantless_exceptions: "unknown"
provider_content_authority: "unknown: no statute read"
provider_metadata_authority: "unknown: no statute read"
provider_subscriber_data_authority: "unknown: no statute read"
hosted_service_in_scope: "unclear: networks and hosting are state-run; no provider statute was read"
interception_authority: "unknown: no statute read"
interception_capability_duty: "unknown: no statute read"
data_retention_mandate: "unknown (no statute read)"
intelligence_access_without_court: "unknown: no statute read; reported in practice as unrestricted"
gag_order: "unknown: no statute read"
notice_to_person: "unknown (no statute read)"
compelled_decryption: "unknown (no statute read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom in the World 2025 states 'Surveillance is pervasive, arbitrary arrests and detention are common' and scores 0 of 4 for an independent judiciary and for due process"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Peoples_Republic_of_Korea_2016?lang=en", "https://freedomhouse.org/country/north-korea/freedom-world/2025", "https://www.state.gov/reports/2024-country-reports-on-human-rights-practices/north-korea/"]
saved_text: []
tags: [government-access, kp, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# North Korea: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/kp_north-korea.md).

This note is research, not legal advice. Apart from one article of the constitution, no North Korean legal text could be read today. Everything else is either unknown or taken from named secondary sources about practice.

## Plain summary

North Korea's constitution says the home and private correspondence are protected and that a home may not be searched without a legal warrant. We could not read any law that says who issues that warrant, or any law on telecommunications, interception or data held by a company. Credible outside reports describe pervasive state surveillance, no independent courts and no due process. There is no basis on which we could tell a customer that data on a server in North Korea, or in a home there, is protected from the authorities. Ordinary users there connect to a state-run intranet, not the global internet, so a hosted instance is not a realistic deployment.

## Constitutional protection of the home and of communications

- Constitution Art. 79: "Citizens are guaranteed inviolability of the person and the home, and privacy of correspondence. No citizen can be placed under control or arrest nor can a citizen's home be searched without a legal warrant" (primary; English text on Constitute, which presents the constitution as revised to 2016; later revisions were not checked).
- The article does not say who issues the warrant. No constitutional court or other body able to enforce the article was identified.

## Search and seizure in the home

- Not established. The Criminal Procedure Law was not located on any reachable official or legislation database today.

## Access to data held by a service provider

- Not established. No telecommunications, computer network or cybercrime statute was read.

## Interception and real-time collection

- Not established in law. Reported practice: Freedom House cites Stimson Center research indicating that, as the smartphone market expanded, "the state was engaging in more extensive monitoring of its citizens, supported by digital technology" (Freedom in the World 2025).

## Data retention duties

- Not established.

## Intelligence and national security access

- Not established in law. Reported practice: "Surveillance is pervasive" (Freedom in the World 2025). The US State Department's 2024 human rights report on North Korea was opened; it describes threats, harassment and surveillance directed at persons abroad, and in the shortened format read today contains no separate section on interference with privacy at home.

## Secrecy, notice and transparency

- Not established.

## Compelled decryption and assistance

- Not established.

## Cross-border requests

- North Korea does not appear among the states that have ratified the Budapest Convention (secondary list as of May 2026), and no CLOUD Act agreement exists (not confirmed from a primary source).
- Sanctions and export-control rules that would bear on operating any service there were not researched.

## What MineDefender must build

- Nothing should be built on the assumption of legal protection: no statute on legal process could be read, so no intake check, notice rule or transparency rule can be specified (see Constitution Art. 79 for the only text confirmed).
- The reported absence of independent courts and due process (Freedom in the World 2025, scores of 0 of 4 on both) means a validity check on requests would have no reliable reference point.
- Recommendation for the owner: do not deploy a hosted instance in North Korea; if the jurisdiction must appear in the terms, state that no instance is offered there.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. What is missing: the Criminal Procedure Law (who authorises searches and seizures), every law on telecommunications, interception, data retention and state security, and any evidence that the constitutional warrant requirement is applied in practice. The only accurate statement available is negative: we do not operate servers in North Korea and cannot describe what protection, if any, the law there gives to data in a home.

## Open points and uncertainty

- Unverified: all fields marked unknown; the current text of the constitution after 2016.
- Unverified: Budapest Convention and CLOUD Act status beyond a secondary list.
- Not done: no search engine query was spent on this jurisdiction; UNODC SHERLOC was opened but its database is rendered by script and returned no usable legislation list.
- The practice statements come from Freedom House and are labelled as reported; no UN report was read today.
