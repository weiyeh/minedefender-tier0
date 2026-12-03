---
type: GovernmentAccessLaw
title: "Czechia: government access to data"
description: "The Charter of Fundamental Rights and Freedoms allows a home search only on a judge's written warrant; data held by a hosting provider can be demanded by police or a prosecutor without a court, while telecom traffic data and interception need a judge."
jurisdiction: "Czechia"
code: cz
region: Europe
constitutional_home_protection: "yes (Charter of Fundamental Rights and Freedoms Art. 12)"
constitutional_communications_secrecy: "yes (Charter of Fundamental Rights and Freedoms Art. 13; privacy and personal data Arts. 7(1), 10(2)-(3))"
home_search_authority: "judge: Criminal Procedure Code (Act 141/1961) s. 83(1); Charter Art. 12(2)"
home_search_warrantless_exceptions: "none for a search of a dwelling; police may enter (not search) in urgent danger or to seize a wanted person (s. 83c); other premises may be searched without an order in urgency or with written consent (s. 83a(2)-(3))"
provider_content_authority: "mixed: Criminal Procedure Code ss. 78(1), 79(1) (presiding judge; before trial the prosecutor or the police, the police needing the prosecutor's prior consent to take data by force)"
provider_metadata_authority: "judge: Criminal Procedure Code s. 88a(1) for telecommunications traffic data; records merely stored with a host fall under ss. 78-79 (prosecutor or police)"
provider_subscriber_data_authority: "police: Criminal Procedure Code s. 8(1) (anyone must comply with requests of police, prosecutors and courts); Police Act (273/2008) s. 66 for registers"
hosted_service_in_scope: "yes: ss. 7b, 8, 78 and 79 bind any person who holds or controls data; ss. 88, 88a and Act 127/2005 s. 97 reach only public networks and publicly available electronic communications services"
interception_authority: "judge: Criminal Procedure Code s. 88(2); Security Information Service: presiding judge of the High Court (Act 154/1994 s. 9(1))"
interception_capability_duty: "yes: providers of public communications networks and publicly available electronic communications services (Act 127/2005 s. 97(1)); not a hosting service"
data_retention_mandate: "yes: 6 months, public networks and publicly available electronic communications services (Act 127/2005 s. 97(3)); held contrary to EU law by the Supreme Court in January 2026 but still in the statute"
intelligence_access_without_court: "no: intelligence techniques need prior written permission of a High Court judge (Act 154/1994 ss. 9-10); requests to telecoms for traffic data under s. 8a were not traced to a court requirement"
gag_order: "yes: Criminal Procedure Code ss. 8(7), 7b(1); Act 127/2005 s. 97(8); Police Act s. 66(4)"
notice_to_person: "required-after (Criminal Procedure Code ss. 88(8)-(10), 88a(2), 113a(3), 83(1); excluded for organised crime and terrorism cases)"
compelled_decryption: "provider (Criminal Procedure Code s. 78(1): holder may be called on to give 'other necessary cooperation' to make data accessible; not where it may incriminate the holder, s. 78(3); telecoms must deliver intelligibly, Act 127/2005 s. 97(6))"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: six-month blanket retention remains in force although the Supreme Court confirmed on 8 January 2026 that it breaches EU law (Advokatni denik, 8 January 2026)"
confidence: high
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Czech_Republic_2013?lang=en", "https://e-sbirka.gov.cz/sbr-cache/dokumenty-sbirky/%2Fsb%2F1961%2F141%2F2026-11-01/fragmenty?cisloStranky=0", "https://e-sbirka.gov.cz/sbr-cache/dokumenty-sbirky/%2Fsb%2F2005%2F127%2F2026-11-01/fragmenty?cisloStranky=0", "https://e-sbirka.gov.cz/sbr-cache/dokumenty-sbirky/%2Fsb%2F1994%2F154%2F2019-09-06/fragmenty?cisloStranky=0", "https://e-sbirka.gov.cz/sbr-cache/dokumenty-sbirky/%2Fsb%2F2008%2F273%2F2026-06-12/fragmenty?cisloStranky=0", "https://e-sbirka.gov.cz/sbr-cache/dokumenty-sbirky/%2Fsb%2F2013%2F104%2F2026-01-01/fragmenty?cisloStranky=0", "https://e-sbirka.gov.cz/sbr-cache/dokumenty-sbirky/%2Fsm%2F2013%2F104", "https://advokatnidenik.cz/2026/01/08/ns-uchovavani-dat-o-elektronicke-komunikaci-v-cr-porusuje-pravo-eu/", "https://ctu.gov.cz/en/notification-designated-establishments-and-appointment-legal-representatives-purpose-gathering"]
saved_text: []
tags: [government-access, cz, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Czechia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/cz_czechia.md).

