---
type: GovernmentAccessLaw
title: "São Tomé and Príncipe: government access to data"
description: "Article 25 of the Constitution requires an order of the competent judicial authority to enter a home against the occupant's will and declares communications inviolable; the cybercrime and criminal procedure statutes governing demands on a service provider could not be read."
jurisdiction: "São Tomé and Príncipe"
code: st
region: Africa
constitutional_home_protection: "yes (Constitution 1975 as revised 2003, art. 25)"
constitutional_communications_secrecy: "yes (Constitution 1975 as revised 2003, art. 25(1); evidence rule in art. 40(6))"
home_search_authority: "judge: Constitution art. 25(2) (competent judicial authority); Code of Criminal Procedure not read"
home_search_warrantless_exceptions: "unknown (Code of Criminal Procedure not read)"
provider_content_authority: "unknown: Law 15/2017 on cybercrime not read"
provider_metadata_authority: "unknown: Law 15/2017 on cybercrime not read"
provider_subscriber_data_authority: "unknown: Law 15/2017 on cybercrime not read"
hosted_service_in_scope: "unclear: provider definition in Law 15/2017 not read"
interception_authority: "unknown: Code of Criminal Procedure and Law 15/2017 not read"
interception_capability_duty: "unknown: not read"
data_retention_mandate: "unknown (not read)"
intelligence_access_without_court: "unknown: Internal Security Law 16/2017 not read"
gag_order: "unknown: not read"
notice_to_person: "unknown"
compelled_decryption: "unknown (not read)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported (US State Department 2023 human rights report)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Sao_Tome_and_Principe_2003?lang=en", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/sao-tome-and-principe/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, st, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# São Tomé and Príncipe: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/st_sao-tome-and-principe.md).

## Plain summary

Only the constitutional layer could be read. The Constitution makes the home and the secrecy of correspondence and private communications inviolable, and says entry into a home against the occupant's will may only be ordered by the competent judicial authority in the cases and manner set by law. It also makes evidence obtained by abusive intrusion into the home, correspondence or telecommunications void. The country has a cybercrime law (Law 15/2017) and a criminal procedure code, which would set out who can order a hosting service to hand over data, but neither could be opened today. No departures from the written law were reported by the US State Department for 2023.

## Constitutional protection of the home and of communications

Constitution as revised by Law 1/2003 (Constitute Project text): art. 24, "Personal identity and the confidentiality of the intimacy of private and family life are inviolable." Art. 25(1): "The home and the secrecy of correspondence and of private means of communication are inviolable." Art. 25(2): "Entrance into the home of citizens against their will only may be ordered by competent judicial authority, in the cases and by the manner prescribed by the law." Art. 40(6): "All evidence obtained through torture, coercion or offense to the physical or moral integrity of the person, abusive intromission into private life, in the home, in correspondence or in telecommunications are null."

## Search and seizure in the home

The Code of Criminal Procedure was not read. Search results cite it inconsistently as Law 5/2010 and as Law 19/2009 (secondary); the correct citation, the authorising magistrate for a home search, the hours and any flagrante or consent exception are unverified. The constitutional rule requires an order of the competent judicial authority for entry against the occupant's will.

## Access to data held by a service provider

Not established. Law 15/2017 on cybercrime was published in the Diário da República no. 147 of 6 October 2017 (secondary, search summary) and is described there as aligned with the Budapest Convention; its procedural articles on preservation, production orders, search of computer data and the authorising authority were not read.

## Interception and real-time collection

Not established. Art. 25(1) of the Constitution declares private communications inviolable without stating an exception in its own text; the statutory conditions were not read.

## Data retention duties

Unknown.

## Intelligence and national security access

Unknown. The Internal Security Law (Law 16/2017) was not read.

## Secrecy, notice and transparency

Unknown.

## Compelled decryption and assistance

Unknown.

## Cross-border requests

São Tomé and Príncipe is listed as a party to the Budapest Convention (secondary: Wikipedia list as of May 2026); other search results treated ratification as still in progress in 2023-2024, so the date of accession is unverified. No US CLOUD Act agreement was found.

## What MineDefender must build

- An intake check that a demand carries an order of a judicial authority, as the Constitution requires for the home (art. 25(2)), and a refusal path for unsigned requests pending legal advice.
- A per-request audit record and transparency counters.
- A legal review of Law 15/2017, the Code of Criminal Procedure and the Internal Security Law before any deployment: who may order production of stored, traffic and subscriber data, whether a hosting service is a covered provider, and any retention, secrecy or decryption duty are unknown.
- The existing privacy-law note records Law 3/2016 on personal data protection; check there for any law-enforcement exemption.

## Draft privacy-terms wording (not reviewed by counsel)

No draft for "Your data on our servers in São Tomé and Príncipe": the law could not be established well enough. Missing are the procedural articles of Law 15/2017 on cybercrime and the Code of Criminal Procedure.

**Your data in your home in São Tomé and Príncipe.** The Constitution says your home and your private communications are inviolable. Entry into your home against your will may generally be ordered only by the competent judicial authority, in the cases and manner the law sets out, and evidence obtained by abusive intrusion into a home or communications is void.

## Open points and uncertainty

- Law 15/2017 on cybercrime: not read (mirror host had a certificate mismatch; Council of Europe profile returned 403) (unverified).
- Code of Criminal Procedure: citation and content unverified.
- Internal Security Law 16/2017 and telecommunications law: not read.
- Budapest accession date and Second Additional Protocol status unverified.
