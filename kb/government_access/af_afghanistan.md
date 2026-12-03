---
type: GovernmentAccessLaw
title: "Afghanistan: government access to data"
description: "The 2004 Constitution's protection of the home and of communications is no longer applied: the de facto authorities abolished it, no formal legal framework replaces it, and no enforceable limit on access to hosted data or to the home could be identified."
jurisdiction: "Afghanistan"
code: af
region: Asia-Pacific
constitutional_home_protection: "no (2004 Constitution Art. 38 abolished by the de facto authorities; no replacement found)"
constitutional_communications_secrecy: "no (2004 Constitution Art. 37 abolished by the de facto authorities; no replacement found)"
home_search_authority: "unknown: no rule in force identified; a 'Criminal Procedure Code for Courts' of 4 January 2026 was not read"
home_search_warrantless_exceptions: "unknown"
provider_content_authority: "unknown"
provider_metadata_authority: "unknown"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: no provider definition in force was identified"
interception_authority: "unknown"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown"
intelligence_access_without_court: "unknown: the intelligence directorate claims to act under a law derived from sharia that it has not shared with the UN mission (search-result summary of a UN report, not opened)"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: forcible entry into homes and offices and door-to-door searches without respect for the former constitutional safeguards (US State Department, 2023 Country Report, s. 1.h); legal uncertainty about prior legislation (EUAA Country Guidance, 2026)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Afghanistan_2004?lang=en", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/afghanistan/", "https://www.euaa.europa.eu/country-guidance-afghanistan/5-actors-protection-0", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, af, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Afghanistan: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/af_afghanistan.md).

This note is a working summary for engineering and drafting, not legal advice. Its confidence is low because the law in force could not be identified.

## Plain summary

Afghanistan's 2004 Constitution protected the home and the confidentiality of communications and required a court order for a search except in cases of evident crime. Since August 2021 the country has been run by the Taliban as de facto authorities, who according to the EU Agency for Asylum abolished that Constitution and have enacted no formal legal framework in its place, ruling largely by decree. It is uncertain whether earlier statutes on criminal procedure, cybercrime and telecommunications are still applied. Credible reports describe forcible entry into homes and door-to-door searches. No rule could be found that would let MineDefender check whether a demand for hosted data is lawful, so customers should assume the authorities can obtain data held in the country without independent control.

## Constitutional protection of the home and of communications

The 2004 Constitution (Constitute Project text) provided in Art. 37 that "Freedom and confidentiality of correspondence, as well as communications of individuals, whether in the form of a letter or via telephone, telegraph, as well as other means, shall be secure from intrusion. The state shall not have the right to inspect personal correspondence and communications, unless authorized by provisions of the law." Art. 38: "No one, including the state, shall have the right to enter a personal residence or search it without the owner's permission or by order of an authoritative court, except in situations and methods delineated by law. In case of an evident crime, the responsible official shall enter or search a personal residence without prior court order" and then obtain a court order within the legal time limit. The EU Agency for Asylum (EUAA) country guidance states: "The de facto authorities have ruled without a constitution since abolishing the one of 2004. No formal legal framework has been enacted; instead, the Taliban have asserted that sharia provides 'a comprehensive legal framework' for governance." These articles are therefore recorded as history, not as protection in force.

## Search and seizure in the home

No rule in force was identified. The EUAA reports that on 4 January 2026 the de facto government issued a "Criminal Procedure Code for Courts" of 119 articles, several of which "appear to violate international human rights standards"; its text was not read, and whether it regulates searches is unknown. The pre-2021 Criminal Procedure Code was not read and its status is uncertain.

## Access to data held by a service provider

Not established. The pre-2021 cybercrime and telecommunications laws were not read, and the EUAA notes "uncertainty regarding the status of prior legislation". No production order, preservation order or provider definition can be stated.

## Interception and real-time collection

Not established.

## Data retention duties

Not established.

## Intelligence and national security access

Not established in law. A search-result summary of an August 2026 UN mission report says the General Directorate of Intelligence claims to act under "a comprehensive and complete law derived from Sharia" that it has not shared with the mission (page not opened). No oversight body was identified.

## Secrecy, notice and transparency

Not established.

## Compelled decryption and assistance

Not established.

## Cross-border requests

Afghanistan is not listed as a party to the Budapest Convention (Wikipedia list). No CLOUD Act agreement is listed by the US Department of Justice. The de facto authorities are not generally recognised as the government, which affects any treaty-based cooperation; this was not researched further.

## What MineDefender must build

- A deployment decision first: with no identifiable legal framework, no validity check on a demand is possible, and a hosted instance in Afghanistan could not honestly promise customers any legal protection. The prudent default is not to deploy a hosted instance.
- If any service is offered to customers in Afghanistan, prefer Tier 1 only, with customer-held keys and no hosted copy.
- A per-request audit record and escalation of every demand to management and counsel, since no standard signatory can be specified.
- International sanctions and export-control screening before any deployment (outside the scope of this note).

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: confirmation of which legal instruments the de facto authorities apply to searches, seizure and access to data; the text of the January 2026 "Criminal Procedure Code for Courts"; the status of the pre-2021 criminal procedure, cybercrime and telecommunications laws; and any rule on who may order a provider to hand over data.

## Open points and uncertainty

- Everything about the law currently applied is unverified; only the 2004 Constitution text, the US State Department 2023 report and the EUAA guidance page were read.
- The US State Department report covers 2023; later reports were not read.
- The UN mission report of August 2026 was seen only as a search-result summary.
- Pre-2021 statutes on criminal procedure, cybercrime and telecommunications were not read or even located today.
