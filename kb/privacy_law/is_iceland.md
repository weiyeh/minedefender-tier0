---
type: PrivacyLaw
title: "Iceland: Act on Data Protection and the Processing of Personal Data (No 90/2018)"
description: "Comprehensive; GDPR applies through the EEA Agreement and Act No 90 of 27 June 2018, in force since 2018-07-15; regulator is the Data Protection Authority (Persónuvernd)."
jurisdiction: "Iceland"
code: is
region: Europe
status: comprehensive
law_name: "Act on Data Protection and the Processing of Personal Data, No 90 of 27 June 2018 (Lög um persónuvernd og vinnslu persónuupplýsinga nr. 90/2018), which incorporates Regulation (EU) 2016/679"
in_force: "2018-07-15"
regulator: "Persónuvernd (Icelandic Data Protection Authority)"
gdpr_relation: eea-member
official_source: "https://www.althingi.is/lagas/nuna/2018090.html"
saved_text: [docs/privacy_law/is/is_act-90-2018_en.pdf]
read_depth: targeted
breach_notice_regulator: "without undue delay and where feasible within 72 hours (Art. 27 second paragraph; GDPR Art. 33)"
breach_notice_individuals: "without undue delay when high risk (Art. 27 third paragraph; GDPR Art. 34)"
access_request_deadline: "one month, extendable by two months (GDPR Art. 12(3), incorporated by Art. 2)"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "13"
dpo_required: "conditional (GDPR Art. 37, incorporated by Art. 2; Art. 35 of the Act was not read closely)"
registration_required: "conditional (authorisation needed only for financial information agencies and creditworthiness processing, Art. 15)"
data_localization: "none: free movement inside the EEA; GDPR Chapter V for third countries"
cross_border_rule: "GDPR Chapter V (adequacy, safeguards, derogations), incorporated by Art. 2"
extraterritorial: yes
max_penalty: "ISK 2.4 billion or 4% of worldwide annual turnover, whichever is higher (Art. 46 third paragraph); imprisonment up to three years for serious offences by natural persons (Art. 48)"
tags: [privacy-law, is, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Iceland: Act on Data Protection and the Processing of Personal Data (No 90/2018)

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md). This note is not legal advice.

## Status and authoritative source

- Status: comprehensive. Iceland is an EEA member; the GDPR is given the force of law in Iceland with the EEA adaptations (Art. 2), and its text is attached to the Act.
- Act No 90 of 27 June 2018; the translation header states "Entered into force on 15 July 2018".
- Authoritative text: the consolidated Icelandic law collection of the Althingi, https://www.althingi.is/lagas/nuna/2018090.html. That site returned HTTP 403 (a browser challenge) to both curl and WebFetch on 2026-11-18, so the Icelandic original could not be saved.
- Saved instead: the English translation published by Persónuvernd on its island.is pages (announced 2020). It says it "is published for information only" and that the Icelandic text prevails.
- Regulator: Persónuvernd, the Data Protection Authority (Art. 1 second paragraph; Chapter VII).

## Who and what the law covers

- Controllers and processors established in Iceland, wherever the processing is carried out (Art. 7 first paragraph).
- Controllers and processors not established in the EEA that offer goods or services to, or monitor, data subjects in Iceland (Art. 7 second paragraph).
- Such a controller or processor must designate a representative in the EEA or an EFTA state, subject to the GDPR Art. 27 exceptions (Art. 7 third paragraph).
- Journalism, art and literature are largely exempt (Art. 6).

## Lawful bases and consent

- Lawful bases follow GDPR Art. 6 (Art. 9 of the Act).
- The controller must be able to demonstrate consent; a consent request inside a wider document must be clearly distinguishable; consent may be withdrawn at any time; tying a contract to unnecessary consent weighs heavily against "freely given" (Art. 10 first to fourth paragraphs).
- A personal identification number (kennitala) may be used only if the purpose is objective and necessary to ensure secure identification; the Authority may prohibit or order its use (Art. 13).
- Electronic surveillance must have objective reasons; surveillance material may not be passed on or further processed without consent, except to the police, and must be deleted when there are no longer objective grounds to keep it (Art. 14).

## Rights of the individual

- Information and access rights under GDPR Arts. 13 to 15, with exceptions where urgent interests of natural persons override them (Art. 17 first to third paragraphs).
- Other GDPR rights (rectification, erasure, restriction, portability, objection, automated decisions) apply through Art. 2 and Arts. 20 to 22 of the Act (Art. 20 concerns rectification; Arts. 21 and 22 were located by heading only).

