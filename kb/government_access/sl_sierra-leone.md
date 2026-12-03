---
type: GovernmentAccessLaw
title: "Sierra Leone: government access to data"
description: "Section 22 of the Constitution protects the home and communications; a judge, magistrate or justice of the peace issues home search warrants and a High Court judge issues warrants and orders against service providers under the Cyber Security and Crime Act 2021."
jurisdiction: "Sierra Leone"
code: sl
region: Africa
constitutional_home_protection: "yes (Constitution 1991, s. 22(1), limited by s. 22(2))"
constitutional_communications_secrecy: "yes (Constitution 1991, s. 22(1), limited by s. 22(2))"
home_search_authority: "judge: Criminal Procedure Act 1965, s. 30 (Judge, Magistrate or Justice of the Peace); Cyber Security and Crime Act 2021, s. 10 (Judge of the High Court)"
home_search_warrantless_exceptions: "consent (Constitution s. 22(1)); other statutory exceptions not read"
provider_content_authority: "judge: Cyber Security and Crime Act 2021, ss. 10, 12(1)(a), 15 (Judge of the High Court)"
provider_metadata_authority: "mixed: s. 14 (High Court judge, real-time traffic data); s. 13(2) (enforcement officer's written notice for traffic data sufficient to identify providers and path)"
provider_subscriber_data_authority: "judge: Cyber Security and Crime Act 2021, s. 12(1)(b) (Judge of the High Court)"
hosted_service_in_scope: "yes: service provider includes any entity that processes or stores computer data for users, and s. 12 reaches providers based abroad offering services in Sierra Leone"
interception_authority: "judge: Cyber Security and Crime Act 2021, s. 15 (Judge of the High Court, felonies, up to 30 days)"
interception_capability_duty: "unknown: s. 14 addresses a provider 'with the capacity' to collect; no build duty read"
data_retention_mandate: "no (none found in the Cyber Security and Crime Act 2021; telecom licence rules not read)"
intelligence_access_without_court: "unknown: national security legislation not read"
gag_order: "yes: a High Court judge may order the provider to keep the order or warrant confidential (ss. 12(2), 14, 15)"
notice_to_person: "not-required (no notice provision found)"
compelled_decryption: "unknown (s. 10(2) warrant gives access to information from encrypted data; exact duty not read in full)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported: the government largely respected the prohibitions (US State Department 2023 human rights report)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Sierra_Leone_2022?lang=en", "https://mocti.gov.sl/wp-content/uploads/2024/09/Cyber-Crime-Act-2021.pdf", "https://www.policinglaw.info/assets/downloads/1965_Criminal_Procedure_Act.pdf", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/sierra-leone/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, sl, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Sierra Leone: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/sl_sierra-leone.md).

## Plain summary

Sierra Leone's Constitution protects a person against search of property, entry on premises and interference with communications without consent, but permits laws that allow these for defence, public safety, public order and similar aims. A home search generally needs a warrant from a judge, magistrate or justice of the peace. For the copy on our servers, the Cyber Security and Crime Act 2021 puts almost every power in the hands of a High Court judge: search of stored data, production orders, real-time traffic collection and interception. The main exception is that an enforcement officer can, by written notice and without a court, require preservation of data for up to 30 days and disclosure of enough traffic data to trace a communication. Courts may order us to keep an order confidential.

## Constitutional protection of the home and of communications

Constitution of 1991, s. 22(1) (Constitute Project text): "Except with his own consent, no person shall be subjected to the search of his person or his property or the entry by others on his premises, or interference with his correspondence, telephone conversations and telegraphic and electronic communications." Section 22(2) saves laws reasonably required in the interest of defence, public safety, public order, public morality, public health and for other listed purposes, unless shown not to be reasonably justifiable in a democratic society. The Constitution does not itself require a judge's order.

## Search and seizure in the home

Criminal Procedure Act 1965 (text read from the policinglaw.info copy), s. 30(1): any Judge, Magistrate or Justice of the Peace satisfied by information on oath of reasonable ground to believe that something connected with an offence is in a building or place may issue a warrant authorising a constable to enter and search; warrants are ordinarily executed between 5 a.m. and 10 p.m. (s. 30(5)). Whether this Act is still the law in force is uncertain (see open points).

