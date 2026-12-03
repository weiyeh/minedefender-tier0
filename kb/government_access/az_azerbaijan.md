---
type: GovernmentAccessLaw
title: "Azerbaijan: government access to data"
description: "A court decision is the rule for searches and interception, but the investigator may act alone in urgent cases and report to the court within 24 hours; reported practice shows surveillance under a separate law without court authorisation."
jurisdiction: "Azerbaijan"
code: az
region: Europe
constitutional_home_protection: "limited (Art. 33: entry against the resident's will only in cases specified by law or court)"
constitutional_communications_secrecy: "limited (Art. 32(IV): may be restricted as specified by legislation; no court requirement)"
home_search_authority: "judge: Criminal Procedure Code, Arts. 177.3.1, 243.1"
home_search_warrantless_exceptions: "circumstances admitting no delay with precise information on evidence, a hiding offender, a corpse, or danger to life or health (CPC Art. 243.3), with notice to the court within 24 hours (Art. 443.2); permission or invitation of the owner (Art. 177.6)"
provider_content_authority: "judge: CPC Arts. 177.3.1, 243.1 (search or seizure in 'residential, service or industrial buildings')"
provider_metadata_authority: "unknown: not established for stored traffic data; interception needs a court decision as a rule (CPC Art. 259.1)"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "likely: the search and seizure rules cover service and industrial buildings generally (CPC Art. 177.3.1); telecom-specific law not read"
interception_authority: "mixed: court decision as a rule (CPC Arts. 177.3.5, 259.1); investigator alone in urgent cases of serious offences against the individual or the state (Art. 177.4.4)"
interception_capability_duty: "unknown (Law on Telecommunications not read)"
data_retention_mandate: "unknown"
intelligence_access_without_court: "yes: reported that the Law on Operational-Search Activities, Art. 10, has been used to intercept without court authorisation (European Court of Human Rights, Azer Ahmadov v. Azerbaijan, 22 July 2021, via search summary)"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown (not found in the text read)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2025 scores state surveillance 1 of 6 and provider data collection 1 of 6; Azer Ahmadov v. Azerbaijan (ECtHR 2021)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Azerbaijan_2016?lang=en", "https://cjad.nottingham.ac.uk/documents/implementations/pdf/Code_of_Criminal_Procedure_of_the_Azerbaijan_Republic.pdf", "https://cjad.nottingham.ac.uk/en/state/155/keyword/686/", "https://continent-online.com/Document/?doc_id=30420280", "https://freedomhouse.org/country/azerbaijan/freedom-net/2025", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, az, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Azerbaijan: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/az_azerbaijan.md).

## Plain summary

In Azerbaijan the procedure code says that searches, seizures and interception of communications are "as a rule" carried out on a court decision. The exceptions are wide: in urgent cases an investigator may search a building or intercept communications on his own decision and tell the court within 24 hours. The Constitution does not itself require a court for either the home or communications. Credible reports, including a judgment of the European Court of Human Rights, describe surveillance carried out under a separate law without a court's authorisation. We could read the procedure code only in an English translation of the original 2000 text. The biggest caveat is that the written safeguards are qualified and reported practice is weaker than the text.

## Constitutional protection of the home and of communications

Read in the English text on Constitute (as amended to 2016).

- Art. 32: personal inviolability and private life; gathering, storing or using information about a person's private life without consent is prohibited, and no one may be followed or recorded without their knowledge "except when such actions are prescribed by law" (III). The state guarantees secrecy of correspondence, telephone conversations and other communication; this "might be restricted, as specified by legislation, to prevent crime or to find out true facts when investigating criminal case" (IV). Entering electronic information resources to obtain information about a third party is prohibited except as provided by law (VI).
- Art. 33: "With the exception of cases specified by law or court no one is authorized to enter a residence against the will of the resident."

## Search and seizure in the home

