---
type: GovernmentAccessLaw
title: "Lithuania: government access to data"
description: "The Constitution makes the home and communications inviolable and requires a court decision to collect private-life information; a prosecutor with a pre-trial judge's consent can demand information from any company, including the hosted copy."
jurisdiction: "Lithuania"
code: lt
region: Europe
constitutional_home_protection: "yes (Constitution art. 24)"
constitutional_communications_secrecy: "yes (Constitution art. 22)"
home_search_authority: "judge: Code of Criminal Procedure arts. 145, 147 as referred to in art. 160-1 (pre-trial investigation judge; articles 145 and 147 themselves not read)"
home_search_warrantless_exceptions: "resident's consent; urgent cases by decision of a prosecutor or pre-trial investigation officer with a judge's approval within three days (CCP art. 160-1); Constitution art. 24 also allows entry under a procedure set by law to guarantee public order, apprehend a criminal or save life, health or property"
provider_content_authority: "mixed: CCP art. 155 (prosecutor's decision with consent of a pre-trial investigation judge; prosecutor alone in urgent cases, art. 160-1)"
provider_metadata_authority: "mixed: CCP art. 155 with judge's consent; retained traffic data are also supplied to designated institutions on enquiry under the Law on Electronic Communications art. 77 (2020 numbering)"
provider_subscriber_data_authority: "police: no prosecutor decision or judge consent needed for identification data, per Prosecutor General order I-383 of 31 December 2012 as described by the European Judicial Network (order itself not read)"
hosted_service_in_scope: "yes: CCP art. 155 reaches any public or private undertaking; the Law on Cyber Security art. 10 names digital information hosting service providers; retention and interception duties bind electronic communications providers only"
interception_authority: "judge: CCP art. 154 (order of a pre-trial investigation judge at the prosecutor's request; prosecutor alone in urgent cases, art. 160-1)"
interception_capability_duty: "yes: economic entities providing electronic communications networks and/or services (CCP art. 154(5))"
data_retention_mandate: "yes: 6 months (2 months for one location category), providers of public communications networks and services (Law on Electronic Communications arts. 65(2), 66(6) in the 2020 numbering; current numbering and status unverified)"
intelligence_access_without_court: "unknown: the intelligence and criminal intelligence acts could not be opened; reported that some intelligence methods need no prior court authorisation"
gag_order: "unknown: no secrecy provision was read"
notice_to_person: "required-after (CCP art. 161(1))"
compelled_decryption: "unknown (no provision read; refusal to give information to a prosecutor is fined under CCP arts. 155(2), 163)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: the Seimas Ombudsman found in 2020 that time limits for intelligence methods not needing court approval were unclear and partly set in classified government resolutions (LRT/BNS, 6 February 2020)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Lithuania_2022?lang=en", "https://www.ejn-crimjust.europa.eu/ejnupload/DynamicPages/LT%20electronic%20evidence%20fb.pdf", "https://www.lrt.lt/en/news-in-english/19/1140312/report-calls-for-tighter-oversight-of-lithuania-s-intelligence-agency", "https://www.lrt.lt/en/news-in-english/19/2627226/lithuanian-watchdog-raises-alarm-over-human-rights-as-spy-agency-defies-court-order", "https://www.liberties.eu/en/news/lithuania-mass-data-retention/12917"]
saved_text: []
tags: [government-access, lt, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Lithuania: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/lt_lithuania.md).

This is a working summary for engineering planning, not legal advice. Important limit: the Lithuanian official legislation sites (e-seimas.lrs.lt, e-tar.lt, lrs.lt, lrkt.lt, vsd.lt) refused every request from this machine today (HTTP 403). Only the Constitution was read in a full text. The Code of Criminal Procedure (CCP) and Law on Electronic Communications provisions below were read as English quotations in a European Judicial Network (EJN) "Fiches Belges on electronic evidence" paper for Lithuania dated June 2020. Their current wording and numbering were not confirmed. EU-level rules are in the [EU layer](eu_european-union.md).

## Plain summary

In Lithuania the Constitution protects the home and private communications and says information about private life may be collected only on a justified court decision. A prosecutor who has the consent of a pre-trial investigation judge can require any company, including us, to hand over information needed for a criminal investigation; in urgent cases the prosecutor can act first and get the judge's approval within three days. Police can ask for basic identification data without a judge. A home search generally needs a judge's order, with an urgent-case exception approved by a judge afterwards. The biggest caveat is that we could not read the current Lithuanian statutes, including the intelligence laws, so this note is less certain than the others.

