---
type: GovernmentAccessLaw
title: "Belgium: government access to data"
description: "The Constitution makes the home inviolable except in cases and forms set by law; the criminal procedure code, read today only as quoted by the Constitutional Court, lets the prosecutor identify users and freeze data and reserves traffic data to the investigating judge, with a provider definition wide enough to reach online services."
jurisdiction: "Belgium"
code: be
region: Europe
constitutional_home_protection: "yes (Constitution Art. 15)"
constitutional_communications_secrecy: "limited (Constitution Art. 29 covers letters; Art. 22 private life)"
home_search_authority: "unknown: Code of Criminal Procedure provisions on house searches could not be opened today"
home_search_warrantless_exceptions: "unknown"
provider_content_authority: "unknown: provisions on search and seizure of computer data (Code of Criminal Procedure Art. 39bis) could not be opened today"
provider_metadata_authority: "judge: Code of Criminal Procedure Art. 88bis (investigating judge in every case since the Act of 20 July 2022), per Constitutional Court judgment 97/2024"
provider_subscriber_data_authority: "prosecutor: Code of Criminal Procedure Art. 46bis (public prosecutor), per Constitutional Court judgment 97/2024"
hosted_service_in_scope: "likely: the addressee definition quoted in Art. 39quinquies covers anyone offering in Belgium a service that lets users 'obtain, receive or disseminate information via an electronic communications network'"
interception_authority: "unknown: Code of Criminal Procedure Art. 90ter not opened today"
interception_capability_duty: "unknown"
data_retention_mandate: "yes: Act of 20 July 2022, operators; subscription and identification data generally, traffic and location data on a targeted geographic basis; periods not read; parts referred to the CJEU (Constitutional Court judgment 97/2024)"
intelligence_access_without_court: "unknown: intelligence services Act not read"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown (Code of Criminal Procedure Art. 88quater not opened today)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Belgium_2025?lang=en", "https://const-court.be/public/f/2024/2024-097f.pdf", "https://const-court.be/public/f/2024/2024-097f-info.pdf", "https://fr.const-court.be/public/f/2025/2025-088f.pdf"]
saved_text: []
tags: [government-access, be, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Belgium: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/be_belgium.md).

