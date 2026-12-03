---
type: PrivacyLaw
title: "Norway: Personal Data Act (personopplysningsloven)"
description: "Comprehensive; GDPR applies through the EEA Agreement and the Personal Data Act of 15 June 2018 no. 38, in force since 2018-07-20; regulator is the Norwegian Data Protection Authority (Datatilsynet)."
jurisdiction: "Norway"
code: no
region: Europe
status: comprehensive
law_name: "Act of 15 June 2018 no. 38 relating to the processing of personal data (personopplysningsloven), LOV-2018-06-15-38, which incorporates Regulation (EU) 2016/679"
in_force: "2018-07-20"
regulator: "Datatilsynet (Norwegian Data Protection Authority); appeals to Personvernnemnda (Privacy Appeals Board)"
gdpr_relation: eea-member
official_source: "https://lovdata.no/dokument/NL/lov/2018-06-15-38"
saved_text: [docs/privacy_law/no/no_personopplysningsloven_no.html, docs/privacy_law/no/no_personal-data-act_en.html, docs/privacy_law/no/no_ekomloven-kap3_no.html]
read_depth: targeted
breach_notice_regulator: "without undue delay and where feasible within 72 hours (GDPR Art. 33(1), incorporated by section 1)"
breach_notice_individuals: "without undue delay when high risk (GDPR Art. 34), with national exceptions (section 16 fourth subsection)"
access_request_deadline: "one month, extendable by two months (GDPR Art. 12(3), incorporated by section 1)"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "13"
dpo_required: "conditional (GDPR Art. 37; section 19 allows regulations to extend the duty)"
registration_required: "no (no registration provision in the Act)"
data_localization: "none: free movement inside the EEA; GDPR Chapter V for third countries"
cross_border_rule: "GDPR Chapter V (adequacy, safeguards, derogations); the King may issue transfer regulations (section 13)"
extraterritorial: yes
max_penalty: "EUR 20,000,000 or 4% of worldwide annual turnover (GDPR Art. 83(5), incorporated by section 1; section 26 extends Art. 83(4) to GDPR Arts. 10 and 24)"
tags: [privacy-law, no, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Norway: Personal Data Act (personopplysningsloven)

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md). This note is not legal advice.

## Status and authoritative source

- Status: comprehensive. Norway is an EEA member, not an EU member; the GDPR "will apply as a law" with the adaptations of the EEA Agreement (section 1).
- Act of 15 June 2018 no. 38, in force 2018-07-20 (section 32, footnote 1). Lovdata's header gives the last amending act as LOV-2021-06-18-124, effective 2022-01-01; no later amendment is listed on the page downloaded on 2026-11-18.
- Authoritative text: Lovdata, https://lovdata.no/dokument/NL/lov/2018-06-15-38 (Norwegian). The saved Norwegian file is the full-document view, which also contains the Norwegian GDPR text as an annex. Lovdata also publishes an English translation at https://lovdata.no/dokument/NLE/lov/2018-06-15-38 (saved; "last consolidated" LOV-2021-06-18-124).
- Cookie rule: the Electronic Communications Act of 13 December 2024 no. 76 (ekomloven), section 3-15; chapter 3 of that act is saved in Norwegian.
- Regulator: Datatilsynet (section 20); appeals go to the Privacy Appeals Board (section 22).

## Who and what the law covers

- Controllers and processors established in Norway, wherever processing takes place (section 4 first subsection).
- Controllers and processors not established in the EEA that offer goods or services to, or monitor the behaviour of, data subjects in Norway (section 4 second subsection).
- In a conflict the GDPR takes precedence over other statutes (section 2).
- Svalbard and Jan Mayen are covered only if regulations say so (section 4 fourth subsection).

## Lawful bases and consent

