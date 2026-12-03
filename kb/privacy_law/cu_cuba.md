---
type: PrivacyLaw
title: "Cuba: Ley 149/2022 de Protección de Datos Personales"
description: "Comprehensive: Ley 149 'De Protección de Datos Personales', approved 2022-05-14, published in Gaceta Oficial No. 90 Ordinaria of 2022-08-25, in force 180 days later (2023-02-21); control assigned to the Ministry of Justice; electronic data must be hosted on servers in Cuba."
jurisdiction: "Cuba"
code: cu
region: Americas
status: comprehensive
law_name: "Ley 149/2022 'De Protección de Datos Personales' (GOC-2022-O90); Resolución 58/2022 del Ministerio de Comunicaciones (same gazette issue)"
in_force: "2023-02-21"
regulator: "Ministerio de Justicia (Disposición Final Primera); sector bodies impose sanctions (Art. 56.4)"
gdpr_relation: none
official_source: "https://www.gacetaoficial.gob.cu/sites/default/files/goc-2022-o90_0.pdf"
saved_text: [docs/privacy_law/cu/cu_ley-149-2022_goc-2022-o90_es.pdf]
read_depth: original-language-targeted
breach_notice_regulator: "no deadline: notify the competent authorities of cybersecurity incidents affecting electronic personal data (Resolución 58/2022, Art. 4(c))"
breach_notice_individuals: "none found"
access_request_deadline: "5 working days to decide, 10 working days to give effect (Art. 25)"
erasure_right: yes
portability_right: no
consent_withdrawal: unknown
child_consent_age: "not specified (progressive autonomy, Art. 13.1)"
dpo_required: "no"
registration_required: "yes (Art. 42: declare databases to the authority)"
data_localization: "strict: electronic databases with personal data may be hosted or replicated only on national servers located in the country (Resolución 58/2022, Art. 7)"
cross_border_rule: "authorization by designated state authorities in listed cases; Council of Ministers for other cases (Arts. 65-66; Disposición Final Segunda)"
extraterritorial: no
max_penalty: "fine up to 20,000 Cuban pesos, suspension up to five days, or closure of the database (Art. 56.1)"
tags: [privacy-law, cu, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Cuba: Ley 149/2022 de Protección de Datos Personales

Back to the [privacy law index](README.md).

## Status and authoritative source

- Saved from the Gaceta Oficial de la República de Cuba (Ministry of Justice): "Gaceta Oficial No. 90 Ordinaria de 25 de agosto de 2022". The issue also carries the Ministry of Communications regulation for personal data in electronic form (Resolución 58/2022), read here as well.
- In force: "La presente Ley entra en vigor a partir de los ciento ochenta (180) días" of publication (Disposición Final Quinta), which gives 21 February 2023 by calendar count.
- The gazette's catalogue page for the Law (checked 2026-11-18) lists no amending or repealing norm.
- Spanish only; read in Spanish.

## Who and what the law covers

- Natural persons as to their data, and legal and natural persons as to the processing they carry out (Art. 2).
- Covers public and private registers, files and databases (Arts. 5, 40).

## Lawful bases and consent

- Processing needs the data subject's consent, unless an exception in the Law applies (Art. 11.1).
- Consent may be express, or tacit when the purposes were made available and the person did not object (Art. 11.2).
- The person must be told the lawfulness and specific purpose, recipients, whether supplying data is optional, where data are stored, what processing may occur, consequences and the retention regime (Art. 12).
- Nobody can be compelled to supply sensitive data (Art. 16.1); exceptions to consent are in Art. 17.

## Rights of the individual

- Access, non-disclosure, rectification, correction, modification, updating, cancellation and opposition (Arts. 19-24).
- The controller or processor decides within five working days whether a request proceeds and gives effect within ten working days of the request; the terms may be extended once (Art. 25).
- Court action for data protection after the administrative step (Arts. 29-38).

## Security and breach notification

- Controllers and processors adopt security measures and avoid alteration, loss or unauthorized processing or access (Art. 44.1).
- For electronic data: guarantee security, keep confidentiality and integrity, back up the data (Resolución 58/2022, Arts. 4, 6), and "notificar a las autoridades competentes de la ocurrencia de incidentes de ciberseguridad" (Resolución 58/2022, Art. 4(c)). No deadline is stated.

## Cross-border transfers and data localization

- Localization: controllers and processors "solamente pueden hospedar o replicar los registros, ficheros, archivos y bases de datos en soporte electrónico que contienen datos personales en servidores nacionales ubicados en el país, salvo los casos previstos en la ley" (Resolución 58/2022, Art. 7).
- International transfer proceeds, at the request of the receiving country's authority, in listed cases: judicial cooperation, medical data, banking or stock transfers, treaties, crime-fighting cooperation (Art. 65.1). Named state authorities authorize transfers within their remit (Art. 66); the Council of Ministers may exceptionally authorize other cases (Disposición Final Segunda).

## Retention and deletion

- Retention may not exceed what the purposes require; data are deleted, ex officio or on request, at the end of the retention period; the default regime is up to five years unless a law sets another term or the data subject consents to another period (Art. 39).

## Governance duties (officer, registration, records, impact assessments)

- Persons holding registers or databases of personal data declare their existence to the authority and notify changes (Art. 42); non-compliance is sanctionable (Art. 43). The Ministry of Justice creates the national control of databases (Disposición Especial Primera), and holders had one year from its creation to declare (Disposición Especial Segunda).
- Terms and conditions for electronic services must state purpose, storage location and retention period, privacy options and tracking elements such as cookies, and changes must be announced at least three months ahead (Resolución 58/2022, Art. 8).

## Children and sensitive data

- Best interests of minors prevail (Art. 9); consent by minors according to their progressive autonomy, or by parents or legal representatives (Art. 13.1).
- Sensitive data defined in Art. 15.1.
- Image and voice capture and video surveillance have their own rules (Arts. 49-54).

## Penalties and enforcement

- Warning; fine up to 20,000 pesos; suspension of the database for up to five days; closure of the register or database (Art. 56.1), imposed by officials authorized by the relevant state bodies (Art. 56.4).

## What MineDefender must build

- Do not host or replicate Cuban customers' personal data outside Cuba: the Tier 0 hosted service cannot lawfully hold it on foreign servers unless a legal exception applies (Resolución 58/2022, Art. 7).
- Do not export or sell Cuban customers' data abroad without authorization from the competent Cuban authority (Arts. 65-66).
- A notice covering purpose, recipients, storage location, processing and retention (Art. 12; Resolución 58/2022, Art. 8(a)).
- Consent capture, with terms the user confirms (Art. 11; Resolución 58/2022, Art. 6(c)).
- Self-service access, modification and cancellation of electronic data (Resolución 58/2022, Art. 6(a)-(b)), with the five and ten working-day clocks (Art. 25).
- Deletion at purpose end and a five-year default retention ceiling, including removal of links and copies (Art. 39; Resolución 58/2022, Art. 6(b)).
- Cookie and tracking disclosure, and three months' notice of changes to terms (Resolución 58/2022, Art. 8(c)-(d)).
- Incident reporting to the competent authorities and backups (Resolución 58/2022, Arts. 4(c), 6(e)).
- Declaration of the database to the Ministry of Justice (Art. 42).

## Open points and uncertainty

- Practical availability of the product in Cuba is doubtful for reasons outside privacy law (sanctions and export controls); not analysed here.
- Whether a home LocalDefender box that keeps data inside the customer's home in Cuba satisfies Art. 7 of the Resolución was not analysed; a foreign-hosted tier does not on its face.
- Revocation of consent was not located in the parts read.
- This note is a research summary, not legal advice.
