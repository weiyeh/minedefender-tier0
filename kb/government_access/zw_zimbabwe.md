---
type: GovernmentAccessLaw
title: "Zimbabwe: government access to data"
description: "Section 57 of the Constitution protects home and communications; a magistrate authorises home searches and data production orders, but interception warrants are issued by a Minister, not a court."
jurisdiction: "Zimbabwe"
code: zw
region: Africa
constitutional_home_protection: "yes (Constitution 2013, s 57(a)-(c), limited under s 86)"
constitutional_communications_secrecy: "yes (Constitution 2013, s 57(d))"
home_search_authority: "judge: magistrate or justice, Criminal Procedure and Evidence Act [Chapter 9:07] s 50"
home_search_warrantless_exceptions: "consent; reasonable belief a warrant would issue and delay would defeat the search (CPEA s 51(1)); on arrest (s 52)"
provider_content_authority: "judge: magistrate's production order, CPEA s 379A(2)(a) (inserted by Cyber and Data Protection Act 2021 s 36)"
provider_metadata_authority: "mixed: magistrate orders collection of traffic data (CPEA s 379B); police officer holding a warrant may by notice require disclosure of traffic data (s 379A(4)(b)); Minister's directive under Interception of Communications Act s 6(2)(a)"
provider_subscriber_data_authority: "judge: magistrate, CPEA s 379A(2)(b)"
hosted_service_in_scope: "yes: CPEA s 379A(2)(a) reaches any 'person in Zimbabwe in control of the relevant computer system'; the Interception Act reaches providers of a postal or telecommunication service"
interception_authority: "executive: the Minister issues the warrant, Interception of Communications Act [Chapter 11:20] ss 5-6"
interception_capability_duty: "yes: service providers and telecommunication service providers, Interception of Communications Act ss 9, 12, at own expense"
data_retention_mandate: "yes: call-related information as set by regulator's directive, period not found, telecommunication service providers (Interception of Communications Act s 12(1)(b))"
intelligence_access_without_court: "yes: the intelligence, defence, police and revenue heads apply to the Minister, not to a court (Interception of Communications Act ss 5-6)"
gag_order: "yes: Interception of Communications Act s 16, up to five years' imprisonment"
notice_to_person: "not-required (none found in Chapter 11:20 or CPEA Part XXA)"
compelled_decryption: "both (Interception of Communications Act s 11: notice to any person believed to hold a key)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2025 scores state surveillance 2 of 6 and reports arrests for online speech"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Zimbabwe_2017?lang=en", "https://ntjwg.uwazi.io/api/files/1550478669731k55bbuysna.pdf", "https://ntjwg.uwazi.io/api/files/1551185448811zexihhyp2c.pdf", "https://freedomhouse.org/country/zimbabwe/freedom-net/2025", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, zw, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Zimbabwe: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/zw_zimbabwe.md).

## Plain summary

Zimbabwe's Constitution protects the home and the privacy of communications. To get the hosted copy from MineDefender, police generally need a magistrate's order to produce data, but once they hold a warrant they can require preservation and disclosure of traffic data by written notice. Interception is authorised by a government Minister, not a judge, and telecommunication providers must be able to intercept and must keep call-related information. To get data from a customer's home the police generally need a warrant from a magistrate or justice, with exceptions for consent, arrest and urgency. The largest caveat is the executive interception power and reported surveillance in practice. This note is research, not legal advice.

## Constitutional protection of the home and of communications

Constitution of 2013, s 57 (Constitute Project text, read today): every person has the right to privacy, including the right not to have "their home, premises or property entered without their permission", "their person, home, premises or property searched", "their possessions seized" or "the privacy of their communications infringed". The section does not itself require a judge's order. Rights may be limited only by a law of general application that is "fair, reasonable, necessary and justifiable in a democratic society" (s 86(2)).

## Search and seizure in the home

Criminal Procedure and Evidence Act [Chapter 9:07] (CPEA; Veritas consolidation, a pre-2021 text, read today): an article "shall be seized only by virtue of a warrant" issued by a magistrate or justice on information on oath showing reasonable grounds (s 50(1)(a)), or by the trial judge or magistrate (s 50(1)(b)). A police officer may search without a warrant if the person consents, or if the officer reasonably believes a warrant would be issued and "the delay in obtaining a warrant would prevent the seizure or defeat the object of the search" (s 51(1)). A "justice" includes a justice of the peace, a status that senior police officers can hold (ZimLII commentary seen in search results; not read in primary text).

Computer-specific rule: Part XXA of the CPEA, inserted by s 36 of the Cyber and Data Protection Act [Chapter 12:07] (Act 5 of 2021; text saved under docs/privacy_law/zw, read today), defines "seize" to include securing a computer system, copying data and rendering data inaccessible (s 379A(1)).

## Access to data held by a service provider

