---
type: PrivacyLaw
title: "Bolivia: no general data protection law (bills pending)"
description: "Pending: Bolivia has no enacted general personal data protection law as of 2026-11-18; protection rests on the Constitution's privacy right and privacy action and on telecommunications rules; draft laws (AGETIC 2024 and a legislative bill) are not enacted; no data protection authority exists."
jurisdiction: "Bolivia"
code: bo
region: Americas
status: pending
law_name: "No general law. Constitution of 2009 arts. 21(2), 130 and 131; Ley N° 164 General de Telecomunicaciones (2011) and Decreto Supremo N° 1793 (2013); draft Ley de Protección de Datos Personales (not enacted)"
in_force: "n/a"
regulator: "none (AGETIC sponsors the draft; ATT supervises telecommunications)"
gdpr_relation: none
official_source: "https://agetic.gob.bo/wp-content/uploads/2024/08/DATOS-PERSONALES-PRESENTACION-ANTEPROYECTO-DE-LEY-2024-firmado.pdf"
saved_text: []
read_depth: not-read
breach_notice_regulator: "none"
breach_notice_individuals: "none"
access_request_deadline: "none by statute (constitutional privacy action available, Constitution arts. 130 and 131)"
erasure_right: limited
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified"
dpo_required: "no (no general law)"
registration_required: "no (no general law)"
data_localization: "none: no general rule found"
cross_border_rule: "No general rule"
extraterritorial: no
max_penalty: "unknown"
tags: [privacy-law, bo, americas, pending]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Bolivia: no general data protection law (bills pending)

Back to the [privacy law index](README.md).

This note is an engineering summary, not legal advice. No legal text was saved for
Bolivia; every statement below rests on secondary sources or general knowledge and is
marked as such.

## Status and authoritative source

- Status: pending. No enacted general personal data protection statute was found.
- What was searched on 2026-11-18: Spanish-language web searches for an approved law in
  2025 and 2026, for the AGETIC draft and for bills in the Plurinational Legislative
  Assembly. Result: secondary sources dated May and August 2026 (a legal tracker and NGO
  material from Fundación InternetBolivia) state that no general law is enacted.
- Drafts: the state e-government agency AGETIC presented an "Anteproyecto de Ley de
  Protección de Datos Personales" in 2024 (document hosted on agetic.gob.bo; the download
  returned HTTP 403 to this environment, so it is not saved; the URL is in
  `official_source` for a person to open). One secondary source refers to a bill numbered
  538/2025-2026 "under treatment" in the Assembly; I could not confirm the number or stage
  on an official site.
- Constitutional base (from general knowledge, text not saved): the 2009 Constitution
  guarantees privacy, intimacy, honour and self-image (art. 21(2)) and provides the "Acción
  de Protección de Privacidad" allowing a person to know, object to, and obtain the
  elimination or rectification of data recorded by any physical, electronic, magnetic or
  computer means in public or private files or databases (arts. 130 and 131).
- Sectoral rules (from general knowledge and secondary sources, texts not saved): Ley N°
  164 General de Telecomunicaciones, Tecnologías de Información y Comunicación of 8 August
  2011 protects the inviolability and secrecy of communications and users' personal data;
  its ICT regulation, Decreto Supremo N° 1793 of 13 November 2013, contains a personal data
  protection article (reported as art. 56) requiring prior express consent and security
  measures for data handled by ICT service providers. Ley N° 1080 de Ciudadanía Digital
  (2018) contains data-handling rules for public digital services.
- Regulator: none dedicated to data protection.

## Who and what the law covers

- No general statute. The constitutional action covers data in public or private files or
  databases (Constitution arts. 130 and 131, general knowledge).
- Telecommunications and ICT providers are covered by the sectoral rules above (Ley 164;
  DS 1793 art. 56, secondary).

## Lawful bases and consent

- No general statutory list of lawful bases. The ICT regulation is reported to require the
  data subject's prior express consent in writing or an equivalent medium (DS 1793 art. 56,
  secondary source, not verified against the text).

## Rights of the individual

- Through the Acción de Protección de Privacidad a person may ask a court to order that
  they be told what data are held and that data be eliminated or rectified (Constitution
  arts. 130 and 131, general knowledge). The action normally requires a prior request to
  the holder of the data.
- No statutory deadlines for access or deletion were found.

## Security and breach notification

- No general breach notification duty was found. Sectoral ICT rules are reported to
  require security measures (DS 1793 art. 56, secondary).

## Cross-border transfers and data localization

- No general rule was found.

## Retention and deletion

- No general rule was found. Elimination can be ordered by a court under the privacy
  action (Constitution art. 131, general knowledge).

## Governance duties (officer, registration, records, impact assessments)

- None under a general law.

## Children and sensitive data

- No general rule was found. The Código Niña, Niño y Adolescente protects children's
  privacy and image (general knowledge, not verified).

## Penalties and enforcement

- No administrative data protection fines exist under a general law. Courts enforce the
  constitutional action; ATT may sanction telecom operators under sector rules (general
  knowledge). Amounts: `unknown`.

## What MineDefender must build

- No Bolivian general data protection statute currently imposes build requirements; apply
  the company's baseline (GDPR-level) controls to Bolivian customers as a matter of policy.
- Obtain and record prior express consent before processing customer data, which matches
  the reported ICT-sector rule (DS 1793 art. 56, secondary).
- Provide access, rectification and deletion on request, since a court can order them
  under the privacy action (Constitution arts. 130 and 131).
- Keep communications metadata confidential and secured, given the secrecy-of-
  communications protection in the telecommunications law (Ley 164, general knowledge).
- Re-check the Gaceta Oficial de Bolivia before launch, because a general law is under
  discussion and would add authority, breach and transfer duties (AGETIC draft 2024).

## Open points and uncertainty

- No Bolivian legal text was downloaded: the AGETIC draft returned HTTP 403 and the
  Constitution, Ley 164 and DS 1793 were not retrieved from an official source in this
  pass. All article references are unverified.
- The bill's number, content and stage in the Assembly are unconfirmed.
- Whether a home-device service that records the customer's own connection metadata falls
  under the telecom and ICT sector rules was not analysed.
- A municipal law on personal data in Coroico is reported by news sources; it has only
  local effect and was not examined.
