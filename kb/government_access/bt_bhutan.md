---
type: GovernmentAccessLaw
title: "Bhutan: government access to data"
description: "The Constitution bars arbitrary or unlawful interference with home and correspondence; under the ICM Act 2018 interception, monitoring, decryption and police access to computer data all require a court warrant."
jurisdiction: "Bhutan"
code: bt
region: Asia-Pacific
constitutional_home_protection: "yes (Art. 7(19): no arbitrary or unlawful interference with privacy, family, home or correspondence)"
constitutional_communications_secrecy: "yes (Art. 7(19))"
home_search_authority: "judge: court search warrant under the Civil and Criminal Procedure Code (referred to in ICM Act 2018 s. 443, s. 445; the Code itself was not read)"
home_search_warrantless_exceptions: "unknown (Civil and Criminal Procedure Code not read)"
provider_content_authority: "judge: Minister acting by a warrant of the court (ICM Act 2018 s. 376); police with a court search warrant (s. 445)"
provider_metadata_authority: "judge: Minister acting by a warrant of the court for traffic data (ICM Act 2018 s. 379)"
provider_subscriber_data_authority: "unknown: no specific rule found; court search warrant (ICM Act s. 445) appears to be the route"
hosted_service_in_scope: "likely: s. 376 may be directed at any 'ICT and Media facility or service provider' and 'ICT service' includes information technology services such as Internet service (ICM Act s. 376 and definitions)"
interception_authority: "judge: Minister acting by a warrant of the court (ICM Act 2018 s. 376); Anti-Corruption Commission with a court order, or within 24 hours afterwards in urgent cases (secondary: UNODC fiche)"
interception_capability_duty: "unknown"
data_retention_mandate: "no (UNODC fiche: no explicit domestic law imposes a mandatory retention period for electronic data)"
intelligence_access_without_court: "unknown: none found; s. 376 covers security grounds and still requires a court warrant"
gag_order: "unknown"
notice_to_person: "unknown (UNODC fiche: providers generally do not notify)"
compelled_decryption: "both (ICM Act 2018 s. 445(3), s. 446: any person in possession of decryption information)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported (no secondary report on practice was found or read)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Bhutan_2008?lang=en", "https://sherloc.unodc.org/cld/uploads/pdf/El%20Evidence%20Hub/SOUTH_ASIA/eEvidence_Country_Fiche_BHUTAN.pdf", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, bt, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Bhutan: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/bt_bhutan.md).

This note is a working summary for engineering and drafting, not legal advice.

## Plain summary

Bhutan's Constitution protects every person against arbitrary or unlawful interference with privacy, home and correspondence. The Information, Communications and Media Act 2018 lets the Minister direct a provider to intercept, monitor or decrypt information, or an agency to collect traffic data, but only "by a warrant of the court". A police officer needs a court search warrant to access a computer and its data, and can then require anyone who holds decryption information to give access. No law requiring providers to retain data was found. The general criminal procedure code, which sets the rules for searching a home and any exceptions, was not read, and no independent report on practice was found.

## Constitutional protection of the home and of communications

Art. 7(19) (Constitute Project text): "A person shall not be subjected to arbitrary or unlawful interference with his or her privacy, family, home or correspondence nor to unlawful attacks on the person's honour and reputation." The article does not itself require a judge's order; it forbids interference that is arbitrary or unlawful.

## Search and seizure in the home

The Civil and Criminal Procedure Code of Bhutan governs search warrants and was not read today. The Information, Communications and Media Act of Bhutan 2018 (ICM Act; English text saved under docs/privacy_law/bt) refers to a court issuing a search warrant under that Code (s. 443) and provides that "A police officer or any other officer of the Authority with the search warrant from a Court, may at any time" access and inspect a computer, search data "contained in or accessible through such computer", and have access to information or technology able to unscramble encrypted data (s. 445). Whether the Code allows a search without a warrant in urgent cases is not established.

## Access to data held by a service provider

