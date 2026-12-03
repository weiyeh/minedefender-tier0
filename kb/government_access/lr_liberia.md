---
type: GovernmentAccessLaw
title: "Liberia: government access to data"
description: "Articles 16 and 21(b) of the Constitution require a court order or a warrant on probable cause for interference with the home and correspondence; a magistrate or justice of the peace issues search warrants, and the statutory rules for compelling a service provider could not be established."
jurisdiction: "Liberia"
code: lr
region: Africa
constitutional_home_protection: "yes (Constitution 1986, arts. 16 and 21(b))"
constitutional_communications_secrecy: "yes (Constitution 1986, art. 16: correspondence, by order of a court of competent jurisdiction)"
home_search_authority: "judge: Criminal Procedure Law (Title 2, Liberian Code of Laws Revised), ss. 11.1, 11.3 (magistrate, justice of the peace or other judicial officer)"
home_search_warrantless_exceptions: "during the commission of a crime or in hot pursuit (Constitution art. 21(b))"
provider_content_authority: "unknown: Telecommunications Act 2007 and the reported Cybercrime Act 2025 not read; Constitution art. 16 requires a court order"
provider_metadata_authority: "unknown: Telecommunications Act 2007 and the reported Cybercrime Act 2025 not read"
provider_subscriber_data_authority: "unknown: Telecommunications Act 2007 and the reported Cybercrime Act 2025 not read"
hosted_service_in_scope: "unclear: no provider definition was read"
interception_authority: "unknown: no interception statute read; Constitution art. 16 requires a court order for interference with correspondence"
interception_capability_duty: "unknown: not read"
data_retention_mandate: "unknown (no statute read)"
intelligence_access_without_court: "unknown: National Security Agency legislation not read"
gag_order: "unknown: not read"
notice_to_person: "unknown (a search warrant must be shown on request and the officer must announce authority and purpose, Criminal Procedure Law s. 11.5(2))"
compelled_decryption: "unknown (not read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported (US State Department 2023 human rights report)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Liberia_1986?lang=en", "https://liblaw.org/wp-content/uploads/2022/10/Criminal-Procedure-Law.pdf", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/liberia/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, lr, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Liberia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/lr_liberia.md).

## Plain summary

Liberia's Constitution gives some of the strongest written protection in this region: interference with the home or correspondence needs an order of a court, and a search needs a warrant issued on probable cause and oath, except during the commission of a crime or in hot pursuit. The Criminal Procedure Law puts the issue of search warrants in the hands of magistrates and justices of the peace. What could not be established is the statute law on compelling a service provider: the Telecommunications Act 2007 and a Cybercrime Act reported as passed in 2025 were not read. Until they are, the hosted copy should be treated as reachable by a court warrant at least, with the provider-specific rules unknown.

## Constitutional protection of the home and of communications

Constitution of 1986 (Constitute Project text): art. 16, "No person shall be subjected to interference with his privacy of person, family, home or correspondence except by order of a court of competent jurisdiction." Art. 21(b): no person shall be subject to search or seizure "unless upon warrant lawfully issued upon probable cause supported by a solemn oath or affirmation, specifically identifying the person or place to be searched and stating the object of the search; provided, however, that a search or seizure shall be permissible without a search warrant where the arresting authorities act during the commission of a crime or in hot pursuit of a person who has committed a crime."

## Search and seizure in the home

Criminal Procedure Law, Title 2 of the Liberian Code of Laws Revised (text read from the liblaw.org copy), chapter 11: a search warrant "may be issued by a magistrate, justice of the peace, or any other judicial officer empowered to perform such function" (s. 11.1); it may cover stolen, illicit or contraband property and instruments of an offence (s. 11.2); it issues only on an affidavit or sworn complaint, where the officer is satisfied that grounds or probable cause exist, and must identify the property and the place (s. 11.3); a Circuit Court judge may act if the magistrate refuses (s. 11.4); it may be executed at any reasonable time, in daytime if practicable, after the officer announces authority and purpose and shows the warrant on request (s. 11.5). An aggrieved person may move for return of property and suppression of evidence (s. 11.10). No rule specific to computers or stored data was found in this chapter.

## Access to data held by a service provider

Not established from primary text. A Council of Europe profile, as summarised in search results (secondary, not opened), describes the Telecommunications Act 2007 as giving only limited procedural powers corresponding to production orders and search and seizure (its art. 79). A general search warrant under chapter 11 is framed around "property", and whether it reaches data held by a third party was not determined. Constitution art. 16 would require a court order for any interference with correspondence.

## Interception and real-time collection

No interception statute was read. Press reports summarised in search results (secondary) say a Cybercrime Act of 2025 passed the legislature with powers of search, seizure, preservation and interception under a court warrant, and that a warrantless-seizure clause was criticised during debate; whether it was signed and what the final text says is unverified.

## Data retention duties

None established. Not read.

## Intelligence and national security access

Not established. The National Security Agency's enabling legislation was not read.

## Secrecy, notice and transparency

Nothing established for provider measures. For a home search the officer must state authority and purpose and show the warrant on request (s. 11.5(2)).

## Compelled decryption and assistance

Nothing established.

## Cross-border requests

Liberia is not in the list of Budapest Convention parties (secondary: Wikipedia list as of May 2026). No US CLOUD Act agreement was found.

## What MineDefender must build

- An intake check that any demand is backed by a court order or a warrant issued on oath by a magistrate, justice of the peace or judge and naming the place and the things sought (Constitution arts. 16, 21(b); Criminal Procedure Law ss. 11.1, 11.3).
- A default of customer notification, since no gag provision was found, to be revisited once the Cybercrime Act text is read.
- A per-request audit record and transparency counters.
- A legal review before deployment covering the Telecommunications Act 2007 (licensing, assistance and any retention duty) and the 2025 Cybercrime Act, because those rules decide what can be demanded from the hosted copy.
- No retention duty has been identified, so "we keep nothing unless you ask" is not known to conflict with Liberian law; this is unconfirmed.

## Draft privacy-terms wording (not reviewed by counsel)

No draft for "Your data on our servers in Liberia": the law could not be established well enough. Missing are the Telecommunications Act 2007 provisions on disclosure and interception and the text and status of the Cybercrime Act reported in 2025.

**Your data in your home in Liberia.** The Constitution protects your home and correspondence. The authorities generally need a warrant, issued by a magistrate, justice of the peace or judge on sworn information showing probable cause, that names the place to be searched and what is sought. They may search without a warrant during the commission of a crime or in hot pursuit of a suspect.

## Open points and uncertainty

- Telecommunications Act 2007: not read (unverified).
- Cybercrime Act 2025: enactment status and text unverified; press reports only.
- The Criminal Procedure Law copy read is the revised code text; later amendments were not checked.
- Intelligence and national security legislation not read.
- Budapest status rests on a secondary source.
