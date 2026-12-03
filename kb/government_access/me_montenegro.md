---
type: GovernmentAccessLaw
title: "Montenegro: government access to data"
description: "A court warrant protects the home and a court decision is needed to seize records from a holder, who must hand over stored data in readable form or face a fine and detention."
jurisdiction: "Montenegro"
code: me
region: Europe
constitutional_home_protection: "yes (Art. 41)"
constitutional_communications_secrecy: "yes (Art. 42)"
home_search_authority: "judge: Criminal Procedure Code, Arts. 76(1), 79(1)"
home_search_warrantless_exceptions: "the holder asks; a call for help; preventing an offence; immediate capture of a perpetrator; saving people or property; executing a detention or arrest decision (CPC Art. 83(1))"
provider_content_authority: "judge: CPC Art. 85(1), (3)-(4) (court ruling on the state prosecutor's proposal)"
provider_metadata_authority: "judge: CPC Art. 257a (order of the investigating judge to obtain communication data from operators)"
provider_subscriber_data_authority: "unknown: not established in the provisions read"
hosted_service_in_scope: "yes: the handover duty binds any person, company or legal entity holding the items or data (CPC Art. 85(3)-(4)); Art. 257a is limited to operators of communication services"
interception_authority: "judge: CPC Art. 159(1) (oral order of the investigating judge or state prosecutor in urgent cases, written order within 12 hours, Art. 159(4))"
interception_capability_duty: "unknown (Law on Electronic Communications not read)"
data_retention_mandate: "unknown (Law on Electronic Communications not read)"
intelligence_access_without_court: "unknown: National Security Agency law not read"
gag_order: "unknown: not established"
notice_to_person: "required-after (CPC Art. 162(1), with exceptions in Art. 162(2))"
compelled_decryption: "both (CPC Art. 75(2): a computer user must give access and information on a court's request; Art. 85(4): stored data must be handed over 'in readable and comprehensible form')"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Montenegro_2013?lang=en", "https://www.paragraf.me/propisi-crnegore/zakonik-o-krivicnom-postupku.html", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, me, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Montenegro: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/me_montenegro.md).

## Plain summary

In Montenegro a court must generally issue a warrant before a home or a computer is searched, and a court ruling is needed to take records from someone who holds them. Once the court asks, the holder must hand over stored data in a readable and understandable form, and can be fined or even detained for refusing. Secret monitoring of communications is ordered by an investigating judge, and the person is generally told before the material is destroyed. Police may enter a home without a warrant in listed urgent situations. The biggest caveat is the readable-form duty: if we could decrypt a customer's hosted copy, a court could require us to.

## Constitutional protection of the home and of communications

Read in the English text on Constitute (as amended to 2013).

- Art. 41: the home is inviolable; no entry or search "without a court warrant". An official may enter without a warrant "if so necessary for the prevention of execution of a criminal offence, immediate apprehension of a perpetrator or to save people and property".
- Art. 42: confidentiality of letters, telephone conversations and other means of communication may be set aside "only on the basis of a court decision", for criminal proceedings or the security of Montenegro.
- Art. 43: protection of personal data is guaranteed.

## Search and seizure in the home

Criminal Procedure Code, read in Montenegrin on Paragraf Lex (Official Gazette of Montenegro 57/2009 as amended to 116/2020; later amendments not shown in that text).

- A home may be searched if there are grounds for suspicion that the search will catch the accused or find traces or items important for the proceedings (Art. 75(1)).
- A search of movable things includes computers and connected data-processing devices; on the court's request the person using the computer must give access to it and to storage media and provide the information needed to use it, and may be punished for refusing (Art. 75(2)).
- The court issues the search warrant at the request of the state prosecutor, or of a police officer with the prosecutor's approval (Art. 76(1)); the investigating judge signs it (Art. 79(1)).
- Without a warrant a police officer may enter and if necessary search where the holder asks, someone calls for help, to prevent an offence, to catch a perpetrator immediately, to save people or property, or to execute a detention or arrest decision (Art. 83(1)). The holder may record objections and receives a certificate (Art. 83(2)-(3)).

## Access to data held by a service provider

- Items that may serve as evidence are temporarily seized by a ruling of the court on the state prosecutor's proposal (Art. 85(1)).
- The person holding them must hand them over; refusal can bring a fine of up to 1,000 euros and then detention of up to two months, and the same applies to the responsible person in a company (Art. 85(3)).
- These rules apply to "data stored in devices for automatic or electronic data processing" and the media holding them, "which on the court's request must be handed over in readable and comprehensible form" (Art. 85(4)). This is the Tier 0 route.
- Communication data: on the order of the investigating judge, police may ask operators of communication services to check the identity, duration and frequency of communication with given electronic addresses and to locate users (Art. 257a(1)). Tier 0 is not such an operator.

## Interception and real-time collection

Secret surveillance measures, including monitoring and recording of telephone and other remote communications and "interception, collection and recording of computer data" (Art. 157(1)), are ordered in writing by the investigating judge on the state prosecutor's reasoned proposal (Art. 159(1)). If a written order cannot be issued in time, a measure may begin on an oral order of the investigating judge or the state prosecutor, with the written order obtained within 12 hours (Art. 159(4)). Measures last up to four months, extendable to 18 months (Art. 159(5)).

## Data retention duties

Not established: the Law on Electronic Communications could not be retrieved today.

## Intelligence and national security access

Not established: the National Security Agency law was not read. The Constitution requires a court decision for any departure from communications secrecy (Art. 42).

## Secrecy, notice and transparency

Before material from secret surveillance is destroyed, the investigating judge informs the person, who may inspect it (Art. 162(1)); the judge may decide not to inform where that would seriously endanger life or health or an ongoing investigation (Art. 162(2)). No provider gag or transparency rule was established.

## Compelled decryption and assistance

Arts. 75(2) and 85(4), described above, oblige a computer user to give access and usage information, and a data holder to deliver data in readable form. How this applies to a suspect's own password was not established.

## Cross-border requests

Montenegro is a party to the Budapest Convention (secondary: Wikipedia list of parties). Second Additional Protocol status not confirmed. No CLOUD Act agreement was found. Montenegro is not an EU member, so the e-Evidence Regulation does not apply.

## What MineDefender must build

- Intake that requires a court ruling for seizure (Art. 85(1)) or a court search warrant (Arts. 76, 79), and records it.
- An export path that delivers the named records "in readable and comprehensible form" (Art. 85(4)).
- Hold no customer keys: the readable-form duty reaches whatever we are able to decrypt.
- Per-request audit record, transparency counters, customer notification by default and a delayed-notice queue where a court so directs.
- No retention or interception build identified for a hosting service; confirm against the Law on Electronic Communications.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Montenegro.** If your data is stored on our servers in Montenegro, a court can order us to hand over your records, and we must then provide them in a readable form. We can be fined for refusing. We will tell you about a request unless the law or the court forbids it.

**Your data in your home in Montenegro.** If you keep your data only on your own device at home, the police generally need a court warrant to search your home or your computer. They may enter without one in limited cases, such as when someone calls for help, to prevent a crime or to catch a perpetrator. If a court asks, a person using a computer must generally give access to it.

## Open points and uncertainty

- The CPC text read ends at the 2020 amendments; later amendments were not checked (unverified).
- Law on Electronic Communications (retention, interception capability, subscriber data) and the National Security Agency law: not read.
- Second Additional Protocol status: unverified.
- No practice source was consulted; Montenegro is not covered by Freedom on the Net.
