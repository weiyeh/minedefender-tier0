---
type: GovernmentAccessLaw
title: "Timor-Leste: government access to data"
description: "The Constitution requires a judge's written order to enter a home and protects correspondence; searches, seizures and interception need a judge, with a prosecutor-ordered exception for terrorism and organised crime."
jurisdiction: "Timor-Leste"
code: tl
region: Asia-Pacific
constitutional_home_protection: "yes (Constitution Art. 37(2)-(3): written order of a competent judicial authority; no entry at night against the person's will)"
constitutional_communications_secrecy: "yes (Art. 37(1); Art. 38 protection of personal data; Art. 36 privacy)"
home_search_authority: "judge: Criminal Procedure Code (Decree-Law 13/2005) Art. 169(1)"
home_search_warrantless_exceptions: "written consent (Art. 171); Public Prosecution Service order for terrorism, violent or highly organised crime with imminent danger to life, validated by a judge (Decree-Law 4/2005 Art. 4)"
provider_content_authority: "judge: Criminal Procedure Code Arts. 172(1), 177, 180 (seizure and interception by judicial decision)"
provider_metadata_authority: "unknown: no specific rule found; seizure of evidence needs a judge's order (Art. 172(1))"
provider_subscriber_data_authority: "unknown: no specific rule found"
hosted_service_in_scope: "unclear: no provider-specific access law was found; the general seizure rule applies to any holder of evidence"
interception_authority: "judge: Criminal Procedure Code Arts. 177, 180"
interception_capability_duty: "unknown: telecommunications legislation not read"
data_retention_mandate: "yes: 5 years of user identification data, telecommunication operators (Government Decree 9/2008 Art. 6, per UNODC fiche; not read)"
intelligence_access_without_court: "unknown: intelligence legislation not read"
gag_order: "unknown: none found"
notice_to_person: "required-after (search: a copy of the judge's order is handed to the person at the time, Art. 169(5)); nothing found for interception"
compelled_decryption: "unknown (none found)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/East_Timor_2002?lang=en", "https://cjad.nottingham.ac.uk/documents/implementations/pdf/TimorLesteCriminalProcedureCode.pdf", "https://lpr.adb.org/sites/default/files/resource/%5Bnid%5D/timor-leste-special-regimes-within-the-criminal-procedure-framework-for-cases-of-terrorism-violent-or-highly-organized-crime-english.pdf", "https://sherloc.unodc.org/cld/uploads/pdf/El%20Evidence%20Hub/Electronic_Evidence_Fiche_as_of_15_May_2023_TIMOR-LESTE.pdf", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, tl, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Timor-Leste: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/tl_timor-leste.md).

## Plain summary

Timor-Leste's Constitution says a home may not be entered against the occupant's will except on the written order of a judicial authority, and never at night unless life is in danger. The criminal procedure code requires a judge's order for searches, seizures and interception of communications. In cases of terrorism or violent or highly organised crime, the Public Prosecution Service may order a home search itself, but a judge must validate it at once. No law specific to demands on online service providers was found, so a demand for the hosted copy would fall under the general rule that seizing evidence needs a judge's order. The caveat is that the texts read date from 2005 and later laws were not checked.

## Constitutional protection of the home and of communications

Constitution of 2002 (primary, English text):

- Art. 36: right to honour and privacy of personal and family life.
- Art. 37(1): "The domicile, the correspondence and the privacy of and other means of communication are inviolable, except in cases provided for by law as a result of criminal proceedings."
- Art. 37(2): "Any person's home shall not be entered against their will, except under the written order of a competent judicial authority and in the cases and manner prescribed by law."
- Art. 37(3): entry at night against the person's will "is expressly prohibited, except in case of serious threat to life or physical integrity of somebody inside the home".
- Art. 38: protection of personal data.
- Art. 34 (criminal guarantees): evidence obtained by "wrongful interference with private life, the domicile, correspondence or other forms of communication" is of no effect.

## Search and seizure in the home

Criminal Procedure Code, approved by Decree-Law 13/2005 (primary: Portuguese text published by the Court of Appeal; later amendments not checked):

