---
type: GovernmentAccessLaw
title: "Poland: government access to data"
description: "The Constitution protects the home and communications only 'as specified by statute'; a prosecutor (not only a court) can order a home search or seizure, and the police and security agencies can obtain a hosted service's subscriber and usage metadata on a written request with no prior court order."
jurisdiction: "Poland"
code: pl
region: Europe
constitutional_home_protection: "limited (Constitution art. 50: search only in cases and in a manner specified by statute; no judge requirement)"
constitutional_communications_secrecy: "limited (Constitution art. 49: limits only by statute; arts. 47 and 51 on private life and personal information)"
home_search_authority: "mixed: court or prosecutor order, executed by police (Code of Criminal Procedure, KPK, arts. 219-220)"
home_search_warrantless_exceptions: "urgency: police act on their unit head's order or a service card, then seek court or prosecutor approval (KPK art. 220 par. 3); night search only if urgent (art. 221)"
provider_content_authority: "mixed: court or prosecutor order for surrender or seizure of stored data (KPK arts. 217, 218a, 236a); regional court for covert acquisition (Police Act art. 19)"
provider_metadata_authority: "police: written request of a police commander, no prior court order, only half-yearly after-the-fact court review (Police Act arts. 20c, 20ca); court or prosecutor in proceedings (KPK art. 218)"
provider_subscriber_data_authority: "police: written request, no court involvement at all (Police Act art. 20cb; excluded from review by art. 20ca(5))"
hosted_service_in_scope: "yes: 'providers of services by electronic means' must give 'internet data' (Act on Electronic Services art. 18(6); Police Act art. 20c(1)(3)) and preserve data (KPK art. 218a)"
interception_authority: "judge: court on the prosecutor's motion (KPK art. 237); regional court for police operational control (Police Act art. 19); prosecutor or police chief first in urgent cases"
interception_capability_duty: "yes: telecom undertakings (Electronic Communications Law art. 43) and providers of electronic services, small ones 'according to their infrastructure' (Police Act art. 19(12)-(12a))"
data_retention_mandate: "yes: 12 months, telecommunications undertakings only (Electronic Communications Law of 12 July 2024, arts. 47 and 49)"
intelligence_access_without_court: "yes: the Head of ABW may order up to 3 months of covert surveillance of non-citizens without a court (Anti-Terrorism Act art. 9); ABW obtains metadata on request (ABW Act art. 28)"
gag_order: "yes: metadata is obtained 'without the knowledge and consent' of the person (Police Act art. 20c(1)); operational control is covert (art. 19(6)); no express provider-secrecy article was read"
notice_to_person: "required-after (KPK art. 218 par. 2 and art. 239, deferrable to the end of proceedings); not-required for police operational control and metadata (Police Act art. 19(16))"
compelled_decryption: "unknown (no key-disclosure provision found in the texts read)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: ECtHR, Pietrzak and Bychawska-Siniarska v. Poland (28 May 2024) found operational control, data retention and Anti-Terrorism Act surveillance in breach of ECHR art. 8 (EDRi summary)"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Poland_2009?lang=en", "https://api.sejm.gov.pl/eli/acts/DU/1997/555/text/U/D19970555Lj.pdf", "https://api.sejm.gov.pl/eli/acts/DU/1990/179/text/U/D19900179Lj.pdf", "https://api.sejm.gov.pl/eli/acts/DU/2024/1221/text/U/D20241221Lj.pdf", "https://api.sejm.gov.pl/eli/acts/DU/2002/1204/text/U/D20021204Lj.pdf", "https://api.sejm.gov.pl/eli/acts/DU/2016/904/text/U/D20160904Lj.pdf", "https://api.sejm.gov.pl/eli/acts/DU/2002/676/text/U/D20020676Lj.pdf", "https://api.sejm.gov.pl/eli/acts/DU/2015/728", "https://edri.org/our-work/european-court-of-human-rights-secret-surveillance-in-poland-violates-citizens-privacy-rights/"]
saved_text: [docs/government_access/pl/pl_kodeks-postepowania-karnego_pl.pdf, docs/government_access/pl/pl_ustawa-o-policji_pl.pdf, docs/government_access/pl/pl_prawo-komunikacji-elektronicznej_pl.pdf]
tags: [government-access, pl, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Poland: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/pl_poland.md).

