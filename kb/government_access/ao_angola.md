---
type: GovernmentAccessLaw
title: "Angola: government access to data"
description: "Articles 33 and 34 of the Constitution make the home and communications inviolable and require a judicial ruling to interfere with communications; a 2017 law obliges operators and main hosting providers to retain traffic and location data and release it only on a judge's reasoned order."
jurisdiction: "Angola"
code: ao
region: Africa
constitutional_home_protection: "yes (Constitution 2010, Art 33)"
constitutional_communications_secrecy: "yes (Constitution 2010, Art 34: interference only by ruling of the appropriate judicial authority)"
home_search_authority: "mixed: public prosecutor in the preparatory investigation phase, judge in later phases, Lei n.º 2/14 Art 2(1); judge for searches touching correspondence and private communications, Art 2(3) (currency after the 2020 Code of Criminal Procedure not confirmed)"
home_search_warrantless_exceptions: "urgent cases with documented consent, flagrante delicto, or serious signs of an imminent crime endangering life, validated within 48 hours (Lei n.º 2/14 Art 3); Constitution Art 33(2) also names flagrante delicto and emergencies"
provider_content_authority: "judge: Constitution Art 34(2); interception by reasoned order of the competent magistrate, Lei n.º 7/17 Art 37; Lei n.º 11/20 Art 23(1)"
provider_metadata_authority: "judge: transmission of retained traffic and location data only by reasoned order of the competent judicial magistrate, Lei n.º 7/17 Art 36(1)"
provider_subscriber_data_authority: "unknown: 'base data' are excluded from the blocking rule in Lei n.º 7/17 Art 35(3); authority not stated in the provisions read"
hosted_service_in_scope: "likely: Lei n.º 7/17 Chapter III Sections II and III apply to publicly available electronic communications operators and 'prestadores de armazenagem principal' (main hosting providers) established in Angola (Art 2(3)); the term's definition was not found"
interception_authority: "judge: 'autorização judicial', Lei n.º 11/20 Art 23(1); reasoned order of the competent magistrate, Lei n.º 7/17 Arts 37, 39"
interception_capability_duty: "yes: publicly available electronic communications operators must install lawful interception systems at their own expense (Lei n.º 7/17 Art 37(1))"
data_retention_mandate: "yes: 12 months traffic, location and related data, operators and main hosting providers (Lei n.º 7/17 Art 23); 6 months hosting records, main hosting providers (Art 33(1))"
intelligence_access_without_court: "no: intelligence and State security bodies need prior authorisation of the competent magistrate (Lei n.º 7/17 Art 39); a 2024 National Security Law reportedly adds powers without court approval (Freedom House), not read"
gag_order: "unknown: confidentiality duties exist (Lei n.º 7/17 Art 20(1); Lei n.º 11/20 Art 32) but no express ban on telling the customer was found"
notice_to_person: "unknown (data subject cannot object to retention or transmission, Lei n.º 7/17 Art 34(2); no notice rule found)"
compelled_decryption: "unknown (none found in the laws read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2025 says a 2024 National Security Law allows restriction of telecommunications without court approval and grants additional surveillance powers; due process violations reported as common"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Angola_2010?lang=en", "https://lex.ao/docs/assembleia-nacional/2014/lei-n-o-2-14-de-10-de-fevereiro/", "https://lex.ao/docs/assembleia-nacional/2020/lei-n-o-11-20-de-23-de-abril/", "https://lex.ao/docs/assembleia-nacional/2017/lei-n-o-7-17-de-16-de-fevereiro/", "https://freedomhouse.org/country/angola/freedom-net/2025", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, ao, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Angola: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ao_angola.md).

## Plain summary

