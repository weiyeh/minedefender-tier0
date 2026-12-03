---
type: GovernmentAccessLaw
title: "Djibouti: government access to data"
description: "The Constitution makes the domicile and communications inviolable; under the Code Numérique an investigating judge orders computer searches, preservation and interception, and hosting providers must keep identification data for one year and answer judicial requisitions."
jurisdiction: "Djibouti"
code: dj
region: Africa
constitutional_home_protection: "yes (Constitution 1992 rev. 2010, Art. 12)"
constitutional_communications_secrecy: "yes (Constitution 1992 rev. 2010, Art. 13)"
home_search_authority: "judge: Code Numérique (Loi n° 019/AN/23/9ème L), Art. 669 (juge d'instruction); judicial police officers may carry out the same operations for an inquiry or under judicial delegation (Art. 675); Code de procédure pénale not read"
home_search_warrantless_exceptions: "express consent of the person (Art. 671); without consent on written authorisation of the investigating judge where the inquiry concerns a crime (Art. 671); flagrancy rules of the Code de procédure pénale not read"
provider_content_authority: "judge: Code Numérique Arts. 669, 672 (investigating judge); judicial police officer under Art. 675"
provider_metadata_authority: "mixed: 'autorités judiciaires habilitées' by requisition to operators (Art. 174); investigating judge for preservation (Art. 673)"
provider_subscriber_data_authority: "judge: Art. 651 (the judicial authority may require identification data from access and hosting providers)"
hosted_service_in_scope: "yes: Arts. 649-654 apply expressly to 'fournisseurs d'accès et d'hébergement'"
interception_authority: "judge: Code Numérique Art. 674 (investigating judge, after opinion or on requisition of the public prosecutor); judicial police officer under Art. 675"
interception_capability_duty: "no: providers assist 'dans le cadre de ses capacités techniques' (Art. 674); operator licence conditions not read"
data_retention_mandate: "yes: one year, access and hosting providers, identification data of content contributors (Code Numérique Art. 651)"
intelligence_access_without_court: "unknown: no administrative interception regime found in the parts read"
gag_order: "yes: the holder of preserved data must keep the secret (Art. 673); the provider must keep interception secret (Art. 674)"
notice_to_person: "not-required (none found in Arts. 669-675)"
compelled_decryption: "both (Art. 670: judicial police officers may require any person who knows the protection measures to hand over the information giving access; fine of 200,000 DJF)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: US State Department 2023 report says the government did not always respect the warrant requirement and critics claimed their communications were monitored"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Djibouti_2010?lang=en", "https://www.journalofficiel.dj/wp-content/uploads/2025/09/code-numerique.pdf", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/djibouti/", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: []
tags: [government-access, dj, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Djibouti: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/dj_djibouti.md).

## Plain summary

Djibouti's Constitution declares the home inviolable and the secrecy of communications inviolable, with restrictions only as the law provides. The Code Numérique gives the central role to the investigating judge, who can search a computer system, order anyone to preserve data for up to two years, and order real-time collection of communications; judicial police officers can carry out the same operations for an inquiry or when the judge delegates. Hosting providers are named in the Code: they must keep data identifying the people who contributed content for one year and must hand identification data to the judicial authority on request. A search in the home under the Code needs the person's express consent, unless the judge authorises it in writing in a serious criminal case. The general criminal procedure code was not read, and reports say warrant rules are not always respected.

## Constitutional protection of the home and of communications

Constitution of 1992 as revised (read in the Constitute Project English text): Art. 12, "The domicile is inviolable. It may only be subjected to intrusions or searches in the forms and conditions specified by the law", and measures infringing it "may only be taken to respond to a collective danger or to protect persons in peril of death"; Art. 13, "The secrecy of correspondence and of all other means of communication is inviolable. Restriction of this inviolability may only be ordered in application of the law." Article numbers are taken from the position of the text in the Constitute rendering and should be confirmed against the French original.

## Search and seizure in the home

Code Numérique, annexed to Loi n° 019/AN/23/9ème L (primary, Journal Officiel PDF already held in the project under docs/privacy_law/dj), Livre Sixième, Titre 2:

- Art. 669: where stored data are useful to establish the truth, "le juge d'instruction peut opérer une perquisition ou accéder à un système informatique", including another system reachable from the first; data stored abroad are obtained by international letter rogatory.
- Art. 671: these searches "ne peuvent avoir lieu qu'avec le consentement exprès de la personne chez qui l'opération a lieu"; if the inquiry concerns a crime, the investigating judge may decide on written authorisation that search and seizure proceed without consent.
- Art. 672: data may be copied instead of seizing the medium.
- Art. 675: a judicial police officer may, for an inquiry or in executing a judicial delegation, carry out the operations of Arts. 669 to 674.

