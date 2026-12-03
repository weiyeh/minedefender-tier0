---
type: PrivacyLaw
title: "Czechia: Act No. 110/2019 Coll. on personal data processing"
description: "Comprehensive: GDPR plus Zakon c. 110/2019 Sb., o zpracovani osobnich udaju (in force 24 April 2019, current version effective 1 November 2026), enforced by the Office for Personal Data Protection (UOOU)."
jurisdiction: "Czechia"
code: cz
region: Europe
status: comprehensive
law_name: "Zakon c. 110/2019 Sb., o zpracovani osobnich udaju (Act No. 110/2019 Coll. on personal data processing), as amended by Acts No. 448/2024, 218/2025, 230/2025 and 197/2026 Coll."
in_force: "2019-04-24"
regulator: "Urad pro ochranu osobnich udaju (UOOU, Office for Personal Data Protection)"
gdpr_relation: eu-member
official_source: "https://www.e-sbirka.cz/sb/2019/110"
saved_text: [docs/privacy_law/cz/cz_zakon-110-2019-sb_cs.json, docs/privacy_law/cz/cz_act-110-2019_en.pdf]
read_depth: targeted
breach_notice_regulator: "72 hours (GDPR Art. 33; no national change for private controllers)"
breach_notice_individuals: "without undue delay if high risk (GDPR Art. 34); may be postponed or limited to protect a listed public interest (Act s. 12)"
access_request_deadline: "one month, extendable by two (GDPR Art. 12(3)); postponement possible under Act s. 11(1)"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "15 (Act s. 7)"
dpo_required: "conditional (GDPR Art. 37)"
registration_required: "no"
data_localization: "none: GDPR Chapter V only"
cross_border_rule: "GDPR Chapter V (adequacy, safeguards, derogations)"
extraterritorial: yes
max_penalty: "GDPR Art. 83 fines for infractions under Act s. 62; up to CZK 5 000 000 for breaching a statutory ban on disclosure through media or a public network (Act s. 61(2)(b))"
tags: [privacy-law, cz, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Czechia: Act No. 110/2019 Coll. on personal data processing

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note is a working summary for engineering purposes and is not legal advice.

## Status and authoritative source

- Status: comprehensive. The GDPR applies directly; Act No. 110/2019 Coll. of 12 March 2019 adapts Czech law to it (Title II), transposes Directive (EU) 2016/680 (Title III) and governs the Office (UOOU). Promulgated and effective 24 April 2019.
- Amendments: the official e-Sbirka record fetched on 2026-11-18 gives the current version as effective from 1 November 2026, "ve zneni zakona c. 448/2024 Sb., zakona c. 218/2025 Sb., zakona c. 230/2025 Sb. a zakona c. 197/2026 Sb.". What each amendment changed was not analysed.
- Official source: e-Sbirka (`e-sbirka.cz`, redirects to `e-sbirka.gov.cz`), the state's electronic Collection of Laws. The site is a JavaScript application; the text was taken from its own data interface (`/sbr-cache/dokumenty-sbirky/.../fragmenty`). Saved: `cz_zakon-110-2019-sb_cs.json`, which wraps the returned JSON (649 text fragments of the version effective 1 November 2026) in an array; the `.txt` beside it is the fragment text in order.
- English: `cz_act-110-2019_en.pdf`, an "Unofficial translation" published by the UOOU of the original version of 24 April 2019. It does not contain the 2024-2026 amendments.
- Cookie rule: section 89(3) of Act No. 127/2005 Coll. on electronic communications (opt-in consent since 1 January 2022); not saved, from memory.

## Who and what the law covers

- Title II (ss. 4-16 or so) supplements the GDPR for all controllers; Title III applies to law-enforcement bodies only.
- Territorial reach follows GDPR Art. 3.

## Lawful bases and consent

- GDPR Arts. 6-7 apply. Section 5 confirms processing necessary for a legal obligation or a public-interest task (heading only read).
- Where processing rests on section 5 (legal duty or public task), the controller may give the Art. 13/14 information by remote access, that is, by publishing it (Act s. 8).

## Rights of the individual

- GDPR rights apply. The rights in GDPR Arts. 12 to 22 may be applied with modifications or postponed where necessary and proportionate to secure a protected interest listed in section 6(2) (such as defence, security, crime prevention); the controller or processor must notify the Office of such limitation without undue delay (Act s. 11(1)-(2)).
- Journalistic, academic, artistic and literary processing has its own regime (ss. 17 and following; not read).

## Security and breach notification

- GDPR Arts. 32-34 apply. The communication of a breach to data subjects must be postponed or limited where necessary to secure a section 6(2) interest, with notice to the Office (Act s. 12).

## Cross-border transfers and data localization

- No national rule for private controllers; GDPR Chapter V applies.

## Retention and deletion

- No general national retention period.

## Governance duties (officer, registration, records, impact assessments)

- DPO: GDPR Art. 37 only. No registration.
- No DPIA is needed before processing that a legal regulation requires the controller to carry out (Act s. 10).

## Children and sensitive data

- A child acquires capacity to consent to processing in connection with information society services offered directly to the child on reaching fifteen years of age (Act s. 7; confirmed in the current Czech text).

## Penalties and enforcement

- A controller or processor commits an infraction by breaching GDPR Arts. 8, 11, 25-39, 42-49, the principles in Arts. 5-7 or 9, data subjects' rights in Arts. 12-22, or an order of the Office, or by denying the Office access (Act s. 62(1)); the fine levels follow GDPR Art. 83 (the fine subsection was not read line by line).
- The Office may refrain from a penalty where it imposes a remedial measure (Act s. 62(4)), and does not penalise public authorities and bodies (s. 62(5)).
- Breaching a ban on disclosure of personal data imposed by another law: fine up to CZK 1 000 000, or CZK 5 000 000 if committed through press, broadcasting, a publicly accessible computer network or similar (Act s. 61(1)-(2)).
- Criminal Code section 180 (unauthorised handling of personal data) also applies (from memory; not saved).

## What MineDefender must build

- Everything in the [EU GDPR build list](eu_european-union.md#what-minedefender-must-build) applies.
- Age threshold 15 for Czech users, with parental consent below (Act s. 7).
- Publication controls on any feature that could expose personal data on a public network: a statutory disclosure ban breached online carries the higher CZK 5 000 000 tier (Act s. 61(2)(b)).
- A process to act on, and document, UOOU remedial orders quickly, since compliance with a remedial measure can replace a fine (Act s. 62(4)).
- Czech-language notices for consumers (GDPR Art. 12(1)).
- Opt-in consent before storing or reading information on a user's device beyond technical necessity (Act No. 127/2005 Coll. s. 89(3), not read; Directive 2002/58/EC Art. 5(3)).

## Open points and uncertainty

- The content of amendments 448/2024, 218/2025, 230/2025 and 197/2026 was not identified; sections 7 and 62 were checked in the current Czech text, the others were read in the 2019 English translation.
- Sections 5, 6, 13-16 and the fine-amount provisions were not read in full.
- The saved Czech file is a JSON capture from the official data interface, not a signed gazette PDF; the authentic promulgated PDFs are on e-Sbirka and need a browser.