Angola's Constitution makes the home inviolable and allows public authorities to interfere with private communications only by a ruling of the appropriate judicial authority. On the laws read, retained traffic and location data may be handed over only on a judge's reasoned order, and interception needs judicial authorisation. Home searches are ordered by the public prosecutor during the investigation phase and by a judge later, and police may search without authorisation in defined urgent cases. The largest caveat for a hosted service is the 2017 network protection law: operators and main hosting providers must keep traffic and location data for twelve months and destroy it afterwards, which conflicts with MineDefender's rules. Practice is reported to fall short of the written law. This note is research, not legal advice.

## Constitutional protection of the home and of communications

Constitution of 2010 (Constitute Project English text, read today). Article 33: "The home shall be inviolable"; no one may enter or search a home without consent except "when provided with a warrant from the appropriate authority issued for legally prescribed cases", "in the case of flagrante delito or in emergency situations in order to provide assistance". Article 34: "The secrecy of correspondence and other means of private communication, namely postal, telegraphic, telephone and telematic communications, shall be inviolable"; interference "shall only be permitted by means of a ruling by the appropriate judicial authority under the terms of the law".

## Search and seizure in the home

Lei n.º 2/14 of 10 February (Lei Reguladora das Revistas, Buscas e Apreensões; unofficial transcription at lex.ao, read today in Portuguese). In the preparatory investigation phase searches are ordered or authorised "por despacho do magistrado do Ministério Público competente", and in later phases by the judge (Art 2(1)); searches bearing on correspondence and private communications, including at telecommunications services, are ordered by the judge (Art 2(3)); orders are valid for 30 days (Art 2(6)). Criminal police may search without authorisation in urgent cases where there is documented consent, flagrante delicto, or serious signs of an imminent crime gravely endangering life, and must report within 48 hours for validation (Art 3). Home searches take place between 6:00 and 19:00 unless the occupier consents or Art 3 applies (Art 9). Seizure of correspondence is authorised or ordered by the judge (Art 17). No computer-specific search rule was found in this law. Whether the 2020 Code of Criminal Procedure (Lei n.º 39/20) replaced these rules was not confirmed.

## Access to data held by a service provider

Lei n.º 7/17 of 16 February (Lei de Protecção das Redes e Sistemas Informáticos; lex.ao transcription, read today):

- An operator or information society service provider that holds traffic and location data needed as evidence must give control of the data or access to the system "aos Magistrados Judiciais ou do Ministério Público" (Art 22).
- Retained data stay blocked and are unblocked only for transmission in a criminal investigation "mediante despacho fundamentado do magistrado competente" (Art 35(3)); transmission "só pode ser autorizada por despacho fundamentado pelo Magistrado Judicial competente" (Art 36(1)).
- Data controllers must "ordenar a conservação expedita de dados", preserved for up to six months (Art 20(1)-(2)).
- Scope: the retention and transmission rules apply to publicly available electronic communications operators and "prestadores de armazenagem principal" established in Angola (Art 2(3)). "Prestador de serviço" is defined widely to include any entity that processes or stores data on behalf of users (Art 4(aa)).
- Lei n.º 11/20 Art 31 requires private persons to give criminal police access to data in private video surveillance systems on presentation of an authorisation or a warrant "emitido pelo Ministério Público ou pelo Titular do Órgãos de Polícia Criminal".

## Interception and real-time collection

Lei n.º 11/20 of 23 April (cell identification or location and electronic surveillance; lex.ao, read today): "O acompanhamento, o rastreio e a interceptação de comunicações telefónicas e telemáticas depende de autorização judicial" (Art 23(1)), under the criminal procedure regime (Art 23(2)). Decisions on cell location and electronic surveillance must be in writing; where surveillance is in a private place the decision lies with the Public Prosecutor (Art 6(3)). Lei n.º 7/17 Art 37: publicly available operators "são obrigados a instalar, à expensas próprias" lawful interception systems and to intercept when required by reasoned order of the competent magistrate.

## Data retention duties

