---
type: PrivacyLaw
title: "Luxembourg: Act of 1 August 2018 (CNPD and general data protection framework)"
description: "Comprehensive: GDPR plus the Act of 1 August 2018 on the organisation of the CNPD and the general data protection framework (Memorial A 686 of 16 August 2018); regulator Commission nationale pour la protection des donnees (CNPD)."
jurisdiction: "Luxembourg"
code: lu
region: Europe
status: comprehensive
law_name: "Loi du 1er aout 2018 portant organisation de la Commission nationale pour la protection des donnees et du regime general sur la protection des donnees, Memorial A No 686 of 16 August 2018"
in_force: "2018-08-20"
regulator: "Commission nationale pour la protection des donnees (CNPD)"
gdpr_relation: eu-member
official_source: "https://legilux.public.lu/eli/etat/leg/loi/2018/08/01/a686/jo"
saved_text: [docs/privacy_law/lu/lu_loi-2018-08-01-cnpd_fr.pdf, docs/privacy_law/lu/lu_loi-2018-08-01-cnpd_en.pdf]
read_depth: targeted
breach_notice_regulator: "72 hours (GDPR Art. 33)"
breach_notice_individuals: "without undue delay where high risk (GDPR Art. 34)"
access_request_deadline: "one month, extendable by two months (GDPR Art. 12(3))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "16 (GDPR default; the Act sets no other age)"
dpo_required: "conditional (GDPR Art. 37)"
registration_required: "no (no registration in the GDPR or the Act)"
data_localization: "none: no general localisation duty in the GDPR or the national act"
cross_border_rule: "GDPR Chapter V: adequacy decision, appropriate safeguards (SCC/BCR) or Art. 49 derogations"
extraterritorial: yes
max_penalty: "EUR 20,000,000 or 4% of worldwide annual turnover (GDPR Art. 83(5), Act art. 48); periodic penalty up to 5% of average daily turnover per day (art. 49)"
tags: [privacy-law, lu, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Luxembourg: Act of 1 August 2018 (CNPD and general data protection framework)

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note covers the national act that supplements the GDPR. It is a working summary for engineering planning, not legal advice. The operative parts of the saved text were read in English (official or authority translation) with spot checks against the original.

## Status and authoritative source

Status: comprehensive. The GDPR applies directly; the national act is the Act of 1 August 2018 on the organisation of the National Data Protection Commission and the general data protection framework, published in Memorial A No 686 of 16 August 2018 (header of the saved text). It repealed the Act of 2 August 2002 (references replaced by art. 68). The Act has no commencement article in the pages read; the in-force date of 20 August 2018 is taken from general knowledge of Luxembourg's default rule and secondary sources.

Authoritative source: Legilux, the official journal (https://legilux.public.lu/eli/etat/leg/loi/2018/08/01/a686/jo); the saved French PDF is the Legilux PDF/A of the Memorial publication, that is the text as enacted, not a consolidation. Also saved: the English translation published by the CNPD on its site (the CNPD marks French as the only authentic version). Regulator: CNPD (art. 3-4).

## Who and what the law covers

The Act extends the GDPR's core chapters to processing that falls outside the GDPR and outside the criminal-matters act (art. 1(1)) and excludes purely personal or household activity (art. 1(2)). Title II (the specific national provisions) applies to controllers and processors established in Luxembourg (art. 2).

The GDPR itself reaches controllers and processors established in the Union and those outside it that offer goods or services to, or monitor, people in the Union (GDPR Art. 3); see the [EU GDPR](eu_european-union.md) note.

## Lawful bases and consent

GDPR Art. 6 and 7 apply without national additions for ordinary commercial processing. Processing for journalistic, academic, artistic or literary expression is exempted from several GDPR duties (art. 62). Monitoring of employees is governed by Labour Code article L.261-1 as rewritten by the Act (art. 71).

## Rights of the individual

GDPR Art. 12-22 apply. Processing for scientific or historical research or statistics has its own derogation and safeguard regime (art. 63-65, headings read; from general knowledge it allows derogation from GDPR Art. 15, 16, 18 and 21 subject to listed safeguards).

## Security and breach notification

GDPR Art. 32-34 apply (72 hours to the CNPD). The Act adds a list of additional safeguards only for research and statistics processing (art. 65).

## Cross-border transfers and data localization

GDPR Chapter V applies; the Act adds no localisation rule or extra transfer condition (none in the saved text).

## Retention and deletion

GDPR Art. 5(1)(e) applies; the Act sets no general retention periods.

## Governance duties (officer, registration, records, impact assessments)

GDPR Art. 30, 35, 37-39 apply. The CNPD's investigation and decision procedure is in art. 37-41 and it may impose periodic penalty payments to force delivery of information or compliance with corrective measures (art. 49(1)).

## Children and sensitive data

The Act contains no provision lowering the age for a child's consent, so the GDPR default of 16 applies (GDPR Art. 8(1)). Processing genetic data for the exercise of the controller's rights in labour law and insurance is prohibited (art. 66).

## Penalties and enforcement

The CNPD may impose the GDPR Art. 83 fines, but not on the State or municipalities (art. 48(1)); breaches of GDPR Art. 10 attract the Art. 83(4) tier (art. 48(2)). Periodic penalty payments may reach 5% of average daily turnover of the preceding business year per day (art. 49(1)). Wilfully obstructing the CNPD is punished with eight days to one year of imprisonment and a fine of EUR 251 to 125,000 (art. 51). The CNPD may order publication of its decisions at the sanctioned person's expense once appeals are exhausted (art. 52).

## What MineDefender must build

National requirements (Luxembourg):

- Apply the GDPR default digital age of consent of 16 for users in Luxembourg, since the national act sets no lower age (GDPR Art. 8(1)).
- Be able to deliver any information the CNPD requests and to execute a corrective order by its date, because daily periodic penalties of up to 5% of average daily turnover accrue otherwise (art. 49(1)).
- Never process genetic data for insurance or employment purposes in any data-sale or enrichment feature (art. 66).
- If staff are monitored (for example admin-action logging), follow the Labour Code L.261-1 procedure for informing employees and the staff delegation (art. 71).

Baseline requirements from the GDPR, which apply in Luxembourg unchanged (details in the [EU GDPR](eu_european-union.md) note):

- Record one lawful basis per processing purpose, and where the basis is consent keep a timestamped proof of exactly what was agreed (GDPR Art. 6(1), 7(1)).
- Make withdrawal of consent as easy as giving it, effective for all future processing (GDPR Art. 7(3)).
- Answer access, rectification, erasure, restriction, objection and portability requests within one month, extendable by two further months with notice (GDPR Art. 12(3), 15-21).
- Provide a structured, commonly used, machine-readable export of the data the customer provided, and direct transmission to another controller where technically feasible (GDPR Art. 20).
- Erase on request or when the purpose ends, and pass the erasure or correction on to every recipient of the data, including data buyers (GDPR Art. 17, 19).
- Detect, log and assess personal data breaches so the regulator can be notified within 72 hours and affected individuals without undue delay where the risk is high (GDPR Art. 33, 34).
- Apply encryption, pseudonymisation, access control, resilience and regular testing proportionate to the risk, with data protection by design and by default (GDPR Art. 25, 32).
- Keep a record of processing activities and run a data protection impact assessment before large-scale or systematic monitoring of network metadata (GDPR Art. 30, 35).
- Send personal data outside the EEA only under an adequacy decision, standard contractual clauses or another Chapter V mechanism, and bind every processor by contract (GDPR Art. 28, 44-49).
- For the customer's sale of their own data, treat each buyer and purpose as a separate, explicit, revocable consent and never make it a condition of the service; the GDPR has no dedicated 'data sale' or broker opt-out rule, so consent, purpose limitation and the right to object govern it (GDPR Art. 5(1)(b), 6(1)(a), 7(4), 21).
- If the company has no EU establishment, appoint a representative in the Union (GDPR Art. 27).

## Open points and uncertainty

- The in-force date (20 August 2018) is not stated in the part of the text read and comes from secondary knowledge.
- The saved French text is the original 2018 publication; later amendments to the Act were not searched for in Legilux (the site is a JavaScript application that curl cannot read) and are therefore unverified.
- The cookie rule is in the amended Act of 30 May 2005 on privacy in electronic communications; not saved or read.
- GDPR article references in this note were not re-read here; they rely on the separate [EU GDPR](eu_european-union.md) note.
