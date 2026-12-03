---
type: GovernmentAccessLaw
title: "Iraq: government access to data"
description: "The Constitution requires a judicial decision to search a home or monitor communications; under the 1971 Criminal Procedure Code the investigative judge orders searches and production of items, and no statute on electronic evidence was found."
jurisdiction: "Iraq"
code: iq
region: MENA
constitutional_home_protection: "yes (Constitution 2005 Art. 17(2))"
constitutional_communications_secrecy: "yes (Constitution Art. 40)"
home_search_authority: "judge: Criminal Procedure Code No. 23 of 1971 Arts. 72, 73, 75, 76 (investigative judge)"
home_search_warrantless_exceptions: "request for assistance from inside, fire, drowning or similar necessity (Art. 73(B)); urgent search outside the issuing judge's area, reported afterwards (Art. 85)"
provider_content_authority: "judge: Criminal Procedure Code Art. 74 (written order of the investigative judge to submit items or papers)"
provider_metadata_authority: "judge: Criminal Procedure Code Art. 74; Constitution Art. 40"
provider_subscriber_data_authority: "judge: Criminal Procedure Code Art. 74"
hosted_service_in_scope: "yes: Art. 74 reaches 'a particular person' holding items or papers; there is no provider-specific statute"
interception_authority: "judge: Constitution Art. 40 (judicial decision, for 'legal and security necessity'); Communications and Media Commission law Art. 47 reported (secondary)"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown (a five-year retention duty on some telecom companies is reported by Freedom House 2024; instrument not identified)"
intelligence_access_without_court: "unknown: no statute found; Freedom House reports there is no legal framework allowing security agencies to collect users' data"
gag_order: "unknown"
notice_to_person: "unknown (the accused and occupier attend the search and sign the record; nothing on data taken from third parties)"
compelled_decryption: "unknown (no provision found in the Code; no cybercrime statute in force was identified)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom House, Freedom on the Net 2024, says experts agree authorities may obtain user data without legal cover in practice"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Iraq_2005?lang=en", "https://www.ecoi.net/en/file/local/1141738/4765_1464616915_iraq-criminal-procedure-code.pdf", "https://freedomhouse.org/country/iraq/freedom-net/2024", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: [docs/government_access/iq/iq_criminal-procedure-code-23-1971_en.pdf]
tags: [government-access, iq, mena]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Iraq: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/iq_iraq.md).

## Plain summary

On paper Iraq requires a judge at each step. The Constitution says homes may not be entered or searched, and communications may not be monitored, except by a judicial decision. The 1971 Criminal Procedure Code gives the power to order a search, or to order someone to hand over papers or items, to the investigative judge. A copy on our servers in Iraq would be reached by such a written order. Iraq has no statute on electronic evidence, data retention or provider duties that we could find, so much is left to practice, and independent reports say the authorities can obtain data without legal cover. The Kurdistan Region has its own institutions and was not researched separately.

## Constitutional protection of the home and of communications

Constitution of 2005 (English on Constitute, read).

- Art. 17(1): every individual has the right to personal privacy so long as it does not contradict the rights of others and public morals.
- Art. 17(2): "The sanctity of the homes shall be protected. Homes may not be entered, searched, or violated, except by a judicial decision in accordance with the law."
- Art. 40: freedom of postal, telegraphic, electronic and telephonic communication "shall be guaranteed and may not be monitored, wiretapped, or disclosed except for legal and security necessity and by a judicial decision."

## Search and seizure in the home

Criminal Procedure Code No. 23 of 1971 (English translation as amended to 14 March 2010, Global Justice Project Iraq, copy on ecoi.net, read; later amendments not checked).

