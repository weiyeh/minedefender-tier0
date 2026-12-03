---
type: GovernmentAccessLaw
title: "Mozambique: government access to data"
description: "Article 68 of the Constitution makes home and private communications inviolable and requires judicial authority for forced entry; the 2026 cyber laws let the competent judicial authority order any data holder to produce data and oblige providers to keep traffic and location data for one year."
jurisdiction: "Mozambique"
code: mz
region: Africa
constitutional_home_protection: "yes (Constitution 2004, Art 68(1)-(3))"
constitutional_communications_secrecy: "yes (Constitution 2004, Art 68(1), 'except in cases specifically provided for by law')"
home_search_authority: "judge: 'competent judicial authorities', Constitution Art 68(2); data searches by order of the competent judicial authority, Lei 14/2026 Art 21; Code of Criminal Procedure not read"
home_search_warrantless_exceptions: "documented consent; terrorism or violent or highly organised crime with imminent risk to life (Lei 14/2026 Art 21(3)); urgent seizure subject to validation within 72 hours (Art 22(2), (4)); no night entry without consent (Constitution Art 68(3))"
provider_content_authority: "judge: competent judicial authority, production order Lei 14/2026 Art 20(1); interception of content by judicial order, Art 23(2)"
provider_metadata_authority: "mixed: competent judicial authority (Art 20, Art 23); preservation may be ordered by the criminal investigation body in urgent cases (Art 18(2)); Lei 13/2026 Art 39 requires access 'whenever requested by the competent authorities, under the law'"
provider_subscriber_data_authority: "judge: competent judicial authority, Lei 14/2026 Art 20(4)"
hosted_service_in_scope: "yes: Lei 14/2026 Arts 18 and 20 apply to whoever has availability or control of the data, 'namely the service provider'; Lei 13/2026 retention duties apply to intermediary service providers and digital service providers"
interception_authority: "judge: judicial order under the Code of Criminal Procedure regime, Lei 14/2026 Art 23(2)-(3)"
interception_capability_duty: "yes: service providers must enable decryption under a court interception warrant (Lei 13/2026 Art 75, contraventions j-k)"
data_retention_mandate: "yes: 1 year, traffic and location data, intermediary service providers, digital service providers and main storage providers (Lei 13/2026 Arts 37(2), 39(2), 40(2); contraventions Art 75 l-n)"
intelligence_access_without_court: "unknown: Lei 13/2026 Art 2(2) excludes defence, internal security and State security activities from that law; intelligence statutes not read"
gag_order: "yes: holder must ensure confidentiality of a preservation order (Lei 14/2026 Art 18(4))"
notice_to_person: "unknown (none found in Lei 14/2026)"
compelled_decryption: "provider (Lei 13/2026 Art 75(k): failure to take measures permitting decryption under a court interception warrant is a contravention; production orders may not be addressed to a suspect, Lei 14/2026 Art 20(7))"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Mozambique_2007?lang=en", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, mz, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Mozambique: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/mz_mozambique.md).

## Plain summary

Mozambique's Constitution makes the home and private communications inviolable and says entry against a person's will may be ordered only by the competent judicial authorities. Two laws of 1 July 2026, on cyber security (Lei n.º 13/2026) and cyber crimes (Lei n.º 14/2026), now govern data. The competent judicial authority can order whoever controls data, expressly including service providers, to preserve it, produce it or give access to it; the police can order preservation alone in urgent cases. The largest caveat for a hosted service is a duty on intermediary and digital service providers to keep traffic and location data for one year, which conflicts with "we keep nothing unless you ask". This note is research, not legal advice.

## Constitutional protection of the home and of communications

Constitution of 2004 (Constitute Project English text, read today), Article 68: "The home and the correspondence or other forms of private communication shall be inviolable, except in cases specifically provided for by law" (1); "Entry into the home of a citizen against the citizen's will may be ordered only by the competent judicial authorities" in the instances and by the procedures established by law (2); "Nobody shall enter the home of any person during the night without that person's consent" (3).

## Search and seizure in the home

The Code of Criminal Procedure (Lei n.º 25/2019) was not read today; its rules on house searches apply by reference (Lei 14/2026 Art 21(6)). For data, Lei n.º 14/2026 (Lei dos Crimes Cibernéticos, Boletim da República I Série n.º 123 of 1 July 2026; the gazette copy saved under docs/privacy_law/mz was read today, in Portuguese): the competent judicial authority "autoriza ou ordena por despacho" a search of a computer system, valid for at most 30 days (Art 21(1)-(2)). The criminal investigation body may search without prior authorisation where the person in control gives documented consent, or in cases of terrorism and violent or highly organised crime with well-founded signs of an imminent crime endangering life; the search must then be reported for validation (Art 21(3)-(4)). Seizure of data needs judicial authorisation, but police may seize during a lawful search or "quando haja urgência ou perigo na demora", subject to validation within 72 hours (Art 22(1)-(2), (4)). Private or intimate data must be shown to the judge (Art 22(3)).

## Access to data held by a service provider