- Production order: a magistrate may, on a police officer's application supported by affidavit, order "a person in Zimbabwe in control of the relevant computer system" to produce specified computer data, or an electronic communications service provider to "produce information about persons who subscribe to or otherwise use the service" (CPEA s 379A(2), (3)). A hosted service such as Tier 0 falls within the first limb.
- Preservation and traffic data by notice: a police officer granted a warrant may by written notice require a person in control of data to preserve it for up to seven days (extendable by a magistrate) and require disclosure of "relevant traffic data concerning specified communications" (s 379A(4)).
- Traffic data collection: a magistrate may order any person in control of traffic data to collect, record or preserve it, or permit police to do so (s 379B).
- Non-compliance is an offence (s 379A(5)).

## Interception and real-time collection

Interception of Communications Act [Chapter 11:20] (Act 6 of 2007, Veritas copy of the original text, read today). Applications are made by the Chief of Defence Intelligence, the Director-General of the President's national security department, the Commissioner of Police or the Commissioner-General of the Revenue Authority "to the Minister" (s 5), and "a warrant shall be issued by the Minister" on reasonable grounds relating to serious offences or threats to national security, public safety or compelling national economic interest (s 6(1)). The Minister may instead issue "any directive to a service provider not involving any interception" (s 6(2)(a)). Warrants last up to three months and are renewable (s 7). Service providers must ensure their systems "are technically capable of supporting lawful interceptions at all times" (s 9), and telecommunication service providers must provide a service "which has the capability to be intercepted" at their own expense (s 12). The 2021 Act replaced the monitoring centre with a Cyber Security and Monitoring of Interception of Communications Centre located "in the Office of the President" (new s 4).

## Data retention duties

Telecommunication service providers must "store call-related information in accordance with a directive" issued by the regulator (s 12(1)(b)). The retention period is set in the directive, which was not found today. "Service provider" means a provider of a postal or telecommunication service (s 2), terms defined in the Postal and Telecommunications Act [Chapter 12:05], not read today.

## Intelligence and national security access

There is no court in the authorisation chain for interception: the security services apply to the Minister (ss 5-6). Oversight is an annual summary of warrants submitted by the Minister to the Attorney-General, who may make recommendations (s 19), and an appeal to the Administrative Court by a person "aggrieved by a warrant" within one month of becoming aware of it (s 18).

## Secrecy, notice and transparency

No service provider or employee "may disclose any information which it obtained in compliance with this Act"; the penalty is a fine or up to five years' imprisonment (s 16). No duty to notify the affected person was found in Chapter 11:20 or in CPEA Part XXA. No provision on transparency reports was found.

## Compelled decryption and assistance

An authorised person may by written notice impose a "disclosure requirement" on any person believed to hold a key to protected information, in the interests of national security, to prevent or detect a serious offence, or in the interests of economic well-being (s 11(1)). The person must use the key to provide the information in intelligible form (s 11(4)). This notice is issued by the authorised person, without a court.

## Cross-border requests

Zimbabwe is not listed as a party or signatory to the Budapest Convention (Wikipedia list as of May 2026; coe.int refused access). No CLOUD Act agreement is listed by the US Department of Justice. The Cyber and Data Protection Act asserts jurisdiction over offences using or directed at systems in Zimbabwe (CPEA s 379D).

## What MineDefender must build

- Intake check: a CPEA s 379A(2) production order must come from a magistrate; a s 379A(4) preservation or traffic-data notice must be in writing from a police officer who holds a warrant (ask for the warrant); an interception warrant or directive comes from the Minister (Chapter 11:20 s 6).
- Preservation hold for up to seven days or as extended by a magistrate (s 379A(4)(a)).
- Per-request audit record and a delayed-notice queue; s 16 of Chapter 11:20 forbids telling the customer about Interception Act requests.
- Transparency counters kept internally; publication needs counsel's view on s 16.
- Because we hold metadata only, traffic-data notices are the most likely demand; minimising what the hosted copy holds reduces what can be produced.
- Flag: if Tier 0 were a "telecommunication service provider", ss 9 and 12 would require interception capability and storage of call-related information, conflicting with "we keep nothing unless you ask". Counsel must confirm scope before deploying an instance.
- Key disclosure (s 11): design so that MineDefender holds no customer keys.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Zimbabwe.** We hold only connection metadata. A magistrate can order us to produce data we control, and a police officer who holds a warrant can require us in writing to preserve data and to disclose traffic data. A government Minister, not a court, authorises interception and may issue directives to service providers. The law can forbid us to tell you about such a request.

**Your data in your home in Zimbabwe.** We hold nothing from your LocalDefender. Police generally need a warrant from a magistrate or justice to search your home and seize a device. They may search without one if you consent, on arrest, or if they reasonably believe a warrant would be granted and the delay would defeat the search. Authorities may also require a person who holds a key to protected information to disclose it.

## Open points and uncertainty

- The CPEA and Interception Act texts read are older consolidations; amendments other than those in Act 5 of 2021 were not checked against the current ZimLII versions (site refused access). Unverified.
- Whether a hosted web application is a "telecommunication service" under Chapter 12:05: unverified.
- Retention period in the regulator's directive and SIM registration rules: not found.
- Budapest status from a secondary source.
