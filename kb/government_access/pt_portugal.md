---
type: GovernmentAccessLaw
title: "Portugal: government access to data"
description: "The Constitution requires a judge's order to enter a home and bars interference with communications outside criminal proceedings; the Public Prosecutor (as 'judicial authority') can order any holder of stored data, including a hosting service, to preserve or produce it."
jurisdiction: "Portugal"
code: pt
region: Europe
constitutional_home_protection: "yes (Constitution art. 34(1)-(3): entry only by order of the competent judicial authority; night entry restricted)"
constitutional_communications_secrecy: "yes (Constitution art. 34(1) and (4); art. 32(8) voids evidence obtained by intrusion; art. 35 on data)"
home_search_authority: "judge: Code of Criminal Procedure (CPP) art. 177(1), as republished 2007 (currency not confirmed)"
home_search_warrantless_exceptions: "consent (documented); flagrante delicto for an offence punishable by prison; terrorism or violent or highly organised crime with imminent danger to life, then validated by the judge (CPP arts. 174(5)-(6), 177(2)-(4))"
provider_content_authority: "mixed: 'competent judicial authority' (prosecutor in the inquiry, judge otherwise) for production and seizure of stored data (Cybercrime Law 109/2009 arts. 14, 16); judge for e-mail and similar records (art. 17) and for data revealing private life (art. 16(3))"
provider_metadata_authority: "judge: traffic and location records (CPP art. 189(2); Cybercrime Law art. 18(2)-(3)); retention of traffic data itself needs Supreme Court authorisation (Law 32/2008 art. 6 as amended by Law 18/2024, secondary)"
provider_subscriber_data_authority: "prosecutor: competent judicial authority (Cybercrime Law art. 14(4))"
hosted_service_in_scope: "yes: 'service provider' includes any entity that processes or stores data on behalf of users, and orders lie against 'whoever has availability or control' of data (Cybercrime Law arts. 2(d), 12, 14)"
interception_authority: "judge: investigating judge on the Public Prosecutor's application (Cybercrime Law art. 18(2); CPP arts. 187-190)"
interception_capability_duty: "unknown: electronic communications law not read"
data_retention_mandate: "yes: 1 year for subscriber identification, other base data and source IP addresses, electronic communications providers; general traffic and location retention struck-down in 2022 and now only by court order (Law 32/2008 arts. 4, 6; Constitutional Court ruling 268/2022; Law 18/2024, secondary)"
intelligence_access_without_court: "unknown: Organic Law 4/2017 gave intelligence officers access to telecom data; the Constitutional Court struck its art. 4 and part of art. 3 (ruling 464/2019); the surviving authorisation procedure was not read"
gag_order: "yes: a holder ordered to preserve data must keep the measure confidential (Cybercrime Law art. 12(4))"
notice_to_person: "required-after (Law 32/2008 art. 9 as amended by Law 18/2024: within 10 days, deferrable by the investigating judge; secondary source)"
compelled_decryption: "no (none found; a production order cannot be addressed to the suspect or defendant: Cybercrime Law art. 14(5))"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported (not researched in depth)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Portugal_2005?lang=en", "https://files.diariodarepublica.pt/1s/2009/09/17900/0631906325.pdf", "https://files.diariodarepublica.pt/1s/2007/08/16600/0584405954.pdf", "https://www.tribunalconstitucional.pt/tc/acordaos/20220268.html", "https://www.tribunalconstitucional.pt/tc/acordaos/20190464.html", "https://www.mlgts.pt/xms/files/site_2018/Newsletters/2024/Alteracao_da_regulacao_do_acesso_a_metadados_referentes_a_comunicacoes_eletronicas_para_fins_de_investigacao_criminal_-_Legal_Alert_ML_-PT-.pdf", "https://www.garrigues.com/pt/pt-PT/news/portugal-aprova-nova-lei-regula-o-acesso-metadados-referentes-comunicacoes-eletronicas-fins", "https://portugal.gov.pt/pt/gc25/comunicacao/comunicados/mais-protecao-para-as-vitimas-mais-eficacia-na-investigacao-governo-aprova-dois-projetos-de-lei-no-dominio-da-justica-penal"]
saved_text: [docs/government_access/pt/pt_lei-109-2009-cibercrime-original_pt.pdf, docs/government_access/pt/pt_codigo-processo-penal-republicacao-2007_pt.pdf, docs/government_access/pt/pt_tc-acordao-268-2022_pt.html]
tags: [government-access, pt, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Portugal: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/pt_portugal.md).

