---
type: GovernmentAccessLaw
title: "Tunisia: government access to data"
description: "The 2022 Constitution protects the home and communications; home searches belong to the investigating judge, but Decree-Law 2022-54 lets a prosecutor, a judge or authorised police order any stored data and makes telecom and internet providers retain data for at least two years."
jurisdiction: "Tunisia"
code: tn
region: MENA
constitutional_home_protection: "yes (Constitution 2022, Art. 30)"
constitutional_communications_secrecy: "yes (Constitution 2022, Art. 30)"
home_search_authority: "judge: investigating judge (Code de procédure pénale, Art. 94)"
home_search_warrantless_exceptions: "flagrant crime or délit (police officers, Art. 94(1)); officers delegated by the judge; officials authorised by a special text; state-of-emergency powers (reported)"
provider_content_authority: "mixed: public prosecutor, investigating judge, or judicial police officers authorised in writing (Decree-Law 2022-54, Art. 9)"
provider_metadata_authority: "mixed: same authorities (Decree-Law 2022-54, Art. 9)"
provider_subscriber_data_authority: "mixed: same authorities (Decree-Law 2022-54, Art. 9)"
hosted_service_in_scope: "unclear: the retention and assistance duties bind providers of 'a telecommunications service to the public including internet services' (Art. 5); the Art. 9 order to hand over stored data is not limited to them and reaches any system"
interception_authority: "mixed: public prosecutor or investigating judge, written reasoned decision (Decree-Law 2022-54, Art. 10)"
interception_capability_duty: "unknown: providers must respond to the executing services (Art. 11); a build-capability rule was not read"
data_retention_mandate: "yes: at least 2 years, telecommunications service providers including internet services (Decree-Law 2022-54, Art. 6)"
intelligence_access_without_court: "unknown: state-of-emergency access to devices without court order is reported (US State Department 2023); intelligence statutes not read"
gag_order: "yes: those executing or assisting with orders are bound to secrecy; breach of confidentiality of collection or interception is a crime (Decree-Law 2022-54, Arts. 7, 29, 31)"
notice_to_person: "not-required (no provision in Decree-Law 2022-54)"
compelled_decryption: "both (Decree-Law 2022-54, Art. 28: refusing to hand over data or the means of access to read seized data)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: searches of homes and phones without judicial authorisation (US State Department 2023; Freedom House, Freedom on the Net 2024)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Tunisia_2022?lang=en", "https://legislation-securite.tn/wp-content/uploads/sites/5/2023/11/Decret-loi-n°-2022-54-du-13-septembre-2022.pdf", "https://legislation-securite.tn/latest-laws/loi-n-68-23-du-24-juillet-1968-portant-refonte-du-code-de-procedure-penale/", "http://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/tunisia/", "https://freedomhouse.org/country/tunisia/freedom-net/2024", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: [docs/government_access/tn/tn_decret-loi-2022-54_fr.pdf, docs/government_access/tn/tn_code-procedure-penale_fr.html]
tags: [government-access, tn, mena]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Tunisia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/tn_tunisia.md).

## Plain summary

In Tunisia a search of a home is, as a rule, a matter for an investigating judge, with an exception for police when a crime has just been committed. For data held by a company the rule is looser: a public prosecutor, an investigating judge, or a police officer with written authorisation can order anyone to hand over stored data, traffic data or user data. Telecommunications and internet providers must keep traffic, identity and location data for at least two years. People who help carry out such orders must keep them secret, and nobody is required to tell the customer afterwards. The biggest caveat is that independent reports describe searches of homes and phones without judicial authorisation, in particular under the long-running state of emergency.

## Constitutional protection of the home and of communications

- Constitution of 2022, Art. 30 (read in English translation): "The state protects privacy, the inviolability of the home, and the confidentiality of correspondence, communications, and personal data."
- The article itself states no requirement of a judge's order and no list of exceptions; limits fall under the general limitation clause of the Constitution, which was not analysed here.

## Search and seizure in the home

- Code de procédure pénale (Law 68-23, consolidated French text on the DCAF legislation database, read today), Art. 94: "Les perquisitions domiciliaires sont de la compétence exclusive du juge d'instruction." Exceptions in the same article: judicial police officers in case of flagrant crime or délit; officers delegated by the investigating judge; officials authorised by a special text.
- Art. 95: no search in a dwelling before 6 a.m. or after 8 p.m., except flagrante delicto or entry to arrest an accused or an escaped prisoner.
- Art. 99: the investigating judge may order seizure of any object or correspondence; the prosecutor may have correspondence of the accused seized by requisition.
- Computers: Decree-Law No. 2022-54 of 13 September 2022 (read in French), Art. 9: the prosecutor, the investigating judge or judicial police officers authorised in writing may seize all or part of an information system or storage medium, copy the data if seizure is unnecessary or impossible, and "accéder directement ou avec l'assistance des experts à tout système ou support informatique".

## Access to data held by a service provider

- Decree-Law 2022-54, Art. 9: the same three authorities may order that they be given "les données informatiques stockées dans un système ou support informatique ou celles relatives au trafic des télécommunications ou à leurs utilisateurs, ou autres données pouvant aider à révéler la vérité". The text names no category of addressee, so it is not limited to licensed operators and covers content, traffic and subscriber data alike.
- Art. 5 defines "fournisseur de services de communications" as any person providing a telecommunications service to the public "y compris les services d'internet". Art. 11 obliges these providers to respond to the services that execute judicial orders for access, traffic collection or interception.
- Art. 4 and Art. 9: the competent services of the Ministries of Defence and Interior execute the orders.
- No separate expedited preservation order was found in the decree-law; the general retention duty (below) fills that role.
- According to Freedom House (secondary), the Technical Telecommunications Agency (ATT), created in 2013, supports judicial investigations and coordinates with operators and ISPs.

