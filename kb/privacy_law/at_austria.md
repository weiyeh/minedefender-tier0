---
type: PrivacyLaw
title: "Austria: Datenschutzgesetz (DSG)"
description: "Comprehensive: GDPR plus the Datenschutzgesetz (BGBl. I Nr. 165/1999 as recast by the Datenschutz-Anpassungsgesetz 2018, in force 25 May 2018), enforced by the Datenschutzbehoerde; cookie rule in TKG 2021 section 165(3)."
jurisdiction: "Austria"
code: at
region: Europe
status: comprehensive
law_name: "Bundesgesetz zum Schutz natuerlicher Personen bei der Verarbeitung personenbezogener Daten (Datenschutzgesetz, DSG), BGBl. I Nr. 165/1999, as amended; Telekommunikationsgesetz 2021 (TKG 2021), BGBl. I Nr. 190/2021, section 165"
in_force: "2018-05-25"
regulator: "Datenschutzbehoerde (DSB)"
gdpr_relation: eu-member
official_source: "https://www.ris.bka.gv.at/GeltendeFassung.wxe?Abfrage=Bundesnormen&Gesetzesnummer=10001597"
saved_text: [docs/privacy_law/at/at_dsg_de.html, docs/privacy_law/at/at_dsg_en.pdf, docs/privacy_law/at/at_tkg-2021-s165_de.html]
read_depth: original-language-targeted
breach_notice_regulator: "72 hours (GDPR Art. 33; no national change)"
breach_notice_individuals: "without undue delay if high risk (GDPR Art. 34)"
access_request_deadline: "one month, extendable by two (GDPR Art. 12(3)); trade-secret limit in DSG s. 4(6)"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "14 (DSG s. 4(4))"
dpo_required: "conditional (GDPR Art. 37; DSG s. 5 adds confidentiality rules only)"
registration_required: "no"
data_localization: "none: GDPR Chapter V only"
cross_border_rule: "GDPR Chapter V (adequacy, safeguards, derogations)"
extraterritorial: yes
max_penalty: "GDPR Art. 83 fines; national administrative fine up to EUR 50 000 (DSG s. 62(1)); imprisonment up to one year or 720 day-fines for misuse with intent to enrich or harm (DSG s. 63)"
tags: [privacy-law, at, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Austria: Datenschutzgesetz (DSG)

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note is a working summary for engineering purposes and is not legal advice.

## Status and authoritative source

- Status: comprehensive. The GDPR applies directly; the DSG supplements it. The DSG keeps a constitutional-rank fundamental right to data protection in its Article 1 section 1.
- The DSG was originally the Datenschutzgesetz 2000 (BGBl. I Nr. 165/1999, in force 1 January 2000) and was recast for the GDPR with effect from 25 May 2018. The official database metadata fetched on 2026-11-18 shows the newest in-force parts dated 2024 (the title/amendment-list entry in force 15 July 2024; section 8 in force 29 June 2024; section 9 in force 1 July 2024). No 2025 or 2026 in-force version of any paragraph appeared in the database result.
- Official source: Rechtsinformationssystem des Bundes (RIS). The RIS web site (`www.ris.bka.gv.at`) answered with a bot-check page (HTTP 503) on 2026-11-18, so the text was taken from the government's open-data interface for RIS (`data.bka.gv.at/ris/api`, documents on `ogd.ris.bka.gv.at`).
- Saved: `at_dsg_de.html` is a compilation made on 2026-11-18 of the 77 official per-paragraph documents then in force (each body unmodified, source URL in a comment before each part); it is not a single official file. `at_dsg_en.pdf` is the official bilingual German/English translation from RIS (76 pages). `at_tkg-2021-s165_de.html` holds TKG 2021 sections 165 and 188 only, compiled the same way.
- The plain-text rendering of the German file repeats each sentence twice (the RIS HTML carries a spoken-form duplicate for screen readers).

## Who and what the law covers

- The GDPR and the DSG apply to automated processing of personal data of natural persons and to manual filing systems (DSG s. 4(1)).
- The fundamental right to secrecy of personal data concerning oneself is held by "everyone" (DSG s. 1(1)); whether that wording still protects legal persons is debated (not resolved here).
- Territorial reach follows GDPR Art. 3; no separate national rule was found.

## Lawful bases and consent

- GDPR Arts. 6-7 apply.
- Data on criminal or administrative offences, including suspicion, may be processed only with express statutory authorisation or duty, or where it follows from statutory duties of care or is necessary for legitimate interests and the manner of processing safeguards the person's interests (DSG s. 4(3)).
- Image recording (cameras in private or public space) has its own rules in DSG ss. 12-13.
- Cookie rule: operators of public communications services and providers of information society services must tell the user which personal data will be processed, on what legal basis, for what purposes and for how long; collecting such data is only permitted if the user has actively consented on the basis of clear and comprehensive information; technical storage or access is not prevented where its sole purpose is carrying out a transmission or it is strictly necessary for a service the user expressly requested (TKG 2021 s. 165(3)).

## Rights of the individual

- GDPR rights apply. National limits:
- If rectification or erasure of automated data cannot happen at once because, for economic or technical reasons, it can only be done at certain times, processing must be restricted until then, with the effect of GDPR Art. 18(2) (DSG s. 4(2)).
- The right of access does not as a rule exist where giving the information would endanger a business or trade secret of the controller or a third party (DSG s. 4(6)).
- Complaint to the DSB must be lodged within one year of knowledge and at most three years after the event (DSG s. 24(4)).
- Damages claims go to the civil courts (DSG s. 29).

## Security and breach notification

- GDPR Arts. 32-34 apply unchanged.
- Data secrecy: controller, processor and their staff must keep secret personal data entrusted or accessible to them solely because of their work, unless there is a lawful ground to transmit (DSG s. 6(1)). Staff may transmit data only on express instruction of the employer, and the employer must bind staff by contract to this, to the best of memory of s. 6(2)-(3) (those subsections were located but not re-read line by line).

## Cross-border transfers and data localization

- No national localisation or transfer rule for private controllers was found in the DSG; GDPR Chapter V applies.

## Retention and deletion

- No general national retention period. See DSG s. 4(2) for delayed erasure with interim restriction.
- Image recordings: the DSG's image-processing section sets its own deletion rule (s. 13), not read in detail.

## Governance duties (officer, registration, records, impact assessments)

- DPO: only the GDPR Art. 37 triggers; DSG s. 5 adds a confidentiality duty and right to refuse testimony for the DPO.
- No registration (the former Datenverarbeitungsregister was abolished with the GDPR; from memory).
- The DSB publishes lists of processing that does and does not need a DPIA by ordinance (GDPR Art. 35(4)-(5); the ordinances were not saved).

## Children and sensitive data

- A child's consent to information society services is valid once the child has completed the fourteenth year of age (DSG s. 4(4)).
- Offence data: DSG s. 4(3) above.

## Penalties and enforcement

- The DSB is to apply GDPR Art. 83 proportionately and, especially for first-time infringements, use its corrective powers "in particular by issuing warnings" (DSG s. 11).
- Fines against a legal person where the infringement was committed by a person in a leading position, or enabled by lack of supervision (DSG s. 30(1)-(2)).
- National administrative offence, fine up to EUR 50 000, where the act is not already a GDPR Art. 83 infringement: intentionally obtaining unlawful access to a data processing, intentionally transmitting data in breach of data secrecy, obtaining data by false pretences, unlawful image processing, refusing inspection; attempt is punishable (DSG s. 62(1)-(2)).
- Crime: using, disclosing or publishing personal data entrusted through one's occupation or unlawfully obtained, with intent to enrich or to harm: imprisonment up to one year or a fine up to 720 day-rates (DSG s. 63).
- Cookie/TKG: failing to inform users contrary to TKG 2021 s. 165(3) is an administrative offence under TKG 2021 s. 188 (the saved text lists it in the paragraph with a fine ceiling of EUR 50 000, s. 188(4); the exact item number was not noted).

## What MineDefender must build

- Everything in the [EU GDPR build list](eu_european-union.md#what-minedefender-must-build) applies.
- Age threshold for self-consent in Austria is 14: the age gate and parental-consent flow must be configurable per country (DSG s. 4(4)).
- A signed confidentiality (data secrecy) undertaking for every employee and contractor with access to customer data, plus a rule that data leaves the company only on documented instruction (DSG s. 6).
- A "pending erasure, restricted" state for data that can only be deleted in batch windows (for example backups), blocking all use in the meantime (DSG s. 4(2)).
- Any access-request redaction based on trade secrets must be justified and logged per request (DSG s. 4(6); GDPR Art. 12(4)).
- Device/app storage and any collection of personal data through the customer's terminal needs an active opt-in with information on data, legal basis, purposes and storage period, unless strictly necessary for the requested service (TKG 2021 s. 165(3)).
- Access controls and audit logs that can show whether a staff member intentionally obtained unlawful access, because that is separately punishable (DSG s. 62(1)).
- Breach notifications and DPIA prior consultation go to the Datenschutzbehoerde; notices in German (GDPR Art. 12(1), Art. 33).

## Open points and uncertainty

- Worked mainly from the German text; the English PDF was saved but only its header was checked.
- DSG s. 6(2)-(4), s. 13 and s. 30 details are summarised partly from memory.
- The exact item of TKG 2021 s. 188 that penalises s. 165(3) breaches, and whether the DSB or the telecom authority enforces it, was not pinned down; in practice the DSB handles cookie complaints (secondary knowledge).
- Whether anything changed in 2025-2026 by a law not yet consolidated in RIS was not separately searched.
