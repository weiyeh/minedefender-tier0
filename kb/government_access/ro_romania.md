---
type: GovernmentAccessLaw
title: "Romania: government access to data"
description: "The Constitution says searches may only be ordered by a judge and communications are confidential; a home or computer search needs a judge's warrant, but a prosecutor or investigating body can order any person in Romania to hand over stored computer data."
jurisdiction: "Romania"
code: ro
region: Europe
constitutional_home_protection: "yes (Constitution art. 27: searches only ordered by a judge; listed derogations)"
constitutional_communications_secrecy: "yes (Constitution art. 28; restrictions only by law under art. 53)"
home_search_authority: "judge: judge for rights and liberties on the prosecutor's request (Code of Criminal Procedure, CPP, arts. 157-158; text from a non-official host)"
home_search_warrantless_exceptions: "none found for searches in the CPP articles read; night search only for flagrant offences (CPP art. 159(3)); constitutional derogations for entry: arrest warrant or court decree, threat to life or property, national security or public order, epidemic (Constitution art. 27(2))"
provider_content_authority: "mixed: criminal investigation body or court may order any person to communicate stored computer data (CPP art. 170(2)(a)); judge for a computer search (art. 168) and for interception or access to a system (arts. 139-140)"
provider_metadata_authority: "judge: prior authorisation of the judge for traffic, equipment and location data of communications providers (Law 506/2004 art. 12^1; CPP art. 152)"
provider_subscriber_data_authority: "prosecutor: criminal investigation body or court (CPP art. 170(2)(b))"
hosted_service_in_scope: "yes: CPP art. 170(2)(a) reaches 'any natural or legal person on the territory of Romania' holding stored computer data; the telecom-specific rules reach only public communications providers"
interception_authority: "judge: judge for rights and liberties, up to 30 days; prosecutor alone for 48 hours in urgent cases, then confirmation (CPP arts. 139-141)"
interception_capability_duty: "unknown: providers must cooperate in executing a warrant (CPP art. 142(2)); a duty to build capability was not read"
data_retention_mandate: "struck-down (Law 298/2008 in 2009 and Law 82/2012 by Constitutional Court Decision 440/2014; providers must erase traffic data when no longer needed and at the latest after 3 years: Law 506/2004 art. 5(1))"
intelligence_access_without_court: "unknown: requests by national security bodies for telecom data need a judge's prior authorisation and follow Law 51/1991 arts. 14, 15, 17-23 (Law 506/2004 art. 12^1); Law 51/1991 itself was not read"
gag_order: "yes: providers must keep the operation secret (CPP arts. 142(3), 152(3)); preservation 'in conditions of confidentiality' (art. 154(4)); requests processed confidentially (Law 506/2004 art. 12^1(4))"
notice_to_person: "required-after (CPP art. 145: written notice within 10 days after surveillance ends, deferrable to the end of the investigation; art. 154(8) for preserved data)"
compelled_decryption: "unknown (no key-disclosure provision found in the articles read)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported (not researched; see open points)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Romania_2003?lang=en", "https://legeaz.net/noul-cod-procedura-penala-ncpp/art-170", "https://legeaz.net/noul-cod-procedura-penala-ncpp/art-158", "https://legeaz.net/noul-cod-procedura-penala-ncpp/art-140", "https://legeaz.net/noul-cod-procedura-penala-ncpp/art-152", "https://lege5.ro/gratuit/geztkobvha/codul-de-procedura-penala-din-2010", "https://www.bcr.ro/content/dam/ro/bcr/www_bcr_ro/documente/LEGE-506-din-17-noiembrie-2004.pdf", "https://www.fiscalitatea.ro/legea-2352015-prelucrarea-datelor-cu-caracter-personal-si-protectia-vietii-private-in-sectorul-comunicatiilor-electronice-12823/", "https://edri.org/our-work/romania-aftermath-of-second-ccr-data-retention-ruling/"]
saved_text: []
tags: [government-access, ro, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Romania: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ro_romania.md).

This is a working summary for engineering planning, not legal advice. Important limit: the official Romanian legislation portal (legislatie.just.ro), the Chamber of Deputies and the Constitutional Court sites could not be reached today. The Code of Criminal Procedure (Law 135/2010, CPP) was read article by article on a commercial legal site (legeaz.net, which labels its text "updated 2024") and Law 506/2004 in a copy consolidated to 17 October 2015 hosted by a bank. These are the statute texts but not from an official source, and later amendments may be missing.

## Plain summary

In Romania a prosecutor or other criminal investigation body can order us, as a company on Romanian territory, to hand over specific stored computer data, without a judge. A judge's warrant is needed to search a computer system, to intercept communications, and for telecom traffic and location data. Your home has strong protection: the Constitution says searches may only be ordered by a judge, and the procedure code requires a warrant from a judge at the prosecutor's request. Romania's Constitutional Court has twice struck down mandatory data retention laws. The biggest caveat is that we could not read the official current texts today, so this note has low confidence.

