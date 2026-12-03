---
type: GovernmentAccessLaw
title: "South Africa: government access to data"
description: "Section 14 of the Constitution protects home and communications; a magistrate or judge must generally authorise both a home search and an order to a company to disclose stored data, with urgency and consent exceptions."
jurisdiction: "South Africa"
code: za
region: Africa
constitutional_home_protection: "yes (Constitution 1996, s 14(a)-(c), limited only under s 36)"
constitutional_communications_secrecy: "yes (Constitution 1996, s 14(d))"
home_search_authority: "judge: magistrate or justice, Criminal Procedure Act 51 of 1977 s 21; magistrate or High Court judge, Cybercrimes Act 19 of 2020 s 29"
home_search_warrantless_exceptions: "consent (CPA s 22(a); written consent, Cybercrimes Act s 31); urgency where delay would defeat the search (CPA s 22(b), s 25(3); Cybercrimes Act s 32); on arrest (CPA s 23; Cybercrimes Act s 33)"
provider_content_authority: "judge: magistrate or High Court judge, search warrant or disclosure of data direction, Cybercrimes Act ss 29, 44; content in transit only by designated judge, RICA s 16"
provider_metadata_authority: "judge: High Court judge, regional magistrate or magistrate, RICA s 19 (archived); designated judge, RICA s 17 (real-time); Cybercrimes Act s 44"
provider_subscriber_data_authority: "judge: on prosecutor's request, CPA s 205 subpoena; Cybercrimes Act s 44 disclosure of data direction"
hosted_service_in_scope: "yes: Cybercrimes Act ss 34, 41, 42, 44 reach any 'person' in control of data, not only licensed providers; RICA duties attach to 'telecommunication service providers' including internet service providers widely defined"
interception_authority: "judge: designated judge, RICA 70 of 2002 s 16; emergency interception by law enforcement officer, ss 7-8"
interception_capability_duty: "yes: telecommunication service providers, RICA s 30(1)(a), at own cost s 30(4)"
data_retention_mandate: "yes: 3 to 5 years as fixed by directive, telecommunication service providers (RICA s 30(1)(b), s 30(2)(a)(iii))"
intelligence_access_without_court: "no: intelligence services must apply to the designated judge under RICA; Constitutional Court held in 2021 that bulk interception had no legal basis"
gag_order: "yes: RICA s 42 and Cybercrimes Act s 39 forbid disclosing that a direction exists"
notice_to_person: "required-after (reading-in ordered by the Constitutional Court in AmaBhungane [2021] ZACC 3, interception directions only; amending statute not confirmed in force)"
compelled_decryption: "provider (RICA ss 21, 29 decryption key holder; Cybercrimes Act s 34 technical assistance by any person other than the suspect)"
budapest_convention: signatory
cloud_act_agreement: no
practice_gap: "reported: Constitutional Court found unlawful bulk interception and abuse of RICA against journalists (AmaBhungane, 2021)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/South_Africa_2012?lang=en", "https://www.justice.gov.za/legislation/acts/1977-051.pdf", "https://www.justice.gov.za/legislation/acts/2002-070.pdf", "https://www.gov.za/sites/default/files/gcis_document/202106/44651gon324.pdf", "https://www.concourt.org.za/index.php/judgement/383-amabhungane-centre-for-investigative-journalism-npc-and-another-v-minister-of-justice-and-correctional-services-and-others-minister-of-police-v-amabhungane-centre-for-investigative-journalism-npc-and-othe", "https://freedomhouse.org/country/south-africa/freedom-net/2025", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, za, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# South Africa: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/za_south-africa.md).

## Plain summary

South Africa's Constitution protects the home, property and communications from search, seizure and interception. To get the hosted copy from MineDefender, the police generally need a search warrant or a "disclosure of data direction" from a magistrate or judge, but a designated police official can first order us to preserve data for 21 days without a court. To get data from a customer's home the police generally need a warrant from a magistrate, but may search without one with consent, on arrest, or where they reasonably believe a warrant would be granted and delay would defeat the search. We can be forbidden to tell the customer. This note is research, not legal advice.