- GDPR Arts. 6 and 7 apply unchanged through section 1.
- Special category data in employment may be processed when necessary for employment law duties or rights (section 6).
- National identity numbers and other unique identifiers may be processed only where there is a legitimate need for definite identification and the method is necessary (section 12).
- Cookies and similar device storage or access require prior information (what data, purpose, who processes) and consent that meets the GDPR standard; exceptions only for pure transmission and for what is strictly necessary to deliver a service the user expressly requested (ekomloven section 3-15, read in Norwegian).

## Rights of the individual

- GDPR Arts. 12 to 22 apply through section 1.
- National exceptions to information and access: national security, crime prevention, information that must be kept secret, internal preparatory documents, and others (section 16 first subsection). A refusal of access must be reasoned in writing with the precise legal basis (section 16 third subsection).
- Research and archiving exceptions (section 17).
- Non-pecuniary damages may be awarded in addition to GDPR Art. 82 compensation (section 30).

## Security and breach notification

- GDPR Arts. 32 to 34 apply through section 1.
- The duty to tell individuals about a breach does not apply where that would reveal information covered by section 16 first subsection a, b and d (section 16 fourth subsection).

## Cross-border transfers and data localization

- GDPR Chapter V applies; no national localisation rule in the Act.
- The King may issue regulations on transfers to third countries (section 13).

## Retention and deletion

- No national retention period in the Act; GDPR Art. 5(1)(e) storage limitation and Art. 17 apply through section 1.

## Governance duties (officer, registration, records, impact assessments)

- GDPR Arts. 30, 35 to 39 apply. Regulations may extend the duty to designate a data protection officer (section 19). The officer has a statutory duty of secrecy (section 18).
- Regulations may require prior consultation or prior approval for some processing (section 14).

## Children and sensitive data

- Age of consent for information society services is 13 (section 5).
- Criminal conviction data: GDPR Art. 9(2)(a) and (c) to (f) and sections 6, 7 and 9 apply correspondingly (section 11).

## Penalties and enforcement

- GDPR Art. 83 fines apply through section 1; Art. 83(4) is extended to breaches of GDPR Arts. 10 and 24 (section 26 first subsection).
- Public authorities can also be fined (section 26 second subsection).
- A fine must be paid within four weeks of becoming final; courts can review all aspects (section 27).
- Limitation period of five years after the violation ended (section 28).
- Daily coercive fines for non-compliance with orders (section 29).

## What MineDefender must build

- Implement everything listed in the [EU GDPR](eu_european-union.md) note; the items below are the Norwegian additions (section 1).
- Set the minimum age for consent-based sign-up to 13 and require parental consent below that (section 5; GDPR Art. 8).
- Do not use the Norwegian national identity number (fødselsnummer) as a customer identifier unless definite identification is really needed (section 12).
- On Norwegian-facing web and app surfaces, set no cookies or device identifiers beyond the strictly necessary before GDPR-grade consent, and state what is stored, why, and who processes it (ekomloven section 3-15).
- When refusing an access request, send a written refusal that cites the precise legal basis (section 16 third subsection).
- Keep evidence of accountability measures (GDPR Art. 24), because Norway makes Art. 24 breaches directly finable (section 26 first subsection).
- Budget for non-pecuniary damages claims in incident planning (section 30).
- Name an EU/EEA representative if the company has no EEA establishment (GDPR Art. 27 via section 4 second subsection and section 1).

## Open points and uncertainty

- The national act was read by section in the Lovdata English translation (sections 1-6, 12, 16, 19, 26-32 closely, the rest by heading); the Norwegian text is binding. The English page shows the same last consolidation (2022-01-01) as the Norwegian one.
- The personal data regulations (personopplysningsforskriften) issued under sections 13, 14, 15, 19 and 29 were not saved or read.
- Ekomloven section 3-15 was read in Norwegian only (no official English text was located); Lovdata's header gives entry into force 2025-01-01 and last amendment LOV-2025-12-22-128 effective 2026-07-01.
- Camera surveillance and employee monitoring rules sit in other acts and regulations and were not reviewed.
