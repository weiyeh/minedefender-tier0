---
type: GovernmentAccessLaw
title: "Bosnia and Herzegovina: government access to data"
description: "At state level a court order is needed to search a home and to make a holder hand over stored data, backed by fines and detention; the entities have their own parallel codes that were not read."
jurisdiction: "Bosnia and Herzegovina"
code: ba
region: Europe
constitutional_home_protection: "yes (Art. II(3)(f): right to private and family life, home and correspondence; European Convention applies directly under Art. II(2))"
constitutional_communications_secrecy: "yes (Art. II(3)(f))"
home_search_authority: "judge: Criminal Procedure Code of BiH, Art. 53(1)-(2)"
home_search_warrantless_exceptions: "the occupant wishes it; a call for help; catching a perpetrator in the act; safety of people and property; a person subject to a court detention order or hiding from pursuit is inside (CPC BiH Art. 64(1))"
provider_content_authority: "judge: CPC BiH Art. 65(2), (5)-(6)"
provider_metadata_authority: "judge: CPC BiH Art. 72a(1) (prosecutor in urgent cases, data sealed pending a court order within 72 hours, Art. 72a(2))"
provider_subscriber_data_authority: "unknown: not established in the provisions read"
hosted_service_in_scope: "yes: the handover duty binds whoever holds the items or computer-stored data, including a responsible person in a legal entity (CPC BiH Art. 65(5)-(6)); Art. 72a is limited to telecommunications providers"
interception_authority: "judge: CPC BiH Arts. 116(2), 118(1) (oral order of the preliminary proceedings judge in urgent cases, written within 24 hours, Art. 118(2))"
interception_capability_duty: "unknown: telecom operators must enable the measures (CPC BiH Art. 72a(4)); communications law not read"
data_retention_mandate: "unknown (Law on Communications and Council of Ministers decisions not read)"
intelligence_access_without_court: "unknown: Intelligence-Security Agency law not read"
gag_order: "unknown: not established"
notice_to_person: "required-after (CPC BiH Art. 119(2)-(3))"
compelled_decryption: "both (CPC BiH Art. 51(2): users of devices must give access, hand over media and give the information needed to use them, with penalties under Art. 65(5))"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Bosnia_Herzegovina_2009?lang=en", "https://www.paragraf.ba/propisi/bih/zakon-o-krivicnom-postupku-bosne-i-hercegovine.html", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, ba, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Bosnia and Herzegovina: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ba_bosnia-and-herzegovina.md).

## Plain summary

Bosnia and Herzegovina has four criminal procedure codes: one for the state and one each for the Federation, Republika Srpska and Brčko District. This note covers the state-level code only. Under it a court must order a search of a home or computer and must order the seizure of records. Whoever holds records or computer data must hand them over on the court's order, and can be fined up to 50,000 KM or detained for up to 90 days for refusing. Secret monitoring needs an order from a judge, and the person must be told afterwards. The biggest caveat is that most everyday cases are handled under the entity codes, which we did not read.

## Constitutional protection of the home and of communications

Read in the English text on Constitute (Constitution of 1995 as amended to 2009). Art. II(2) makes the European Convention on Human Rights directly applicable with priority over all other law. Art. II(3)(f) lists "the right to private and family life, home, and correspondence". The Constitution itself does not say that a search needs a judge; that comes from the procedure codes and the Convention.

## Search and seizure in the home

Criminal Procedure Code of Bosnia and Herzegovina, read in the local language on Paragraf Lex (Official Gazette BiH 3/2003 as amended to 65/2018).

- A home may be searched only if there are sufficient grounds for suspicion that the perpetrator, traces of the offence or items important for the proceedings are there (Art. 51(1)).
- A search of movable things includes computer systems, data storage devices and mobile phones. People who use those devices must give access, hand over the storage medium and give the information needed to use them; a person who refuses may be punished under Art. 65(5) (Art. 51(2)).
- The court issues the search warrant at the request of the prosecutor, or of authorised officers with the prosecutor's approval (Art. 53(1)-(2)).
- Without a warrant and without witnesses, an officer may enter and if necessary search where the occupant wishes it, someone calls for help, to catch a perpetrator found in the act, for the safety of people and property, or where a person to be detained by court order or hiding from pursuit is inside (Art. 64(1)).

