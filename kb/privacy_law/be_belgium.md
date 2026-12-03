---
type: PrivacyLaw
title: "Belgium: Law of 30 July 2018 on the protection of natural persons with regard to the processing of personal data"
description: "Comprehensive: GDPR plus the framework Law of 30 July 2018 (in force 5 September 2018) and the Law of 3 December 2017 creating the Data Protection Authority (APD/GBA)."
jurisdiction: "Belgium"
code: be
region: Europe
status: comprehensive
law_name: "Loi du 30 juillet 2018 relative a la protection des personnes physiques a l'egard des traitements de donnees a caractere personnel / Wet van 30 juli 2018 betreffende de bescherming van natuurlijke personen met betrekking tot de verwerking van persoonsgegevens (Moniteur belge 5.9.2018, C-2018/40581)"
in_force: "2018-09-05"
regulator: "Autorite de protection des donnees / Gegevensbeschermingsautoriteit (APD/GBA)"
gdpr_relation: eu-member
official_source: "https://www.ejustice.just.fgov.be/eli/loi/2018/07/30/2018040581/justel"
saved_text: [docs/privacy_law/be/be_wet-loi-30-juli-2018_nl-fr.pdf]
read_depth: original-language-targeted
breach_notice_regulator: "72 hours (GDPR Art. 33; no national change)"
breach_notice_individuals: "without undue delay if high risk (GDPR Art. 34)"
access_request_deadline: "one month, extendable by two (GDPR Art. 12(3))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "13 (Law Art. 7)"
dpo_required: "conditional: GDPR Art. 37, plus private bodies processing for or receiving data from a federal public authority where high risk (Law Art. 21)"
registration_required: "no"
data_localization: "none: GDPR Chapter V only"
cross_border_rule: "GDPR Chapter V (adequacy, safeguards, derogations)"
extraterritorial: yes
max_penalty: "GDPR Art. 83 fines; criminal fines EUR 250 to 15 000 (Law Art. 222) and EUR 500 to 30 000 (Art. 223), before the statutory surcharge multiplier"
tags: [privacy-law, be, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Belgium: Law of 30 July 2018 on the protection of natural persons with regard to the processing of personal data

Back to the [privacy law index](README.md). Applies together with the [EU GDPR](eu_european-union.md).

This note is a working summary for engineering purposes and is not legal advice.

## Status and authoritative source

- Status: comprehensive. The GDPR applies directly; the Law of 30 July 2018 (the "framework law") supplements it and transposes Directive (EU) 2016/680. It entered into force on the day of publication in the Moniteur belge, 5 September 2018 (Law Art. 281), and repealed the Law of 8 December 1992 (Art. 280).
- The Data Protection Authority was set up by the separate Law of 3 December 2017, substantially reformed by a law of 25 December 2023 (from memory; that law was not saved).
- Official source: Moniteur belge / Belgisch Staatsblad and its consolidated database Justel on `ejustice.just.fgov.be`. That site answered curl with a JavaScript bot-protection page on 2026-11-18, so the consolidated text could not be downloaded. Saved instead: the Authority's own copy of the Moniteur belge publication (`be_wet-loi-30-juli-2018_nl-fr.pdf`, 69 pages, Dutch and French in two columns), which is the text as originally published, without later amendments.
- Known later change not in the saved file: the cookie rule was moved into this Law as Article 10/2 by the Law of 21 December 2021 (from memory; verify in Justel).
- No official English translation exists; Dutch, French and German are the official languages.

## Who and what the law covers

- Applies to processing in the context of an establishment of a controller or processor on Belgian territory (Law Art. 4 s. 1).
- Applies to data subjects on Belgian territory where a controller or processor not established in the EU offers them goods or services, paid or not, or monitors their behaviour in Belgium (Law Art. 4 s. 2).

## Lawful bases and consent

- GDPR Arts. 6-7 apply.
- Genetic, biometric and health data: the controller must designate the categories of persons with access and describe their function, keep that list available to the authority, and ensure those persons are bound by a legal, statutory or contractual confidentiality duty (Law Art. 9).
- Criminal-conviction and offence data may be processed, among other grounds, for managing one's own litigation, or where the data subject "a autorise explicitement et par ecrit" the processing for specific purposes; the same access list and confidentiality duties apply (Law Art. 10 s. 1-2).

## Rights of the individual

- GDPR rights apply; restrictions under GDPR Art. 23 concern data originating from intelligence, police, judicial and similar authorities (Law Arts. 11-17), which a private company meets only if it receives data from those bodies.
- Cease-and-desist action before the president of the court of first instance (Law Arts. 209 and following; not read).

## Security and breach notification

- GDPR Arts. 32-34 apply unchanged.

## Cross-border transfers and data localization

- No national rule for private controllers; GDPR Chapter V applies.

## Retention and deletion

- No general national retention period.

## Governance duties (officer, registration, records, impact assessments)

- DPO: in addition to GDPR Art. 37, a private body that processes personal data on behalf of a federal public authority, or to which a federal public authority has transferred personal data, must designate a DPO where the processing may create a high risk (Law Art. 21).
- No registration.

## Children and sensitive data

- A child's consent for information society services is lawful from 13 years; below 13 the legal representative consents (Law Art. 7).
- Special data: Arts. 8-10 as above.

## Penalties and enforcement

- The authority's corrective powers under GDPR Art. 58(2) also apply to Arts. 7-10 and 20-24 of the Law (Law Art. 221 s. 1). GDPR Art. 83 fines do not apply to public authorities unless they offer goods or services on a market (Art. 221 s. 2).
- Criminal fine of EUR 250 to 15 000 for a controller, processor, or their employee or agent who, among other things, processes without a legal basis under GDPR Art. 6 (including the consent conditions), breaches GDPR Art. 5 by gross negligence or malice, continues processing after an objection without compelling grounds, transfers data in breach of GDPR Arts. 44-49 by gross negligence or malice, or ignores a corrective measure (Law Art. 222 nos. 1-6).
- Further criminal fines of EUR 500 to 30 000 (Art. 223), EUR 200 to 10 000 (Art. 224), EUR 100 to 10 000 (Art. 226), EUR 100 to 20 000 (Art. 227). Belgian criminal fines are multiplied by statutory surcharges (decimes additionnels, currently a factor of 8; from memory).

## What MineDefender must build

- Everything in the [EU GDPR build list](eu_european-union.md#what-minedefender-must-build) applies.
- Age threshold 13 for Belgian users (Law Art. 7).
- If health, genetic or biometric data could be present, a maintained list of staff roles with access, each with a function description, exportable for the authority, and a contractual confidentiality clause for each person (Law Art. 9).
- Consent records must be especially sound for Belgium, because processing without a valid legal basis, including defective consent, is a criminal offence for the company and its staff (Law Art. 222 no. 1).
- An objection workflow that halts processing immediately unless documented compelling grounds exist (Law Art. 222 no. 3; GDPR Art. 21(1)).
- Transfer controls (data location inventory, standard clauses) are also backed by criminal sanctions here (Law Art. 222 no. 4).
- Notices in Dutch and French (and German for the German-speaking community) for Belgian consumers (GDPR Art. 12(1); language legislation not read).
- Cookie and device-storage consent as in the EU note (Directive 2002/58/EC Art. 5(3); Belgian rule understood to be Law Art. 10/2, not in the saved text).

## Open points and uncertainty

- The saved text is the 2018 publication; amendments since then (including Art. 10/2 and any 2024-2026 changes) were not seen. The consolidated Justel text must be opened in a browser at the official_source address.
- The Law of 3 December 2017 on the Authority, and its 2023 reform, were not saved.
- Read in French from a two-column bilingual PDF; column extraction may have dropped words.
