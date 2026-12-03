---
type: GovernmentAccessLaw
title: "Finland: government access to data"
description: "The Constitution guarantees the sanctity of the home and the secrecy of confidential communications, but an ordinary house search and a search of stored data are decided by a senior police official, not a judge; courts decide interception and traffic data monitoring."
jurisdiction: "Finland"
code: fi
region: Europe
constitutional_home_protection: "yes (Constitution s. 10)"
constitutional_communications_secrecy: "yes (Constitution s. 10)"
home_search_authority: "police: Coercive Measures Act 806/2011 ch. 8 s. 15 (public official with the power of arrest; a court only for a special house search)"
home_search_warrantless_exceptions: "no judicial warrant is required for a general house search; a police officer may act without the senior official's decision in hot pursuit and urgent cases (ch. 8 s. 15)"
provider_content_authority: "police: Coercive Measures Act ch. 7 s. 1 (seizure and copying of data) and ch. 8 ss. 20-29 (search of data contained in a device, decided by a public official with the power of arrest)"
provider_metadata_authority: "judge: Coercive Measures Act ch. 10 s. 9 (court; the official with the power of arrest in urgent cases until the court decides)"
provider_subscriber_data_authority: "unknown: the Police Act and the Act on Electronic Communications Services were not read"
hosted_service_in_scope: "yes: seizure, search of data and data retention orders apply to any person in possession of or controlling the data (ch. 7 s. 1; ch. 8 ss. 23-24)"
interception_authority: "judge: Coercive Measures Act ch. 10 s. 5 (court, at the request of a public official with the power of arrest)"
interception_capability_duty: "unknown: telecommunications operators assist and are compensated (ch. 10 s. 64, referring to Act 917/2014 s. 299); the duty itself was not read"
data_retention_mandate: "unknown (Act on Electronic Communications Services 917/2014 not read)"
intelligence_access_without_court: "unknown: the civilian and military intelligence Acts were not read"
gag_order: "unknown"
notice_to_person: "required-after (Coercive Measures Act ch. 10 s. 60: written notice to the suspect of covert measures once the investigation is concluded, with exceptions)"
compelled_decryption: "provider (Coercive Measures Act ch. 8 s. 23: owner or administrator of an information system or another person must give passwords and assist; not the suspect)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Finland_2018?lang=en", "https://www.finlex.fi/en/legislation/translations/2011/eng/806", "https://www.finlex.fi/api/media/statute-foreign-language-translation/688064/mainPdf/main.pdf?timestamp=2011-07-21T21%3A00%3A00.000Z"]
saved_text: []
tags: [government-access, fi, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Finland: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/fi_finland.md).

