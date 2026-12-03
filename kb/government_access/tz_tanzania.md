---
type: GovernmentAccessLaw
title: "Tanzania: government access to data"
description: "Article 16 of the Constitution protects residence and private communications, but the Cybercrimes Act 2015 lets a police officer in charge of a station order disclosure of stored, traffic and content data without a court."
jurisdiction: "Tanzania"
code: tz
region: Africa
constitutional_home_protection: "limited (Constitution 1977, Art. 16(1), subject to procedures laid down by law under Art. 16(2))"
constitutional_communications_secrecy: "limited (Constitution 1977, Art. 16(1)-(2))"
home_search_authority: "mixed: court search warrant (Criminal Procedure Act, Cap. 20, Part II, ss. 38-40); police officer in charge of a station in urgent cases (s. 38(1)); for computers a police order under Cybercrimes Act 2015 s. 31"
home_search_warrantless_exceptions: "urgency where delay would result in removal or destruction of the thing or endanger life or property (CPA s. 38(1)), reported to a magistrate afterwards (s. 38(2)); emergencies (s. 42, heading read); terrorism cases (reported, US State Department)"
provider_content_authority: "police: Cybercrimes Act 2015 ss. 32(1), 35 (officer in charge of a police station or equivalent rank); court only if the order cannot be executed (ss. 32(3), 36)"
provider_metadata_authority: "police: Cybercrimes Act 2015 s. 34 (traffic data)"
provider_subscriber_data_authority: "mixed: police order under s. 32(1); court order under s. 32(3)(b)"
hosted_service_in_scope: "yes: orders run against 'any person in possession of such data' (ss. 32, 34); 'service provider' means anyone making information system services available to third parties and 'hosting provider' is defined (s. 3)"
interception_authority: "police: Cybercrimes Act 2015 s. 35 (collection of content data by police order); telecom interception rules of the Electronic and Postal Communications Act not read"
interception_capability_duty: "unknown: Electronic and Postal Communications Act and its regulations not read"
data_retention_mandate: "unknown (Electronic and Postal Communications Act and regulations not read)"
intelligence_access_without_court: "unknown: Tanzania Intelligence and Security Service Act 1996 s. 15 gives a general power to investigate; no warrant procedure found in the sections read"
gag_order: "unknown: court applications are heard ex parte and in camera (Cybercrimes Act s. 38); no express provider secrecy clause read"
notice_to_person: "not-required (none found in Cybercrimes Act ss. 31-38)"
compelled_decryption: "unknown (data must be produced in legible form, Cybercrimes Act s. 32(4); no express key duty read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: US State Department 2023 human rights report says the government did not consistently respect warrant requirements and was widely believed to monitor telephones and correspondence"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Tanzania_2005?lang=en", "https://web.archive.org/web/2025id_/https://tanzlii.org/akn/tz/act/2015/14", "https://web.archive.org/web/2024id_/https://tanzlii.org/akn/tz/act/1985/9/eng@2019-11-30", "https://web.archive.org/web/2025id_/https://tanzlii.org/akn/tz/act/1996/15", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/tanzania/", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: []
tags: [government-access, tz, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Tanzania: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/tz_tanzania.md).

## Plain summary

Tanzania's Constitution says everyone is entitled to respect for their residence and private communications, but leaves the procedures for encroaching on that right to ordinary law. Under the Cybercrimes Act 2015, a police officer in charge of a police station can order any person holding data to disclose it, including traffic data and the content of communications, without going to a court first. A court becomes involved only if the order meets resistance or a forensic tool is to be used. A home search normally needs a warrant, but the officer in charge of a police station may authorise a search in urgent cases and report to a magistrate afterwards. For a hosted instance this means the legal barrier to obtaining our copy is low.

## Constitutional protection of the home and of communications

Constitution of the United Republic of Tanzania 1977, Art. 16(1) (read in the Constitute Project text): every person is entitled to "respect and protection of his residence and private communications". Art. 16(2) requires the state to lay down "legal procedures regarding the circumstances, manner and extent to which the right to privacy, security of his person, his property and residence may be encroached upon". The Constitution does not itself require a judge's order. Zanzibar has its own constitution and some separate legislation, not researched here.

## Search and seizure in the home

Criminal Procedure Act (Cap. 20), TanzLII text via the Internet Archive (version dated 30 November 2019; later amendments not checked):

- s. 38(1): where a "police officer in charge of a police station" is satisfied there are reasonable grounds and that "any delay would result in the removal or destruction of that thing or would endanger life or property", he may search or issue a written authority to search.
- s. 38(2): the issue of the authority, its grounds and the result must be reported to a magistrate as soon as practicable; s. 38(3) requires a receipt for things seized.
- s. 40: a search warrant is executed between sunrise and sunset unless the court permits otherwise. The provisions on issue of warrants by a court were not read in full.
- Cybercrimes Act 2015 s. 31 (primary): a police officer in charge of a police station, or a law enforcement officer of similar rank, may "issue an order authorizing a law enforcement officer to enter into any premise and search or seize a device or computer system", secure the data and extend the search to another system. The search must follow the general search laws (s. 31(2)) and a list of seized items must be given (s. 31(3)).