## Constitutional protection of the home and of communications

Read in the English text on Constitute (primary, version "Lithuania 2022"):

- Art. 22: private life is inviolable; "Personal correspondence, telephone conversations, telegraph messages, and other communications shall be inviolable"; "Information concerning the private life of a person may be collected only upon a justified court decision and only according to the law."
- Art. 24: "The home of a human being shall be inviolable." Without the resident's consent, entry is permitted only "by a court decision or the procedure established by law when this is necessary to guarantee public order, apprehend a criminal, save the life, health, or property of a human being".

The Constitution has no separate personal data article in the text read. The Charter applies through the [EU layer](eu_european-union.md).

## Search and seizure in the home

- CCP art. 160-1(1), as quoted by the EJN: in urgent cases the measures in arts. 145, 147 and 160 may be applied "by a decision of the prosecutor or a pre-trial investigation officer", but an order of a pre-trial investigation judge approving the measure must be obtained within three days. If it is not, seized items are returned, data are destroyed and the results may not be used as evidence of guilt (art. 160-1(2)-(3)).
- From that cross-reference, search (art. 145) and seizure (art. 147) ordinarily rest on a pre-trial investigation judge's order. Arts. 145 and 147 themselves, and any rule specific to computers, were not read: unverified.

## Access to data held by a service provider

- Any company (EJN quotation of CCP art. 155): "A prosecutor who has taken a decision and has obtained the consent of a pre-trial investigation judge shall have the right to come to any state or municipal, public or private agency, undertaking or organisation and to request to be provided with access to the required documents or other required information", to copy it or obtain it in writing. A pre-trial investigation officer may do so on the prosecutor's assignment (art. 155(4)). Refusal can be fined (arts. 155(2), 163). In urgent cases the prosecutor decides alone, subject to a judge's approval within three days (art. 160-1). This covers a hosted service such as Tier 0, for content and metadata alike.
- Subscriber-type data: the EJN paper states that under Prosecutor General order I-383 of 31 December 2012 no prosecutor decision or judge's consent is needed for information tying a telephone number, e-mail address or terminal equipment to a person (secondary; order not read).
- Preservation and hosting providers: the Law on Cyber Security art. 10(4), as quoted by the EJN, lets the Police order a provider of public communications networks or services, a "digital information hosting service provider" and a digital service provider to preserve and provide information identifying the service used, times of use and the recipient of services, and, with a court ruling, to receive traffic flow data. The Cyber Security Law has since been recast for NIS 2; the current article was not read.
- Telecom data: electronic communications undertakings must give criminal intelligence bodies, pre-trial investigation institutions, prosecutors and courts the information needed to prevent, investigate and detect crimes, immediately, free of charge and electronically on enquiry (Law on Electronic Communications art. 77(1), 2020 numbering, EJN quotation).

## Interception and real-time collection

CCP art. 154 (EJN quotation): on an order of a pre-trial investigation judge at the prosecutor's request, an officer may wiretap conversations and "control, document and accumulate other information transmitted by electronic communications networks" for grave, serious or less serious crimes and listed minor ones; metadata-only control is allowed for a few more minor crimes (art. 154(3)). Maximum six months, extendable once by three months (art. 154(4)). "The economic entities providing electronic communications networks and/or services must provide conditions" for this (art. 154(5)). Providers must also designate security-cleared staff to handle such work (Law on Electronic Communications art. 34(14), 2020 numbering).

## Data retention duties

Providers of public communications networks and/or public electronic communications services must keep the traffic and location data listed in Annex 1 for six months from the communication (two months for one category of location data), and up to six months longer on the instruction of a criminal intelligence or intelligence body (Law on Electronic Communications arts. 65(2), 66(6), 77(3), 2020 numbering, EJN quotation). The Law was recast in 2021 and the present article numbers and periods were not confirmed. Human Rights Monitoring Institute, via Liberties (2017), reported that the six-month duty was kept after the CJEU rulings. No Lithuanian court decision striking it down was found. The duty is on electronic communications providers, not on a hosting service.

## Intelligence and national security access

