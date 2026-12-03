---
type: PrivacyLaw
title: "El Salvador: Ley para la Protección de Datos Personales"
description: "Comprehensive: Decreto Legislativo 144 of 2024-11-12, published in the Diario Oficial on 2024-11-15, in force since 2024-11-23; regulator is the Agencia de Ciberseguridad del Estado (ACE)."
jurisdiction: "El Salvador"
code: sv
region: Americas
status: comprehensive
law_name: "Ley para la Protección de Datos Personales, Decreto Legislativo No. 144, Diario Oficial No. 219, Tomo 445, 15 de noviembre de 2024"
in_force: "2024-11-23"
regulator: "Agencia de Ciberseguridad del Estado (ACE)"
gdpr_relation: modelled-on-gdpr
official_source: "https://transparencia.mh.gob.sv/downloads/pdf/700-UAIP-LY-2024-14993.pdf"
saved_text: [docs/privacy_law/sv/sv_decreto-144-lpdp_diario-oficial_es.pdf]
read_depth: original-language-targeted
breach_notice_regulator: "72 hours from knowledge, to the ACE and to the Fiscalía General de la República (Art. 25)"
breach_notice_individuals: "72 hours from knowledge (Art. 25)"
access_request_deadline: "20 working days, extendable by up to 20 more (Art. 20)"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "not specified (progressive capacity principle, Art. 26)"
dpo_required: "yes (Art. 15)"
registration_required: "conditional (Art. 45: cross-border flows must be reported with database registration information)"
data_localization: "none: transfers conditioned on adequate protection and consent"
cross_border_rule: "recipient country must meet the Law's principles or international standards, plus prior consent of the data subject; ACE must be informed (Arts. 44-45)"
extraterritorial: unclear
max_penalty: "fine up to 40 monthly minimum wages of the commerce sector (Art. 57)"
tags: [privacy-law, sv, americas, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# El Salvador: Ley para la Protección de Datos Personales

Back to the [privacy law index](README.md).

## Status and authoritative source

- Verified: approved by the Legislative Assembly on 12 November 2024 and published in the Diario Oficial of 15 November 2024 (Tomo 445, No. 219), in the same issue as the Ley de Ciberseguridad y Seguridad de la Información (Decreto 143). It entered into force eight days after publication (Art. 64), that is 23 November 2024.
- Source saved: the full Diario Oficial issue as hosted by the Ministry of Finance transparency portal (transparencia.mh.gob.sv), an official government host. The Diario Oficial site and jurisprudencia.gob.sv returned HTTP 403; the Assembly site did not connect.
- The PDF is a scan with an embedded OCR text layer. The extracted text has many character errors, so quotations are avoided and article numbers were read from context. Spanish only.

## Who and what the law covers

- Any natural or legal person, public or private, that processes personal data, manually or by automated means or through third parties (Art. 2).
- Public bodies are subject specifically to Title III (Art. 2, second paragraph; Arts. 46-49).
- Exclusions include credit history processing under its own law (Art. 3).

## Lawful bases and consent

- Consent must be express and may be verbal, written or by unequivocal signs, provided it is recorded by physical, electronic or other technological means (Art. 26).
- Sensitive data need written consent by signature or equivalent (Art. 26) and express, unequivocal consent with a warning that the person may refuse (Art. 37).
- Revocation at any time, without retroactive effect, through quick, simple and free mechanisms (Art. 29); the delegate resolves a revocation request within five working days (Art. 30).
- The ACE can require proof that consent was obtained (Art. 54).
- Privacy notice with mandatory content, including the use of cookies (Art. 24).

## Rights of the individual

- "ARCO-POL" rights: access (Art. 8), rectification (Art. 9), cancellation or erasure (Arts. 10-11), opposition (Art. 12), limitation (Art. 13), portability (Art. 14).
- Portability: receive data in a structured, commonly used, machine-readable and interoperable format and have it transmitted to another controller, where processing is based on consent and automated; migration must be quick and free (Art. 14).
- Response within 20 working days, extendable for justified cause by up to 20 more (Art. 20).

## Security and breach notification

- Controllers must keep the security measures set by the governing entity and guarantee integrity, availability and confidentiality (Art. 36).
- On learning of a security breach at any stage of processing, notify the ACE, the Fiscalía General de la República and the affected data subjects within a maximum of 72 hours, and start an exhaustive review in the same period (Art. 25).

## Cross-border transfers and data localization

- Transfers abroad only where the receiving country meets at least the Law's principles or international standards; if not, the exporter must guarantee equivalent treatment; prior consent of the data subject is required in any case, subject to treaty exceptions; Central American integration treaties are carved out (Art. 44).
- Controllers may ask the ACE's opinion, and cross-border flows must in any case be made known to it (Art. 45).

## Retention and deletion

- Processing limited to the purpose for which consent was given (Art. 34(a)); erasure on request under Arts. 10-11.

## Governance duties (officer, registration, records, impact assessments)

- Appoint a data protection delegate who handles ARCO-POL requests (Arts. 15-16).
- Follow the ACE's binding policies (Art. 35). The ACE had three months from entry into force to issue policies and guides, and obligated subjects three months from their issuance to adapt (Art. 60).

## Children and sensitive data

- Children's consent follows the principle of progressive exercise of faculties; no fixed age (Art. 26). Best interests of the child (Art. 42).
- Sensitive data rules (Arts. 37-39); creating databases of sensitive data in breach of the Law is prohibited (Art. 59(a)).

## Penalties and enforcement

- Infringements are minor, serious or very serious (Art. 56). Very serious ones include transferring data without consent, commercializing personal data without the data subject's consent, reversing pseudonymization without consent, and processing after revocation (Art. 56, items 6-10 of that list).
- Fines: 1-10 monthly minimum wages (minor), 11-25 (serious), 26-40 (very serious), commerce sector wage (Art. 57), plus additional measures (Art. 58).
- Prohibition on using, transferring, sharing or commercializing data in breach of the Law (Art. 59(d)).

## What MineDefender must build

- Express consent capture with durable electronic proof that can be produced to the ACE (Arts. 26, 54).
- Free, simple revocation resolved within five working days (Arts. 29-30).
- A Spanish privacy notice that also discloses cookies (Art. 24).
- ARCO-POL request handling with a 20-working-day clock (Art. 20).
- Machine-readable, interoperable export and direct transfer to another controller at no cost (Art. 14).
- A 72-hour breach clock with three recipients: ACE, the Attorney General's office and affected customers (Art. 25).
- Security controls aligned with ACE policies (Arts. 35-36).
- A named data protection delegate (Art. 15).
- For hosting outside El Salvador or any foreign buyer: adequacy check, the customer's prior consent, and a report of the flow to the ACE (Arts. 44-45).
- The data-sale feature must be driven by the customer's own recorded consent, because commercializing personal data without the data subject's consent is a very serious infringement (Art. 56; Art. 59(d)).
- No re-identification of pseudonymized data without consent (Art. 56).

## Open points and uncertainty

- OCR noise: sub-paragraph letters and some article boundaries may be misread; verify against a clean copy from diariooficial.gob.sv.
- Whether the ACE has issued its policies and a registration procedure under Arts. 45 and 60 was not verified.
- Territorial reach over foreign controllers is not explicit in the parts read.
- This note is a research summary, not legal advice.