## Constitutional protection of the home and of communications

Constitution of Romania (English text on Constitute, read today):

- Art. 27(1): "The domicile and the residence are inviolable." Art. 27(2): derogations by law to execute an arrest warrant or court decree, to remove a threat to life, physical integrity or property, to defend national security or public order, or to prevent the spread of an epidemic.
- Art. 27(3): "Searches may only be ordered by a judge". Art. 27(4): night searches are prohibited except in flagrante delicto.
- Art. 28: the confidentiality of letters, telephone conversations "and other means of communication is inviolable".
- Art. 53: rights may be restricted only by law, where necessary in a democratic society, proportionately, among other things to defend national security or to investigate a crime.

The EU Charter and CJEU case law also apply: see the [EU layer](eu_european-union.md).

## Search and seizure in the home

CPP (text from legeaz.net):

- Art. 157(1): a home search may be ordered on reasonable suspicion that a person committed an offence or holds related objects and the search may lead to evidence. Art. 157(2): "domicile" means a dwelling or any delimited space belonging to or used by a natural or legal person, so business premises are covered too.
- Art. 158(1): ordered during the investigation, at the prosecutor's request, by the judge for rights and liberties; art. 158(5): decided within 24 hours in chambers without the parties; art. 158(7): the warrant is valid for at most 15 days.
- Art. 159(3): the search may not begin before 06:00 or after 20:00, except for a flagrant offence or premises open to the public; art. 159(5): a copy of the warrant is handed over; art. 159(9): right to have a lawyer present, with the start delayed up to two hours.
- Art. 168: a search of a computer system or data storage medium is likewise ordered by the judge for rights and liberties at the prosecutor's request; where the data are found in another system accessible from the first, the prosecutor orders immediate preservation and copying and asks the judge to extend the warrant (art. 168(8)).

No power for police or prosecutor to conduct a home search without a warrant was found in the articles read.

## Access to data held by a service provider

- Any holder of data: CPP art. 170(2)(a): on reasonable suspicion, "the criminal investigation body or the court may order" that "any natural or legal person on the territory of Romania communicate certain computer data in its possession or under its control" stored in a computer system or on a storage medium. Art. 170(4): the order names who signed it, who must hand over, the data and the date and place. No judge is required at the investigation stage. This is the provision that reaches the Tier 0 hosted copy.
- Subscriber data: art. 170(2)(b): any provider of public electronic communications networks or services may be ordered to communicate data on subscribers, users and services, other than content and retained traffic data.
- Preservation: art. 154(1)-(3): the prosecutor may order immediate preservation of computer data, including traffic data, held by a public electronic communications provider, for up to 60 days, extendable once by 30 days; art. 154(4): the provider must preserve "immediately, in conditions of confidentiality".
- Traffic, equipment-identification and location data: Law 506/2004 art. 12^1(1) (inserted by Law 235/2015): providers of public electronic communications make them available within 48 hours at the request of courts, criminal investigation bodies or state bodies with defence and national security duties, "with the prior authorisation of the judge". CPP art. 152 likewise requires prior authorisation by the judge for rights and liberties, who decides within 48 hours.
- Content at rest in a system that must be searched: the judge's computer search warrant (art. 168).

## Interception and real-time collection

CPP art. 138(1): special methods include interception of communications, access to a computer system, and obtaining data retained by communications providers. Art. 139(1)-(2): technical surveillance is ordered by the judge for rights and liberties on reasonable suspicion of a listed offence (including offences committed through computer systems and any offence punishable by 5 years or more), where proportionate and where evidence could not otherwise be obtained. Art. 140(1): for at most 30 days, at the prosecutor's request. Art. 141: in urgent cases the prosecutor may authorise for at most 48 hours and must seize the judge within 24 hours of expiry for confirmation. Art. 142(2): providers of electronic communications "or of any type of communication" must cooperate in executing the warrant.

## Data retention duties

There is no mandatory retention law in the texts read. According to EDRi (8 October 2014), the Constitutional Court struck down the first retention law (Law 298/2008) in 2009 and the second (Law 82/2012) by Decision 440 of 8 July 2014. Law 506/2004 art. 5(1), as amended by Law 235/2015, instead requires communications providers to erase or anonymise traffic data when no longer needed for transmission, "but not later than 3 years" from the communication, with billing exceptions. Neither rule is addressed to a hosting service. See the [EU layer](eu_european-union.md) for the CJEU case law.

## Intelligence and national security access