## Security and breach notification

- Appropriate technical and organisational security measures (Art. 27 first paragraph).
- Notify Persónuvernd without undue delay and where feasible within 72 hours, with reasons for any delay; processors notify the controller without undue delay (Art. 27 second paragraph).
- Communicate high-risk breaches to data subjects without undue delay (Art. 27 third paragraph).

## Cross-border transfers and data localization

- GDPR Chapter V applies through Art. 2; no localisation rule was found in the Act.

## Retention and deletion

- GDPR storage limitation applies (Art. 8, which restates the GDPR Art. 5 principles).
- Surveillance material must be deleted when no objective grounds remain to keep it (Art. 14 third paragraph, point 3).

## Governance duties (officer, registration, records, impact assessments)

- Processor contracts and sub-processor authorisation (Art. 25).
- Records of processing, with the under-250-employees exemption unless the processing is risky, not occasional, or includes sensitive or criminal data (Art. 26).
- Impact assessment and prior consultation (Arts. 29, 30).
- Authorisation from the Authority is required to operate a financial information agency or to process creditworthiness information for disclosure (Art. 15).
- The data protection officer is bound by professional secrecy (Art. 36).

## Children and sensitive data

- Consent by a child for information society services is valid from age 13; below that the holder of parental responsibility must consent and the controller must make reasonable efforts to verify this (Art. 10 fifth paragraph).
- Sensitive data rules are in Art. 11; criminal offence data may be processed by private bodies only with explicit consent or for legitimate interests that evidently override the person's rights, and shared only with explicit consent subject to a narrow exception (Art. 12 third and fourth paragraphs).

## Penalties and enforcement

- Administrative fines from ISK 100,000 up to ISK 1.2 billion or 2% of worldwide turnover for controller and processor obligations (Art. 46 second paragraph).
- From ISK 100,000 up to ISK 2.4 billion or 4% of worldwide turnover for breaches of principles, consent conditions and data subject rights (Art. 46 third paragraph).
- Daily fines up to ISK 200,000 for ignoring orders (Art. 45).
- Serious intentional offences for profit by a natural person: imprisonment up to three years (Art. 48 first paragraph).

## What MineDefender must build

- Implement everything listed in the [EU GDPR](eu_european-union.md) note; the items below are the Icelandic specifics (Art. 2).
- Keep demonstrable proof of each consent and present the consent request separately from the terms of service (Art. 10 first and second paragraphs).
- Do not make the security service conditional on consent to selling data, because tying weighs against free consent (Art. 10 fourth paragraph).
- Provide withdrawal of consent at any time (Art. 10 third paragraph).
- Set the minimum age for consent-based sign-up to 13 with parental consent verification below it (Art. 10 fifth paragraph).
- Do not collect the Icelandic kennitala unless it is objectively necessary for secure identification (Art. 13).
- Run the 72-hour breach clock to Persónuvernd and record reasons for any late notification (Art. 27 second paragraph).
- Notify customers without undue delay of high-risk breaches (Art. 27 third paragraph).
- Maintain a record of processing; do not rely on the small-company exemption because continuous network metadata recording is not occasional (Art. 26).
- Use written processor contracts and get authorisation before adding sub-processors (Art. 25).
- Designate an EEA or EFTA representative if the company has no EEA establishment (Art. 7 third paragraph).
- If the product's monitoring of a home network counts as electronic surveillance of household members or guests, do not pass that material to third parties without the consent of the person concerned (Art. 14 third paragraph, point 2); see open points.

## Open points and uncertainty

- The Icelandic original could not be downloaded (HTTP 403 from althingi.is). The note relies on the Authority's English translation, which may predate later amendments; the amendment history could not be checked against the consolidated Icelandic text.
- Whether Art. 14 (electronic surveillance) reaches a home network monitoring box is uncertain; the Act's definition of electronic surveillance (Art. 3) was not analysed in depth.
- The Icelandic cookie rule (in the electronic communications legislation) was not located or saved.
- Arts. 21 to 24, 28 to 35 and 37 to 44 were located by heading only.
- Two files from a failed attempt, `docs/privacy_law/is/is_log-90-2018_is.html` and its `.txt`, contain only the 403 challenge page and should be deleted; they are not the law.
