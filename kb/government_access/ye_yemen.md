---
type: GovernmentAccessLaw
title: "Yemen: government access to data"
description: "The Constitution protects residences and communications, the latter 'according to a court order'; the 1994 Criminal Procedure Law lets the General Prosecution, not a judge, issue reasoned warrants for home searches and for interception during investigation; the country is divided and written law is not reliably applied."
jurisdiction: "Yemen"
code: ye
region: MENA
constitutional_home_protection: "limited (Constitution of 1991 as amended 2001, Art. 52)"
constitutional_communications_secrecy: "yes (Constitution Art. 53: 'in cases specified by law and according to a court order')"
home_search_authority: "prosecutor: Republican Decree-Law No. 13 of 1994 on Criminal Procedures Arts. 12(1), 132, 138 (General Prosecution during investigation; a judge during trial)"
home_search_warrantless_exceptions: "call for help from inside, fire, drowning or similar emergency (Art. 149); flagrant crimes punishable by more than six months, on strong signs (Arts. 101, 102); entry to arrest (Art. 80)"
provider_content_authority: "prosecutor: Decree-Law 13/1994 Arts. 12(2), 132 (order of the General Prosecution or the competent court)"
provider_metadata_authority: "prosecutor: Decree-Law 13/1994 Arts. 12(2), 132; nothing specific to traffic data"
provider_subscriber_data_authority: "unknown (no specific provision found)"
hosted_service_in_scope: "unclear: no provider-specific statute was found; the general seizure warrant of Art. 132 would be used"
interception_authority: "prosecutor: Decree-Law 13/1994 Arts. 146, 148 (General Prosecution, reasoned warrant, 30 days), despite Constitution Art. 53"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown (no statute found)"
intelligence_access_without_court: "unknown: security service laws not read; in practice several armed authorities control networks"
gag_order: "unknown"
notice_to_person: "required-after (Decree-Law 13/1994 Art. 147, seized letters and telegrams only, unless it harms the investigation)"
compelled_decryption: "unknown (no provision found)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom House, Freedom in the World 2025, describes 'unchecked surveillance by the Houthi authorities' and interference by armed groups on all sides"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Yemen_2001?lang=en", "https://www.ecoi.net/en/file/local/1265154/1504_1218030187_republican-decree-by-law-no-13-for-1994-concerning-the-criminal-procedures.pdf", "https://freedomhouse.org/country/yemen/freedom-world/2025", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: [docs/government_access/ye/ye_criminal-procedures-law-13-1994_en.pdf]
tags: [government-access, ye, mena]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Yemen: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ye_yemen.md).

## Plain summary

Yemen's written law protects the home and private communications, and the 1994 Criminal Procedure Law requires a reasoned warrant from the General Prosecution to search a home, seize correspondence or tap a telephone. A prosecutor, not a judge, issues these warrants during an investigation. There is no law we could find on electronic evidence, data retention or the duties of service providers. More important than any of this, Yemen is divided by war, and different armed authorities control different regions (reported: Freedom House, Freedom in the World 2025). We cannot say that the written law describes what would actually happen to a hosted copy or to a home there.

## Constitutional protection of the home and of communications

Constitution of 1991 as amended in 1994 and 2001 (English on Constitute, read).

- Art. 52: "Residences, places of worship, and educational institutions have a sanctity which may not be violated through surveillance or search except in the cases stipulated by the law."
- Art. 53: the state guarantees "the freedom and confidentiality of mail, telephone, telegram and all other means of communication, none of which may be censored, searched, exposed, delayed or confiscated except in cases specified by law and according to a court order."
- Art. 48 protects personal freedom and forbids search except as the law provides.
- A 2015 draft constitution was never adopted; the de facto authorities in Sana'a issued their own constitutional declaration in 2015 (not read).

## Search and seizure in the home

Republican Decree-Law No. 13 of 1994 Concerning Criminal Procedures (English translation, copy on ecoi.net, read; amendments not checked).

