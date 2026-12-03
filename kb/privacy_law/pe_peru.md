---
type: PrivacyLaw
title: "Peru: Law 29733 and its 2024 Regulation (DS 016-2024-JUS)"
description: "Comprehensive: Ley N° 29733 de Protección de Datos Personales (2011) with the new Regulation approved by Decreto Supremo N° 016-2024-JUS, in force since 30 March 2025, supervised by the Autoridad Nacional de Protección de Datos Personales (ANPD) of the Ministry of Justice."
jurisdiction: "Peru"
code: pe
region: Americas
status: comprehensive
law_name: "Ley N° 29733, Ley de Protección de Datos Personales (El Peruano, 3 July 2011); Reglamento aprobado por Decreto Supremo N° 016-2024-JUS (El Peruano, 30 November 2024), replacing Decreto Supremo N° 003-2013-JUS"
in_force: "2013-05-08 (Law, full application; from general knowledge); 2025-03-30 (new Regulation)"
regulator: "Autoridad Nacional de Protección de Datos Personales (ANPD), Ministerio de Justicia y Derechos Humanos"
gdpr_relation: modelled-on-gdpr
official_source: "https://www.gob.pe/institucion/anpd/normas-legales/6554453-16-2024-jus"
saved_text: [docs/privacy_law/pe/pe_ley-29733_es.pdf, docs/privacy_law/pe/pe_reglamento-ds-016-2024-jus_es.pdf]
read_depth: original-language-targeted
breach_notice_regulator: "48 hours after becoming aware, for qualifying incidents (Regulation art. 34.1)"
breach_notice_individuals: "within 48 hours, without undue delay, when the incident affects the person's other rights (Regulation art. 34.3)"
access_request_deadline: "20 days (Regulation art. 69.2); 8 days for the information right (art. 69.1); 10 days for rectification, cancellation, opposition (art. 69.3)"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "14 (Regulation arts. 22.2 and 25)"
dpo_required: "conditional (Regulation art. 37.1, phased in by company size)"
registration_required: "yes (Law art. 34; Regulation art. 42.1)"
data_localization: "none: cross-border flows allowed under Law art. 15"
cross_border_rule: "Adequate destination, or the exporter guarantees treatment under Peruvian law through model clauses or similar instruments, or a listed exception (Law art. 15; Regulation arts. 19 and 20)"
extraterritorial: yes
max_penalty: "100 UIT, never above 10% of the previous year's gross annual income (Law art. 39)"
tags: [privacy-law, pe, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Peru: Law 29733 and its 2024 Regulation (DS 016-2024-JUS)

Back to the [privacy law index](README.md).

This note is an engineering summary, not legal advice. It was written from the Spanish
official texts; no official English translation was found; translations are mine.

## Status and authoritative source

- Status: comprehensive. Ley N° 29733, Ley de Protección de Datos Personales, was published
  in El Peruano on 3 July 2011 (date from general knowledge; the saved compilation is the
  "Normas Legales Actualizadas" edition of Editora Perú, the official gazette publisher).
- New Regulation: Decreto Supremo N° 016-2024-JUS, published in El Peruano on 30 November
  2024 (page headers of the saved file). It "enters into force 120 calendar days after its
  publication" (Regulation, Primera Disposición Complementaria Final), that is 30 March
  2025. It replaces the 2013 Regulation (Decreto Supremo N° 003-2013-JUS), according to the
  official news note of the Ministry of Justice.
- Caution on the saved files: `pe_ley-29733_es.pdf` contains the Law followed by the OLD
  2013 Regulation. Only the Law part of that file is current. The current Regulation is
  `pe_reglamento-ds-016-2024-jus_es.pdf`. Both PDFs are two-column gazette layouts; the
  `.txt` renderings made with `pdftotext -layout` interleave columns, so quotations here
  were checked against a column-ordered extraction.
- Regulator: the Autoridad Nacional de Protección de Datos Personales, exercised by a
  directorate-general of the Ministry of Justice and Human Rights (Law art. 39 opening;
  Regulation art. 19.1 names the Dirección General de Transparencia, Acceso a la
  Información Pública y Protección de Datos Personales).
- Phased duties: the data protection officer duty for private companies enters into force
  progressively: 1 year after publication for companies with annual sales above 2,300 UIT,
  2 years for medium companies (1,700 to 2,300 UIT), 3 years for small companies (150 to
  1,700 UIT) and 4 years for micro-enterprises (Regulation, Primera Disposición
  Complementaria Final). Portability (art. 76) also has a deferred start in that
  provision; I did not read its date.
- No amendment of the Regulation in 2025 or 2026 was found by web search.

## Who and what the law covers

- The Law applies to personal data contained or intended to be contained in public or
  private personal data banks whose processing takes place in national territory; data
  banks created by natural persons for purposes exclusively related to private or family
  life are excluded (Law art. 3).
- The Regulation extends scope to: processing in an establishment in Peru; processing by a
  processor, wherever located, on behalf of a controller established in Peru; a controller
  not established in Peru that uses means located in Peru (other than transit), which
  includes offering goods or services directed at data subjects located in Peru and
  activities aimed at analysing their behaviour or profiling them; and cases where Peruvian
  law applies by contract or international law (Regulation, Título Preliminar art. VI,
  items 1 to 4).
- A controller caught by items 3 or 4 must designate a representative in or for Peruvian
  territory as contact point with the Authority; this may be done publicly in the privacy
  policy or by communication to the Authority (Regulation, Título Preliminar art. VII, 7.1
  and 7.2).

## Lawful bases and consent

- Personal data may be processed only with the data subject's consent, unless a law
  authorises it; consent must be "prior, informed, express and unequivocal" (Law art.
  13.5). For sensitive data consent must also be in writing (Law art. 13.6).
- Consent is not required in the cases listed in Law art. 14 (public entities' functions,
  publicly accessible sources, credit solvency data, and further items; only items 1 to 4
  were read).
- The Regulation details express and unequivocal consent (art. 5), informed consent (art.
  6), privacy policies (art. 7), sensitive data (art. 8) and the burden of proof on the
  controller (art. 9).
- The data subject may revoke consent at any time, without prior justification and without
  retroactive effect; revocation follows the same or simpler requirements as the grant
  (Regulation art. 10.1).
- Transfers to third parties within Peru must be formalised and the burden of proof lies on
  the transferor (Regulation arts. 12 to 17; headings read).

## Rights of the individual

- Information, access, portability, updating, rectification, inclusion, suppression or
  cancellation, opposition, and objective treatment (no decisions based solely on automated
  processing) (Regulation arts. 74 to 87; headings read, arts. 69 and 76 read).
- Deadlines: 8 days for the information right; 20 days for access; 10 days for
  rectification, cancellation or opposition, counted from the day after the request
  (Regulation art. 69.1 to 69.3). Extensions are regulated in art. 71 (not read).
- Portability, "as a manifestation of the right of access": the data the person provided,
  "in a structured, commonly used and machine-readable format", and transmission to another
  controller, when processing is based on consent or on a contract (Regulation art. 76.1).
- Direct protection ("tutela") procedure before the Authority after a refusal (Regulation
  arts. 88 to 92).

## Security and breach notification

- Security measures and a security document (Law art. 16, not re-read; Regulation arts. 46
  to 56, headings read).
- The controller must notify the Authority of a security incident that exposes large
  volumes of data, may affect a large number of people, involves sensitive data or causes
  evident harm to other rights, "at the latest within 48 hours after becoming aware";
  later notices must explain the delay (Regulation art. 34.1). Minimum content in art.
  34.2.
- The controller must communicate the incident to the affected person within 48 hours,
  without undue delay, in simple language, when it affects the person's other rights
  (Regulation art. 34.3); no duty where the incident caused no such effect and was fully
  overcome (art. 34.4).
- Incidents in the digital environment must also be notified to the Centro Nacional de
  Seguridad Digital (Regulation art. 34.5).
- Incidents must be documented (Regulation art. 35); the processor has its own duty (art.
  36).

## Cross-border transfers and data localization

- Cross-border flow is allowed only if the destination country maintains adequate
  protection; otherwise the exporter must guarantee that processing follows the Law, with
  listed exceptions (Law art. 15).
- The Authority's directorate determines adequate countries by resolution (Regulation art.
  19.1). The exporter may use model contractual clauses or other legal instruments setting
  at least the same obligations (Regulation art. 20.1).