Operators and main hosting providers must retain traffic, location and related data identifying the subscriber or user "por um período de 12 (doze) meses" from the end of the communication (Lei n.º 7/17 Art 23); categories are listed in Arts 24-31. Main hosting providers must keep for six months the origin country, name, address and IP of the data supplier and hosting dates (Art 33(1)). Retaining content is prohibited (Art 33(2)). At the end of the period operators must destroy the data unless a judge orders preservation (Art 38(1)). The data subject cannot object (Art 34(2)). No court ruling striking these rules down was found.

## Intelligence and national security access

Operators must give intelligence and State security bodies access for interception "mediante autorização prévia do Magistrado competente" (Lei n.º 7/17 Art 39). Freedom House reports that a National Security Law signed in August 2024 allows the government to restrict telecommunications "without court approval" in unspecified exceptional circumstances and grants additional surveillance powers; that law was not read.

## Secrecy, notice and transparency

Controllers must keep data confidential (Lei n.º 7/17 Art 20(1)) and bodies handling surveillance data must guarantee secrecy (Lei n.º 11/20 Art 32). No express prohibition on informing the customer, no notification duty and no rule on transparency reports was found. Criminal procedure secrecy (segredo de justiça) may apply; not read.

## Compelled decryption and assistance

No key-disclosure or decryption duty was found in the three laws read. Lei n.º 7/17 Art 8 obliges network operators to guarantee technical and security conditions for transmission; it is headed "Encriptação" but imposes no licensing of encryption.

## Cross-border requests

Angola is not listed as a party or signatory to the Budapest Convention (Wikipedia list as of May 2026; coe.int refused access). No CLOUD Act agreement is listed by the US Department of Justice. Lei n.º 7/17 applies to acts against data located in Angola wherever committed (Art 2(2)(c)).

## What MineDefender must build

- Retention and destruction conflict, flag: if Tier 0 is a "prestador de armazenagem principal", Lei n.º 7/17 Arts 23 and 33 require 12-month and 6-month retention, and Art 38 requires destruction at the end of the period. The first conflicts with "we keep nothing unless you ask" and the second with the owner rule that we never delete on a timer. Counsel must settle scope before deployment; this may mean not deploying an instance in Angola.
- Intake check: transmission of retained data needs a reasoned order of a judicial magistrate (Art 36(1)); access under Art 22 may be requested by a judicial or Public Prosecutor magistrate; search orders come from the Public Prosecutor or a judge depending on the phase and expire after 30 days (Lei n.º 2/14 Art 2).
- Secure electronic transmission channel with strong encryption for handing data over (Art 36(2)).
- Per-request audit record; customer notification where not barred by procedural secrecy, with a delayed-notice queue until counsel confirms.
- Transparency counters by order type.
- Interception-system duty (Art 37) applies to publicly available electronic communications operators; confirm we are not one.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Angola.** We hold only connection metadata. The Constitution allows the authorities to interfere with private communications only by a ruling of a judicial authority, and the law says retained traffic and location data may be handed over only on a judge's reasoned order. Angolan law generally requires operators and main hosting providers to keep such data for twelve months. Reports say practice does not always follow the written law.

**Your data in your home in Angola.** We hold nothing from your LocalDefender. Your home is inviolable under the Constitution. A search generally needs an order from the public prosecutor or a judge, and takes place by day. Police may search without prior authorisation in urgent cases, for example with your consent, when someone is caught in the act, or where life is in imminent danger, and must then have the search validated.

## Open points and uncertainty

- All three statutes were read in an unofficial transcription (lex.ao), not the Diário da República.
- Whether Lei n.º 2/14 remains in force alongside the Code of Criminal Procedure of 2020, and that Code's rules on digital evidence and interception: not read.
- Definition of "prestador de armazenagem principal" and whether a hosted metadata store qualifies: not found.
- National Security Law of 2024: reported by Freedom House, not read.
- Subscriber data authority, decryption, notice and gag rules: unknown.
- Budapest status from a secondary source.
