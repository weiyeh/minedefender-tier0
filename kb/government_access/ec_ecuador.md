---
type: GovernmentAccessLaw
title: "Ecuador: government access to data"
description: "The Constitution requires a court order to enter a home or to retain, open or examine any form of correspondence; a 2025 intelligence law reported to allow access to communications and provider data without a judge was partly suspended by the Constitutional Court."
jurisdiction: "Ecuador"
code: ec
region: Americas
constitutional_home_protection: "yes (Constitution art. 66(22))"
constitutional_communications_secrecy: "yes (Constitution art. 66(21); personal data art. 66(19); habeas data art. 92)"
home_search_authority: "judge: Constitution art. 66(22); Código Orgánico Integral Penal provisions not read today"
home_search_warrantless_exceptions: "the person's authorisation; flagrant offences in the cases and forms the law provides (Constitution art. 66(22)); suspension during a state of exception (art. 165)"
provider_content_authority: "judge: Constitution art. 66(21)"
provider_metadata_authority: "unknown: Código Orgánico Integral Penal not read; Constitution art. 66(21) protects 'any type or form of communication'"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: no provider definition could be read"
interception_authority: "judge: Constitution art. 66(21); Código Orgánico Integral Penal art. 476 not read today"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown"
intelligence_access_without_court: "yes: reported for the Ley Orgánica de Inteligencia of June 2025 (EFF, Expreso); twelve of its articles were provisionally suspended by the Constitutional Court on 4 August 2025"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: EFF (October 2025) says the 2025 intelligence law 'allows access to communications, databases, and personal data without prior judicial order' with minimal oversight; the Constitution also lets the President suspend home and correspondence inviolability in a state of exception"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Ecuador_2021?lang=en", "https://www.eff.org/deeplinks/2025/10/eff-backs-constitutional-challenge-ecuadors-intelligence-law-undermines-human", "https://www.expreso.ec/actualidad/corte-suspende-articulos-clave-de-la-ley-de-inteligencia-cuales-y-252363.html", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, ec, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Ecuador: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ec_ecuador.md).

This note is an engineering summary, not legal advice. Confidence is low: only the
Constitution was read in primary text. The criminal code (Código Orgánico Integral
Penal, COIP) could not be downloaded from any official host today, and the 2025
intelligence law is described from secondary sources.

## Plain summary

Ecuador's Constitution requires a court order before anyone may open or examine your
correspondence in any form, or enter your home, with an exception for flagrant offences.
That protects both the hosted copy and a box at home on paper. Two things weaken it. In
a state of exception, which Ecuador has declared repeatedly, the President may suspend
both protections. And an intelligence law passed in June 2025 is reported to let
intelligence bodies obtain communications and data from companies without a judge; the
Constitutional Court suspended twelve of its articles in August 2025 and the final
outcome is not known to me. The ordinary criminal procedure rules could not be checked.

## Constitutional protection of the home and of communications

Primary text (Constitute translation), art. 66.

- 66(19): the right to protection of personal data.
- 66(21): "The right to inviolability and secrecy of hard-copy and on-line
  correspondence, which cannot be retained, opened or examined, except in those cases
  provided by law, after court order and under the obligation to uphold the
  confidentiality of matters other than those motivating their examination. This right
  protects any type or form of communication."
- 66(22): "It shall not be possible to enter the house of a person or conduct
  inspections or searches without their authorization or a court warrant, except in
  matters of felonies, in those cases and forms provided for by law." The Spanish
  original refers to flagrant offences ("delito flagrante"); the Spanish text was not
  re-read today.
- Art. 92: habeas data.
- Art. 165: during a state of exception the President may suspend or limit the
  inviolability of domicile and of correspondence.

## Search and seizure in the home

The constitutional rule is consent or a court warrant, save flagrancy. The COIP is
understood to regulate searches (allanamiento) in arts. 480 to 482 and to list cases
where no order is needed. Not read today, so the list, the standard and the role of the
prosecutor are unverified. No rule on computers was read.

## Access to data held by a service provider

For anything that is correspondence or communication "of any type or form", art. 66(21)
requires a court order. The COIP is understood to deal with retention and opening of
correspondence, documents and "contenido digital" in arts. 475 and 499 to 500. Not read
today. Who may demand subscriber data or traffic data, whether a hosting service is
covered, and whether preservation orders exist are all unknown. Ecuador is listed as a
party to the Budapest Convention, which requires such tools.

## Interception and real-time collection

Art. 66(21) requires a court order. The COIP provision (understood to be art. 476, on
request of the prosecutor to the judge) was not read today.

## Data retention duties

Unknown. No retention law was read or found by search today.

## Intelligence and national security access

Secondary sources only. The Ley Orgánica de Inteligencia entered into force on
publication in the Registro Oficial on 11 June 2025 (law-firm notice found by search).
EFF, in an October 2025 article supporting a constitutional challenge, says the law
"allows access to communications, databases, and personal data without prior judicial
order", covering "public and private entities, including telecommunication operators",
and that oversight is limited to closed-door briefings to a parliamentary commission.
Expreso and Derechos Digitales (via search) report that on 4 August 2025 the
Constitutional Court provisionally suspended twelve articles of the law (5, 13, 22, 41,
42, 43, 47, 48, 50, 51, 52 and 55) and eight articles of its regulation, in cases
86-25-IN and 59-25-IN. I found no final judgment. The statute itself was not read.

## Secrecy, notice and transparency

Unknown. Nothing was read on secrecy duties, notice or transparency reporting.

## Compelled decryption and assistance

Unknown.

## Cross-border requests

Ecuador is listed as having ratified the Budapest Convention (secondary: Wikipedia list
as of May 2026); Second Additional Protocol status not confirmed. No CLOUD Act agreement
(US Department of Justice page).

## What MineDefender must build

- Intake that requires a court order for any customer record (Constitution art.
  66(21)), and that refuses and escalates to counsel any demand from an intelligence
  body made without one while the 2025 law is under constitutional review.
- A switch for states of exception: record the decree relied on and its scope when a
  demand cites one (art. 165).
- Per-request audit record; customer notification unless an order forbids it;
  transparency counters. None of these could be tested against statute today.
- Minimisation: the less the hosted copy holds, the less an intelligence request made
  without a court can reach.
- Before deploying an instance in Ecuador, obtain local advice on the COIP, on the
  status of the intelligence law, and on any retention or registration duty. Nothing
  found conflicts with deleting only on the customer's request, but nothing confirms it
  either.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing are the criminal
procedure provisions on searches, seizure of digital content and interception, the text
and current status of the 2025 intelligence law, and any data retention rule. The only
confirmed statement is that the Constitution generally requires a court order to examine
correspondence or enter a home, and allows the President to suspend both protections
during a state of exception.

## Open points and uncertainty

- Unverified: every COIP article number mentioned above (arts. 475, 476, 480-482,
  499-500); they are my understanding, not confirmed online today.
- Unverified: the text of the Ley Orgánica de Inteligencia and whether the suspension
  of August 2025 was confirmed, lifted or replaced by a final judgment.
- Unverified: telecommunications law duties on operators; the Spanish wording of
  Constitution art. 66(22).
- The Freedom on the Net 2024 report for Ecuador was downloaded but not read.
