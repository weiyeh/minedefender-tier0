---
type: GovernmentAccessLaw
title: "Niger: government access to data"
description: "The 2010 Constitution that protected the home and communications was dissolved after the July 2023 coup; a 2020 law lets the President authorise interception for national security without a judge, and the statutes on searches and provider disclosure could not be read."
jurisdiction: "Niger"
code: ne
region: Africa
constitutional_home_protection: "unknown (Constitution of 2010, Art. 27, dissolved after the July 2023 coup; the transition charter was not read)"
constitutional_communications_secrecy: "unknown (Constitution of 2010, Art. 29, dissolved; transition charter not read)"
home_search_authority: "unknown: Code de procédure pénale not read"
home_search_warrantless_exceptions: "reported: strong suspicion that a house shelters criminals or stolen property; state-of-emergency regions (US State Department 2023)"
provider_content_authority: "unknown"
provider_metadata_authority: "unknown"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: the 2020 interception law is reported to oblige telecommunications operators to assist; cybercrime law not read"
interception_authority: "executive: the President authorises security interceptions, with no prior judicial authorisation (2020 interception law, per Privacy International)"
interception_capability_duty: "unknown: operators can be obliged to assist (Privacy International)"
data_retention_mandate: "unknown"
intelligence_access_without_court: "yes: security interceptions authorised by the President; a control commission is notified afterwards and its opinions do not bind (Privacy International)"
gag_order: "unknown"
notice_to_person: "not-required (no duty to inform the person before or after interception, per Privacy International)"
compelled_decryption: "unknown"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: warrantless searches and interception of calls and internet messages (US State Department 2023)"
confidence: low
read_depth: secondary-only
sources: ["https://www.constituteproject.org/constitution/Niger_2017?lang=en", "https://privacyinternational.org/news-analysis/3865/une-loi-nigerienne-donne-de-vastes-pouvoirs-pour-intercepter-les-communications", "http://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/niger/", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, ne, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Niger: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ne_niger.md).

## Plain summary

Niger has been under military rule since July 2023, and the Constitution that protected the home and the secrecy of communications was dissolved. A law adopted in 2020 allows interception of electronic communications for national security purposes on the authorisation of the President alone, without a judge, and telecommunications operators can be required to help. We could not read the Code of Criminal Procedure, the cybercrime law or the transition charter, so the rules on home searches and on handing over stored data are not established here. Reports say police may search without a warrant in some situations. For these reasons this note supports no assurances to customers.

## Constitutional protection of the home and of communications

- Constitution of 25 November 2010 (English translation on Constitute), Art. 27: "The domicile is inviolable. Search, arrest or questioning may only be ordered under the conditions and forms specified by the law." Art. 29: "The secrecy of correspondence and of communications is inviolable. It may only be derogated under the conditions and forms specified by the law, under penalty of sanctions."
- The US State Department's 2023 report refers to "the dissolved constitution". A transition charter is reported to have been adopted in 2025; it was not found or read, so the constitutional position today is unknown.

## Search and seizure in the home

- The Code de procédure pénale was not read.
- US State Department (2023, secondary): "Police could conduct searches without warrants when they had a strong suspicion a house sheltered criminals or stolen property. Under state of emergency provisions in Diffa, Tahoua, and Tillaberi Regions, authorities could and did search houses at any time and for any reason."

## Access to data held by a service provider

- Not established. Law No. 2019-33 of 3 July 2019 on cybercrime exists and was reportedly amended by ordinance in June 2024 (web search summary; texts not opened). Its procedural provisions were not read.

## Interception and real-time collection

- A law on interception of certain electronic communications was adopted on 29 May 2020. According to Privacy International's analysis (secondary, read today): "Le pouvoir d'approuver une demande d'interception repose seulement sur le président"; all requests go to the President for authorisation; there is no prior judicial authorisation; the grounds relate to national security, from foreign interference to terrorism; and "les opérateurs de télécommunications peuvent être obligés d'aider le gouvernement".
- Judicial interception under the Code de procédure pénale was not read. The US State Department (2023) says the law permits interception of calls and internet messages in terrorism and organised crime investigations and that the government used it.

## Data retention duties

- Not established. Field value: unknown.

## Intelligence and national security access

- Under the 2020 law as described by Privacy International, a Commission Nationale de Contrôle des Interceptions de Sécurité checks authorised requests only after notification by the government within 72 hours of the authorisation; three of its seven members must have judicial competence, all but two are appointed by the executive, and its opinions are not binding.

## Secrecy, notice and transparency

- Privacy International reports that the government has no duty to inform the person concerned before or after interception. Provider secrecy duties and transparency reporting were not established.

## Compelled decryption and assistance

- Not established.

## Cross-border requests

- Niger is not listed as party, signatory or invited state on the Council of Europe Budapest Convention list (archived snapshot of 14 August 2026).
- No CLOUD Act executive agreement with the United States: none is listed for this country on the US Department of Justice CLOUD Act resources page (opened 2026-11-19).

## What MineDefender must build

- A go/no-go review by local counsel before any deployment: the constitutional order, the Code de procédure pénale, the cybercrime law and its 2024 amendment, and the 2020 interception law must be read in the original.
- If deployed: legal-process intake that distinguishes a judicial requisition from an executive security interception authorised by the President (2020 law, per Privacy International), and records the document shown.
- A sealed audit record per request and a delayed-notice queue, pending advice on whether notice is permitted.
- Transparency counters kept internally.
- Minimise what the hosted copy holds; with no confirmed judicial gatekeeping, data minimisation is the main protection.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the constitutional text now in force, the Code of Criminal Procedure (who authorises a home search and the exceptions), the cybercrime law's rules on production, preservation and retention of data, and the original text of the 2020 interception law. The only supported statements are secondary: interception for national security can be authorised by the President without a judge, and searches without a warrant are reported.

## Open points and uncertainty

- Unverified: everything statutory. No primary Nigerien legal text in force was read today; the only primary text read is the dissolved 2010 Constitution.
- Unverified: number and current status of the 2020 interception law under the transition authorities.
- The africa-laws.org copy of Law 2019-33 could not be downloaded (connection refused by the sandbox for a redirect host on first attempt, empty response on the second).
- This note is research, not legal advice.