This is a working summary for engineering planning, not legal advice. The Polish statutes were read in Polish in the Sejm's consolidated ("ujednolicony") texts, located by article number and read in part, not in full.

## Plain summary

In Poland a court or a prosecutor can order us to hand over or freeze the hosted copy, and the police and several security agencies can demand our subscriber and usage metadata with only a written request from a police commander, with no judge deciding beforehand. Because the hosted copy is exactly that kind of metadata, it is the least protected category under Polish law. Your home is protected by the Constitution, but a search needs only a prosecutor's order, and in urgent cases the police may search first and seek approval afterwards. Covert interception needs a court order, with an urgent exception. The biggest caveat: the European Court of Human Rights held in 2024 that Poland's secret surveillance and data retention rules lack adequate safeguards, and we could not confirm that the law has been changed since.

## Constitutional protection of the home and of communications

The Constitution of 2 April 1997 (English text on Constitute, read today) provides:

- Art. 47: "Everyone shall have the right to legal protection of his private and family life".
- Art. 49: "The freedom and privacy of communication shall be ensured. Any limitations thereon may be imposed only in cases and in a manner specified by statute."
- Art. 50: "The inviolability of the home shall be ensured. Any search of a home, premises or vehicles may be made only in cases and in a manner specified by statute."
- Art. 51: no one may be obliged to disclose information about himself except on the basis of statute; public authorities may not collect information on citizens beyond what is necessary in a democratic state ruled by law.

None of these articles requires a judge's order; they require a statute. The EU Charter and the CJEU case law also apply: see the [EU layer](eu_european-union.md).

## Search and seizure in the home

Code of Criminal Procedure of 6 June 1997 (KPK), primary text:

- Art. 219 par. 1: premises may be searched where there are "justified grounds to suppose" that the suspect or items of evidence are there.
- Art. 220 par. 1-2: the search is made by the prosecutor, or by the police on the order of a court or a prosecutor; the order must be shown to the person.
- Art. 220 par. 3: in cases "not suffering delay", if the order could not be issued, the officer shows the unit head's order or a service card and then asks the court or prosecutor "without delay" to approve the search; the approval decision is served within 7 days if the person asked for it in the record.
- Art. 221: inhabited premises may be searched at night (22:00 to 06:00) only in urgent cases.
- Art. 224: the person is told the purpose and asked to hand over the items; the occupier or an adult household member or neighbour is present.
- Art. 217: items that may be evidence must be surrendered on demand of the court or prosecutor, and in urgent cases on demand of the police, with a right to ask for approval within 14 days.
- Art. 236a: the search and seizure chapter applies "accordingly" to the holder and user of a device or IT system, for the data stored in it or on a medium at their disposal, including e-mail. This is the rule for computers and stored data, and it reaches a LocalDefender box in the home.

## Access to data held by a service provider

