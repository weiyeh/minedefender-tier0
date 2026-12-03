---
type: GovernmentAccessLaw
title: "Morocco: government access to data"
description: "The 2011 Constitution makes the home inviolable and says only the courts may authorise access to private communications; the Code of Criminal Procedure (amended by Law 03-23 in force since December 2025) governs searches and judge-ordered interception, and its current text could not be read."
jurisdiction: "Morocco"
code: ma
region: MENA
constitutional_home_protection: "yes (Constitution 2011, Art. 24)"
constitutional_communications_secrecy: "yes (Constitution 2011, Art. 24)"
home_search_authority: "mixed: judicial police officer in flagrante delicto, otherwise under judicial direction (Code de procédure pénale, Law 22-01, Arts. 59, 60, 62, per Council of Europe profile; current text not read)"
home_search_warrantless_exceptions: "flagrant crime or délit (Art. 59, secondary); other exceptions unknown"
provider_content_authority: "judge: 'only justice can authorize' access to the content of private communications (Constitution Art. 24); investigating judge under Code de procédure pénale Art. 108 (secondary)"
provider_metadata_authority: "unknown: no production-order provision identified (Council of Europe profile, 2023)"
provider_subscriber_data_authority: "mixed: identification data may be obtained from telecom operators for an authorised interception (Code de procédure pénale Art. 114, secondary)"
hosted_service_in_scope: "unclear: the provisions found bind operators of public telecommunications networks and services under Law 24-96; general search and seizure rules reach any holder of evidence"
interception_authority: "judge: investigating judge; the King's prosecutor general on order of the first president of the Court of Appeal (Code de procédure pénale Art. 108, secondary)"
interception_capability_duty: "unknown: Law 24-96 Art. 10 obliges public network operators to meet national defence, public security and judicial requirements (secondary)"
data_retention_mandate: "unknown (no statutory retention duty identified; operator licence terms not read)"
intelligence_access_without_court: "unknown: no statute read; surveillance without legal process is reported"
gag_order: "yes: enquiry and investigation are secret and all who take part are bound by professional secrecy (Code de procédure pénale Art. 15, secondary)"
notice_to_person: "unknown (no provision found)"
compelled_decryption: "unknown (cryptography subject to prior authorisation under Law 53-05 Art. 13, per Freedom House)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: entry into homes without judicial authorisation and monitoring of communications without legal process (US State Department 2023); spyware use (Freedom House 2024)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Morocco_2011?lang=en", "http://web.archive.org/web/2id_/https://rm.coe.int/morocco-en-v2/1680aef826", "http://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/morocco/", "https://freedomhouse.org/country/morocco/freedom-net/2024", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, ma, mena]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Morocco: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ma_morocco.md).

## Plain summary

Morocco's Constitution says the home is inviolable and that only the courts can authorise access to the content of private communications. Searches of homes and interception of communications are governed by the Code of Criminal Procedure, which was substantially amended by Law 03-23, in force since December 2025. We could read the Constitution but not the current Code, so the detail below comes from a Council of Europe profile dated November 2023 and may be out of date. Under that description, interception is ordered in writing by an investigating judge, or at a prosecutor's request by a senior judge. The biggest caveat is practice: credible reports describe entry into homes and monitoring of communications without legal process.

## Constitutional protection of the home and of communications

- Constitution of 2011, Art. 24 (read in English translation): "Any person has the right to the protection of their private life. The domicile is inviolable. Searches may only intervene in the conditions and the forms provided by the law."
- Same article: "Private communications, under whatever form that may be, are secret. Only justice can authorize, under the conditions and following the forms provided by the law, the access to their content, their total or partial divulgation or their summons".
- The home clause refers to the law and does not itself require a judge; the communications clause does require judicial authorisation for content.

## Search and seizure in the home

- Law No. 22-01 on criminal procedure (2002), as described in the Council of Europe legislative profile of 20 November 2023 (secondary; the Code itself was not read).
- Art. 59 (quoted in the profile): where proof may be obtained by seizing papers, documents or other objects held by persons who may have taken part in the offence, "the criminal investigation officer shall immediately go to the home of these persons to carry out a search under the conditions set out in articles 60 and 62".
- Art. 60 sets the general search procedure, applicable to all offences. Art. 57 obliges the judicial police officer to preserve evidence that may disappear.
- The profile reports no rule specific to computer searches; the general search and seizure rules are applied to stored data.
- Law No. 03-23 amending and supplementing Law 22-01 was published in Bulletin Officiel No. 7437 of 8 September 2025 and entered into force three months later, according to press reports returned by a web search (not opened as primary text). Its effect on Arts. 57 to 62 and 79 is not verified.