This is a working summary for engineering planning, not legal advice. Important limit: the consolidated Portuguese texts could not be opened today (the official consolidated database needs a browser and the prosecutors' legislation site timed out). The Cybercrime Law was read in its original 2009 gazette text and the Code of Criminal Procedure in its 2007 official republication. Later amendments were not read, so every article cited from those two texts may have changed.

## Plain summary

In Portugal the Public Prosecutor leading a criminal inquiry can order us to preserve the hosted copy and to hand over specific stored data; refusing is punishable as disobedience, and we must keep a preservation order confidential. A judge is needed for the more intrusive steps: intercepting communications, obtaining traffic or location records of communications, and seizing e-mail. Your home has strong constitutional protection: entry generally needs a judge's order, with exceptions for consent, a person caught in the act, and imminent danger in terrorism or violent crime cases. Portugal's Constitutional Court struck down blanket retention of traffic data in 2022. The biggest caveat is that we could not read the current consolidated statutes, so this note has low confidence.

## Constitutional protection of the home and of communications

Constitution of the Portuguese Republic (English text on Constitute, read today):

- Art. 34(1): "Personal homes and the secrecy of correspondence and other means of private communication shall be inviolable."
- Art. 34(2): entry into a citizen's home "may only be ordered by the competent judicial authority" and only in the cases and forms laid down by law.
- Art. 34(3): no entry at night without consent, except in flagrante delicto or with judicial authorisation for especially violent or highly organised crime, including terrorism and trafficking in persons, arms or narcotics.
- Art. 34(4): public authorities may not interfere with correspondence or telecommunications "save in such cases as the law may provide for in relation to criminal proceedings".
- Art. 32(8): evidence obtained by improper intrusion into the home, correspondence or telecommunications is null and void.
- Art. 35: protection of personal data in computer use.

Art. 34(4) is why the Constitutional Court refused intelligence services access to traffic data (see below). The EU Charter and CJEU case law also apply: see the [EU layer](eu_european-union.md).

## Search and seizure in the home

Code of Criminal Procedure (CPP), 2007 republication (Diario da Republica, 29 August 2007):

- Art. 174(2)-(4): a search is ordered where there are indications that objects related to a crime or a person to be detained are in a reserved place; it is authorised or ordered by the "competent judicial authority", and the order is valid for 30 days.
- Art. 1(b): "judicial authority" means the judge, the investigating judge and the Public Prosecutor, each for the acts within its competence.
- Art. 177(1): a search of an inhabited house "may only be ordered or authorised by the judge" and carried out between 07:00 and 21:00, on pain of nullity.
- Art. 177(2): at night only for terrorism or especially violent or highly organised crime, documented consent, or flagrante delicto for an offence punishable by more than 3 years.
- Art. 177(3): a home search may also be ordered by the Public Prosecutor or carried out by the criminal police in the cases of art. 174(5): terrorism or violent or highly organised crime with well-founded indications of an imminent crime endangering life; documented consent; arrest in flagrante delicto for an offence punishable by prison.
- Arts. 174(6) and 177(4): a police search without consent and outside flagrante delicto must be reported immediately to the investigating judge for validation, on pain of nullity.

Computers and stored data, Cybercrime Law (Law 109/2009, original text): art. 15: a search of a computer system is authorised or ordered by the competent judicial authority (30-day validity); the police may search without prior authorisation with documented consent or in terrorism or violent crime cases with imminent danger. Art. 16: seizure of data; police seizures must be validated by the judicial authority within 72 hours; data likely to reveal personal or intimate matters must be presented to the judge. Art. 17: only a judge may authorise seizure of e-mail or similar communication records.

## Access to data held by a service provider

Cybercrime Law (Law 109/2009, original text):

- Art. 2(d): "service provider" is any entity that lets users communicate through a computer system "as well as any other entity that processes or stores computer data on behalf of" such a provider or its users. A hosting service is covered.
- Art. 12 (expedited preservation): the competent judicial authority orders "whoever has availability or control" of specific stored data, including traffic data, to preserve them, for up to three months, renewable up to one year. The police may order it with authorisation or in urgency. Art. 12(4): the holder must preserve at once and "ensure the confidentiality" of the measure.
- Art. 13: a provider under a preservation order must indicate other providers through which the communication passed.
- Art. 14 (production order): the competent judicial authority orders whoever has availability or control of specific data to communicate them or allow access, "on pain of punishment for disobedience". Art. 14(4): providers may be ordered to give customer or subscriber data other than traffic or content data (service type, identity, address, numbers, billing, equipment location under the contract). Art. 14(5): the order cannot be addressed to the suspect or defendant. Art. 14(6): not for systems used by lawyers, doctors, banks or journalists.
- Traffic and location records of communications: CPP art. 189(2): only by order of the judge, for the offences of art. 187(1).

In the inquiry phase the "competent judicial authority" is in general the Public Prosecutor, so stored data and subscriber data can be demanded from Tier 0 without a judge, while personal or intimate content must go before the judge (art. 16(3)).

## Interception and real-time collection

Cybercrime Law art. 18(2): interception and recording of data transmissions may be authorised only during the inquiry "by reasoned order of the investigating judge and on application of the Public Prosecutor". Art. 18(3): it may cover content or only traffic data. CPP art. 187 gives the same rule for telephone interception (offences punishable by more than 3 years and listed others; up to three months, renewable), and art. 189(1) extends it to e-mail and other data transmission. CPP art. 252-A: judicial and police authorities may obtain cell location data to avert danger to life, reporting to the judge within 48 hours. Any duty on providers to keep interception capability was not read.

## Data retention duties

Law 32/2008 required providers of publicly available electronic communications services to keep traffic and location data for one year. The Constitutional Court, ruling 268/2022 of 19 April 2022 (decision read today), declared unconstitutional with general binding force art. 4 read with art. 6, and art. 9 in so far as it did not provide for notifying the person that their retained data had been accessed. According to law-firm summaries of Law 18/2024 of 5 February 2024 (Morais Leitao; Garrigues), the one-year period now applies only to subscriber identification data, other base data and source IP addresses; traffic and location data may be retained only with judicial authorisation, given within 72 hours by a panel of the criminal sections of the Supreme Court of Justice, for serious crime. The duty is on electronic communications providers; nothing found extends it to a hosting service. See also the [EU layer](eu_european-union.md).

## Intelligence and national security access

Organic Law 4/2017 allowed officers of the intelligence services (SIS and SIED) to access telecommunications and internet data. Constitutional Court ruling 464/2019 (decision read today) declared unconstitutional art. 4 (access to traffic data), for breach of art. 34(4) of the Constitution among others, and art. 3 in so far as it allowed access to base and equipment-location data for national defence and internal security in general; it left standing access to base and location data for preventing sabotage, espionage, terrorism, proliferation and highly organised crime. The surviving authorisation procedure and the oversight bodies were not read.

## Secrecy, notice and transparency

- Cybercrime Law art. 12(4): the holder must keep a preservation measure confidential. Criminal inquiries may be under investigative secrecy (CPP; not read in detail).
- Notice: per Garrigues, Law 32/2008 art. 9 as amended requires the person to be notified within 10 days of the order transmitting retained data; the investigating judge may defer it at the prosecutor's request until at most 10 days after the inquiry closes. CPP art. 176(1): a copy of a search order is handed to the person who has the place.
- No rule on transparency reports was found.

## Compelled decryption and assistance

No duty to hand over keys or passwords was found in the texts read. The production order (which includes allowing access to the system) cannot be directed at the suspect or defendant (Cybercrime Law art. 14(5)). No encryption licensing was found.

## Cross-border requests

- Budapest Convention: party. Law 109/2009 art. 1 states that it adapts domestic law to the Council of Europe Convention on Cybercrime, and its chapter IV governs international cooperation; the ratification date was not checked against the Council of Europe table (site blocked). Second Additional Protocol: not confirmed.
- Cybercrime Law art. 25: foreign authorities may, without a request to Portugal, access publicly available data stored in Portugal, or data stored in Portugal with the lawful and voluntary consent of the person legally authorised to disclose them.
- e-Evidence: the Government approved a bill on 1 June 2026 to apply Regulation (EU) 2023/1543 and transpose Directive (EU) 2023/1544, amending the Cybercrime Law (Government communique, read today); a search result lists it as Law 55/2026 of 20 August 2026 (not opened). See the [EU layer](eu_european-union.md).
- No US CLOUD Act executive agreement with Portugal was found.

## What MineDefender must build

- An intake check that identifies the issuing authority and phase: Public Prosecutor order for preservation and production (Cybercrime Law arts. 12, 14), judge's order for interception, communications traffic records and e-mail (art. 18(2); CPP art. 189(2); art. 17).
- A preservation hold of up to three months, renewable to one year, that freezes specific data without deletion and is kept confidential (art. 12(3)-(5)); this fits the owner rule that we never delete on a timer.
- A production export limited to the "specific and determined" data named in the order (art. 14(1)-(2)), with a subscriber-data export for art. 14(4).
- A per-request audit record, and a delayed-notice queue because of the confidentiality duty in art. 12(4).
- A check that the order is not directed at a customer who is the suspect (art. 14(5)) or at protected professional systems (art. 14(6)); flag these for legal review.
- Confirmation that the instance is not an electronic communications service, so that the one-year retention of identification data and IP addresses (Law 32/2008 art. 6 as amended) does not apply; if it did, it would conflict with "we keep nothing unless you ask".
- An intake for European Production and Preservation Orders and a designated establishment or legal representative (Law 55/2026, not read).
- Transparency counters; no prohibition found (unverified).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Portugal.** If you use the hosted copy, your connection records are stored by us in Portugal. In a criminal investigation the Public Prosecutor or a judge can order us to preserve them and to hand over specific data, and we can be punished if we refuse. A judge's order is generally needed for interception and for the most private material. We may be required to keep a preservation order confidential, so we may not be able to tell you at the time. We check each order, hand over only what it names, and keep a record.

**Your data in your home in Portugal.** If you use LocalDefender, we hold nothing and cannot hand anything over. The Portuguese Constitution says your home is inviolable. A search of your home generally needs a judge's order and must take place by day. The exceptions are your documented consent, a person caught in the act of a crime, and cases of terrorism or violent or highly organised crime where a serious crime is imminent, which a judge must review afterwards.

## Open points and uncertainty

- Unverified currency: CPP arts. 174, 177, 187, 189, 252-A (read as republished in 2007) and Cybercrime Law arts. 2, 12 to 18, 25 (read as published in 2009). Law 79/2021 and Law 55/2026 are known to have amended the Cybercrime Law and were not read.
- Law 18/2024 and the amended Law 32/2008 were not read in the gazette; the description comes from two law-firm summaries.
- Unverified: interception-capability duties in the Electronic Communications Law (Law 16/2022); the intelligence services' current access procedure and its oversight; Second Additional Protocol status; any state-secret or investigative-secrecy gag beyond art. 12(4).
- Whether MineDefender's stored connection metadata would be treated as ordinary stored data (art. 14(1), prosecutor) or as communications traffic data (judge) is our reading, not a court ruling.
- Practice reports were not researched.
- No draft wording should be used before a Portuguese lawyer confirms the current text.