- Stored data and content: a hosted service holding data is a "holder of an IT system" under KPK art. 236a, so data can be demanded by a court or prosecutor under art. 217 or taken by search.
- Preservation: KPK art. 218a par. 1 obliges telecom entities, "providers of services by electronic means" and digital service providers to secure stored data immediately on a court or prosecutor order, for a fixed time of at most 90 days.
- Traffic and telecom data in proceedings: KPK art. 218 par. 1 obliges telecom entities to hand correspondence and the data of arts. 45(1) and 49 of the Electronic Communications Law to the court or prosecutor on an order.
- Metadata outside proceedings: under the Police Act of 6 April 1990, art. 20c(1), the police may obtain, to prevent or detect offences, non-content "telecommunications data", "postal data" and "internet data", the last defined as the data of art. 18(1)-(5) of the Act of 18 July 2002 on providing services by electronic means: the user's identity and addresses and the "operational data" on each use of the service (start, end, scope, network identifiers). Art. 20c(2): the provider discloses free of charge on the written request of a police commander or to an authorised officer on oral demand. No court order is needed. Art. 20ca: a regional court receives half-yearly statistics and may inspect the files afterwards. Art. 20cb: subscriber data are excluded even from that review.
- Art. 18(6) of the 2002 Act: the provider discloses these data free of charge to state bodies entitled under separate laws.
- Scope: a hosting or online service is a provider of services by electronic means. Tier 0 is in scope for internet data, preservation and seizure. The ABW has the same metadata power (ABW and AW Act of 24 May 2002, art. 28); the Electronic Communications Law art. 43 lists nine "entitled entities" in all.

## Interception and real-time collection

- Procedural interception: KPK art. 237 par. 1: after proceedings start, the court on the prosecutor's motion may order control and recording of telephone calls; par. 2: in urgent cases the prosecutor orders it and applies to the court within 3 days, and the court decides within 5 days. Art. 238: up to 3 months, extendable by 3. Art. 241 extends the chapter to other communications including e-mail.
- Police "operational control": Police Act art. 19(1): ordered by the regional court on a police chief's application with the prosecutor's written consent, for listed offences, when other means failed; art. 19(3): urgent start with prosecutor consent, stopped if the court does not agree within 5 days; art. 19(6): covers content of calls and correspondence and data on storage media and IT systems; art. 19(8): 3 months.
- Capability: Electronic Communications Law art. 43(1) obliges telecom undertakings to provide access and recording conditions. Police Act art. 19(12) obliges telecom undertakings, postal operators and providers of services by electronic means to ensure at their own cost the technical and organisational conditions for operational control; art. 19(12a) limits micro and small providers to what their infrastructure allows. The Anti-Terrorism Act art. 9(2)-(3) repeats this for the ABW.

## Data retention duties

Electronic Communications Law of 12 July 2024, art. 47(1): a "telecommunications undertaking" must retain the data of art. 49(1) (identity of the endpoints, date, time, duration, type and location of connections) for 12 months on Polish territory, at its own cost, and destroy them afterwards. The duty is on telecom undertakings only; no retention duty on providers of services by electronic means was found. No Polish court has struck the mandate down as far as we found; the ECtHR found it in breach of ECHR art. 8 in 2024 (see practice below), and the CJEU case law in the [EU layer](eu_european-union.md) applies.

## Intelligence and national security access

- Anti-Terrorism Act of 10 June 2016, art. 9(1): the Head of the Internal Security Agency (ABW) may order, for up to 3 months, covert interception, correspondence capture and acquisition of data from IT systems against a person who is not a Polish citizen, without a court order.
- ABW and AW Act art. 27: surveillance of others needs a court order on the Head of ABW's application; art. 28: metadata on request, like the police.
- Oversight: after-the-fact review by regional courts (ABW Act art. 28a; Police Act art. 20ca) and an annual report by the interior minister to the Sejm and Senate (Police Act art. 19(22)). No independent expert oversight body was found in the texts read.

## Secrecy, notice and transparency

- Operational control is conducted covertly (Police Act art. 19(6)), and metadata are processed "without the knowledge and consent of the person concerned" (art. 20c(1)). The person subject to operational control is not given the material (art. 19(16)); no duty to notify afterwards was found.
- In criminal proceedings the order is served on the subscriber, but service may be deferred until the final end of the proceedings (KPK art. 218 par. 2; art. 239 for interception).
- We did not read an article that expressly forbids a provider to tell its customer or to publish statistics; classified-information and obstruction rules may apply (unverified).

## Compelled decryption and assistance

