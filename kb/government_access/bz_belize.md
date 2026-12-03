---
type: GovernmentAccessLaw
title: "Belize: government access to data"
description: "Constitution ss. 9 and 14 protect against arbitrary search and interference with home and correspondence; the Supreme Court issues production, storage, preservation, search and interception orders against service providers, and a judge can order disclosure of encryption keys."
jurisdiction: "Belize"
code: bz
region: Americas
constitutional_home_protection: "limited (Constitution s. 9, subject to laws making 'reasonable provision' in the public interest; s. 14)"
constitutional_communications_secrecy: "limited (Constitution s. 14, same exceptions as s. 9(2))"
home_search_authority: "judge: Cybercrime Act (Cap. 106:01) ss. 21-22 for computer evidence (Supreme Court); general search-warrant statutes not read"
home_search_warrantless_exceptions: "consent (Constitution s. 9(1)); other statutory exceptions unknown"
provider_content_authority: "judge: Cybercrime Act ss. 21-22, 26 (Supreme Court, on application of the Director of Public Prosecutions or Head of Prosecution Branch)"
provider_metadata_authority: "judge: Cybercrime Act ss. 19-20 (Storage Direction), 26 (Production Order), 27 (Expedited Preservation Order)"
provider_subscriber_data_authority: "judge: Cybercrime Act ss. 20, 26"
hosted_service_in_scope: "yes: 'service provider' includes 'any public or private entity that processes or stores computer data on behalf of a communication service or users of the service' (Cybercrime Act s. 2)"
interception_authority: "judge: Interception of Communications Act (Cap. 229:01) ss. 5-6 (Supreme Court judge in chambers, on application by the DPP or the Director of the Financial Intelligence Unit)"
interception_capability_duty: "yes: providers of a service by means of a public or private communication network must facilitate installation of interception equipment or software (Interception of Communications Act s. 18)"
data_retention_mandate: "no (no general mandate found; a court Storage Direction can require a named provider to keep traffic data and subscriber information, Cybercrime Act s. 20)"
intelligence_access_without_court: "unknown: interception for national security also goes through a judge under s. 6; no separate intelligence statute was read"
gag_order: "yes: everyone privy to a direction, warrant or disclosure order must keep its existence and contents confidential (Interception of Communications Act s. 19); Cybercrime Act s. 30"
notice_to_person: "unknown (none found)"
compelled_decryption: "both (Interception of Communications Act s. 14: a judge may order any person believed to hold a key to protected information or traffic data to disclose)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Belize_2011?lang=en", "https://www.puc.bz/wp-content/uploads/2022/01/Cap-229.01-Interception-of-Communications-Act-not-in-force.pdf", "https://agm.gov.bz/uploads/laws/63976d192f056_CAP_106.01_Cybercrime_Act.pdf", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: [docs/government_access/bz/bz_interception-of-communications-act-cap-229-01_en.pdf, docs/government_access/bz/bz_cybercrime-act-cap-106-01_en.pdf]
tags: [government-access, bz, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Belize: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/bz_belize.md).

## Plain summary

In Belize the Constitution protects people against search of their property and entry on their premises without consent, and against arbitrary interference with their home and correspondence, but it allows laws that make reasonable provision for public safety, public order and similar interests. Under the Cybercrime Act the Supreme Court can order a service provider, which expressly includes an entity that stores data for users, to produce data, to keep storing traffic and subscriber data, or to preserve data for up to ninety days and longer. Interception needs a direction from a Supreme Court judge. A judge can also order a person who holds a key or password to disclose it. Providers must keep these orders confidential. The biggest caveat is that we did not read the general search-warrant statutes, so the rules for an ordinary police search of a home are not confirmed.

## Constitutional protection of the home and of communications

Section 9(1): "Except with his own consent, a person shall not be subjected to the search of his person or his property or the entry by others on his premises." Section 9(2) saves any law that "makes reasonable provision ... required in the interests of defence, public safety, public order, public morality, public health", for protecting the rights of others, for tax and public-property inspections, and for enforcing civil court orders. Section 14(1): no "arbitrary or unlawful interference with his privacy, family, home or correspondence"; s. 14(2) applies the s. 9(2) exceptions (Constitute text, constitution as amended to 2011, read today). The Constitution does not itself require a judge's warrant.

## Search and seizure in the home