## Access to data held by a service provider

- Items that may serve as evidence are seized on a court decision; the court issues the order on the prosecutor's proposal (Art. 65(1)-(2)).
- Whoever holds them must hand them over on the court's order; refusal can bring a fine of up to 50,000 KM and, on further refusal, detention of up to 90 days, and the same applies to a responsible person in a legal entity (Art. 65(5)).
- This applies "to data stored in a computer or similar devices for automatic data processing" (Art. 65(6)). This is the Tier 0 route.
- Telecommunications data: the court may order a telecommunications operator or other legal person providing telecommunications services to deliver data on a person's use of those services (Art. 72a(1)). In urgent cases the prosecutor may order this; the data stay sealed until the preliminary proceedings judge issues an order within 72 hours, failing which they are returned unopened (Art. 72a(2)).

## Interception and real-time collection

Special investigative actions include surveillance and technical recording of telecommunications and access to computer systems (Art. 116(2)(a)-(b)). They are ordered by the preliminary proceedings judge on the prosecutor's reasoned proposal (Art. 118(1)); in urgent cases an oral order suffices, with the written order within 24 hours (Art. 118(2)). Duration is one month, extendable, up to six months for more serious offences (Art. 118(3)). Telecommunications providers must enable the measures (Art. 72a(4)).

## Data retention duties

Not established: the Law on Communications and the related Council of Ministers decisions were not read.

## Intelligence and national security access

Not established: the law on the Intelligence-Security Agency was not read.

## Secrecy, notice and transparency

After the actions end, the preliminary proceedings judge informs the person without delay, and that person may ask the court to review the legality of the order and of how it was carried out (Art. 119(3)). Where the material is destroyed as unneeded, the person is told in writing (Art. 119(2)). No provider gag or transparency rule was established.

## Compelled decryption and assistance

Art. 51(2), described above, obliges users of devices to give access and usage information, on pain of the penalties in Art. 65(5). How it applies to a suspect was not established.

## Cross-border requests

Bosnia and Herzegovina is a party to the Budapest Convention (secondary: Wikipedia list of parties). A web search result today reported it as a recent signatory of the Second Additional Protocol (unverified at the treaty office). No CLOUD Act agreement was found. It is not an EU member.

## What MineDefender must build

- Intake that requires a court order naming the records and the holder (Art. 65(3)), and that identifies which code (state, Federation, Republika Srpska, Brčko) the order rests on.
- An export of the named records; refusal carries heavy fines and detention (Art. 65(5)).
- Hold no customer keys, given the access-and-information duty in Art. 51(2).
- Per-request audit record, transparency counters, customer notification by default and a delayed-notice queue where a court so directs.
- No retention or interception build identified for a hosting service; confirm against the communications law and the entity codes.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Bosnia and Herzegovina.** If your data is stored on our servers in Bosnia and Herzegovina, a court can order us to hand over your records, and we can be fined or our responsible staff detained if we refuse. We will tell you about a request unless the law or the court forbids it. Different parts of the country apply their own procedure codes.

**Your data in your home in Bosnia and Herzegovina.** If you keep your data only on your own device at home, the authorities generally need a court warrant to search your home or your devices. They may enter without one in limited cases, such as when you agree, when someone calls for help or to catch a perpetrator in the act. People who use a device that is being searched must generally give access to it.

## Open points and uncertainty

- The criminal procedure codes of the Federation, Republika Srpska and Brčko District were not read; they are reported to mirror the state code (unverified).
- The CPC text read ends at the 2018 amendments (unverified for later changes).
- Communications law (retention, interception capability, subscriber data) and intelligence law: not read.
- Second Additional Protocol status: from a search summary only.
- No practice source was consulted.
