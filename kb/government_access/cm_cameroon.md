---
type: GovernmentAccessLaw
title: "Cameroon: government access to data"
description: "The Constitution's preamble protects the home and correspondence; the State Counsel (prosecutor), an examining magistrate or a court issues search warrants, and a 2010 law lets criminal investigation officers intercept and obliges operators to keep connection data for ten years."
jurisdiction: "Cameroon"
code: cm
region: Africa
constitutional_home_protection: "yes (Constitution 1972 as amended 2008, Preamble: the home is inviolate)"
constitutional_communications_secrecy: "yes (Constitution, Preamble: privacy of all correspondence)"
home_search_authority: "mixed: Criminal Procedure Code 2005, ss. 12, 16, 93 (State Counsel, Examining Magistrate or trial court)"
home_search_warrantless_exceptions: "felony or misdemeanour committed flagrante delicto (CPC s. 93(1)); written consent after being told of the right to object (CPC s. 94)"
provider_content_authority: "mixed: Law 2010/012, s. 29(3) (order of a judicial authority for search or seizure of installations); s. 49 (criminal investigation officers may intercept)"
provider_metadata_authority: "mixed: Law 2010/012, ss. 25(2), 29(2) (accessible in the course of judicial inquiries)"
provider_subscriber_data_authority: "mixed: Law 2010/012, s. 35(3) (a judicial authority may request identification data)"
hosted_service_in_scope: "likely: ss. 29 and 34-35 cover operators of information systems and persons storing content supplied by users, not only telecom operators"
interception_authority: "mixed: CPC s. 92(3) (written authorisation of the State Counsel); Law 2010/012, s. 49 (criminal investigation officers, notwithstanding the CPC)"
interception_capability_duty: "unknown: none read; s. 50 requires clear text of intercepted enciphered data to be provided"
data_retention_mandate: "yes: 10 years, network operators, electronic communication service providers and operators of information systems (Law 2010/012, ss. 25(1), 29(1), 35(1))"
intelligence_access_without_court: "unknown: no intelligence statute read"
gag_order: "yes: provider personnel are bound to secrecy for any requests they receive (Law 2010/012, s. 51)"
notice_to_person: "unknown (search must take place in the occupant's presence, CPC s. 93(2); no notice rule for provider data found)"
compelled_decryption: "provider (Law 2010/012, ss. 50, 55, 58: cryptography service providers must hand over conversion conventions)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: police and gendarmes often entered homes without warrants; unconfirmed reports of monitoring of private online communications (US State Department 2023 human rights report)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Cameroon_2008?lang=en", "https://sherloc.unodc.org/cld/uploads/res/document/criminal-procedre-code_html/Cameroon_Criminal_Procedure_Code_2005.pdf", "https://cyrilla.org/api/files/15991648514031diqfe9663h.pdf", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/cameroon/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, cm, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Cameroon: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/cm_cameroon.md).

## Plain summary

Cameroon's Constitution says the home is inviolate and correspondence is private. A home search generally needs a search warrant, but the warrant can come from the State Counsel (the prosecutor) as well as from a magistrate or court, and none is needed when an offence is caught in the act or the occupant consents in writing. For data on our servers, the 2010 cybersecurity law makes connection and traffic data "accessible in the course of judicial inquiries" and lets criminal investigation officers intercept communications for offences under that law. The biggest caveat is a ten-year retention duty that reaches operators of information systems, together with reports that police often search without warrants.

## Constitutional protection of the home and of communications

Preamble of the Constitution (which art. 65 makes part of the Constitution; read in the Constitute Project text): "the home is inviolate. No search may be conducted except by virtue of the law" and "the privacy of all correspondence is inviolate. No interference may be allowed except by virtue of decisions emanating from the Judicial power". Home searches are thus left to statute; interference with correspondence requires a decision of the judicial power.

## Search and seizure in the home

Criminal Procedure Code, Law 2005/007 (English text read from the UNODC SHERLOC copy, which is incomplete after roughly s. 150): a search warrant is an order to a judicial police officer from "the State Counsel, an Examining Magistrate or a trial court" (s. 16; s. 12). Searches are carried out by judicial police officers holding a warrant, "However, he may act without a search warrant in cases of a felony or a misdemeanour committed flagrante delicto" (s. 93(1)). The occupant and two witnesses must be present (s. 93(2)). Without a warrant a search needs written consent given after the person is told of the right to object (s. 94). No search of a private house between 6 p.m. and 6 a.m. (s. 99). Breach of ss. 93-99 voids the search (s. 100). Law 2010/012 s. 53 extends searches to data and copies, and s. 54 applies the Code.

