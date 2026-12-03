---
type: PrivacyLaw
title: "France: Loi Informatique et Libertes (Law No. 78-17)"
description: "Comprehensive: GDPR plus Loi n. 78-17 du 6 janvier 1978 relative a l'informatique, aux fichiers et aux libertes (rewritten text in force 1 June 2019, Legifrance data last updated 1 October 2026), enforced by the CNIL; the text could not be saved."
jurisdiction: "France"
code: fr
region: Europe
status: comprehensive
law_name: "Loi n. 78-17 du 6 janvier 1978 relative a l'informatique, aux fichiers et aux libertes, as rewritten by Ordonnance n. 2018-1125 du 12 decembre 2018"
in_force: "2019-06-01"
regulator: "Commission nationale de l'informatique et des libertes (CNIL)"
gdpr_relation: eu-member
official_source: "https://www.legifrance.gouv.fr/loda/id/JORFTEXT000000886460"
saved_text: []
read_depth: original-language-targeted
breach_notice_regulator: "72 hours (GDPR Art. 33, applied by Loi 78-17 Art. 58)"
breach_notice_individuals: "without undue delay if high risk (GDPR Art. 34; Loi 78-17 Art. 58, with a decree-based exemption for some public-interest processing)"
access_request_deadline: "one month, extendable by two (GDPR Art. 12(3); Loi 78-17 Art. 49 refers to GDPR Art. 15)"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "15 (Loi 78-17 Art. 45)"
dpo_required: "conditional (GDPR Art. 37)"
registration_required: "conditional: no general filing, but authorisation or prior formalities remain for some health-data and national-identifier processing (Loi 78-17 Arts. 30-31, 65-66; not read in full)"
data_localization: "none for ordinary data: GDPR Chapter V; sector rules exist for health-data hosting (not in this law)"
cross_border_rule: "GDPR Chapter V (adequacy, safeguards, derogations)"
extraterritorial: yes
max_penalty: "GDPR Art. 83 ceilings applied through Loi 78-17 Art. 20 (EUR 10 000 000 tier quoted at Art. 20 IV 7; higher tier EUR 20 000 000 or 4 % by reference to the GDPR, not seen verbatim); simplified procedure capped at EUR 20 000 (Art. 22-1)"
tags: [privacy-law, fr, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# France: Loi Informatique et Libertes (Law No. 78-17)

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note is a working summary for engineering purposes and is not legal advice.

## Status and authoritative source

- Status: comprehensive. The GDPR applies directly; Law No. 78-17 of 6 January 1978 supplements it, governs the CNIL and transposes Directive (EU) 2016/680 (its Title III). The law was restructured by Ordonnance n. 2018-1125 of 12 December 2018, with the current article numbering in force since 1 June 2019 (article status lines on Legifrance show "in force since 1 June 2019" for Arts. 45, 58 and 82).
- Currency: on 2026-11-18 Legifrance showed the text "En vigueur au 18 novembre 2026" with "Derniere mise a jour des donnees de ce texte : 01 octobre 2026". Article 3 is shown in a version in force since 23 May 2024. Article 37 (data protection class action) is shown as repealed with effect from 3 May 2025.
- Authoritative source: Legifrance, `https://www.legifrance.gouv.fr/loda/id/JORFTEXT000000886460`.
- NOT SAVED. Legifrance answered curl with HTTP 403 and a JavaScript challenge ("Enable JavaScript and cookies to continue"); the CNIL site answered HTTP 503 with a maintenance page on every attempt; the official DILA open-data dump of consolidated legislation is reachable but is far larger than the 60 MB download limit set for this work. No file is in `docs/privacy_law/fr/`.
- How this note was made: the Legifrance page was read through the WebFetch tool, which returns a model-written digest with only short verbatim quotations. Statements below marked "(digest)" come from that digest; statements marked "(memory)" come from general knowledge and were not checked against the text today.
- Implementing decree: Decret n. 2019-536 of 29 May 2019 (memory; not read).

## Who and what the law covers

- All provisions apply to processing carried out in the context of the activities of an establishment of a controller or processor on French territory, whether or not the processing takes place in France (Art. 3 I, digest).
- National rules adopted on the basis of the GDPR's opening clauses apply where the data subject resides in France, including where the controller is not established in France (Art. 3 II, digest).

## Lawful bases and consent

- GDPR Arts. 6-7 apply; Art. 5 of the law restates the lawful bases (memory).
- Terminal equipment (cookie rule): "Tout abonne ou utilisateur d'un service de communications electroniques doit etre informe de maniere claire et complete" of the purpose of any action to access or write information on the terminal equipment and of the means to object; such access or writing requires the user's consent after that information, except where its sole purpose is to enable or facilitate electronic communication or it is strictly necessary for an online service expressly requested by the user (Art. 82, digest plus memory for the exceptions' exact wording).
- The CNIL enforces Art. 82 itself, outside the GDPR one-stop-shop, and has imposed its largest fines under it (memory).
- National identification number (NIR): processing is restricted and framed by decree (Art. 30, digest fragment plus memory).

## Rights of the individual

