---
type: GovernmentAccessLaw
title: "Bulgaria: government access to data"
description: "The Constitution makes the home inviolable and a search needs a judge's permission except in urgent cases approved by a judge within 24 hours; investigators can demand that any company hand over stored data, and a judge's order is needed for retained telecom traffic data and for interception."
jurisdiction: "Bulgaria"
code: bg
region: Europe
constitutional_home_protection: "yes (Constitution Art. 33)"
constitutional_communications_secrecy: "yes (Constitution Art. 34; privacy Art. 32)"
home_search_authority: "judge: Criminal Procedure Code (NPK) Art. 161(1), on the prosecutor's request"
home_search_warrantless_exceptions: "urgent cases where it is the only way to collect and preserve evidence, record approved by a judge within 24 hours (NPK Art. 161(2)); Constitution Art. 33(2): preventing an imminent or ongoing crime, capturing a criminal, extreme necessity"
provider_content_authority: "mixed: NPK Art. 159(1) (duty to preserve and hand over on request of the court or the pre-trial authorities); seizure under NPK Art. 161 needs a judge"
provider_metadata_authority: "judge: NPK Art. 159a(1) and Electronic Communications Act (ZES) Art. 251g(1) (telecom traffic data; urgent access first under ZES Art. 251g1); for a non-telecom holder NPK Art. 159(1)"
provider_subscriber_data_authority: "mixed: NPK Art. 159(1) (court or pre-trial authorities; the heading names subscriber data of a computer information service)"
hosted_service_in_scope: "yes: NPK Art. 159(1) binds all legal persons; NPK Art. 159a and ZES Arts. 251b-251i bind only undertakings providing public electronic communications networks or services"
interception_authority: "judge: NPK Art. 174(1) and Special Intelligence Means Act (ZSRS) Art. 15(1) (president of the regional or Sofia City Court); 24-hour executive start under ZSRS Art. 18"
interception_capability_duty: "yes: undertakings providing public electronic communications networks or services, at their own expense (ZES Arts. 304-305); not a hosting service"
data_retention_mandate: "yes: 6 months, undertakings providing public electronic communications networks or services (ZES Art. 251b(1)); held contrary to EU law in CJEU C-350/21 but still in the statute"
intelligence_access_without_court: "no: security agencies need the same court permission, but may act first for 24 hours on an agency head's order (ZSRS Art. 18; ZES Art. 251g1)"
gag_order: "yes: NPK Art. 198 (investigation materials, prosecutor's permission); ZSRS Art. 33"
notice_to_person: "not-required (only where special intelligence means were used unlawfully, by the National Bureau, with exceptions: ZSRS Art. 34zh)"
compelled_decryption: "provider (ZES Art. 307: telecom undertakings must deliver intercepted communications in their original form; nothing found for a hosting service or an individual)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: allegations of unlawful surveillance by a private unit run for the Prosecutor General (US State Department, 2023 human rights report)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Bulgaria_2015?lang=en", "https://trudipravo.bg/?p=128226", "https://www.mtc.government.bg/sites/default/files/documents/2026-07/ZAKON_za_elektronnite_syobseniq.pdf", "https://www.ciela.net/svobodna-zona-normativi/view/2134163459/zakon-za-spetsialnite-razuznavatelni-sredstva", "https://www.constcourt.bg/bg/dl-b66a0ed82488ce47ce8f6ca009d0148171b43c4b", "https://publications.europa.eu/resource/celex/62021CJ0350", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/bulgaria/"]
saved_text: []
tags: [government-access, bg, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Bulgaria: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/bg_bulgaria.md).