Cyber Security and Crime Act 2021 (primary text read), s. 10: on application by an enforcement officer to "a Judge of the High Court", showing reasonable grounds that a computer system or data may be required as evidence of a specifically identified offence, the judge may issue a warrant to access, seize or secure it. Section 9(3) leaves Criminal Procedure Act powers intact.

## Access to data held by a service provider

Section 12(1): a Judge of the High Court may order (a) a person in possession or control of specified stored data to produce it, or (b) "a service provider in possession or control of specified subscriber information relating to services offered (i) in Sierra Leone; or (ii) based outside Sierra Leone but, offering its services in Sierra Leone". Section 13: an enforcement officer may by written notice require expeditious preservation for up to 30 days (extendable by a judge) and may require disclosure of "sufficient traffic data about the communication to identify (a) the service providers; and (b) the path". "Service provider" means an entity giving users the means to communicate by computer system "including any other entity that processes or stores computer data on behalf of that entity or its users" (s. 1). A hosted service is in scope.

## Interception and real-time collection

Section 14: a High Court judge may order a service provider "with the capacity to monitor, collect and record" to collect traffic data in real time. Section 15: for a felony, a High Court judge may order a provider to collect or record content data in real time, or to assist, for no longer than absolutely necessary and at most 30 days per order.

## Data retention duties

No general retention duty was found in the 2021 Act. Telecommunications licence conditions were not read.

## Intelligence and national security access

Not established. The National Security and Central Intelligence Act was not read.

## Secrecy, notice and transparency

A judge may require the person or provider "to keep such order or warrant confidential" (s. 12(2)); similar wording appears in ss. 14 and 15. Section 16 protects a provider from liability for disclosures made in compliance with the Act. No later-notice rule was found.

## Compelled decryption and assistance

A s. 10 warrant authorises access to information obtained from encrypted data in or available to the system; the paragraph was read only in part, so whether a named person can be ordered to give a password is unverified.

## Cross-border requests

Sierra Leone is listed as a party to the Budapest Convention (secondary: Wikipedia list as of May 2026). No US CLOUD Act agreement was found. Sections 22-29 cover mutual assistance, expedited preservation for foreign states and trans-border access to data.

## What MineDefender must build

- An intake check that a production order, real-time order or warrant is signed by a Judge of the High Court (ss. 10, 12, 14, 15), and that a bare officer's notice is limited to preservation and trace-level traffic data (s. 13).
- A preservation function that freezes named records for 30 days or the extended period, deleting nothing.
- A scope rule: we hold metadata only, so ss. 12-14 are the realistic exposure; there is no content for s. 15.
- A delayed-notice queue for orders carrying a confidentiality direction; notify the customer otherwise.
- A per-request audit record and transparency counters.
- Awareness that s. 12(1)(b)(ii) reaches providers based abroad that offer services in Sierra Leone, so hosting elsewhere does not avoid the Act.
- No retention duty was found, so "we keep nothing unless you ask" appears compatible; confirm against telecom rules.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Sierra Leone.** Investigators generally need an order from a High Court judge to make us hand over account details or stored records, or to collect connection data as it happens. An officer may, without a court, require us to preserve records for up to 30 days and to disclose limited traffic data needed to trace a communication. A judge may order us to keep a request confidential.

**Your data in your home in Sierra Leone.** The Constitution protects your home from entry and search without your consent. The police generally need a warrant from a judge, magistrate or justice of the peace, or from a High Court judge for a computer search. The Constitution allows laws to make exceptions for public safety and similar reasons.

## Open points and uncertainty

- A newer Criminal Procedure Act (reported as 2024) may have replaced the 1965 Act; this could not be confirmed online today (unverified), so the home-search rules may be out of date.
- Warrantless search powers in other statutes, intelligence legislation and telecom licence retention rules were not read.
- The decryption paragraph of s. 10(2) was read only in part.
- Budapest status rests on a secondary source.
