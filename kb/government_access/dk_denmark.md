---
type: GovernmentAccessLaw
title: "Denmark: government access to data"
description: "The Constitution requires a judicial order for house searches and for breaches of communications secrecy unless a statute makes an exception; a court order is needed to make a company produce records, and Denmark stands outside the EU e-Evidence Regulation."
jurisdiction: "Denmark"
code: dk
region: Europe
constitutional_home_protection: "yes (Constitution s. 72)"
constitutional_communications_secrecy: "yes (Constitution s. 72)"
home_search_authority: "judge: Administration of Justice Act (retsplejeloven) s. 796(2)"
home_search_warrantless_exceptions: "urgency where the purpose would be defeated by waiting, with court review within 24 hours if the person asks (s. 796(3)); written consent of the suspect (s. 796(5))"
provider_content_authority: "judge: Administration of Justice Act ss. 804, 806(2) (production order; police in urgent cases)"
provider_metadata_authority: "judge: Administration of Justice Act ss. 780(1) no. 3, 783, 804 a, 806"
provider_subscriber_data_authority: "unknown: no separate subscriber-data provision was read"
hosted_service_in_scope: "yes: a production order may be given to any 'person who is not a suspect' who controls the item (s. 804); the interception and retention chapters address telecom providers only"
interception_authority: "judge: Administration of Justice Act s. 783(1) (police in urgent cases, to the court within 24 hours)"
interception_capability_duty: "yes: postal undertakings and telecom providers must assist the police, including by setting up interception (s. 786(1))"
data_retention_mandate: "yes: internet access information one year, all telecom providers (s. 786 f); targeted retention by police order (s. 786 b); general traffic data only under ministerial rules on a national security threat, up to one year at a time (s. 786 e)"
intelligence_access_without_court: "unknown: the security and defence intelligence service Acts were not read"
gag_order: "yes: a secrecy order under s. 189 can accompany a production order to a business (s. 804(1))"
notice_to_person: "required-after (s. 788: notice by the court after an interception ends, with exceptions)"
compelled_decryption: "unknown"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Denmark_1953?lang=en", "https://www.retsinformation.dk/eli/lta/2025/1298/pdf", "https://publications.europa.eu/resource/celex/32023R1543", "https://publications.europa.eu/resource/celex/32014L0041", "https://publications.europa.eu/resource/celex/32023D0436"]
saved_text: []
tags: [government-access, dk, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Denmark: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/dk_denmark.md).

This is research, not legal advice. The EU Charter and the Court of Justice's data retention case law, described in [the European Union note](eu_european-union.md), apply in Denmark. The e-Evidence Regulation (EU) 2023/1543 and the European Investigation Order do not: Denmark is not bound by either (Regulation recital 101; Directive 2014/41/EU recital 45, both read).

## Plain summary

In Denmark the Constitution says a house search and any breach of the secrecy of letters and telephone communications need a judicial order unless a statute makes a particular exception. The statute allows the police to search first when waiting for a court would defeat the purpose. If your records sit on our servers in Denmark, a court can order us to produce them, and the police can do so themselves in urgent cases. Such an order to a business can come with a duty of silence. Judges of other EU countries cannot send us the new EU production orders in Denmark, because Denmark stays outside that system; they must go through the Danish authorities. The biggest caveat is that the Danish intelligence laws and any rule on forced decryption were not read today.

## Constitutional protection of the home and of communications

Constitution of 1953 s. 72 (English text on Constitute, read): "The dwelling shall be inviolable. House searching, seizure, and examination of letters and other papers as well as any breach of the secrecy to be observed in postal, telegraph, and telephone matters shall take place only under a judicial order unless particular exception is warranted by Statute." There is no separate article on personal data.

## Search and seizure in the home

Administration of Justice Act, consolidated Act no. 1298 of 7 November 2025, read in Danish on Retsinformation:

- s. 793: the police may search dwellings and other premises, documents and the contents of locked objects.
- s. 794: a suspect's premises may be searched only if there are reasonable grounds to suspect an offence subject to public prosecution and the search is presumed to be of substantial importance to the investigation; for a dwelling the offence must carry imprisonment or there must be specific grounds to expect evidence.
- s. 796(2): the decision is made "ved rettens kendelse" (by court order). s. 796(3): if the purpose would be defeated by waiting, the police may decide; if the person concerned asks, the police must bring the case before the court "snarest muligt og senest inden 24 timer". s. 796(5): written consent of the suspect is an alternative.
- s. 799: a court may allow a search to be carried out in secret for listed serious offences.
- s. 791 b: covert reading of non-public information in an information system by software or equipment ("dataaflæsning") for listed offences (conditions seen in part).

## Access to data held by a service provider

- Production order ("edition"), s. 804(1): in the investigation of an offence subject to public prosecution, a person who is not a suspect may be ordered to show or hand over objects that may serve as evidence. s. 806(2): the decision is made by the court by order; s. 806(4) (seen in part): the police may act in urgent cases with later court review. Electronic records held by a company fall under this general power; that reading is ours and the provision does not mention data expressly.
- Traffic and location data, s. 804 a: a production order for such data only for offences punishable by three years or more and listed offences; the police must bring an urgent order to the court within 24 hours (s. 806(4)).
- Telecom information, s. 780(1) no. 3: obtaining which telephones or devices were connected to a given one is an "indgreb i meddelelseshemmeligheden" and needs a court order (s. 783).
- Quick freeze, s. 786 a: the police may order providers to preserve stored electronic data for up to 90 days, renewable, for offences of three years or more.
- A hosted records service is reachable by a production order under s. 804. Sections 780 to 786 f address postal undertakings and providers of telecommunications networks or services.