- No localization rule.

## Retention and deletion

- Suppression or cancellation and its exceptions are in Regulation arts. 82 to 85 (headings
  read). Conservation, backup and recovery controls are in Regulation art. 48 (heading
  read). No numeric general retention period was found in the parts read.

## Governance duties (officer, registration, records, impact assessments)

- Registration: private persons and public entities that create, modify or cancel personal
  data banks must register those acts in the Registro Nacional de Protección de Datos
  Personales (Law art. 34; Regulation art. 42.1).
- Data protection officer ("Oficial de Datos Personales"): must be designated by public
  entities, and by a controller or processor that processes large volumes of personal data
  or may affect a large number of people, and in a further case (Regulation art. 37.1,
  items 1 to 3), on the phased schedule above.
- Impact assessment (Regulation art. 40); dissociation procedure (art. 41); security
  document (art. 47).
- Processors and sub-processors (Regulation arts. 30 to 33).

## Children and sensitive data

- Processing of children's and adolescents' data is lawful with the consent of those who
  hold parental authority or guardianship (Regulation art. 22.1). Persons over 14 and under
  18 may consent themselves if the information is given in language they understand
  (Regulation art. 22.2).
- For digital services directed at persons under 14, parental consent is required; for
  those over 14 and under 18 their own consent suffices (Regulation art. 25.2 and 25.3).