The Law on Intelligence and the Law on Criminal Intelligence could not be opened. Reported only: LRT/BNS (6 February 2020) summarised a Seimas Ombudsman report finding that the State Security Department used some intelligence methods that "do not require prior authorisation from a court" and that time limits for them were set in classified government resolutions. LRT (29 July 2025) reported that the Intelligence Ombudsperson obtained an administrative court order against the State Security Department for information the Department refused to provide, and that amendments to the Intelligence Law were being prepared. Who authorises intelligence interception today is unverified.

## Secrecy, notice and transparency

- Notice: "A person who, without his knowledge, has been subject to at least one of the measures provided for in this Chapter must be notified thereof upon completion", as soon as possible without compromising the investigation (CCP art. 161(1), EJN quotation).
- Secrecy binding the provider: no provision read; unknown.
- Reporting: undertakings must have internal rules for handling requests and give the State Data Protection Inspectorate, on request, the number of requests, their legal basis and the answers (Law on Electronic Communications art. 77(2), 2020 numbering). Nothing on public transparency reports was found.

## Compelled decryption and assistance

No key-disclosure or decryption provision was read, and no encryption licensing rule was found. The general duty to give a prosecutor required information, backed by a fine (CCP arts. 155(2), 163), is the nearest rule located. Unknown.

## Cross-border requests

- Budapest Convention: the EJN paper says all Chapter III measures are available and names the 24/7 contact point in the Lithuanian Police; Lithuania is treated as a party (secondary; Council of Europe table not reachable).
- Second Additional Protocol: status not verified.
- No bilateral CLOUD Act agreement was found.
- Within the EU: European Investigation Order, executed by the regional prosecutor's office or the district court (EJN). e-Evidence Regulation (EU) 2023/1543: see the [EU layer](eu_european-union.md); national implementing rules not checked.

## What MineDefender must build

- Legal-process intake that checks a production request for a prosecutor's decision plus the consent of a pre-trial investigation judge, or the urgent route with a follow-up check that the judge's approval arrived within three days (CCP arts. 155, 160-1).
- If the approval does not arrive, a hold on any further disclosure and a note on the file, since the measure must stop (art. 160-1(2)).
- A separate, lower-threshold path for police identification-data requests, with counsel to confirm its present legal basis (order I-383; Law on Cyber Security art. 10).
- A preservation function that freezes a named customer's hosted copy on a police order, never deleting on our own initiative.
- A per-request audit record able to produce counts, legal bases and answers for the State Data Protection Inspectorate (Law on Electronic Communications art. 77(2), if it applies to us).
- Customer notification by default, with a delayed-notice queue until counsel confirms whether a secrecy duty applies; the authorities themselves must notify after the measure ends (CCP art. 161).
- No retention conflict found: the six-month duty binds electronic communications providers, not a hosting service. Confirm against the current Law before deploying.
- No interception-capability duty found for a hosting service (CCP art. 154(5) names electronic communications providers).
- Minimising the hosted copy reduces exposure, since art. 155 reaches whatever we hold.
- Before any Lithuanian instance goes live, have local counsel read the current CCP, Law on Electronic Communications, Law on Cyber Security, Law on Intelligence and Law on Criminal Intelligence.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the current text of CCP arts. 145, 147, 154, 155 and 160-1; the current Law on Electronic Communications and Law on Cyber Security; and the Law on Intelligence and Law on Criminal Intelligence (who may obtain data without a court, and whether we may tell the customer). What can be said safely today is only that the Constitution (arts. 22, 24) protects the home and communications and requires a justified court decision to collect private-life information.

## Open points and uncertainty

- All Lithuanian official legal databases returned HTTP 403 to this machine; every statutory statement except the Constitution comes from the EJN paper of June 2020 and may be out of date: unverified for 2026.
- CCP arts. 145 and 147 (search, seizure) were not read; the judge requirement is inferred from art. 160-1.
- The 2021 recast of the Law on Electronic Communications renumbered the retention and access articles; current numbers, periods and any court ruling are unverified.
- The intelligence acts, including any 2025-2026 amendments, were not read; authorisation and oversight (Intelligence Ombudsperson, courts) are unverified.
- Budapest Convention dates and Second Additional Protocol status are unverified.
- Secrecy duties, transparency reporting and compelled decryption: nothing found either way.
