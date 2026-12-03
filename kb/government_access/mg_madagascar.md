---
type: GovernmentAccessLaw
title: "Madagascar: government access to data"
description: "Article 13 of the Constitution requires a written order of the competent judicial authority for any search except in flagrante delicto; the 2014 cybercrime law makes operators keep certain traffic data for up to one year for the judiciary and punishes refusal to hand over decryption keys."
jurisdiction: "Madagascar"
code: mg
region: Africa
constitutional_home_protection: "yes (Constitution 2010, Art. 13)"
constitutional_communications_secrecy: "yes (Constitution 2010, Art. 13)"
home_search_authority: "judge: Constitution Art. 13 ('written order of the competent judicial authority'); Code de procédure pénale not read"
home_search_warrantless_exceptions: "flagrante delicto (Constitution Art. 13)"
provider_content_authority: "unknown: procedural articles are in the Code de procédure pénale as amended by Loi n° 2016-017, not read"
provider_metadata_authority: "judge: retained traffic data are kept for 'mise à disposition du pouvoir judiciaire' (Loi n° 2014-006, Art. 27); the requisition procedure itself was not read"
provider_subscriber_data_authority: "unknown: Code de procédure pénale not read"
hosted_service_in_scope: "unclear: Loi n° 2014-006 Arts. 26-33 address operators and service providers 'chargés de l'exploitation des réseaux et des services de télécommunications ou de communications électroniques'"
interception_authority: "unknown: Code de procédure pénale and telecommunications law not read"
interception_capability_duty: "unknown: not read"
data_retention_mandate: "yes: up to one year, operators and providers of telecommunications or electronic communications services, categories of technical data fixed by decree (Loi n° 2014-006, Arts. 26-27, 33)"
intelligence_access_without_court: "unknown: no intelligence legislation read"
gag_order: "unknown: not read"
notice_to_person: "unknown (not read)"
compelled_decryption: "both (Loi n° 2014-006, Art. 40: anyone knowing the secret decryption convention who refuses to hand it to the judiciary on requisition; 1 to 5 years' imprisonment)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: US State Department 2023 report says there were reports the government failed to respect the prohibition on arbitrary interference with privacy and the home"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Madagascar_2010?lang=en", "https://www.afapdp.org/wp-content/uploads/2015/01/Loi-n%c2%b02014-006_fr.pdf", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/madagascar/", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: []
tags: [government-access, mg, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Madagascar: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/mg_madagascar.md).

## Plain summary

Madagascar's Constitution gives strong written protection: the home and the secrecy of correspondence are inviolable, and no search may take place without a written order of the competent judicial authority, except when someone is caught in the act. The 2014 cybercrime law tells telecommunications and electronic communications providers to erase or anonymise traffic data, but allows that erasure to be deferred for up to one year so the data can be made available to the judiciary, and it punishes providers who fail to keep the data when required. It also makes it a crime to refuse to hand a decryption key to the judiciary. The detailed procedure for requisitions, computer searches and interception sits in the criminal procedure code, which we could not read today. A new cybercrime bill was reported in 2026, so the position may be changing.

## Constitutional protection of the home and of communications

Constitution of 2010, Art. 13 (read in the Constitute Project English text): "Any individual is assured of the inviolability of their person, their domicile and of the secrecy of their correspondence." "No search may take place except by virtue of the law and on written order of the competent judicial authority, except in the case of flagrante delicto."

## Search and seizure in the home

The constitutional rule above is the only primary text read. The Code de procédure pénale, and Loi n° 2016-017 which (according to a web search summary) inserted procedural articles adapted to information-technology offences, could not be retrieved. Which magistrate is the "competent judicial authority" (investigating judge or prosecutor), the hours of search and the detailed flagrancy rules are unverified.

## Access to data held by a service provider

Loi n° 2014-006 sur la lutte contre la cybercriminalité (primary, French text from the AFAPDP copy; the 2016 amendment was not read):