The general rules on house searches, hours and flagrant offences are in the Code de procédure pénale, not read today.

## Access to data held by a service provider

- Art. 174 (primary): electronic communications operators must comply with requisitions from "les autorités judiciaires habilitées" under the Code de procédure pénale and the cybercrime procedure chapters.
- Art. 651 (primary): "L'autorité judiciaire peut requérir communication" of identification data of service recipients from access and hosting providers.
- Art. 673 (primary): the investigating judge may order "toute personne" to preserve and protect the integrity of data in its possession or control for up to two years; the holder "est tenu d'en garder le secret", on pain of the penalties for breach of the secrecy of the investigation.
- Art. 649: no general monitoring obligation; Art. 653: providers must promptly inform the authorities of illegal content or activity reported to them.

A Tier 0 instance storing customer data is a hosting provider in the ordinary sense of these articles.

## Interception and real-time collection

Art. 674 (primary): the investigating judge may order, of his own motion after the public prosecutor's opinion or on the prosecutor's requisition, real-time collection or recording of "les données relatives au contenu de communications spécifiques", or oblige a service provider "dans le cadre de ses capacités techniques" to collect, record or assist. The provider must keep this secret. No administrative (non-judicial) interception regime was found in the parts read.

## Data retention duties

Art. 651 (primary): "Les fournisseurs d'accès et d'hébergement détiennent et conservent pendant un (1) an les données de nature à permettre l'identification de quiconque a contribué à la création du contenu" of the services they provide. Sanctions follow in Art. 654 (up to one year's imprisonment, text partly read). This is identification data, not a general traffic log, but it is a standing duty on a hosting provider.

## Intelligence and national security access

Not established. Livre Sixième, Titre 3 (non-military defence) was seen by heading only. Security service legislation was not researched.

## Secrecy, notice and transparency

Secrecy duties attach to preservation (Art. 673) and interception (Art. 674). No duty to notify the person concerned was found. Art. 653 requires providers to make public the means they devote to combating illegal activity, which is not a transparency report on government requests.

## Compelled decryption and assistance

Art. 670 (primary): judicial police officers may require any person likely to know the measures protecting the data, or able to hand over the information giving access, to do so; failure to answer promptly is punished by a fine of 200,000 DJF. Cryptology: use is free (Art. 346); supplying or importing cryptology means that do more than authentication or integrity control requires prior declaration to the national cybersecurity authority, with technical characteristics and source code kept at its disposal (Art. 347).

## Cross-border requests

Djibouti does not appear among the Parties, signatories or invited states on the Council of Europe Budapest Convention page (snapshot of 14 August 2026). Art. 669 routes access to data stored abroad through international letters rogatory. No CLOUD Act agreement was found.

## What MineDefender must build

- **Retention duty (flag):** as a hosting provider we would have to keep, for one year, data identifying the customer who created the hosted content (Art. 651). That is account identification data rather than the customer's connection records, but it must be reconciled with "we keep nothing unless you ask": account identity for a Djibouti instance would need to be kept for a year even after a deletion request. Take local advice before deploying.
- Intake that accepts an order of the investigating judge (Arts. 669, 672-674), a requisition of the judicial authority for identification data (Art. 651), and acts of a judicial police officer acting for an inquiry or under delegation (Art. 675); record which.
- Preservation hold up to two years (Art. 673), secret, never a deletion.
- Delayed-notice queue for preserved and intercepted matters (Arts. 673-674).
- A channel for reporting notified illegal content (Arts. 652-653).
- If the product ships encryption beyond authentication or integrity, check the Art. 347 declaration duty.
- Per-request audit record; transparency counters.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Djibouti.** We hold only connection metadata, never content. An investigating judge, or judicial police acting for an inquiry, can generally require us to preserve data, to give access to it, or to identify you as the account holder. The law requires hosting providers to keep identification data for one year, and it obliges us to keep preservation and interception measures secret, so we may not be able to tell you.

**Your data in your home in Djibouti.** If you use LocalDefender we hold nothing. The Constitution says your home is inviolable. A search of a computer in your home generally requires your express consent or, in serious criminal cases, the written authorisation of an investigating judge. Officers may require a person who knows how the data is protected to give them access.

## Open points and uncertainty

- Code de procédure pénale (house searches, flagrancy, hours): not read.
- Whether the Code Numérique is fully in force and which implementing decrees exist: see the privacy law note; not re-verified today.
- Intelligence and security service powers: not researched.
- Constitution read in English translation only; article numbering to be confirmed.
- No web search was run for Djibouti.
- This note is research, not legal advice.