## Access to data held by a service provider

- The Council of Europe profile states that Moroccan law has no production order as such: "the Moroccan legislator has not obliged the service provider to disclose the data, nor has it insisted on the procedure for rapid data retention" (secondary, 2023).
- Code de procédure pénale Art. 114 (quoted in the profile): information and documents needed to identify the communication to be intercepted "may be obtained from any operator of a general network or telecommunications services provided for in law no. 24.96". This is tied to interception and to operators under the telecommunications law.
- Law No. 24-96 on post and telecommunications, Art. 10 (per the profile): operators of public networks must meet the requirements of national defence, public security and the prerogatives of the judicial authority.
- For a hosting service that is not a telecom operator, the route found is ordinary search and seizure of the servers and requisition under the Code. No text was found that expressly names hosting providers.

## Interception and real-time collection

- Code de procédure pénale Art. 108 (per the profile): the investigating judge may, where the needs of the investigation require, "order in writing the interception of telephone calls and any communication made by remote means of communication, to record them and to take copies or seize them"; the King's prosecutor general may obtain the measure through the first president of the Court of Appeal for a limited list of offences. Arts. 108 to 116 form the interception chapter.
- Press reports of December 2025, seen only as search summaries, say the 2025 reform extended Art. 108 to communications made with digital technologies and lets the prosecutor general order immediate interception in urgent cases. Unverified.

## Data retention duties

- No statutory traffic-data retention duty was identified in the sources read. Freedom House (2024) reports mandatory SIM registration under a 2014 decision of the telecom regulator ANRT.
- Retention terms in operator licences were not read. Field value: unknown.

## Intelligence and national security access

- No intelligence statute was read. Freedom House notes "the lack of transparent oversight over the intelligence services".
- The US State Department (2023) reports that authorities "monitored, without legal process, personal movement and private communications, including email, text messages, and other private digital communications".

## Secrecy, notice and transparency

- Code de procédure pénale Art. 15 (quoted in the profile): "the procedure during the investigation and trial is secret. All persons involved in these proceedings are bound by professional secrecy".
- No provision on notifying the person afterwards, and none on transparency reports, was found.

## Compelled decryption and assistance

- No key-disclosure duty was found.
- Freedom House (2024, secondary): Art. 13 of Law 53-05 of 2007 subjects the "import, export, supply, operation or use of means or cryptographic services" to prior authorisation, and a 2015 decree moved that authority to the military-run General Directorate for the Security of Information Systems (DGSSI). Whether Law 53-05 has since been replaced was not verified.

## Cross-border requests

- Morocco is listed as a Party to the Budapest Convention on the Council of Europe list (archived snapshot of 14 August 2026). Signature or ratification of the Second Additional Protocol was not confirmed today.
- No CLOUD Act executive agreement with the United States: none is listed for this country on the US Department of Justice CLOUD Act resources page (opened 2026-11-19).
- Transfers of personal data abroad, including to foreign authorities, fall under Arts. 43-44 of Law 09-08; see the privacy law note.

## What MineDefender must build

- Legal-process intake that requires a written judicial order for any demand touching communications content or interception, and records the issuing judge (Constitution Art. 24; Code de procédure pénale Art. 108, secondary).
- A procedure for searches and seizures at the data centre by judicial police, with a request to see the authority relied on (Arts. 59, 60, 62, secondary).
- A sealed audit record per request and a delayed-notice queue, since those who take part in an investigation are bound by secrecy (Art. 15, secondary).
- Internal transparency counters; publication subject to counsel's view on Art. 15.
- A check with counsel on whether offering the service with encryption needs a prior authorisation or declaration to DGSSI (Law 53-05 Art. 13, per Freedom House).
- No retention duty conflicting with "we keep nothing unless you ask" was found, but this is unverified; confirm before deployment.
- Keeping only metadata and no customer keys limits what a seizure can yield.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the current text of the Code of Criminal Procedure after Law 03-23 (who may authorise a home search and when, who may order a provider to hand over stored records, any duty of secrecy or notice), and confirmation of whether any data retention duty applies to a hosting service. What can be said safely is only that the Constitution protects the home and the secrecy of communications, and that only a court may authorise access to the content of private communications (Art. 24).

## Open points and uncertainty

- Unverified: every Code de procédure pénale article number and content, taken from the Council of Europe profile of November 2023, against the text in force after Law 03-23.
- Unverified: the preliminary-enquiry consent rule and night-time limits for searches (not in the sources read).
- Unverified: retention duties, the current cryptography regime, and the cybersecurity law.
- The official Adala portal returned a web application page rather than the Code; no primary copy was obtained.
- This note is research, not legal advice.