This is research, not legal advice. The EU layer (Charter Arts. 7 and 8, the Court of Justice's data retention case law, the e-Evidence Regulation (EU) 2023/1543) is described in [the European Union note](eu_european-union.md) and applies in Czechia. Czech statutes were read in Czech in the official e-Sbirka consolidated texts; translations are ours.

## Plain summary

In Czechia your home may be searched only on a written, reasoned warrant from a judge; the law read today contains no urgent-case exception for a search of a dwelling. If your records sit on our servers in Czechia, the police or a prosecutor can call on us to hand them over or let them be copied, and no court is needed for that. A judge is needed for wiretaps and for traffic data held by telecom operators, but we are not a telecom operator. We must keep such requests confidential. The biggest caveat is that the hosted copy has much weaker procedural protection than the box in your home.

## Constitutional protection of the home and of communications

Charter of Fundamental Rights and Freedoms (part of the constitutional order), English text read today:

- Art. 12(1): "A person's dwelling is inviolable. It may not be entered without the permission of the person living there." Art. 12(2): a dwelling may be searched "only for the purposes of a criminal proceeding on the basis of a search warrant issued by a judge in writing and giving the reasons therefor". Art. 12(3): other encroachments only by law, where necessary to protect life, health, the rights of others or to avert a serious threat to public security and order.
- Art. 13: no one may violate "the confidentiality of letters or other papers or records, whether privately kept or sent by post or by some other means", except as designated by law; the same for telephone and similar communications.
- Art. 7(1) (private life), Art. 10(2)-(3) (private and family life; protection against unauthorised gathering or misuse of personal data).

## Search and seizure in the home

Criminal Procedure Code (Act 141/1961, text in force from 1 November 2026):

- s. 82(1): a house search may be made on reasonable suspicion that a thing or person important for the proceedings is in the dwelling.
- s. 83(1): ordered by the presiding judge, and before trial by a judge on the prosecutor's application; written and reasoned; served at the search or within 24 hours after an obstacle ends. The police carry it out (s. 83(2)).
- s. 83c: without a warrant the police may only enter a dwelling where the matter cannot be delayed and entry is necessary to protect life, health, other rights or public security, or to bring in a wanted person; nothing else may be done there (s. 83c(3)).
- s. 84: the person must generally be questioned first and given the chance to hand the thing over voluntarily. s. 85: the occupant may attend and receives a written record.
- s. 113a (examination of device content): data on a seized portable two-way communication device, "including data stored in remote storage if accessible from the seized device without overcoming further security", may be examined with a judge's permission; no permission is needed if the device was seized in a house search (s. 113a(5)(b)) or the user consents. A device found in a home search can therefore open the hosted copy if it is logged in.

## Access to data held by a service provider

- **Stored data (content)**: whoever holds a thing of evidential value must hand it over when called on by the presiding judge, or before trial by the prosecutor or the police; for electronically stored data the holder may instead be called on to allow a copy "or to give other necessary cooperation to make them accessible" (s. 78(1)). If refused, the thing or a copy of the data is taken on the order of the prosecutor or the police; the police need the prosecutor's prior consent unless it cannot be obtained in time (s. 79(1)). Refusal can be fined up to CZK 50,000 (s. 66(1)). No court is involved.
- **Preservation**: a person holding data may be ordered to preserve them unchanged for up to 90 days and to keep the order confidential, or to block access to them; issued by the presiding judge, prosecutor or police (s. 7b(1)-(4)).
- **General requests, including subscriber details**: every legal and natural person must comply without undue delay with requests of the criminal justice authorities (s. 8(1)). Information protected by a statutory confidentiality duty needs a judge's prior consent (s. 8(5)).
- **Telecommunications traffic data**: only a judge, on the prosecutor's application, for intentional offences carrying at least three years or listed offences (s. 88a(1)). This covers data under telecommunications secrecy.
- Tier 0 is a holder of data, so ss. 7b, 8, 78 and 79 reach it. Whether the judge-only rule of s. 88a would be applied to connection records a customer stores with a host is not settled in the text; we assume it would not.

## Interception and real-time collection

Interception needs a written order of a judge, for listed serious offences, for at most four months, renewable by a higher court (s. 88(1)-(2), (4)); without an order only with the consent of the user of the intercepted station for listed offences (s. 88(5)). Covert surveillance that intrudes on a dwelling or stored private records needs a judge's prior permission (s. 158d(3)). The duty to provide an interception interface falls on those "ensuring a public communications network or providing a publicly available electronic communications service" (Electronic Communications Act 127/2005 s. 97(1)), not on a host.

## Data retention duties

Act 127/2005 s. 97(3), in the text in force from 1 November 2026, still obliges the same telecom providers to keep traffic and location data for 6 months. The Constitutional Court upheld it in 2019 (Pl. US 45/17, per a search summary, not opened). The Supreme Court on 8 January 2026 dismissed the ministry's appeal and confirmed that the regime breaches EU law (reported by Advokatni denik, opened; case number 30 Cdo 2556/2025 per a search summary). No amending act was found. None of this is addressed to a hosting service.

## Intelligence and national security access

The Security Information Service may use intelligence techniques only with prior written permission of the presiding judge of a panel of the High Court, for at most four months, with no appeal (Act 154/1994 ss. 9(1), 10(4), 10(7)). It may require telecom providers to set up interception interfaces and supply traffic data (s. 8a). The Military Intelligence Act and the parliamentary oversight rules were not opened.

## Secrecy, notice and transparency

- Anyone asked to cooperate under s. 8(1)-(3) must keep it confidential (s. 8(7)); a preservation order includes a duty to prevent disclosure of its existence (s. 7b(1)); telecoms must keep interception and data requests secret (Act 127/2005 s. 97(8)).
- The intercepted person is informed after the case is finally closed, and may ask the Supreme Court to review legality (s. 88(8), (11)); no information is given in organised crime and terrorism cases (s. 88(10)). The same applies to traffic data (s. 88a(2)).
- No notice rule was found for data handed over under ss. 78-79, and no rule on transparency reports.

## Compelled decryption and assistance

The "other necessary cooperation" clause of s. 78(1) can be read as a duty on a holder to help make data accessible; nobody can be forced to hand over a thing that may serve as evidence against themselves or a close person (s. 78(3)). Authorities may "gain access to the data" themselves (ss. 79(1), 113a(2)). Telecom providers that apply encryption must deliver intelligible output (Act 127/2005 s. 97(6)). No licensing of encryption was found.

## Cross-border requests

Czechia is bound by the e-Evidence Regulation and the European Investigation Order; see [the European Union note](eu_european-union.md). The consolidated Act 104/2013 on international judicial cooperation (text in force from 1 January 2026) contains no part on European Production Orders; the telecom regulator's page says it "is proposed" as central authority under Directive (EU) 2023/1544. The Convention on Cybercrime was promulgated as No. 104/2013 in the Collection of International Treaties (title read). No CLOUD Act agreement was found.

## What MineDefender must build

- An intake check that accepts a written call or order from a presiding judge, a prosecutor or the police under ss. 78-79, and verifies the prosecutor's consent where police demand removal by force (s. 79(1)).
- A preservation function for up to 90 days per order, plus an access block, both without any deletion (s. 7b(1)-(4)).
- A confidentiality flag on every request (ss. 8(7), 7b(1)) and a delayed-notice queue released only when the authority confirms the customer may be told.
- A per-request audit record and aggregate transparency counters.
- Store the hosted copy encrypted under a key only the customer holds: s. 78(1) cooperation cannot produce what we cannot read.
- No retention or interception-capability duty applies to a host (Act 127/2005 s. 97(1), (3)), so there is no conflict with keeping nothing unless the customer asks.
- A designated establishment once the Czech implementing act is passed.
- Warn customers that a logged-in device seized in a home search may be used to read the hosted copy (s. 113a(1), (5)(b)).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Czechia.** If you use the hosted copy, the Czech police, a public prosecutor or a court can call on us to hand over your stored connection records or let them be copied for a criminal case, and they can order us to preserve them for up to 90 days. This generally does not need a judge. We are legally bound to keep such requests confidential, so we may be unable to tell you. We check every request and count them in our transparency report. Authorities of other EU countries can also send us orders directly under EU rules.

**Your data in your home in Czechia.** If you use LocalDefender, your records are on the box in your home and we hold no copy. Under the Czech Charter of Fundamental Rights and Freedoms your dwelling is inviolable and may be searched only for a criminal case on a written, reasoned warrant from a judge. The police may enter without a warrant only in an emergency, and then may not search. Devices seized in a search may be examined, including online storage they can open without a further password.

## Open points and uncertainty

- Unverified: whether courts treat customer-stored connection records at a host as covered by s. 88a (judge) or s. 8(5) (judge's consent) rather than ss. 78-79.
- Unverified: the Supreme Court judgment itself and Pl. US 45/17 were not opened; whether a retention amendment is pending.
- Unverified: status of the Czech e-Evidence implementing bill; Second Additional Protocol status; the Council of Europe table could not be opened (HTTP 403).
- Not opened: Military Intelligence Act; Act 153/1994 on oversight; Act 480/2004 on information society services; Constitutional Court rulings on home searches.
- No practice report (for example Freedom House) was consulted beyond the retention point.