## Access to data held by a service provider

Cybercrimes Act 2015 (primary):

- s. 32(1): a police officer in charge of a police station or an officer of similar rank "may issue an order to any person in possession of such data compelling him to disclose such data". If that fails, the officer may apply to court for an order against a person or against "a service provider offering its services" for subscriber information (s. 32(3)).
- s. 33: the same officer may order preservation for up to 14 days; the court may extend.
- s. 34: the same officer may order disclosure, collection or recording of traffic data for a specified communication and period.
- s. 36: a court order is needed where disclosure or preservation "can not be done without the use of force or due to resistance".
- "Law enforcement officer" includes police of the rank of Assistant Inspector and above, members of the Tanzania Intelligence Service, prosecutors and officers of the communications regulator (s. 3).

Connection metadata held by Tier 0 is squarely "traffic data" as defined in s. 34(2). The data protection law's exemptions are in the [privacy law note](../privacy_law/tz_tanzania.md).

## Interception and real-time collection

Cybercrimes Act s. 35 (primary): the same police officer may issue an order to "collect, record, permit or assist the relevant authority to collect or record content data associated with specified communications". Section 37 requires a court order for use of a "forensic tool"; applications are heard "exparte and in camera" (s. 38). Interception rules for licensed telecom operators under the Electronic and Postal Communications Act 2010 could not be retrieved today.

## Data retention duties

Not established. The Electronic and Postal Communications Act and its regulations (SIM registration, any record-keeping duties of licensees) were not read. Nothing in the Cybercrimes Act sections read imposes a standing retention duty; Part V limits provider liability and states there is no general monitoring obligation (s. 39, heading and opening words read).

## Intelligence and national security access

Tanzania Intelligence and Security Service Act 1996 s. 15 (primary): the Service may "investigate any person or body of persons" it reasonably considers a risk to state security. No judicial warrant procedure was found in the sections read (ss. 5, 14-16). Members of the Service are also "law enforcement officers" under the Cybercrimes Act and can therefore act under its police-order powers. No oversight body was identified.

## Secrecy, notice and transparency

No duty to notify the person concerned was found in Cybercrimes Act ss. 31-38. No express prohibition on a provider telling its customer was found in those sections either; court applications are secret by s. 38. Treat disclosure of an order as legally uncertain.

## Compelled decryption and assistance

A person ordered to disclose must produce the data "in a form in which it is legible and can be taken away" (s. 32(4)), and a person may be ordered to permit and assist collection (ss. 34(1)(b), 35(a)). No express duty to surrender keys was found. Encryption licensing rules were not researched.

## Cross-border requests

Tanzania does not appear among the Parties, signatories or invited states on the Council of Europe Budapest Convention page (snapshot of 14 August 2026). No CLOUD Act agreement was found. Data localisation or transfer rules are in the privacy law note.

## What MineDefender must build

- Intake that checks the rank and office of the issuing officer: an order under ss. 32-35 is valid only from a police officer in charge of a police station or a law enforcement officer of similar rank; record name, rank, station and the section relied on.
- A policy decision, taken before any deployment, on whether to require a court order (s. 36) before disclosure; refusal is "resistance" that sends the officer to court, but the consequences of refusing a s. 32(1) order were not established.
- Preservation hold for 14 days or the court-extended period (s. 33); never a deletion.
- Per-request audit record and transparency counters by section.
- Customer notification: no statutory bar found, but uncertain; hold in a review queue pending counsel.
- Keep the hosted copy minimal: because traffic data can be demanded by police order alone (s. 34), the only strong protection for a customer in Tanzania is Tier 1.
- Licensing or registration under the Electronic and Postal Communications Act: unresolved; check before deployment.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Tanzania.** We hold only connection metadata, never content. Under the Cybercrimes Act a senior police officer, such as the officer in charge of a police station, can order us to preserve or disclose that data without first obtaining a court order; a court is generally involved only if the order is resisted. Intelligence officers have the same powers. We will tell you about a demand where the law allows, but we cannot promise that it always will.

**Your data in your home in Tanzania.** If you use LocalDefender we hold nothing. The Constitution protects your residence and private communications, subject to procedures set by law. A search of your home generally needs a warrant, but the officer in charge of a police station may authorise a search of premises or of a computer in urgent cases and report to a magistrate afterwards.

## Open points and uncertainty

- Electronic and Postal Communications Act 2010 and regulations (interception, SIM registration, retention, licensing): not retrievable today; all related fields are unknown.
- Prevention of Terrorism Act 2002: not read; the warrantless search power is taken from the US State Department report.
- Criminal Procedure Act read in a 2019 version; the revised edition and later amendments are unchecked.
- Penalty for ignoring a police disclosure order, and any gag rule: unverified.
- No web search was run for 2024-2026 amendments to the Cybercrimes Act; currency is unverified.
- This note is research, not legal advice.