## Constitutional protection of the home and of communications

Section 14 of the Constitution of 1996 (read in the Constitute Project text) gives everyone the right to privacy, including the right not to have "their person or home searched", "their property searched", "their possessions seized" or "the privacy of their communications infringed". The section itself does not mention a judge; warrant requirements come from statute and case law. Rights may be limited only by a law of general application that is reasonable and justifiable (s 36). Section 35(5) requires exclusion of evidence obtained in violation of the Bill of Rights where admission would render the trial unfair.

## Search and seizure in the home

Criminal Procedure Act 51 of 1977 (CPA; consolidated text on justice.gov.za, read today): articles may be seized "only by virtue of a search warrant" issued by a magistrate or justice on information on oath showing reasonable grounds (s 21(1)). A police official may search without a warrant if the person consents (s 22(a)) or if the official reasonably believes a warrant would be issued and "the delay in obtaining such warrant would defeat the object of the search" (s 22(b)); see also s 23 (search on arrest) and s 25(3). Section 26 bars entry to a private dwelling to interview a witness without the occupier's consent.

Cybercrimes Act 19 of 2020 (Gazette 44651, read today) adds a computer-specific regime: data, computers and storage media are "articles" that may be searched for, accessed or seized only under a warrant from a magistrate or High Court judge (s 29), with exceptions for written consent (s 31), urgency (s 32) and arrest (s 33). Under ss 32 and 33 the police may seize a device without a warrant but need a warrant to access the data on it, unless urgency or exceptional circumstances make an application not reasonably possible.

## Access to data held by a service provider

- Preservation: a specifically designated police official may issue an "expedited preservation of data direction" to any person or electronic communications service provider, effective for 21 days (Cybercrimes Act s 41); a magistrate or judge may issue a preservation of evidence direction for up to 90 days (s 42).
- Disclosure: a magistrate or High Court judge may issue a "disclosure of data direction" addressed to a "person, electronic communications service provider or financial institution" on a police application under oath (s 44). Because the Act reaches any "person", a hosting service such as Tier 0 is in scope whether or not it is licensed.
- Traffic data under RICA (Regulation of Interception of Communications and Provision of Communication-related Information Act 70 of 2002, consolidated text read today): providers may not hand over communication-related information without a direction (s 12). Archived information needs a direction from a High Court judge, regional magistrate or magistrate (s 19); real-time information needs the designated judge (s 17).
- Subpoena: on the request of a Director of Public Prosecutions, a judge or magistrate may require any person likely to give material information to attend for examination (CPA s 205), a route s 15 of RICA preserves for non-ongoing communication-related information.

## Interception and real-time collection

Interception of content requires an interception direction from a "designated judge", a retired judge designated by the Minister of Justice (RICA s 1, s 16), on reasonable grounds that a serious offence or a threat to public health, safety or national security exists (s 16(5)). Law enforcement officers may intercept without a direction to prevent serious bodily harm or to locate a person in an emergency (ss 7, 8). Telecommunication service providers, a term that includes an "internet service provider" defined as anyone providing "access to, or any other service related to, the Internet", must provide a service "which has the capability to be intercepted" (s 30(1)(a)) at their own cost (s 30(4)).

## Data retention duties

RICA s 30(1)(b) obliges telecommunication service providers to store communication-related information for the period fixed by ministerial directive, "not less than three years and not more than five years" (s 30(2)(a)(iii)). The directives are issued when a licence is granted under the Electronic Communications Act, so the duty in practice attaches to licensed operators; whether an unlicensed hosted application is caught was not confirmed. Sections 39 and 40 require customer identity records (SIM registration). The Constitutional Court did not strike down retention in AmaBhungane.

## Intelligence and national security access

