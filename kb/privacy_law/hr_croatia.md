---
type: PrivacyLaw
title: "Croatia: Zakon o provedbi Opce uredbe o zastiti podataka"
description: "Comprehensive: GDPR plus the Act on the Implementation of the General Data Protection Regulation (Narodne novine 42/2018, in force 25 May 2018), enforced by the Croatian Personal Data Protection Agency (AZOP)."
jurisdiction: "Croatia"
code: hr
region: Europe
status: comprehensive
law_name: "Zakon o provedbi Opce uredbe o zastiti podataka (Act on the Implementation of the General Data Protection Regulation), Narodne novine 42/2018"
in_force: "2018-05-25"
regulator: "Agencija za zastitu osobnih podataka (AZOP)"
gdpr_relation: eu-member
official_source: "https://narodne-novine.nn.hr/clanci/sluzbeni/2018_05_42_805.html"
saved_text: [docs/privacy_law/hr/hr_zakon-o-provedbi-opce-uredbe-nn-42-2018_hr.html]
read_depth: original-language-targeted
breach_notice_regulator: "72 hours (GDPR Art. 33; no national change)"
breach_notice_individuals: "without undue delay if high risk (GDPR Art. 34)"
access_request_deadline: "one month, extendable by two (GDPR Art. 12(3))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "16, for a child residing in Croatia (Act Art. 19(1)-(2))"
dpo_required: "conditional (GDPR Art. 37)"
registration_required: "no"
data_localization: "none: GDPR Chapter V only"
cross_border_rule: "GDPR Chapter V (adequacy, safeguards, derogations)"
extraterritorial: yes
max_penalty: "GDPR Art. 83 fines imposed by AZOP (Act Art. 44(1)); national administrative fine up to HRK 50 000 (about EUR 6 636) for video-surveillance breaches (Art. 51)"
tags: [privacy-law, hr, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Croatia: Zakon o provedbi Opce uredbe o zastiti podataka

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note is a working summary for engineering purposes and is not legal advice.

## Status and authoritative source

- Status: comprehensive. The GDPR applies directly; this short Act (about 57 articles) ensures its implementation (Act Art. 1(1)).
- Published in Narodne novine (official gazette) No. 42/2018 of 9 May 2018; in force 25 May 2018 (final article of the Act).
- Official source: `narodne-novine.nn.hr`. Saved: the gazette text in Croatian. No amendment to this Act was identified, but a search for amendments in 2024-2026 was not carried out, so this is unverified. Amounts in kuna are converted to euro at the fixed rate 7.53450 since Croatia adopted the euro on 1 January 2023 (from memory of the general conversion law).
- An unofficial English translation exists on the AZOP website; it was not fetched.
- Cookie rule: the Electronic Communications Act (Zakon o elektronickim komunikacijama, NN 76/2022), supervised by HAKOM; not saved, from memory.

## Who and what the law covers

- Does not apply to law-enforcement processing by competent authorities, national security or defence (Act Art. 1(2)).
- Several national rules are tied to data subjects in Croatia and to controllers established in Croatia "or providing services in the Republic of Croatia" (Art. 20(3), Art. 24(1)), so they reach a foreign provider serving Croatian customers.

## Lawful bases and consent

- GDPR Arts. 6-7 apply.
- Genetic data: processing to calculate the likelihood of illness or other health aspects in connection with concluding or performing life-insurance contracts is prohibited, and the data subject's consent cannot lift the prohibition (Act Art. 20(1)-(2)).
- Biometric data in the private sector: only if prescribed by law or necessary for protecting persons, property, classified data or business secrets, or for individual and secure identification of service users, provided the data subject's interests do not prevail (Act Art. 22(1)); for secure identification of service users the legal basis is the user's explicit consent (Art. 22(2)).
- Employee biometrics for working-time and access records only if prescribed by law or offered as an alternative to another solution, with the employee's explicit consent (Act Art. 23).
- Video surveillance: only for a purpose that is necessary and justified for protecting persons and property, where the data subjects' interests do not prevail (Act Art. 26(1)); premises must be marked (Art. 27); access to recordings is limited to authorised persons and an automated log of access to recordings must exist (Art. 28(1), (4)).

## Rights of the individual

- GDPR rights apply; the Act adds procedure before AZOP (complaints, decisions) and no general restrictions for private controllers were seen in the articles read.

## Security and breach notification

- GDPR Arts. 32-34 apply unchanged.

## Cross-border transfers and data localization

- No national rule; GDPR Chapter V applies.

## Retention and deletion

- No general national period. Video-surveillance recordings have a statutory maximum retention in the video-surveillance articles (Art. 29, understood to be six months; not re-read).

## Governance duties (officer, registration, records, impact assessments)

- DPO: GDPR Art. 37 only. The national biometric rules do not affect the duty to carry out a DPIA (Act Art. 24(2)).

## Children and sensitive data

- A child's consent for information society services is lawful if the child is at least 16; the rule applies to a child residing in Croatia; breach counts as a breach of GDPR Art. 8 (Act Art. 19(1)-(3)).

## Penalties and enforcement

- AZOP imposes administrative fines for breaches of the Act and the GDPR in accordance with GDPR Art. 83 (Act Art. 44(1)).
- Public authorities cannot be fined (Act Art. 47).
- Final decisions are published on AZOP's website without anonymising the offender where the breach concerns minors' data, special categories, automated individual decision-making or profiling, or a repeat offender (Act Art. 48, partly read).
- National administrative fine up to HRK 50 000 for failing to mark surveilled premises, lacking the automated access log for recordings, or misuse of recordings (Act Art. 51).

## What MineDefender must build

- Everything in the [EU GDPR build list](eu_european-union.md#what-minedefender-must-build) applies.
- Age threshold 16 for users residing in Croatia, so residence country, not only IP location, must drive the age rule (Act Art. 19(1)-(2)).
- If biometric login or identification is ever offered to Croatian customers, it needs a separate explicit consent and a non-biometric alternative (Act Art. 22(2)).
- Never supply genetic or health-likelihood data to life insurers for Croatian data subjects, even with consent; block that buyer category in the data-sale feature (Act Art. 20(1)-(2)).
- Profiling, automated decisions and special-category handling deserve extra review for Croatia because breaches in those areas are published with the company's name (Act Art. 48).
- If the product ever records video, premises marking and an automated access log for recordings are mandatory (Act Art. 27, Art. 28(4)).
- Croatian-language notices for consumers (GDPR Art. 12(1)).
- Cookie and device-storage consent as in the EU note (Directive 2002/58/EC Art. 5(3); Croatian transposition not read).

## Open points and uncertainty

- Read in Croatian without an official translation; wording is paraphrased.
- Whether the Act was amended after 2018 was not verified; only the original gazette text was saved, not a consolidated version.
- Articles 29-43 (video retention, statistics, AZOP procedure) were not read.
- Euro equivalents of kuna amounts are computed, not quoted.