## Access to data held by a service provider

Law 2010/012 of 21 December 2010 on cybersecurity and cybercriminality (English text read): traffic data kept by network operators and electronic communication service providers "may be accessible in the course of judicial inquiries" (s. 25(2)); the same for operators of information systems (s. 29(2)), whose installations "may be subject to search or seizure, on the order of a judicial authority" (s. 29(3)). Hosting and access providers must give identification data when "a judicial authority" requests it (s. 35(3)). Criminal investigation officers and agents of the national ICT agency may enter professional premises (not private residences) and require production of professional documents (s. 52(3)). "Judicial authority" is not defined in the passages read; under the Code it would include the State Counsel. Sections 29 and 34-35 are not limited to licensed telecom operators.

## Interception and real-time collection

Code s. 92(3): for felonies and misdemeanours punishable with at least two years, the judicial police officer may intercept, record or transcribe telecommunications "on the written authorization of the State Counsel"; s. 245 (examining magistrate) was not in the copy read. Law 2010/012 s. 49: "Notwithstanding the provisions of the Criminal Procedure Code", for offences under that law criminal investigation officers "may intercept record or transcribe any electronic communication"; no authorising judge is named. This sits uneasily with the constitutional requirement of a judicial decision.

## Data retention duties

Ten years: traffic connection data, operators and electronic communication service providers (s. 25(1)); connection and traffic data, operators of information systems (s. 29(1)); identification data, access and hosting providers (s. 35(1)). No court ruling striking these down was found.

## Intelligence and national security access

No intelligence-service statute was read. Unknown.

## Secrecy, notice and transparency

Section 51: personnel of operators and service providers "shall be bound to secrecy for any requests they receive". No later-notice rule was found. Transparency reporting is not addressed.

## Compelled decryption and assistance

Section 50: where data is enciphered, "clear corresponding interceptions shall be provided". Section 55: the State Counsel, examining judge or court may require any qualified person to obtain the clear version. Section 58: providers of cryptographic services must hand over, at the request of criminal investigation officers or agency officials, the conventions allowing decryption. Licensing of cryptography was not checked.

## Cross-border requests

Cameroon is listed as a party to the Budapest Convention (secondary: Wikipedia list as of May 2026). No US CLOUD Act agreement was found. Section 57 provides for rogatory commissions nationally and internationally.

## What MineDefender must build

- An intake check for who signed: State Counsel, examining magistrate or court (Code ss. 12, 16; Law 2010/012 ss. 29(3), 35(3)), and a challenge path for unsigned police demands outside s. 49 and s. 52(3).
- A scope rule: only connection metadata and account identification exist; these are exactly the categories ss. 25, 29 and 35 target.
- A deployment decision on the ten-year retention duties in ss. 25, 29 and 35, which conflict directly with "we keep nothing unless you ask". This is a strong reason not to deploy an instance in Cameroon without local advice.
- A secrecy control: staff may not disclose requests (s. 51), so customer notice must go into a delayed-notice queue released only on legal advice.
- A per-request audit record and private transparency counters.
- A statement that we hold no customer keys, to limit ss. 50, 55 and 58 demands.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Cameroon.** Cameroonian law lets judicial authorities, which include prosecutors, obtain connection and identification data from operators and hosting providers, and lets criminal investigation officers intercept communications when investigating certain offences. Our staff are generally bound to keep such requests secret, so we may not be able to tell you. The law also tells operators to keep connection data for ten years.

**Your data in your home in Cameroon.** The Constitution protects your home. Officers generally need a search warrant from a prosecutor, an examining magistrate or a court, and may not search at night; they may search without a warrant when an offence is caught in the act or with your written consent. Reports say this rule is often not followed in practice.

## Open points and uncertainty

- Code s. 245 and later sections were not in the copy read (unverified).
- Definitions in Law 2010/012 (whether a foreign-run hosted service is an "operator of information systems") were not read closely; Law 2010/013 on electronic communications and any implementing decree were not read.
- Whether Law 2010/012 has been amended since 2010 was not confirmed.
- Budapest status rests on a secondary source.