- Art. 169(1): "Salvo disposição em contrário, as buscas e revistas devem ser autorizadas por despacho do juiz" (searches must be authorised by a judge's order). Art. 169(5): a copy of the order is handed to the person concerned when the search is carried out.
- Art. 169(6): in urgency, police may carry out searches of the person ("revistas") without prior authorisation, reporting immediately; the text does not extend this to premises.
- Art. 170: a search of an inhabited house only between 06:00 and 20:00.
- Art. 171: the judge's order is not needed where the person consents in writing.
- Art. 172(1)-(2): seizure of objects needs a judge's order; in urgency police may seize first and must report immediately to the judge for validation.
- Decree-Law 4/2005 on special regimes (primary: English translation), Art. 4: the Public Prosecution Service "may also order home searches in case of terrorism or violent or highly organized crime" where there is well-grounded evidence of an imminent crime endangering life; the search "shall be immediately communicated to the competent judge ... with a view to its validation, on pain of the home search being considered null and void".
- No article specific to computers or stored data was found.

## Access to data held by a service provider

No statute addressed to service providers (production or preservation orders, categories of content, traffic or subscriber data) was found. Under the general rule, taking evidence from any holder is a seizure that "deve ser autorizada por despacho do juiz" (Art. 172(1)). The UNODC electronic evidence fiche for Timor-Leste describes preservation and access through the Prosecutor General's Office under the mutual assistance law, Law 15/2011 (secondary). Whether a cybercrime law has since introduced production orders is unverified.

## Interception and real-time collection

Criminal Procedure Code Art. 177(1) (primary): interception and recording of telephone conversations or communications "só podem ser ordenadas ou autorizadas por decisão judicial", for offences punishable by more than three years' imprisonment and a short list of offences committed by telephone. Art. 177(3): non-compliance makes the result ineffective as evidence. Art. 178: the recording goes to the judge, who orders irrelevant material destroyed. Art. 180 extends these rules to communications "transmitidas por qualquer outro meio técnico diverso do telefone". No capability duty on providers was found.

## Data retention duties

Per the UNODC fiche (secondary; the decree was not read): "Article 6 of Government Decree No. 9/2008 regulates the provision of telecommunication services" and requires the operator to keep "for a minimum period of five years, counted from the date of conclusion of the contract, the user identification elements" (name, residence, card number, time and duration of calls). This is addressed to telecommunication operators; nothing found applies it to a hosting service.

## Intelligence and national security access

Not established. Legislation on the intelligence service was not read.

## Secrecy, notice and transparency

A person whose home is searched receives a copy of the judge's order (Art. 169(5)) and signs the record. Nothing was found on gag orders to providers, on notice after interception, or on transparency reports.

## Compelled decryption and assistance

Nothing found.

## Cross-border requests

Timor-Leste appears in the list of non-member states that have ratified the Budapest Convention (secondary: Wikipedia list as of May 2026; the Council of Europe table refused access, so the accession date and any reservations are unverified). Status under the Second Additional Protocol was not established. No CLOUD Act agreement. Incoming foreign requests go through the Prosecutor General's Office under Law 15/2011 (secondary: UNODC fiche).

## What MineDefender must build

- An intake check that any demand for stored data or seizure is backed by a judge's order (Criminal Procedure Code Arts. 169(1), 172(1)); for interception, a judicial decision naming the offence (Art. 177).
- A check, where the Public Prosecution Service orders a search in a terrorism or organised-crime case, that the judge's validation follows (Decree-Law 4/2005 Art. 4), recorded in the audit trail.
- Refuse informal police requests without a judge's order unless urgency is invoked for a seizure, and then record the police report to the judge (Art. 172(2)).
- A per-request audit record and transparency counters.
- Customer notification by default, since no gag rule was found; a delayed-notice queue in case a judge orders secrecy.
- No retention duty for a hosting service was found; confirm that Tier 0 is not a telecommunication operator under Government Decree 9/2008, whose five-year rule would otherwise conflict with keeping nothing unless the customer asks.
- As a Budapest Convention party, Timor-Leste may adopt preservation and production orders: watch for a cybercrime law.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Timor-Leste.** We found no Timorese law that lets police or prosecutors demand your records from us on their own authority. Under the criminal procedure code, seizing evidence generally requires an order from a judge, and intercepting communications requires a judicial decision. In urgent cases police may seize first and must report to the judge at once. We check for the judge's order, record every request and will generally tell you unless a court forbids it. Newer laws may add other powers that we have not been able to confirm.

**Your data in your home in Timor-Leste.** The Constitution protects your home and your correspondence. Your home may generally be entered against your will only on a judge's written order, between 6:00 and 20:00, and you must be given a copy of the order. Exceptions exist: your written consent, a serious threat to life inside the home, and searches ordered by the Public Prosecution Service in cases of terrorism or violent or highly organised crime, which a judge must validate immediately.

## Open points and uncertainty

- Criminal Procedure Code read in the 2005 Portuguese text; amendments and any cybercrime or electronic evidence law adopted since are unverified.
- Government Decree 9/2008, Law 15/2011 (mutual assistance), Law 17/2011 (money laundering), telecommunications and intelligence legislation: not read.
- Budapest Convention status rests on a secondary list; date, reservations and Second Protocol unverified.
- No secondary source on practice was read; "none-reported" means none was found today, not that none exists.