- Art. 12(1): homes "may not be monitored, observed, inspected except by an order with cause issued by the General Prosecution", based on a prior charge, against a resident, of a crime punishable by imprisonment, or strong indications that he is withholding evidence.
- Art. 132: no person may be searched, no house entered, no correspondence examined and no conversation recorded "except by a warrant from the General Prosecution during the investigation and from a judge during the trial."
- Art. 138: a house search is an investigative act done only on a search warrant of the General Prosecution. Art. 139: the warrant is shown to the suspect. Art. 144: searches take place after sunrise and before sunset, with exceptions.
- Art. 102: in flagrant crimes punishable by more than six months, judicial enforcement officers may search the suspect's residence where there are strong signs that evidence is there.
- Art. 149: any place may be entered on a call for help from inside, or in case of fire, drowning or similar emergency.
- Nothing specific to computers.

## Access to data held by a service provider

No statute on electronic evidence, cybercrime procedure or provider duties was found. The general rules apply: Art. 12(2) allows communications to be monitored, inspected or confiscated only "under an order by the General Prosecution or the Court of competent jurisdiction", and Art. 132 requires a prosecution warrant to seize items. Nothing distinguishes content, traffic and subscriber data, and nothing defines which providers are covered.

## Interception and real-time collection

Art. 148: the General Prosecution may issue warrants to seize correspondence and "for the monitoring or tapping of any wired and wireless communications", or to record discussions in a particular place, where necessary to reveal a crime; the warrant must be reasoned and last no more than thirty days. Art. 146: on a warrant from the Chief Prosecutor a telephone employee may be assigned to tap and record specified conversations. This sits uneasily with Art. 53 of the Constitution, which requires a court order.

## Data retention duties

None found.

## Intelligence and national security access

Not established. The Political Security Organization and National Security Bureau operate under decrees that were not read, and the de facto authorities in Sana'a run their own security and intelligence service.

## Secrecy, notice and transparency

Art. 147: copies of seized letters and telegrams must be notified to the addressee "as soon as possible, unless this would create damage to the progress of the investigation". Nothing on secrecy of orders or transparency reports.

## Compelled decryption and assistance

No provision found.

## Cross-border requests

Not a party to the Budapest Convention (secondary: Wikipedia). No CLOUD Act agreement (secondary).

## What MineDefender must build

- Recommendation, flagged: do not deploy a hosted instance in Yemen. The identity of the lawful authority, the applicable law and the availability of any court depend on who controls the territory, and that cannot be checked from a document.
- If a demand ever arrives: require a reasoned written warrant of the General Prosecution or a court order (Arts. 12(2), 132), record which authority issued it, and take legal advice before acting.
- Per-request audit record; customer notification unless forbidden; no retention beyond what the customer asks, since no retention duty was found.
- For Tier 1 customers in Yemen nothing needs to be built, because we hold nothing.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Yemen.** We do not offer a hosted copy on servers in Yemen. Yemen's written law would require a reasoned warrant from the General Prosecution or a court order before a company could be made to hand over data, but the country is divided between rival authorities and we cannot tell you truthfully how a request would be made or reviewed.

**Your data in your home in Yemen.** If you keep your data only on the box in your home, we hold nothing and cannot hand anything over. Yemen's written law says a home may generally be searched only on a reasoned warrant from the General Prosecution, with exceptions for emergencies, calls for help and serious crimes discovered in the act. Whether this is followed depends on which authority controls the area where you live.

## Open points and uncertainty

- Amendments to the 1994 law, and the law actually applied in areas under the de facto authorities, were not established (unverified).
- No cybercrime, telecommunications or security service statute was read; none on data retention was found, which is not proof that none exists.
- The description of who controls which territory and networks comes from Freedom House, Freedom in the World 2025, not from a legal source.
- The privacy-law note for Yemen should be read with this one.
- This note is research, not legal advice.