- The rights to information, access, rectification, erasure, restriction, portability and objection are exercised under the conditions of GDPR Arts. 12-21 (Arts. 48, 49, 50, 51, 53, 55, 56, digest).
- No court decision involving an assessment of a person's behaviour may be based on automated processing intended to evaluate aspects of personality (Art. 47 first paragraph, digest).
- Post-mortem directives: "Toute personne peut definir des directives relatives a la conservation, a l'effacement et a la communication" of their personal data after death; general directives cover all of the person's data and are registered with a trusted third party, particular directives are registered with the controller concerned (Art. 85 I, digest plus memory for the registration detail). Without directives, heirs may exercise certain rights to the extent necessary for the estate or to have the death taken into account by controllers (Art. 85 II, digest).
- Processing of deceased persons' data is governed by Arts. 84-86 (digest).
- Any person may mandate an association declared for at least five years to act for them (Art. 38, digest).

## Security and breach notification

- The controller implements appropriate technical and organisational measures (Art. 57, digest) and notifies the CNIL of personal data breaches and informs affected persons under GDPR Arts. 33-34 (Art. 58 I, digest).
- A Conseil d'Etat decree may list processing exempt from individual notification where disclosure could threaten national security, defence or public security, limited to processing required by law or carried out in a public-interest mission (Art. 58 II, digest).

## Cross-border transfers and data localization

- GDPR Chapter V applies; no general localisation rule in this law (memory). Hosting of health data requires a certified host under the Public Health Code (memory; outside this law).

## Retention and deletion

- No general national retention period in this law (memory). The CNIL publishes sector retention reference documents (memory).

## Governance duties (officer, registration, records, impact assessments)

- DPO: GDPR Art. 37. Prior declarations were abolished in 2018, but processing in the health field remains subject to a special regime of reference methodologies or CNIL authorisation (Arts. 65-66, digest fragments; detail from memory).
- Certain state processing is authorised by ministerial order (Art. 31 I, digest).

## Children and sensitive data

- A minor may consent alone to processing in connection with information society services offered directly to them from the age of fifteen; below fifteen, consent must be given jointly by the minor and the holder(s) of parental authority; information for minors must be written in clear and simple terms (Art. 45, digest).
- Special categories: Art. 6 (memory); health data: Arts. 64-66 (digest fragments).

## Penalties and enforcement

- The CNIL's president may remind a controller of its legal obligations and issue formal notices (Art. 20 III, digest). The restricted committee may impose sanctions including "une amende administrative ne pouvant exceder 10 millions d'euros" (Art. 20 IV 7, digest); the same provision carries the higher GDPR tier of EUR 20 000 000 or 4 % of worldwide turnover (memory; not seen verbatim).
- A separate fine of up to 6 % of worldwide turnover is provided for platform-related infringements under EU digital regulations (Art. 20 V 3, digest; scope not analysed).
- Simplified procedure: fine not exceeding EUR 20 000, with higher caps of EUR 100 000 and a daily penalty of EUR 500 for companies with turnover above EUR 50 million (Art. 22-1, digest).
- Urgent court measures on the CNIL's application (Art. 21, digest). Fines are recovered as state debts (Art. 22, digest).
- Criminal offences are in the Penal Code, Arts. 226-16 to 226-24, with up to five years' imprisonment and EUR 300 000 (memory; not read).

## What MineDefender must build

- Everything in the [EU GDPR build list](eu_european-union.md#what-minedefender-must-build) applies.
- Apply French national rules to any customer residing in France even without a French establishment: residence, not company location, is the trigger (Loi 78-17 Art. 3 II).
- Age threshold 15 for French users; below 15 collect joint consent of the minor and a parent, not the parent alone; write the minor-facing notice in simple language (Loi 78-17 Art. 45).
- A consent mechanism before any read or write on the user's terminal equipment (box companion app, browser, device agent) that is not strictly necessary for the service expressly requested, with a refusal option as easy as acceptance and proof of consent; the CNIL enforces this directly (Loi 78-17 Art. 82; the "as easy to refuse" standard is CNIL guidance, from memory).
- A "digital legacy" setting: let a customer record directives on keeping, erasing or handing over their data after death, name a person to carry them out, and honour heirs' limited requests where no directive exists (Loi 78-17 Art. 85 I-II).
- Breach workflow must route to the CNIL's online notification service within the GDPR clock (Loi 78-17 Art. 58 I).
- Do not collect the French social security number (NIR) (Loi 78-17 Art. 30).
- If network metadata is ever used to infer health information about French residents, the health-data regime applies and must be assessed before launch (Loi 78-17 Arts. 65-66).
- French-language notices and consent texts for French consumers (GDPR Art. 12(1); the French-language law, Loi n. 94-665, from memory).

## Open points and uncertainty

- The law's text was not saved and was read only through tool-generated digests; every quotation here is a short fragment and paraphrases may be imprecise. A person should open the Legifrance address in a browser and save the PDF.
- Not read at all: Arts. 5, 6, 8-19 (CNIL organisation and powers), the full text of Art. 20, Arts. 64-77 (health), Titles III-V, and the 2019 decree.
- What changed in the update of 1 October 2026, and in the 2024-2025 changes to Arts. 3, 22-1 and 37, was not established.
- The data protection class action formerly in Art. 37 appears to have moved to a general class-action statute in 2025 (inference from the repeal date; unverified).
- The frontmatter in_force date is that of the restructured text; the law itself dates from January 1978.