This is research, not legal advice. The EU layer (Charter Arts. 7 and 8, the Court of Justice's data retention case law, the e-Evidence Regulation (EU) 2023/1543) is described in [the European Union note](eu_european-union.md) and applies in Belgium.

Source caveat: the official consolidated legislation site (Justel) answered with a CAPTCHA today, which was not attempted. The Code of Criminal Procedure could therefore not be read directly. What follows on the Code comes from the text of Belgian Constitutional Court judgment no. 97/2024 of 26 September 2024 and its press release, which quote or describe the provisions as amended by the Act of 20 July 2022. This note is low confidence.

## Plain summary

The Belgian Constitution says the home is inviolable and that a house search may take place only in the cases and in the form the law prescribes. Which official must authorise a search could not be confirmed today. For data held by companies, the public prosecutor can require identification of a subscriber or user and can order data to be frozen for a limited time, while access to traffic and location data requires an investigating judge. The law defines the companies concerned very broadly, so a hosted service offered in Belgium is likely covered. Belgium also has a data retention law for telecom operators, part of which is still under review by the EU court. The biggest caveat is that most of the Belgian rules could not be read at source today.

## Constitutional protection of the home and of communications

Constitution (English text on Constitute, 2025 version, read today):

- Art. 15: "One's home is inviolable; no house search may take place except in the cases provided for by the law and in the form prescribed by the law."
- Art. 22: "Everyone has the right to the respect of his private and family life, except in the cases and conditions determined by the law."
- Art. 29: "The confidentiality of letters is inviolable."

The Constitution does not itself name a judge; it leaves the cases and forms to statute.

## Search and seizure in the home

Not established today. The Code of Criminal Procedure (Code d'instruction criminelle) and the Act of 7 June 1969 on the hours of searches could not be opened. The frontmatter is `unknown`. No draft wording about who authorises a home search is offered beyond the constitutional text.

## Access to data held by a service provider

From Constitutional Court judgment 97/2024 (read today in French):

- Art. 46bis: the public prosecutor may require cooperation to identify the subscriber or habitual user of a service. The Court notes that Art. 46bis "ne porte pas sur l'accès aux données de trafic et de localisation", so the EU requirement of prior independent review does not apply to it, and that it "contient des garanties appropriées" (summary of the Council of Ministers' position and the Court's reasoning, around B.98).
- Art. 88bis: access to traffic and location data. The Act of 20 July 2022 amended it "afin que soit prévue une intervention systématique du juge d'instruction" (same passage). Judgment 88/2025 of 12 June 2025 refers to Art. 88bis s. 2 limiting requests to periods of nine or six months before the order.
- Art. 39quinquies, quoted in full in the judgment: the public prosecutor may, where there are serious indications of an offence punishable by one year's imprisonment or more, order "par une décision écrite et motivée" the preservation of data; the order runs for at most two months, renewable, and the data are kept for at most six months, extendable; in urgency it may be given orally and confirmed.
- Addressees, as quoted in Art. 39quinquies s. 1: "l'opérateur d'un réseau de communications électroniques" and "toute personne qui met à disposition ou offre, sur le territoire belge, d'une quelconque manière, un service qui consiste à transmettre des signaux via des réseaux de communications électroniques ou à autoriser des utilisateurs à obtenir, recevoir ou diffuser des informations via un réseau de communications électroniques". The second limb is wide. A hosted records service that customers reach over the internet lets users obtain information via a network, so Tier 0 is likely within it. Whether Arts. 46bis and 88bis use the same definition was not confirmed from their own text.
- Seizure of stored computer data (Art. 39bis) was not read.

## Interception and real-time collection

Not established today. The judgment refers to Art. 90ter ss. 2 to 4 as the list of serious offences for interception; the authorising authority was not read.

## Data retention duties

Act of 20 July 2022 "relative à la collecte et à la conservation des données d'identification et des métadonnées dans le secteur des communications électroniques et à la fourniture de ces données aux autorités", as described in the Court's press release for judgment 97/2024:

- It replaced the Act of 29 May 2016, which the Court annulled in judgment 57/2021.
- Operators must keep subscription and identification data, including certain IP addresses; the Court upheld this.
- Operators must keep certain traffic and location data on a targeted, geographic basis for national security and serious crime; and may keep traffic data against fraud and for network security. On these the Court put questions to the Court of Justice and will rule on the remaining complaints after the answer.
- The Act limits the free use of cryptography where it would prevent an operator from executing a targeted request to identify an end user or to trace communications; the Court upheld this, noting it does not concern the content of communications.
- Retention periods and the exact class of operators were not read. Whether a hosting service is an "operator" for retention purposes is unverified; the term normally denotes notified telecom providers.

## Intelligence and national security access

Not established today. The Act on the intelligence and security services and its oversight bodies were not read.

## Secrecy, notice and transparency

Not established today. The judgment mentions that the head of the bar is informed when measures concern a lawyer. No provision on secrecy duties of providers or on notice to the person was read.

## Compelled decryption and assistance

Not established today. Art. 88quater of the Code, which is understood to deal with cooperation in accessing computer systems, could not be opened. The cryptography rule in the 2022 Act is described above and is addressed to operators.

## Cross-border requests

Belgium is bound by the e-Evidence Regulation and the European Investigation Order; see [the European Union note](eu_european-union.md). National implementing legislation was not checked. The Belgian definition of addressees reaches any person offering a service "sur le territoire belge", wherever established. Belgium is a party to the Budapest Convention according to a search summary of a Council document; the table could not be opened. No CLOUD Act agreement was found.

## What MineDefender must build

- Treat a Belgian instance, and any service offered to users in Belgium, as within the addressee definition quoted in Art. 39quinquies until counsel says otherwise.
- Intake that distinguishes a prosecutor's identification request (Art. 46bis), a prosecutor's written and reasoned preservation order with its two-month and six-month limits (Art. 39quinquies), and a request for traffic or location data, which needs an investigating judge (Art. 88bis).
- A preservation function for Art. 39quinquies orders; a freeze is not deletion and is consistent with the owner rule.
- A legal review before deployment of whether the Act of 20 July 2022 imposes identification or retention duties on a service like Tier 0. If it did, that would conflict with "we keep nothing unless you ask" for account identification data and should weigh against deploying an instance in Belgium until clarified.
- A review of the cryptography restriction in the 2022 Act before offering customer-held encryption in Belgium; as described by the Court it concerns operators and identification, not content.
- Per-request audit record and transparency counters; customer notice only after checking the secrecy rules, which were not established.
- EPOC handling and a designated establishment under Directive (EU) 2023/1544.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: who authorises a home search and its exceptions; the rules on seizure of stored data from a company; whether a provider may tell its customer; whether the 2022 retention and identification duties apply to a hosted service; the interception and intelligence rules; any decryption duty.

## Open points and uncertainty

- Justel (ejustice.just.fgov.be) presented a CAPTCHA; the Code of Criminal Procedure, the Act of 20 July 2022, the Act of 13 June 2005 on electronic communications and the intelligence services Act were not read at source.
- Statements about Arts. 46bis and 88bis are taken from the Constitutional Court's judgment, partly from its summary of the government's arguments; the wording of those articles was not seen.
- Unverified: the outcome of the questions referred to the Court of Justice by judgment 97/2024; retention periods; Arts. 39bis, 88quater, 90ter; house-search rules; secrecy and notification; national e-Evidence implementation.
- Budapest Convention status rests on a search summary. No practice report was consulted.