## Interception and real-time collection

Interception needs specific grounds, decisive importance for the investigation and an offence punishable by six years or more or a listed offence (s. 781), and a court order naming the numbers or places (s. 783(1)). If the purpose would be defeated by waiting, the police may act and must bring the case to court within 24 hours (s. 783, urgency paragraph). Postal undertakings and providers must assist the police, "herunder ved at etablere aflytning" (s. 786(1)); refusal is punishable (s. 786(3)).

## Data retention duties

After the Court of Justice's rulings Denmark replaced general logging with a tiered scheme (read in the 2025 consolidation): targeted retention of a named person's traffic data on an order from the National Police (s. 786 b); rules of the Minister of Justice imposing "generel og udifferentieret" retention of traffic data when Denmark faces a serious threat to national security that is real and present or foreseeable, for at most one year at a time (s. 786 e); and a standing duty on providers to retain information on an end user's access to the internet for one year (s. 786 f). Whether ministerial rules under s. 786 e are in force today was not checked. These duties fall on telecom providers, not on a hosting service.

## Intelligence and national security access

The Acts on the Security and Intelligence Service (PET) and the Defence Intelligence Service were not read. The Administration of Justice Act itself refers to interceptions carried out by PET being reported when a court finds they should not have been made (s. 783). Oversight arrangements are unverified.

## Secrecy, notice and transparency

When a production order is given to a business, s. 189 applies to those who learn of the case through their connection with the business (s. 804(1)); under s. 189 the court or the police may impose a duty of silence where foreign powers, state security or the solving of serious crime so require, and it lapses when the case ends. After an interception ends, the district court that made the order gives notice to the holder of the telephone unless the police ask within 14 days for it to be omitted or postponed (s. 788). No notice rule for production orders was found. No rule on transparency reports was found.

## Compelled decryption and assistance

No provision on compelled disclosure of passwords or keys was found in the sections read; the Act was not searched exhaustively. Unknown.

## Cross-border requests

Denmark is not bound by the e-Evidence Regulation, the European Investigation Order Directive or Council Decision (EU) 2023/436 on the Second Additional Protocol (recitals read). Requests from other states therefore go through mutual legal assistance and are executed under the Danish rules above; the specific instruments were not checked. Under Directive (EU) 2023/1544 Art. 3(1)(c), a provider established in a member state that does not take part must still appoint a legal representative in a participating state if it offers services there. That Directive rests on the internal market articles of the Treaty and its text contains no recital excluding Denmark (text searched today), so Denmark appears to be bound by it; the Danish transposition was not checked. Denmark is a party to the Budapest Convention according to a search summary of a Council document; the table could not be opened. No CLOUD Act agreement was found.

## What MineDefender must build

- Intake that requires a court order for production of customer records (ss. 804, 806(2)) and, where the police act on urgency, records the time and asks for the court's later decision (s. 806(4)).
- Refusal of European Production Order certificates addressed to a Danish-only instance, with referral of the issuing authority to the Danish authorities, because the Regulation does not apply in Denmark (recital 101).
- A secrecy flag and delayed-notice queue for orders that carry a s. 189 duty of silence, released when the case ends or the duty is lifted (s. 189(2)).
- A preservation function for a police quick-freeze order (s. 786 a) in case one is addressed to us, although the section speaks of telecom providers; a freeze is not deletion.
- Per-request audit record and transparency counters.
- No retention or interception duty applies to a hosting service (ss. 786, 786 f address telecom providers), so there is no conflict with "we keep nothing unless you ask".
- If the Danish instance is also offered to users in other member states, a legal representative in a participating member state may be required (Directive (EU) 2023/1544 Art. 3(1)(c)); confirm with counsel.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Denmark.** If you use the hosted copy, a Danish court can order us to hand over your records. In urgent cases the police can require this first and the court reviews it afterwards. The order can come with a duty of silence, in which case we cannot tell you until the case ends or the duty is lifted. Denmark does not take part in the EU system that lets judges in other EU countries send orders straight to companies, so foreign authorities generally have to go through the Danish authorities.

**Your data in your home in Denmark.** If you use LocalDefender, your records are on the box in your home and we hold no copy. The Danish Constitution says your dwelling is inviolable and that a house search generally needs a judicial order. The police may search without one when waiting would defeat the purpose, and you can then ask for a court to review the search within 24 hours. A search can also take place with your written consent.

## Open points and uncertainty

- Not read: the PET Act, the Defence Intelligence Service Act and their oversight body; the Telecommunications Act and any executive orders on provider assistance or retention; rules on mutual legal assistance.
- Unverified: whether a general retention order under s. 786 e is in force; any rule on compelled decryption or biometric unlocking; subscriber-data access rules; whether and how Denmark has transposed Directive (EU) 2023/1544.
- Section 806(4) and the urgency paragraph of s. 783 were read only in part; paragraph numbers there may be off by one.
- Currency: the consolidation of 7 November 2025 was read; amendments after it were not checked.
- Budapest Convention status rests on a search summary. No practice report was consulted.