- Sensitive data need written consent (Law art. 13.6; Regulation art. 8).

## Penalties and enforcement

- Minor infractions: 0.5 to 5 UIT; serious: more than 5 up to 50 UIT; very serious: more
  than 50 up to 100 UIT; in no case may the fine exceed 10% of the gross annual income of
  the previous financial year (Law art. 39).
- Infraction catalogue in Regulation arts. 132 to 134; coercive fines art. 130; corrective
  measures art. 122 (headings read).

## What MineDefender must build

- Capture prior, informed, express and unequivocal consent per purpose and keep proof,
  because the burden of proof is on the controller (Law art. 13.5; Regulation arts. 5, 6
  and 9).
- Provide revocation at any time by a mechanism no harder than the grant (Regulation art.
  10.1).
- Publish a privacy policy in Spanish and name in it a representative in or for Peru if
  the company has no Peruvian establishment (Regulation, Título Preliminar art. VII; art.
  7).
- Apply Peruvian rules to customers located in Peru because the service is offered to them
  and analyses behaviour (Regulation, Título Preliminar art. VI, item 3).
- Answer information requests in 8 days, access in 20 days and rectification, cancellation
  and opposition in 10 days (Regulation art. 69).
- Export the data the customer provided in a structured, commonly used, machine-readable
  format and support transmission to another controller (Regulation art. 76.1).
- Detect incidents and notify the Authority within 48 hours with the art. 34.2 content,
  notify affected customers within 48 hours, notify the Centro Nacional de Seguridad
  Digital for digital incidents, and keep an incident register (Regulation arts. 34 and
  35).
- Register the customer data bank in the Registro Nacional de Protección de Datos
  Personales and update it on changes (Law art. 34; Regulation art. 42.1).
- For the data-sale feature, treat each sale as a transfer needing consent, formalise it
  and keep evidence (Regulation arts. 12 to 17).
- For hosting or buyers outside Peru, use an adequate country or model contractual clauses
  binding the importer to the same obligations (Law art. 15; Regulation art. 20.1).
- Designate an Oficial de Datos Personales if large volumes are processed, by the date
  applicable to the company's size (Regulation art. 37.1 and Primera Disposición
  Complementaria Final).
- Carry out an impact assessment and maintain a security document (Regulation arts. 40 and
  47).
- Gate digital accounts at age 14 and collect parental consent below that age (Regulation
  art. 25).
- Collect written consent for any sensitive data (Law art. 13.6).

## Open points and uncertainty

- Whether the Regulation's "days" are working days was not determined from the parts read.
- The Law's publication date and its full-application date are from general knowledge, not
  from the saved text.
- The deferred start date of portability (art. 76) and the third DPO trigger (art. 37.1,
  item 3) were not read to the end.
- Law arts. 14 (items 5 onward), 16 to 33 and 37 to 38, and most Regulation articles
  outside 10, 19, 20, 22, 25, 34, 37, 42, 69 and 76 were read as headings only.
- UIT is set yearly; no currency equivalent is given.
- The saved Law file also contains the repealed 2013 Regulation; do not rely on that part.