- Art. 26: operators and service providers running telecommunications or electronic communications networks and services "sont tenus d'effacer ou de rendre anonyme toutes les données relatives au trafic", subject to the following articles. Traffic data are defined as data indicating origin, destination, route, time, date, size, duration or type of service.
- Art. 27: for the investigation and prosecution of criminal offences, and "dans le seul but de permettre ... la mise à disposition du pouvoir judiciaire d'informations", erasure may be deferred for a maximum of one year for categories of technical data fixed by decree.
- Art. 31: retained data cover user identification, technical characteristics of communications and terminal location, and "ne peuvent en aucun cas porter sur le contenu".
- Art. 33: failing to keep technical data where the law requires is punished by a fine of 1,000,000 to 150,000,000 Ariary.

The instrument by which a magistrate or police officer requisitions that data, and whether a hosting service that is not a communications provider is covered, were not established. Tier 0 holds exactly the kind of data defined in Art. 26.

## Interception and real-time collection

Not established. Art. 13 of the 2014 law (seen in part) criminalises fraudulent interception of computer data. The lawful interception procedure, presumably in the Code de procédure pénale or the telecommunications law, was not read.

## Data retention duties

Arts. 26-27 and 33 (primary), as above: default erasure or anonymisation, with mandatory retention of decree-defined categories for up to one year for the benefit of the judiciary. The decree was not found, so the categories and the exact period in force are unverified. The duty is addressed to operators and providers of telecommunications or electronic communications services.

## Intelligence and national security access

Not established. No intelligence or security service legislation was read.

## Secrecy, notice and transparency

Not established. No rule on provider secrecy, notice to the person or transparency reports was read.

## Compelled decryption and assistance

Art. 40 (primary): anyone who knows "la convention secrète de déchiffrement d'un moyen de cryptologie" likely to have been used to prepare or commit a crime, and refuses to hand it to the judiciary or to apply it on requisitions issued under the Code de procédure pénale, is liable to one to five years' imprisonment and a fine of 2,000,000 to 100,000,000 Ariary, with a heavier penalty where compliance would have prevented a crime (text partly read).

## Cross-border requests

Madagascar does not appear among the Parties, signatories or invited states on the Council of Europe Budapest Convention page (snapshot of 14 August 2026). No CLOUD Act agreement was found.

## What MineDefender must build

- **Retention question (flag):** establish with local counsel whether a hosted metadata service is a "prestataire de services ... de communications électroniques" under Art. 26. If it is, the decree under Art. 27 could require us to keep traffic data for up to a year, which conflicts with "we keep nothing unless you ask"; do not deploy until this is answered.
- Intake that requires a written order or requisition of a judicial authority (Constitution Art. 13; Art. 27 speaks only of the judiciary) and records the magistrate and the procedural article relied on.
- Preservation hold without deletion; per-request audit record; transparency counters.
- No possession of customer decryption keys on our side (Art. 40 reaches anyone who knows the key).
- Customer notification rule to be set after the procedure code is read; use a review queue until then.
- Track the 2026 cybercrime bill before any deployment.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the criminal procedure articles on requisitions to providers, computer searches and interception; the decree fixing which traffic data must be retained and for how long; and whether a hosting service is covered. Confirmed points are limited to Art. 13 of the Constitution (searches generally need a written judicial order, except in flagrante delicto) and Arts. 26-27, 31, 33 and 40 of Loi n° 2014-006.

## Open points and uncertainty

- Code de procédure pénale and Loi n° 2016-017: not retrieved.
- Loi n° 2016-031 amending the 2014 law: not read (a search summary says it concerns Art. 20, on defamation).
- A search summary reports a bill, projet de loi n° 042/2026 on cybercrime, tabled in 2026; its status and content are unverified.
- Decree under Art. 27: not found.
- The 2014 law was read in a 2015 copy; later consolidation unchecked.
- This note is research, not legal advice.