- **Stored information.** "The Minister may, by a warrant of the court, direct any agency or Department or ICT and Media facility or service provider to block access by the public or cause to be blocked, intercepted, monitored or decrypted any information generated, transmitted, received or stored in any ICT system", if necessary in the interest of sovereignty, security, public order, or "for investigation of any offence under this Act" (s. 376).
- **Traffic data.** The Minister "may, by a warrant of the court, authorise any agency or Department to monitor and collect traffic data or information generated, transmitted, received or stored in any computer or computer network", to enhance cyber security (s. 379).
- **Search route.** Police access to computer data is by court search warrant (s. 445).
- **Scope.** "ICT service" includes "information technology services, such as Internet service", and the UNODC fiche quotes the definition of "ICT facility or service provider" as "a person who owns, operates, manages or provides any ICT facility". A hosted service is likely in scope.
- Procedures and safeguards are left to rules made by the Minister (ss. 377, 380); those rules were not found. No preservation order procedure was found.

## Interception and real-time collection

Interception and monitoring follow s. 376 (court warrant). Interception contrary to ss. 376 and 378 is an offence (s. 407). The UNODC fiche reports that under the Anti-Corruption Act 2011 the Anti-Corruption Commission may intercept communications with a court order, or without one where evidence is in imminent danger of destruction, provided judicial authorisation is obtained within twenty-four hours (secondary).

## Data retention duties

The UNODC fiche states that "there are no explicit domestic laws imposing a mandatory retention period for electronic data"; the only retention rule it identifies concerns broadcast recordings (ICM Act ss. 187 to 189).

## Intelligence and national security access

No separate intelligence access power was found. The national security grounds in s. 376 still require a court warrant. No oversight body was identified.

## Secrecy, notice and transparency

No gag or notice rule was read. The UNODC fiche reports that providers would generally not notify data subjects of a request, but would if the request is made through a court warrant (secondary, and not a statement of law). Unlawful disclosure of data obtained under the Act is an offence (ICM Act, section headed "Unlawful Disclosure of data or information").

## Compelled decryption and assistance

A police officer or officer of the Authority may require any person concerned with the operation of a computer "to provide reasonable technical and other assistance" and "any person in possession of decryption information to grant access to decryption information necessary to decrypt data" for investigating an offence (s. 446). Failure to assist lawful authority is an offence under the Act. This reaches both the provider and the individual.

## Cross-border requests

Bhutan is not listed as a party to the Budapest Convention (Wikipedia list). No CLOUD Act agreement is listed by the US Department of Justice. The UNODC fiche states that Bhutan has no mutual legal assistance Act and that sharing with a foreign agency "depends on the directives of the Government", a domestic court warrant being the safer route.

## What MineDefender must build

- An intake check that requires the court's warrant behind any ministerial direction (s. 376, s. 379) or police access (s. 445), and refuses directions that come without it.
- A per-request audit record.
- Customer notification by default, since no secrecy rule was found, with a hold option pending counsel's confirmation.
- Transparency counters; no prohibition was found.
- No customer keys held by us: the s. 446 duty falls on whoever possesses decryption information.
- No retention duty was found, so "we keep nothing unless you ask" appears compatible.
- A check on whether the service needs a licence or registration as an ICT service provider under the ICM Act.
- A minimal hosted copy, since s. 376 reaches any stored information.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Bhutan.** If you choose the hosted copy, your connection records are held by us in Bhutan. Under Bhutan's communications law the Government can direct us to give access to, monitor or decrypt stored information, and the police can access our computers, generally only with a warrant from a court. We check each demand for that warrant, hand over only what it covers, and tell you where the law allows.

**Your data in your home in Bhutan.** If you keep your records on a LocalDefender box at home, we hold nothing and cannot hand anything over. The Constitution protects your home against arbitrary or unlawful interference, and the police generally need a court search warrant to access a computer. Once they have one, they can require anyone holding a password or key to give access. We could not confirm what exceptions the criminal procedure law allows.

## Open points and uncertainty

- Civil and Criminal Procedure Code of Bhutan: search warrant standard and any warrantless exception not read.
- Rules made under ICM Act ss. 377 and 380 not found.
- The Anti-Corruption Act 2011 interception rule rests on the UNODC fiche.
- The UNODC fiche partly cites the 2016 Bill rather than the 2018 Act.
- No Freedom House or comparable report on practice was read; "none-reported" means none was found, not that practice is known to match the law.
- Any amendment of the ICM Act after 2018 was not checked.
