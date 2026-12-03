---
type: PrivacyLaw
title: "Costa Rica: Ley No. 8968"
description: "Comprehensive: Ley No. 8968 de Protección de la Persona frente al Tratamiento de sus Datos Personales, signed 2011-07-07 and in force from publication in 2011; regulator is PRODHAB; the reform bill (expediente 23.097) is not enacted."
jurisdiction: "Costa Rica"
code: cr
region: Americas
status: comprehensive
law_name: "Ley No. 8968, Protección de la Persona frente al Tratamiento de sus Datos Personales; Reglamento, Decreto Ejecutivo No. 37554-JP"
in_force: "2011-09-05"
regulator: "Agencia de Protección de Datos de los Habitantes (PRODHAB)"
gdpr_relation: none
official_source: "https://sinalevi.go.cr/ResultadosNormativa/Informacion?param1=70975&param2=85989&param3=1&param4="
saved_text: [docs/privacy_law/cr/cr_ley-8968_es.html]
read_depth: original-language-targeted
breach_notice_regulator: "none in the Law (the Regulation is reported to require notice within five working days; not verified)"
breach_notice_individuals: "none in the Law (same remark)"
access_request_deadline: "5 working days (Art. 7)"
erasure_right: yes
portability_right: no
consent_withdrawal: yes
child_consent_age: "not specified"
dpo_required: "no"
registration_required: "conditional (Art. 21: databases run for distribution, dissemination or commercialization)"
data_localization: "none: no localization rule"
cross_border_rule: "express and valid authorization of the data subject (Art. 14)"
extraterritorial: unclear
max_penalty: "fine of 15 to 30 base salaries and suspension of the file for one to six months (Art. 28(c))"
tags: [privacy-law, cr, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Costa Rica: Ley No. 8968

Back to the [privacy law index](README.md).

## Status and authoritative source

- The saved text is the consolidated version from SINALEVI (the Procuraduría General's national legislation system, successor of the pgrweb SCIJ pages), marked "Usted está en la última versión de la norma" and "Versión de la Norma: 1 de 1". It ends "Rige a partir de su publicación" and is dated 7 July 2011. The publication date of 5 September 2011 (La Gaceta No. 170) is from memory and was not confirmed in the text.
- PRODHAB's own site (prodhab.go.cr/acercade/normativa/, checked 2026-11-18) states that to date the Law has not been amended, and that the Regulation is Decreto Ejecutivo 37554-JP (2012), amended by Decretos 40008-JP (2016) and 41582 (2019).
- Reform: expediente 23.097 (comprehensive reform) was sent back to first debate on 17 October 2024 and drew institutional opinions in 2025 (secondary sources); no enactment was found.
- How it was saved: SINALEVI renders the text with JavaScript; the saved HTML is the `html` field of the official JSON response from its `_CargarTextoCompleto` endpoint, wrapped in a minimal HTML skeleton. Spanish only.

## Who and what the law covers

- Personal data in automated or manual databases of public or private bodies, and every later use (Art. 2).
- Not covered: databases kept by natural or legal persons for exclusively internal, personal or domestic purposes, "siempre y cuando estas no sean vendidas o de cualquier otra manera comercializadas" (Art. 2).

## Lawful bases and consent

- Informational self-determination (Art. 4).
- Duty to inform before collection: existence of the database, purposes, recipients, mandatory or optional nature of answers, treatment, consequences of refusal, rights, identity and address of the controller (Art. 5(1)).
- Express consent in writing, physical or electronic, revocable in the same way without retroactive effect (Art. 5(2)).
- No express consent needed for a reasoned court order, unrestricted public-source data, or data that must be delivered by law (Art. 5(2)).
- Collecting data without informed consent is prohibited (Art. 5(2)).

## Rights of the individual

- Access, rectification, updating and erasure; the controller must comply free of charge and resolve within five working days of the request (Art. 7).
- Exceptions for state security, crime prevention, public services and similar (Art. 8).
- Complaint to PRODHAB (Arts. 24-26).

## Security and breach notification

- Technical and organisational security measures, at least the physical and logical mechanisms most adequate to current technology (Art. 10); confidentiality duty (Art. 11).
- No breach notification duty in the Law. The Regulation is commonly reported to require informing data subjects and PRODHAB within five working days of a security vulnerability; that text was not saved and the point is unverified.

## Cross-border transfers and data localization

- Controllers "solo podrán transferir datos contenidos en ellas cuando el titular del derecho haya autorizado expresa y válidamente tal transferencia" and without infringing the Law's principles (Art. 14). The rule is not limited to international transfers.

## Retention and deletion

- Data no longer pertinent or necessary must be eliminated; in no case may data that can affect the person be kept beyond ten years from the facts recorded, unless a special rule says otherwise (Art. 6).

## Governance duties (officer, registration, records, impact assessments)

- Every database, public or private, "administrada con fines de distribución, difusión o comercialización" must be registered with PRODHAB (Art. 21).
- Optional registered "protocolos de actuación" create a presumption of compliance (Art. 12).
- Annual regulation fee of USD 200 for databases that must register (Art. 33).
- A fee for each sale of data of identifiable persons, between USD 0.25 and USD 1 per sale, where commercialized for profit (Art. 34).

## Children and sensitive data

- Nobody is obliged to supply sensitive data; processing data revealing racial or ethnic origin, political opinions, religious or philosophical convictions, health, sex life and sexual orientation is prohibited except in listed cases (Art. 9(1)).
- No age of consent found.

## Penalties and enforcement

- Minor faults: up to five base salaries; serious: five to twenty; very serious: fifteen to thirty base salaries plus suspension of the file for one to six months (Art. 28). The base salary is that of "auxiliar judicial I".
- Fault lists in Arts. 29-31.

## What MineDefender must build

- A pre-collection notice with the eight Art. 5(1) items, in Spanish.
- Express written or electronic consent with stored proof, and revocation by the same channel (Art. 5(2)).
- Access, correction and deletion resolved within five working days, free (Art. 7).
- A ten-year hard ceiling on retaining data that can affect the person, and deletion when no longer needed (Art. 6).
- Express, recorded authorization from the customer for every transfer, including to hosting providers and buyers (Art. 14).
- Because the data-sale feature commercializes data, the database must be registered with PRODHAB, pay the USD 200 annual fee, and account for the per-sale fee (Arts. 21, 33, 34).
- Per-sale accounting records so the Art. 34 fee can be computed and audited (Art. 34).
- No processing of sensitive categories unless an Art. 9 exception applies (Art. 9(1)).
- Security controls matched to current technology (Art. 10).

## Open points and uncertainty

- Whether a customer selling their own data through the platform makes MineDefender the "responsable" of a commercialized database for Arts. 21 and 34 needs local legal advice; the text targets the database controller.
- Breach notice and the "super user" access rules sit in the Regulation, which was not saved.
- Two leftover files, docs/privacy_law/cr/cr_ley-8968_pgrweb_es.html and its .txt, are an empty JavaScript shell page and not the law; this agent could not remove them and they should be deleted by hand.
- This note is a research summary, not legal advice.
