---
type: GovernmentAccessLaw
title: "Moldova: government access to data"
description: "An investigative judge's authorisation protects the home and communications, with a 24-hour after-the-fact review in urgent cases; the current rules on provider data could not be read."
jurisdiction: "Moldova"
code: md
region: Europe
constitutional_home_protection: "yes (Art. 29)"
constitutional_communications_secrecy: "limited (Art. 30: derogation allowed by law; no court requirement in the text)"
home_search_authority: "judge: Criminal Procedure Code, Arts. 12(2), 125(3), 301(1)"
home_search_warrantless_exceptions: "flagrant crime and urgent cases on a reasoned order, with the investigative judge informed within 24 hours (CPC Arts. 12(2), 125(4), 301(2))"
provider_content_authority: "unknown: current special-investigative-measures articles not read; older text gave ordinary seizure to the investigative body (CPC Art. 126(3))"
provider_metadata_authority: "judge: CPC Art. 126(2) in the older text read ('information on telephone conversations'); current text not read"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: the seizure power reaches any holder of objects or documents (CPC Art. 126(1), older text); provider definitions in current law not read"
interception_authority: "judge: CPC Arts. 14(2), 301(1); Art. 135 in the older text (prosecutor in urgent cases, judge within 24 hours)"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown"
intelligence_access_without_court: "unknown"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Moldova_2024?lang=en", "https://base.spinform.ru/show_doc.fwx?rgn=3833", "https://sherloc.unodc.org/cld/uploads/res/document/mda/criminal-procedure-code_html/Criminal_Procedural_Code_ENG.pdf", "https://continent-online.com/Document/?doc_id=30397729", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, md, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Moldova: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/md_moldova.md).

## Plain summary

In Moldova a search of a home and any limit on the secrecy of communications generally need the authorisation of an investigative judge. In flagrant or urgent cases investigators may act first, and must put the matter before the judge within 24 hours. For records held by a company, the older text we could read lets investigators seize ordinary documents on their own order and requires a judge only for protected secrets and telephone information. We could not open the current official text of the procedure code beyond its first articles, so the rules on data held by providers, on retention and on secrecy are not established. The biggest caveat is therefore our own uncertainty: this note should not be relied on for the hosted copy.

## Constitutional protection of the home and of communications

Read in the English text on Constitute (as amended to 2024).

- Art. 29: "The domicile and place of residence shall be inviolable." Derogation by law is allowed to carry out an arrest warrant or court sentence, to forestall imminent danger to life, physical integrity or property, and to prevent the spread of an epidemic. Searches are ordered and carried out "only under the terms of law", and night searches are forbidden except for flagrant offences. The article does not itself require a judge.
- Art. 30: the state ensures the privacy of letters, telephone calls and other legal means of communication; the law may derogate in the interests of national security, economic welfare, public order and crime prevention.

## Search and seizure in the home

Criminal Procedure Code No. 122-XV of 2003. Two texts were read: (a) Arts. 12-15 in a Russian commercial database copy amended to Law No. 245 of 31 July 2023 (the rest is behind a login); (b) an English translation on UNODC SHERLOC whose latest amendment note is dated 2009. The official site refused automated access.

- Current text: searches and other actions in a home are carried out "on the basis of a judicial warrant, except in the cases provided by this code"; where an action is carried out without a warrant, the body must submit the materials to the court at once and no later than 24 hours afterwards (Art. 12(2)). Limiting the secrecy of correspondence and telephone conversations is allowed only on a judicial warrant (Art. 14(2)).
- Older text (2009): a search rests on a reasoned order of the investigative body and the authorisation of the investigative judge (Art. 125(3)); for a flagrant crime it may proceed on the order alone, and the judge receives the materials within 24 hours and rules on legality (Art. 125(4)-(5)). Art. 301(2) extends the exception to "urgent cases" on a prosecutor's reasoned order.
- Standard (older text): evidence substantiating "a reasonable assumption" that relevant items are at a place or with a person (Art. 125(1)).

## Access to data held by a service provider

- Older text: the investigative body may seize objects or documents where the evidence points precisely to the place and person holding them (Art. 126(1)); a judge's authorisation is needed for documents containing state, trade or banking secrets and for "information on telephone conversations" (Art. 126(2)); other seizures rest on the body's own reasoned ruling (Art. 126(3)).
- The code's current table of contents (a commercial database copy stated to be current to 11 June 2026) still lists Art. 125 (grounds for search), Art. 126 (grounds for seizure) and Art. 301, and a chapter on special investigative measures; the body of those articles was not available.
- Whether a hosting service is a "provider" for the special measures on computer and communications data is not established.

## Interception and real-time collection

Current text: only on a judicial warrant (Art. 14(2)). Older text: wiretapping on the authorisation of the investigative judge, based on a prosecutor's reasoned order, for serious crimes; in urgent cases the prosecutor may order it and must notify the judge within 24 hours, and the judge confirms or stops it within a further 24 hours (Art. 135(1)-(2)). The current special-investigative-measures articles were not read.

## Data retention duties

Not established.

## Intelligence and national security access

Not established: the laws on the Security and Intelligence Service and on special investigative activity were not read.

## Secrecy, notice and transparency

Not established. A copy of the search or seizure record must be given to the person concerned (older text, Art. 132 by its title).

## Compelled decryption and assistance

Not established.

## Cross-border requests

Moldova is a party to the Budapest Convention (secondary: Wikipedia list of parties). A web search summary of a Council of Europe committee report says Moldova adopted a law in August 2026 to ratify the Second Additional Protocol and planned to deposit its instrument (unverified at source). No CLOUD Act agreement was found. Moldova is an EU candidate, not a member.

## What MineDefender must build

- Before any deployment: obtain the current Criminal Procedure Code and electronic communications law from the official register and have local counsel confirm the provider rules; this note cannot support a deployment decision.
- Provisionally: intake that looks for the investigative judge's authorisation, or an urgent order followed by the judge's ruling within 24 hours (Arts. 12(2), 301(2)).
- Per-request audit record, transparency counters, customer notification by default and a delayed-notice queue, pending confirmation of secrecy rules.
- Hold no customer keys; minimise the hosted copy.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the current text of the Criminal Procedure Code on seizure of data from a company and on special investigative measures, the rules on provider secrecy and notice, and any data retention duty. The home-search position (judge's authorisation, with a 24-hour review after urgent action) is the only part confirmed in current text.

## Open points and uncertainty

- Everything cited as "older text" is from a translation last amended in 2009 and may have changed (unverified).
- Current provider-access, retention, interception-capability, intelligence, secrecy and decryption rules: unknown.
- Second Additional Protocol status: secondary summary only.
- No practice source was consulted.