Law 506/2004 art. 12^1(1)-(2): requests for traffic, equipment and location data by state bodies with defence and national security duties also need the prior authorisation of the judge and are subject to arts. 14, 15 and 17 to 23 of Law 51/1991 on national security. Law 51/1991 and the acts on the intelligence services (SRI, SIE) were not read, so the warrant procedure and the oversight body are not confirmed here.

## Secrecy, notice and transparency

- Secrecy: CPP art. 142(3): persons giving technical assistance to surveillance must keep the operation secret, "under sanction of criminal law"; art. 152(3): providers cooperating on retained data must keep the operation secret; art. 154(4) and Law 506/2004 art. 12^1(4): confidentiality of preservation and of requests. No such clause was found in art. 170 for an order to hand over stored data.
- Notice: CPP art. 145(1): after technical surveillance ends the prosecutor informs each subject in writing within 10 days; art. 145(4)-(5): this may be deferred with reasons, at the latest until the end of the investigation. Art. 154(8): the prosecutor must inform in writing the persons under investigation whose data were preserved, before the investigation ends.
- No rule on transparency reports was found.

## Compelled decryption and assistance

No duty to disclose keys or passwords was found in the articles read. Providers must cooperate in executing surveillance warrants (CPP art. 142(2)).

## Cross-border requests

- Budapest Convention: party (secondary: Wikipedia lists the Convention among the treaties of Romania; the Council of Europe table could not be opened). Second Additional Protocol: not confirmed.
- CPP art. 170(2)(a) is limited to persons "on the territory of Romania" and to data in their possession or control; it does not say where the data must be stored.
- EU e-Evidence Regulation (EU) 2023/1543 applies from 18 August 2026: see the [EU layer](eu_european-union.md). A Romanian implementing act was not searched for.
- No US CLOUD Act executive agreement with Romania was found.

## What MineDefender must build

- An intake check that separates an order (ordonanta) of a prosecutor or investigation body under CPP art. 170 from a judge's ruling and warrant under arts. 140, 152, 158 or 168, and verifies the mandatory content of an art. 170 order (signatory, addressee, data described, date and place: art. 170(4)).
- A targeted export of "certain computer data" for one account, because art. 170(2)(a) can be used against the hosted copy without a judge; holding less reduces what can be demanded.
- The option to sign exported data electronically for integrity (CPP art. 170(2^1)-(2^2)).
- A preservation hold (60 plus 30 days) that freezes without deleting and is kept confidential, in case art. 154 is applied to us; this fits the owner rule that we never delete on a timer.
- A per-request audit record and a delayed-notice queue: surveillance and retained-data operations must be kept secret (arts. 142(3), 152(3)); take local advice on whether an art. 170 order may be disclosed to the customer.
- Confirmation that the instance is not a public electronic communications service. If it were, Law 506/2004 art. 5(1) would require erasing traffic data after at most 3 years, which conflicts with the owner rule that we never delete on a timer; flag before deploying.
- Transparency counters; no prohibition found (unverified).
- From 18 August 2026, a channel for European Production and Preservation Orders: see the [EU layer](eu_european-union.md).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Romania.** If you use the hosted copy, your connection records are stored by us in Romania. In a criminal investigation a prosecutor, another investigating body or a court can order us to hand over specific stored data, and this does not generally need a judge's approval. A judge's warrant is needed to search our systems or to intercept communications. In some cases the law requires us to keep the request secret, so we may not be able to tell you. We check each order, hand over only what it names, and keep a record.

**Your data in your home in Romania.** If you use LocalDefender, we hold nothing and cannot hand anything over. The Romanian Constitution says your home is inviolable and that searches may only be ordered by a judge. A search of your home or of your device generally needs a warrant issued by a judge at a prosecutor's request, must generally take place between 06:00 and 20:00, and you may ask for a lawyer to be present. The Constitution allows entry without consent in limited cases set by law, such as carrying out an arrest warrant or removing a threat to life.

## Open points and uncertainty

- Unverified currency of every CPP article cited: the text came from a non-official site labelled "updated 2024", and for art. 152 it showed the 2013 wording while a search result showed a later wording tied to the offences of art. 139(2). The rule that a judge must authorise is the same in both.
- Unverified: Constitutional Court Decision 51/2016 on who may execute technical surveillance (art. 142(1)) is known to us from memory only; the text read may predate it.
- Decision 440/2014 was not read; it is described from EDRi. Law 506/2004 was read as consolidated to 17 October 2015; later amendments unknown.
- Not read: Law 51/1991 on national security, the SRI and SIE acts, the cybercrime title of Law 161/2003, the electronic communications framework (interception capability), any e-Evidence implementing act.
- Unverified: Budapest Convention ratification date and Second Additional Protocol status.
- Practice: no Freedom House, UN or State Department report was read today, so no statement is made about practice.
- No draft wording should be used before a Romanian lawyer confirms the current official text.
