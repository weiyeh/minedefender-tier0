---
type: GovernmentAccessLaw
title: "Central African Republic: government access to data"
description: "The 2016 constitutional text read protects the home and communications and the 2010 criminal procedure code requires consent or a judicial warrant outside flagrante cases; the rules for compelling a service provider, and the current 2023 Constitution, could not be read."
jurisdiction: "Central African Republic"
code: cf
region: Africa
constitutional_home_protection: "unknown (Constitution of 2016, art. 19 read; the Constitution of 30 August 2023 was not read)"
constitutional_communications_secrecy: "unknown (Constitution of 2016, art. 16 read; the Constitution of 30 August 2023 was not read)"
home_search_authority: "mixed: Code of Criminal Procedure (Law 10.002 of 2010), arts. 37, 45, 64 (judicial police officer in flagrante cases; consent in preliminary inquiry; investigating judge, who may issue a search warrant)"
home_search_warrantless_exceptions: "flagrant crime or offence (CPP art. 37); express consent recorded in the report (CPP art. 45)"
provider_content_authority: "unknown: the 2024 cybersecurity and cybercrime law was not read"
provider_metadata_authority: "unknown: the 2024 cybersecurity and cybercrime law was not read"
provider_subscriber_data_authority: "unknown: the 2024 cybersecurity and cybercrime law was not read"
hosted_service_in_scope: "unclear: no provider definition was read"
interception_authority: "unknown: no interception provision found in the 2010 Code; 2024 law not read"
interception_capability_duty: "unknown: not read"
data_retention_mandate: "unknown (2024 law not read)"
intelligence_access_without_court: "unknown: not read"
gag_order: "unknown: not read"
notice_to_person: "unknown (searches take place in the presence of the occupant or witnesses, CPP art. 64)"
compelled_decryption: "unknown (not read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: the government did not always follow the warrant requirement, and Wagner Group elements entered homes with the army (US State Department 2023 human rights report)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Central_African_Republic_2016?lang=en", "https://www.policinglaw.info/assets/downloads/Code_de_procedure_p%C3%A9nale_centrafricaine_(2010).pdf", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/central-african-republic/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, cf, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Central African Republic: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/cf_central-african-republic.md).

## Plain summary

Only part of the law could be established. The 2010 criminal procedure code lets police search a home at any time when an offence has just been committed; otherwise a search needs the person's express consent or an investigating judge, who can issue a search warrant. The constitutional text we could read (2016) protects the home and the secrecy of communications, but it was replaced by a new Constitution in 2023 that we could not open. A cybersecurity and cybercrime law was reported adopted in January 2024; its text, which would govern demands on a hosting service, was not found. Reports say the warrant rules are not always followed and that armed actors have entered homes.

## Constitutional protection of the home and of communications

Constitution of 30 March 2016 (Constitute Project text; superseded): art. 19, "The domicile is inviolable. It may only be infringed by a decision of justice and, if there is a danger in the dwelling, by the other authorities designated by the law"; art. 16, "The secrecy of correspondence as well as that of postal, electronic, telegraphic and telephonic communications are inviolable. Restrictions on the above provisions may only be ordered in application of a law." The Constitution of 30 August 2023 was not available on the Constitute Project and was not read; its article numbers and wording are unverified.

## Search and seizure in the home

Code of Criminal Procedure, Law 10.002 of 6 January 2010 (French text read): in the section on flagrante inquiries, "L'officier de police judiciaire peut procéder à tout moment à toutes perquisitions, visites domiciliaires ou fouilles au corps" (art. 37). In a preliminary inquiry, searches and seizures "ne peuvent avoir lieu qu'avec l'assentiment exprès et constaté au procès-verbal de la personne qui en est l'objet", and only from 5 a.m. to 6 p.m. except in flagrante cases (art. 45). The investigating judge may search anywhere, in the presence of the occupant, a representative, two relatives or two witnesses (art. 64). A "mandat de perquisition" is the order given to the judicial police to search the home of a person involved in proceedings. The US State Department's 2023 report describes the same structure. No rule on computers or stored data was found in the Code.

## Access to data held by a service provider

Not established. Press reports summarised in search results (secondary) say the National Assembly adopted a law on cybersecurity and the fight against cybercrime on 25 January 2024, creating a national cybersecurity agency, and that it was promulgated; neither its number nor its text was found. Under the Code alone, an investigating judge's search and seizure power (art. 64) is the only instrument read that could reach a server.

## Interception and real-time collection

No interception provision was found in the 2010 Code by keyword search. Unknown under the 2024 law.

## Data retention duties

Unknown. The CEMAC regional texts and the national electronic communications law were not read.

## Intelligence and national security access

Unknown.

## Secrecy, notice and transparency

Unknown for provider measures.

## Compelled decryption and assistance

Unknown.

## Cross-border requests

The Central African Republic is not in the list of Budapest Convention parties (secondary: Wikipedia list as of May 2026). No US CLOUD Act agreement was found.

## What MineDefender must build

- An intake check that a demand is an investigating judge's order or search warrant, or is made in a flagrante inquiry by a judicial police officer (CPP arts. 37, 45, 64).
- A per-request audit record and transparency counters.
- A legal review of the 2024 cybersecurity and cybercrime law before any deployment, covering provider definitions, retention, interception assistance, secrecy and decryption: none of these could be established.
- Given the reported gap between law and practice and the unknown statute, treat deployment of a hosted instance here as not yet supportable by a truthful privacy statement.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing are the text of the Constitution of 30 August 2023, the 2024 law on cybersecurity and cybercrime, and the electronic communications law, which together decide what the authorities may demand from a hosted copy and under whose signature.

## Open points and uncertainty

- Constitution of 2023: not read (unverified); constitutional fields are therefore marked unknown.
- 2024 cybersecurity and cybercrime law: number, text and entry into force unverified.
- Currency of the 2010 Code of Criminal Procedure not confirmed.
- The local data protection text saved under docs/privacy_law/cf (Law 24.001) was not re-examined for a law-enforcement exemption here.
- Budapest status rests on a secondary source.