Intelligence services apply to the same designated judge under RICA. In AmaBhungane Centre for Investigative Journalism v Minister of Justice [2021] ZACC 3 (Constitutional Court summary page; secondary for the detail), the Court declared RICA unconstitutional for lacking post-surveillance notification, independence safeguards for the designated judge, safeguards in ex parte applications, rules on handling of data, and protection for lawyers and journalists, and held that bulk interception by the National Communications Centre had no basis in law. The consolidated RICA text notes that the General Intelligence Laws Amendment Act 37 of 2024 amends RICA from a date to be proclaimed. Freedom House (Freedom on the Net 2025) reports that this Act was signed in March 2025 and requires intelligence services to obtain a judge's approval before bulk interception; its commencement was not confirmed today.

## Secrecy, notice and transparency

RICA s 42 forbids providers and their employees to disclose that a direction was issued or that information was provided. Cybercrimes Act s 39 makes it an offence (up to three years) to disclose information obtained in performing duties under Chapters 4 and 5, save as authorised by law. The Constitutional Court read in a duty to notify the subject of an interception direction after it ends, subject to judicial deferral. No provision was found that requires notice to the subject of a Cybercrimes Act disclosure direction or that addresses transparency reports.

## Compelled decryption and assistance

A designated judge may issue a decryption direction to a "decryption key holder", who must disclose the key or provide decryption assistance (RICA ss 21, 29). Under the Cybercrimes Act s 34 a provider or person "other than the person who is suspected", in control of data or a system subject to an authorised search, must give "technical assistance" and other reasonably necessary assistance (offence: up to two years). No licensing of encryption was confirmed today.

## Cross-border requests

South Africa signed the Budapest Convention on 23 November 2001 and has not ratified it (Wikipedia list as of May 2026; the Council of Europe site blocked automated access). No CLOUD Act agreement is listed by the US Department of Justice. Cybercrimes Act Chapter 5 (ss 46 onward) provides for mutual assistance, and s 39(1)(e) permits disclosure to a competent foreign authority.

## What MineDefender must build

- Legal-process intake that checks the instrument: a s 29 warrant or s 44 direction must be signed by a magistrate or High Court judge; an RICA s 19 direction by a judge or magistrate; a s 41 preservation direction by a designated police official in the prescribed form.
- A preservation hold that freezes named records for 21 days (s 41) or up to 90 days (s 42) without disclosing them; this never conflicts with the owner rule because it only prevents deletion.
- A per-request audit record, and a delayed-notice queue: customer notice is withheld while RICA s 42 or Cybercrimes Act s 39 applies.
- Transparency counters by instrument type, published only as aggregate numbers pending counsel's view on s 42.
- Technical-assistance capability limited to what we hold (Cybercrimes Act s 34); with customer-held keys we can only hand over ciphertext and metadata.
- Counsel must confirm whether Tier 0 is a "telecommunication service provider" under RICA s 30; if so, the 3 to 5 year storage and interception-capability duties would conflict with "we keep nothing unless you ask".
- The 72-hour offence reporting and preservation duty in Cybercrimes Act s 54 applies to electronic communications service providers and financial institutions; confirm whether we fall within the definition.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in South Africa.** We hold only connection metadata. South African police can generally obtain it from us only with a warrant or direction issued by a magistrate or judge under the Cybercrimes Act, the Criminal Procedure Act or RICA. A designated police official can order us to preserve data for a short time without a court. The law can forbid us to tell you about a request; where it allows, we will tell you.

**Your data in your home in South Africa.** We hold nothing from your LocalDefender. The police generally need a warrant from a magistrate to search your home or seize and access your device. They may act without a warrant if you consent, on arrest, or if they reasonably believe a warrant would be granted and the delay would defeat the search.

## Open points and uncertainty

- The RICA Amendment Bill [B28-2023] (post-surveillance notification, designated and review judges): passed by Parliament; a July 2025 Constitutional Court judgment ([2025] ZACC 12, seen only in a search summary) indicates the President had not yet assented. Current status unverified.
- Whether a hosted web application is a "telecommunication service provider" under RICA s 30: unverified.
- Commencement of all Cybercrimes Act sections (ss 38-44 and 54 were not all brought into force in December 2021): unverified today.
- Budapest status taken from a secondary source because coe.int refused access.
- Encryption/cryptography provider registration under the Electronic Communications and Transactions Act 25 of 2002: not read today, unverified.