## Interception and real-time collection

- Decree-Law 2022-54, Art. 10: where the enquiry requires it, the prosecutor or investigating judge may order interception of suspects' communications "en vertu d'une décision écrite et motivée", also on a reasoned report of a judicial police officer. Interception covers access data, listening, content, copying and recording. No maximum duration and no list of offences appear in the article.
- Art. 9: real-time collection of traffic data may be ordered by the same authorities as stored data, including authorised police officers.
- Freedom House reports (secondary) that Art. 54 of the 2015 counter-terrorism law also allows judicially approved interception; that law was not read today.

## Data retention duties

- Decree-Law 2022-54, Art. 6: "Les fournisseurs de services de télécommunications doivent conserver les données stockées dans un système d'information" for a period fixed by joint ministerial order, "à condition que cette période ne soit pas inférieure à deux ans". Data covered: user identification, traffic flow, terminal equipment, geographic location, and access to protected value-added content.
- Art. 27: a provider that fails to retain is punished with one year of prison and a fine of 10,000 dinars, or one of the two.
- No court decision striking this down was found.

## Intelligence and national security access

- No intelligence statute was read today. Art. 11 of the decree-law places provider duties "dans le cadre de leurs obligations d'assurer les exigences de la sureté publique, de la défense nationale".
- The US State Department (2023) reports that under the renewed state of emergency "government agencies were granted the ability to access electronic devices without a court order".

## Secrecy, notice and transparency

- Art. 7: anyone charged with executing judicial orders for access, traffic collection or interception, "ou celui auquel il est fait recours pour cette tâche", must keep secret the measures and the data, during and after their functions, unless a court lifts the duty. Art. 31 punishes breach by agents; Art. 29 punishes anyone who intentionally breaches the confidentiality of collection, interception or recording procedures with three years of prison.
- No duty to notify the person concerned exists in the decree-law; Freedom House notes rights groups criticised the absence of notification and appeal.
- Nothing on transparency reports was found.

## Compelled decryption and assistance

- Art. 28: whoever knowingly obstructs the investigation "en refusant de remettre des données informatiques ou les moyens à y accéder pour lire ou comprendre les données saisies" faces one year of prison and a fine of 10,000 dinars. This applies to providers and individuals.
- Freedom House reports (secondary) that Arts. 9 and 87 of the 2001 telecommunications code restrict unauthorised encryption, with no reported enforcement; not read today.

## Cross-border requests

- Tunisia is listed as a Party to the Budapest Convention on the Council of Europe list (archived snapshot of 14 August 2026). Its status under the Second Additional Protocol was not confirmed.
- Decree-Law 2022-54, Art. 35: cooperation with foreign counterparts under ratified conventions and reciprocity, conditional on the foreign state keeping the information confidential and not passing it on.
- No CLOUD Act executive agreement with the United States: none is listed for this country on the US Department of Justice CLOUD Act resources page (opened 2026-11-19).

## What MineDefender must build

- Legal-process intake that records who signed: public prosecutor, investigating judge, or a judicial police officer holding a written authorisation, which must be requested and copied (Decree-Law 2022-54, Art. 9); interception needs a written, reasoned decision of a prosecutor or judge (Art. 10).
- Expect that all hosted metadata can be demanded, since Art. 9 covers stored, traffic and user data without distinction; holding less reduces what can be produced.
- A legal determination whether the instance is a provider of "services d'internet" under Art. 5. If so, the two-year minimum retention of Art. 6 applies under criminal penalty (Art. 27). This conflicts with "we keep nothing unless you ask" and with deletion on customer request; it may mean no instance should be deployed in Tunisia until counsel confirms we are outside Art. 6.
- A sealed audit record per request and a delayed-notice queue; staff who assist must not disclose (Arts. 7, 29).
- Internal transparency counters; publication only after counsel confirms it does not breach Art. 29.
- A key-handling design in which we hold no customer keys, because refusing to supply means of access is an offence (Art. 28).
- Route foreign requests to mutual legal assistance (Art. 35).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Tunisia.** Tunisian law lets a public prosecutor, an investigating judge, or a police officer with written authorisation order us to hand over the connection records we hold for you. We must comply, and the people involved are bound to secrecy, so we may not be able to tell you. The law also obliges telecommunications and internet providers to keep connection data for at least two years; whether that rule applies to this service is not settled.

**Your data in your home in Tunisia.** A search of your home is generally a matter for an investigating judge and generally takes place between 6 a.m. and 8 p.m. The police may search without the judge when a crime has just been committed, and they may seize or access computers found there. Independent reports say that homes and phones have been searched without judicial authorisation, particularly under the state of emergency.

## Open points and uncertainty

- Unverified: the joint ministerial order fixing retention periods under Art. 6; whether any such order exists.
- Unverified: the 2015 counter-terrorism law (Art. 54), the 2001 telecommunications code (Arts. 9, 87 on encryption) and the ATT decree, all taken from Freedom House only.
- Unverified: whether the state of emergency is still in force on 2026-11-19 and the text of its search powers (Decree 78-50 was not read).
- Unverified: date of accession to the Budapest Convention and any step on the Second Additional Protocol.
- The currency of the consolidated Code de procédure pénale on the DCAF database after 2020 was not checked.
- This note is research, not legal advice.