Cybercrime Act, Cap. 106:01, Revised Edition 2020 (Attorney General's Ministry copy, read today): the Director of Public Prosecutions or the Head of the Prosecution Branch applies ex parte to the Court, defined as "the Supreme Court acting in its criminal jurisdiction", for a Search and Seizure Warrant (s. 21); the Court issues it where there are reasonable grounds to believe that obtaining the information is necessary in the interest of national security, public order, public safety or public health, among other grounds (s. 22). The general search-warrant powers of magistrates and police under other statutes were not read.

## Access to data held by a service provider

- "Service provider" means an entity that gives users "the ability to communicate by means of a computer system" or one "that processes or stores computer data on behalf of a communication service or users of the service" (s. 2). A hosting service is covered.
- Production Order: ex parte application by the DPP or Head of Prosecution Branch to the Supreme Court, supported by an affidavit of the investigating officer stating the offence, the facts and why other procedures failed or are unsuitable (s. 26).
- Storage Direction: the Court directs a named service provider to "keep stored, at any place in Belize accurate records of the traffic data and subscriber information of any person", a computer system, or communications in transmission (ss. 19-20, 22). Records of the application are sealed.
- Expedited Preservation Order: a Judge, on application by the DPP or a police officer of the rank of Superintendent or above, may order a person in possession of computer data or traffic data to preserve it for up to ninety days, extendable up to one year (s. 27).

## Interception and real-time collection

Interception of Communications Act, Cap. 229:01, Revised Edition 2020 (copy on the Public Utilities Commission site, read today): an authorised officer (the Commissioner of Police and listed others) asks the DPP or the Director of the Financial Intelligence Unit to apply ex parte to a Judge of the Supreme Court in chambers (s. 5); the direction issues where there are reasonable grounds to believe it is necessary in the interests of national security, public order, public safety or public health (s. 6). A provider of "a service by means of a public or private communication network" must facilitate "the installation of any equipment or software necessary" and give technical information; failure is an offence with a fine of 25,000 to 50,000 dollars or up to three years' imprisonment (s. 18).

## Data retention duties

No general retention mandate was found. Retention arises only under a court Storage Direction against a named provider (Cybercrime Act s. 20).

## Intelligence and national security access

National security is one of the grounds on which a judge may issue an interception direction or a storage direction; no power to obtain data without a court order was found in the two Acts. No intelligence service statute was read.

## Secrecy, notice and transparency

Every person privy to an interception direction, entry warrant or disclosure order must keep confidential its existence and contents (Interception of Communications Act s. 19). The Cybercrime Act has an offence of disclosing confidential information (s. 30, heading read). No notice to the affected person was found.

## Compelled decryption and assistance

Interception of Communications Act s. 14: where an authorised officer has lawfully obtained protected information and has reasonable grounds to believe "a key to protected information or traffic data is in the possession of any persons", the DPP or FIU Director may apply to a Judge for "a disclosure order requiring the person whom he believes to have possession of the key to provide disclosure". "Key" includes a code or password. This applies to providers and individuals alike.

## Cross-border requests

Belize does not appear on the Council of Europe list of Parties, signatories or invited states to the Budapest Convention (archived list of 14 August 2026). No CLOUD Act agreement was found.

## What MineDefender must build

- Intake check that any order is from the Supreme Court and was applied for by the DPP, the Head of Prosecution Branch, the FIU Director or (for preservation) a Superintendent or above (Cybercrime Act ss. 21, 26, 27; Interception of Communications Act s. 5).
- A Storage Direction workflow: on a court direction we must keep stored in Belize the traffic and subscriber data of the named person (s. 20). It is targeted and court-ordered, so it does not conflict with the owner rule, but it must override a customer's deletion request for the named records while the direction lasts; counsel should confirm.
- A preservation workflow for ninety days up to one year (s. 27).
- A strict confidentiality hold and delayed-notice queue (Interception of Communications Act s. 19; Cybercrime Act s. 30).
- Key handling: we can be ordered to disclose any key we hold (s. 14); keeping customer keys out of the hosted tier limits this.
- Per-request audit record; transparency counters only if counsel confirms aggregate figures do not breach s. 19.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Belize.** If you use our hosted service in Belize, the authorities can generally obtain your records from us only with an order of the Supreme Court. The court can order us to produce your connection records, to keep storing them, or to preserve them, and a judge can order us to hand over any password or key that we hold. The law requires us to keep such orders confidential, so we may be unable to tell you.

**Your data in your home in Belize.** The Constitution protects you against search of your property and entry on your premises without your consent, except under laws that make reasonable provision for purposes such as public safety and public order. A search for computer evidence under the Cybercrime Act needs a warrant from the Supreme Court. A judge can order a person who holds a password or key to disclose it.

## Open points and uncertainty

- Commencement of the Interception of Communications Act: the copy read is labelled "not in force" in its file name; a search result reports a Commencement Order, S.I. 137 of 2023, gazetted 30 November 2023, which could not be downloaded. Whether and when the Act is in force is unverified.
- Not read: the general search-warrant statutes (Indictable Procedure Act, Summary Jurisdiction (Procedure) Act, Police Act); Cybercrime Act ss. 23-25 and 28-30 in full; any amendments after the 2020 revised edition.
- No practice source was opened; "none-reported" means none was looked up.