- Preservation: the competent judicial authority orders "a quem tenha disponibilidade ou controlo desses dados, designadamente ao fornecedor de serviço" to preserve specified data, including traffic data, for up to three months, renewable to a maximum of one year (Art 18(1), (3), (5)). The criminal investigation body may order it with prior authorisation or in urgency, reporting immediately (Art 18(2)).
- Production: the competent judicial authority orders whoever has availability or control of specific data to produce it or allow access, on pain of the crime of disobedience (Art 20(1), (3)). Service providers may be ordered to produce subscriber data: identity, address, numbers, billing and payment data, and type and period of service (Art 20(4)).
- Limits: the order "não pode ser dirigida a suspeito ou arguido" (Art 20(7)) and may not be used against systems used for legal, medical or banking practice (Art 20(8)).
- Lei n.º 13/2026 (Lei de Segurança Cibernética) Art 39(1): intermediary service providers and digital service providers holding traffic and location data needed as evidence must hand over control of the data or allow access to the system "sempre que solicitado pelas autoridades competentes, nos termos da lei".
- "Autoridade judiciária competente" is not defined in the passages read; in Portuguese-model procedure it can mean the judge or the public prosecutor depending on the phase. This was not confirmed for Mozambique.

## Interception and real-time collection

Interception is admissible for crimes under Lei 14/2026 and crimes listed in Art 222 of the Code of Criminal Procedure committed by means of a computer system; it may cover content or only traffic data, "devendo o despacho judicial especificar o respectivo âmbito" (Art 23(1)-(2)); the telephone interception regime of the Code applies (Art 23(3)). Under Lei 13/2026 Art 75 it is a contravention for a service provider to misuse interception resources when executing a court interception warrant (j) or to omit "as medidas necessárias para permitir a desencriptação" of a communication under such a warrant (k).

## Data retention duties

Lei 13/2026: traffic data held by processors and controllers "devem ser preservados por um período mínimo de 1 ano" (Art 37(2)); intermediary and digital service providers must keep traffic and location data needed as evidence for one year from the end of the communication, extendable by judicial decision (Art 39(2)-(3)); publicly accessible intermediary service providers and main storage providers must keep traffic, location and related data identifying the subscriber or user for one year (Art 40(1)-(2)); entities must keep data to identify and locate IP addresses (Art 41). Failure to retain subscriber information or traffic data for one year is a contravention (Art 75 l-n). No court decision on these rules was found. The existing privacy law note records, from a regulator news post, that both laws entered into force on 29 September 2026; that was not re-checked today.

## Intelligence and national security access

Lei 13/2026 does not apply to public administration actions on networks for national defence, internal security and State security (Art 2(2)). The statutes governing the intelligence service (SISE) were not read. Unknown.

## Secrecy, notice and transparency

The recipient of a preservation order "fica obrigado a assegurar a confidencialidade da aplicação da medida processual" (Lei 14/2026 Art 18(4)). No rule on notice to the data subject or on transparency reports was found. Criminal procedure secrecy rules in the Code were not read.

## Compelled decryption and assistance

Providers must take the measures needed to permit decryption under a court interception warrant (Lei 13/2026 Art 75(k)). A production order cannot be addressed to a suspect or accused (Lei 14/2026 Art 20(7)), so the individual is not compelled by that route. No encryption licensing rule was found in the passages read.

## Cross-border requests

Mozambique is listed among states that have ratified the Budapest Convention (Wikipedia list as of May 2026; coe.int refused access, date not confirmed). Lei 14/2026 Chapter IV provides for international cooperation with a permanent contact point (Art 27), allows subscriber-data requests to be sent directly to a foreign service provider under treaties binding Mozambique (Art 20(5)), and lets foreign authorities access data stored in Mozambique without a request when it is publicly available or with the voluntary consent of a person legally authorised to disclose it (Art 31). No CLOUD Act agreement is listed by the US Department of Justice.

## What MineDefender must build

- Retention conflict, flag: Lei 13/2026 Arts 37, 39 and 40 require one year's retention of traffic and location data by intermediary and digital service providers. If Tier 0 is such a provider, a customer's deletion request inside the year could not be honoured for that data. Counsel must decide scope before an instance is deployed; this may mean not deploying in Mozambique.
- Intake check: orders under Lei 14/2026 Arts 18, 20, 21 and 23 must come from the competent judicial authority; a police preservation order under Art 18(2) must state prior authorisation or urgency, and must specify the nature of the data and a period of at most three months (Art 18(3)).
- Preservation hold up to three months, renewable to one year.
- Per-request audit record; a delayed-notice queue for preservation orders (Art 18(4) confidentiality).
- Transparency counters by order type.
- Decryption: Art 75(k) exposes a provider that cannot enable decryption under an interception warrant; confirm with counsel how this applies when keys are held only by the customer.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Mozambique.** We hold only connection metadata. The competent judicial authority can order us to preserve that data, to hand it over or to give access to it, and criminal investigators can order us to preserve it in urgent cases. Mozambican law generally requires providers to keep traffic and location data for one year. We must keep a preservation order confidential.

**Your data in your home in Mozambique.** We hold nothing from your LocalDefender. The Constitution says entry into your home against your will may be ordered only by the competent judicial authorities, and never at night without your consent. Investigators may search a computer system without prior judicial authorisation with your documented consent or in cases of terrorism or violent or organised crime involving imminent danger to life, and must then seek judicial validation.

## Open points and uncertainty

- Code of Criminal Procedure (Lei 25/2019) rules on house searches, telephone interception (Art 222 and following) and who the "autoridade judiciária competente" is at each stage: not read.
- Whether a hosted metadata store is a "Provedor Intermediário de Serviços" or "Provedor de Serviços Digitais" under Lei 13/2026: the definitions annex was not located in the text; unverified.
- Intelligence service powers: unknown.
- Budapest party status from a secondary source.
- No practice source was consulted; "none-reported" means none was found.
