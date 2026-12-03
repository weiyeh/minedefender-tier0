---
type: PrivacyLaw
title: "Venezuela: no general data protection law (constitutional habeas data and sectoral rules)"
description: "Sectoral: Venezuela has no enacted general personal data protection law as of 2026-11-18; protection rests on Constitution arts. 28 and 60, Supreme Tribunal case law and sectoral statutes; no data protection authority exists."
jurisdiction: "Venezuela"
code: ve
region: Americas
status: sectoral
law_name: "No general law. Constitution of 1999 arts. 28, 48 and 60; Ley Especial contra los Delitos Informáticos (2001); Ley de Infogobierno (2013); Ley sobre Mensajes de Datos y Firmas Electrónicas (2001)"
in_force: "n/a"
regulator: "none"
gdpr_relation: none
official_source: "https://www.asambleanacional.gob.ve/leyes/sancionadas/ley-de-infogobierno"
saved_text: []
read_depth: not-read
breach_notice_regulator: "none"
breach_notice_individuals: "none"
access_request_deadline: "none by statute (habeas data action, Constitution art. 28)"
erasure_right: limited
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified"
dpo_required: "no (no general law)"
registration_required: "no (no general law)"
data_localization: "none: no general rule found"
cross_border_rule: "No general rule"
extraterritorial: no
max_penalty: "unknown (criminal penalties under the computer crimes law; amounts not verified)"
tags: [privacy-law, ve, americas, sectoral]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Venezuela: no general data protection law (constitutional habeas data and sectoral rules)

Back to the [privacy law index](README.md).

This note is an engineering summary, not legal advice. No legal text was saved for
Venezuela; every statement below rests on secondary sources or general knowledge and is
marked as such.

## Status and authoritative source

- Status: sectoral. No enacted general personal data protection statute and no dedicated
  bill in progress were found.
- What was searched on 2026-11-18: Spanish-language web searches for a data protection law
  or bill in the National Assembly in 2025 and 2026. Result: no dedicated bill. Secondary
  sources (a law-firm handbook, news reports) mention a 2026 to 2027 legislative plan with
  cybersecurity, telecommunications and "digital rights" items, bills on artificial
  intelligence and cybersecurity, and a January 2026 decree creating a national cyber
  defence and security centre (Gaceta Oficial 6.977 Extraordinario of 28 January 2026).
  None is a general data protection law.
- The National Assembly's "leyes sancionadas" page was reachable but its search returned
  HTTP 403, so the absence of a law is inferred from secondary sources.
- Constitutional base (from general knowledge, text not saved): art. 28 gives every person
  the right to access information and data about themselves or their property in official
  or private records, to know the use and purpose, and to ask a court for updating,
  rectification or destruction of erroneous data or data that unlawfully affect their
  rights (habeas data); art. 48 protects the secrecy of private communications; art. 60
  protects honour, private life, intimacy and confidentiality and says the law shall limit
  the use of information technology to guarantee them.
- Case law (from general knowledge, not verified here): the Constitutional Chamber of the
  Supreme Tribunal of Justice has set out data protection principles (consent, purpose,
  quality, security, among others) in habeas data decisions, commonly cited as decision
  1318 of 4 August 2011.
- Sectoral statutes (from general knowledge, texts not saved): Ley Especial contra los
  Delitos Informáticos of 2001, which criminalises violation of the privacy of personal
  data and of communications and the unlawful disclosure of personal data; Ley de
  Infogobierno of 2013 for public-sector information systems; Ley sobre Mensajes de Datos y
  Firmas Electrónicas of 2001; banking and telecommunications secrecy rules.
- Regulator: none.

## Who and what the law covers

- No general statute. The habeas data right covers data in official or private records
  (Constitution art. 28, general knowledge).

## Lawful bases and consent

- No statutory list of lawful bases. Consent and purpose principles are reported to derive
  from Constitutional Chamber case law (general knowledge, not verified).

## Rights of the individual

- Access to one's data, knowledge of their use and purpose, and court-ordered updating,
  rectification or destruction (Constitution art. 28, general knowledge). The procedure is
  governed by the organic law of the Supreme Tribunal (general knowledge).
- No statutory response deadlines for controllers were found.

## Security and breach notification

- No breach notification duty was found. Unauthorised access to, or disclosure of,
  personal data may be a criminal offence under the computer crimes law (general
  knowledge; article numbers not verified).

## Cross-border transfers and data localization

- No general rule was found.

## Retention and deletion

- No general rule was found; destruction can be ordered by a court (Constitution art. 28,
  general knowledge).

## Governance duties (officer, registration, records, impact assessments)

- None under a general law.

## Children and sensitive data

- No general rule was found. Child protection legislation (LOPNNA) protects children's
  privacy (general knowledge, not verified).

## Penalties and enforcement

- No administrative data protection fines. Criminal penalties under the computer crimes
  law and civil liability apply; amounts not verified (`unknown`).

## What MineDefender must build

- No Venezuelan general data protection statute currently imposes build requirements;
  apply the company's baseline (GDPR-level) controls to Venezuelan customers as a matter of
  policy.
- Provide access to the customer's data and information on its use and purpose, and
  correction and destruction on request, since courts can order them (Constitution art.
  28).
- Record consent and purpose for each use, which matches the principles reported from
  Constitutional Chamber case law (general knowledge).
- Protect connection metadata as private communications data and prevent unauthorised
  disclosure, given the constitutional secrecy of communications and criminal exposure
  (Constitution art. 48; Ley Especial contra los Delitos Informáticos, general knowledge).
- Check sanctions and export-control constraints separately before offering any service or
  data sale involving Venezuela; they are outside this note.
- Re-check the Gaceta Oficial before launch, because digital-rights and cybersecurity bills
  are on the legislative agenda (secondary sources).

## Open points and uncertainty

- No Venezuelan legal text was downloaded or read in this pass; all article references are
  from general knowledge and should be verified against the Gaceta Oficial.
- `official_source` is `unknown` because no official host for the constitutional or
  sectoral texts was confirmed reachable.
- The content and stage of the reported "Ley de Derechos Digitales" and cybersecurity
  bills are unknown; one of them could introduce data protection duties.
- The citation of Constitutional Chamber decision 1318/2011 is from memory.