Code of Criminal Procedure adopted 14 July 2000, read in an English translation of that date hosted by the University of Nottingham's Cooperation and Judicial Assistance Database. A Russian database table of contents stated to be current to 13 June 2025 shows Arts. 242-245 and 259 under the same titles; the current article text was not available.

- "As a rule, a court decision shall be required" to conduct by force examination, search or seizure in residential, service or industrial buildings (Art. 177.3.1). "As a rule, searches and seizures shall be conducted by decision of a court", on the investigator's reasoned request and the prosecutor's submissions (Art. 243.1).
- Urgency: in circumstances admitting no delay the investigator may search or seize without court permission only on precise information that evidence of an offence against a person or the state is concealed in a residential building, that an offender or escapee is hiding there, that there is a corpse, or that there is real danger to life or health (Art. 243.3).
- After acting without a court decision, the investigator informs the supervising court and the prosecutor within 24 hours and submits the material within 48 hours (Art. 443.2).
- No court decision is needed where the owner permits or invites the investigator (Art. 177.6).

## Access to data held by a service provider

No provision specific to computer data or service providers was found in the text read. A seizure at a company's premises falls under the same rule as a search of "service or industrial buildings" (Arts. 177.3.1, 243.1). A search summary of the Council of Europe's country profile says the code does not implement the Budapest Convention's procedural powers except for a partial production order (secondary, not opened).

## Interception and real-time collection

Interception of conversations by telephone and other devices and of information sent by communication media "shall as a rule be carried out on the basis of a court decision", for no longer than six months (Arts. 259.1, 259.2). The investigator may intercept without a court decision where evidence of serious or very serious offences against the individual or central government must be established without delay (Art. 177.4.4), subject to the 24-hour notice in Art. 443.2.

## Data retention duties

Not established.

## Intelligence and national security access

The Law on Operational-Search Activities was not read. A search summary of Azer Ahmadov v. Azerbaijan (European Court of Human Rights, 22 July 2021, application no. 3409/10) reports that domestic courts relied on Art. 10 of that law to allow interception of telephone conversations without court authorisation, on what the Court described as an overly broad basis.

## Secrecy, notice and transparency

Not established.

## Compelled decryption and assistance

Not found in the text read.

## Cross-border requests

Azerbaijan is a party to the Budapest Convention (secondary: Wikipedia list of parties). Second Additional Protocol status not confirmed. No CLOUD Act agreement was found.

## What MineDefender must build

- Intake that checks for a court decision (Arts. 177.3, 243.1) and, where the investigator acted on his own reasoned decision, records the claimed urgent ground (Art. 243.3) and whether the court was informed (Art. 443.2).
- Per-request audit record and transparency counters.
- A delayed-notice queue with no automatic release, because secrecy rules are not established.
- A deployment caution: operational-search access without a court is reported; minimise the hosted copy, hold no customer keys, and prefer Tier 1 for customers in Azerbaijan.
- Confirm telecom and hosting obligations (registration, retention, interception capability) with local counsel; none were read.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Azerbaijan.** If your data is stored on our servers in Azerbaijan, the authorities generally need a court decision to search our premises or seize records. In urgent cases an investigator may act without one and must inform the court within 24 hours. Security agencies are reported to have obtained communications without a court's authorisation under a separate law. We may not be able to tell you about a request.

**Your data in your home in Azerbaijan.** If you keep your data only on your own device at home, a search generally needs a court decision. An investigator may search without one in urgent cases listed in the law, such as precise information that evidence of a crime is hidden there or that someone's life is in danger, or with the owner's permission.

## Open points and uncertainty

- The procedure code was read in a 2000 translation; later amendments, including any rules on computer data, are unverified.
- Laws on operational-search activities, telecommunications, and national security: not read. The ECtHR judgment was not opened; its content comes from a search summary.
- Data retention, provider secrecy, notice, encryption: unknown.
- Second Additional Protocol status: unverified.
