---
type: GovernmentAccessLaw
title: "France: government access to data"
description: "The Constitution has no article on the home; the criminal procedure code requires consent or a liberties judge for a home search outside flagrant offences, while a prosecutor or police officer can requisition records from any company without a judge."
jurisdiction: "France"
code: fr
region: Europe
constitutional_home_protection: "limited (no express article; Constitution Art. 66 makes the judicial authority guardian of individual liberty; case law of the Constitutional Council not read today)"
constitutional_communications_secrecy: "limited (no express article in the 1958 Constitution)"
home_search_authority: "mixed: Code of Criminal Procedure (CPP) Arts. 56, 76 (police officer in flagrant cases; otherwise written consent or the liberties and detention judge)"
home_search_warrantless_exceptions: "flagrant crime or offence (Art. 56); written consent (Art. 76)"
provider_content_authority: "prosecutor: CPP Arts. 60-1, 77-1-1 (prosecutor, or police officer on the prosecutor's authorisation); investigating judge under Art. 99-3"
provider_metadata_authority: "prosecutor: CPP Arts. 60-1, 77-1-1 limited by Art. 60-1-2 to listed cases"
provider_subscriber_data_authority: "prosecutor: CPP Arts. 60-1, 77-1-1 (police officer in flagrant cases)"
hosted_service_in_scope: "yes: requisitions may be addressed to 'any person, any private or public establishment or body' (CPP Art. 60-1)"
interception_authority: "judge: CPP Art. 100 (investigating judge); Art. 706-95 (liberties and detention judge on the prosecutor's request, organised crime)"
interception_capability_duty: "unknown: not read for telecom operators; no such duty found for a hosting service"
data_retention_mandate: "yes: identity five years, account and payment data one year, connection-source data one year; traffic and location one year only under a Prime Minister's decree on a national security threat; electronic communications operators (CPCE Art. L. 34-1 II bis-III)"
intelligence_access_without_court: "yes: intelligence techniques are authorised by the Prime Minister after the opinion of the CNCTR (Internal Security Code Art. L. 821-1)"
gag_order: "yes: investigation secrecy binds those who assist in it (CPP Art. 11)"
notice_to_person: "not-required (no general duty found in the provisions read)"
compelled_decryption: "both (Penal Code Art. 434-15-2: anyone knowing the decryption key; Internal Security Code Art. L. 871-1: cryptology service providers within 72 hours)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/France_2008?lang=en", "https://codes.droit.org/PDF/Code%20de%20proc%C3%A9dure%20p%C3%A9nale.pdf", "https://codes.droit.org/PDF/Code%20des%20postes%20et%20des%20communications%20%C3%A9lectroniques.pdf", "https://codes.droit.org/PDF/Code%20de%20la%20s%C3%A9curit%C3%A9%20int%C3%A9rieure.pdf", "https://codes.droit.org/PDF/Code%20p%C3%A9nal.pdf", "https://publications.europa.eu/resource/celex/62018CJ0511", "https://publications.europa.eu/resource/celex/62018CJ0746"]
saved_text: []
tags: [government-access, fr, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# France: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/fr_france.md).

This is research, not legal advice. The EU layer (Charter Arts. 7 and 8, the Court of Justice's data retention case law, the e-Evidence Regulation (EU) 2023/1543) is described in [the European Union note](eu_european-union.md) and applies in France.

## Plain summary

In France the police can search a home without a judge when they are investigating a crime that is being or has just been committed. In other investigations they need your handwritten consent or the authorisation of a judge. If your records sit on our servers in France, a public prosecutor, or a police officer acting with the prosecutor's authorisation, can require us to hand them over; no judge is needed for that. Anyone who assists an investigation is bound to secrecy, so we may be unable to tell you, and French law read today does not require the authorities to tell you afterwards. France also punishes a person who knows a decryption key and refuses to hand it to the judicial authorities. The biggest caveat is that intelligence services act on the Prime Minister's authorisation, reviewed by a commission and not by an ordinary court.

## Constitutional protection of the home and of communications

The 1958 Constitution (English text on Constitute, read today) contains no article on the home, correspondence or personal data. Art. 66: "The Judicial Authority, guardian of the freedom of the individual, shall ensure compliance with this principle". The Constitutional Council derives respect for private life and the inviolability of the home from the 1789 Declaration; those decisions were not opened today. In practice the protection comes from the Code of Criminal Procedure, ECHR Art. 8 and the EU Charter.

## Search and seizure in the home

Code of Criminal Procedure (CPP), consolidated text dated 23 October 2026 as republished from the official open data by codes.droit.org (Legifrance itself refused automated access), read in French:

- Flagrant offences, Art. 56: the judicial police officer "se transporte sans désemparer au domicile" of persons who appear to have taken part or to hold relevant items "pour y procéder à une perquisition". No judge and no consent.
- Preliminary inquiry, Art. 76: searches "ne peuvent être effectuées sans l'assentiment exprès de la personne", given in handwriting. For an offence punishable by three years or more, the liberties and detention judge may, at the prosecutor's request, authorise the search without consent by a written reasoned decision naming the offence and the address.
- Art. 59: no search may begin before 6 a.m. or after 9 p.m., save exceptions.
- Art. 57-1: during a search officers may access, through a system on the premises, data "stockées dans ledit système ou dans un autre système informatique, dès lors que ces données sont accessibles à partir du système initial". A search of a home can therefore reach the hosted copy.
- Art. 706-102-1: covert remote capture of data from a computer system exists for organised crime (authorising judge not re-read).
- Searches ordered by an investigating judge (Arts. 92 to 97) were not read.

## Access to data held by a service provider

- Art. 60-1 (flagrant cases): the prosecutor or the judicial police officer may "requérir de toute personne, de tout établissement ou organisme privé ou public ... susceptibles de détenir des informations intéressant l'enquête, y compris ... celles issues d'un système informatique", to hand them over, "notamment sous forme numérique". Professional secrecy is not a defence without legitimate reason.
- Art. 77-1-1 (preliminary inquiry): the same power for the prosecutor "ou, sur autorisation de celui-ci" the police officer.
- Art. 99-3: the investigating judge or an officer commissioned by that judge.
- Art. 60-1-2: requisitions for connection-source data and for traffic and location data are allowed only for crimes and offences punishable by at least three years, for offences of at least one year committed through a network when the sole aim is to identify the author, for the victim's own equipment, or to find a missing person.
- Art. 60-2: on a prosecutor's requisition authorised by the liberties and detention judge, operators may be required to preserve content for up to one year (text seen in part).

These powers are not limited to telecom operators, so Tier 0 is in scope. The Court of Justice has held that a prosecutor who directs the investigation cannot authorise access to traffic and location data held by telecom providers (Prokuratuur, C-746/18); how French courts apply that was not checked today.

## Interception and real-time collection

Art. 100: for offences punishable by three years or more, the investigating judge may order interception of electronic communications. Art. 706-95: in organised-crime inquiries the liberties and detention judge may authorise it at the prosecutor's request for one month, renewable once. Capability duties on operators were not read.

## Data retention duties

Posts and Electronic Communications Code (CPCE) Art. L. 34-1, read: electronic communications operators must keep civil identity data for five years after the contract ends, other account and payment information for one year, and data identifying the source of the connection for one year (II bis). Traffic and location data are kept for one year only when the Prime Minister so orders by decree on finding a serious, present or foreseeable threat to national security (III). This structure follows La Quadrature du Net (C-511/18). The article applies to operators and to those who offer the public a network connection. A separate law on the digital economy (Law 2004-575, Art. 6) is referred to in the codes read as covering hosting providers; it could not be opened and is flagged below.

## Intelligence and national security access

Internal Security Code, read: intelligence techniques on national territory require "autorisation préalable du Premier ministre, délivrée après avis de la Commission nationale de contrôle des techniques de renseignement" (Art. L. 821-1); if the Prime Minister overrides an unfavourable opinion the Council of State is seised at once. Art. L. 851-1 allows collection of information and documents from operators and from the access and hosting providers named in Law 2004-575 Art. 6 I. A hosting service is therefore within reach.

## Secrecy, notice and transparency

CPP Art. 11: the inquiry and investigation are secret and "toute personne qui concourt à cette procédure est tenue au secret professionnel". No provision requiring the authorities to notify the person whose data were requisitioned was found in the articles read. For European Production Orders see the EU note. No rule on transparency reports was found.

## Compelled decryption and assistance

- Penal Code Art. 434-15-2: three years' imprisonment and a EUR 270 000 fine for anyone "ayant connaissance de la convention secrète de déchiffrement" of a cryptology tool likely to have been used for a crime who refuses to hand it to the judicial authorities or to apply it on their requisition.
- CPP Art. 230-1: the prosecutor, court or authorised officer may appoint any qualified person to obtain the clear text and the key.
- Internal Security Code Art. L. 871-1: providers of cryptology services for confidentiality must hand over decryption conventions within 72 hours, or apply them, unless they show they cannot.

## Cross-border requests

France is bound by the e-Evidence Regulation and the European Investigation Order; see [the European Union note](eu_european-union.md). France is a party to the Budapest Convention according to a search summary of a Council document (all member states except Ireland); the Council of Europe table could not be opened. No CLOUD Act agreement with the United States was found. CPP Art. 57-1 allows collection of data stored abroad when reachable from the searched system, subject to international commitments.

## What MineDefender must build

- Intake that accepts a written requisition from a prosecutor, or from a judicial police officer who shows the prosecutor's authorisation in a preliminary inquiry (CPP Arts. 60-1, 77-1-1), or from an investigating judge (Art. 99-3), and that checks the Art. 60-1-2 offence threshold for any log-in or connection data of our own service.
- A secrecy default for French requests: staff assisting are bound by CPP Art. 11; no customer notice unless the requesting magistrate agrees in writing.
- Per-request audit record and aggregate transparency counters.
- Customer-held keys: if we provide the encryption ourselves and can decrypt, Internal Security Code Art. L. 871-1 and Penal Code Art. 434-15-2 can compel us; a design in which we never know the key makes compliance impossible in fact, which Art. L. 871-1 recognises.
- A legal review, before deploying in France, of whether Law 2004-575 Art. 6 treats Tier 0 as a hosting provider with a duty to keep identification data. If it does, that duty would be a retention obligation we do not otherwise have; it is about keeping account identity, not deleting customer records, so it does not touch the owner rule against deletion on a timer.
- EPOC handling and a designated establishment under Directive (EU) 2023/1544.
- A warning to customers that a home search can extend to the hosted copy if a device in the home is logged in (CPP Art. 57-1).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in France.** If you use the hosted copy, a French public prosecutor, a police officer acting with the prosecutor's authorisation, or an investigating judge can require us to hand over your records. A judge's order is generally not needed for this. People who assist an investigation are bound to secrecy, so we may not be able to tell you, and French law does not generally require the authorities to tell you afterwards. If we were able to decrypt your records we could be ordered to do so, which is why your key stays with you. Authorities of other EU countries can also send us orders directly under EU rules.

**Your data in your home in France.** If you use LocalDefender, your records are on the box in your home and we hold no copy. The police generally need your written consent or a judge's authorisation to search your home, but they need neither when they are investigating an offence that is being or has just been committed. During a search they may read data stored elsewhere that your devices can reach. A person who knows the key to encrypted data and refuses to give it to the judicial authorities can be prosecuted.

## Open points and uncertainty

- Legifrance returned HTTP 403; the codes were read from codes.droit.org, which republishes the official open data (editions dated October and November 2026). Law 2004-575 (LCEN) Art. 6 is not in a code and was not read: the hosting-provider retention duty is unverified.
- Not read: Constitutional Council case law; CPP Arts. 92 to 97, 100-1 to 100-8, 706-95-1 ff.; the rest of Art. 60-2; operator interception-capability rules; the current Prime Minister's retention decree.
- Unverified: how French courts apply C-746/18 to prosecutor requisitions; whether Penal Code Art. 434-15-2 applies to a suspect's own device passcode (case law not opened).
- Budapest Convention status rests on a search summary.
- No practice report was consulted. No web search was spent on 2024 to 2026 changes; currency rests on the consolidation dates of the codes.