No provision obliging an individual or a provider to hand over keys or passwords was found in the KPK, the Police Act or the Electronic Communications Law (keyword search of the texts). Providers must give technical assistance for operational control (Police Act art. 19(12)). No licensing of encryption use was found.

## Cross-border requests

- Budapest Convention: party. The Sejm database lists the Convention as in force for Poland, published 27 May 2015, entry into force 1 June 2015 (Dz.U. 2015 poz. 728). Second Additional Protocol: status unverified (the Council of Europe site refused our requests).
- EU e-Evidence Regulation (EU) 2023/1543 applies from 18 August 2026: see the [EU layer](eu_european-union.md). A Polish implementing act was not found.
- Police Act art. 20c(8): the police obtain and pass these data to law enforcement of EU and other states, EU agencies and Interpol on request.
- No US CLOUD Act executive agreement with Poland was found.

## What MineDefender must build

- An intake check that separates three instruments: a court or prosecutor decision (KPK arts. 217, 218, 218a), a regional court order for operational control (Police Act art. 19), and a written request from a named police or agency commander for internet data (Police Act art. 20c(2); ABW Act art. 28(2)).
- A way to verify the authorisation of an officer who demands data orally, since art. 20c(2)(2) allows oral demand on a written authorisation.
- An export of exactly the art. 18(1)-(5) data (account identity, addresses, usage records), because that is what can be demanded without a court; holding less reduces what can be demanded.
- A preservation hold of up to 90 days per order that freezes without deleting (KPK art. 218a par. 1); this fits the owner rule that we never delete on a timer.
- A per-request audit record (authority, signatory, legal basis, data given), since the only external control is after the fact (Police Act art. 20ca).
- A delayed-notice queue: notify the customer only when it is lawful, because metadata requests are made without the person's knowledge (art. 20c(1)); take local advice before notifying.
- Transparency counters per instrument; publication was not found to be forbidden (unverified).
- A legal assessment of the duty to ensure conditions for operational control "according to the infrastructure held" for small providers (Police Act art. 19(12a); Anti-Terrorism Act art. 9(3)).
- No retention conflict for the hosted copy as long as we are not a telecommunications undertaking (Electronic Communications Law art. 47); confirm that status before deploying.
- From 18 August 2026, a channel for European Production and Preservation Orders: see the [EU layer](eu_european-union.md).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Poland.** If you use the hosted copy, your connection records are stored by us in Poland. A Polish court or prosecutor can order us to hand them over or to freeze them. The police and certain security agencies can also require us to give them your account details and usage records on a written request from a senior officer, without a judge approving it first. The law lets them do this without your knowledge, so we may not be able to tell you. We check every demand for the right signature and legal basis, give only what the law requires, and keep a record of it.

**Your data in your home in Poland.** If you use LocalDefender, we hold nothing and cannot hand anything over. The authorities would generally need an order from a court or a prosecutor to search your home and take the device. In urgent cases the police may search first and must then ask a court or prosecutor to approve it; you can ask to be given that approval decision. Polish law does not require a judge's order for every home search.

## Open points and uncertainty

- Unverified: whether Poland amended the Police Act, the retention rules or the Anti-Terrorism Act after the ECtHR judgment of 28 May 2024 (applications 72038/17 and 25237/18). The consolidated texts read today still contain the criticised provisions. The judgment itself was read only through the EDRi summary.
- Unverified: Polish implementation of the e-Evidence package (Directive (EU) 2023/1544); a search of the Sejm database by title found nothing.
- Unverified: Poland's status under the Second Additional Protocol to the Budapest Convention; and the state of EU-US negotiations on an e-evidence agreement.
- Unverified: any express provider gag rule and any rule on transparency reports.
- Not read: the full list of offences in KPK art. 237 par. 3, the Military Counterintelligence, CBA, Border Guard and KAS acts, which contain parallel powers.
- Compelled decryption: nothing found by keyword; absence in the texts read is not proof that no such duty exists.