This is research, not legal advice. The EU layer (Charter Arts. 7 and 8, the Court of Justice's data retention case law, the e-Evidence Regulation (EU) 2023/1543) is described in [the European Union note](eu_european-union.md) and applies in Bulgaria.

## Plain summary

In Bulgaria a search of your home generally needs a judge's permission; in urgent cases the police or an investigator may search first, and a judge must approve the record within 24 hours. If your records sit on our servers in Bulgaria, the court or the investigating authorities can require us to preserve and hand them over, and if we did not, they could seize them with a judge's permission. Reading communications and intercepting them needs a court president's permission, but the security agencies may start without it for up to 24 hours. Bulgaria still obliges telecom operators to keep traffic data for six months, although the EU court ruled against that law; this duty does not apply to a hosting service like ours. The biggest caveat is that the general hand-over duty does not itself require a judge, and that you are not normally told afterwards.

## Constitutional protection of the home and of communications

Constitution of 1991, English text on Constitute (as amended to 2015), read today:

- Art. 33(1): "The home shall be inviolable. No one shall enter or stay inside a home without its occupant's consent, except in the cases expressly stipulated by law." Art. 33(2): entry without consent or "without the judicial authorities' permission" only to prevent "an immediately impending crime or a crime in progress, for the capture of a criminal, or in extreme necessity".
- Art. 34(1): "The freedom and confidentiality of correspondence and all other communications shall be inviolable." Art. 34(2): exceptions "only with the permission of the judicial authorities for the purpose of discovering or preventing a grave crime".
- Art. 32: privacy is inviolable; no one may be followed, photographed, filmed or recorded without knowledge or consent "except when such actions are permitted by law".
- Constitutional Court Decision No. 8 of 22 June 2026 (case 19/2025, read) struck down, as contrary to Arts. 32(1) and 34, provisions of late 2025 that gave the competition authority access to retained traffic data.

## Search and seizure in the home

Criminal Procedure Code (Nakazatelno-protsesualen kodeks, NPK), read in Bulgarian on an unofficial consolidated copy listing amendments to State Gazette 39/2024:

- Art. 160(1): a search is made where there is "sufficient ground to suppose" that premises hold objects, papers or "computer information systems containing data" relevant to the case.
- Art. 161(1): in pre-trial proceedings search and seizure need the permission of a judge of the first-instance court, on the prosecutor's request. Art. 161(2): in urgent cases, when it is the only possibility to collect and preserve evidence, the pre-trial authorities may act without permission, and the record goes to the judge for approval "immediately, but not later than 24 hours".
- Arts. 162(6), 163(7): a technical specialist attends when computer systems are involved; computer data are seized by copying to paper or another sealed medium.
- Consent as a separate basis was not found in the articles read.

## Access to data held by a service provider

- **Any holder, including a hosting service** (NPK Art. 159(1)): on request of the court or of the pre-trial authorities, "all institutions, legal persons, officials and citizens" must preserve and hand over objects, papers, "computer information data" and other data relevant to the case. The article's heading expressly includes subscriber data of a computer information service. No judge is required for the request; a forced seizure follows Art. 161. Tier 0 is in scope as a legal person holding data.
- **Telecom traffic data** (NPK Art. 159a): undertakings providing public electronic communications networks or services supply traffic data on a reasoned order of a first-instance judge requested by the supervising prosecutor, only for serious intentional crimes, for a period of at most six months. Outside criminal proceedings the police and security agencies listed in ZES Art. 251v obtain it with the permission of the president of the district court (ZES Art. 251g(1)); the operator must answer within 72 hours (Art. 251e(2)). In case of immediate danger of listed terrorism-type crimes the operator gives access at once on an agency head's request, and the data are destroyed if a judge refuses within 24 hours (Art. 251g1). Tier 0 is not such an undertaking.

## Interception and real-time collection

Interception, monitoring and access to computer information are "special intelligence means" (NPK Art. 172(1)), allowed only for listed serious intentional crimes. The supervising prosecutor applies and the president of the regional court, or an authorised deputy, gives prior written permission (NPK Arts. 173(1), 174(1); ZSRS Art. 15(1), which gives 48 hours to decide); up to two months, extendable to six in total (NPK Art. 175(3)-(4)). Where a serious crime is imminent or national security is threatened, the head of the State Agency Technical Operations, of the State Agency for National Security, or the Interior Ministry's secretary general may order use without permission; it stops unless a judge permits it within 24 hours (ZSRS Art. 18). "Providers of computer information services" must assist in collecting and recording computer data with special technical means (NPK Art. 172(3)); this wording can reach a hosting service. Interception interfaces, built and maintained at their own expense, are required only of public electronic communications undertakings (ZES Arts. 304-305).

## Data retention duties

ZES Art. 251b(1) (ministry copy as amended to mid-2026, read): undertakings providing public electronic communications networks or services keep for six months the data needed to identify source, destination, date, time, duration, type, device and cell of a connection; content may not be kept (Art. 251b(3)) and the data must be destroyed afterwards (Art. 251zh(1)). The earlier regime (Arts. 250a-251a) is marked in the text as declared unconstitutional. The Court of Justice held in C-350/21 (17 November 2022, operative part read in Bulgarian) that EU law precludes this general six-month retention and access rules that are not clearly limited to what is strictly necessary. The articles nevertheless remain in the statute with an editorial note. None of this is addressed to a hosting service.

## Intelligence and national security access

Special intelligence means may be used for national security (ZSRS Art. 4, Art. 12(1) item 3) under the same court permission, with the 24-hour executive start in Art. 18. The National Bureau for Control of Special Intelligence Means is an independent state body overseeing authorisation and use (ZSRS Art. 34b), and a parliamentary committee oversees access to retained data (ZES Art. 261b).

## Secrecy, notice and transparency

- Investigation materials may not be disclosed without the prosecutor's permission, and persons present may be warned of criminal liability (NPK Art. 198).
- Anyone who learns of the use of special intelligence means must not disclose it (ZSRS Art. 33); operators' registers of access orders are not public (ZES Art. 251e(1)).
- The National Bureau notifies citizens of its own motion only when special intelligence means were used unlawfully, and not where that would endanger the aims or methods (ZSRS Art. 34zh). No general duty to notify a person whose stored data were handed over was found.
- No rule on transparency reports was found.

## Compelled decryption and assistance

Telecom undertakings that encode or encrypt intercepted communications must deliver them "in their original form" (ZES Art. 307). No duty on a hosting service or on an individual to give keys or passwords was found in the texts read; Constitution Art. 31(2) says no one may be forced to plead guilty. No encryption licensing was found.

## Cross-border requests

Bulgaria is bound by the e-Evidence Regulation and the European Investigation Order Directive; see [the European Union note](eu_european-union.md). Retained traffic data may go to a foreign authority under a treaty, with the permission of the president of the Sofia City Court (ZES Art. 251z). Bulgaria is stated to be a party to the Budapest Convention on the basis of a search summary of a Council document; the Council of Europe table could not be opened. No CLOUD Act agreement was found.

## What MineDefender must build

- An intake check that distinguishes a request under NPK Art. 159(1) (court, prosecutor or investigating authority; no judge needed) from a search-and-seizure permission under Art. 161 (judge), and records which pre-trial authority signed and the case number.
- A preservation function, because Art. 159(1) says "preserve and hand over"; a freeze is not deletion and is consistent with the owner rule.
- A secrecy flag per request and a delayed-notice queue: do not notify the customer unless the prosecutor permits it (NPK Art. 198; ZSRS Art. 33).
- A per-request audit record and aggregate transparency counters.
- No retention duty and no interception-interface duty applies to a hosting service (ZES Arts. 251b, 304-305), so there is no conflict with "we keep nothing unless you ask"; an assistance request under NPK Art. 172(3) should go to counsel.
- Hold the hosted copy encrypted under a customer-held key where possible: no key-disclosure duty on us was found, so that limits what we can hand over.
- Handling of European Production and Preservation Orders as set out in the EU note.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Bulgaria.** If you use the hosted copy, a Bulgarian court, prosecutor or investigating authority can require us to preserve and hand over your stored connection records and your account details for a criminal case. This request does not itself need a judge; if records had to be seized from us, that would generally need a judge's permission. We may be forbidden to tell you, and the law does not generally require the authorities to tell you afterwards. We are not a telecom operator, so Bulgaria's six-month data retention rule does not apply to us. Authorities of other EU countries can also send us orders directly under EU rules.

**Your data in your home in Bulgaria.** If you use LocalDefender, your records are on the box in your home and we hold no copy. Under the Bulgarian Constitution your home is inviolable. A search generally needs a judge's permission; in urgent cases the authorities may search first and must have a judge approve it within 24 hours.

## Open points and uncertainty

- The NPK copy read lists amendments only to State Gazette 39/2024. A 2026 amending bill was in public consultation (search summary); whether Arts. 159-177 changed since is unverified. The official database lex.bg refused automated access.
- Unverified: how Bulgarian courts and operators apply ZES Art. 251b after C-350/21.
- Unverified: the national implementing rules for the e-Evidence Regulation and Directive (EU) 2023/1544.
- Unverified: Budapest Convention and Second Additional Protocol status from the Council of Europe table (HTTP 403); the ratification law was not found.
- Not opened: the State Agency for National Security Act, the Interior Ministry Act (police powers outside criminal proceedings), European Court of Human Rights judgments on Bulgarian surveillance.
- The practice report is from 2023 and concerns surveillance in general, not provider requests.
- All statutes were read in Bulgarian; translations here are ours.