- Art. 72: no search of a person or entry of a house or business premises except in cases stipulated by law; the search is carried out by the investigative judge, a judicial investigator or the police "by order of the judge".
- Art. 73(A): not permitted "unless based on an order issued by the competent legal authority". Art. 73(B): any location may be searched without prior permission on a request for assistance from inside, "or in the case of fire, drowning or other similar case of necessity".
- Art. 75: the investigative judge may order the search of the accused's person, house or other place if it may reveal documents, weapons, tools or persons. Art. 76: likewise for a place not owned by the accused where information indicates it holds items involved in an offence.
- A search is limited to the items it relates to, but other evidence found is seized. The accused and the owner attend where possible and sign the record. Letters and documents may be read only by the searcher, the judge, the investigator and the prosecution (Art. 84). Objections go to the investigative judge.
- Nothing specific to computers.

## Access to data held by a service provider

Art. 74: "If it appears to the investigative judge that a particular person is holding items or papers which would inform the investigation, he may issue a written order for the items to be submitted. If he believes that the order will not be obeyed or is worried that the items will be removed, he may conduct a search". This is the only production power found; it applies to any holder and does not distinguish content, traffic or subscriber data. No cybercrime law was identified as in force; draft cybercrime bills have been debated for years without enactment (not verified today). Freedom House states that "the government may not request user data without a judicial order" (secondary).

## Interception and real-time collection

Constitution Art. 40 requires a judicial decision. The Communications and Media Commission's founding instrument is reported to say that calls and private communications may not be monitored or disclosed except in accordance with the law and a court decision (secondary: Freedom House 2024; not read). No procedure, threshold or duration was found in the Code. Capability duties on operators: not established.

## Data retention duties

No statute found. Freedom House 2024 reports that some telecommunications companies are required to retain user data, including call records, for five years; the instrument (probably a licence condition) was not identified. Nothing indicates a duty on hosting services.

## Intelligence and national security access

No statute granting access without a court was found. Freedom House 2024 says there is no legal framework allowing state security agencies to collect, keep and examine users' personal data. The Anti-Terrorism Law of 2005 and the National Intelligence Service law were not read.

## Secrecy, notice and transparency

Nothing found on secrecy of orders, notice to the person concerned or transparency reports.

## Compelled decryption and assistance

No provision found.

## Cross-border requests

Not a party to the Budapest Convention (secondary: Wikipedia). No CLOUD Act agreement (secondary).

## What MineDefender must build

- Intake check: a written order signed by an investigative judge under Art. 74 (production) or Arts. 75 and 76 (search); reject requests from police or security agencies that carry no judicial order, citing Constitution Arts. 17 and 40.
- Expect a search if an Art. 74 order is not obeyed promptly; track deadlines.
- Per-request audit record; customer notification by default, since no gag was found, unless the judge orders otherwise; a delayed-notice queue for that case.
- Transparency counters; nothing found forbids publishing them.
- No retention duty on a hosting service was found, so keeping nothing unless asked appears compatible; confirm with the Communications and Media Commission whether hosting needs a licence and whether licences carry retention terms (unverified).
- Plan for unlawful or informal demands: a documented refusal and escalation path, given the reported practice gap.
- Decide separately on deployment in the Kurdistan Region, whose rules were not researched.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Iraq.** If you choose a hosted copy, it sits on servers in Iraq. Iraqi law says the authorities need a written order from an investigative judge to make us hand over what we hold, and the Constitution requires a judicial decision before communications are monitored. We will ask for that order and, unless a judge forbids it, we will tell you. Independent observers report that in practice the authorities do not always follow these rules.

**Your data in your home in Iraq.** If you keep your data only on the box in your home, we hold nothing and cannot hand anything over. The Constitution says your home may not be entered or searched except by a judicial decision. The law allows entry without one where someone inside asks for help, or in a fire, drowning or similar emergency.

## Open points and uncertainty

- Amendments to the Criminal Procedure Code after 2010 were not checked.
- Whether any cybercrime or electronic evidence law has been enacted by November 2026 was not confirmed (unverified).
- The reported five-year telecom retention requirement and the Communications and Media Commission instrument were not read.
- Anti-terrorism and intelligence service laws, and Kurdistan Region law, were not read.
- This note is research, not legal advice.