This is research, not legal advice. The EU layer (Charter Arts. 7 and 8, the Court of Justice's data retention case law, the e-Evidence Regulation (EU) 2023/1543) is described in [the European Union note](eu_european-union.md) and applies in Finland.

## Plain summary

Finland's Constitution guarantees the sanctity of the home and the secrecy of confidential communications, but it lets an Act of Parliament allow searches for investigating crime. Under that Act an ordinary search of a home is decided by a senior police or prosecuting official with the power of arrest, not by a judge. The same official decides on a search of the data in a computer or information system, and that search can be carried out remotely. If your records sit on our servers in Finland, that official can therefore have them searched, seized or copied, can order us to preserve them, and can require us to hand over passwords and to help. A court is needed for intercepting communications and for monitoring traffic data. The biggest caveat is that Finland's telecom retention, police information and intelligence laws were not read today.

## Constitutional protection of the home and of communications

Constitution s. 10 (English text on Constitute, read today): "Everyone's private life, honour and the sanctity of the home are guaranteed. More detailed provisions on the protection of personal data are laid down by an Act. The secrecy of correspondence, telephony and other confidential communications is inviolable. Measures encroaching on the sanctity of the home which are necessary for the purpose of guaranteeing basic rights and liberties or for the investigation of crime may be laid down by an Act." Limits on the secrecy of communications may be imposed by an Act for investigating crimes that jeopardise the security of the individual or society or the sanctity of the home. The Constitution does not itself require a judge.

## Search and seizure in the home

Coercive Measures Act (806/2011), Ministry of Justice English translation including amendments up to 182/2024, read today on Finlex (the page marks the translation as outdated, and it is legally binding only in Finnish and Swedish):

- Ch. 8 s. 1: a general house search is a search in a place covered by domestic privacy; a special house search concerns places likely to hold privileged information (for example a lawyer's office).
- Ch. 8 s. 15: "A decision on a general house search and on a search of a location is made by a public official with the power of arrest. A decision on a special house search ... is made by a court." A police officer may search without that decision to find a person or to seize an item followed or traced directly after an offence, and in other urgent cases.
- Ch. 8 s. 20: a "search of data contained in a device" covers data in "a computer, terminal equipment or another equivalent technical device or information system". It may not be directed at confidential messages governed by the interception rules.
- Ch. 8 s. 29: it is decided by a public official with the power of arrest, in urgent cases by a police officer.
- Ch. 8 s. 27: it "may be conducted as a remote search", without using the device on the premises.
- Preconditions (ch. 8 ss. 2 and 21) were seen only as headings and opening words.

## Access to data held by a service provider

- Ch. 7 s. 1: an item or document may be seized if it can be used as evidence; this "also appl[ies] to information that is contained in a technical device or in another corresponding information system or in its storage platform (data)". The deciding authority for seizure was not read; by the structure of the Act it is expected to be the official with the power of arrest (unverified).
- Ch. 8 s. 24, data retention order: where data may go missing or be changed before a search, a public official with the power of arrest may order "a person in possession of or controlling the data" to keep it unchanged; the order may also cover data expected to arrive within one month and traffic-type data about a message's origin, destination, routing and size. This is a preservation order and it reaches any holder.
- Ch. 10 s. 9: traffic data monitoring and collection of location data are decided by a court at the request of an official with the power of arrest; if the matter cannot be delayed that official may decide until the court has ruled.
- Subscriber data: the provisions (thought to be in the Police Act and the Act on Electronic Communications Services) were not read.

Tier 0 is within the reach of seizure, search of data, remote search and the retention order, because none of them is limited to telecom operators. The court requirement in ch. 10 concerns telecommunications traffic data, not records a customer stores with us.

## Interception and real-time collection

Ch. 10 s. 5: "A decision on telecommunications interception ... is made by a court at the request of a public official with the power of arrest", for up to one month at a time. Telecommunications operators are compensated for assisting (ch. 10 s. 64, referring to s. 299 of Act 917/2014); the underlying duty to assist and any capability requirement were not read.

## Data retention duties

Not established today. The Act on Electronic Communications Services (917/2014) is referred to in the Coercive Measures Act but was not opened. See the EU note for the limits EU law sets.

## Intelligence and national security access

Not established today. The Acts on civilian and military intelligence and the oversight bodies were not read.

## Secrecy, notice and transparency

Ch. 10 s. 60: the suspect "shall be notified in writing, without delay" of interception, traffic data monitoring and other covert measures after the matter has gone to the prosecutor or the investigation has otherwise been concluded or interrupted; exceptions follow in the section (not read in full). For an ordinary search the person on the premises is normally present; the rules on presence were not read. No provision was found on whether a company may tell its customer about a seizure or retention order. No rule on transparency reports was found.

## Compelled decryption and assistance

Ch. 8 s. 23 (as amended by 452/2023): "The owner and administrator of an information system or another person are obliged to provide a criminal investigation authority, on request, with passwords and other equivalent information necessary for conducting a search of data contained in a device and to assist in using the information." A person who refuses may be heard in court. The duty does "not apply to a person suspected of an offence" or to persons with a right to refuse to testify. A provider therefore can be compelled; the suspect cannot.

## Cross-border requests

Finland is bound by the e-Evidence Regulation and the European Investigation Order; see [the European Union note](eu_european-union.md). National implementing rules were not checked. Finland is a party to the Budapest Convention according to a search summary of a Council document; the table could not be opened. No CLOUD Act agreement was found.

## What MineDefender must build

- Intake that accepts a decision of a public official with the power of arrest for seizure, search of data and retention orders (ch. 7 s. 1; ch. 8 ss. 24, 29), asks for the written certificate the Act entitles us to (ch. 8 ss. 23, 24), and requires a court decision for anything framed as traffic data monitoring or interception (ch. 10 ss. 5, 9).
- A preservation function for a data retention order, including data arriving in the following month (ch. 8 s. 24); a freeze is not deletion and is consistent with the owner rule.
- Customer-held keys and no readable passwords on our side: we, as "owner and administrator of an information system", can be required to provide passwords and to assist (ch. 8 s. 23), so the only way to limit what we can be made to open is not to hold the means.
- Monitoring for remote searches: the Act allows a search of our system without anyone attending our premises (ch. 8 s. 27); access logs must be kept so that we can account for it.
- Per-request audit record and transparency counters; customer notice unless a specific bar applies, to be checked per request because no secrecy rule was established.
- EPOC handling and a designated establishment under Directive (EU) 2023/1544.
- Before deploying, confirm that the retention duties of Act 917/2014 do not reach a hosting service (not read today).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Finland.** If you use the hosted copy, a senior police or prosecuting official can decide, without a court, that the data on our systems be searched, copied or seized, and can order us to preserve it. The same official can require us to provide passwords and to help; this is why we do not hold your key. A court decision is generally needed only for intercepting communications or monitoring traffic data. Authorities of other EU countries can also send us orders directly under EU rules.

**Your data in your home in Finland.** If you use LocalDefender, your records are on the box in your home and we hold no copy. The Finnish Constitution guarantees the sanctity of your home, but an ordinary search of a home in a criminal investigation is decided by a senior police or prosecuting official and not by a judge. Data on devices in your home can be searched under the same decision. A person suspected of the offence cannot be required to give passwords.

## Open points and uncertainty

- Not read: Act on Electronic Communications Services 917/2014 (retention, operator duties, subscriber data); the Police Act; the civilian and military intelligence Acts and the Intelligence Ombudsman; the Criminal Investigation Act.
- Unverified: who decides seizure (ch. 7); the preconditions for a house search (offence threshold); secrecy duties on holders of data; exceptions to notification in ch. 10 s. 60.
- The English translation is marked outdated on Finlex (amendments tracked to 182/2024); the current Finnish text was not compared, and no web search was spent on 2024 to 2026 changes.
- Budapest Convention status rests on a search summary. No practice report was consulted.
