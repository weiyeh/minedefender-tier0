---
type: GovernmentAccessLaw
title: "Tajikistan: government access to data"
description: "The Constitution protects the home and communications 'except in cases provided by law'; the Criminal Procedure Code requires a court's sanction for search, seizure and interception with a 24-hour urgent exception, while the operative-search and telecom rules that govern provider access were not read."
jurisdiction: "Tajikistan"
code: tj
region: Asia-Pacific
constitutional_home_protection: "yes (Art. 22: entry not permitted except for cases provided by law)"
constitutional_communications_secrecy: "yes (Art. 23: secrecy ensured except in cases provided by law)"
home_search_authority: "judge: reasoned decision of the investigator with the sanction of a court or judge (Criminal Procedure Code Art. 192(1))"
home_search_warrantless_exceptions: "exceptional cases of real fear of loss, damage or flight: search on a prosecutor's sanction with written notice to the court within 24 hours (CPC Art. 192(3))"
provider_content_authority: "judge: seizure of documents containing secrets protected by law needs the sanction of a court or judge (CPC Art. 192(2)); operative-search route not read"
provider_metadata_authority: "unknown: no specific rule read; restriction of communications secrecy in criminal proceedings only by court ruling (CPC Art. 14)"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: telecommunications law not read; CPC seizure applies to any holder"
interception_authority: "judge: only with the permission of a court or judge, for grave and especially grave crimes (CPC Art. 196(1)); operative-search interception not read"
interception_capability_duty: "unknown: SORM-type duties reported for the region (Access Now); the Tajik text was not read"
data_retention_mandate: "unknown"
intelligence_access_without_court: "unknown: Law on Operative-Search Activity not read"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: 'numerous reports that the government failed to respect these prohibitions'; police frequently ignored the search rules (US State Department, 2023 Country Report on Human Rights Practices, s. 1.h)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Tajikistan_2016?lang=en", "https://www.wipo.int/wipolex/en/legislation/details/23698", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/tajikistan/", "https://www.accessnow.org/publication/commonwealth-of-surveillance-states-on-the-export-and-resale-of-russian-surveillance-technology-to-post-soviet-central-asia/", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, tj, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Tajikistan: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/tj_tajikistan.md).

This note is a working summary for engineering and drafting, not legal advice.

## Plain summary

Tajikistan's Constitution declares the home inviolable and the secrecy of communications protected, in both cases "except in cases provided by law". In criminal proceedings the Criminal Procedure Code requires the sanction of a court for a search or seizure and the permission of a court to listen to and record conversations. In exceptional urgent cases a search may be carried out on a prosecutor's sanction, with written notice to the court within twenty-four hours. The laws on operative-search activity and on telecommunications, which decide how security bodies reach data held by providers outside a criminal case, were not read. The US State Department reports that police frequently ignore the search rules, so the written safeguards overstate the protection in practice.

## Constitutional protection of the home and of communications

Constitution (Constitute Project text, as amended to 2016). Art. 22: "The home is inviolable. It is not permitted to enter a home and to deprive a person of his home except for cases provided by law." Art. 23: "The secrecy of correspondence, telephone conversations, and telegraph and other personal communications is ensured except in cases provided by law. The collection, storage, use, and dissemination of information about private life of a person without his consent are forbidden." Neither article names a judge; the requirement comes from the Code.

## Search and seizure in the home

Criminal Procedure Code of 2009 (CPC; Russian text published by WIPO Lex, showing amendments at least to January 2021):

- "The dwelling of a person is inviolable. Entry into a dwelling without the consent of the persons living in it is prohibited. Inspection, search of a dwelling and seizure are carried out in the manner established by this Code" (Art. 13, translated).
- "Search and seizure are carried out by the inquiry officer, investigator or prosecutor on a reasoned decision and with the sanction of a court, judge" (Art. 192(1)).
- "In exceptional cases, when there is a real fear that the object sought may, because of delay in finding it, be lost, damaged or used for criminal purposes, or the wanted person may hide, a search may be carried out without the sanction of a court, judge, with written notice of the search sent to the court within 24 hours"; the same paragraph opens by saying such a search is carried out only with the prosecutor's sanction (Art. 192(3)).
- No rule specific to computers or stored data was found in the articles read.

## Access to data held by a service provider

- Seizure applies where it is known where and with whom particular items or documents are (Art. 191), and follows Art. 192; "seizure of documents containing state or other secrets protected by law must be sanctioned by a court, judge" (Art. 192(2)).
- Restriction of the secrecy of correspondence, telephone conversations and other communications, and of personal data, "in the course of criminal proceedings is permitted only by a court ruling" in the cases set by law (Art. 14).
- No production order, preservation order or rule distinguishing content, traffic and subscriber data was found.
- The Law on Operative-Search Activity and the Law on Electric Communication were not read, so the route used by security bodies outside a criminal case, and whether a hosted service counts as a regulated operator, are not established.

## Interception and real-time collection

"In criminal cases concerning grave and especially grave crimes... listening to and recording of conversations is permitted not otherwise than with the permission of a court, judge", for telephone conversations "or conversations using other means of communication" of suspects, accused persons and others who may have information about the crime (CPC Art. 196(1)). Interception at the request of a threatened victim or witness also needs the court's permission (Art. 196(2)). Arrest of postal and telegraph items is governed by Art. 195 (not read in detail). Any duty on operators to install interception equipment was not read; Access Now's regional study describes Russian-model SORM systems across Central Asia, including Tajikistan (secondary).

## Data retention duties

Not established. No retention provision was read.

## Intelligence and national security access

Not established. The Law on Operative-Search Activity and the law on national security bodies were not read. No oversight body was identified.

## Secrecy, notice and transparency

Not established.

## Compelled decryption and assistance

Not established.

## Cross-border requests

Tajikistan is not listed as a party to the Budapest Convention (Wikipedia list). No CLOUD Act agreement is listed by the US Department of Justice.

## What MineDefender must build

- An intake check for the court's sanction on any search or seizure (CPC Art. 192(1), (2)) and the court's permission for interception (Art. 196), with a separate path for the urgent route that records the prosecutor's sanction and whether the 24-hour notice to the court was given (Art. 192(3)).
- A legal opinion before deployment on the operative-search law and telecommunications law: whether the service is a regulated operator, and whether SORM or retention duties apply, which would conflict with "we keep nothing unless you ask".
- A per-request audit record.
- A delayed-notice queue as the default, since the secrecy rules are unknown.
- Transparency counters kept internally.
- No customer keys held by us and a minimal hosted copy.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Tajikistan.** If you choose the hosted copy, your connection records are held by us in Tajikistan. In a criminal case, investigators generally need a court's approval to seize protected records from us or to intercept communications. We have not been able to confirm the rules that let security bodies obtain data from providers outside a criminal case, or whether we may tell you about a demand. Independent reports say the authorities do not always follow the legal safeguards. We check each demand and hand over only what it covers.

**Your data in your home in Tajikistan.** If you keep your records on a LocalDefender box at home, we hold nothing and cannot hand anything over. A search of your home generally requires a court's approval. In exceptional urgent cases the law allows a search with a prosecutor's approval, and the court must be told within 24 hours.

## Open points and uncertainty

- Law on Operative-Search Activity, Law on Electric Communication, any SORM decree and the law on national security bodies: not read.
- The CPC text is the WIPO Lex Russian copy; amendments after 2021 are unverified.
- CPC Art. 35(2) (procedure for judicial sanction) and Art. 195 were not read.
- Retention, gag, notice, decryption and transparency rules are unknown.
- The State Department report covers 2023.
